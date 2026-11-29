//! Shafts, the plan's standard interfaces (docs/vehicle-parts-plan.md, section 4.3): the shafts
//! bought motors and robot kits have, the sections a printed shaft takes, the E-clip grooves a steel
//! shaft takes, and a shaft's strength in torsion. Pure geometry and tables, no host calls.
//!
//! A shaft prints lying along its axis, so its layers run along it and it is strong in torsion (the
//! RC notes, drivetrain.md, section 4: printed shafts snapped across their layers when printed
//! upright, and held when reprinted lying down). Its section is drawn about the axis with +Y up,
//! the print direction, and lies on a flat at the bottom: the "print flat". A hole whose axis lies
//! flat, the bore of a part printed on its side, is drawn the same way ([`lying_bore`]).
//!
//! "The RC notes" are the files in `docs/research/notes/Printable RC vehicle mechanics/`.

use crate::bore::{Bore, Shape};
use crate::kit::{teardrop, Tip};
use crate::outline::{polar, polygon, Outline, Piece, P};
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4, PI};

/// A shaft's section.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Profile {
    Round,
    /// Round with one flat, on top: a set screw bears on it.
    D,
    /// Round with two flats opposite each other: it goes into its bore two ways only, so the parts
    /// at its two ends stay in phase.
    DoubleD,
    /// Sized across its flats.
    Hex,
    /// Sized across its flats.
    Square,
    /// Round with a key of its own on top, as DIN 6885 sizes a parallel key for the diameter.
    Keyed,
    /// Round, then cut with SolidCraft's Shaft Spline (`shaft_spline.insert`).
    Spline,
}

impl Profile {
    pub const ALL: [Profile; 7] = [Profile::Round, Profile::D, Profile::DoubleD, Profile::Hex, Profile::Square, Profile::Keyed, Profile::Spline];

    /// Its key in a form: `double_d`.
    pub fn key(self) -> &'static str {
        match self {
            Profile::Round => "round",
            Profile::D => "d",
            Profile::DoubleD => "double_d",
            Profile::Hex => "hex",
            Profile::Square => "square",
            Profile::Keyed => "keyed",
            Profile::Spline => "spline",
        }
    }

    pub fn from_key(key: &str) -> Option<Profile> {
        Profile::ALL.into_iter().find(|p| p.key() == key)
    }

    /// The bore that takes it: `None` for a spline, whose bore SolidCraft's Shaft Spline cuts.
    pub fn bore_shape(self) -> Option<Shape> {
        Some(match self {
            Profile::Round => Shape::Round,
            Profile::D => Shape::D,
            Profile::DoubleD => Shape::DoubleD,
            Profile::Hex => Shape::Hex,
            Profile::Square => Shape::Square,
            Profile::Keyed => Shape::Keyway,
            Profile::Spline => return None,
        })
    }

    /// Whether a part on it turns with it: every profile but a plain round one.
    pub fn locks(self) -> bool {
        self != Profile::Round
    }

    /// How many ways round it goes into its bore: 1 for a D, a key or a spline with a master tooth,
    /// 2 for a double D. A telescoping shaft's two halves go together in phase only when this is 1
    /// or 2 (the RC notes, section 2: a hex can go 60° out, a square 90°).
    pub fn ways(self) -> u32 {
        match self {
            Profile::Round => 0,
            Profile::D | Profile::Keyed | Profile::Spline => 1,
            Profile::DoubleD => 2,
            Profile::Square => 4,
            Profile::Hex => 6,
        }
    }
}

/// A shaft's section, as made: its profile and size, and for a D or a double D its flat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Section {
    pub profile: Profile,
    /// The diameter, or the width across flats for a hex or a square.
    pub size: f64,
    /// For a D, the shaft across its flat; for a double D, between its flats. 0: automatic, as
    /// [`Bore::d_flat`] gives a motor's D (5 mm: 4.5) and 0.7 of the diameter for a double D.
    pub flat: f64,
}

/// The highest a round section's print flat may lie, from the axis, for slopes that lean `limit`
/// degrees from vertical at most: −r sin(limit). Above it, the arc just over the flat leans further.
pub fn round_bed(r: f64, limit: f64) -> f64 {
    -r * limit.to_radians().sin()
}

impl Section {
    pub fn new(profile: Profile, size: f64, flat: f64) -> Section {
        Section { profile, size, flat }
    }

    pub fn radius(&self) -> f64 {
        self.size / 2.0
    }

    /// A D's or a double D's flat as made: given, or automatic.
    pub fn across_flat(&self) -> f64 {
        if self.flat > 0.0 {
            return self.flat;
        }
        match self.profile {
            Profile::D => Bore::d_flat(self.size),
            Profile::DoubleD => 0.7 * self.size,
            _ => self.size,
        }
    }

