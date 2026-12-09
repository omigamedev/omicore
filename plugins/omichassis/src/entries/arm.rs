//! Suspension arms (plan, section 6.2, `arm`; the visual plan's `arm` card): lower and upper A-arms
//! for a double wishbone and trailing arms, each with the pivot mount that holds its hinge pin on
//! the building-block grid. The pin is printed, a bought steel pin or a screw; the arm turns on it
//! in its printed bore or in bought flanged bearings. Shock holes and the outer ball cup or pin
//! clevis go along the arm.
//!
//! An A-arm prints flat, as it is used, so bending stays in the layer plane; its hinge bore lies
//! flat as a teardrop in a thick boss (the known weak spot of printed arms, so the boss has three
//! lines of wall or more). An upper arm prints the other way up, its cup opening down in the car.
//! A trailing arm prints on its side, so both its bores stand upright and round. The mount stands
//! on its base, its ears' holes teardrops along the pin, tilted by the pin's yaw and pitch.

use super::balljoint::{ball_of, check_cup, cup_boss, cup_cavity, Ball};
use super::{declare, deg, extrude, joints_field, mm, note, readme, sized, slab, Ctx, Hand, Op};
use crate::geometry::{cross, round, unit, V3};
use crate::grain;
use crate::grid::Grid;
use crate::hardware::{Bearing, Clearance, Size, BEARINGS};
use crate::kit::{teardrop, tearslot, Tip};
use crate::model::{Place, Run};
use crate::outline::{moved, Move, Piece, P};
use crate::parts::{arch, circle, cut_circle, hull, pilot, pin_section, Cup, Retainer, PIN_FLAT};
use crate::schema::{choice, flag, int, num, opt, Entry, Opt, Params, When};
use crate::sketch::Plane;
use crate::wheel::Hex;
use crate::{Failure, Host};
use omicore::balljoint::HINGE_PIN;
use serde_json::{json, Value};
use std::f64::consts::{FRAC_PI_2, PI};

const TYPES: [Opt; 3] = [
    opt("lower", "Lower A-arm").tip("The lower wishbone: two inner pivots on one hinge pin, a cup or a pin clevis at its outer end, shock holes along it").image("pictures/arm-lower.png"),
    opt("upper", "Upper A-arm").tip("The upper wishbone: printed the other way up, its cup opening down onto the knuckle's upper ball").image("pictures/arm-upper.png"),
    opt("trailing", "Trailing arm").tip("An arm that swings about a pivot across the car, the wheel's axle in its far end: printed on its side, both bores upright").image("pictures/arm-trailing.png"),
];

const OUTERS: [Opt; 2] = [
    opt("cup", "Ball cup").tip("A snap cup for the knuckle's ball stud: a ball-joint upright turns and swings in it").image("pictures/outer-cup.png"),
    opt("pin", "Pin clevis").tip("Two lugs and a hinge pin across them for a C-hub or a hub carrier's boss, as RC buggies have").image("pictures/outer-pin.png"),
];

const PINS: [Opt; 3] = [
    opt("printed", "Printed pin").tip("A pin printed lying on a flat, with a head, held by a printed C-clip in a groove at its far end, or by filament or a 1 mm wire through it where it is thick enough").image("pictures/pin-printed.png"),
    opt("steel", "Steel pin").tip("A bought RC hinge pin, held by E-clips: the strongest").image("pictures/pin-steel.png"),
    opt("screw", "Screw").tip("An M3 or M4 socket screw as the pin, with a nylon-insert nut: the printed RC cars' way").image("pictures/pin-screw.png"),
];

const BUSHINGS: [Opt; 2] = [
    opt("printed", "Printed bore").tip("The arm turns on the pin in its own bore, a sliding fit").image("pictures/bushing-printed.png"),
    opt("bearing", "Flanged bearings").tip("A bought flanged ball bearing at each end of each bore: no slop, and no wear").image("pictures/bushing-bearing.png"),
];

const AXLE_BEARINGS: [Opt; 2] = [
    opt("printed", "Printed bushing").tip("The axle turns in the arm's bore, a sliding fit"),
    opt("ball", "Ball bearings").tip("Two bought bearings in seats, one at each face: the largest from the table for the axle"),
];

pub fn entry() -> Entry {
    let a_arm = || When::NoneOf("type", &["trailing"]);
    let cup = || a_arm().and(When::NoneOf("outer", &["pin"]));
    let mut f = vec![
        choice("type", "Arm", "lower", &TYPES).help("Which arm: the lower or upper wishbone of a double wishbone, or a trailing arm").link(readme::ARMS).section("Arm"),
        num("length", "Length (mm, 0 = from the scale)", 0.0, 0.0, 250.0)
            .help("From the hinge pin's axis to the outer pivot, in mm: the cup's ball, the clevis pin or the axle. 0: at 1/10, 70 for a lower arm, 55 for an upper one, 80 for a trailing arm, and at least as long as its two ends and its shock holes need")
            .link(readme::ARMS),
        num("spacing", "Inner pivot spacing (mm, 0 = from the scale)", 0.0, 0.0, 120.0)
            .help("How long the arm's inner boss is along the hinge pin, between the mount's ears, in mm: wider resists twist. 0: 30 at 1/10 for an A-arm, 16 for a trailing arm's width"),
        num("thickness", "Thickness (mm, 0 = from the scale)", 0.0, 0.0, 15.0).help("The arm's plate, in mm, in whole layers: 6 at 1/10. Its bosses are thicker where the pin needs it"),
        choice("outer", "Outer end", "cup", &OUTERS).help("What the arm's outer end carries: a ball cup for a ball-joint upright, or a pin clevis for a C-hub").link(readme::ARMS).section("Outer end").when(a_arm()),
    ];
    // The cup's ball, as the ball joint's form has it.
    let joint = super::balljoint::entry();
    for key in ["ball", "diameter", "bought_ball", "seat", "lip"] {
        let field = joint.field(key).expect("the ball joint's field").clone();
        let when = match key {
            "diameter" => When::NoneOf("ball", &["bought"]).and(cup()),
            "bought_ball" => When::Is("ball", "bought").and(cup()),
            _ => cup(),
        };
        f.push(super::balljoint::with_when(field, when));
    }
    f.extend([
        choice("pin", "Hinge pin", "printed", &PINS).help("What the arm swings on: a printed pin, a bought steel pin or a screw").link(readme::PIVOTS).section("Pivot"),
        num("pin_diameter", "Pin Ø (mm, 0 = from the scale)", 0.0, 0.0, 8.0).help("The hinge pin's diameter, in mm. 0: 3 at 1/10, 4 at 1/8 (Arrma's 4 mm pins), a printed pin 2.5 or more; for a screw the M3 or the M4, and on bearings a flanged bearing's bore, whichever is nearest. A screw pin is M3 or M4").link(readme::PIVOTS),
        choice("bushing", "Arm turns in", "printed", &BUSHINGS).help("What the arm's bore turns on the pin with: the printed bore itself, or bought flanged bearings").link(readme::PIVOTS),
        num("yaw", "Pin yaw (°)", 0.0, -15.0, 15.0).help("The hinge pin turned in plan view, degrees: the arm's sweep, which sets toe as RC pin inserts do. The mount stays square to the grid").when(a_arm()),
        num("pitch", "Pin pitch (°)", 0.0, -15.0, 15.0).help("The hinge pin tilted along the car, degrees, its front up: anti-squat at the rear, kick-up at the front, as RC inserts set them").when(a_arm()),
        int("shocks", "Shock holes", 3, 0, 6).help("How many holes along the arm take the shock's lower ball stud or screw, an M3 thread each. More holes, more settings").link(readme::SEATS).section("Shocks"),
        choice("axle_bearing", "Axle turns in", "printed", &AXLE_BEARINGS).help("What the wheel's axle turns in at the trailing arm's far end: a printed bushing, or two ball bearings").link(readme::AXLES).section("Axle").when(When::Is("type", "trailing")),
        super::knuckle::hex_field().when(When::Is("type", "trailing")),
        flag("mount", "Build its pivot mount", true).help("Makes the mount that holds the hinge pin: a base with the grid's holes and two ears either side of the arm's boss").link(readme::MOUNTS).section("Mount"),
        crate::grid::grid_field().link(readme::MOUNTS).when(When::NotOff("mount")),
        joints_field("Joints: the arm swings on its pin", "A revolute joint about the hinge pin, held to the mount, so the arm swings through its travel. Clear it to place the parts only"),
    ]);
    declare("arm", "Suspension arm", "Arm", f)
}

/// The arm's type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Lower,
    Upper,
    Trailing,
}

/// How the arm is held on its pin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pin {
    Printed,
    Steel,
    Screw(Size),
}

/// A hinge pin and what it turns in: the pin's diameter, the holes drawn for it (the mount's ears
/// hold it, the arm turns on it), and the bearings when bought.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pivot {
    pub pin: Pin,
    pub diameter: f64,
    /// The mount's holes, as drawn.
    pub held: f64,
    /// The arm's bore, as drawn: the pin's sliding fit, or the clearance through bearings.
    pub bore: f64,
    /// Flanged bearings at the bore's ends: the bearing and its seat as drawn.
    pub bearing: Option<(Bearing, f64)>,
}

/// The pivot the form asks for. `room` is the most a bearing's outside may be.
pub fn pivot_of(p: &Params, ctx: &Ctx) -> Result<Pivot, Failure> {
    let pr = &ctx.printer;
    // From the scale, a pin its parts take: a printed one 2.5 mm and up, a steel one 2 and up, a
    // screw an M3 or an M4, and on flanged bearings their bore; of those, the nearest the scale's
    // hinge pin.
    let d = if p.num("pin_diameter") > 0.0 {
        p.num("pin_diameter")
    } else {
        let (screw, least) = match p.choice("pin") {
            "screw" => (true, 3.0),
            "steel" => (false, 2.0),
            _ => (false, 2.5),
        };
        let want = HINGE_PIN * ctx.scale.factor();
        let bores: Vec<f64> = if p.choice("bushing") == "bearing" {
            BEARINGS.iter().filter(|b| b.flange_shielded.is_some()).map(|b| b.bore).collect()
        } else if screw {
            vec![3.0, 4.0]
        } else {
            Vec::new()
        };
        let takes = |bore: &f64| *bore >= least - 1e-9 && (!screw || (bore - 3.0).abs() < 1e-9 || (bore - 4.0).abs() < 1e-9);
        bores.into_iter().filter(takes).min_by(|a, b| (a - want).abs().total_cmp(&(b - want).abs())).unwrap_or_else(|| ctx.scale.size(HINGE_PIN, least, 0.5))
    };
    let pin = match p.choice("pin") {
        "steel" => Pin::Steel,
        "screw" => match d {
            x if (x - 3.0).abs() < 1e-9 => Pin::Screw(Size::M3),
            x if (x - 4.0).abs() < 1e-9 => Pin::Screw(Size::M4),
            _ => return Err(Failure::Input("pin_diameter", format!("is {} mm: a screw pin is M3 or M4, 3 or 4 mm", mm(d)))),
        },
        _ => Pin::Printed,
    };
    if pin == Pin::Printed && d < 2.5 {
        return Err(Failure::Input("pin_diameter", format!("is {} mm: a printed pin under 2.5 mm is weak across its layers; use a steel pin", mm(d))));
    }
    let held = match pin {
        Pin::Screw(size) => ctx.hole(size.clearance(Clearance::Fine)),
        _ => ctx.hole(d + pr.fit_snug),
    };
    let bearing = if p.choice("bushing") == "bearing" {
        // The smallest flanged bearing on the pin: the boss stays slim.
        let b = BEARINGS.iter().filter(|b| (b.bore - d).abs() < 1e-9 && b.flange_shielded.is_some()).min_by(|a, b| a.outer.total_cmp(&b.outer)).ok_or_else(|| {
            Failure::Input("bushing", format!("finds no flanged bearing for a {} mm pin in the table: a printed bore, or a 3, 4 or 5 mm pin", mm(d)))
        })?;
        Some((*b, ctx.hole(b.outer + pr.fit_snug)))
    } else {
        None
    };
    let bore = match bearing {
        Some(_) => ctx.hole(d + pr.fit_loose),
        None => ctx.hole(d + pr.fit_sliding),
    };
    Ok(Pivot { pin, diameter: d, held, bore, bearing })
}

impl Pivot {
    /// The radius a boss round this pivot needs: three printed lines round the bore, or 1.2 round
    /// a bearing's seat.
    pub fn boss(&self, line: f64) -> f64 {
        match self.bearing {
            Some((_, seat)) => seat / 2.0 + 1.2,
            None => self.bore / 2.0 + 3.0 * line,
        }
    }

    pub fn describe(&self, length: f64) -> Value {
        let pin = match self.pin {
            Pin::Printed => json!({"kind": "printed", "diameter_mm": self.diameter, "length_mm": round(length)}),
            Pin::Steel => json!({"kind": "steel", "diameter_mm": self.diameter, "length_mm": round(length)}),
            Pin::Screw(size) => json!({"kind": "screw", "size": size.name(), "length_mm": round(length)}),
        };
        let mut out = json!({"pin": pin, "held_in_mm": round(self.held), "bore_mm": round(self.bore)});
        if let Some((b, seat)) = self.bearing {
            out["bearings"] = json!({"bearing": flanged(b.name), "size": format!("{} × {} × {}", b.bore, b.outer, b.width_shielded), "seat_mm": round(seat)});
        }
        out
    }

