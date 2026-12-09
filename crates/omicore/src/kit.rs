//! Support-free geometry: the shapes that let a part print on an FDM printer without supports
//! (docs/vehicle-parts-plan.md, sections 5.1 and R3.1). Pure geometry, no host calls; sizes in
//! mm. Holes, pockets and voids are sized as drawn, after hole compensation
//! ([`crate::hardware::compensated`]).
//!
//! The print direction is +Y in a hole's cross-section and +Z in space. These shapes keep every
//! downward face within 45° of vertical, or make it a short bridge held at both ends:
//! - [`teardrop`] and [`tearslot`]: round holes and slots whose axis lies flat;
//! - [`flat_top_hex`]: hex holes and nut pockets whose axis lies flat;
//! - [`hanging_hole`] and [`sacrificial`]: a round hole going on above a void that opens on the
//!   bed, such as a counterbore, a nut pocket or an insert pocket;
//! - [`end_cone_height`], [`countersink_prints`], [`chamfer_depth`] and [`snap_up`]: the small
//!   rules.

use crate::outline::{area, polar, polygon, Move, Outline, Piece, P};
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4, PI, SQRT_2};

/// Where a teardrop's sides stop at the top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tip {
    /// They meet in a point √2 r above the centre, so nothing bridges. For holes under 5 mm.
    Pointed,
    /// Capped flat r above the centre, level with the circle's top: a bridge 0.828 r wide. For
    /// holes of 5 mm and more.
    Truncated,
}

/// How far a teardrop's top lies above its centre: √2 r pointed, r truncated, and `extra` more.
/// `r` is the hole's radius after hole compensation.
pub fn teardrop_top(r: f64, tip: Tip, extra: f64) -> f64 {
    let top = match tip {
        Tip::Pointed => SQRT_2 * r,
        Tip::Truncated => r,
    };
    top + stretch(extra)
}

/// The width of a truncated teardrop's flat: 2 r tan 22.5°, 0.828 r (2.1 mm on a 5 mm hole). `r`
/// is the hole's radius after hole compensation.
pub fn teardrop_flat(r: f64) -> f64 {
    2.0 * r * (SQRT_2 - 1.0)
}

/// `extra` as the teardrops use it: none when it is under a nanometre, or not a number.
fn stretch(extra: f64) -> f64 {
    if extra > NANOMETRE {
        extra
    } else {
        0.0
    }
}

/// A teardrop: the cross-section of a round hole of radius `r` whose axis lies flat, so it prints
/// without supports; `r` is the hole's radius after hole compensation. A circle about the origin
/// with two lines at 45° that touch it and meet above it, towards +Y, the print direction; `tip`
/// says where they stop. `extra` stretches the top by that much: the sides rise straight up from
/// where they touch the circle before they lean in, so the width stays as it was. Half a layer
/// keeps the slicer's steps out of the circle.
///
/// One arc and one run of lines, closed; nothing for a radius of 0. Not for a press fit.
pub fn teardrop(r: f64, tip: Tip, extra: f64) -> Outline {
    tearslot(r, 0.0, tip, extra)
}

/// A teardrop slot, for a slot whose axis lies flat: the hull of two teardrops ([`teardrop`])
/// `length` mm apart along X, centred on the origin, `r` being their radius after hole
/// compensation. Its roof is flat, a bridge `length` long (and the flat's width more when
/// truncated).
///
/// A run of lines along the bottom, an arc, a run of lines over the top and an arc, closed; a
/// teardrop when `length` is 0.
pub fn tearslot(r: f64, length: f64, tip: Tip, extra: f64) -> Outline {
    tearslot_leaning(r, length, tip, extra, FRAC_PI_4)
}

/// The lean a leaning teardrop's sides take: `lean` (radians from vertical), kept between 10°
/// and 45°; 45° for one that is not a number. A teardrop never leans further than 45°, whatever
/// the printer takes.
fn side_lean(lean: f64) -> f64 {
    if lean.is_finite() {
        lean.clamp(10f64.to_radians(), FRAC_PI_4)
    } else {
        FRAC_PI_4
    }
}

/// How far a teardrop whose sides lean `lean` from vertical ([`teardrop_leaning`]) rises above
/// its centre: r / sin(lean) pointed, r truncated, and `extra` more. √2 r pointed at 45°.
pub fn teardrop_top_leaning(r: f64, tip: Tip, extra: f64, lean: f64) -> f64 {
    let lean = side_lean(lean);
    let top = match tip {
        // At 45° exactly as [`teardrop_top`] has it, to the last digit.
        Tip::Pointed if lean == FRAC_PI_4 => SQRT_2 * r,
        Tip::Pointed => r / lean.sin(),
        Tip::Truncated => r,
    };
    top + stretch(extra)
}

/// The width of the flat of a truncated teardrop whose sides lean `lean` from vertical:
/// 2 r (1 − sin lean) / cos lean, which is [`teardrop_flat`]'s 0.828 r at 45° and 1 r at 36.9°.
pub fn teardrop_flat_leaning(r: f64, lean: f64) -> f64 {
    let l = side_lean(lean);
    2.0 * r * (1.0 - l.sin()) / l.cos()
}

/// A teardrop ([`teardrop`]) whose sides lean `lean` from vertical (radians) instead of 45°, for
/// a printer whose overhang limit is steeper: its sides touch the circle where they lean so and
/// meet r / sin(lean) above its centre, or stop at its top, a flat
/// [`teardrop_flat_leaning`] wide. A lean over 45° is taken as 45° and one under 10° as 10°.
pub fn teardrop_leaning(r: f64, tip: Tip, extra: f64, lean: f64) -> Outline {
    tearslot_leaning(r, 0.0, tip, extra, lean)
}

/// A teardrop slot ([`tearslot`]) whose sides lean `lean` from vertical, as [`teardrop_leaning`]'s.
pub fn tearslot_leaning(r: f64, length: f64, tip: Tip, extra: f64, lean: f64) -> Outline {
    if !(r > 0.0 && r.is_finite()) {
        return Vec::new();
    }
    let lean = side_lean(lean);
    let h = if length > 1e-9 { length / 2.0 } else { 0.0 };
    let e = stretch(extra);
    // Where the sides touch the circles: `lean` above the level on the right one, as far past
    // the top of the left one. At 45° both are r / √2 out and up.
    let (sx, sy) = if lean == FRAC_PI_4 { (r * FRAC_1_SQRT_2, r * FRAC_1_SQRT_2) } else { (r * lean.cos(), r * lean.sin()) };
    let (right, left) = ([h + sx, sy], [-h - sx, sy]);
    let y = teardrop_top_leaning(r, tip, e, lean);
    let mut roof = vec![right];
    if e > 0.0 {
        roof.push([h + sx, sy + e]);
    }
    match tip {
        Tip::Pointed if h > 0.0 => roof.extend([[h, y], [-h, y]]),
        Tip::Pointed => roof.push([0.0, y]),
        Tip::Truncated => {
            let w = if lean == FRAC_PI_4 { teardrop_flat(r) / 2.0 } else { teardrop_flat_leaning(r, lean) / 2.0 };
            roof.extend([[h + w, y], [-h - w, y]]);
        }
    }
    if e > 0.0 {
        roof.push([-h - sx, sy + e]);
    }
    roof.push(left);
    if h > 0.0 {
        let (bottom_left, bottom_right) = ([-h, -r], [h, -r]);
        vec![
            Piece::Line(vec![bottom_left, bottom_right]),
            Piece::Arc { c: [h, 0.0], a: bottom_right, b: right },
            Piece::Line(roof),
            Piece::Arc { c: [-h, 0.0], a: left, b: bottom_left },
        ]
    } else {
        vec![Piece::Arc { c: [0.0, 0.0], a: left, b: right }, Piece::Line(roof)]
    }
}

