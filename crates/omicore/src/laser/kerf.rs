//! Kerf compensation, and outlines moved square to themselves: a gasket grown past its face, a
//! slot widened by its play. Pure geometry, no host calls; lengths in mm.
//!
//! The laser burns a band a kerf wide along its path, so the path runs half a kerf outside every
//! outline and half a kerf inside every hole, and the cut edge lands on the drawing: the part's
//! material grows by half the kerf all round ([`grow`]). Lines move square to themselves; arcs and
//! circles keep their centre and change radius. Where two moved pieces part, at a corner that
//! sticks out, lines meeting at 90° or less are carried on to their mitre and anything else is
//! joined by an arc about the corner, so the corner of the part stays sharp; where they cross, at a
//! corner that goes in, both are cut back to where they meet. A feature narrower than the
//! distance moved (a notch thinner than a kerf, a hole smaller than one) can't be grown: [`grow`]
//! refuses it, naming it.

use crate::outline::{Outline, Piece, P};
use std::f64::consts::{PI, TAU};

/// Points closer than this are one point (mm).
const SAME: f64 = 1e-6;

/// One piece of a closed loop, in the loop's direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    Line(P, P),
    /// An arc about `c` of radius `r` from `a` to `b`, counter-clockwise when `ccw`.
    Arc { c: P, r: f64, a: P, b: P, ccw: bool },
}

/// A closed loop: a whole circle, or segments end to end.
#[derive(Clone, Debug, PartialEq)]
pub enum Loop {
    Circle { c: P, r: f64 },
    Path(Vec<Seg>),
}

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}

fn add(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1]]
}

fn mul(a: P, k: f64) -> P {
    [a[0] * k, a[1] * k]
}

fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn cross(a: P, b: P) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn len(a: P) -> f64 {
    a[0].hypot(a[1])
}

fn dist(a: P, b: P) -> f64 {
    len(sub(a, b))
}

fn unit(a: P) -> P {
    let l = len(a);
    if l > 0.0 {
        mul(a, 1.0 / l)
    } else {
        [0.0, 0.0]
    }
}

/// The right-hand normal of a direction: a quarter turn clockwise.
fn right(d: P) -> P {
    [d[1], -d[0]]
}

fn angle(c: P, p: P) -> f64 {
    (p[1] - c[1]).atan2(p[0] - c[0])
}

impl Seg {
    pub fn start(&self) -> P {
        match *self {
            Seg::Line(a, _) => a,
            Seg::Arc { a, .. } => a,
        }
    }

    pub fn end(&self) -> P {
        match *self {
            Seg::Line(_, b) => b,
            Seg::Arc { b, .. } => b,
        }
    }

    /// The same piece run the other way.
    pub fn reversed(&self) -> Seg {
        match *self {
            Seg::Line(a, b) => Seg::Line(b, a),
            Seg::Arc { c, r, a, b, ccw } => Seg::Arc { c, r, a: b, b: a, ccw: !ccw },
        }
    }

    /// How far an arc turns, in (0, 2π].
    fn sweep(&self) -> f64 {
        match *self {
            Seg::Line(..) => 0.0,
            Seg::Arc { c, a, b, ccw, .. } => {
                let s = if ccw { angle(c, b) - angle(c, a) } else { angle(c, a) - angle(c, b) };
                let s = s.rem_euclid(TAU);
                if s < 1e-12 {
                    TAU
                } else {
                    s
                }
            }
        }
    }

    /// The direction it leaves its start in, and the one it reaches its end in.
    fn tangents(&self) -> (P, P) {
        match *self {
            Seg::Line(a, b) => {
                let d = unit(sub(b, a));
                (d, d)
            }
            Seg::Arc { c, a, b, ccw, .. } => {
                // Counter-clockwise, the tangent is the radius turned a quarter left.
                let t = |p: P| {
                    let r = unit(sub(p, c));
                    if ccw {
                        [-r[1], r[0]]
                    } else {
                        [r[1], -r[0]]
                    }
                };
                (t(a), t(b))
            }
        }
    }

