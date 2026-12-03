use super::*;
pub(crate) mod hole_preview;
mod navigation;
mod plane_text;
mod workplane;
pub struct Camera {
    pub angle: f32,
    pub zoom: f32,
    pitch: f32,
    roll: f32,
    pan: Vec2,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            angle: 0.55,
            zoom: 4.2,
            pitch: 0.6_f32.asin(),
            roll: 0.,
            pan: Vec2::ZERO,
        }
    }
}
impl Camera {
    fn screen_rotate(&self, v: Vec2, inverse: bool) -> Vec2 {
        let (s, c) = (if inverse { -self.roll } else { self.roll }).sin_cos();
        vec2(c * v.x - s * v.y, s * v.x + c * v.y)
    }
    pub(super) fn up(&self) -> Vec2 {
        self.screen_rotate(vec2(0., -1.), false)
    }
    pub(super) fn height_delta(&self, d: Vec2) -> f64 {
        let scale = self.pitch.cos() * self.zoom;
        if scale.abs() < 0.001 {
            d.dot(self.up()) as f64 / self.zoom as f64
        } else {
            (d.dot(self.up()) / scale) as f64
        }
    }
    pub(super) fn project(&self, p: [f64; 3], origin: Pos2) -> (Pos2, f32) {
        let [x, y, z] = p.map(|n| n as f32);
        let (s, c) = self.angle.sin_cos();
        let back = x * s + y * c;
        (
            origin
                + self.screen_rotate(
                    vec2(
                        x * c - y * s,
                        -self.pitch.sin() * back - self.pitch.cos() * z,
                    ),
                    false,
                ) * self.zoom,
            self.pitch.sin() * z - self.pitch.cos() * back,
        )
    }
    pub(super) fn movement(&self, d: Vec2) -> [f64; 2] {
        let (s, c) = self.angle.sin_cos();
        let d = self.screen_rotate(d, true);
        let a = d.x / self.zoom;
        // Edge-on plane: only the visible horizontal direction is recoverable.
        let b = if self.pitch.sin().abs() < 0.001 {
            0.
        } else {
            -d.y / (self.pitch.sin() * self.zoom)
        };
        [(a * c + b * s) as f64, (-a * s + b * c) as f64]
    }
}
impl Editor {
    pub fn canvas(&mut self, ui: &mut Ui) {
        let (r, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
        let rect = r.rect;
        let base = rect.center() + vec2(0., rect.height() * 0.08);
        if r.dragged_by(PointerButton::Middle) {
            self.camera.pan += r.drag_delta();
        }
        if r.dragged_by(PointerButton::Secondary) {
            let d = self.camera.screen_rotate(r.drag_delta(), true);
            self.camera.angle += d.x * 0.009;
            self.camera.pitch = (self.camera.pitch + d.y * 0.008)
                .clamp(-std::f32::consts::FRAC_PI_2, std::f32::consts::FRAC_PI_2);
        }
        if let Some(mouse) = r.hover_pos() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll != 0. {
                let old = self.camera.zoom;
                self.camera.zoom = (old * (scroll * 0.004).exp()).clamp(1., 30.);
                self.camera.pan += (mouse - base - self.camera.pan) * (1. - self.camera.zoom / old);
            }
        }
        let origin = base + self.camera.pan;
        let colors = appearance::colors(ui.visuals().dark_mode);
        painter.rect_filled(rect, 6., colors.background);
        let h = workplane::HALF;
        let projected_bed = [[-h, -h, 0.], [h, -h, 0.], [h, h, 0.], [-h, h, 0.]]
            .map(|p| self.camera.project(p, origin));
        let corners = projected_bed.map(|v| v.0);
        let bed = surface::Bed::projected([projected_bed[0], projected_bed[1], projected_bed[3]]);
        if self.camera.pitch.sin().abs() > 0.001 {
            painter.add(egui::Shape::convex_polygon(
                if self.camera.pitch < 0. {
                    corners.into_iter().rev().collect()
                } else {
                    corners.to_vec()
                },
                colors.plane,
                Stroke::new(1.3, colors.border),
            ));
        }
        let shadow_slot = painter.add(egui::Shape::Noop);
        let mut shadow = egui::Mesh::default();
        let shadow_color =
            colors
                .plane
                .blend(Color32::from_black_alpha(if ui.visuals().dark_mode {
                    66
                } else {
                    40
                }));
        for i in -12..=12 {
            let k = i as f64 * 5.;
            for (a, b) in [([k, -60., 0.], [k, 60., 0.]), ([-60., k, 0.], [60., k, 0.])] {
                painter.line_segment(
                    [
                        self.camera.project(a, origin).0,
                        self.camera.project(b, origin).0,
                    ],
                    Stroke::new(if i == 0 { 1.8 } else { 0.7 }, colors.grid),
                );
            }
        }
        let step = if self.camera.zoom < 3. { 40 } else { 20 };
        for tick in (-60_i32..=60).filter(|n| n % step == 0) {
            let k = tick as f64;
            let side = if self.camera.pitch < 0. { -1. } else { 1. };
            for (at, right, up) in [
                ([k, -64., 0.], [1., 0., 0.], [0., side, 0.]),
                ([-64., k, 0.], [0., 1., 0.], [-side, 0., 0.]),
            ] {
                self.camera.plane_label(
                    &painter,
                    origin,
                    at,
                    right,
                    up,
                    &tick.to_string(),
                    self.camera.zoom * 3.5,
                    colors.text,
                );
            }
        }
        self.camera.plane_label(
            &painter,
            origin,
            [-45., -56., 0.],
            [1., 0., 0.],
            [0., if self.camera.pitch < 0. { -1. } else { 1. }, 0.],
            "Werkvlak · mm",
            self.camera.zoom * 4.,
            colors.text,
        );
        let pointer = ui
            .input(|i| i.pointer.hover_pos())
            .filter(|p| rect.contains(*p));
        let ghost = self.placing.as_ref().and_then(|(o, _)| {
            let xy = self.camera.movement(pointer? - origin);
            let mut obj = o.clone();
            obj.pos = [
                xy[0].round().clamp(-1000., 1000.),
                xy[1].round().clamp(-1000., 1000.),
                0.,
            ];
            Some(obj)
        });
        let count = self.nodes.len() + usize::from(ghost.is_some());
        let mut dirty = self.cache.len() != count || self.preview.active == self.preview.disabled;
        self.cache.truncate(count);
        let mut faces = Vec::new();
        for (i, o) in self.nodes.iter().chain(ghost.iter()).enumerate() {
            if self.cache.get(i).is_none_or(|(key, _)| key != o) {
                dirty = true;
                let entry = (o.clone(), o.meshes());
                if i == self.cache.len() {
                    self.cache.push(entry)
                } else {
                    self.cache[i] = entry;
                }
            }
        }
        if dirty {
            self.preview.rebuild(&self.cache);
        }
        for (i, o) in self.nodes.iter().chain(ghost.iter()).enumerate() {
            let pieces = match &self.cache[i].1 {
                Ok(m) => m,
                Err(err) => {
                    self.message = err.clone();
                    continue;
                }
            };
            for (j, (hole, original)) in pieces.iter().enumerate() {
                let m = self.preview.cuts.get(&(i, j)).unwrap_or(original);
                if !hole && self.camera.pitch > 0.001 {
                    workplane::add_shadow(&mut shadow, m, &self.camera, origin, shadow_color);
                }
                let projected: Vec<_> =
                    m.ps.iter()
                        .map(|v| self.camera.project(v.to_array(), origin))
                        .collect();
                for (j, h) in m.hs.chunks_exact(3).enumerate() {
                    let pts = [
                        projected[h[0].tail],
                        projected[h[1].tail],
                        projected[h[2].tail],
                    ];
                    let t = pts.map(|p| p.0);
                    let u = t[1] - t[0];
                    let v = t[2] - t[0];
                    if u.x * v.y - u.y * v.x >= -0.00001 {
                        continue;
                    }
                    let n = m.fns[j];
                    let light = (0.68 + 0.24 * n.z - 0.14 * n.y + 0.08 * n.x) as f32;
                    let base = if i == self.nodes.len() {
                        [106., 213., 145.]
                    } else if *hole {
                        [125., 120., 151.]
                    } else {
                        appearance::material(&o.shape)
                    };
                    let [a, b, c] = base.map(|v| (v * light) as u8);
                    faces.push(surface::Face {
                        points: pts,
                        object: i,
                        color: if *hole {
                            Color32::from_rgba_unmultiplied(a, b, c, 82)
                        } else {
                            Color32::from_rgb(a, b, c)
                        },
                    });
                }
            }
        }
        if !shadow.indices.is_empty() {
            painter.set(shadow_slot, egui::Shape::mesh(shadow));
        }
        self.surface
            .paint(faces, &painter, rect, bed, &self.selected);
        let on_nav = self.camera.navigation(ui, &painter, &r);
        if on_nav
            && ui.input(|i| i.pointer.any_released())
            && self.drag.is_none()
            && self.grip_drag.is_none()
            && self.rotation_drag.is_none()
            && self.marquee.is_none()
        {
            if self.placing.as_ref().is_some_and(|(_, d)| *d)
                && ui.input(|i| i.pointer.button_released(PointerButton::Primary))
            {
                self.placing = None;
            }
            return;
        }
        if let Some((_, dragging)) = self.placing.as_ref() {
            let drop = *dragging && ui.input(|i| i.pointer.button_released(PointerButton::Primary));
            painter.text(
                rect.center_top() + vec2(0., 8.),
                Align2::CENTER_TOP,
                palette::text("place"),
                FontId::proportional(14.),
                colors.text,
            );
            if drop || r.clicked_by(PointerButton::Primary) {
                self.placing = None;
                if let Some(o) = ghost {
                    self.add(o.shape);
                    let last = self.nodes.last_mut().unwrap();
                    last.pos = o.pos;
                    last.hole = o.hole;
                }
                ui.ctx().request_repaint();
            }
            return;
        }
        if self.grips(ui, &painter, &r, origin) {
            return;
        }
        let pick = |p: Pos2| self.surface.pick(p);
        if r.clicked()
            && let Some(p) = r.interact_pointer_pos()
        {
            let multi = ui.input(|i| i.modifiers.shift);
            if !multi {
                self.selected.clear();
            }
            if let Some(i) = pick(p)
                && !self.selected.insert(i)
            {
                self.selected.remove(&i);
            }
        }
        if r.drag_started_by(PointerButton::Primary)
            && let Some(start) = ui.input(|i| i.pointer.press_origin())
        {
            if let Some(i) = pick(start) {
                let before = self.snapshot();
                if !self.selected.contains(&i) {
                    if !ui.input(|i| i.modifiers.shift) {
                        self.selected.clear();
                    }
                    self.selected.insert(i);
                }
                self.drag = Some((before, Vec2::ZERO));
            } else {
                let keep = if ui.input(|i| i.modifiers.shift) {
                    self.selected.clone()
                } else {
                    BTreeSet::new()
                };
                self.marquee = Some((start, keep, self.selected.clone()));
                self.dimensions = None;
            }
        }
        if let Some((start, keep, _)) = &self.marquee {
            if let Some(end) = r.interact_pointer_pos() {
                let area = Rect::from_two_pos(*start, end).intersect(rect);
                self.selected = keep.clone();
                self.surface.select_rect(area, &mut self.selected);
                painter.rect(
                    area,
                    0.,
                    Color32::from_rgba_unmultiplied(36, 145, 230, 32),
                    Stroke::new(1.5, Color32::from_rgb(28, 108, 205)),
                    StrokeKind::Inside,
                );
            }
            if r.drag_stopped() || !ui.input(|i| i.pointer.primary_down()) {
                self.marquee = None;
            }
            ui.ctx().request_repaint();
        }
        if r.dragged_by(PointerButton::Primary)
            && let Some((before, sum)) = &mut self.drag
        {
            *sum += r.drag_delta();
            let delta = self.camera.movement(*sum);
            for &i in &self.selected {
                for (axis, d) in delta.iter().enumerate() {
                    self.nodes[i].pos[axis] =
                        (before.nodes[i].pos[axis] + d.round()).clamp(-1000., 1000.);
                }
            }
        }
        if r.drag_stopped()
            && let Some((before, _)) = self.drag.take()
            && before.nodes != self.nodes
        {
            self.record(before);
        }
    }
}
