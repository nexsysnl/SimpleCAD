//! Render glyph quads in the same orthographic plane as the geometry. A text
//! rotation alone wouldn't foreshorten the glyphs on an oblique face.
use super::*;
impl Camera {
    pub(super) fn plane_label(
        &self,
        p: &Painter,
        origin: Pos2,
        at: [f64; 3],
        right: [f64; 3],
        up: [f64; 3],
        label: &str,
        height: f32,
        color: Color32,
    ) {
        let anchor = self.project(at, origin).0;
        let project_axis = |axis: [f64; 3]| self.project(axis, Pos2::ZERO).0.to_vec2() / self.zoom;
        let x = project_axis(right);
        let y = -project_axis(up);
        if x.x * y.y - x.y * y.x < 0.045 {
            return;
        }
        // Rasterize at or above the projected size. Bucket sizes to avoid
        // growing the glyph atlas on every scroll tick; egui handles DPI.
        let raster = (height.max(12.) / 4.).ceil() * 4.;
        let galley = p.layout_no_wrap(label.into(), FontId::proportional(raster), color);
        let [w, h] = p.fonts(|f| f.font_image_size());
        let s = height / raster;
        for row in &galley.rows {
            let mut mesh = row.visuals.mesh.clone();
            for v in &mut mesh.vertices {
                let local = (row.pos + v.pos.to_vec2() - galley.rect.center()) * s;
                v.pos = anchor + x * local.x + y * local.y;
                v.uv.x /= w as f32;
                v.uv.y /= h as f32;
            }
            p.add(egui::Shape::mesh(mesh));
        }
    }
}
