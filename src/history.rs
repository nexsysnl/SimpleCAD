use super::*;
use std::collections::VecDeque;

pub(super) struct Snapshot {
    pub nodes: Scene,
    pub selected: BTreeSet<usize>,
}
#[derive(Default)]
pub(super) struct History {
    past: VecDeque<Snapshot>,
    future: Vec<Snapshot>,
}
impl Editor {
    pub(super) fn snapshot(&self) -> Snapshot {
        Snapshot {
            nodes: self.nodes.clone(),
            selected: self.selected.clone(),
        }
    }
    pub(super) fn checkpoint(&mut self, nodes: Scene) {
        self.record(Snapshot {
            nodes,
            selected: self.selected.clone(),
        });
    }
    pub(super) fn record(&mut self, before: Snapshot) {
        const LIMIT: usize = 80;
        if self.history.past.len() == LIMIT {
            self.history.past.pop_front();
        }
        self.history.past.push_back(before);
        self.history.future.clear();
    }
    fn swap_snapshot(&mut self, s: Snapshot) -> Snapshot {
        self.dimensions = None;
        self.message.clear();
        Snapshot {
            nodes: std::mem::replace(&mut self.nodes, s.nodes),
            selected: std::mem::replace(&mut self.selected, s.selected),
        }
    }
    pub(super) fn step_history(&mut self, redo: bool) {
        let entry = if redo {
            self.history.future.pop()
        } else {
            self.history.past.pop_back()
        };
        if let Some(entry) = entry {
            let other = self.swap_snapshot(entry);
            if redo {
                self.history.past.push_back(other);
            } else {
                self.history.future.push(other);
            }
        }
    }
    pub(super) fn history_buttons(&mut self, ui: &mut Ui) {
        for (redo, label, available) in [
            (
                false,
                include_str!("../locales/nl/edit.undo.txt").trim(),
                !self.history.past.is_empty(),
            ),
            (
                true,
                include_str!("../locales/nl/edit.redo.txt").trim(),
                !self.history.future.is_empty(),
            ),
        ] {
            if icons::command(
                ui,
                if redo { Icon::Redo } else { Icon::Undo },
                label,
                available,
                false,
            )
            .clicked()
            {
                self.step_history(redo);
            }
        }
    }
    pub(super) fn history_keys(&mut self, ctx: &egui::Context) {
        if self.placing.is_some() {
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                self.placing = None;
            }
            return;
        }
        if self.dimensions.is_some() || ctx.text_edit_focused() {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            if let Some((s, _)) = self.drag.take() {
                self.swap_snapshot(s);
            } else if let Some(d) = self.rotation_drag.take() {
                self.swap_snapshot(d.before);
            } else if let Some(g) = self.grip_drag.take() {
                self.nodes = g.before;
            } else if let Some((_, _, old)) = self.marquee.take() {
                self.selected = old;
            } else if let Some(s) = self.inspector_drag.take() {
                self.swap_snapshot(s);
                self.inspector_cancelled = true;
            } else {
                self.selected.clear();
            }
            return;
        }
        if self.drag.is_some()
            || self.grip_drag.is_some()
            || self.rotation_drag.is_some()
            || self.marquee.is_some()
            || self.inspector_drag.is_some()
            || ctx.input(|i| i.pointer.any_down())
        {
            return;
        }
        if ctx.input_mut(|i| {
            i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z)
                || i.consume_key(Modifiers::COMMAND, Key::Y)
        }) {
            self.step_history(true);
        } else if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Z)) {
            self.step_history(false);
        } else {
            self.keyboard_commands(ctx);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn group_ungroup_round_trip() {
        for boolean in [true, false] {
            let mut e = Editor::default();
            e.add(Shape::Box([20.; 3]));
            e.add(Shape::Cylinder([5., 5., 24.]));
            e.nodes[1].hole = true;
            e.selected.insert(0);
            let before = e.snapshot();
            e.group(boolean).unwrap();
            let at_origin = e.snapshot();
            e.checkpoint(e.nodes.clone());
            e.nodes[0].pos = [5., 2., 3.];
            let grouped = e.snapshot();
            e.ungroup();
            let unpacked = e.snapshot();
            assert_eq!(e.nodes[1].pos, [5., 2., 3.]);
            assert_eq!(e.selected, BTreeSet::from([0, 1]));
            for (redo, s) in [
                (false, &grouped),
                (false, &at_origin),
                (false, &before),
                (true, &at_origin),
                (true, &grouped),
                (true, &unpacked),
            ] {
                e.step_history(redo);
                assert_eq!(e.nodes, s.nodes);
                assert_eq!(e.selected, s.selected);
            }
        }
    }
    #[test]
    fn branch_and_limit() {
        let mut e = Editor::default();
        for _ in 0..82 {
            e.add(Shape::Box([1.; 3]));
        }
        assert_eq!(e.history.past.len(), 80);
        e.step_history(false);
        e.add(Shape::Cylinder([2.; 3]));
        let tail = e.nodes.clone();
        e.step_history(true);
        assert_eq!(e.nodes, tail);
        assert!(e.history.future.is_empty());
    }
    #[test]
    fn failed_boolean_preserves_redo() {
        let mut e = Editor::default();
        e.add(Shape::Box([2.; 3]));
        e.nodes[0].hole = true;
        e.add(Shape::Cylinder([2.; 3]));
        e.step_history(false);
        assert!(e.group(true).is_err());
        e.step_history(true);
        assert_eq!(e.nodes.len(), 2);
    }
}