/// A hexagon `af` mm across flats about the origin with a flat on top, for a hex hole or a nut
/// pocket whose axis lies flat; `af` is after hole compensation. Its flats lie at ±af/2 in Y, so
/// its upper sides lean 30° from vertical and its top is a bridge af/√3 long ([`hex_bridge`]); a
/// corner on top would leave 60° overhangs. One closed run of lines; nothing for a size of 0.
pub fn flat_top_hex(af: f64) -> Outline {
    if !(af > 0.0 && af.is_finite()) {
        return Vec::new();
    }
    // A regular hexagon's corners lie as far from its centre as its sides are long: the top flat.
    let (side, y) = (hex_bridge(af), af / 2.0);
    let half = side / 2.0;
    vec![polygon(&[[side, 0.0], [half, y], [-half, y], [-side, 0.0], [-half, -y], [half, -y]])]
}

/// The bridge across the top of a hexagon `af` mm across flats lying with a flat on top
/// ([`flat_top_hex`]): that flat, af/√3, 3.3 mm over an M3 nut's 5.7 mm pocket. A corner on top
/// would leave two 60° overhangs instead (the fastener notes, section 3).
pub fn hex_bridge(af: f64) -> f64 {
    af / 3f64.sqrt()
}

/// The outline of the void under a hanging hole, in the plane of its layers, drawn after hole
/// compensation. [`hanging_hole`] refuses a circle whose radius is not a positive number, a
/// polygon that is not convex, and one with a coordinate that is not a finite number.
#[derive(Clone, Debug, PartialEq)]
pub enum Void {
    /// A round void: a counterbore or an insert pocket.
    Circle { c: P, r: f64 },
    /// A convex polygon through its corners, either way round: a nut pocket's hexagon, or the
    /// rectangle of a slot a nut slides into.
    Polygon(Vec<P>),
}

impl Void {
    /// The void as [`hanging_hole`] cuts to it: a polygon counter-clockwise, no corner repeated.
    /// `None` for one it refuses.
    fn checked(&self) -> Option<Void> {
        let finite = |p: &P| p[0].is_finite() && p[1].is_finite();
        match self {
            Void::Circle { c, r } => (*r > 0.0 && r.is_finite() && finite(c)).then(|| self.clone()),
            Void::Polygon(corners) => {
                let mut corners = corners.clone();
                corners.dedup_by(|p, q| same(p, q));
                while corners.len() > 1 && same(&corners[0], &corners[corners.len() - 1]) {
                    corners.pop();
                }
                if area(&corners) < 0.0 {
                    corners.reverse();
                }
                (corners.iter().all(finite) && convex(&corners)).then_some(Void::Polygon(corners))
            }
        }
    }

    /// The farthest the void reaches from `p`.
    fn reach(&self, p: P) -> f64 {
        match self {
            Void::Circle { c, r } => distance(*c, p) + r,
            Void::Polygon(corners) => corners.iter().map(|&q| distance(q, p)).fold(0.0, f64::max),
        }
    }
}

/// Whether a counter-clockwise polygon is convex: it has an area, never turns right, and goes
/// round once (a star turns left at every corner too, but goes round twice).
fn convex(corners: &[P]) -> bool {
    let n = corners.len();
    if n < 3 || area(corners) < 1e-12 {
        return false;
    }
    let mut turned = 0.0;
    for i in 0..n {
        let (a, b, c) = (corners[i], corners[(i + 1) % n], corners[(i + 2) % n]);
        let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
        let (cross, dot) = (u[0] * v[1] - u[1] * v[0], u[0] * v[0] + u[1] * v[1]);
        // Running straight on is no turn, whatever the rounding.
        if cross < -1e-12 * u[0].hypot(u[1]) * v[0].hypot(v[1]) {
            return false;
        }
        turned += cross.max(0.0).atan2(dot);
    }
    (turned - 2.0 * PI).abs() < 1e-6
}

/// One layer of a hanging hole: the outline cut through it, and the heights it runs between.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub outline: Outline,
    /// Its bottom and top z, mm, on the layer grid.
    pub z: (f64, f64),
}

/// A hanging hole (NopSCADlib's recipe): the cuts that let a round hole of radius `r` about
/// `centre` go on above a void that opens on the bed, such as a counterbore, a nut pocket or an
/// insert pocket, without supports. `r` is the hole's radius after hole compensation, and the void
/// is drawn after it too. `top` is the void's top z. The layers start there, snapped up to the
/// layer grid ([`snap_up`]), so the void must reach up to the first one's bottom. Bottom up, one
/// layer each, `layer` mm thick, and each clipped to the void, so that no cut reaches into the
/// solid round it:
/// 1. the strip |y'| ≤ r across the void: what is left of the void either side of it is covered
///    by two bridges, along x';
/// 2. the square |x'|, |y'| ≤ r: two bridges across the strip, along y';
/// 3. a regular octagon about the hole, its apothem r, turned 22.5°, so its flats lie on the
///    square's sides and cut its corners off;
/// 4. a regular 16-gon, its apothem r, turned 11.25°, so its flats lie on the octagon's and cut
///    its corners off.
///
/// x' and y' are the axes of a frame about `centre`, turned so that the bridges run along a
/// slicer's infill, which turns 90° from one layer to the next: +45° when the first layer is an
/// even one, counting the layers from the bed (the one on it is layer 0), and −45° when it is
/// odd. The round hole goes on from the top of the fourth. A cut is empty where the hole misses
/// the void.
///
/// Nothing for a radius or a layer that is not a positive number, a centre or a `top` that is not
/// a finite one, or a void [`Void`] says is refused.
pub fn hanging_hole(centre: P, r: f64, void: &Void, top: f64, layer: f64) -> Vec<Layer> {
    let Some(void) = void.checked() else { return Vec::new() };
    let finite = centre[0].is_finite() && centre[1].is_finite() && top.is_finite();
    if !(r > 0.0 && r.is_finite() && layer > 0.0 && layer.is_finite() && finite) {
        return Vec::new();
    }
    let first = grid(top, layer);
    // Each boundary from its whole number of layers, so one layer's top is the next one's bottom.
    let z = |k: f64| (boundary(first + k, layer), boundary(first + k + 1.0, layer));
    let frame = Move::at(if first.rem_euclid(2.0) == 0.0 { FRAC_PI_4 } else { -FRAC_PI_4 }, centre);
    // The strip runs on past the void at both ends.
    let long = void.reach(centre) + r + 1.0;
    let strip = [[long, -r], [long, r], [-long, r], [-long, -r]].map(|p| frame.point(p));
    let square = [[r, -r], [r, r], [-r, r], [-r, -r]].map(|p| frame.point(p));
    let cuts = [strip.to_vec(), square.to_vec(), regular(centre, r, 8), regular(centre, r, 16)];
    cuts.iter().zip(0..).map(|(cut, k)| Layer { outline: within(cut, &void), z: z(f64::from(k)) }).collect()
}