    /// The bore this section goes into, with `clearance` added; for a spline, the round bore
    /// SolidCraft's Shaft Spline cuts its teeth into.
    pub fn bore(&self, clearance: f64) -> Bore {
        let shape = self.profile.bore_shape().unwrap_or(Shape::Round);
        let flat = if matches!(self.profile, Profile::D | Profile::DoubleD) { self.across_flat() } else { 0.0 };
        Bore { shape, size: self.size, flat, clearance }
    }

    /// The key on a keyed shaft: its width and how far it stands above the shaft, the depth of its
    /// hub's keyway (DIN 6885-1, as [`Bore::key`] gives them).
    pub fn key(&self) -> (f64, f64) {
        Bore { shape: Shape::Keyway, size: self.size, flat: 0.0, clearance: 0.0 }.key()
    }

    /// The farthest the section reaches from the axis.
    pub fn reach(&self) -> f64 {
        let r = self.radius();
        match self.profile {
            Profile::Hex => self.size / 3f64.sqrt(),
            Profile::Square => self.size / 2f64.sqrt(),
            Profile::Keyed => {
                let (b, t) = self.key();
                ((r + t).powi(2) + (b / 2.0).powi(2)).sqrt()
            }
            _ => r,
        }
    }

    /// The highest print flat the section can lie on, as a y below the axis, for slopes that lean
    /// `limit` degrees from vertical at most: a hex's or a square's bottom face, a double D's bottom
    /// flat when it is cut deep enough, else the round's ([`round_bed`]). A spline's lies through
    /// the bottom teeth, a tenth of the way in from their tips.
    pub fn bed(&self, limit: f64) -> f64 {
        let r = self.radius();
        match self.profile {
            Profile::Hex | Profile::Square => -self.size / 2.0,
            Profile::DoubleD => (-self.across_flat() / 2.0).max(round_bed(r, limit)),
            Profile::Spline => -0.9 * r,
            Profile::Round | Profile::D | Profile::Keyed => round_bed(r, limit),
        }
    }

    /// The radius of the largest circle about the axis inside the section lying on a flat at
    /// `bed`: what carries torque, on the safe side.
    pub fn inscribed(&self, bed: f64) -> f64 {
        let r = self.radius();
        let own = match self.profile {
            Profile::D => self.across_flat() - r,
            Profile::DoubleD => self.across_flat() / 2.0,
            Profile::Hex | Profile::Square => self.size / 2.0,
            // A printable spline's teeth are about a module tall: its root, some 0.8 of its size.
            Profile::Spline => 0.8 * r,
            Profile::Round | Profile::Keyed => r,
        };
        own.min(-bed)
    }

    /// The section as drawn about the axis, +Y up, lying on a flat at y = `bed` (below the axis,
    /// [`Section::bed`] or higher): a D's flat on top, a double D's flats top and bottom, a hex and
    /// a square on a face, a key on top. A spline is its round, for the Shaft Spline to cut. One
    /// closed run of arcs and lines.
    pub fn outline(&self, bed: f64) -> Outline {
        let r = self.radius();
        match self.profile {
            Profile::Hex => {
                let corner = self.size / 3f64.sqrt();
                let hex: Vec<P> = (0..6).map(|k| polar(corner, PI / 3.0 * f64::from(k))).collect();
                clip_below(&hex, bed)
            }
            Profile::Square => {
                let h = self.size / 2.0;
                clip_below(&[[h, -h], [h, h], [-h, h], [-h, -h]], bed)
            }
            Profile::Spline => vec![Piece::Circle { c: [0.0, 0.0], r }],
            Profile::Round => round_between(r, bed, None),
            Profile::D => round_between(r, bed, Some((self.across_flat() - r).min(r * 0.999))),
            Profile::DoubleD => round_between(r, bed.max(-self.across_flat() / 2.0), Some(self.across_flat() / 2.0)),
            Profile::Keyed => {
                let (b, t) = self.key();
                let half = b / 2.0;
                // Kept above the round's bottom, as `round_between` keeps it: one at or below it
                // would leave the arcs meeting at the bottom and the flat a line of no length.
                let bed = bed.max(-r * 0.999);
                let x = (r * r - bed * bed).max(0.0).sqrt();
                let foot = (r * r - half * half).max(0.0).sqrt();
                let a_bed = bed.atan2(x);
                let a_key = foot.atan2(half);
                vec![
                    Piece::Arc { c: [0.0, 0.0], a: polar(r, a_bed), b: polar(r, a_key) },
                    Piece::Line(vec![[half, foot], [half, r + t], [-half, r + t], [-half, foot]]),
                    Piece::Arc { c: [0.0, 0.0], a: polar(r, PI - a_key), b: polar(r, PI - a_bed) },
                    Piece::Line(vec![[-x, bed], [x, bed]]),
                ]
            }
        }
    }

