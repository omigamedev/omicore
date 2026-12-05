//! A body's triangle mesh, as SolidCraft's `model.mesh` gives it, and what the Omi checks measure
//! on one: where it reaches along a direction, the volume on either side of a plane, the area that
//! faces against a direction (an undercut along a mould's pull, an overhang along a print's build
//! direction), its local highest and lowest places (where air is trapped, where resin goes in), the
//! regions a set of its triangles make, and how thick it is under a point. Pure geometry once read:
//! [`read`] is the only host call.
//!
//! Corners that lie at the same point are shared, so triangles that meet share their corners'
//! indices. Each triangle runs counter-clockwise seen from outside, so its normal points out of the
//! body.

use crate::model::{Place, V3};
use crate::{Failure, Host};
use serde_json::{json, Value};

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn scale(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}

/// `a` made a unit vector; `None` for one too short to have a direction.
pub fn unit(a: V3) -> Option<V3> {
    let n = norm(a);
    (n > 1e-12 && n.is_finite()).then(|| scale(a, 1.0 / n))
}

/// Corners of a mesh closer than this are one point to [`Mesh::highs`] and [`Mesh::regions`], mm:
/// a nanometre, far under any edge a body has and far over the last bits of a position.
pub const WELD: f64 = 1e-6;

/// A body's mesh in the design's coordinates, in mm.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub positions: Vec<V3>,
    pub triangles: Vec<[usize; 3]>,
}

/// A local highest (or lowest) place of a mesh along a direction: a peak, or a level plateau whose
/// every neighbour is lower.
#[derive(Clone, Debug, PartialEq)]
pub struct High {
    /// A point on it: the middle of the plateau, moved onto it when the middle lies off it (a
    /// ring's middle).
    pub at: V3,
    /// How far along the direction it lies.
    pub height: f64,
    /// The plateau's area (0 for a peak).
    pub area: f64,
    /// The size of its box, across the direction: how far it reaches (0 for a peak).
    pub reach: f64,
}

impl Mesh {
    /// The mesh `model.mesh` replied: `positions` and `triangles`. `None` for a reply that does
    /// not read: a position that is not three finite numbers, a triangle that is not three
    /// indices of positions.
    pub fn from_reply(reply: &Value) -> Option<Mesh> {
        let positions = reply.get("positions")?.as_array()?;
        let positions: Vec<V3> = positions
            .iter()
            .map(|p| {
                let a = p.as_array().filter(|a| a.len() == 3)?;
                let v = [a[0].as_f64()?, a[1].as_f64()?, a[2].as_f64()?];
                v.iter().all(|c| c.is_finite()).then_some(v)
            })
            .collect::<Option<_>>()?;
        let triangles: Vec<[usize; 3]> = reply
            .get("triangles")?
            .as_array()?
            .iter()
            .map(|t| {
                let a = t.as_array().filter(|a| a.len() == 3)?;
                let i = [a[0].as_u64()? as usize, a[1].as_u64()? as usize, a[2].as_u64()? as usize];
                i.iter().all(|&k| k < positions.len()).then_some(i)
            })
            .collect::<Option<_>>()?;
        Some(Mesh { positions, triangles })
    }

    /// The mesh as `place` puts it.
    pub fn placed(&self, place: &Place) -> Mesh {
        Mesh { positions: self.positions.iter().map(|&p| place.point(p)).collect(), triangles: self.triangles.clone() }
    }

    pub fn corners(&self, t: usize) -> [V3; 3] {
        self.triangles[t].map(|i| self.positions[i])
    }

    /// Triangle `t`'s normal scaled by its area: twice its area is the cross product's length.
    pub fn area_normal(&self, t: usize) -> V3 {
        let [a, b, c] = self.corners(t);
        scale(cross(sub(b, a), sub(c, a)), 0.5)
    }

    /// Triangle `t`'s unit normal, out of the body; `None` for a triangle with no area.
    pub fn normal(&self, t: usize) -> Option<V3> {
        unit(self.area_normal(t))
    }

    pub fn triangle_area(&self, t: usize) -> f64 {
        norm(self.area_normal(t))
    }

    pub fn centroid(&self, t: usize) -> V3 {
        let [a, b, c] = self.corners(t);
        scale(add(add(a, b), c), 1.0 / 3.0)
    }

    /// The whole surface's area.
    pub fn area(&self) -> f64 {
        (0..self.triangles.len()).map(|t| self.triangle_area(t)).sum()
    }

    /// The box round it: its least and greatest corner. `None` for a mesh with no positions.
    pub fn bounds(&self) -> Option<(V3, V3)> {
        let first = *self.positions.first()?;
        Some(self.positions.iter().fold((first, first), |(lo, hi), p| ([0, 1, 2].map(|i| lo[i].min(p[i])), [0, 1, 2].map(|i| hi[i].max(p[i])))))
    }

    /// How far it reaches along `d`: the least and greatest p · d. `None` for a mesh with no
    /// positions.
    pub fn span(&self, d: V3) -> Option<(f64, f64)> {
        let mut it = self.positions.iter().map(|&p| dot(p, d));
        let first = it.next()?;
        Some(it.fold((first, first), |(lo, hi), x| (lo.min(x), hi.max(x))))
    }

    /// The volume it encloses, by the divergence theorem: positive for a closed mesh whose
    /// triangles face out.
    pub fn volume(&self) -> f64 {
        self.triangles.iter().map(|&[a, b, c]| dot(self.positions[a], cross(self.positions[b], self.positions[c]))).sum::<f64>() / 6.0
    }

    /// The volume of the body on the side of the plane p · d = `h` that `d` points away from:
    /// below it, `d` being up. `d` is a unit vector. The surface is clipped to that side and closed
    /// with the plane, whose part of the integral the clipped surface gives (a closed surface's
    /// normals add up to nothing): each clipped piece adds (n · d) A (c · d − h), for its normal
    /// n, its area A and its centroid c.
    pub fn volume_below(&self, d: V3, h: f64) -> f64 {
        let mut v = 0.0;
        for t in 0..self.triangles.len() {
            let Some(n) = self.normal(t) else { continue };
            let piece = clip_below(&self.corners(t), d, h);
            let (area, c) = polygon_area_centroid(&piece);
            v += dot(n, d) * area * (dot(c, d) - h);
        }
        v
    }

    /// The area of the triangles that face against `d` by more than `angle` degrees past square to
    /// it: each whose normal n has n · d < −sin(angle). With `d` a mould's pull, an undercut; with
    /// `d` up, an overhang past the limit `angle` from vertical. Only the triangles `keep` takes
    /// count.
    pub fn area_against(&self, d: V3, angle: f64, keep: impl Fn(usize) -> bool) -> f64 {
        let limit = -angle.to_radians().sin();
        (0..self.triangles.len()).filter(|&t| keep(t)).filter_map(|t| self.normal(t).map(|n| (t, n))).filter(|(_, n)| dot(*n, d) < limit).map(|(t, _)| self.triangle_area(t)).sum()
    }

