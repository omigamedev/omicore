//! A mould's geometry, worked out from the body it is made round: its frame (the pull along w), the
//! planes its sketches lie on, where it parts, where air gathers and where resin goes in, and for a
//! tire, its axis and the space inside it a solid casting fills. Pure geometry on the body's mesh
//! ([`omicore::mesh`]); no host calls.

use omicore::mesh::{add, cross, dot, norm, scale, sub, unit, Mesh};
use omicore::model::{Place, V3};
use omicore::sketch::Plane;

/// A point in a mould's frame: (u, v, w), w along the pull.
pub type P3 = [f64; 3];

/// The mould's frame: `w` along the pull, the way the top half comes off and up while it is
/// poured; `u` and `v` across it, with u × v = w; and its origin `o`, the design's unless a piece is
/// built away from where it casts ([`Frame::placed`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub u: V3,
    pub v: V3,
    pub w: V3,
    pub o: V3,
}

impl Frame {
    /// The design's own axes: w along Z.
    pub const Z: Frame = Frame { u: [1.0, 0.0, 0.0], v: [0.0, 1.0, 0.0], w: [0.0, 0.0, 1.0], o: [0.0, 0.0, 0.0] };

    /// The frame as `place` puts it: a piece built where its layout sets it, rather than where it
    /// casts. Its points are `place`'s images of this frame's.
    pub fn placed(&self, place: &Place) -> Frame {
        Frame { u: place.direction(self.u), v: place.direction(self.v), w: place.direction(self.w), o: place.point(self.o) }
    }

    /// The frame whose w is `w`: u the world axis that lies flattest across it (X, then Y, then
    /// Z on a tie), made square to it; v = w × u. Along X it is (Y, Z, X), along Y (X, −Z, Y).
    pub fn along(w: V3) -> Frame {
        let w = unit(w).unwrap_or([0.0, 0.0, 1.0]);
        let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let mut flattest = axes[0];
        for a in axes {
            if dot(a, w).abs() < dot(flattest, w).abs() - 1e-12 {
                flattest = a;
            }
        }
        let u = unit(sub(flattest, scale(w, dot(flattest, w)))).unwrap_or([1.0, 0.0, 0.0]);
        let tidy = |v: V3| v.map(|c| if c.abs() < 1e-12 { 0.0 } else { c });
        Frame { u: tidy(u), v: tidy(cross(w, u)), w: tidy(w), o: [0.0; 3] }
    }

    /// The world point at (u, v, w).
    pub fn world(&self, p: P3) -> V3 {
        add(self.o, add(add(scale(self.u, p[0]), scale(self.v, p[1])), scale(self.w, p[2])))
    }

    /// A world point in the frame.
    pub fn local(&self, p: V3) -> P3 {
        let d = sub(p, self.o);
        [dot(d, self.u), dot(d, self.v), dot(d, self.w)]
    }

    /// The mesh's box in the frame: its least and greatest (u, v, w). `None` for an empty mesh.
    pub fn bounds(&self, m: &Mesh) -> Option<(P3, P3)> {
        let shift = |axis: V3| dot(self.o, axis);
        let (u, v, w) = (m.span(self.u)?, m.span(self.v)?, m.span(self.w)?);
        let (su, sv, sw) = (shift(self.u), shift(self.v), shift(self.w));
        Some(([u.0 - su, v.0 - sv, w.0 - sw], [u.1 - su, v.1 - sv, w.1 - sw]))
    }

    /// The sketch plane square to the pull at height `w`: sketch x along u and y along v, so a
    /// point's sketch coordinates are its (u, v); its normal is w.
    pub fn level(&self, w: f64) -> Plane {
        Plane::Custom { origin: self.world([0.0, 0.0, w]), x: self.u, y: self.v }
    }

    /// The upright sketch plane through (u, v) = `at`, square to the level direction `d` (a unit
    /// (u, v) vector): sketch x across `d` (along w × d), sketch y up the pull, so sketch
    /// coordinates are (across, w − 0) with the origin at `at`; its normal is `d`.
    pub fn upright(&self, at: [f64; 2], d: [f64; 2]) -> Plane {
        let across = add(scale(self.u, -d[1]), scale(self.v, d[0]));
        Plane::Custom { origin: self.world([at[0], at[1], 0.0]), x: across, y: self.w }
    }

    /// The plane square to u at u = `u`: sketch x along v and y along w, so a point's sketch
    /// coordinates are its (v, w); its normal is u.
    pub fn side(&self, u: f64) -> Plane {
        Plane::Custom { origin: self.world([u, 0.0, 0.0]), x: self.v, y: self.w }
    }

    /// The plane through the axis at (u, v) = `c` along w: sketch x out from the axis along u, y
    /// along w, so a point's sketch coordinates are its (radius, w).
    pub fn axial(&self, c: [f64; 2]) -> Plane {
        Plane::Custom { origin: self.world([c[0], c[1], 0.0]), x: self.u, y: self.w }
    }

    /// The placement that turns the frame onto the world's axes, its u along X, its v along ±Y and
    /// its w along ±Z (`flip` turns it over about u: v along −Y, w along −Z), then shifts by
    /// `shift`: a piece laid as it prints.
    pub fn laid(&self, flip: bool, shift: V3) -> Place {
        let s = if flip { -1.0 } else { 1.0 };
        let (u, v, w) = (self.u, scale(self.v, s), scale(self.w, s));
        Place { x: [u[0], v[0], w[0]], y: [u[1], v[1], w[1]], z: [u[2], v[2], w[2]], at: shift }
    }
}

/// A face counts as square to the pull within this, degrees: neither an undercut nor drafted.
/// SolidCraft meshes a wall's rows of triangles leaning by the chord's sag over their height:
/// 0.5 to 0.9° on a 5 mm boss meshed to 0.05 mm, which a tighter limit counts as undercut.
pub const SQUARE: f64 = 1.0;

