//! Flat panels drawn as a rectangle less rectangles: the fingers and notches of joints, the slots
//! tabs go through, T-slots, notches for a lid. Pure geometry; lengths in mm.

use crate::outline::{Piece, P};

/// An axis-aligned rectangle, [x0, x1] × [y0, y1].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl Rect {
    /// The rectangle between two corners, whichever way round.
    pub fn new(x0: f64, y0: f64, x1: f64, y1: f64) -> Rect {
        Rect { x0: x0.min(x1), y0: y0.min(y1), x1: x0.max(x1), y1: y0.max(y1) }
    }

    pub fn width(&self) -> f64 {
        self.x1 - self.x0
    }

    pub fn height(&self) -> f64 {
        self.y1 - self.y0
    }

    pub fn centre(&self) -> P {
        [(self.x0 + self.x1) / 2.0, (self.y0 + self.y1) / 2.0]
    }

    /// Whether `p` lies strictly inside.
    pub fn holds(&self, p: P) -> bool {
        self.x0 < p[0] && p[0] < self.x1 && self.y0 < p[1] && p[1] < self.y1
    }

    /// Whether it shares area with `o`.
    pub fn overlaps(&self, o: &Rect) -> bool {
        self.x0 < o.x1 - 1e-9 && o.x0 < self.x1 - 1e-9 && self.y0 < o.y1 - 1e-9 && o.y0 < self.y1 - 1e-9
    }

    /// Grown by `dx` each side along x and `dy` along y.
    pub fn grown(&self, dx: f64, dy: f64) -> Rect {
        Rect { x0: self.x0 - dx, y0: self.y0 - dy, x1: self.x1 + dx, y1: self.y1 + dy }
    }

    /// Its outline, counter-clockwise from its lower left corner.
    pub fn piece(&self) -> Piece {
        crate::outline::polygon(&[[self.x0, self.y0], [self.x1, self.y0], [self.x1, self.y1], [self.x0, self.y1]])
    }
}

/// Coordinates equal to within this are one (mm).
const SAME: f64 = 1e-9;

/// The loops of `outer` less every rectangle of `cut` (each clipped to it): closed polygons of
/// horizontal and vertical sides, the material on the left of each (outlines run
/// counter-clockwise, holes clockwise), no point repeated and no two sides in line. Where two
/// pieces of material touch at a corner only, they are two loops.
pub fn region(outer: Rect, cut: &[Rect]) -> Vec<Vec<P>> {
    let grid = |mut v: Vec<f64>| {
        v.sort_by(|a, b| a.total_cmp(b));
        v.dedup_by(|a, b| (*a - *b).abs() <= SAME);
        v
    };
    let xs = grid([outer.x0, outer.x1].into_iter().chain(cut.iter().flat_map(|r| [r.x0.clamp(outer.x0, outer.x1), r.x1.clamp(outer.x0, outer.x1)])).collect());
    let ys = grid([outer.y0, outer.y1].into_iter().chain(cut.iter().flat_map(|r| [r.y0.clamp(outer.y0, outer.y1), r.y1.clamp(outer.y0, outer.y1)])).collect());
    if xs.len() < 2 || ys.len() < 2 {
        return Vec::new();
    }
    let (nx, ny) = (xs.len() - 1, ys.len() - 1);
    let mut filled = vec![vec![false; ny]; nx];
    for (i, column) in filled.iter_mut().enumerate() {
        for (j, cell) in column.iter_mut().enumerate() {
            let c = [(xs[i] + xs[i + 1]) / 2.0, (ys[j] + ys[j + 1]) / 2.0];
            *cell = !cut.iter().any(|r| r.holds(c));
        }
    }
    let f = |i: isize, j: isize| i >= 0 && j >= 0 && (i as usize) < nx && (j as usize) < ny && filled[i as usize][j as usize];
    // Every side of a filled cell with no filled cell beyond it, the cell on its left.
    let mut edges: Vec<((usize, usize), (usize, usize))> = Vec::new();
    for i in 0..nx {
        for j in 0..ny {
            if !filled[i][j] {
                continue;
            }
            let (ii, jj) = (i as isize, j as isize);
            if !f(ii, jj - 1) {
                edges.push(((i, j), (i + 1, j)));
            }
            if !f(ii + 1, jj) {
                edges.push(((i + 1, j), (i + 1, j + 1)));
            }
            if !f(ii, jj + 1) {
                edges.push(((i + 1, j + 1), (i, j + 1)));
            }
            if !f(ii - 1, jj) {
                edges.push(((i, j + 1), (i, j)));
            }
        }
    }
    let mut from: std::collections::HashMap<(usize, usize), Vec<usize>> = std::collections::HashMap::new();
    for (k, e) in edges.iter().enumerate() {
        from.entry(e.0).or_default().push(k);
    }
    let dir = |e: &((usize, usize), (usize, usize))| [e.1 .0 as isize - e.0 .0 as isize, e.1 .1 as isize - e.0 .1 as isize];
    let mut used = vec![false; edges.len()];
    let mut out = Vec::new();
    for start in 0..edges.len() {
        if used[start] {
            continue;
        }
        used[start] = true;
        let mut corners: Vec<(usize, usize)> = vec![edges[start].0];
        let mut at = start;
        loop {
            let v = edges[at].1;
            if v == edges[start].0 {
                break;
            }
            corners.push(v);
            let d = dir(&edges[at]);
            // At a corner two pieces of material touch at, turn left, keeping to this piece.
            let next = from.get(&v).into_iter().flatten().copied().filter(|k| !used[*k]).max_by_key(|k| {
                let e = dir(&edges[*k]);
                d[0] * e[1] - d[1] * e[0]
            });
            let Some(next) = next else { break };
            used[next] = true;
            at = next;
        }
        let pts: Vec<P> = corners.iter().map(|&(i, j)| [xs[i], ys[j]]).collect();
        // Leave out the points where the outline runs straight on.
        let n = pts.len();
        let kept: Vec<P> = (0..n)
            .filter(|&k| {
                let (a, b, c) = (pts[(k + n - 1) % n], pts[k], pts[(k + 1) % n]);
                ((b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0])).abs() > 1e-12
            })
            .map(|k| pts[k])
            .collect();
        if kept.len() >= 4 {
            out.push(kept);
        }
    }
    out
}

