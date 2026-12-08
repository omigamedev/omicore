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
    opt("printed", "Printed pin").tip("A pin printed lying on a flat, with a head, held by a piece of filament through its far end").image("pictures/pin-printed.png"),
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
    pub fn hardware(&self, length: f64, count: usize, out: &mut Vec<String>) {
        match self.pin {
            Pin::Printed => out.push(format!("{count} × 1.75 mm filament, 6 mm, through the printed pin's end")),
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
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mount {
    pub span: f64,
    pub ear: f64,
    pub radius: f64,
    pub axis: f64,
    pub base: f64,
    /// How far the base reaches in from the pin's axis.
    pub reach: f64,
    pub direction: V3,
    /// The front ear's buttresses and the rear one's.
    pub buttress: [Buttress; 2],
}

/// An ear's buttresses, seen along the pin. The front one stands on the bed against the ear's face
/// towards the arm's outer end: `front` out from it at the base's top, a foot under that, and up
/// the face to the pin's axis. The back one leans at 45° on the base: `back` out and up. `times`
/// is what the buttressed ear then carries across its layers, as a share of what the plain ear
/// (its arch's width and its thickness) carries along them, pushed at the pin's axis: see
/// [`ear_times`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Buttress {
    pub front: f64,
    pub back: f64,
    /// From the base's top to the pin's axis at the ear's middle.
    pub lever: f64,
    pub times: f64,
}

/// What a buttressed ear carries across its layers, as a share of what the plain ear carries along
/// them, both pushed at the pin's axis `lever` above the base: the least over its height. At a
/// height z over the base the section is the ear's thickness t by its width b(z) (2r, and what the
/// buttresses add there), bent by the push times (lever − z); the plain ear's root is t by 2r, bent
/// by the push times the lever. Pushed along the pin it bends through its thickness, b t², so the
/// share is s · b(z) / 2r · lever / (lever − z); pushed across the pin, b² t, s · (b(z) / 2r)² ·
/// lever / (lever − z), never the less as b ≥ 2r. s is the material's share across the layers.
pub fn ear_times(r: f64, lever: f64, front: f64, back: f64, share: f64) -> f64 {
    const STEPS: u32 = 400;
    if lever <= 1e-9 {
        return f64::INFINITY;
    }
    (0..STEPS)
        .map(|i| {
            let z = lever * f64::from(i) / f64::from(STEPS);
            let b = 2.0 * r + front * (1.0 - z / lever) + (back - z).max(0.0);
            let k = b / (2.0 * r);
            share * k.min(k * k) * lever / (lever - z)
        })
        .fold(f64::INFINITY, f64::min)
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
    // The ears: an arch round the pin's axis at each, standing on the base, and its buttresses.
    let c = ctx.bed_chamfer();
    for ((what, x), b) in [("front ear", m.inner()), ("rear ear", -m.outer())].into_iter().zip(m.buttress) {
        let mid = x + m.ear / 2.0;
        let [y, z] = m.at(mid);
        let plane = Plane::Custom { origin: [round(x), 0.0, 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] };
        extrude(run, &name, what, hand, plane, &arch(round(y), m.radius, round(z)), 0.0, m.ear, Op::Join, json!({}))?;
        extrude(run, &name, &format!("{what} buttresses"), hand, plane, &buttress_section(&b, round(y), m.radius, m.base, c), 0.0, m.ear, Op::Join, json!({}))?;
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

/// The ears' bending, as their buttresses size it: by the ear that carries the least.
fn ears_load(m: &Mount) -> grain::Load {
    let b = m.buttress.iter().copied().min_by(|a, b| a.times.total_cmp(&b.times)).unwrap_or_default();
    let load = grain::bend("the ears, pushed at the pin along it and across it", grain::Z);
    let how = format!(
        "buttressed {} mm in front and {} mm behind at the base, the ear carries across its layers {:.2} times what the plain ear ({} mm wide) carries along them, where that is least, pushed {} mm over the base",
        mm(b.front),
        mm(b.back),
        (b.times * 100.0).floor() / 100.0,
        mm(2.0 * m.radius),
        mm(b.lever)
    );
    if b.times >= 1.0 {
        load.sized(how)
    } else {
        load.short(how)
    }
}

/// An ear's buttresses seen along the pin, for its arch centred at `y`, `radius` wide either way:
/// the front one on the bed from its face out to `front` (its toe chamfered `c` on the bed), up to
/// the base's top and then sloping to the face at the pin's axis; the back one at 45° on the base.
fn buttress_section(b: &Buttress, y: f64, radius: f64, base: f64, c: f64) -> Vec<Piece> {
    let mut out = Vec::new();
    let (front, back) = (y + radius, y - radius);
    if b.front >= 0.05 {
        let c = c.min(b.front / 2.0);
        let toe = front + b.front;
        let mut pts = vec![[front - 0.01, 0.0], [toe - c, 0.0]];
        if c > 0.0 {
            pts.push([toe, c]);
        }
        pts.extend([[toe, base], [front - 0.01, base + b.lever]]);
        out.push(crate::outline::polygon(&pts.into_iter().map(|p| [round(p[0]), round(p[1])]).collect::<Vec<P>>()));
    }
    if b.back >= 0.05 {
        out.push(crate::outline::polygon(&[[round(back + 0.01), round(base - 0.01)], [round(back - b.back), round(base - 0.01)], [round(back + 0.01), round(base + b.back)]]));
    }
    out
}

/// Where a mount's print face is marked: under its front ear, below the pin's axis, a pitch and
/// more from the grid's holes and the ear's radius in from the base's edge.
pub fn mount_face(m: &Mount) -> V3 {
    [round(m.inner() + m.ear / 2.0), 0.0, 0.0]
}

/// Builds a printed hinge pin lying on its flat along +X from its head's inner face at x = 0,
/// `length` long, with a hole across its far end for a piece of filament. Returns its index.
pub fn build_pin(run: &mut Run, ctx: &Ctx, d: f64, length: f64, stem: &str) -> Result<usize, Failure> {
    let (index, name) = run.part(stem)?;
    let hand = Hand::DRAWN;
    let r = d / 2.0;
    let plane = |x: f64| Plane::Custom { origin: [round(x), 0.0, 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] };
    extrude(run, &name, "shank", hand, plane(0.0), &pin_section(r), 0.0, length, Op::New, json!({}))?;
    // The head, a millimetre larger than the shank all round, its flat level with the shank's.
    extrude(run, &name, "head", hand, plane(-1.6), &cut_circle(r + 1.0, PIN_FLAT * r), 0.0, 1.6, Op::Join, json!({}))?;
    let hole = ctx.hole(1.75 + 0.2);
    extrude(run, &name, "filament hole", hand, Plane::Across(-0.5), &[circle([round(length - 1.5), 0.0], hole / 2.0)], 0.0, 2.0 * r + 1.0, Op::Cut, json!({}))?;
    run.print_face([round(length / 2.0), 0.0, 0.0])?;
    run.layers(ctx.grain("lying on its flat").load(grain::shear("the pin", grain::X)).load(grain::bend("the pin", grain::X)));
    Ok(index)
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
            swing(kind, &near_pin(&centres, r, thickness, boss, boss, ctx.bed_chamfer(), spacing / 2.0), direction, spacing / 2.0)
        };
        let span = if kind == Kind::Trailing { spacing + 2.0 * pr.gap } else { ears_apart(spacing / 2.0, &swung, direction, radius, ear, pr.gap) };
        let base = 3.0;
        let mut m = Mount { span, ear, radius, axis: round(base + pr.gap + swept), base, reach, direction, buttress: [Buttress::default(); 2] };
        let hole = grid.map_or(0.0, |g| g.drawn(pr.hole_comp));
        let holes = mount_holes(&m, grid, hole).1;
        let share = grain::across(&pr.material).map_or(1.0, |a| a.0);
        m.buttress = [1.0, -1.0].map(|side| buttress(&m, side, &holes, hole / 2.0, &swung, share, ctx));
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
/// its buttresses can meet.
fn swing(kind: Kind, points: &[V3], direction: V3, half: f64) -> Vec<V3> {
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
            if q[0].abs() > half {
                out.push(q);
            }
        }
    }
    out
}

/// The buttresses of the ear on `side` (1 the front ear, −1 the rear one) of mount `m`, in a
/// material that keeps `share` of its strength across the layers. The back one leans at 45° from
/// the ear's face over the base, as far as the lever, the base's rounded end and a printed line
/// short of the grid's holes (`holes`, of radius `hole_r`) behind the ear let it. The front one
/// reaches as far as the ear needs to carry across its layers what the plain ear carries along
/// them ([`ear_times`] at least 1), and no further than twice the lever; with the back one, each
/// stays the print gap clear of the arm swung through its travel (`swung`, from [`swing`]).
fn buttress(m: &Mount, side: f64, holes: &[P], hole_r: f64, swung: &[V3], share: f64, ctx: &Ctx) -> Buttress {
    let pr = &ctx.printer;
    let mid = side * (m.inner() + m.ear / 2.0);
    let [y, z] = m.at(mid);
    let lever = z - m.base;
    let (face_front, face_back) = (y + m.radius, y - m.radius);
    // Over the base: its back corners are rounded (3 mm) and chamfered on the bed.
    let mut back = lever.min(face_back + m.reach - 3.0f64.min((m.reach + m.radius) / 2.0) - ctx.bed_chamfer());
    for q in holes {
        let behind = q[1] + hole_r + pr.line;
        if (q[0] - mid).abs() < m.ear / 2.0 + hole_r + pr.line && behind <= face_back {
            back = back.min(face_back - behind);
        }
    }
    let mut front_most = 2.0 * lever;
    let g = pr.gap;
    for q in swung {
        let x = side * q[0];
        if x < m.inner() - g || x > m.outer() + g {
            continue;
        }
        let (qy, v) = (q[1], m.axis + q[2] - m.base);
        // In front: inside if u ≤ f and v ≤ lever · (1 − u / f) (the foot under it, below v = 0).
        let u = qy - face_front;
        if u > 0.0 && v - g < lever {
            front_most = front_most.min((u - g).max(0.0) / (1.0 - (v - g).max(0.0) / lever));
        }
        // Behind: inside if u ≥ 0, v ≥ 0 and u + v ≤ f.
        let u = face_back - qy;
        if u > 0.0 {
            back = back.min(u + v.max(0.0) - g * std::f64::consts::SQRT_2);
        }
    }
    let back = (back.max(0.0) * 10.0).floor() / 10.0;
    let front_most = (front_most.max(0.0) * 10.0).floor() / 10.0;
    let times = |front: f64| ear_times(m.radius, lever, front, back, share);
    // The least front buttress, to a tenth of a millimetre, that sizes the ear; the most there is
    // room for where none does.
    let front = if times(0.0) >= 1.0 {
        0.0
    } else if times(front_most) < 1.0 {
        front_most
    } else {
        let (mut lo, mut hi) = (0.0, front_most);
        for _ in 0..40 {
            let mid = (lo + hi) / 2.0;
            if times(mid) >= 1.0 {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        ((hi * 10.0).ceil() / 10.0).min(front_most)
    };
    Buttress { front, back, lever, times: times(front) }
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
    plan.mount.map_or(plan.spacing, |m| 2.0 * m.outer())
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
    let pin_stem = format!("Hinge pin {} x {}", mm(plan.pivot.diameter), mm(span + 3.0));
    let printed_pin = plan.pivot.pin == Pin::Printed;
    let mut stems = vec![arm_stem.clone()];
    if plan.mount.is_some() {
        stems.push(mount_stem.clone());
    }
    if printed_pin {
        stems.push(pin_stem.clone());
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
    let axis_z = plan.mount.map_or(plan.axis, |m| m.axis);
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
    if let Some(m) = plan.mount {
        // A trailing arm's mount is the same mount turned to hold its pin across the car.
        let (index, holes) = build_mount(&mut run, ctx, &m, &plan.pivot, plan.grid, &mount_stem)?;
        if plan.kind == Kind::Trailing {
            run.place(index, Place::about_z(FRAC_PI_2));
        }
        mount_index = Some(index);
        out["mount"] = json!({"ears_apart_mm": round(m.span), "ear_mm": round(m.ear), "pin_height_mm": round(m.axis), "grid_holes": holes});
        if let Some(g) = plan.grid {
            out["grid"] = g.describe(p.choice("grid"), pr.hole_comp);
        }
    }
    let mut pin_index = None;
    if printed_pin {
        let r = plan.pivot.diameter / 2.0;
        let index = build_pin(&mut run, ctx, plan.pivot.diameter, span + 3.0, &pin_stem)?;
        // Along the pin's axis, its head against the rear ear's outer face, its flat down.
        let start = Place::shift([round(-span / 2.0), 0.0, round(-PIN_FLAT * r)]);
        let place = match plan.kind {
            Kind::Trailing => start.then(&Place::about_z(FRAC_PI_2)).then(&Place::shift([0.0, 0.0, axis_z])),
            _ => start.then(&tilt).then(&Place::shift([0.0, 0.0, axis_z])),
        };
        run.place(index, place);
        pin_index = Some(index);
    }
    plan.pivot.hardware(span, 1, &mut hardware);
    if let Some((pv, gap)) = plan.clevis {
        let mut extra = Vec::new();
        pv.hardware(gap + 8.0, 1, &mut extra);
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
            }
            None => {
                run.turns_about(arm, None, pivot_point, pivot_axis, travel);
                if let Some(pin) = pin_index {
                    run.fixed_on(pin, arm);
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