    /// The torque the section carries at an allowable shear stress `tau` (MPa), lying on a flat at
    /// `bed`: τ π d³ / 16 over its inscribed circle (the RC notes, section 4), in N·m.
    pub fn torque_capacity(&self, tau: f64, bed: f64) -> f64 {
        let d = 2.0 * self.inscribed(bed);
        tau * PI * d.powi(3) / 16.0 / 1000.0
    }

    /// The shear stress `torque` (N·m) puts on the section lying on a flat at `bed`, in MPa.
    pub fn shear_stress(&self, torque: f64, bed: f64) -> f64 {
        let d = 2.0 * self.inscribed(bed);
        16.0 * torque * 1000.0 / (PI * d.powi(3))
    }
}

/// A round of radius `r` between a print flat at y = `bed` and, when given, a flat on top at y =
/// `top`: arcs and lines, counter-clockwise from the flat's right end.
fn round_between(r: f64, bed: f64, top: Option<f64>) -> Outline {
    let bed = bed.max(-r * 0.999);
    let x = (r * r - bed * bed).sqrt();
    let a_bed = bed.atan2(x);
    match top {
        None => vec![Piece::Arc { c: [0.0, 0.0], a: [x, bed], b: [-x, bed] }, Piece::Line(vec![[-x, bed], [x, bed]])],
        Some(y) => {
            let xt = (r * r - y * y).max(0.0).sqrt();
            let a_top = y.atan2(xt);
            vec![
                Piece::Arc { c: [0.0, 0.0], a: polar(r, a_bed), b: polar(r, a_top) },
                Piece::Line(vec![[xt, y], [-xt, y]]),
                Piece::Arc { c: [0.0, 0.0], a: polar(r, PI - a_top), b: polar(r, PI - a_bed) },
                Piece::Line(vec![[-x, bed], [x, bed]]),
            ]
        }
    }
}

/// A convex polygon with what lies below y = `bed` cut off, closed.
fn clip_below(corners: &[P], bed: f64) -> Outline {
    let n = corners.len();
    let mut out: Vec<P> = Vec::new();
    for i in 0..n {
        let (p, q) = (corners[i], corners[(i + 1) % n]);
        if p[1] >= bed - 1e-12 {
            out.push(p);
        }
        if (p[1] - bed) * (q[1] - bed) < -1e-18 {
            let t = (bed - p[1]) / (q[1] - p[1]);
            out.push([p[0] + t * (q[0] - p[0]), bed]);
        }
    }
    out.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9);
    vec![polygon(&out)]
}

/// The outline of `bore` in a part printed with the bore's axis lying flat, +Y up, about `centre`:
/// a round bore as a teardrop ([`teardrop`], pointed under 5 mm, its top stretched by half a
/// `layer`); a D or a double D with its flat on top, the arcs just under the flat at 45°; a hex with
/// a flat on top, a bridge [`crate::kit::hex_bridge`] long; a square turned to a diamond; a keyway
/// on top, the arcs up to it at 45°. So nothing overhangs more than 45° and every ceiling is a
/// bridge held at both ends. Nothing for no bore.
pub fn lying_bore(bore: &Bore, centre: P, layer: f64) -> Outline {
    if !bore.is_some() {
        return Vec::new();
    }
    let r = (bore.size + bore.clearance) / 2.0;
    let at = |pieces: Outline| crate::outline::moved(&pieces, crate::outline::Move::at(0.0, centre));
    // The arc's points at 45° either side of the top, where a 45° roof leaves it.
    let (right, left) = (polar(r, FRAC_PI_4), polar(r, 3.0 * FRAC_PI_4));
    let under = Piece::Arc { c: [0.0, 0.0], a: left, b: right };
    // From the 45° points, 45° lines up to a ceiling at y = `y`, if they reach it before meeting.
    let roof = |y: f64| -> Vec<P> {
        let x = (2.0 * r * FRAC_1_SQRT_2 - y).max(0.0);
        vec![right, [x, y], [-x, y], left]
    };
    match bore.shape {
        Shape::Round => {
            let tip = if 2.0 * r < 5.0 { Tip::Pointed } else { Tip::Truncated };
            at(teardrop(r, tip, layer / 2.0))
        }
        Shape::Hex => bore.outline(centre, 0.0),
        Shape::Square => bore.outline(centre, FRAC_PI_4),
        Shape::D | Shape::DoubleD => {
            // The flat, as Bore draws it: across the flat less the radius for a D, half the width
            // between the flats for a double D.
            let drawn = bore.outline([0.0, 0.0], 0.0);
            let top = drawn.iter().flat_map(|p| p.sample(0.01)).map(|p| p[1]).fold(f64::MIN, f64::max);
            if top <= r * FRAC_1_SQRT_2 + 1e-9 {
                // The arcs meet the flat at 45° or less already.
                return bore.outline(centre, 0.0);
            }
            if bore.shape == Shape::D {
                at(vec![under, Piece::Line(roof(top))])
            } else {
                // The bottom flat is a floor, as drawn.
                let x = (r * r - top * top).max(0.0).sqrt();
                let low = polar(r, -top.atan2(x));
                vec![
                    Piece::Arc { c: [0.0, 0.0], a: low, b: right },
                    Piece::Line(roof(top)),
                    Piece::Arc { c: [0.0, 0.0], a: left, b: [-low[0], low[1]] },
                    Piece::Line(vec![[-low[0], low[1]], low]),
                ]
                .into_iter()
                .map(|p| p.moved(crate::outline::Move::at(0.0, centre)))
                .collect()
            }
        }
        Shape::Keyway => {
            let (b, t) = bore.key();
            let half = (b + bore.clearance) / 2.0;
            let top = r + t + bore.clearance / 2.0;
            let y = 2.0 * r * FRAC_1_SQRT_2 - half;
            if half >= r * FRAC_1_SQRT_2 {
                return bore.outline(centre, 0.0);
            }
            if y >= top {
                // A large bore's 45° lines reach the keyway's top before its sides: the ceiling
                // is at its top, across it and a little past it.
                return at(vec![under, Piece::Line(roof(top))]);
            }
            at(vec![under, Piece::Line(vec![right, [half, y], [half, top], [-half, top], [-half, y], left])])
        }
    }
}