    /// Each position's neighbours: the positions a triangle's side joins it to.
    pub fn neighbours(&self) -> Vec<Vec<usize>> {
        let mut out = vec![Vec::new(); self.positions.len()];
        for &[a, b, c] in &self.triangles {
            for (p, q) in [(a, b), (b, c), (c, a)] {
                if !out[p].contains(&q) {
                    out[p].push(q);
                }
                if !out[q].contains(&p) {
                    out[q].push(p);
                }
            }
        }
        out
    }

    /// The mesh with corners closer than [`WELD`] made one: each triangle's corners named by the
    /// first position of those at that point. The positions and the triangles' order stay.
    fn welded(&self) -> Mesh {
        let n = self.positions.len();
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|&a, &b| self.positions[a][0].total_cmp(&self.positions[b][0]).then(a.cmp(&b)));
        let mut one: Vec<usize> = (0..n).collect();
        for (k, &i) in order.iter().enumerate() {
            if one[i] != i {
                continue;
            }
            for &j in &order[k + 1..] {
                if self.positions[j][0] - self.positions[i][0] > WELD {
                    break;
                }
                if one[j] == j && norm(sub(self.positions[j], self.positions[i])) <= WELD {
                    one[j] = i;
                }
            }
        }
        Mesh { positions: self.positions.clone(), triangles: self.triangles.iter().map(|t| t.map(|i| one[i])).collect() }
    }

    /// The local highest places along the unit vector `up`: peaks, and level plateaus (positions
    /// joined by sides that rise or fall `flat` mm at most) whose every neighbour is lower. With
    /// `up` the way a cast is poured, each is where air stays unless a vent lets it out; with `up`
    /// reversed, the lowest places, where the resin goes in. Highest first. Corners closer than
    /// [`WELD`] are one: a seam whose two faces give a corner positions that differ in their last
    /// bits, which SolidCraft does not share, joins its plateaus all the same.
    pub fn highs(&self, up: V3, flat: f64) -> Vec<High> {
        self.welded().highs_shared(up, flat)
    }

    /// [`Mesh::highs`] of a mesh whose triangles share the corners they meet at.
    fn highs_shared(&self, up: V3, flat: f64) -> Vec<High> {
        let n = self.positions.len();
        let h: Vec<f64> = self.positions.iter().map(|&p| dot(p, up)).collect();
        let near = self.neighbours();
        // Plateaus: positions joined by sides within `flat` of level.
        let mut parent: Vec<usize> = (0..n).collect();
        fn root(parent: &mut [usize], mut i: usize) -> usize {
            while parent[i] != i {
                parent[i] = parent[parent[i]];
                i = parent[i];
            }
            i
        }
        for (i, others) in near.iter().enumerate() {
            for &j in others {
                if (h[i] - h[j]).abs() <= flat {
                    let (a, b) = (root(&mut parent, i), root(&mut parent, j));
                    if a != b {
                        parent[a] = b;
                    }
                }
            }
        }
        let groups: Vec<usize> = (0..n).map(|i| root(&mut parent, i)).collect();
        let mut out = Vec::new();
        let mut seen = vec![false; n];
        for start in 0..n {
            let g = groups[start];
            if seen[g] || near[start].is_empty() {
                continue;
            }
            seen[g] = true;
            let members: Vec<usize> = (0..n).filter(|&i| groups[i] == g).collect();
            let top = members.iter().map(|&i| h[i]).fold(f64::MIN, f64::max);
            let higher = members.iter().any(|&i| near[i].iter().any(|&j| groups[j] != g && h[j] > h[i]));
            if higher {
                continue;
            }
            // The plateau's own triangles: those whose three corners are on it.
            let own: Vec<usize> = (0..self.triangles.len()).filter(|&t| self.triangles[t].iter().all(|&i| groups[i] == g)).collect();
            let area: f64 = own.iter().map(|&t| self.triangle_area(t)).sum();
            let at = if area > 1e-9 {
                let mid = scale(own.iter().fold([0.0; 3], |acc, &t| add(acc, scale(self.centroid(t), self.triangle_area(t)))), 1.0 / area);
                // On a ring the middle lies off it: the nearest of its triangles' centroids instead.
                own.iter().map(|&t| self.centroid(t)).min_by(|a, b| norm(sub(*a, mid)).total_cmp(&norm(sub(*b, mid)))).unwrap_or(mid)
            } else {
                let mid = scale(members.iter().fold([0.0; 3], |acc, &i| add(acc, self.positions[i])), 1.0 / members.len() as f64);
                members.iter().map(|&i| self.positions[i]).min_by(|a, b| norm(sub(*a, mid)).total_cmp(&norm(sub(*b, mid)))).unwrap_or(mid)
            };
            let across = |p: V3| sub(p, scale(up, dot(p, up)));
            let reach = members.iter().flat_map(|&i| members.iter().map(move |&j| (i, j))).map(|(i, j)| norm(sub(across(self.positions[i]), across(self.positions[j])))).fold(0.0, f64::max);
            out.push(High { at, height: top, area, reach });
        }
        out.sort_by(|a, b| b.height.total_cmp(&a.height));
        out
    }

    /// The regions the triangles `chosen` says make: each a list of triangles joined through a
    /// shared corner, the largest by area first. Corners closer than [`WELD`] are one, as in
    /// [`Mesh::highs`].
    pub fn regions(&self, chosen: &[bool]) -> Vec<Vec<usize>> {
        self.welded().regions_shared(chosen)
    }

    /// [`Mesh::regions`] of a mesh whose triangles share the corners they meet at.
    fn regions_shared(&self, chosen: &[bool]) -> Vec<Vec<usize>> {
        let mut by_corner: Vec<Vec<usize>> = vec![Vec::new(); self.positions.len()];
        for (t, tri) in self.triangles.iter().enumerate() {
            if chosen.get(t).copied().unwrap_or(false) {
                for &i in tri {
                    by_corner[i].push(t);
                }
            }
        }
        let mut done = vec![false; self.triangles.len()];
        let mut out: Vec<Vec<usize>> = Vec::new();
        for t in 0..self.triangles.len() {
            if done[t] || !chosen.get(t).copied().unwrap_or(false) {
                continue;
            }
            let mut region = vec![t];
            done[t] = true;
            let mut k = 0;
            while k < region.len() {
                for &i in &self.triangles[region[k]] {
                    for &u in &by_corner[i] {
                        if !done[u] {
                            done[u] = true;
                            region.push(u);
                        }
                    }
                }
                k += 1;
            }
            out.push(region);
        }
        let area = |r: &Vec<usize>| r.iter().map(|&t| self.triangle_area(t)).sum::<f64>();
        out.sort_by(|a, b| area(b).total_cmp(&area(a)));
        out
    }

    /// How far a ray from `from` along the unit vector `dir` goes before it meets the surface,
    /// leaving out triangle `skip`; `None` when it meets none. From a point on the surface into
    /// the body, the body's thickness there.
    pub fn ray(&self, from: V3, dir: V3, skip: Option<usize>) -> Option<f64> {
        let mut best: Option<f64> = None;
        for t in 0..self.triangles.len() {
            if Some(t) == skip {
                continue;
            }
            let [a, b, c] = self.corners(t);
            // Möller and Trumbore's test. The determinant is the ray's cosine with the triangle's
            // normal times twice its area: a ray along the triangle's plane is left out whatever
            // the triangle's size, and a small one is not, where a fixed 1e-12 left out every
            // triangle under a micrometre across.
            let (e1, e2) = (sub(b, a), sub(c, a));
            let p = cross(dir, e2);
            let det = dot(e1, p);
            if det.abs() <= 1e-12 * norm(cross(e1, e2)) {
                continue;
            }
            let s = sub(from, a);
            let u = dot(s, p) / det;
            if !(-1e-9..=1.0 + 1e-9).contains(&u) {
                continue;
            }
            let q = cross(s, e1);
            let v = dot(dir, q) / det;
            if v < -1e-9 || u + v > 1.0 + 1e-9 {
                continue;
            }
            let d = dot(e2, q) / det;
            if d > 1e-6 && best.is_none_or(|b| d < b) {
                best = Some(d);
            }
        }
        best
    }

    /// How thick the body is under triangle `t`: from its centroid along its normal reversed, to
    /// where the ray leaves the body. `None` for a triangle with no area, or a ray that never
    /// leaves (an open mesh).
    pub fn thickness(&self, t: usize) -> Option<f64> {
        let n = self.normal(t)?;
        self.ray(self.centroid(t), scale(n, -1.0), Some(t))
    }
}

