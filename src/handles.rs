use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Grip {
    Base(i8, i8),
    Height,
    Lift,
}
mod dimensions;
pub(super) mod rotation;
pub(super) use dimensions::Dimensions;
#[derive(Clone, Copy)]
pub(super) struct Bounds {
    lo: [f64; 3],
    hi: [f64; 3],
}
impl Bounds {
    fn from_mesh(m: &Manifold) -> Option<Self> {
        let first = m.ps.first()?.to_array();
        let mut b = Self {
            lo: first,
            hi: first,
        };
        for pt in &m.ps {
            for (i, v) in pt.to_array().into_iter().enumerate() {
                b.lo[i] = b.lo[i].min(v);
                b.hi[i] = b.hi[i].max(v);
            }
        }
        Some(b)
    }
    pub(super) fn size(self, i: usize) -> f64 {
        self.hi[i] - self.lo[i]
    }
    fn point(self, x: i8, y: i8, top: bool) -> [f64; 3] {
        [
            self.lo[0] + (x + 1) as f64 * self.size(0) / 2.,
            self.lo[1] + (y + 1) as f64 * self.size(1) / 2.,
            if top { self.hi[2] } else { self.lo[2] },
        ]
    }
}
// Camera angles can project two dimension anchors to nearly the same pixel.
// Keep each badge near its anchor, but slide it vertically if labels collide.
fn badge_rect(anchor: Pos2, size: Vec2, canvas: Rect, placed: &[Rect]) -> Rect {
    let lo = canvas.min + size * 0.5;
    let hi = (canvas.max - size * 0.5).max(lo);
    let center = Rect::from_min_max(lo, hi).clamp(anchor);
    let preferred = Rect::from_center_size(center, size);
    std::iter::once(center.y)
        .chain(
            placed
                .iter()
                .flat_map(|r| [r.top() - 4. - size.y * 0.5, r.bottom() + 4. + size.y * 0.5]),
        )
        .map(|y| Rect::from_center_size(pos2(center.x, y.clamp(lo.y, hi.y)), size))
        .filter(|r| !placed.iter().any(|other| r.intersects(*other)))
        .min_by(|a, b| {
            (a.center().y - center.y)
                .abs()
                .total_cmp(&(b.center().y - center.y).abs())
        })
        .unwrap_or(preferred)
}
/// A composite's stored translation is relative to its operands, not a point
/// on the actual result. Edit the measured world anchor without rebasing the
/// subtree (legacy projects can have arbitrary local operand coordinates).
pub(super) fn edit_world_position(
    node: &mut Object,
    bounds: Option<Bounds>,
    edit: impl FnOnce(&mut [f64; 3]),
) {
    if !matches!(node.shape, Shape::Bundle(_) | Shape::Group(_)) {
        edit(&mut node.pos);
        return;
    }
    let Some(b) = bounds else { return };
    let anchor = b.point(0, 0, false);
    let mut target = anchor;
    edit(&mut target);
    for axis in 0..3 {
        if target[axis] != anchor[axis] {
            node.pos[axis] += target[axis] - anchor[axis];
        }
    }
}
pub(super) struct Drag {
    pub(super) before: Scene,
    original: Object,
    indices: BTreeSet<usize>,
    kind: Grip,
    bounds: Bounds,
    start: Pos2,
}
// Transform the whole CSG subtree, including subtractive children. Child
// positions are offsets, so only the root receives the anchor translation.
fn scale(node: &mut Object, f: [f64; 3]) {
    match &mut node.shape {
        Shape::Group(children) | Shape::Bundle(children) => {
            for o in children {
                for (p, k) in o.pos.iter_mut().zip(f) {
                    *p *= k;
                }
                scale(o, f);
            }
        }
        Shape::Detailed(primitives::detail::Profile::RoundedBox, _, _)
            if f[0] != f[1] || f[1] != f[2] =>
        {
            for col in &mut node.basis.0 {
                for i in 0..3 {
                    col[i] *= f[i];
                }
            }
        }
        Shape::Detailed(_, size, _)
        | Shape::Text(_, size, _)
        | Shape::Box(size)
        | Shape::Cylinder(size)
        | Shape::Primitive(_, size) => {
            if node.basis != Default::default() {
                for col in &mut node.basis.0 {
                    for i in 0..3 {
                        col[i] *= f[i];
                    }
                }
                return;
            }
            for (v, k) in size.iter_mut().zip(f) {
                let value = *v * k;
                *v = if (value - value.clamp(0.1, 1000.)).abs() < 1e-10 {
                    value.clamp(0.1, 1000.)
                } else {
                    value
                };
            }
        }
    }
}
/// Resize about the minimum world-space corner, retaining all operands.
pub(super) fn resize_group(node: &Object, b: Bounds, target: [f64; 3]) -> Result<Object, String> {
    if target.iter().any(|n| !(0.1..=1000.).contains(n)) {
        return Err(palette::text("group_size_error").into());
    }
    let f = std::array::from_fn(|i| target[i] / b.size(i));
    let mut changed = node.clone();
    for i in 0..3 {
        changed.pos[i] = b.lo[i] + (node.pos[i] - b.lo[i]) * f[i];
    }
    scale(&mut changed, f);
    if !valid_size(&changed) || f.iter().any(|v| !v.is_finite() || *v <= 0.) {
        return Err(palette::text("group_size_error").into());
    }
    changed.meshes()?;
    Ok(changed)
}
fn valid_size(node: &Object) -> bool {
    match &node.shape {
        Shape::Group(children) | Shape::Bundle(children) => children.iter().all(valid_size),
        Shape::Detailed(_, d, _)
        | Shape::Text(_, d, _)
        | Shape::Box(d)
        | Shape::Cylinder(d)
        | Shape::Primitive(_, d) => d.iter().all(|v| (0.1..=1000.).contains(v)),
    }
}
fn adjust(original: &Object, b: Bounds, kind: Grip, xy: [f64; 2], dz: f64) -> Option<Object> {
    let mut o = original.clone();
    if kind == Grip::Lift {
        o.pos[2] = (o.pos[2] + dz).clamp(-1000., 1000.);
        return Some(o);
    }
    let axes = match kind {
        Grip::Base(x, y) => [x, y, 0],
        Grip::Height => [0, 0, 1],
        Grip::Lift => unreachable!(),
    };
    let mut f = [1.; 3];
    for (i, delta) in [xy[0], xy[1], dz].into_iter().enumerate() {
        if axes[i] == 0 {
            continue;
        }
        let len = b.size(i);
        if len <= 0. {
            return None;
        }
        let new = (len + delta * axes[i] as f64).clamp(0.1, 1000.);
        f[i] = new / len;
        let anchor = if axes[i] > 0 { b.lo[i] } else { b.hi[i] };
        o.pos[i] = anchor + (original.pos[i] - anchor) * f[i];
    }
    scale(&mut o, f);
    valid_size(&o).then_some(o)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn three_dimension_badges_stay_separate_at_canvas_edge() {
        let canvas = Rect::from_min_size(Pos2::ZERO, vec2(320., 240.));
        for anchor in [Pos2::ZERO, canvas.center(), canvas.max] {
            let mut placed = vec![];
            for width in [84., 77., 91.] {
                let rect = badge_rect(anchor, vec2(width, 22.), canvas, &placed);
                assert!(canvas.contains_rect(rect));
                assert!(!placed.iter().any(|r| r.intersects(rect)));
                placed.push(rect);
            }
        }
    }
    #[test]
    fn inspector_size_scales_bundle_and_cut_result() {
        for boolean in [false, true] {
            let mut e = Editor::default();
            e.add(Shape::Box([10., 6., 4.]));
            e.add(Shape::Box([6., 9., 7.]));
            e.nodes[1].hole = boolean;
            e.nodes[1].pos = [5., 0., -1.];
            e.selected = BTreeSet::from([0, 1]);
            e.group(boolean).unwrap();
            let original = e.nodes.clone();
            e.cache = e.nodes.iter().map(|o| (o.clone(), o.meshes())).collect();
            let b = e.selection_bounds().unwrap();
            assert!((b.size(0) - if boolean { 7. } else { 13. }).abs() < 1e-8);
            let target = [19., 12., 8.];
            e.nodes[0] = resize_group(&e.nodes[0], b, target).unwrap();
            e.checkpoint(original.clone());
            e.cache = e.nodes.iter().map(|o| (o.clone(), o.meshes())).collect();
            let after = e.selection_bounds().unwrap();
            for k in 0..3 {
                assert!((after.lo[k] - b.lo[k]).abs() < 1e-8);
                assert!((after.size(k) - target[k]).abs() < 1e-8);
            }
            e.step_history(false);
            assert_eq!(e.nodes, original);
        }
    }
    #[test]
    fn world_position_for_off_center_bundle_and_asymmetric_cut() {
        for cut in [false, true] {
            let mut e = Editor::default();
            e.add(Shape::Box([20., 12., 8.]));
            e.nodes[0].pos = [40., -16., 5.];
            e.add(Shape::Box([12., 20., 16.]));
            e.nodes[1].pos = [50., -16., 2.];
            e.nodes[1].hole = cut;
            e.selected = BTreeSet::from([0, 1]);
            e.group(cut).unwrap();
            let refresh = |e: &mut Editor| {
                e.cache = e.nodes.iter().map(|o| (o.clone(), o.meshes())).collect();
                e.selection_bounds().unwrap()
            };
            let b = refresh(&mut e);
            let original = e.nodes.clone();
            let expected = if cut {
                [37., -16., 5.]
            } else {
                [43., -16., 2.]
            };
            edit_world_position(&mut e.nodes[0], Some(b), |p| assert_eq!(*p, expected));
            assert_eq!(original, e.nodes);
            edit_world_position(&mut e.nodes[0], Some(b), |p| *p = [0., 0., 3.]);
            assert_eq!(refresh(&mut e).point(0, 0, false), [0., 0., 3.]);
            let changed = e.nodes.clone();
            e.checkpoint(original.clone());
            e.step_history(false);
            assert_eq!(original, e.nodes);
            e.step_history(true);
            assert_eq!(changed, e.nodes);
            let saved = serde_json::to_vec(&changed).unwrap();
            e.nodes = serde_json::from_slice(&saved).unwrap();
            assert_eq!(refresh(&mut e).point(0, 0, false), [0., 0., 3.]);
            e.ungroup();
            assert_eq!(e.nodes[0].pos, [40. - expected[0], 0., 8. - expected[2]]);
            assert_eq!(e.nodes[1].pos, [50. - expected[0], 0., 5. - expected[2]]);
        }
    }
    #[test]
    fn rotate_selection_center_and_undo() {
        let mut e = Editor::default();
        for x in [-10., 10.] {
            e.add(Shape::Box([6., 4., 2.]));
            e.nodes.last_mut().unwrap().pos[0] = x;
        }
        let original = e.nodes.clone();
        e.selected = BTreeSet::from([0, 1]);
        e.cache = e.nodes.iter().map(|o| (o.clone(), o.meshes())).collect();
        e.rotate_selection(2, 90.);
        for (i, o) in e.nodes.iter().enumerate() {
            let b = Bounds::from_mesh(&o.mesh([0.; 3]).unwrap()).unwrap();
            assert!((b.size(0) - 4.).abs() < 1e-8);
            assert!((o.pos[1] - original[i].pos[0]).abs() < 1e-8);
        }
        assert_eq!(e.nodes.len(), 2);
        e.step_history(false);
        assert_eq!(e.nodes, original);
    }
    #[test]
    fn multi_resize_without_grouping() {
        let mut e = Editor::default();
        for x in [0., 20., 80.] {
            e.add(Shape::Box([10.; 3]));
            e.nodes.last_mut().unwrap().pos[0] = x;
        }
        e.selected = BTreeSet::from([0, 1]);
        let b = Bounds {
            lo: [-5., -5., 0.],
            hi: [25., 5., 10.],
        };
        let changed = adjust(&e.selection_object(), b, Grip::Base(1, 0), [30., 0.], 0.).unwrap();
        e.apply_selection(changed);
        assert_eq!(e.nodes[0].pos[0], 5.);
        assert_eq!(e.nodes[1].pos[0], 45.);
        assert_eq!(e.nodes[1].shape, Shape::Box([20., 10., 10.]));
        assert_eq!(e.nodes[2].pos[0], 80.);
        assert_eq!(e.nodes.len(), 3);
    }
    #[test]
    fn resize_group_about_opposite_corner() {
        let nodes: Scene =
            serde_json::from_str(include_str!("../voorbeelden/Blok met gat.scadje")).unwrap();
        let o = &nodes[0];
        let b = Bounds::from_mesh(&o.mesh([0.; 3]).unwrap()).unwrap();
        let changed = adjust(o, b, Grip::Base(-1, 1), [-6., 4.], 0.).unwrap();
        let mesh = changed.mesh([0.; 3]).unwrap();
        let resized = Bounds::from_mesh(&mesh).unwrap();
        assert!(mesh.is_manifold());
        assert_eq!(resized.lo, [-18., -10., 0.]);
        assert_eq!(resized.hi, [12., 14., 8.]);
    }
    #[test]
    fn lift_and_height_are_independent() {
        let o = Object {
            basis: Default::default(),
            shape: Shape::Cylinder([10., 10., 14.]),
            pos: [2., 3., 4.],
            hole: true,
        };
        let b = Bounds::from_mesh(&o.mesh([0.; 3]).unwrap()).unwrap();
        let lifted = adjust(&o, b, Grip::Lift, [0.; 2], 5.).unwrap();
        assert_eq!(lifted.pos, [2., 3., 9.]);
        assert_eq!(lifted.shape, o.shape);
        let taller = adjust(&o, b, Grip::Height, [0.; 2], 7.).unwrap();
        assert_eq!(taller.pos, o.pos);
        assert_eq!(taller.shape, Shape::Cylinder([10., 10., 21.]));
    }
}
impl Editor {
    pub(super) fn selection_bounds(&self) -> Option<Bounds> {
        self.selected
            .iter()
            .filter_map(|&j| {
                let (key, meshes) = self.cache.get(j)?;
                if self.nodes.get(j) != Some(key) {
                    return None;
                }
                meshes.as_ref().ok()
            })
            .flatten()
            .filter_map(|(_, m)| Bounds::from_mesh(m))
            .reduce(|a, b| Bounds {
                lo: std::array::from_fn(|k| a.lo[k].min(b.lo[k])),
                hi: std::array::from_fn(|k| a.hi[k].max(b.hi[k])),
            })
    }
    pub(super) fn selection_center(&self) -> Option<[f64; 3]> {
        self.selection_bounds()
            .map(|b| std::array::from_fn(|k| (b.lo[k] + b.hi[k]) * 0.5))
    }
    pub(super) fn rotate_selection(&mut self, axis: usize, deg: f64) {
        let Some(center) = self.selection_center() else {
            return;
        };
        let before = self.nodes.clone();
        for &i in &self.selected {
            self.nodes[i].rotate(axis, deg, center);
        }
        if self.nodes != before {
            self.checkpoint(before);
        }
    }
    fn selection_object(&self) -> Object {
        Object {
            basis: Default::default(),
            pos: [0.; 3],
            hole: false,
            shape: Shape::Bundle(
                self.selected
                    .iter()
                    .map(|&i| self.nodes[i].clone())
                    .collect(),
            ),
        }
    }
    fn apply_selection(&mut self, wrapper: Object) {
        let Shape::Bundle(children) = wrapper.shape else {
            unreachable!()
        };
        for (&i, mut child) in self.selected.iter().zip(children) {
            for k in 0..3 {
                child.pos[k] += wrapper.pos[k];
            }
            self.nodes[i] = child;
        }
    }
    pub(super) fn grips(&mut self, ui: &Ui, p: &Painter, r: &Response, origin: Pos2) -> bool {
        if self.selected.is_empty() || self.marquee.is_some() {
            self.grip_drag = None;
            self.dimensions = None;
            return false;
        }
        let i = *self.selected.first().unwrap();
        let Some(b) = self.selection_bounds() else {
            self.grip_drag = None;
            return false;
        };
        if self.grip_drag.is_none()
            && self.drag.is_none()
            && self.dimensions.is_none()
            && self.rotation_grips(ui, p, r, origin, b)
        {
            return true;
        }
        let base = |x, y| self.camera.project(b.point(x, y, false), origin).0;
        let top = self.camera.project(b.point(0, 0, true), origin).0;
        let corners = [base(-1, -1), base(1, -1), base(1, 1), base(-1, 1)];
        let ink = Color32::from_rgb(32, 151, 201);
        if self.drag.is_none() && self.grip_drag.is_none() && self.dimensions.is_none() {
            let mut placed = Vec::with_capacity(3);
            for (axis, (label, at)) in [
                ('X', base(0, -1) + vec2(0., 23.)),
                ('Y', base(-1, 0) - vec2(58., 0.)),
                ('Z', top + vec2(61., -3.)),
            ]
            .into_iter()
            .enumerate()
            {
                let text = format!("{label}: {:.2} mm", b.size(axis));
                let g = p.layout_no_wrap(text, FontId::proportional(12.), Color32::WHITE);
                let box_ = badge_rect(at, g.size() + vec2(10., 6.), r.rect, &placed);
                placed.push(box_);
                p.rect(
                    box_,
                    4.,
                    Color32::from_rgb(41, 53, 67),
                    Stroke::new(1., Color32::from_gray(160)),
                    StrokeKind::Inside,
                );
                p.galley(box_.min + vec2(5., 3.), g, Color32::WHITE);
            }
        }
        for j in 0..4 {
            p.line_segment([corners[j], corners[(j + 1) % 4]], Stroke::new(1., ink));
        }
        let mut grips = Vec::new();
        for x in -1..=1 {
            for y in -1..=1 {
                if x != 0 || y != 0 {
                    grips.push((Grip::Base(x, y), base(x, y)));
                }
            }
        }
        let up = self.camera.up();
        let clearance = corners
            .iter()
            .map(|pt| (*pt - base(0, 0)).dot(up))
            .fold(0., f32::max);
        let lift = top + up * (clearance + 22.);
        grips.extend([(Grip::Height, top), (Grip::Lift, lift)]);
        p.line_segment([top, lift], Stroke::new(1., ink));
        let hit = |pos: Pos2| {
            grips
                .iter()
                .map(|(k, c)| (*k, c.distance(pos)))
                .filter(|(_, d)| *d < 9.)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|v| v.0)
        };
        let hover = r.hover_pos().and_then(hit);
        if r.clicked_by(PointerButton::Primary)
            && let Some(kind) = hover
        {
            self.dimensions = Some(Dimensions::new(i, self.selection_object(), kind, b));
        }
        if r.drag_started_by(PointerButton::Primary)
            && let Some(start) = ui.input(|inp| inp.pointer.press_origin())
            && let Some(kind) = hit(start)
        {
            self.dimensions = None;
            self.grip_drag = Some(Drag {
                before: self.nodes.clone(),
                indices: self.selected.clone(),
                original: self.selection_object(),
                kind,
                bounds: b,
                start,
            });
        }
        let active = self.grip_drag.as_ref().map(|d| d.kind).or(hover);
        for &(k, c) in &grips {
            let side = matches!(k, Grip::Base(0, _) | Grip::Base(_, 0));
            let fill = if active == Some(k) {
                Color32::from_rgb(235, 86, 47)
            } else if side || k == Grip::Lift {
                ink
            } else {
                Color32::WHITE
            };
            if k == Grip::Lift {
                p.add(egui::Shape::convex_polygon(
                    vec![
                        c + up * 6.,
                        c - up * 5. + vec2(-up.y, up.x) * 6.,
                        c - up * 5. - vec2(-up.y, up.x) * 6.,
                    ],
                    fill,
                    Stroke::NONE,
                ));
            } else {
                p.rect(
                    Rect::from_center_size(c, Vec2::splat(if side { 8. } else { 11. })),
                    0.,
                    fill,
                    Stroke::new(1.5, ink),
                    StrokeKind::Inside,
                );
            }
        }
        let popup_open = self.show_dimensions(ui, r.rect, i, b, &grips);
        if let Some(k) = active
            && !popup_open
        {
            if self.drag.is_none() {
                ui.ctx()
                    .set_cursor_icon(if matches!(k, Grip::Height | Grip::Lift) {
                        CursorIcon::ResizeVertical
                    } else {
                        CursorIcon::Grab
                    });
            }
            let label = match k {
                Grip::Lift => format!("Onderkant: {:.1} mm", b.lo[2]),
                Grip::Height => format!("Hoogte: {:.1} mm", b.size(2)),
                Grip::Base(0, _) => format!("Diepte: {:.1} mm", b.size(1)),
                Grip::Base(_, 0) => format!("Breedte: {:.1} mm", b.size(0)),
                Grip::Base(_, _) => format!("{:.1} × {:.1} mm", b.size(0), b.size(1)),
            };
            let at = grips.iter().find(|g| g.0 == k).unwrap().1 + vec2(13., 5.);
            let galley = p.layout_no_wrap(label, FontId::proportional(14.), ink);
            p.rect_filled(
                Rect::from_min_size(at, galley.size()).expand(3.),
                3.,
                Color32::WHITE,
            );
            p.galley(at, galley, ink);
        }
        if let Some(d) = &self.grip_drag {
            if d.indices == self.selected
                && let Some(pos) = r.interact_pointer_pos()
            {
                let v = pos - d.start;
                if let Some(o) = adjust(
                    &d.original,
                    d.bounds,
                    d.kind,
                    self.camera.movement(v).map(f64::round),
                    self.camera.height_delta(v).round(),
                ) {
                    self.apply_selection(o);
                }
            }
            if r.drag_stopped() || !ui.input(|inp| inp.pointer.primary_down()) {
                let d = self.grip_drag.take().unwrap();
                if d.before != self.nodes {
                    self.checkpoint(d.before);
                }
            }
            return true;
        }
        hover.is_some() && self.drag.is_none() && r.clicked()
    }
}
