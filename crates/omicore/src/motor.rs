//! Motors as their makers draw them: the face a mount bolts to, the body a clamp holds, the shaft
//! and the boss, and how deep a screw may go into the face (plan, section 4.3; the wheels and
//! motors notes, `docs/research/notes/Printable RC vehicle mechanics/wheels_tracks_motors.md`,
//! section 5, and the battery notes, section 6). A value no drawing confirmed is marked
//! `// unverified`.
//!
//! The screw-depth check: a screw through a plate `t` thick reaches `length − t` into the motor,
//! which must stay within the drawing's "usable machine screw length" (an RS-540's 5.0: a 3 mm
//! plate takes M3 × 8 at most), and should hold by three threads at least.
//!
//! OmiPower's motor mounts and OmiDrive's gearboxes bolt to the same faces, so the table is here.

/// A metric thread the motors are tapped for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thread {
    pub name: &'static str,
    /// Nominal diameter.
    pub d: f64,
    pub pitch: f64,
    /// The clearance hole: ISO 273's medium series, or the notes' M1.6 1.8 and M2.6 2.9.
    pub clearance: f64,
}

pub const M1_6: Thread = Thread { name: "M1.6", d: 1.6, pitch: 0.35, clearance: 1.8 };
pub const M2: Thread = Thread { name: "M2", d: 2.0, pitch: 0.4, clearance: 2.4 };
pub const M2_5: Thread = Thread { name: "M2.5", d: 2.5, pitch: 0.45, clearance: 2.9 };
pub const M2_6: Thread = Thread { name: "M2.6", d: 2.6, pitch: 0.45, clearance: 2.9 };
pub const M3: Thread = Thread { name: "M3", d: 3.0, pitch: 0.5, clearance: 3.4 };
pub const M4: Thread = Thread { name: "M4", d: 4.0, pitch: 0.7, clearance: 4.5 };

/// The threads a custom face may take, in the form's order.
pub const THREADS: [Thread; 6] = [M1_6, M2, M2_5, M2_6, M3, M4];

/// Screw lengths sold (ISO 4762 and ISO 7045 preferred lengths), mm.
pub const LENGTHS: [f64; 16] = [2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 14.0, 16.0, 20.0, 25.0, 30.0, 35.0, 40.0];

/// How a motor's face is drilled, about its axis (or its gearbox's, when the shaft is offset).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Face {
    /// No holes to bolt to: a clamp holds it.
    None,
    /// Two tapped holes this far apart, across the axis.
    Pair(f64),
    /// `n` tapped holes on a bolt circle of this diameter.
    Circle(u32, f64),
    /// Four tapped holes: two `a` apart on one line through the axis, two `b` apart square to it
    /// (an outrunner's cross).
    Cross(f64, f64),
}

/// What kind of motor it is, which sets its outline and the mounts it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A brushed can: its face holes and boss at the shaft end.
    Can,
    /// A gearmotor: the face is its gearbox's.
    Gearmotor,
    /// The TT gearmotor: a plastic gearbox bolted through by two screws.
    Tt,
    /// A brushless inrunner, like a can.
    Inrunner,
    /// A brushless outrunner: bolted by its back, its bell turning in front.
    Outrunner,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motor {
    pub key: &'static str,
    pub name: &'static str,
    pub kind: Kind,
    /// The largest diameter of the body behind the face; a TT's or an N20's gearbox: its width.
    pub diameter: f64,
    /// The body's width across its flats (130 and 180 cans, an N20's can): what a clamp holds
    /// between; 0 for a round body.
    pub flats: f64,
    /// The body's length behind the face.
    pub length: f64,
    pub face: Face,
    pub thread: Thread,
    /// The bearing boss on the face, its diameter and height: the mount's relief clears it.
    pub boss: (f64, f64),
    /// The shaft's diameter and how far it stands out past the face.
    pub shaft: (f64, f64),
    /// How far the shaft (and its boss) lies off the face's centre, along +Y: a Pololu 37D's 7.
    pub offset: f64,
    /// The usable screw length into the face, as the maker's drawing gives it; none when no
    /// drawing gives one.
    pub depth: Option<f64>,
    /// Vent holes in the face, which a mount keeps clear.
    pub vents: bool,
}

#[allow(clippy::too_many_arguments)]
const fn can(key: &'static str, name: &'static str, diameter: f64, flats: f64, length: f64, face: Face, thread: Thread, boss: (f64, f64), shaft: (f64, f64), depth: Option<f64>, vents: bool) -> Motor {
    Motor { key, name, kind: Kind::Can, diameter, flats, length, face, thread, boss, shaft, offset: 0.0, depth, vents }
}