    /// Points along it, its start included and its end left out, arcs in steps of at most 5°.
    fn samples(&self, out: &mut Vec<P>) {
        match *self {
            Seg::Line(a, _) => out.push(a),
            Seg::Arc { c, r, a, ccw, .. } => {
                let sweep = self.sweep();
                let n = ((sweep / 5f64.to_radians()).ceil() as usize).max(1);
                let a0 = angle(c, a);
                let sign = if ccw { 1.0 } else { -1.0 };
                for k in 0..n {
                    let t = a0 + sign * sweep * k as f64 / n as f64;
                    out.push(if k == 0 { a } else { [c[0] + r * t.cos(), c[1] + r * t.sin()] });
                }
            }
        }
    }
}

impl Loop {
    /// Its points, arcs in steps of at most 5°, the first not repeated.
    pub fn polygon(&self) -> Vec<P> {
        match self {
            Loop::Circle { c, r } => (0..72).map(|k| [c[0] + r * (k as f64 * TAU / 72.0).cos(), c[1] + r * (k as f64 * TAU / 72.0).sin()]).collect(),
            Loop::Path(segs) => {
                let mut out = Vec::new();
                for s in segs {
                    s.samples(&mut out);
                }
                out
            }
        }
    }

    /// Its area, positive when it runs counter-clockwise; a circle's is positive.
    pub fn area(&self) -> f64 {
        match self {
            Loop::Circle { r, .. } => PI * r * r,
            Loop::Path(_) => crate::outline::area(&self.polygon()),
        }
    }

    /// The same loop run the other way. A circle has no direction.
    pub fn reversed(&self) -> Loop {
        match self {
            Loop::Circle { .. } => self.clone(),
            Loop::Path(segs) => Loop::Path(segs.iter().rev().map(Seg::reversed).collect()),
        }
    }

    /// A point inside the loop, near its edge: for telling which loops hold which.
    fn inner_point(&self) -> P {
        match self {
            // Just inside its edge, not its centre: a ring's centre lies in its hole, and a round
            // hole's centre may hold an island. Along +x, where its polygon has a corner.
            Loop::Circle { c, r } => [c[0] + r - (r / 2.0).min(1e-4), c[1]],
            Loop::Path(segs) => {
                // Just inside the middle of its longest piece: on its left when the loop runs
                // counter-clockwise, on its right when it runs clockwise.
                let length = |s: &Seg| match *s {
                    Seg::Line(a, b) => dist(a, b),
                    Seg::Arc { r, .. } => r * s.sweep(),
                };
                let Some(s) = segs.iter().max_by(|a, b| length(a).total_cmp(&length(b))).copied() else { return [0.0; 2] };
                let (mid, dir) = match s {
                    Seg::Line(a, b) => (mul(add(a, b), 0.5), unit(sub(b, a))),
                    Seg::Arc { c, r, a, ccw, .. } => {
                        let m = angle(c, a) + if ccw { s.sweep() / 2.0 } else { -s.sweep() / 2.0 };
                        let tangent = if ccw { [-m.sin(), m.cos()] } else { [m.sin(), -m.cos()] };
                        ([c[0] + r * m.cos(), c[1] + r * m.sin()], tangent)
                    }
                };
                let left = [-dir[1], dir[0]];
                let side = if self.area() > 0.0 { 1.0 } else { -1.0 };
                add(mid, mul(left, side * 1e-4))
            }
        }
    }
}

/// Whether `p` lies inside `poly` (even-odd).
fn inside(poly: &[P], p: P) -> bool {
    let mut odd = false;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
            odd = !odd;
        }
    }
    odd
}

