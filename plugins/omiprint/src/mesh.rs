//! Closed triangle meshes, as SolidCraft's `model.mesh` gives a body's (corners shared, triangles
//! wound outward), in world millimetres: their sections by a plane, their halves on either side of
//! one (capped, so each half is closed again), their connected parts, their principal axes, and a
//! grid that finds where a ray first meets the surface. Pure geometry: the print check and the split
//! planner work on these, and are tested natively.

use crate::geom::{add, cross, dot, norm, scale, sub, unit, V3};
use omicore::model::Place;
use omicore::outline::P;
use serde_json::Value;
use std::collections::HashMap;

/// A closed triangle mesh: positions, and triangles of three indices each, wound so that their
/// normals point out of the solid.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub p: Vec<V3>,
    pub t: Vec<[u32; 3]>,
}

/// Two directions square to `n` and to each other, with u × v = n: a plane's own axes.
pub fn basis(n: V3) -> (V3, V3) {
    let n = unit(n).unwrap_or([0.0, 0.0, 1.0]);
    let helper = if n[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let u = unit(sub(helper, scale(n, dot(helper, n)))).unwrap_or([0.0, 1.0, 0.0]);
    (u, cross(n, u))
}

impl Mesh {
    /// The mesh in `model.mesh`'s reply, its positions in the component's own frame taken into
    /// the world by the component's placement `place`. `None` for a reply that does not read.
    pub fn from_reply(reply: &Value, place: &Place) -> Option<Mesh> {
        let p: Vec<V3> = reply
            .get("positions")?
            .as_array()?
            .iter()
            .map(|v| {
                let a = v.as_array()?;
                Some(place.point([a.first()?.as_f64()?, a.get(1)?.as_f64()?, a.get(2)?.as_f64()?]))
            })
            .collect::<Option<_>>()?;
        let t: Vec<[u32; 3]> = reply
            .get("triangles")?
            .as_array()?
            .iter()
            .map(|v| {
                let a = v.as_array()?;
                let i = |k: usize| a.get(k)?.as_u64().and_then(|x| u32::try_from(x).ok());
                Some([i(0)?, i(1)?, i(2)?])
            })
            .collect::<Option<_>>()?;
        let n = p.len() as u32;
        (!t.is_empty() && t.iter().all(|tri| tri.iter().all(|&k| k < n))).then_some(Mesh { p, t })
    }

    /// The mesh moved by `place`.
    pub fn moved(&self, place: &Place) -> Mesh {
        Mesh { p: self.p.iter().map(|q| place.point(*q)).collect(), t: self.t.clone() }
    }

    pub fn corners(&self, i: usize) -> [V3; 3] {
        self.t[i].map(|k| self.p[k as usize])
    }

    /// Triangle `i`'s normal scaled by twice its area.
    fn raw_normal(&self, i: usize) -> V3 {
        let [a, b, c] = self.corners(i);
        cross(sub(b, a), sub(c, a))
    }

    /// Triangle `i`'s outward unit normal; zero for a triangle with no area.
    pub fn normal(&self, i: usize) -> V3 {
        unit(self.raw_normal(i)).unwrap_or([0.0; 3])
    }

    pub fn tri_area(&self, i: usize) -> f64 {
        norm(self.raw_normal(i)) / 2.0
    }

    pub fn centroid(&self, i: usize) -> V3 {
        let [a, b, c] = self.corners(i);
        scale(add(add(a, b), c), 1.0 / 3.0)
    }

    pub fn area(&self) -> f64 {
        (0..self.t.len()).map(|i| self.tri_area(i)).sum()
    }

    /// The volume enclosed: positive for a closed mesh wound outward.
    pub fn volume(&self) -> f64 {
        (0..self.t.len())
            .map(|i| {
                let [a, b, c] = self.corners(i);
                dot(a, cross(b, c)) / 6.0
            })
            .sum()
    }

    /// The centre of the enclosed volume.
    pub fn centre(&self) -> V3 {
        let (mut v, mut m) = (0.0, [0.0; 3]);
        for i in 0..self.t.len() {
            let [a, b, c] = self.corners(i);
            let w = dot(a, cross(b, c)) / 6.0;
            v += w;
            m = add(m, scale(add(add(a, b), c), w / 4.0));
        }
        if v.abs() < 1e-12 {
            let (lo, hi) = self.bbox();
            return scale(add(lo, hi), 0.5);
        }
        scale(m, 1.0 / v)
    }

    pub fn bbox(&self) -> (V3, V3) {
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for q in &self.p {
            for k in 0..3 {
                lo[k] = lo[k].min(q[k]);
                hi[k] = hi[k].max(q[k]);
            }
        }
        (lo, hi)
    }

    /// The least and the most of `dot(p, d)` over the corners.
    pub fn range(&self, d: V3) -> (f64, f64) {
        self.p.iter().map(|q| dot(*q, d)).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| (lo.min(x), hi.max(x)))
    }

    /// The length of the box round the mesh's corners, corner to corner.
    pub fn diagonal(&self) -> f64 {
        let (lo, hi) = self.bbox();
        norm(sub(hi, lo))
    }

    /// For each triangle and each of its edges (corner k to corner k + 1), the triangle across it.
    /// The edges are found in a sorted list, not hashed: a plugin's hashing is slow, and a body's
    /// check asks for them on every way up it tries.
    pub fn neighbours(&self) -> Vec<[Option<usize>; 3]> {
        let mut by_edge: Vec<(u32, u32, usize)> = Vec::with_capacity(self.t.len() * 3);
        for (i, t) in self.t.iter().enumerate() {
            for k in 0..3 {
                by_edge.push((t[k], t[(k + 1) % 3], i));
            }
        }
        // The last of an edge's triangles, as a map's last insert would be.
        by_edge.sort_unstable();
        let across = |a: u32, b: u32| {
            let end = by_edge.partition_point(|e| (e.0, e.1) <= (a, b));
            (end > 0 && (by_edge[end - 1].0, by_edge[end - 1].1) == (a, b)).then(|| by_edge[end - 1].2)
        };
        self.t.iter().map(|t| [0, 1, 2].map(|k| across(t[(k + 1) % 3], t[k]))).collect()
    }

    /// Only the corners the triangles use, renumbered.
    fn compact(p: &[V3], t: Vec<[u32; 3]>) -> Mesh {
        let mut map: HashMap<u32, u32> = HashMap::new();
        let mut out_p = Vec::new();
        let t = t
            .into_iter()
            .map(|tri| {
                tri.map(|k| {
                    *map.entry(k).or_insert_with(|| {
                        out_p.push(p[k as usize]);
                        (out_p.len() - 1) as u32
                    })
                })
            })
            .collect();
        Mesh { p: out_p, t }
    }

    /// The mesh's connected parts: triangles that share corners belong together.
    pub fn components(&self) -> Vec<Mesh> {
        let mut parent: Vec<usize> = (0..self.p.len()).collect();
        fn find(parent: &mut [usize], mut x: usize) -> usize {
            while parent[x] != x {
                parent[x] = parent[parent[x]];
                x = parent[x];
            }
            x
        }
        for t in &self.t {
            let a = find(&mut parent, t[0] as usize);
            for &k in &t[1..] {
                let b = find(&mut parent, k as usize);
                if a != b {
                    parent[b] = a;
                }
            }
        }
        let mut groups: Vec<(usize, Vec<[u32; 3]>)> = Vec::new();
        for t in &self.t {
            let root = find(&mut parent, t[0] as usize);
            match groups.iter_mut().find(|(r, _)| *r == root) {
                Some((_, g)) => g.push(*t),
                None => groups.push((root, vec![*t])),
            }
        }
        groups.into_iter().map(|(_, t)| Mesh::compact(&self.p, t)).collect()
    }

    /// The signed distance of each corner from the plane `dot(x, n) = o`, the plane moved a hair
    /// when a corner lies on it, so that every edge crosses it cleanly. Returns the distances and
    /// the plane's offset as used.
    fn distances(&self, n: V3, o: f64) -> (Vec<f64>, f64) {
        let size = self.diagonal().max(1.0);
        let mut o = o;
        for k in 0..8 {
            let d: Vec<f64> = self.p.iter().map(|q| dot(*q, n) - o).collect();
            if d.iter().all(|x| x.abs() > 1e-9 * size) || k == 7 {
                return (d, o);
            }
            o += 1e-6 * size * if k % 2 == 0 { 1.0 } else { -2.0 };
        }
        unreachable!()
    }

    /// The section by the plane `dot(x, n) = o`: closed loops of points, outer boundaries
    /// counter-clockwise and holes clockwise seen from the side `n` points to.
    pub fn section(&self, n: V3, o: f64) -> Vec<Vec<V3>> {
        let n = unit(n).unwrap_or([0.0, 0.0, 1.0]);
        let (d, _) = self.distances(n, o);
        let mut points: Vec<V3> = Vec::new();
        let mut at: HashMap<(u32, u32), u32> = HashMap::new();
        let mut next: HashMap<u32, u32> = HashMap::new();
        for t in &self.t {
            let above = t.map(|k| d[k as usize] > 0.0);
            if above[0] == above[1] && above[1] == above[2] {
                continue;
            }
            let lone = (0..3).find(|&k| above[k] != above[(k + 1) % 3] && above[k] != above[(k + 2) % 3]).unwrap();
            let (a, b, c) = (t[lone], t[(lone + 1) % 3], t[(lone + 2) % 3]);
            let mut cross_at = |i: u32, j: u32| -> u32 {
                let key = (i.min(j), i.max(j));
                *at.entry(key).or_insert_with(|| {
                    let (di, dj) = (d[i as usize], d[j as usize]);
                    let s = di / (di - dj);
                    points.push(add(self.p[i as usize], scale(sub(self.p[j as usize], self.p[i as usize]), s)));
                    (points.len() - 1) as u32
                })
            };
            let (xab, xca) = (cross_at(a, b), cross_at(c, a));
            // The boundary of the side below, as its triangles run along the plane; reversed, it
            // runs round the cap below counter-clockwise from above.
            if above[lone] {
                next.insert(xca, xab);
            } else {
                next.insert(xab, xca);
            }
        }
        let mut loops = Vec::new();
        let mut done: std::collections::HashSet<u32> = std::collections::HashSet::new();
        let mut starts: Vec<u32> = next.keys().copied().collect();
        starts.sort_unstable();
        for start in starts {
            if done.contains(&start) {
                continue;
            }
            let mut ring = vec![start];
            done.insert(start);
            let mut k = start;
            while let Some(&m) = next.get(&k) {
                if m == start || done.contains(&m) {
                    break;
                }
                ring.push(m);
                done.insert(m);
                k = m;
            }
            if ring.len() >= 3 {
                ring.reverse();
                loops.push(ring.into_iter().map(|i| points[i as usize]).collect());
            }
        }
        loops
    }

    /// The mesh cut by the plane `dot(x, n) = o` into the part below it and the part above it,
    /// each closed again by a cap on the plane.
    pub fn cut(&self, n: V3, o: f64) -> (Mesh, Mesh) {
        let n = unit(n).unwrap_or([0.0, 0.0, 1.0]);
        let (d, o) = self.distances(n, o);
        let mut p = self.p.clone();
        let mut at: HashMap<(u32, u32), u32> = HashMap::new();
        let (mut below, mut above): (Vec<[u32; 3]>, Vec<[u32; 3]>) = (Vec::new(), Vec::new());
        let mut next: HashMap<u32, u32> = HashMap::new();
        for t in &self.t {
            let up = t.map(|k| d[k as usize] > 0.0);
            if up[0] == up[1] && up[1] == up[2] {
                if up[0] {
                    above.push(*t);
                } else {
                    below.push(*t);
                }
                continue;
            }
            let lone = (0..3).find(|&k| up[k] != up[(k + 1) % 3] && up[k] != up[(k + 2) % 3]).unwrap();
            let (a, b, c) = (t[lone], t[(lone + 1) % 3], t[(lone + 2) % 3]);
            let mut cross_at = |i: u32, j: u32| -> u32 {
                let key = (i.min(j), i.max(j));
                *at.entry(key).or_insert_with(|| {
                    let (di, dj) = (d[i as usize], d[j as usize]);
                    let s = di / (di - dj);
                    let q = add(p[i as usize], scale(sub(p[j as usize], p[i as usize]), s));
                    p.push(q);
                    (p.len() - 1) as u32
                })
            };
            let (xab, xca) = (cross_at(a, b), cross_at(c, a));
            let (lone_side, other_side) = if up[lone] { (&mut above, &mut below) } else { (&mut below, &mut above) };
            lone_side.push([a, xab, xca]);
            other_side.push([xab, b, c]);
            other_side.push([xab, c, xca]);
            if up[lone] {
                next.insert(xca, xab);
            } else {
                next.insert(xab, xca);
            }
        }
        // The caps: the loops of the side below's boundary, reversed, run counter-clockwise from
        // above round its cap, whose outward normal is n; the side above's cap is the same,
        // turned over.
        let (e1, e2) = basis(n);
        let flat = |q: V3| -> P { [dot(q, e1), dot(q, e2)] };
        let mut loops: Vec<Vec<u32>> = Vec::new();
        let mut done: std::collections::HashSet<u32> = std::collections::HashSet::new();
        let mut starts: Vec<u32> = next.keys().copied().collect();
        starts.sort_unstable();
        for start in starts {
            if done.contains(&start) {
                continue;
            }
            let mut ring = vec![start];
            done.insert(start);
            let mut k = start;
            while let Some(&m) = next.get(&k) {
                if m == start || done.contains(&m) {
                    break;
                }
                ring.push(m);
                done.insert(m);
                k = m;
            }
            if ring.len() >= 3 {
                ring.reverse();
                loops.push(ring);
            }
        }
        let _ = o;
        for tri in cap(&loops, &|i| flat(p[i as usize])) {
            below.push(tri);
            above.push([tri[0], tri[2], tri[1]]);
        }
        (Mesh::compact(&p, below), Mesh::compact(&p, above))
    }

    /// The principal axes of the surface, its area spread most along the first: three unit
    /// directions, square to each other.
    pub fn axes(&self) -> [V3; 3] {
        let total = self.area().max(1e-12);
        let mut c = [0.0; 3];
        for i in 0..self.t.len() {
            c = add(c, scale(self.centroid(i), self.tri_area(i) / total));
        }
        // Each triangle's second moment over its area: A/12 (Σ vᵢvᵢᵀ + s sᵀ), s = Σ vᵢ.
        let mut m = [[0.0; 3]; 3];
        for i in 0..self.t.len() {
            let w = self.tri_area(i) / total / 12.0;
            let v = self.corners(i).map(|corner| sub(corner, c));
            let s = add(add(v[0], v[1]), v[2]);
            for r in 0..3 {
                for col in 0..3 {
                    m[r][col] += w * (v.iter().map(|q| q[r] * q[col]).sum::<f64>() + s[r] * s[col]);
                }
            }
        }
        let (values, vectors) = eigen(m);
        let mut order = [0, 1, 2];
        order.sort_by(|a, b| values[*b].total_cmp(&values[*a]));
        order.map(|k| unit(vectors[k]).unwrap_or([0.0, 0.0, 1.0]))
    }
}