/// The least gap between the mesh's corner levels a parting goes in the middle of, mm: a face at
/// a level stays half of it clear of the parting, a few layers of the mould.
pub const PARTING_GAP: f64 = 1.0;

/// Where a two-part mould parts, square to its pull, and what it leaves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Parting {
    /// The parting plane's height along the pull.
    pub h: f64,
    /// The area facing down above the plane, which the top half pulled up drags against, and the
    /// area facing up below it, which the bottom half pulled down does; mm².
    pub upper: f64,
    pub lower: f64,
}

impl Parting {
    pub fn undercut(&self) -> f64 {
        self.upper + self.lower
    }
}

/// The undercut each half of a mould parted at `h` along the unit vector `w` leaves: the area of the
/// triangles above `h` (by their centroids) facing down, and below it facing up, past
/// [`SQUARE`].
pub fn undercuts(m: &Mesh, w: V3, h: f64) -> Parting {
    let upper = m.area_against(w, SQUARE, |t| dot(m.centroid(t), w) > h);
    let lower = m.area_against(scale(w, -1.0), SQUARE, |t| dot(m.centroid(t), w) <= h);
    Parting { h, upper, lower }
}

/// The parting height along `w` with the least undercut: the middle of the longest run of heights
/// that leave the least, kept `inset` from the body's ends and off the levels its corners lie on
/// (a plane through them makes faces the kernel must split). For a sphere, its equator; for a
/// prism, half way up. `None` for a body thinner than twice `inset`.
pub fn best_parting(m: &Mesh, w: V3, inset: f64) -> Option<Parting> {
    best_parting_by(m, w, inset, (1.0, 1.0))
}

/// [`best_parting`] with each half's undercut weighed: a mm² of the upper half's counts `weigh.0`,
/// one of the lower half's `weigh.1`. A lower half that cannot give (a printed parting block) weighs
/// so much more that the parting goes where it has none, if anywhere.
pub fn best_parting_by(m: &Mesh, w: V3, inset: f64, weigh: (f64, f64)) -> Option<Parting> {
    let (lo, hi) = m.span(w)?;
    let (a, b) = (lo + inset, hi - inset);
    if a >= b {
        return None;
    }
    let s = SQUARE.to_radians().sin();
    // Each triangle's height, how it faces and its area.
    let mut tris: Vec<(f64, f64, f64)> = (0..m.triangles.len())
        .filter_map(|t| m.normal(t).map(|n| (dot(m.centroid(t), w), dot(n, w), m.triangle_area(t))))
        .collect();
    tris.sort_by(|x, y| x.0.total_cmp(&y.0));
    let total: f64 = tris.iter().map(|t| t.2).sum();
    let tol = (1e-4 * total).max(1e-6);
    // Below every centroid, every triangle is above the plane: the downward ones drag.
    let mut here: f64 = tris.iter().filter(|t| t.1 < -s).map(|t| t.2 * weigh.0).sum();
    // The runs of heights between successive centroids, each with its undercut.
    let mut runs: Vec<(f64, f64, f64)> = Vec::new();
    let mut from = f64::NEG_INFINITY;
    let mut i = 0;
    while i <= tris.len() {
        let to = if i < tris.len() { tris[i].0 } else { f64::INFINITY };
        let (x0, x1) = (from.max(a), to.min(b));
        if x1 > x0 {
            runs.push((x0, x1, here));
        }
        if i == tris.len() {
            break;
        }
        // Past this centroid (and any at the same height), those triangles are below.
        let level = tris[i].0;
        while i < tris.len() && tris[i].0 == level {
            let (_, n, area) = tris[i];
            if n > s {
                here += area * weigh.1;
            }
            if n < -s {
                here -= area * weigh.0;
            }
            i += 1;
        }
        from = level;
    }
    let least = runs.iter().map(|r| r.2).fold(f64::INFINITY, f64::min);
    // The longest stretch of neighbouring runs that leave the least.
    let mut best: Option<(f64, f64)> = None;
    let mut current: Option<(f64, f64)> = None;
    for &(x0, x1, u) in &runs {
        if u <= least + tol {
            current = Some(match current {
                Some((c0, c1)) if (x0 - c1).abs() < 1e-9 => (c0, x1),
                _ => (x0, x1),
            });
            if let Some(c) = current {
                if best.is_none_or(|b| c.1 - c.0 > b.1 - b.0) {
                    best = Some(c);
                }
            }
        } else {
            current = None;
        }
    }
    let (x0, x1) = best?;
    let mut h = (x0 + x1) / 2.0;
    // Off the corners' levels: the middle of the gap between them nearest the stretch's middle, of
    // the gaps at least PARTING_GAP wide, so that a face at a level stays clear of the parting and
    // the parting stays near the middle; or of the widest gap, when none is that wide.
    let mut levels: Vec<f64> = m.positions.iter().map(|&p| dot(p, w)).filter(|l| *l > x0 && *l < x1).collect();
    levels.sort_by(f64::total_cmp);
    if levels.iter().any(|l| (l - h).abs() < 0.05) {
        let mut edges = vec![x0];
        edges.extend(levels);
        edges.push(x1);
        let gaps: Vec<(f64, f64)> = edges.windows(2).map(|p| (p[0], p[1])).collect();
        let off = |g: &&(f64, f64)| ((g.0 + g.1) / 2.0 - h).abs();
        let wide = gaps.iter().filter(|g| g.1 - g.0 >= PARTING_GAP).min_by(|p, q| off(p).total_cmp(&off(q)));
        if let Some(gap) = wide.or_else(|| gaps.iter().max_by(|p, q| (p.1 - p.0).total_cmp(&(q.1 - q.0)))) {
            h = (gap.0 + gap.1) / 2.0;
        }
    }
    let h = (h * 1000.0).round() / 1000.0;
    Some(undercuts(m, w, h))
}

