//! Splitting a part too big for the bed into pieces that fit (plan R3.2): where to cut, and where
//! the connectors go. Pure geometry over the part's mesh; the `split` entry builds what this plans.
//!
//! The cuts come one of three ways:
//! - **fit the bed**: the search of Chopper (Luo, Baran, Rusinkiewicz and Matusik, SIGGRAPH Asia
//!   2012), re-implemented, not copied: candidate planes along the part's main axes, the world's
//!   and about 40 directions between, every 5 mm; hard rejects (a piece too thin for the joint, a
//!   face nearly parallel to the cut within 1.5 connector diameters of it, a no-cut zone crossed,
//!   a section with no room for two connectors); a score (pieces still needed, bed use, connector
//!   room, the seam's length on faces that show, the part's symmetry, holes cut through, and the
//!   overhang each piece is left with standing on its cut face); a beam search of width 4 that
//!   always cuts the largest piece that does not fit;
//! - **planes you place**: each cuts every piece it crosses;
//! - **a grid** for plates: cuts square to the plate, evenly spaced so that each tile fits.
//!
//! Then the seams between the final pieces, and the connectors on each, placed last: at least two
//! on each part of a section, about ten diameters apart, their edges clear of the outline, of the
//! other cuts and of the no-cut zones.

use crate::geom::{add, cross, dot, norm, scale, sub, unit, V3};
use crate::mesh::{basis, regions, Mesh, Region};
use omicore::outline::P;

/// How each piece stands to print, which the bed must fit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stand {
    /// On a cut face: its connectors' holes print upright and round.
    CutFace,
    /// With this direction up: a plate on its face (jigsaw edges, laps), a dovetail along its slide.
    Fixed(V3),
}

/// Connectors at points of a section: dowels, pins, magnets, keys.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Points {
    /// The hole's diameter (mm).
    pub d: f64,
    /// How far each reaches into each piece it reaches into, its cone included (mm).
    pub depth: f64,
    /// Its end is a 90° cone (a pin's or a magnet's hole), not flat (a key's pocket).
    pub cone: bool,
    /// It reaches into the piece above the cut only: a key stands out of the piece below.
    pub above_only: bool,
    /// How far each hole's edge keeps from the section's outline (mm).
    pub margin: f64,
    /// The least wall round each hole all along its depth into a piece (mm).
    pub wall: f64,
    /// How far apart they go (mm): about ten diameters.
    pub spacing: f64,
    /// How many to a part of a section: 0 is as many as fit `spacing` apart, at least two.
    pub count: u32,
}

/// What the joint asks of the cuts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Needs {
    pub points: Option<Points>,
    /// The thinnest a piece may be across a cut (mm): room for the joint's depth and a wall.
    pub min_piece: f64,
    pub stand: Stand,
}

/// A box no cut may pass through: a bearing seat, a boss, a hinge line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zone {
    pub lo: V3,
    pub hi: V3,
}

/// A hole of the part, which a cut had better not pass through: its axis and radius, and how far
/// along its axis it runs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hole {
    pub origin: V3,
    pub axis: V3,
    pub radius: f64,
    pub from: f64,
    pub to: f64,
}

/// What the planner knows of the part and what is asked.
#[derive(Clone, Debug, PartialEq)]
pub struct Setup {
    /// The bed's usable volume (mm): X, Y and height.
    pub bed: [f64; 3],
    pub needs: Needs,
    pub zones: Vec<Zone>,
    pub holes: Vec<Hole>,
    /// The overhang limit (degrees from vertical), for the overhang left in each piece.
    pub overhang: f64,
    /// Which way up the part prints as it is: its print face's, or +Z. A piece with no cut face
    /// yet stands so.
    pub up: V3,
}

/// A cut: the piece it splits (its index in the list of pieces as it stands when the cut is made)
/// and the plane `dot(x, n) = o`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cut {
    pub piece: usize,
    pub n: V3,
    pub o: f64,
}

/// A seam between two final pieces: the cut's plane, the piece on the side its normal points away
/// from (`below`) and the one it points to (`above`), the section between them (in the plane's own
/// axes e1, e2), and the connectors' places on it.
#[derive(Clone, Debug, PartialEq)]
pub struct Seam {
    pub cut: usize,
    pub n: V3,
    pub o: f64,
    pub e1: V3,
    pub e2: V3,
    pub below: usize,
    pub above: usize,
    /// The section's area between the two pieces (mm²).
    pub area: f64,
    /// How far the piece below and the piece above reach from the cut, square to it (mm).
    pub reach: [f64; 2],
    /// Points of the section between the two pieces, clear of its edges by the joint's margin, and
    /// for connectors at points, where each reaches into both pieces with room round it all along.
    pub room: Vec<V3>,
    pub sites: Vec<V3>,
    /// The seam's letter: A, B, C… in the order of the cuts.
    pub letter: char,
}

/// What the planner made of the part.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub cuts: Vec<Cut>,
    /// The final pieces, in the order the cuts leave them: a cut puts its first piece where the
    /// piece it split was, and the rest at the end.
    pub pieces: Vec<Mesh>,
    pub seams: Vec<Seam>,
    pub cost: f64,
}

/// Chopper's weights, as its paper gives them, and ours for what it lacks.
const PART: f64 = 1.0;
const UTIL: f64 = 0.05;
const CONNECTOR: f64 = 1.0;
const SEAM: f64 = 0.1;
const SYMMETRY: f64 = 0.25;
/// A hole cut through, and the overhang a piece is left with (ours).
const HOLE: f64 = 0.5;
const OVERHANG: f64 = 0.5;
/// The beam's width, and the most cuts the search makes.
pub const BEAM: usize = 4;
pub const MOST_CUTS: usize = 11;
/// Candidate planes are offset every this much (mm).
const STEP: f64 = 5.0;

/// About `n` directions spread evenly over the half of the sphere above the XY plane (and half its
/// equator): a Fibonacci lattice.
pub fn directions(n: usize) -> Vec<V3> {
    let golden = std::f64::consts::PI * (3.0 - 5f64.sqrt());
    (0..n)
        .map(|k| {
            let z = 1.0 - (k as f64 + 0.5) / n as f64;
            let r = (1.0 - z * z).sqrt();
            let a = golden * k as f64;
            [r * a.cos(), r * a.sin(), z]
        })
        .collect()
}

/// The 12 directions in the plane square to `n`, 15° apart, and the plane's axes.
fn in_plane(n: V3) -> (V3, V3, Vec<V3>) {
    let (e1, e2) = basis(n);
    let dirs = (0..12).map(|k| {
        let a = (k as f64 * 15.0).to_radians();
        add(scale(e1, a.cos()), scale(e2, a.sin()))
    }).collect();
    (e1, e2, dirs)
}

/// The widths across `dirs` (12, 15° apart) of a set of points: (min, max) along each.
fn widths(points: impl Iterator<Item = V3>, dirs: &[V3]) -> Vec<(f64, f64)> {
    let mut w = vec![(f64::INFINITY, f64::NEG_INFINITY); dirs.len()];
    for q in points {
        for (k, d) in dirs.iter().enumerate() {
            let x = dot(q, *d);
            w[k] = (w[k].0.min(x), w[k].1.max(x));
        }
    }
    w
}

/// How many bed-sized prints a footprint (widths along 12 directions 15° apart) and a height need,
/// turned on the bed the way that needs fewest: 1 when it fits.
fn tiles(w: &[(f64, f64)], height: f64, bed: [f64; 3]) -> f64 {
    let mut best = f64::INFINITY;
    for k in 0..6 {
        let (a, b) = (w[k].1 - w[k].0, w[k + 6].1 - w[k + 6].0);
        for (x, y) in [(a, b), (b, a)] {
            let n = (x / bed[0] - 1e-9).ceil().max(1.0) * (y / bed[1] - 1e-9).ceil().max(1.0) * (height / bed[2] - 1e-9).ceil().max(1.0);
            best = best.min(n);
        }
    }
    best
}