/// The eigenvalues and eigenvectors of a symmetric 3 × 3 matrix, by Jacobi's rotations.
fn eigen(mut a: [[f64; 3]; 3]) -> ([f64; 3], [V3; 3]) {
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..50 {
        let (mut p, mut q, mut big) = (0, 1, 0.0);
        for (i, j) in [(0, 1), (0, 2), (1, 2)] {
            if a[i][j].abs() > big {
                (p, q, big) = (i, j, a[i][j].abs());
            }
        }
        if big < 1e-15 {
            break;
        }
        let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
        let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
        let t = if theta == 0.0 { 1.0 } else { t };
        let c = 1.0 / (t * t + 1.0).sqrt();
        let s = t * c;
        let mut b = a;
        for k in 0..3 {
            b[k][p] = c * a[k][p] - s * a[k][q];
            b[k][q] = s * a[k][p] + c * a[k][q];
        }
        let mut d = b;
        for k in 0..3 {
            d[p][k] = c * b[p][k] - s * b[q][k];
            d[q][k] = s * b[p][k] + c * b[q][k];
        }
        a = d;
        for row in v.iter_mut() {
            let (x, y) = (row[p], row[q]);
            row[p] = c * x - s * y;
            row[q] = s * x + c * y;
        }
    }
    // The vectors are v's columns.
    let col = |k: usize| [v[0][k], v[1][k], v[2][k]];
    ([a[0][0], a[1][1], a[2][2]], [col(0), col(1), col(2)])
}

