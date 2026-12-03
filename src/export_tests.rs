use super::{export, model::*};
use std::io::{Cursor, Read};

#[test]
fn website_lesson_tag_exports_at_the_taught_size() {
    let scene: Vec<Object> =
        serde_json::from_str(include_str!("../website/examples/tag.scad")).unwrap();
    let m = combine(&scene, [0.; 3]).unwrap();
    assert!(m.is_manifold());
    assert_eq!((m.bb.max - m.bb.min).to_array(), [60., 22., 5.]);
    assert_eq!(export::stl(&m).len(), 84 + 50 * m.nf);
    assert!(export::three_mf(&m).unwrap().starts_with(b"PK"));
}

// A14/A22: inspect the actual little-endian STL records independently of
// boolmesh indices, normals, topology flags or its volume calculation.
#[test]
fn printed_plate_has_closed_walls_and_an_open_passage() {
    use std::collections::BTreeMap;
    let block = |d, z, hole| Object {
        basis: Default::default(),
        shape: Shape::Box(d),
        pos: [0., 0., z],
        hole,
    };
    let mesh = combine(
        &[
            block([20.; 3], 0., false),
            block([10., 10., 30.], -5., true),
        ],
        [0.; 3],
    )
    .unwrap();
    let bytes = export::stl(&mesh);
    let count = u32::from_le_bytes(bytes[80..84].try_into().unwrap()) as usize;
    assert_eq!(bytes.len(), 84 + 50 * count);
    let mut edges = BTreeMap::new();
    let mut six_volume = 0.;
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for record in bytes[84..].chunks_exact(50) {
        let xyz = |offset: usize| {
            std::array::from_fn::<_, 3, _>(|i| {
                f32::from_le_bytes(
                    record[offset + 4 * i..offset + 4 * i + 4]
                        .try_into()
                        .unwrap(),
                ) as f64
            })
        };
        let [a, b, c] = [xyz(12), xyz(24), xyz(36)];
        let sub = |p: [f64; 3], q: [f64; 3]| std::array::from_fn::<_, 3, _>(|i| p[i] - q[i]);
        let cross = |p: [f64; 3], q: [f64; 3]| {
            [
                p[1] * q[2] - p[2] * q[1],
                p[2] * q[0] - p[0] * q[2],
                p[0] * q[1] - p[1] * q[0],
            ]
        };
        let dot = |p: [f64; 3], q: [f64; 3]| (0..3).map(|i| p[i] * q[i]).sum::<f64>();
        let n = cross(sub(b, a), sub(c, a));
        assert!(dot(n, xyz(0)) > 0.);
        six_volume += dot(a, cross(b, c));
        // A vertical probe strictly inside the intended bore must hit no face.
        let side =
            |p: [f64; 3], q: [f64; 3]| (q[0] - p[0]) * (1.2 - p[1]) - (q[1] - p[1]) * (0.7 - p[0]);
        if n[2].abs() > 1e-9 {
            let sides = [side(a, b), side(b, c), side(c, a)];
            assert!(sides.iter().any(|&v| v < 0.) && sides.iter().any(|&v| v > 0.));
        }
        for (p, q) in [(a, b), (b, c), (c, a)] {
            for i in 0..3 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
            let key = |p: [f64; 3]| p.map(|v| if v == 0. { 0 } else { v.to_bits() });
            let (p, q) = (key(p), key(q));
            let e = edges.entry((p.min(q), p.max(q))).or_insert([0, 0]);
            e[usize::from(p > q)] += 1;
        }
    }
    assert!(edges.values().all(|&e| e == [1, 1]));
    assert_eq!(lo, [-10., -10., 0.]);
    assert_eq!(hi, [10., 10., 20.]);
    assert!((six_volume / 6. - 6000.).abs() < 0.01);
}

#[test]
fn export_group_with_hole() {
    let blk = Object {
        basis: Default::default(),
        shape: Shape::Box([24., 20., 8.]),
        pos: [0.; 3],
        hole: false,
    };
    let cutter = Object {
        basis: Default::default(),
        shape: Shape::Cylinder([10., 10., 14.]),
        pos: [0.; 3],
        hole: true,
    };
    let mut group = Object {
        basis: Default::default(),
        shape: Shape::Group(vec![blk, cutter]),
        pos: [3., 0., 0.],
        hole: false,
    };
    group.rotate(1, 90., [3., 0., 4.]);
    let restored: Object = serde_json::from_slice(&serde_json::to_vec(&group).unwrap()).unwrap();
    assert_eq!(restored, group);
    let mesh = restored.mesh([0.; 3]).unwrap();
    assert!(mesh.is_manifold());
    let stl = export::stl(&mesh);
    let xs = stl[84..]
        .chunks_exact(50)
        .flat_map(|t| [12, 24, 36].map(|i| f32::from_le_bytes(t[i..i + 4].try_into().unwrap())));
    assert_eq!(xs.clone().fold(f32::INFINITY, f32::min), -1.);
    assert_eq!(xs.fold(f32::NEG_INFINITY, f32::max), 7.);
    assert_eq!(stl.len(), 84 + 50 * mesh.nf);
    assert_eq!(
        u32::from_le_bytes(stl[80..84].try_into().unwrap()) as usize,
        mesh.nf
    );
    let mut archive = zip::ZipArchive::new(Cursor::new(export::three_mf(&mesh).unwrap())).unwrap();
    for part in ["[Content_Types].xml", "_rels/.rels"] {
        assert!(archive.by_name(part).is_ok())
    }
    let mut xml = String::new();
    archive
        .by_name("3D/3dmodel.model")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    assert!(xml.contains("unit=\"millimeter\""));
    assert_eq!(xml.matches("<triangle ").count(), mesh.nf);
}
