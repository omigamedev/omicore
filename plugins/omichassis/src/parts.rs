//! The outlines and profiles OmiChassis' parts are drawn from, apart from SolidCraft: 2-D shapes,
//! the printed ball stud, the ball cup and its misalignment, and the pins that print lying down.
//! Pure geometry; sizes in mm, holes drawn after hole compensation.
//!
//! A part's half-section for a revolve is drawn as (r, z): the distance from its axis and the
//! height above the bed. Every face that looks down leans at most 45° from vertical (the printer's
//! limit is about 46°) or is a short bridge: balls stand on a 45° cone, cups open upward, pins lie
//! on a flat.

use crate::hardware::{machine_screw_cad_hole, Size, ENGAGEMENT};
use crate::outline::{polygon, Outline, Piece, P};
use std::f64::consts::{PI, SQRT_2};

/// A rectangle from corner `a` to corner `b`.
pub fn rect(a: P, b: P) -> Piece {
    let (x0, x1) = (a[0].min(b[0]), a[0].max(b[0]));
    let (y0, y1) = (a[1].min(b[1]), a[1].max(b[1]));
    polygon(&[[x0, y0], [x1, y0], [x1, y1], [x0, y1]])
}

pub fn circle(c: P, r: f64) -> Piece {
    Piece::Circle { c, r }
}

/// The convex hull of the points, counter-clockwise, without repeats (Andrew's monotone chain).
pub fn convex_hull(points: &[P]) -> Vec<P> {
    let mut pts: Vec<P> = points.to_vec();
    pts.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    pts.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9);
    if pts.len() < 3 {
        return pts;
    }
    let cross = |o: P, a: P, b: P| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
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

/// The outline round circles of radius `r` about `centres`: their convex hull, its corners the
/// circles' arcs and its sides their common tangents. One circle for one centre; a slot for two.
pub fn hull(centres: &[P], r: f64) -> Outline {
    let h = convex_hull(centres);
    match h.len() {
        0 => Vec::new(),
        1 => vec![circle(h[0], r)],
        n => {
            // Each side's outward normal: a counter-clockwise outline has its outside on the right.
            let normal = |i: usize| {
                let (a, b) = (h[i], h[(i + 1) % n]);
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let len = dx.hypot(dy);
                [dy / len, -dx / len]
            };
            let off = |p: P, m: P| [p[0] + r * m[0], p[1] + r * m[1]];
            let mut out = Vec::with_capacity(2 * n);
            for i in 0..n {
                let (m, next) = (normal(i), normal((i + 1) % n));
                let b = h[(i + 1) % n];
                out.push(Piece::Line(vec![off(h[i], m), off(b, m)]));
                out.push(Piece::Arc { c: b, a: off(b, m), b: off(b, next) });
            }
            out
        }
    }
}

/// The pieces mirrored in the line x = `x`, arcs kept counter-clockwise: a part's other hand.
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

/// The section of a boss whose axis lies flat, `axis` above the bed, seen along that axis (u
/// across, v up), centred on `u`: a half circle of radius `r` over straight sides down to a flat
/// on the bed. Nothing of it looks down.
pub fn arch(u: f64, r: f64, axis: f64) -> Outline {
    let axis = axis.max(r);
    vec![
        Piece::Line(vec![[u - r, axis], [u - r, 0.0], [u + r, 0.0], [u + r, axis]]),
        Piece::Arc { c: [u, axis], a: [u + r, axis], b: [u - r, axis] },
    ]
}

/// How far below its axis a pin printed lying down is cut flat, as a share of its radius: where
/// the circle meets the flat its side looks down 44.4° from vertical, within the overhang limit.
pub const PIN_FLAT: f64 = 0.7;

/// The section of a pin of radius `r` printed lying down: a circle cut by a flat on the bed,
/// [`PIN_FLAT`] × r below its centre, which is `PIN_FLAT` × r up. Drawn about u = 0.
pub fn pin_section(r: f64) -> Outline {
    cut_circle(r, PIN_FLAT * r)
}

/// A circle of radius `r` whose centre is `centre` above the bed, cut flat by the bed (u = 0 at
/// its axis): a pin's head printed lying down, its flat level with its shank's.
pub fn cut_circle(r: f64, centre: f64) -> Outline {
    let x = (r * r - centre * centre).max(0.0).sqrt();
    vec![Piece::Line(vec![[-x, 0.0], [x, 0.0]]), Piece::Arc { c: [0.0, centre], a: [x, 0.0], b: [-x, 0.0] }]
}