/// The motors a mount is drawn for, in the form's order (the custom one comes from its fields).
pub const MOTORS: [Motor; 18] = [
    // Pololu's micro metal gearmotor drawing (2024): gearbox 12 × 10, 2 × M1.6 4.5 either side of
    // the shaft, Ø3 D shaft 10 long, bushing Ø4 × 0.7; 25.6 long at most without an encoder.
    Motor { key: "n20", name: "N20 gearmotor", kind: Kind::Gearmotor, diameter: 12.0, flats: 10.0, length: 25.6, face: Face::Pair(9.0), thread: M1_6, boss: (4.0, 0.7), shaft: (3.0, 10.0), offset: 0.0, depth: None, vents: false },
    // A clone (CHF-GM12-N20) has its two M1.6 holes 7.7 apart.
    Motor { key: "n20-clone", name: "N20 gearmotor (7.7 mm clone)", kind: Kind::Gearmotor, diameter: 12.0, flats: 10.0, length: 25.6, face: Face::Pair(7.7), thread: M1_6, boss: (4.0, 0.7), shaft: (3.0, 10.0), offset: 0.0, depth: None, vents: false },
    // Mabuchi's catalogue: FA-130RA, no holes on its face.
    can("130", "130 can (FA-130)", 20.1, 15.1, 25.0, Face::None, M2, (6.15, 1.7), (2.0, 9.4), None, false),
    can("180", "180 can (FK-180SH)", 20.4, 15.4, 32.1, Face::Pair(12.4), M2, (6.15, 1.6), (2.0, 8.55), Some(2.0), false),
    // RE-280RA's face has two plain Ø2.3 holes, not tapped: a clamp holds it.
    can("280", "280 can (RE-280RA)", 24.2, 0.0, 30.5, Face::None, M2, (6.35, 1.6), (2.0, 12.0), None, false),
    can("380", "380 can (RS-380SH)", 27.7, 0.0, 37.8, Face::Pair(16.0), M2_6, (10.0, 2.6), (2.3, 16.4), Some(4.0), false),
    can("445", "445 can (RS-445PA)", 32.1, 0.0, 47.0, Face::Pair(21.0), M3, (9.9, 3.6), (3.17, 13.0), Some(4.0), false),
    can("540", "540 can (RS-540)", 35.8, 0.0, 50.0, Face::Pair(25.0), M3, (13.0, 4.5), (3.17, 13.0), Some(5.0), true),
    can("550", "550 can (RS-550)", 38.5, 0.0, 57.0, Face::Pair(25.0), M3, (13.0, 4.5), (3.17, 13.2), Some(4.0), true),
    can("775", "775 can (RS-775)", 47.0, 0.0, 67.0, Face::Pair(29.0), M4, (15.0, 4.4), (5.0, 18.2), Some(5.0), true),
    // Pololu 25D datasheet (rev 2.0): 2 × M3 8.5 above and below the centre, 6 deep at most; the
    // gearbox Ø25, here with a 21 long gearbox on its 30.8 long can.
    Motor { key: "25d", name: "Pololu 25D gearmotor", kind: Kind::Gearmotor, diameter: 25.0, flats: 0.0, length: 51.8, face: Face::Pair(17.0), thread: M3, boss: (7.0, 2.5), shaft: (4.0, 12.5), offset: 0.0, depth: Some(6.0), vents: false },
    // Pololu 37D datasheet (rev 1.2): 6 × M3 on Ø31, 3 deep at most; the shaft 7 off the centre;
    // a 24 long gearbox on its 30.7 long can.
    Motor { key: "37d", name: "Pololu 37D gearmotor", kind: Kind::Gearmotor, diameter: 37.0, flats: 0.0, length: 54.7, face: Face::Circle(6, 31.0), thread: M3, boss: (12.0, 6.0), shaft: (6.0, 22.0), offset: 7.0, depth: Some(3.0), vents: false },
    // Adafruit's TT drawing: 70 × 22.44 × 18.6, two Ø3 holes 17.6 apart through the gearbox at
    // its motor end, a Ø5.4 double-D shaft. Bolted through by two M3 screws.
    Motor { key: "tt", name: "TT gearmotor", kind: Kind::Tt, diameter: 18.6, flats: 22.44, length: 70.0, face: Face::Pair(17.6), thread: M3, boss: (0.0, 0.0), shaft: (5.4, 8.7), offset: 0.0, depth: None, vents: false },
    // 540-class brushless (3650): Ø36 × 50, the RS-540's 2 × M3 at 25. // unverified: no drawing confirmed the face
    Motor { key: "3650", name: "Brushless 540 (3650)", kind: Kind::Inrunner, diameter: 36.0, flats: 0.0, length: 50.0, face: Face::Pair(25.0), thread: M3, boss: (13.0, 2.0), shaft: (3.175, 15.0), offset: 0.0, depth: None, vents: false },
    // 2845 (1/12 to 1/14): Ø28 × 47, M3 at 16 and 19.
    Motor { key: "2845", name: "Brushless 2845", kind: Kind::Inrunner, diameter: 28.0, flats: 0.0, length: 47.0, face: Face::Cross(16.0, 19.0), thread: M3, boss: (10.0, 2.0), shaft: (3.175, 12.0), offset: 0.0, depth: None, vents: false }, // unverified: the boss and shaft
    // Hobbywing AXE R3 4274: Ø42 × 74, 5 mm shaft, holes 25.4 apart; 5.5 deep in one manual.
    Motor { key: "4274", name: "Brushless 42 mm (4274)", kind: Kind::Inrunner, diameter: 42.0, flats: 0.0, length: 74.0, face: Face::Cross(25.4, 25.4), thread: M4, boss: (15.0, 2.0), shaft: (5.0, 18.0), offset: 0.0, depth: Some(5.5), vents: false }, // unverified: the depth, from a search snippet
    // 22xx outrunners: M3 at 16 × 19, the rear shaft and its clip in a Ø8 relief.
    Motor { key: "2212", name: "Outrunner 22xx (16 × 19)", kind: Kind::Outrunner, diameter: 28.0, flats: 0.0, length: 26.0, face: Face::Cross(16.0, 19.0), thread: M3, boss: (8.0, 0.0), shaft: (5.0, 15.0), offset: 0.0, depth: None, vents: false }, // unverified: the bell's size
    // 28 to 35 mm outrunners: M3 at 19 × 25.
    Motor { key: "2830", name: "Outrunner 28xx (19 × 25)", kind: Kind::Outrunner, diameter: 35.0, flats: 0.0, length: 30.0, face: Face::Cross(19.0, 25.0), thread: M3, boss: (10.0, 0.0), shaft: (5.0, 18.0), offset: 0.0, depth: None, vents: false }, // unverified: the bell's size
];