/// The closed loops an outline's pieces make, joined end to end whichever way each runs: lines
/// and arcs as they are, smooth curves as runs of short lines (0.1 mm and finer than 1° a step).
/// Refuses pieces that don't close.
pub fn loops(pieces: &[Piece]) -> Result<Vec<Loop>, String> {
    let mut out = Vec::new();
    let mut open: Vec<Vec<Seg>> = Vec::new();
    for piece in pieces {
        match piece {
            Piece::Circle { c, r } => {
                if *r > 0.0 {
                    out.push(Loop::Circle { c: *c, r: *r });
                }
            }
            Piece::Closed(_) => {
                let pts = piece.sample(1f64.to_radians());
                let segs: Vec<Seg> = (0..pts.len()).map(|i| Seg::Line(pts[i], pts[(i + 1) % pts.len()])).filter(|s| dist(s.start(), s.end()) > SAME).collect();
                if segs.len() >= 3 {
                    out.push(Loop::Path(segs));
                }
            }
            Piece::Line(pts) | Piece::Fit(pts) => {
                let pts = if matches!(piece, Piece::Fit(_)) { piece.sample(1f64.to_radians()) } else { pts.clone() };
                let segs: Vec<Seg> = pts.windows(2).map(|w| Seg::Line(w[0], w[1])).filter(|s| dist(s.start(), s.end()) > SAME).collect();
                if !segs.is_empty() {
                    open.push(segs);
                }
            }
            Piece::Arc { c, a, b } => {
                if dist(*a, *b) > SAME {
                    open.push(vec![Seg::Arc { c: *c, r: dist(*a, *c), a: *a, b: *b, ccw: true }]);
                }
            }
        }
    }
    // Join the runs end to end into loops.
    while let Some(mut chain) = open.pop() {
        loop {
            let (head, tail) = (chain[0].start(), chain[chain.len() - 1].end());
            if chain.len() > 1 && dist(head, tail) <= 1e-5 {
                break;
            }
            let Some(k) = open.iter().position(|r| {
                let (s, e) = (r[0].start(), r[r.len() - 1].end());
                dist(s, tail) <= 1e-5 || dist(e, tail) <= 1e-5 || dist(e, head) <= 1e-5 || dist(s, head) <= 1e-5
            }) else {
                if chain.len() == 1 && dist(head, tail) <= 1e-5 {
                    break;
                }
                return Err(format!("an outline does not close: it ends at ({:.3}, {:.3})", tail[0], tail[1]));
            };
            let run = open.remove(k);
            let (s, e) = (run[0].start(), run[run.len() - 1].end());
            if dist(s, tail) <= 1e-5 {
                chain.extend(run);
            } else if dist(e, tail) <= 1e-5 {
                chain.extend(run.iter().rev().map(Seg::reversed));
            } else if dist(e, head) <= 1e-5 {
                let mut joined = run;
                joined.extend(chain);
                chain = joined;
            } else {
                let mut joined: Vec<Seg> = run.iter().rev().map(Seg::reversed).collect();
                joined.extend(chain);
                chain = joined;
            }
        }
        // Close it exactly.
        let first = chain[0].start();
        if let Some(last) = chain.last_mut() {
            match last {
                Seg::Line(_, b) => *b = first,
                Seg::Arc { b, .. } => *b = first,
            }
        }
        out.push(Loop::Path(chain));
    }
    Ok(out)
}

/// The loops of an outline, each run with the material on its left: an outline counter-clockwise,
/// a hole in it clockwise, an island in the hole counter-clockwise again (the even-odd rule, as a
/// sketch's profiles hold material). Each with whether it is a hole.
pub fn oriented(pieces: &[Piece]) -> Result<Vec<(Loop, bool)>, String> {
    let all = loops(pieces)?;
    let polys: Vec<Vec<P>> = all.iter().map(Loop::polygon).collect();
    let mut out = Vec::new();
    for (i, l) in all.iter().enumerate() {
        let p = l.inner_point();
        let depth = polys.iter().enumerate().filter(|(j, poly)| *j != i && inside(poly, p)).count();
        let hole = depth % 2 == 1;
        let ccw = l.area() > 0.0 || matches!(l, Loop::Circle { .. });
        let l = if ccw == hole { l.reversed() } else { l.clone() };
        out.push((l, hole));
    }
    Ok(out)
}