/// A regular polygon of `n` sides about `centre`, each `apothem` from it, a side facing +X: its
/// corners at 180°/n + k · 360°/n, counter-clockwise.
fn regular(centre: P, apothem: f64, n: u32) -> Vec<P> {
    let half = PI / f64::from(n);
    let corner = apothem / half.cos();
    (0..n)
        .map(|k| {
            let p = polar(corner, half * f64::from(2 * k + 1));
            [centre[0] + p[0], centre[1] + p[1]]
        })
        .collect()
}

/// The part of a convex, counter-clockwise polygon within a void [`Void::checked`] gave.
fn within(cut: &[P], void: &Void) -> Outline {
    match void {
        Void::Circle { c, r } => within_circle(cut, *c, *r),
        Void::Polygon(corners) => {
            let mut kept = cut.to_vec();
            for (i, &a) in corners.iter().enumerate() {
                kept = clip(&kept, a, corners[(i + 1) % corners.len()]);
            }
            if kept.len() < 3 || area(&kept) < 1e-12 {
                return Vec::new();
            }
            vec![polygon(&kept)]
        }
    }
}

/// The part of a convex polygon on the left of the line from `a` to `b`. The corners it adds lie
/// on the line, but for rounding.
fn clip(poly: &[P], a: P, b: P) -> Vec<P> {
    let side = |p: &P| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let mut out: Vec<P> = Vec::with_capacity(poly.len() + 2);
    for (i, p) in poly.iter().enumerate() {
        let q = &poly[(i + 1) % poly.len()];
        let (sp, sq) = (side(p), side(q));
        if sp >= 0.0 {
            out.push(*p);
        }
        if (sp >= 0.0) != (sq >= 0.0) {
            let t = sp / (sp - sq);
            out.push([p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])]);
        }
    }
    // A corner on the line comes out twice.
    out.dedup_by(|p, q| same(p, q));
    while out.len() > 1 && same(&out[0], &out[out.len() - 1]) {
        out.pop();
    }
    out
}

/// The part of a convex, counter-clockwise polygon within the circle about `c` of radius `big`:
/// the runs of its sides inside the circle, joined by arcs of the circle where they go outside.
/// The polygon when it lies within the circle, the circle when it lies within the polygon, and
/// nothing when they don't meet.
fn within_circle(poly: &[P], c: P, big: f64) -> Outline {
    let n = poly.len();
    // Where each side runs inside: |a + t (b − a) − c| ≤ big, for t from 0 to 1.
    let mut runs: Vec<(P, P)> = Vec::new();
    for (i, &a) in poly.iter().enumerate() {
        let b = poly[(i + 1) % n];
        let (d, f) = ([b[0] - a[0], b[1] - a[1]], [a[0] - c[0], a[1] - c[1]]);
        let dd = d[0] * d[0] + d[1] * d[1];
        let df = d[0] * f[0] + d[1] * f[1];
        let disc = df * df - dd * (f[0] * f[0] + f[1] * f[1] - big * big);
        if dd == 0.0 || disc <= 0.0 {
            continue;
        }
        let (t0, t1) = (((-df - disc.sqrt()) / dd).max(0.0), ((-df + disc.sqrt()) / dd).min(1.0));
        let at = |t: f64| if t == 0.0 { a } else if t == 1.0 { b } else { [a[0] + t * d[0], a[1] + t * d[1]] };
        let (p, q) = (at(t0), at(t1));
        if t0 < t1 && distance(p, q) > 1e-9 {
            runs.push((p, q));
        }
    }
    if runs.is_empty() {
        // No side reaches inside: the circle lies within the polygon, or they don't meet.
        let inside = (0..n).all(|i| {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) >= 0.0
        });
        return if inside { vec![Piece::Circle { c, r: big }] } else { Vec::new() };
    }
    // Start after a gap between runs, where an arc comes in; with none, no side goes outside.
    let m = runs.len();
    let Some(start) = (0..m).find(|&i| distance(runs[(i + m - 1) % m].1, runs[i].0) > 1e-9) else {
        return vec![polygon(poly)];
    };
    runs.rotate_left(start);
    let mut out = Vec::new();
    let mut line = vec![runs[0].0];
    for (k, &(p, q)) in runs.iter().enumerate() {
        let end = line[line.len() - 1];
        if k > 0 && distance(end, p) > 1e-9 {
            out.push(Piece::Line(std::mem::replace(&mut line, vec![p])));
            out.push(Piece::Arc { c, a: end, b: p });
        }
        line.push(q);
    }
    let end = line[line.len() - 1];
    out.push(Piece::Line(line));
    out.push(Piece::Arc { c, a: end, b: runs[0].0 });
    out
}

/// Whether two points are one, but for rounding.
fn same(p: &P, q: &P) -> bool {
    (p[0] - q[0]).abs() < 1e-9 && (p[1] - q[1]).abs() < 1e-9
}

fn distance(p: P, q: P) -> f64 {
    (p[0] - q[0]).hypot(p[1] - q[1])
}

/// The other way over a void: one solid layer across the hole at the void's top, snapped up to
/// the layer grid, broken through after printing. The z range to leave solid: the void reaches up
/// to its bottom and the hole goes on from its top. The same layer a [`hanging_hole`] starts on.
pub fn sacrificial(top: f64, layer: f64) -> (f64, f64) {
    if !(layer > 0.0 && layer.is_finite()) {
        return (top, top);
    }
    let first = grid(top, layer);
    (boundary(first, layer), boundary(first + 1.0, layer))
}

/// How far the 90° cone that ends a blind hole of radius `r` facing the bed rises past the hole's
/// end: r, its sides at 45°. `r` is the hole's radius after hole compensation. A flat end would
/// be a bridge as wide as the hole, and a 118° drill point would leave 59° overhangs.
pub fn end_cone_height(r: f64) -> f64 {
    r
}

/// Whether a countersink of `included` angle opening on the bed prints without supports: its
/// sides overhang half that angle from vertical, so it prints up to twice the overhang `limit`
/// (90° at a 45° limit). Angles in degrees. One opening upward always prints.
pub fn countersink_prints(included: f64, limit: f64) -> bool {
    included <= 2.0 * limit + 1e-9
}

/// The included angle to cut a countersink opening on the bed with when the one asked for does
/// not print ([`countersink_prints`]): the widest that does, twice the overhang `limit`, but never
/// wider than a countersunk head's 90° ([`crate::hardware::COUNTERSINK_ANGLE`]), so 90° at a
/// limit of 45° or more. A head wider than the cut then bears on its rim alone, so the caller
/// warns. Degrees.
pub fn countersink_fallback(limit: f64) -> f64 {
    (2.0 * limit).min(crate::hardware::COUNTERSINK_ANGLE)
}

