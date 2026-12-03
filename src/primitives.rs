//! Unit-space surfaces, scaled in one step to the inspector dimensions.
use boolmesh::prelude::Manifold;
use serde::{Deserialize, Serialize};
use std::f64::consts::{PI, TAU};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Sphere,
    Cone,
    Tube,
    Torus,
    Pyramid,
    Roof,
    Wedge,
}
pub(crate) mod detail;
impl Kind {
    pub const ALL: [Self; 7] = [
        Self::Sphere,
        Self::Cone,
        Self::Tube,
        Self::Torus,
        Self::Pyramid,
        Self::Roof,
        Self::Wedge,
    ];
    pub fn name(self) -> &'static str {
        include_str!("../locales/nl/primitives.txt")
            .lines()
            .nth(self as usize)
            .unwrap()
    }
    pub fn mesh(self, p: [f64; 3], d: [f64; 3]) -> Result<Manifold, String> {
        self.mesh_profile(p, d, if self == Self::Tube { 0.6 } else { 0.3 })
    }
    fn mesh_profile(self, p: [f64; 3], d: [f64; 3], ratio: f64) -> Result<Manifold, String> {
        if !d.iter().all(|n| (0.1..=1000.).contains(n)) {
            return Err("Afmetingen moeten tussen 0,1 en 1000 mm liggen".into());
        }
        let mut mesh = Builder::default();
        match self {
            Self::Sphere => {
                let profile = (0..=24)
                    .map(|i| {
                        let t = PI * i as f64 / 24.;
                        (
                            if i == 0 || i == 24 { 0. } else { 0.5 * t.sin() },
                            0.5 - 0.5 * t.cos(),
                        )
                    })
                    .collect::<Vec<_>>();
                mesh.revolve(&profile, false);
            }
            Self::Cone => mesh.revolve(&[(0., 0.), (0.5, 0.), (0., 1.)], false),
            Self::Tube => mesh.revolve(
                &[(0.5, 0.), (0.5, 1.), (ratio / 2., 1.), (ratio / 2., 0.)],
                true,
            ),
            Self::Torus => {
                let profile = (0..24)
                    .map(|i| {
                        let t = TAU * i as f64 / 24.;
                        (0.5 - ratio / 2. + ratio / 2. * t.cos(), 0.5 + 0.5 * t.sin())
                    })
                    .collect::<Vec<_>>();
                mesh.revolve(&profile, true);
            }
            Self::Pyramid => {
                mesh.v = vec![
                    [-0.5, -0.5, 0.],
                    [0.5, -0.5, 0.],
                    [0.5, 0.5, 0.],
                    [-0.5, 0.5, 0.],
                    [0., 0., 1.],
                ];
                mesh.ix = vec![0, 2, 1, 0, 3, 2, 0, 1, 4, 1, 2, 4, 2, 3, 4, 3, 0, 4];
            }
            Self::Roof | Self::Wedge => {
                let apex = if self == Self::Roof { 0. } else { -0.5 };
                for y in [-0.5, 0.5] {
                    mesh.v.extend([[-0.5, y, 0.], [0.5, y, 0.], [apex, y, 1.]]);
                }
                mesh.ix = vec![0, 1, 2, 3, 5, 4];
                for i in 0..3 {
                    let j = (i + 1) % 3;
                    mesh.ix.extend([i, i + 3, j + 3, i, j + 3, j]);
                }
            }
        }
        let vs = mesh
            .v
            .into_iter()
            .flat_map(|v| std::array::from_fn::<_, 3, _>(|i| p[i] + d[i] * v[i]))
            .collect::<Vec<_>>();
        Manifold::new(&vs, &mesh.ix)
    }
}
#[derive(Default)]
struct Builder {
    v: Vec<[f64; 3]>,
    ix: Vec<usize>,
}
impl Builder {
    fn revolve(&mut self, profile: &[(f64, f64)], closed: bool) {
        const N: usize = 48;
        let mut rings = Vec::new();
        for &(r, z) in profile {
            let start = self.v.len();
            let count = if r == 0. { 1 } else { N };
            for i in 0..count {
                let t = TAU * i as f64 / N as f64;
                self.v.push([r * t.cos(), r * t.sin(), z]);
            }
            rings.push((start, count));
        }
        for i in 0..rings.len() - usize::from(!closed) {
            let (a, na) = rings[i];
            let (b, nb) = rings[(i + 1) % rings.len()];
            for j in 0..N {
                let k = (j + 1) % N;
                if na > 1 {
                    self.ix.extend([a + j, a + k, b + k % nb]);
                }
                if nb > 1 {
                    self.ix.extend([a + j % na, b + k, b + j]);
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Object, Shape};
    #[test]
    fn catalog_geometry() {
        for k in Kind::ALL {
            let obj = Object {
                basis: Default::default(),
                shape: Shape::Primitive(k, [20., 12., 8.]),
                pos: [3., 2., -1.],
                hole: false,
            };
            let json = serde_json::to_vec(&obj).unwrap();
            let loaded: Object = serde_json::from_slice(&json).unwrap();
            assert_eq!(loaded, obj);
            let m = loaded.mesh([0.; 3]).unwrap();
            assert!(m.is_manifold(), "{k:?}");
            let mut lo = [f64::INFINITY; 3];
            let mut hi = [f64::NEG_INFINITY; 3];
            for p in &m.ps {
                for i in 0..3 {
                    lo[i] = lo[i].min(p[i]);
                    hi[i] = hi[i].max(p[i]);
                }
            }
            for (a, b) in lo.into_iter().chain(hi).zip([-7., -4., -1., 13., 8., 7.]) {
                assert!((a - b).abs() < 1e-9, "{k:?}");
            }
            let volume: f64 =
                m.hs.chunks_exact(3)
                    .map(|h| m.ps[h[0].tail].dot(m.ps[h[1].tail].cross(m.ps[h[2].tail])) / 6.)
                    .sum();
            let expected = 1920.
                * match k {
                    Kind::Sphere => PI / 6.,
                    Kind::Cone => PI / 12.,
                    Kind::Tube => PI * (0.25 - 0.09),
                    Kind::Torus => 2. * PI * PI * 0.35 * 0.15 * 0.5,
                    Kind::Pyramid => 1. / 3.,
                    Kind::Roof | Kind::Wedge => 0.5,
                };
            assert!(
                (volume / expected - 1.).abs() < 0.02,
                "{k:?}: {volume} vs {expected}"
            );
            assert_eq!(crate::export::stl(&m).len(), 84 + m.nf * 50);
            assert!(crate::export::three_mf(&m).is_ok());
        }
    }
}