/// The local highest places of the cavity along `w` above `above`, where air gathers when the
/// mould is poured: one point each, the highest first, none within `apart` of a higher one across
/// the pull, at most `most`.
pub fn air_traps(m: &Mesh, w: V3, above: f64, apart: f64, most: usize) -> Vec<omicore::mesh::High> {
    let mut kept: Vec<omicore::mesh::High> = Vec::new();
    for high in m.highs(w, 0.01) {
        if high.height <= above {
            continue;
        }
        let across = |p: V3| sub(p, scale(w, dot(p, w)));
        if kept.iter().any(|k| norm(sub(across(k.at), across(high.at))) < apart) {
            continue;
        }
        kept.push(high);
        if kept.len() == most {
            break;
        }
    }
    kept
}

/// How near the parting a high point lets its air out through the seam, mm.
pub const SEAM: f64 = 0.3;

/// Whether the high place at `at` (a corner of the mesh, or the centroid of one of its triangles,
/// as [`Mesh::highs`] puts it) faces along `w`: the top of the material, where air rising through
/// the resin gathers, rather than a ceiling of material over a hollow, which the resin fills from
/// above and where no air stays.
pub fn faces_along(m: &Mesh, at: V3, w: V3) -> bool {
    let here = |p: V3| norm(sub(p, at)) < 1e-9;
    let around = (0..m.triangles.len()).filter(|&t| here(m.centroid(t)) || m.corners(t).iter().any(|&p| here(p))).fold([0.0; 3], |acc, t| add(acc, m.area_normal(t)));
    dot(around, w) >= 0.0
}

/// The high places of the cavity along `w` that air stays in, against a mould parted at `h`: those
/// at the parting, which vent through the seam, and those under it, pockets the bottom piece closes
/// over. Each faces along `w` ([`faces_along`]); the highest first.
pub fn traps_under(m: &Mesh, w: V3, h: f64) -> (Vec<omicore::mesh::High>, Vec<omicore::mesh::High>) {
    let lo = m.span(w).map_or(f64::NEG_INFINITY, |s| s.0);
    let (mut seam, mut closed) = (Vec::new(), Vec::new());
    for high in m.highs(w, 0.01) {
        if high.height > h + SEAM || high.height <= lo + SEAM || !faces_along(m, high.at, w) {
            continue;
        }
        if high.height > h - SEAM {
            seam.push(high);
        } else {
            closed.push(high);
        }
    }
    (seam, closed)
}

/// The lowest place of the body along `w` nearest the point `near` (across the pull): where a
/// runner from a sprue there reaches it. The nearest point of the lowest level's triangles, seen
/// along `w` (on a flat bottom, its edge nearest `near`), or the lowest corner.
pub fn lowest_near(m: &Mesh, w: V3, near: V3) -> Option<V3> {
    let (lo, _) = m.span(w)?;
    let f = Frame::along(w);
    let flat = |p: V3| [dot(p, f.u), dot(p, f.v)];
    let target = flat(near);
    let mut best: Option<(f64, V3)> = None;
    for t in 0..m.triangles.len() {
        let corners = m.corners(t);
        if !corners.iter().all(|&p| dot(p, w) <= lo + 0.01) {
            continue;
        }
        let q = nearest_in_triangle(target, corners.map(flat));
        let d = (q[0] - target[0]).hypot(q[1] - target[1]);
        if best.is_none_or(|(b, _)| d < b) {
            best = Some((d, add(add(scale(f.u, q[0]), scale(f.v, q[1])), scale(w, lo))));
        }
    }
    if let Some((_, p)) = best {
        return Some(p);
    }
    let d = |p: &V3| (flat(*p)[0] - target[0]).hypot(flat(*p)[1] - target[1]);
    m.positions.iter().copied().filter(|p| dot(*p, w) <= lo + 1e-9).min_by(|a, b| d(a).total_cmp(&d(b)))
}

/// The point of the triangle `t` nearest `p`, in a plane.
fn nearest_in_triangle(p: [f64; 2], t: [[f64; 2]; 3]) -> [f64; 2] {
    let side = |a: [f64; 2], b: [f64; 2]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let (s0, s1, s2) = (side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0]));
    if (s0 >= 0.0 && s1 >= 0.0 && s2 >= 0.0) || (s0 <= 0.0 && s1 <= 0.0 && s2 <= 0.0) {
        return p;
    }
    let on_side = |a: [f64; 2], b: [f64; 2]| {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = dx * dx + dy * dy;
        let k = if l > 0.0 { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l).clamp(0.0, 1.0) } else { 0.0 };
        [a[0] + k * dx, a[1] + k * dy]
    };
    let far = |q: &[f64; 2]| (q[0] - p[0]).hypot(q[1] - p[1]);
    [on_side(t[0], t[1]), on_side(t[1], t[2]), on_side(t[2], t[0])].into_iter().min_by(|a, b| far(a).total_cmp(&far(b))).unwrap()
}

/// A round body's axis, from its box: the side that differs from the two that agree (to 2 %),
/// and its centre. `None` when no two sides agree: the body is not round about X, Y or Z.
pub fn round_axis(lo: V3, hi: V3) -> Option<(V3, V3)> {
    let d = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
    let same = |a: f64, b: f64| (a - b).abs() <= 0.02 * a.max(b);
    let centre = scale(add(lo, hi), 0.5);
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    // Prefer Z, then Y, then X, when a body agrees on more than one pair (a cube).
    for k in [2, 1, 0] {
        let (i, j) = ((k + 1) % 3, (k + 2) % 3);
        if same(d[i], d[j]) {
            return Some((axes[k], centre));
        }
    }
    None
}