/// A circle's or an arc's radius moved by `d` to the right of its direction: out from a
/// counter-clockwise one, in towards a clockwise one's centre.
fn moved_radius(r: f64, ccw: bool, d: f64) -> f64 {
    if ccw {
        r + d
    } else {
        r - d
    }
}

/// The piece moved `d` to its right.
fn shifted(s: &Seg, d: f64) -> Result<Seg, String> {
    match *s {
        Seg::Line(a, b) => {
            let n = mul(right(unit(sub(b, a))), d);
            Ok(Seg::Line(add(a, n), add(b, n)))
        }
        Seg::Arc { c, r, a, b, ccw } => {
            let r2 = moved_radius(r, ccw, d);
            if r2 <= SAME {
                return Err(format!("a round of radius {r:.3} at ({:.2}, {:.2}) is smaller than the {:.3} mm it must move", c[0], c[1], d.abs()));
            }
            let k = r2 / r;
            Ok(Seg::Arc { c, r: r2, a: add(c, mul(sub(a, c), k)), b: add(c, mul(sub(b, c), k)), ccw })
        }
    }
}

/// Where two pieces' circles or lines cross, nearest `near`.
fn meet(s: &Seg, t: &Seg, near: P) -> Option<P> {
    let pick = |cands: Vec<P>| cands.into_iter().min_by(|a, b| dist(*a, near).total_cmp(&dist(*b, near)));
    match (*s, *t) {
        (Seg::Line(a, b), Seg::Line(c, d)) => {
            let (u, v) = (sub(b, a), sub(d, c));
            let den = cross(u, v);
            if den.abs() < 1e-12 {
                return None;
            }
            let k = cross(sub(c, a), v) / den;
            Some(add(a, mul(u, k)))
        }
        (Seg::Line(a, b), Seg::Arc { c, r, .. }) | (Seg::Arc { c, r, .. }, Seg::Line(a, b)) => {
            let u = unit(sub(b, a));
            let f = sub(a, c);
            let bq = dot(f, u);
            let disc = bq * bq - (dot(f, f) - r * r);
            if disc < 0.0 {
                return None;
            }
            let s = disc.sqrt();
            pick(vec![add(a, mul(u, -bq - s)), add(a, mul(u, -bq + s))])
        }
        (Seg::Arc { c: c1, r: r1, .. }, Seg::Arc { c: c2, r: r2, .. }) => {
            let d = dist(c1, c2);
            if d < 1e-12 || d > r1 + r2 + 1e-9 || d < (r1 - r2).abs() - 1e-9 {
                return None;
            }
            let x = (d * d + r1 * r1 - r2 * r2) / (2.0 * d);
            let h = (r1 * r1 - x * x).max(0.0).sqrt();
            let e = unit(sub(c2, c1));
            let m = add(c1, mul(e, x));
            let n = [-e[1], e[0]];
            pick(vec![add(m, mul(n, h)), add(m, mul(n, -h))])
        }
    }
}

fn set_end(s: &mut Seg, p: P) {
    match s {
        Seg::Line(_, b) => *b = p,
        Seg::Arc { b, .. } => *b = p,
    }
}

fn set_start(s: &mut Seg, p: P) {
    match s {
        Seg::Line(a, _) => *a = p,
        Seg::Arc { a, .. } => *a = p,
    }
}