pub fn motor(key: &str) -> Option<Motor> {
    MOTORS.iter().find(|m| m.key == key).copied()
}

/// A motor from the custom fields: a round body, two tapped holes `pitch` apart, a boss, and the
/// usable screw depth (0: unknown).
pub fn custom(diameter: f64, length: f64, pitch: f64, thread: Thread, boss: f64, shaft: f64, depth: f64) -> Motor {
    let face = if pitch > 0.0 { Face::Pair(pitch) } else { Face::None };
    Motor { key: "custom", name: "custom motor", kind: Kind::Can, diameter, flats: 0.0, length, face, thread, boss: (boss, 2.0), shaft: (shaft, 10.0), offset: 0.0, depth: (depth > 0.0).then_some(depth), vents: false }
}

impl Motor {
    /// The face's holes about the face's centre (x, y), the pairs lying along Y so that a mesh slot
    /// along X moves them all alike.
    pub fn holes(&self) -> Vec<[f64; 2]> {
        match self.face {
            Face::None => Vec::new(),
            Face::Pair(s) => vec![[0.0, -s / 2.0], [0.0, s / 2.0]],
            // A Pololu 37D's six: none on the shaft's side, which is +Y. // unverified: the turn
            Face::Circle(n, d) => (0..n)
                .map(|k| {
                    let a = std::f64::consts::PI * 2.0 * f64::from(k) / f64::from(n);
                    [tidy(d / 2.0 * a.cos()), tidy(d / 2.0 * a.sin())]
                })
                .collect(),
            Face::Cross(a, b) => vec![[-a / 2.0, 0.0], [a / 2.0, 0.0], [0.0, -b / 2.0], [0.0, b / 2.0]],
        }
    }

    /// How far the face's holes reach from its centre.
    pub fn hole_reach(&self) -> f64 {
        self.holes().iter().map(|h| h[0].hypot(h[1])).fold(0.0, f64::max)
    }