// ---- polygons ------------------------------------------------------------------------------

/// Twice a 2D triangle's signed area: positive counter-clockwise.
fn orient(a: P, b: P, c: P) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// A polygon's signed area: positive counter-clockwise.
pub fn signed_area(poly: &[P]) -> f64 {
    let n = poly.len();
    (0..n).map(|i| poly[i][0] * poly[(i + 1) % n][1] - poly[(i + 1) % n][0] * poly[i][1]).sum::<f64>() / 2.0
}

/// Whether `q` lies inside the polygon (even-odd).
pub fn inside(poly: &[P], q: P) -> bool {
    let n = poly.len();
    let mut c = false;
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a[1] > q[1]) != (b[1] > q[1]) {
            let x = a[0] + (q[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
            if q[0] < x {
                c = !c;
            }
        }
    }
    c
}

/// How far `q` is from the segment a–b.
pub fn to_segment(q: P, a: P, b: P) -> f64 {
    let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
    let len2 = ex * ex + ey * ey;
    let s = if len2 > 0.0 { (((q[0] - a[0]) * ex + (q[1] - a[1]) * ey) / len2).clamp(0.0, 1.0) } else { 0.0 };
    ((q[0] - a[0] - s * ex).powi(2) + (q[1] - a[1] - s * ey).powi(2)).sqrt()
}

/// A region of the plane: an outer boundary, counter-clockwise, and its holes, clockwise.
#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    pub outer: Vec<P>,
    pub holes: Vec<Vec<P>>,
}

impl Region {
    pub fn area(&self) -> f64 {
        signed_area(&self.outer) + self.holes.iter().map(|h| signed_area(h)).sum::<f64>()
    }

    /// Whether `q` is in the region: in its outer boundary and in none of its holes.
    pub fn contains(&self, q: P) -> bool {
        inside(&self.outer, q) && !self.holes.iter().any(|h| inside(h, q))
    }

