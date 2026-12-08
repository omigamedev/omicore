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

/// The most triangles `model.mesh` hands a plugin, and the most distinct corners: SolidCraft's
/// transfer budget, the same from 0.51 to 0.57. It refuses a request for a bigger mesh, and ends
/// the run that made a refused request, even one the plugin would catch: no coarser request can
/// follow it, so every request must be for a mesh that fits ([`Fineness`]). A closed mesh has about two triangles for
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

/// The kinds of face `model.faces` and `inspect.measure` name that are not free-form.
const ANALYTIC: [&str; 5] = ["plane", "cylinder", "cone", "sphere", "torus"];

/// The most faces a body has that [`read`] lists (`model.faces`): the reply on more could be over
/// the 1 MiB a command's reply to a plugin may be, which ends the run.
pub const FACES_LISTED: f64 = 2400.0;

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
    /// Some face is free-form ([`Detail::free_form`]): a sweep held by its definition, a blend, an
    /// imported surface, which SolidCraft may divide another way past some chord. `inspect.measure` counts
    /// a gear's flanks, extruded splines, among its `other` faces too, so a body with any is taken
    /// as free-form until `model.faces` tells them apart ([`Detail::listed`]), which it does from
    /// SolidCraft 0.53 (`surface_type`): on 0.51 and 0.52 a gear stays free-form.
    pub free: bool,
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
            free: types.is_some_and(|t| t.keys().any(|k| !ANALYTIC.contains(&k.as_str()) && k != "mesh" && count(k) > 0.0)),
            mesh_body: measured.get("measured_by").and_then(Value::as_str) == Some("mesh") || types.is_some_and(|t| t.contains_key("mesh")),
            area: number("area_mm2"),
            volume: number("volume_mm3"),
            size: sides.map(norm),
            middle: sides.map(|s| s[1]),
        }
    }

    /// Whether a face of `model.faces`' reply is free-form. Its `surface_type` (SolidCraft 0.53 on)
    /// is the kernel's label: a plane, a cylinder, a cone, a sphere or a torus is not; `other` (a
    /// sweep held by its definition, a variable round, a revolved profile) is, as the slipper
    /// spring's coil and the shock's threads are; a `spline` (a B-spline or NURBS surface) is
    /// unless its name's role is a profile curve's side (`F150:side:s1`), the name following its
    /// exact history (`exact`, which says that of the name, not of the surface). That takes a
    /// gear's extruded flank, but a loft's sides (`F12:side:s3`, `F12:side:s1.s3`) and a spline
    /// sweep's too: those are read by main's rule, as main read them. A spline named for another
    /// role (a splined shaft's teeth and spaces, a blend `F4:blend(F1:side:ba|F1:side:bb)`), or
    /// for none (an imported body's), is free-form.
    pub fn free_form(face: &Value) -> bool {
        match face.get("surface_type").and_then(Value::as_str) {
            Some(kind) if ANALYTIC.contains(&kind) => false,
            Some("spline") => {
                let named = face.get("exact").and_then(Value::as_bool) == Some(true);
                let side = face.get("name").and_then(Value::as_str).and_then(|n| n.split_once(':')).is_some_and(|(_, role)| role.starts_with("side:"));
                !(named && side)
            }
            _ => true,
        }
    }

    /// Takes `model.faces`' reply on the body: it is free-form ([`Detail::free`]) when one of its
    /// faces is ([`Detail::free_form`]). A reply that names no face's kind changes nothing.
    pub fn listed(&mut self, reply: &Value) {
        let faces = reply.get("faces").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
        if faces.iter().any(|f| f.get("surface_type").is_some()) {
            self.free = faces.iter().any(Detail::free_form);
        }
    }

    /// Whether `model.faces` is worth asking of it: `inspect.measure` leaves it free-form, and it is
    /// not a mesh body, nor one of more faces than [`FACES_LISTED`], nor one no chord makes fit.
    pub fn unlisted(&self) -> bool {
        self.free && !self.mesh_body && self.faces.is_none_or(|f| f <= FACES_LISTED) && !self.too_detailed()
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
        self.parts(chord).map(|(rims, bent)| rims + bent)
    }

    /// [`Detail::triangles`] in two parts: what its corners, edges and round faces' rims give, and
    /// what its curved faces' bent area does, the part a face divided another way multiplies.
    pub fn parts(&self, chord: f64) -> Option<(f64, f64)> {
        if self.mesh_body {
            return self.faces.map(|f| (f, 0.0));
        }
        let curved = self.curved?;
        if curved == 0.0 {
            return Some(((self.edges? * 10.0 / 3.0 - 4.0 * self.faces?).max(0.0), 0.0));
        }
        let base = PER_CORNER * self.vertices? + PER_EDGE * self.edges? + PER_BODY;
        let (area, volume, size, middle) = (self.area?, self.volume?, self.size?, self.middle?);
        if !(volume > 0.0 && middle > 0.0 && size > 0.0 && chord > 0.0) {
            return None;
        }
        let chord = chord.min(COARSEST_MEASURED);
        let bent = area.powf(1.5) / (chord * (middle * volume).sqrt()) * if self.doubly { 1.0 } else { SINGLY };
        Some((base + ROUND * curved * (size / chord).sqrt(), BENT * bent))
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

/// The chord a body's mesh would be read at by [`Detail`]'s estimate alone: the finest of
/// [`TOLERANCES`] from `finest` on that `detail` says fits SolidCraft's budget ([`Detail::fits`]),
/// or the coarsest of them when it can't tell. None when none fits. [`read`] does not go by it
/// alone ([`Fineness`]).
pub fn chord(detail: &Detail, finest: f64) -> Option<f64> {
    let ladder: Vec<f64> = TOLERANCES.into_iter().filter(|t| *t >= finest - 1e-12).collect();
    match ladder.iter().map(|&t| (t, detail.fits(t))).find(|(_, fits)| *fits != Some(false)) {
        Some((t, Some(true))) => Some(t),
        Some((_, None)) => ladder.last().copied(),
        _ => None,
    }
}

/// The ratio between two chords next to each other on a [`Fineness`] ladder: the cube root of 2,
/// so three steps halve the chord.
pub const STEP: f64 = 1.259_921_049_894_873;

/// The share of the budget the first request's estimate aims at ([`Detail::triangles`], with its
/// [`Detail::margin`]) where a body is read in as many requests as it takes (OmiPrint's check):
/// half. Of 291 bodies of the Omi plugins' host cases SolidCraft 0.57 meshed at chords from 6.4 to
/// 0.02 mm, at every chord no finer than the one wanted whose estimate held half the budget, the
/// most triangles any gave was 8470 (a truck rim, estimated at 5427). The estimate ran up to 13
/// times under only where the counts are small (an Oldham hub: 5606 for 433). [`read`], of a few
/// requests on a coarse ladder, aims at the whole budget, as it always has.
pub const FIRST: f64 = 0.5;

/// How much more a mesh may hold than its counts so far say, at the next chord asked: a chord is
/// asked only when the last count, grown as fast as the chord shrinks (or as fast as the last two
/// counts grew, if faster), this many times over, fits the budget: the room main's check left,
/// which aimed each request at half the budget, and asked nothing finer from 6553 triangles or
/// more. SolidCraft's mesher steps: a face keeps its triangles over a range of chords, then splits
/// them all at once. Of 291 bodies swept from 6.4 to 0.02 mm, the steps past the budget were 2.21
/// times at most where the faces are planes, cylinders, cones or gears' flanks (an axle housing,
/// 8454 triangles at 0.05 mm and 18696 at 0.04), and the slipper spring's 5.7 times, which
/// [`DOUBLY_MARGIN`] holds back. No request follows a count over 6553 triangles, held or not. No
/// history of counts earns less room: the axle housing's counts grew slower than its chord shrank
/// over the six chords before its step (5240 at 0.16 mm to 8454 at 0.05).
pub const JUMP: f64 = 2.0;

/// The most steps of the ladder one request goes finer than the last, for a free-form body
/// ([`Detail::free`]): one, so no count of it is trusted further than the next chord. Another goes
/// as far as its last count, grown as the chord shrinks, [`JUMP`] times over, lets it, as main's
/// check did: no further, and from no larger a count, so it is no more exposed than main's.
pub const FREE_REACH: usize = 1;

/// The chord a request of a body that is not free-form goes to, at the most, of the last: none
/// coarser is asked, as main's check asked none. So none is asked from 6553 triangles or more.
pub const LEAST_MOVE: f64 = 0.8;

/// The margin on the bent part of the estimate ([`Detail::parts`]) of a free-form body
/// ([`Detail::free`]: a sweep held by its definition, a blend, an imported surface), however
/// many faces it has: none of its chords is asked, the first included, whose estimate, its bent
/// part this many times over, is past the budget. Of 291 bodies swept from 6.4 to 0.02 mm, 44
/// rose more than twice across one or two rungs of the ladder, most of them pins, cups and hubs
/// of planes, cylinders and cones under 2500 triangles (an Oldham hub 9.6 times, 572 to 5492),
/// which the counts' room ([`JUMP`]) covers: none of them came near the budget by it. One did:
/// OmiDrive's slipper spring, a helical sweep, meshes at 4650 triangles at 0.0332 mm and 26480 at
/// 0.0315, its swept faces filled another way, 2.9 times the bent part of its estimate there (9041,
/// of 9363), with nothing in the counts before to tell it coming. Four times over, it is read at
/// about 0.08 mm. Gears' flanks, extruded splines SolidCraft holds exactly, are not free-form. The
/// corners, edges and rims of round faces ([`Detail::parts`]) are not multiplied: they mesh the
/// same however a face is filled.
pub const DOUBLY_MARGIN: f64 = 4.0;

/// How a body's mesh is read as fine as SolidCraft hands over, in a few requests, none of which
/// SolidCraft refuses. A refused `model.mesh` ends the run in every SolidCraft a plugin of
/// `min_host_version` 0.51 runs in (0.51.0 to 0.57.0 keep the first failure of a run, fail every
/// later call with it and end the run with it, whatever the plugin does after), and no command
/// tells a mesh's count without handing the mesh over. So each request is chosen by what the counts
/// already handed over say of the next:
///
/// - a body of flat faces only, or a mesh body, meshes the same at every chord: one request, at
///   the finest, when [`Detail::fits`] says it fits;
/// - any other is asked first at the finest chord (from the one wanted to the coarsest allowed)
///   whose estimate, with its margin, holds its share of the budget ([`FIRST`] for
///   [`Fineness::new`]), or at the coarsest when none does or the estimate can't tell;
/// - then, while requests last, at the chord whose triangles, grown from the last count as fast
///   as the chord shrinks, [`JUMP`] times over, would be the budget, however far, when it is
///   [`LEAST_MOVE`] of the last or finer: as main's check did; its corners, grown so, within
///   theirs;
/// - and, for a free-form body ([`Detail::free`]), one step at a time ([`FREE_REACH`]), and only
///   at a chord (the first too) whose estimate, its bent part [`DOUBLY_MARGIN`] times over, fits
///   as well: at its coarsest when the estimate can't tell.
///
/// The mesh read is the last asked, the finest.
#[derive(Clone, Debug)]
pub struct Fineness {
    detail: Detail,
    /// Its chords, finest first: the one wanted, then each [`STEP`] coarser, to the coarsest.
    ladder: Vec<f64>,
    /// The share of the budget the first request's estimate aims at.
    share: f64,
    /// Whether a chord between the ladder's may be asked ([`Fineness::new`]'s plan): not on
    /// [`read`]'s [`TOLERANCES`].
    anywhere: bool,
    /// The chords asked and the triangles and distinct corners each gave, in order.
    pub counts: Vec<(f64, usize, usize)>,
    /// For a body not held to its estimate, the last chord given, as a request carries it, and
    /// unrounded, as main's check carried it on.
    sent: std::cell::Cell<Option<(f64, f64)>>,
}

impl Fineness {
    /// The plan for a body `detail` tells of (from its entry in `inspect.measure`), wanted at the
    /// chord `fine` and read no coarser than `coarse` (mm), its first request aimed at [`FIRST`].
    /// Its chords are rounded to 1e-6 mm, as a request carries them; the last is `coarse`.
    pub fn new(detail: &Detail, fine: f64, coarse: f64) -> Fineness {
        let round = |x: f64| ((x * 1e6).round() / 1e6).max(1e-6);
        let fine = if fine.is_finite() && fine > 0.0 { round(fine) } else { TOLERANCES[0] };
        let coarse = if coarse.is_finite() { round(coarse).max(fine) } else { fine };
        let mut ladder = vec![fine];
        let mut rung = fine;
        loop {
            rung *= STEP;
            if rung >= coarse / STEP.sqrt() {
                break;
            }
            ladder.push(round(rung));
        }
        if coarse > fine {
            ladder.push(coarse);
        }
        ladder.dedup();
        Fineness { detail: detail.clone(), ladder, share: FIRST, anywhere: true, counts: Vec::new(), sent: Default::default() }
    }

    /// The plan on a ladder of its own, `chords` (any order), its first request aimed at `share`
    /// of the budget, as [`read`] reads on [`TOLERANCES`].
    pub fn on(detail: &Detail, chords: &[f64], share: f64) -> Fineness {
        let mut ladder: Vec<f64> = chords.iter().copied().filter(|c| c.is_finite() && *c > 0.0).collect();
        ladder.sort_by(f64::total_cmp);
        ladder.dedup();
        Fineness { detail: detail.clone(), ladder, share, anywhere: false, counts: Vec::new(), sent: Default::default() }
    }

    /// Its chords, finest first.
    pub fn ladder(&self) -> &[f64] {
        &self.ladder
    }

    /// Whether it meshes the same at every chord: flat faces only, or a mesh body.
    fn same(&self) -> bool {
        self.detail.mesh_body || self.detail.curved == Some(0.0)
    }

    /// Whether `chord` may be asked of a free-form body ([`Detail::free`]): its estimate,
    /// the bent part [`DOUBLY_MARGIN`] times over, fits the budget ([`Detail::parts`]); only its
    /// coarsest when the estimate can't tell (a body of no volume). Any chord may of another body.
    pub fn held(&self, chord: f64) -> bool {
        if !self.detail.free {
            return true;
        }
        match self.detail.parts(chord) {
            Some((rims, bent)) => rims + DOUBLY_MARGIN * bent <= MOST_TRIANGLES,
            None => self.ladder.last().is_some_and(|&c| chord >= c * (1.0 - 1e-9)),
        }
    }


    /// The chord asked first; none when no chord makes its mesh fit (too many corners, a mesh body
    /// of too many triangles, or an estimate past the budget even at the coarsest chord), and then
    /// nothing is asked.
    pub fn first(&self) -> Option<f64> {
        let (&fine, &coarse) = (self.ladder.first()?, self.ladder.last()?);
        if self.detail.fits(coarse) == Some(false) {
            return None;
        }
        if self.same() {
            return Some(fine);
        }
        if self.anywhere && !self.detail.free {
            // Main's check's first chord, sent rounded to the micrometre.
            let first = self.detail.finest_within(fine, coarse, self.share * MOST_TRIANGLES).unwrap_or(coarse);
            return Some(self.send(first));
        }
        let within = |c: f64| self.detail.triangles(c).is_some_and(|n| n * self.detail.margin() <= self.share * MOST_TRIANGLES) && self.held(c);
        // The finest step of the ladder within, then the finest chord within between it and the
        // step finer, rounded up to the micrometre.
        let Some(k) = self.ladder.iter().position(|&c| within(c)) else { return Some(coarse) };
        if k == 0 || !self.anywhere {
            return Some(self.ladder[k]);
        }
        let (mut lo, mut hi) = (self.ladder[k - 1], self.ladder[k]);
        for _ in 0..40 {
            let mid = (lo + hi) / 2.0;
            if within(mid) {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        Some(((hi * 1e6).ceil() / 1e6).min(self.ladder[k]))
    }

    /// How fast its count grows as the chord shrinks, by its counts so far: as fast as the chord
    /// shrinks, or as fast as the last two counts grew, if faster.
    pub fn growth(&self) -> f64 {
        match self.counts.as_slice() {
            [.., (c0, n0, _), (c1, n1, _)] if c1 < c0 && n1 > n0 && *n0 > 0 => ((*n1 as f64 / *n0 as f64).ln() / (c0 / c1).ln()).max(1.0),
            _ => 1.0,
        }
    }

    /// The most triangles and corners its mesh at `chord` may have by its last count, [`JUMP`]
    /// included: none before any count.
    pub fn predict(&self, chord: f64) -> Option<(f64, f64)> {
        let &(c, n, v) = self.counts.last()?;
        let grown = (c / chord).max(1.0).powf(self.growth()) * JUMP;
        Some((n as f64 * grown, v as f64 * grown))
    }

    /// Whether `chord` may be asked: what its last count predicts fits the budget
    /// ([`Fineness::predict`]), and its estimate does too where it is held to it
    /// ([`Fineness::held`]).
    pub fn safe(&self, chord: f64) -> bool {
        self.predict(chord).is_some_and(|(n, v)| n <= MOST_TRIANGLES && v <= MOST_CORNERS) && self.held(chord)
    }

    /// Takes the count of the mesh asked at `chord` (its `triangles` and distinct `corners`) and
    /// gives the chord to ask next: for a free-form body, the finest of the ladder at most
    /// [`FREE_REACH`] step finer that may be asked ([`Fineness::safe`]: its count grown as the
    /// chord shrinks, or as its last two counts grew, if faster), from 6553 triangles or fewer,
    /// as main's check; for another, the chord its count
    /// lets go by [`JUMP`], grown as the chord shrinks, when that is [`LEAST_MOVE`] of `chord` or
    /// finer. None when
    /// none is, or when the body meshes the same at every chord.
    pub fn next(&mut self, chord: f64, triangles: usize, corners: usize) -> Option<f64> {
        self.counts.push((chord, triangles, corners));
        if self.same() {
            return None;
        }
        if self.detail.free || !self.anywhere {
            // From no larger a count than main's check asked from: the first chord may fall just
            // coarser than a step of the ladder, so the step finer may be 1 or 2 % away.
            if triangles as f64 * JUMP > LEAST_MOVE * MOST_TRIANGLES {
                return None;
            }
            let finer: Vec<f64> = self.ladder.iter().copied().take_while(|&c| c < chord * (1.0 - 1e-9)).collect();
            return finer[finer.len().saturating_sub(FREE_REACH)..].iter().copied().find(|&c| self.safe(c));
        }
        // As main's check: the chord whose triangles, grown as the chord shrinks, JUMP times over,
        // would be the budget, rounded up; asked when it is LEAST_MOVE of the last or finer. Its
        // corners, grown so, must fit as they are: a closed mesh has about half as many corners
        // as triangles, so they bind only where the mesh is not closed. (Its corners held to JUMP
        // too, or its triangles grown as its last two counts grew, a firm monster tire, 4944
        // triangles from 24 mm to 0.8, went 1.38 times coarser than main's check read it.)
        // Reckoned from the chord unrounded, as main's check did, and sent rounded.
        let fine = *self.ladder.first()?;
        let tol = match self.sent.get() {
            Some((sent, tol)) if (sent - chord).abs() < 1e-12 => tol,
            _ => chord,
        };
        let wanted = (tol * triangles as f64 * JUMP / MOST_TRIANGLES).max(tol * corners as f64 / MOST_CORNERS).max(fine);
        (tol > fine * (1.0 + 1e-9) && wanted <= LEAST_MOVE * tol).then(|| self.send(wanted))
    }

    /// `chord` as a request carries it, rounded to the micrometre, kept unrounded for the next.
    fn send(&self, chord: f64) -> f64 {
        let sent = (chord * 1e6).round() / 1e6;
        self.sent.set(Some((sent, chord)));
        sent
    }
}

/// Asks for `body`'s mesh (`model.mesh`, by the name its component knows it by) as [`Fineness`]
/// plans, in at most `requests` requests, wanted at `fine` and no coarser than `coarse` (mm):
/// SolidCraft's last reply and the chord it was asked at. None when no chord makes the mesh fit,
/// and then nothing is asked. `detail` is the body's entry in `inspect.measure`, read.
pub fn request(host: &mut dyn Host, body: &str, detail: &Detail, fine: f64, coarse: f64, requests: usize) -> Result<Option<(Value, f64)>, Failure> {
    ask(host, body, Fineness::new(detail, fine, coarse), requests)
}

/// [`request`] by the plan `plan`.
pub fn ask(host: &mut dyn Host, body: &str, mut plan: Fineness, requests: usize) -> Result<Option<(Value, f64)>, Failure> {
    let Some(mut chord) = plan.first() else { return Ok(None) };
    let mut asked = 0;
    loop {
        let reply = host.run("model.mesh", json!({"body": body, "tolerance": chord}))?;
        asked += 1;
        let count = |key: &str| reply.get(key).and_then(Value::as_array).map_or(0, Vec::len);
        match plan.next(chord, count("triangles"), count("positions")) {
            Some(finer) if asked < requests.max(1) => chord = finer,
            _ => return Ok(Some((reply, chord))),
        }
    }
}

/// The most requests [`read`] makes for one mesh: one, as before there was a plan. [`TOLERANCES`]
/// are four times apart, so a second request would go 4 or 16 times finer on counts that say
/// nothing of a step that far.
pub const READ_REQUESTS: usize = 1;

/// Reads `body`'s mesh (`model.mesh`) in the design's coordinates, and the chord it was read at.
/// SolidCraft gives it in the coordinates of the component that holds the body, which
/// `components` (`component.list`'s reply) places. The chord is one of [`TOLERANCES`] from
/// `finest` on, as [`Fineness`] plans on them from `measured` (the body's entry in
/// `inspect.measure`'s reply), in [`READ_REQUESTS`] request: the finest whose estimate, with its
/// margin, fits the whole budget ([`chord`]'s, as before there was a plan), and held to
/// [`DOUBLY_MARGIN`] where it is free-form, as `model.faces` tells when `inspect.measure` can't
/// ([`Detail::unlisted`]: one more call). A body too detailed for any is refused for the form's
/// field `key`, naming it, and nothing is asked. Plugins that read meshes list `inspect.measure`,
/// `model.faces` and `model.mesh` in their manifest.
pub fn read(host: &mut dyn Host, key: &'static str, body: &str, measured: &Value, components: &Value, finest: f64) -> Result<(Mesh, f64), Failure> {
    let ladder: Vec<f64> = TOLERANCES.into_iter().filter(|t| *t >= finest - 1e-12).collect();
    let mut detail = Detail::of(measured);
    if detail.unlisted() {
        detail.listed(&host.run("model.faces", json!({"body": body}))?);
    }
    let plan = Fineness::on(&detail, if ladder.is_empty() { &TOLERANCES[TOLERANCES.len() - 1..] } else { &ladder }, 1.0);
    let Some((reply, tolerance)) = ask(host, body, plan, READ_REQUESTS)? else {
        return Err(Failure::Input(key, format!("`{body}` is too detailed to read: its mesh would hold more than the {MOST_TRIANGLES} triangles SolidCraft hands a plugin, even at a chord of {} mm", TOLERANCES[TOLERANCES.len() - 1])));
    };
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
        const COMMANDS: &'static [&'static str] = &["component.list", "inspect.measure", "model.faces", "model.mesh"];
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
    fn a_large_body_is_read_coarser_in_a_few_requests_none_of_them_refused() {
        // An 800 mm ball: at 0.05 mm its mesh is far past what SolidCraft hands a plugin, which
        // refuses it and ends the run (the fake fails the request, and `read` with it).
        let mut h = crate::fake::Fake::<Reader>::default();
        h.add_ball("Globe", 0, [0.0, 0.0, 0.0], 400.0);
        assert!(h.run("model.mesh", json!({"body": "Globe", "tolerance": 0.05})).is_err(), "the fake refuses it at 0.05 mm, as SolidCraft does");
        h.calls.clear();
        let (globe, comps) = measured(&mut h, "Globe");
        let (m, chord) = read(&mut h, "part", "Globe", &globe, &comps, 0.05).unwrap();
        assert!(chord > 0.05 && TOLERANCES.contains(&chord), "{chord}");
        let chords = asked(&h);
        assert!(!chords.is_empty() && chords.len() <= READ_REQUESTS, "{chords:?}");
        assert!(chords.windows(2).all(|w| w[1] < w[0]), "each request finer than the last: {chords:?}");
        assert_eq!(chords.last(), Some(&chord), "the mesh read is the last asked");
        assert!(m.triangles.len() as f64 <= MOST_TRIANGLES && m.positions.len() as f64 <= MOST_CORNERS);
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

    /// A host whose `model.mesh` gives `count(chord)` triangles, half as many corners, and refuses
    /// a mesh past the budget as SolidCraft does: the run fails then, and every later call too.
    struct Counts<F: Fn(f64) -> usize> {
        count: F,
        asked: Vec<(f64, usize)>,
        refused: bool,
    }

    impl<F: Fn(f64) -> usize> Counts<F> {
        fn new(count: F) -> Self {
            Counts { count, asked: Vec::new(), refused: false }
        }
    }

    impl<F: Fn(f64) -> usize> Host for Counts<F> {
        fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
            assert_eq!(command, "model.mesh");
            if self.refused {
                return Err(Failure::Command(command.into(), "the run has failed".into()));
            }
            let chord = args["tolerance"].as_f64().unwrap();
            let n = (self.count)(chord);
            self.asked.push((chord, n));
            if n as f64 > MOST_TRIANGLES || (n / 2 + 2) as f64 > MOST_CORNERS {
                self.refused = true;
                return Err(Failure::Command(command.into(), format!("mesh exceeds the plugin transfer budget: {n} triangles, at most 16384")));
            }
            Ok(json!({"positions": vec![json!([0, 0, 0]); n / 2 + 2], "triangles": vec![json!([0, 1, 2]); n], "component": 0}))
        }
        fn progress(&mut self, _: f32, _: &str) {}
        fn cancelled(&mut self) -> bool {
            false
        }
        fn open_form(&mut self, _: &str, _: &Value) -> Result<(), Failure> {
            Ok(())
        }
    }

    /// `inspect.measure`'s entry for a body of `curved` faces of the kinds given (and `planes`
    /// planes), its area, volume and box.
    fn body(vertices: f64, edges: f64, kinds: Value, area: f64, volume: f64, size: V3) -> Detail {
        let faces: f64 = kinds.as_object().unwrap().values().filter_map(Value::as_f64).sum();
        Detail::of(&json!({"vertices": vertices, "edges": edges, "faces": faces, "face_types": kinds, "area_mm2": area, "volume_mm3": volume, "bbox": {"min": [0, 0, 0], "max": size}}))
    }

    /// The count a body measured at `samples` (chord, triangles; coarsest first) gives at `chord`:
    /// that of the nearest sample as fine or finer, the most it can be between them.
    fn stepped(samples: &'static [(f64, usize)]) -> impl Fn(f64) -> usize {
        move |chord| samples.iter().find(|(c, _)| *c <= chord + 1e-12).or(samples.last()).unwrap().1
    }

    /// Reads it as OmiPrint's check does: wanted at a two-thousandth of its size (0.02 mm at
    /// least), no coarser than a tenth of it, in at most 8 requests. Gives the chords asked and
    /// the counts they gave, and the chord read at.
    fn plan_read<F: Fn(f64) -> usize>(d: &Detail, diag: f64, count: F) -> (Vec<(f64, usize)>, Option<f64>, bool) {
        plan_read_in(d, diag, count, 8)
    }

    /// [`plan_read`] in at most `requests` requests.
    fn plan_read_in<F: Fn(f64) -> usize>(d: &Detail, diag: f64, count: F, requests: usize) -> (Vec<(f64, usize)>, Option<f64>, bool) {
        let fine = (diag / 2000.0).clamp(0.02, 0.5);
        let mut h = Counts::new(count);
        let got = ask(&mut h, "Body", Fineness::new(d, fine, (diag / 10.0).max(fine)), requests);
        let read = got.as_ref().ok().and_then(|g| g.as_ref().map(|(_, c)| *c));
        (h.asked, read, got.is_err())
    }

    /// No request after the first goes further than it may: one step of the ladder for a
    /// free-form body; for another, only where its last count, grown as the chord shrinks,
    /// [`JUMP`] times over, fits the budget, as main's check went.
    fn reaches(d: &Detail, asked: &[(f64, usize)]) -> bool {
        asked.windows(2).all(|w| {
            let ratio = w[0].0 / w[1].0;
            // From no larger a count than main's check asked from, held or not.
            if w[0].1 as f64 * JUMP > LEAST_MOVE * MOST_TRIANGLES {
                return false;
            }
            if d.free {
                ratio <= STEP * (1.0 + 1e-5)
            } else {
                // Rounded to the micrometre, as main's check sent it.
                w[0].1 as f64 * ratio * JUMP <= MOST_TRIANGLES * (1.0 + 1e-5)
            }
        })
    }

    // OmiDrive's slipper spring as SolidCraft 0.57 meshed it: 4650 triangles at 0.0332 mm, 26480
    // at 0.0315, its 4 swept faces filled another way, with nothing in the counts before to tell it.
    const SPRING: &[(f64, usize)] = &[
        (6.4, 460),
        (0.8, 560),
        (0.4, 698),
        (0.3, 946),
        (0.2, 1234),
        (0.146, 1412),
        (0.1, 1894),
        (0.09, 1976),
        (0.07, 2562),
        (0.05, 3590),
        (0.04, 3816),
        (0.035, 4342),
        (0.0332, 4650),
        (0.0315, 26480),
        (0.0285, 28068),
        (0.025, 30284),
    ];

    /// The slipper spring's entry in `inspect.measure`, its coil `length` times as long (its area
    /// and volume so too), of these kinds of face.
    fn spring_of(length: f64, kinds: Value) -> Detail {
        body(18.0, 30.0, kinds, 1900.97 * length, 1461.69 * length, [14.49, 14.49, 25.97 * length])
    }

    #[test]
    fn a_helical_sweep_that_steps_past_the_budget_is_read_before_its_step() {
        let spring = spring_of(1.0, json!({"cone": 2, "cylinder": 4, "other": 4, "plane": 4}));
        assert!(spring.doubly && spring.curved == Some(10.0));
        let (asked, read, refused) = plan_read(&spring, 31.5, stepped(SPRING));
        assert!(!refused, "{asked:?}");
        let read = read.unwrap();
        // Its estimate's bent part, 4 times over, holds it at about 0.08 mm.
        assert!(read > 0.06 && read < 0.1, "read at {read} mm: {asked:?}");
        assert!(asked.len() <= 3 && reaches(&spring, &asked), "{asked:?}");
        // Its counts alone would have asked past the step: the estimate holds it back.
        let mut counted = Fineness::new(&spring, 0.02, 3.15);
        counted.counts.push((0.04, 3816, 1910));
        assert!(counted.predict(0.0315).unwrap().0 <= MOST_TRIANGLES);
        assert!(!counted.held(0.0315) && !counted.safe(0.0315));
        // The step: 2.9 times the bent part of the estimate, under the margin.
        let (rims, bent) = spring.parts(0.0315).unwrap();
        assert!(26480.0 < rims + DOUBLY_MARGIN * bent && 26480.0 > rims + 2.8 * bent, "{rims} {bent}");
    }

    #[test]
    fn the_slipper_spring_s_coil_is_never_refused_at_any_length_nor_any_count_of_faces() {
        // The same coil shorter and longer, its counts so too (at 55 % it gives 14564 at 0.0315 mm,
        // at 150 % 39720), and with more round faces of other kinds (17 curved faces): no request
        // is refused, in 8 requests, 4 or 2. Its counts and its estimate both grow with its length
        // here, so the lengths other than 1 test little that length 1 does not: the coils
        // SolidCraft meshed, below, are what test the margin.
        for length in [0.55, 0.6, 0.7, 0.85, 1.0, 1.5] {
            for kinds in [json!({"cone": 2, "cylinder": 4, "other": 4, "plane": 4}), json!({"cone": 2, "cylinder": 11, "other": 4, "plane": 4})] {
                let spring = spring_of(length, kinds.clone());
                for requests in [8, 4, 2] {
                    let count = move |c: f64| (stepped(SPRING)(c) as f64 * length) as usize;
                    let (asked, read, refused) = plan_read_in(&spring, 31.5 * length.max(0.6), count, requests);
                    let case = format!("{length} of its length, {kinds}, {requests} requests: {asked:?}");
                    assert!(!refused && read.is_some() && reaches(&spring, &asked), "{case}");
                    // Never at the step or past it.
                    assert!(asked.iter().all(|&(c, _)| c > 0.0332), "{case}");
                }
            }
        }
        // As SolidCraft 0.57 meshed the coil at one and a half times its length (8 swept faces):
        // 5194 triangles at 0.04 mm, 34816 at 0.0317.
        const LONGER: &[(f64, usize)] = &[(0.32, 884), (0.254, 1152), (0.2016, 1444), (0.16, 1702), (0.127, 2016), (0.1008, 2452), (0.08, 2846), (0.0635, 3468), (0.0504, 4582), (0.04, 5194), (0.0317, 34816)];
        let longer = body(26.0, 44.0, json!({"cone": 2, "cylinder": 4, "other": 8, "plane": 5}), 2309.79, 1789.39, [14.49, 14.49, 35.83]);
        let (asked, read, refused) = plan_read(&longer, 41.0, stepped(LONGER));
        assert!(!refused && read.is_some_and(|r| r > 0.04) && reaches(&longer, &asked), "{asked:?}");
        // Its step there is 3.16 times the bent part of its estimate: the margin of 4 leaves it 27 %
        // more, where the 3 coils' left 38 % (2.9 times). The coil SolidCraft meshed at 55 % to
        // 85 % of its length (its cap apart, 15 faces) did not step down to 0.02 mm; read as they
        // came, none is refused, and each is held where its estimate says.
        let measured = |vertices: f64, edges: f64, area: f64, volume: f64| {
            Detail::of(&json!({"vertices": vertices, "edges": edges, "faces": 15, "face_types": {"cone": 2, "cylinder": 4, "other": 4, "plane": 5}, "area_mm2": area, "volume_mm3": volume, "bbox": {"min": [-7.2426, -7.2426, -45.0706], "max": [7.2426, 7.2426, -19.1]}}))
        };
        const AT_55: &[(f64, usize)] = &[(0.32, 536), (0.253984, 568), (0.201587, 740), (0.16, 740), (0.126992, 836), (0.100794, 852), (0.08, 1156), (0.063496, 1452), (0.050397, 1904), (0.04, 1904), (0.031748, 2482), (0.025198, 2774), (0.02, 3290)];
        const AT_70: &[(f64, usize)] = &[(0.32, 634), (0.253984, 634), (0.201587, 728), (0.16, 728), (0.126992, 1052), (0.100794, 1262), (0.08, 1414), (0.063496, 1746), (0.050397, 2006), (0.04, 2006), (0.031748, 2916), (0.025198, 3846), (0.02, 3938)];
        const AT_85: &[(f64, usize)] = &[(0.32, 892), (0.253984, 912), (0.201587, 1322), (0.16, 1374), (0.126992, 1870), (0.100794, 1904), (0.08, 2270), (0.063496, 2258), (0.050397, 2996), (0.04, 3114), (0.031748, 4158), (0.025198, 4540), (0.02, 4934)];
        for (coil, counts) in [(measured(19.0, 30.0, 1502.87, 1130.58), AT_55), (measured(19.0, 30.0, 1678.7, 1260.91), AT_70), (measured(22.0, 35.0, 1844.81, 1389.99), AT_85)] {
            assert!(coil.free);
            let (asked, read, refused) = plan_read(&coil, 31.5, stepped(counts));
            assert!(!refused && reaches(&coil, &asked), "{asked:?}");
            let plan = Fineness::new(&coil, 0.02, 3.15);
            let read = read.unwrap();
            assert!(plan.held(read) && (read <= 0.02 + 1e-9 || !plan.held(read / STEP) || asked.len() == 8), "{asked:?}");
        }
    }

    #[test]
    fn a_free_form_body_is_told_from_a_gear_by_its_faces() {
        // `inspect.measure` counts a gear's flanks, extruded splines, and the slipper spring's
        // coil, a helical sweep, both as `other`: free-form until `model.faces` tells them apart.
        let mut gear = body(700.0, 1050.0, json!({"cylinder": 96, "other": 48, "plane": 50}), 9000.0, 20000.0, [50.0, 50.0, 10.0]);
        let mut spring = body(18.0, 30.0, json!({"cone": 4, "cylinder": 4, "other": 4, "plane": 4}), 1900.97, 1461.69, [14.49, 14.49, 25.97]);
        assert!(gear.free && spring.free && gear.unlisted());
        let flank = json!({"name": "F150:side:s1", "surface_type": "spline", "exact": true});
        let wall = json!({"name": "F150:start", "surface_type": "plane", "exact": true, "plane_normal": [0.0, 0.0, -1.0]});
        let coil = json!({"name": "F171:face:4", "surface_type": "other", "exact": false});
        gear.listed(&json!({"faces": [flank, wall]}));
        spring.listed(&json!({"faces": [wall, coil]}));
        assert!(!gear.free && spring.free);
        // A gear is held to nothing but its counts; the spring to its estimate as well.
        assert!(Fineness::new(&gear, 0.02, 5.0).held(0.02));
        assert!(!Fineness::new(&spring, 0.02, 2.6).held(0.0315));
        // A spline is free-form unless its name, following its history, is a profile curve's
        // side: a loft's sides (SolidCraft's `side:<curve>`, `side:s<k>.<curve>`) are not; a
        // blend of two sides, a splined shaft's tooth, an imported gear's flank (its name worked
        // out from the geometry) are. `exact` says that of the name; a torus is a torus either way.
        assert!(Detail::free_form(&json!({"name": "F150:side:s1", "surface_type": "spline", "exact": false})));
        assert!(!Detail::free_form(&json!({"name": "F12:side:s3", "surface_type": "spline", "exact": true})));
        assert!(!Detail::free_form(&json!({"name": "F12:side:s1.s3", "surface_type": "spline", "exact": true})));
        assert!(Detail::free_form(&json!({"name": "F4:blend(F1:side:ba|F1:side:bb)", "surface_type": "spline", "exact": true})));
        assert!(Detail::free_form(&json!({"name": "F40:tooth3", "surface_type": "spline", "exact": true})));
        assert!(Detail::free_form(&json!({"surface_type": "spline", "exact": true})));
        assert!(!Detail::free_form(&json!({"name": "F9:fillet", "surface_type": "torus", "exact": false})));
        assert!(Detail::free_form(&json!({"surface_type": "loft"})));
        // A reply that names no kind (an older SolidCraft) leaves it as `inspect.measure` said.
        let mut old = body(700.0, 1050.0, json!({"other": 48, "plane": 50}), 9000.0, 20000.0, [50.0, 50.0, 10.0]);
        old.listed(&json!({"faces": [{"name": "F150:side:s1"}]}));
        assert!(old.free);
    }

    #[test]
    fn a_sphere_is_read_as_fine_as_fits_and_never_past_the_budget() {
        // A ball of 100 mm, meshed in bands that keep each facet within the chord: 4k² triangles,
        // 25000 at 0.02 mm.
        let r = 100.0;
        let count = move |c: f64| {
            let k = (std::f64::consts::PI / (2.0 * (1.0 - c / r).acos())).ceil() as usize;
            4 * k * k
        };
        assert!(count(0.02) as f64 > MOST_TRIANGLES);
        let ball = body(2.0, 3.0, json!({"sphere": 1}), 4.0 * PI * r * r, 4.0 / 3.0 * PI * r.powi(3), [2.0 * r; 3]);
        let (asked, read, refused) = plan_read(&ball, 40.0, count);
        assert!(!refused && reaches(&ball, &asked), "{asked:?}");
        let read = read.unwrap();
        // The finest is past the budget; what is read is as fine as its counts let go, with room
        // for a step twice over: a sphere is no free-form face, held to its estimate.
        assert!(!ball.free && Fineness::new(&ball, 0.02, 4.0).held(0.02));
        let n = asked.last().unwrap().1 as f64;
        assert!(read > 0.02 && n * STEP * JUMP > MOST_TRIANGLES / 1.01, "{asked:?}");
    }

    #[test]
    fn the_first_request_is_the_finest_whose_estimate_holds_half_the_budget() {
        // A drum of 30 round faces 100 mm across.
        let drum = body(100.0, 150.0, json!({"cylinder": 30, "plane": 20}), 40000.0, 400000.0, [100.0, 100.0, 50.0]);
        let plan = Fineness::new(&drum, 0.02, 15.0);
        let est = |c: f64| drum.triangles(c).unwrap() * drum.margin();
        let first = plan.first().unwrap();
        assert!(0.02 < first && first < 15.0, "{first}");
        assert!(est(first) <= FIRST * MOST_TRIANGLES, "{first}");
        assert!(plan.ladder().iter().filter(|&&c| c < first).all(|&c| est(c) > FIRST * MOST_TRIANGLES), "{first}");
        // A face that may curve two ways holds the first request to the estimate's bent part, 4
        // times over, as well.
        let spring = spring_of(1.0, json!({"cone": 2, "cylinder": 4, "other": 4, "plane": 4}));
        let plan = Fineness::new(&spring, 0.02, 3.15);
        let first = plan.first().unwrap();
        assert!(plan.held(first) && !plan.held(first / STEP), "{first}");
    }

    #[test]
    fn a_cone_of_few_triangles_is_read_at_the_chord_wanted_at_once() {
        // A cone 100 mm across: its side in strips round it, 4 triangles to a strip.
        let count = |c: f64| 4 * (std::f64::consts::PI / (1.0 - c / 50.0).acos()).ceil() as usize;
        let cone = body(2.0, 3.0, json!({"cone": 1, "plane": 1}), 25000.0, 130000.0, [100.0, 100.0, 50.0]);
        let (asked, read, refused) = plan_read(&cone, 150.0, count);
        assert!(!refused);
        assert_eq!(read, Some(0.075));
        assert_eq!(asked.len(), 1, "{asked:?}");
    }

    #[test]
    fn a_flat_plate_is_read_once_at_the_finest_chord() {
        // Flat faces mesh the same at every chord.
        let plate = body(8.0, 12.0, json!({"plane": 6}), 22000.0, 50000.0, [100.0, 100.0, 5.0]);
        let (asked, read, refused) = plan_read(&plate, 141.5, |_| 12);
        assert!(!refused);
        assert_eq!(read, Some(0.07075));
        assert_eq!(asked, [(0.07075, 12)]);
    }

    #[test]
    fn a_body_whose_count_jumps_is_read_without_a_refusal() {
        // A rim's count as SolidCraft 0.57 gave it: plateaus, and a step of 1.8 times (6594 at
        // 0.08 mm, after 3656 at 0.1).
        const RIM: &[(f64, usize)] = &[(1.6, 1420), (0.8, 1712), (0.42, 2118), (0.26, 2650), (0.16, 3292), (0.1, 3656), (0.08, 6594), (0.064, 7038), (0.05, 7038), (0.04, 9826), (0.032, 13706), (0.025, 17360)];
        let rim = body(221.0, 346.0, json!({"cylinder": 49, "cone": 8, "plane": 71}), 16097.0, 14918.3, [60.5, 60.5, 30.0]);
        let (asked, read, refused) = plan_read(&rim, 90.8, stepped(RIM));
        assert!(!refused && reaches(&rim, &asked), "{asked:?}");
        assert!(read.unwrap() < 0.1, "{asked:?}");
    }

    #[test]
    fn a_held_body_is_asked_from_no_larger_a_count_than_main_s_check_asked_from() {
        // A free-form body heavy in rims, whose first chord falls just coarser than a step of the
        // ladder: the step finer is only a little finer, so its count's room would let it go from
        // 8041 triangles; main's check asked nothing from over 6553, nor does the plan.
        let d = body(1200.0, 1800.0, json!({"cylinder": 200, "other": 4, "plane": 30}), 40000.0, 400000.0, [120.0, 120.0, 60.0]);
        assert!(d.free);
        let mut plan = Fineness::new(&d, 0.09, 18.0);
        let first = plan.first().unwrap();
        let rung = *plan.ladder.iter().rev().find(|&&c| c < first * (1.0 - 1e-9)).unwrap();
        assert!(plan.held(rung));
        let mut again = plan.clone();
        assert_eq!(plan.next(first, 8041, 4022), None);
        assert_eq!(again.next(first, 6553, 3278), Some(rung));
    }

    #[test]
    fn the_steps_solidcraft_gave_are_read_without_a_refusal() {
        // OmiDrive's dead axle's upper housing as SolidCraft 0.57 meshed it: its counts grow slower
        // than its chord shrinks for six chords, then step 2.21 times (8454 at 0.05 mm, 18696 at
        // 0.04), past the budget. Neither main's check nor the plan asks from 8454.
        const HOUSING: &[(f64, usize)] = &[(3.2, 482), (1.6, 822), (1.2, 870), (0.9, 946), (0.7, 1166), (0.55, 1714), (0.42, 1874), (0.33, 1954), (0.26, 2130), (0.2, 2540), (0.16, 5240), (0.125, 5698), (0.1, 6150), (0.08, 6586), (0.064, 7866), (0.05, 8454), (0.04, 18696), (0.025, 21756)];
        let housing = body(94.0, 141.0, json!({"cylinder": 19, "plane": 32}), 10034.8, 15712.9, [30.2, 177.0, 15.0]);
        let diag = norm([30.2, 177.0, 15.0]);
        let (asked, _, refused) = plan_read(&housing, diag, stepped(HOUSING));
        assert!(!refused && reaches(&housing, &asked), "{asked:?}");
        assert_eq!(main_rule(&housing, diag, stepped(HOUSING), 8), (asked.clone(), false), "{asked:?}");
        // Its Oldham hub: 274 triangles to 0.42 mm, 572 at 0.125 and 5492 at 0.1, 9.6 times.
        const OLDHAM: &[(f64, usize)] = &[(3.2, 274), (0.42, 274), (0.33, 1104), (0.26, 1112), (0.2, 1148), (0.16, 1206), (0.125, 572), (0.1, 5492), (0.08, 5494), (0.064, 5566), (0.05, 5928), (0.04, 6112), (0.032, 1686), (0.025, 2814), (0.02, 2588)];
        let hub = body(34.0, 51.0, json!({"cone": 1, "cylinder": 2, "plane": 14}), 1083.5, 1413.3, [15.0, 15.0, 12.0]);
        let diag = norm([15.0, 15.0, 12.0]);
        let (asked, read, refused) = plan_read(&hub, diag, stepped(OLDHAM));
        assert!(!refused && reaches(&hub, &asked), "{asked:?}");
        assert_eq!(read, Some(0.02));
        assert_eq!(main_rule(&hub, diag, stepped(OLDHAM), 8), (asked, false));
    }

    #[test]
    fn no_request_is_past_the_budget_for_counts_that_grow_and_step_as_solidcraft_s_do() {
        // Counts that grow as the estimate does, from a fifth of it to twice it (the bodies that
        // ran further over it, up to 13 times for an Oldham hub, did so where their counts were
        // far under the budget even at the finest chord), keep each count over a range of chords,
        // and step up once more at some chord as SolidCraft's did: a body of round faces 2.21
        // times (an axle housing, from 8454), 2.6 times where it held under 2000 (two
        // cups, 9.6 times for an Oldham hub under 600); a free-form one (a sweep) to its estimate's
        // corners and rims and 3 times its bent part (the slipper spring's 26480: 5.7 times its
        // 4650 a step coarser).
        // A few hundred triangles at the finest, to many times the budget.
        let mut cases = 0;
        for ratio in [0.2, 0.5, 1.0, 2.0] {
            for plateau in [1.0f64, 1.2, 1.5] {
                for size in [20.0, 80.0, 300.0, 1000.0] {
                    for kinds in [json!({"cylinder": 30, "plane": 20}), json!({"cylinder": 30, "other": 60, "plane": 20}), json!({"sphere": 1})] {
                        for at in [1.5, 3.5, 6.5, 10.5] {
                            let d = body(100.0, 150.0, kinds.clone(), size * size * 2.0, size.powi(3) / 4.0, [size, size, size / 2.0]);
                            let diag = size * 1.5;
                            let fine = (diag / 2000.0).clamp(0.02, 0.5);
                            let step_at = fine * STEP.powf(at);
                            let est = d.clone();
                            let count = move |c: f64| {
                                // The chord rounded up to the plateau it is on.
                                let on = if plateau > 1.0 { fine * plateau.powf(((c / fine).ln() / plateau.ln()).floor()) } else { c };
                                let n = ratio * est.triangles(on).unwrap();
                                if c >= step_at {
                                    n as usize
                                } else if est.free {
                                    let (rims, bent) = est.parts(on).unwrap();
                                    n.max(rims + 3.0 * bent) as usize
                                } else if ratio > 1.0 {
                                    // Twice its estimate holds its steps: where a count near the
                                    // budget was more, the step was in it (8470 for 5427, a rim).
                                    n as usize
                                } else if ratio * est.triangles(step_at).unwrap() < 2000.0 {
                                    (n * 2.6) as usize
                                } else {
                                    (n * 2.21) as usize
                                }
                            };
                            let (asked, read, refused) = plan_read(&d, diag, count);
                            let case = format!("{kinds} {size} mm, {ratio} times its estimate, plateaus of {plateau}, a step at {step_at}: {asked:?}");
                            assert!(!refused && reaches(&d, &asked), "{case}");
                            if read.is_some() {
                                let n = asked.last().unwrap().1 as f64;
                                assert!(n <= MOST_TRIANGLES && asked.len() <= 8, "{case}");
                                // As fine as wanted, or within a few steps of the budget, or held to
                                // its estimate.
                                assert!(read == Some(fine) || n >= MOST_TRIANGLES / 16.0 || d.free, "{case}");
                            }
                            cases += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(cases, 576);
    }

    /// Main's check (origin/main's `mesh_at`, copied): first at the finest chord whose estimate,
    /// 1.5 times over, holds half the budget, or the coarsest; then the chord whose count, grown
    /// as the chord shrinks, is half the budget, however far, while that is 0.8 of the last chord
    /// or finer, each sent rounded to the micrometre. The chords asked with their counts, and
    /// whether the last was refused.
    fn main_rule<F: Fn(f64) -> usize>(d: &Detail, diag: f64, count: F, requests: usize) -> (Vec<(f64, usize)>, bool) {
        let fine = (diag / 2000.0).clamp(0.02, 0.5);
        let coarsest = (diag / 10.0).max(fine);
        let half = MOST_TRIANGLES / 2.0;
        let sent = |x: f64| (x * 1e6).round() / 1e6;
        if d.fits(coarsest) == Some(false) {
            return (Vec::new(), false);
        }
        let same = d.mesh_body || d.curved == Some(0.0);
        let mut tol = if same { fine } else { d.finest_within(fine, coarsest, half).unwrap_or(coarsest) };
        let mut out = Vec::new();
        loop {
            let n = count(sent(tol));
            out.push((sent(tol), n));
            if n as f64 > MOST_TRIANGLES {
                return (out, true);
            }
            let finer = (tol * n as f64 / half).max(fine);
            if same || out.len() >= requests.max(1) || tol <= fine * (1.0 + 1e-9) || finer > 0.8 * tol {
                return (out, false);
            }
            tol = finer;
        }
    }

    #[test]
    fn no_body_is_more_exposed_to_a_refusal_than_main_s_check_left_it_nor_read_coarser_by_a_step() {
        // Bodies of planes and cylinders whose counts grow as their estimates do (their rims as
        // the square root of the chord, their faces as the chord), from a fifth of the estimate to
        // twice it, and step once, at any of 12 chords, by a step SolidCraft gave: 2.21 times (an
        // axle housing, from 8454), 2.6 (cups, from under 2000), 9.6 (an Oldham hub, from 572).
        // Read in 16 requests, or 4 as a run of many bodies leaves each. It asks what main's check
        // asked, chord for chord up to the micrometre a request carries, and is refused only where
        // main's was.
        let (mut cases, mut refined, mut refused, mut main_refused) = (0, 0, 0, 0);
        for size in [20.0f64, 60.0, 150.0, 400.0] {
            for over in [2.0, 6.0, 20.0] {
            // Its area such that its estimate at the finest chord is `over` budgets.
            let diag = size * 1.5;
            let fine = (diag / 2000.0).clamp(0.02, 0.5);
            let of = |area: f64| body(400.0, 600.0, json!({"cylinder": 40, "plane": 60}), area, size.powi(3) / 5.0, [size, size, size / 2.0]);
            let mut area = size * size;
            while of(area).triangles(fine).unwrap() < over * MOST_TRIANGLES {
                area *= 1.1;
            }
            let d = of(area);
            for ratio in [0.2, 0.5, 1.0, 2.0] {
                for (step, below) in [(2.21, f64::INFINITY), (2.6, 2000.0), (9.6, 720.0)] {
                    for at in 0..12 {
                        for requests in [16, 4] {
                            let step_at = fine * STEP.powf(at as f64 + 0.5);
                            // The steps measured came from counts no larger than `below`.
                            let counts = |est: Detail| {
                                move |c: f64| {
                                    let base = |x: f64| ratio * est.triangles(x).unwrap();
                                    (base(c) * if base(step_at) <= below && c < step_at { step } else { 1.0 }) as usize
                                }
                            };
                            let (count, count_main) = (counts(d.clone()), counts(d.clone()));
                            let (asked, read, gone) = plan_read_in(&d, diag, count, requests);
                            let (main, main_gone) = main_rule(&d, diag, count_main, requests);
                            let case = format!("{size} mm, {ratio} times its estimate, step {step} at {step_at}, {requests} requests: plan {asked:?}, main {main:?}");
                            assert!(reaches(&d, &asked), "{case}");
                            assert!(asked.len() == main.len() && asked.iter().zip(&main).all(|(a, m)| (a.0 - m.0).abs() <= 2.1e-6), "{case}");
                            assert!(!gone || main_gone, "{case}");
                            assert_eq!(read.is_some(), !main.is_empty() && !main_gone, "{case}");
                            main_refused += main_gone as usize;
                            cases += 1;
                            refined += (asked.len() > 1) as usize;
                            refused += gone as usize;
                        }
                    }
                }
            }
            }
        }
        assert_eq!(cases, 3456);
        assert!(refined * 5 > cases * 3, "{refined} of {cases} refined");
        // The steps main's check could not survive either, and no other.
        assert!(refused == main_refused && refused * 20 < cases, "{refused} of {cases} refused, main {main_refused}");
    }
}