/// How deep a 45° cone or chamfer reaches for `width` mm across: as deep as it is wide. `width`
/// is measured square to the print direction: a chamfer's leg, or how far a cone reaches out
/// from its narrow end.
pub fn chamfer_depth(width: f64) -> f64 {
    width
}

/// How far inside its flat face a print face's point lies at least, from every edge of the face:
/// a chamfer's, a hole's, a mouth's (mm). `body.print_face` takes the face nearest its point, so a
/// point on an edge, or over a chamfer, marks the chamfer, and a part laid on that prints tilted.
pub const PRINT_FACE_MARGIN: f64 = 0.2;

/// Where to mark a part's print face: the point of the segment from `a` to `b` that lies deepest
/// in `face` ([`crate::outline::clearance`]), and how deep. `face` is the outline of the flat face
/// the part lies on, in the part's own XY: its outer edge drawn in by the chamfer on it (a bed
/// chamfer of 0.4 mm takes 0.4 off a face's edge), and every hole, slot and mouth through it at
/// the size it opens on the bed. None when no point of the segment lies [`PRINT_FACE_MARGIN`]
/// deep: there is no flat face left there to print on.
pub fn print_point(face: &[Piece], a: P, b: P) -> Option<(P, f64)> {
    let at = |t: f64| [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])];
    // Every 1/256th of the segment, then finer about the deepest: depth changes no faster than the
    // point moves, so this finds it to 1/4096th of the segment.
    const STEPS: u32 = 256;
    let coarse: Vec<P> = (0..=STEPS).map(|k| at(f64::from(k) / f64::from(STEPS))).collect();
    let (best, _) = crate::outline::deepest(face, &coarse)?;
    let t0 = if (b[0] - a[0]).abs() > (b[1] - a[1]).abs() { (best[0] - a[0]) / (b[0] - a[0]) } else if b[1] != a[1] { (best[1] - a[1]) / (b[1] - a[1]) } else { 0.0 };
    let fine: Vec<P> = (0..=32).map(|k| at((t0 + (f64::from(k) - 16.0) / 16.0 / f64::from(STEPS)).clamp(0.0, 1.0))).collect();
    let (p, depth) = crate::outline::deepest(face, &fine)?;
    (depth >= PRINT_FACE_MARGIN).then_some((p, depth))
}

/// A nanometre, in mm: what the layer boundaries are rounded to, and how far above one a z may
/// lie, the noise of the arithmetic that got it there, and still count as on it.
const NANOMETRE: f64 = 1e-6;

/// `z` snapped up to the layer grid: the first multiple of `layer` at or above it, the grid
/// starting on the bed at z = 0. A z within a nanometre above a boundary stays on it. As it was
/// when `layer` is not a positive finite number. The result is rounded to a nanometre, so 14
/// layers of 0.2 are 2.8, not 2.8000000000000003, and the bed is 0, not −0.
pub fn snap_up(z: f64, layer: f64) -> f64 {
    if !(layer > 0.0 && layer.is_finite()) {
        return z;
    }
    boundary(grid(z, layer), layer)
}

/// The height of layer boundary `k`, rounded to a nanometre (and 0, not −0, on the bed). Divided
/// by a million, not multiplied by [`NANOMETRE`], which is not exact in binary.
fn boundary(k: f64, layer: f64) -> f64 {
    (k * layer * 1e6).round() / 1e6 + 0.0
}

