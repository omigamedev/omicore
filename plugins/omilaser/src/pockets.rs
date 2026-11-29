//! An engraving jig's pockets (plan R3.4, omicore#50): the footprint of a printed part, seen from
//! the laser as it lies on the face it printed on, as the convex hull of its mesh's corners; the
//! pocket that hull grown by the clearance; and the grid of pockets with the jig round them, its
//! registration marks in the border. A convex pocket holds the part where it is, since every side
//! of the hull bears on it. Pure geometry, no host calls; lengths in mm.

use omicore::outline::{Outline, Piece, P};
use std::f64::consts::PI;

/// A corner whose sides turn less than this is carried on to its mitre rather than rounded: the
/// mitre then lies within a hundredth of the clearance of the arc.
const ROUND_FROM: f64 = 15.0 * PI / 180.0;

fn cross(o: P, a: P, b: P) -> f64 {
    (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
}

/// The convex hull of `points`, counter-clockwise, its first corner not repeated (Andrew's
/// monotone chain). Points on its sides are left out.
pub fn hull(points: &[P]) -> Vec<P> {
    let mut pts: Vec<P> = points.iter().copied().filter(|p| p[0].is_finite() && p[1].is_finite()).collect();
    pts.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    pts.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9);
    if pts.len() < 3 {
        return pts;
    }
    let mut lower: Vec<P> = Vec::new();
    for &p in &pts {
        while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], p) <= 1e-12 {
            lower.pop();
        }
        lower.push(p);
    }
    let mut upper: Vec<P> = Vec::new();
    for &p in pts.iter().rev() {
        while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], p) <= 1e-12 {
            upper.pop();
        }
        upper.push(p);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

/// A convex polygon with the corners left out that lie within `tol` of the line between their
/// neighbours: a round part's many short sides, read from its mesh, made fewer. The polygon only
/// shrinks, by at most `tol`.
pub fn simplify(poly: &[P], tol: f64) -> Vec<P> {
    let mut out = poly.to_vec();
    loop {
        let n = out.len();
        if n <= 3 {
            return out;
        }
        // The corner nearest the line between its neighbours goes first.
        let off = |i: usize| {
            let (a, p, b) = (out[(i + n - 1) % n], out[i], out[(i + 1) % n]);
            let len = (b[0] - a[0]).hypot(b[1] - a[1]);
            if len < 1e-12 {
                0.0
            } else {
                cross(a, b, p).abs() / len
            }
        };
        let (i, d) = (0..n).map(|i| (i, off(i))).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
        if d > tol {
            return out;
        }
        out.remove(i);
    }
}

