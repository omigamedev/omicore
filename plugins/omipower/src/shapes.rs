//! The 2-D outlines OmiPower's parts are drawn from: rectangles, rounded or not, slots, circles,
//! the cradle a cell or a motor lies in, and teardrops for holes whose axis lies flat. Pure
//! geometry; sizes in mm, drawn after hole compensation.

use crate::kit::{tearslot, Tip};
use crate::outline::{deepest, loops, moved, polygon, Move, Outline, Piece, P};

/// A rectangle from corner `a` to corner `b`.
pub fn rect(a: P, b: P) -> Piece {
    let (x0, x1) = (a[0].min(b[0]), a[0].max(b[0]));
    let (y0, y1) = (a[1].min(b[1]), a[1].max(b[1]));
    polygon(&[[x0, y0], [x1, y0], [x1, y1], [x0, y1]])
}

/// A rectangle centred on `c`, `size` across.
pub fn centred(c: P, size: [f64; 2]) -> Piece {
    rect([c[0] - size[0] / 2.0, c[1] - size[1] / 2.0], [c[0] + size[0] / 2.0, c[1] + size[1] / 2.0])
}

/// A rectangle from `a` to `b` with its corners rounded to radius `r` (none when `r` is 0): four
/// lines and four arcs, counter-clockwise, so its edges are one tangent chain.
pub fn rounded(a: P, b: P, r: f64) -> Outline {
    let (x0, x1) = (a[0].min(b[0]), a[0].max(b[0]));
    let (y0, y1) = (a[1].min(b[1]), a[1].max(b[1]));
    let r = r.min((x1 - x0) / 2.0).min((y1 - y0) / 2.0);
    if r < 1e-6 {
        return vec![rect(a, b)];
    }
    vec![
        Piece::Line(vec![[x0 + r, y0], [x1 - r, y0]]),
        Piece::Arc { c: [x1 - r, y0 + r], a: [x1 - r, y0], b: [x1, y0 + r] },
        Piece::Line(vec![[x1, y0 + r], [x1, y1 - r]]),
        Piece::Arc { c: [x1 - r, y1 - r], a: [x1, y1 - r], b: [x1 - r, y1] },
        Piece::Line(vec![[x1 - r, y1], [x0 + r, y1]]),
        Piece::Arc { c: [x0 + r, y1 - r], a: [x0 + r, y1], b: [x0, y1 - r] },
        Piece::Line(vec![[x0, y1 - r], [x0, y0 + r]]),
        Piece::Arc { c: [x0 + r, y0 + r], a: [x0, y0 + r], b: [x0 + r, y0] },
    ]
}

pub fn circle(c: P, r: f64) -> Piece {
    Piece::Circle { c, r }
}

/// A slot of radius `r` from `c` reaching `length` along +X: a circle when `length` is 0. Seen from
/// above, a hole a part slides along.
pub fn slot(c: P, r: f64, length: f64) -> Outline {
    if length < 1e-6 {
        return vec![circle(c, r)];
    }
    let (x0, x1, y) = (c[0], c[0] + length, c[1]);
    vec![
        Piece::Line(vec![[x0, y - r], [x1, y - r]]),
        Piece::Arc { c: [x1, y], a: [x1, y - r], b: [x1, y + r] },
        Piece::Line(vec![[x1, y + r], [x0, y + r]]),
        Piece::Arc { c: [x0, y], a: [x0, y + r], b: [x0, y - r] },
    ]
}

/// The cradle a round body lies in, seen end on (x across, y up): a circle of radius `r` about `c`
/// that opens into a slot rising through `top`. The slot's sides start `lip` degrees above the
/// circle's equator, so the walls wrap that far over the body and hold it; 0 leaves them straight.
/// Their overhang from vertical is `lip`.
pub fn cradle(c: P, r: f64, lip: f64, top: f64) -> Outline {
    let a = lip.to_radians();
    let (dx, dy) = (r * a.cos(), r * a.sin());
    let (left, right) = ([c[0] - dx, c[1] + dy], [c[0] + dx, c[1] + dy]);
    let top = top.max(c[1] + dy + 0.1);
    vec![Piece::Line(vec![right, [right[0], top], [left[0], top], left]), Piece::Arc { c, a: left, b: right }]
}

/// A hole whose axis lies flat, seen end on: a teardrop of radius `r` about `c`, its point up
/// (+y, the print direction), pointed so that it bridges nothing, and reaching `length` along +x
/// as a slot. omicore's kit draws it.
pub fn teardrop(c: P, r: f64, length: f64) -> Outline {
    moved(&tearslot(r, length, Tip::Pointed, 0.0), Move::at(0.0, [c[0] + length / 2.0, c[1]]))
}