/// A loop moved `d` to the right of its direction: away from the material, with the material on
/// its left, for `d` > 0.
pub fn offset(l: &Loop, d: f64) -> Result<Loop, String> {
    if d.abs() < 1e-12 {
        return Ok(l.clone());
    }
    let segs = match l {
        Loop::Circle { c, r } => {
            // A circle runs counter-clockwise when it is an outline, clockwise as a hole; as a
            // `Loop::Circle` it carries no direction, so the caller says which by the sign of `d`.
            let r2 = r + d;
            if r2 <= SAME {
                return Err(format!("a hole {:.3} across at ({:.2}, {:.2}) is smaller than the {:.3} mm it must shrink by", 2.0 * r, c[0], c[1], -2.0 * d));
            }
            return Ok(Loop::Circle { c: *c, r: r2 });
        }
        Loop::Path(segs) => segs,
    };
    let n = segs.len();
    let mut moved: Vec<Seg> = segs.iter().map(|s| shifted(s, d)).collect::<Result<_, _>>()?;
    // The arc joining each piece to the next, when they part.
    let mut joins: Vec<Option<Seg>> = vec![None; n];
    for i in 0..n {
        let j = (i + 1) % n;
        let v = segs[i].end();
        let (_, t1) = segs[i].tangents();
        let (t2, _) = segs[j].tangents();
        let turn = cross(t1, t2);
        let straight = dot(t1, t2);
        let (p1, p2) = (moved[i].end(), moved[j].start());
        if dist(p1, p2) <= 1e-9 {
            continue;
        }
        // Moved to the right, they part where the path turns left (and the other way round).
        let parts = if turn.abs() < 1e-9 { straight < 0.0 } else { (turn > 0.0) == (d > 0.0) };
        if parts {
            let both_lines = matches!(segs[i], Seg::Line(..)) && matches!(segs[j], Seg::Line(..));
            // Lines at 90° or less carry on to their mitre: the corner stays a corner.
            if both_lines && straight >= -1e-9 {
                if let Some(m) = meet(&moved[i], &moved[j], v) {
                    set_end(&mut moved[i], m);
                    set_start(&mut moved[j], m);
                    continue;
                }
            }
            let ccw = (turn > 0.0) || (turn.abs() < 1e-9 && d > 0.0);
            joins[i] = Some(Seg::Arc { c: v, r: d.abs(), a: p1, b: p2, ccw });
        } else {
            // They cross: cut both back to where they meet.
            match meet(&moved[i], &moved[j], v) {
                Some(m) if dist(m, v) <= 10.0 * d.abs() + 1.0 => {
                    set_end(&mut moved[i], m);
                    set_start(&mut moved[j], m);
                }
                _ => return Err(format!("the outline can't move {:.3} mm at its corner at ({:.2}, {:.2})", d.abs(), v[0], v[1])),
            }
        }
    }
    // Every piece must still run the way it did: one cut back past its own length has vanished.
    for (s, m) in segs.iter().zip(&moved) {
        let ok = match (s, m) {
            (Seg::Line(a, b), Seg::Line(c, e)) => dot(sub(*b, *a), sub(*e, *c)) > 0.0 && dist(*c, *e) > 1e-7,
            (Seg::Arc { .. }, Seg::Arc { .. }) => {
                let (before, after) = (s.sweep(), m.sweep());
                after <= before + 1e-6 && after > 1e-9 || (before - TAU).abs() < 1e-9
            }
            _ => false,
        };
        if !ok {
            let at = s.start();
            return Err(format!("a feature at ({:.2}, {:.2}) is narrower than the {:.3} mm the outline moves", at[0], at[1], 2.0 * d.abs()));
        }
    }
    let mut out = Vec::with_capacity(2 * n);
    for i in 0..n {
        out.push(moved[i]);
        if let Some(j) = joins[i] {
            out.push(j);
        }
    }
    Ok(Loop::Path(out))
}