    /// Its boundaries: the outer one first, then the holes'. The region lies on each one's left.
    pub fn loops(&self) -> impl Iterator<Item = &Vec<P>> {
        std::iter::once(&self.outer).chain(self.holes.iter())
    }

    /// How far `q` is from the region's boundary.
    pub fn to_edge(&self, q: P) -> f64 {
        self.loops()
            .flat_map(|l| (0..l.len()).map(move |i| (l[i], l[(i + 1) % l.len()])))
            .map(|(a, b)| to_segment(q, a, b))
            .fold(f64::INFINITY, f64::min)
    }

    /// The point of its boundary nearest `q`: the loop it is on (0 the outer one, then the holes in
    /// order), how far along that loop it is from the loop's first corner, and how far `q` is from it.
    pub fn locate(&self, q: P) -> (usize, f64, f64) {
        let mut best = (0, 0.0, f64::INFINITY);
        for (k, l) in self.loops().enumerate() {
            let mut run = 0.0;
            for i in 0..l.len() {
                let (a, b) = (l[i], l[(i + 1) % l.len()]);
                let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
                let len = ex.hypot(ey);
                let s = if len > 0.0 { (((q[0] - a[0]) * ex + (q[1] - a[1]) * ey) / (len * len)).clamp(0.0, 1.0) } else { 0.0 };
                let d = (q[0] - a[0] - s * ex).hypot(q[1] - a[1] - s * ey);
                if d < best.2 {
                    best = (k, run + s * len, d);
                }
                run += len;
            }
        }
        best
    }

    /// How long loop `k` of its boundary is.
    pub fn loop_length(&self, k: usize) -> f64 {
        self.loops().nth(k).map_or(0.0, |l| (0..l.len()).map(|i| (l[(i + 1) % l.len()][0] - l[i][0]).hypot(l[(i + 1) % l.len()][1] - l[i][1])).sum())
    }

    /// The point `s` along loop `k` of its boundary from the loop's first corner (round and round,
    /// either way), and the boundary's unit normal there, into the region.
    pub fn at(&self, k: usize, s: f64) -> (P, P) {
        let Some(l) = self.loops().nth(k) else { return ([0.0; 2], [0.0; 2]) };
        let total = self.loop_length(k);
        let mut s = if total > 0.0 { s.rem_euclid(total) } else { 0.0 };
        let mut last = (l[0], [0.0; 2]);
        for i in 0..l.len() {
            let (a, b) = (l[i], l[(i + 1) % l.len()]);
            let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
            let len = ex.hypot(ey);
            if len <= 0.0 {
                continue;
            }
            let t = (s / len).min(1.0);
            last = ([a[0] + t * ex, a[1] + t * ey], [-ey / len, ex / len]);
            if s <= len {
                break;
            }
            s -= len;
        }
        last
    }

    /// Whether the disk of radius `r` that touches its boundary at `p`, where the boundary's normal
    /// into it is `d`, lies in the region, give or take a tenth of `r`: a mesh's chords cut a hair
    /// into a disk that touches the curve they follow between their corners.
    pub fn holds_disk(&self, p: P, d: P, r: f64) -> bool {
        let c = [p[0] + r * d[0], p[1] + r * d[1]];
        self.contains(c) && self.to_edge(c) >= 0.9 * r
    }

    /// How wide the region is at its boundary point `p`, where the boundary's normal into it is `d`:
    /// across the largest disk in it that touches the boundary there. A strip's width anywhere along
    /// its sides, however long the strip and whatever else the region holds; less near a corner
    /// that points out.
    pub fn width_at(&self, p: P, d: P) -> f64 {
        let (lo, hi) = self.bounds();
        let (mut fits, mut not) = (0.0, (hi[0] - lo[0]).hypot(hi[1] - lo[1]));
        for _ in 0..40 {
            let r = (fits + not) / 2.0;
            let c = [p[0] + r * d[0], p[1] + r * d[1]];
            if self.contains(c) && self.to_edge(c) >= r - 1e-9 * (1.0 + r) {
                fits = r;
            } else {
                not = r;
            }
        }
        2.0 * fits
    }

    pub fn bounds(&self) -> (P, P) {
        let mut lo = [f64::INFINITY; 2];
        let mut hi = [f64::NEG_INFINITY; 2];
        for q in &self.outer {
            lo = [lo[0].min(q[0]), lo[1].min(q[1])];
            hi = [hi[0].max(q[0]), hi[1].max(q[1])];
        }
        (lo, hi)
    }
}

/// Loops in the plane (outer boundaries counter-clockwise, holes clockwise) grouped into regions:
/// each hole goes with the smallest outer boundary round it.
pub fn regions(loops: &[Vec<P>]) -> Vec<Region> {
    let mut out: Vec<Region> = loops.iter().filter(|l| signed_area(l) > 0.0).map(|l| Region { outer: l.clone(), holes: Vec::new() }).collect();
    for hole in loops.iter().filter(|l| signed_area(l) < 0.0) {
        let q = hole[0];
        let owner = out.iter_mut().filter(|r| inside(&r.outer, q)).min_by(|a, b| signed_area(&a.outer).total_cmp(&signed_area(&b.outer)));
        if let Some(r) = owner {
            r.holes.push(hole.clone());
        }
    }
    out
}

/// Triangles covering the loops' regions (outer boundaries counter-clockwise, holes clockwise, by
/// the corner indices `at` takes to the plane), each counter-clockwise: holes are bridged to their
/// boundary and the result clipped ear by ear.
fn cap(loops: &[Vec<u32>], at: &dyn Fn(u32) -> P) -> Vec<[u32; 3]> {
    let area = |l: &Vec<u32>| signed_area(&l.iter().map(|&i| at(i)).collect::<Vec<_>>());
    let outers: Vec<&Vec<u32>> = loops.iter().filter(|l| area(l) > 0.0).collect();
    let holes: Vec<&Vec<u32>> = loops.iter().filter(|l| area(l) < 0.0).collect();
    let mut owned: Vec<Vec<&Vec<u32>>> = vec![Vec::new(); outers.len()];
    for h in holes {
        let q = at(h[0]);
        let owner = (0..outers.len())
            .filter(|&k| inside(&outers[k].iter().map(|&i| at(i)).collect::<Vec<_>>(), q))
            .min_by(|&a, &b| area(outers[a]).total_cmp(&area(outers[b])));
        if let Some(k) = owner {
            owned[k].push(h);
        }
    }
    let mut out = Vec::new();
    for (outer, holes) in outers.into_iter().zip(owned) {
        let ring = bridge(outer.clone(), holes, at);
        out.extend(clip_ears(ring, at));
    }
    out
}