/// How far a [`teardrop`] of radius `r` rises above its centre.
pub fn teardrop_top(r: f64) -> f64 {
    crate::kit::teardrop_top(r, Tip::Pointed, 0.0)
}

/// A gable: a rectangle from `a` to `b` whose top is a 45° roof, so that an opening through an
/// upright wall needs no bridge. Its ridge is half its width above `b`'s height.
pub fn gable(a: P, b: P) -> Piece {
    let (x0, x1) = (a[0].min(b[0]), a[0].max(b[0]));
    let (y0, y1) = (a[1].min(b[1]), a[1].max(b[1]));
    let mid = (x0 + x1) / 2.0;
    polygon(&[[x0, y0], [x1, y0], [x1, y1], [mid, y1 + (x1 - x0) / 2.0], [x0, y1]])
}

/// A right triangle from its corner `c`, its legs `a` along +x (or −x when negative) and `b` along
/// +y: a 45° gusset seen side on when they are equal.
pub fn triangle(c: P, a: f64, b: f64) -> Piece {
    polygon(&[c, [c[0] + a, c[1]], [c[0], c[1] + b]])
}

/// How far apart the regions two outlines bound lie at their nearest: the wall a part keeps between
/// two holes cut through it. 0 when they touch, less when they overlap. Each outline's corners, and
/// points every 0.01 rad along its arcs, are measured against the other's edges as they are: exact
/// between straight edges, and near an arc within a micrometre, the distance being at its least
/// there.
pub fn gap(a: &[Piece], b: &[Piece]) -> f64 {
    let one_way = |from: &[Piece], to: &[Piece]| {
        let points: Vec<P> = loops(from, 0.01).into_iter().flatten().collect();
        // The point of one deepest in the other, or nearest it from outside.
        deepest(to, &points).map_or(f64::INFINITY, |(_, depth)| -depth)
    };
    one_way(a, b).min(one_way(b, a))
}