/// A round body in its ring frame: radii from the axis through `c` along w, and heights along w.
#[derive(Clone, Debug, PartialEq)]
pub struct Ring {
    /// Its least and greatest radius.
    pub inner: f64,
    pub outer: f64,
    /// Its lowest and highest point along the axis.
    pub bottom: f64,
    pub top: f64,
}

/// The radii and heights of `m` about the axis through `c` (a (u, v) point) along the frame's w.
pub fn ring(m: &Mesh, f: &Frame, c: [f64; 2]) -> Option<Ring> {
    let mut out: Option<Ring> = None;
    for &p in &m.positions {
        let l = f.local(p);
        let r = (l[0] - c[0]).hypot(l[1] - c[1]);
        out = Some(match out {
            None => Ring { inner: r, outer: r, bottom: l[2], top: l[2] },
            Some(o) => Ring { inner: o.inner.min(r), outer: o.outer.max(r), bottom: o.bottom.min(l[2]), top: o.top.max(l[2]) },
        });
    }
    out
}

/// Where a ray out from the axis at height `z` meets the body's outermost wall, in the half-plane
/// through the axis at angle 0 (along u): the start of the last stretch of material along the
/// ray. Each height of `zs` gets its radius, or none where the ray meets nothing. A tire is round,
/// so one half-plane stands for every angle but where its tread's lugs stand out, which only
/// adds to the outer wall.
pub fn outer_wall(m: &Mesh, f: &Frame, c: [f64; 2], zs: &[f64]) -> Vec<Option<f64>> {
    let segments = half_section(m, f, c);
    zs.iter()
        .map(|&z| {
            let radii = crossings(&segments, z);
            match radii.len() {
                0 => None,
                1 => Some(0.0),
                n => Some(radii[n - 2]),
            }
        })
        .collect()
}

/// The body cut by the plane v = c[1] (through the axis, along u), on the side u > c[0]: each
/// triangle that crosses it leaves a segment, in (radius, height).
fn half_section(m: &Mesh, f: &Frame, c: [f64; 2]) -> Vec<([f64; 2], [f64; 2])> {
    let mut segments: Vec<([f64; 2], [f64; 2])> = Vec::new();
    for t in 0..m.triangles.len() {
        let pts = m.corners(t).map(|p| f.local(p));
        let s = pts.map(|p| p[1] - c[1]);
        let mut cut: Vec<[f64; 2]> = Vec::new();
        for i in 0..3 {
            let j = (i + 1) % 3;
            if (s[i] <= 0.0) != (s[j] <= 0.0) {
                let k = s[i] / (s[i] - s[j]);
                let p = add(pts[i], scale(sub(pts[j], pts[i]), k));
                cut.push([p[0] - c[0], p[2]]);
            }
        }
        if cut.len() == 2 && (cut[0][0] > 0.0 || cut[1][0] > 0.0) {
            segments.push((cut[0], cut[1]));
        }
    }
    segments
}

/// The radii, out from the axis, at which the line at height `z` crosses `segments` (in
/// (radius, height)), least first.
fn crossings(segments: &[([f64; 2], [f64; 2])], z: f64) -> Vec<f64> {
    let mut radii: Vec<f64> = segments
        .iter()
        .filter(|(a, b)| (a[1] <= z) != (b[1] <= z))
        .map(|(a, b)| a[0] + (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1]))
        .filter(|r| *r > 0.0)
        .collect();
    radii.sort_by(f64::total_cmp);
    radii
}

/// What the fill adds to the casting of the tire `m`, mm³: its section `fill` ([`fill_section`]'s,
/// in (radius, height) about the axis through `c` along the frame's w) revolved, less the tire's own
/// material in it (the overlap into its outer wall, and any bead it reaches over) and less what lies
/// inside radius `from` (a rim's, when the tire is cast onto one). Summed over slices `dz` thick,
/// each at its middle, the tire's material taken in the half-plane its outer wall is.
pub fn fill_volume(m: &Mesh, f: &Frame, c: [f64; 2], fill: &[[f64; 2]], from: f64, dz: f64) -> f64 {
    if fill.len() < 3 || dz <= 0.0 {
        return 0.0;
    }
    let edges: Vec<([f64; 2], [f64; 2])> = (0..fill.len()).map(|i| (fill[i], fill[(i + 1) % fill.len()])).collect();
    let (z0, z1) = fill.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p[1]), b.max(p[1])));
    let tire = half_section(m, f, c);
    // The stretches along the line at height z: pairs of crossings, from the axis when it starts in
    // material.
    let stretches = |radii: Vec<f64>| -> Vec<(f64, f64)> {
        let mut r = radii;
        if r.len() % 2 == 1 {
            r.insert(0, 0.0);
        }
        r.chunks(2).map(|p| (p[0], p[1])).collect()
    };
    let ring = |a: f64, b: f64| if b > a { std::f64::consts::PI * (b * b - a * a) } else { 0.0 };
    let n = ((z1 - z0) / dz).ceil().max(1.0) as usize;
    let dz = (z1 - z0) / n as f64;
    let mut volume = 0.0;
    for k in 0..n {
        let z = z0 + dz * (k as f64 + 0.5);
        let solid = stretches(crossings(&tire, z));
        for (a, b) in stretches(crossings(&edges, z)) {
            let a = a.max(from);
            let mut added = ring(a, b);
            for &(s, t) in &solid {
                added -= ring(a.max(s), b.min(t));
            }
            volume += added.max(0.0) * dz;
        }
    }
    volume
}

/// Whether the point `p` lies inside the closed polygon `poly` (the last point joins the first).
fn inside(poly: &[[f64; 2]], p: [f64; 2]) -> bool {
    let mut odd = false;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) {
            odd = !odd;
        }
    }
    odd
}

/// A sector's face counts as square to its pull, outwards from the axis at the sector's middle,
/// within this, degrees: a round face meshed in steps of a few degrees faces up to half a step past
/// square at a half-round sector's ends.
pub const SECTOR_SQUARE: f64 = 3.0;

