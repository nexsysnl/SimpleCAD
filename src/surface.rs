//! Orthographic depth buffer shared by the viewport and object picking.
use eframe::egui::*;
use std::collections::BTreeSet;
#[derive(Clone, PartialEq)]
pub struct Face {
    pub points: [(Pos2, f32); 3],
    pub object: usize,
    pub color: Color32,
}
/// Projected finite workplane. The same three camera samples define both its
/// footprint and its linearly interpolated orthographic depth.
#[derive(Copy, Clone, PartialEq)]
pub struct Bed {
    origin: Pos2,
    u: Vec2,
    v: Vec2,
    z: f32,
    du: f32,
    dv: f32,
}
impl Bed {
    pub fn projected([a, b, c]: [(Pos2, f32); 3]) -> Option<Self> {
        let u = b.0 - a.0;
        let v = c.0 - a.0;
        let det = u.x * v.y - u.y * v.x;
        if det.abs() < 0.01 {
            return None;
        }
        Some(Self {
            origin: a.0,
            u: vec2(v.y, -v.x) / det,
            v: vec2(-u.y, u.x) / det,
            z: a.1,
            du: b.1 - a.1,
            dv: c.1 - a.1,
        })
    }
    fn depth(self, p: Pos2) -> Option<f32> {
        let d = p - self.origin;
        let (u, v) = (d.dot(self.u), d.dot(self.v));
        ((0.0..=1.).contains(&u) && (0.0..=1.).contains(&v))
            .then(|| self.z + u * self.du + v * self.dv)
    }
}
#[derive(Default)]
pub struct Surface {
    faces: Vec<Face>,
    bounds: Option<Rect>,
    bed: Option<Bed>,
    size: [usize; 2],
    owners: Vec<usize>,
    selected: BTreeSet<usize>,
    texture: Option<TextureHandle>,
}
fn edge(a: Pos2, b: Pos2, p: Pos2) -> f32 {
    (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)
}
fn raster(faces: &[Face], rect: Rect, size: [usize; 2]) -> (ColorImage, Vec<usize>, Vec<f32>) {
    let [w, h] = size;
    let mut image = ColorImage::filled(size, Color32::TRANSPARENT);
    let mut depth = vec![f32::NEG_INFINITY; w * h];
    let mut owners = vec![usize::MAX; w * h];
    // Opaque depth first. Tint only the nearest visible cutter surface, once per
    // pixel (no double tint at triangle seams). Picking follows the visible layer.
    for transparent in [false, true] {
        if transparent && !faces.iter().any(|f| f.color.a() < 255) {
            break;
        }
        let background = transparent.then(|| image.pixels.clone());
        for f in faces.iter().filter(|f| (f.color.a() < 255) == transparent) {
            let [a, b, c] = f.points.map(|(p, _)| {
                pos2(
                    (p.x - rect.min.x) * w as f32 / rect.width(),
                    (p.y - rect.min.y) * h as f32 / rect.height(),
                )
            });
            let area = edge(a, b, c);
            if area.abs() < 1e-8 {
                continue;
            }
            let mut bbox = Rect::from_two_pos(a, b);
            bbox.extend_with(c);
            for y in (bbox.min.y.floor() as usize).min(h)..(bbox.max.y.ceil() as usize).min(h) {
                for x in (bbox.min.x.floor() as usize).min(w)..(bbox.max.x.ceil() as usize).min(w) {
                    let p = pos2(x as f32 + 0.5, y as f32 + 0.5);
                    let wa = edge(b, c, p) / area;
                    let wb = edge(c, a, p) / area;
                    let wc = edge(a, b, p) / area;
                    if wa.min(wb).min(wc) < -0.000001 {
                        continue;
                    }
                    let z = wa * f.points[0].1 + wb * f.points[1].1 + wc * f.points[2].1;
                    let i = y * w + x;
                    if z >= depth[i] {
                        depth[i] = z;
                        owners[i] = f.object;
                        image.pixels[i] = if let Some(bg) = &background {
                            bg[i].blend(f.color)
                        } else {
                            f.color
                        };
                    }
                }
            }
        }
    }
    (image, owners, depth)
}
fn apply_bed(image: &mut ColorImage, depth: &[f32], rect: Rect, bed: Bed) {
    let [w, h] = image.size;
    let step = rect.size() / vec2(w as f32, h as f32);
    for (i, pixel) in image.pixels.iter_mut().enumerate() {
        if pixel.a() == 0 {
            continue;
        }
        let p = rect.min + vec2((i % w) as f32 + 0.5, (i / w) as f32 + 0.5) * step;
        if bed.depth(p).is_some_and(|z| depth[i] <= z + 0.0001) {
            *pixel = pixel.gamma_multiply(0.46);
        }
    }
}
impl Surface {
    pub fn paint(
        &mut self,
        faces: Vec<Face>,
        p: &Painter,
        viewport: Rect,
        bed: Option<Bed>,
        selected: &BTreeSet<usize>,
    ) {
        let mut bounds = Rect::NOTHING;
        for f in &faces {
            for (v, _) in f.points {
                bounds.extend_with(v);
            }
        }
        let bounds = bounds.expand(1.).intersect(viewport);
        if !bounds.is_positive() {
            self.bounds = None;
            self.faces.clear();
            return;
        }
        let dpi = p
            .ctx()
            .pixels_per_point()
            .min(2048. / bounds.width().max(bounds.height()));
        let size = [
            (bounds.width() * dpi).ceil() as usize,
            (bounds.height() * dpi).ceil() as usize,
        ];
        if self.bounds != Some(bounds)
            || self.bed != bed
            || self.size != size
            || self.faces != faces
            || self.selected != *selected
        {
            let (mut image, owners, depth) = raster(&faces, bounds, size);
            self.bed = bed;
            self.selected = selected.clone();
            let [w, h] = size;
            let thickness = (1.5 * dpi).ceil().max(1.) as usize;
            for y in 0..h {
                for x in 0..w {
                    let i = y * w + x;
                    let id = owners[i];
                    if id == usize::MAX || !selected.contains(&id) {
                        continue;
                    }
                    let t = thickness;
                    if x < t
                        || y < t
                        || x + t >= w
                        || y + t >= h
                        || owners[i - t] != id
                        || owners[i + t] != id
                        || owners[i - t * w] != id
                        || owners[i + t * w] != id
                    {
                        image.pixels[i] = if ((x + y) as f32 / (5. * dpi)).floor() as usize % 2 == 0
                        {
                            Color32::from_rgb(80, 235, 255)
                        } else {
                            Color32::from_rgb(22, 125, 173)
                        };
                    }
                }
            }
            if let Some(bed) = bed {
                apply_bed(&mut image, &depth, bounds, bed);
            }
            let options = TextureOptions::NEAREST;
            if let Some(t) = &mut self.texture {
                t.set(image, options)
            } else {
                self.texture = Some(p.ctx().load_texture("CAD dieptebeeld", image, options));
            }
            self.owners = owners;
            self.bounds = Some(bounds);
            self.size = size;
            self.faces = faces;
        }
        p.image(
            self.texture.as_ref().unwrap().id(),
            bounds,
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            Color32::WHITE,
        );
    }
    pub fn select_rect(&self, rect: Rect, out: &mut BTreeSet<usize>) {
        let Some(bounds) = self.bounds else { return };
        let r = bounds.intersect(rect);
        if !r.is_positive() {
            return;
        }
        let lo = (r.min - bounds.min) / bounds.size();
        let hi = (r.max - bounds.min) / bounds.size();
        let [w, h] = self.size;
        for y in (lo.y * h as f32) as usize..((hi.y * h as f32).ceil() as usize).min(h) {
            let row = &self.owners[y * w..(y + 1) * w];
            for &id in &row
                [((lo.x * w as f32) as usize).min(w)..((hi.x * w as f32).ceil() as usize).min(w)]
            {
                if id != usize::MAX {
                    out.insert(id);
                }
            }
        }
    }
    pub fn pick(&self, p: Pos2) -> Option<usize> {
        let r = self.bounds?;
        if !r.contains(p) {
            return None;
        }
        let at = (p - r.min) / r.size();
        let [w, h] = self.size;
        let i = self.owners
            [((at.y * h as f32) as usize).min(h - 1) * w + ((at.x * w as f32) as usize).min(w - 1)];
        (i != usize::MAX).then_some(i)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tilted_bed_only_overlays_geometry_behind_its_finite_surface() {
        let rect = Rect::from_min_size(Pos2::ZERO, vec2(4., 1.));
        let mut img = ColorImage::filled([4, 1], Color32::WHITE);
        let bed =
            Bed::projected([(pos2(0., 0.), 0.), (pos2(3., 0.), 3.), (pos2(0., 1.), 0.)]).unwrap();
        apply_bed(&mut img, &[1.; 4], rect, bed);
        assert_eq!(img.pixels[0].a(), 255);
        assert!(img.pixels[1].a() < 255);
        assert!(img.pixels[2].a() < 255);
        assert_eq!(img.pixels[3].a(), 255);
        assert!(
            Bed::projected([(Pos2::ZERO, 0.), (pos2(1., 0.), 0.), (pos2(2., 0.), 1.)]).is_none()
        );
    }
    #[test]
    fn marquee_adds_visible_owners_only() {
        let s = Surface {
            bounds: Some(Rect::from_min_max(pos2(10., 20.), pos2(14., 21.))),
            size: [4, 1],
            owners: vec![0, usize::MAX, 1, 2],
            ..Default::default()
        };
        let mut selected = BTreeSet::from([4]);
        s.select_rect(
            Rect::from_two_pos(pos2(13., 22.), pos2(9., 18.)),
            &mut selected,
        );
        assert_eq!(selected, BTreeSet::from([0, 1, 4]));
    }
    #[test]
    fn translucent_cutter_blends_and_picks_only_in_front() {
        let face = |id, z, c| Face {
            object: id,
            color: c,
            points: [(pos2(0., 0.), z), (pos2(4., 0.), z), (pos2(0., 4.), z)],
        };
        let solid = Color32::from_rgb(0, 150, 200);
        let tint = Color32::from_rgba_unmultiplied(170, 150, 180, 82);
        let rect = Rect::from_min_size(Pos2::ZERO, vec2(4., 4.));
        for (z, id, col) in [(1., 1, solid.blend(tint)), (-1., 0, solid)] {
            let (image, ids, _) = raster(&[face(1, z, tint), face(0, 0., solid)], rect, [4, 4]);
            assert_eq!(image.pixels[0], col);
            assert_eq!(ids[0], id);
        }
        let (image, ids, _) = raster(&[face(1, 1., tint)], rect, [4, 4]);
        assert_eq!(image.pixels[0].a(), 82);
        assert_eq!(ids[0], 1);
    }
    #[test]
    fn crossing_faces_change_visibility_within_one_triangle() {
        let face = |id, z: [f32; 3]| Face {
            object: id,
            color: Color32::WHITE,
            points: [
                (pos2(0., 0.), z[0]),
                (pos2(0., 10.), z[1]),
                (pos2(10., 0.), z[2]),
            ],
        };
        let a = face(1, [0., 0., 10.]);
        let b = face(2, [4.; 3]);
        for faces in [[a.clone(), b.clone()], [b, a]] {
            let (_, ids, _) = raster(
                &faces,
                Rect::from_min_size(Pos2::ZERO, vec2(10., 10.)),
                [10, 10],
            );
            assert_eq!(ids[11], 2);
            assert_eq!(ids[16], 1);
            assert_eq!(ids[99], usize::MAX);
        }
    }
}