/// How many segments a joint `length` long is cut into for fingers about `width` wide: an odd
/// number, so that both ends belong to the same panel, as many as fit; 3 when fewer fit but each
/// of three would still be at least `least` wide, and 1, no fingers, when not even that.
pub fn segments(length: f64, width: f64, least: f64) -> usize {
    if !(length > 0.0 && width > 0.0 && length.is_finite()) {
        return 1;
    }
    let mut n = (length / width + 1e-9).floor() as usize;
    if n % 2 == 0 {
        n = n.saturating_sub(1);
    }
    if n < 3 {
        n = if length / 3.0 >= least - 1e-9 { 3 } else { 1 };
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outline::area;

    #[test]
    fn a_rectangle_less_notches_is_one_loop_counter_clockwise() {
        // A 40 × 20 plate with two notches 5 wide and 3 deep in its top edge.
        let outer = Rect::new(0.0, 0.0, 40.0, 20.0);
        let cut = [Rect::new(10.0, 17.0, 15.0, 25.0), Rect::new(25.0, 17.0, 30.0, 20.0)];
        let loops = region(outer, &cut);
        assert_eq!(loops.len(), 1);
        assert!((area(&loops[0]) - (800.0 - 30.0)).abs() < 1e-9);
        // 4 corners and 4 for each notch.
        assert_eq!(loops[0].len(), 12);
    }

    #[test]
    fn a_rectangle_inside_is_a_hole_running_clockwise() {
        let loops = region(Rect::new(0.0, 0.0, 40.0, 20.0), &[Rect::new(10.0, 5.0, 13.0, 15.0)]);
        assert_eq!(loops.len(), 2);
        let areas: Vec<f64> = loops.iter().map(|l| area(l)).collect();
        assert!(areas.iter().any(|a| (a - 800.0).abs() < 1e-9) && areas.iter().any(|a| (a + 30.0).abs() < 1e-9), "{areas:?}");
    }

    #[test]
    fn material_touching_at_a_corner_only_is_two_loops() {
        // Two cut squares meeting at a corner split a 2 × 2 into two diagonal squares.
        let loops = region(Rect::new(0.0, 0.0, 2.0, 2.0), &[Rect::new(1.0, 0.0, 2.0, 1.0), Rect::new(0.0, 1.0, 1.0, 2.0)]);
        assert_eq!(loops.len(), 2);
        assert!(loops.iter().all(|l| (area(l) - 1.0).abs() < 1e-9));
    }

    #[test]
    fn joints_take_an_odd_number_of_segments_near_the_finger_width() {
        // 80 long in 6 mm fingers: 13 segments of 6.15.
        assert_eq!(segments(80.0, 6.0, 3.0), 13);
        assert_eq!(segments(30.0, 6.0, 3.0), 5);
        assert_eq!(segments(36.0, 6.0, 3.0), 5);
        assert_eq!(segments(42.0, 6.0, 3.0), 7);
        // Too short for three of the width, but three of the least still fit.
        assert_eq!(segments(10.0, 6.0, 3.0), 3);
        assert_eq!(segments(8.9, 6.0, 3.0), 1);
        assert_eq!(segments(0.0, 6.0, 3.0), 1);
        // Always odd.
        for l in 1..400 {
            let n = segments(f64::from(l), 6.0, 3.0);
            assert_eq!(n % 2, 1, "{l}");
        }
    }
}
