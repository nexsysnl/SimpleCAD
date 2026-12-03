use super::*;
use std::f32::consts::{PI, TAU};

pub(crate) struct RotationDrag {
    pub(crate) before: Snapshot,
    axis: usize,
    pivot: [f64; 3],
    center: Pos2,
    last: f32,
    total: f32,
    sign: f32,
    radius: f32,
}
fn angle(v: Vec2) -> f32 {
    v.y.atan2(v.x)
}
fn delta(a: f32, b: f32) -> f32 {
    (b - a + PI).rem_euclid(TAU) - PI
}
fn radial(a: f32) -> Vec2 {
    vec2(a.cos(), a.sin())
}
fn arc(p: &Painter, c: Pos2, r: f32, mid: f32, color: Color32) {
    let c = c + radial(mid) * (r - 16.);
    let r = 16.;
    let half = 0.87;
    let points = (0..=10)
        .map(|i| c + radial(mid + half * (i as f32 / 5. - 1.)) * r)
        .collect::<Vec<_>>();
    for (width, ink) in [(5., Color32::WHITE), (2.8, color)] {
        p.add(egui::Shape::line(points.clone(), Stroke::new(width, ink)));
        for sign in [-1., 1.] {
            let n = radial(mid + half * sign);
            let tip = c + n * r;
            let tail = tip - vec2(-n.y, n.x) * sign * 6.;
            p.add(egui::Shape::line(
                vec![tail + n * 4., tip, tail - n * 4.],
                Stroke::new(width, ink),
            ));
        }
    }
}
impl Editor {
    pub(super) fn rotation_grips(
        &mut self,
        ui: &Ui,
        p: &Painter,
        r: &Response,
        origin: Pos2,
        b: Bounds,
    ) -> bool {
        let pivot = std::array::from_fn(|k| (b.lo[k] + b.hi[k]) * 0.5);
        let center = self.camera.project(pivot, origin).0;
        let mut corners = Vec::new();
        for x in [-1, 1] {
            for y in [-1, 1] {
                for top in [false, true] {
                    corners.push(self.camera.project(b.point(x, y, top), origin).0 - center);
                }
            }
        }
        let mut hit = false;
        for (axis, mid) in [-2.7_f32, -0.45, 1.25].into_iter().enumerate() {
            let n = radial(mid);
            let radius = corners.iter().map(|v| v.dot(n)).fold(15., f32::max)
                + if axis == 2 { 46. } else { 27. };
            let at = center + n * radius;
            let over = |pos: Pos2| pos.distance(at) < 17.;
            let hover = r.hover_pos().is_some_and(over);
            hit |= hover;
            if self.rotation_drag.is_none()
                && r.drag_started_by(PointerButton::Primary)
                && let Some(pos) = ui.input(|i| i.pointer.press_origin()).filter(|p| over(*p))
            {
                let mut unit = [0.; 3];
                unit[axis] = 1.;
                let depth = self.camera.project(unit, origin).1;
                self.rotation_drag = Some(RotationDrag {
                    before: self.snapshot(),
                    axis,
                    pivot,
                    center,
                    radius,
                    last: angle(pos - center),
                    total: 0.,
                    sign: if depth < 0. { 1. } else { -1. },
                });
            }
            if self.rotation_drag.is_none() {
                let ink = if hover {
                    Color32::from_rgb(242, 118, 45)
                } else {
                    Color32::from_rgb(36, 118, 231)
                };
                arc(p, center, radius, mid, ink);
                p.text(
                    at + n * 11.,
                    Align2::CENTER_CENTER,
                    ["X", "Y", "Z"][axis],
                    FontId::proportional(12.),
                    ui.visuals().strong_text_color(),
                );
                if hover {
                    ui.ctx().set_cursor_icon(CursorIcon::Grab);
                }
            }
        }
        if let Some(d) = &mut self.rotation_drag {
            let mut display = 0.;
            if let Some(pos) = ui.input(|i| i.pointer.latest_pos()) {
                let v = pos - d.center;
                if v.length() > 4. {
                    let a = angle(v);
                    d.total += delta(d.last, a);
                    d.last = a;
                }
                let raw = d.total.to_degrees() * d.sign;
                let mods = ui.input(|i| i.modifiers);
                let step = if mods.shift { 45. } else { 5. };
                display = if mods.ctrl {
                    raw
                } else {
                    (raw / step).round() * step
                };
                for &i in &d.before.selected {
                    let mut o = d.before.nodes[i].clone();
                    if display != 0. {
                        o.rotate(d.axis, display as f64, d.pivot);
                    }
                    self.nodes[i] = o;
                }
            }
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            let ink = Color32::from_rgb(30, 126, 242);
            p.circle_stroke(d.center, d.radius, Stroke::new(1., ink));
            arc(p, d.center, d.radius, d.last, ink);
            p.text(
                d.center + vec2(0., -16.),
                Align2::CENTER_BOTTOM,
                format!("{} {:+.1}°", ["X", "Y", "Z"][d.axis], display),
                FontId::proportional(17.),
                ui.visuals().strong_text_color(),
            );
            if !ui.input(|i| i.pointer.primary_down()) {
                let d = self.rotation_drag.take().unwrap();
                if self.nodes != d.before.nodes {
                    self.record(d.before);
                }
            }
            return true;
        }
        hit && r.clicked_by(PointerButton::Primary)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crosses_seam_without_jump() {
        assert!(
            (delta(179_f32.to_radians(), (-179_f32).to_radians()).to_degrees() - 2.).abs() < 1e-4
        );
    }
}