/// The box round `points`: its lower left and upper right corners.
pub fn bounds(points: &[P]) -> (P, P) {
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for p in points {
        for k in 0..2 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    (lo, hi)
}

/// A convex counter-clockwise polygon grown by `d` ≥ 0 all round: each side moved out square to
/// itself, each corner rounded by an arc of radius `d` about it, or carried on to its mitre where
/// its sides turn less than 15°. With `d` 0, the polygon itself.
pub fn grown(poly: &[P], d: f64) -> Outline {
    grown_from(poly, d, ROUND_FROM)
}

/// As [`grown`], every corner carried on to its mitre: lines only, for a clearance so small that
/// the kerf, taken off a round of its radius, would leave none.
pub fn grown_mitred(poly: &[P], d: f64) -> Outline {
    grown_from(poly, d, f64::INFINITY)
}

/// [`grown`], its corners rounded from a turn of `round_from` radians on.
fn grown_from(poly: &[P], d: f64, round_from: f64) -> Outline {
    let n = poly.len();
    if n < 3 || d <= 0.0 {
        let mut pts = poly.to_vec();
        if let Some(&first) = poly.first() {
            pts.push(first);
        }
        return vec![Piece::Line(pts)];
    }
    // Each side's outward normal (a quarter turn clockwise of its direction).
    let normal = |i: usize| {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        [(b[1] - a[1]) / l, -(b[0] - a[0]) / l]
    };
    let mut out = Vec::new();
    let mut run: Vec<P> = Vec::new();
    // Where the side before corner i ends and the side after it starts, once moved; and whether
    // the corner is rounded.
    let corner = |i: usize| -> (P, P, bool) {
        let (n0, n1) = (normal((i + n - 1) % n), normal(i));
        let p = poly[i];
        let turn = (n0[0] * n1[1] - n0[1] * n1[0]).atan2(n0[0] * n1[0] + n0[1] * n1[1]);
        if turn.abs() < round_from {
            // The mitre: the corner moved out along the bisector, d / cos(turn / 2).
            let (bx, by) = (n0[0] + n1[0], n0[1] + n1[1]);
            let bl = bx.hypot(by);
            let k = d / (turn / 2.0).cos() / bl;
            let m = [p[0] + bx * k, p[1] + by * k];
            (m, m, false)
        } else {
            ([p[0] + n0[0] * d, p[1] + n0[1] * d], [p[0] + n1[0] * d, p[1] + n1[1] * d], true)
        }
    };
    let corners: Vec<(P, P, bool)> = (0..n).map(corner).collect();
    // Start at the first rounded corner, so each run of straight sides is one piece.
    let start = corners.iter().position(|c| c.2).unwrap_or(0);
    for k in 0..n {
        let i = (start + k) % n;
        let (end_before, start_after, round) = corners[i];
        if round {
            if !run.is_empty() {
                run.push(end_before);
                out.push(Piece::Line(std::mem::take(&mut run)));
            }
            out.push(Piece::Arc { c: poly[i], a: end_before, b: start_after });
        }
        // A mitre is where the side before ends and the side after starts, both at once.
        run.push(start_after);
    }
    // Close the last run on the first corner's start.
    let (end_before, _, round) = corners[start];
    if round {
        run.push(end_before);
    } else {
        run.push(corners[start].1);
    }
    if run.len() > 1 {
        out.push(Piece::Line(run));
    }
    out
}

/// The rectangle from `lo` to `hi`, its corners rounded to `r` (0: sharp), counter-clockwise.
pub fn rounded_rect(lo: P, hi: P, r: f64) -> Outline {
    let r = r.min((hi[0] - lo[0]) / 2.0).min((hi[1] - lo[1]) / 2.0).max(0.0);
    if r <= 0.0 {
        return vec![omicore::outline::polygon(&[lo, [hi[0], lo[1]], hi, [lo[0], hi[1]]])];
    }
    let (x0, y0, x1, y1) = (lo[0], lo[1], hi[0], hi[1]);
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

/// A jig's pockets, rows by columns, each `pocket` (its box) wide and tall, `spacing` apart, in a
/// plate with a `border` round them. The plate's lower left corner is the origin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    pub rows: u32,
    pub columns: u32,
    pub pocket: [f64; 2],
    pub spacing: f64,
    pub border: f64,
}

impl Grid {
    /// The plate's width and height.
    pub fn size(&self) -> [f64; 2] {
        let span = |n: u32, w: f64| f64::from(n) * w + f64::from(n.saturating_sub(1)) * self.spacing + 2.0 * self.border;
        [span(self.columns, self.pocket[0]), span(self.rows, self.pocket[1])]
    }

    /// The middle of the pocket in row `r` (0 the top one, row A) and column `c` (0 the left).
    pub fn centre(&self, r: u32, c: u32) -> P {
        let [_, h] = self.size();
        [
            self.border + self.pocket[0] / 2.0 + f64::from(c) * (self.pocket[0] + self.spacing),
            h - self.border - self.pocket[1] / 2.0 - f64::from(r) * (self.pocket[1] + self.spacing),
        ]
    }

    /// Every pocket, row by row from the top, left to right: its row, its column and its middle.
    pub fn pockets(&self) -> Vec<(u32, u32, P)> {
        (0..self.rows).flat_map(|r| (0..self.columns).map(move |c| (r, c))).map(|(r, c)| (r, c, self.centre(r, c))).collect()
    }

    /// Where the registration marks go: two crosshairs at opposite corners, bottom left and top
    /// right, or four camera marks, one at each corner, each in the middle of the border there.
    pub fn marks(&self, four: bool) -> Vec<P> {
        let [w, h] = self.size();
        let b = self.border / 2.0;
        if four {
            vec![[b, b], [w - b, b], [w - b, h - b], [b, h - b]]
        } else {
            vec![[b, b], [w - b, h - b]]
        }
    }
}

/// A pocket's name, as its serial is engraved: its row's letter and its column's number, `A1`.
pub fn serial(row: u32, column: u32) -> String {
    let letter = char::from(b'A' + (row % 26) as u8);
    format!("{letter}{}", column + 1)
}

/// A crosshair about `c`, its arms `arm` long each way: LightBurn's Print and Cut target, one
/// vertical and one horizontal line.
pub fn crosshair(c: P, arm: f64) -> Vec<Piece> {
    vec![Piece::Line(vec![[c[0] - arm, c[1]], [c[0] + arm, c[1]]]), Piece::Line(vec![[c[0], c[1] - arm], [c[0], c[1] + arm]])]
}

#[cfg(test)]
mod tests {
    use super::*;
    use omicore::outline::{area, clearance, enclosed_area, loops};

    #[test]
    fn the_hull_of_a_square_and_its_inside_is_the_square() {
        let mut pts = vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0], [5.0, 5.0], [2.0, 8.0], [5.0, 0.0]];
        pts.reverse();
        let h = hull(&pts);
        assert_eq!(h.len(), 4, "{h:?}");
        assert!((area(&h) - 100.0).abs() < 1e-12, "counter-clockwise");
        assert!(hull(&[[0.0, 0.0], [1.0, 1.0]]).len() == 2);
    }

    #[test]
    fn a_round_hull_loses_its_short_sides_within_the_tolerance() {
        let circle: Vec<P> = (0..256).map(|k| [10.0 * (k as f64 * 2.0 * PI / 256.0).cos(), 10.0 * (k as f64 * 2.0 * PI / 256.0).sin()]).collect();
        let h = hull(&circle);
        let s = simplify(&h, 0.01);
        // A circle of radius 10 takes 70 sides within 0.01 (each spans 2·acos(0.999)); taking
        // corners out one at a time leaves between that and twice as many.
        assert!(s.len() < 140 && s.len() >= 70, "{}", s.len());
        // Within 0.01 of the circle everywhere: the chords' sagitta.
        for w in s.windows(2) {
            let mid = [(w[0][0] + w[1][0]) / 2.0, (w[0][1] + w[1][1]) / 2.0];
            assert!(10.0 - mid[0].hypot(mid[1]) <= 0.0101, "{mid:?}");
        }
        // A square keeps its corners.
        assert_eq!(simplify(&[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]], 0.01).len(), 4);
    }

    #[test]
    fn a_pocket_is_its_hull_grown_by_the_clearance_all_round() {
        // A 20 × 10 rectangle: four quarter-circle corners, so the Steiner formula holds exactly.
        let r = [[0.0, 0.0], [20.0, 0.0], [20.0, 10.0], [0.0, 10.0]];
        let g = grown(&r, 0.5);
        assert_eq!(loops(&g, 0.01).len(), 1);
        let want = 200.0 + 60.0 * 0.5 + PI * 0.25;
        assert!((enclosed_area(&g, 0.0005) - want).abs() < 1e-3, "{}", enclosed_area(&g, 0.0005));
        assert_eq!(g.iter().filter(|p| matches!(p, Piece::Arc { .. })).count(), 4);
        // Every point of it lies the clearance outside the hull.
        for p in g.iter().flat_map(|p| p.sample(0.01)) {
            assert!((-clearance(&[omicore::outline::polygon(&r)], p) - 0.5).abs() < 1e-6, "{p:?}");
        }
        // A many-sided hull mitres its gentle corners: lines, and the clearance kept within 1 %.
        let round: Vec<P> = (0..40).map(|k| [8.0 * (k as f64 * 2.0 * PI / 40.0).cos(), 8.0 * (k as f64 * 2.0 * PI / 40.0).sin()]).collect();
        let g = grown(&round, 0.3);
        assert!(g.iter().all(|p| matches!(p, Piece::Line(_))));
        assert_eq!(loops(&g, 0.01).len(), 1);
        let poly = vec![omicore::outline::polygon(&round)];
        for p in g.iter().flat_map(|p| p.sample(0.01)) {
            let d = -clearance(&poly, p);
            assert!(d > 0.3 - 1e-9 && d < 0.3 * 1.01, "{d}");
        }
        // No clearance: the hull as it is.
        assert_eq!(loops(&grown(&r, 0.0), 0.01)[0].len(), 4);
    }

    #[test]
    fn a_grid_puts_row_a_at_the_top_and_its_marks_in_the_border() {
        let g = Grid { rows: 2, columns: 3, pocket: [30.0, 20.0], spacing: 5.0, border: 10.0 };
        assert_eq!(g.size(), [3.0 * 30.0 + 2.0 * 5.0 + 20.0, 2.0 * 20.0 + 5.0 + 20.0]);
        let p = g.pockets();
        assert_eq!(p.len(), 6);
        assert_eq!(p[0], (0, 0, [25.0, 65.0 - 10.0 - 10.0]));
        assert_eq!(p[5].2, [10.0 + 15.0 + 2.0 * 35.0, 10.0 + 10.0]);
        assert_eq!([serial(0, 0), serial(1, 2), serial(19, 19)], ["A1", "B3", "T20"]);
        assert_eq!(g.marks(false), vec![[5.0, 5.0], [115.0, 60.0]]);
        assert_eq!(g.marks(true).len(), 4);
        assert_eq!(crosshair([0.0, 0.0], 4.0).len(), 2);
    }
}