/// The undercut each piece of a ring mould leaves on its casting, mm²: the faces of the casting
/// that face against the way the piece that forms them pulls off.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RingUndercut {
    /// The base, under the split, pulls down; the lid, over it, up; each sector out from the axis
    /// at its middle.
    pub base: f64,
    pub lid: f64,
    pub sectors: f64,
}

impl RingUndercut {
    pub fn total(&self) -> f64 {
        self.base + self.lid + self.sectors
    }
}

/// [`RingUndercut`] for the tire `m`, round the axis along the frame's w through its origin, cast
/// solid out to its outer wall (`fill`, [`fill_section`]'s) from radius `from` (the core's or the
/// rim's, which forms what lies inside it): a mould that splits at `split` (the base's top and the
/// lid's bottom, one height at the equator) with `sectors` sectors between them, the first starting
/// `start` radians from u. A face whose outside lies in the core, the rim or the fill is the
/// casting's inside, which no piece forms.
pub fn ring_undercuts(m: &Mesh, f: &Frame, fill: &[[f64; 2]], from: f64, split: (f64, f64), sectors: u32, start: f64) -> RingUndercut {
    let square = SQUARE.to_radians().sin();
    let sector_square = SECTOR_SQUARE.to_radians().sin();
    let width = 2.0 * std::f64::consts::PI / f64::from(sectors.max(1));
    let mut out = RingUndercut::default();
    for t in 0..m.triangles.len() {
        let Some(n) = m.normal(t) else { continue };
        let c = f.local(m.centroid(t));
        let n = [dot(n, f.u), dot(n, f.v), dot(n, f.w)];
        let (r, z) = (c[0].hypot(c[1]), c[2]);
        // Just outside the face, in (radius, height): where the fill meets the tire (a hollow's
        // ceiling at the fill's top) the centroid lies on the fill's edge, its outside in the fill.
        let radial = if r > 1e-9 { (n[0] * c[0] + n[1] * c[1]) / r } else { 0.0 };
        let outside = [r + 0.05 * radial, z + 0.05 * n[2]];
        if outside[0] <= from + 0.1 || (fill.len() >= 3 && inside(fill, outside)) {
            continue;
        }
        let area = m.triangle_area(t);
        if (sectors == 0 && z <= split.0) || (sectors > 0 && z < split.0) {
            if n[2] > square {
                out.base += area;
            }
        } else if sectors == 0 || z > split.1 {
            if n[2] < -square {
                out.lid += area;
            }
        } else {
            let j = ((c[1].atan2(c[0]) - start).rem_euclid(2.0 * std::f64::consts::PI) / width).floor();
            let mid = start + width * (j + 0.5);
            if n[0] * mid.cos() + n[1] * mid.sin() < -sector_square {
                out.sectors += area;
            }
        }
    }
    out
}

/// A solid of revolution about Z through the origin, as a mesh: its section (radius, height),
/// counter-clockwise and closed (the last point joins the first), `n` steps round.
pub fn revolved(section: &[[f64; 2]], n: usize) -> Mesh {
    let k = section.len();
    let mut positions = Vec::with_capacity(n * k);
    for j in 0..n {
        let a = 2.0 * std::f64::consts::PI * j as f64 / n as f64;
        for &[r, z] in section {
            positions.push([r * a.cos(), r * a.sin(), z]);
        }
    }
    let at = |j: usize, i: usize| (j % n) * k + i % k;
    let mut triangles = Vec::with_capacity(2 * n * k);
    for j in 0..n {
        for i in 0..k {
            let (a, b, c, d) = (at(j, i), at(j + 1, i), at(j + 1, i + 1), at(j, i + 1));
            triangles.push([a, b, c]);
            triangles.push([a, c, d]);
        }
    }
    Mesh { positions, triangles }
}

/// The heights of a tire's tread band: where its outside lies within `depth` of its widest radius,
/// about the axis through `c` along the frame's w. `None` when no corner does.
pub fn tread_band(m: &Mesh, f: &Frame, c: [f64; 2], outer: f64, depth: f64) -> Option<(f64, f64)> {
    let mut band: Option<(f64, f64)> = None;
    for &p in &m.positions {
        let l = f.local(p);
        if (l[0] - c[0]).hypot(l[1] - c[1]) >= outer - depth {
            band = Some(match band {
                None => (l[2], l[2]),
                Some((a, b)) => (a.min(l[2]), b.max(l[2])),
            });
        }
    }
    band
}