    /// The pin's hardware, `length` long between the ears' outer faces, for the reply.
    pub fn hardware(&self, length: f64, count: usize, ctx: &Ctx, out: &mut Vec<String>) {
        match self.pin {
            Pin::Printed => match PinRetainer::of(self.diameter, ctx) {
                PinRetainer::Filament(_) => out.push(format!("{count} × 1.75 mm filament, 6 mm, through the printed pin's end")),
                PinRetainer::Wire(_) => out.push(format!("{count} × 1 mm wire or R-clip through the printed pin's end")),
                PinRetainer::Clip(_) => out.push(format!("{count} × printed C-clip, snapped into the groove round the printed pin's end against the ear (printed with it)")),
                PinRetainer::Bare => out.push(format!("{count} × printed pin, held by its fit alone: too thin for a retainer's hole or a clip's groove (see the warnings)")),
            },
            Pin::Steel => out.push(format!("{count} × steel hinge pin Ø{} × {}, with 2 E-clips each", mm(self.diameter), standard(length + 2.0))),
            Pin::Screw(size) => {
                let nut = crate::hardware::Nut::Din985.dims(size).map_or(4.0, |n| n.height);
                out.push(format!("{count} × {} × {} socket head screw (ISO 4762), and a nylon-insert nut (DIN 985)", size.name(), standard(length + nut + 1.0)));
            }
        }
        if let Some((b, _)) = self.bearing {
            out.push(format!("{} × flanged bearing {} ({} × {} × {})", 2 * count, flanged(b.name), b.bore, b.outer, b.width_shielded));
        }
    }
}

/// A bearing's flanged and shielded name: MR63 is MF63ZZ, 683 is F683ZZ.
pub fn flanged(name: &str) -> String {
    match name.strip_prefix("MR") {
        Some(rest) => format!("MF{rest}ZZ"),
        None => format!("F{name}ZZ"),
    }
}

/// The length sold at or above `l`: screws and pins come in steps of 2 mm to 20, then 5.
fn standard(l: f64) -> String {
    let step = if l <= 20.0 { 2.0 } else { 5.0 };
    mm((l / step - 1e-9).ceil() * step)
}

/// A pivot mount: two ears holding a hinge pin along X across a gap `span` wide (the arm's boss
/// and its clearance), the pin's axis `axis` above the bed, on a base reaching in (−Y) with the
/// grid's holes. The pin's direction (yaw and pitch, from X) tilts the ears' holes.
#[derive(Clone, Debug, PartialEq)]
pub struct Mount {
    pub span: f64,
    pub ear: f64,
    pub radius: f64,
    pub axis: f64,
    pub base: f64,
    /// How far the base reaches in from the pin's axis.
    pub reach: f64,
    pub direction: V3,
    /// The base's length along X.
    pub length: f64,
    /// The front ear's root and the rear one's.
    pub roots: [Root; 2],
}

/// An ear's root, flared where the ear stands across its layers. Beside the ear, seen along the
/// pin, a flare towards the arm's outer end (+Y, `front`) and one back over the base (`back`),
/// each as knots of (height over the base, how far out of the ear's face), straight between them
/// and never reaching further out higher up; on the ear's outer face a flare `out` thick at the
/// base, tapering to nothing `out_up` higher, below what the pin carries on that face; and under
/// all of it a pad from the bed to the base's top where the root stands past the base's outline.
/// `times` is what the ear then carries across its layers, as a share of what the plain ear (its
/// arch's width and its thickness) carries along them, pushed at the pin's axis: see [`root_times`].
/// `past` is how far the root stands past what holds it, the base and a pad reaching out no further
/// than it is wide: 0 where it is held, and its section past that is not counted. The flares beside
/// the ear and the pad stand `inset` back from its inner face.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Root {
    pub front: Vec<P>,
    pub back: Vec<P>,
    pub out: f64,
    pub out_up: f64,
    /// From the base's top to the pin's axis at the ear's middle.
    pub lever: f64,
    pub times: f64,
    pub past: f64,
    /// How far the flares beside the ear and the pad stand back from its inner face: the print
    /// gap where the arm swings past that face, none where it does not. The pad, under the base's top,
    /// stands under all of the ear.
    pub inset: f64,
    /// How far the root stands past the base's edge in front, on the pad's ledge, and how long that
    /// ledge is along the pin: none where the root stays on the base.
    pub ledge: [f64; 2],
}

impl Root {
    /// How far a flare's knots reach out at height `z` over the base.
    pub fn reach(knots: &[P], z: f64) -> f64 {
        for w in knots.windows(2) {
            if z <= w[1][0] {
                let t = ((z - w[0][0]) / (w[1][0] - w[0][0]).max(1e-12)).clamp(0.0, 1.0);
                return w[0][1] + (w[1][1] - w[0][1]) * t;
            }
        }
        0.0
    }

    /// How thick the outer face's flare is at height `z` over the base.
    pub fn out_at(&self, z: f64) -> f64 {
        if self.out_up <= 0.0 {
            0.0
        } else {
            self.out * (1.0 - z / self.out_up).max(0.0)
        }
    }

    /// Whether it adds anything to the plain ear.
    pub fn flared(&self) -> bool {
        self.out > 0.0 || self.front.iter().chain(&self.back).any(|k| k[1] > 0.0)
    }
}

/// The section moduli of the rectangles `solid` ([x0, x1, y0, y1], not overlapping) less `holes`
/// (each inside one of them), about the section's centroid: [bent about Y, by a push along X;
/// bent about X, by a push along Y], each the second moment over the furthest fibre.
pub fn rect_moduli(solid: &[[f64; 4]], holes: &[[f64; 4]]) -> [f64; 2] {
    let size = |r: &[f64; 4]| ((r[1] - r[0]).max(0.0), (r[3] - r[2]).max(0.0));
    let parts: Vec<(&[f64; 4], f64)> = solid.iter().map(|r| (r, 1.0)).chain(holes.iter().map(|r| (r, -1.0))).collect();
    let (mut a, mut sx, mut sy) = (0.0, 0.0, 0.0);
    for (r, k) in &parts {
        let (w, h) = size(r);
        a += k * w * h;
        sx += k * w * h * (r[0] + r[1]) / 2.0;
        sy += k * w * h * (r[2] + r[3]) / 2.0;
    }
    if a <= 1e-12 {
        return [0.0, 0.0];
    }
    let (xc, yc) = (sx / a, sy / a);
    let (mut iy, mut ix) = (0.0, 0.0);
    for (r, k) in &parts {
        let (w, h) = size(r);
        let (dx, dy) = ((r[0] + r[1]) / 2.0 - xc, (r[2] + r[3]) / 2.0 - yc);
        iy += k * (h * w.powi(3) / 12.0 + w * h * dx * dx);
        ix += k * (w * h.powi(3) / 12.0 + w * h * dy * dy);
    }
    let kept = solid.iter().filter(|r| size(r).0 > 0.0 && size(r).1 > 0.0);
    let fx = kept.clone().map(|r| (r[0] - xc).abs().max((r[1] - xc).abs())).fold(0.0, f64::max);
    let fy = kept.map(|r| (r[2] - yc).abs().max((r[3] - yc).abs())).fold(0.0, f64::max);
    [iy / fx.max(1e-12), ix / fy.max(1e-12)]
}

/// An ear and its root at a height over the base, in the ear's own frame: u out of its inner face
/// (the ear `t` thick), w across the pin from the arch's middle (the arch `r` either way), the
/// pin's slot round `centre` over the base (its hole `hr` round, stretched `slope` across), the
/// section cut off past `lim` along w (what holds the root ends there).
#[derive(Clone, Copy, Debug)]
pub struct EarSection {
    pub t: f64,
    pub r: f64,
    pub hr: f64,
    pub slope: f64,
    pub centre: f64,
    pub lim: f64,
    /// How far the flares beside it stand back from its inner face.
    pub inset: f64,
}

impl EarSection {
    /// Its section moduli at height `z` over the base, its flares reaching `back` and `front` out
    /// of its faces there and its outer face's flare `out` thick there, `wide` across (from −r −
    /// `wide[0]` to r + `wide[1]`, the root's width at the base).
    pub fn moduli(&self, z: f64, back: f64, front: f64, out: f64, wide: [f64; 2]) -> [f64; 2] {
        let (t, r) = (self.t, self.r);
        let (i, lim) = (self.inset, self.lim);
        let mut solid = vec![[0.0, t, -r, r.min(lim)], [i, t, r, (r + front).min(lim)], [i, t, -r - back, -r]];
        if out > 0.0 {
            solid.push([t, t + out, -r - wide[0], (r + wide[1]).min(self.lim)]);
        }
        let holes = match self.slot(z) {
            Some(half) if half < self.lim => vec![[0.0, t, -half, half.min(self.lim)]],
            _ => Vec::new(),
        };
        rect_moduli(&solid, &holes)
    }

    /// How far the pin's slot reaches either way across at height `z`: its round bottom, then its
    /// stretched sides.
    pub fn slot(&self, z: f64) -> Option<f64> {
        let below = self.centre - z;
        if below >= self.hr {
            None
        } else if below > 0.0 {
            Some(self.slope / 2.0 + (self.hr * self.hr - below * below).sqrt())
        } else {
            Some(self.slope / 2.0 + self.hr)
        }
    }

    /// Where the pin's slot starts, over the base.
    pub fn band(&self) -> f64 {
        self.centre - self.hr
    }

    /// The plain ear's at its root.
    pub fn plain(&self) -> [f64; 2] {
        rect_moduli(&[[0.0, self.t, -self.r, self.r]], &[])
    }
}

/// What an ear with its root carries across its layers, as a share of what the plain ear carries
/// along them, both pushed at the pin's axis `lever` over the base, along the pin or across it: the
/// least over its height. At a height z the section (the ear, its flares there, the pin's slot
/// taken out) bent by the push times (lever − z), against the plain ear's root bent by the push
/// times the lever, each way: s · Z(z) / Z(plain) · lever / (lever − z), s the material's share
/// across the layers.
pub fn root_times(e: &EarSection, root: &Root, share: f64) -> f64 {
    const STEPS: u32 = 400;
    let lever = root.lever;
    if lever <= 1e-9 {
        return f64::INFINITY;
    }
    let plain = e.plain();
    let wide = [Root::reach(&root.back, 0.0), Root::reach(&root.front, 0.0)];
    let mut heights: Vec<f64> = (0..STEPS).map(|i| lever * f64::from(i) / f64::from(STEPS)).collect();
    heights.extend(root.front.iter().chain(&root.back).map(|k| k[0]).chain([e.band(), root.out_up]).filter(|z| *z >= 0.0 && *z < lever - 1e-9));
    heights
        .into_iter()
        .map(|z| {
            let m = e.moduli(z, Root::reach(&root.back, z), Root::reach(&root.front, z), root.out_at(z), wide);
            share * (m[0] / plain[0]).min(m[1] / plain[1]) * lever / (lever - z)
        })
        .fold(f64::INFINITY, f64::min)
}

/// A flare's knots from what it must reach out at each height (`need`, every `dz` from the base
/// up, never more higher up): a knot every `step`, each as far out as anything above the knot
/// before it needs, so the straight lines between them hold all of it, ending at nothing a step
/// above the last height that needs any; then their upper hull. None where nothing is needed.
fn flare_knots(need: &[f64], dz: f64, step: f64) -> Vec<P> {
    let at = |z: f64| need.get((z / dz).round() as usize).copied().unwrap_or(0.0);
    if need.first().is_none_or(|n| *n <= 1e-9) {
        return Vec::new();
    }
    let mut knots = vec![[0.0, round(need[0])]];
    let mut z = 0.0;
    while at(z) > 1e-9 {
        knots.push([round(z + step), round(at(z))]);
        z += step;
    }
    knots.push([round(z + step), 0.0]);
    let mut hull: Vec<P> = Vec::new();
    for q in knots {
        while hull.len() >= 2 {
            let (a, b) = (hull[hull.len() - 2], hull[hull.len() - 1]);
            if (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]) >= -1e-12 {
                hull.pop();
            } else {
                break;
            }
        }
        hull.push(q);
    }
    hull
}

impl Mount {
    /// The ears' inner faces, ±.
    fn inner(&self) -> f64 {
        self.span / 2.0
    }

    /// The ears' outer faces, ±: what the pin spans.
    pub fn outer(&self) -> f64 {
        self.span / 2.0 + self.ear
    }

    /// Half the base's length along X, as [`mount_holes`] gives it.
    pub fn base_half(&self) -> f64 {
        self.length / 2.0
    }

    /// How far each ear's pad stands past the base's end along X, its out flare's: towards −X and
    /// towards +X.
    pub fn past_base(&self) -> [f64; 2] {
        let past = |side: f64| self.roots.iter().zip([1.0, -1.0]).find(|(_, s)| *s == side).map_or(0.0, |(r, _)| round((self.outer() + r.out - self.base_half()).max(0.0)));
        [past(-1.0), past(1.0)]
    }

    /// Where the pin's axis passes x, from its middle at (0, 0, axis).
    pub fn at(&self, x: f64) -> [f64; 2] {
        let d = self.direction;
        [x * d[1] / d[0], self.axis + x * d[2] / d[0]]
    }
}