/// The pilot hole as drawn for a screw of `size` that cuts its own thread in the print, with the
/// printer's hole compensation.
pub fn pilot(size: Size, hole_comp: f64) -> f64 {
    machine_screw_cad_hole(size, ENGAGEMENT, hole_comp).unwrap_or(size.diameter())
}

/// A ball stud printed standing on its flange: the ball on a 45° cone, a neck, and the flange on
/// the bed; a pilot hole comes up its axis from the bed for the screw that holds it, ending in a
/// 90° cone under the ball's top. Its axis is the part's Z.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stud {
    /// The ball's diameter.
    pub ball: f64,
    /// The thread the stud is held by: a set screw into its pilot and its seat's.
    pub thread: Size,
    /// The pilot hole, as drawn.
    pub pilot: f64,
    pub neck: f64,
    pub flange: f64,
    pub flange_height: f64,
    /// The ball's centre, above the bed.
    pub centre: f64,
}

impl Stud {
    /// The stud for a ball `ball` across: the largest thread, M3, M2.5 or M2, whose pilot leaves a
    /// neck two printed lines thick and no wider than about three quarters of the ball (0.76), so
    /// that it can swing in its cup. None for a ball too small for M2.
    pub fn new(ball: f64, hole_comp: f64, line: f64) -> Option<Stud> {
        let r = ball / 2.0;
        [Size::M3, Size::M2_5, Size::M2].into_iter().find_map(|thread| {
            let pilot = pilot(thread, hole_comp);
            let neck = pilot / 2.0 + 2.0 * line;
            (neck <= 0.76 * r).then(|| {
                let flange = (r + 0.5).max(neck + 1.5);
                let flange_height = 1.6;
                // A millimetre of neck between the flange and the cone.
                let centre = flange_height + 1.0 + SQRT_2 * r - neck;
                Stud { ball, thread, pilot, neck, flange, flange_height, centre }
            })
        })
    }

    pub fn radius(&self) -> f64 {
        self.ball / 2.0
    }

    /// The top of the ball.
    pub fn top(&self) -> f64 {
        self.centre + self.radius()
    }

    /// Where the 45° cone touches the ball, 45° below its equator, and where it meets the neck.
    fn cone(&self) -> (P, P) {
        let r = self.radius();
        let touch = [r / SQRT_2, self.centre - r / SQRT_2];
        (touch, [self.neck, touch[1] - (touch[0] - self.neck)])
    }

    /// The half-section to revolve: the flange (its bed edge chamfered `chamfer`), the neck, the
    /// cone and the ball, closed along the axis.
    pub fn profile(&self, chamfer: f64) -> Outline {
        let (touch, foot) = self.cone();
        let mut line = vec![[0.0, 0.0]];
        if chamfer > 0.0 {
            line.extend([[self.flange - chamfer, 0.0], [self.flange, chamfer]]);
        } else {
            line.push([self.flange, 0.0]);
        }
        line.extend([[self.flange, self.flange_height], [self.neck, self.flange_height], foot, touch]);
        let top = [0.0, self.top()];
        vec![Piece::Line(line), Piece::Arc { c: [0.0, self.centre], a: touch, b: top }, Piece::Line(vec![top, [0.0, 0.0]])]
    }

    /// How deep the pilot's round part goes: its 90° end stops a millimetre under the ball's top.
    pub fn pilot_depth(&self) -> f64 {
        self.top() - 1.0 - self.pilot / 2.0
    }

    /// The pilot hole's half-section, to cut by revolving: from below the bed, its mouth on the bed
    /// chamfered `mouth`, up to its 90° cone.
    pub fn pilot_profile(&self, mouth: f64) -> Outline {
        let (r, d) = (self.pilot / 2.0, self.pilot_depth());
        vec![polygon(&[[0.0, -0.5], [r + mouth + 0.5, -0.5], [r, mouth], [r, d], [0.0, d + r]])]
    }
}

/// What keeps a ball in its cup.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Retainer {
    /// A lip narrower than the ball, split into fingers that spring open as it snaps in.
    Snap { fingers: u32 },
    /// A ring screwed on over the ball: the cup is open to its equator.
    Screwed,
}

