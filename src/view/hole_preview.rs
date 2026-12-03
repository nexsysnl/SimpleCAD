//! Derived display geometry only. Original meshes still drive grips, groups and export.
use super::*;
use boolmesh::prelude::{OpType, compute_boolean};
use std::collections::BTreeMap;
pub(crate) type MeshEntry = (Object, Result<Vec<(bool, Manifold)>, String>);
#[derive(Default)]
pub(crate) struct HolePreview {
    pub cuts: BTreeMap<(usize, usize), Manifold>,
    pub error: Option<String>,
    pub disabled: bool,
    pub active: bool,
}
impl HolePreview {
    pub fn rebuild(&mut self, entries: &[MeshEntry]) {
        self.cuts.clear();
        self.error = None;
        self.active = !self.disabled;
        if self.disabled {
            return;
        }
        let holes: Vec<_> = entries
            .iter()
            .filter(|(o, _)| o.hole)
            .filter_map(|(_, res)| res.as_ref().ok())
            .flatten()
            .filter(|(hole, _)| *hole)
            .map(|(_, m)| m)
            .collect();
        if holes.is_empty() {
            return;
        }
        for (i, (_, res)) in entries.iter().enumerate() {
            let Ok(pieces) = res else { continue };
            for (j, (is_hole, solid)) in pieces.iter().enumerate() {
                if *is_hole {
                    continue;
                }
                let mut cut = None;
                for &hole in &holes {
                    let m = cut.as_ref().unwrap_or(solid);
                    if m.nf == 0 {
                        break;
                    }
                    if !m.bb.min.cmplt(hole.bb.max).all() || !hole.bb.min.cmplt(m.bb.max).all() {
                        continue;
                    }
                    match compute_boolean(m, hole, OpType::Subtract) {
                        Ok(next) => cut = Some(next),
                        Err(e) => {
                            self.error = Some(e);
                            cut = None;
                            break;
                        }
                    }
                }
                if let Some(m) = cut {
                    self.cuts.insert((i, j), m);
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn entry(o: Object) -> MeshEntry {
        let m = o.meshes();
        (o, m)
    }
    #[test]
    fn blind_cut_is_preview_only() {
        let block = Object {
            basis: Default::default(),
            shape: Shape::Box([10.; 3]),
            pos: [0.; 3],
            hole: false,
        };
        let mut tool = Object {
            basis: Default::default(),
            shape: Shape::Box([4., 4., 10.]),
            pos: [0., 0., 5.],
            hole: true,
        };
        let mut scene = vec![entry(block), entry(tool.clone())];
        let mut p = HolePreview::default();
        p.rebuild(&scene);
        let vol = |m: &Manifold| {
            m.hs.chunks_exact(3)
                .map(|f| m.ps[f[0].tail].dot(m.ps[f[1].tail].cross(m.ps[f[2].tail])) / 6.)
                .sum::<f64>()
        };
        assert!((vol(&p.cuts[&(0, 0)]) - 920.).abs() < 1e-7);
        assert!((vol(&scene[0].1.as_ref().unwrap()[0].1) - 1000.).abs() < 1e-7);
        tool.pos[0] = 20.;
        scene[1] = entry(tool);
        p.rebuild(&scene);
        assert!(p.cuts.is_empty());
    }
}
