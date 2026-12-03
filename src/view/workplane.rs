//! Cast a directional footprint onto the finite z=0 bed. Clipping is in
//! world coordinates so the shadow does not slide when the camera orbits.
use super::*;
pub(super) const HALF: f64 = 60.;
fn cast([x, y, z]: [f64; 3]) -> [f64; 3] {
    [x + 0.26 * z, y + 0.16 * z, z]
}
fn clip(poly: &mut Vec<[f64; 3]>, axis: usize, sign: f64, limit: f64) {
    let dist = |p: [f64; 3]| limit - sign * p[axis];
    if poly.iter().all(|p| dist(*p) >= 0.) {
        return;
    }
    let mut clipped = Vec::new();
    let mut a = *poly.last().unwrap();
    for &b in poly.iter() {
        let (da, db) = (dist(a), dist(b));
        if (da < 0.) != (db < 0.) {
            let t = da / (da - db);
            clipped.push(std::array::from_fn(|j| a[j] + (b[j] - a[j]) * t));
        }
        if db >= 0. {
            clipped.push(b);
        }
        a = b;
    }
    *poly = clipped;
}
fn inside(p: [f64; 3]) -> bool {
    p[2] >= 0. && p[0].abs() <= HALF && p[1].abs() <= HALF
}
pub(super) fn add_shadow(
    out: &mut egui::Mesh,
    m: &Manifold,
    camera: &Camera,
    origin: Pos2,
    color: Color32,
) {
    let at = |v: [f64; 3]| camera.project([v[0], v[1], 0.], origin).0;
    let verts: Vec<_> = m.ps.iter().map(|p| cast(p.to_array())).collect();
    let start = out.vertices.len() as u32;
    for &p in &verts {
        out.colored_vertex(at(p), color);
    }
    for (i, f) in m.hs.chunks_exact(3).enumerate() {
        let n = m.fns[i];
        if n.z - 0.26 * n.x - 0.16 * n.y <= 0. {
            continue;
        }
        let ix = [f[0].tail, f[1].tail, f[2].tail];
        let pts = ix.map(|j| verts[j]);
        if pts.into_iter().all(inside) {
            out.indices.extend(ix.map(|j| start + j as u32));
            continue;
        }
        let mut poly = pts.to_vec();
        for (axis, sign, limit) in [
            (2, -1., 0.),
            (0, 1., HALF),
            (0, -1., HALF),
            (1, 1., HALF),
            (1, -1., HALF),
        ] {
            clip(&mut poly, axis, sign, limit);
            if poly.is_empty() {
                break;
            }
        }
        let base = out.vertices.len() as u32;
        for &p in &poly {
            out.colored_vertex(at(p), color);
        }
        for j in 2..poly.len() as u32 {
            out.add_triangle(base, base + j - 1, base + j);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn footprint_contacts_stay_fixed_and_raised_points_cast_onto_bed() {
        assert_eq!(cast([4., 6., 0.]), [4., 6., 0.]);
        let v = cast([4., 6., 10.]);
        assert!((v[0] - 6.6).abs() < 1e-9);
        let mut poly = vec![[59., 0., 1.], [62., 0., 1.], [59., 2., -1.]];
        clip(&mut poly, 0, 1., HALF);
        clip(&mut poly, 2, -1., 0.);
        assert!(poly.iter().copied().all(inside));
        assert!(poly.iter().any(|p| p[0] == HALF));
        assert!(poly.iter().any(|p| p[2] == 0.));
    }
}