/// A printed ball cup opening upward, its axis the part's Z through (0, 0): a spherical seat a
/// little larger than the ball, and over it a lip that holds it, then a 45° mouth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cup {
    /// The ball's diameter.
    pub ball: f64,
    /// The seat's radius, as drawn.
    pub seat: f64,
    /// The lip's radius, as drawn: a snap cup's opening, or the screwed ring's.
    pub lip: f64,
    /// Under the seat.
    pub floor: f64,
    /// Round the seat.
    pub wall: f64,
    /// The cup's top: a snap cup's, or a screwed cup's body, which ends at the ball's equator.
    pub height: f64,
    pub retainer: Retainer,
}

/// The slot that parts a snap cup's fingers: two printed lines.
pub fn finger_slot(line: f64) -> f64 {
    2.0 * line
}

/// How far a screwed cup's ring holds over the ball: its opening at 30° above the equator.
pub const RING_HOLD: f64 = 30.0;

impl Cup {
    /// A cup for a ball `ball` across. `clearance` is added to the seat's diameter and
    /// `interference` taken off a snap lip's, both on top of `hole_comp`; `floor` is under the
    /// seat. Its height starts as low as its lip and mouth allow ([`Cup::with_height`] raises it).
    pub fn new(ball: f64, clearance: f64, interference: f64, retainer: Retainer, floor: f64, hole_comp: f64) -> Cup {
        let seat = (ball + clearance + hole_comp) / 2.0;
        let (lip, wall) = match retainer {
            Retainer::Snap { .. } => ((ball - interference + hole_comp) / 2.0, 1.6),
            Retainer::Screwed => (seat * RING_HOLD.to_radians().cos(), 4.6),
        };
        let mut cup = Cup { ball, seat, lip, floor, wall, height: 0.0, retainer };
        cup.height = match retainer {
            Retainer::Snap { .. } => cup.lip_height() + 0.8,
            Retainer::Screwed => cup.centre(),
        };
        cup
    }

    /// The same cup, its top at least `top`: a snap cup's mouth rises to it. A screwed cup's body
    /// always ends at the ball's equator.
    pub fn with_height(mut self, top: f64) -> Cup {
        if matches!(self.retainer, Retainer::Snap { .. }) {
            self.height = self.height.max(top);
        }
        self
    }

    /// The ball's centre, above the bed.
    pub fn centre(&self) -> f64 {
        self.floor + self.seat
    }

    pub fn outer(&self) -> f64 {
        self.seat + self.wall
    }

    /// How far above the ball's centre the lip's edge is: on the seat's sphere.
    pub fn lip_rise(&self) -> f64 {
        (self.seat * self.seat - self.lip * self.lip).max(0.0).sqrt()
    }

    /// The lip's edge, above the bed (a snap cup's; a screwed cup's ring's, on the body).
    pub fn lip_height(&self) -> f64 {
        self.centre() + self.lip_rise()
    }

    /// How far the lip leans over the ball from vertical, degrees: what its underside overhangs.
    pub fn lip_angle(&self) -> f64 {
        (self.lip_rise() / self.seat).asin().to_degrees()
    }

    /// The radius the 45° mouth opens to before it rises straight: two printed lines in from the
    /// outside.
    fn mouth(&self, line: f64, top: f64, lip_z: f64) -> f64 {
        (self.outer() - 2.0 * line).min(self.lip + (top - lip_z)).max(self.lip)
    }

    /// The cavity's half-section, to cut by revolving: the seat from its bottom up to the lip,
    /// the 45° mouth, straight up through the top. A screwed cup's body is open from the equator.
    pub fn cavity(&self, line: f64) -> Outline {
        let (c, s) = (self.centre(), self.seat);
        let bottom = [0.0, c - s];
        match self.retainer {
            Retainer::Snap { .. } => {
                let lip = [self.lip, self.lip_height()];
                let m = self.mouth(line, self.height, lip[1]);
                let out = [m, lip[1] + (m - self.lip)];
                vec![Piece::Arc { c: [0.0, c], a: bottom, b: lip }, Piece::Line(vec![lip, out, [m, self.height + 0.5], [0.0, self.height + 0.5], bottom])]
            }
            Retainer::Screwed => {
                let equator = [s, c];
                vec![Piece::Arc { c: [0.0, c], a: bottom, b: equator }, Piece::Line(vec![equator, [s, c + 0.5], [0.0, c + 0.5], bottom])]
            }
        }
    }

    /// A screwed cup's ring: how thick it is, from the body's top (the ball's equator) up.
    pub fn ring_height(&self) -> f64 {
        self.lip_rise() + 0.8
    }

