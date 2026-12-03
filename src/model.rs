use boolmesh::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Object {
    pub shape: Shape,
    #[serde(default, skip_serializing_if = "Basis::identity")]
    pub basis: Basis,
    pub pos: [f64; 3],
    pub hole: bool,
}
/// Columns of a primitive's local frame in its parent's coordinate system.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Basis(pub [[f64; 3]; 3]);
impl Default for Basis {
    fn default() -> Self {
        Self([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]])
    }
}
impl Basis {
    /// Intrinsic local frame (Gram-Schmidt preserves any scale/shear in the mesh).
    /// Display convention: Rz(z) Ry(y) Rx(x), canonical y in [-90,90].
    pub fn angles(self) -> [f64; 3] {
        let unit = |v: [f64; 3]| {
            let n = v.iter().map(|x| x * x).sum::<f64>().sqrt();
            v.map(|x| x / n)
        };
        let x = unit(self.0[0]);
        let dot = (0..3).map(|i| x[i] * self.0[1][i]).sum::<f64>();
        let y = unit(std::array::from_fn(|i| self.0[1][i] - dot * x[i]));
        let z = x[0] * y[1] - x[1] * y[0];
        let h = x[0].hypot(x[1]);
        let (a, c) = if h > 1e-10 {
            (y[2].atan2(z), x[1].atan2(x[0]))
        } else {
            (0., (-y[0]).atan2(y[1]))
        };
        [a, (-x[2]).atan2(h), c].map(|v| if v.abs() < 1e-12 { 0. } else { v.to_degrees() })
    }
    fn identity(&self) -> bool {
        *self == Self::default()
    }
    fn apply(self, v: [f64; 3]) -> [f64; 3] {
        std::array::from_fn(|i| (0..3).map(|j| self.0[j][i] * v[j]).sum())
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Shape {
    Box([f64; 3]),
    Detailed(crate::primitives::detail::Profile, [f64; 3], f64),
    Text(
        String,
        [f64; 3],
        #[serde(default)] crate::text_shape::Typeface,
    ),
    Cylinder([f64; 3]),
    Primitive(crate::primitives::Kind, [f64; 3]),
    Group(Vec<Object>),  // Boolean, including existing project files
    Bundle(Vec<Object>), // Organizational only
}
impl Object {
    /// Rotate each editable primitive in world axes; group children remain parent-relative.
    pub fn rotate(&mut self, axis: usize, degrees: f64, pivot: [f64; 3]) {
        let (s, c) = degrees.to_radians().sin_cos();
        let turn = |mut v: [f64; 3]| {
            let (i, j) = ((axis + 1) % 3, (axis + 2) % 3);
            (v[i], v[j]) = (c * v[i] - s * v[j], s * v[i] + c * v[j]);
            v
        };
        let off = turn(std::array::from_fn(|k| self.pos[k] - pivot[k]));
        self.pos = std::array::from_fn(|k| pivot[k] + off[k]);
        self.basis.0 = self.basis.0.map(turn);
        if let Shape::Group(kids) | Shape::Bundle(kids) = &mut self.shape {
            for k in kids {
                k.rotate(axis, degrees, [0.; 3]);
            }
        }
    }
    pub fn set_angles(&mut self, old: [f64; 3], new: [f64; 3], center: [f64; 3]) {
        for i in (0..3).rev() {
            if old[i] != 0. {
                self.rotate(i, -old[i], center);
            }
        }
        for i in 0..3 {
            if new[i] != 0. {
                self.rotate(i, new[i], center);
            }
        }
    }
    pub fn name(&self) -> &'static str {
        match self.shape {
            Shape::Text(..) => crate::palette::text("text_shape"),
            Shape::Detailed(crate::primitives::detail::Profile::RoundedBox, _, _)
            | Shape::Box(_) => "Blok",
            Shape::Detailed(crate::primitives::detail::Profile::Tube, _, _) => {
                crate::primitives::Kind::Tube.name()
            }
            Shape::Detailed(crate::primitives::detail::Profile::Torus, _, _) => {
                crate::primitives::Kind::Torus.name()
            }
            Shape::Cylinder(_) => "Cilinder",
            Shape::Primitive(k, _) => k.name(),
            Shape::Group(_) => crate::palette::text("merged_shape"),
            Shape::Bundle(_) => "Groep",
        }
    }
    pub fn parts(&self, offset: [f64; 3], out: &mut Vec<Object>) {
        let pos = std::array::from_fn(|k| self.pos[k] + offset[k]);
        if let Shape::Bundle(children) = &self.shape {
            for child in children {
                child.parts(pos, out)
            }
        } else {
            let mut o = self.clone();
            o.pos = pos;
            out.push(o)
        }
    }
    pub fn meshes(&self) -> Result<Vec<(bool, Manifold)>, String> {
        let mut parts = Vec::new();
        self.parts([0.; 3], &mut parts);
        parts
            .iter()
            .map(|o| Ok((o.hole, o.mesh([0.; 3])?)))
            .collect()
    }
    pub fn mesh(&self, offset: [f64; 3]) -> Result<Manifold, String> {
        let p = std::array::from_fn(|i| self.pos[i] + offset[i]);
        if p.iter().any(|v| !v.is_finite() || v.abs() > 100000.) {
            return Err("Positie buiten bereik".into());
        }
        // Group orientation tracks its editable axes; geometry is transformed in its children.
        if self.basis.identity() || matches!(self.shape, Shape::Group(_)) {
            return self.untransformed_mesh(p);
        }
        let local = self.untransformed_mesh([0.; 3])?;
        let mut positions = Vec::with_capacity(3 * local.nv);
        for v in &local.ps {
            let q = self.basis.apply(v.to_array());
            let world = std::array::from_fn::<_, 3, _>(|i| q[i] + p[i]);
            if world.iter().any(|v| !v.is_finite() || v.abs() > 101000.) {
                return Err("Positie buiten bereik".into());
            }
            positions.extend(world);
        }
        let indices = local.hs.iter().map(|h| h.tail).collect::<Vec<_>>();
        Manifold::new(&positions, &indices)
    }
    fn untransformed_mesh(&self, p: [f64; 3]) -> Result<Manifold, String> {
        let (size, ring) = match &self.shape {
            Shape::Detailed(k, d, f) => return k.mesh(p, *d, *f),
            Shape::Text(s, d, font) => return crate::text_shape::mesh(s, *d, p, *font),
            Shape::Primitive(k, d) => return k.mesh(p, *d),
            Shape::Group(nodes) => return combine(nodes, p),
            Shape::Bundle(_) => return Err(crate::palette::text("bundle_not_merged").into()),
            Shape::Box(d) => (d, vec![[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]]),
            Shape::Cylinder(d) => (
                d,
                (0..48)
                    .map(|i| {
                        let t = std::f64::consts::TAU * i as f64 / 48.;
                        [0.5 * t.cos(), 0.5 * t.sin()]
                    })
                    .collect(),
            ),
        };
        if size
            .iter()
            .any(|v| !v.is_finite() || !(0.1..=1000.).contains(v))
        {
            return Err("Afmetingen moeten tussen 0,1 en 1000 mm liggen".into());
        }
        let n = ring.len();
        let mut vs = Vec::new();
        let mut ix = Vec::new();
        for z in [0., size[2]] {
            for [x, y] in &ring {
                vs.extend([p[0] + x * size[0], p[1] + y * size[1], p[2] + z]);
            }
        }
        for i in 0..n {
            let j = (i + 1) % n;
            ix.extend([i, j, j + n, i, j + n, i + n]);
        }
        for i in 1..n - 1 {
            ix.extend([0, i + 1, i, n, n + i, n + i + 1]);
        }
        Manifold::new(&vs, &ix)
    }
}
pub fn combine(nodes: &[Object], offset: [f64; 3]) -> Result<Manifold, String> {
    let mut parts = Vec::new();
    for o in nodes {
        o.parts(offset, &mut parts)
    }
    let nodes = &parts;
    let offset = [0.; 3];
    let mut solids = nodes.iter().filter(|o| !o.hole);
    let mut m = solids
        .next()
        .ok_or("Kies minstens één massieve vorm")?
        .mesh(offset)?;
    for o in solids {
        m = compute_boolean(&m, &o.mesh(offset)?, OpType::Add)?;
    }
    for o in nodes.iter().filter(|o| o.hole) {
        m = compute_boolean(&m, &o.mesh(offset)?, OpType::Subtract)?;
        if m.nf == 0 {
            return Err("De gaten verwijderen al het materiaal".into());
        }
    }
    Ok(m)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn block(x: f64, hole: bool) -> Object {
        Object {
            basis: Default::default(),
            shape: Shape::Box([10.; 3]),
            pos: [x, 0., 0.],
            hole,
        }
    }
    fn volume(m: &Manifold) -> f64 {
        m.hs.chunks_exact(3)
            .map(|f| m.ps[f[0].tail].dot(m.ps[f[1].tail].cross(m.ps[f[2].tail])) / 6.)
            .sum()
    }
    #[test]
    fn boolean_volumes() {
        for (hole, v) in [(false, 1500.), (true, 500.)] {
            let m = combine(&[block(0., false), block(5., hole)], [0.; 3]).unwrap();
            assert!(m.is_manifold());
            assert!((volume(&m) - v).abs() < 1e-6);
        }
    }
    #[test]
    fn boolean_contacts_and_misses() {
        for (x, hole, want) in [
            (20., false, 2000.),
            (20., true, 1000.),
            (10., false, 2000.),
            (10., true, 1000.),
            (0., false, 1000.),
            (9.999, false, 1999.9),
        ] {
            let m = combine(&[block(0., false), block(x, hole)], [0.; 3]).unwrap();
            assert!(m.is_manifold());
            assert!((volume(&m) - want).abs() < 1e-6, "x={x} hole={hole}");
        }
    }
    #[test]
    fn fully_removed_is_not_a_printable_result() {
        assert!(combine(&[block(0., false), block(0., true)], [0.; 3]).is_err());
    }
    #[test]
    fn absolute_angles_preserve_shear_and_group_geometry() {
        let mut o = block(0., false);
        o.basis.0[1] = [0.3, 2., 0.];
        let original = o.clone();
        let pivot = [0., 0., 5.];
        for angles in [
            [17., -21., 41.],
            [12., 90., 27.],
            [31., -90., -15.],
            [0.; 3],
        ] {
            let old = o.basis.angles();
            o.set_angles(old, angles, pivot);
            if angles[1].abs() < 89. {
                for (v, w) in o.basis.angles().into_iter().zip(angles) {
                    assert!((v - w).abs() < 1e-8);
                }
            }
        }
        for (v, w) in o
            .basis
            .0
            .into_iter()
            .flatten()
            .zip(original.basis.0.into_iter().flatten())
        {
            assert!((v - w).abs() < 1e-8);
        }
        let mut group = Object {
            basis: Default::default(),
            shape: Shape::Group(vec![original.clone()]),
            pos: [0.; 3],
            hole: false,
        };
        group.set_angles([0.; 3], [0., 0., 31.], pivot);
        let mut leaf = original;
        leaf.rotate(2, 31., pivot);
        let g = group.mesh([0.; 3]).unwrap();
        assert_eq!(g.ps, leaf.mesh([0.; 3]).unwrap().ps);
        assert!((group.basis.angles()[2] - 31.).abs() < 1e-8);
    }
    #[test]
    fn bore() {
        let hole = Object {
            basis: Default::default(),
            shape: Shape::Cylinder([4., 4., 12.]),
            pos: [0., 0., -1.],
            hole: true,
        };
        let m = combine(&[block(0., false), hole], [0.; 3]).unwrap();
        assert!(m.is_manifold());
        assert!((volume(&m) - 875.).abs() < 1.);
    }
}