/// One ring with each hole joined to the outer boundary by a two-way cut (Eberly's method): from
/// the hole's rightmost corner to a corner of the ring it can see.
fn bridge(mut ring: Vec<u32>, mut holes: Vec<&Vec<u32>>, at: &dyn Fn(u32) -> P) -> Vec<u32> {
    let right = |h: &Vec<u32>| h.iter().map(|&i| at(i)[0]).fold(f64::NEG_INFINITY, f64::max);
    holes.sort_by(|a, b| right(b).total_cmp(&right(a)));
    for hole in holes {
        let hi = (0..hole.len()).max_by(|&a, &b| at(hole[a])[0].total_cmp(&at(hole[b])[0])).unwrap();
        let m = at(hole[hi]);
        // The nearest edge the ray from m along +x meets, and its corner with the larger x.
        let n = ring.len();
        let mut best: Option<(f64, usize)> = None;
        for k in 0..n {
            let (a, b) = (at(ring[k]), at(ring[(k + 1) % n]));
            if (a[1] - m[1]) * (b[1] - m[1]) > 0.0 || (a[1] - b[1]).abs() < 1e-15 {
                continue;
            }
            let x = a[0] + (m[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
            if x >= m[0] - 1e-12 && best.is_none_or(|(bx, _)| x < bx) {
                best = Some((x, if a[0] > b[0] { k } else { (k + 1) % n }));
            }
        }
        let Some((ix, mut pick)) = best else { continue };
        let i_pt = [ix, m[1]];
        let p = at(ring[pick]);
        // A corner of the ring inside the triangle m, i, p would block the view: take the one
        // nearest the ray's direction instead.
        let (mut best_angle, mut best_dist) = (f64::INFINITY, f64::INFINITY);
        for k in 0..n {
            let q = at(ring[k]);
            if ring[k] == ring[pick] {
                continue;
            }
            let tri = [m, i_pt, p];
            let o = orient(tri[0], tri[1], tri[2]);
            let s = o.signum();
            let within = s * orient(tri[0], tri[1], q) >= 0.0 && s * orient(tri[1], tri[2], q) >= 0.0 && s * orient(tri[2], tri[0], q) >= 0.0;
            if within && o.abs() > 1e-18 {
                let angle = (q[1] - m[1]).abs().atan2(q[0] - m[0]);
                let dist = (q[0] - m[0]).hypot(q[1] - m[1]);
                if angle < best_angle - 1e-12 || (angle < best_angle + 1e-12 && dist < best_dist) {
                    (best_angle, best_dist, pick) = (angle, dist, k);
                }
            }
        }
        let mut merged = Vec::with_capacity(ring.len() + hole.len() + 2);
        merged.extend_from_slice(&ring[..=pick]);
        for j in 0..=hole.len() {
            merged.push(hole[(hi + j) % hole.len()]);
        }
        merged.push(ring[pick]);
        merged.extend_from_slice(&ring[pick + 1..]);
        ring = merged;
    }
    ring
}

/// A simple ring, counter-clockwise, cut into triangles ear by ear.
fn clip_ears(mut ring: Vec<u32>, at: &dyn Fn(u32) -> P) -> Vec<[u32; 3]> {
    let mut out = Vec::new();
    let mut guard = 0;
    while ring.len() > 3 && guard < 100_000 {
        guard += 1;
        let n = ring.len();
        let mut clipped = false;
        let mut fallback: Option<(f64, usize)> = None;
        for i in 0..n {
            let (a, b, c) = (ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]);
            let (pa, pb, pc) = (at(a), at(b), at(c));
            let o = orient(pa, pb, pc);
            // A corner on the straight line between its neighbours is clipped at once, as a
            // triangle with no area: the surface stays closed along the edge it lies on.
            let back = (pa[0] - pb[0]) * (pc[0] - pb[0]) + (pa[1] - pb[1]) * (pc[1] - pb[1]);
            if o.abs() <= 1e-9 && back <= 0.0 {
                out.push([a, b, c]);
                ring.remove(i);
                clipped = true;
                break;
            }
            if o <= 1e-18 {
                continue;
            }
            if fallback.is_none_or(|(f, _)| o > f) {
                fallback = Some((o, i));
            }
            let blocked = ring.iter().enumerate().any(|(j, &k)| {
                if j == (i + n - 1) % n || j == i || j == (i + 1) % n || k == a || k == b || k == c {
                    return false;
                }
                let q = at(k);
                orient(pa, pb, q) > 1e-18 && orient(pb, pc, q) > 1e-18 && orient(pc, pa, q) > 1e-18
            });
            if !blocked {
                out.push([a, b, c]);
                ring.remove(i);
                clipped = true;
                break;
            }
        }
        if !clipped {
            // Nothing is an ear (a ring that touches itself, or slivers): take the most convex
            // corner, or drop a corner with no area, so the clipping always ends.
            match fallback {
                Some((_, i)) => {
                    let n = ring.len();
                    out.push([ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]]);
                    ring.remove(i);
                }
                None => {
                    let n = ring.len();
                    out.push([ring[n - 1], ring[0], ring[1]]);
                    ring.remove(0);
                }
            }
        }
    }
    if ring.len() == 3 && orient(at(ring[0]), at(ring[1]), at(ring[2])) > -1e-9 {
        out.push([ring[0], ring[1], ring[2]]);
    }
    out
}

// ---- rays ----------------------------------------------------------------------------------

/// A uniform grid of cells over a mesh, each listing the triangles whose box meets it, so that a
/// ray tests only the triangles along its way.
pub struct Grid {
    lo: V3,
    cell: f64,
    dims: [usize; 3],
    cells: Vec<Vec<u32>>,
}