    /// The ring's hole, its half-section from its underside (z = 0, the ball's equator): the seat
    /// narrowing to the opening, then the 45° mouth.
    pub fn ring_hole(&self, line: f64) -> Outline {
        let (s, h) = (self.seat, self.ring_height());
        let lip = [self.lip, self.lip_rise()];
        let m = self.mouth(line, h, lip[1]);
        vec![Piece::Line(vec![[0.0, -0.5], [s, -0.5], [s, 0.0]]), Piece::Arc { c: [0.0, 0.0], a: [s, 0.0], b: lip }, Piece::Line(vec![lip, [m, lip[1] + (m - self.lip)], [m, h + 0.5], [0.0, h + 0.5], [0.0, -0.5]])]
    }

    /// The edges a stud's neck can meet as it swings, (out from the axis, up from the ball's
    /// centre): the lip, and the mouth's rim.
    fn edges(&self, line: f64) -> [(f64, f64); 2] {
        let (lip_z, top) = match self.retainer {
            Retainer::Snap { .. } => (self.lip_height(), self.height),
            Retainer::Screwed => (self.lip_height(), self.centre() + self.ring_height()),
        };
        let m = self.mouth(line, top, lip_z);
        [(self.lip, lip_z - self.centre()), (m, top - self.centre())]
    }

    /// How far a stud whose neck is `neck` in radius tilts from the cup's axis before its neck
    /// meets the lip or the mouth's rim, degrees, every way: for an edge `r` out and `h` up from
    /// the ball's centre, acos(neck / √(r² + h²)) − atan(h / r). As printed, the lip's edge comes
    /// `hole_comp` / 2 nearer the axis.
    pub fn misalignment(&self, neck: f64, line: f64, hole_comp: f64) -> f64 {
        self.edges(line)
            .iter()
            .map(|&(r, h)| {
                let r = r - hole_comp / 2.0;
                let reach = r.hypot(h);
                if reach <= neck {
                    0.0
                } else {
                    ((neck / reach).acos() - h.atan2(r)).to_degrees().max(0.0)
                }
            })
            .fold(90.0, f64::min)
    }