/// How many prints a piece needs standing the joint's way: on whichever of its cut faces (or its
/// ends along `n` when it has none yet) needs fewest, or with its fixed direction up.
fn prints(m: &Mesh, ups: &[V3], bed: [f64; 3]) -> f64 {
    ups.iter()
        .map(|up| {
            let (_, _, dirs) = in_plane(*up);
            let (lo, hi) = m.range(*up);
            tiles(&widths(m.p.iter().copied(), &dirs), hi - lo, bed)
        })
        .fold(f64::INFINITY, f64::min)
}

/// Whether `m` fits the bed in one print standing with `up` up, turned as best fits.
pub fn fits(m: &Mesh, up: V3, bed: [f64; 3]) -> bool {
    prints(m, &[up], bed) <= 1.0
}

/// The directions a piece could stand with up, for the bed: those of its joint.
fn ups_of(stand: Stand, cut_normals: &[V3], home: V3) -> Vec<V3> {
    match stand {
        Stand::Fixed(d) => vec![d],
        Stand::CutFace if cut_normals.is_empty() => vec![home],
        Stand::CutFace => cut_normals.to_vec(),
    }
}

/// A piece of the search: its mesh, the normals of the cuts that made its faces (for how it
/// stands), its volume, and how many prints it needs.
#[derive(Clone, Debug)]
struct Piece {
    mesh: Mesh,
    normals: Vec<V3>,
    volume: f64,
    prints: f64,
}

impl Piece {
    fn new(mesh: Mesh, normals: Vec<V3>, setup: &Setup) -> Piece {
        let prints = prints(&mesh, &ups_of(setup.needs.stand, &normals, setup.up), setup.bed);
        Piece { volume: mesh.volume(), mesh, normals, prints }
    }
}

/// A state of the search: its pieces and the cuts that made them, and its score.
#[derive(Clone, Debug)]
struct State {
    pieces: Vec<Piece>,
    cuts: Vec<Cut>,
    /// What the cuts cost: connector room, seams, symmetry, holes.
    cut_cost: f64,
    cost: f64,
}

fn state_cost(pieces: &[Piece], cut_cost: f64, setup: &Setup) -> f64 {
    let bed = setup.bed[0] * setup.bed[1] * setup.bed[2];
    let mut cost = cut_cost;
    for p in pieces {
        cost += PART * p.prints + UTIL * (1.0 - p.volume / (p.prints * bed)).clamp(0.0, 1.0);
    }
    cost
}

/// The cheap measures of a cut through a piece, before its halves are made.
struct Trial {
    n: V3,
    o: f64,
    /// The overhang each side is left with standing on this cut face, as a share of its area.
    overhang: f64,
    /// The seam's length on faces that show, over the part's size.
    seam: f64,
    holes: f64,
    symmetry: f64,
    cost: f64,
}

/// A part's symmetry planes, among its main axes' and the world's, through its centre: the
/// planes it maps onto itself across (each a normal and an offset).
fn symmetries(m: &Mesh) -> Vec<(V3, f64)> {
    let c = m.centre();
    let size = m.diagonal().max(1e-9);
    let cell = size / 60.0;
    // Points spread over the surface about half a cell apart (at most about 20000), each standing
    // for its share of its triangle's area.
    let area = m.area().max(1e-9);
    let spacing = (cell / 2.0).max((area / 20000.0).sqrt());
    let mut samples: Vec<(V3, f64)> = Vec::new();
    for i in 0..m.t.len() {
        let [a, b, cc] = m.corners(i);
        let longest = norm(sub(b, a)).max(norm(sub(cc, b))).max(norm(sub(a, cc)));
        let k = ((longest / spacing).ceil() as usize).clamp(1, 200);
        let w = m.tri_area(i) / ((k + 1) * (k + 2) / 2) as f64;
        for u in 0..=k {
            for v in 0..=(k - u) {
                let (fu, fv) = (u as f64 / k as f64, v as f64 / k as f64);
                samples.push((add(a, add(scale(sub(b, a), fu), scale(sub(cc, a), fv))), w));
            }
        }
    }
    let key = |q: V3| [0, 1, 2].map(|k| (q[k] / cell).round() as i64);
    let occupied: std::collections::HashSet<[i64; 3]> = samples.iter().map(|(q, _)| key(*q)).collect();
    let mut out = Vec::new();
    let mut tried: Vec<V3> = Vec::new();
    for d in m.axes().into_iter().chain([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]) {
        if tried.iter().any(|t| dot(*t, d).abs() > 0.999) {
            continue;
        }
        tried.push(d);
        let o = dot(c, d);
        let (mut hit, mut all) = (0.0, 0.0);
        for (q, w) in &samples {
            let mirrored = sub(*q, scale(d, 2.0 * (dot(*q, d) - o)));
            all += w;
            let k = key(mirrored);
            if (-1..=1).any(|x| (-1..=1).any(|y| (-1..=1).any(|z| occupied.contains(&[k[0] + x, k[1] + y, k[2] + z])))) {
                hit += w;
            }
        }
        if all > 0.0 && hit / all > 0.97 {
            out.push((d, o));
        }
    }
    out
}

