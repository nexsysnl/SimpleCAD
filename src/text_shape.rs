//! Editable, extruded outlines from portable, bundled fonts.
use crate::palette::text;
#[cfg(test)]
mod tests;
use boolmesh::prelude::*;
use std::{
    collections::HashMap,
    sync::{Arc, LazyLock, Mutex},
};
use ttf_parser::{Face, OutlineBuilder};
type P = [f64; 2];
mod catalog;
pub use catalog::Typeface;
#[derive(Default)]
struct Outline {
    rings: Vec<Vec<P>>,
    path: Vec<P>,
}
impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.close();
        self.line_to(x, y)
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.path.push([x as f64, y as f64]);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let a = *self.path.last().unwrap();
        let b = [x1 as f64, y1 as f64];
        let c = [x as f64, y as f64];
        let n = ((0..2)
            .map(|i| (a[i] - 2. * b[i] + c[i]).abs())
            .fold(0., f64::max)
            / 8.)
            .sqrt()
            .ceil()
            .clamp(2., 24.) as usize;
        for j in 1..=n {
            let t = j as f64 / n as f64;
            self.path.push(std::array::from_fn(|i| {
                (1. - t).powi(2) * a[i] + 2. * (1. - t) * t * b[i] + t * t * c[i]
            }));
        }
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let a = *self.path.last().unwrap();
        for j in 1..=16 {
            let t = j as f64 / 16.;
            let u = 1. - t;
            self.path.push(std::array::from_fn(|i| {
                u * u * u * a[i]
                    + 3. * u * u * t * [x1, y1][i] as f64
                    + 3. * u * t * t * [x2, y2][i] as f64
                    + t * t * t * [x, y][i] as f64
            }));
        }
    }
    fn close(&mut self) {
        let mut p = std::mem::take(&mut self.path);
        p.dedup();
        if p.first() == p.last() {
            p.pop();
        }
        while p.len() > 2 {
            let n = p.len();
            let Some(i) =
                (0..n).find(|&i| cross(p[(i + n - 1) % n], p[i], p[(i + 1) % n]).abs() < 1e-7)
            else {
                break;
            };
            p.remove(i);
        }
        if p.len() > 2 {
            self.rings.push(p);
        }
    }
}
fn cross(a: P, b: P, c: P) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}
fn area(p: &[P]) -> f64 {
    (1..p.len() - 1).map(|i| cross(p[0], p[i], p[i + 1])).sum()
}
fn contains(poly: &[P], p: P) -> bool {
    let mut odd = false;
    let mut a = *poly.last().unwrap();
    for &b in poly {
        if (a[1] > p[1]) != (b[1] > p[1])
            && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]
        {
            odd = !odd;
        }
        a = b;
    }
    odd
}
// Ear-clip each simple loop, then subtract its immediate child loops. This
// preserves counters without inserting artificial bridges in the exported caps.
fn prism(mut p: Vec<P>, hole: bool) -> Result<Manifold, String> {
    if area(&p) < 0. {
        p.reverse()
    }
    let n = p.len();
    let mut ix = Vec::new();
    let mut vs = Vec::new();
    for z in if hole { [-1., 2.] } else { [0., 1.] } {
        for q in &p {
            vs.extend([q[0], q[1], z]);
        }
    }
    for i in 0..n {
        let j = (i + 1) % n;
        ix.extend([i, j, j + n, i, j + n, i + n]);
    }
    let mut ring = (0..n).collect::<Vec<_>>();
    while ring.len() >= 3 {
        let len = ring.len();
        let mut found = false;
        for k in 0..len {
            let [a, b, c] = [(k + len - 1) % len, k, (k + 1) % len].map(|j| ring[j]);
            if cross(p[a], p[b], p[c]) <= 1e-8 {
                continue;
            }
            if ring.iter().any(|&i| {
                i != a
                    && i != b
                    && i != c
                    && [(a, b), (b, c), (c, a)]
                        .iter()
                        .all(|&(u, v)| cross(p[u], p[v], p[i]) >= -1e-8)
            }) {
                continue;
            }
            ix.extend([a, c, b, a + n, b + n, c + n]);
            ring.remove(k);
            found = true;
            break;
        }
        if !found {
            return Err(text("text_mesh_error").into());
        }
    }
    Manifold::new(&vs, &ix)
}
struct Glyph {
    v: Vec<[f64; 3]>,
    ix: Vec<usize>,
    advance: f64,
}
fn glyph(c: char, font: Typeface) -> Result<Arc<Glyph>, String> {
    static CACHE: LazyLock<Mutex<HashMap<(Typeface, char), Arc<Glyph>>>> =
        LazyLock::new(Default::default);
    if let Some(g) = CACHE.lock().unwrap().get(&(font, c)) {
        return Ok(g.clone());
    }
    let face = font.face();
    let id = face
        .glyph_index(c)
        .ok_or_else(|| text("text_invalid").to_owned())?;
    let mut g = Glyph {
        v: vec![],
        ix: vec![],
        advance: face.glyph_hor_advance(id).unwrap_or(0) as f64,
    };
    if c != ' ' {
        let mut outline = Outline::default();
        face.outline_glyph(id, &mut outline)
            .ok_or_else(|| text("text_invalid").to_owned())?;
        outline.close();
        let mut rings = outline.rings;
        rings.sort_by(|a, b| area(b).abs().total_cmp(&area(a).abs()));
        let parent = (0..rings.len())
            .map(|i| (0..i).rev().find(|&j| contains(&rings[j], rings[i][0])))
            .collect::<Vec<_>>();
        for (i, r) in rings.iter().enumerate() {
            if std::iter::successors(parent[i], |&j| parent[j]).count() % 2 == 1 {
                continue;
            }
            let mut m = prism(r.clone(), false)?;
            for (_, h) in rings
                .iter()
                .enumerate()
                .filter(|(j, _)| parent[*j] == Some(i))
            {
                m = compute_boolean(&m, &prism(h.clone(), true)?, OpType::Subtract)?;
            }
            let base = g.v.len();
            g.v.extend(m.ps.iter().map(|p| p.to_array()));
            g.ix.extend(m.hs.iter().map(|h| base + h.tail));
        }
    }
    let g = Arc::new(g);
    CACHE.lock().unwrap().insert((font, c), g.clone());
    Ok(g)
}
struct Layout {
    points: Vec<[f64; 3]>,
    indices: Vec<usize>,
    lo: P,
    hi: P,
}
fn layout(s: &str, font: Typeface) -> Result<Layout, String> {
    if s.trim().is_empty()
        || s.chars().count() > 48
        || s.chars()
            .any(|c| !((' '..='~').contains(&c) || ('À'..='ÿ').contains(&c)))
    {
        return Err(text("text_invalid").into());
    }
    let mut l = Layout {
        points: vec![],
        indices: vec![],
        lo: [f64::INFINITY; 2],
        hi: [f64::NEG_INFINITY; 2],
    };
    let mut x = 0.;
    for c in s.chars() {
        let g = glyph(c, font).map_err(|e| format!("{} ({c}): {e}", text("text_mesh_error")))?;
        let base = l.points.len();
        for &[xx, y, z] in &g.v {
            let p = [x + xx, y, z];
            for i in 0..2 {
                l.lo[i] = l.lo[i].min(p[i]);
                l.hi[i] = l.hi[i].max(p[i]);
            }
            l.points.push(p);
        }
        l.indices.extend(g.ix.iter().map(|j| j + base));
        x += g.advance;
    }
    Ok(l)
}
pub fn extents(s: &str, font: Typeface) -> Result<P, String> {
    let l = layout(s, font)?;
    Ok(std::array::from_fn(|i| l.hi[i] - l.lo[i]))
}
pub fn mesh(s: &str, d: [f64; 3], p: [f64; 3], font: Typeface) -> Result<Manifold, String> {
    if d.iter().any(|v| !(0.1..=1000.).contains(v)) {
        return Err(text("text_size_error").into());
    }
    let l = layout(s, font)?;
    let mut vs = Vec::with_capacity(l.points.len() * 3);
    for v in l.points {
        for i in 0..2 {
            vs.push(p[i] + d[i] * ((v[i] - l.lo[i]) / (l.hi[i] - l.lo[i]) - 0.5));
        }
        vs.push(p[2] + d[2] * v[2]);
    }
    Manifold::new(&vs, &l.indices)
}