/// The part of the triangle `tri` where p · d ≤ `h`, as a polygon (none, a triangle or a
/// quadrilateral), its corners in the triangle's order.
fn clip_below(tri: &[V3; 3], d: V3, h: f64) -> Vec<V3> {
    let mut out = Vec::with_capacity(4);
    for i in 0..3 {
        let (p, q) = (tri[i], tri[(i + 1) % 3]);
        let (sp, sq) = (dot(p, d) - h, dot(q, d) - h);
        if sp <= 0.0 {
            out.push(p);
        }
        if (sp <= 0.0) != (sq <= 0.0) {
            let t = sp / (sp - sq);
            out.push(add(p, scale(sub(q, p), t)));
        }
    }
    out
}

/// A planar polygon's area and centroid, by a fan of triangles from its first corner.
fn polygon_area_centroid(pts: &[V3]) -> (f64, V3) {
    if pts.len() < 3 {
        return (0.0, [0.0; 3]);
    }
    let (mut area, mut c) = (0.0, [0.0; 3]);
    for i in 1..pts.len() - 1 {
        let a = norm(cross(sub(pts[i], pts[0]), sub(pts[i + 1], pts[0]))) / 2.0;
        area += a;
        c = add(c, scale(add(add(pts[0], pts[i]), pts[i + 1]), a / 3.0));
    }
    if area > 0.0 {
        (area, scale(c, 1.0 / area))
    } else {
        (0.0, pts[0])
    }
}

/// The chord tolerances [`read`] chooses from, mm, finest first.
pub const TOLERANCES: [f64; 4] = [0.05, 0.2, 0.8, 3.2];

/// The most triangles `model.mesh` hands a plugin, and the most distinct corners: SolidCraft
/// 0.51's transfer budget. It refuses a request for a bigger mesh, and SolidCraft 0.51.2 ends the
/// run that made a refused request, even one the plugin would catch: no coarser request can follow
/// it, so every request must be for a mesh that fits. A closed mesh has about two triangles for
/// each corner, so the two limits come together.
pub const MOST_TRIANGLES: f64 = 16384.0;
pub const MOST_CORNERS: f64 = 8192.0;

/// The safety margin on [`Detail::triangles`]: a chord is asked for only when its estimate, this
/// many times over, still fits [`MOST_TRIANGLES`]. Of the meshes measured to set the estimate's
/// weights, all but one that came out over the budget were estimated past it with this margin
/// (the one is in [`Detail::triangles`]).
pub const MARGIN: f64 = 1.5;

/// The margin on a body of flat faces only, whose count [`Detail::triangles`] bounds rather than
/// estimates: SolidCraft 0.51.2 adds a few points of its own inside a large face of many holes
/// (52 to a 400 mm plate's 5008 corners and 625 square holes, 10 to one of 625 triangular holes),
/// two triangles each, which the bound's slack on such a face covers many times over.
pub const PLANAR_MARGIN: f64 = 1.05;

// The estimate's weights ([`Detail::triangles`]): triangles for each corner, each edge and the
// body, and for its bent area and its round faces.
const PER_CORNER: f64 = 2.0;
const PER_EDGE: f64 = 2.0;
const PER_BODY: f64 = 64.0;
const BENT: f64 = 0.5;
/// How much of [`BENT`] a body of cylinders and cones gets, whose faces curve one way only.
const SINGLY: f64 = 0.2;
const ROUND: f64 = 0.5;
/// The coarsest chord the weights were measured at (mm). A coarser one is estimated as this one:
/// past it a mesh hardly thins, each circle being down to its least chords (a quarter turn each),
/// where the estimate would go on falling.
const COARSEST_MEASURED: f64 = 6.4;

/// How detailed a body is, as `inspect.measure` tells before anything meshes it: its corners,
/// edges and faces, how many of its faces are curved and of which kinds, its area, its volume and
/// its box. Each is none where the reply gives none.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Detail {
    pub vertices: Option<f64>,
    pub edges: Option<f64>,
    pub faces: Option<f64>,
    /// Its faces that are not planes: none when the reply gives no kinds of face.
    pub curved: Option<f64>,
    /// Some face may curve two ways (a sphere, or SolidCraft's `other`: a torus, a spline, a
    /// sweep): its triangles shrink both ways as the chord does, where a cylinder's or a cone's
    /// only shrink round it.
    pub doubly: bool,
    /// A mesh body: its triangles are its faces, the same at every chord.
    pub mesh_body: bool,
    pub area: Option<f64>,
    pub volume: Option<f64>,
    /// Its box's diagonal, and the middle one of its box's three sides (mm).
    pub size: Option<f64>,
    pub middle: Option<f64>,
}