/// The outline's pieces mirrored in the line x = `x`: a part's other end.
pub fn mirror_x(pieces: &[Piece], x: f64) -> Outline {
    let flip = |p: &P| [2.0 * x - p[0], p[1]];
    pieces
        .iter()
        .map(|piece| match piece {
            Piece::Line(v) => Piece::Line(v.iter().map(flip).collect()),
            Piece::Fit(v) => Piece::Fit(v.iter().map(flip).collect()),
            // A mirror turns counter-clockwise into clockwise; swapping the ends turns it back.
            Piece::Arc { c, a, b } => Piece::Arc { c: flip(c), a: flip(b), b: flip(a) },
            Piece::Circle { c, r } => Piece::Circle { c: flip(c), r: *r },
            Piece::Closed(v) => Piece::Closed(v.iter().map(flip).collect()),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outline::{enclosed_area, loops};
    use std::f64::consts::PI;

    #[test]
    fn outlines_enclose_what_they_should() {
        assert!((enclosed_area(&[rect([0.0, 0.0], [4.0, 2.0])], 0.01) - 8.0).abs() < 1e-9);
        let r = rounded([-10.0, -5.0], [10.0, 5.0], 2.0);
        assert_eq!(loops(&r, 0.01).len(), 1);
        assert!((enclosed_area(&r, 0.0005) - (200.0 - (4.0 - PI) * 4.0)).abs() < 1e-4);
        let s = slot([1.0, 2.0], 1.5, 4.0);
        assert!((enclosed_area(&s, 0.0005) - (PI * 2.25 + 4.0 * 3.0)).abs() < 1e-4);
        assert_eq!(slot([0.0, 0.0], 1.0, 0.0), vec![circle([0.0, 0.0], 1.0)]);
        // A gable 4 wide and 2 high has a roof 2 high: 8 + 4.
        assert!((enclosed_area(&[gable([0.0, 0.0], [4.0, 2.0])], 0.01) - 12.0).abs() < 1e-9);
        assert!((enclosed_area(&[triangle([0.0, 0.0], -3.0, 3.0)], 0.01) - 4.5).abs() < 1e-9);
    }

    #[test]
    fn a_cradle_wraps_its_lips_over_the_body() {
        let (r, lip) = (7.5, 20.0);
        let c = cradle([0.0, 10.0], r, lip, 30.0);
        assert_eq!(loops(&c, 0.01).len(), 1);
        // Its opening is 2 r cos(lip) wide, narrower than the body.
        let Piece::Line(side) = &c[0] else { panic!() };
        let width = side[0][0] - side[3][0];
        assert!((width - 2.0 * r * lip.to_radians().cos()).abs() < 1e-12 && width < 2.0 * r);
        // The circle below the lips, and the slot above them.
        let a = lip.to_radians();
        let arc = r * r * (PI + 2.0 * a) / 2.0 + r * a.cos() * r * a.sin();
        let want = arc + width * (30.0 - 10.0 - r * a.sin());
        assert!((enclosed_area(&c, 0.0002) - want).abs() < 1e-3, "{} against {want}", enclosed_area(&c, 0.0002));
        // Straight walls without lips: the opening is the diameter.
        let Piece::Line(side) = &cradle([0.0, 0.0], r, 0.0, 9.0)[0] else { panic!() };
        assert!((side[0][0] - side[3][0] - 2.0 * r).abs() < 1e-12);
    }

    #[test]
    fn a_flat_hole_is_a_pointed_teardrop() {
        let t = teardrop([3.0, 4.0], 1.0, 0.0);
        let top = loops(&t, 0.01)[0].iter().map(|p| p[1]).fold(f64::MIN, f64::max);
        assert!((top - (4.0 + 2f64.sqrt())).abs() < 1e-9 && (teardrop_top(1.0) - 2f64.sqrt()).abs() < 1e-12);
        // As a slot it reaches `length` along +x from its centre.
        let s = teardrop([0.0, 0.0], 1.0, 3.0);
        let xs: Vec<f64> = loops(&s, 0.01)[0].iter().map(|p| p[0]).collect();
        // (Sampled along its arcs, so to a micrometre.)
        assert!((xs.iter().fold(f64::MIN, |a, &b| a.max(b)) - 4.0).abs() < 1e-3);
        assert!((xs.iter().fold(f64::MAX, |a, &b| a.min(b)) + 1.0).abs() < 1e-3);
    }

    #[test]
    fn the_gap_between_two_holes_is_the_wall_left_between_them() {
        let near = |a: f64, b: f64| (a - b).abs() < 0.02;
        // Two circles 10 apart, radii 3 and 2: 5 of wall; one inside the other overlaps.
        assert!(near(gap(&[circle([0.0, 0.0], 3.0)], &[circle([10.0, 0.0], 2.0)]), 5.0));
        assert!(gap(&[circle([0.0, 0.0], 3.0)], &[circle([0.5, 0.0], 1.0)]) < 0.0);
        // Two slots side by side, 6 apart, radius 1.5: 3 of wall, however long they are.
        assert!(near(gap(&slot([0.0, 0.0], 1.5, 4.0), &slot([0.0, 6.0], 1.5, 4.0)), 3.0));
        // In line, 10 apart: a slot 4 long leaves 10 − 4 − 3.
        assert!(near(gap(&slot([0.0, 0.0], 1.5, 4.0), &slot([10.0, 0.0], 1.5, 4.0)), 3.0));
        assert!(gap(&slot([0.0, 0.0], 1.5, 8.0), &slot([10.0, 0.0], 1.5, 8.0)) < 0.0);
        // Between straight edges it is exact: two squares 1 apart, corner to edge.
        let (a, b) = ([rect([0.0, 0.0], [2.0, 2.0])], [rect([3.0, 1.0], [5.0, 3.0])]);
        assert!((gap(&a, &b) - 1.0).abs() < 1e-9 && (gap(&b, &a) - 1.0).abs() < 1e-9);
        // A teardrop's point above a circle.
        let point = teardrop([0.0, 0.0], 2.0, 0.0);
        assert!(near(gap(&point, &[circle([0.0, 6.0], 1.0)]), 5.0 - 2.0 * 2f64.sqrt()));
    }

    #[test]
    fn a_mirrored_outline_keeps_its_arcs_counter_clockwise() {
        let r = rounded([0.0, 0.0], [4.0, 2.0], 0.5);
        let m = mirror_x(&r, 5.0);
        assert!((enclosed_area(&m, 0.0005) - enclosed_area(&r, 0.0005)).abs() < 1e-9);
        let xs: Vec<f64> = loops(&m, 0.01)[0].iter().map(|p| p[0]).collect();
        assert!((xs.iter().fold(f64::MAX, |a, &b| a.min(b)) - 6.0).abs() < 1e-9);
    }
}