/// Measures the cut `dot(x, n) = o` through `m` cheaply, triangle by triangle, or rejects it:
/// a side too thin for the joint, a face nearly parallel to the cut within 1.5 connector diameters
/// (a sliver), or a no-cut zone crossed.
#[allow(clippy::too_many_arguments)]
fn trial(m: &Mesh, n: V3, o: f64, setup: &Setup, size: f64, sym: &[(V3, f64)], parallel: &[(f64, usize)]) -> Option<Trial> {
    let needs = setup.needs;
    let (lo, hi) = m.range(n);
    if o - lo < needs.min_piece || hi - o < needs.min_piece {
        return None;
    }
    // A sliver: a face nearly parallel to the cut too close to it, but not on it.
    let reach = needs.points.map_or(3.0, |p| 1.5 * p.d).max(3.0);
    let near = parallel.partition_point(|(x, _)| *x < o - reach);
    if parallel[near..].iter().take_while(|(x, _)| *x <= o + reach).any(|(x, _)| (x - o).abs() > 0.05) {
        return None;
    }
    for z in &setup.zones {
        let corners = (0..8).map(|k| dot([if k & 1 == 0 { z.lo[0] } else { z.hi[0] }, if k & 2 == 0 { z.lo[1] } else { z.hi[1] }, if k & 4 == 0 { z.lo[2] } else { z.hi[2] }], n));
        let (a, b) = corners.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| (a.min(x), b.max(x)));
        if a < o + 1.0 && b > o - 1.0 {
            return None;
        }
    }
    let q = scale(n, o);
    let s = setup.overhang.to_radians().sin();
    let (_, _, dirs) = in_plane(n);
    let (mut vb, mut va) = (0.0, 0.0);
    let (mut wb, mut wa) = (vec![(f64::INFINITY, f64::NEG_INFINITY); 12], vec![(f64::INFINITY, f64::NEG_INFINITY); 12]);
    let (mut over, mut area, mut seam) = (0.0, 0.0, 0.0);
    let grow = |w: &mut Vec<(f64, f64)>, p: V3| {
        for (k, d) in dirs.iter().enumerate() {
            let x = dot(p, *d);
            w[k] = (w[k].0.min(x), w[k].1.max(x));
        }
    };
    for i in 0..m.t.len() {
        let c = m.corners(i);
        let d = c.map(|p| dot(p, n) - o);
        let nt = m.normal(i);
        let a = m.tri_area(i);
        area += a;
        let tet = |x: V3, y: V3, z: V3| dot(sub(x, q), cross(sub(y, q), sub(z, q))) / 6.0;
        if d.iter().all(|v| *v <= 0.0) {
            vb += tet(c[0], c[1], c[2]);
            c.iter().for_each(|p| grow(&mut wb, *p));
            // Standing on this cut face, the side below has -n up.
            over += a * (dot(nt, n) - s).max(0.0);
        } else if d.iter().all(|v| *v >= 0.0) {
            va += tet(c[0], c[1], c[2]);
            c.iter().for_each(|p| grow(&mut wa, *p));
            over += a * (-dot(nt, n) - s).max(0.0);
        } else {
            // Clipped: each side's polygon, and the seam's segment.
            let mut below = Vec::new();
            let mut above = Vec::new();
            let mut cross_pts = Vec::new();
            for k in 0..3 {
                let (p, r) = (c[k], c[(k + 1) % 3]);
                let (dp, dr) = (d[k], d[(k + 1) % 3]);
                if dp <= 0.0 {
                    below.push(p);
                } else {
                    above.push(p);
                }
                if (dp <= 0.0) != (dr <= 0.0) {
                    let x = add(p, scale(sub(r, p), dp / (dp - dr)));
                    below.push(x);
                    above.push(x);
                    cross_pts.push(x);
                }
            }
            for poly in [&below, &above] {
                let v: f64 = (1..poly.len().saturating_sub(1)).map(|k| tet(poly[0], poly[k], poly[k + 1])).sum();
                if std::ptr::eq(poly, &below) {
                    vb += v;
                    poly.iter().for_each(|p| grow(&mut wb, *p));
                } else {
                    va += v;
                    poly.iter().for_each(|p| grow(&mut wa, *p));
                }
            }
            if cross_pts.len() == 2 {
                // A seam on a face that shows costs more than one on an underside.
                let weight = if nt[2] < -0.5 { 0.3 } else { 1.0 };
                seam += weight * norm(sub(cross_pts[1], cross_pts[0]));
            }
        }
    }
    if vb <= 1e-6 || va <= 1e-6 {
        return None;
    }
    let bed = setup.bed;
    let side = |w: &Vec<(f64, f64)>, h: f64| match needs.stand {
        Stand::CutFace => tiles(w, h, bed),
        Stand::Fixed(up) => {
            // The side's extents with `up` up: its points are in `w` only along the plane's
            // directions; the fixed way up is one of the ways the search tries for the whole part.
            let (_, _, ud) = in_plane(up);
            let _ = ud;
            tiles(w, h, bed)
        }
    };
    let below = (vb, side(&wb, o - lo));
    let above = (va, side(&wa, hi - o));
    // Holes cut through: a hole whose axis lies along the cut, within its radius of it, where it runs.
    let mut holes = 0.0;
    for h in &setup.holes {
        if dot(h.axis, n).abs() > 0.2 {
            continue;
        }
        let d0 = dot(add(h.origin, scale(h.axis, h.from)), n) - o;
        let d1 = dot(add(h.origin, scale(h.axis, h.to)), n) - o;
        if d0.abs() < h.radius + 1.0 || d1.abs() < h.radius + 1.0 || d0.signum() != d1.signum() {
            holes += 1.0;
        }
    }
    // Symmetry: a cut on a symmetry plane, or square to one, keeps that symmetry; the share of the
    // part's symmetries it breaks.
    let keeps = |(d, c): &(V3, f64)| dot(*d, n).abs() < 0.05 || (dot(*d, n).abs() > 0.999 && (dot(*d, n).signum() * o - c).abs() < STEP / 2.0);
    let symmetry = if sym.is_empty() { 0.0 } else { sym.iter().filter(|s| !keeps(s)).count() as f64 / sym.len() as f64 };
    let overhang = over / area.max(1e-9);
    let mut t = Trial { n, o, overhang, seam: seam / size, holes, symmetry, cost: 0.0 };
    t.cost = PART * (below.1 + above.1) + SEAM * t.seam + SYMMETRY * t.symmetry + HOLE * t.holes + OVERHANG * t.overhang;
    Some(t)
}

/// Points of a section's regions, on a grid, whose distance to the regions' edges is at least
/// `clear`, as 3D points on the plane.
fn room(regions: &[Region], e1: V3, e2: V3, n: V3, o: f64, clear: f64, step: f64) -> Vec<(usize, V3, f64)> {
    let mut out = Vec::new();
    for (k, r) in regions.iter().enumerate() {
        let (lo, hi) = r.bounds();
        let nx = (((hi[0] - lo[0]) / step).floor() as usize).min(400);
        let ny = (((hi[1] - lo[1]) / step).floor() as usize).min(400);
        for i in 0..=nx {
            for j in 0..=ny {
                let q: P = [lo[0] + (hi[0] - lo[0]) * (i as f64 + 0.5) / (nx as f64 + 1.0), lo[1] + (hi[1] - lo[1]) * (j as f64 + 0.5) / (ny as f64 + 1.0)];
                if !r.contains(q) {
                    continue;
                }
                let edge = r.to_edge(q);
                if edge >= clear {
                    out.push((k, add(add(scale(e1, q[0]), scale(e2, q[1])), scale(n, o)), edge));
                }
            }
        }
    }
    out
}

/// Up to `want` points of `room` spread as far apart as they go, every two at least `spacing`
/// apart: the two farthest apart first, then each the one farthest from those chosen. One point
/// alone when no two are that far apart.
pub fn spread(room: &[V3], want: usize, spacing: f64) -> Vec<V3> {
    if room.len() < 2 || want < 2 {
        return room.iter().take(want).copied().collect();
    }
    let (mut a, mut b, mut far) = (0, 0, -1.0);
    // The farthest pair, from the point farthest from the first and the point farthest from it.
    let first = room[0];
    for (k, q) in room.iter().enumerate() {
        let d = norm(sub(*q, first));
        if d > far {
            far = d;
            a = k;
        }
    }
    far = -1.0;
    for (k, q) in room.iter().enumerate() {
        let d = norm(sub(*q, room[a]));
        if d > far {
            far = d;
            b = k;
        }
    }
    let mut chosen = vec![room[a], room[b]];
    if a == b || far < spacing {
        chosen.pop();
        return chosen;
    }
    while chosen.len() < want {
        let next = room
            .iter()
            .map(|q| (chosen.iter().map(|c| norm(sub(*q, *c))).fold(f64::INFINITY, f64::min), *q))
            .max_by(|x, y| x.0.total_cmp(&y.0));
        match next {
            Some((d, q)) if d >= spacing => chosen.push(q),
            _ => break,
        }
    }
    chosen
}

/// The cut's section through `m`, as regions in the plane's axes.
fn section(m: &Mesh, n: V3, o: f64) -> (V3, V3, Vec<Region>) {
    let (e1, e2) = basis(n);
    let loops: Vec<Vec<P>> = m.section(n, o).into_iter().map(|l| l.into_iter().map(|q| [dot(q, e1), dot(q, e2)]).collect()).collect();
    (e1, e2, regions(&loops))
}

/// A piece's cut face, for the chamfers round its edges: the section of the piece below the cut
/// by the cut's plane `dot(x, n) = o`. A chamfer of `c` round each edge of the face takes a strip
/// `c` wide off it along that edge: where the face is narrower than about three of them, the strips
/// of two edges across it would meet, and SolidCraft refuses the chamfer.
pub struct CutFace {
    n: V3,
    o: f64,
    e1: V3,
    e2: V3,
    regions: Vec<Region>,
}