/// The longest ceiling of [`lying_bore`]'s outline: the bridge a slicer prints across its top. A
/// truncated teardrop's flat, a hex's top flat, a D's or a double D's top flat, a keyway's width;
/// 0 for a pointed teardrop or a diamond.
pub fn lying_bridge(bore: &Bore) -> f64 {
    if !bore.is_some() {
        return 0.0;
    }
    let r = (bore.size + bore.clearance) / 2.0;
    match bore.shape {
        Shape::Round if 2.0 * r < 5.0 => 0.0,
        Shape::Round => crate::kit::teardrop_flat(r),
        Shape::Square => 0.0,
        Shape::Hex => crate::kit::hex_bridge(bore.size + bore.clearance),
        Shape::Keyway => {
            // The keyway's width, or the roof's ceiling where its 45° lines reach the keyway's top
            // outside it ([`lying_bore`]).
            let (b, t) = bore.key();
            let top = r + t + bore.clearance / 2.0;
            (b + bore.clearance).max(2.0 * (2.0 * r * FRAC_1_SQRT_2 - top))
        }
        Shape::D | Shape::DoubleD => {
            let top = lying_bore(bore, [0.0, 0.0], 0.0).iter().flat_map(|p| p.sample(0.01)).map(|p| p[1]).fold(f64::MIN, f64::max);
            let flat: Vec<f64> = lying_bore(bore, [0.0, 0.0], 0.0).iter().flat_map(|p| p.sample(0.01)).filter(|p| (p[1] - top).abs() < 1e-9).map(|p| p[0]).collect();
            flat.iter().fold(f64::MIN, |a, &b| a.max(b)) - flat.iter().fold(f64::MAX, |a, &b| a.min(b))
        }
    }
}

/// A bought shaft of the plan's standard interfaces (section 4.3), and of the motors the Omi
/// plugins mount.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Standard {
    pub key: &'static str,
    pub name: &'static str,
    pub shape: Shape,
    pub size: f64,
    /// A D across its flat, a double D between its flats; 0 for the others.
    pub flat: f64,
}

const fn standard(key: &'static str, name: &'static str, shape: Shape, size: f64, flat: f64) -> Standard {
    Standard { key, name, shape, size, flat }
}