/// The base's length and the grid's holes in it, seen from above: whole pitches along X, rows
/// reaching in from the ears.
fn mount_holes(m: &Mount, grid: Option<Grid>, hole: f64) -> (f64, Vec<P>) {
    let length = 2.0 * m.outer();
    match grid {
        Some(g) => {
            let length = g.whole(length);
            let xs = g.row(g.fits(length, hole / 2.0 + 1.5));
            let rows = ((m.reach - m.radius) / g.pitch).floor().max(1.0) as usize;
            let ys: Vec<f64> = (0..rows).map(|k| round(-m.radius - (k as f64 + 0.5) * g.pitch)).collect();
            (length, ys.iter().flat_map(|&y| xs.iter().map(move |&x| [x, y])).collect())
        }
        None => (length, Vec::new()),
    }
}

/// Builds a pivot mount as a part of its own. Returns its index and the grid holes it has.
pub fn build_mount(run: &mut Run, ctx: &Ctx, m: &Mount, pivot: &Pivot, grid: Option<Grid>, stem: &str) -> Result<(usize, usize), Failure> {
    let (index, name) = run.part(stem)?;
    let hand = Hand::DRAWN;
    let hole = grid.map_or(0.0, |g| g.drawn(ctx.printer.hole_comp));
    let (length, holes) = mount_holes(m, grid, hole);
    let (x0, x1, y0, y1) = (-length / 2.0, length / 2.0, -m.reach, m.radius);
    let r = 3.0f64.min((y1 - y0) / 2.0);
    let base = |i: f64| {
        let mut out = hull(&[[x0 + r, y0 + r], [x1 - r, y0 + r], [x1 - r, y1 - r], [x0 + r, y1 - r]], r - i);
        out.extend(holes.iter().map(|&c| circle(c, hole / 2.0 + i)));
        out
    };
    slab(run, &name, "base", hand, &base, m.base, ctx.bed_chamfer(), Op::New)?;
    // The ears: an arch round the pin's axis at each, standing on the base, and its root's flares.
    let c = ctx.bed_chamfer();
    for ((what, x), (root, side)) in [("front ear", m.inner()), ("rear ear", -m.outer())].into_iter().zip(m.roots.iter().zip([1.0, -1.0])) {
        let mid = x + m.ear / 2.0;
        let [y, z] = m.at(mid);
        let plane = Plane::Custom { origin: [round(x), 0.0, 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] };
        extrude(run, &name, what, hand, plane, &arch(round(y), m.radius, round(z)), 0.0, m.ear, Op::Join, json!({}))?;
        let flares = flare_section(root, round(y), m.radius, m.base);
        if !flares.is_empty() {
            // Back from the ear's inner face by the root's inset.
            let from = if side > 0.0 { x + root.inset } else { x };
            let plane = Plane::Custom { origin: [round(from), 0.0, 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] };
            extrude(run, &name, &format!("{what} flares"), hand, plane, &flares, 0.0, round(m.ear - root.inset), Op::Join, json!({}))?;
        }
        // The outer face's flare, seen across the pin, on its pad: as wide as the root at the base.
        let wide = [round(y - m.radius - Root::reach(&root.back, 0.0)), round(y + m.radius + Root::reach(&root.front, 0.0))];
        let outer = side * m.outer();
        let pad = pad_section(root, side * m.inner(), outer, side, wide, m, c, 2.0 * ctx.printer.line);
        if !pad.is_empty() {
            // Back into the base a millimetre at least, where the root stands wholly past it.
            let from = wide[0].min(m.radius - 1.0);
            extrude(run, &name, &format!("{what} pad"), hand, Plane::Front(-wide[1]), &pad, 0.0, round(wide[1] - from), Op::Join, json!({}))?;
        }
    }
    // The pin's holes: teardrops along X through each ear, made long enough for the pin's tilt.
    let d = m.direction;
    let (slope_y, slope_z) = ((d[1] / d[0]).abs() * m.ear, (d[2] / d[0]).abs() * m.ear);
    let r = pivot.held / 2.0;
    let tip = if r < 2.5 { Tip::Pointed } else { Tip::Truncated };
    for (what, x) in [("front hole", m.inner() - 0.5), ("rear hole", -m.outer() - 0.5)] {
        let [y, z] = m.at(x + 0.5 + m.ear / 2.0);
        let drop = moved(&tearslot(r, slope_y, tip, slope_z + ctx.printer.layer / 2.0), Move::at(0.0, [round(y), round(z - slope_z / 2.0)]));
        let plane = Plane::Custom { origin: [round(x), 0.0, 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] };
        extrude(run, &name, what, hand, plane, &drop, 0.0, m.ear + 1.0, Op::Cut, json!({}))?;
    }
    run.print_face(mount_face(m))?;
    // The arm's loads reach the ears through the pin: along it (braking, a knock from the front)
    // and across it (the wheel's), bending each ear about its root on the base. The pin's slot is
    // its hole stretched slope_y along Y, half each way, so its sides keep r + slope_y / 2 from
    // the arch's middle.
    run.layers(ctx.grain("standing on its base").load(ears_load(m)).load(grain::hoop("the pin's holes", grain::X).walled(m.radius - r - slope_y / 2.0, ctx.printer.line)));
    Ok((index, holes.len()))
}

/// The ears' bending, as their roots size it: by the ear that carries the least.
fn ears_load(m: &Mount) -> grain::Load {
    let root = m.roots.iter().min_by(|a, b| a.times.total_cmp(&b.times)).cloned().unwrap_or_default();
    let load = grain::bend("the ears, pushed at the pin along it and across it", grain::Z);
    if !m.roots.iter().any(Root::flared) && root.past <= 0.0 {
        return load;
    }
    let mut how = format!(
        "flared {} mm in front, {} mm behind and {} mm out at the base, the ear carries across its layers {:.2} times what the plain ear ({} mm wide, {} mm thick) carries along them, where that is least, pushed {} mm over the base",
        mm(Root::reach(&root.front, 0.0)),
        mm(Root::reach(&root.back, 0.0)),
        mm(root.out),
        (root.times * 100.0).floor() / 100.0,
        mm(2.0 * m.radius),
        mm(m.ear),
        mm(root.lever)
    );
    if root.past > 0.0 {
        how += &format!("; its root stands {} mm past the base, which is not counted", mm(root.past));
    } else if root.ledge[0] > 0.0 {
        how += &format!(
            "; the front flare's root stands {} mm past the base's edge on a ledge {} mm long along the pin, counted whole: as though the ledge held it as firmly as the base does",
            mm(root.ledge[0]),
            mm(root.ledge[1])
        );
    }
    if root.times >= 1.0 && root.past <= 0.0 {
        load.sized(how)
    } else {
        load.short(how)
    }
}

/// An ear's flares seen along the pin, for its arch centred at `y`, `radius` wide either way,
/// standing on the base `base` high: each from the ear's face out along its knots and back.
fn flare_section(root: &Root, y: f64, radius: f64, base: f64) -> Vec<Piece> {
    let mut out = Vec::new();
    for (knots, face, dir) in [(&root.front, y + radius, 1.0), (&root.back, y - radius, -1.0)] {
        if knots.len() < 2 {
            continue;
        }
        let top = knots[knots.len() - 1][0];
        let mut pts = vec![[face - dir * 0.01, base - 0.01]];
        pts.extend(knots.iter().map(|k| [face + dir * k[1], base + k[0]]));
        pts.push([face - dir * 0.01, base + top]);
        pts[1][1] = base - 0.01;
        let pts: Vec<P> = pts.into_iter().map(|p| [round(p[0]), round(p[1])]).collect();
        // Drawn counter-clockwise.
        let pts = if dir > 0.0 { pts } else { pts.into_iter().rev().collect() };
        out.push(crate::outline::polygon(&pts));
    }
    out
}

/// An ear's pad and its outer face's flare seen across the pin (x along the pin, up), for the ear
/// between `inner` and `outer` on `side`, its root `wide` across the pin at the base: the pad from
/// the bed to the base's top under the root wherever the root stands past the base's outline, its
/// outer end chamfered `c` on the bed; on it the flare, `root.out` out of the outer face at the base
/// and nothing `root.out_up` higher, sloping back over the ear to its inner face at the base's top.
/// Where the pad reaches past the ear's arch, in front of it or behind, that slope stands on its own
/// above the flares beside the ear, so its top is `wall` wide (two lines) rather than a knife edge.
/// None where neither is needed.
#[allow(clippy::too_many_arguments)]
fn pad_section(root: &Root, inner: f64, outer: f64, side: f64, wide: [f64; 2], m: &Mount, c: f64, wall: f64) -> Vec<Piece> {
    let end = outer + side * root.out;
    // The base's outline, its corners rounded 3 mm.
    let on_base = |px: f64, py: f64| {
        let (cx, cy) = (px.abs().min(m.base_half() - 3.0), py.clamp(-m.reach + 3.0, m.radius - 3.0));
        (px.abs() - cx).hypot(py - cy) <= 3.0 + 1e-6
    };
    let held = [inner, end].iter().all(|&px| wide.iter().all(|&py| on_base(px, py)));
    if held && root.out <= 0.0 {
        return Vec::new();
    }
    let (b, c) = (m.base, c.min(m.base / 2.0));
    let mut pts: Vec<P> = vec![[inner, 0.0], [end - side * c, 0.0], [end, c], [end, b]];
    if root.out > 0.0 {
        pts.push([outer, b + root.out_up]);
        if wall < (outer - inner).abs() {
            pts.push([outer - side * wall, b + root.out_up]);
        }
    }
    pts.push([inner, b]);
    let pts: Vec<P> = pts.into_iter().map(|p| [round(p[0]), round(p[1])]).collect();
    let pts = if side > 0.0 { pts } else { pts.into_iter().rev().collect() };
    vec![crate::outline::polygon(&pts)]
}

/// Where a mount's print face is marked: under its front ear, below the pin's axis, a pitch and
/// more from the grid's holes and the ear's radius in from the base's edge.
pub fn mount_face(m: &Mount) -> V3 {
    [round(m.inner() + m.ear / 2.0), 0.0, 0.0]
}

/// How far a printed pin's end stands past what it goes through for its retainer's hole.
pub const PIN_STUB: f64 = 3.0;

/// What holds a printed pin in: a piece of filament or a wire through a hole across its far end,
/// upright through the pin lying on its flat, half [`PIN_STUB`] past what it goes through. Each
/// hole is made only where it leaves two printed lines either side of it on the bed, where the
/// pin, cut flat 0.7 of its radius under its axis, is narrowest (0.714 of its radius either side):
/// 1.75 mm filament's (a 1.95 mm hole and the hole compensation) in a pin of 5.4 mm and more on a
/// 0.4 mm nozzle, a 1 mm wire's or an R-clip's (1.3 mm) in one of 4.5 and more. A thinner pin,
/// whose hole would leave walls a line thick or less (0.05 mm beside filament's in a 3 mm pin),
/// takes a printed C-clip in a groove round its end ([`Clip`]) where the groove's core leaves two
/// printed lines on the bed; one thinner still has none, and the reply warns that only its fit
/// holds it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PinRetainer {
    Filament(f64),
    Wire(f64),
    Clip(Clip),
    Bare,
}

/// How deep the groove round a thin printed pin's end is cut for its clip.
pub const CLIP_GROOVE: f64 = 0.3;
/// How thick a pin's clip prints, flat on the bed: five layers of 0.2 mm.
pub const CLIP_THICK: f64 = 1.0;
/// How far a clip's ring stands out past the pin, to bear on the ear's face round its hole: little
/// more than leaves the ring two printed lines wide round the core as drawn (0.9 mm at 0.42), so
/// that it bends open as readily as it can.
pub const CLIP_RIM: f64 = 0.7;
/// The most a clip's mouth is narrower than the groove's core: it opens that much over the core,
/// once, as it goes on, and that much holds it there. Less where that would strain the ring past
/// what its material takes once ([`clip_grip`]), down to [`CLIP_GRIP_LEAST`].
pub const CLIP_GRIP: f64 = 0.4;
pub const CLIP_GRIP_LEAST: f64 = 0.1;

/// The strain a printed part flexed once, at assembly, may take along its layers in `material`:
/// the design strain for a snap fit flexed again and again over 0.6, as Bayer's guide has a
/// one-time strain (OmiPower's `layers::snap_strain` and `snap_once`, from the same research):
/// PLA 1.0 %, PETG 1.6, ABS and ASA 1.5, nylon 3, fibre-filled nylon 1.5, TPU 10, so once 1.67 %,
/// 2.67, 2.5, 5, 2.5 and 16.7. // proposal: the research's table, not a test of these prints
pub fn strain_once(material: &str) -> f64 {
    use crate::hardware::Material;
    let again = if grain::across(material).is_none() {
        0.1
    } else {
        match Material::from_name(material) {
            Some(Material::Petg) => 0.016,
            Some(Material::Asa | Material::Abs) => 0.015,
            Some(Material::Pa) => 0.03,
            Some(Material::PaFilled) => 0.015,
            _ => 0.01,
        }
    };
    again / 0.6
}