impl Grid {
    /// About `target` triangles to a cell.
    pub fn new(mesh: &Mesh) -> Grid {
        let (lo, hi) = mesh.bbox();
        let size = sub(hi, lo);
        let volume = size.iter().map(|s| s.max(1e-3)).product::<f64>();
        let cells_wanted = (mesh.t.len() as f64 / 2.0).clamp(1.0, 200_000.0);
        let cell = (volume / cells_wanted).cbrt().max(size.iter().fold(0.0f64, |a, b| a.max(*b)) / 128.0).max(1e-3);
        let dims = [0, 1, 2].map(|k| ((size[k] / cell).floor() as usize + 1).clamp(1, 256));
        let mut cells = vec![Vec::new(); dims[0] * dims[1] * dims[2]];
        for i in 0..mesh.t.len() {
            let [a, b, c] = mesh.corners(i);
            let tlo = [0, 1, 2].map(|k| a[k].min(b[k]).min(c[k]));
            let thi = [0, 1, 2].map(|k| a[k].max(b[k]).max(c[k]));
            let from = [0, 1, 2].map(|k| (((tlo[k] - lo[k]) / cell).floor().max(0.0) as usize).min(dims[k] - 1));
            let to = [0, 1, 2].map(|k| (((thi[k] - lo[k]) / cell).floor().max(0.0) as usize).min(dims[k] - 1));
            for x in from[0]..=to[0] {
                for y in from[1]..=to[1] {
                    for z in from[2]..=to[2] {
                        cells[(z * dims[1] + y) * dims[0] + x].push(i as u32);
                    }
                }
            }
        }
        Grid { lo, cell, dims, cells }
    }

    /// The nearest point along the ray from `from` in the unit direction `dir`, within `max`,
    /// where it meets a triangle that `accept` takes: the distance and the triangle.
    pub fn cast(&self, mesh: &Mesh, from: V3, dir: V3, max: f64, accept: &dyn Fn(usize) -> bool) -> Option<(f64, usize)> {
        let mut cell = [0usize; 3];
        let mut t_max = [f64::INFINITY; 3];
        let mut t_delta = [f64::INFINITY; 3];
        let mut step = [0isize; 3];
        // Where the ray enters the grid's box.
        let (mut t0, mut t1) = (0.0f64, max);
        for k in 0..3 {
            let hi = self.lo[k] + self.dims[k] as f64 * self.cell;
            if dir[k].abs() < 1e-15 {
                if from[k] < self.lo[k] - 1e-9 || from[k] > hi + 1e-9 {
                    return None;
                }
            } else {
                let (a, b) = ((self.lo[k] - from[k]) / dir[k], (hi - from[k]) / dir[k]);
                t0 = t0.max(a.min(b));
                t1 = t1.min(a.max(b));
            }
        }
        if t0 > t1 {
            return None;
        }
        let start = add(from, scale(dir, t0));
        for k in 0..3 {
            let rel = (start[k] - self.lo[k]) / self.cell;
            cell[k] = (rel.floor().max(0.0) as usize).min(self.dims[k] - 1);
            if dir[k] > 1e-15 {
                step[k] = 1;
                t_delta[k] = self.cell / dir[k];
                t_max[k] = t0 + ((cell[k] + 1) as f64 * self.cell + self.lo[k] - start[k]) / dir[k];
            } else if dir[k] < -1e-15 {
                step[k] = -1;
                t_delta[k] = -self.cell / dir[k];
                t_max[k] = t0 + (cell[k] as f64 * self.cell + self.lo[k] - start[k]) / dir[k];
            }
        }
        let mut best: Option<(f64, usize)> = None;
        loop {
            let exit = t_max[0].min(t_max[1]).min(t_max[2]);
            for &i in &self.cells[(cell[2] * self.dims[1] + cell[1]) * self.dims[0] + cell[0]] {
                let i = i as usize;
                if !accept(i) {
                    continue;
                }
                if let Some(t) = hit(mesh, i, from, dir) {
                    if t > 1e-7 && t <= max && best.is_none_or(|(b, _)| t < b) {
                        best = Some((t, i));
                    }
                }
            }
            if let Some((t, _)) = best {
                if t <= exit + 1e-9 {
                    return best;
                }
            }
            if exit > t1 {
                return best.filter(|(t, _)| *t <= max);
            }
            let k = if t_max[0] <= t_max[1] && t_max[0] <= t_max[2] { 0 } else if t_max[1] <= t_max[2] { 1 } else { 2 };
            let next = cell[k] as isize + step[k];
            if next < 0 || next >= self.dims[k] as isize {
                return best.filter(|(t, _)| *t <= max);
            }
            cell[k] = next as usize;
            t_max[k] += t_delta[k];
        }
    }
}

/// Where the ray from `from` along `dir` meets triangle `i` (Möller and Trumbore), as a distance.
fn hit(mesh: &Mesh, i: usize, from: V3, dir: V3) -> Option<f64> {
    let [a, b, c] = mesh.corners(i);
    let (e1, e2) = (sub(b, a), sub(c, a));
    let h = cross(dir, e2);
    let det = dot(e1, h);
    if det.abs() < 1e-14 {
        return None;
    }
    let s = sub(from, a);
    let u = dot(s, h) / det;
    if !(-1e-9..=1.0 + 1e-9).contains(&u) {
        return None;
    }
    let q = cross(s, e1);
    let v = dot(dir, q) / det;
    if v < -1e-9 || u + v > 1.0 + 1e-9 {
        return None;
    }
    Some(dot(e2, q) / det)
}

/// A box from `lo` to `hi` as a closed mesh: a test shape, and the shape of a box the planner
/// knows only by its corners.
pub fn cuboid(lo: V3, hi: V3) -> Mesh {
    let (a, b) = (lo, hi);
    let p = vec![[a[0], a[1], a[2]], [b[0], a[1], a[2]], [b[0], b[1], a[2]], [a[0], b[1], a[2]], [a[0], a[1], b[2]], [b[0], a[1], b[2]], [b[0], b[1], b[2]], [a[0], b[1], b[2]]];
    let t = vec![[0, 2, 1], [0, 3, 2], [4, 5, 6], [4, 6, 7], [0, 1, 5], [0, 5, 4], [1, 2, 6], [1, 6, 5], [2, 3, 7], [2, 7, 6], [3, 0, 4], [3, 4, 7]];
    Mesh { p, t }
}

