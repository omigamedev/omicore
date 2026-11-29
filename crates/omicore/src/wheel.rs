//! The wheel interfaces every Omi part that carries a wheel shares: the bought wheel hexes of RC
//! cars (the plan's standard interfaces, section 4.3), with the axle, the drive pin and the wheel
//! nut that go with each. OmiWheels' rims and hubs fit them; OmiChassis' knuckles and arms carry
//! the axles they go on. Pure data, no host calls.
//!
//! Each number's source is named beside it. "The RC notes" are
//! `docs/research/notes/Printable RC vehicle mechanics/wheels_tracks_motors.md` and
//! `hobby_rc_projects.md`; "the plan" is `docs/vehicle-parts-plan.md`. A size no source gave is
//! marked unverified.

use crate::settings::Scale;

/// A bought wheel hex and what goes with it: the plan's standard interfaces (section 4.3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hex {
    /// Across flats.
    pub af: f64,
    /// The hub's thickness: it sets how far out the wheel sits.
    pub thickness: f64,
    /// The axle the hex goes on.
    pub axle: f64,
    /// The drive pin across the axle, its diameter and length.
    pub pin: (f64, f64),
    /// The hole through a rim's centre for the axle's threaded end and its nut: the thread's
    /// clearance hole (ISO 273 fine), before hole compensation.
    pub axle_hole: f64,
    /// The wheel nut's thread, for the reply.
    pub nut: &'static str,
    /// How deep a rim's pocket for the hex is.
    pub pocket: f64,
    /// The recess on a rim's outer face that the wheel nut sits in: its diameter and depth.
    pub recess: (f64, f64),
}

/// The bought wheel hexes (the plan, section 4.3), smallest first.
pub const HEXES: [Hex; 5] = [
    // 1/24 micro crawlers: 7 mm, 4 mm bore, 3 mm thick (the plan). Pin, nut and recess unverified.
    Hex { af: 7.0, thickness: 3.0, axle: 4.0, pin: (1.5, 6.0), axle_hole: 3.2, nut: "M3", pocket: 3.0, recess: (8.5, 2.0) },
    // 1/10: a 2 × 10 pin, an M4 wheel nut, a pocket 4 to 4.7 deep and a Ø14 × 3 recess (the RC
    // notes, section 1; hobby_rc_projects.md, Q3); a 5 mm axle (the plan); 6 thick (plan, 6.2).
    Hex { af: 12.0, thickness: 6.0, axle: 5.0, pin: (2.0, 10.0), axle_hole: 4.3, nut: "M4", pocket: 4.0, recess: (14.0, 3.0) },
    // Some 1/10 monster trucks (the RC notes): the size only; the rest as the 12 mm's. Unverified.
    Hex { af: 14.0, thickness: 6.0, axle: 5.0, pin: (2.0, 12.0), axle_hole: 4.3, nut: "M4", pocket: 4.5, recess: (15.0, 3.0) },
    // 1/8, with an M12 × 1.0 wheel nut (the RC notes, section 1). The rest unverified.
    Hex { af: 17.0, thickness: 8.0, axle: 8.0, pin: (3.0, 14.0), axle_hole: 13.0, nut: "M12 × 1.0", pocket: 5.5, recess: (23.0, 4.0) },
    // Large monster trucks: the size only (the RC notes). Unverified.
    Hex { af: 24.0, thickness: 10.0, axle: 12.0, pin: (4.0, 20.0), axle_hole: 18.0, nut: "M17 × 1.0", pocket: 7.0, recess: (30.0, 5.0) },
];

impl Hex {
    /// The hex of this size across flats.
    pub fn find(af: f64) -> Option<Hex> {
        HEXES.into_iter().find(|h| (h.af - af).abs() < 1e-9)
    }

    /// The bought hex a model at `scale` takes: of the three that bought wheels have (7, 12 and 17
    /// mm), the one nearest the 1/10 model's 12 mm at this scale. 17 at 1/8 (and larger), 12 from
    /// 1/9 to 1/12, 7 from 1/13 down.
    pub fn for_scale(scale: Scale) -> Hex {
        let want = 12.0 * scale.factor();
        let mut best = HEXES[1];
        for h in [HEXES[0], HEXES[1], HEXES[3]] {
            if (h.af - want).abs() < (best.af - want).abs() - 1e-9 {
                best = h;
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_scale_takes_the_bought_hex_nearest_its_own() {
        let hex = |n: f64| Hex::for_scale(Scale { n }).af;
        assert_eq!([8.0, 10.0, 12.0, 16.0, 18.0, 24.0, 28.0].map(hex), [17.0, 12.0, 12.0, 7.0, 7.0, 7.0, 7.0]);
        assert_eq!(Hex::find(14.0).unwrap().pin, (2.0, 12.0));
        assert!(Hex::find(13.0).is_none());
        // Every hex's pocket leaves a floor under it, and its recess is wider than its hole.
        for h in HEXES {
            assert!(h.recess.0 > h.axle_hole + 2.0 && h.pin.1 < h.af + 1e-9 && h.axle < h.af / 2.0 * 1.2, "{h:?}");
        }
    }

    #[test]
    fn the_sourced_hexes_are_the_plans_and_the_notes() {
        // The plan's five sizes (section 4.3), smallest first.
        assert_eq!(HEXES.map(|h| h.af), [7.0, 12.0, 14.0, 17.0, 24.0]);
        // 7 mm: a 4 mm axle, 3 thick (the plan).
        let h7 = Hex::find(7.0).unwrap();
        assert_eq!((h7.axle, h7.thickness), (4.0, 3.0));
        // 12 mm: a 2 × 10 pin, a 5 mm axle and an M4 nut (the plan); a pocket 4 to 4.7 deep and a
        // Ø14 × 3 recess for the nut (the RC notes, section 1).
        let h12 = Hex::find(12.0).unwrap();
        assert_eq!((h12.pin, h12.axle, h12.nut, h12.recess), ((2.0, 10.0), 5.0, "M4", (14.0, 3.0)));
        assert!((4.0..=4.7).contains(&h12.pocket));
        // 17 mm: the M12 × 1.0 serrated nut (the RC notes, section 1), through ISO 273's fine 13.
        let h17 = Hex::find(17.0).unwrap();
        assert_eq!((h17.nut, h17.axle_hole), ("M12 × 1.0", 13.0));
        // The axle holes of the M3 and M4 nuts are ISO 273's fine clearance holes, as hardware's.
        use crate::hardware::{Clearance, Size};
        for (af, size) in [(7.0, Size::M3), (12.0, Size::M4), (14.0, Size::M4)] {
            assert_eq!(Hex::find(af).unwrap().axle_hole, size.clearance(Clearance::Fine), "{af}");
        }
    }
}