/// The strain at the back of a C-clip's ring, `core` its inside radius as printed and `outer` its
/// outside, its mouth `grip` narrower than `2 core` at the inside and its ends along the radii,
/// opened by `grip` over the core: each half of the ring a curved beam from the mouth round to the
/// back, pushed out at its inside tip, along the mouth, by the core. The opening by Castigliano
/// over the half (`δ = 2 F R ∫ (a − R cos θ)² dθ / E I`, R the ring's middle radius, a how far
/// along the ring's axis the tip is from its centre), the moment at the back `F (a + R)`, and the
/// strain at the back's inside a curved beam's (`M (rn − ri) / (E A e ri)`).
pub fn clip_strain(core: f64, outer: f64, grip: f64) -> f64 {
    ring_strain(core, outer, ((core - grip / 2.0) / core).clamp(-1.0, 1.0).asin(), grip)
}

/// [`clip_strain`] for a ring open `th0` either side of its axis (radians), its tips at its inside.
pub fn ring_strain(core: f64, outer: f64, th0: f64, grip: f64) -> f64 {
    let t = outer - core;
    let big_r = (core + outer) / 2.0;
    let a = core * th0.cos();
    let n = 400;
    let span = PI - th0;
    let j: f64 = (0..n)
        .map(|i| {
            let th = th0 + span * (f64::from(i) + 0.5) / f64::from(n);
            (a - big_r * th.cos()).powi(2) * span / f64::from(n)
        })
        .sum();
    // The force per E I that opens it by `grip`, its moment at the back, and the curved beam's
    // inside strain (I / A = t² / 12).
    let f = grip / (2.0 * big_r * j);
    let m = f * (a + big_r);
    let rn = t / (outer / core).ln();
    let e = big_r - rn;
    m * (t * t / 12.0) * (rn - core) / (e * core)
}

/// The grip a clip round a core `core` in radius, its ring out to `outer`, takes in `material`:
/// [`CLIP_GRIP`], or less by 0.05 mm at a time as far as opens it within what the material takes
/// once ([`strain_once`]), [`CLIP_GRIP_LEAST`] at the least; and the strain it opens to.
pub fn clip_grip(core: f64, outer: f64, material: &str) -> (f64, f64) {
    let limit = strain_once(material);
    let steps = ((CLIP_GRIP - CLIP_GRIP_LEAST) / 0.05).round() as i32;
    (0..=steps)
        .map(|i| round(CLIP_GRIP - 0.05 * f64::from(i)))
        .map(|g| (g, clip_strain(core, outer, g)))
        .find(|&(_, e)| e <= limit)
        .unwrap_or_else(|| (CLIP_GRIP_LEAST, clip_strain(core, outer, CLIP_GRIP_LEAST)))
}

/// A printed pin's C-clip and its groove: the groove [`CLIP_GROOVE`] deep round the pin's end,
/// from what it goes through outwards, as wide as the clip and the print gap; its core round
/// above the flat the pin lies on, coming down to the bed at 45° (so that nothing of it overhangs
/// further), its width on the bed `core_bed`. The clip a flat ring [`CLIP_THICK`] thick round the
/// core, [`CLIP_RIM`] past the pin, its mouth `grip` narrower than the core ([`clip_grip`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clip {
    /// The pin's radius and the groove's core's.
    pub r: f64,
    pub core: f64,
    /// The groove's width along the pin, and its core's width on the bed.
    pub width: f64,
    pub core_bed: f64,
    /// The clip's inside radius as drawn (the core's, with the hole compensation), its outside,
    /// and its mouth's width: the core's less `grip`.
    pub inner: f64,
    pub outer: f64,
    pub mouth: f64,
    /// How much narrower than the core the mouth is, the strain at the ring's back opened that
    /// much over the core, and the most its material takes once ([`clip_grip`]).
    pub grip: f64,
    pub strain: f64,
    pub limit: f64,
}

impl Clip {
    pub fn of(d: f64, ctx: &Ctx) -> Option<Clip> {
        let r = d / 2.0;
        let core = r - CLIP_GROOVE;
        // The core's round side meets the 45° down to the bed where its tangent is at 45°.
        let core_bed = 2.0 * (std::f64::consts::SQRT_2 * core - PIN_FLAT * r);
        let inner = ctx.hole(2.0 * core) / 2.0;
        let outer = r + CLIP_RIM;
        let material = &ctx.printer.material;
        let (grip, strain) = clip_grip(core, outer, material);
        let clip = Clip { r, core, width: CLIP_THICK + ctx.printer.gap, core_bed, inner, outer, mouth: round(2.0 * core - grip), grip, strain, limit: strain_once(material) };
        (core > 0.0 && core_bed >= 2.0 * ctx.printer.line - 1e-9 && clip.outer - clip.inner >= 2.0 * ctx.printer.line - 1e-9).then_some(clip)
    }

    /// The groove's section across the pin, drawn as [`crate::parts::pin_section`] is: the pin's
    /// section less the core's.
    pub fn groove(&self) -> Vec<crate::outline::Piece> {
        use crate::outline::Piece;
        let (r, c, h) = (self.r, self.core, PIN_FLAT * self.r);
        let shank = (r * r - h * h).max(0.0).sqrt();
        let t = c / std::f64::consts::SQRT_2;
        let (bed, up) = (t - (h - t), h - t);
        let p = |x: f64, y: f64| [round(x), round(y)];
        vec![
            Piece::Line(vec![p(-shank, 0.0), p(-bed, 0.0), p(-t, up)]),
            Piece::Arc { c: p(0.0, h), a: p(t, up), b: p(-t, up) },
            Piece::Line(vec![p(t, up), p(bed, 0.0), p(shank, 0.0)]),
            Piece::Arc { c: p(0.0, h), a: p(shank, 0.0), b: p(-shank, 0.0) },
        ]
    }

    /// The clip's outline on the bed, about its centre: the ring, its mouth open along +Y, `mouth`
    /// wide at the inside and its ends along the radii from there, square to the ring: a mouth with
    /// parallel ends would meet the outside at a sharp corner, a wall thinner than two lines at
    /// its tip.
    pub fn outline(&self) -> Vec<crate::outline::Piece> {
        use crate::outline::Piece;
        let half = self.mouth / 2.0;
        let yi = (self.inner * self.inner - half * half).sqrt();
        let k = self.outer / self.inner;
        let p = |x: f64, y: f64| [round(x), round(y)];
        vec![
            Piece::Line(vec![p(half, yi), p(half * k, yi * k)]),
            Piece::Arc { c: [0.0, 0.0], a: p(-half * k, yi * k), b: p(half * k, yi * k) },
            Piece::Line(vec![p(-half * k, yi * k), p(-half, yi)]),
            Piece::Arc { c: [0.0, 0.0], a: p(-half, yi), b: p(half, yi) },
        ]
    }
}

impl Clip {
    /// Its ring's load for its grain line: opened over the pin's groove, with the strain and what
    /// its material takes; short of it where even the least grip strains it further.
    pub fn load(&self, material: &str) -> grain::Load {
        let pct = |e: f64| (e * 1000.0).round() / 10.0;
        let what = format!("the ring, opened {} mm over the pin's groove: {} % at its back, of the {} % {material} takes once", mm(self.grip), pct(self.strain), pct(self.limit));
        let load = grain::snap(what, grain::X);
        if self.strain > self.limit + 1e-9 {
            load.short(format!("a {} mm grip, the least it is given, strains it {} times what it takes", mm(self.grip), (self.strain / self.limit * 100.0).round() / 100.0))
        } else {
            load
        }
    }
}

impl PinRetainer {
    pub fn of(d: f64, ctx: &Ctx) -> PinRetainer {
        let r = d / 2.0;
        let side = (r * r - (PIN_FLAT * r).powi(2)).max(0.0).sqrt();
        let fits = |hole: f64| side - hole / 2.0 >= 2.0 * ctx.printer.line - 1e-9;
        let (filament, wire) = (ctx.hole(1.75 + 0.2), ctx.hole(1.3));
        if fits(filament) {
            PinRetainer::Filament(filament)
        } else if fits(wire) {
            PinRetainer::Wire(wire)
        } else if let Some(clip) = Clip::of(d, ctx) {
            PinRetainer::Clip(clip)
        } else {
            PinRetainer::Bare
        }
    }

    /// Its clip, if it is one.
    pub fn clip(self) -> Option<Clip> {
        match self {
            PinRetainer::Clip(c) => Some(c),
            _ => None,
        }
    }

    /// The hole as drawn, if any.
    pub fn hole(self) -> Option<f64> {
        match self {
            PinRetainer::Filament(h) | PinRetainer::Wire(h) => Some(h),
            PinRetainer::Clip(_) | PinRetainer::Bare => None,
        }
    }

    /// How far the pin's end stands past what it goes through: [`PIN_STUB`] for a hole or a clip's
    /// groove, none without one.
    pub fn stub(self) -> f64 {
        if self == PinRetainer::Bare {
            0.0
        } else {
            PIN_STUB
        }
    }

    /// The reply's warning for a pin `d` across with no retainer.
    pub fn warning(self, d: f64, what: &str, ctx: &Ctx) -> Option<String> {
        if self != PinRetainer::Bare {
            return None;
        }
        let least = |hole: f64| ((hole / 2.0 + 2.0 * ctx.printer.line) / (1.0 - PIN_FLAT * PIN_FLAT).sqrt() * 20.0).ceil() / 10.0;
        // A clip's groove's core is 2 r (√2 − 0.7) − 0.6 √2 wide on the bed: two lines from this d = 2 r on.
        let clip = ((ctx.printer.line + CLIP_GROOVE * std::f64::consts::SQRT_2) / (std::f64::consts::SQRT_2 - PIN_FLAT) * 20.0).ceil() / 10.0;
        Some(format!(
            "{what} is a printed pin {} mm across, too thin for a clip's groove whose core is two printed lines wide on the bed (from {} mm) or a hole across its end that leaves two printed lines either side (a 1 mm wire's needs {} mm, filament's {}): nothing but its fit holds it in. The steel pin, held by E-clips, stays in and comes out again",
            mm(d),
            mm(clip),
            mm(least(ctx.hole(1.3))),
            mm(least(ctx.hole(1.95)))
        ))
    }
}

/// Builds a printed hinge pin lying on its flat along +X from its head's inner face at x = 0,
/// `length` long with its end past what it goes through ([`PinRetainer::stub`]), and its retainer's
/// hole across that end, upright, where it has one ([`PinRetainer`]). Returns its index.
pub fn build_pin(run: &mut Run, ctx: &Ctx, d: f64, length: f64, stem: &str) -> Result<usize, Failure> {
    let (index, name) = run.part(stem)?;
    let hand = Hand::DRAWN;
    let r = d / 2.0;
    let plane = |x: f64| Plane::Custom { origin: [round(x), 0.0, 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] };
    extrude(run, &name, "shank", hand, plane(0.0), &pin_section(r), 0.0, length, Op::New, json!({}))?;
    // The head, a millimetre larger than the shank all round, its flat level with the shank's.
    extrude(run, &name, "head", hand, plane(-1.6), &cut_circle(r + 1.0, PIN_FLAT * r), 0.0, 1.6, Op::Join, json!({}))?;
    if let Some(hole) = PinRetainer::of(d, ctx).hole() {
        let what = if hole > ctx.hole(1.5) { "filament hole" } else { "wire hole" };
        extrude(run, &name, what, hand, Plane::Across(-0.5), &[circle([round(length - PIN_STUB / 2.0), 0.0], hole / 2.0)], 0.0, 2.0 * r + 1.0, Op::Cut, json!({}))?;
    }
    // A thin pin's clip's groove, from what it goes through outwards.
    if let Some(clip) = PinRetainer::of(d, ctx).clip() {
        extrude(run, &name, "clip groove", hand, plane(length - PIN_STUB), &clip.groove(), 0.0, round(clip.width), Op::Cut, json!({}))?;
    }
    run.print_face([round(length / 2.0), 0.0, 0.0])?;
    run.layers(ctx.grain("lying on its flat").load(grain::shear("the pin", grain::X)).load(grain::bend("the pin", grain::X)));
    Ok(index)
}

/// A printed pin's C-clip's part name.
pub fn clip_stem(d: f64) -> String {
    format!("Pin clip {}", mm(d))
}

/// Builds a printed pin's C-clip ([`Clip`]) flat on the bed, its ring about the origin, its mouth
/// open along +Y. Returns its index.
pub fn build_clip(run: &mut Run, ctx: &Ctx, clip: &Clip, stem: &str) -> Result<usize, Failure> {
    let (index, name) = run.part(stem)?;
    extrude(run, &name, "ring", Hand::DRAWN, Plane::Across(0.0), &clip.outline(), 0.0, CLIP_THICK, Op::New, json!({}))?;
    run.print_face([0.0, round(-(clip.inner + clip.outer) / 2.0), 0.0])?;
    // Flat on the bed, its ring opened over the pin's core once as it goes on: bent in its plane,
    // along its layers, as far as its material takes once.
    run.layers(ctx.grain("flat on the bed").load(clip.load(&ctx.printer.material)));
    Ok(index)
}

/// Where a pin's clip sits on it, in the pin's own frame as [`build_pin`] draws it `length` long:
/// its ring square to the pin in the middle of the groove, half the print gap off what the pin goes
/// through, its mouth up.
pub fn clip_on_pin(clip: &Clip, length: f64) -> Place {
    Place { x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0], z: [1.0, 0.0, 0.0], at: [round(length - PIN_STUB + (clip.width - CLIP_THICK) / 2.0), 0.0, round(PIN_FLAT * clip.r)] }
}