/// An outline in the XY plane, counter-clockwise, pushed from `z0` to `z1`: a closed prism.
pub fn prism(outline: &[P], z0: f64, z1: f64) -> Mesh {
    let n = outline.len() as u32;
    let mut p: Vec<V3> = outline.iter().map(|q| [q[0], q[1], z0]).collect();
    p.extend(outline.iter().map(|q| [q[0], q[1], z1]));
    let mut t = Vec::new();
    for i in 0..n {
        let j = (i + 1) % n;
        t.push([i, j, n + j]);
        t.push([i, n + j, n + i]);
    }
    let ring: Vec<u32> = (0..n).collect();
    let at = |i: u32| outline[(i % n) as usize];
    for tri in clip_ears(ring.clone(), &at) {
        t.push([tri[0], tri[2], tri[1]]);
        t.push([tri[0] + n, tri[1] + n, tri[2] + n]);
    }
    Mesh { p, t }
}

/// A cylinder of radius `r` round the axis from `a` to `b`, `sides` flats round: a closed mesh.
pub fn cylinder(a: V3, b: V3, r: f64, sides: usize) -> Mesh {
    let axis = unit(sub(b, a)).unwrap_or([0.0, 0.0, 1.0]);
    let (u, v) = basis(axis);
    let mut p = Vec::new();
    for end in [a, b] {
        for k in 0..sides {
            let ang = std::f64::consts::TAU * k as f64 / sides as f64;
            p.push(add(end, add(scale(u, r * ang.cos()), scale(v, r * ang.sin()))));
        }
    }
    p.push(a);
    p.push(b);
    let (n, ca, cb) = (sides as u32, 2 * sides as u32, 2 * sides as u32 + 1);
    let mut t = Vec::new();
    for i in 0..n {
        let j = (i + 1) % n;
        t.push([i, j, n + j]);
        t.push([i, n + j, n + i]);
        t.push([ca, j, i]);
        t.push([cb, n + i, n + j]);
    }
    Mesh { p, t }
}

/// The union of meshes that do not meet: one mesh holding them all.
pub fn join(parts: &[Mesh]) -> Mesh {
    let mut out = Mesh::default();
    for m in parts {
        let base = out.p.len() as u32;
        out.p.extend(&m.p);
        out.t.extend(m.t.iter().map(|t| t.map(|k| k + base)));
    }
    out
}

