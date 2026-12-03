//! Orientation widget. Every action changes the camera, never the document.
use super::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
const STEP: f32 = PI / 8.;
#[derive(Clone, Copy)]
enum Nav {
    Yaw(f32),
    Tilt(f32),
    Roll(f32),
    Iso,
    Home,
    Zoom(f32),
}
impl Camera {
    fn nav_action(&mut self, a: Nav) {
        match a {
            Nav::Yaw(d) => self.angle = (self.angle + d).rem_euclid(TAU),
            Nav::Tilt(d) => self.pitch = (self.pitch + d).clamp(-FRAC_PI_2, FRAC_PI_2),
            Nav::Roll(d) => self.roll = (self.roll + d).rem_euclid(TAU),
            Nav::Iso => {
                self.angle = PI / 4.;
                self.pitch = (1. / 3_f32.sqrt()).asin();
                self.roll = 0.;
            }
            Nav::Home => *self = Self::default(),
            Nav::Zoom(f) => self.zoom = (self.zoom * f).clamp(1., 30.),
        }
    }
    pub(super) fn navigation(&mut self, ui: &Ui, p: &Painter, canvas: &Response) -> bool {
        let rect = canvas.rect;
        let center = rect.right_top() + vec2(-76., 75.);
        let cube = Rect::from_center_size(center, vec2(87., 87.));
        let hover = canvas.hover_pos().or_else(|| canvas.interact_pointer_pos());
        let hit = ui
            .interact(cube, ui.id().with("viewcube"), Sense::click())
            .on_hover_text("Klik op een vlak voor dat aanzicht");
        let cursor = hit.hover_pos().or(hover);
        let mut over = cursor.is_some_and(|p| cube.contains(p));
        let options = Rect::from_center_size(center + vec2(57., -56.), Vec2::splat(22.));
        let menu = ui
            .interact(options, ui.id().with("cube views"), Sense::click())
            .on_hover_text("Kies een standaardaanzicht");
        let opt_hover = menu.hovered() || hover.is_some_and(|pt| options.contains(pt));
        over |= opt_hover;
        p.circle_filled(
            options.center(),
            5.5,
            if opt_hover {
                ui.visuals().selection.stroke.color
            } else {
                ui.visuals().text_color()
            },
        );
        let mut popup = Popup::menu(&menu);
        if opt_hover && canvas.clicked_by(PointerButton::Primary) && !menu.clicked() {
            popup = popup.open_memory(SetOpenCommand::Toggle);
        }
        popup.show(|ui| {
            for (name, angle, pitch) in [
                ("Voor", 0., 0.),
                ("Achter", PI, 0.),
                ("Links", FRAC_PI_2, 0.),
                ("Rechts", -FRAC_PI_2, 0.),
                ("Boven", 0., FRAC_PI_2),
                ("Onder", 0., -FRAC_PI_2),
            ] {
                if ui.button(name).clicked() {
                    self.angle = angle;
                    self.pitch = pitch;
                    self.roll = 0.;
                    ui.close();
                }
            }
        });
        let cam = Camera {
            zoom: 24.,
            pan: Vec2::ZERO,
            ..*self
        };
        let fg = ui.visuals().text_color();
        let accent = ui.visuals().selection.stroke.color;
        for (axis, sign, label, angle, pitch) in [
            (0, -1., "LINKS", FRAC_PI_2, 0.),
            (0, 1., "RECHTS", -FRAC_PI_2, 0.),
            (1, -1., "VOOR", 0., 0.),
            (1, 1., "ACHTER", PI, 0.),
            (2, 1., "BOVEN", 0., FRAC_PI_2),
            (2, -1., "ONDER", 0., -FRAC_PI_2),
        ] {
            let mut n = [0.; 3];
            n[axis] = sign;
            if cam.project(n, center).1 < 0.02 {
                continue;
            }
            let (right, up) = match axis {
                0 => ([0., sign, 0.], [0., 0., 1.]),
                1 => ([-sign, 0., 0.], [0., 0., 1.]),
                _ => ([1., 0., 0.], [0., sign, 0.]),
            };
            let face = [(-1., 1.), (1., 1.), (1., -1.), (-1., -1.)].map(|(x, y)| {
                cam.project(
                    std::array::from_fn(|k| n[k] + right[k] * x + up[k] * y),
                    center,
                )
                .0
            });
            let inside = cursor.is_some_and(|pt| {
                let d = std::array::from_fn::<_, 4, _>(|j| {
                    let a = face[(j + 1) % 4] - face[j];
                    let b = pt - face[j];
                    a.x * b.y - a.y * b.x
                });
                d.iter().all(|&v| v >= 0.) || d.iter().all(|&v| v <= 0.)
            });
            let shade = if ui.visuals().dark_mode {
                53 + axis as u8 * 15
            } else {
                200 + axis as u8 * 20
            };
            p.add(egui::Shape::convex_polygon(
                face.to_vec(),
                if inside {
                    Color32::from_rgb(69, 146, 209)
                } else {
                    Color32::from_gray(shade)
                },
                Stroke::new(1.2, Color32::from_rgb(119, 171, 212)),
            ));
            cam.plane_label(p, center, n, right, up, label, 12., fg);
            if inside && (hit.clicked() || canvas.clicked_by(PointerButton::Primary)) {
                self.angle = angle;
                self.pitch = pitch;
                self.roll = 0.;
            }
        }
        for (j, (offset, action, tip)) in [
            (vec2(-56., 0.), Nav::Yaw(-STEP), "Zwenk naar links"),
            (vec2(56., 0.), Nav::Yaw(STEP), "Zwenk naar rechts"),
            (vec2(0., -56.), Nav::Tilt(STEP), "Kantel naar boven"),
            (vec2(0., 56.), Nav::Tilt(-STEP), "Kantel naar onderen"),
            (vec2(-39., -42.), Nav::Roll(-STEP), "Rol linksom"),
            (vec2(39., -42.), Nav::Roll(STEP), "Rol rechtsom"),
            (vec2(45., 47.), Nav::Iso, "Isometrisch aanzicht"),
            (vec2(51., 83.), Nav::Home, "Beginbeeld"),
            (vec2(51., 116.), Nav::Zoom(1.2), "Zoom in"),
            (vec2(51., 149.), Nav::Zoom(1. / 1.2), "Zoom uit"),
        ]
        .into_iter()
        .enumerate()
        {
            let c = center + offset;
            let r =
                Rect::from_center_size(c, Vec2::splat(if j == 4 || j == 5 { 34. } else { 28. }));
            let b = ui
                .interact(r, ui.id().with(("cube-nav", j)), Sense::click())
                .on_hover_text(tip);
            let inside = b.hovered() || hover.is_some_and(|p| r.contains(p));
            over |= inside;
            let color = if inside { accent } else { fg };
            match j {
                0..=3 => {
                    let dir = offset.normalized();
                    let perp = vec2(-dir.y, dir.x);
                    p.add(egui::Shape::convex_polygon(
                        vec![
                            c + dir * 7.,
                            c - dir * 4. + perp * 8.,
                            c - dir * 4. - perp * 8.,
                        ],
                        color,
                        Stroke::NONE,
                    ));
                }
                4 | 5 => {
                    let s = if j == 4 { -1. } else { 1. };
                    let pts: Vec<_> = (0..=12)
                        .map(|k| {
                            let t = (23. + k as f32 * 3.).to_radians();
                            center + vec2(s * t.sin(), -t.cos()) * 56.
                        })
                        .collect();
                    let end = pts[12];
                    let dir = (end - pts[11]).normalized();
                    let perp = vec2(-dir.y, dir.x);
                    p.add(egui::Shape::line(pts, Stroke::new(3., color)));
                    p.add(egui::Shape::convex_polygon(
                        vec![
                            end + dir * 4.,
                            end - dir * 4. + perp * 5.,
                            end - dir * 4. - perp * 5.,
                        ],
                        color,
                        Stroke::NONE,
                    ));
                }
                _ => {
                    let style = ui.style().interact(&b);
                    p.rect(r, 5., style.bg_fill, style.bg_stroke, StrokeKind::Inside);
                    icons::draw(
                        p,
                        c,
                        [Icon::Cube, Icon::Home, Icon::Plus, Icon::Minus][j - 6],
                        color,
                    );
                }
            }
            if b.clicked() || inside && canvas.clicked_by(PointerButton::Primary) {
                self.nav_action(action);
            }
        }
        over
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rolled_drag_maps_back_to_world() {
        let mut c = Camera::default();
        for pitch in [-1.1, 0.52, FRAC_PI_2] {
            c.pitch = pitch;
            c.nav_action(Nav::Roll(STEP));
            let p = c.project([5., -7., 0.], Pos2::ZERO).0.to_vec2();
            let [x, y] = c.movement(p);
            assert!((x - 5.).abs() < 1e-5 && (y + 7.).abs() < 1e-5);
            if pitch != FRAC_PI_2 {
                let d = c.project([0., 0., 4.], Pos2::ZERO).0.to_vec2();
                assert!((c.height_delta(d) - 4.).abs() < 1e-5);
            }
        }
    }
    #[test]
    fn opposite_rolls_restore_image() {
        let mut c = Camera::default();
        let before = c.project([1., 2., 3.], Pos2::ZERO).0;
        c.nav_action(Nav::Roll(STEP));
        c.nav_action(Nav::Roll(-STEP));
        assert!(before.distance(c.project([1., 2., 3.], Pos2::ZERO).0) < 1e-4);
        c.pitch = 0.;
        assert!(c.movement(vec2(2., 3.)).iter().all(|v| v.is_finite()));
    }
}
