use super::*;
use crate::{Object, export};
fn volume(m: &Manifold) -> f64 {
    m.hs.chunks_exact(3)
        .map(|f| m.ps[f[0].tail].dot(m.ps[f[1].tail].cross(m.ps[f[2].tail])) / 6.)
        .sum()
}
#[test]
fn rounded_block_keeps_extents_and_has_closed_curved_edges() {
    for (d, r) in [
        ([20., 12., 8.], 2.),
        ([20., 12., 8.], 4.),
        ([8., 8., 8.], 4.),
    ] {
        let m = Profile::RoundedBox.mesh([3., 4., 5.], d, r / d[2]).unwrap();
        assert!(m.is_manifold());
        assert_eq!(m.bb.min.to_array(), [3. - d[0] / 2., 4. - d[1] / 2., 5.]);
        assert_eq!(
            m.bb.max.to_array(),
            [3. + d[0] / 2., 4. + d[1] / 2., 5. + d[2]]
        );
        let [a, b, c] = d.map(|x| x - 2. * r);
        let expected = a * b * c
            + 2. * r * (a * b + a * c + b * c)
            + PI * r * r * (a + b + c)
            + 4. * PI * r.powi(3) / 3.;
        assert!((volume(&m) / expected - 1.).abs() < 0.012);
    }
}
#[test]
fn edited_profiles_roundtrip_and_export_actual_bore() {
    for (k, d, f, inner) in [
        (Profile::Tube, [30., 20., 6.], 0.4, 6.),
        (Profile::Torus, [30., 20., 6.], 0.2, 9.),
    ] {
        let obj = Object {
            pos: [0.; 3],
            basis: Default::default(),
            hole: false,
            shape: Shape::Detailed(k, d, f),
        };
        let restored: Object = serde_json::from_slice(&serde_json::to_vec(&obj).unwrap()).unwrap();
        assert_eq!(obj, restored);
        let m = restored.mesh([0.; 3]).unwrap();
        assert!(m.is_manifold());
        let stl = export::stl(&m);
        let mut min = f32::INFINITY;
        let mut max = 0f32;
        for face in stl[84..].chunks_exact(50) {
            for at in [12, 24, 36] {
                let val = |i| f32::from_le_bytes(face[i..i + 4].try_into().unwrap());
                let (x, y) = (val(at), val(at + 4));
                if x > 0. && y.abs() < 1e-5 {
                    min = min.min(x);
                    max = max.max(x);
                }
            }
        }
        assert!((min - inner).abs() < 1e-5);
        assert_eq!(max, 15.);
        assert!(export::three_mf(&m).is_ok());
    }
    for (k, f) in [
        (Profile::Tube, 1.),
        (Profile::RoundedBox, -0.1),
        (Profile::Torus, 0.5),
    ] {
        assert!(k.mesh([0.; 3], [20.; 3], f).is_err());
    }
}
#[test]
fn default_tube_and_torus_profiles_match_legacy_geometry() {
    for (old, new, f) in [
        (Kind::Tube, Profile::Tube, 0.6),
        (Kind::Torus, Profile::Torus, 0.3),
    ] {
        let d = [20., 14., 6.];
        let a = old.mesh([0.; 3], d).unwrap();
        let b = new.mesh([0.; 3], d, f).unwrap();
        assert_eq!(export::stl(&a), export::stl(&b));
    }
}