/// A mesh with a hole through it: the mesh `outer` less the prism `hole`, which must lie inside
/// it but for its two ends on `outer`'s faces z = z0 and z = z1. Only for tests and simple shapes:
/// the block's faces at z0 and z1 must be single quads (a cuboid's).
pub fn with_hole(lo: V3, hi: V3, hole: &[P]) -> Mesh {
    // The block's sides, and its top and bottom as a ring with the hole cut by `cap`.
    let outer = [[lo[0], lo[1]], [hi[0], lo[1]], [hi[0], hi[1]], [lo[0], hi[1]]];
    let mut p: Vec<V3> = Vec::new();
    let mut t: Vec<[u32; 3]> = Vec::new();
    let push = |p: &mut Vec<V3>, q: V3| -> u32 {
        p.push(q);
        (p.len() - 1) as u32
    };
    let ob: Vec<u32> = outer.iter().map(|q| push(&mut p, [q[0], q[1], lo[2]])).collect();
    let ot: Vec<u32> = outer.iter().map(|q| push(&mut p, [q[0], q[1], hi[2]])).collect();
    // The hole runs clockwise in the faces' plane, as a hole does.
    let mut h: Vec<P> = hole.to_vec();
    if signed_area(&h) > 0.0 {
        h.reverse();
    }
    let hb: Vec<u32> = h.iter().map(|q| push(&mut p, [q[0], q[1], lo[2]])).collect();
    let ht: Vec<u32> = h.iter().map(|q| push(&mut p, [q[0], q[1], hi[2]])).collect();
    for i in 0..4 {
        let j = (i + 1) % 4;
        t.push([ob[i], ob[j], ot[j]]);
        t.push([ob[i], ot[j], ot[i]]);
    }
    let m = h.len();
    for i in 0..m {
        let j = (i + 1) % m;
        // The hole's wall faces into the hole: wound the way its clockwise ring runs.
        t.push([hb[i], hb[j], ht[j]]);
        t.push([hb[i], ht[j], ht[i]]);
    }
    let pts = p.clone();
    let at = |i: u32| -> P { [pts[i as usize][0], pts[i as usize][1]] };
    // Top: counter-clockwise outer, clockwise hole; bottom: the same, turned over.
    for tri in cap(&[ot.clone(), ht.clone()], &at) {
        t.push(tri);
    }
    for tri in cap(&[ob.clone(), hb.clone()], &at) {
        t.push([tri[0], tri[2], tri[1]]);
    }
    Mesh { p, t }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// Every edge is used once each way: a closed, consistently wound surface.
    fn closed(m: &Mesh) -> bool {
        let mut uses: HashMap<(u32, u32), i32> = HashMap::new();
        for t in &m.t {
            for k in 0..3 {
                *uses.entry((t[k], t[(k + 1) % 3])).or_default() += 1;
            }
        }
        let bad: Vec<_> = uses.iter().filter(|(&(a, b), &n)| !(n == 1 && uses.get(&(b, a)) == Some(&1))).map(|(&(a, b), n)| (m.p[a as usize], m.p[b as usize], *n)).collect();
        if !bad.is_empty() {
            eprintln!("open edges: {bad:?}");
        }
        bad.is_empty()
    }

    #[test]
    fn a_box_has_its_volume_area_and_centre() {
        let m = cuboid([0.0; 3], [40.0, 20.0, 10.0]);
        assert!(closed(&m));
        assert!((m.volume() - 8000.0).abs() < 1e-9);
        assert!((m.area() - 2800.0).abs() < 1e-9);
        assert!(norm(sub(m.centre(), [20.0, 10.0, 5.0])) < 1e-9);
        assert_eq!(m.range([1.0, 0.0, 0.0]), (0.0, 40.0));
        // Its longest way is X, its shortest Z.
        let axes = m.axes();
        assert!(axes[0][0].abs() > 0.999 && axes[2][2].abs() > 0.999, "{axes:?}");
    }

    #[test]
    fn a_cut_leaves_two_closed_halves_that_add_up() {
        let m = cuboid([0.0; 3], [40.0, 20.0, 10.0]);
        let n = unit([1.0, 0.3, 0.2]).unwrap();
        let (below, above) = m.cut(n, 12.0);
        assert!(closed(&below) && closed(&above));
        assert!((below.volume() + above.volume() - 8000.0).abs() < 1e-6, "{} + {}", below.volume(), above.volume());
        assert!(below.p.iter().all(|q| dot(*q, n) <= 12.0 + 1e-6));
        assert!(above.p.iter().all(|q| dot(*q, n) >= 12.0 - 1e-6));
        // Square to X at 25: 5000 and 3000.
        let (b, a) = m.cut([1.0, 0.0, 0.0], 25.0);
        assert!((b.volume() - 5000.0).abs() < 1e-6 && (a.volume() - 3000.0).abs() < 1e-6);
        // Through a corner that lies on the plane: the plane moves a hair and all stays closed.
        let (b, a) = m.cut([1.0, 0.0, 0.0], 40.0 - 1e-12);
        assert!(closed(&b) && a.t.is_empty() || closed(&a));
    }

    #[test]
    fn a_section_through_a_hole_has_the_hole_and_a_cut_caps_round_it() {
        // A 40 x 40 x 10 block with a 10 x 10 square hole down through its middle.
        let hole = [[15.0, 15.0], [25.0, 15.0], [25.0, 25.0], [15.0, 25.0]];
        let m = with_hole([0.0; 3], [40.0, 40.0, 10.0], &hole);
        assert!(closed(&m));
        assert!((m.volume() - (1600.0 - 100.0) * 10.0).abs() < 1e-6, "{}", m.volume());
        let loops = m.section([0.0, 0.0, 1.0], 4.0);
        assert_eq!(loops.len(), 2);
        let (e1, e2) = basis([0.0, 0.0, 1.0]);
        let flat: Vec<Vec<P>> = loops.iter().map(|l| l.iter().map(|q| [dot(*q, e1), dot(*q, e2)]).collect()).collect();
        let mut areas: Vec<f64> = flat.iter().map(|l| signed_area(l)).collect();
        areas.sort_by(f64::total_cmp);
        assert!((areas[0] + 100.0).abs() < 1e-6 && (areas[1] - 1600.0).abs() < 1e-6, "{areas:?}");
        let r = regions(&flat);
        assert_eq!(r.len(), 1);
        assert!((r[0].area() - 1500.0).abs() < 1e-6);
        let (below, above) = m.cut([0.0, 0.0, 1.0], 4.0);
        assert!(closed(&below) && closed(&above));
        assert!((below.volume() - 6000.0).abs() < 1e-6 && (above.volume() - 9000.0).abs() < 1e-6);
        // Cut across the hole, the halves are U shapes: still closed, still adding up.
        let (left, right) = m.cut([1.0, 0.0, 0.0], 20.0);
        assert!(closed(&left) && closed(&right));
        assert!((left.volume() - 7500.0).abs() < 1e-6, "{}", left.volume());
    }

    #[test]
    fn a_cut_through_two_legs_leaves_two_parts_above() {
        // A U: a base 60 x 20 x 10 and two legs 20 wide from 10 up to 30.
        let u = [[0.0, 0.0], [60.0, 0.0], [60.0, 30.0], [40.0, 30.0], [40.0, 10.0], [20.0, 10.0], [20.0, 30.0], [0.0, 30.0]];
        // Drawn in XZ: x along X, y up Z, pushed along Y from 0 to 20.
        let prism_xy = prism(&u, 0.0, 20.0);
        // Turn it so the outline's y is Z and the push is Y.
        let m = Mesh { p: prism_xy.p.iter().map(|q| [q[0], q[2], q[1]]).collect(), t: prism_xy.t.iter().map(|t| [t[0], t[2], t[1]]).collect() };
        assert!(closed(&m) && m.volume() > 0.0);
        let (below, above) = m.cut([0.0, 0.0, 1.0], 20.0);
        assert_eq!((below.components().len(), above.components().len()), (1, 2));
        let parts = above.components();
        assert!(parts.iter().all(|p| (p.volume() - 20.0 * 10.0 * 20.0).abs() < 1e-6));
    }

    #[test]
    fn a_ray_meets_the_nearest_face_it_is_let_meet() {
        let m = cuboid([0.0; 3], [40.0, 20.0, 10.0]);
        let g = Grid::new(&m);
        let all = |_: usize| true;
        let (t, i) = g.cast(&m, [5.0, 5.0, 5.0], [0.0, 0.0, 1.0], 100.0, &all).unwrap();
        assert!((t - 5.0).abs() < 1e-9 && m.normal(i)[2] > 0.99);
        // From outside, the first face it meets.
        let (t, _) = g.cast(&m, [-10.0, 5.0, 5.0], [1.0, 0.0, 0.0], 100.0, &all).unwrap();
        assert!((t - 10.0).abs() < 1e-9);
        // Too far, or only faces it is not let meet: none.
        assert!(g.cast(&m, [5.0, 5.0, 5.0], [0.0, 0.0, 1.0], 4.0, &all).is_none());
        let none = |_: usize| false;
        assert!(g.cast(&m, [5.0, 5.0, 5.0], [0.0, 0.0, 1.0], 100.0, &none).is_none());
        // A slanted ray across many cells of a finer mesh.
        let c = cylinder([0.0, 0.0, 0.0], [0.0, 0.0, 50.0], 10.0, 64);
        assert!(closed(&c));
        let g = Grid::new(&c);
        let d = unit([1.0, 1.0, 0.5]).unwrap();
        let (t, _) = g.cast(&c, [0.0, 0.0, 10.0], d, 100.0, &all).unwrap();
        let reach = 10.0 / (d[0] * d[0] + d[1] * d[1]).sqrt();
        assert!((t - reach).abs() < 0.2, "{t} against {reach}");
    }

    #[test]
    fn a_reply_reads_into_the_world() {
        let reply = serde_json::json!({"positions": [[0, 0, 0], [1, 0, 0], [0, 1, 0], [0, 0, 1]], "triangles": [[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]]});
        let m = Mesh::from_reply(&reply, &Place::shift([10.0, 0.0, 0.0])).unwrap();
        assert_eq!(m.p[1], [11.0, 0.0, 0.0]);
        assert!(closed(&m) && (m.volume() - 1.0 / 6.0).abs() < 1e-12);
        assert!(Mesh::from_reply(&serde_json::json!({"positions": [], "triangles": [[0, 1, 2]]}), &Place::HOME).is_none());
    }
}