    /// Whether the face can be bolted to: a plate or a bracket takes it.
    pub fn bolts(&self) -> bool {
        self.face != Face::None && self.kind != Kind::Tt
    }

    /// The diameter a clamp holds: the body, or a TT's gearbox width.
    pub fn clamp_diameter(&self) -> f64 {
        self.diameter
    }
}

/// The screws that bolt a motor's face through a plate, checked against its drawing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screws {
    pub thread: Thread,
    /// The screw's length under its head.
    pub length: f64,
    /// How far it reaches into the motor.
    pub engagement: f64,
    /// The most the drawing allows; none when it gives no limit.
    pub limit: Option<f64>,
}

impl Screws {
    /// What to buy: `M3 × 8`.
    pub fn name(&self) -> String {
        format!("{} × {}", self.thread.name, short(self.length))
    }
}

/// Micrometres, and 0, not −0.
fn tidy(x: f64) -> f64 {
    (x * 1e6).round() / 1e6 + 0.0
}

/// A length without a needless fraction: 8, 2.5.
pub fn short(x: f64) -> String {
    let s = format!("{:.2}", x);
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// The fewest threads a screw should hold by: three. // proposal
pub fn least_engagement(t: Thread) -> f64 {
    3.0 * t.pitch
}

/// The furthest a screw may reach into a motor's face: the drawing's usable screw length, or
/// without one 1.5 × the screw's diameter. // proposal: the 1.5 × d
pub fn most_engagement(m: &Motor) -> f64 {
    m.depth.unwrap_or(1.5 * m.thread.d)
}

/// The screw-depth check of a motor bolted through `grip` mm of plate. `length` is the screw the
/// user has (0: the longest sold that fits). A screw reaching further into the motor than its
/// drawing allows is refused, as is one too short to hold by three threads. Without a limit from
/// the drawing, a screw reaches in at most 1.5 × its diameter, chosen or not.
pub fn screws(m: &Motor, grip: f64, length: f64) -> Result<Screws, String> {
    let t = m.thread;
    let least = least_engagement(t);
    let most = most_engagement(m);
    if length > 0.0 {
        let engagement = length - grip;
        if engagement > most + 1e-9 {
            let allows = match m.depth {
                Some(limit) => format!("whose drawing allows {}", short(limit)),
                None => format!("whose drawing gives no depth, so {} at most (1.5 × the screw's diameter)", short(most)),
            };
            return Err(format!(
                "an {} × {} through {} mm of plate reaches {} mm into the {}, {allows}: use {} or shorter, or a plate {} mm thick",
                t.name, short(length), short(grip), short(engagement), m.name, longest(t, grip + most).map_or("none".into(), |l| format!("{} × {}", t.name, short(l))), short(length - most)
            ));
        }
        if engagement + 1e-9 < least {
            return Err(format!("an {} × {} through {} mm of plate holds by {} mm, less than three threads ({} mm): use a longer screw", t.name, short(length), short(grip), short(engagement.max(0.0)), short(least)));
        }
        return Ok(Screws { thread: t, length, engagement, limit: m.depth });
    }
    match longest(t, grip + most) {
        Some(l) if l - grip + 1e-9 >= least => Ok(Screws { thread: t, length: l, engagement: l - grip, limit: m.depth }),
        _ => Err(format!("no {} screw sold fits {} mm of plate on the {}: it may reach {} mm in, and must hold by {}; make the plate thinner", t.name, short(grip), m.name, short(most), short(least))),
    }
}

/// The longest screw sold no longer than `at_most`.
pub fn longest(t: Thread, at_most: f64) -> Option<f64> {
    LENGTHS.iter().copied().rev().find(|&l| l <= at_most + 1e-9 && l >= t.d)
}

/// How many pinion teeth a mesh slot `slot` long covers at `module`: the centre distance moves
/// m·Δz/2, so Δz = 2·slot/m.
pub fn pinion_range(slot: f64, module: f64) -> f64 {
    2.0 * slot / module
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faces_are_the_drawings() {
        let rs540 = motor("540").unwrap();
        assert_eq!((rs540.face, rs540.thread.name, rs540.depth, rs540.boss), (Face::Pair(25.0), "M3", Some(5.0), (13.0, 4.5)));
        assert_eq!(rs540.holes(), [[0.0, -12.5], [0.0, 12.5]]);
        let p37 = motor("37d").unwrap();
        assert_eq!(p37.holes().len(), 6);
        assert!((p37.hole_reach() - 15.5).abs() < 1e-5 && p37.offset == 7.0 && p37.depth == Some(3.0));
        // None of the 37D's holes lies on the shaft's side.
        assert!(p37.holes().iter().all(|h| (h[1] - 15.5).abs() > 1.0));
        assert_eq!(motor("n20").unwrap().holes(), [[0.0, -4.5], [0.0, 4.5]]);
        assert_eq!(motor("n20-clone").unwrap().face, Face::Pair(7.7));
        assert!(!motor("130").unwrap().bolts() && !motor("280").unwrap().bolts() && !motor("tt").unwrap().bolts());
        assert_eq!(motor("2212").unwrap().holes().len(), 4);
        let keys: Vec<&str> = MOTORS.iter().map(|m| m.key).collect();
        assert!(keys.iter().enumerate().all(|(i, k)| !keys[..i].contains(k)));
    }

    #[test]
    fn screws_stay_within_the_motors_drawing() {
        let rs540 = motor("540").unwrap();
        // The plan's example: a 3 mm plate on an RS-540 takes M3 × 8 at most.
        let s = screws(&rs540, 3.0, 0.0).unwrap();
        assert_eq!((s.name(), s.engagement), ("M3 × 8".to_string(), 5.0));
        assert!(screws(&rs540, 3.0, 8.0).is_ok());
        let why = screws(&rs540, 3.0, 10.0).unwrap_err();
        assert!(why.contains("reaches 7 mm") && why.contains("allows 5") && why.contains("M3 × 8 or shorter") && why.contains("5 mm thick"), "{why}");
        // A Pololu 37D with a 4 mm plate takes M3 × 7 at most (the notes): M3 × 6 is the longest sold.
        let p37 = motor("37d").unwrap();
        assert_eq!(screws(&p37, 4.0, 0.0).unwrap().length, 6.0);
        // Too short to hold: three threads of M3 is 1.5.
        assert!(screws(&rs540, 4.0, 5.0).unwrap_err().contains("less than three threads"));
        // No drawing limit: at most 1.5 × d in, the longest that fits or the one chosen. An M3 × 16
        // through a 4 mm plate reached 12 mm into a 22xx outrunner, whose drawing gives no depth.
        let bl = motor("3650").unwrap();
        assert_eq!(screws(&bl, 4.0, 0.0).unwrap().length, 8.0);
        let outrunner = motor("2212").unwrap();
        let why = screws(&outrunner, 4.0, 16.0).unwrap_err();
        assert!(why.contains("reaches 12 mm") && why.contains("4.5 at most") && why.contains("M3 × 8 or shorter"), "{why}");
        assert_eq!(screws(&outrunner, 4.0, 8.0).unwrap().engagement, 4.0);
        assert!(screws(&outrunner, 4.0, 10.0).is_err());
        // A plate too thick for any screw that keeps to the 37D's 3 mm: none is sold between.
        assert!(screws(&p37, 4.5, 0.0).is_ok());
        assert!(screws(&Motor { depth: Some(1.0), ..p37 }, 4.5, 0.0).is_err());
    }

    #[test]
    fn a_mesh_slot_covers_m_dz_over_two() {
        // 3 mm covers 15 to 25 teeth at module 0.6 (the notes' example): Δz 10.
        assert!((pinion_range(3.0, 0.6) - 10.0).abs() < 1e-9);
    }

    #[test]
    fn the_metric_threads_are_omicores() {
        // M2 to M4 as omicore::hardware has them, with ISO 273's medium holes, so the motors' holes
        // are OmiPrint's; M1.6 and M2.6, which it lacks, come from the notes.
        use crate::hardware::{Clearance, Size};
        for t in [M2, M2_5, M3, M4] {
            let s = Size::from_name(t.name).unwrap();
            assert_eq!((t.d, t.pitch, t.clearance), (s.diameter(), s.pitch(), s.clearance(Clearance::Medium)), "{}", t.name);
        }
    }

    #[test]
    fn rows_match_the_drawings() {
        // Mabuchi's catalogue (the wheels and motors notes, section 5): body Ø and length, the face
        // holes' thread and spacing, the boss and the shaft, and the usable screw length.
        for (key, diameter, length, thread, spacing, boss, shaft, depth) in [
            ("180", 20.4, 32.1, "M2", 12.4, (6.15, 1.6), (2.0, 8.55), 2.0),
            ("380", 27.7, 37.8, "M2.6", 16.0, (10.0, 2.6), (2.3, 16.4), 4.0),
            ("540", 35.8, 50.0, "M3", 25.0, (13.0, 4.5), (3.17, 13.0), 5.0),
            // The 775's largest diameter is its shield's, 47.0 (42.1 bare).
            ("775", 47.0, 67.0, "M4", 29.0, (15.0, 4.4), (5.0, 18.2), 5.0),
        ] {
            let m = motor(key).unwrap();
            assert_eq!((m.kind, m.diameter, m.length, m.thread.name, m.face, m.boss, m.shaft, m.depth), (Kind::Can, diameter, length, thread, Face::Pair(spacing), boss, shaft, Some(depth)), "{key}");
        }
        // The FA-130's face has no holes; it is 15.1 across its flats.
        let fa130 = motor("130").unwrap();
        assert_eq!((fa130.diameter, fa130.flats, fa130.face), (20.1, 15.1, Face::None));
        // The 540, 550 and 775 have vents in their faces; the smaller cans none.
        assert!(["540", "550", "775"].iter().all(|k| motor(k).unwrap().vents) && !["180", "380", "445"].iter().any(|k| motor(k).unwrap().vents));
        // Pololu's drawings: the N20's 12 × 10 gearbox, 2 × M1.6 (pitch 0.35) 9.0 apart, a Ø3 shaft
        // 10 long on a Ø4 × 0.7 bushing, 25.6 long at most; the 25D's 2 × M3 17.0 apart, 6.0 deep,
        // a Ø4 shaft 12.5 long; the 37D's 6 × M3 on Ø31, 3.0 deep, its Ø6 shaft 22 long, 7.0 off
        // its centre on a Ø12 × 6 bushing.
        let n20 = motor("n20").unwrap();
        assert_eq!((n20.diameter, n20.flats, n20.length, n20.face, n20.thread.pitch, n20.boss, n20.shaft), (12.0, 10.0, 25.6, Face::Pair(9.0), 0.35, (4.0, 0.7), (3.0, 10.0)));
        let p25 = motor("25d").unwrap();
        assert_eq!((p25.diameter, p25.face, p25.thread.name, p25.depth, p25.shaft, p25.boss), (25.0, Face::Pair(17.0), "M3", Some(6.0), (4.0, 12.5), (7.0, 2.5)));
        let p37 = motor("37d").unwrap();
        assert_eq!((p37.diameter, p37.face, p37.depth, p37.shaft, p37.offset, p37.boss), (37.0, Face::Circle(6, 31.0), Some(3.0), (6.0, 22.0), 7.0, (12.0, 6.0)));
        // Adafruit's TT drawing: 70 long, 22.44 high, 18.6 thick, its holes 17.6 apart, a Ø5.4
        // shaft 8.7 out. Hobbywing's 4274: Ø42 × 74, a 5 mm shaft, holes 25.4 apart.
        let tt = motor("tt").unwrap();
        assert_eq!((tt.length, tt.flats, tt.diameter, tt.face, tt.shaft), (70.0, 22.44, 18.6, Face::Pair(17.6), (5.4, 8.7)));
        let bl = motor("4274").unwrap();
        assert_eq!((bl.diameter, bl.length, bl.shaft.0, bl.face), (42.0, 74.0, 5.0, Face::Cross(25.4, 25.4)));
    }

    #[test]
    fn the_gearmotors_shafts_are_the_standard_shafts() {
        // The plan's standard shafts (omicore::shaft): the N20's, 25D's and 37D's D shafts and the
        // TT's double D, the sizes a part bored for them takes.
        for (motor_key, shaft_key) in [("n20", "n20"), ("n20-clone", "n20"), ("25d", "25d"), ("37d", "37d"), ("tt", "tt")] {
            let shaft = crate::shaft::Standard::find(shaft_key).unwrap();
            assert_eq!(motor(motor_key).unwrap().shaft.0, shaft.size, "{motor_key}");
        }
    }

    #[test]
    fn a_custom_motor_is_a_round_can() {
        let m = custom(36.0, 50.0, 25.0, M3, 13.0, 3.175, 5.0);
        assert_eq!((m.key, m.kind, m.face, m.boss, m.shaft, m.depth), ("custom", Kind::Can, Face::Pair(25.0), (13.0, 2.0), (3.175, 10.0), Some(5.0)));
        // No holes, or no depth: none.
        let m = custom(36.0, 50.0, 0.0, M3, 13.0, 3.175, 0.0);
        assert_eq!((m.face, m.depth, m.bolts()), (Face::None, None, false));
    }
}