/// The outline as pieces again: runs of lines as one piece, arcs counter-clockwise, circles.
pub fn pieces(loops: &[Loop]) -> Outline {
    let mut out = Vec::new();
    for l in loops {
        match l {
            Loop::Circle { c, r } => out.push(Piece::Circle { c: *c, r: *r }),
            Loop::Path(segs) => {
                let mut run: Vec<P> = Vec::new();
                for s in segs {
                    match *s {
                        Seg::Line(a, b) => {
                            if run.is_empty() {
                                run.push(a);
                            }
                            run.push(b);
                        }
                        Seg::Arc { c, a, b, ccw, .. } => {
                            if run.len() > 1 {
                                out.push(Piece::Line(std::mem::take(&mut run)));
                            }
                            run.clear();
                            out.push(if ccw { Piece::Arc { c, a, b } } else { Piece::Arc { c, a: b, b: a } });
                        }
                    }
                }
                if run.len() > 1 {
                    out.push(Piece::Line(run));
                }
            }
        }
    }
    out
}

/// The outline with its material grown by `d` all round (shrunk for `d` < 0): every outline moved
/// out and every hole in. Half the kerf is what a laser part's outline grows by.
pub fn grow(pieces_in: &[Piece], d: f64) -> Result<Outline, String> {
    grow_each(pieces_in, d, d)
}