/// A trailing arm's axle: its hex, its hole as drawn, and its bearing and the bearing's seat.
pub type TrailingAxle = (Hex, f64, Option<(Bearing, f64)>);

/// What the form asks for, worked out and checked.
pub struct Plan {
    pub kind: Kind,
    pub length: f64,
    pub spacing: f64,
    pub thickness: f64,
    pub pivot: Pivot,
    /// The boss round the hinge pin, its radius, and its axis's height above the arm's bed.
    pub boss: f64,
    pub axis: f64,
    /// The outer end: a cup and its ball, or a clevis's pivot and the gap between its lugs.
    pub cup: Option<(Cup, Ball)>,
    pub clevis: Option<(Pivot, f64)>,
    /// A trailing arm's axle: its hex, its hole as drawn, and its bearing and seat.
    pub axle: Option<TrailingAxle>,
    pub shocks: Vec<f64>,
    pub direction: V3,
    pub mount: Option<Mount>,
    pub grid: Option<Grid>,
}

pub fn plan(p: &Params, ctx: &Ctx) -> Result<Plan, Failure> {
    let pr = &ctx.printer;
    let kind = match p.choice("type") {
        "upper" => Kind::Upper,
        "trailing" => Kind::Trailing,
        _ => Kind::Lower,
    };
    let reference = match kind {
        Kind::Lower => 70.0,
        Kind::Upper => 55.0,
        Kind::Trailing => 80.0,
    };
    let spacing = sized(p.num("spacing"), if kind == Kind::Trailing { 16.0 } else { 30.0 }, 8.0, 1.0, ctx.scale);
    let thickness = ctx.layers(sized(p.num("thickness"), 6.0, 3.0, 0.2, ctx.scale));
    if thickness < 3.0 * pr.min_wall() {
        return Err(Failure::Input("thickness", format!("is {} mm: an arm needs three printed walls, {} mm", mm(thickness), mm(3.0 * pr.min_wall()))));
    }
    let pivot = pivot_of(p, ctx)?;
    let mut boss = pivot.boss(pr.line).max(thickness / 2.0);
    let (yaw, pitch) = if kind == Kind::Trailing { (0.0, 0.0) } else { (p.num("yaw"), p.num("pitch")) };
    let direction = unit([1.0, yaw.to_radians().tan(), pitch.to_radians().tan()]);
    let mut cup = None;
    let mut clevis = None;
    let mut axle = None;
    let reach_out;
    if kind == Kind::Trailing {
        let hex = super::knuckle::hex_of(p, ctx);
        let bearing = if p.choice("axle_bearing") == "ball" {
            let fits = |b: &&Bearing| (b.bore - hex.axle).abs() < 1e-9 && 2.0 * b.width_shielded + 1.5 <= spacing + 1e-9;
            let b = BEARINGS.iter().filter(fits).max_by(|a, b| a.outer.total_cmp(&b.outer)).ok_or_else(|| {
                Failure::Input("axle_bearing", format!("finds no bearing for a {} mm axle that fits a trailing arm {} mm wide: a printed bushing, or a wider arm", mm(hex.axle), mm(spacing)))
            })?;
            Some((*b, ctx.hole(b.outer + pr.fit_press)))
        } else {
            None
        };
        let hole = match bearing {
            Some(_) => ctx.hole(hex.axle + pr.fit_loose),
            None => ctx.hole(hex.axle + pr.fit_sliding),
        };
        boss = boss.max(bearing.map_or(hole / 2.0 + 3.0 * pr.line, |(_, seat)| seat / 2.0 + 2.5));
        reach_out = boss;
        axle = Some((hex, hole, bearing));
        if 2.0 * pivot.bearing.map_or(0.0, |b| b.0.width_shielded) + 1.5 > spacing + 1e-9 {
            return Err(Failure::Input("spacing", format!("is {} mm: two flanged bearings and a lip need more", mm(spacing))));
        }
    } else if p.choice("outer") == "pin" {
        let gap = ctx.scale.size(8.0, 4.0, 0.5) + 2.0 * pr.gap;
        clevis = Some((pivot, gap));
        reach_out = pivot.boss(pr.line).max(thickness / 2.0);
    } else {
        let ball = ball_of(p, ctx)?;
        let fit = super::balljoint::seat_fit(p.choice("seat"), ctx);
        let own = Cup::new(ball.diameter(), fit, super::balljoint::lip_of(p, ctx), Retainer::Snap { fingers: 4 }, 1.2, pr.hole_comp);
        // The plate stands round the cup at the arm's end, so the cup's top rises with it: the
        // knuckle's ball stud must still swing in it, its flange clear of the cup's top.
        let c = own.with_height(thickness);
        let swing = |cup: &Cup| super::balljoint::swing(cup, &ball, ctx);
        if c.height > own.height + 1e-9 && swing(&c) < 10.0 && swing(&own) >= 10.0 {
            let (mut lo, mut hi) = (own.height, thickness);
            for _ in 0..40 {
                let mid = (lo + hi) / 2.0;
                if swing(&own.with_height(mid)) >= 10.0 {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let most = (lo / pr.layer + 1e-9).floor() * pr.layer;
            return Err(Failure::Input("thickness", format!("is {} mm: the plate rises round the ball cup at its end, and its top leaves the knuckle's ball stud {:.1}° to swing, where a ball joint needs 10°: at most {} mm, or a larger ball", mm(thickness), swing(&c), mm(most))));
        }
        check_cup(&c, &ball, ctx)?;
        reach_out = c.outer();
        cup = Some((c, ball));
    }
    // The shock holes, each its M3 pilot and two walls from the next, from 55 % of the way out to
    // 85 % and clear of the outer end, and 6 mm past the boss; several start as far in as 40 % when
    // 55 % leaves them too little room. An arm from the scale is long enough for its two ends and
    // for them.
    let n = p.int("shocks");
    let holes = f64::from(n.max(1) - 1) * (pilot(Size::M3, pr.hole_comp) + 2.0 * pr.min_wall());
    let (inner, outer) = (boss + 6.0, reach_out + 3.5);
    let ends = (boss + reach_out + 6.0).max(20.0);
    let least = if n > 1 { [ends, holes / 0.45, (holes + outer) / 0.6, (holes + inner) / 0.85, holes + inner + outer].into_iter().fold(0.0, f64::max) } else { ends };
    let length = sized(p.num("length"), reference, (least - 1e-9).ceil(), 1.0, ctx.scale);
    if length < boss + reach_out + 6.0 {
        return Err(Failure::Input("length", format!("is {} mm: the arm's two ends need {} mm or more between them", mm(length), mm(boss + reach_out + 6.0))));
    }
    let last = (0.85 * length).min(length - outer);
    let mut first = (0.55 * length).max(inner);
    if n > 1 && last - first < holes {
        first = (last - holes).max(0.4 * length).max(inner);
    }
    let shocks: Vec<f64> = if n == 0 {
        Vec::new()
    } else if n == 1 {
        vec![round((first + last) / 2.0)]
    } else {
        (0..n).map(|k| round(first + (last - first) * f64::from(k) / f64::from(n - 1))).collect()
    };
    let seat = pilot(Size::M3, pr.hole_comp);
    if n > 1 && (last - first) / f64::from(n - 1) < seat + 2.0 * pr.min_wall() - 1e-9 {
        return Err(Failure::Input("shocks", format!("puts {n} holes closer than {} mm apart: fewer, or a longer arm", mm(seat + 2.0 * pr.min_wall()))));
    }
    let axis = boss;
    // The mount's base reaches in from under the pin, and as far out as its ears: the pin stands
    // over it as high as the arm comes below the pin over it, swinging through its travel.
    let (radius, inner) = (boss + 0.5, boss.max(reach_out));
    let reach = radius + 12.0;
    let swept = sweep(&section(kind, length, thickness, boss, inner), (-reach, radius), TRAVEL, spacing / 2.0, direction);
    let grid = if p.flag("mount") { Grid::of(p.choice("grid"), ctx.scale) } else { None };
    let mount = p.flag("mount").then(|| {
        let ear = 4.0f64.max(2.0 * boss / 3.0);
        // The arm near its pin, swung through its travel: square to the grid, none of it comes
        // past its boss's ends along X, where the ears and their buttresses stand.
        let turned = direction[1].abs() > 1e-12 || direction[2].abs() > 1e-12;
        let swung = if kind == Kind::Trailing || !turned {
            Vec::new()
        } else {
            let (centres, r) = plate_of(spacing, length, boss, outer_radius(cup.as_ref(), clevis, boss, thickness, pr.line), clevis);
            // Only what passes over the mount: from its base's back edge to as far in front as a
            // ledge reaches, and no higher than the ears' arches, where the pin's axis is at the
            // ears' furthest flares.
            let far = (spacing / 2.0 + 3.0 * ear) / direction[0].abs().max(1e-9);
            let (dy, dz) = ((far * direction[1]).abs(), (far * direction[2]).abs());
            let window = [-reach - 1.0 - dy, radius + 2.0 * ear + 1.0 + dy, radius + 1.0 + dz];
            swing(kind, &near_pin(&centres, r, thickness, boss, boss, ctx.bed_chamfer(), spacing / 2.0), direction, spacing / 2.0, window)
        };
        let span = if kind == Kind::Trailing { spacing + 2.0 * pr.gap } else { ears_apart(spacing / 2.0, &swung, direction, radius, ear, pr.gap) };
        let base = 3.0;
        let mut m = Mount { span, ear, radius, axis: round(base + pr.gap + swept), base, reach, direction, length: 0.0, roots: [Root::default(), Root::default()] };
        let hole = grid.map_or(0.0, |g| g.drawn(pr.hole_comp));
        let (length, holes) = mount_holes(&m, grid, hole);
        m.length = length;
        // A screw's head in each grid hole, and a driver over it, kept clear: a head 1.5 times the
        // grid's hole across (an M4's is 7 mm for its 4.8 mm hole), half a millimetre round it, and
        // a millimetre round the hole at least.
        let head = grid.map_or(0.0, |g| (0.75 * g.hole + 0.5).max(hole / 2.0 + 1.0));
        let share = grain::across(&pr.material).map_or(1.0, |a| a.0);
        let roots = [1.0, -1.0].map(|side| root_of(&m, side, &holes, head, &swung, share, &pivot, ctx));
        m.roots = roots;
        m
    });
    Ok(Plan { kind, length, spacing, thickness, pivot, boss, axis, cup, clevis, axle, shocks, direction, mount, grid })
}

/// How far the arm swings each way about its hinge pin, degrees: its joint's limits, which its
/// mount leaves it free for.
pub const TRAVEL: f64 = 30.0;

/// The radius of an A-arm's outer end: its cup's, its clevis lugs', or its inner boss's.
fn outer_radius(cup: Option<&(Cup, Ball)>, clevis: Option<(Pivot, f64)>, boss: f64, thickness: f64, line: f64) -> f64 {
    cup.map(|(c, _)| c.outer()).or(clevis.map(|(pv, _)| pv.boss(line).max(thickness / 2.0))).unwrap_or(boss)
}

/// An A-arm's plate as drawn, seen from above: the centres its outline is round (its inner boss's
/// ends, and its outer pivot or a clevis's two lugs) and the radius round them.
fn plate_of(spacing: f64, length: f64, boss: f64, outer: f64, clevis: Option<(Pivot, f64)>) -> (Vec<P>, f64) {
    let (s, r) = (spacing / 2.0, boss.max(outer));
    let mut centres = vec![[-s + r, 0.0], [s - r, 0.0]];
    match clevis {
        Some((_, gap)) => centres.extend([[-(gap / 2.0 + 4.0), length], [gap / 2.0 + 4.0, length]]),
        None => centres.push([0.0, length]),
    }
    (centres, r)
}

/// The points of an A-arm as drawn near its hinge pin, from the pin's axis at its middle: its inner
/// boss's ends' outlines, `half` either side, and its plate's outline at its bed, its top and
/// between, every quarter millimetre. Its window and holes only take material away.
fn near_pin(centres: &[P], r: f64, thickness: f64, boss: f64, axis: f64, c: f64, half: f64) -> Vec<V3> {
    const STEP: f64 = 0.25;
    // Every STEP along an outline, its straight runs too.
    let dense = |pieces: &[Piece]| -> Vec<P> {
        pieces
            .iter()
            .flat_map(|p| match p {
                Piece::Line(v) => v
                    .windows(2)
                    .flat_map(|w| {
                        let n = ((w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]) / STEP).ceil().max(1.0) as u32;
                        (0..=n).map(move |i| {
                            let t = f64::from(i) / f64::from(n);
                            [w[0][0] + t * (w[1][0] - w[0][0]), w[0][1] + t * (w[1][1] - w[0][1])]
                        })
                    })
                    .collect(),
                Piece::Arc { c, a, .. } => p.sample(STEP / (a[0] - c[0]).hypot(a[1] - c[1]).max(STEP)),
                _ => p.sample(STEP),
            })
            .collect()
    };
    let mut points: Vec<V3> = Vec::new();
    for q in dense(&boss_section(boss, axis, c)) {
        points.extend([[-half, q[0], q[1] - axis], [half, q[0], q[1] - axis]]);
    }
    let levels = (thickness / STEP).ceil().max(1.0) as u32;
    for q in dense(&hull(centres, r)) {
        points.extend((0..=levels).map(|k| [q[0], q[1], thickness * f64::from(k) / f64::from(levels) - axis]));
    }
    points
}

/// The arm's points near its pin (`points`, as [`near_pin`] gives them), placed as built about a
/// pin along `direction` (its X along the pin, its Z up square to it; an upper arm turned over about
/// its length first) and swung through its travel every degree, from the pin's middle in the
/// mount's frame: those further than `half` from it along the grid's X, the only ones an ear or
/// its flares can meet, and within `window` ([least Y, most Y, most Z] from the pin's middle), over
/// the mount: a long arm turned on its pin sweeps far more than that, and none of it is kept.
fn swing(kind: Kind, points: &[V3], direction: V3, half: f64, window: [f64; 3]) -> Vec<V3> {
    let d = direction;
    let up = unit(crate::geometry::sub([0.0, 0.0, 1.0], crate::geometry::scale(d, d[2])));
    let side = cross(up, d);
    let flip = if kind == Kind::Upper { -1.0 } else { 1.0 };
    let steps = (2.0 * TRAVEL).ceil() as i32;
    let mut out = Vec::new();
    for k in -steps..=steps {
        let (sn, cs) = (TRAVEL * f64::from(k) / f64::from(steps)).to_radians().sin_cos();
        for p in points {
            let (u, v, w) = (flip * p[0], p[1], flip * p[2]);
            let (v, w) = (v * cs - w * sn, v * sn + w * cs);
            let q = crate::geometry::add(crate::geometry::add(crate::geometry::scale(d, u), crate::geometry::scale(side, v)), crate::geometry::scale(up, w));
            if q[0].abs() > half && (window[0]..=window[1]).contains(&q[1]) && q[2] <= window[2] {
                out.push(q);
            }
        }
    }
    out
}

/// The radius of what the pin carries on an ear's outer face round its axis: the printed pin's
/// head, a steel pin's E-clip, the screw's head or its nut.
fn pin_hardware(pivot: &Pivot) -> f64 {
    match pivot.pin {
        Pin::Printed => pivot.diameter / 2.0 + 1.0,
        Pin::Steel => pivot.diameter + 0.5,
        Pin::Screw(size) => {
            let nut = crate::hardware::Nut::Din985.dims(size).map_or(2.0 * size.diameter(), |n| n.across_flats / 3f64.sqrt() * 2.0);
            nut.max(crate::hardware::Head::Iso4762.dims(size).diameter) / 2.0
        }
    }
}

/// The root of the ear on `side` (1 the front ear, −1 the rear one) of mount `m`, in a material
/// that keeps `share` of its strength across the layers: what it takes for the ear to carry across
/// its layers what the plain ear carries along them ([`root_times`] at least 1), as lean as that
/// can be. The outer face's flare stays below what the pin carries there; the back flare a screw's
/// head clear (`head` round each of the grid's `holes`) and clear of the base's end; the front one,
/// and the pad under the root, reaching out of the base no further than the pad is wide (a ledge,
/// not a tongue); each the print gap clear of the arm swung through its travel (`swung`). Every
/// outer flare from none to the ear's thickness, in tenths, is tried with the flares beside it it
/// then needs, and the one of least plastic kept.
#[allow(clippy::too_many_arguments)]
fn root_of(m: &Mount, side: f64, holes: &[P], head: f64, swung: &[V3], share: f64, pivot: &Pivot, ctx: &Ctx) -> Root {
    let pr = &ctx.printer;
    let (t, r, g) = (m.ear, m.radius, pr.gap);
    let mid = side * (m.inner() + t / 2.0);
    let [yc, z] = m.at(mid);
    let lever = z - m.base;
    let plain = Root { lever, times: if share >= 1.0 { f64::INFINITY } else { share }, ..Root::default() };
    if share >= 1.0 || lever <= 1e-9 {
        return plain;
    }
    // The pin's slot: as wide as the hole is tilted across, from as low as it is tilted up.
    let d = m.direction;
    let (slope_y, slope_z) = ((d[1] / d[0]).abs() * t, (d[2] / d[0]).abs() * t);
    let hr = pivot.held / 2.0;
    let (face_back, face_front) = (yc - r, yc + r);
    let up_most = (lever - pin_hardware(pivot) - 0.3).max(0.0);
    // Every 0.05 mm up the ear, or 128 heights on a tall one: the flares' knots are 0.5 apart.
    let dz = (lever / 128.0).max(0.05);
    let heights: Vec<f64> = (0..((lever / dz).ceil() as usize)).map(|i| i as f64 * dz).collect();
    let line = pr.line;
    // The root for flares `inset` from the ear's inner face and an outer flare `out` wide at the
    // base, and the plastic it adds; none where a screw's head stands in the outer flare's way.
    let attempt = |inset: f64, out: f64| -> Option<(f64, Root)> {
        let out_up = if out > 0.0 { up_most } else { 0.0 };
        if out > 0.0 && out_up <= 0.0 {
            return None;
        }
        // The root's band along X, between the flares' inner face and the outer flare's end.
        let (x0, x1) = (m.inner() + inset, m.outer() + out);
        // Back: the base's rounded end, the screws' heads, the arm.
        let mut back = face_back + m.reach - 3.0 - ctx.bed_chamfer();
        // Front: a ledge no longer than it is wide past the base's edge, and the arm.
        let lim = m.radius + (x1 - x0);
        let mut front = lim - face_front;
        // A head that reaches into the ear's own band across the pin leaves that side no flare,
        // and the outer face none where it reaches past it.
        let mut blocked = false;
        for q in holes {
            let hx = side * q[0];
            let dx = (hx - hx.clamp(x0.min(m.inner()), x1)).abs();
            if dx >= head {
                continue;
            }
            let dy = (head * head - dx * dx).sqrt();
            if q[1] + dy <= face_back {
                back = back.min(face_back - q[1] - dy);
            } else if q[1] - dy >= face_front {
                front = front.min(q[1] - dy - face_front);
            } else {
                if q[1] < yc {
                    back = 0.0;
                } else {
                    front = 0.0;
                }
            }
        }
        // Nor may the outer face's flare, from the ear's back to its front.
        for q in holes {
            let hx = side * q[0];
            let (dx, dy) = ((hx - hx.clamp(m.outer(), x1)).abs(), (q[1] - q[1].clamp(face_back - back.max(0.0), face_front + front.max(0.0))).abs());
            blocked |= out > 0.0 && dx.hypot(dy) < head;
        }
        if blocked {
            return None;
        }
        for q in swung {
            // The gap kept from the root's band along X: what is left of it across the pin.
            let x = side * q[0];
            let off = (x0 - x).max(x - x1).max(0.0);
            if off >= g {
                continue;
            }
            let gap = (g * g - off * off).sqrt();
            let v = m.axis + q[2] - m.base;
            if v >= lever {
                continue;
            }
            if q[1] > face_front {
                front = front.min(q[1] - face_front - gap);
            }
            if q[1] < face_back {
                back = back.min(face_back - q[1] - gap);
            }
        }
        let (back, front) = ((back.max(0.0) * 10.0).floor() / 10.0, (front.max(0.0) * 10.0).floor() / 10.0);
        let e = EarSection { t, r, hr, slope: slope_y, centre: lever - slope_z / 2.0, lim: (lim - yc).max(-r), inset };
        let p = e.plain();
        // How much wider each height must be, the back first, with the outer flare `wide` across at
        // the base, each reach up to the tenth: sized as narrow first, then again as wide as that
        // made the root, until it holds.
        let size = |wide: [f64; 2], back: f64, front: f64| {
            let split = |w: f64| (w.min(back), (w - back).max(0.0));
            let ok = |z: f64, w: f64| {
                let o = if out_up > 0.0 { out * (1.0 - z / out_up).max(0.0) } else { 0.0 };
                let m = e.moduli(z, split(w).0, split(w).1, o, wide);
                share * (m[0] / p[0]).min(m[1] / p[1]) * lever / (lever - z) >= 1.0
            };
            let most = back + front;
            // Each height, and where the pin's slot starts if that is before the next.
            let need_at = |z: f64| {
                if ok(z, 0.0) {
                    0.0
                } else if !ok(z, most) {
                    most
                } else {
                    let (mut lo, mut hi) = (0.0, most);
                    for _ in 0..10 {
                        let w = (lo + hi) / 2.0;
                        if ok(z, w) {
                            hi = w;
                        } else {
                            lo = w;
                        }
                    }
                    hi
                }
            };
            let mut need: Vec<f64> = heights
                .iter()
                .map(|&z| if (z..z + dz).contains(&e.band()) { need_at(z).max(need_at(e.band())) } else { need_at(z) })
                .map(|w| ((w * 10.0 - 1e-9).ceil() / 10.0).min(most))
                .collect();
            for i in (0..need.len().saturating_sub(1)).rev() {
                need[i] = need[i].max(need[i + 1]);
            }
            let backs: Vec<f64> = need.iter().map(|w| split(*w).0).collect();
            let fronts: Vec<f64> = need.iter().map(|w| split(*w).1).collect();
            let mut root = Root { front: flare_knots(&fronts, dz, 0.5), back: flare_knots(&backs, dz, 0.5), out, out_up, lever, times: 0.0, past: 0.0, inset, ledge: [0.0, 0.0] };
            root.times = root_times(&e, &root, share);
            root
        };
        let settle = |back: f64, front: f64| {
            let mut root = size([0.0, 0.0], back, front);
            for _ in 0..4 {
                if root.times >= 1.0 || out <= 0.0 {
                    break;
                }
                let wider = size([Root::reach(&root.back, 0.0), Root::reach(&root.front, 0.0)], back, front);
                if wider == root {
                    break;
                }
                root = wider;
            }
            root
        };
        // No flare narrower than a printed line, nor a root standing less than one past the base's
        // edge in front: such a side is left without, or kept on the base, and the ear sized again.
        let (mut back, mut front) = (back, front);
        let mut root = settle(back, front);
        for _ in 0..3 {
            let (b0, f0) = (Root::reach(&root.back, 0.0), Root::reach(&root.front, 0.0));
            let past = face_front + f0 - m.radius;
            if f0 > 0.0 && f0 < line - 1e-9 {
                front = 0.0;
            } else if b0 > 0.0 && b0 < line - 1e-9 {
                back = 0.0;
            } else if f0 > 0.0 && past > 1e-9 && past < line - 1e-9 {
                front = ((m.radius - face_front).max(0.0) * 10.0).floor() / 10.0;
            } else {
                break;
            }
            root = settle(back, front);
        }
        // The plastic it adds: the flares beside the ear, the outer one, and the pad past the base.
        let area = |knots: &[P]| knots.windows(2).map(|w| (w[1][0] - w[0][0]) * (w[0][1] + w[1][1]) / 2.0).sum::<f64>();
        let wide = 2.0 * r + Root::reach(&root.back, 0.0) + Root::reach(&root.front, 0.0);
        let pad = (face_front + Root::reach(&root.front, 0.0) - m.radius).max(0.0) * (x1 - x0) * m.base;
        let plastic = (area(&root.front) + area(&root.back)) * t + out * out_up / 2.0 * wide + pad;
        root.past = round((face_front - m.radius - (x1 - m.inner())).max(0.0));
        Some((plastic, root))
    };
    // Sized beats short; then the least plastic, or the most it carries.
    let better = |a: &(f64, Root), b: &Option<(f64, Root)>| match b {
        None => true,
        Some((p, b)) => match (a.1.times >= 1.0 && a.1.past <= 0.0, b.times >= 1.0 && b.past <= 0.0) {
            (true, false) => true,
            (false, true) => false,
            (true, true) => a.0 < p - 1e-9,
            (false, false) => a.1.times > b.times + 1e-9,
        },
    };
    // A swung arm's corners pass behind and before the ear's inner face: the flares beside the ear
    // start the gap out from it, or further out, narrower and clear of more of the arm. The outer
    // flare every millimetre, then every tenth either side of the best.
    let insets: Vec<f64> = if swung.is_empty() { vec![0.0] } else { (0..).map(|i| g + 0.5 * f64::from(i)).take_while(|&i| i <= t - 1.5 + 1e-9).collect() };
    let mut best: Option<(f64, Root)> = None;
    let mut chosen = (0.0, 0.0);
    let thin = |out: f64| {
        let past_end = m.outer() + out - m.base_half();
        (out > 0.0 && out < pr.line - 1e-9) || (past_end > 1e-9 && past_end < pr.line - 1e-9)
    };
    for &inset in &insets {
        for k in 0..=(t.floor() as i32) {
            let out = f64::from(k);
            if thin(out) {
                continue;
            }
            if let Some(c) = attempt(inset, out) {
                if better(&c, &best) {
                    best = Some(c);
                    chosen = (inset, out);
                }
            }
        }
    }
    let (inset, coarse) = chosen;
    for k in -9..=9 {
        let out = ((coarse * 10.0).round() + f64::from(k)) / 10.0;
        if k == 0 || out < 0.0 || out > t + 1e-9 || thin(out) {
            continue;
        }
        if let Some(c) = attempt(inset, out) {
            if better(&c, &best) {
                best = Some(c);
            }
        }
    }
    let mut root = best.map(|b| b.1).unwrap_or(plain);
    // Where the ear itself stands past what can hold it.
    let x1 = m.outer() + root.out;
    root.past = round((face_front - m.radius - (x1 - m.inner())).max(0.0));
    let ledge = face_front + Root::reach(&root.front, 0.0) - m.radius;
    if Root::reach(&root.front, 0.0) > 0.0 && ledge > 1e-9 {
        root.ledge = [round(ledge), round(x1 - m.inner())];
    }
    root
}

/// How far apart a mount's ears stand: the arm's boss and the print-in-place gap either side, and
/// as much more as a turned or tilted pin needs. The ears stand square to the grid, the boss's ends
/// square to the pin: turned with it, and swinging, their corners and the plate beside them reach
/// past the boss's half length `half` along the grid's X. Each ear stands the gap clear of every
/// point of the arm swung through its travel (`swung`, as [`swing`] gives them) inside its arch,
/// its arch `radius` round the pin's axis at the ear's middle, `ear` thick.
fn ears_apart(half: f64, swung: &[V3], direction: V3, radius: f64, ear: f64, gap: f64) -> f64 {
    let d = direction;
    if d[1].abs() < 1e-12 && d[2].abs() < 1e-12 {
        return 2.0 * (half + gap);
    }
    let mut inner = half + gap;
    // The arches follow the pin, so stand where the ears do: a few rounds settle it.
    for _ in 0..8 {
        let mid = inner + ear / 2.0;
        let arch = |x: f64| [x * d[1] / d[0], x * d[2] / d[0]];
        let (front, rear) = (arch(mid), arch(-mid));
        let mut reach = half;
        for q in swung {
            let inside = |c: [f64; 2]| {
                let (y, z) = (q[1] - c[0], q[2] - c[1]);
                y.abs() <= radius && (z <= 0.0 || y.hypot(z) <= radius)
            };
            if (q[0] > 0.0 && inside(front)) || (q[0] < 0.0 && inside(rear)) {
                reach = reach.max(q[0].abs());
            }
        }
        let next = reach + gap;
        let settled = (next - inner).abs() < 1e-6;
        inner = inner.max(next);
        if settled {
            break;
        }
    }
    2.0 * inner
}

/// The arm's section across its hinge pin, as it is placed: loops of (out along the arm, up), from
/// the pin's axis. An A-arm's plate, from its inboard edge `inner` behind the pin out to its outer
/// end, `thickness` thick, its bed `boss` below the pin, and its boss round the pin, an upper arm's
/// the other way up; a trailing arm round its pivot and its axle, `boss` either side.
fn section(kind: Kind, length: f64, thickness: f64, boss: f64, inner: f64) -> Vec<Vec<P>> {
    let round = |c: P| -> Vec<P> { (0..64).map(|k| crate::outline::polar(boss, f64::from(k) * PI / 32.0)).map(|p| [c[0] + p[0], c[1] + p[1]]).collect() };
    match kind {
        Kind::Trailing => vec![round([0.0, 0.0]), round([length, 0.0]), vec![[0.0, -boss], [length, -boss], [length, boss], [0.0, boss]]],
        _ => {
            let up = if kind == Kind::Upper { -1.0 } else { 1.0 };
            let plate = vec![[-inner, -boss], [length, -boss], [length, thickness - boss], [-inner, thickness - boss]];
            [plate, round([0.0, 0.0])].into_iter().map(|l| l.into_iter().map(|p| [p[0], up * p[1]]).collect()).collect()
        }
    }
}

/// How far below the hinge pin's axis the arm comes over its mount's base, from `over.0` to
/// `over.1` across the pin, as it swings `travel` degrees either way: its section's loops turned
/// about the axis every half degree, each edge where it lies over the base, whose lowest point
/// there is at one end of it. The pin's yaw (from `direction`) widens the base, seen along the pin,
/// by the arm's half-width `half` times its sine, and its pitch brings one end of the arm as much
/// nearer the base.
fn sweep(loops: &[Vec<P>], over: (f64, f64), travel: f64, half: f64, direction: V3) -> f64 {
    let yaw_cos = direction[0] / direction[0].hypot(direction[1]);
    let (y0, y1) = ((over.0 - half * direction[1].abs()) / yaw_cos, (over.1 + half * direction[1].abs()) / yaw_cos);
    let steps = (2.0 * travel).ceil() as i32;
    let mut deepest: f64 = 0.0;
    for k in -steps..=steps {
        let (s, c) = (travel * f64::from(k) / f64::from(steps)).to_radians().sin_cos();
        let turn = |p: P| [p[0] * c - p[1] * s, p[0] * s + p[1] * c];
        for l in loops {
            for i in 0..l.len() {
                let (a, b) = (turn(l[i]), turn(l[(i + 1) % l.len()]));
                let (lo, hi) = if a[0] <= b[0] { (a, b) } else { (b, a) };
                if hi[0] < y0 || lo[0] > y1 {
                    continue;
                }
                let height = |y: f64| if hi[0] - lo[0] < 1e-12 { lo[1].min(hi[1]) } else { lo[1] + (y - lo[0]) / (hi[0] - lo[0]) * (hi[1] - lo[1]) };
                deepest = deepest.max(-height(lo[0].max(y0))).max(-height(hi[0].min(y1)));
            }
        }
    }
    deepest + half * direction[2].abs()
}

/// The pin's yaw and pitch the arm is built with: none for a trailing arm, whose pivot lies across
/// the car.
fn yaw_of(plan: &Plan, p: &Params) -> f64 {
    if plan.kind == Kind::Trailing {
        0.0
    } else {
        p.num("yaw")
    }
}

fn pitch_of(plan: &Plan, p: &Params) -> f64 {
    if plan.kind == Kind::Trailing {
        0.0
    } else {
        p.num("pitch")
    }
}

/// The arm's part name.
fn stem(plan: &Plan) -> String {
    let what = match plan.kind {
        Kind::Lower => "Lower arm",
        Kind::Upper => "Upper arm",
        Kind::Trailing => "Trailing arm",
    };
    format!("{what} {}", mm(plan.length))
}

/// The pin's length between the mount's ears' outer faces (or the arm's own faces without a mount).
fn pin_span(plan: &Plan) -> f64 {
    plan.mount.as_ref().map_or(plan.spacing, |m| 2.0 * m.outer())
}

/// An A-arm, drawn as it prints: the hinge pin's axis along X at y = 0, the arm reaching out
/// along +Y to its outer pivot at (0, length).
fn a_arm(run: &mut Run, name: &str, ctx: &Ctx, plan: &Plan, out: &mut Value) -> Result<(), Failure> {
    let pr = &ctx.printer;
    let hand = Hand::DRAWN;
    let (s, l, t, rb) = (plan.spacing / 2.0, plan.length, plan.thickness, plan.boss);
    // The plate: round the inner boss's ends and the outer pivot (two lugs for a clevis).
    let (centres, r) = plate_of(plan.spacing, l, rb, outer_radius(plan.cup.as_ref(), plan.clevis, rb, t, pr.line), plan.clevis);
    let shock_hole = pilot(Size::M3, pr.hole_comp);
    // A window inside the A, clear of the boss, the legs and the shock holes.
    let leg = (0.25 * plan.spacing).max(3.0 * pr.min_wall() + 1.0);
    let first_shock = plan.shocks.first().copied().unwrap_or(0.85 * l);
    let window_top = (0.5 * l).min(first_shock - shock_hole - 2.5);
    let (wx, wy) = (s - r - leg, rb + leg);
    let window = (wx > 3.0 && window_top - wy > 6.0).then(|| hull(&[[-wx + 1.5, wy + 1.5], [wx - 1.5, wy + 1.5], [0.0, window_top - 1.5]], 1.5));
    let plate = |i: f64| {
        let mut o = hull(&centres, r - i);
        if let Some(w) = &window {
            o.extend(grow(w, i));
        }
        o.extend(plan.shocks.iter().map(|&y| circle([0.0, y], shock_hole / 2.0 + i)));
        o
    };
    slab(run, name, "plate", hand, &plate, t, ctx.bed_chamfer(), Op::New)?;
    // The inner boss along the pin, its bottom corners chamfered.
    let c = ctx.bed_chamfer();
    let section = boss_section(rb, plan.axis, c);
    let across = |x: f64| Plane::Custom { origin: [round(x), 0.0, 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] };
    extrude(run, name, "boss", hand, across(-s), &section, 0.0, 2.0 * s, Op::Join, json!({}))?;
    // The outer end.
    if let Some((cup, _)) = &plan.cup {
        cup_boss(run, name, ctx, cup, [0.0, l], hand, Op::Join, "")?;
    }
    if let Some((pv, gap)) = plan.clevis {
        let rl = pv.boss(pr.line).max(t / 2.0);
        let lug = boss_section(rl, rl, c);
        let lug_l = 4.0;
        for (what, x) in [("front lug", gap / 2.0), ("rear lug", -gap / 2.0 - lug_l)] {
            extrude(run, name, what, hand, Plane::Custom { origin: [round(x), round(l), 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] }, &moved(&lug, Move::at(0.0, [0.0, 0.0])), 0.0, lug_l, Op::Join, json!({}))?;
        }
        let r = pv.held / 2.0;
        let tip = if r < 2.5 { Tip::Pointed } else { Tip::Truncated };
        let drop = moved(&teardrop(r, tip, pr.layer / 2.0), Move::at(0.0, [round(l), round(rl)]));
        extrude(run, name, "clevis hole", hand, across(-gap / 2.0 - lug_l - 0.5), &drop, 0.0, gap + 2.0 * lug_l + 1.0, Op::Cut, json!({}))?;
        // The C-hub's boss goes between the lugs: nothing of the plate stays there.
        let reach = r.max(rl) + 1.0;
        extrude(run, name, "clevis gap", hand, Plane::Across(-0.5), &[crate::parts::rect([-gap / 2.0, l - reach], [gap / 2.0, l + reach])], 0.0, 2.0 * reach + t + 1.0, Op::Cut, json!({}))?;
        out["clevis"] = json!({"gap_mm": round(gap), "pin_hole_mm": round(pv.held), "pin_height_mm": round(rl)});
    }
    // The hinge pin's bore, and its bearings' seats at both ends.
    pin_bore(run, name, ctx, &plan.pivot, -s, 2.0 * s, plan.axis)?;
    if let Some((cup, ball)) = &plan.cup {
        // The fingers spread over the arc away from the arm, which joins the cup from −Y.
        let joined = (r / cup.outer()).min(1.0).asin() + 0.3;
        cup_cavity(run, name, ctx, cup, [0.0, l], hand, (-FRAC_PI_2 + joined, 1.5 * PI - joined), "")?;
        out["cup"] = json!({
            "ball_mm": round(ball.diameter()),
            "seat_mm": round(2.0 * cup.seat),
            "opening_mm": round(2.0 * cup.lip),
            "ball_centre_mm": round(cup.centre()),
            "misalignment_deg": deg(super::balljoint::swing(cup, ball, ctx)),
        });
    }
    run.print_face(A_ARM_FACE)?;
    let on = if plan.kind == Kind::Upper { "flat, upside down" } else { "flat" };
    // The hinge bore lies in the layers: the pin's load, or a bearing's press fit, pushes it open
    // along them, so its boss has three lines of wall or more (the known weak spot of printed arms).
    let mut g = ctx.grain(on).load(grain::bend("the arm", grain::Y)).load(grain::hoop("the hinge bore", grain::X).sized("its boss three lines of wall or more round its teardrop"));
    if let Some((cup, _)) = &plan.cup {
        g = super::balljoint::cup_loads(g, cup);
    }
    run.layers(g);
    Ok(())
}

/// Where an A-arm's print face is marked: the middle of its inner boss's flat underside, its
/// radius from the boss's chamfered edges and the lightening window, under the pin's bore.
pub const A_ARM_FACE: V3 = [0.0, 0.0, 0.0];

/// The boss round a pin lying flat, seen along the pin: an arch `r` round an axis `axis` up, its
/// bottom corners chamfered `c`.
fn boss_section(r: f64, axis: f64, c: f64) -> Vec<Piece> {
    let axis = axis.max(r);
    if c <= 0.0 {
        return arch(0.0, r, axis);
    }
    vec![
        Piece::Line(vec![[-r, axis], [-r, c], [-r + c, 0.0], [r - c, 0.0], [r, c], [r, axis]]),
        Piece::Arc { c: [0.0, axis], a: [r, axis], b: [-r, axis] },
    ]
}

/// The outline of a hole grown by `i` (its centres kept): a window drawn as a hull, larger.
fn grow(pieces: &[Piece], i: f64) -> Vec<Piece> {
    if i <= 0.0 {
        return pieces.to_vec();
    }
    // A hull's arcs keep their centres; its lines move out with them.
    let centres: Vec<P> = pieces.iter().filter_map(|p| if let Piece::Arc { c, .. } = p { Some(*c) } else { None }).collect();
    let r = pieces.iter().find_map(|p| if let Piece::Arc { c, a, .. } = p { Some((a[0] - c[0]).hypot(a[1] - c[1])) } else { None }).unwrap_or(0.0);
    hull(&centres, r + i)
}

/// Cuts a pin's bore along X from `x` for `length`, `axis` above the bed: a teardrop, and a
/// flanged bearing's seat at each end when the pivot has them.
fn pin_bore(run: &mut Run, name: &str, ctx: &Ctx, pivot: &Pivot, x: f64, length: f64, axis: f64) -> Result<(), Failure> {
    let pr = &ctx.printer;
    let hand = Hand::DRAWN;
    let across = |x: f64| Plane::Custom { origin: [round(x), 0.0, 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] };
    let drop = |r: f64| moved(&teardrop(r, if r < 2.5 { Tip::Pointed } else { Tip::Truncated }, pr.layer / 2.0), Move::at(0.0, [0.0, round(axis)]));
    extrude(run, name, "pin bore", hand, across(x - 0.5), &drop(pivot.bore / 2.0), 0.0, length + 1.0, Op::Cut, json!({}))?;
    if let Some((b, seat)) = pivot.bearing {
        let w = b.width_shielded;
        extrude(run, name, "front seat", hand, across(x + length - w), &drop(seat / 2.0), 0.0, w + 0.5, Op::Cut, json!({}))?;
        extrude(run, name, "rear seat", hand, across(x - 0.5), &drop(seat / 2.0), 0.0, w + 0.5, Op::Cut, json!({}))?;
    }
    Ok(())
}

/// A trailing arm, drawn as it prints, on its side: its pivot at the origin and its axle at
/// (length, 0), both bores along Z, the arm `spacing` wide from z = 0.
fn trailing(run: &mut Run, name: &str, ctx: &Ctx, plan: &Plan, out: &mut Value) -> Result<(), Failure> {
    let pr = &ctx.printer;
    let hand = Hand::DRAWN;
    let (l, w) = (plan.length, plan.spacing);
    let (hex, hole, bearing) = plan.axle.expect("a trailing arm has an axle");
    let pivot = &plan.pivot;
    let r = plan.boss;
    // The arm round both bores; their holes cut through it from the bed up.
    let bore = pivot.bore;
    let body = |i: f64| {
        let mut o = hull(&[[0.0, 0.0], [l, 0.0]], r - i);
        o.push(circle([0.0, 0.0], bore / 2.0 + i));
        o.push(circle([l, 0.0], hole / 2.0 + i));
        o
    };
    slab(run, name, "arm", hand, &body, w, ctx.bed_chamfer(), Op::New)?;
    // Bearings' seats at both faces, each ending in a 45° cone down to the bore, so nothing hangs.
    let seats = |run: &mut Run, what: &str, c: P, seat: f64, hole: f64, width: f64| -> Result<(), Failure> {
        let cone = (seat - hole) / 2.0;
        let lower = vec![crate::outline::polygon(&[[0.0, -0.5], [seat / 2.0, -0.5], [seat / 2.0, width], [hole / 2.0, width + cone], [0.0, width + cone]])];
        super::revolve(run, name, &format!("{what} lower seat"), hand, c, &lower, Op::Cut)?;
        super::extrude(run, name, &format!("{what} upper seat"), hand, Plane::Across(w - width), &[circle(c, seat / 2.0)], 0.0, width + 0.5, Op::Cut, json!({}))
    };
    if let Some((b, seat)) = pivot.bearing {
        seats(run, "pivot", [0.0, 0.0], seat, pivot.bore, b.width_shielded)?;
    }
    if let Some((b, seat)) = bearing {
        seats(run, "axle", [l, 0.0], seat, hole, b.width_shielded)?;
    }
    // Shock holes into the arm's top edge (its +Y side), across the middle of its width.
    let shock = pilot(Size::M3, pr.hole_comp);
    let holes: Vec<Piece> = plan.shocks.iter().map(|&x| circle([round(x), round(w / 2.0)], shock / 2.0)).collect();
    super::extrude(run, name, "shock holes", hand, Plane::Front(-(r + 0.01)), &holes, 0.0, 7.0, Op::Cut, json!({}))?;
    run.print_face([round(l / 2.0), 0.0, 0.0])?;
    // On its side: its length and its bores' rings in the layers; the shock's stud stands in a
    // pilot lying along +Y, which the shock pushes in and only a full droop pulls.
    run.layers(ctx.grain("on its side").load(grain::bend("the arm", grain::X)).load(grain::hoop("the bores", grain::Z)).load(grain::thread("the shock holes' pilots", grain::Y)));
    out["axle"] = json!({"hex_mm": hex.af, "axle_mm": hex.axle, "hole_mm": round(hole), "bearings": bearing.map(|(b, seat)| json!({"bearing": b.name, "size": format!("{} × {} × {}", b.bore, b.outer, b.width_shielded), "seat_mm": round(seat)}))});
    Ok(())
}

pub fn build(host: &mut dyn Host, p: &Params, ctx: &Ctx) -> Result<Value, Failure> {
    let plan = plan(p, ctx)?;
    let pr = &ctx.printer;
    let joints = p.flag("joints") && !ctx.preview;
    let arm_stem = stem(&plan);
    let mount_stem = format!("Arm mount {}", mm(plan.spacing));
    let span = pin_span(&plan);
    let pin_stem = format!("Hinge pin {} x {}", mm(plan.pivot.diameter), mm(span + PinRetainer::of(plan.pivot.diameter, ctx).stub()));
    let printed_pin = plan.pivot.pin == Pin::Printed;
    let mut stems = vec![arm_stem.clone()];
    if plan.mount.is_some() {
        stems.push(mount_stem.clone());
    }
    if printed_pin {
        stems.push(pin_stem.clone());
    }
    let clip = PinRetainer::of(plan.pivot.diameter, ctx).clip().filter(|_| printed_pin);
    if clip.is_some() {
        stems.push(clip_stem(plan.pivot.diameter));
    }
    let mut run = ctx.start(host, &stems)?;
    let (arm, name) = run.part(&arm_stem)?;
    let mut out = json!({"type": p.choice("type"), "length_mm": round(plan.length), "settings": ctx.describe()});
    match plan.kind {
        Kind::Trailing => trailing(&mut run, &name, ctx, &plan, &mut out)?,
        _ => a_arm(&mut run, &name, ctx, &plan, &mut out)?,
    }
    let mut hardware: Vec<String> = Vec::new();
    // Where the parts go: the hinge pin's axis along X (an A-arm's) or Y (a trailing arm's), through
    // the origin's line at the mount's height, turned by its yaw and pitch.
    let axis_z = plan.mount.as_ref().map_or(plan.axis, |m| m.axis);
    let d = plan.direction;
    let up = unit(crate::geometry::sub([0.0, 0.0, 1.0], crate::geometry::scale(d, d[2])));
    let tilt = Place { x: d, y: cross(up, d), z: up, at: [0.0, 0.0, 0.0] };
    let (arm_place, pivot_point, pivot_axis) = match plan.kind {
        Kind::Lower => (Place::shift([0.0, 0.0, -plan.axis]).then(&tilt).then(&Place::shift([0.0, 0.0, axis_z])), [0.0, 0.0, axis_z], d),
        // Upside down about its length: its cup opens down.
        Kind::Upper => (Place::shift([0.0, 0.0, -plan.axis]).then(&Place::about_y(PI)).then(&tilt).then(&Place::shift([0.0, 0.0, axis_z])), [0.0, 0.0, axis_z], d),
        // On its side: its X rearward, its Z across the car, its pivot's middle on the origin's line.
        Kind::Trailing => (Place { x: [-1.0, 0.0, 0.0], y: [0.0, 0.0, 1.0], z: [0.0, 1.0, 0.0], at: [0.0, round(-plan.spacing / 2.0), axis_z] }, [0.0, 0.0, axis_z], [0.0, 1.0, 0.0]),
    };
    run.place(arm, arm_place);
    let mut mount_index = None;
    if let Some(m) = &plan.mount {
        // A trailing arm's mount is the same mount turned to hold its pin across the car.
        let (index, holes) = build_mount(&mut run, ctx, &m, &plan.pivot, plan.grid, &mount_stem)?;
        if plan.kind == Kind::Trailing {
            run.place(index, Place::about_z(FRAC_PI_2));
        }
        mount_index = Some(index);
        out["mount"] = json!({"ears_apart_mm": round(m.span), "ear_mm": round(m.ear), "pin_height_mm": round(m.axis), "grid_holes": holes});
        // Its length along the pin: the base's, or as far as the ears' pads reach out past it.
        let past = m.past_base();
        if past.iter().any(|p| *p > 0.0) {
            out["mount"]["base_length_mm"] = json!(round(m.length));
            out["mount"]["length_mm"] = json!(round(m.length + past[0] + past[1]));
            out["mount"]["pads_past_base_mm"] = json!(past);
        }
        if let Some(g) = plan.grid {
            out["grid"] = g.describe(p.choice("grid"), pr.hole_comp);
        }
    }
    let mut pin_index = None;
    let mut clip_index = None;
    if printed_pin {
        let r = plan.pivot.diameter / 2.0;
        let index = build_pin(&mut run, ctx, plan.pivot.diameter, span + PinRetainer::of(plan.pivot.diameter, ctx).stub(), &pin_stem)?;
        // Along the pin's axis, its head against the rear ear's outer face, its flat down.
        let start = Place::shift([round(-span / 2.0), 0.0, round(-PIN_FLAT * r)]);
        let place = match plan.kind {
            Kind::Trailing => start.then(&Place::about_z(FRAC_PI_2)).then(&Place::shift([0.0, 0.0, axis_z])),
            _ => start.then(&tilt).then(&Place::shift([0.0, 0.0, axis_z])),
        };
        run.place(index, place);
        pin_index = Some(index);
        if let Some(c) = &clip {
            let at = build_clip(&mut run, ctx, c, &clip_stem(plan.pivot.diameter))?;
            run.place(at, clip_on_pin(c, span + PIN_STUB).then(&place));
            clip_index = Some(at);
        }
    }
    plan.pivot.hardware(span, 1, ctx, &mut hardware);
    if printed_pin {
        if let Some(w) = PinRetainer::of(plan.pivot.diameter, ctx).warning(plan.pivot.diameter, "the hinge pin", ctx) {
            note(&mut out, "warnings", &[w]);
        }
    }
    if let Some((pv, gap)) = plan.clevis {
        let mut extra = Vec::new();
        pv.hardware(gap + 8.0, 1, ctx, &mut extra);
        hardware.extend(extra.into_iter().map(|h| format!("{h} (the outer clevis)")));
    }
    if let Some((_, ball)) = &plan.cup {
        hardware.push(format!("the knuckle's ball Ø{} snaps into the cup", mm(ball.diameter())));
    }
    if let Some((_, _, Some((b, _)))) = plan.axle {
        hardware.push(format!("2 × bearing {} ({} × {} × {}, shielded) for the axle", b.name, b.bore, b.outer, b.width_shielded));
    }
    if !plan.shocks.is_empty() {
        hardware.push(format!("a ball stud or an M3 screw in the shock hole you choose ({} holes)", plan.shocks.len()));
    }
    if joints {
        let travel = Some((-TRAVEL, TRAVEL));
        match mount_index {
            Some(m) => {
                run.fixed(m);
                run.turns_about(arm, Some(m), pivot_point, pivot_axis, travel);
                if let Some(pin) = pin_index {
                    run.fixed_on(pin, m);
                }
                if let Some(c) = clip_index {
                    run.fixed_on(c, m);
                }
            }
            None => {
                run.turns_about(arm, None, pivot_point, pivot_axis, travel);
                if let Some(pin) = pin_index {
                    run.fixed_on(pin, arm);
                }
                if let Some(c) = clip_index {
                    run.fixed_on(c, arm);
                }
            }
        }
    }
    out["pivot"] = plan.pivot.describe(span + if printed_pin { 3.0 } else { 0.0 });
    out["pivot"]["axis"] = json!({"point_mm": pivot_point, "direction": pivot_axis.map(round), "yaw_deg": deg(yaw_of(&plan, p)), "pitch_deg": deg(pitch_of(&plan, p))});
    out["boss_mm"] = json!({"radius": round(plan.boss), "length": round(plan.spacing)});
    out["shock_holes_mm"] = json!(plan.shocks);
    out["travel_deg"] = json!([-TRAVEL, TRAVEL]);
    out["hardware"] = json!(hardware);
    out["print"] = json!({
        "orientation": match plan.kind {
            Kind::Lower => "flat, as it is used: bending stays in the layers; the hinge bore lies flat as a teardrop",
            Kind::Upper => "flat and upside down, its cup opening up as it prints and down in the car",
            Kind::Trailing => "on its side, so both its bores stand upright and round",
        },
        "material": pr.material,
        "settings": "PETG or nylon, 4 walls and 40 % infill or more: arms take the knocks",
    });
    let mut notes = Vec::new();
    if let Some(m) = plan.mount.as_ref().filter(|m| m.past_base().iter().any(|p| *p > 0.0)) {
        let past = m.past_base();
        notes.push(format!(
            "the mount is {} mm long along the pin: its ears' pads stand {} and {} mm past the ends of its {} mm base, where their flares run out",
            mm(m.length + past[0] + past[1]),
            mm(past[0]),
            mm(past[1]),
            mm(m.length)
        ));
    }
    if pitch_of(&plan, p).abs() > 1e-9 {
        notes.push(format!("the pin is tilted {}°: at the rear, anti-squat ≈ 100 · tan α · L / h_cg (L the wheelbase, h_cg the centre of mass's height)", deg(pitch_of(&plan, p))));
    }
    run.finish(&mut out)?;
    if joints {
        out["motion_note"] = json!(format!("the arm swings on a revolute joint about its hinge pin, held to its mount, between −{TRAVEL}° and {TRAVEL}°, clear of the mount: drive it to sweep the suspension"));
    }
    note(&mut out, "notes", &notes);
    Ok(out)
}
