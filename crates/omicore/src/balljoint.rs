//! Ball joints and links (the plan's standard interfaces, section 4.3): the bought RC pivot balls
//! a printed cup is sized for, the thread of the rod ends and turnbuckles that link them, and the
//! hinge pins suspension arms swing on. OmiChassis' rod ends, links, arms, knuckles and shocks take
//! them. Pure data, no host calls.
//!
//! "The suspension notes" are
//! `docs/research/notes/Printable RC vehicle mechanics/suspension_steering.md`. A value no source
//! confirmed is marked `// unverified`.

use crate::hardware::Size;
use crate::settings::Scale;

/// A bought RC pivot ball: a steel ball on a threaded stud.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PivotBall {
    /// Its key in a form: `4.8`.
    pub key: &'static str,
    /// The ball's diameter.
    pub diameter: f64,
    /// The stud's thread.
    pub thread: Size,
}

/// RC's three pivot balls, smallest first (the suspension notes, section 6): 4.8 mm (3/16 in) for
/// 1/10 suspension and steering (3Racing's, TLR's), 5.8 mm for servo links and shock ends (Tekno's,
/// Atrek's, Team Magic's), 6.8 mm for 1/8 camber and steering links (Tekno's). The 4.8 and 5.8 mm
/// balls go on M3 studs and screws.
pub const PIVOT_BALLS: [PivotBall; 3] = [
    PivotBall { key: "4.8", diameter: 4.8, thread: Size::M3 },
    PivotBall { key: "5.8", diameter: 5.8, thread: Size::M3 },
    // The notes tie 1/8's 6.8 mm cups to M4 hardware (Kyosho lists H = 4.8) but found no thread.
    PivotBall { key: "6.8", diameter: 6.8, thread: Size::M4 }, // unverified: the thread
];

impl PivotBall {
    /// The ball a key names: `4.8`, `5.8` or `6.8`.
    pub fn find(key: &str) -> Option<PivotBall> {
        PIVOT_BALLS.into_iter().find(|b| b.key == key)
    }

    /// The ball a model at `scale` takes: the 1/8 cars' 6.8 mm at 1/9 and larger, the 1/10 cars'
    /// 4.8 mm below (the suspension notes, sections 2 and 6).
    pub fn for_scale(scale: Scale) -> PivotBall {
        if scale.n <= 9.0 {
            PIVOT_BALLS[2]
        } else {
            PIVOT_BALLS[0]
        }
    }
}

/// The thread of the rod ends and turnbuckles that link balls `ball` mm across: M3, left- and
/// right-hand, at 1/10 (the suspension notes, section 4: XRAY's, Traxxas', Arrma's and Gator-RC's
/// turnbuckles), and M4 for the 1/8 cars' balls, over 6 mm (section 2's estimate; M4 rod ends are
/// sold, section 3). // unverified: the M4
pub fn link_thread(ball: f64) -> Size {
    if ball > 6.0 {
        Size::M4
    } else {
        Size::M3
    }
}

/// A 1/10 car's hinge pins, mm: 3, the common size, which scales to the 1/8 cars' 4 mm, Arrma's
/// 4 × 40 to 4 × 63 pins (the suspension notes, section 2). // unverified: the 3 mm
pub const HINGE_PIN: f64 = 3.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pivot_balls_are_rcs_three() {
        // The suspension notes, section 6: 4.8, 5.8 and 6.8 mm; M3 under the two smaller.
        let rows: Vec<(f64, Size)> = PIVOT_BALLS.iter().map(|b| (b.diameter, b.thread)).collect();
        assert_eq!(rows, [(4.8, Size::M3), (5.8, Size::M3), (6.8, Size::M4)]);
        for b in PIVOT_BALLS {
            assert_eq!(PivotBall::find(b.key), Some(b));
            assert_eq!(b.key.parse::<f64>().unwrap(), b.diameter);
            // A ball's links take its stud's thread, and the stud is narrower than the ball.
            assert_eq!(link_thread(b.diameter), b.thread, "{}", b.key);
            assert!(b.thread.diameter() < 0.7 * b.diameter, "{}", b.key);
        }
        assert_eq!(PivotBall::find("6"), None);
        // 6.8 mm at 1/8 and 1/9, 4.8 mm at 1/10 and smaller.
        let at = |n: f64| PivotBall::for_scale(Scale { n }).diameter;
        assert_eq!([8.0, 9.0, 10.0, 12.0, 24.0].map(at), [6.8, 6.8, 4.8, 4.8, 4.8]);
    }

    #[test]
    fn links_are_m3_at_1_10_and_hinge_pins_4_mm_at_1_8() {
        // The suspension notes: M3 turnbuckles at 1/10 (section 4), M4 at 1/8 (section 2); a 1/10
        // car's 3 mm pins, scaled, are the 1/8 cars' 4 mm (Arrma's, section 2).
        assert_eq!((link_thread(4.8), link_thread(5.8), link_thread(6.0), link_thread(6.8)), (Size::M3, Size::M3, Size::M3, Size::M4));
        assert_eq!(Scale { n: 8.0 }.size(HINGE_PIN, 2.0, 0.5), 4.0);
        assert_eq!(Scale::DEFAULT.size(HINGE_PIN, 2.0, 0.5), 3.0);
    }
}
