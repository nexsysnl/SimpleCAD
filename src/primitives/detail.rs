use super::*;
#[cfg(test)]
mod tests;
use crate::{Shape, palette};
use eframe::egui::{DragValue, Ui};
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Profile {
    RoundedBox,
    Tube,
    Torus,
}
impl Profile {
    pub fn mesh(self, p: [f64; 3], d: [f64; 3], f: f64) -> Result<Manifold, String> {
        let end = if self == Self::Tube { 1. } else { 0.5 };
        if !d.iter().all(|v| (0.1..=1000.).contains(v))
            || !(f > 0. && (f < end || self == Self::RoundedBox && f == end))
        {
            return Err(palette::text("profile_invalid").into());
        }
        match self {
            Self::Tube => Kind::Tube.mesh_profile(p, d, f),
            Self::Torus => Kind::Torus.mesh_profile(p, d, f),
            Self::RoundedBox => rounded(p, d, f * d.into_iter().fold(f64::INFINITY, f64::min)),
        }
    }
}
// Sample the six patches of a cube mapped onto the Minkowski sum of a
// smaller cuboid and a sphere. Share patch vertices, including collapsed
// strips when the radius consumes a full axis (capsule/sphere limit).
fn rounded(p: [f64; 3], d: [f64; 3], r: f64) -> Result<Manifold, String> {
    use std::collections::HashMap;
    const N: usize = 6;
    const END: usize = 2 * N + 1;
    let mut vs = Vec::new();
    let mut ix = Vec::new();
    let mut ids = HashMap::new();
    let mut vertex = |k: [usize; 3]| {
        let side = k.map(|i| if i <= N { -1. } else { 1. });
        let n = k.map(|i| {
            if i <= N {
                i as f64 - N as f64
            } else {
                (i - N - 1) as f64
            }
        });
        let len = n.iter().map(|a| a * a).sum::<f64>().sqrt();
        let xyz = std::array::from_fn::<_, 3, _>(|i| {
            p[i] + (if i == 2 { d[2] / 2. } else { 0. })
                + side[i] * (d[i] / 2. - r)
                + r * n[i] / len
        });
        let key = xyz.map(|v| if v == 0. { 0 } else { v.to_bits() });
        *ids.entry(key).or_insert_with(|| {
            let id = vs.len() / 3;
            vs.extend(xyz);
            id
        })
    };
    for a in 0..3 {
        for face in [0, END] {
            for u in 0..END {
                for v in 0..END {
                    let q = [(u, v), (u + 1, v), (u + 1, v + 1), (u, v + 1)].map(|(x, y)| {
                        let mut k = [0; 3];
                        k[a] = face;
                        k[(a + 1) % 3] = x;
                        k[(a + 2) % 3] = y;
                        vertex(k)
                    });
                    for mut t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                        if t[0] == t[1] || t[1] == t[2] || t[2] == t[0] {
                            continue;
                        }
                        if face == 0 {
                            t.swap(1, 2)
                        }
                        ix.extend(t);
                    }
                }
            }
        }
    }
    Manifold::new(&vs, &ix)
}
fn field(ui: &mut Ui, key: &str, val: &mut f64, lo: f64, hi: f64) -> bool {
    ui.horizontal(|ui| {
        ui.label(palette::text(key));
        ui.add(DragValue::new(val).speed(0.1).range(lo..=hi).suffix(" mm"))
            .changed()
    })
    .inner
}
pub fn inspector(ui: &mut Ui, shape: &mut Shape) {
    let (kind, mut d, mut f) = match *shape {
        Shape::Box(d) => (Profile::RoundedBox, d, 0.),
        Shape::Primitive(Kind::Tube, d) => (Profile::Tube, d, 0.6),
        Shape::Primitive(Kind::Torus, d) => (Profile::Torus, d, 0.3),
        Shape::Detailed(k, d, f) => (k, d, f),
        _ => return,
    };
    ui.separator();
    ui.strong(palette::text("profile"));
    let changed = match kind {
        Profile::RoundedBox => {
            let size = d.into_iter().fold(f64::INFINITY, f64::min);
            let mut radius = f * size;
            let edit = field(ui, "edge_radius", &mut radius, 0., size / 2.);
            if edit {
                f = radius / size;
            }
            edit
        }
        Profile::Tube => {
            let mut inner = f * d[0];
            let edit = field(ui, "tube_bore", &mut inner, 0.001 * d[0], 0.999 * d[0]);
            if edit {
                f = inner / d[0];
            }
            edit
        }
        Profile::Torus => {
            let outer = d[0];
            let mut thickness = f * outer;
            let mut center = outer - thickness;
            let aspect = d[1] / outer;
            let lo = (thickness * 1.002).max(0.1_f64.max(0.1 / aspect) - thickness);
            let hi = 1000_f64.min(1000. / aspect) - thickness;
            let mut edit = false;
            if lo <= hi && field(ui, "ring_center", &mut center, lo, hi) {
                d[0] = center + thickness;
                d[1] = d[0] * aspect;
                f = thickness / d[0];
                edit = true;
            }
            let z_ratio = d[2] / thickness;
            let lo = (center * 0.001)
                .max(0.1 / z_ratio)
                .max(0.1_f64.max(0.1 / aspect) - center);
            let hi = (center * 0.999)
                .min(1000. / z_ratio)
                .min(1000_f64.min(1000. / aspect) - center);
            if lo <= hi && field(ui, "ring_thickness", &mut thickness, lo, hi) {
                d[0] = center + thickness;
                d[1] = d[0] * aspect;
                f = thickness / d[0];
                d[2] = (z_ratio * thickness).clamp(0.1, 1000.);
                edit = true;
            }
            edit
        }
    };
    if changed {
        *shape = if kind == Profile::RoundedBox && f == 0. {
            Shape::Box(d)
        } else {
            Shape::Detailed(kind, d, f)
        };
    }
}
