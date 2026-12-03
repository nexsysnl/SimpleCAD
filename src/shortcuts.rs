use super::*;
#[cfg(test)]
mod tests;
pub(super) fn write_file(path: &std::path::Path, data: &[u8]) -> std::io::Result<()> {
    use std::{
        fs,
        io::Write,
        sync::atomic::{AtomicU64, Ordering},
    };
    static ID: AtomicU64 = AtomicU64::new(0);
    let tmp = path.with_file_name(format!(
        ".simplecad-{}-{}.tmp",
        std::process::id(),
        ID.fetch_add(1, Ordering::Relaxed)
    ));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)?;
    let result = (|| {
        file.write_all(data)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}
fn check_count(objects: &Scene) -> Result<(), String> {
    fn count(o: &Object) -> usize {
        1 + match &o.shape {
            Shape::Group(c) | Shape::Bundle(c) => c.iter().map(count).sum(),
            _ => 0,
        }
    }
    if objects.iter().map(count).sum::<usize>() > 2048 {
        return Err("Te veel vormen op het klembord".into());
    }
    Ok(())
}
const CLIP: &str = "SimpleCAD/selection-v1\n";
const HELP: &str = include_str!("../locales/nl/shortcuts.txt");
#[derive(Debug, PartialEq)]
enum Action {
    Copy,
    Cut,
    Paste(String),
    Delete,
    Duplicate,
    SelectAll,
    New,
    Open,
    Save,
    SaveAs,
    Close,
    Group(bool),
    Ungroup,
    Nudge(usize, i32),
    Role(bool),
    Zoom(bool),
    Help,
}
fn action(event: &Event) -> Option<Action> {
    use Action::*;
    match event {
        Event::Copy => Some(Copy),
        Event::Cut => Some(Cut),
        Event::Paste(s) => Some(Paste(s.clone())),
        Event::Key {
            key,
            pressed: true,
            modifiers: m,
            repeat,
            ..
        } => {
            let cmd = m.matches_exact(Modifiers::COMMAND);
            let shift = m.matches_exact(Modifiers::SHIFT);
            let both = m.matches_exact(Modifiers::COMMAND | Modifiers::SHIFT);
            let plain = m.matches_exact(Modifiers::NONE);
            let arrow = matches!(
                key,
                Key::ArrowLeft | Key::ArrowRight | Key::ArrowDown | Key::ArrowUp
            );
            if *repeat && !arrow {
                return None;
            }
            Some(match key {
                Key::Delete | Key::Backspace if plain => Delete,
                Key::A if cmd => SelectAll,
                Key::D if cmd => Duplicate,
                Key::N if cmd => New,
                Key::O if cmd => Open,
                Key::W | Key::Q if cmd => Close,
                Key::S if both => SaveAs,
                Key::S if cmd => Save,
                Key::G if both => Ungroup,
                Key::G if cmd => Group(true),
                Key::B if cmd => Group(false),
                Key::H if plain => Role(true),
                Key::S if plain => Role(false),
                Key::Plus | Key::Equals if plain || shift => Zoom(true),
                Key::Minus if plain => Zoom(false),
                Key::F1 if plain => Help,
                _ if arrow
                    && (plain
                        || shift
                        || ((cmd || both) && matches!(key, Key::ArrowUp | Key::ArrowDown))) =>
                {
                    let axis = if cmd || both {
                        2
                    } else if matches!(key, Key::ArrowLeft | Key::ArrowRight) {
                        0
                    } else {
                        1
                    };
                    let sign = if matches!(key, Key::ArrowLeft | Key::ArrowDown) {
                        -1
                    } else {
                        1
                    };
                    Nudge(axis, sign * if shift || both { 10 } else { 1 })
                }
                _ => return None,
            })
        }
        _ => None,
    }
}
impl Editor {
    pub(super) fn delete_selected(&mut self) {
        if self.selected.is_empty() {
            return;
        }
        self.replace(
            self.nodes
                .iter()
                .enumerate()
                .filter(|(i, _)| !self.selected.contains(i))
                .map(|(_, o)| o.clone())
                .collect(),
        );
    }
    fn selection_copy(&self) -> Scene {
        self.selected
            .iter()
            .map(|&i| self.nodes[i].clone())
            .collect()
    }
    fn insert_copies(&mut self, mut objects: Scene) {
        if objects.is_empty() {
            return;
        }
        self.checkpoint(self.nodes.clone());
        let first = self.nodes.len();
        for o in &mut objects {
            o.pos[0] += 2.;
            o.pos[1] += 2.;
        }
        self.nodes.extend(objects);
        self.selected = (first..self.nodes.len()).collect();
    }
    fn paste_payload(&mut self, s: &str) -> Result<(), String> {
        let Some(json) = s.strip_prefix(CLIP) else {
            return Ok(());
        };
        if json.len() > 8 * 1024 * 1024 {
            return Err("Selectie te groot om te plakken".into());
        }
        let objects: Scene = serde_json::from_str(json).map_err(|e| e.to_string())?;
        check_count(&objects)?;
        for o in &objects {
            o.meshes()?;
        }
        self.insert_copies(objects);
        Ok(())
    }
    pub(super) fn keyboard_commands(&mut self, ctx: &egui::Context) {
        let actions = ctx.input_mut(|input| {
            let mut actions = Vec::new();
            input.events.retain(|ev| {
                if let Some(a) = action(ev) {
                    actions.push(a);
                    false
                } else {
                    true
                }
            });
            actions
        });
        for a in actions {
            let result = self.execute(ctx, a);
            if let Err(e) = result {
                self.message = e;
            }
        }
    }
    fn execute(&mut self, ctx: &egui::Context, a: Action) -> Result<(), String> {
        use Action::*;
        match a {
            Copy | Cut => {
                if !self.selected.is_empty() {
                    let objects = self.selection_copy();
                    check_count(&objects)?;
                    let data = serde_json::to_string(&objects).map_err(|e| e.to_string())?;
                    if data.len() > 8 * 1024 * 1024 {
                        return Err("Selectie te groot voor het klembord".into());
                    }
                    ctx.copy_text(format!("{CLIP}{data}"));
                    if a == Cut {
                        self.delete_selected();
                    }
                }
            }
            Paste(s) => self.paste_payload(&s)?,
            Delete => self.delete_selected(),
            Duplicate => self.insert_copies(self.selection_copy()),
            SelectAll => self.selected = (0..self.nodes.len()).collect(),
            New => self.new_design(),
            Open => self.files("Openen")?,
            Save => self.files("Opslaan")?,
            SaveAs => self.files("Opslaan als")?,
            Close => ctx.send_viewport_cmd(ViewportCommand::Close),
            Group(boolean) => {
                if self.selected.len() > 1
                    || boolean
                        && self
                            .selected
                            .first()
                            .is_some_and(|&i| matches!(self.nodes[i].shape, Shape::Bundle(_)))
                {
                    self.group(boolean)?;
                }
            }
            Ungroup => self.ungroup(),
            Role(hole) => {
                if self.selected.iter().any(|&i| {
                    !matches!(self.nodes[i].shape, Shape::Bundle(_)) && self.nodes[i].hole != hole
                }) {
                    self.checkpoint(self.nodes.clone());
                    for &i in &self.selected {
                        if !matches!(self.nodes[i].shape, Shape::Bundle(_)) {
                            self.nodes[i].hole = hole;
                        }
                    }
                }
            }
            Nudge(axis, n) => {
                if !self.selected.is_empty() {
                    let delta = self.selected.iter().fold(n as f64, |v, &i| {
                        let p = self.nodes[i].pos[axis];
                        if n > 0 {
                            v.min((1000. - p).max(0.))
                        } else {
                            v.max((-1000. - p).min(0.))
                        }
                    });
                    if delta != 0. {
                        self.checkpoint(self.nodes.clone());
                        for &i in &self.selected {
                            self.nodes[i].pos[axis] += delta;
                        }
                    }
                }
            }
            Zoom(plus) => {
                self.camera.zoom =
                    (self.camera.zoom * if plus { 1.2 } else { 1. / 1.2 }).clamp(1., 30.)
            }
            Help => self.show_shortcuts = true,
        }
        Ok(())
    }
    pub(super) fn shortcuts_help(&mut self, ctx: &egui::Context) {
        Window::new(palette::text("help"))
            .open(&mut self.show_shortcuts)
            .resizable(false)
            .show(ctx, |ui| {
                ui.set_max_width(470.);
                ui.label(palette::text("help_intro"));
                ui.separator();
                ui.label(HELP);
            });
        Window::new(palette::text("about"))
            .open(&mut self.show_about)
            .default_width(470.)
            .show(ctx, |ui| {
                ui.heading(concat!("SimpleCAD ", env!("CARGO_PKG_VERSION")));
                ui.label(palette::text("license_scope"));
                let source = concat!(
                    "https://www.nexsys.nl/simplecad/downloads/SimpleCAD-",
                    env!("CARGO_PKG_VERSION"),
                    "-source.zip"
                );
                if ui
                    .button(palette::text("source_download"))
                    .on_hover_text(source)
                    .clicked()
                {
                    ui.ctx().copy_text(source.into());
                }
                ui.collapsing("MPL-2.0", |ui| {
                    ScrollArea::vertical()
                        .id_salt("mpl")
                        .max_height(180.)
                        .show(ui, |ui| {
                            ui.label(include_str!("../LICENSE"));
                        });
                });
                ui.collapsing("CC BY 4.0", |ui| {
                    ScrollArea::vertical()
                        .id_salt("ccby")
                        .max_height(180.)
                        .show(ui, |ui| {
                            ui.label(include_str!("../licenses/CC-BY-4.0.txt"));
                        });
                });
                ui.collapsing(palette::text("text_licenses"), |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(180.)
                        .max_width(480.)
                        .show(ui, |ui| {
                            ui.label(include_str!("../licenses/Hack-Regular.txt"));
                            ui.label(include_str!("../licenses/Ubuntu.txt"));
                            ui.label(include_str!("../licenses/DejaVu.txt"));
                            ui.label(include_str!("../licenses/Typeface-notices.txt"));
                            ui.label(include_str!("../licenses/OFL-1.1.txt"));
                            ui.label(include_str!("../licenses/Apache-2.0.txt"));
                            ui.label(include_str!("../licenses/ttf-parser-MIT.txt"));
                        });
                });
            });
    }
}