/// The most points along an edge that the chamfers' check looks at, and the most whose width it
/// measures for the report.
const EDGE_SPOTS: f64 = 400.0;
const MEASURED: usize = 200;

impl CutFace {
    /// The face where `below`, the piece on the plane's lower side, meets the plane: its section a
    /// hair inside the piece.
    pub fn new(below: &Mesh, n: V3, o: f64) -> CutFace {
        let (e1, e2, regions) = section(below, n, o - 0.01);
        CutFace { n, o, e1, e2, regions }
    }

    fn flat(&self, q: V3) -> P {
        [dot(q, self.e1), dot(q, self.e2)]
    }

    /// How far `q` is from the face's outline, when it lies on the face's plane: infinite off it.
    pub fn off(&self, q: V3) -> f64 {
        if (dot(q, self.n) - self.o).abs() > 0.05 {
            return f64::INFINITY;
        }
        let q = self.flat(q);
        self.regions.iter().map(|r| r.locate(q).2).fold(f64::INFINITY, f64::min)
    }

    /// How wide the face is at its widest, when it is nowhere three chamfers of `chamfer` wide (a
    /// thin wall cut across): no edge of it takes one. None where some part of it is wider.
    pub fn too_narrow(&self, chamfer: f64) -> Option<f64> {
        if self.regions.is_empty() {
            return None;
        }
        let r = 1.5 * chamfer;
        let mut spots: Vec<(&Region, P, P)> = Vec::new();
        for g in &self.regions {
            for k in 0..g.loops().count() {
                let total = g.loop_length(k);
                let count = ((total / (chamfer / 2.0)).ceil().min(2000.0) as usize).max(1);
                for i in 0..count {
                    let (p, d) = g.at(k, (i as f64 + 0.5) * total / count as f64);
                    if g.holds_disk(p, d, r) {
                        return None;
                    }
                    spots.push((g, p, d));
                }
            }
        }
        let every = spots.len().div_ceil(MEASURED).max(1);
        Some(spots.iter().step_by(every).map(|(g, p, d)| g.width_at(*p, *d)).fold(0.0, f64::max))
    }

    /// How wide the face is by its edge through `mid`, `length` long, where it is under three
    /// chamfers of `chamfer` there: a chamfer round that edge would meet the one across. Looked at
    /// all along the edge but for a chamfer and a half at each end, where the edges beside it meet
    /// it (two sides meeting at a corner are no reason to keep them sharp). None where the face is
    /// wide enough all along it.
    pub fn narrow_along(&self, mid: V3, length: f64, chamfer: f64) -> Option<f64> {
        let q = self.flat(mid);
        let (g, (k, s, _)) = self.regions.iter().map(|g| (g, g.locate(q))).min_by(|a, b| a.1 .2.total_cmp(&b.1 .2))?;
        let r = 1.5 * chamfer;
        let half = length / 2.0 - r;
        let along: Vec<f64> = if half <= 0.0 {
            vec![s]
        } else {
            let count = ((2.0 * half / (chamfer / 2.0)).ceil().min(EDGE_SPOTS) as usize).max(1);
            (0..=count).map(|i| s - half + 2.0 * half * i as f64 / count as f64).collect()
        };
        let thin: Vec<(P, P)> = along.into_iter().map(|t| g.at(k, t)).filter(|(p, d)| !g.holds_disk(*p, *d, r)).collect();
        if thin.is_empty() {
            return None;
        }
        let every = thin.len().div_ceil(MEASURED).max(1);
        Some(thin.iter().step_by(every).map(|(p, d)| g.width_at(*p, *d)).fold(f64::INFINITY, f64::min))
    }
}

/// How close two connectors may stand, centre to centre: the web between their holes as wide as the
/// margin round them.
pub fn least(p: &Points) -> f64 {
    p.d + p.margin
}

/// Whether the section has room for the joint: two connectors in each of its regions, clear of
/// the outline by the joint's margin.
fn has_room(m: &Mesh, n: V3, o: f64, setup: &Setup) -> Option<f64> {
    let (e1, e2, regs) = section(m, n, o);
    if regs.is_empty() {
        return None;
    }
    let Some(p) = setup.needs.points else { return Some(1.0) };
    let clear = p.d / 2.0 + p.margin;
    let step = (p.d / 2.0).max(1.0);
    let pts = room(&regs, e1, e2, n, o, clear, step);
    let mut worst = f64::INFINITY;
    for k in 0..regs.len() {
        let mine: Vec<V3> = pts.iter().filter(|(r, _, _)| *r == k).map(|(_, q, _)| *q).collect();
        if mine.len() < 2 {
            return None;
        }
        // Two, the web between them as wide as the margin round them.
        let s = spread(&mine, 2, least(&p));
        if s.len() < 2 {
            return None;
        }
        // Room as a share of the spacing the connectors want, at most 1.
        worst = worst.min((norm(sub(s[0], s[1])) / p.spacing).min(1.0));
    }
    Some(worst)
}

