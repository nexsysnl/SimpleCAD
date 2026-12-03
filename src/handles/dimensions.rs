use super::*;

pub(crate) struct Dimensions {
    index: usize,
    original: Object,
    kind: Grip,
    values: Vec<(usize, String)>,
    error: String,
    focus: bool,
}
impl Dimensions {
    pub(super) fn new(index: usize, original: Object, kind: Grip, b: Bounds) -> Self {
        let axes: &[usize] = match kind {
            Grip::Base(0, _) => &[1],
            Grip::Base(_, 0) => &[0],
            Grip::Base(_, _) => &[0, 1],
            Grip::Height | Grip::Lift => &[2],
        };
        let values = axes
            .iter()
            .map(|&a| {
                (
                    a,
                    format!(
                        "{:.4}",
                        if kind == Grip::Lift {
                            b.lo[2]
                        } else {
                            b.size(a)
                        }
                    )
                    .trim_end_matches('0')
                    .trim_end_matches('.')
                    .to_string(),
                )
            })
            .collect();
        Self {
            index,
            original,
            kind,
            values,
            error: String::new(),
            focus: true,
        }
    }
    fn result(&self, b: Bounds) -> Result<Object, String> {
        let mut delta = [0.; 3];
        for (axis, text) in &self.values {
            let v = text
                .trim()
                .replace(',', ".")
                .parse::<f64>()
                .map_err(|_| "Vul een getal in, bijvoorbeeld 12,5.")?;
            let valid = if self.kind == Grip::Lift {
                -1000. ..=1000.
            } else {
                0.1..=1000.
            };
            if !valid.contains(&v) {
                return Err(format!(
                    "Kies een maat van {} tot {} mm.",
                    valid.start(),
                    valid.end()
                ));
            }
            let sign = match self.kind {
                Grip::Base(x, y) => [x, y, 0][*axis],
                _ => 1,
            };
            delta[*axis] = (v - if self.kind == Grip::Lift {
                b.lo[2]
            } else {
                b.size(*axis)
            }) * sign as f64;
        }
        adjust(&self.original, b, self.kind, [delta[0], delta[1]], delta[2])
            .ok_or_else(|| "Een onderdeel wordt te klein of te groot.".into())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_corner_preserves_anchor_and_accepts_comma() {
        let o = Object {
            basis: Default::default(),
            shape: Shape::Box([10.; 3]),
            pos: [0.; 3],
            hole: false,
        };
        let b = Bounds::from_mesh(&o.mesh([0.; 3]).unwrap()).unwrap();
        let mut d = Dimensions::new(0, o, Grip::Base(-1, 1), b);
        d.values[0].1 = "12,5".into();
        d.values[1].1 = "8.25".into();
        let changed = d.result(b).unwrap();
        assert_eq!(changed.shape, Shape::Box([12.5, 8.25, 10.]));
        assert_eq!(changed.pos, [-1.25, -0.875, 0.]);
        d.values[0].1 = "NaN".into();
        assert!(d.result(b).is_err());
    }
}
impl Editor {
    pub(super) fn show_dimensions(
        &mut self,
        ui: &Ui,
        rect: Rect,
        i: usize,
        b: Bounds,
        grips: &[(Grip, Pos2)],
    ) -> bool {
        let Some(mut d) = self.dimensions.take() else {
            return false;
        };
        if d.index != i || self.selection_object() != d.original {
            return false;
        }
        let at = grips.iter().find(|g| g.0 == d.kind).unwrap().1 + vec2(16., 6.);
        let mut ok = false;
        let mut cancel = false;
        let enter = ui.input(|i| i.key_pressed(Key::Enter));
        let escape = ui.input(|i| i.key_pressed(Key::Escape));
        Area::new(Id::new("exacte maat"))
            .order(Order::Foreground)
            .movable(false)
            .constrain_to(rect)
            .fixed_pos(at)
            .show(ui.ctx(), |ui| {
                Frame::popup(ui.style()).show(ui, |ui| {
                    for (j, (axis, value)) in d.values.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(if d.kind == Grip::Lift {
                                "Onderkant"
                            } else {
                                ["Breedte", "Diepte", "Hoogte"][*axis]
                            });
                            let mut field = TextEdit::singleline(value).desired_width(70.).show(ui);
                            if d.focus && j == 0 {
                                use egui::text::{CCursor, CCursorRange};
                                field.response.request_focus();
                                field.state.cursor.set_char_range(Some(CCursorRange::two(
                                    CCursor::new(0),
                                    CCursor::new(value.chars().count()),
                                )));
                                field.state.store(ui.ctx(), field.response.id);
                            }
                            ui.label("mm");
                        });
                    }
                    if !d.error.is_empty() {
                        ui.label(&d.error);
                    }
                    ui.horizontal(|ui| {
                        ok = ui.button("Toepassen").clicked() || enter;
                        cancel = ui.button("Annuleren").clicked() || escape;
                    });
                });
            });
        d.focus = false;
        if cancel {
            return false;
        }
        if ok {
            match d.result(b) {
                Ok(o) => {
                    if o != d.original {
                        self.checkpoint(self.nodes.clone());
                        self.apply_selection(o);
                    }
                    return false;
                }
                Err(e) => d.error = e,
            }
        }
        self.dimensions = Some(d);
        true
    }
}