/// The plan's standard shafts (section 4.3, from the RC notes, drivetrain.md, section 4), with the
/// stepper shafts omicore's bore tips name.
pub const STANDARD: [Standard; 10] = [
    standard("rc-3.175", "RC motor, 3.175 mm (1/8 in)", Shape::Round, 3.175, 0.0),
    standard("rc-5", "RC motor, 5 mm", Shape::Round, 5.0, 0.0),
    standard("n20", "N20 gearmotor, 3 mm D (2.5)", Shape::D, 3.0, 2.5),
    standard("25d", "25D gearmotor, 4 mm D (3.5)", Shape::D, 4.0, 3.5),
    standard("37d", "37D gearmotor, 6 mm D (5.4)", Shape::D, 6.0, 5.4),
    standard("tt", "TT gearmotor, 5.4 mm double D (3.7)", Shape::DoubleD, 5.4, 3.7),
    standard("nema17", "NEMA 17 stepper, 5 mm D (4.5)", Shape::D, 5.0, 4.5),
    standard("28byj", "28BYJ-48 stepper, 5 mm double D (3)", Shape::DoubleD, 5.0, 3.0),
    standard("hex-5", "5 mm hex (REV)", Shape::Hex, 5.0, 0.0),
    // ½" hex, its corners turned to 13.75 so it runs in a round bearing (REV, in the RC notes).
    standard("hex-half", "1/2 in hex (FRC)", Shape::Hex, 12.7, 0.0),
];

impl Standard {
    pub fn find(key: &str) -> Option<Standard> {
        STANDARD.into_iter().find(|s| s.key == key)
    }

    /// Its bore, with `clearance` added.
    pub fn bore(&self, clearance: f64) -> Bore {
        Bore { shape: self.shape, size: self.size, flat: self.flat, clearance }
    }
}

/// A DIN 6799 retaining washer (E-clip): its size is the groove's diameter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EClip {
    /// The groove's diameter, d2: the clip's size.
    pub groove: f64,
    /// The shafts it is for, d1 from and to.
    pub shafts: (f64, f64),
    /// The groove's width, m.
    pub width: f64,
    /// The clip's thickness, s.
    pub thickness: f64,
    /// The clip's outer diameter, d3.
    pub outer: f64,
    /// The least distance from the groove to the shaft's end, n.
    pub margin: f64,
}

const fn eclip(groove: f64, shafts: (f64, f64), width: f64, thickness: f64, outer: f64, margin: f64) -> EClip {
    EClip { groove, shafts, width, thickness, outer, margin }
}

/// DIN 6799 E-clips, from Westfield Fasteners' table (the RC notes, drivetrain.md, section 4, and
/// structure_printing.md, section 3, which agree to 8 mm).
pub const ECLIPS: [EClip; 13] = [
    eclip(1.2, (1.4, 2.0), 0.34, 0.3, 3.25, 0.6),
    eclip(1.5, (2.0, 2.5), 0.44, 0.4, 4.25, 0.8),
    eclip(1.9, (2.5, 3.0), 0.54, 0.5, 4.80, 1.0),
    eclip(2.3, (3.0, 4.0), 0.64, 0.6, 6.30, 1.0),
    eclip(3.2, (4.0, 5.0), 0.64, 0.6, 7.30, 1.0),
    eclip(4.0, (5.0, 7.0), 0.74, 0.7, 9.30, 1.2),
    eclip(5.0, (6.0, 8.0), 0.74, 0.7, 11.30, 1.2),
    eclip(6.0, (7.0, 9.0), 0.74, 0.7, 12.30, 1.2),
    eclip(7.0, (8.0, 11.0), 0.94, 0.9, 14.30, 1.5),
    eclip(8.0, (9.0, 12.0), 1.05, 1.0, 16.30, 1.8),
    eclip(9.0, (10.0, 14.0), 1.15, 1.1, 18.80, 2.0),
    eclip(10.0, (11.0, 15.0), 1.25, 1.2, 20.40, 2.0),
    eclip(12.0, (13.0, 18.0), 1.35, 1.3, 23.40, 2.5),
];

/// The E-clip for a shaft of diameter `d`: the largest whose shafts take it, so the clip whose
/// range starts at `d` (the RC notes: 2.3 on a 3 mm shaft, 3.2 on 4 mm, 4 on 5 mm). `None` outside
/// 1.4 to 18 mm.
pub fn eclip_for(d: f64) -> Option<EClip> {
    ECLIPS.into_iter().rev().find(|c| c.shafts.0 - 1e-9 <= d && d <= c.shafts.1 + 1e-9)
}

/// The allowable shear stress of a printed shaft lying along its axis (MPa): 20, in the plan's
/// 15 to 25 (section 6.2, a proposal: no test data), a third of the 62 MPa a heat-treated, solid PLA
/// shaft broke at (the RC notes, section 4).
pub const PRINTED_SHEAR: f64 = 20.0;