/// The number of the first layer boundary at or above `z`, a z within a nanometre above one
/// counting as on it.
fn grid(z: f64, layer: f64) -> f64 {
    ((z - NANOMETRE) / layer).ceil()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outline::{enclosed_area, loops};

    /// Whether each piece ends exactly where the next starts, and the last where the first does.
    fn closes(o: &Outline) -> bool {
        let ends: Vec<(P, P)> = o.iter().map(|p| p.ends().expect("an open piece")).collect();
        !ends.is_empty() && (0..ends.len()).all(|i| ends[i].1 == ends[(i + 1) % ends.len()].0)
    }

    fn points(o: &Outline) -> Vec<P> {
        o.iter().flat_map(|p| p.sample(0.001)).collect()
    }

    fn highest(o: &Outline) -> f64 {
        points(o).iter().map(|p| p[1]).fold(f64::MIN, f64::max)
    }

    /// A teardrop's area: the circle, and the kite between the centre, the points where the sides
    /// touch and the apex (r²) less the quarter of the circle under it; truncated, less the
    /// triangle above the flat, (√2 − 1)² r²; stretched, a band √2 r wide and `extra` high more.
    fn teardrop_area(r: f64, tip: Tip, extra: f64) -> f64 {
        let cap = match tip {
            Tip::Pointed => 0.0,
            Tip::Truncated => (SQRT_2 - 1.0).powi(2) * r * r,
        };
        (0.75 * PI + 1.0) * r * r - cap + SQRT_2 * r * extra
    }

    /// The part of a circle of radius `big` between heights `lo` and `hi` from its centre.
    fn band(big: f64, lo: f64, hi: f64) -> f64 {
        let f = |y: f64| {
            let y = y.clamp(-big, big);
            y * (big * big - y * y).sqrt() + big * big * (y / big).asin()
        };
        f(hi) - f(lo)
    }

    /// The part of a circle of radius `big` beyond a chord `h` from its centre.
    fn segment(big: f64, h: f64) -> f64 {
        big * big * (h / big).acos() - h * (big * big - h * h).sqrt()
    }

    /// How far `p` lies across the line through `centre` at `turn`: its y' in a hanging hole's
    /// frame turned that far.
    fn across_at(p: P, centre: P, turn: f64) -> f64 {
        let (s, c) = turn.sin_cos();
        c * (p[1] - centre[1]) - s * (p[0] - centre[0])
    }

    /// Its y' in the frame turned +45°, the one a hanging hole starting on an even layer takes.
    fn across(p: P, centre: P) -> f64 {
        across_at(p, centre, FRAC_PI_4)
    }

    #[test]
    fn a_teardrop_is_flat_0_828_r_wide_or_pointed_root_2_r_high() {
        for r in [1.0, 2.5, 4.0] {
            let pointed = teardrop(r, Tip::Pointed, 0.0);
            assert!((highest(&pointed) - SQRT_2 * r).abs() < 1e-12);
            let truncated = teardrop(r, Tip::Truncated, 0.0);
            assert!((highest(&truncated) - r).abs() < 1e-12);
            let flat: Vec<f64> = points(&truncated).iter().filter(|p| (p[1] - r).abs() < 1e-12).map(|p| p[0]).collect();
            let width = flat.iter().fold(f64::MIN, |a, &b| a.max(b)) - flat.iter().fold(f64::MAX, |a, &b| a.min(b));
            assert!((width - 2.0 * r * (PI / 8.0).tan()).abs() < 1e-12, "{width}");
            assert!((width / r - 0.828).abs() < 1e-3);
            assert!((teardrop_flat(r) - width).abs() < 1e-12);
            // Half a layer more: the top rises by it and the flat keeps its width.
            let tall = teardrop(r, Tip::Truncated, 0.1);
            assert!((highest(&tall) - (r + 0.1)).abs() < 1e-12);
            assert!((highest(&teardrop(r, Tip::Pointed, 0.1)) - (SQRT_2 * r + 0.1)).abs() < 1e-12);
            assert!((teardrop_top(r, Tip::Pointed, 0.1) - (SQRT_2 * r + 0.1)).abs() < 1e-12);
            let flat: Vec<f64> = points(&tall).iter().filter(|p| (p[1] - r - 0.1).abs() < 1e-12).map(|p| p[0]).collect();
            assert_eq!(flat.len(), 2);
            assert!(((flat[0] - flat[1]).abs() - teardrop_flat(r)).abs() < 1e-12);
            // Never wider than the circle.
            for o in [&pointed, &truncated, &tall] {
                assert!(points(o).iter().all(|p| p[0].abs() <= r + 1e-12 && p[1] >= -r - 1e-12));
            }
        }
    }

    #[test]
    fn a_teardrops_sides_lean_45_degrees_and_touch_its_circle() {
        let r = 2.0;
        for tip in [Tip::Pointed, Tip::Truncated] {
            for extra in [0.0, 0.1] {
                let o = teardrop(r, tip, extra);
                assert!(matches!(o[0], Piece::Arc { c: [0.0, 0.0], .. }), "one arc, then lines");
                let Piece::Line(roof) = &o[1] else { panic!("a run of lines over the top") };
                for w in roof.windows(2) {
                    let (dx, dy) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
                    // Straight up, across the flat, or at 45°, never down.
                    assert!(dx.abs() < 1e-12 || dy.abs() < 1e-12 || (dx.abs() - dy.abs()).abs() < 1e-12, "{w:?}");
                    assert!(dx <= 1e-12);
                }
                // Unstretched, the sloping sides touch the circle: r from its centre.
                if extra == 0.0 {
                    let (a, b) = (roof[0], roof[1]);
                    let d = (a[0] * b[1] - a[1] * b[0]).abs() / (b[0] - a[0]).hypot(b[1] - a[1]);
                    assert!((d - r).abs() < 1e-12, "{d}");
                }
            }
        }
    }

    #[test]
    fn a_leaning_teardrop_is_the_45_degree_one_at_45_and_steeper_sides_otherwise() {
        for r in [1.0, 1.8, 2.85] {
            for tip in [Tip::Pointed, Tip::Truncated] {
                for extra in [0.0, 0.14] {
                    // At 45°, and past it, the teardrop as it was, to the last digit.
                    assert_eq!(teardrop_leaning(r, tip, extra, FRAC_PI_4), teardrop(r, tip, extra));
                    assert_eq!(teardrop_leaning(r, tip, extra, 50f64.to_radians()), teardrop(r, tip, extra));
                    assert_eq!(tearslot_leaning(r, 3.0, tip, extra, FRAC_PI_4), tearslot(r, 3.0, tip, extra));
                    // On 0.28 mm layers of 0.42 mm lines the limit is 36.87°, at 35° the least a
                    // profile's rule gives; 20° as a profile may set it.
                    for deg in [36.87, 35.0, 20.0] {
                        let lean = f64::to_radians(deg);
                        let o = teardrop_leaning(r, tip, extra, lean);
                        assert!(closes(&o), "{deg} {tip:?} {extra}");
                        assert_eq!(loops(&o, 0.01).len(), 1);
                        let Piece::Line(roof) = &o[1] else { panic!("a run of lines over the top") };
                        let mut leaning = 0;
                        for w in roof.windows(2) {
                            let (dx, dy) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
                            // Straight up, across the flat, or leaning `deg` from vertical, never down.
                            let leans = dy.abs() > 1e-12 && (dx.abs().atan2(dy.abs()).to_degrees() - deg).abs() < 1e-9;
                            assert!(dx.abs() < 1e-12 || dy.abs() < 1e-12 || leans, "{deg}: {w:?}");
                            assert!(dx <= 1e-12, "{w:?}");
                            leaning += usize::from(leans);
                        }
                        assert_eq!(leaning, 2, "{deg} {tip:?}: two sloping sides");
                        // The sloping sides touch the circle, unstretched.
                        if extra == 0.0 {
                            let (a, b) = (roof[0], roof[1]);
                            let d = (a[0] * b[1] - a[1] * b[0]).abs() / (b[0] - a[0]).hypot(b[1] - a[1]);
                            assert!((d - r).abs() < 1e-12, "{d}");
                        }
                        let top = highest(&o);
                        assert!((top - teardrop_top_leaning(r, tip, extra, lean)).abs() < 1e-12);
                        let want = match tip {
                            Tip::Pointed => r / lean.sin() + extra,
                            Tip::Truncated => r + extra,
                        };
                        assert!((top - want).abs() < 1e-12, "{top} {want}");
                        if tip == Tip::Truncated {
                            let flat: Vec<f64> = points(&o).iter().filter(|p| (p[1] - top).abs() < 1e-12).map(|p| p[0]).collect();
                            assert_eq!(flat.len(), 2);
                            assert!(((flat[0] - flat[1]).abs() - teardrop_flat_leaning(r, lean)).abs() < 1e-12);
                        }
                        // Never wider than the circle, nor below it.
                        assert!(points(&o).iter().all(|p| p[0].abs() <= r + 1e-12 && p[1] >= -r - 1e-12));
                    }
                }
            }
        }
        // 1 r wide at the 36.87° of 0.28 mm layers: (1 - 0.6) / 0.8 each side.
        assert!((teardrop_flat_leaning(2.0, (0.75f64).atan()) - 2.0).abs() < 1e-12);
        assert!(teardrop_leaning(0.0, Tip::Pointed, 0.1, 0.6).is_empty());
    }

    #[test]
    fn a_teardrops_pieces_close_and_enclose_its_area() {
        for r in [1.5, 3.0] {
            for tip in [Tip::Pointed, Tip::Truncated] {
                for extra in [0.0, 0.1] {
                    let o = teardrop(r, tip, extra);
                    assert!(closes(&o), "{tip:?} {extra}");
                    assert_eq!(loops(&o, 0.01).len(), 1);
                    let want = teardrop_area(r, tip, extra);
                    assert!((enclosed_area(&o, 0.0005) - want).abs() < 1e-5, "{tip:?} {extra}: {} against {want}", enclosed_area(&o, 0.0005));
                }
            }
        }
        assert!(teardrop(0.0, Tip::Pointed, 0.1).is_empty());
    }

    #[test]
    fn a_tearslot_is_two_teardrops_and_the_band_between() {
        let (r, length, extra) = (1.6, 5.0, 0.1);
        for tip in [Tip::Pointed, Tip::Truncated] {
            let slot = tearslot(r, length, tip, extra);
            assert!(closes(&slot));
            assert_eq!(loops(&slot, 0.01).len(), 1);
            let top = teardrop_top(r, tip, extra);
            let want = teardrop_area(r, tip, extra) + length * (r + top);
            assert!((enclosed_area(&slot, 0.0005) - want).abs() < 1e-5);
            let pts = points(&slot);
            let right = pts.iter().map(|p| p[0]).fold(f64::MIN, f64::max);
            assert!((right - (length / 2.0 + r)).abs() < 1e-6);
            assert!((highest(&slot) - top).abs() < 1e-12);
            // The roof is flat from one teardrop to the other.
            let roof = pts.iter().filter(|p| (p[1] - top).abs() < 1e-12).map(|p| p[0].abs()).fold(0.0, f64::max);
            let flat = if tip == Tip::Truncated { teardrop_flat(r) / 2.0 } else { 0.0 };
            assert!((roof - (length / 2.0 + flat)).abs() < 1e-12);
        }
        assert_eq!(tearslot(r, 0.0, Tip::Truncated, extra), teardrop(r, Tip::Truncated, extra));
    }

    #[test]
    fn a_hex_lying_down_has_a_flat_on_top() {
        let af = 5.7;
        let hex = flat_top_hex(af);
        assert!(closes(&hex));
        assert!((enclosed_area(&hex, 0.01) - 3f64.sqrt() / 2.0 * af * af).abs() < 1e-9);
        let pts = points(&hex);
        assert!((highest(&hex) - af / 2.0).abs() < 1e-12);
        assert!((pts.iter().map(|p| p[1]).fold(f64::MAX, f64::min) + af / 2.0).abs() < 1e-12);
        // The top is a bridge af/√3 long: 3.3 mm over an M3 nut.
        let top: Vec<f64> = pts.iter().filter(|p| p[1] == af / 2.0).map(|p| p[0]).collect();
        assert_eq!(top.len(), 2);
        assert!(((top[0] - top[1]).abs() - hex_bridge(af)).abs() < 1e-12);
        assert!((hex_bridge(af) - 3.29).abs() < 0.01);
        // Its upper sides lean 30° from vertical.
        let Piece::Line(corners) = &hex[0] else { panic!() };
        let (a, b) = (corners[0], corners[1]);
        assert!(((a[0] - b[0]).atan2(b[1] - a[1]).to_degrees() - 30.0).abs() < 1e-9);
        assert!(flat_top_hex(0.0).is_empty());
    }

    #[test]
    fn the_strip_across_a_round_void_runs_between_two_chords() {
        // An M3 hole under a counterbore 6.5 mm across.
        let (r, big, centre) = (1.7, 3.25, [10.0, -4.0]);
        let layers = hanging_hole(centre, r, &Void::Circle { c: centre, r: big }, 3.05, 0.2);
        let strip = &layers[0].outline;
        assert_eq!(strip.len(), 4);
        assert!(closes(strip));
        assert_eq!(loops(strip, 0.01).len(), 1);
        let want = 2.0 * r * (big * big - r * r).sqrt() + 2.0 * big * big * (r / big).asin();
        assert!((enclosed_area(strip, 0.0005) - want).abs() < 1e-5);
        // Within the strip, which runs at 45°, and within the void.
        for p in points(strip) {
            assert!(across(p, centre).abs() <= r + 1e-9);
            assert!((p[0] - centre[0]).hypot(p[1] - centre[1]) <= big + 1e-9);
        }
    }

    #[test]
    fn the_strip_across_a_void_off_the_holes_centre_keeps_the_arcs_inside_it() {
        let (r, big) = (1.0, 3.0);
        let centre = [2.0, 1.0];
        let frame = Move::at(FRAC_PI_4, centre);
        // The void's centre, given in the frame: (along the strip, across it).
        for (along, off, chords) in [(0.7, 0.5, 2), (0.0, 2.5, 1), (-1.0, -2.5, 1), (0.3, -1.9, 2)] {
            let c = frame.point([along, off]);
            let strip = &hanging_hole(centre, r, &Void::Circle { c, r: big }, 0.0, 0.2)[0].outline;
            assert!(closes(strip));
            assert_eq!(strip.iter().filter(|p| matches!(p, Piece::Line(_))).count(), chords);
            let want = band(big, -r - off, r - off);
            assert!((enclosed_area(strip, 0.0005) - want).abs() < 1e-5, "{off}: {} against {want}", enclosed_area(strip, 0.0005));
        }
        // A void within the strip is cut whole; one the hole misses is not cut at all.
        let small = Void::Circle { c: centre, r: 0.8 };
        assert_eq!(hanging_hole(centre, r, &small, 0.0, 0.2)[0].outline, vec![Piece::Circle { c: centre, r: 0.8 }]);
        let away = Void::Circle { c: frame.point([0.0, 5.0]), r: big };
        assert!(hanging_hole(centre, r, &away, 0.0, 0.2)[0].outline.is_empty());
    }

    #[test]
    fn the_strip_across_a_polygon_void_is_clipped_straight() {
        // A hexagon 6 across flats, turned 45° so its flats lie along the strip: in the frame its
        // corners are a = 6/√3 out along x' and its flats 3 out along y'. The strip cuts it at
        // y' = ±2, where its sides have come in by a/3: two trapezoids 2 high, 2a wide at the
        // middle and 4a/3 at the edges.
        let a = 6.0 / 3f64.sqrt();
        let hex: Vec<P> = (0..6).map(|k| polar(a, PI / 4.0 + PI / 3.0 * f64::from(k))).collect();
        let strip = &hanging_hole([0.0, 0.0], 2.0, &Void::Polygon(hex), 0.0, 0.2)[0].outline;
        assert!(closes(strip));
        assert!((enclosed_area(strip, 0.01) - 2.0 * (2.0 * a + 4.0 * a / 3.0)).abs() < 1e-9);
        assert!(points(strip).iter().all(|&p| across(p, [0.0, 0.0]).abs() <= 2.0 + 1e-12));
        // A nut slot's square, 6 wide and square to X and Y, round a hole 1.7 in radius. In the
        // frame it is a diamond, |x'| + |y'| ≤ 3√2, 2(3√2 − |y'|) wide at y'. Either way round.
        let r = 1.7;
        let want = 4.0 * 3.0 * SQRT_2 * r - 2.0 * r * r;
        let mut square = vec![[3.0, 3.0], [-3.0, 3.0], [-3.0, -3.0], [3.0, -3.0]];
        for _ in 0..2 {
            let strip = &hanging_hole([0.0, 0.0], r, &Void::Polygon(square.clone()), 0.0, 0.2)[0].outline;
            assert!(closes(strip));
            assert!((enclosed_area(strip, 0.01) - want).abs() < 1e-9);
            square.reverse();
        }
        // A void the strip misses entirely.
        let away = vec![[5.0, 0.0], [6.0, -1.0], [7.0, 0.0]];
        assert!(hanging_hole([0.0, 0.0], r, &Void::Polygon(away), 0.0, 0.2)[0].outline.is_empty());
    }

    #[test]
    fn the_hole_closes_to_a_square_an_octagon_then_a_16_gon_each_r_from_the_centre() {
        let (r, centre) = (1.8, [5.0, 7.0]);
        let layers = hanging_hole(centre, r, &Void::Polygon(vec![[0.0, 0.0], [10.0, 0.0], [10.0, 14.0], [0.0, 14.0]]), 2.0, 0.2);
        assert_eq!(layers.len(), 4);
        for layer in &layers {
            assert!(closes(&layer.outline));
            assert_eq!(loops(&layer.outline, 0.01).len(), 1);
        }
        // The square |x'|, |y'| ≤ r: its corners lie on the axes through the centre, r√2 out.
        let Piece::Line(square) = &layers[1].outline[0] else { panic!() };
        assert!((area(&square[..4]).abs() - 4.0 * r * r).abs() < 1e-9);
        for (p, angle) in square.iter().zip([0.0, 90.0, 180.0, 270.0]) {
            let (dx, dy) = (p[0] - centre[0], p[1] - centre[1]);
            assert!((dx.hypot(dy) - SQRT_2 * r).abs() < 1e-12);
            assert!((dy.atan2(dx).to_degrees().rem_euclid(360.0) - angle).abs() < 1e-9);
        }
        // The octagon and the 16-gon: each flat r from the centre, the octagon's corners at
        // 22.5° + 45° k and the 16-gon's at 11.25° + 22.5° k, so that each one's flats lie on
        // the flats of the one before and cut its corners off.
        for (layer, n) in [(&layers[2], 8), (&layers[3], 16)] {
            let Piece::Line(corners) = &layer.outline[0] else { panic!() };
            assert_eq!(corners.len(), n + 1);
            let step = 360.0 / n as f64;
            for (k, w) in corners.windows(2).enumerate() {
                let (a, b) = (w[0], w[1]);
                let apothem = ((b[0] - a[0]) * (centre[1] - a[1]) - (b[1] - a[1]) * (centre[0] - a[0])).abs() / (b[0] - a[0]).hypot(b[1] - a[1]);
                assert!((apothem - r).abs() < 1e-12, "{n}: {apothem}");
                let angle = (a[1] - centre[1]).atan2(a[0] - centre[0]).to_degrees().rem_euclid(360.0);
                assert!((angle - step * (k as f64 + 0.5)).abs() < 1e-9, "{n}: {angle}");
            }
            assert!((area(&corners[..n]).abs() - n as f64 * r * r * (PI / n as f64).tan()).abs() < 1e-9);
        }
        assert!(hanging_hole(centre, 0.0, &Void::Circle { c: centre, r: 3.0 }, 2.0, 0.2).is_empty());
    }

    #[test]
    fn the_first_bridges_turn_with_the_layer_they_start_on() {
        // The strip runs at +45° from an even layer, counting from the bed, and at −45° from an
        // odd one; the next layer's bridges cross it, as the slicer's infill turns.
        let (r, big, centre) = (1.7, 3.25, [3.0, -2.0]);
        let void = Void::Circle { c: centre, r: big };
        for (top, even) in [(0.0, true), (0.2, false), (0.35, true), (0.6, false), (0.8, true), (2.9, false)] {
            let layers = hanging_hole(centre, r, &void, top, 0.2);
            let k = (layers[0].z.0 / 0.2).round();
            assert_eq!(k.rem_euclid(2.0) == 0.0, even, "{top}");
            let (turn, other) = if even { (FRAC_PI_4, -FRAC_PI_4) } else { (-FRAC_PI_4, FRAC_PI_4) };
            let strip = points(&layers[0].outline);
            assert!(strip.iter().all(|&p| across_at(p, centre, turn).abs() <= r + 1e-9), "{top}");
            // Across the other way it reaches out to the void's edge.
            let reach = strip.iter().map(|&p| across_at(p, centre, other).abs()).fold(0.0, f64::max);
            assert!(reach > big - 0.01, "{top}: {reach}");
            // The square is the same either way.
            assert!((enclosed_area(&layers[1].outline, 0.001) - 4.0 * r * r).abs() < 1e-9);
        }
    }

    #[test]
    fn no_cut_reaches_past_the_void() {
        let centre = [4.0, -1.0];
        // An M3 clearance hole, 1.8 in radius as drawn, over an insert pocket 4.2 across: the
        // square's corners, 2.55 out, would reach into the pocket's wall; the octagon's, 1.95
        // out, and the 16-gon's, 1.84, stay inside. Then a void hardly wider than the hole, 3.64
        // across, that clips all three. Each is the circle less a segment beyond each side.
        let r = 1.8;
        for (big, clipped) in [(2.1, [true, false, false]), (1.82, [true, true, true])] {
            let void = Void::Circle { c: centre, r: big };
            let layers = hanging_hole(centre, r, &void, 3.0, 0.2);
            for layer in &layers {
                assert!(closes(&layer.outline) && loops(&layer.outline, 0.01).len() == 1);
                assert!(points(&layer.outline).iter().all(|&p| distance(p, centre) <= big + 1e-9), "{big}");
            }
            assert!((enclosed_area(&layers[0].outline, 0.0005) - band(big, -r, r)).abs() < 1e-5);
            for (layer, (n, clipped)) in layers[1..].iter().zip([4, 8, 16].into_iter().zip(clipped)) {
                let arcs = layer.outline.iter().filter(|p| matches!(p, Piece::Arc { .. })).count();
                assert_eq!(arcs, if clipped { n } else { 0 }, "{big}: {n}");
                let whole = n as f64 * r * r * (PI / n as f64).tan();
                let want = if clipped { PI * big * big - n as f64 * segment(big, r) } else { whole };
                assert!((enclosed_area(&layer.outline, 0.0005) - want).abs() < 1e-5, "{big}: {n}: {} against {want}", enclosed_area(&layer.outline, 0.0005));
            }
        }
        // A square void 4.4 across round the same hole: the square, a diamond |x| + |y| ≤ r√2
        // here, loses a corner beyond each of the void's sides; the octagon fits.
        let a = 2.2;
        let void = Void::Polygon(vec![[centre[0] - a, centre[1] - a], [centre[0] + a, centre[1] - a], [centre[0] + a, centre[1] + a], [centre[0] - a, centre[1] + a]]);
        let layers = hanging_hole(centre, r, &void, 3.0, 0.2);
        for layer in &layers {
            assert!(closes(&layer.outline));
            assert!(points(&layer.outline).iter().all(|p| (p[0] - centre[0]).abs() <= a + 1e-9 && (p[1] - centre[1]).abs() <= a + 1e-9));
        }
        let want = 4.0 * a * a - 2.0 * (2.0 * a - SQRT_2 * r).powi(2);
        assert!((enclosed_area(&layers[1].outline, 0.01) - want).abs() < 1e-9);
        assert!((enclosed_area(&layers[2].outline, 0.01) - 8.0 * r * r * (PI / 8.0).tan()).abs() < 1e-9);
    }

    #[test]
    fn a_void_that_is_not_a_circle_or_a_convex_polygon_is_refused() {
        let cut = |void: Void| !hanging_hole([0.0, 0.0], 1.7, &void, 3.0, 0.2).is_empty();
        assert!(cut(Void::Circle { c: [0.0, 0.0], r: 3.0 }));
        for r in [0.0, -3.0, f64::NAN, f64::INFINITY] {
            assert!(!cut(Void::Circle { c: [0.0, 0.0], r }), "{r}");
        }
        assert!(!cut(Void::Circle { c: [f64::NAN, 0.0], r: 3.0 }));
        // Convex: either way round, with a corner repeated, or with a corner where a side runs
        // straight on.
        let square = vec![[-3.0, -3.0], [3.0, -3.0], [3.0, 3.0], [-3.0, 3.0]];
        let reversed: Vec<P> = square.iter().rev().copied().collect();
        let repeated = vec![[-3.0, -3.0], [3.0, -3.0], [3.0, -3.0], [3.0, 3.0], [-3.0, 3.0], [-3.0, -3.0]];
        let straight_on = vec![[-3.0, -3.0], [0.0, -3.0], [3.0, -3.0], [3.0, 3.0], [-3.0, 3.0]];
        for corners in [square, reversed, repeated, straight_on] {
            assert!(cut(Void::Polygon(corners.clone())), "{corners:?}");
        }
        // Not convex: an L, a bow tie, a five-pointed star, a line, two corners, none, and a
        // corner that is not a number.
        let star: Vec<P> = (0..5).map(|k| polar(3.0, PI / 2.0 + 4.0 * PI / 5.0 * f64::from(k))).collect();
        for corners in [
            vec![[-3.0, -3.0], [3.0, -3.0], [3.0, 0.0], [0.0, 0.0], [0.0, 3.0], [-3.0, 3.0]],
            vec![[-3.0, -3.0], [3.0, 3.0], [3.0, -3.0], [-3.0, 3.0]],
            star,
            vec![[-3.0, 0.0], [0.0, 0.0], [3.0, 0.0]],
            vec![[-3.0, -3.0], [3.0, -3.0]],
            vec![],
            vec![[-3.0, -3.0], [3.0, -3.0], [f64::NAN, 3.0]],
        ] {
            assert!(!cut(Void::Polygon(corners.clone())), "{corners:?}");
        }
    }

    #[test]
    fn the_layers_stack_on_the_layer_grid() {
        let void = Void::Circle { c: [0.0, 0.0], r: 3.0 };
        for (top, lh) in [(3.05, 0.2), (3.0, 0.2), (0.6, 0.2), (1.1, 0.1), (0.0, 0.2), (12.345, 0.3)] {
            let layers = hanging_hole([0.0, 0.0], 1.7, &void, top, lh);
            let first = layers[0].z.0;
            assert!(first >= top - 1e-9 && first < top + lh - 1e-9, "{top}: {first}");
            assert_eq!(first, snap_up(top, lh));
            assert_eq!(sacrificial(top, lh), layers[0].z);
            for (k, layer) in layers.iter().enumerate() {
                let (z0, z1) = layer.z;
                assert!((z1 - z0 - lh).abs() < 1e-12);
                for z in [z0, z1] {
                    assert!((z / lh - (z / lh).round()).abs() < 1e-9, "{z} is off the grid");
                }
                if k > 0 {
                    assert_eq!(layers[k - 1].z.1, z0);
                }
            }
        }
        assert!((snap_up(3.05, 0.2) - 3.2).abs() < 1e-12);
        assert!((snap_up(3.0, 0.2) - 3.0).abs() < 1e-12);
        assert!((snap_up(0.6, 0.2) - 0.6).abs() < 1e-12);
        assert!((snap_up(1.1, 0.1) - 1.1).abs() < 1e-12);
        assert!((snap_up(0.61, 0.2) - 0.8).abs() < 1e-12);
        assert_eq!(snap_up(1.234, 0.0), 1.234);
    }

    #[test]
    fn a_z_within_a_nanometre_above_a_boundary_is_on_it() {
        // Half a nanometre above 0.6, or 0.9 of one, is on it; two nanometres above is not.
        assert_eq!(snap_up(0.6000000005, 0.2), 0.6);
        assert_eq!(snap_up(0.6 + 0.9e-6, 0.2), 0.6);
        assert_eq!(snap_up(0.6 + 2e-6, 0.2), 0.8);
        assert_eq!(snap_up(0.6 - 1e-7, 0.2), 0.6);
        // The same nanometre whatever the layer.
        assert_eq!(snap_up(12.6 + 5e-7, 0.3), 12.6);
        assert_eq!(snap_up(0.1 + 5e-7, 0.05), 0.1);
        assert_eq!(sacrificial(3.0000004, 0.2), (3.0, 3.2));
        let layers = hanging_hole([0.0, 0.0], 1.7, &Void::Circle { c: [0.0, 0.0], r: 3.0 }, 0.6000000005, 0.2);
        assert_eq!(layers[0].z, (0.6, 0.8));
    }

    #[test]
    fn the_small_rules() {
        // A blind hole facing the bed ends in a cone as high as its radius.
        assert_eq!(end_cone_height(1.7), 1.7);
        // A countersink on the bed prints up to twice the overhang limit.
        assert!(countersink_prints(90.0, 45.0));
        assert!(countersink_prints(82.0, 45.0));
        assert!(!countersink_prints(100.0, 45.0));
        assert!(countersink_prints(96.0, 48.0));
        // One that doesn't falls back to twice the limit, but never wider than a countersunk
        // head's 90°: the P2S's 46.4° limit gives 90°, not 92.8°.
        assert_eq!(countersink_fallback(45.0), 90.0);
        assert_eq!(countersink_fallback(46.4), 90.0);
        assert_eq!(countersink_fallback(crate::settings::Printer::default().overhang), 90.0);
        assert_eq!(countersink_fallback(40.0), 80.0);
        // A 0.4 mm chamfer at 45° is 0.4 mm deep.
        assert_eq!(chamfer_depth(0.4), 0.4);
    }

    #[test]
    fn a_print_face_is_marked_deep_in_its_flat_face_or_not_at_all() {
        // A 12 mm hex's foot, drawn in by a 0.4 mm chamfer (its corners on ±X), round a mouth of
        // 5.475 mm: midway between the mouth and the foot's flats lies in the mouth, but towards
        // a corner the ring is 0.46 mm deep.
        let corner = (12.0 - 0.8) / 3f64.sqrt();
        let hex: Vec<P> = (0..6).map(|k| crate::outline::polar(corner, PI / 3.0 * f64::from(k))).collect();
        let foot = [polygon(&hex), Piece::Circle { c: [0.0, 0.0], r: 5.475 }];
        assert!(crate::outline::clearance(&foot, [(6.0 - 0.4 + 5.075) / 2.0, 0.0]) < 0.0);
        let (p, depth) = print_point(&foot, [0.0, 0.0], [corner, 0.0]).unwrap();
        let best = (5.6 - 5.475 * 3f64.sqrt() / 2.0) / (1.0 + 3f64.sqrt() / 2.0);
        assert!((depth - best).abs() < 1e-3 && (p[0] - (5.475 + best)).abs() < 2e-3 && p[1] == 0.0, "{p:?} {depth}");
        assert!((crate::outline::clearance(&foot, p) - depth).abs() < 1e-12);
        // A mouth that leaves less than the margin leaves no print face.
        assert!(print_point(&[polygon(&hex), Piece::Circle { c: [0.0, 0.0], r: 6.1 }], [0.0, 0.0], [corner, 0.0]).is_none());
        // Along any segment, either way round.
        let plate = [polygon(&[[0.0, 0.0], [20.0, 0.0], [20.0, 4.0], [0.0, 4.0]])];
        let (p, depth) = print_point(&plate, [20.0, 2.0], [0.0, 2.0]).unwrap();
        assert!((depth - 2.0).abs() < 1e-3 && p[0] > 2.0 - 1e-3 && p[0] < 18.0 + 1e-3, "{p:?}");
    }
}