impl Detail {
    /// `inspect.measure`'s entry for one body (an element of its `bodies`).
    pub fn of(measured: &Value) -> Detail {
        let number = |key: &str| measured.get(key).and_then(Value::as_f64).filter(|x| x.is_finite());
        let types = measured.get("face_types").and_then(Value::as_object);
        let corner = |key: &str| -> Option<V3> {
            let a = measured.get("bbox")?.get(key)?.as_array()?;
            Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?, a.get(2)?.as_f64()?])
        };
        let sides = corner("min").zip(corner("max")).map(|(lo, hi)| {
            let mut s = [0, 1, 2].map(|i| (hi[i] - lo[i]).abs());
            s.sort_by(f64::total_cmp);
            s
        });
        let count = |kind: &str| types.and_then(|t| t.get(kind)).and_then(Value::as_f64).unwrap_or(0.0);
        Detail {
            vertices: number("vertices"),
            edges: number("edges"),
            faces: number("faces"),
            curved: types.map(|t| t.iter().filter(|(k, _)| k.as_str() != "plane").filter_map(|(_, n)| n.as_f64()).sum()),
            doubly: ["sphere", "torus", "other"].iter().any(|k| count(k) > 0.0),
            mesh_body: measured.get("measured_by").and_then(Value::as_str) == Some("mesh") || types.is_some_and(|t| t.contains_key("mesh")),
            area: number("area_mm2"),
            volume: number("volume_mm3"),
            size: sides.map(norm),
            middle: sides.map(|s| s[1]),
        }
    }

    /// No chord makes its mesh fit SolidCraft's budget: more corners than [`MOST_CORNERS`] (its
    /// mesh has each of them), or a mesh body of more triangles than [`MOST_TRIANGLES`].
    pub fn too_detailed(&self) -> bool {
        self.vertices.is_some_and(|v| v > MOST_CORNERS) || self.mesh_body && self.faces.is_some_and(|f| f > MOST_TRIANGLES)
    }

    /// About how many triangles `model.mesh` gives of it at `chord` (mm), before the [`MARGIN`];
    /// none when the reply did not tell enough (a mesh body: its own triangles).
    ///
    /// SolidCraft's mesher samples every edge once and divides a curved face until no chord sags
    /// more than the tolerance; a flat face gets no inner points. So the mesh is two triangles a
    /// corner, a few more along each edge, and, on curved faces, triangles about as long as the
    /// chord that sags the tolerance on their radius, √(8 r t): many more where the radius is
    /// small or the face curves both ways. The estimate takes 2 a corner and 2 an edge, 64 for the
    /// body, and for its curved faces half its bent area, A^1.5 / (t √(m V)) (the area over its
    /// radius and the chord: the radius taken as the mean of the box's middle side m and the
    /// body's thickness V / A, so a thin tube and a solid ball both come out as round as they
    /// are), a fifth of that for cylinders and cones only, and half of √(D / t) a curved face (D
    /// the box's diagonal), for bodies of many small holes and fillets.
    ///
    /// Its weights were set on the meshes SolidCraft 0.51.2 gave at chords from 0.02 to 6.4 mm of
    /// 238 bodies: every body of every Omi plugin's host cases (gears, worms, chassis parts, molds,
    /// laser parts, printed test pieces) and spheres, tori, cones, rods, tubes, filleted boxes and
    /// plates of up to 1600 holes from 2 to 800 mm. With the [`MARGIN`], none of their meshes over
    /// the budget is asked for but one, every body that meshes at 3.2 mm fits at some chord of
    /// [`TOLERANCES`], and 17 of them are read one chord coarser than the finest that would have
    /// fitted (large gears, a sieve, cast tires). The one is OmiDrive's 60 mm splined shaft, whose
    /// mesh jumps from 2712 triangles at 0.1 mm to 40450 at 0.09, where SolidCraft's mesher
    /// changes how it fills the splines' faces: no count `inspect.measure` gives tells it coming.
    ///
    /// A body of flat faces only meshes the same at every chord, its corners and nothing else: a
    /// face of n corners in all its loops, h of them holes, is n + 2h − 2 triangles, and as each
    /// edge bounds two faces the body is 2E + 2H − 2F, for its E edges, F faces and H holes in
    /// faces. `inspect.measure` does not count H, but every loop of straight edges has three at
    /// least, so 3 (F + H) ≤ 2E, and the body is at most 10E / 3 − 4F triangles: a bound, met by
    /// a body of triangles only, and over the count by two thirds of a triangle for each edge a
    /// loop has past three (a box's six faces are 12 triangles, bounded by 16).
    pub fn triangles(&self, chord: f64) -> Option<f64> {
        if self.mesh_body {
            return self.faces;
        }
        let curved = self.curved?;
        if curved == 0.0 {
            return Some((self.edges? * 10.0 / 3.0 - 4.0 * self.faces?).max(0.0));
        }
        let base = PER_CORNER * self.vertices? + PER_EDGE * self.edges? + PER_BODY;
        let (area, volume, size, middle) = (self.area?, self.volume?, self.size?, self.middle?);
        if !(volume > 0.0 && middle > 0.0 && size > 0.0 && chord > 0.0) {
            return None;
        }
        let chord = chord.min(COARSEST_MEASURED);
        let bent = area.powf(1.5) / (chord * (middle * volume).sqrt()) * if self.doubly { 1.0 } else { SINGLY };
        Some(base + BENT * bent + ROUND * curved * (size / chord).sqrt())
    }

    /// The margin its estimate is taken with: [`PLANAR_MARGIN`] for a body of flat faces only,
    /// whose count [`Detail::triangles`] bounds, else [`MARGIN`].
    pub fn margin(&self) -> f64 {
        if self.curved == Some(0.0) {
            PLANAR_MARGIN
        } else {
            MARGIN
        }
    }

    /// Whether its mesh at `chord` fits SolidCraft's budget with its margin ([`Detail::margin`]);
    /// a mesh body's own triangles fit as they are. None when [`Detail::triangles`] can't tell.
    pub fn fits(&self, chord: f64) -> Option<bool> {
        if self.too_detailed() {
            return Some(false);
        }
        if self.mesh_body {
            return self.faces.map(|f| f <= MOST_TRIANGLES);
        }
        self.triangles(chord).map(|n| n * self.margin() <= MOST_TRIANGLES)
    }

    /// The finest chord from `fine` to `coarse` (mm) whose estimate ([`Detail::triangles`]), with
    /// its margin ([`Detail::margin`]), is within `budget` triangles: none when even `coarse`'s is
    /// not, or when the estimate can't tell. For a caller that chooses any chord, not one of
    /// [`TOLERANCES`].
    pub fn finest_within(&self, fine: f64, coarse: f64, budget: f64) -> Option<f64> {
        let within = |t: f64| !self.too_detailed() && self.triangles(t).is_some_and(|n| n * self.margin() <= budget);
        if !within(coarse) {
            return None;
        }
        if within(fine) {
            return Some(fine);
        }
        // The estimate grows as the chord shrinks: halve the ratio between the two in steps.
        let (mut lo, mut hi) = (fine.ln(), coarse.ln());
        for _ in 0..40 {
            let mid = 0.5 * (lo + hi);
            if within(mid.exp()) {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        Some(hi.exp())
    }
}

/// The chord [`read`] asks a body's mesh at: the finest of [`TOLERANCES`] from `finest` on that
/// `detail` says fits SolidCraft's budget ([`Detail::fits`]), or the coarsest of them when it can't
/// tell. None when none fits.
pub fn chord(detail: &Detail, finest: f64) -> Option<f64> {
    let ladder: Vec<f64> = TOLERANCES.into_iter().filter(|t| *t >= finest - 1e-12).collect();
    match ladder.iter().map(|&t| (t, detail.fits(t))).find(|(_, fits)| *fits != Some(false)) {
        Some((t, Some(true))) => Some(t),
        Some((_, None)) => ladder.last().copied(),
        _ => None,
    }
}

/// Reads `body`'s mesh (`model.mesh`) in the design's coordinates, and the chord it was read at.
/// SolidCraft gives it in the coordinates of the component that holds the body, which
/// `components` (`component.list`'s reply) places. The chord is chosen before the one request, as
/// [`chord`] does from `measured` (the body's entry in `inspect.measure`'s reply): the finest of
/// [`TOLERANCES`] from `finest` on that SolidCraft will hand over. A body too detailed for any is
/// refused for the form's field `key`, naming it, and nothing is asked. Plugins that read meshes
/// list `inspect.measure` and `model.mesh` in their manifest.
pub fn read(host: &mut dyn Host, key: &'static str, body: &str, measured: &Value, components: &Value, finest: f64) -> Result<(Mesh, f64), Failure> {
    let tolerance = chord(&Detail::of(measured), finest).ok_or_else(|| {
        Failure::Input(key, format!("`{body}` is too detailed to read: its mesh would hold more than the {MOST_TRIANGLES} triangles SolidCraft hands a plugin, even at a chord of {} mm", TOLERANCES[TOLERANCES.len() - 1]))
    })?;
    let reply = host.run("model.mesh", json!({"body": body, "tolerance": tolerance}))?;
    let mesh = Mesh::from_reply(&reply).ok_or_else(|| Failure::Command("model.mesh".into(), format!("the mesh of `{body}` does not read")))?;
    let component = reply.get("component").and_then(Value::as_u64).unwrap_or(0);
    Ok((mesh.placed(&crate::model::placement_of(components, component)), tolerance))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    /// A box from `lo` to `hi`, its triangles facing out, as SolidCraft meshes one.
    fn cube(lo: V3, hi: V3) -> Mesh {
        let p = |x: usize, y: usize, z: usize| [if x == 0 { lo[0] } else { hi[0] }, if y == 0 { lo[1] } else { hi[1] }, if z == 0 { lo[2] } else { hi[2] }];
        let positions = vec![p(0, 0, 0), p(1, 0, 0), p(1, 1, 0), p(0, 1, 0), p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)];
        let quads = [[0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4], [2, 3, 7, 6], [1, 2, 6, 5], [0, 4, 7, 3]];
        let triangles = quads.iter().flat_map(|q| [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]).collect();
        Mesh { positions, triangles }
    }

    /// A sphere of radius `r` about `c`, `n` bands of latitude.
    fn sphere(c: V3, r: f64, n: usize) -> Mesh {
        let mut positions = vec![add(c, [0.0, 0.0, -r])];
        for i in 1..n {
            let lat = -PI / 2.0 + PI * i as f64 / n as f64;
            for j in 0..2 * n {
                let lon = 2.0 * PI * j as f64 / (2 * n) as f64;
                positions.push(add(c, [r * lat.cos() * lon.cos(), r * lat.cos() * lon.sin(), r * lat.sin()]));
            }
        }
        positions.push(add(c, [0.0, 0.0, r]));
        let top = positions.len() - 1;
        let ring = |i: usize, j: usize| 1 + (i - 1) * 2 * n + j % (2 * n);
        let mut triangles = Vec::new();
        for j in 0..2 * n {
            triangles.push([0, ring(1, j + 1), ring(1, j)]);
            triangles.push([top, ring(n - 1, j), ring(n - 1, j + 1)]);
        }
        for i in 1..n - 1 {
            for j in 0..2 * n {
                triangles.push([ring(i, j), ring(i, j + 1), ring(i + 1, j + 1)]);
                triangles.push([ring(i, j), ring(i + 1, j + 1), ring(i + 1, j)]);
            }
        }
        Mesh { positions, triangles }
    }

    const UP: V3 = [0.0, 0.0, 1.0];

    #[test]
    fn a_reply_reads_into_a_mesh_and_a_bad_one_does_not() {
        let reply = json!({"positions": [[0, 0, 0], [1, 0, 0], [0, 1, 0]], "triangles": [[0, 1, 2]], "component": 0});
        let m = Mesh::from_reply(&reply).unwrap();
        assert_eq!((m.positions.len(), m.triangles.len()), (3, 1));
        assert!((m.triangle_area(0) - 0.5).abs() < 1e-12);
        assert_eq!(m.normal(0), Some([0.0, 0.0, 1.0]));
        for bad in [json!({"positions": [[0, 0]], "triangles": []}), json!({"positions": [[0, 0, 0]], "triangles": [[0, 1, 2]]}), json!({})] {
            assert!(Mesh::from_reply(&bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn a_box_has_its_volume_its_area_and_its_bounds() {
        let m = cube([0.0, 0.0, 0.0], [40.0, 30.0, 10.0]);
        assert!((m.volume() - 12000.0).abs() < 1e-9);
        assert!((m.area() - 2.0 * (1200.0 + 400.0 + 300.0)).abs() < 1e-9);
        assert_eq!(m.bounds(), Some(([0.0, 0.0, 0.0], [40.0, 30.0, 10.0])));
        assert_eq!(m.span([1.0, 0.0, 0.0]), Some((0.0, 40.0)));
        // Placed 100 along X and turned a quarter about Z: the same volume, elsewhere.
        let placed = m.placed(&Place::about_z(PI / 2.0).then(&Place::shift([100.0, 0.0, 0.0])));
        assert!((placed.volume() - 12000.0).abs() < 1e-6);
        let (lo, hi) = placed.bounds().unwrap();
        assert!((lo[0] - 70.0).abs() < 1e-9 && (hi[0] - 100.0).abs() < 1e-9 && (hi[1] - 40.0).abs() < 1e-9);
    }

    #[test]
    fn the_volume_below_a_plane_is_the_part_of_the_body_under_it() {
        let m = cube([0.0, 0.0, 0.0], [40.0, 30.0, 10.0]);
        for (h, below) in [(-1.0, 0.0), (0.0, 0.0), (2.5, 3000.0), (5.0, 6000.0), (10.0, 12000.0), (20.0, 12000.0)] {
            assert!((m.volume_below(UP, h) - below).abs() < 1e-6, "{h}: {}", m.volume_below(UP, h));
        }
        // Along X, and against Z: the other side.
        assert!((m.volume_below([1.0, 0.0, 0.0], 10.0) - 3000.0).abs() < 1e-6);
        assert!((m.volume_below([0.0, 0.0, -1.0], -2.5) - 9000.0).abs() < 1e-6);
        // A sphere's lower half is half of it, and a cap by the formula π h² (3r − h) / 3.
        let s = sphere([5.0, -3.0, 20.0], 10.0, 48);
        let whole = s.volume();
        assert!((whole - 4.0 / 3.0 * PI * 1000.0).abs() / whole < 0.01);
        assert!((s.volume_below(UP, 20.0) - whole / 2.0).abs() / whole < 1e-9);
        let cap = PI * 16.0 * (30.0 - 4.0) / 3.0;
        assert!((s.volume_below(UP, 14.0) - cap).abs() / cap < 0.02, "{}", s.volume_below(UP, 14.0));
    }

    #[test]
    fn faces_against_a_direction_are_measured_past_the_angle() {
        let m = cube([0.0, 0.0, 0.0], [40.0, 30.0, 10.0]);
        // Against +Z: the bottom; walls are square to it, so they count only past 0°.
        assert!((m.area_against(UP, 0.0, |_| true) - 1200.0).abs() < 1e-9);
        assert!((m.area_against(UP, 1.0, |_| true) - 1200.0).abs() < 1e-9);
        assert!((m.area_against([1.0, 0.0, 0.0], 0.0, |_| true) - 300.0).abs() < 1e-9);
        // Only the triangles kept count.
        assert_eq!(m.area_against(UP, 0.0, |t| t >= 2), 0.0);
        // A sphere's lower half faces against up: half its area, less the band within 10° of
        // square to it.
        let s = sphere([0.0; 3], 10.0, 72);
        let half = s.area_against(UP, 0.0, |_| true);
        assert!((half - 2.0 * PI * 100.0).abs() / half < 0.02, "{half}");
        let past = s.area_against(UP, 10.0, |_| true);
        assert!((past - 2.0 * PI * 100.0 * (1.0 - 10f64.to_radians().sin())).abs() / past < 0.03, "{past}");
    }

    #[test]
    fn the_highest_places_are_peaks_and_plateaus_with_nothing_higher_round_them() {
        // A box: its top is one plateau, and the only high.
        let m = cube([0.0, 0.0, 0.0], [40.0, 30.0, 10.0]);
        let highs = m.highs(UP, 0.01);
        assert_eq!(highs.len(), 1);
        assert_eq!(highs[0].height, 10.0);
        assert!((highs[0].area - 1200.0).abs() < 1e-9 && (highs[0].reach - 50.0).abs() < 1e-9);
        assert_eq!(highs[0].at[2], 10.0);
        // Its bottom is the only low.
        let lows = m.highs([0.0, 0.0, -1.0], 0.01);
        assert_eq!((lows.len(), lows[0].at[2]), (1, 0.0));
        // Two towers on one base: two highs, the taller first.
        let mut two = cube([0.0, 0.0, 0.0], [10.0, 10.0, 20.0]);
        let other = cube([30.0, 0.0, 0.0], [40.0, 10.0, 12.0]);
        let shift = two.positions.len();
        two.positions.extend(other.positions);
        two.triangles.extend(other.triangles.iter().map(|t| t.map(|i| i + shift)));
        let highs = two.highs(UP, 0.01);
        assert_eq!(highs.iter().map(|h| h.height).collect::<Vec<_>>(), [20.0, 12.0]);
        // A sphere's top is a peak, its pole.
        let s = sphere([0.0, 0.0, 0.0], 10.0, 24);
        let highs = s.highs(UP, 0.01);
        assert_eq!(highs.len(), 1);
        assert_eq!((highs[0].at, highs[0].area), ([0.0, 0.0, 10.0], 0.0));
    }

    #[test]
    fn regions_are_triangles_joined_through_corners() {
        let m = cube([0.0, 0.0, 0.0], [10.0, 10.0, 10.0]);
        // The bottom's two triangles and the top's two: two regions of two.
        let chosen: Vec<bool> = (0..12).map(|t| t < 4).collect();
        let regions = m.regions(&chosen);
        assert_eq!(regions.len(), 2);
        assert!(regions.iter().all(|r| r.len() == 2));
        // Every triangle: one region.
        assert_eq!(m.regions(&[true; 12]).len(), 1);
    }

    #[test]
    fn a_seam_whose_corners_differ_in_their_last_bits_splits_nothing() {
        // A unit square at height 5 in two triangles whose shared corners lie a hair apart, as two
        // faces' tessellations can give a corner of theirs: SolidCraft shares only equal ones.
        let hair = |d: f64| Mesh {
            positions: vec![[0.0, 0.0, 5.0], [1.0, 0.0, 5.0], [1.0, 1.0, 5.0], [0.0, 1.0, 5.0], [d, 0.0, 5.0], [1.0, 1.0 + d, 5.0]],
            triangles: vec![[0, 1, 2], [4, 5, 3]],
        };
        let m = hair(1e-13);
        let highs = m.highs(UP, 0.01);
        assert_eq!(highs.len(), 1, "{highs:?}");
        assert!((highs[0].area - 1.0).abs() < 1e-9 && highs[0].height == 5.0);
        assert_eq!(m.regions(&[true, true]), [vec![0, 1]]);
        // Corners a micrometre apart are two.
        let apart = hair(1e-3);
        assert_eq!((apart.highs(UP, 0.01).len(), apart.regions(&[true, true]).len()), (2, 2));
    }

    #[test]
    fn a_ray_into_the_body_measures_its_thickness() {
        let m = cube([0.0, 0.0, 0.0], [40.0, 30.0, 10.0]);
        // Under the top: 10 thick; under a wall at X: 40 thick.
        let top = (0..12).find(|&t| m.normal(t) == Some([0.0, 0.0, 1.0])).unwrap();
        assert!((m.thickness(top).unwrap() - 10.0).abs() < 1e-9);
        let side = (0..12).find(|&t| m.normal(t) == Some([1.0, 0.0, 0.0])).unwrap();
        assert!((m.thickness(side).unwrap() - 40.0).abs() < 1e-9);
        assert_eq!(m.ray([5.0, 5.0, 20.0], UP, None), None);
        assert!((m.ray([5.0, 5.0, 20.0], [0.0, 0.0, -1.0], None).unwrap() - 10.0).abs() < 1e-9);
        // A sliver a tenth of a micrometre across, met square on, is met; a ray along a plate's
        // plane meets none of it.
        let sliver = Mesh { positions: vec![[0.0, 0.0, 0.0], [1e-7, 0.0, 0.0], [0.0, 1e-7, 0.0]], triangles: vec![[0, 1, 2]] };
        assert!((sliver.ray([2e-8, 2e-8, 1.0], [0.0, 0.0, -1.0], None).unwrap() - 1.0).abs() < 1e-9);
        let plate = Mesh { positions: vec![[0.0, 0.0, 0.0], [100.0, 0.0, 0.0], [0.0, 100.0, 0.0]], triangles: vec![[0, 1, 2]] };
        assert_eq!(plate.ray([-1.0, 10.0, 0.0], [1.0, 0.0, 0.0], None), None);
    }

    /// A plugin that reads meshes.
    struct Reader;

    impl crate::fake::Plugin for Reader {
        const COMMANDS: &'static [&'static str] = &["component.list", "inspect.measure", "model.mesh"];
    }

    /// `inspect.measure`'s entry for `body`, and `component.list`'s reply.
    fn measured(h: &mut crate::fake::Fake<Reader>, body: &str) -> (Value, Value) {
        let m = h.run("inspect.measure", json!({"bodies": [body]})).unwrap();
        (m["bodies"][0].clone(), h.run("component.list", json!({"compact": true})).unwrap())
    }

    /// The chords `model.mesh` was asked at.
    fn asked(h: &crate::fake::Fake<Reader>) -> Vec<f64> {
        h.calls.iter().filter(|(c, _)| c == "model.mesh").map(|(_, a)| a["tolerance"].as_f64().unwrap()).collect()
    }

    #[test]
    fn a_mesh_is_read_in_the_designs_coordinates() {
        let mut h = crate::fake::Fake::<Reader>::default();
        h.add_block("Plate", 0, [10.0, 0.0, 0.0], [50.0, 30.0, 10.0]);
        let (plate, comps) = measured(&mut h, "Plate");
        let (m, chord) = read(&mut h, "part", "Plate", &plate, &comps, 0.05).unwrap();
        assert_eq!(m.bounds(), Some(([10.0, 0.0, 0.0], [50.0, 30.0, 10.0])));
        assert!((m.volume() - 12000.0).abs() < 1e-9);
        assert_eq!(chord, 0.05);
        // A body the design lacks: SolidCraft's refusal.
        assert!(read(&mut h, "part", "Lid", &Value::Null, &comps, 0.05).is_err());
    }

    #[test]
    fn a_small_body_is_read_at_the_finest_chord_asked() {
        // A 20 mm ball: a few thousand triangles at 0.05 mm, read there, in one request.
        let mut h = crate::fake::Fake::<Reader>::default();
        h.add_ball("Ball", 0, [0.0, 0.0, 10.0], 10.0);
        let (ball, comps) = measured(&mut h, "Ball");
        let (m, chord) = read(&mut h, "part", "Ball", &ball, &comps, 0.05).unwrap();
        assert_eq!((chord, asked(&h)), (0.05, vec![0.05]));
        let ball_volume = 4.0 / 3.0 * PI * 1000.0;
        assert!(m.volume() < ball_volume && m.volume() > 0.95 * ball_volume, "{}", m.volume());
        // Asked no finer than the caller's finest: 0.2 mm for a mold's piece.
        let (_, chord) = read(&mut h, "pieces", "Ball", &ball, &comps, 0.2).unwrap();
        assert_eq!(chord, 0.2);
        // A box meshes the same at every chord: the finest.
        h.add_block("Plate", 0, [0.0, 0.0, 0.0], [400.0, 300.0, 10.0]);
        let (plate, comps) = measured(&mut h, "Plate");
        assert_eq!(read(&mut h, "part", "Plate", &plate, &comps, 0.05).unwrap().1, 0.05);
    }

    #[test]
    fn a_large_body_is_read_once_at_a_coarser_chord_chosen_before_asking() {
        // An 800 mm ball: at 0.05 mm its mesh is far past what SolidCraft hands a plugin, which
        // refuses it and ends the run. The chord is chosen before the one request.
        let mut h = crate::fake::Fake::<Reader>::default();
        h.add_ball("Globe", 0, [0.0, 0.0, 0.0], 400.0);
        assert!(h.run("model.mesh", json!({"body": "Globe", "tolerance": 0.05})).is_err(), "the fake refuses it at 0.05 mm, as SolidCraft does");
        h.calls.clear();
        let (globe, comps) = measured(&mut h, "Globe");
        let (m, chord) = read(&mut h, "part", "Globe", &globe, &comps, 0.05).unwrap();
        assert!(chord > 0.05 && TOLERANCES.contains(&chord), "{chord}");
        assert_eq!(asked(&h), [chord]);
        assert!(m.triangles.len() as f64 <= MOST_TRIANGLES && m.positions.len() as f64 <= MOST_CORNERS);
        // The finest that fits: the next finer would not have.
        let finer = TOLERANCES[TOLERANCES.iter().position(|&t| t == chord).unwrap() - 1];
        assert_eq!(Detail::of(&globe).fits(finer), Some(false));
    }

    #[test]
    fn a_body_too_detailed_for_any_chord_is_refused_by_name_before_any_mesh_is_asked() {
        // A scanned part of one face and 10226 corners: every corner is in its mesh, at any chord,
        // and SolidCraft hands a plugin 8192.
        let mut h = crate::fake::Fake::<Reader>::default();
        let s = sphere([0.0; 3], 30.0, 72);
        assert!(s.positions.len() > 10000);
        let face = json!({"name": "F1:scan", "plane_normal": null, "point": [0.0, 0.0, -30.0]});
        h.add_mesh("Scan", 0, s.positions.clone(), s.triangles.iter().map(|t| t.map(|i| i as u32)).collect(), vec![face]);
        let (scan, comps) = measured(&mut h, "Scan");
        match read(&mut h, "part", "Scan", &scan, &comps, 0.05) {
            Err(Failure::Input("part", why)) => assert!(why.contains("`Scan` is too detailed"), "{why}"),
            other => panic!("{:?}", other.map(|(m, t)| (m.triangles.len(), t))),
        }
        assert!(asked(&h).is_empty());
        // So is a mesh body (an imported STL) of more triangles than SolidCraft hands over: its
        // triangles are its faces, at every chord.
        let stl = json!({"vertices": 8000, "edges": 30000, "faces": 20000, "face_types": {"mesh": 20000}, "measured_by": "mesh"});
        assert_eq!(chord(&Detail::of(&stl), 0.05), None);
        let stl = json!({"vertices": 5000, "edges": 15000, "faces": 10000, "face_types": {"mesh": 10000}, "measured_by": "mesh"});
        assert_eq!(chord(&Detail::of(&stl), 0.05), Some(0.05));
        // And a small scanned part is read at the finest chord.
        let small = sphere([0.0; 3], 30.0, 24);
        h.add_mesh("Pebble", 0, small.positions, small.triangles.iter().map(|t| t.map(|i| i as u32)).collect(), Vec::new());
        let (pebble, comps) = measured(&mut h, "Pebble");
        assert_eq!(read(&mut h, "part", "Pebble", &pebble, &comps, 0.05).unwrap().1, 0.05);
    }

    #[test]
    fn the_estimate_follows_what_solidcraft_gave() {
        // Bodies SolidCraft 0.51.2 meshed: inspect.measure's entry, and the triangles model.mesh
        // gave at 0.05 mm (none: refused, over the budget).
        let body = |v: f64, e: f64, f: f64, types: Value, a: f64, vol: f64, max: [f64; 3]| json!({"vertices": v, "edges": e, "faces": f, "face_types": types, "area_mm2": a, "volume_mm3": vol, "bbox": {"min": [0, 0, 0], "max": max}});
        let cases = [
            // OmiMold's driver: 2486 triangles at 0.05.
            ("driver", body(6.0, 8.0, 5.0, json!({"cylinder": 2, "plane": 2, "sphere": 1}), 3021.0, 8249.0, [28.0, 28.0, 30.0]), Some(2486.0)),
            // A 100 mm ball: 16128 triangles at 0.05, just within the budget.
            ("ball", body(2.0, 1.0, 1.0, json!({"sphere": 1}), 31416.0, 523599.0, [100.0, 100.0, 100.0]), Some(16128.0)),
            // A 300 mm ball: refused at 0.05 (32032 triangles).
            ("globe", body(2.0, 1.0, 1.0, json!({"sphere": 1}), 282743.0, 14137167.0, [300.0, 300.0, 300.0]), None),
            // A 200 mm plate of 400 holes 6 mm across: refused at 0.2 (34322 triangles); 14476 at
            // 0.8.
            ("holes", body(808.0, 1212.0, 406.0, json!({"cylinder": 400, "plane": 6}), 107_419.0, 172_142.0, [200.0, 200.0, 6.0]), None),
        ];
        for (name, m, real) in &cases {
            let (d, real) = (Detail::of(m), *real);
            let t = if *name == "holes" { 0.2 } else { 0.05 };
            // What it says fits, fits.
            if d.fits(t) == Some(true) {
                assert!(real.is_some_and(|n| n <= MOST_TRIANGLES), "{name}: {}", d.triangles(t).unwrap());
            }
        }
        // The driver and the 100 mm ball are read at 0.05, the globe and the plate coarser.
        let chords: Vec<Option<f64>> = cases.iter().map(|(_, m, _)| chord(&Detail::of(m), 0.05)).collect();
        assert_eq!(chords, [Some(0.05), Some(0.05), Some(0.2), Some(0.8)]);
        // Not told enough: the coarsest chord.
        assert_eq!(chord(&Detail::of(&json!({"name": "Thing"})), 0.05), Some(3.2));
        // Any chord: the finest within a budget, between two.
        let d = Detail::of(&cases[1].1);
        let t = d.finest_within(0.02, 10.0, MOST_TRIANGLES).unwrap();
        assert!(t > 0.02 && t < 0.05 && (d.triangles(t).unwrap() * MARGIN - MOST_TRIANGLES).abs() < 1.0, "{t}");
        assert_eq!(d.finest_within(0.02, 10.0, 10.0), None);
        assert_eq!(d.finest_within(5.0, 10.0, MOST_TRIANGLES), Some(5.0));
    }

    #[test]
    fn a_body_of_flat_faces_is_bounded_by_its_edges_and_faces_and_read_up_to_the_budget() {
        // Bodies of flat faces SolidCraft 0.54.1 meshed: inspect.measure's counts, and the
        // triangles model.mesh gave (the same at every chord; none: refused, over the budget).
        let flat = |v: f64, e: f64, f: f64| json!({"vertices": v, "edges": e, "faces": f, "face_types": {"plane": f}, "area_mm2": 1.0, "volume_mm3": 1.0, "bbox": {"min": [0, 0, 0], "max": [400, 400, 6]}});
        let cases = [
            // A box with a step on it: 20 triangles.
            (flat(12.0, 18.0, 8.0), Some(20.0)),
            // A 400 mm plate of 625 square holes, 5008 corners: 12616 triangles, read at 0.05 mm,
            // where the estimate before took its 5008 corners for far more than SolidCraft hands
            // over, and refused it.
            (flat(5008.0, 7512.0, 2506.0), Some(12616.0)),
            // Of 625 triangular holes: 10032.
            (flat(3758.0, 5637.0, 1881.0), Some(10032.0)),
            // Of 900 square holes: refused (18020 triangles).
            (flat(7208.0, 10812.0, 3606.0), None),
        ];
        for (m, real) in &cases {
            let d = Detail::of(m);
            let bound = d.triangles(0.05).unwrap();
            // The same at every chord, and never under what SolidCraft gave.
            assert_eq!(d.triangles(3.2), Some(bound));
            if let Some(n) = real {
                assert!(bound >= *n, "{m}: {bound} < {n}");
            }
            // What fits is read at the finest chord; what does not is refused at every chord.
            assert_eq!(chord(&d, 0.05), real.map(|_| 0.05), "{m}: {bound}");
        }
        // A body of triangles only meets the bound: a tetrahedron is its four faces.
        assert_eq!(Detail::of(&flat(4.0, 6.0, 4.0)).triangles(0.05), Some(4.0));
        // A box is 12 triangles, bounded by 16.
        assert_eq!(Detail::of(&flat(8.0, 12.0, 6.0)).triangles(0.05), Some(16.0));
        // Past 8192 corners, refused all the same.
        assert_eq!(chord(&Detail::of(&flat(8200.0, 12300.0, 4102.0)), 0.05), None);
    }
}