/// The outline with its outer edges moved out by `outer` and its holes in by `holes`: a gasket's
/// outline past its face, its holes only by the kerf.
pub fn grow_each(pieces_in: &[Piece], outer: f64, holes: f64) -> Result<Outline, String> {
    let mut out = Vec::new();
    for (l, hole) in oriented(pieces_in)? {
        let d = if hole { holes } else { outer };
        // A circle has no direction: an outline grows, a hole shrinks.
        let moved = match l {
            Loop::Circle { .. } => offset(&l, if hole { -d } else { d })?,
            _ => offset(&l, d)?,
        };
        out.push(moved);
    }
    Ok(pieces(&out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outline::{enclosed_area, polygon};

    fn area(o: &Outline) -> f64 {
        enclosed_area(o, 0.0005)
    }

    fn near(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn a_rectangle_grows_by_half_the_kerf_each_side_and_keeps_its_corners() {
        let r = vec![polygon(&[[0.0, 0.0], [40.0, 0.0], [40.0, 20.0], [0.0, 20.0]])];
        let g = grow(&r, 0.05).unwrap();
        assert!(near(area(&g), 40.1 * 20.1, 1e-9), "{}", area(&g));
        // Lines only: the corners are mitred, not rounded.
        assert!(g.iter().all(|p| matches!(p, Piece::Line(_))), "{g:?}");
        let pts: Vec<P> = g.iter().flat_map(|p| p.sample(0.1)).collect();
        assert!(pts.iter().any(|p| near(p[0], -0.05, 1e-12) && near(p[1], -0.05, 1e-12)));
        // Either way round.
        let back = vec![polygon(&[[0.0, 0.0], [0.0, 20.0], [40.0, 20.0], [40.0, 0.0]])];
        assert!(near(area(&grow(&back, 0.05).unwrap()), 40.1 * 20.1, 1e-9));
    }

    #[test]
    fn holes_shrink_and_circles_keep_their_centres() {
        let plate = vec![polygon(&[[0.0, 0.0], [40.0, 0.0], [40.0, 20.0], [0.0, 20.0]]), Piece::Circle { c: [10.0, 10.0], r: 1.7 }, polygon(&[[20.0, 5.0], [30.0, 5.0], [30.0, 15.0], [20.0, 15.0]])];
        let g = grow(&plate, 0.05).unwrap();
        let circle = g.iter().find_map(|p| if let Piece::Circle { c, r } = p { Some((*c, *r)) } else { None }).unwrap();
        assert_eq!(circle.0, [10.0, 10.0]);
        assert!(near(circle.1, 1.65, 1e-12));
        let want = 40.1 * 20.1 - PI * 1.65 * 1.65 - 9.9 * 9.9;
        assert!(near(area(&g), want, 1e-3), "{} against {want}", area(&g));
        // A hole smaller than the kerf can't shrink.
        assert!(grow(&[polygon(&[[0.0, 0.0], [9.0, 0.0], [9.0, 9.0], [0.0, 9.0]]), Piece::Circle { c: [4.0, 4.0], r: 0.04 }], 0.05).is_err());
    }

    #[test]
    fn a_rounded_rectangle_grows_by_the_steiner_formula() {
        // Corners of radius 3 grow to 3.05: area + perimeter · d + π d².
        let (w, h, r) = (60.0, 40.0, 3.0);
        let o = vec![
            Piece::Line(vec![[r, 0.0], [w - r, 0.0]]),
            Piece::Arc { c: [w - r, r], a: [w - r, 0.0], b: [w, r] },
            Piece::Line(vec![[w, r], [w, h - r]]),
            Piece::Arc { c: [w - r, h - r], a: [w, h - r], b: [w - r, h] },
            Piece::Line(vec![[w - r, h], [r, h]]),
            Piece::Arc { c: [r, h - r], a: [r, h], b: [0.0, h - r] },
            Piece::Line(vec![[0.0, h - r], [0.0, r]]),
            Piece::Arc { c: [r, r], a: [0.0, r], b: [r, 0.0] },
        ];
        let d = 0.05;
        let a0 = w * h - (4.0 - PI) * r * r;
        let perimeter = 2.0 * (w + h) - 8.0 * r + TAU * r;
        let g = grow(&o, d).unwrap();
        assert!(near(area(&g), a0 + perimeter * d + PI * d * d, 1e-4), "{}", area(&g));
        // Its arcs keep their centres and grow by d.
        for p in &g {
            if let Piece::Arc { c, a, .. } = p {
                assert!(near(dist(*c, *a), r + d, 1e-9));
            }
        }
    }

    #[test]
    fn an_inside_corner_is_cut_back_and_an_outside_one_mitred() {
        // An L: five corners out, one in. Grown by 1, its area is the L's plus its perimeter
        // (each side moved out by 1), plus a unit square at each corner out, less one at the
        // corner in.
        let l = vec![polygon(&[[0.0, 0.0], [20.0, 0.0], [20.0, 5.0], [5.0, 5.0], [5.0, 15.0], [0.0, 15.0]])];
        let a0 = 20.0 * 5.0 + 5.0 * 10.0;
        let perimeter = 20.0 + 5.0 + 15.0 + 10.0 + 5.0 + 15.0;
        let g = grow(&l, 1.0).unwrap();
        assert!(near(area(&g), a0 + perimeter + 5.0 - 1.0, 1e-9), "{}", area(&g));
        // Shrunk by 1 instead: the corners out cut back, the corner in mitred.
        let s = grow(&l, -1.0).unwrap();
        assert!(near(area(&s), a0 - perimeter + 5.0 - 1.0, 1e-9), "{}", area(&s));
    }

    #[test]
    fn a_sharp_corner_out_is_rounded_not_carried_to_a_far_mitre() {
        // A thin wedge: its tip turns by much more than 90°, so it takes an arc about the tip.
        let wedge = vec![polygon(&[[0.0, 0.0], [30.0, 0.0], [0.0, 3.0]])];
        let g = grow(&wedge, 0.5).unwrap();
        assert!(g.iter().filter(|p| matches!(p, Piece::Arc { .. })).count() >= 2, "{g:?}");
        let reach = g.iter().flat_map(|p| p.sample(0.01)).map(|p| p[0]).fold(f64::MIN, f64::max);
        assert!(near(reach, 30.5, 1e-4), "{reach}");
    }

    #[test]
    fn a_notch_narrower_than_twice_the_move_is_refused() {
        // A slot 0.4 wide into a plate: shrinking the material... growing the plate by 0.25 closes it.
        let o = vec![polygon(&[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [5.2, 10.0], [5.2, 4.0], [4.8, 4.0], [4.8, 10.0], [0.0, 10.0]])];
        assert!(grow(&o, 0.05).is_ok());
        let err = grow(&o, 0.25).unwrap_err();
        assert!(err.contains("narrower"), "{err}");
    }

    #[test]
    fn a_gasket_grows_past_its_face_and_its_holes_only_by_the_kerf() {
        let face = vec![polygon(&[[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [0.0, 20.0]]), Piece::Circle { c: [5.0, 5.0], r: 1.7 }];
        let g = grow_each(&face, 2.05, 0.05).unwrap();
        let want = 34.1 * 24.1 - PI * 1.65 * 1.65;
        assert!(near(area(&g), want, 1e-3), "{}", area(&g));
    }

    #[test]
    fn loops_join_pieces_whichever_way_they_run() {
        // A D: an arc and a line, the line drawn backwards.
        let d = vec![Piece::Arc { c: [0.0, 0.0], a: [5.0, 0.0], b: [-5.0, 0.0] }, Piece::Line(vec![[5.0, 0.0], [-5.0, 0.0]])];
        let l = loops(&d).unwrap();
        assert_eq!(l.len(), 1);
        // Its polygon, in steps of 5°, a little short of the half disc.
        assert!(near(l[0].area().abs(), PI * 12.5, 0.1));
        let g = grow(&d, 0.1).unwrap();
        assert!(near(area(&g), PI * 5.1 * 5.1 / 2.0 + 10.2 * 0.1 + 0.0, 0.05), "{}", area(&g));
        assert!(loops(&[Piece::Line(vec![[0.0, 0.0], [1.0, 0.0]])]).is_err());
        // A hole is a hole whichever way it is drawn; an island in it is material again.
        let nested = vec![polygon(&[[0.0, 0.0], [20.0, 0.0], [20.0, 20.0], [0.0, 20.0]]), polygon(&[[5.0, 5.0], [5.0, 15.0], [15.0, 15.0], [15.0, 5.0]]), polygon(&[[8.0, 8.0], [12.0, 8.0], [12.0, 12.0], [8.0, 12.0]])];
        let o = oriented(&nested).unwrap();
        assert_eq!(o.iter().map(|(_, h)| *h).collect::<Vec<_>>(), [false, true, false]);
        assert!(o[0].0.area() > 0.0 && o[1].0.area() < 0.0 && o[2].0.area() > 0.0);
    }

    #[test]
    fn a_ring_of_two_circles_grows_out_and_its_hole_shrinks() {
        // A washer: both circles share a centre, which lies in the hole, not in the material.
        let washer = vec![Piece::Circle { c: [0.0, 0.0], r: 10.0 }, Piece::Circle { c: [0.0, 0.0], r: 4.0 }];
        let o = oriented(&washer).unwrap();
        assert_eq!(o.iter().map(|(_, h)| *h).collect::<Vec<_>>(), [false, true]);
        let g = grow(&washer, 0.05).unwrap();
        let radii: Vec<f64> = g.iter().filter_map(|p| if let Piece::Circle { r, .. } = p { Some(*r) } else { None }).collect();
        assert!(near(radii[0], 10.05, 1e-12) && near(radii[1], 3.95, 1e-12), "{radii:?}");
        // A round hole in a square plate whose centre holds an island: the hole is still a hole.
        let plate = vec![
            polygon(&[[-20.0, -20.0], [20.0, -20.0], [20.0, 20.0], [-20.0, 20.0]]),
            Piece::Circle { c: [0.0, 0.0], r: 8.0 },
            polygon(&[[-3.0, -3.0], [3.0, -3.0], [3.0, 3.0], [-3.0, 3.0]]),
        ];
        let o = oriented(&plate).unwrap();
        // Each loop's hole flag by its area: the plate 1600, the round hole, the island 36.
        let mut flags: Vec<(i64, bool)> = o.iter().map(|(l, h)| (l.area().abs().round() as i64, *h)).collect();
        flags.sort();
        assert_eq!(flags, [(36, false), ((PI * 64.0).round() as i64, true), (1600, false)]);
    }
}