/// The allowable shear stress used for a bought steel shaft (MPa): 150, a proposal (the notes found
/// no sourced value) well under silver steel's or a hardened RC shaft's shear strength.
pub const STEEL_SHEAR: f64 = 150.0;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outline::{enclosed_area, loops};

    fn points(o: &Outline) -> Vec<P> {
        o.iter().flat_map(|p| p.sample(0.002)).collect()
    }

    fn lowest(o: &Outline) -> f64 {
        points(o).iter().map(|p| p[1]).fold(f64::MAX, f64::min)
    }

    fn highest(o: &Outline) -> f64 {
        points(o).iter().map(|p| p[1]).fold(f64::MIN, f64::max)
    }

    /// The steepest any downward-facing edge of a closed counter-clockwise outline leans from
    /// vertical, in degrees, leaving out the edges on the bed (at the lowest y) and the ceilings
    /// (horizontal, held at both ends: bridges).
    fn steepest_overhang(o: &Outline) -> f64 {
        let ring = &loops(o, 0.002)[0];
        let bed = lowest(o);
        let ccw = crate::outline::area(ring) > 0.0;
        let mut worst: f64 = 0.0;
        for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let len = dx.hypot(dy);
            if len < 1e-9 || ((a[1] - bed).abs() < 1e-9 && (b[1] - bed).abs() < 1e-9) {
                continue;
            }
            // The outward normal of a counter-clockwise ring is the edge turned clockwise: its y.
            let ny = if ccw { -dx / len } else { dx / len };
            if ny < -1e-9 && dy.abs() > 1e-9 {
                // Facing down, not flat: its lean from vertical.
                worst = worst.max((-ny).asin().to_degrees());
            }
        }
        worst
    }

    #[test]
    fn a_shaft_lies_on_a_flat_where_its_round_leans_45_degrees() {
        let s = Section::new(Profile::Round, 6.0, 0.0);
        let bed = s.bed(45.0);
        assert!((bed + 3.0 * FRAC_1_SQRT_2).abs() < 1e-12);
        let o = s.outline(bed);
        assert_eq!(loops(&o, 0.01).len(), 1);
        assert!((lowest(&o) - bed).abs() < 1e-9 && (highest(&o) - 3.0).abs() < 1e-5);
        assert!(steepest_overhang(&o) <= 45.0 + 1e-6, "{}", steepest_overhang(&o));
        // The circle less the segment under the flat, 0.293 r deep.
        let h = 3.0 + bed;
        let segment = 9.0 * ((3.0 - h) / 3.0).acos() - (3.0 - h) * (6.0 * h - h * h).sqrt();
        assert!((enclosed_area(&o, 0.0005) - (PI * 9.0 - segment)).abs() < 1e-3);
        // A printer that holds 60° lies a round on a narrower flat.
        assert!(s.bed(60.0) < bed);
    }

    #[test]
    fn every_profile_prints_lying_on_its_flat() {
        for profile in Profile::ALL {
            if profile == Profile::Spline {
                continue;
            }
            let s = Section::new(profile, 8.0, 0.0);
            let bed = s.bed(45.0);
            let o = s.outline(bed);
            assert_eq!(loops(&o, 0.01).len(), 1, "{profile:?}");
            assert!((lowest(&o) - bed).abs() < 1e-6, "{profile:?}: lies on {bed}, lowest {}", lowest(&o));
            assert!(steepest_overhang(&o) <= 45.0 + 1e-6, "{profile:?}: {}", steepest_overhang(&o));
            assert!(s.reach() + 1e-9 >= points(&o).iter().map(|p| p[0].hypot(p[1])).fold(0.0, f64::max), "{profile:?}");
            // The flat it lies on is what carries torque, at most.
            assert!(s.inscribed(bed) <= -bed + 1e-9 && s.inscribed(bed) > 0.0, "{profile:?}");
        }
        // A D's flat is on top: 5 mm, 4.5 across it.
        let d = Section::new(Profile::D, 5.0, 0.0);
        assert!((highest(&d.outline(d.bed(45.0))) - 2.0).abs() < 1e-9);
        // A double D cut 0.7 lies on its own bottom flat; one cut shallower on a deeper one.
        let dd = Section::new(Profile::DoubleD, 6.0, 0.0);
        assert!((dd.bed(45.0) + 2.1).abs() < 1e-12);
        let shallow = Section::new(Profile::DoubleD, 6.0, 5.0);
        assert!((shallow.bed(45.0) - round_bed(3.0, 45.0)).abs() < 1e-12);
        assert!((highest(&shallow.outline(shallow.bed(45.0))) - 2.5).abs() < 1e-9);
        // A keyed shaft's key stands on top: 8 mm, a 2 × 1 key.
        let k = Section::new(Profile::Keyed, 8.0, 0.0);
        assert_eq!(k.key(), (2.0, 1.0));
        assert!((highest(&k.outline(k.bed(45.0))) - 5.0).abs() < 1e-9);
        // A hex lies on a face, af/2 below the axis.
        assert_eq!(Section::new(Profile::Hex, 6.0, 0.0).bed(45.0), -3.0);
        // A flat asked for below a round's bottom is kept on it, the outline closed: a keyed
        // shaft's as a round's.
        for profile in [Profile::Round, Profile::Keyed] {
            let s = Section::new(profile, 8.0, 0.0);
            let o = s.outline(-5.0);
            assert_eq!(loops(&o, 0.01).len(), 1, "{profile:?}");
            assert!((lowest(&o) + 3.996).abs() < 1e-9, "{profile:?}: {}", lowest(&o));
        }
    }

    #[test]
    fn a_stepped_shaft_lies_its_sections_on_one_flat() {
        // A 6 mm hex lying on the flat a 5 mm journal needs is cut flat 1.23 mm higher.
        let journal = Section::new(Profile::Round, 5.0, 0.0);
        let bed = journal.bed(45.0);
        let hex = Section::new(Profile::Hex, 6.0, 0.0);
        let o = hex.outline(bed);
        assert!((lowest(&o) - bed).abs() < 1e-9);
        assert!(steepest_overhang(&o) <= 45.0);
        assert!(hex.inscribed(bed) < 3.0 && (hex.inscribed(bed) + bed).abs() < 1e-12);
    }

    #[test]
    fn torsion_follows_the_cube_of_the_diameter() {
        // 16 T / (π d³): a 6 mm round carries 0.848 N·m at 20 MPa; lying on its flat, less.
        let s = Section::new(Profile::Round, 6.0, 0.0);
        let full = PRINTED_SHEAR * PI * 216.0 / 16.0 / 1000.0;
        assert!((s.torque_capacity(PRINTED_SHEAR, -3.0) - full).abs() < 1e-12);
        let bed = s.bed(45.0);
        let on_flat = s.torque_capacity(PRINTED_SHEAR, bed);
        assert!((on_flat - full * FRAC_1_SQRT_2.powi(3)).abs() < 1e-9);
        assert!((s.shear_stress(on_flat, bed) - PRINTED_SHEAR).abs() < 1e-9);
        // Twice the diameter, eight times the torque.
        let big = Section::new(Profile::Round, 12.0, 0.0);
        assert!((big.torque_capacity(PRINTED_SHEAR, -6.0) / full - 8.0).abs() < 1e-9);
    }

    #[test]
    fn a_lying_bore_has_45_degree_roofs_and_short_bridges() {
        let c = 0.35;
        // Keyways of 75 and 150 mm: past about 72 mm (65 without clearance) the 45° lines reach the
        // keyway's top before its sides.
        for (shape, size, flat) in [
            (Shape::Round, 6.0, 0.0),
            (Shape::Round, 3.0, 0.0),
            (Shape::D, 5.0, 4.5),
            (Shape::DoubleD, 6.0, 0.0),
            (Shape::DoubleD, 6.0, 5.0),
            (Shape::Hex, 6.0, 0.0),
            (Shape::Square, 6.0, 0.0),
            (Shape::Keyway, 8.0, 0.0),
            (Shape::Keyway, 75.0, 0.0),
            (Shape::Keyway, 150.0, 0.0),
        ] {
            let bore = Bore { shape, size, flat, clearance: c };
            let o = lying_bore(&bore, [0.0, 0.0], 0.2);
            assert_eq!(loops(&o, 0.01).len(), 1, "{shape:?}");
            // The hole's material is outside: its ceiling is what leans, seen from inside. Every
            // edge of the ring above the centre leans 45° or less from vertical, or is flat.
            let ring = &loops(&o, 0.002)[0];
            for i in 0..ring.len() {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                if a[1] > 1e-6 && b[1] > 1e-6 {
                    let (dx, dy) = ((b[0] - a[0]).abs(), (b[1] - a[1]).abs());
                    assert!(dy < 1e-9 || dx <= dy * (1.0 + 1e-6), "{shape:?}: {a:?} {b:?}");
                }
            }
            // It holds the bore: as large, and as far round.
            assert!(enclosed_area(&o, 0.0005) + 1e-6 >= enclosed_area(&bore.outline([0.0, 0.0], 0.0), 0.0005), "{shape:?}");
            assert!(crate::outline::reach(&o) + 1e-6 >= bore.reach(), "{shape:?}");
            assert!(lying_bridge(&bore) <= (size + c) * 0.75, "{shape:?}: {}", lying_bridge(&bore));
        }
        // A D's flat stays where it bears: on top, 2.175 above the centre with 0.35 of clearance.
        let d = Bore { shape: Shape::D, size: 5.0, flat: 4.5, clearance: c };
        assert!((highest(&lying_bore(&d, [0.0, 0.0], 0.2)) - (4.5 + c - (5.0 + c) / 2.0)).abs() < 1e-9);
        // A small round is a pointed teardrop, no bridge; a large one truncated, 0.828 r.
        assert_eq!(lying_bridge(&Bore::round(3.0, c)), 0.0);
        assert!((lying_bridge(&Bore::round(6.0, c)) - 0.828 * 3.175).abs() < 0.01);
        // A hex's top flat, af / √3.
        assert!((lying_bridge(&Bore { shape: Shape::Hex, size: 6.0, flat: 0.0, clearance: c }) - 6.35 / 3f64.sqrt()).abs() < 1e-9);
        // A keyway's own width; a 75 mm one's roof meets its top a little outside it, and the
        // ceiling there is the bridge: 2 (r √2 − top), with r 37.675 and the top at 42.75.
        assert!((lying_bridge(&Bore { shape: Shape::Keyway, size: 8.0, flat: 0.0, clearance: c }) - 2.35).abs() < 1e-9);
        let large = Bore { shape: Shape::Keyway, size: 75.0, flat: 0.0, clearance: c };
        assert!((lying_bridge(&large) - 2.0 * (37.675 * 2f64.sqrt() - 42.75)).abs() < 1e-9 && lying_bridge(&large) > 20.35);
        assert!((highest(&lying_bore(&large, [0.0, 0.0], 0.2)) - 42.75).abs() < 1e-9);
        assert!(lying_bore(&Bore::NONE, [0.0, 0.0], 0.2).is_empty());
    }

    #[test]
    fn standard_shafts_and_eclips() {
        let n20 = Standard::find("n20").unwrap();
        assert_eq!((n20.shape, n20.size, n20.flat), (Shape::D, 3.0, 2.5));
        assert_eq!(STANDARD.iter().filter(|s| s.shape == Shape::DoubleD).count(), 2);
        assert!(Standard::find("rc-3.175").unwrap().bore(0.2).reach() > 1.58);
        // The clip whose range starts at the shaft: 2.3 on 3 mm, 3.2 on 4 mm, 4 on 5 mm, 5 on 6 mm.
        for (d, groove) in [(3.0, 2.3), (4.0, 3.2), (5.0, 4.0), (6.0, 5.0), (8.0, 7.0), (2.0, 1.5)] {
            assert_eq!(eclip_for(d).map(|c| c.groove), Some(groove), "{d}");
        }
        assert_eq!(eclip_for(1.0), None);
        assert_eq!(eclip_for(20.0), None);
        for c in ECLIPS {
            assert!(c.groove < c.shafts.0 && c.outer > c.shafts.1 && c.width > c.thickness, "{c:?}");
        }
        for p in Profile::ALL {
            assert_eq!(Profile::from_key(p.key()), Some(p));
        }
        assert_eq!(Profile::DoubleD.ways(), 2);
        assert!(!Profile::Round.locks() && Profile::Hex.locks());
    }

    #[test]
    fn standard_shafts_and_eclips_are_their_sources() {
        // The plan, section 4.3: RC motor shafts 3.175 and 5; the N20's 3 mm D (2.5 across the
        // flat), the 25D's 4 (3.5), the 37D's 6 (5.4), the TT's 5.4 double D (3.7); the ½" hex.
        for (key, shape, size, flat) in [
            ("rc-3.175", Shape::Round, 3.175, 0.0),
            ("rc-5", Shape::Round, 5.0, 0.0),
            ("25d", Shape::D, 4.0, 3.5),
            ("37d", Shape::D, 6.0, 5.4),
            ("tt", Shape::DoubleD, 5.4, 3.7),
            ("hex-half", Shape::Hex, 12.7, 0.0),
        ] {
            let s = Standard::find(key).unwrap();
            assert_eq!((s.shape, s.size, s.flat), (shape, size, flat), "{key}");
        }
        // Westfield's DIN 6799 table (the RC notes, drivetrain.md, section 4): the groove, the
        // shafts, the groove's width, the clip's thickness and outside, the margin to the end.
        for (groove, shafts, width, thickness, outer, margin) in [
            (1.2, (1.4, 2.0), 0.34, 0.3, 3.25, 0.6),
            (3.2, (4.0, 5.0), 0.64, 0.6, 7.30, 1.0),
            (7.0, (8.0, 11.0), 0.94, 0.9, 14.30, 1.5),
            (12.0, (13.0, 18.0), 1.35, 1.3, 23.40, 2.5),
        ] {
            let c = ECLIPS.into_iter().find(|c| c.groove == groove).unwrap();
            assert_eq!(c, EClip { groove, shafts, width, thickness, outer, margin }, "{groove}");
        }
    }
}