/// The search for cuts that make every piece fit the bed (Chopper's, re-implemented): returns the
/// cuts, or why none were found.
pub fn fit_bed(part: &Mesh, setup: &Setup) -> Result<Vec<Cut>, String> {
    let whole = Piece::new(part.clone(), Vec::new(), setup);
    if whole.prints <= 1.0 {
        return Ok(Vec::new());
    }
    let size = part.diagonal().max(1e-9);
    let sym = symmetries(part);
    let mut normals: Vec<V3> = part.axes().to_vec();
    normals.extend([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    normals.extend(directions(40));
    normals.extend(sym.iter().map(|(d, _)| *d));
    if let Stand::Fixed(up) = setup.needs.stand {
        // A plate is cut square to its face only.
        normals.retain(|d| dot(*d, up).abs() < 0.02);
        let (e1, e2, dirs) = in_plane(up);
        normals.extend(dirs);
        normals.extend([e1, e2]);
    }
    let mut kept: Vec<V3> = Vec::new();
    for d in normals {
        if let Some(d) = unit(d) {
            if !kept.iter().any(|k| dot(*k, d).abs() > 0.9995) {
                kept.push(d);
            }
        }
    }
    let mut beam = vec![State { cost: state_cost(std::slice::from_ref(&whole), 0.0, setup), pieces: vec![whole], cuts: Vec::new(), cut_cost: 0.0 }];
    for _ in 0..MOST_CUTS {
        if let Some(done) = beam.iter().filter(|s| s.pieces.iter().all(|p| p.prints <= 1.0)).min_by(|a, b| a.cost.total_cmp(&b.cost)) {
            return Ok(done.cuts.clone());
        }
        let mut next: Vec<State> = Vec::new();
        for state in &beam {
            if state.pieces.iter().all(|p| p.prints <= 1.0) {
                next.push(state.clone());
                continue;
            }
            // Cut the largest piece that does not fit.
            let (k, piece) = state.pieces.iter().enumerate().filter(|(_, p)| p.prints > 1.0).max_by(|a, b| a.1.volume.total_cmp(&b.1.volume)).unwrap();
            let mut trials: Vec<Trial> = Vec::new();
            for &n in &kept {
                let mut parallel: Vec<(f64, usize)> = (0..piece.mesh.t.len()).filter(|&i| dot(piece.mesh.normal(i), n).abs() > 0.95).map(|i| (dot(piece.mesh.centroid(i), n), i)).collect();
                parallel.sort_by(|a, b| a.0.total_cmp(&b.0));
                let (lo, hi) = piece.mesh.range(n);
                let first = lo + setup.needs.min_piece.max(STEP);
                let mut o = (first / STEP).ceil() * STEP;
                while o < hi - setup.needs.min_piece {
                    if let Some(t) = trial(&piece.mesh, n, o, setup, size, &sym, &parallel) {
                        trials.push(t);
                    }
                    o += STEP;
                }
            }
            trials.sort_by(|a, b| a.cost.total_cmp(&b.cost));
            let mut taken = 0;
            for t in trials.iter().take(16 * BEAM) {
                if taken >= BEAM {
                    break;
                }
                let Some(room_share) = has_room(&piece.mesh, t.n, t.o, setup) else { continue };
                let (below, above) = piece.mesh.cut(t.n, t.o);
                let mut pieces: Vec<Piece> = state.pieces.clone();
                let parts_below = below.components();
                let parts_above = above.components();
                if parts_below.is_empty() || parts_above.is_empty() {
                    continue;
                }
                let mut made: Vec<Piece> = Vec::new();
                for m in parts_below {
                    let mut normals = piece.normals.clone();
                    normals.push(scale(t.n, -1.0));
                    made.push(Piece::new(m, normals, setup));
                }
                for m in parts_above {
                    let mut normals = piece.normals.clone();
                    normals.push(t.n);
                    made.push(Piece::new(m, normals, setup));
                }
                // A piece too small to hold anything is no piece.
                if made.iter().any(|p| p.volume < 1e-3 * piece.volume) {
                    continue;
                }
                pieces[k] = made.remove(0);
                pieces.extend(made);
                let cut_cost = state.cut_cost + CONNECTOR * (1.0 - room_share) + SEAM * t.seam + SYMMETRY * t.symmetry + HOLE * t.holes + OVERHANG * t.overhang;
                let mut cuts = state.cuts.clone();
                cuts.push(Cut { piece: k, n: t.n, o: t.o });
                let cost = state_cost(&pieces, cut_cost, setup);
                next.push(State { pieces, cuts, cut_cost, cost });
                taken += 1;
            }
        }
        if next.is_empty() {
            break;
        }
        next.sort_by(|a, b| a.cost.total_cmp(&b.cost));
        // Near duplicates: the same cuts in another order.
        let mut kept_states: Vec<State> = Vec::new();
        for s in next {
            let same = kept_states.iter().any(|k| k.cuts.len() == s.cuts.len() && (k.cost - s.cost).abs() < 1e-9);
            if !same {
                kept_states.push(s);
            }
            if kept_states.len() == BEAM {
                break;
            }
        }
        beam = kept_states;
    }
    match beam.iter().filter(|s| s.pieces.iter().all(|p| p.prints <= 1.0)).min_by(|a, b| a.cost.total_cmp(&b.cost)) {
        Some(done) => Ok(done.cuts.clone()),
        None if beam.iter().all(|s| s.cuts.is_empty()) => Err(match setup.needs.points {
            Some(p) => format!("no cut leaves room for two Ø{} connectors on each part of its section, {} mm from its edges, with each piece at least {} mm thick: try a smaller connector, or glue", round1(p.d), round1(p.margin), round1(setup.needs.min_piece)),
            None => "no cut fits the joint: each piece must be thick enough across the cut".into(),
        }),
        None => Err(format!("no way to fit the bed in {MOST_CUTS} cuts that leaves room for the joint: try a smaller connector, or place the cuts yourself")),
    }
}

fn round1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

/// The cuts that planes through the whole part make: each plane cuts every piece it crosses, in
/// turn, so a later plane cuts the pieces the earlier ones left.
pub fn through_all(part: &Mesh, planes: &[(V3, f64)]) -> Vec<Cut> {
    let mut pieces = vec![part.clone()];
    let mut cuts = Vec::new();
    for &(n, o) in planes {
        let n = unit(n).unwrap_or([0.0, 0.0, 1.0]);
        let count = pieces.len();
        for k in 0..count {
            let (lo, hi) = pieces[k].range(n);
            if o <= lo + 0.05 || o >= hi - 0.05 {
                continue;
            }
            let (below, above) = pieces[k].cut(n, o);
            let mut made: Vec<Mesh> = below.components();
            made.extend(above.components());
            if made.len() < 2 {
                continue;
            }
            cuts.push(Cut { piece: k, n, o });
            pieces[k] = made.remove(0);
            pieces.extend(made);
        }
    }
    cuts
}

/// The planes of a grid over a plate lying square to `up`: cuts along the plate's two main
/// directions in it, `columns` × `rows` tiles (0: as few as fit the bed), evenly spaced.
pub fn grid(part: &Mesh, up: V3, columns: u32, rows: u32, bed: [f64; 3]) -> Vec<(V3, f64)> {
    let up = unit(up).unwrap_or([0.0, 0.0, 1.0]);
    // The plate's long way in its plane: its main axis made square to up.
    let axes = part.axes();
    let along = axes.iter().map(|a| sub(*a, scale(up, dot(*a, up)))).max_by(|a, b| norm(*a).total_cmp(&norm(*b))).and_then(unit).unwrap_or_else(|| basis(up).0);
    let across = cross(up, along);
    let mut out = Vec::new();
    for (dir, count, room) in [(along, columns, bed[0].max(bed[1])), (across, rows, bed[0].min(bed[1]))] {
        let (lo, hi) = part.range(dir);
        let n = if count > 0 { count as usize } else { ((hi - lo) / room - 1e-9).ceil().max(1.0) as usize };
        for k in 1..n {
            out.push((dir, lo + (hi - lo) * k as f64 / n as f64));
        }
    }
    out
}

/// Plays the cuts over the part: the final pieces, in order, and for each cut the pieces it made.
pub fn pieces(part: &Mesh, cuts: &[Cut]) -> Vec<Mesh> {
    let mut list = vec![part.clone()];
    for c in cuts {
        let (below, above) = list[c.piece].cut(c.n, c.o);
        let mut made: Vec<Mesh> = below.components();
        made.extend(above.components());
        if made.is_empty() {
            continue;
        }
        list[c.piece] = made.remove(0);
        list.extend(made);
    }
    list
}

/// Whether `q` is inside the closed mesh: a ray from it crosses its surface an odd number of times.
pub fn contains(m: &Mesh, q: V3) -> bool {
    let dir = [0.5773502691896258, 0.5773502691896257 + 1.3e-7, 0.5773502691896259 - 2.1e-7];
    let mut crossings = 0;
    for i in 0..m.t.len() {
        let [a, b, c] = m.corners(i);
        let (e1, e2) = (sub(b, a), sub(c, a));
        let h = cross(dir, e2);
        let det = dot(e1, h);
        if det.abs() < 1e-15 {
            continue;
        }
        let s = sub(q, a);
        let u = dot(s, h) / det;
        let w = cross(s, e1);
        let v = dot(dir, w) / det;
        if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && dot(e2, w) / det > 0.0 {
            crossings += 1;
        }
    }
    crossings % 2 == 1
}

/// How many depths a connector's reach into a piece is checked at.
const DEPTHS: usize = 6;

/// A connector's reach into `piece`, from the cut `dot(x, n) = o` along `way` × n: at each of
/// [`DEPTHS`] depths down to its end, the piece's section there (in the plane's own axes) and how
/// far the connector's axis must keep from the section's edges: the hole's radius there, narrowed by
/// its cone, and a wall.
fn reach_sections(piece: &Mesh, n: V3, o: f64, way: f64, p: &Points) -> Vec<(Vec<Region>, f64)> {
    let r = p.d / 2.0;
    let straight = if p.cone { (p.depth - r).max(0.0) } else { p.depth };
    (1..=DEPTHS)
        .map(|k| {
            let z = p.depth * k as f64 / DEPTHS as f64;
            let radius = if z <= straight { r } else { (r - (z - straight)).max(0.0) };
            let (_, _, regions) = section(piece, n, o + way * z);
            (regions, radius + p.wall)
        })
        .collect()
}

/// Whether a connector whose axis meets the plane's axes at `q` keeps its room all along its reach.
fn reaches(sections: &[(Vec<Region>, f64)], q: P) -> bool {
    sections.iter().all(|(regions, need)| regions.iter().any(|r| r.contains(q) && r.to_edge(q) >= *need))
}

/// Whether two planes, `dot(x, n) = o`, are one: their normals either way, to a micrometre.
fn same_plane((n1, o1): (V3, f64), (n2, o2): (V3, f64)) -> bool {
    let c = dot(n1, n2);
    c.abs() > 1.0 - 1e-9 && (o1 - o2 * c.signum()).abs() < 1e-3
}

/// The plan: the final pieces, and the seams between them with their connectors, placed last.
pub fn plan(part: &Mesh, cuts: Vec<Cut>, setup: &Setup) -> Plan {
    let mut list = vec![part.clone()];
    let mut raw: Vec<(usize, V3, f64, V3, V3, Vec<Region>)> = Vec::new();
    for (k, c) in cuts.iter().enumerate() {
        let (e1, e2, regs) = section(&list[c.piece], c.n, c.o);
        raw.push((k, c.n, c.o, e1, e2, regs));
        let (below, above) = list[c.piece].cut(c.n, c.o);
        let mut made: Vec<Mesh> = below.components();
        made.extend(above.components());
        if made.is_empty() {
            continue;
        }
        list[c.piece] = made.remove(0);
        list.extend(made);
    }
    // Each section's points, by the two final pieces on either side of them.
    let clear = setup.needs.points.map_or(1.0, |p| p.d / 2.0 + p.margin);
    let step = setup.needs.points.map_or(2.0, |p| (p.d / 2.0).max(1.0));
    let mut seams: Vec<Seam> = Vec::new();
    let eps = 0.05;
    for (k, n, o, e1, e2, regs) in raw {
        let pts = room(&regs, e1, e2, n, o, 0.0, step.min(2.0));
        let mut by_pair: Vec<((usize, usize), Vec<(V3, f64)>)> = Vec::new();
        for (_, q, edge) in pts {
            let below = (0..list.len()).find(|&i| contains(&list[i], sub(q, scale(n, eps))));
            let above = (0..list.len()).find(|&i| contains(&list[i], add(q, scale(n, eps))));
            let (Some(b), Some(a)) = (below, above) else { continue };
            if a == b {
                continue;
            }
            // Clear of the other cuts' planes too: a connector there would reach into a third piece.
            // Not of this cut's own plane, where a plane cut through several pieces is several cuts.
            let other = cuts
                .iter()
                .enumerate()
                .filter(|(j, c)| *j != k && !same_plane((c.n, c.o), (n, o)))
                .map(|(_, c)| (dot(q, c.n) - c.o).abs())
                .fold(f64::INFINITY, f64::min);
            let edge = edge.min(other);
            match by_pair.iter_mut().find(|(p, _)| *p == (b, a)) {
                Some((_, v)) => v.push((q, edge)),
                None => by_pair.push(((b, a), vec![(q, edge)])),
            }
        }
        for ((b, a), points) in by_pair {
            let cell = step.min(2.0);
            let area = points.len() as f64 * cell * cell;
            let mut roomy: Vec<V3> = points.iter().filter(|(_, e)| *e >= clear).map(|(q, _)| *q).filter(|q| {
                setup.zones.iter().all(|z| (0..3).any(|i| q[i] < z.lo[i] - clear || q[i] > z.hi[i] + clear))
            }).collect();
            // A connector reaches into the pieces either side: room in the section is not enough
            // where a piece narrows away from the cut, or ends before the hole does.
            if let Some(p) = setup.needs.points {
                let mut sections = reach_sections(&list[a], n, o, 1.0, &p);
                if !p.above_only {
                    sections.extend(reach_sections(&list[b], n, o, -1.0, &p));
                }
                roomy.retain(|q| reaches(&sections, [dot(*q, e1), dot(*q, e2)]));
            }
            let reach = [o - list[b].range(n).0, list[a].range(n).1 - o];
            seams.push(Seam { cut: k, n, o, e1, e2, below: b, above: a, area, reach, room: roomy, sites: Vec::new(), letter: 'A' });
        }
    }
    // Letters by the order of the cuts, then of the seams a cut made.
    for (i, s) in seams.iter_mut().enumerate() {
        s.letter = (b'A' + (i % 26) as u8) as char;
    }
    // Connectors placed last, never closer than a hole and its margin: a seam without room for two
    // so far apart gets fewer, and the joint is refused.
    if let Some(p) = setup.needs.points {
        for s in seams.iter_mut() {
            let want = if p.count > 0 { p.count as usize } else { 64 };
            let mut sites = spread(&s.room, want, if p.count > 0 { least(&p) } else { p.spacing.max(least(&p)) });
            if p.count == 0 && sites.len() < 2 {
                sites = spread(&s.room, 2, least(&p));
            }
            s.sites = sites;
        }
    }
    let pieces_cost = list.iter().map(|m| prints(m, &ups_of(setup.needs.stand, &[], setup.up), setup.bed)).sum::<f64>();
    Plan { cuts, pieces: list, seams, cost: pieces_cost }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{cuboid, cylinder, prism, with_hole};

    const UP: V3 = [0.0, 0.0, 1.0];

    /// A 40 × 40 block with a rib 1 mm thick and 30 long out of its side, 50 tall.
    fn block_and_rib() -> Mesh {
        prism(&[[0.0, 0.0], [40.0, 0.0], [40.0, 19.5], [70.0, 19.5], [70.0, 20.5], [40.0, 20.5], [40.0, 40.0], [0.0, 40.0]], 0.0, 50.0)
    }

    #[test]
    fn a_thin_rib_of_a_wide_cut_face_is_too_narrow_for_chamfers_and_the_rest_is_not() {
        // Its area over its perimeter makes the face 14.8 mm wide: the rib is 1.
        let face = CutFace::new(&block_and_rib(), UP, 25.0);
        assert_eq!(face.too_narrow(0.5), None, "the block is wide");
        // The rib's long sides and its end: the face is 1 mm wide along them, under three 0.5 mm
        // chamfers.
        for (mid, length) in [([55.0, 19.5, 25.0], 30.0), ([55.0, 20.5, 25.0], 30.0), ([70.0, 20.0, 25.0], 1.0)] {
            let w = face.narrow_along(mid, length, 0.5).unwrap_or_else(|| panic!("{mid:?} is on the rib"));
            assert!((w - 1.0).abs() < 1e-6, "{mid:?}: {w}");
        }
        // The block's sides, those the rib comes out of included, take theirs.
        for (mid, length) in [([20.0, 0.0, 25.0], 40.0), ([0.0, 20.0, 25.0], 40.0), ([20.0, 40.0, 25.0], 40.0), ([40.0, 9.75, 25.0], 19.5), ([40.0, 30.25, 25.0], 19.5)] {
            assert_eq!(face.narrow_along(mid, length, 0.5), None, "{mid:?}");
        }
        // Each edge is on the face, a point off its plane is not.
        assert!(face.off([55.0, 19.5, 25.0]) < 1e-6 && face.off([55.0, 19.5, 26.0]).is_infinite());
    }

    #[test]
    fn a_post_takes_chamfers_up_to_a_third_of_its_width() {
        // 4 × 4, 0.8 mm chamfers: 2.4 mm of the face is left flat between each two across it.
        let post = CutFace::new(&cuboid([0.0; 3], [4.0, 4.0, 20.0]), UP, 10.0);
        assert_eq!(post.too_narrow(0.8), None);
        for mid in [[2.0, 0.0, 10.0], [4.0, 2.0, 10.0], [2.0, 4.0, 10.0], [0.0, 2.0, 10.0]] {
            assert_eq!(post.narrow_along(mid, 4.0, 0.8), None, "{mid:?}");
        }
        // 2 × 2, they would meet: none.
        let thin = CutFace::new(&cuboid([0.0; 3], [2.0, 2.0, 20.0]), UP, 10.0);
        let w = thin.too_narrow(0.8).unwrap();
        assert!((w - 2.0).abs() < 1e-6, "{w}");
        assert!(thin.narrow_along([1.0, 0.0, 10.0], 2.0, 0.8).is_some());
    }

    #[test]
    fn ordinary_cut_faces_are_chamfered_as_they_were() {
        // A wall 1.2 mm thick cut across is too narrow for 0.5 mm chamfers everywhere; 4 mm is not.
        let wall = CutFace::new(&cuboid([0.0; 3], [400.0, 1.2, 40.0]), [1.0, 0.0, 0.0], 200.0);
        let w = wall.too_narrow(0.5).unwrap();
        assert!((w - 1.2).abs() < 1e-6, "{w}");
        let wall = CutFace::new(&cuboid([0.0; 3], [400.0, 4.0, 40.0]), [1.0, 0.0, 0.0], 200.0);
        assert_eq!(wall.too_narrow(0.5), None);
        for (mid, length) in [([200.0, 0.0, 20.0], 40.0), ([200.0, 4.0, 20.0], 40.0), ([200.0, 2.0, 0.0], 4.0), ([200.0, 2.0, 40.0], 4.0)] {
            assert_eq!(wall.narrow_along(mid, length, 0.5), None, "{mid:?}");
        }
        // A block with a square hole through it, and a ring of a wall 1 mm thick.
        let holed = CutFace::new(&with_hole([0.0; 3], [40.0, 40.0, 10.0], &[[15.0, 15.0], [25.0, 15.0], [25.0, 25.0], [15.0, 25.0]]), UP, 5.0);
        assert_eq!(holed.too_narrow(0.5), None);
        assert_eq!(holed.narrow_along([20.0, 15.0, 5.0], 10.0, 0.5), None);
        let ring = CutFace::new(&with_hole([0.0; 3], [12.0, 12.0, 10.0], &[[1.0, 1.0], [11.0, 1.0], [11.0, 11.0], [1.0, 11.0]]), UP, 5.0);
        // Widest in its corners, where a disk 1.17 mm across fits.
        let w = ring.too_narrow(0.5).unwrap();
        assert!((1.0..=1.18).contains(&w), "{w}");
        // Round bars, a mesh's chords round them: a 20 mm one, and a 4 mm one with 0.8 mm chamfers.
        for (r, sides, chamfer) in [(10.0, 64, 0.5), (2.0, 24, 0.8)] {
            let bar = CutFace::new(&cylinder([0.0; 3], [0.0, 0.0, 30.0], r, sides), UP, 15.0);
            assert_eq!(bar.too_narrow(chamfer), None, "{r}");
            assert_eq!(bar.narrow_along([r, 0.0, 15.0], std::f64::consts::TAU * r, chamfer), None, "{r}");
        }
    }

    fn setup(points: Option<Points>, stand: Stand) -> Setup {
        Setup { bed: [250.0, 250.0, 253.0], needs: Needs { points, min_piece: 12.0, stand }, zones: Vec::new(), holes: Vec::new(), overhang: 46.4, up: [0.0, 0.0, 1.0] }
    }

    fn dowels() -> Option<Points> {
        Some(Points { d: 5.35, depth: 10.475, cone: true, above_only: false, margin: 5.0, wall: 1.84, spacing: 50.0, count: 0 })
    }

    #[test]
    fn directions_spread_over_the_upper_half_sphere() {
        let d = directions(40);
        assert_eq!(d.len(), 40);
        assert!(d.iter().all(|v| (norm(*v) - 1.0).abs() < 1e-12 && v[2] > 0.0));
        // No two closer than about 15°.
        let close = d.iter().enumerate().flat_map(|(i, a)| d[i + 1..].iter().map(move |b| dot(*a, *b))).fold(f64::NEG_INFINITY, f64::max);
        assert!(close < (12f64).to_radians().cos(), "{close}");
    }

    #[test]
    fn a_long_block_is_cut_once_square_to_its_length() {
        // 400 x 60 x 40: one cut, square to X, each piece standing on its cut face fits.
        let part = cuboid([0.0; 3], [400.0, 60.0, 40.0]);
        let s = setup(dowels(), Stand::CutFace);
        let cuts = fit_bed(&part, &s).unwrap();
        assert_eq!(cuts.len(), 1, "{cuts:?}");
        assert!(cuts[0].n[0].abs() > 0.99, "{cuts:?}");
        // A box is symmetric about its middle: the cut is there.
        assert!((cuts[0].o.abs() - 200.0).abs() <= STEP / 2.0 + 1e-9, "{cuts:?}");
        let p = plan(&part, cuts, &s);
        assert_eq!(p.pieces.len(), 2);
        assert_eq!(p.seams.len(), 1);
        let seam = &p.seams[0];
        assert_eq!(seam.letter, 'A');
        assert!((seam.area - 2400.0).abs() < 300.0, "{}", seam.area);
        // Two dowels at least, clear of the outline.
        assert!(seam.sites.len() >= 2);
        for q in &seam.sites {
            let (y, z) = (q[1], q[2]);
            assert!(y >= 5.0 + 2.675 - 1e-6 && y <= 60.0 - 7.675 + 1e-6 && z >= 7.675 - 1e-6 && z <= 40.0 - 7.675 + 1e-6, "{q:?}");
        }
    }

    #[test]
    fn a_part_that_fits_needs_no_cut_and_one_too_thin_for_dowels_is_refused() {
        let s = setup(dowels(), Stand::CutFace);
        assert!(fit_bed(&cuboid([0.0; 3], [200.0, 60.0, 40.0]), &s).unwrap().is_empty());
        // A plate 5 thick: no section has room for two Ø5 dowels.
        let plate = cuboid([0.0; 3], [320.0, 60.0, 5.0]);
        let e = fit_bed(&plate, &s).unwrap_err();
        assert!(e.contains("two Ø5.4"), "{e}");
        // Printed flat, with a jigsaw edge: one cut square to the plate.
        let flat = setup(None, Stand::Fixed([0.0, 0.0, 1.0]));
        let cuts = fit_bed(&plate, &Setup { needs: Needs { min_piece: 10.0, ..flat.needs }, ..flat.clone() }).unwrap();
        assert_eq!(cuts.len(), 1);
        assert!(cuts[0].n[2].abs() < 0.02);
    }

    #[test]
    fn a_cut_keeps_out_of_no_cut_zones_and_away_from_parallel_faces() {
        let part = cuboid([0.0; 3], [400.0, 60.0, 40.0]);
        let mut s = setup(dowels(), Stand::CutFace);
        // Keep out of the middle 40 mm.
        s.zones.push(Zone { lo: [180.0, 0.0, 0.0], hi: [220.0, 60.0, 40.0] });
        let cuts = fit_bed(&part, &s).unwrap();
        assert_eq!(cuts.len(), 1);
        let x = cuts[0].o * cuts[0].n[0].signum();
        assert!(!(179.0..=221.0).contains(&x), "{cuts:?}");
        assert!(x >= 150.0 - 1e-9 && x <= 250.0 + 1e-9, "both pieces fit: {x}");
    }

    #[test]
    fn a_grid_tiles_a_plate_and_planes_cut_through_everything() {
        let plate = cuboid([0.0; 3], [600.0, 400.0, 6.0]);
        let planes = grid(&plate, [0.0, 0.0, 1.0], 0, 0, [250.0, 250.0, 253.0]);
        // 600 across 250: 3 columns; 400: 2 rows.
        assert_eq!(planes.len(), 3);
        let cuts = through_all(&plate, &planes);
        // The first cut splits the plate, the second one piece, the third (across) all three.
        assert_eq!(cuts.len(), 2 + 3);
        let p = plan(&plate, cuts, &setup(None, Stand::Fixed([0.0, 0.0, 1.0])));
        assert_eq!(p.pieces.len(), 6);
        assert!(p.pieces.iter().all(|m| (m.volume() - 200.0 * 200.0 * 6.0).abs() < 1.0));
        // Seams: 2 cuts along the long way across two rows each, and the cross cut across three.
        assert_eq!(p.seams.len(), 7);
        // Each has room along its whole length: a plane cut through two pieces is two cuts, and
        // neither keeps the other's seam out of their own plane.
        for s in &p.seams {
            let (lo, hi) = s.room.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), q| {
                let along = dot(*q, cross(s.n, [0.0, 0.0, 1.0]));
                (l.min(along), h.max(along))
            });
            assert!(hi - lo > 190.0, "seam {} has room over {} mm", s.letter, hi - lo);
        }
    }

    #[test]
    fn a_plane_through_two_pieces_leaves_room_for_dowels_on_both_seams() {
        // A block 300 x 80 x 80 cut across its length at 150, then lengthways at 40 through both
        // halves: the lengthways plane is two cuts, each with its own seam and dowels.
        let block = cuboid([0.0; 3], [300.0, 80.0, 80.0]);
        let cuts = through_all(&block, &[([1.0, 0.0, 0.0], 150.0), ([0.0, 1.0, 0.0], 40.0)]);
        assert_eq!(cuts.len(), 3);
        let p = plan(&block, cuts, &setup(dowels(), Stand::CutFace));
        assert_eq!(p.seams.len(), 4);
        assert!(p.seams.iter().all(|s| s.sites.len() >= 2), "{:?}", p.seams.iter().map(|s| s.sites.len()).collect::<Vec<_>>());
    }

    #[test]
    fn a_seam_through_a_hole_keeps_its_connectors_out_of_it() {
        // A block 300 long with a 20 x 20 hole running along its length.
        let hole = [[20.0, 20.0], [40.0, 20.0], [40.0, 40.0], [20.0, 40.0]];
        let block = with_hole([0.0; 3], [60.0, 60.0, 300.0], &hole);
        let p = plan(&block, vec![Cut { piece: 0, n: [0.0, 0.0, 1.0], o: 150.0 }], &setup(dowels(), Stand::CutFace));
        let seam = &p.seams[0];
        assert!(seam.sites.len() >= 2);
        for q in &seam.sites {
            let inside = q[0] > 20.0 - 7.675 && q[0] < 40.0 + 7.675 && q[1] > 20.0 - 7.675 && q[1] < 40.0 + 7.675;
            assert!(!inside, "{q:?} is too near the hole");
        }
    }

    #[test]
    fn a_connector_keeps_its_room_all_along_its_reach_into_each_piece() {
        // A bar 20 wide with a flange round its middle, 60 wide at x = 150 and narrowing at 63°
        // either way to the bar's width 10 mm off: cut across the flange's middle, its section
        // has room near the flange's tips, where a dowel's hole 10.5 mm deep would come out of
        // the side. Each connector stands where its hole keeps a wall round it all along: in the bar.
        let outline = [[0.0, 20.0], [140.0, 20.0], [150.0, 0.0], [160.0, 20.0], [300.0, 20.0], [300.0, 40.0], [160.0, 40.0], [150.0, 60.0], [140.0, 40.0], [0.0, 40.0]];
        let flanged = crate::mesh::prism(&outline, 0.0, 40.0);
        let p = plan(&flanged, vec![Cut { piece: 0, n: [1.0, 0.0, 0.0], o: 150.0 }], &setup(dowels(), Stand::CutFace));
        let sites = &p.seams[0].sites;
        assert!(sites.len() >= 2, "{sites:?}");
        assert!(sites.iter().all(|q| q[1] >= 20.0 + 1.84 - 1e-6 && q[1] <= 40.0 - 1.84 + 1e-6), "{sites:?}");
        // Two cuts 8 mm apart leave a slab the dowels' holes from both seams would go through:
        // its seams have no room, and it reaches 8 mm from each, under what dowels need.
        let block = cuboid([0.0; 3], [300.0, 60.0, 40.0]);
        let cuts = through_all(&block, &[([1.0, 0.0, 0.0], 146.0), ([1.0, 0.0, 0.0], 154.0)]);
        let p = plan(&block, cuts, &setup(dowels(), Stand::CutFace));
        assert_eq!(p.seams.len(), 2);
        for s in &p.seams {
            assert!(s.sites.is_empty(), "{:?}", s.sites);
            assert!((s.reach[0].min(s.reach[1]) - 8.0).abs() < 1e-6, "{:?}", s.reach);
        }
    }

    #[test]
    fn spread_points_keep_apart() {
        let pts: Vec<V3> = (0..=100).map(|k| [k as f64, 0.0, 0.0]).collect();
        let s = spread(&pts, 8, 30.0);
        assert_eq!(s[0], [100.0, 0.0, 0.0]);
        assert_eq!(s[1], [0.0, 0.0, 0.0]);
        assert_eq!(s, [[100.0, 0.0, 0.0], [0.0, 0.0, 0.0], [50.0, 0.0, 0.0]], "100 mm at 30 apart: the ends and the middle");
        // No two of 20 mm are 30 apart: one alone.
        assert_eq!(spread(&pts[..=20], 8, 30.0).len(), 1);
    }

    #[test]
    fn connectors_keep_a_hole_and_its_margin_apart_or_the_seam_has_too_few() {
        // A bar 20 x 20 cut across: Ø5.35 dowels 5 mm clear of its edges stand in a square 4.65 mm
        // wide, whose farthest corners are 6.6 mm apart, under a hole and its margin (10.35): two
        // there would cut into each other's walls.
        let bar = cuboid([0.0; 3], [300.0, 20.0, 20.0]);
        let across = || vec![Cut { piece: 0, n: [1.0, 0.0, 0.0], o: 150.0 }];
        let p = plan(&bar, across(), &setup(dowels(), Stand::CutFace));
        assert!(p.seams[0].sites.len() < 2, "{:?}", p.seams[0].sites);
        // However many are asked for, every two stand a hole and its margin apart.
        let block = cuboid([0.0; 3], [300.0, 60.0, 40.0]);
        for count in [0, 2, 8] {
            let s = setup(Some(Points { count, ..dowels().unwrap() }), Stand::CutFace);
            let sites = plan(&block, across(), &s).seams[0].sites.clone();
            assert!(sites.len() >= 2, "{count}: {sites:?}");
            for (i, a) in sites.iter().enumerate() {
                assert!(sites[i + 1..].iter().all(|b| norm(sub(*a, *b)) >= 5.35 + 5.0 - 1e-9), "{count}: {sites:?}");
            }
            let p = plan(&bar, across(), &s);
            assert!(p.seams[0].sites.len() < 2, "{count}: {:?}", p.seams[0].sites);
        }
    }
}