/// The section a solid casting fills inside a tire, from the core out to the tire's outer wall
/// at each height: a polygon in (radius, height), a stair of steps `step` high that reaches
/// `overlap` into the wall, so that with the tire it makes one solid with no hollow and nothing
/// overhanging the core. `walls` are [`outer_wall`]'s radii at the heights `z0 + k step`. Empty
/// when the tire meets the core everywhere.
pub fn fill_section(core: f64, z0: f64, step: f64, walls: &[Option<f64>], overlap: f64) -> Vec<[f64; 2]> {
    let n = walls.len();
    if n < 2 {
        return Vec::new();
    }
    // Each step's radius: the most of the wall's at its two ends.
    let radius: Vec<f64> = (0..n - 1)
        .map(|k| {
            let r = [walls[k], walls[k + 1]].into_iter().flatten().fold(f64::MIN, f64::max);
            if r > core + 0.05 {
                r + overlap
            } else {
                core
            }
        })
        .collect();
    if radius.iter().all(|r| *r <= core) {
        return Vec::new();
    }
    let mut pts: Vec<[f64; 2]> = vec![[core, z0]];
    for (k, r) in radius.iter().enumerate() {
        let (za, zb) = (z0 + step * k as f64, z0 + step * (k + 1) as f64);
        for p in [[*r, za], [*r, zb]] {
            pts.push(p);
        }
    }
    pts.push([core, z0 + step * (n - 1) as f64]);
    // Drop corners that lie in a straight run, and repeats.
    let mut out: Vec<[f64; 2]> = Vec::new();
    for p in pts {
        if out.last().is_some_and(|q: &[f64; 2]| (q[0] - p[0]).abs() < 1e-9 && (q[1] - p[1]).abs() < 1e-9) {
            continue;
        }
        if out.len() >= 2 {
            let (a, b) = (out[out.len() - 2], out[out.len() - 1]);
            let cross = (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
            if cross.abs() < 1e-9 {
                out.pop();
            }
        }
        out.push(p);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    fn cube(lo: V3, hi: V3) -> Mesh {
        let p = |x: usize, y: usize, z: usize| [if x == 0 { lo[0] } else { hi[0] }, if y == 0 { lo[1] } else { hi[1] }, if z == 0 { lo[2] } else { hi[2] }];
        let positions = vec![p(0, 0, 0), p(1, 0, 0), p(1, 1, 0), p(0, 1, 0), p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)];
        let quads = [[0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4], [2, 3, 7, 6], [1, 2, 6, 5], [0, 4, 7, 3]];
        Mesh { positions, triangles: quads.iter().flat_map(|q| [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]).collect() }
    }

    /// A sphere about the origin: its section from pole to pole, the poles' rings shrunk to
    /// almost nothing, which these measures don't mind.
    fn sphere(r: f64, n: usize) -> Mesh {
        let section: Vec<[f64; 2]> = (0..=n)
            .map(|i| {
                let lat = -PI / 2.0 + PI * i as f64 / n as f64;
                [(r * lat.cos()).max(1e-9), r * lat.sin()]
            })
            .collect();
        revolved(&section, 2 * n)
    }

    #[test]
    fn a_frame_along_each_axis_is_right_handed() {
        for (w, u, v) in [([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]), ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]), ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0])] {
            let f = Frame::along(w);
            assert_eq!((f.u, f.v, f.w), (u, v, w), "{w:?}");
            assert_eq!(cross(f.u, f.v), f.w);
        }
        // A slanted pull: still square and right-handed.
        let f = Frame::along([1.0, 1.0, 1.0]);
        assert!(dot(f.u, f.w).abs() < 1e-12 && dot(f.v, f.w).abs() < 1e-12 && (norm(f.u) - 1.0).abs() < 1e-12);
        let c = cross(f.u, f.v);
        assert!((0..3).all(|i| (c[i] - f.w[i]).abs() < 1e-12));
        // World and frame are each other's inverse.
        let p = [3.0, -4.0, 5.0];
        let back = f.world(f.local(p));
        assert!((0..3).all(|i| (back[i] - p[i]).abs() < 1e-12));
    }

    #[test]
    fn a_piece_laid_to_print_has_its_frame_on_the_worlds_axes() {
        let f = Frame::along([1.0, 0.0, 0.0]);
        // Upright: w goes up Z; u along X.
        let up = f.laid(false, [0.0; 3]);
        let near = |a: V3, b: V3| (0..3).all(|i| (a[i] - b[i]).abs() < 1e-12);
        assert!(near(up.point(f.w), [0.0, 0.0, 1.0]) && near(up.point(f.u), [1.0, 0.0, 0.0]) && near(up.point(f.v), [0.0, 1.0, 0.0]));
        // Turned over: w down, v along −Y, u still along X.
        let over = f.laid(true, [5.0, 0.0, 0.0]);
        assert!(near(over.point(f.w), [5.0, 0.0, -1.0]) && near(over.point(f.u), [6.0, 0.0, 0.0]) && near(over.point(f.v), [5.0, -1.0, 0.0]));
    }

    #[test]
    fn planes_have_the_frames_axes() {
        let f = Frame::along([1.0, 0.0, 0.0]);
        let Plane::Custom { origin, x, y } = f.level(7.0) else { panic!() };
        assert_eq!((origin, x, y), ([7.0, 0.0, 0.0], f.u, f.v));
        let Plane::Custom { x, y, .. } = f.side(2.0) else { panic!() };
        assert_eq!(cross(x, y), f.u);
        // Upright, square to the level direction d: its normal is d.
        let Plane::Custom { origin, x, y } = Frame::Z.upright([1.0, 2.0], [0.6, 0.8]) else { panic!() };
        let n = cross(x, y);
        assert!((n[0] - 0.6).abs() < 1e-12 && (n[1] - 0.8).abs() < 1e-12 && n[2].abs() < 1e-12);
        assert_eq!((origin, y), ([1.0, 2.0, 0.0], [0.0, 0.0, 1.0]));
    }

    #[test]
    fn a_sphere_parts_at_its_equator_without_undercut() {
        let s = sphere(10.0, 24);
        let p = best_parting(&s, [0.0, 0.0, 1.0], 0.5).unwrap();
        // The equator is a ring of corners: the parting keeps just off it, within the bands either
        // side, which leave no undercut.
        assert!(p.h.abs() < 0.5 && p.h.abs() > 0.05, "{p:?}");
        assert!(p.undercut() < 1e-6, "{p:?}");
        // Parted 5 above the equator, the band between faces up inside the bottom half, which
        // pulled down drags on it.
        let off = undercuts(&s, [0.0, 0.0, 1.0], 5.0);
        assert!(off.lower > 50.0 && off.upper < 1e-9, "{off:?}");
    }

    #[test]
    fn a_plate_with_a_boss_parts_between_its_bottom_and_its_top() {
        // A plate 40 x 30 x 10 and a block 10 x 10 standing 10 more on it, as one closed mesh is
        // hard to draw by hand; two boxes' surfaces stand for it here: their undercuts are the
        // same.
        let mut m = cube([0.0, 0.0, 0.0], [40.0, 30.0, 10.0]);
        let boss = cube([15.0, 10.0, 10.0], [25.0, 20.0, 20.0]);
        let shift = m.positions.len();
        m.positions.extend(boss.positions);
        m.triangles.extend(boss.triangles.iter().map(|t| t.map(|i| i + shift)));
        let p = best_parting(&m, [0.0, 0.0, 1.0], 0.5).unwrap();
        // The plate's top faces up at 10 and the boss's bottom faces down at 10: between 0.5 and
        // 10 nothing drags but the boss's bottom (100 mm²), which a real part does not have.
        assert!(p.h > 0.5 && p.h < 10.0, "{p:?}");
        assert!((p.undercut() - 100.0).abs() < 1e-6, "{p:?}");
    }

    #[test]
    fn a_parting_keeps_off_the_levels_corners_lie_on() {
        // A box from 0 to 10: half way is 5, which no corner lies on.
        let p = best_parting(&cube([0.0; 3], [20.0, 20.0, 10.0]), [0.0, 0.0, 1.0], 0.5).unwrap();
        assert_eq!(p.h, 5.0);
        // Too thin to part with 5 mm at each end.
        assert!(best_parting(&cube([0.0; 3], [20.0, 20.0, 8.0]), [0.0, 0.0, 1.0], 5.0).is_none());
        // A box 10 tall whose walls the mesher cut in rows at 2 and 5, as a wall meeting another
        // part's top is: half way lies on a row, so the parting goes in the middle of the gap
        // nearest it, between 2 and 5, rather than in the widest gap, near the top.
        let levels = [0.0, 2.0, 5.0, 10.0];
        let corners = [[0.0, 0.0], [20.0, 0.0], [20.0, 20.0], [0.0, 20.0]];
        let mut m = Mesh { positions: Vec::new(), triangles: Vec::new() };
        for z in levels {
            m.positions.extend(corners.iter().map(|c| [c[0], c[1], z]));
        }
        let at = |level: usize, corner: usize| level * 4 + corner % 4;
        for level in 0..3 {
            for c in 0..4 {
                let (a, b, cc, d) = (at(level, c), at(level, c + 1), at(level + 1, c + 1), at(level + 1, c));
                m.triangles.extend([[a, b, cc], [a, cc, d]]);
            }
        }
        m.triangles.extend([[0, 2, 1], [0, 3, 2], [12, 13, 14], [12, 14, 15]]);
        assert!(m.volume() > 3999.0, "{}", m.volume());
        let p = best_parting(&m, [0.0, 0.0, 1.0], 0.5).unwrap();
        assert_eq!(p.h, 3.5, "{p:?}");
    }

    #[test]
    fn air_gathers_at_the_tops_and_resin_goes_in_at_the_bottom() {
        let m = cube([0.0, 0.0, 0.0], [40.0, 30.0, 10.0]);
        let traps = air_traps(&m, [0.0, 0.0, 1.0], 5.0, 3.0, 10);
        assert_eq!(traps.len(), 1);
        assert_eq!(traps[0].height, 10.0);
        assert!(air_traps(&m, [0.0, 0.0, 1.0], 10.0, 3.0, 10).is_empty(), "none above the top");
        // The lowest place nearest a sprue at (−10, 15): the bottom's edge nearest it, where a
        // runner from the sprue first meets the cavity; one under the bottom finds itself.
        let low = lowest_near(&m, [0.0, 0.0, 1.0], [-10.0, 15.0, 0.0]).unwrap();
        assert!((low[0]).abs() < 1e-9 && (low[1] - 15.0).abs() < 1e-9 && low[2] == 0.0, "{low:?}");
        let low = lowest_near(&m, [0.0, 0.0, 1.0], [12.0, 7.0, -5.0]).unwrap();
        assert!((low[0] - 12.0).abs() < 1e-9 && (low[1] - 7.0).abs() < 1e-9, "{low:?}");
        let low = lowest_near(&m, [0.0, 0.0, 1.0], [50.0, -10.0, 3.0]).unwrap();
        assert!((low[0] - 40.0).abs() < 1e-9 && low[1].abs() < 1e-9, "the nearest corner: {low:?}");
    }

    /// The surfaces of `parts` as one mesh; a part `true` is a hollow, its triangles turned inside
    /// out.
    fn joined(parts: &[(Mesh, bool)]) -> Mesh {
        let mut m = Mesh::default();
        for (p, hollow) in parts {
            let shift = m.positions.len();
            m.positions.extend(&p.positions);
            m.triangles.extend(p.triangles.iter().map(|t| if *hollow { [t[0], t[2], t[1]] } else { *t }).map(|t| t.map(|i| i + shift)));
        }
        m
    }

    #[test]
    fn a_high_point_under_the_parting_is_a_closed_pocket_and_a_ceiling_traps_nothing() {
        let up = [0.0, 0.0, 1.0];
        // Two posts, 20 and 12 tall, parted at 14.25: the shorter one's top lies under the parting,
        // a pocket the bottom piece closes over, not at the seam.
        let posts = joined(&[(cube([0.0; 3], [10.0, 10.0, 20.0]), false), (cube([20.0, 0.0, 0.0], [30.0, 10.0, 12.0]), false)]);
        let (seam, closed) = traps_under(&posts, up, 14.25);
        assert!(seam.is_empty(), "{seam:?}");
        assert_eq!(closed.iter().map(|t| t.height).collect::<Vec<_>>(), [12.0]);
        // Parted just over it, it lies at the seam.
        let (seam, closed) = traps_under(&posts, up, 12.1);
        assert_eq!((seam.len(), closed.len()), (1, 0));
        // A block with a hollow inside from 2 to 8, parted over it: the hollow's ceiling is a high
        // place of the mesh, but it is material over the hollow, facing down, and keeps no air.
        let hollow = joined(&[(cube([0.0; 3], [40.0, 30.0, 20.0]), false), (cube([10.0, 10.0, 2.0], [30.0, 20.0, 8.0]), true)]);
        assert!(hollow.highs(up, 0.01).iter().any(|t| t.height == 8.0));
        let (seam, closed) = traps_under(&hollow, up, 13.75);
        assert!(seam.is_empty() && closed.is_empty(), "{seam:?} {closed:?}");
    }

    #[test]
    fn a_round_body_has_its_axis_along_its_odd_side() {
        let (axis, c) = round_axis([-42.5, -42.5, 0.0], [42.5, 42.5, 35.0]).unwrap();
        assert_eq!((axis, c), ([0.0, 0.0, 1.0], [0.0, 0.0, 17.5]));
        let (axis, _) = round_axis([0.0, -40.0, -40.0], [30.0, 40.0, 40.0]).unwrap();
        assert_eq!(axis, [1.0, 0.0, 0.0]);
        assert!(round_axis([0.0; 3], [10.0, 20.0, 30.0]).is_none());
    }

    #[test]
    fn a_tires_outer_wall_is_found_past_its_hollow() {
        // A tire's section like a C open towards the axis: sidewalls 2 thick from radius 28 to 42,
        // the tread band 2 thick from 40 to 42, 0 to 30 high.
        let section = [[28.0, 0.0], [42.0, 0.0], [42.0, 30.0], [28.0, 30.0], [28.0, 28.0], [40.0, 28.0], [40.0, 2.0], [28.0, 2.0]];
        let m = revolved(&section, 48);
        let f = Frame::Z;
        let walls = outer_wall(&m, &f, [0.0, 0.0], &[1.0, 15.0, 29.0, 40.0]);
        // In the sidewalls the wall starts at the bead; in the hollow, at the tread band.
        let near = |a: Option<f64>, b: f64| a.is_some_and(|a| (a - b).abs() < 0.05);
        assert!(near(walls[0], 28.0) && near(walls[1], 40.0) && near(walls[2], 28.0), "{walls:?}");
        assert_eq!(walls[3], None);
        let r = ring(&m, &f, [0.0, 0.0]).unwrap();
        assert!((r.inner - 28.0).abs() < 1e-9 && (r.outer - 42.0).abs() < 1e-9 && r.bottom == 0.0 && r.top == 30.0);
        // Its tread band: where it is within 2 of its widest, all the way up.
        assert_eq!(tread_band(&m, &f, [0.0, 0.0], 42.0, 2.0), Some((0.0, 30.0)));
    }

    #[test]
    fn a_tires_fill_reaches_its_outer_wall_from_the_core() {
        let section = [[28.0, 0.0], [42.0, 0.0], [42.0, 30.0], [28.0, 30.0], [28.0, 28.0], [40.0, 28.0], [40.0, 2.0], [28.0, 2.0]];
        let m = revolved(&section, 48);
        let f = Frame::Z;
        let step = 0.5;
        let zs: Vec<f64> = (0..=60).map(|k| k as f64 * step).collect();
        let walls = outer_wall(&m, &f, [0.0, 0.0], &zs);
        let fill = fill_section(28.0, 0.0, step, &walls, 0.3);
        // A closed stair from the core out past the bead, out past the hollow to the tread, and back.
        assert_eq!(fill.first(), Some(&[28.0, 0.0]));
        assert_eq!(fill.last(), Some(&[28.0, 30.0]));
        let most = fill.iter().map(|p| p[0]).fold(f64::MIN, f64::max);
        assert!((most - 40.3).abs() < 1e-6, "{most}");
        // It never reaches past the tread's inside (40) by more than the overlap.
        assert!(fill.iter().all(|p| p[0] <= 40.3 + 1e-9 && p[0] >= 28.0));
        // A tire that meets the core everywhere needs none.
        let solid = revolved(&[[28.0, 0.0], [42.0, 0.0], [42.0, 30.0], [28.0, 30.0]], 48);
        let walls = outer_wall(&solid, &f, [0.0, 0.0], &zs);
        assert!(fill_section(28.0, 0.0, step, &walls, 0.3).is_empty());
    }

    #[test]
    fn a_fill_adds_the_hollow_and_not_the_tire_it_overlaps() {
        // The C section's hollow is 28 to 40 across and 2 to 28 up: pi (40² - 28²) 26 = 66 652 mm³.
        // The fill reaches 0.3 into the tread and a step into each bead, which are the tire's own.
        let section = [[28.0, 0.0], [42.0, 0.0], [42.0, 30.0], [28.0, 30.0], [28.0, 28.0], [40.0, 28.0], [40.0, 2.0], [28.0, 2.0]];
        let m = revolved(&section, 48);
        let f = Frame::Z;
        let step = 0.25;
        let zs: Vec<f64> = (0..=120).map(|k| k as f64 * step).collect();
        let fill = fill_section(28.0, 0.0, step, &outer_wall(&m, &f, [0.0, 0.0], &zs), 0.3);
        let hollow = PI * (40.0f64.powi(2) - 28.0f64.powi(2)) * 26.0;
        let added = fill_volume(&m, &f, [0.0, 0.0], &fill, 28.0, step / 4.0);
        assert!((added - hollow).abs() < 1e-6 * hollow, "{added} against {hollow}");
        // From a rim standing to 34 across, only the hollow outside it.
        let added = fill_volume(&m, &f, [0.0, 0.0], &fill, 34.0, step / 4.0);
        assert!((added - PI * (40.0f64.powi(2) - 34.0f64.powi(2)) * 26.0).abs() < 1e-3, "{added}");
        assert_eq!(fill_volume(&m, &f, [0.0, 0.0], &[], 28.0, step / 4.0), 0.0);
    }
}
