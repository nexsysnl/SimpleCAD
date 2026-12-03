use super::*;
use crate::model::{Object, Shape, combine};
#[test]
fn supported_glyphs_are_closed() {
    let mut failures = Vec::new();
    for font in Typeface::ALL {
        for c in ('!'..='~').chain('À'..='ÿ') {
            let m = match mesh(&c.to_string(), [7., 10., 2.], [0.; 3], font) {
                Ok(m) => m,
                Err(e) => {
                    failures.push(format!("{font:?} {c}: {e}"));
                    continue;
                }
            };
            assert!(m.is_manifold(), "{c}");
            assert!(m.nf > 0);
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    for s in ["", "   ", "A🚀", "a\nb", &"x".repeat(49)] {
        assert!(mesh(s, [10.; 3], [0.; 3], Typeface::Hack).is_err());
    }
}
#[test]
fn old_text_uses_hack_and_fonts_change_export() {
    let shape: Shape = serde_json::from_str(r#"{"Text":["Naam",[25,8,2]]}"#).unwrap();
    assert!(matches!(shape, Shape::Text(_, _, Typeface::Hack)));
    let meshes = Typeface::ALL
        .map(|f| crate::export::stl(&mesh("Naam", [25., 8., 2.], [0.; 3], f).unwrap()));
    assert_ne!(meshes[0], meshes[1]);
    assert_ne!(meshes[1], meshes[2]);
}
fn volume(m: &Manifold) -> f64 {
    m.hs.chunks_exact(3)
        .map(|f| m.ps[f[0].tail].dot(m.ps[f[1].tail].cross(m.ps[f[2].tail])) / 6.)
        .sum()
}
#[test]
fn counters_in_exported_caps() {
    for font in Typeface::ALL {
        for (c, want) in [("O", 1), ("B", 2)] {
            let m = mesh(c, [10., 12., 2.], [0.; 3], font)
                .unwrap_or_else(|e| panic!("{font:?} {c}: {e}"));
            let stl = crate::export::stl(&m);
            let mut filled = [false; 119];
            for rec in stl[84..].chunks_exact(50) {
                let xyz = |i| f32::from_le_bytes(rec[i..i + 4].try_into().unwrap()) as f64;
                if [20, 32, 44].iter().any(|&i| xyz(i) != 2.) {
                    continue;
                }
                let [a, b, c] = [12, 24, 36].map(|i| [xyz(i), xyz(i + 4)]);
                for (i, pixel) in filled.iter_mut().enumerate() {
                    let p = [0.137, -5.89 + i as f64 * 0.1];
                    if [(a, b), (b, c), (c, a)]
                        .into_iter()
                        .all(|(u, v)| cross(u, v, p) >= 0.)
                    {
                        *pixel = true;
                    }
                }
            }
            let first = filled.iter().position(|v| *v).unwrap();
            let last = filled.iter().rposition(|v| *v).unwrap();
            let holes = filled[first..=last]
                .windows(2)
                .filter(|w| w[0] && !w[1])
                .count();
            assert_eq!(holes, want, "{font:?} {c}");
        }
    }
}
#[test]
fn editable_nameplate_boolean_and_export() {
    let mut t = Object {
        shape: Shape::Text("Zoë B8".into(), [30., 8., 2.], Typeface::DejaVuSerif),
        basis: Default::default(),
        pos: [0., 0., 2.],
        hole: false,
    };
    let base = Object {
        shape: Shape::Box([40., 14., 3.]),
        pos: [0.; 3],
        basis: Default::default(),
        hole: false,
    };
    assert_eq!(
        serde_json::from_slice::<Object>(&serde_json::to_vec(&t).unwrap()).unwrap(),
        t
    );
    let v = volume(&t.mesh([0.; 3]).unwrap());
    for hole in [false, true] {
        t.hole = hole;
        let m = combine(&[base.clone(), t.clone()], [0.; 3]).unwrap();
        let expected = 1680. + if hole { -0.5 * v } else { 0.5 * v };
        assert!((volume(&m) - expected).abs() < 1e-4);
        assert!(m.is_manifold());
        assert!(crate::export::three_mf(&m).unwrap().starts_with(b"PK"));
    }
}