    /// The slots that part a snap cup's fingers, seen from above: one every 360°/n from `first`
    /// radians, each `width` wide, from inside the lip out through the wall.
    pub fn slots(&self, first: f64, width: f64) -> Vec<Piece> {
        let Retainer::Snap { fingers } = self.retainer else { return Vec::new() };
        (0..fingers)
            .map(|k| {
                let a = first + 2.0 * PI * f64::from(k) / f64::from(fingers);
                let (s, c) = a.sin_cos();
                let (r0, r1, h) = (self.lip - 0.3, self.outer() + 0.5, width / 2.0);
                let at = |r: f64, t: f64| [r * c - t * s, r * s + t * c];
                polygon(&[at(r0, -h), at(r1, -h), at(r1, h), at(r0, h)])
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outline::{enclosed_area, loops};

    fn near(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance
    }

    /// Whether each piece ends where the next starts, whichever way they run.
    fn one_loop(o: &Outline) -> bool {
        loops(o, 0.01).len() == 1
    }

    #[test]
    fn a_hull_of_circles_is_their_tangents_and_arcs() {
        // Two circles of 3 at 10 apart: a slot, 6 × 10 and two half circles.
        let s = hull(&[[0.0, 0.0], [10.0, 0.0]], 3.0);
        assert!(one_loop(&s) && near(enclosed_area(&s, 0.0005), 60.0 + 9.0 * PI, 1e-4));
        // Three in a triangle: the triangle, a band r wide along each side, and a whole circle at the
        // corners together.
        let t = hull(&[[0.0, 0.0], [12.0, 0.0], [0.0, 9.0], [3.0, 2.0]], 2.0);
        assert!(one_loop(&t));
        let want = 54.0 + 2.0 * (12.0 + 9.0 + 15.0) + 4.0 * PI;
        assert!(near(enclosed_area(&t, 0.0005), want, 1e-3), "{} against {want}", enclosed_area(&t, 0.0005));
        assert_eq!(hull(&[[1.0, 1.0]], 2.0), vec![circle([1.0, 1.0], 2.0)]);
        assert!(convex_hull(&[[0.0, 0.0], [1.0, 1.0], [2.0, 2.0]]).len() == 2);
    }

    #[test]
    fn a_boss_and_a_pin_stand_on_flats() {
        let a = arch(1.0, 3.0, 4.0);
        assert!(one_loop(&a) && near(enclosed_area(&a, 0.0005), 6.0 * 4.0 + PI * 9.0 / 2.0, 1e-4));
        // A pin of 2: a circle less the cap under 1.4 below its centre.
        let p = pin_section(2.0);
        let h: f64 = 1.4;
        let cap = 4.0 * (h / 2.0).acos() - h * (4.0 - h * h).sqrt();
        assert!(one_loop(&p) && near(enclosed_area(&p, 0.0002), PI * 4.0 - cap, 1e-3));
        // Where the circle meets the flat, its side looks down asin(0.7): 44.4° from vertical.
        assert!(PIN_FLAT.asin().to_degrees() < 45.0);
    }

    #[test]
    fn a_stud_takes_the_largest_thread_its_neck_can_hold() {
        let s = Stud::new(6.0, 0.2, 0.42).unwrap();
        // M3: a 2.82 pilot in a neck 2.25 in radius, three quarters of the ball's.
        assert_eq!(s.thread, Size::M3);
        assert!(near(s.pilot, 2.82, 0.005) && near(s.neck, 1.41 + 0.84, 0.005));
        // 4.8 mm balls take M2, 5.8 mm M2.5; under 4.8 there is no room.
        assert_eq!(Stud::new(4.8, 0.2, 0.42).unwrap().thread, Size::M2);
        assert_eq!(Stud::new(5.8, 0.2, 0.42).unwrap().thread, Size::M2_5);
        assert!(Stud::new(4.0, 0.2, 0.42).is_none());
        // The cone touches the ball 45° below its equator and meets the neck a millimetre above the
        // flange.
        let (touch, foot) = s.cone();
        assert!(near((touch[0]).hypot(touch[1] - s.centre), 3.0, 1e-12));
        assert!(near(foot[0], s.neck, 1e-12) && near(foot[1], s.flange_height + 1.0, 1e-9));
        assert!(near(touch[0] - foot[0], touch[1] - foot[1], 1e-12), "45°");
        let p = s.profile(0.4);
        assert!(one_loop(&p));
        // The pilot stops a millimetre under the top, its cone included.
        assert!(near(s.pilot_depth() + s.pilot / 2.0, s.top() - 1.0, 1e-12));
        assert!(one_loop(&s.pilot_profile(0.3)));
    }

    #[test]
    fn a_snap_cup_holds_its_ball_with_a_lip_and_lets_it_swing() {
        // A 6 mm ball, the seat 0.05 larger, the lip 0.25 smaller, on a P2S (0.2 of hole compensation).
        let c = Cup::new(6.0, 0.05, 0.25, Retainer::Snap { fingers: 4 }, 1.2, 0.2);
        assert!(near(c.seat, 3.125, 1e-12) && near(c.lip, 2.975, 1e-12));
        assert!(near(c.centre(), 4.325, 1e-12));
        // The lip lies on the seat's sphere, about 10° over the equator: its underside overhangs that much.
        assert!(near(c.lip_rise(), (3.125f64 * 3.125 - 2.975 * 2.975).sqrt(), 1e-12) && c.lip_angle() < 20.0);
        assert!(one_loop(&c.cavity(0.42)));
        // As printed the lip is 0.1 smaller in radius, 2.875, 0.96 over the centre; a neck of 2.25
        // tilts about 24° before it meets it: acos(2.25 / 3.03) − atan(0.96 / 2.875).
        let (r, h): (f64, f64) = (2.875, c.lip_rise());
        let want = ((2.25f64 / r.hypot(h)).acos() - h.atan2(r)).to_degrees();
        assert!(near(c.misalignment(2.25, 0.42, 0.2), want, 1e-9) && near(want, 23.6, 0.1), "{want}");
        // Raised, its mouth's rim limits it more.
        let tall = c.with_height(8.0);
        assert!(tall.misalignment(2.25, 0.42, 0.2) < want);
        assert_eq!(c.slots(PI / 4.0, 0.84).len(), 4);
    }

    #[test]
    fn a_screwed_cup_is_open_to_its_equator_and_its_ring_holds_the_ball() {
        let c = Cup::new(6.0, 0.05, 0.25, Retainer::Screwed, 2.9, 0.2);
        // The body ends at the equator; the ring's opening, 30° up, is narrower than the ball.
        assert_eq!(c.height, c.centre());
        assert!(c.lip < 3.0 && near(c.lip_angle(), RING_HOLD, 1e-9));
        assert!(one_loop(&c.cavity(0.42)) && one_loop(&c.ring_hole(0.42)));
        assert!(c.slots(0.0, 0.84).is_empty());
        assert!(c.misalignment(2.25, 0.42, 0.2) > 10.0);
    }
}
