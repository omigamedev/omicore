//! Steering knuckles and hub carriers (plan, section 6.2, `knuckle`; the visual plan's `knuckle`
//! card). A front knuckle steers on a kingpin in a C-hub, or on two ball studs (a ball-joint
//! upright), and has a steering arm; a rear hub carrier is held by ball studs and a toe link, or by
//! a hinge pin and a camber stud. The axle is a printed stub or a bought steel one for OmiWheels'
//! free-turning hub, or two bearing seats for a driven axle that carries its pinned hub. Caster and
//! kingpin inclination (KPI) tilt the steering axis, and the reply gives the scrub radius, the
//! trail and the camber steering adds.
//!
//! The knuckle prints flat on its inboard face, the axle near upright, as the plan has it: the
//! kingpin and the ball studs lie in the knuckle's plane, so their holes are teardrops and round
//! pilots lying flat, and KPI tilts the axle instead (its seats lean λ from vertical, within the
//! overhang limit). The steering arm stands on the bed under a sloping top. Its frame: z = 0 the
//! inboard face, +Z out towards the wheel; X along the car (rearward on a left knuckle), Y up the
//! kingpin. A right knuckle is the left one mirrored.

use super::arm::{build_clip, build_pin, clip_on_pin, clip_stem, Pin, PinRetainer};
use super::balljoint::{ball_of, build_ball, stud_stem, Ball};
use super::{declare, deg, extrude, joints_field, mm, note, readme, revolve, sized, slab, Ctx, Hand, Op};
use crate::geometry::{add, cross, round, scale, sub, unit, Axis, Corner, V3};
use crate::grain;
use crate::hardware::{Bearing, Size, BEARINGS};
use crate::kit::{teardrop, Tip};
use crate::model::{Place, Run};
use crate::outline::{moved, polygon, Move, Piece};
use crate::parts::{arch, circle, hull, pilot, PIN_FLAT};
use crate::schema::{choice, num, opt, Entry, Field, Opt, Params, When};
use crate::sketch::Plane;
use crate::wheel::{Hex, HEXES};
use crate::{Failure, Host};
use serde_json::{json, Value};

const TYPES: [Opt; 2] = [
    opt("front", "Steering knuckle").tip("A front knuckle: it steers on its kingpin or its ball studs, and its steering arm takes the tie rod").image("pictures/knuckle-front.png"),
    opt("rear", "Rear hub carrier").tip("A rear carrier: it does not steer; a toe link or a hinge pin holds its toe").image("pictures/knuckle-rear.png"),
];

const PIVOTS: [Opt; 3] = [
    opt("kingpin", "Kingpin in a C-hub").tip("The knuckle turns on a pin through a C-hub, which carries the caster and goes on the lower arm's clevis and a camber link: the RC buggy's way").image("pictures/pivot-kingpin.png"),
    opt("balls", "Ball studs").tip("A ball stud at the top and the bottom, in the arms' cups: the steering axis runs through the balls, a true double wishbone").image("pictures/pivot-balls.png"),
    opt("pin", "Hinge pin and camber stud").tip("A rear carrier on the lower arm's clevis pin, a ball stud at the top for the camber link").image("pictures/pivot-pin.png"),
];

const AXLES: [Opt; 3] = [
    opt("stub", "Printed stub axle").tip("A stub printed lying down, pressed in: OmiWheels' free-turning hub turns on it").image("pictures/axle-stub.png"),
    opt("steel", "Steel stub axle").tip("A bought steel axle pressed in, the hub held by an E-clip or a collar: the strongest stub").image("pictures/axle-steel.png"),
    opt("bearings", "Bearing seats").tip("Two bought bearings for a driven axle, which carries OmiWheels' pinned hub outside").image("pictures/axle-bearings.png"),
];

const STEERS: [Opt; 2] = [
    opt("behind", "Tie rod behind the axle").tip("The steering arm points back and in: rear steer").image("pictures/steer-behind.png"),
    opt("front", "Tie rod in front").tip("The steering arm points forward and out: front steer").image("pictures/steer-front.png"),
];

const SIDES: [Opt; 2] = [opt("left", "Left").tip("The car's left corner: the wheel on +Y"), opt("right", "Right").tip("The right corner: the left one mirrored, the wheel on −Y")];

/// The wheel hex the hub is: the axle it goes on follows. Shared with the trailing arm's axle.
pub fn hex_field() -> Field {
    const HEX: [Opt; 6] = [
        opt("auto", "From the scale").tip("The bought hex nearest a 1/10 car's 12 mm at the design's scale: 17 at 1/8, 12 from 1/9 to 1/12, 7 from 1/13 down"),
        opt("7", "7 mm (Ø4 axle)").tip("1/24 micro crawlers"),
        opt("12", "12 mm (Ø5 axle)").tip("1/10 cars and trucks"),
        opt("14", "14 mm (Ø5 axle)").tip("Some 1/10 monster trucks"),
        opt("17", "17 mm (Ø8 axle)").tip("1/8 buggies and trucks"),
        opt("24", "24 mm (Ø12 axle)").tip("Large monster trucks"),
    ];
    choice("hex", "Wheel hex", "auto", &HEX).help("The wheel's hex, as OmiWheels' hubs and rims take it: the axle's size follows it, 5 mm on a 12 mm hex").link(readme::AXLES)
}

/// The hex the form asks for.
pub fn hex_of(p: &Params, ctx: &Ctx) -> Hex {
    match p.choice("hex") {
        "auto" => Hex::for_scale(ctx.scale),
        s => Hex::find(s.parse().unwrap_or(12.0)).unwrap_or(HEXES[1]),
    }
}

pub fn entry() -> Entry {
    let front = || When::NoneOf("type", &["rear"]);
    let kingpin = || When::OneOf("pivot", &["kingpin", "pin"]);
    let mut f = vec![
        choice("type", "Knuckle", "front", &TYPES).help("A front knuckle that steers, or a rear hub carrier that does not").link(readme::KNUCKLES).section("Knuckle"),
        choice("pivot", "Pivots", "balls", &PIVOTS).help("What the knuckle turns on: a kingpin in a C-hub, two ball studs, or (rear) a hinge pin and a camber stud").link(readme::KNUCKLES),
        choice("side", "Side", "left", &SIDES).help("The car's left or right corner: a right knuckle is the left one mirrored"),
        num("caster", "Caster (°)", 10.0, 0.0, 30.0).help("The steering axis tilted back, seen from the side, degrees: it centres the steering and gives trail. RC buggies run 10° to 25°").link(readme::GEOMETRY).section("Steering axis").when(front()),
        num("kpi", "Kingpin inclination (°)", 0.0, 0.0, 15.0).help("The steering axis tilted in at the top, seen from the front, degrees: it moves the axis's ground point towards the tire, cutting the scrub radius").link(readme::GEOMETRY).when(front()),
        num("lock", "Lock (°)", 30.0, 10.0, 45.0).help("How far the knuckle steers each way, degrees: its joint's limits, and the angle the reply gives the steered camber at").when(front()),
        num("arm", "Steering arm (mm, 0 = from the scale)", 0.0, 0.0, 50.0)
            .help("From the kingpin to the tie rod's ball, in mm: longer arms need more servo travel. 0: 15 at 1/10. A rear carrier's toe link arm takes the same length")
            .link(readme::STEERING)
            .section("Steering arm"),
        num("beta", "Steering arm angle (°)", 25.0, -30.0, 60.0)
            .help("The arm's angle from the car's length, towards its middle behind the axle (or out from it in front), degrees. The steering command solves it for the Ackermann asked for: about 25° at 1/10")
            .link(readme::ACKERMANN)
            .when(front()),
        choice("steer", "Tie rod", "behind", &STEERS).help("Whether the tie rod runs behind the axle or in front of it").link(readme::STEERING).when(front()),
        choice("axle", "Axle", "stub", &AXLES).help("What the wheel turns on: a printed or steel stub for a free-turning hub, or bearing seats for a driven axle").link(readme::AXLES).section("Axle"),
        hex_field(),
        num("wheel", "Wheel Ø (mm, 0 = from the scale)", 0.0, 0.0, 300.0).help("The tire's outside diameter, in mm: the scrub radius and the trail are measured at the ground. 0: 85 at 1/10").link(readme::GEOMETRY),
        num("offset", "Rim offset (mm)", 0.0, -20.0, 20.0).help("The rim's offset as OmiWheels gives it, in mm: positive puts the wheel's centre inboard of its hub's face, which cuts the scrub radius").link(readme::GEOMETRY),
        num("thickness", "Thickness (mm, 0 = from the parts)", 0.0, 0.0, 40.0).help("The knuckle's thickness along the axle, in mm. 0: as thick as its seats, kingpin and arm need, 8 at 1/10 or more").section("Body"),
    ];
    // The balls, as the ball joint's form has them.
    let joint = super::balljoint::entry();
    for key in ["ball", "diameter", "bought_ball"] {
        f.push(joint.field(key).expect("the ball joint's field").clone().section(if key == "ball" { "Balls" } else { "" }));
    }
    if let Some(last) = f.iter_mut().find(|x| x.key == "diameter") {
        last.section = None;
    }
    if let Some(last) = f.iter_mut().find(|x| x.key == "bought_ball") {
        last.section = None;
    }
    let arm = super::arm::entry();
    f.push(arm.field("pin").expect("the arm's pin").clone().titled("Kingpin or hinge pin").section("Pin").when(kingpin()));
    f.push(arm.field("pin_diameter").expect("the arm's pin").clone().when(kingpin()));
    f.push(joints_field("Joints: the knuckle steers on its kingpin", "A revolute joint about the steering axis, held to the C-hub or the design, between the locks. Clear it to place the parts only"));
    declare("knuckle", "Steering knuckle", "Knuckle", f)
}

/// The kinds of knuckle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pivots {
    Kingpin,
    Balls,
    Pin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axle {
    Stub,
    Steel,
    Bearings,
}

/// A knuckle worked out: its shape in its own frame, and what it makes of the corner.
#[derive(Clone, Debug)]
pub struct Knuckle {
    pub front: bool,
    pub pivots: Pivots,
    pub right: bool,
    pub axis: Axis,
    pub lock: f64,
    /// The steering (or toe link) arm: its length, its angle (degrees) and whether it is behind.
    pub arm: Option<(f64, f64, bool)>,
    pub axle: Axle,
    pub hex: Hex,
    /// The axle's hole as drawn: a press fit for a stub, the bearings' bore clearance.
    pub hole: f64,
    pub bearing: Option<(Bearing, f64)>,
    pub wheel: f64,
    pub offset: f64,
    pub ball: Ball,
    /// The kingpin or hinge pin: its kind, diameter, the hole holding it and the bore turning on it.
    pub pin: Option<(Pin, f64, f64, f64)>,
    pub thickness: f64,
    /// The kingpin's plane, above the bed.
    pub kingpin_z: f64,
    /// The ends' flats, ± along the kingpin from its point at the axle.
    pub ends: f64,
    pub radius: f64,
    /// The steering arm's height along Y.
    pub arm_height: f64,
    /// The arm's length from the scale, where a kingpin knuckle's arm was made longer than it so
    /// that the tie rod clears the C-hub ([`arm_clear_of_chub`]).
    pub arm_from: Option<f64>,
    /// Whether the arm's parts were found clear of the C-hub through the lock, its arm from the
    /// scale's search having measured it.
    pub arm_clears: bool,
    /// Where that search found its arm: the length a millimetre's step first cleared (none where
    /// the scale's did), and whether it kept the arm's ball and cup clear of the wheel
    /// ([`arm_clear_of_chub`]); a larger lock's search starts from there ([`limited_lock`]).
    arm_search: Option<(Option<f64>, bool)>,
    /// A kingpin knuckle's C-hub's relief on the steering arm's side ([`Relief`]).
    pub relief: Option<Relief>,
    /// A kingpin knuckle whose arm's parts come within the print gap of its C-hub inside its lock:
    /// how far it steers each way with them clear, whole degrees ([`chub_clear_lock`]); its joint
    /// turns no further.
    pub clear_lock: Option<f64>,
    /// A kingpin knuckle planned at a smaller lock than asked, so that the C-hub's relief keeps the
    /// top jaw half the plain jaw and three lines round the camber stud's seat ([`limited_lock`]):
    /// the lock asked and why. Its `lock` is the one it is planned and built at.
    pub limited: Option<(f64, LockLimit)>,
    /// Where that search stopped on its work ([`LOCK_WORK`]) with whole degrees over the lock it
    /// found untried, and where: more may be had by asking for it.
    pub limited_budget: Option<Untried>,
    /// How far a printed kingpin's end stands past the bottom jaw for its retainer's hole or its
    /// clip's groove.
    pub pin_stub: f64,
    /// A thin printed kingpin's clip ([`super::arm::Clip`]).
    pub clip: Option<super::arm::Clip>,
    /// A kingpin knuckle's C-hub's top jaw's wing, set-over and back ([`chub_wings`]), as the plan
    /// settled them.
    pub wings: Option<Wings>,
}

/// What the knuckle needs clear round its axle: the bearings' seats or the axle's hole.
fn axle_room(k: &Knuckle) -> f64 {
    k.bearing.map_or(k.hole / 2.0, |(_, seat)| seat / 2.0)
}

/// The steering arm's ball seat's boss: the seat's wall round its pilot.
const ARM_BOSS: f64 = 4.0;
/// The steering arm's height along the knuckle's Y: its ball's seat is on its top, half of it up
/// from the arm's middle.
pub const ARM_HEIGHT: f64 = 8.0;
/// The gap the C-hub leaves round the knuckle, and its spine's and jaws' thickness.
const C_HUB_SPINE: f64 = 4.0;
const C_HUB_JAW: f64 = 3.6;
/// How far past the top jaw's outer face, along the kingpin, the camber stud's seat is.
const C_HUB_STUD: f64 = 4.0;

impl Knuckle {
    fn tan_caster_in_plane(&self) -> f64 {
        self.axis.caster.to_radians().tan() * self.axis.kpi.to_radians().cos()
    }

    /// The kingpin's direction in the knuckle's frame: in its plane, leaning back by the caster.
    pub fn k(&self) -> V3 {
        unit([self.tan_caster_in_plane(), 1.0, 0.0])
    }

    /// Square to the kingpin in the knuckle's plane.
    pub fn across(&self) -> V3 {
        let k = self.k();
        [k[1], -k[0], 0.0]
    }

    /// The kingpin's point at the axle, Q.
    pub fn q(&self) -> V3 {
        [0.0, 0.0, self.kingpin_z]
    }

    /// The point `u` along the kingpin from Q.
    pub fn on_axis(&self, u: f64) -> V3 {
        add(self.q(), scale(self.k(), u))
    }

    /// The axle's direction in the knuckle's frame, out towards the wheel: leaning λ from Z.
    pub fn axle_dir(&self) -> V3 {
        let (s, c) = self.axis.kpi.to_radians().sin_cos();
        [0.0, -s, c]
    }

    fn cos_kpi(&self) -> f64 {
        self.axis.kpi.to_radians().cos()
    }

    /// Where the knuckle's frame goes in the car (x forward, y left, z up), the kingpin's point Q
    /// at hub height over the origin, `radius` up, the wheel on +Y (on −Y on the right).
    pub fn to_car(&self) -> Place {
        let (s, c) = self.axis.kpi.to_radians().sin_cos();
        let (z, r) = (self.kingpin_z, self.wheel / 2.0);
        if self.right {
            Place { x: [1.0, 0.0, 0.0], y: [0.0, s, c], z: [0.0, -c, s], at: [0.0, round(z * c), round(r - z * s)] }
        } else {
            Place { x: [-1.0, 0.0, 0.0], y: [0.0, -s, c], z: [0.0, c, s], at: [0.0, round(-z * c), round(r - z * s)] }
        }
    }

    /// The hand the knuckle is drawn in.
    pub fn hand(&self) -> Hand {
        Hand { mirror: self.right }
    }

    /// A point of the knuckle's frame, as drawn in its hand, in the car.
    pub fn car(&self, p: V3) -> V3 {
        self.to_car().point(self.hand().point(p))
    }

    pub fn car_dir(&self, d: V3) -> V3 {
        self.to_car().direction(self.hand().point(d))
    }

    /// How far out along the axle the wheel's centre plane is from the kingpin at hub height: to
    /// the outboard face, a 0.3 mm shim, the hex, less the rim's offset.
    pub fn wheel_offset(&self) -> f64 {
        (self.thickness - self.kingpin_z) / self.cos_kpi() + 0.3 + self.hex.thickness - self.offset
    }

    pub fn corner(&self) -> Corner {
        Corner { axis: self.axis, radius: self.wheel / 2.0, offset: self.wheel_offset(), lead: 0.0 }
    }

    /// The steering arm's seat, where its ball stud stands on the arm's top, in the knuckle's frame:
    /// the arm `a` long at `beta` from the car's length, behind (back and in) or in front (forward
    /// and out).
    pub fn arm_seat(&self) -> Option<V3> {
        let (a, beta, behind) = self.arm?;
        let (s, c) = beta.to_radians().sin_cos();
        let (sl, cl) = self.axis.kpi.to_radians().sin_cos();
        // In toward the car's middle is (0, sin λ, −cos λ) in the knuckle's frame.
        let (x, inward) = if behind { (a * c, a * s) } else { (-a * c, -a * s) };
        Some([x, inward * sl + self.arm_height / 2.0, self.kingpin_z - inward * cl])
    }

    /// The ball studs' seats at the kingpin's ends, top and bottom, and the way each stud points.
    pub fn end_seats(&self) -> [(V3, V3); 2] {
        let k = self.k();
        [(self.on_axis(self.ends), k), (self.on_axis(-self.ends), scale(k, -1.0))]
    }

    /// The hinge pin's boss under a pin carrier (or a C-hub): its centre along the kingpin.
    fn pin_boss_u(&self, below: f64) -> f64 {
        let r = self.pin.map_or(3.0, |(_, _, held, _)| held / 2.0 + 1.6);
        -(below + r + 1.0)
    }

    pub fn pin_boss_radius(&self) -> f64 {
        self.pin.map_or(3.0, |(_, _, held, bore)| held.max(bore) / 2.0 + 3.0 * 0.42)
    }
}

/// The knuckle the form asks for, worked out and checked.
pub fn plan(p: &Params, ctx: &Ctx) -> Result<Knuckle, Failure> {
    planned(p, ctx, true)
}

/// The steering arm a kingpin knuckle from the scale would have ([`plan`]), with
/// [`Knuckle::arm_from`] where it is lengthened: where the arm found for the asked lock clears and
/// its relief keeps the floors ([`arm_clear_of_chub`]), the plan keeps it, unlimited, and is not
/// worked out further (its top jaw's wing); otherwise it is worked out whole.
pub fn planned_arm(p: &Params, ctx: &Ctx) -> Result<Knuckle, Failure> {
    planned(p, ctx, false)
}

fn planned(p: &Params, ctx: &Ctx, whole: bool) -> Result<Knuckle, Failure> {
    let pr = &ctx.printer;
    let front = p.choice("type") != "rear";
    let pivots = match p.choice("pivot") {
        "kingpin" => Pivots::Kingpin,
        "pin" => Pivots::Pin,
        _ => Pivots::Balls,
    };
    if front && pivots == Pivots::Pin {
        return Err(Failure::Input("pivot", "is a hinge pin, on which a front knuckle cannot steer: a kingpin or ball studs".into()));
    }
    if !front && pivots == Pivots::Kingpin {
        return Err(Failure::Input("pivot", "is a kingpin, but a rear hub carrier does not steer: ball studs, or a hinge pin and a camber stud".into()));
    }
    let axle = match p.choice("axle") {
        "steel" => Axle::Steel,
        "bearings" => Axle::Bearings,
        _ => Axle::Stub,
    };
    if pivots == Pivots::Kingpin && axle == Axle::Bearings {
        return Err(Failure::Input("axle", "is bearing seats for a driven axle, which the C-hub's back would block: ball studs carry a driven front knuckle".into()));
    }
    let axis = if front { Axis { caster: p.num("caster"), kpi: p.num("kpi") } } else { Axis { caster: 0.0, kpi: 0.0 } };
    let hex = hex_of(p, ctx);
    let wheel = sized(p.num("wheel"), 85.0, 20.0, 1.0, ctx.scale);
    let bearing = if axle == Axle::Bearings {
        // The largest bearing for the axle: a wheel's bearings carry the car.
        let b = BEARINGS.iter().filter(|b| (b.bore - hex.axle).abs() < 1e-9).max_by(|a, b| a.outer.total_cmp(&b.outer)).ok_or_else(|| Failure::Input("axle", format!("finds no bearing for a {} mm axle in the table", mm(hex.axle))))?;
        Some((*b, ctx.hole(b.outer + pr.fit_press)))
    } else {
        None
    };
    let hole = match axle {
        Axle::Bearings => ctx.hole(hex.axle + pr.fit_loose),
        _ => ctx.hole(hex.axle + pr.fit_press),
    };
    let ball = ball_of(p, ctx)?;
    let pin = if matches!(pivots, Pivots::Kingpin | Pivots::Pin) {
        let pv = super::arm::pivot_of(&Params::check(&super::arm::entry(), &json!({"pin": p.choice("pin"), "pin_diameter": p.num("pin_diameter")}))?, ctx).map_err(|e| match e {
            Failure::Input("pin_diameter", why) => Failure::Input("pin_diameter", why),
            other => other,
        })?;
        Some((pv.pin, pv.diameter, pv.held, pv.bore))
    } else {
        None
    };
    // From the scale: the scale's, as the rack's (from 1/16 down the bellcranks' are longer, and
    // the steering's reply gives the arm to give the knuckles).
    let a = sized(p.num("arm"), 15.0, 5.0, 0.5, ctx.scale);
    let arm = if front {
        Some((a, p.num("beta"), p.choice("steer") != "front"))
    } else if pivots == Pivots::Balls {
        // A rear upright's toe link, straight back.
        Some((a, 0.0, true))
    } else {
        None
    };
    let mut k = Knuckle {
        front,
        pivots,
        right: p.choice("side") == "right",
        axis,
        lock: if front { p.num("lock") } else { 0.0 },
        arm,
        axle,
        hex,
        hole,
        bearing,
        wheel,
        offset: p.num("offset"),
        ball,
        pin,
        thickness: 0.0,
        kingpin_z: 0.0,
        ends: 0.0,
        radius: 0.0,
        arm_height: ARM_HEIGHT,
        arm_from: None,
        arm_search: None,
        arm_clears: false,
        relief: None,
        clear_lock: None,
        limited: None,
        limited_budget: None,
        wings: None,
        pin_stub: match pin {
            Some((Pin::Printed, d, ..)) => PinRetainer::of(d, ctx).stub(),
            _ => 0.0,
        },
        clip: match pin {
            Some((Pin::Printed, d, ..)) if pivots == Pivots::Kingpin => PinRetainer::of(d, ctx).clip(),
            _ => None,
        },
    };
    body_of(&mut k, ctx, p.num("thickness"))?;
    let from_scale = p.num("arm") <= 0.0;
    let base = k.clone();
    k = fitted(&base, ctx, from_scale, p.num("thickness"), None, from_scale.then_some(usize::MAX));
    if !whole && k.arm_clears {
        return Ok(k);
    }
    if k.pivots == Pivots::Kingpin && k.front {
        // A relief that would bite the top jaw and leave it carrying less than JAW_LEAST of the
        // plain jaw, or cut within two printed lines of the camber stud's seat, would have to be
        // floored there, the arm's parts then meeting the C-hub inside the lock; and an arm from
        // the scale no length of which clears with a relief that needs neither meets it. The
        // knuckle is planned instead at a whole lock under it that needs neither and, its arm from
        // the scale, clears, searched within a bound on its work ([`limited_lock`]).
        let most = k.arm.map_or(0.0, |a| arm_longest(a.0));
        if let Some(why) = short_of_floors(&mut k, ctx).or_else(|| (from_scale && !k.arm_clears).then_some(LockLimit::Clear(most))) {
            let asked = k.lock;
            let mut under = base.clone();
            // The lock the search found is checked again on the plan as built, its wing worked out
            // whole ([`short_of_floors`]) and its arm's parts measured through it: where it fails
            // that, the search goes on under it.
            loop {
                let untried;
                (k, untried) = limited_lock(&under, ctx, from_scale, p.num("thickness"));
                k.limited_budget = untried;
                if k.lock <= 0.0 || !k.arm_clears || built_keeps(&mut k, ctx) {
                    break;
                }
                under.lock = k.lock;
            }
            k.limited = Some((asked, why));
        }
        if k.wings.is_none() {
            let c = chub_shape(&k, ctx);
            k.wings = Some(chub_wings(&k, ctx, c.jaw_r, c.spine_r, c.lift));
        }
    }
    // Not clear as an arm from the scale must be ([`arm_clear_of_chub`]): it turns only as far as
    // it is clear with the margin ([`chub_clear_lock`]).
    let g = gap(ctx);
    if k.pivots == Pivots::Kingpin && k.front && !k.arm_clears && (chub_gap_below(&k, ctx, 0.5, g) < g || chub_gap_below(&k, ctx, 0.25, g) < g) {
        k.clear_lock = Some(chub_clear_lock(&k, ctx));
    }
    Ok(k)
}

/// The least a C-hub's top jaw is left carrying, of what the plain jaw carries along its layers,
/// where the relief for the steering arm's parts would cut it further: past it the lock is limited
/// instead ([`limited_lock`]).
pub const JAW_LEAST: f64 = 0.5;

/// Why a kingpin knuckle's lock was limited ([`Knuckle::limited`]): the relief for the asked lock
/// would have left the top jaw carrying the share of the plain jaw it gives, under
/// [`JAW_LEAST`]; or it would have cut within two printed lines of the camber stud's seat; or, the
/// arm from the scale, no length of it clears the C-hub with a relief that does neither.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LockLimit {
    Jaw(f64),
    Seat,
    /// No arm from the scale's up to this length clears with a relief that needs neither.
    Clear(f64),
}

/// The knuckle `base` (its body sized, no relief yet) with the relief its lock takes, and, a kingpin
/// knuckle's arm from the scale (`from_scale`), lengthened as far as clears the C-hub
/// ([`arm_clear_of_chub`]), after what a smaller lock's search found (`after`); a `probe` keeps no
/// arm that does not clear, and stops where this thread's clearance work reaches it
/// ([`evaluated`]).
fn fitted(base: &Knuckle, ctx: &Ctx, from_scale: bool, thickness: f64, after: Option<&Knuckle>, probe: Option<usize>) -> Knuckle {
    let mut k = base.clone();
    k.relief = chub_relief(&k, ctx);
    k.wings = None;
    if k.pivots == Pivots::Kingpin && k.front && from_scale {
        if let Some(longer) = arm_clear_of_chub(&k, ctx, thickness, after, probe) {
            k = longer;
        }
    }
    k
}

/// Why a kingpin knuckle's relief would have to be floored, if it would: it cuts within two
/// printed lines of the camber stud's seat, or bites the top jaw and leaves it carrying less than
/// [`JAW_LEAST`] of the plain jaw with its wing ([`chub_wings`]). The wing worked out is kept on
/// the knuckle ([`Knuckle::wings`]), which must have none for a relief or an arm it no longer has.
fn short_of_floors(k: &mut Knuckle, ctx: &Ctx) -> Option<LockLimit> {
    let r = k.relief.as_ref()?;
    if r.seat_short {
        return Some(LockLimit::Seat);
    }
    let c = chub_shape(k, ctx);
    let spine_top = -c.lift + C_HUB_SPINE;
    if r.edge.iter().filter(|e| e.0 >= spine_top - 1e-9).all(|e| r.keep(e.0) >= c.jaw_r - 1e-9) {
        return None;
    }
    if k.wings.is_none() {
        k.wings = Some(chub_wings(k, ctx, c.jaw_r, c.spine_r, c.lift));
    }
    let times = k.wings.as_ref().map_or(1.0, |w| w.times);
    (times < JAW_LEAST - 1e-9).then_some(LockLimit::Jaw(times))
}

/// Whether a kingpin knuckle's relief keeps the floors ([`short_of_floors`]): its top jaw's wing
/// worked out only as far as says whether the jaw carries [`JAW_LEAST`] ([`jaw_carries`]), and not
/// kept.
fn keeps_floors(k: &mut Knuckle, ctx: &Ctx) -> bool {
    let Some(r) = k.relief.as_ref() else { return true };
    if r.seat_short {
        return false;
    }
    let c = chub_shape(k, ctx);
    let spine_top = -c.lift + C_HUB_SPINE;
    if r.edge.iter().filter(|e| e.0 >= spine_top - 1e-9).all(|e| r.keep(e.0) >= c.jaw_r - 1e-9) {
        return true;
    }
    match &k.wings {
        Some(w) => w.times >= JAW_LEAST - 1e-9,
        None => jaw_carries(k, ctx, c.jaw_r, c.spine_r, c.lift, JAW_LEAST - 1e-9),
    }
}

/// Whether a kingpin knuckle as built keeps the floors, its wing worked out whole and kept
/// ([`short_of_floors`]), and its arm's parts the print gap clear of the C-hub through the lock.
fn built_keeps(k: &mut Knuckle, ctx: &Ctx) -> bool {
    let g = gap(ctx);
    short_of_floors(k, ctx).is_none() && chub_gap_below(k, ctx, 0.5, g) >= g && chub_gap_below(k, ctx, 0.25, g) >= g
}

/// How much clearance work (each relief worked out and each measure of the arm's parts against the
/// C-hub one, each top jaw's wing [`WING_WORK`]: [`evaluated`]) the search for a limited lock may
/// spend going down its ladder and refining upward ([`limited_lock`]): the least (in tens) that
/// keeps every limited lock on the tests' grid within five degrees of the best found by asking each
/// whole degree (70 does not, at 1/24 on 30° of caster and 15° of KPI). The heaviest inputs then
/// take 6.0e9 to 6.4e9 of the host's fuel (1/10 and 1/8 at a 45° lock on 30° of caster, or a 60°
/// arm angle; 1/28 in ASA), under the 1e10 the plugin asks.
const LOCK_WORK: usize = 80;

/// A top jaw's wing worked out costs about as much as eight reliefs or measures.
const WING_WORK: usize = 8;

thread_local! {
    static EVALUATED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How much clearance work this thread has done: what [`LOCK_WORK`] bounds.
fn evaluated() -> usize {
    EVALUATED.with(std::cell::Cell::get)
}

fn evaluation(work: usize) {
    EVALUATED.with(|e| e.set(e.get() + work));
}

/// Where a limited lock's search stopped on its work ([`limited_lock`]): refining upward, a
/// degree or two over the lock it found untried; or going down its ladder, the lock taken its
/// bottom rung's, the rungs over it untried.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Untried {
    Degrees,
    Ladder,
}

/// `base` planned whole ([`fitted`]: its relief, and an arm from the scale lengthened for it) at
/// a whole lock under its own whose relief keeps the floors ([`keeps_floors`]) and whose arm's
/// parts are clear of the C-hub; held straight where none on the ladder does. Where the search
/// stopped on its work ([`LOCK_WORK`]) with whole degrees over the lock it found untried, and
/// where, is returned with it.
///
/// Searched down a ladder five degrees a step from the lock asked, the first lock that keeps them
/// taken (0° last: held straight where it does not either), then refined upward a whole degree at a
/// time while that keeps them, short of the rung over it (or the lock asked), each larger lock's arm
/// searched from where the smaller one found its own. The search stops where its work reaches
/// [`LOCK_WORK`], an arm's search with it: refining, at the lock it has; going down, at the ladder's
/// bottom rung (the first five degrees or less), searched whole, or where that does not keep them
/// the rest of the ladder down, searched whole. An arm turned less passes no nearer the C-hub (its
/// poses are some of those of the larger lock), so the arm's parts clear a smaller lock where they
/// clear a larger one; the top jaw's wing is not so ordered, and a lock over the first that fails
/// may keep them again. Stopped on its work, a lock asked can give less than a smaller one asked
/// (at 1/10 on 30° of caster, 45° asked gives 26°, 30° asked 27°).
fn limited_lock(base: &Knuckle, ctx: &Ctx, from_scale: bool, thickness: f64) -> (Knuckle, Option<Untried>) {
    let g = gap(ctx);
    let most = evaluated().saturating_add(LOCK_WORK);
    // The lock planned, an arm's search stopped at `upto`: whether it keeps them, none where the
    // search stopped first.
    let at = |lock: i32, after: Option<&Knuckle>, upto: usize| -> Option<(bool, Knuckle)> {
        let mut turned = base.clone();
        turned.lock = f64::from(lock);
        let mut turned = fitted(&turned, ctx, from_scale, thickness, after, Some(upto));
        if from_scale && !turned.arm_clears && evaluated() >= upto {
            return None;
        }
        // An arm the search found clear keeps the floors too.
        let keeps = turned.arm_clears || keeps_floors(&mut turned, ctx) && chub_gap_below(&turned, ctx, 0.5, g) >= g && chub_gap_below(&turned, ctx, 0.25, g) >= g;
        turned.arm_clears = keeps;
        Some((keeps, turned))
    };
    // The least lock known not to keep them: the one asked, then each rung that does not.
    let mut over = base.lock.ceil() as i32;
    let mut spent = false;
    let (mut lock, mut best) = loop {
        let rung = (over - 5).max(0);
        match at(rung, None, if spent { usize::MAX } else { most }) {
            Some((true, turned)) => break (rung, turned),
            Some((false, turned)) if rung == 0 => return (turned, None),
            Some(_) => over = rung,
            None => {
                // Spent going down: the bottom rung, then the rest down, searched whole.
                spent = true;
                let bottom = over - 5 * ((over - 1) / 5);
                match at(bottom, None, usize::MAX) {
                    Some((true, turned)) => return (turned, (bottom + 5 < over).then_some(Untried::Ladder)),
                    _ if bottom + 5 >= over => over = bottom,
                    _ => {}
                }
            }
        }
    };
    if spent {
        return (best, (lock + 1 < over).then_some(Untried::Degrees));
    }
    while lock + 1 < over {
        match at(lock + 1, Some(&best), most) {
            Some((true, turned)) => {
                lock += 1;
                best = turned;
            }
            Some(_) => break,
            None => return (best, Some(Untried::Degrees)),
        }
    }
    (best, None)
}

/// Sizes the knuckle's body round its axle, kingpin and arm: its thickness, its kingpin's plane,
/// its radius and its ends; refused where the wheel or the print face cannot be had.
fn body_of(k: &mut Knuckle, ctx: &Ctx, given: f64) -> Result<(), Failure> {
    let (thickness, kingpin_z) = depth_of(k, ctx, given)?;
    k.thickness = thickness;
    k.kingpin_z = kingpin_z;
    // The axle leans λ through the kingpin's plane, so its mouth on the bed lies kingpin_z tan λ up
    // the kingpin from Q, and on the outboard face less than that down it.
    let tilt = kingpin_z * k.axis.kpi.to_radians().tan();
    k.radius = (axle_room(k) + 2.5 + tilt).max(ctx.scale.size(6.0, 4.0, 0.5));
    k.ends = (axle_room(k) + 3.5 + tilt).max(ctx.scale.size(12.0, 6.0, 0.5));
    if k.wheel_offset() < 0.0 {
        return Err(Failure::Input("offset", format!("puts the wheel's centre {} mm inside the knuckle's steering axis: a smaller offset", mm(-k.wheel_offset()))));
    }
    if knuckle_face(k, ctx.bed_chamfer()).is_none() {
        return Err(Failure::Input("kpi", "leaves the knuckle no flat on its inboard face between its axle and its end to print on: less KPI, or a thinner knuckle".into()));
    }
    Ok(())
}

/// The longest a kingpin knuckle's arm from the scale `from` is made: a chosen bound, twice the
/// scale's or 25 mm, whichever is longer, and no more than the form's 50. It takes every default
/// with up to 20° of caster, at every scale (29.5 mm at 1/8, 20 at 1/28); past it the knuckle grows
/// as thick as the arm reaches in (a 49.5 mm arm at 60° made a 1/16 knuckle 66 mm thick).
fn arm_longest(from: f64) -> f64 {
    (2.0 * from).max(25.0).min(50.0)
}

/// A kingpin knuckle whose arm from the scale is lengthened, by half millimetres, until the arm's
/// ball, its stud, the tie rod's cup and the tie rod ([`Steered`]) stay the print gap clear of the
/// C-hub's jaws and spine through the lock ([`chub_gap`]), its body sized again for each length;
/// the scale's own where it is clear already. With the tie rod behind, the arm's ball swings in
/// towards the spine as the knuckle steers, and the cup round it (9.6 mm across at 1/10) is level
/// with the top jaw: from 13° of steer at 1/10 it came within the gap of the jaw, 2.45 mm into it
/// at the 30° lock; the C-hub is relieved on the arm's side ([`Relief`]), and the scale's arm (the
/// steering's) now clears it at every scale with the default caster. Searched a millimetre at a
/// time on points a millimetre apart, then from the half millimetre below that on points half a
/// millimetre apart, a length kept only once clear on those and on points a quarter millimetre
/// apart, and, where the scale's arm keeps them clear of the wheel, none whose ball or cup comes
/// within the gap of it ([`arm_clear_of_wheel`]).
/// Where no length up to [`arm_longest`] clears, the one that comes least near the C-hub of
/// those tried a millimetre apart is kept (the scale's where that is nearest), not clear
/// ([`Knuckle::clear_lock`]); where the body cannot be sized for one, the scale's.
///
/// A `probe` ([`limited_lock`]) wants only a length that clears: one whose relief is short of the
/// camber stud's seat's floor on the spine's heights alone ([`seat_short_soon`]) is passed over
/// without the rest of its relief, and none that does not clear is measured or kept. It stops,
/// none kept, once this thread's clearance work ([`evaluated`]) reaches what it is given.
///
/// `after`: the same knuckle at a smaller lock, as its search found it ([`Knuckle::arm_search`]).
/// What does not clear at a lock does not at a larger one (its poses are some of the larger's), so
/// the lengths that search passed over are not tried again: the millimetre's search goes on from
/// where it stopped, the half millimetre's from the length it kept. Where the wheel's rim was
/// looked at there and is not here, or the other way, it is searched whole.
fn arm_clear_of_chub(k: &Knuckle, ctx: &Ctx, given: f64, after: Option<&Knuckle>, probe: Option<usize>) -> Option<Knuckle> {
    let g = gap(ctx);
    let spent = || probe.is_some_and(|most| evaluated() >= most);
    let probe = probe.is_some();
    let (a0, beta, behind) = k.arm?;
    // The knuckle with the arm `a` long, its body sized for it; its relief worked out only for a
    // length the rim leaves ([`chub_relief`] costs the most of the search).
    let sized = |a: f64| {
        let mut longer = k.clone();
        longer.arm = Some((a, beta, behind));
        longer.wings = None;
        body_of(&mut longer, ctx, given).ok()?;
        Some(longer)
    };
    let relieved = |mut longer: Knuckle| {
        longer.relief = chub_relief(&longer, ctx);
        longer
    };
    let clear = |k: &Knuckle, step: f64| chub_gap_below(k, ctx, step, g) >= g;
    // A length is kept only where its relief also keeps the floors ([`keeps_floors`]): a shorter
    // arm whose relief would need one turns less ([`limited_lock`]) than a longer one that does not.
    // A longer arm swings its ball and the cup on it out towards the wheel's rim: where the scale's
    // arm keeps them clear of it, none is taken that brings them within the gap of it. Where the
    // scale's does not (the cup in the barrel's inside, from 1/16 down), the reply warns of it
    // whatever the length.
    let rim_from = arm_clear_of_wheel(k, ctx, g);
    let rim = |k: &Knuckle| !rim_from || arm_clear_of_wheel(k, ctx, g);
    // The length a smaller lock kept and where its millimetre's search stopped.
    let (kept, stopped) = match after.filter(|a| a.arm_clears).and_then(|a| Some((a.arm?.0, a.arm_search?))) {
        Some((kept, (stopped, rim_there))) if rim_there == rim_from => (kept, stopped),
        _ => (a0, None),
    };
    if kept <= a0 + 1e-9 {
        let mut same = k.clone();
        if clear(k, 1.0) && clear(k, 0.5) && clear(k, 0.25) && keeps_floors(&mut same, ctx) {
            same.arm_clears = true;
            same.arm_search = Some((None, rim_from));
            return Some(same);
        }
    }
    let most = arm_longest(a0);
    let mut a = stopped.map_or(a0, |c| c - 1.0);
    let mut best = (if probe { f64::INFINITY } else { chub_gap(k, ctx, 1.0) }, None);
    let coarse = loop {
        a += 1.0;
        if spent() {
            return None;
        }
        if a > most + 1e-9 {
            let (_, longer) = best;
            return longer.map(|mut l: Knuckle| {
                l.arm_from = Some(a0);
                l
            });
        }
        let longer = sized(a)?;
        if !rim(&longer) {
            continue;
        }
        if probe && seat_short_soon(&longer, ctx) {
            continue;
        }
        let mut longer = relieved(longer);
        if !longer.relief.as_ref().is_some_and(|r| r.seat_short) && clear(&longer, 1.0) && keeps_floors(&mut longer, ctx) {
            break a;
        }
        if probe {
            continue;
        }
        // Measured only until it comes as near as the best so far.
        let near = chub_gap_below(&longer, ctx, 1.0, best.0);
        if near > best.0 {
            best = (near, Some(longer));
        }
    };
    let mut a = (coarse - 0.5).max(a0 + 0.5).max(kept);
    while a <= most + 1e-9 {
        if spent() {
            return None;
        }
        let longer = sized(a)?;
        if !rim(&longer) {
            a += 0.5;
            continue;
        }
        let mut longer = relieved(longer);
        if clear(&longer, 0.5) && keeps_floors(&mut longer, ctx) && clear(&longer, 0.25) {
            longer.arm_from = Some(a0);
            longer.arm_clears = true;
            longer.arm_search = Some((Some(coarse), rim_from));
            return Some(longer);
        }
        a += 0.5;
    }
    None
}

/// How far apart along the kingpin and up a C-hub's relief is worked out, and how finely across.
const RELIEF_STEP: f64 = 0.5;
const RELIEF_FINE: f64 = 0.25;

/// What is cut from a kingpin knuckle's C-hub on the steering arm's side, so that the arm's ball,
/// its stud, the tie rod's cup and the tie rod ([`Steered`]) pass its top jaw and its spine the
/// print gap clear through the lock: everything `side` of the kingpin (±1 along the knuckle's
/// across) further across than `edge` keeps at each height, from `u0` to `u1` along the kingpin
/// from Q. Its edge comes no nearer than the kingpin's line in the spine, nor than half the jaw's
/// width past it in the top jaw; from the jaw's half width under the kingpin it keeps three lines
/// beside the kingpin's hole, and the top jaw is whole across by the kingpin's height, where its
/// sides carry the kingpin's pull; it comes in or out no faster than it rises, so that the
/// C-hub over it leans no more than 45°, and past its last height it comes out at 45° until it is
/// clear of the C-hub (`far` across). The top jaw's leg is set over by as much on the side away
/// from the arm ([`Wings::setover`]), so that it keeps its width. Round the camber stud's seat
/// through the spine it keeps a collar ([`Relief::collar`]) where it would cut nearer the seat.
#[derive(Clone, Debug, PartialEq)]
pub struct Relief {
    pub side: f64,
    pub u0: f64,
    pub u1: f64,
    /// (z in the knuckle's frame, how far across the C-hub is kept), every [`RELIEF_STEP`] up from
    /// the C-hub's bed.
    pub edge: Vec<(f64, f64)>,
    pub far: f64,
    /// Where the relief would come within [`grain::WALL_LINES`] printed lines of the camber stud's
    /// seat in the spine, and what the arm carries passes that far round the seat clear: the seat's
    /// axis (x, y in the knuckle's frame), the collar's radius, and the spine's top (z), up to which
    /// the C-hub is kept within the radius.
    pub collar: Option<([f64; 2], f64, f64)>,
    /// Where it would, and what the arm carries passes nearer (from 1/16 down, the arm's parts not
    /// scaling with the C-hub): how far the seat is moved across the kingpin away from the arm,
    /// along the knuckle's across, so that the relief leaves those lines round it
    /// ([`seat_moved`]).
    pub seat_across: f64,
    /// Where the spine is too narrow for that, the seat is moved to its middle; where that leaves
    /// less than two lines either side, short: the knuckle is then planned at a smaller lock whose
    /// relief leaves them ([`limited_lock`]).
    pub seat_short: bool,
}

/// The camber stud's seat through a kingpin knuckle's C-hub's spine: its diameter as drawn, and
/// how far round its axis [`grain::WALL_LINES`] printed lines of wall reach.
fn seat_ring(k: &Knuckle, ctx: &Ctx) -> (f64, f64) {
    let seat = pilot(k.ball.thread(), ctx.printer.hole_comp);
    (seat, seat / 2.0 + grain::WALL_LINES * ctx.printer.line)
}

/// Moves the camber stud's seat (`seat` across) across away from the arm where the relief `r`
/// comes nearer it in the spine than leaves [`grain::WALL_LINES`] printed lines (`line` wide) of
/// wall and keeps no collar round it ([`Relief::collar`]): as far as leaves them, and the spine's
/// other side them too; where the spine is too narrow for both, to its middle between them, as
/// long as that leaves two lines either side. Where it does not, short ([`Relief::seat_short`]):
/// the knuckle is planned at a smaller lock.
fn seat_moved(r: &mut Relief, c: &ChubShape, seat: f64, line: f64) {
    r.seat_across = 0.0;
    r.seat_short = false;
    let ring = seat / 2.0 + grain::WALL_LINES * line;
    let spine_top = -c.lift + C_HUB_SPINE;
    let keep = r.edge.iter().filter(|e| e.0 <= spine_top + 1e-9).map(|e| e.1).fold(r.keep(spine_top), f64::min);
    let need = ring - keep;
    if r.collar.is_some() || need <= 0.0 || r.u1 <= c.stud_u - ring || r.u0 >= c.stud_u + ring {
        return;
    }
    let most = (c.spine_r - ring).max(0.0);
    let shift = if need <= most { need } else { ((c.spine_r - keep) / 2.0).max(0.0) };
    r.seat_across = -r.side * shift;
    r.seat_short = need > most + 1e-9 && (c.spine_r + keep - seat) / 2.0 < 2.0 * line - 1e-9;
}

impl Relief {
    /// The wall the top jaw keeps on the arm's side beside a kingpin hole `held` across at the
    /// height `kingpin_z`, `jaw_r` the jaw's half width: the least over the hole's height.
    pub fn beside(&self, kingpin_z: f64, held: f64, jaw_r: f64) -> f64 {
        (0..=8)
            .map(|i| kingpin_z - held / 2.0 + held * f64::from(i) / 8.0)
            .map(|z| self.keep(z).min(jaw_r) - held / 2.0)
            .fold(jaw_r - held / 2.0, f64::min)
    }

    /// How far across on the arm's side the C-hub is kept at the height `z` (the knuckle's frame):
    /// infinite where nothing is cut.
    pub fn keep(&self, z: f64) -> f64 {
        let (first, last) = (self.edge[0], self.edge[self.edge.len() - 1]);
        let v = if z <= first.0 {
            first.1
        } else if z >= last.0 {
            last.1 + (z - last.0)
        } else {
            let i = self.edge.partition_point(|e| e.0 <= z).max(1);
            let (a, b) = (self.edge[i - 1], self.edge[i]);
            a.1 + (b.1 - a.1) * (z - a.0) / (b.0 - a.0)
        };
        if v >= self.far {
            f64::INFINITY
        } else {
            v
        }
    }

    /// Whether it cuts the point `p` of the knuckle's frame.
    pub fn cuts(&self, k: &Knuckle, p: V3) -> bool {
        let r = sub(p, k.q());
        let u = crate::geometry::dot(r, k.k());
        u >= self.u0 && u <= self.u1 && crate::geometry::dot(r, k.across()) * self.side > self.keep(p[2]) && !self.collar.is_some_and(|(c, ring, top)| p[2] <= top && (p[0] - c[0]).hypot(p[1] - c[1]) <= ring)
    }

    /// The least it keeps across, and the heights it cuts between (the knuckle's frame).
    pub fn deepest(&self) -> (f64, f64, f64) {
        let least = self.edge.iter().map(|e| e.1).fold(f64::INFINITY, f64::min);
        let cut: Vec<f64> = self.edge.iter().filter(|e| e.1 < self.far).map(|e| e.0).collect();
        let last = self.edge[self.edge.len() - 1];
        (least, cut.first().copied().unwrap_or(last.0), last.0 + (self.far - last.1).max(0.0))
    }
}

/// The relief a kingpin knuckle's C-hub takes ([`Relief`]); none where nothing of the arm comes
/// within the print gap of it, or for any other knuckle. At each height every [`RELIEF_STEP`] from
/// the C-hub's bed to the top jaw's half width under the kingpin, its spine (under the spine's top)
/// or its top jaw (over it) is searched in from its side on the arm's side every [`RELIEF_FINE`]
/// across, on points [`RELIEF_STEP`] apart along the kingpin within reach of the arm's parts, to the
/// first line of them all the print gap clear; the edge kept at the nearest such line at that
/// height or the ones either side.
pub fn chub_relief(k: &Knuckle, ctx: &Ctx) -> Option<Relief> {
    relief_to(k, ctx, f64::INFINITY)
}

/// Whether a kingpin knuckle's relief is short of the camber stud's seat's floor
/// ([`Relief::seat_short`]) on the spine's heights and the one over them alone: the heights over
/// them only cut it further where they cut at all, so it is then short whole too.
fn seat_short_soon(k: &Knuckle, ctx: &Ctx) -> bool {
    let c = chub_shape(k, ctx);
    relief_to(k, ctx, -c.lift + C_HUB_SPINE + RELIEF_STEP).is_some_and(|r| r.seat_short)
}

/// [`chub_relief`] worked out on the heights up to `top` alone.
fn relief_to(k: &Knuckle, ctx: &Ctx, top: f64) -> Option<Relief> {
    if !(k.pivots == Pivots::Kingpin && k.front) {
        return None;
    }
    evaluation(1);
    let st = Steered::of(k, ctx)?;
    let c = chub_shape(k, ctx);
    // Clear by the gap and the margin its points half a millimetre apart and the poses a degree
    // apart leave ([`Steered::margin`]): its faces clear between them.
    let g = gap(ctx) + st.margin(RELIEF_STEP);
    let side = -away_from_arm(k);
    let across = k.across();
    let (lo, hi) = st.reach();
    let (u0, u1) = (lo - g - RELIEF_STEP, hi + g + RELIEF_STEP);
    let spine_top = -c.lift + C_HUB_SPINE;
    let wide = c.jaw_r.max(c.spine_r);
    let far = wide + RELIEF_STEP;
    // Whole across by the kingpin's height, and beside the kingpin's hole under it three lines of
    // its side kept: the jaw's sides there carry the kingpin's pull ([`build_chub`]'s ratings).
    let ceiling = k.kingpin_z;
    let held = k.pin.map_or(3.0, |(_, _, held, _)| held);
    let beside = (k.kingpin_z - c.jaw_r, held / 2.0 + grain::WALL_LINES * ctx.printer.line);
    let jaw = (c.jaw_u - C_HUB_JAW / 2.0, c.jaw_u + C_HUB_JAW / 2.0);
    let at = |u: f64, v: f64, z: f64| {
        let o = k.on_axis(u);
        [o[0] + across[0] * side * v, o[1] + across[1] * side * v, z]
    };
    let levels = ((ceiling.min(top) + c.lift) / RELIEF_STEP).floor().max(0.0) as i32;
    // At each height, the first line in from the arm's side that is all clear.
    let rows: Vec<(f64, f64)> = (0..=levels)
        .map(|j| {
            let z = -c.lift + RELIEF_STEP * f64::from(j);
            let (ua, ub) = if z <= spine_top { (u0, u1) } else { (u0.max(jaw.0), u1.min(jaw.1)) };
            if ua > ub {
                return (z, f64::INFINITY);
            }
            let nu = ((ub - ua) / RELIEF_FINE).ceil().max(1.0) as i32;
            let us: Vec<f64> = (0..=nu).map(|i| ua + (ub - ua) * f64::from(i) / f64::from(nu)).collect();
            let mut v = wide;
            let mut clear_at = f64::INFINITY;
            // The point that kept the last line from being clear is tried first on the next, and
            // the line's others outwards from it, nearest first: the same lines are found, sooner.
            let mut witness = 0;
            let n = us.len();
            while v >= -wide - 1e-9 {
                if st.clear_by(at(us[witness], v, z), g) {
                    let w = witness;
                    let order = (1..n).flat_map(|d| [w.checked_sub(d), Some(w + d)]).flatten().filter(|&i| i < n);
                    match order.into_iter().find(|&i| !st.clear_by(at(us[i], v, z), g)) {
                        Some(i) => witness = i,
                        None => {
                            clear_at = v;
                            break;
                        }
                    }
                }
                v -= RELIEF_FINE;
            }
            // The side itself clear: nothing to cut here.
            (z, if clear_at >= wide - 1e-9 { f64::INFINITY } else { clear_at })
        })
        .collect();
    if rows.iter().all(|r| r.1.is_infinite()) {
        return None;
    }
    // The nearest of its own and its neighbours', no nearer than the kingpin's line in the spine
    // and half the jaw's width past it over the spine, and no further out than lets the edge reach
    // `far` at 45° by the ceiling.
    let n = rows.len();
    let mut edge: Vec<(f64, f64)> = (0..n)
        .map(|j| {
            let near = rows[j.saturating_sub(1)..(j + 2).min(n)].iter().map(|r| r.1).fold(f64::INFINITY, f64::min);
            let z = rows[j].0;
            let v = if near.is_finite() { near } else { far };
            let least = if z <= spine_top { 0.0 } else if z >= beside.0 { beside.1 } else { -c.jaw_r / 2.0 };
            (z, v.max(least).max(far - (ceiling - z)).min(far))
        })
        .collect();
    // In or out no faster than it rises: cut further where the next height in comes in faster.
    for j in 1..n {
        edge[j].1 = edge[j].1.min(edge[j - 1].1 + (edge[j].0 - edge[j - 1].0));
    }
    for j in (0..n.saturating_sub(1)).rev() {
        edge[j].1 = edge[j].1.min(edge[j + 1].1 + (edge[j + 1].0 - edge[j].0));
    }
    // Up to the last height it cuts at.
    let last = edge.iter().rposition(|e| e.1 < far - 1e-9)?;
    edge.truncate(last + 1);
    let mut relief = Relief { side, u0, u1, edge, far, collar: None, seat_across: 0.0, seat_short: false };
    // The camber stud's seat through the spine keeps three lines of wall round it: where the relief
    // would cut nearer, a collar that far round the seat is kept over the spine's height, its side
    // and its top every [`RELIEF_STEP`] the gap and the margin clear of what the arm carries; where
    // they are not, the seat is moved across away from the arm ([`seat_moved`]).
    let (seat, ring) = seat_ring(k, ctx);
    let o = k.on_axis(c.stud_u);
    let centre = [o[0], o[1]];
    let bites = u1 > c.stud_u - ring && u0 < c.stud_u + ring && (relief.keep(spine_top) < ring || relief.edge.iter().any(|e| e.0 <= spine_top + 1e-9 && e.1 < ring));
    if bites {
        let turns = (std::f64::consts::TAU * ring / RELIEF_STEP).ceil() as i32;
        let levels = ((spine_top + c.lift) / RELIEF_STEP).ceil() as i32;
        let mut points: Vec<V3> = Vec::new();
        for i in 0..turns {
            let t = std::f64::consts::TAU * f64::from(i) / f64::from(turns);
            for l in 0..=levels {
                points.push([centre[0] + ring * t.cos(), centre[1] + ring * t.sin(), -c.lift + (spine_top + c.lift) * f64::from(l) / f64::from(levels)]);
            }
        }
        let n = (ring / RELIEF_STEP).ceil() as i32;
        for i in -n..=n {
            for j in -n..=n {
                let (x, y) = (ring * f64::from(i) / f64::from(n), ring * f64::from(j) / f64::from(n));
                if x.hypot(y) <= ring {
                    points.push([centre[0] + x, centre[1] + y, spine_top]);
                }
            }
        }
        if points.iter().all(|&p| st.clear_by(p, g)) {
            relief.collar = Some((centre, ring, spine_top));
        } else {
            seat_moved(&mut relief, &c, seat, ctx.printer.line);
        }
    }
    Some(relief)
}

/// A C-hub's sizes round its knuckle: its jaws' half width across the kingpin, its spine's, how
/// far its frame is lifted from the knuckle's (its spine's inboard face on the bed), the pin boss's
/// radius, and along the kingpin from Q the jaws' middles, the boss's and the camber stud's seat.
#[derive(Clone, Copy, Debug)]
struct ChubShape {
    jaw_r: f64,
    spine_r: f64,
    lift: f64,
    rb: f64,
    jaw_u: f64,
    boss_u: f64,
    stud_u: f64,
}

fn chub_shape(k: &Knuckle, ctx: &Ctx) -> ChubShape {
    let g = gap(ctx);
    let held = k.pin.map_or(3.0, |(_, _, held, _)| held);
    let jaw_r = held / 2.0 * 1.42 + 2.0;
    let rb = k.pin_boss_radius();
    let spine_r = jaw_r.max(rb + 1.0).max(4.0);
    // Its own frame: the knuckle's, lifted so its spine's inboard face is on the bed, the spine
    // set back far enough for the knuckle to steer to both locks.
    let lift = spine_drop(k, spine_r, g) + C_HUB_SPINE;
    ChubShape { jaw_r, spine_r, lift, rb, jaw_u: k.ends + g + C_HUB_JAW / 2.0, boss_u: -(k.ends + g + C_HUB_JAW + rb + 1.0), stud_u: k.ends + g + C_HUB_JAW + C_HUB_STUD }
}

/// The least gap between what the steering arm carries ([`Steered`]) and a kingpin knuckle's
/// C-hub's jaws and spine, the knuckle steered every degree to either lock: points of their faces
/// no more than `step` apart, in the knuckle's frame, those along the kingpin within reach of the
/// arm's parts. Infinite without an arm.
pub fn chub_gap(k: &Knuckle, ctx: &Ctx, step: f64) -> f64 {
    chub_gap_below(k, ctx, step, f64::NEG_INFINITY)
}

/// [`chub_gap`], stopped at the first point nearer than `stop`: whether it is clear by `stop` needs
/// no more.
fn chub_gap_below(k: &Knuckle, ctx: &Ctx, step: f64, stop: f64) -> f64 {
    let Some(st) = Steered::of(k, ctx) else { return f64::INFINITY };
    evaluation(1);
    let points = chub_points(k, ctx, step, &st);
    // Those the ball's centre swings nearest first, so that a point within `stop` is soon found.
    let mut keyed: Vec<(f64, V3)> = points.into_iter().map(|p| (st.ball_swing_distance(p), p)).collect();
    keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut least = f64::INFINITY;
    for (_, p) in &keyed {
        least = st.least_gap_under(*p, least);
        if least < stop {
            break;
        }
    }
    least
}

/// How far a kingpin knuckle steers each way with what its steering arm carries ([`Steered`]) the
/// print gap clear of its C-hub, on [`chub_gap`]'s points half a millimetre apart, by the gap and
/// the margin those points and the poses a degree apart leave ([`Steered::margin`]): the whole
/// degrees out from straight on that are clear both ways, up to its lock.
pub fn chub_clear_lock(k: &Knuckle, ctx: &Ctx) -> f64 {
    let Some(st) = Steered::of(k, ctx) else { return k.lock };
    let g = gap(ctx) + st.margin(0.5);
    let points = chub_points(k, ctx, 0.5, &st);
    let steps = (st.poses.len() as i32 - 1) / 2;
    let clear = |i: i32| {
        let pose = &st.poses[(i + steps) as usize];
        points.iter().all(|&p| st.near(pose, p) >= g || st.gap_at(pose, p) >= g)
    };
    let mut most = -1;
    for i in 0..=steps {
        if clear(i) && clear(-i) {
            most = i;
        } else {
            break;
        }
    }
    if most < 0 {
        0.0
    } else {
        (k.lock * f64::from(most) / f64::from(steps.max(1))).floor()
    }
}

/// [`chub_gap`]'s points: the C-hub's jaws, its spine and its relief, `step` apart, in the
/// knuckle's frame, those along the kingpin within reach of the arm's parts `st`.
fn chub_points(k: &Knuckle, ctx: &Ctx, step: f64, st: &Steered) -> Vec<V3> {
    let c = chub_shape(k, ctx);
    let (kk, across, q) = (k.k(), k.across(), k.q());
    let (lo, hi) = st.reach();
    let g = gap(ctx);
    let near = |p: V3| {
        let h = crate::geometry::dot(sub(p, q), kk);
        h >= lo - g - step && h <= hi + g + step
    };
    let count = |a: f64, b: f64| ((b - a) / step).ceil().max(1.0) as i32;
    let at = |a: f64, b: f64, i: i32, n: i32| a + (b - a) * f64::from(i) / f64::from(n);
    let mut points: Vec<V3> = Vec::new();
    // The jaws: boxes along the kingpin, across it and up from the spine's inboard face.
    for uc in [c.jaw_u, -c.jaw_u] {
        let (u0, u1, v0, v1, z0, z1) = (uc - C_HUB_JAW / 2.0, uc + C_HUB_JAW / 2.0, -c.jaw_r, c.jaw_r, -c.lift, k.kingpin_z + c.jaw_r);
        let (nu, nv, nz) = (count(u0, u1), count(v0, v1), count(z0, z1));
        let p = |u: f64, v: f64, z: f64| {
            let o = k.on_axis(u);
            [o[0] + across[0] * v, o[1] + across[1] * v, z]
        };
        // Its six faces, each a grid on two of the three ways.
        let mut face = |a: (f64, f64, i32), b: (f64, f64, i32), put: &dyn Fn(f64, f64) -> V3| {
            for i in 0..=a.2 {
                for j in 0..=b.2 {
                    let pt = put(at(a.0, a.1, i, a.2), at(b.0, b.1, j, b.2));
                    if near(pt) {
                        points.push(pt);
                    }
                }
            }
        };
        for u in [u0, u1] {
            face((v0, v1, nv), (z0, z1, nz), &|v, z| p(u, v, z));
        }
        for v in [v0, v1] {
            face((u0, u1, nu), (z0, z1, nz), &|u, z| p(u, v, z));
        }
        for z in [z0, z1] {
            face((u0, u1, nu), (v0, v1, nv), &|u, v| p(u, v, z));
        }
    }
    // The spine: its top face, and its sides up from the bed.
    let xy = |u: f64| {
        let o = k.on_axis(u);
        [o[0], o[1]]
    };
    let centres = [xy(c.jaw_u), xy(-c.jaw_u), xy(c.boss_u), xy(c.stud_u)];
    let spine = hull(&centres, c.spine_r);
    let top = -c.lift + C_HUB_SPINE;
    let (x0, x1) = (centres.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min) - c.spine_r, centres.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max) + c.spine_r);
    let (y0, y1) = (centres.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min) - c.spine_r, centres.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max) + c.spine_r);
    let (nx, ny) = (count(x0, x1), count(y0, y1));
    for i in 0..=nx {
        for j in 0..=ny {
            let pt = [at(x0, x1, i, nx), at(y0, y1, j, ny), top];
            if near(pt) && crate::outline::clearance(&spine, [pt[0], pt[1]]) >= 0.0 {
                points.push(pt);
            }
        }
    }
    // Its sides: round each centre and along the sides between them, where that is the hull's edge.
    let nz = count(-c.lift, top);
    let mut edge: Vec<[f64; 2]> = Vec::new();
    let turns = (std::f64::consts::TAU * c.spine_r / step).ceil() as i32;
    for (m, a) in centres.iter().enumerate() {
        edge.extend((0..turns).map(|i| {
            let t = std::f64::consts::TAU * f64::from(i) / f64::from(turns);
            [a[0] + c.spine_r * t.cos(), a[1] + c.spine_r * t.sin()]
        }));
        for b in &centres[m + 1..] {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = dx.hypot(dy).max(1e-9);
            let n = count(0.0, l);
            for side in [1.0, -1.0] {
                let o = [-dy / l * c.spine_r * side, dx / l * c.spine_r * side];
                edge.extend((0..=n).map(|i| [at(a[0], b[0], i, n) + o[0], at(a[1], b[1], i, n) + o[1]]));
            }
        }
    }
    for e in edge {
        if near([e[0], e[1], top]) && crate::outline::clearance(&spine, e).abs() < 1e-6 {
            for l in 0..=nz {
                let pt = [e[0], e[1], at(-c.lift, top, l, nz)];
                if near(pt) {
                    points.push(pt);
                }
            }
        }
    }
    // The relief: what it cuts is gone, and its own faces are the C-hub's there: its edge at each
    // height `step` apart, along the kingpin where the spine (under the spine's top) or the top jaw
    // (over it) reaches that far across.
    if let Some(r) = &k.relief {
        points.retain(|p| !r.cuts(k, *p));
        let (_, _, top_cut) = r.deepest();
        let nz = count(-c.lift, top_cut.min(k.kingpin_z));
        let jaw = (c.jaw_u - C_HUB_JAW / 2.0, c.jaw_u + C_HUB_JAW / 2.0);
        for l in 0..=nz {
            let z = at(-c.lift, top_cut.min(k.kingpin_z), l, nz);
            let v = r.keep(z);
            if !v.is_finite() {
                continue;
            }
            let (ua, ub) = if z <= top + 1e-9 { (r.u0, r.u1) } else { (r.u0.max(jaw.0), r.u1.min(jaw.1)) };
            if ua > ub || (z > top + 1e-9 && v > c.jaw_r) {
                continue;
            }
            let nu = count(ua, ub);
            for i in 0..=nu {
                let o = k.on_axis(at(ua, ub, i, nu));
                let pt = [o[0] + across[0] * r.side * v, o[1] + across[1] * r.side * v, z];
                if near(pt) && (z > top + 1e-9 || crate::outline::clearance(&spine, [pt[0], pt[1]]) >= 0.0) {
                    points.push(pt);
                }
            }
        }
        // The collar kept round the camber stud's seat: its side and its top.
        if let Some((o, ring, collar_top)) = r.collar {
            let turns = (std::f64::consts::TAU * ring / step).ceil() as i32;
            let nz = count(-c.lift, collar_top);
            for i in 0..turns {
                let t = std::f64::consts::TAU * f64::from(i) / f64::from(turns);
                for l in 0..=nz {
                    let pt = [o[0] + ring * t.cos(), o[1] + ring * t.sin(), at(-c.lift, collar_top, l, nz)];
                    if near(pt) {
                        points.push(pt);
                    }
                }
            }
            let n = count(0.0, ring);
            for i in -n..=n {
                for j in -n..=n {
                    let (x, y) = (ring * f64::from(i) / f64::from(n), ring * f64::from(j) / f64::from(n));
                    if x.hypot(y) <= ring && near([o[0] + x, o[1] + y, collar_top]) {
                        points.push([o[0] + x, o[1] + y, collar_top]);
                    }
                }
            }
        }
    }
    points
}

/// The knuckle's thickness along the axle, and its kingpin's plane: as thick as its seats need,
/// the kingpin's bore and the steering arm's seat (which a rear-steer arm brings in towards the
/// bed, a front-steer one out). `given` is the form's (0: auto).
fn depth_of(k: &Knuckle, ctx: &Ctx, given: f64) -> Result<(f64, f64), Failure> {
    let pr = &ctx.printer;
    let (sl, cl) = k.axis.kpi.to_radians().sin_cos();
    let tan = sl / cl;
    let mut least = ctx.scale.size(8.0, 4.0, 0.2);
    if let Some((b, seat)) = k.bearing {
        let cone = (seat - k.hole) / 2.0 / (45f64 - k.axis.kpi).to_radians().tan();
        least = least.max((2.0 * b.width_shielded + 2.0 * seat / 2.0 * tan + cone + 0.6) * cl);
    } else {
        least = least.max(1.5 * k.hex.axle * cl);
    }
    // What the kingpin's plane needs round it: its bore's teardrop, or a ball stud's pilot. Past
    // the teardrop's tip, 1.2 mm, and where the thickness is the parts' the three printed lines a
    // bore pushed open wants ([`grain::WALL_LINES`]): with the plane set by the arm, 1.2 left the
    // kingpin's bore's wall a few hundredths short of them.
    let tip = if given > 0.0 { 1.2 } else { (grain::WALL_LINES * pr.line).max(1.2) };
    let room = match k.pin {
        Some((_, _, held, bore)) if k.pivots == Pivots::Kingpin => held.max(bore) / 2.0 * 1.42 + tip,
        _ => pilot(k.ball.thread(), pr.hole_comp) / 2.0 + 1.6,
    };
    let (below, above) = match k.arm {
        Some((a, beta, behind)) => {
            let inward = a * beta.to_radians().sin() * if behind { 1.0 } else { -1.0 };
            (inward * cl + ARM_BOSS, -inward * cl + ARM_BOSS)
        }
        None => (0.0, 0.0),
    };
    let wanted = if given > 0.0 { given } else { least };
    let mut t = ctx.layers(wanted.max(least));
    let mut z = (t / 2.0).max(below).max(room);
    for _ in 0..3 {
        t = ctx.layers(t.max(z + room).max(z + above));
        z = (t / 2.0).max(below).max(room);
    }
    if given > 0.0 && t > given + 1e-9 {
        return Err(Failure::Input("thickness", format!("is {} mm: the knuckle's seats, kingpin and arm need {} mm", mm(given), mm(t))));
    }
    Ok((t, round(z)))
}

/// What a built knuckle made: its parts, and where its balls and arm are in the car.
pub struct Built {
    pub knuckle: usize,
    pub chub: Option<usize>,
    pub studs: Vec<usize>,
    pub extra: Vec<usize>,
    /// The steering arm's ball's centre in the car.
    pub arm_ball: Option<V3>,
    pub ball_centres: Vec<V3>,
    /// A printed kingpin's clip, held on the C-hub with the kingpin.
    pub clip: Option<usize>,
}

/// The knuckle's part names, for the run's stems.
pub fn stems(k: &Knuckle) -> Vec<String> {
    let mut out = vec![stem(k)];
    if k.pivots == Pivots::Kingpin {
        out.push(format!("C-hub {}", side_word(k)));
    }
    if let Some((Pin::Printed, d, ..)) = k.pin.filter(|_| k.pivots == Pivots::Kingpin) {
        out.push(kingpin_stem(k));
        if k.clip.is_some() {
            out.push(clip_stem(d));
        }
    }
    match k.axle {
        Axle::Stub => out.push(stub_stem(k)),
        Axle::Steel => out.push(format!("Steel axle {} (reference)", mm(k.hex.axle))),
        Axle::Bearings => {}
    }
    out.push(stud_stem(&k.ball));
    out
}

fn side_word(k: &Knuckle) -> &'static str {
    if k.right {
        "right"
    } else {
        "left"
    }
}

fn stem(k: &Knuckle) -> String {
    format!("{} {}", if k.front { "Knuckle" } else { "Hub carrier" }, side_word(k))
}

fn kingpin_stem(k: &Knuckle) -> String {
    let d = k.pin.map_or(3.0, |p| p.1);
    format!("Kingpin {} x {}", mm(d), mm(kingpin_length(k)))
}

fn stub_stem(k: &Knuckle) -> String {
    format!("Stub axle {} x {}", mm(k.hex.axle), mm(stub_length(k)))
}

/// The C-hub's gap round the knuckle.
fn gap(ctx: &Ctx) -> f64 {
    ctx.printer.gap
}

/// The printed kingpin's length: from the top jaw's outer face to the bottom one's, and its end
/// past it for its retainer's hole where it has one ([`super::arm::PinRetainer`]).
fn kingpin_length(k: &Knuckle) -> f64 {
    2.0 * (k.ends + 0.3 + C_HUB_JAW) + k.pin_stub
}

/// The printed stub's length: through the knuckle, a shim and the hex.
fn stub_length(k: &Knuckle) -> f64 {
    round((k.thickness + 0.2) / k.cos_kpi() + 0.3 + k.hex.thickness + 0.3)
}

/// A plane square to `normal`, through `origin`, its sketch y the knuckle's Z where it can be
/// (so a teardrop drawn on it points up as it prints).
fn square_to(origin: V3, normal: V3) -> Plane {
    let up = [0.0, 0.0, 1.0];
    let n = unit(normal);
    let y = unit(sub(up, scale(n, crate::geometry::dot(up, n))));
    let x = cross(y, n);
    Plane::Custom { origin: origin.map(round), x, y }
}

/// Builds a knuckle and what goes with it; its parts placed with `place` (the knuckle's frame in
/// the set's). `stud` is a ball stud part to place again, where the caller made one. Returns the
/// parts and where the balls are.
#[allow(clippy::too_many_arguments)]
pub fn build_knuckle(run: &mut Run, ctx: &Ctx, k: &Knuckle, place: Place, stud: Option<usize>, shared: &mut Shared, show: bool, out: &mut Value) -> Result<Built, Failure> {
    let pr = &ctx.printer;
    let hand = k.hand();
    let c = ctx.bed_chamfer();
    let (index, name) = run.part(&stem(k))?;
    // The body: round the axle's boss and the kingpin's ends, flat at the ends.
    slab(run, &name, "body", hand, &|i: f64| body_outline(k, i), k.thickness, c, Op::New)?;
    // Flat ends square to the kingpin: the C-hub's jaws or the studs' flanges bear on them.
    let kk = k.k();
    extrude(run, &name, "ends", hand, Plane::Across(-0.5), &flats(k), 0.0, k.thickness + 1.0, Op::Cut, json!({}))?;
    // The steering arm (or the toe link's), standing on the bed under its sloping top.
    if let Some(seat) = k.arm_seat() {
        let h = k.arm_height;
        let (x, z) = (seat[0], seat[2]);
        let sign = x.signum();
        let end = x + sign * ARM_BOSS;
        let side = vec![polygon(&[[0.0, 0.0], [end, 0.0], [end, z + ARM_BOSS], [0.0, k.thickness]])];
        let y_top = seat[1];
        extrude(run, &name, "arm", hand, Plane::Front(-y_top), &side, 0.0, h, Op::Join, json!({}))?;
        let hole = pilot(k.ball.thread(), pr.hole_comp);
        extrude(run, &name, "arm seat", hand, Plane::Front(-(y_top + 0.5)), &[circle([x, z], hole / 2.0)], 0.0, h + 1.0, Op::Cut, json!({}))?;
        // The arm stands over the axle's mouth from the kingpin's line out, and filled the body's
        // chamfer round the mouth there, leaving a tooth of it at either side of the arm into the
        // chamfer 0.03 mm thick: the chamfer cut again, 45° from the mouth's rim on the bed.
        if k.axle != Axle::Bearings && c > 0.0 {
            let r = k.hole / 2.0;
            let cone = polygon(&[[r - 0.3, -0.5], [r + c + 0.5, -0.5], [r - 0.3, c + 0.3]]);
            revolve(run, &name, "axle mouth", hand, axle_mouth(k), &[cone], Op::Cut)?;
        }
    }
    // A pin carrier's hinge boss along X under it.
    if k.pivots == Pivots::Pin {
        let (_, _, _, bore) = k.pin.expect("a pin carrier has a pin");
        let rb = k.pin_boss_radius();
        let b = k.on_axis(k.pin_boss_u(k.ends - 2.0));
        let length = ctx.scale.size(8.0, 4.0, 0.5);
        let plane = Plane::Custom { origin: [round(b[0] - length / 2.0), 0.0, 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] };
        extrude(run, &name, "pin boss", hand, plane, &arch(round(b[1]), rb, rb), 0.0, length, Op::Join, json!({}))?;
        let drop = moved(&teardrop(bore / 2.0, if bore < 5.0 { Tip::Pointed } else { Tip::Truncated }, pr.layer / 2.0), Move::at(0.0, [round(b[1]), round(rb)]));
        let plane = Plane::Custom { origin: [round(b[0] - length / 2.0 - 0.5), 0.0, 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] };
        extrude(run, &name, "pin bore", hand, plane, &drop, 0.0, length + 1.0, Op::Cut, json!({}))?;
        out["hinge_pin"] = json!({"bore_mm": round(bore), "boss_length_mm": length, "height_mm": round(rb)});
    }
    // The kingpin's bore, or the ball studs' seats, along the kingpin.
    match k.pivots {
        Pivots::Kingpin => {
            let (_, _, _, bore) = k.pin.expect("a kingpin");
            let drop = teardrop(bore / 2.0, if bore < 5.0 { Tip::Pointed } else { Tip::Truncated }, pr.layer / 2.0);
            extrude(run, &name, "kingpin bore", hand, square_to(k.on_axis(k.ends + 1.0), scale(kk, -1.0)), &drop, 0.0, 2.0 * k.ends + 2.0, Op::Cut, json!({}))?;
        }
        _ => {
            let hole = pilot(k.ball.thread(), pr.hole_comp);
            let seats = k.end_seats();
            let wanted = if k.pivots == Pivots::Pin { 1 } else { 2 };
            for (what, (at, n)) in ["top seat", "bottom seat"].iter().zip(seats).take(wanted) {
                extrude(run, &name, what, hand, square_to(at, scale(n, -1.0)), &[circle([0.0, 0.0], hole / 2.0)], 0.0, 2.0 * k.ball.thread().diameter() + 1.0, Op::Cut, json!({}))?;
            }
        }
    }
    // The axle: a press-fit hole for the stub, or the bearings' seats, along the leaning axle.
    let a = k.axle_dir();
    let below = sub(k.q(), scale(a, (k.kingpin_z + 1.0) / k.cos_kpi()));
    let normal_plane = |o: V3| Plane::Custom { origin: o.map(round), x: [1.0, 0.0, 0.0], y: [0.0, a[2], -a[1]] };
    match k.bearing {
        None => {
            extrude(run, &name, "axle hole", hand, normal_plane(below), &[circle([0.0, 0.0], k.hole / 2.0)], 0.0, (k.thickness + 2.0) / k.cos_kpi(), Op::Cut, json!({}))?;
        }
        Some((b, seat)) => {
            // One revolve about the axle: the lower seat, a cone up to the bore within the overhang
            // limit less the lean, the bore, the upper seat.
            let tan = k.axis.kpi.to_radians().tan();
            let (rs, rh, w) = (seat / 2.0, k.hole / 2.0, b.width_shielded);
            let s_bed = -k.kingpin_z / k.cos_kpi();
            let s_top = (k.thickness - k.kingpin_z) / k.cos_kpi();
            let low = s_bed + rs * tan + w;
            let cone = (rs - rh) / (45f64 - k.axis.kpi).to_radians().tan();
            let high = s_top - rs * tan - w;
            let section = vec![polygon(&[[0.0, s_bed - rs * tan - 0.5], [rs, s_bed - rs * tan - 0.5], [rs, low], [rh, low + cone], [rh, high], [rs, high], [rs, s_top + rs * tan + 0.5], [0.0, s_top + rs * tan + 0.5]])];
            // The plane and the axis from the same rounded numbers, so that the axis lies in the
            // plane exactly as SolidCraft reads them.
            let (q, a) = (k.q().map(round), a.map(round));
            let plane = Plane::Custom { origin: q, x: [1.0, 0.0, 0.0], y: a };
            let (plane, pieces) = hand.sketch(plane, &section);
            let sketch = run.sketch(&crate::sketch::Sketch::of(format!("{name} axle seats section"), plane, &pieces))?;
            let origin = run.world(hand.point(q));
            run.feature("solid.revolve", json!({"sketch": sketch, "axis": {"origin": origin.map(round), "dir": hand.point(a)}, "operation": "cut", "targets": [run.body()], "name": format!("{name} axle seats")}))?;
        }
    }
    run.print_face(hand.point(knuckle_face(k, c).expect("a knuckle's plan leaves it a print face")))?;
    // Flat on its inboard face: its arm and its body in the layers, the axle's seat near upright
    // (KPI leans it at most 15°), the pivots lying along the kingpin in the layers.
    let g = ctx.grain("flat on its inboard face").load(grain::bend("the steering arm", grain::X)).load(grain::hoop("the axle's seat", k.axle_dir()));
    run.layers(match k.pivots {
        Pivots::Kingpin => {
            // Its plane leaves room round the bore's teardrop: 1.2 mm past its tip.
            let (_, _, held, bore) = k.pin.expect("a kingpin");
            let r = held.max(bore) / 2.0;
            g.load(grain::hoop("the kingpin's bore", kk).walled((k.kingpin_z - r).min(k.thickness - k.kingpin_z - 1.42 * r).min(r * 0.42 + 1.2), pr.line))
        }
        Pivots::Pin => {
            let (_, _, _, bore) = k.pin.expect("a pin carrier has a pin");
            g.load(grain::hoop("the hinge pin's bore", grain::X).walled(k.pin_boss_radius() - bore / 2.0, pr.line)).load(grain::thread("the camber stud's pilot", kk))
        }
        _ => g.load(grain::thread("the ball studs' pilots", kk)),
    });
    run.place(index, place);
    let mut built = Built { knuckle: index, chub: None, studs: Vec::new(), extra: Vec::new(), arm_ball: None, ball_centres: Vec::new(), clip: None };
    // The C-hub round a kingpin knuckle, and its printed kingpin.
    if k.pivots == Pivots::Kingpin {
        built.chub = Some(build_chub(run, ctx, k, place, out)?);
        if let Some((Pin::Printed, d, ..)) = k.pin {
            // Down the kingpin from the top jaw's outer face, its head there.
            let start = k.on_axis(k.ends + gap(ctx) + C_HUB_JAW);
            let x = hand.point(scale(kk, -1.0));
            let z = [0.0, 0.0, 1.0];
            let y = cross(z, x);
            let at = sub(hand.point(start), scale(z, PIN_FLAT * d / 2.0));
            let pin_place = Place { x, y, z, at }.then(&place);
            let pin = once(run, shared, &kingpin_stem(k), pin_place, |run| build_pin(run, ctx, d, kingpin_length(k), &kingpin_stem(k)))?;
            built.extra.push(pin);
            // Its clip, in the groove past the bottom jaw.
            if let Some(c) = &k.clip {
                let clip = once(run, shared, &clip_stem(d), clip_on_pin(c, kingpin_length(k)).then(&pin_place), |run| build_clip(run, ctx, c, &clip_stem(d)))?;
                built.clip = Some(clip);
            }
        }
    }
    // The axle.
    match k.axle {
        Axle::Stub => {
            let x = hand.point(a);
            let z = [1.0, 0.0, 0.0];
            let y = cross(z, x);
            let start = sub(k.q(), scale(a, k.kingpin_z / k.cos_kpi()));
            let r = k.hex.axle / 2.0;
            let at = sub(hand.point(start), scale(z, PIN_FLAT * r));
            let stub = once(run, shared, &stub_stem(k), Place { x, y, z, at }.then(&place), |run| build_stub(run, ctx, k))?;
            built.extra.push(stub);
        }
        Axle::Steel if show => {
            // Along +X from the knuckle's inboard face, turned onto the axle's way.
            let start = hand.point(sub(k.q(), scale(a, k.kingpin_z / k.cos_kpi())));
            let x = hand.point(a);
            let helper = if x[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
            let y = unit(cross(helper, x));
            let z = cross(x, y);
            let name = format!("Steel axle {} (reference)", mm(k.hex.axle));
            let length = (k.thickness / k.cos_kpi()) + 0.3 + k.hex.thickness + 2.0;
            let axle = once(run, shared, &name, Place { x, y, z, at: start }.then(&place), |run| {
                let (axle, body) = run.part(&name)?;
                run.feature("solid.cylinder", json!({"diameter": k.hex.axle, "height": round(length), "base": [0.0, 0.0, 0.0], "axis": "X", "operation": "new", "name": body, "body_name": body}))?;
                Ok(axle)
            })?;
            built.extra.push(axle);
        }
        _ => {}
    }
    // The ball studs: at the kingpin's ends, and on the steering arm.
    let mut seats: Vec<(V3, V3)> = Vec::new();
    match k.pivots {
        Pivots::Balls => seats.extend(k.end_seats()),
        Pivots::Pin => seats.push(k.end_seats()[0]),
        Pivots::Kingpin => {}
    }
    let arm_seat = k.arm_seat();
    if let Some(s) = arm_seat {
        seats.push((s, [0.0, 1.0, 0.0]));
    }
    let mut first = stud;
    for (at, n) in &seats {
        let Some(part) = (match first {
            Some(s) => Some(s),
            None => build_ball(run, ctx, &k.ball, show)?,
        }) else {
            break;
        };
        let pose = stud_on(at, n, hand).then(&place);
        let index = if first.is_none() {
            first = Some(part);
            run.place(part, pose);
            part
        } else {
            run.again(part, pose)?
        };
        built.studs.push(index);
    }
    let rise = k.ball.rise();
    built.ball_centres = seats.iter().filter(|(at, _)| Some(*at) != arm_seat).map(|(at, n)| place.point(hand.point(add(*at, scale(*n, rise))))).collect();
    built.arm_ball = arm_seat.map(|s| place.point(hand.point(add(s, [0.0, rise, 0.0]))));
    Ok(built)
}

/// The parts a pair of knuckles share, by name: the first knuckle makes them, the second places
/// them again.
pub type Shared = Vec<(String, usize)>;

/// The part named `stem` placed at `pose`: made by `make` the first time, placed again after.
fn once(run: &mut Run, shared: &mut Shared, stem: &str, pose: Place, make: impl FnOnce(&mut Run) -> Result<usize, Failure>) -> Result<usize, Failure> {
    if let Some((_, first)) = shared.iter().find(|(name, _)| name == stem) {
        return run.again(*first, pose);
    }
    let part = make(run)?;
    run.place(part, pose);
    shared.push((stem.to_string(), part));
    Ok(part)
}

/// Where a ball stud stands on a seat at `at`, pointing `n`, in the knuckle's frame as drawn in
/// `hand`: its flange on the seat, its axis along `n`.
fn stud_on(at: &V3, n: &V3, hand: Hand) -> Place {
    let z = hand.point(*n);
    let helper = if z[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
    let x = unit(cross(helper, z));
    let y = cross(z, x);
    Place { x, y, z, at: hand.point(*at) }
}

/// The body's outline, `inset` in from its sides: round the axle's boss and the kingpin's ends (a
/// pin carrier's foot at its hinge boss), and the axle's mouth drawn `inset` larger where it goes
/// through, so the foot chamfers it on the bed. In the knuckle's frame as drawn for the left.
fn body_outline(k: &Knuckle, inset: f64) -> Vec<Piece> {
    let (top, bottom) = (k.on_axis(k.ends), k.on_axis(-k.ends));
    let mut centres = vec![[0.0, 0.0], [top[0], top[1]], [bottom[0], bottom[1]]];
    if k.pivots == Pivots::Pin {
        let b = k.on_axis(k.pin_boss_u(k.ends - 2.0));
        centres[2] = [b[0], b[1]];
    }
    let mut o = hull(&centres, k.radius - inset);
    if k.axle != Axle::Bearings && inset > 0.0 {
        o.push(circle(axle_mouth(k), k.hole / 2.0 + inset));
    }
    o
}

/// What the ends' flats cut away, square to the kingpin: past the top end, and past the bottom one
/// but on a pin carrier.
fn flats(k: &Knuckle) -> Vec<Piece> {
    let (kk, across) = (k.k(), k.across());
    let flat = |u: f64, outward: f64| {
        let o = k.on_axis(u);
        let far = 4.0 * k.radius + 10.0;
        let p = |a: f64, b: f64| [o[0] + kk[0] * a * outward + across[0] * b, o[1] + kk[1] * a * outward + across[1] * b];
        polygon(&[p(0.0, -far), p(far, -far), p(far, far), p(0.0, far)])
    };
    let mut out = vec![flat(k.ends, 1.0)];
    if k.pivots != Pivots::Pin {
        out.push(flat(-k.ends, -1.0));
    }
    out
}

/// The centre of the axle's mouth on the bed: the axle leans λ through Q, kingpin_z over the bed.
fn axle_mouth(k: &Knuckle) -> [f64; 2] {
    [0.0, round(k.kingpin_z * k.axis.kpi.to_radians().tan())]
}

/// How far the axle's mouth reaches on the bed from its centre, along the kingpin: its hole and
/// the hole's chamfer, or its bearing's seat, which leaning λ opens 1 / cos λ longer.
fn mouth_reach(k: &Knuckle, chamfer: f64) -> f64 {
    let room = axle_room(k);
    let chamfered = if k.axle != Axle::Bearings { room + chamfer } else { room };
    chamfered.max(room / k.cos_kpi())
}

/// Where a knuckle's print face is marked: on its inboard face, the point of the kingpin's line
/// from the axle's mouth to the top end's flat that lies deepest in that face, as
/// [`crate::kit::print_point`] finds it on the face as drawn: the body's foot, drawn in by the bed
/// chamfer `chamfer`, cut at the ends' flats, less the axle's mouth. None when no point lies
/// [`crate::kit::PRINT_FACE_MARGIN`] deep. In the knuckle's frame as drawn for the left.
pub fn knuckle_face(k: &Knuckle, chamfer: f64) -> Option<V3> {
    let mut face = body_outline(k, chamfer);
    face.extend(flats(k));
    // The foot's own mouth is a hole in it; the leaning hole's or seat's reach takes its place.
    face.retain(|p| !matches!(p, Piece::Circle { .. }));
    face.push(circle(axle_mouth(k), mouth_reach(k, chamfer)));
    let top = k.on_axis(k.ends);
    let (p, _) = crate::kit::print_point(&face, axle_mouth(k), [top[0], top[1]])?;
    Some([round(p[0]), round(p[1]), 0.0])
}

/// The printed stub axle: a pin lying on its flat along +X, its pilot for the hub's screw along its
/// far end. Returns its index.
fn build_stub(run: &mut Run, ctx: &Ctx, k: &Knuckle) -> Result<usize, Failure> {
    let (index, name) = run.part(&stub_stem(k))?;
    let hand = Hand::DRAWN;
    let r = k.hex.axle / 2.0;
    let l = stub_length(k);
    let across = |x: f64| Plane::Custom { origin: [round(x), 0.0, 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] };
    extrude(run, &name, "shank", hand, across(0.0), &crate::parts::pin_section(r), 0.0, l, Op::New, json!({}))?;
    let screw = if k.hex.axle >= 5.0 { Size::M3 } else { Size::M2 };
    let hole = pilot(screw, ctx.printer.hole_comp);
    let depth = 2.0 * screw.diameter();
    extrude(run, &name, "screw hole", hand, across(l - depth), &[circle([0.0, round(PIN_FLAT * r)], hole / 2.0)], 0.0, depth + 0.5, Op::Cut, json!({}))?;
    run.print_face([round(l / 2.0 - depth / 2.0), 0.0, 0.0])?;
    run.layers(ctx.grain("lying on its flat").load(grain::bend("the stub axle", grain::X)));
    Ok(index)
}

/// The C-hub round a kingpin knuckle, built as it prints on its spine's inboard face: the spine
/// behind the knuckle, the jaws over its ends with the kingpin's holes, the lower arm's clevis pin
/// boss under it and the camber link's stud seat over it. Returns its index.
fn build_chub(run: &mut Run, ctx: &Ctx, k: &Knuckle, place: Place, out: &mut Value) -> Result<usize, Failure> {
    let pr = &ctx.printer;
    let hand = k.hand();
    let (index, name) = run.part(&format!("C-hub {}", side_word(k)))?;
    let g = gap(ctx);
    let (kk, across) = (k.k(), k.across());
    let (_, _, held, bore) = k.pin.expect("a kingpin");
    let shape = chub_shape(k, ctx);
    let ChubShape { jaw_r, spine_r, lift, rb, jaw_u, boss_u, stud_u } = shape;
    let xy = |u: f64| {
        let p = k.on_axis(u);
        [round(p[0]), round(p[1])]
    };
    let jaw_top = lift + k.kingpin_z + jaw_r;
    let length = ctx.scale.size(8.0, 4.0, 0.5);
    let wings = k.wings.clone().unwrap_or_else(|| chub_wings(k, ctx, jaw_r, spine_r, lift));
    let centres = [xy(jaw_u), xy(-jaw_u), xy(boss_u), xy(stud_u)];
    let spine = |i: f64| hull(&centres, spine_r - i);
    slab(run, &name, "spine", hand, &spine, C_HUB_SPINE, ctx.bed_chamfer(), Op::New)?;
    // The jaws: square to the kingpin, standing on the spine, over the kingpin's height.
    let jaw = |u: f64| {
        let c = k.on_axis(u);
        let p = |a: f64, b: f64| [round(c[0] + kk[0] * a + across[0] * b), round(c[1] + kk[1] * a + across[1] * b)];
        let (h, w) = (C_HUB_JAW / 2.0, jaw_r);
        polygon(&[p(-h, -w), p(h, -w), p(h, w), p(-h, w)])
    };
    extrude(run, &name, "jaws", hand, Plane::Across(0.0), &[jaw(jaw_u), jaw(-jaw_u)], 0.0, jaw_top, Op::Join, json!({}))?;
    // The top jaw's wing, on the side across the kingpin away from the steering arm, as thick as
    // the jaw, standing on a foot that widens the spine under it from the jaw towards the camber
    // stud's seat, as long along the kingpin as it reaches past the spine's side. The bottom jaw
    // has none: the lower arm's clevis lugs and its plate swing beside it, past the pin boss's
    // length, as close as the print gap.
    if wings.out > 0.0 {
        let o = k.on_axis(k.ends + g + C_HUB_JAW);
        let plane = Plane::Custom { origin: [round(o[0]), round(o[1]), 0.0], x: across, y: [0.0, 0.0, 1.0] };
        let side = wings.side;
        let p = |v: f64, z: f64| [round(side * v), round(z)];
        let (inner, outer) = (jaw_r - 0.01, jaw_r + wings.out);
        let mut pts = vec![p(inner, C_HUB_SPINE - 0.01), p(outer, C_HUB_SPINE - 0.01), p(inner, C_HUB_SPINE + wings.up)];
        if side < 0.0 {
            pts.reverse();
        }
        extrude(run, &name, "wing", hand, plane, &[polygon(&pts)], 0.0, C_HUB_JAW, Op::Join, json!({}))?;
        if let Some(corners) = wing_foot(k, &wings, jaw_r, spine_r, g) {
            slab(run, &name, "wing foot", hand, &|i: f64| vec![polygon(&inset_quad(&corners, i))], C_HUB_SPINE, ctx.bed_chamfer(), Op::Join)?;
        }
    }
    // The top jaw's leg set over on the wing's side by what the relief takes on the arm's: from the
    // spine's top, its outside past the jaw and the wing, back down the jaw's side.
    if wings.setover.iter().any(|e| e.1 > 0.0) {
        let outline = setover_outline(&wings, jaw_r, lift);
        {
            let o = k.on_axis(k.ends + g + C_HUB_JAW);
            let plane = Plane::Custom { origin: [round(o[0]), round(o[1]), 0.0], x: across, y: [0.0, 0.0, 1.0] };
            let side = wings.side;
            let p = |v: f64, z: f64| [round(side * v), round(z + lift)];
            let (first, last) = (outline[0], outline[outline.len() - 1]);
            let mut pts = vec![p(jaw_r - 0.01, first.1)];
            pts.extend(outline.iter().map(|&(v, z)| p(v, z)));
            pts.push(p(jaw_r - 0.01, last.1 + (last.0 - jaw_r)));
            let area: f64 = (0..pts.len()).map(|i| {
                let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                a[0] * b[1] - b[0] * a[1]
            }).sum();
            if area < 0.0 {
                pts.reverse();
            }
            extrude(run, &name, "jaw set over", hand, plane, &[polygon(&pts)], 0.0, C_HUB_JAW, Op::Join, json!({}))?;
        }
    }
    // The top jaw's back: its leg thicker along the kingpin on its outer face, its section the
    // jaw's with the wing and the set-over, up to three lines under the kingpin's hole.
    if wings.back > 0.0 {
        let o = k.on_axis(k.ends + g + C_HUB_JAW + wings.back);
        let plane = Plane::Custom { origin: [round(o[0]), round(o[1]), 0.0], x: across, y: [0.0, 0.0, 1.0] };
        let side = wings.side;
        let p = |v: f64, z: f64| [round(side * v), round(z + lift)];
        let top = -lift + C_HUB_SPINE;
        let wing = |h: f64| if wings.up > 0.0 { wings.out * (1.0 - h / wings.up).max(0.0) } else { 0.0 };
        let set = |z: f64| {
            let so = &wings.setover;
            match so.iter().position(|e| e.0 >= z) {
                Some(0) => so[0].1,
                Some(i) => {
                    let (a, b) = (so[i - 1], so[i]);
                    a.1 + (b.1 - a.1) * (z - a.0) / (b.0 - a.0)
                }
                None => so.last().map_or(0.0, |e| e.1),
            }
        };
        // The outside on the wing's side at the set-over's heights, the wing's top and its own.
        let mut zs: Vec<f64> = wings.setover.iter().map(|e| e.0).chain([top + 0.01, top + wings.up, wings.back_top]).filter(|&z| z >= top + 0.01 - 1e-9 && z <= wings.back_top + 1e-9).collect();
        zs.sort_by(f64::total_cmp);
        zs.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
        let arm = wings.back_arm.min(jaw_r);
        let mut pts = vec![p(-arm, top - 0.01)];
        if wings.back_wide {
            pts.push(p(jaw_r + wing(0.0) - 0.01, top - 0.01));
            pts.extend(zs.iter().map(|&z| p(jaw_r + wing(z - top) + set(z), z)));
        } else {
            pts.push(p(jaw_r, top - 0.01));
            pts.push(p(jaw_r, wings.back_top));
        }
        pts.push(p(-arm, wings.back_top));
        let area: f64 = (0..pts.len()).map(|i| {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            a[0] * b[1] - b[0] * a[1]
        }).sum();
        if area < 0.0 {
            pts.reverse();
        }
        extrude(run, &name, "jaw back", hand, plane, &[polygon(&pts)], 0.0, round(wings.back + 0.01), Op::Join, json!({}))?;
    }
    // The spine's ridge between the jaws, into the room the knuckle leaves it at its lock.
    if let Some(a) = wings.ridge {
        let ends = k.ends + g;
        let o = k.on_axis(ends + 0.01);
        let plane = Plane::Custom { origin: [round(o[0]), round(o[1]), 0.0], x: across, y: [0.0, 0.0, 1.0] };
        let side = wings.side;
        let p = |v: f64, z: f64| [round(side * v), round(z + lift)];
        let (top, rise) = (-lift + C_HUB_SPINE, spine_ridge_rise(k));
        let height = |v: f64| top + (spine_r - v.abs()) * rise;
        let mut pts = vec![p(spine_r, top - 0.01)];
        if a > 0.0 {
            pts.push(p(0.0, height(0.0)));
        }
        pts.push(p(-a, height(-a)));
        pts.push(p(-a, top - 0.01));
        let area: f64 = (0..pts.len()).map(|i| {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            a[0] * b[1] - b[0] * a[1]
        }).sum();
        if area < 0.0 {
            pts.reverse();
        }
        extrude(run, &name, "spine ridge", hand, plane, &[polygon(&pts)], 0.0, round(2.0 * ends + 0.02), Op::Join, json!({}))?;
    }
    // The relief on the steering arm's side: across the kingpin, from the bed up, along it.
    if let Some(r) = &k.relief {
        let o = k.on_axis(r.u1);
        let plane = Plane::Custom { origin: [round(o[0]), round(o[1]), 0.0], x: across, y: [0.0, 0.0, 1.0] };
        let p = |v: f64, z: f64| [round(r.side * v), round(z + lift)];
        let (bed, last) = (r.edge[0], r.edge[r.edge.len() - 1]);
        let mut pts = vec![p(r.far + 1.0, bed.0 - lift.min(1.0))];
        pts.push(p(bed.1, bed.0 - lift.min(1.0)));
        pts.extend(r.edge.iter().map(|e| p(e.1, e.0)));
        pts.push(p(r.far + 1.0, last.0 + (r.far + 1.0 - last.1)));
        // Straight runs as one edge.
        let mut kept: Vec<[f64; 2]> = Vec::new();
        for q in pts {
            if kept.len() >= 2 {
                let (a, b) = (kept[kept.len() - 2], kept[kept.len() - 1]);
                if ((b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0])).abs() < 1e-9 {
                    kept.pop();
                }
            }
            kept.push(q);
        }
        let area: f64 = (0..kept.len()).map(|i| {
            let (a, b) = (kept[i], kept[(i + 1) % kept.len()]);
            a[0] * b[1] - b[0] * a[1]
        }).sum();
        if area < 0.0 {
            kept.reverse();
        }
        extrude(run, &name, "relief", hand, plane, &[polygon(&kept)], 0.0, round(r.u1 - r.u0), Op::Cut, json!({}))?;
        // Three lines of wall kept round the camber stud's seat, over the spine's height.
        if let Some((_, ring, _)) = r.collar {
            let s = xy(stud_u);
            let plane = Plane::Custom { origin: [s[0], s[1], 0.0], x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0] };
            extrude(run, &name, "stud collar", hand, plane, &[circle([0.0, 0.0], round(ring))], 0.0, C_HUB_SPINE, Op::Join, json!({}))?;
        }
    }
    // The kingpin's holes through both jaws.
    let drop = teardrop(held / 2.0, if held < 5.0 { Tip::Pointed } else { Tip::Truncated }, pr.layer / 2.0);
    let top = add(k.on_axis(k.ends + g + C_HUB_JAW + 0.5), [0.0, 0.0, lift]);
    extrude(run, &name, "kingpin holes", hand, square_to(top, scale(kk, -1.0)), &drop, 0.0, 2.0 * (k.ends + g + C_HUB_JAW) + 1.0, Op::Cut, json!({}))?;
    // The lower arm's clevis pin boss, along X under the bottom jaw.
    let b = xy(boss_u);
    let along = |x: f64| Plane::Custom { origin: [round(x), 0.0, 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] };
    extrude(run, &name, "pin boss", hand, along(b[0] - length / 2.0), &arch(b[1], rb, rb), 0.0, length, Op::Join, json!({}))?;
    let pin_hole = moved(&teardrop(bore / 2.0, if bore < 5.0 { Tip::Pointed } else { Tip::Truncated }, pr.layer / 2.0), Move::at(0.0, [b[1], round(rb)]));
    // Through the spine's end as well as the boss: where the spine reaches past the boss's end
    // beside the bore, a bore stopping half a millimetre out left a sliver of it in the pin's way.
    let past = 0.5 + spine_r;
    extrude(run, &name, "pin bore", hand, along(b[0] - length / 2.0 - past), &pin_hole, 0.0, length + 2.0 * past, Op::Cut, json!({}))?;
    // The camber link's stud seat, through the spine over the top jaw: moved across away from the
    // arm where the relief would leave it less than three lines of wall ([`Relief::seat_across`]).
    let shift = k.relief.as_ref().map_or(0.0, |r| r.seat_across);
    let s = xy(stud_u);
    let s = [round(s[0] + across[0] * shift), round(s[1] + across[1] * shift)];
    let seat = pilot(k.ball.thread(), pr.hole_comp);
    extrude(run, &name, "stud seat", hand, Plane::Across(-0.5), &[circle(s, seat / 2.0)], 0.0, C_HUB_SPINE + 1.0, Op::Cut, json!({}))?;
    let face = scale(add(scale(kk, jaw_u), scale(kk, -jaw_u)), 0.5);
    run.print_face(hand.point([round(face[0]), round(face[1]), 0.0]))?;
    // Flat on its spine: the jaws stand on it, and the wheel's loads reach them through the
    // kingpin, along it and out towards the wheel, bending them off the spine.
    let jaw = grain::bend("the top jaw, pushed at the kingpin along it and across it", grain::Z);
    let mut how = format!(
        "winged {} mm out on its side {} the steering arm at the spine and {} mm up, on a foot {} mm along the kingpin, it carries across its layers {:.2} times what the plain jaw ({} by {} mm) carries along them, where that is least, pushed {} mm over the spine",
        mm(wings.out),
        if wings.side == away_from_arm(k) { "away from" } else { "towards" },
        mm(wings.up),
        mm(wings.foot),
        (wings.times * 100.0).floor() / 100.0,
        mm(C_HUB_JAW),
        mm(2.0 * jaw_r),
        mm(wings.lever)
    );
    match wings.held_by {
        Held::Foot => how += ": as far out as its foot can run along the spine, to past the camber stud's seat, so that it stands on a ledge and not a tongue",
        Held::Clear => how += ": as far as stays the print gap clear of the steering arm's ball, its stud, the tie rod and the wheel through the lock",
        Held::Need => {}
    }
    if wings.out <= 0.0 {
        let why = if grain::across(&pr.material).is_none() {
            "its layers bonding about as well as its lines"
        } else {
            "as a wing either side of it would meet the steering arm's ball, its stud, the tie rod or the wheel within the lock"
        };
        how = format!("not winged, {why}, it carries across its layers {:.2} times what the plain jaw ({} by {} mm) carries along them", (wings.times * 100.0).floor() / 100.0, mm(C_HUB_JAW), mm(2.0 * jaw_r));
    }
    if let Some(r) = &k.relief {
        how += &format!(
            "; relieved on the steering arm's side to {} mm from the kingpin's line, so that the arm's ball, its stud and the tie rod pass it through the lock, and set over {} mm on the other",
            mm(r.deepest().0),
            mm(wings.set_over())
        );
    }
    if wings.back > 0.0 {
        how += &format!("; its leg {} mm thicker along the kingpin on its outer face, up to {} mm under the kingpin's hole", mm(wings.back), mm(k.kingpin_z - held / 2.0 - wings.back_top));
    }
    let jaws = if wings.out <= 0.0 && wings.times >= 1.0 { jaw } else if wings.times >= 1.0 { jaw.sized(how) } else { jaw.short(how) };
    // Cornering pulls the kingpin out towards the wheel: each jaw's sides beside the kingpin's hole
    // are pulled across their layers, which no wing reaches.
    let share = grain::across(&pr.material).map_or(1.0, |a| a.0);
    let lig = jaw_r - held / 2.0;
    // The relief can leave the top jaw's side on the arm's side narrower beside the hole.
    let near = k.relief.as_ref().map_or(lig, |r| r.beside(k.kingpin_z, held, jaw_r));
    let pulled = grain::pull("the jaws, pulled at the kingpin out towards the wheel", grain::Z);
    let pull_times = share * (lig + near) / (2.0 * lig);
    let sides = if near < lig - 1e-9 { format!("{} and {}", mm(lig), mm(near)) } else { format!("2 × {}", mm(lig)) };
    let pull_how = format!("their sides beside the kingpin's hole, {sides} by {} mm, carry across their layers {:.2} times what the plain jaw's carry along them", mm(C_HUB_JAW), (pull_times * 100.0).floor() / 100.0);
    let pulled = if pull_times >= 1.0 && near >= lig - 1e-9 { pulled } else if pull_times >= 1.0 { pulled.sized(pull_how) } else { pulled.short(pull_how) };
    // The spine under the top jaw, where the jaw pushed along the kingpin bends it, the relief
    // taking its side on the arm's side.
    let (spine_t, spine_kept) = spine_times(k, &shape, wings.lever, wings.ridge);
    let spine_how = format!(
        "its section inboard of the top jaw, {} mm thick{} and {} mm across{}, carries {:.2} times what the plain jaw carries, bent by the jaw pushed {} mm over it",
        mm(C_HUB_SPINE),
        match wings.ridge {
            Some(a) => format!(" with a ridge {} mm high between the jaws where the knuckle at its lock leaves room", mm((spine_r + a.min(0.0)) * spine_ridge_rise(k))),
            None => String::new(),
        },
        mm(spine_r + spine_kept.min(spine_r)),
        if spine_kept < spine_r - 1e-9 { format!(" where the relief leaves {} mm of it on the arm's side of the kingpin's line", mm(spine_kept)) } else { String::new() },
        (spine_t * 100.0).floor() / 100.0,
        mm(wings.lever)
    );
    let spine = grain::bend("the spine under the top jaw, bent by the jaw pushed along the kingpin", kk);
    let spine = if spine_t >= 1.0 { spine.sized(spine_how) } else { spine.short(spine_how) };
    run.layers(ctx.grain("flat on its spine").load(jaws).load(spine).load(grain::bend("the bottom jaw, pushed at the kingpin along it and across it", grain::Z)).load(pulled).load(grain::hoop("the kingpin's holes", kk).walled(near.min(lig), pr.line)).load(grain::hoop("the pin boss's bore", grain::X).walled(rb - bore / 2.0, pr.line)).load(grain::thread("the camber stud's seat", grain::Z)));
    run.place(index, Place::shift([0.0, 0.0, -lift]).then(&place));
    out["c_hub"] = json!({"jaws_apart_mm": round(2.0 * (k.ends + g)), "kingpin_hole_mm": round(held), "pin_bore_mm": round(bore), "pin_boss_length_mm": length, "camber_stud_seat": true, "spine_behind_mm": round(lift - C_HUB_SPINE), "top_jaw_wing_mm": {"out": wings.out, "up": wings.up, "foot": wings.foot}, "top_jaw_back_mm": wings.back, "spine_ridge_mm": wings.ridge.map(|a| round((spine_r + a.min(0.0)) * spine_ridge_rise(k)))});
    if let Some(r) = &k.relief {
        let (least, from, to) = r.deepest();
        out["c_hub"]["relief_mm"] = json!({"keeps_across": round(least), "from_bed": round(from + lift), "to": round(to + lift), "beside_kingpin": round(near), "jaw_set_over": wings.set_over()});
        // The camber stud's seat moved away from the arm, so that the relief leaves it three lines.
        if r.seat_across != 0.0 {
            out["c_hub"]["camber_stud_seat_moved_mm"] = json!(round(r.seat_across.abs()));
        }
    }
    Ok(index)
}

/// A C-hub's top jaw's wing: on the spine on the side across the kingpin `side` (±1 along the
/// knuckle's across, away from the steering arm), as thick as the jaw along it, reaching `out`
/// beyond its side at the spine's top and sloping in to its side `up` over it; and what the jaw
/// then carries ([`jaw_times`]), pushed at the kingpin `lever` over the spine.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wings {
    pub side: f64,
    pub out: f64,
    pub up: f64,
    pub lever: f64,
    pub times: f64,
    /// Its foot's length along the kingpin ([`foot_length`]).
    pub foot: f64,
    pub held_by: Held,
    /// How far the top jaw's leg is set over outside the wing on its side, at heights in the
    /// knuckle's frame, (z, mm): at each, what the relief ([`Relief`]) bites from the other side, or
    /// as much of it as stays the print gap clear of the arm's parts and the wheel; none on the
    /// spine's top, and going up out no faster than it rises.
    pub setover: Vec<(f64, f64)>,
    /// How much thicker along the kingpin the top jaw's leg is made on its outer face, where the
    /// steering arm's parts and the wheel do not go: the jaw's section there (its width, the wing,
    /// the set-over and what the relief leaves) is that much thicker, from the spine's top up to
    /// `back_top` (the knuckle's frame), three printed lines under the kingpin's hole, so that the
    /// kingpin goes in from the outer face as before and keeps its length. Its least thickness
    /// that carries what the plain jaw carries, or as much as stays clear, up to three lines short
    /// of the camber stud's seat. On the arm's side it reaches as far as the relief leaves the
    /// jaw, or, where the arm's parts come nearer past the jaw's outer face, `back_arm` from the
    /// kingpin's line; on the other, over the wing and the set-over, or, where the wheel or the
    /// arm's parts come nearer there, only over the jaw's own width (`back_wide` false).
    pub back: f64,
    pub back_top: f64,
    pub back_arm: f64,
    pub back_wide: bool,
    /// The spine's ridge between the jaws, where the knuckle turning to its lock does not reach
    /// ([`spine_ridge`]): from the spine's side away from the arm to `ridge` on the arm's side of
    /// the kingpin's line (on the away side where negative); none where no such ridge is clear of
    /// the steering arm's parts and the wheel.
    pub ridge: Option<f64>,
}

impl Wings {
    /// The most the top jaw's leg is set over ([`Wings::setover`]).
    pub fn set_over(&self) -> f64 {
        round(self.setover.iter().map(|e| e.1).fold(0.0, f64::max))
    }
}

/// What sets a wing's size: what the jaw needs, the longest foot the spine has room for, or what
/// stays clear of the steering arm, the tie rod and the wheel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Held {
    #[default]
    Need,
    Foot,
    Clear,
}

/// What a C-hub jaw `w` wide across the kingpin, with a wing reaching `out` beyond one side at the
/// spine's top and nothing `up` higher, carries across its layers, as a share of what the plain
/// jaw carries along them, both pushed at the kingpin `lever` over the spine: the least over its
/// height. At a height z over the spine the section is the jaw's thickness t by w + out (1 − z /
/// up), a rectangle still, bent by the push times (lever − z); the plain jaw's root is t by w, bent
/// by the push times the lever. Pushed along the kingpin it bends through t, the width times t², so
/// the share is s · k · lever / (lever − z) with k the width over w; pushed across it, t times the
/// width², s · k² · lever / (lever − z), never the less as k ≥ 1. s is the material's share across
/// the layers.
pub fn jaw_times(w: f64, out: f64, up: f64, lever: f64, share: f64) -> f64 {
    jaw_times_relieved(w, out, up, lever, share, &|_| 0.0)
}

/// [`jaw_times`] for a jaw that `bite` (of the height over the spine) narrows: its section there t
/// by w + out (1 − z / up) − bite, so k is that over w (a C-hub's relief on the steering arm's
/// side, [`Relief`]).
pub fn jaw_times_relieved(w: f64, out: f64, up: f64, lever: f64, share: f64, bite: &dyn Fn(f64) -> f64) -> f64 {
    jaw_times_backed(w, out, up, lever, share, bite, &|_| 1.0)
}

/// What a C-hub's spine carries under the top jaw, bent by the jaw pushed along the kingpin, as a
/// share of what the plain jaw carries pushed so (both along their layers: the spine lies on the
/// bed, its length along the kingpin): its section across the kingpin just inboard of the top jaw's
/// inner face (its thickness, the spine's width less what the relief takes on the arm's side) bent
/// by the jaw's push `lever` over the spine's top and as far again as the section's middle is under
/// it, against the plain jaw's (`C_HUB_JAW` by its width) bent by it at the spine's top. And the
/// least the section keeps across on the arm's side of the kingpin's line.
fn spine_times(k: &Knuckle, c: &ChubShape, lever: f64, ridge: Option<f64>) -> (f64, f64) {
    const STRIP: f64 = 0.1;
    if lever <= 1e-9 {
        return (f64::INFINITY, c.spine_r);
    }
    let spine_top = -c.lift + C_HUB_SPINE;
    let u = c.jaw_u - C_HUB_JAW / 2.0 - 0.01;
    let kept = |z: f64| match &k.relief {
        Some(r) if u >= r.u0 && u <= r.u1 => r.keep(z).clamp(-c.spine_r, c.spine_r),
        _ => c.spine_r,
    };
    let rise = spine_ridge_rise(k);
    let top = ridge.map_or(spine_top, |a| spine_top + (c.spine_r + a.min(0.0)) * rise);
    let strips = ((top + c.lift) / STRIP).ceil().max(1.0) as u32;
    let rects: Vec<[f64; 4]> = (0..strips)
        .filter_map(|i| {
            let (z0, z1) = (-c.lift + (top + c.lift) * f64::from(i) / f64::from(strips), -c.lift + (top + c.lift) * f64::from(i + 1) / f64::from(strips));
            let z = (z0 + z1) / 2.0;
            let (lo, hi) = if z <= spine_top {
                (-kept(z), c.spine_r)
            } else {
                // The ridge: as wide as it is that high, from its edge on the arm's side.
                let half = c.spine_r - (z - spine_top) / rise.max(1e-9);
                (-kept(z).min(half).min(ridge.unwrap_or(-c.spine_r)), half)
            };
            (hi > lo + 1e-9).then_some([z0, z1, lo, hi])
        })
        .collect();
    let area: f64 = rects.iter().map(|r| (r[1] - r[0]) * (r[3] - r[2])).sum();
    let middle = rects.iter().map(|r| (r[1] - r[0]) * (r[3] - r[2]) * (r[0] + r[1]) / 2.0).sum::<f64>() / area.max(1e-12);
    let (bent, _) = section_moduli(&rects);
    let plain = 2.0 * c.jaw_r * C_HUB_JAW * C_HUB_JAW / 6.0;
    let least = rects.iter().filter(|r| r[1] <= spine_top + 1e-9).map(|r| -r[2]).fold(f64::INFINITY, f64::min);
    (bent / plain * lever / (lever + spine_top - middle), least)
}

/// What a jaw whose section at each height over the spine is `section` (rectangles, [u0, u1, v0,
/// v1]: along the kingpin and across it, not overlapping) carries across its layers, as a share of
/// what the plain jaw (`t` by `w`) carries along them, both pushed at the kingpin `lever` over the
/// spine, along the kingpin and across it: the least over its height of s times the lesser of its
/// section moduli over the plain jaw's, times lever / (lever − z).
pub fn jaw_times_sections(t: f64, w: f64, lever: f64, share: f64, section: &dyn Fn(f64) -> Vec<[f64; 4]>) -> f64 {
    const STEPS: u32 = 400;
    if lever <= 1e-9 {
        return f64::INFINITY;
    }
    let (plain_u, plain_v) = (w * t * t / 6.0, t * w * w / 6.0);
    (0..STEPS)
        .map(|i| {
            let z = lever * f64::from(i) / f64::from(STEPS);
            let (zu, zv) = section_moduli(&section(z));
            share * (zu / plain_u).min(zv / plain_v) * lever / (lever - z)
        })
        .fold(f64::INFINITY, f64::min)
}

/// The section moduli of a section made of rectangles [u0, u1, v0, v1] that do not overlap: bent
/// so that its stress runs along u (about its centroid's line along v), and along v.
pub fn section_moduli(rects: &[[f64; 4]]) -> (f64, f64) {
    let area: f64 = rects.iter().map(|r| (r[1] - r[0]) * (r[3] - r[2])).sum();
    if area <= 1e-12 {
        return (0.0, 0.0);
    }
    let mid = |a: usize| rects.iter().map(|r| (r[1] - r[0]) * (r[3] - r[2]) * (r[a] + r[a + 1]) / 2.0).sum::<f64>() / area;
    let (cu, cv) = (mid(0), mid(2));
    let second = |a: usize, c: f64| -> f64 {
        rects
            .iter()
            .map(|r| {
                let (h, b) = (r[a + 1] - r[a], r[3 - a] - r[2 - a]);
                b * h.powi(3) / 12.0 + b * h * ((r[a] + r[a + 1]) / 2.0 - c).powi(2)
            })
            .sum()
    };
    let reach = |a: usize, c: f64| rects.iter().map(|r| (r[a] - c).abs().max((r[a + 1] - c).abs())).fold(0.0, f64::max);
    (second(0, cu) / reach(0, cu), second(2, cv) / reach(2, cv))
}

/// [`jaw_times_relieved`] for a jaw whose thickness along the kingpin is `thick` (of the height
/// over the spine) times the plain jaw's t ([`Wings::back`]): its section there τ t by the width,
/// so that pushed along the kingpin it carries k τ² and pushed across it k² τ.
pub fn jaw_times_backed(w: f64, out: f64, up: f64, lever: f64, share: f64, bite: &dyn Fn(f64) -> f64, thick: &dyn Fn(f64) -> f64) -> f64 {
    const STEPS: u32 = 400;
    if lever <= 1e-9 {
        return f64::INFINITY;
    }
    (0..STEPS)
        .map(|i| {
            let z = lever * f64::from(i) / f64::from(STEPS);
            let k = (1.0 + (out * (1.0 - z / up.max(1e-9)).max(0.0) - bite(z).clamp(0.0, w)) / w).max(0.0);
            let t = thick(z).max(1.0);
            share * (k * t * t).min(k * k * t) * lever / (lever - z)
        })
        .fold(f64::INFINITY, f64::min)
}

/// The tie rod's end as the steering makes it ([`super::steering`]'s links): a snap cup on the
/// arm's ball, snug, its lip's interference the ball joint's default, and its shank.
pub fn tie_rod_end(ball: &Ball, ctx: &Ctx) -> (crate::parts::Cup, super::balljoint::Shank) {
    let d = ball.diameter();
    let thread = omicore::balljoint::link_thread(d);
    let floor = super::balljoint::floor_for(thread, d, false, ctx);
    let lip = if ctx.flexible() { 0.5 } else { 0.25 };
    let cup = crate::parts::Cup::new(d, super::balljoint::seat_fit("snug", ctx), lip, crate::parts::Retainer::Snap { fingers: 4 }, floor, ctx.printer.hole_comp);
    super::balljoint::shank_for(cup, ball, thread, ctx)
}

/// What the steering arm carries round the kingpin as the knuckle steers, in the knuckle's frame:
/// the ball stud on the arm (its shoulder and stem as wide as the shoulder, and its ball) and the
/// tie rod's end on it (its cup and its shank or bar, as tall as the shank). The tie rod runs in
/// towards the car's middle, level, from the ball to an inner ball three and a half arms in, which
/// stays where it is as the knuckle turns; its cups' axis is square to it, as the steering lays the
/// links ([`super::steering`]'s `link_between`).
#[derive(Clone, Debug)]
pub struct Steered {
    q: V3,
    kk: V3,
    seat: V3,
    ball: V3,
    inner: V3,
    up: V3,
    r: f64,
    shoulder: f64,
    cup: crate::parts::Cup,
    width: f64,
    top: f64,
    pub lock: f64,
    /// Where it all is at every degree to either lock ([`Steered::pose`]).
    poses: Vec<Pose>,
    /// How far from the ball's centre the ball, its stud and the cup reach, and from the line
    /// from the ball to the inner ball the tie rod.
    reach_ball: f64,
    reach_rod: f64,
    /// The poses in runs of [`POSE_BLOCK`]: the middle of their balls' centres, how far the
    /// furthest is from it, and the run's first pose and the one past its last.
    blocks: Vec<(V3, f64, usize, usize)>,
    /// How far any of its parts can be from where it is in the nearest pose, the knuckle turned
    /// between two ([`Steered::margin`]).
    between: f64,
}

/// How many poses one bound covers ([`Steered::blocks`]).
const POSE_BLOCK: usize = 8;

/// The arm's parts with the knuckle turned: the ball's centre, the stud's seat, the way along the
/// tie rod to the inner ball and how far, the cup's axis and the way across the rod.
#[derive(Clone, Copy, Debug)]
struct Pose {
    b: V3,
    seat: V3,
    d: V3,
    c: V3,
    e: V3,
    length: f64,
}

/// A finite cylinder's signed distance: `radial` from its axis, `a` along it, `r` round and
/// `[a0, a1]` long.
fn cylinder_sd(radial: f64, a: f64, r: f64, a0: f64, a1: f64) -> f64 {
    let (dr, da) = (radial - r, (a0 - a).max(a - a1));
    if dr <= 0.0 && da <= 0.0 {
        dr.max(da)
    } else {
        dr.max(0.0).hypot(da.max(0.0))
    }
}

impl Steered {
    pub fn of(k: &Knuckle, ctx: &Ctx) -> Option<Steered> {
        let (seat, (a, ..)) = (k.arm_seat()?, k.arm?);
        let ball = add(seat, [0.0, k.ball.rise(), 0.0]);
        let (sl, cl) = k.axis.kpi.to_radians().sin_cos();
        let inner = add(ball, scale([0.0, sl, -cl], 3.5 * a));
        let (cup, shank) = tie_rod_end(&k.ball, ctx);
        let (r, shoulder) = (k.ball.diameter() / 2.0, k.ball.shoulder().radius);
        let centre = cup.centre();
        let reach_ball = r.max(crate::geometry::norm(sub(ball, seat)) + shoulder).max(centre.abs().max((centre - cup.height).abs()).hypot(cup.outer()));
        let reach_rod = (shank.width / 2.0).hypot(centre.abs().max((centre - shank.top).abs()));
        let mut st = Steered { q: k.q(), kk: k.k(), seat, ball, inner, up: [0.0, cl, sl], r, shoulder, width: shank.width, top: shank.top, cup, lock: k.lock, poses: Vec::new(), reach_ball, reach_rod, blocks: Vec::new(), between: 0.0 };
        let steps = st.lock.ceil() as i32;
        st.poses = (-steps..=steps).map(|i| st.pose(st.lock * f64::from(i) / f64::from(steps))).collect();
        // Turned half a pose's step from the nearest, the ball and the stud's seat swing their
        // distance from the kingpin times half the step; the cup and the tie rod turn with the
        // rod, which turns no more than the ball moves over its length.
        let radial = |p: V3| {
            let r = sub(p, st.q);
            crate::geometry::norm(sub(r, scale(st.kk, crate::geometry::dot(r, st.kk))))
        };
        let half = (st.lock / f64::from(steps.max(1))).to_radians() / 2.0;
        let shortest = st.poses.iter().map(|p| p.length).fold(f64::INFINITY, f64::min).max(1e-9);
        let moved = radial(st.ball).max(radial(st.seat)) * half;
        st.between = moved * (1.0 + reach_ball.max(reach_rod) / shortest);
        st.blocks = (0..st.poses.len())
            .step_by(POSE_BLOCK)
            .map(|from| {
                let to = (from + POSE_BLOCK).min(st.poses.len());
                let run = &st.poses[from..to];
                let mid = scale(run.iter().fold([0.0; 3], |m, pose| add(m, pose.b)), 1.0 / run.len() as f64);
                let far = run.iter().map(|pose| crate::geometry::norm(sub(pose.b, mid))).fold(0.0, f64::max);
                (mid, far, from, to)
            })
            .collect();
        Some(st)
    }

    /// Where its parts are with the knuckle turned `turn` degrees about the kingpin.
    fn pose(&self, turn: f64) -> Pose {
        use crate::geometry::dot;
        let t = turn.to_radians();
        let b = self.ball_at(turn);
        let seat = add(self.q, crate::geometry::rotate(sub(self.seat, self.q), self.kk, t));
        let d = unit(sub(self.inner, b));
        let c = unit(sub(self.up, scale(d, dot(self.up, d))));
        let e = crate::geometry::cross(c, d);
        Pose { b, seat, d, c, e, length: dot(sub(self.inner, b), d) }
    }

    /// The arm's ball's centre with the knuckle turned `turn` degrees about the kingpin.
    pub fn ball_at(&self, turn: f64) -> V3 {
        add(self.q, crate::geometry::rotate(sub(self.ball, self.q), self.kk, turn.to_radians()))
    }

    /// How far `p` is from all of it, the knuckle turned `turn` degrees (less than 0 inside).
    pub fn gap(&self, p: V3, turn: f64) -> f64 {
        self.gap_at(&self.pose(turn), p)
    }

    /// How far `p` is from all of it in `pose` (less than 0 inside).
    fn gap_at(&self, pose: &Pose, p: V3) -> f64 {
        use crate::geometry::dot;
        let Pose { b, seat, d, c, e, length } = *pose;
        let ball = dot(sub(p, b), sub(p, b)).sqrt() - self.r;
        let stud = to_segment(p, seat, b) - self.shoulder;
        // The tie rod's end: its cup round the ball, its axis square to the rod, the bed face
        // `centre` beyond the ball; the shank along the rod.
        let rel = sub(p, b);
        let (along, side, axial) = (dot(rel, d), dot(rel, e), dot(rel, c));
        let radial = sub(rel, scale(c, axial));
        let centre = self.cup.centre();
        let cup = cylinder_sd(dot(radial, radial).sqrt(), axial, self.cup.outer(), centre - self.cup.height, centre);
        let q = [(along - length / 2.0).abs() - length / 2.0, side.abs() - self.width / 2.0, (axial - (centre - self.top / 2.0)).abs() - self.top / 2.0];
        let outside = q.iter().map(|v| v.max(0.0).powi(2)).sum::<f64>().sqrt();
        let bar = outside + q[0].max(q[1]).max(q[2]).min(0.0);
        ball.min(stud).min(cup).min(bar)
    }

    /// The least distance from `p` to the ball's centre as it swings about the kingpin to either
    /// lock: along the kingpin as it is, round it the angle between them less the lock, or none.
    pub fn ball_swing_distance(&self, p: V3) -> f64 {
        use crate::geometry::{dot, norm};
        let (rp, rb) = (sub(p, self.q), sub(self.ball, self.q));
        let (hp, hb) = (dot(rp, self.kk), dot(rb, self.kk));
        let (sp, sb) = (sub(rp, scale(self.kk, hp)), sub(rb, scale(self.kk, hb)));
        let (a, b) = (norm(sp), norm(sb));
        let apart = if a < 1e-12 || b < 1e-12 { 0.0 } else { (dot(sp, sb) / (a * b)).clamp(-1.0, 1.0).acos() };
        let off = (apart - self.lock.to_radians()).max(0.0);
        ((hp - hb).powi(2) + a * a + b * b - 2.0 * a * b * off.cos()).max(0.0).sqrt()
    }

    /// How far along the kingpin from Q all of it reaches, nearest and furthest, whichever way it
    /// is steered: turning about the kingpin moves nothing along it. The ball and its stud, the
    /// cup within its corner's reach of the ball's centre, the tie rod within its section's
    /// corner's reach of the line from the ball to the inner ball.
    pub fn reach(&self) -> (f64, f64) {
        use crate::geometry::dot;
        let h = |p: V3| dot(sub(p, self.q), self.kk);
        let (hb, hs, hi) = (h(self.ball), h(self.seat), h(self.inner));
        let centre = self.cup.centre();
        let axial = centre.abs().max((centre - self.cup.height).abs());
        let cup = axial.hypot(self.cup.outer());
        let bar = (self.width / 2.0).hypot(centre.abs().max((centre - self.top).abs()));
        let lo = (hb - self.r).min(hs.min(hb) - self.shoulder).min(hb - cup).min(hb.min(hi) - bar);
        let hi = (hb + self.r).max(hs.max(hb) + self.shoulder).max(hb + cup).max(hb.max(hi) + bar);
        (lo, hi)
    }

    /// The least of [`Steered::gap`] over every degree to either lock. A pose whose parts lie no
    /// nearer than the least so far, by their reach from the ball's centre and from the tie rod's
    /// line, is not measured.
    pub fn least_gap(&self, p: V3) -> f64 {
        self.least_gap_under(p, f64::INFINITY)
    }

    /// [`Steered::least_gap`] where it is under `bound`, else `bound`: a pose whose parts lie no
    /// nearer than `bound` or the least so far is not measured.
    fn least_gap_under(&self, p: V3, bound: f64) -> f64 {
        let mut least = bound;
        for &(mid, far, from, to) in &self.blocks {
            if self.near_block(mid, far, p) >= least {
                continue;
            }
            for pose in &self.poses[from..to] {
                if self.near(pose, p) < least {
                    least = least.min(self.gap_at(pose, p));
                }
            }
        }
        least
    }

    /// What is added to the gap on points `step` apart on a face to be sure of it between them and
    /// between the poses: no point of the face is further than step / √2 from one of them, and no
    /// part further than [`Steered::between`] from where it is in the nearest pose.
    pub fn margin(&self, step: f64) -> f64 {
        step / std::f64::consts::SQRT_2 + self.between
    }

    /// Whether `p` is `g` clear of it at every degree to either lock: stopped at the first pose
    /// that is not, a pose whose parts lie `g` or further away not measured.
    fn clear_by(&self, p: V3, g: f64) -> bool {
        self.blocks.iter().all(|&(mid, far, from, to)| self.near_block(mid, far, p) >= g || self.poses[from..to].iter().all(|pose| self.near(pose, p) >= g || self.gap_at(pose, p) >= g))
    }

    /// How near `p` the parts can be in any pose of a run whose balls' centres lie within `far` of
    /// `mid` ([`Steered::blocks`]): no nearer than [`Steered::near`] in any of them. Each ball's
    /// centre is within `far` of `mid`, and so each tie rod's line, from it to the inner ball, of
    /// the line from `mid` to the inner ball.
    fn near_block(&self, mid: V3, far: f64, p: V3) -> f64 {
        (crate::geometry::norm(sub(p, mid)) - far - self.reach_ball).min(to_segment(p, mid, self.inner) - far - self.reach_rod)
    }

    /// How near `p` its parts can be in `pose`, by their reach from the ball's centre and from the
    /// tie rod's line: no nearer than [`Steered::gap_at`].
    fn near(&self, pose: &Pose, p: V3) -> f64 {
        (crate::geometry::norm(sub(p, pose.b)) - self.reach_ball).min(to_segment(p, pose.b, self.inner) - self.reach_rod)
    }
}

/// The distance from `p` to the segment from `a` to `b`.
fn to_segment(p: V3, a: V3, b: V3) -> f64 {
    let ab = sub(b, a);
    let len = crate::geometry::dot(ab, ab);
    let t = if len <= 1e-12 { 0.0 } else { (crate::geometry::dot(sub(p, a), ab) / len).clamp(0.0, 1.0) };
    let c = add(a, scale(ab, t));
    let d = sub(p, c);
    crate::geometry::dot(d, d).sqrt()
}

/// The wing's foot's corners on the bed: from the top jaw's inner face along the kingpin towards
/// the camber stud's seat, `wings.foot` long, and from a millimetre inside the spine's side to the
/// wing's edge across it; none where the spine already reaches under the wing.
fn wing_foot(k: &Knuckle, wings: &Wings, jaw_r: f64, spine_r: f64, g: f64) -> Option<[[f64; 2]; 4]> {
    let across = k.across();
    let at = |u: f64, v: f64| {
        let c = k.on_axis(u);
        [c[0] + across[0] * wings.side * v, c[1] + across[1] * wings.side * v]
    };
    let (u0, u1) = (k.ends + g, k.ends + g + wings.foot);
    let (v0, v1) = (spine_r - 1.0, jaw_r + wings.out);
    (wings.foot > 0.0 && v1 > spine_r + 0.05).then(|| [at(u0, v0), at(u1, v0), at(u1, v1), at(u0, v1)])
}

/// How long the wing's foot is along the kingpin: the top jaw's thickness, or as long as the wing
/// reaches past the spine's side if that is more, so that it is a ledge and not a tongue; none
/// where the spine is under all of the wing.
fn foot_length(out: f64, jaw_r: f64, spine_r: f64) -> f64 {
    let reach = jaw_r + out - spine_r;
    if out <= 0.0 || reach <= 0.05 {
        0.0
    } else {
        round(reach.max(C_HUB_JAW))
    }
}

/// The longest foot the spine has room for: from the top jaw's inner face to the spine's end past
/// the camber stud's seat.
fn foot_most(spine_r: f64) -> f64 {
    C_HUB_JAW + C_HUB_STUD + spine_r
}

/// The wheel round the knuckle's axle, as OmiWheels makes its 1/10 buggy wheel (2.2 in: a 55.9 mm
/// bead seat, a rim 30 mm wide with 1.4 mm walls, a tire 35 mm wide) for this knuckle's wheel
/// diameter (85 mm at 1/10), centred on the knuckle's wheel centre plane (the rim's offset as the
/// form gives it), turning with the knuckle about the kingpin. Inside its barrel, inboard of the
/// hub's face (the offset outboard of the centre plane), it is open.
#[derive(Clone, Debug)]
pub struct WheelRoom {
    /// The wheel's centre and its axle's way at every degree to either lock.
    turns: Vec<(V3, V3)>,
    /// The kingpin's point and way, and how far the wheel's centre is from it.
    q: V3,
    kk: V3,
    swing: f64,
    /// The barrel's inside radius, the bead seat's, the tire's outside.
    pub radii: [f64; 3],
    /// Half the rim's width, half the tire's.
    pub halves: [f64; 2],
    /// The hub's face, along the axle from the wheel's centre plane.
    pub face: f64,
}

impl WheelRoom {
    pub fn of(k: &Knuckle) -> WheelRoom {
        use crate::geometry::{dot, norm, rotate};
        let s = k.wheel / 85.0;
        let (q, kk, axle) = (k.q(), k.k(), k.axle_dir());
        let centre = add(q, scale(axle, k.wheel_offset()));
        let steps = (k.lock.ceil() as i32).max(1);
        let turns = (-steps..=steps)
            .map(|i| {
                let t = (k.lock * f64::from(i) / f64::from(steps)).to_radians();
                (add(q, rotate(sub(centre, q), kk, t)), rotate(axle, kk, t))
            })
            .collect();
        let off = sub(centre, q);
        let swing = norm(sub(off, scale(kk, dot(off, kk))));
        WheelRoom { turns, q, kk, swing, radii: [55.9 / 2.0 * s - 1.4, 55.9 / 2.0 * s, k.wheel / 2.0], halves: [15.0 * s, 17.5 * s], face: k.offset }
    }

    /// Whether `p` is `gap` clear of the wheel centred at `c` on the axle `a`.
    fn clear_of(&self, p: V3, c: V3, a: V3, gap: f64) -> bool {
        use crate::geometry::dot;
        let rel = sub(p, c);
        let along = dot(rel, a);
        let r = (dot(rel, rel) - along * along).max(0.0).sqrt();
        let [inside, seat, tire] = self.radii;
        let [rim, tread] = self.halves;
        let within = |half: f64| along.abs() <= half + gap;
        let rim_hit = within(rim) && r >= inside - gap && r <= tire + gap;
        let tire_hit = within(tread) && r >= seat - gap && r <= tire + gap;
        // The hub's face and all outboard of it.
        let face_hit = along >= self.face - gap && along <= tread.max(self.face) + gap && r <= tire + gap;
        !(rim_hit || tire_hit || face_hit)
    }

    /// Whether `p` is `gap` clear of the wheel at every degree to either lock. A point further
    /// from the circle the wheel's centre turns on than any of the wheel reaches is.
    pub fn clear(&self, p: V3, gap: f64) -> bool {
        use crate::geometry::{dot, norm};
        let rel = sub(p, self.q);
        let h = dot(rel, self.kk);
        let rho = norm(sub(rel, scale(self.kk, h)));
        let h0 = dot(sub(self.turns[0].0, self.q), self.kk);
        let reach = self.radii[2].hypot(self.halves[1].max(self.face.abs())) + gap;
        if (h - h0).hypot(rho - self.swing) > reach {
            return true;
        }
        self.turns.iter().all(|(c, a)| self.clear_of(p, *c, *a, gap))
    }
}

/// Whether the steering arm's ball and the tie rod's cup on it ([`Steered`]) stay `gap` clear of
/// the wheel ([`WheelRoom`]), the knuckle steered every degree to either lock: points on the ball,
/// and round the cup's outside at its ends and its middle.
pub fn arm_clear_of_wheel(k: &Knuckle, ctx: &Ctx, gap: f64) -> bool {
    let (Some(st), wheel) = (Steered::of(k, ctx), WheelRoom::of(k)) else { return true };
    let centre = st.cup.centre();
    st.poses.iter().zip(&wheel.turns).all(|(pose, (c, a))| {
        let mut points = Vec::new();
        for i in 0..12 {
            let t = std::f64::consts::TAU * f64::from(i) / 12.0;
            let (ct, stt) = (t.cos(), t.sin());
            for j in -2..=2 {
                let phi = std::f64::consts::FRAC_PI_4 * f64::from(j);
                let dir = add(scale(pose.c, phi.sin()), scale(add(scale(pose.d, ct), scale(pose.e, stt)), phi.cos()));
                points.push(add(pose.b, scale(dir, st.r)));
            }
            let round = add(scale(pose.d, ct * st.cup.outer()), scale(pose.e, stt * st.cup.outer()));
            for along in [centre - st.cup.height, centre - st.cup.height / 2.0, centre] {
                points.push(add(add(pose.b, round), scale(pose.c, along)));
            }
        }
        points.iter().all(|p| wheel.clear_of(*p, *c, *a, gap))
    })
}

/// How near a kingpin knuckle's C-hub's jaws (the plain jaws, less the relief) come to the wheel
/// ([`WheelRoom`]) as the knuckle steers to either lock, on points half a millimetre apart, to a
/// hundredth: none where they stay the print gap clear. From 1/24 down the jaws do not scale with
/// the wheel, and their sides beside the kingpin come within it of the rim's edge.
pub fn jaw_wheel_gap(k: &Knuckle, ctx: &Ctx) -> Option<f64> {
    if !(k.pivots == Pivots::Kingpin && k.front) {
        return None;
    }
    let g = gap(ctx);
    let wheel = WheelRoom::of(k);
    let c = chub_shape(k, ctx);
    let across = k.across();
    let step = 0.5;
    let count = |a: f64, b: f64| ((b - a) / step).ceil().max(1.0) as i32;
    let at = |a: f64, b: f64, i: i32, n: i32| a + (b - a) * f64::from(i) / f64::from(n);
    let mut points: Vec<V3> = Vec::new();
    for uc in [c.jaw_u, -c.jaw_u] {
        let (u0, u1, v0, v1, z0, z1) = (uc - C_HUB_JAW / 2.0, uc + C_HUB_JAW / 2.0, -c.jaw_r, c.jaw_r, -c.lift, k.kingpin_z + c.jaw_r);
        let (nu, nv, nz) = (count(u0, u1), count(v0, v1), count(z0, z1));
        for i in 0..=nu {
            for j in 0..=nv {
                for l in 0..=nz {
                    // Its faces alone.
                    if !(i == 0 || i == nu || j == 0 || j == nv || l == 0 || l == nz) {
                        continue;
                    }
                    let o = k.on_axis(at(u0, u1, i, nu));
                    let v = at(v0, v1, j, nv);
                    let p = [o[0] + across[0] * v, o[1] + across[1] * v, at(z0, z1, l, nz)];
                    if k.relief.as_ref().is_none_or(|r| !r.cuts(k, p)) {
                        points.push(p);
                    }
                }
            }
        }
    }
    // Those clear by the gap are clear by less: the rest are measured.
    let near: Vec<V3> = points.into_iter().filter(|p| !wheel.clear(*p, g)).collect();
    if near.is_empty() {
        return None;
    }
    let clear = |d: f64| near.iter().all(|p| wheel.clear(*p, d));
    let (mut lo, mut hi) = (-k.wheel / 4.0, g);
    for _ in 0..12 {
        let mid = (lo + hi) / 2.0;
        if clear(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Some((lo * 100.0).floor() / 100.0)
}

/// The reply's note where a kingpin knuckle's arm from the scale was lengthened, clear
/// ([`arm_clear_of_chub`]): it no longer matches a rack's arm from the scale (the scale's, as a
/// ball-stud knuckle's), and the steering is to be given its arm, or ball-stud knuckles used.
pub fn lengthened_note(k: &Knuckle) -> Option<String> {
    let (from, (a, ..)) = (k.arm_from?, k.arm?);
    k.arm_clears.then(|| {
        format!(
            "the steering arm is {} mm, the scale's {} lengthened until its ball, the tie rod's cup and the tie rod clear the C-hub's jaw and spine by the print gap through the lock, so it no longer matches a rack's arm from the scale ({} mm): give the steering the same arm (Steering arm {} mm), or use ball-stud knuckles, which keep the scale's as the rack does",
            mm(a),
            mm(from),
            mm(from),
            mm(a)
        )
    })
}

/// The reply's warning where a front knuckle's steering arm's ball or the tie rod's cup on it comes
/// within the print gap of the wheel within the lock ([`arm_clear_of_wheel`]); none where clear.
pub fn wheel_warning(k: &Knuckle, ctx: &Ctx) -> Option<String> {
    if !k.front || arm_clear_of_wheel(k, ctx, gap(ctx)) {
        return None;
    }
    let a = k.arm.map_or(0.0, |a| a.0);
    Some(format!("the steering arm's ball or the tie rod's cup on it comes within the {} mm print gap of the wheel within the lock, OmiWheels' {} mm wheel at its offset (its rim's barrel, or the hub's face): a {} mm arm; check the wheel you fit, or give an arm that keeps them clear", mm(gap(ctx)), mm(k.wheel), mm(a)))
}

/// A quadrilateral's corners moved in `i` along each side's normal (counter-clockwise, rounded).
fn inset_quad(c: &[[f64; 2]; 4], i: f64) -> Vec<[f64; 2]> {
    let area: f64 = (0..4).map(|j| c[j][0] * c[(j + 1) % 4][1] - c[(j + 1) % 4][0] * c[j][1]).sum();
    let pts: Vec<[f64; 2]> = if area > 0.0 { c.to_vec() } else { c.iter().rev().copied().collect() };
    // A rectangle: each corner moves in along both its sides.
    (0..4)
        .map(|j| {
            let (prev, here, next) = (pts[(j + 3) % 4], pts[j], pts[(j + 1) % 4]);
            let unit2 = |a: [f64; 2], b: [f64; 2]| {
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let l = dx.hypot(dy).max(1e-12);
                [dx / l, dy / l]
            };
            let (d1, d2) = (unit2(here, next), unit2(here, prev));
            [round(here[0] + (d1[0] + d2[0]) * i), round(here[1] + (d1[1] + d2[1]) * i)]
        })
        .collect()
}

/// The side across the kingpin away from the steering arm's seat: -1 or 1 along the knuckle's
/// across, 1 without an arm.
fn away_from_arm(k: &Knuckle) -> f64 {
    match k.arm_seat() {
        Some(s) if crate::geometry::dot(sub(s, k.q()), k.across()) > 0.0 => -1.0,
        _ => 1.0,
    }
}

/// How far a C-hub's wing reaches past its jaw's side at most, in the jaw's widths: a chosen bound,
/// the two wings' reach of one and a half each the C-hub had on one side (ASA needs 2.45).
pub const WING_REACH: f64 = 3.0;

/// The wing a C-hub's top jaw `jaw_r` either side of the kingpin needs, its frame lifted `lift`:
/// the least that makes it carry across its layers what the plain jaw carries along them, on the
/// side away from the steering arm. The width that does it falls off in a straight line, from w (1
/// / s − 1) more at the spine to none lever (1 − s) up it, so the wing is that triangle, to the
/// tenth of a millimetre over; no further out than [`WING_REACH`] times the jaw's width, and, with
/// its foot, the print gap clear of the steering arm's ball, the tie rod's cup
/// and the tie rod as the knuckle steers to either lock ([`steered`]): smaller where they come
/// near, in proportion.
fn chub_wings(k: &Knuckle, ctx: &Ctx, jaw_r: f64, spine_r: f64, lift: f64) -> Wings {
    wings_upto(k, ctx, jaw_r, spine_r, lift, None)
}

/// Whether the C-hub's top jaw with its wing ([`chub_wings`]) carries `least` of the plain jaw:
/// worked out only as far as says so. The leg's back only adds to what it carries, and no more
/// than the thickest the spine has room for, across both its reaches, would.
fn jaw_carries(k: &Knuckle, ctx: &Ctx, jaw_r: f64, spine_r: f64, lift: f64, least: f64) -> bool {
    wings_upto(k, ctx, jaw_r, spine_r, lift, Some(least)).times >= least
}

/// [`chub_wings`]; with `least`, stopped as soon as it is known whether the jaw carries that much:
/// its `times` then what it carries before its back, or `least` where a back that is clear makes
/// it up; its back and the spine's ridge not worked out.
fn wings_upto(k: &Knuckle, ctx: &Ctx, jaw_r: f64, spine_r: f64, lift: f64, least: Option<f64>) -> Wings {
    evaluation(WING_WORK);
    let lever = lift + k.kingpin_z - C_HUB_SPINE;
    let share = grain::across(&ctx.printer.material).map_or(1.0, |a| a.0);
    let w = 2.0 * jaw_r;
    // What the relief takes from the top jaw's width at a height over the spine's top.
    let bite = |h: f64| k.relief.as_ref().map_or(0.0, |r| (jaw_r - r.keep(h - lift + C_HUB_SPINE)).clamp(0.0, w));
    let times = |out: f64, up: f64| jaw_times_relieved(w, out, up, lever, share, &bite);
    let g = gap(ctx);
    let up10 = |x: f64| (x * 10.0 - 1e-6).ceil() / 10.0;
    // Away from the arm's ball, across the kingpin; the other side where that leaves more.
    let across = k.across();
    let away = away_from_arm(k);
    // Its layers as strong across as along: no wing, and where the relief bites, the set-over and
    // the back below make it up as they do the winged jaw's.
    if share >= 1.0 && k.relief.is_none() {
        return Wings { side: away, out: 0.0, up: 0.0, lever, times: times(0.0, 0.0), foot: 0.0, held_by: Held::Need, setover: Vec::new(), back: 0.0, back_top: 0.0, back_arm: 0.0, back_wide: false, ridge: None };
    }
    // No further out than the longest foot is long, past the spine's side.
    let needed = up10(w * (1.0 / share - 1.0)).min(WING_REACH * w);
    let footed = ((foot_most(spine_r) + spine_r - jaw_r) * 10.0 + 1e-9).floor() / 10.0;
    let (out, up) = (needed.min(footed), up10(lever * (1.0 - share)).min(lever));
    let held = if footed < needed { Held::Foot } else { Held::Need };
    let steered = Steered::of(k, ctx);
    let wheel = WheelRoom::of(k);
    // Whether a wing `f` of the full size is clear: its triangle across the jaw's thickness, every
    // `step` (a quarter millimetre, or a millimetre to search), and its foot at its top, halfway
    // down and on the bed, in the knuckle's frame.
    let clear = |side: f64, f: f64, step: f64| {
        let wing = Wings { side, out: f * out, up: f * up, lever, times: 0.0, foot: foot_length(f * out, jaw_r, spine_r), held_by: Held::Need, setover: Vec::new(), back: 0.0, back_top: 0.0, back_arm: 0.0, back_wide: false, ridge: None };
        let (o, u) = (wing.out, wing.up);
        let mut points: Vec<V3> = Vec::new();
        // Out and up every `step`; its faces across the jaw's thickness whole, and between them
        // its edges: what comes nearer than the gap reaches its outside first, none of the arm's
        // parts nor the wheel fitting inside a wing as thin as the jaw.
        let count = |x: f64| ((x / step).ceil() as i32).max(1);
        let (nv, nz, nh) = (count(o), count(u), count(o.hypot(u)));
        let (slices, cells) = if step < 0.5 { (4, 8) } else { (1, 3) };
        for ku in 0..=slices {
            let c = k.on_axis(k.ends + g + C_HUB_JAW * f64::from(ku) / f64::from(slices));
            let mut put = |v: f64, z: f64| points.push([c[0] + across[0] * side * v, c[1] + across[1] * side * v, z - lift]);
            let whole = ku == 0 || ku == slices;
            for i in 0..=nv {
                for j in 0..=nz {
                    let (a, b) = (f64::from(i) / f64::from(nv), f64::from(j) / f64::from(nz));
                    if a + b <= 1.0 + 1e-9 && (whole || i == 0 || j == 0) {
                        put(jaw_r + o * a, C_HUB_SPINE + u * b);
                    }
                }
            }
            for t in 0..=nh {
                let t = f64::from(t) / f64::from(nh);
                put(jaw_r + o * (1.0 - t), C_HUB_SPINE + u * t);
            }
        }
        if let Some(foot) = wing_foot(k, &wing, jaw_r, spine_r, g) {
            for i in 0..=cells {
                for j in 0..=cells {
                    let (s, t) = (f64::from(i) / f64::from(cells), f64::from(j) / f64::from(cells));
                    let lerp = |a: [f64; 2], b: [f64; 2], t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
                    let p = lerp(lerp(foot[0], foot[1], s), lerp(foot[3], foot[2], s), t);
                    // Its top, its middle and its bed face: the wheel's tire, leaning as it steers,
                    // can come nearer lower down.
                    for z in [C_HUB_SPINE, C_HUB_SPINE / 2.0, 0.0] {
                        points.push([p[0], p[1], z - lift]);
                    }
                }
            }
        }
        points.iter().all(|p| wheel.clear(*p, g) && steered.as_ref().is_none_or(|st| st.clear_by(*p, g)))
    };
    // Searched on the millimetre's points, then stepped in a quarter millimetre at a time until the
    // quarter millimetre's points are clear too.
    let fit = |side: f64| {
        let (coarse, fine) = (|f: f64| clear(side, f, 1.0), |f: f64| clear(side, f, 0.25));
        if coarse(1.0) && fine(1.0) {
            return 1.0;
        }
        let bisect = |test: &dyn Fn(f64) -> bool, top: f64| {
            let (mut lo, mut hi) = (0.0, top);
            for _ in 0..10 {
                let mid = (lo + hi) / 2.0;
                if test(mid) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            lo
        };
        let mut f = bisect(&coarse, 1.0);
        let step = 0.25 / out.max(up).max(0.25);
        for _ in 0..12 {
            if f <= 0.0 || fine(f) {
                return f.max(0.0);
            }
            f -= step;
        }
        bisect(&fine, f.max(0.0))
    };
    let (mut side, mut f) = (away, if share >= 1.0 { 1.0 } else { fit(away) });
    // The relief takes the arm's side: a wing there would be cut with it.
    if f < 1.0 && k.relief.is_none() {
        let other = fit(-away);
        if other > f {
            (side, f) = (-away, other);
        }
    }
    let held_by = if f < 1.0 { Held::Clear } else { held };
    let (need_out, need_up) = (out, up);
    let tenth = |x: f64| (x * 10.0 + 1e-9).floor() / 10.0;
    // The leg set over by the relief's bite, outside a wing `out` by `up`: at each of the relief's
    // heights as far as stays clear, nothing on the spine's top past the wing's foot, and going up
    // out no faster than it rises.
    let set_over = |out: f64, up: f64| -> Vec<(f64, f64)> {
        let Some(r) = &k.relief else { return Vec::new() };
        let top = -lift + C_HUB_SPINE;
        let wing_at = |h: f64| if up > 0.0 { out * (1.0 - h / up).max(0.0) } else { 0.0 };
        let clear = |v: f64, z: f64| {
            let slices = ((C_HUB_JAW / 0.25).ceil() as i32).max(1);
            (0..=slices).all(|ku| {
                let c = k.on_axis(k.ends + g + C_HUB_JAW * f64::from(ku) / f64::from(slices));
                let pt = [c[0] + across[0] * side * v, c[1] + across[1] * side * v, z];
                wheel.clear(pt, g) && steered.as_ref().is_none_or(|st| st.clear_by(pt, g))
            })
        };
        let rows: Vec<(f64, f64)> = r.edge.iter().filter(|e| e.0 >= top - 1e-9 && e.0 <= k.kingpin_z).copied().collect();
        let mut extra: Vec<(f64, f64)> = rows
            .iter()
            .enumerate()
            .map(|(j, &(z, keep))| {
                let (bitten, base) = ((jaw_r - keep).clamp(0.0, w), jaw_r + wing_at(z - top));
                if j == 0 || bitten <= 0.0 || !clear(base, z) {
                    return (z, 0.0);
                }
                if clear(base + bitten, z) {
                    return (z, bitten);
                }
                let (mut lo, mut hi) = (0.0, bitten);
                for _ in 0..8 {
                    let mid = (lo + hi) / 2.0;
                    if clear(base + mid, z) {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                (z, (lo * 100.0).floor() / 100.0)
            })
            .collect();
        for j in 1..extra.len() {
            let (z0, z1) = (extra[j - 1].0, extra[j].0);
            let most = jaw_r + wing_at(z0 - top) + extra[j - 1].1 + (z1 - z0) - (jaw_r + wing_at(z1 - top));
            extra[j].1 = extra[j].1.min(most.max(0.0));
        }
        // Between the heights too, every quarter millimetre: where it is not clear, both ends drawn
        // in a tenth at a time.
        let at = |e: &[(f64, f64)], j: usize, t: f64| {
            let (a, b) = (e[j - 1], e[j]);
            let z = a.0 + (b.0 - a.0) * t;
            (jaw_r + wing_at(z - top) + a.1 + (b.1 - a.1) * t, z)
        };
        // Drawing a height in moves the stretch below it too, which may then come nearer (the
        // wheel's tire can be on the jaw's side of it): that stretch is gone over again. Each
        // drawing in takes a tenth from what is left, so it ends.
        let mut j = 1;
        while j < extra.len() {
            let mut drawn = false;
            for _ in 0..30 {
                if extra[j - 1].1 <= 0.0 && extra[j].1 <= 0.0 {
                    break;
                }
                let (p0, p1) = (at(&extra, j, 0.0), at(&extra, j, 1.0));
                let n = ((p1.0 - p0.0).hypot(p1.1 - p0.1) / 0.25).ceil().max(1.0) as i32;
                if (1..n).all(|i| {
                    let (v, z) = at(&extra, j, f64::from(i) / f64::from(n));
                    clear(v, z)
                }) {
                    break;
                }
                extra[j - 1].1 = (extra[j - 1].1 - 0.1).max(0.0);
                extra[j].1 = (extra[j].1 - 0.1).max(0.0);
                drawn = true;
            }
            j = if drawn && j > 1 { j - 1 } else { j + 1 };
        }
        extra
    };
    // The set-over at a height over the spine's top.
    let set_of = |setover: &[(f64, f64)], h: f64| {
        let z = h - lift + C_HUB_SPINE;
        match setover.iter().position(|e| e.0 >= z) {
            Some(0) => setover[0].1,
            Some(i) => {
                let (a, b) = (setover[i - 1], setover[i]);
                a.1 + (b.1 - a.1) * (z - a.0) / (b.0 - a.0)
            }
            None => setover.last().map_or(0.0, |e| e.1),
        }
    };
    let rated_backed = |out: f64, up: f64, setover: &[(f64, f64)], thick: &dyn Fn(f64) -> f64| jaw_times_backed(w, out, up, lever, share, &|h: f64| (bite(h) - set_of(setover, h)).max(0.0), thick);
    // The jaw's outside on the wing's side at a height `h` over the spine as it is drawn, for a
    // wing `out` by `up` and the set-over `so` ([`setover_outline`]): over the wing and the
    // set-over, and past the set-over's last height its 45° back in to the jaw.
    let spine_top = -lift + C_HUB_SPINE;
    let drawn_of = |out: f64, up: f64, so: &[(f64, f64)], h: f64| {
        let wing = |h: f64| if up > 0.0 { out * (1.0 - h / up).max(0.0) } else { 0.0 };
        let z = h + spine_top;
        // The set-over's outline: straight between its heights, the wing's outside at each in it.
        let at = |i: usize| (so[i].0, jaw_r + wing(so[i].0 - spine_top) + so[i].1);
        let set = match so.len() {
            _ if !so.iter().any(|e| e.1 > 0.0) => 0.0,
            n if z > so[n - 1].0 => at(n - 1).1 - (z - so[n - 1].0),
            _ if z < so[0].0 => 0.0,
            _ => {
                let i = so.partition_point(|e| e.0 <= z).clamp(1, so.len() - 1);
                let ((z0, v0), (z1, v1)) = (at(i - 1), at(i));
                if z1 > z0 { v0 + (v1 - v0) * (z - z0) / (z1 - z0) } else { v1 }
            }
        };
        (jaw_r + wing(h)).max(set)
    };
    // What the jaw as drawn carries: its section the jaw less the relief's bite, the wing and the
    // set-over.
    // Pieces along the kingpin from `a` to `b` as far as the relief reaches along it: what it
    // leaves on the arm's side at the height `h` over the spine in each (the jaw's half width where
    // it does not reach), and where each lies along the kingpin.
    let pieces = |a: f64, b: f64, h: f64| -> Vec<(f64, f64, f64)> {
        let mut cuts = vec![a, b];
        if let Some(r) = &k.relief {
            cuts.extend([r.u0, r.u1].into_iter().filter(|&c| c > a + 1e-6 && c < b - 1e-6));
        }
        cuts.sort_by(f64::total_cmp);
        cuts.windows(2)
            .map(|c| {
                let mid = (c[0] + c[1]) / 2.0;
                let kept = match &k.relief {
                    Some(r) if mid >= r.u0 && mid <= r.u1 => r.keep(h + spine_top).clamp(-jaw_r, jaw_r),
                    _ => jaw_r,
                };
                (c[0], c[1], kept)
            })
            .collect()
    };
    let jaw0 = k.ends + g;
    // The jaw's section at a height `h` over the spine, out to `away` on the wing's side.
    let jaw_rects = |h: f64, away: f64| -> Vec<[f64; 4]> { pieces(jaw0, jaw0 + C_HUB_JAW, h).into_iter().map(|(a, b, kept)| [a - jaw0, b - jaw0, -kept, away]).filter(|r| r[3] > r[2] + 1e-9).collect() };
    let rated_drawn = |out: f64, up: f64, so: &[(f64, f64)]| jaw_times_sections(C_HUB_JAW, w, lever, share, &|h: f64| jaw_rects(h, drawn_of(out, up, so, h)));
    let rated = |out: f64, up: f64, setover: &[(f64, f64)]| rated_backed(out, up, setover, &|_| 1.0);
    let (mut out, mut up) = (tenth(f * need_out), tenth(f * need_up));
    let mut setover = set_over(out, up);
    let mut times = rated(out, up, &setover);
    let mut held_by = held_by;
    // Where the wing was as big as the jaw needs, the relief's bite low on the leg, which the set-over
    // cannot reach on the spine's top, is made up by a bigger wing, a quarter millimetre out at a
    // time, as far as its foot runs and it stays clear.
    if k.relief.is_some() && held_by == Held::Need && times < 1.0 && need_out > 0.0 {
        let most = (WING_REACH * w).min(footed);
        // The sizes tried: `out` and i quarter millimetres, i from 1 to n. A bigger wing comes
        // no less near the wheel and the arm's parts, and carries no less: the first size that is
        // not clear, and before it the first that carries the plain jaw, are each found by halves.
        let base = out;
        let n = ((most - base) / 0.25 + 1e-9).floor().max(0.0) as i32;
        let grown = |i: i32| (base + 0.25 * f64::from(i)) / need_out;
        let clear_at = |i: i32| clear(side, grown(i), 1.0) && clear(side, grown(i), 0.25);
        let made = |i: i32| {
            let g = grown(i);
            let (o, u) = (tenth(g * need_out), tenth(g * need_up).min(lever));
            let so = set_over(o, u);
            let t = rated(o, u, &so);
            (o, u, so, t)
        };
        // The first in 1..=n that fails `test`, which holds below it; n + 1 where none does.
        let first_failing = |test: &dyn Fn(i32) -> bool| {
            let (mut lo, mut hi) = (0, n + 1);
            while hi - lo > 1 {
                let mid = (lo + hi) / 2;
                if test(mid) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            hi
        };
        let unclear = first_failing(&clear_at);
        let carries = first_failing(&|i: i32| i < unclear && made(i).3 < 1.0);
        if carries < unclear {
            (out, up, setover, times) = made(carries);
        } else {
            if unclear > 1 {
                (out, up, setover, times) = made(unclear - 1);
            }
            held_by = if unclear <= n { Held::Clear } else { Held::Foot };
        }
    }
    // What the jaw carries as it is drawn, the set-over's taper above its last height included.
    if !setover.is_empty() {
        times = rated_drawn(out, up, &setover);
    }
    let partial = |times: f64| Wings { side, out, up, lever, times, foot: foot_length(out, jaw_r, spine_r), held_by, setover: setover.clone(), back: 0.0, back_top: 0.0, back_arm: jaw_r, back_wide: false, ridge: None };
    if least.is_some_and(|l| times >= l) {
        return partial(times);
    }
    // The leg made thicker along the kingpin on the top jaw's outer face ([`Wings::back`]), from
    // the spine's top to three lines under the kingpin's hole, its section the jaw's at each height
    // (the relief trims it with the jaw on the arm's side): the least, a quarter millimetre at a
    // time, that carries the plain jaw, or the most that stays clear of the arm's parts and the
    // wheel, through its faces every quarter millimetre, and its foot under the wing.
    let line = ctx.printer.line;
    let held = k.pin.map_or(3.0, |(_, _, held, _)| held);
    let back_top = k.kingpin_z - held / 2.0 - grain::WALL_LINES * line;
    let back_h = back_top - spine_top;
    let seat = crate::parts::pilot(k.ball.thread(), ctx.printer.hole_comp);
    let most_back = ((C_HUB_STUD - seat / 2.0 - grain::WALL_LINES * line) / 0.25 + 1e-9).floor().max(0.0) * 0.25;
    let jaw1 = k.ends + g + C_HUB_JAW;
    let wing_of = |h: f64| if up > 0.0 { out * (1.0 - h / up).max(0.0) } else { 0.0 };
    let foot0 = foot_length(out, jaw_r, spine_r);
    // On the arm's side as far as the relief leaves the jaw (within its length), and no further
    // than `cap` from the kingpin's line.
    let arm_of = |u: f64, z: f64, cap: f64| {
        let kept = match &k.relief {
            Some(r) if u >= r.u0 - 1e-9 && u <= r.u1 + 1e-9 => r.keep(z).min(jaw_r),
            _ => jaw_r,
        };
        kept.min(cap)
    };
    // On the wing's side over the wing and the set-over, or only over the jaw's own width.
    let away_of = |h: f64, wide: bool| if wide { jaw_r + wing_of(h) + set_of(&setover, h) } else { jaw_r };
    let drawn_away = |h: f64| drawn_of(out, up, &setover, h);
    // Whether a point is clear, kept: the thicknesses tried share their points (a quarter
    // millimetre apart along the kingpin from the jaw's outer face, and up).
    let back_seen: std::cell::RefCell<std::collections::HashMap<[u64; 3], bool>> = Default::default();
    let back_clear = |e: f64, cap: f64, wide: bool| -> bool {
        let at = |u: f64, v: f64, z: f64| {
            let o = k.on_axis(u);
            [o[0] + across[0] * side * v, o[1] + across[1] * side * v, z]
        };
        let ok = |pt: V3| *back_seen.borrow_mut().entry(pt.map(f64::to_bits)).or_insert_with(|| wheel.clear(pt, g) && steered.as_ref().is_none_or(|st| st.clear_by(pt, g + st.margin(0.25))));
        let nu = ((e / 0.25).ceil() as i32).max(1);
        let nz = ((back_h / 0.25).ceil() as i32).max(1);
        for iu in 0..=nu {
            let u = jaw1 + e * f64::from(iu) / f64::from(nu);
            for iz in 0..=nz {
                let z = spine_top + back_h * f64::from(iz) / f64::from(nz);
                let (a, b) = (-arm_of(u, z, cap), away_of(z - spine_top, wide));
                let whole = iu == nu || iz == nz;
                let nv = (((b - a) / 0.25).ceil() as i32).max(1);
                for iv in 0..=nv {
                    if (whole || iv == 0 || iv == nv) && !ok(at(u, a + (b - a) * f64::from(iv) / f64::from(nv), z)) {
                        return false;
                    }
                }
            }
        }
        // Its foot: the wing's, run on to the outer face's new place.
        let longer = Wings { side, out, up, lever, times: 0.0, foot: if foot0 > 0.0 { foot0.max(C_HUB_JAW + e) } else { 0.0 }, held_by, setover: Vec::new(), back: e, back_top, back_arm: cap, back_wide: wide, ridge: None };
        if let Some(foot) = wing_foot(k, &longer, jaw_r, spine_r, g).filter(|_| wide) {
            let cells = 4;
            for i in 0..=cells {
                for j in 0..=cells {
                    let (s, t) = (f64::from(i) / f64::from(cells), f64::from(j) / f64::from(cells));
                    let lerp = |a: [f64; 2], b: [f64; 2], t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
                    let p = lerp(lerp(foot[0], foot[1], s), lerp(foot[3], foot[2], s), t);
                    for z in [C_HUB_SPINE, C_HUB_SPINE / 2.0, 0.0] {
                        if !ok([p[0], p[1], z - lift]) {
                            return false;
                        }
                    }
                }
            }
        }
        true
    };
    // The jaw's section with its back `e` thick, as far as `cap` on the arm's side: the jaw (its
    // width, the wing, the set-over, what the relief leaves) and the back beside it along the
    // kingpin, each in pieces along the kingpin as far as the relief reaches.
    let rated_back = |e: f64, cap: f64, wide: bool| {
        jaw_times_sections(C_HUB_JAW, w, lever, share, &|h: f64| {
            let mut rects = jaw_rects(h, drawn_away(h));
            if e > 0.0 && h <= back_h + 1e-9 {
                let away = away_of(h, wide);
                rects.extend(pieces(jaw1, jaw1 + e, h).into_iter().map(|(a, b, kept)| [C_HUB_JAW + a - jaw1, C_HUB_JAW + b - jaw1, -kept.min(cap), away]).filter(|r| r[3] > r[2] + 1e-9));
            }
            rects
        })
    };
    let mut back = 0.0;
    let mut back_arm = jaw_r;
    let mut back_wide = false;
    // Whether some back carries `least`: for each reach, the thinnest that would, if clear (a
    // thicker back carries no less, and one clear is clear thinner too).
    if let Some(l) = least {
        let steps = (most_back / 0.25).round() as i32;
        let backed = times < 1.0
            && back_h > 0.0
            && most_back > 0.0
            && [(jaw_r, true), (0.0, true), (jaw_r, false), (0.0, false)].into_iter().any(|(cap, wide)| {
                rated_back(0.25 * f64::from(steps), cap, wide) >= l
                    && (1..=steps).map(|i| 0.25 * f64::from(i)).find(|&e| rated_back(e, cap, wide) >= l).is_some_and(|e| back_clear(e, cap, wide))
            });
        return partial(if backed { l } else { times });
    }
    if times < 1.0 && back_h > 0.0 && most_back > 0.0 {
        // Its reach across: as far as the relief leaves the jaw on the arm's side or to the
        // kingpin's line, over the wing or only the jaw on the other; of those clear, the most that
        // is clear of each, by halves on the quarters (clear for a thickness, clear for any less),
        // and of them the one that carries most.
        let steps = (most_back / 0.25).round() as i32;
        let best = [(jaw_r, true), (0.0, true), (jaw_r, false), (0.0, false)]
            .into_iter()
            .filter(|&(cap, wide)| back_clear(0.25, cap, wide))
            .map(|(cap, wide)| {
                let (mut lo, mut hi) = (1, steps + 1);
                while hi - lo > 1 {
                    let mid = (lo + hi) / 2;
                    if back_clear(0.25 * f64::from(mid), cap, wide) {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                (cap, wide, lo, rated_back(0.25 * f64::from(lo), cap, wide))
            })
            .max_by(|a, b| a.3.total_cmp(&b.3));
        if let Some((cap, wide, most, carries)) = best.filter(|b| b.3 > times) {
            // The least of those that carries the plain jaw, else the most.
            back = (1..=most).map(|i| 0.25 * f64::from(i)).find(|&e| rated_back(e, cap, wide) >= 1.0).unwrap_or(0.25 * f64::from(most));
            (back_arm, back_wide) = (cap, wide);
            times = if back < 0.25 * f64::from(most) { rated_back(back, cap, wide) } else { carries };
        }
    }
    let foot = if foot0 > 0.0 && back > 0.0 && back_wide { foot0.max(C_HUB_JAW + back) } else { foot0 };
    // The spine's ridge: as far onto the arm's side as stays clear, a quarter millimetre at a time,
    // through its faces every half millimetre along the kingpin and a quarter across and up; what
    // the relief cuts away need not be.
    let rise = spine_ridge_rise(k);
    let ridge = if rise > 0.0 {
        let ends = k.ends + g;
        let at = |u: f64, v: f64, z: f64| {
            let o = k.on_axis(u);
            [o[0] + across[0] * side * v, o[1] + across[1] * side * v, z]
        };
        let ok = |pt: V3| k.relief.as_ref().is_some_and(|r| r.cuts(k, pt)) || (wheel.clear(pt, g) && steered.as_ref().is_none_or(|st| st.clear_by(pt, g + st.margin(0.5))));
        let nu = ((2.0 * ends / 0.5).ceil() as i32).max(1);
        // The point that kept the last size from being clear, as its place along the kingpin, on
        // the top or the side and the share of the way across or up: its like on the next size is
        // tried first, one of that size's points, so the same sizes are found, sooner.
        let witness: std::cell::Cell<Option<(i32, bool, f64)>> = std::cell::Cell::new(None);
        let clear = |a: f64| {
            let height = |v: f64| spine_top + (spine_r - v.abs()) * rise;
            let nv = (((spine_r + a) / 0.25).ceil() as i32).max(1);
            let nz = (((height(-a) - spine_top) / 0.25).ceil() as i32).max(0);
            let u_of = |iu: i32| -ends + 2.0 * ends * f64::from(iu) / f64::from(nu);
            let top = |iu: i32, iv: i32| {
                let v = -a + (spine_r + a) * f64::from(iv) / f64::from(nv);
                at(u_of(iu), v, height(v))
            };
            let face = |iu: i32, iz: i32| at(u_of(iu), -a, spine_top + (height(-a) - spine_top) * f64::from(iz) / f64::from(nz.max(1)));
            if let Some((iu, up, t)) = witness.get() {
                let p = if up { face(iu, (t * f64::from(nz)).round() as i32) } else { top(iu, (t * f64::from(nv)).round() as i32) };
                if !ok(p) {
                    return false;
                }
            }
            for iu in 0..=nu {
                if let Some(iv) = (0..=nv).find(|&iv| !ok(top(iu, iv))) {
                    witness.set(Some((iu, false, f64::from(iv) / f64::from(nv))));
                    return false;
                }
                if let Some(iz) = (0..=nz).find(|&iz| !ok(face(iu, iz))) {
                    witness.set(Some((iu, true, f64::from(iz) / f64::from(nz.max(1)))));
                    return false;
                }
            }
            true
        };
        let steps = ((2.0 * spine_r - 0.5) / 0.25).floor() as i32;
        (0..=steps).map(|i| spine_r - 0.25 * f64::from(i)).find(|&a| clear(a))
    } else {
        None
    };
    Wings { side, out, up, lever, times, foot, held_by, setover, back, back_top: if back > 0.0 { back_top } else { 0.0 }, back_arm, back_wide, ridge }
}

/// How fast the spine's ridge between the jaws rises from the spine's sides to the kingpin's line:
/// the knuckle's flat inboard face, turned to the lock L about the kingpin, comes (kingpin_z + |v|
/// sin L) / cos L behind the kingpin at v across from it ([`spine_drop`]), its most at the spine's
/// sides, where the spine lies the print gap behind it; nearer the kingpin's line it comes |v| less
/// tan L less far, and the ridge rises into that room.
fn spine_ridge_rise(k: &Knuckle) -> f64 {
    k.lock.to_radians().tan()
}

/// The outside of the top jaw's leg set over on the wing's side ([`Wings::setover`]): at each of
/// its heights, how far across (from the kingpin, on the wing's side) it reaches, past the jaw and
/// the wing, in the knuckle's frame.
fn setover_outline(wings: &Wings, jaw_r: f64, lift: f64) -> Vec<(f64, f64)> {
    let top = -lift + C_HUB_SPINE;
    let wing = |h: f64| if wings.up > 0.0 { wings.out * (1.0 - h / wings.up).max(0.0) } else { 0.0 };
    wings.setover.iter().map(|&(z, e)| (jaw_r + wing(z - top) + e, z)).collect()
}

/// How far behind the knuckle's inboard face the C-hub's spine lies, for a spine `spine_r` wide
/// either side of the kingpin: the gap `gap`, and as far again as the knuckle comes towards it
/// over that width as it steers to either lock. The knuckle's flat inboard face lies the kingpin's
/// plane behind its kingpin, which is parallel to it; turned by the lock δ about the kingpin, it
/// reaches kingpin_z / cos δ + spine_r · tan δ behind the kingpin at the spine's edge, and nothing
/// of the knuckle comes further, all of it lying on the kingpin's side of that face.
fn spine_drop(k: &Knuckle, spine_r: f64, gap: f64) -> f64 {
    let lock = k.lock.to_radians();
    let reach = k.kingpin_z / lock.cos() + spine_r * lock.tan();
    (reach - k.kingpin_z).max(0.0) + gap
}

pub fn build(host: &mut dyn Host, p: &Params, ctx: &Ctx) -> Result<Value, Failure> {
    let k = plan(p, ctx)?;
    let pr = &ctx.printer;
    let show = !ctx.preview;
    let joints = p.flag("joints") && !ctx.preview;
    let mut run = ctx.start(host, &stems(&k))?;
    let mut out = json!({"type": p.choice("type"), "pivots": p.choice("pivot"), "side": side_word(&k), "settings": ctx.describe()});
    let place = k.to_car();
    let built = build_knuckle(&mut run, ctx, &k, place, None, &mut Vec::new(), show, &mut out)?;
    let q = k.car(k.q());
    let axis = k.car_dir(k.k());
    // A kingpin knuckle whose arm's parts meet its C-hub inside the lock turns only as far as they
    // stay clear.
    let turns = k.clear_lock.unwrap_or(k.lock);
    if joints {
        if let Some(chub) = built.chub {
            run.fixed(chub);
            run.turns_about(built.knuckle, Some(chub), q, axis, Some((-turns, turns)));
            for e in &built.extra {
                run.fixed_on(*e, if Some(*e) == built.extra.first().copied() && matches!(k.pin, Some((Pin::Printed, ..))) { chub } else { built.knuckle });
            }
            if let Some(c) = built.clip {
                run.fixed_on(c, chub);
            }
        } else if k.front {
            run.turns_about(built.knuckle, None, q, axis, Some((-k.lock, k.lock)));
            for e in &built.extra {
                run.fixed_on(*e, built.knuckle);
            }
        } else {
            run.fixed(built.knuckle);
            for e in &built.extra {
                run.fixed_on(*e, built.knuckle);
            }
        }
        for s in &built.studs {
            run.fixed_on(*s, built.knuckle);
        }
    }
    describe(&mut out, &k, &built, ctx);
    if let Some(n) = lengthened_note(&k) {
        out["steering_arm"]["from_scale_mm"] = json!(k.arm_from);
        note(&mut out, "notes", &[n]);
    } else if let Some(clear) = k.clear_lock {
        // An arm given is kept; from the scale, the one tried that comes least near. The reply
        // says how near, measured on points half a millimetre apart, and how far the knuckle turns
        // clear, which its joint keeps to.
        let g = gap(ctx);
        let d = chub_gap(&k, ctx, 0.5);
        let how = if d < 0.0 { format!("{} mm into", mm(-d)) } else { format!("{} mm from", mm(d)) };
        let a = k.arm.map_or(0.0, |a| a.0);
        let kept = match k.arm_from {
            _ if p.num("arm") > 0.0 => "a longer steering arm, or 0 for one as long as clears it".to_string(),
            Some(from) => format!("no arm up to {} mm clears it with its ball and cup clear of the wheel's rim, and the {} mm one, the scale's {} lengthened, comes least near: give the steering the same arm, or a smaller arm angle, caster or lock", mm(arm_longest(from)), mm(a), mm(from)),
            None => format!("no arm up to {} mm clears it, and the scale's comes least near: a smaller arm angle or lock", mm(arm_longest(a))),
        };
        out["steering_arm"]["clear_lock_deg"] = json!(clear);
        let turns = if clear > 0.0 { format!("it is clear to {}° each way, and the knuckle's joint turns that far", deg(clear)) } else { "it is not clear even straight on, and the knuckle's joint is held straight".to_string() };
        // Nearer than the gap, or not so near but nearer than the gap and the margin its points half
        // a millimetre apart and its poses a degree apart leave, which it must be to be sure of it.
        let need = g + Steered::of(&k, ctx).map_or(0.0, |st| st.margin(0.5));
        let under = if d < g { format!("under the {} mm print gap", mm(g)) } else { format!("not sure of the {} mm print gap between points half a millimetre apart and poses a degree apart, which wants {} mm on them", mm(g), mm(need)) };
        note(&mut out, "warnings", &[format!("the tie rod's cup or the tie rod comes {how} the C-hub's jaw or spine within the {}° lock, {under}: {turns}; {kept}", deg(k.lock))]);
    }
    if let Some(w) = wheel_warning(&k, ctx) {
        note(&mut out, "warnings", &[w]);
    }
    if let Some(d) = jaw_wheel_gap(&k, ctx) {
        let how = if d < 0.0 { format!("{} mm into it", mm(-d)) } else { format!("{} mm from it", mm(d)) };
        note(&mut out, "warnings", &[format!("the C-hub's jaws come within the {} mm print gap of the wheel (OmiWheels' at this offset), the rim's edge beside the kingpin, as the knuckle steers to the {}° lock: {how}. The jaws do not scale down with the wheel: more wheel offset, a smaller lock, or ball studs", mm(gap(ctx)), deg(k.lock))]);
    }
    if let Some((asked, why)) = k.limited {
        let why = match why {
            LockLimit::Jaw(times) => format!("the relief the steering arm's ball, the tie rod's cup and the tie rod need past the C-hub's top jaw at {}° would leave it carrying {} of the plain jaw in {}, under {JAW_LEAST}", deg(asked), (times * 100.0).floor() / 100.0, ctx.printer.material),
            LockLimit::Seat => format!("the relief the steering arm's ball, the tie rod's cup and the tie rod need past the C-hub's spine at {}° would cut within two printed lines of the camber stud's seat", deg(asked)),
            LockLimit::Clear(most) => format!("no steering arm from the scale's up to {} mm keeps its ball, the tie rod's cup and the tie rod the print gap clear of the C-hub's jaw and spine at {}° with a relief that leaves the top jaw half the plain jaw and the camber stud's seat its wall", mm(most), deg(asked)),
        };
        let found = if k.lock > 0.0 && k.arm_clears {
            format!("at {}° its own relief leaves them and the arm's parts are clear, and the knuckle's joint turns that far", deg(k.lock))
        } else {
            "no lock five degrees a step down from it keeps them, and the knuckle's joint is held straight".to_string()
        };
        let more = match k.limited_budget {
            Some(Untried::Degrees) => "; a degree or two more may be possible: ask for it to try",
            Some(Untried::Ladder) => "; the search stopped on its work at the ladder's bottom rung, and more may be possible: ask for it to try",
            None => "",
        };
        note(&mut out, "warnings", &[format!("lock limited to {}° of the {}° asked: {why}; {found}. Less caster, KPI or arm angle leaves more{more}", deg(k.lock), deg(asked))]);
    }
    let mut hardware: Vec<String> = Vec::new();
    if !built.studs.is_empty() {
        hardware.push(k.ball.hardware(built.studs.len()));
    }
    if k.pivots == Pivots::Kingpin {
        if let Some((pin, d, ..)) = k.pin {
            let pv = super::arm::Pivot { pin, diameter: d, held: 0.0, bore: 0.0, bearing: None };
            pv.hardware(2.0 * (k.ends + gap(ctx) + C_HUB_JAW), 1, ctx, &mut hardware);
            if let Some(w) = super::arm::PinRetainer::of(d, ctx).warning(d, "the kingpin", ctx).filter(|_| pin == Pin::Printed) {
                note(&mut out, "warnings", &[w]);
            }
        }
        hardware.push(k.ball.hardware(1) + " (the C-hub's camber link stud)");
    }
    match k.axle {
        Axle::Stub => hardware.push(format!("1 × {} screw and washer holding the hub on the stub", if k.hex.axle >= 5.0 { "M3 × 6" } else { "M2 × 5" })),
        Axle::Steel => hardware.push(format!("1 × steel axle Ø{} × {} (silver steel, or a dowel), pressed in; an E-clip or a collar holds the hub", mm(k.hex.axle), mm(((k.thickness / k.cos_kpi()) + 0.3 + k.hex.thickness + 2.0).ceil()))),
        Axle::Bearings => {
            if let Some((b, _)) = k.bearing {
                hardware.push(format!("2 × bearing {} ({} × {} × {}, shielded)", b.name, b.bore, b.outer, b.width_shielded));
            }
        }
    }
    out["hardware"] = json!(hardware);
    out["print"] = json!({
        "orientation": "flat on its inboard face, the axle near upright: the kingpin and the ball studs' holes lie flat, as teardrops and round pilots",
        "material": pr.material,
        "settings": "PETG or nylon, 4 walls and 50 % infill or more round the axle",
    });
    run.finish(&mut out)?;
    if joints && k.front {
        out["motion_note"] = json!(format!("the knuckle steers on a revolute joint about its steering axis, {}° each way: drive it to steer the wheel", deg(turns)));
    } else if joints {
        out["motion_note"] = json!("the carrier does not steer: it and its parts are held where they go by rigid joints");
    }
    Ok(out)
}

/// The knuckle's numbers for the reply: the steering axis, the scrub radius and the trail, the
/// camber steering adds, where the wheel and the balls are.
pub fn describe(out: &mut Value, k: &Knuckle, built: &Built, _ctx: &Ctx) {
    let c = k.corner();
    let q = k.car(k.q());
    out["steering_axis"] = json!({
        "caster_deg": deg(k.axis.caster),
        "kpi_deg": deg(k.axis.kpi),
        "point_at_hub_mm": q.map(round),
        "direction": k.car_dir(k.k()).map(|v| (v * 1e4).round() / 1e4 + 0.0),
    });
    out["scrub_radius_mm"] = json!((c.scrub() * 100.0).round() / 100.0 + 0.0);
    out["trail_mm"] = json!((c.trail() * 100.0).round() / 100.0 + 0.0);
    out["kingpin_offset_mm"] = json!((c.offset * 100.0).round() / 100.0 + 0.0);
    let wheel = k.car(add(k.q(), scale(k.axle_dir(), k.wheel_offset())));
    out["wheel"] = json!({"diameter_mm": round(k.wheel), "centre_mm": wheel.map(round), "hex_mm": k.hex.af, "axle_mm": k.hex.axle});
    if k.front {
        out["camber_at_lock_deg"] = json!({"lock_deg": deg(k.lock), "inside": deg(c.camber(k.lock)), "outside": deg(c.camber(-k.lock))});
    }
    out["axle"] = match (k.axle, k.bearing) {
        (Axle::Bearings, Some((b, seat))) => json!({"kind": "bearing seats", "bearing": b.name, "size": format!("{} × {} × {}", b.bore, b.outer, b.width_shielded), "seat_mm": round(seat), "bore_mm": round(k.hole), "takes": format!("a driven Ø{} axle carrying OmiWheels' pinned {} mm hex hub", mm(k.hex.axle), mm(k.hex.af))}),
        (axle, _) => json!({"kind": if axle == Axle::Stub { "printed stub" } else { "steel stub" }, "hole_mm": round(k.hole), "takes": format!("OmiWheels' free-turning {} mm hex hub on its Ø{} axle", mm(k.hex.af), mm(k.hex.axle))}),
    };
    out["body_mm"] = json!({"thickness": round(k.thickness), "kingpin_plane": round(k.kingpin_z), "ends_apart": round(2.0 * k.ends)});
    if let Some(b) = built.arm_ball {
        let (a, beta, behind) = k.arm.unwrap_or((0.0, 0.0, true));
        out["steering_arm"] = json!({"length_mm": round(a), "angle_deg": deg(beta), "tie_rod": if behind { "behind the axle" } else { "in front" }, "ball_mm": b.map(round)});
    }
    if !built.ball_centres.is_empty() {
        out["ball_centres_mm"] = json!(built.ball_centres.iter().map(|b| b.map(round)).collect::<Vec<_>>());
    }
    let mut notes = Vec::new();
    if c.scrub() > 0.5 * k.wheel / 4.0 {
        notes.push(format!("the scrub radius is {} mm: KPI or a positive rim offset brings it in", mm(c.scrub())));
    }
    note(out, "notes", &notes);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn knuckle(ctx: &Ctx, values: Value) -> Knuckle {
        let e = entry();
        plan(&Params::check(&e, &values).unwrap(), ctx).unwrap_or_else(|f| panic!("{values}: {f:?}"))
    }


    #[test]
    fn the_frame_puts_the_axle_across_the_car_and_the_kingpin_where_caster_and_kpi_tilt_it() {
        let ctx = Ctx::defaults();
        for side in ["left", "right"] {
            let k = knuckle(&ctx, json!({"caster": 12, "kpi": 8, "side": side}));
            let sign = if side == "left" { 1.0 } else { -1.0 };
            // The axle lies across the car, out towards the wheel.
            let a = k.car_dir(k.axle_dir());
            assert!((a[0]).abs() < 1e-12 && (a[1] - sign).abs() < 1e-12 && a[2].abs() < 1e-12, "{side}: {a:?}");
            // The kingpin leans back by the caster and in by the KPI, through Q at hub height.
            let d = k.car_dir(k.k());
            assert!((-d[0] / d[2] - 12f64.to_radians().tan()).abs() < 1e-9, "{side}: {d:?}");
            assert!((-sign * d[1] / d[2] - 8f64.to_radians().tan()).abs() < 1e-9, "{side}: {d:?}");
            let q = k.car(k.q());
            assert!(q[0].abs() < 1e-6 && q[1].abs() < 1e-6 && (q[2] - 42.5).abs() < 1e-6, "{side}: {q:?}");
        }
    }

    #[test]
    fn the_scrub_radius_is_the_wheels_offset_less_r_tan_kpi() {
        let ctx = Ctx::defaults();
        let k = knuckle(&ctx, json!({}));
        // No KPI: the scrub radius is the distance out to the wheel's centre plane, from the
        // kingpin's plane through the knuckle, a 0.3 shim and the 6 mm hex.
        let d = k.thickness - k.kingpin_z + 0.3 + 6.0;
        assert!((k.corner().scrub() - d).abs() < 1e-9);
        // 8° of KPI on an 85 mm wheel: d − 42.5 · tan 8°, d now measured along the leaning axle.
        let k = knuckle(&ctx, json!({"kpi": 8}));
        let d = (k.thickness - k.kingpin_z) / 8f64.to_radians().cos() + 6.3;
        assert!((k.corner().scrub() - (d - 42.5 * 8f64.to_radians().tan())).abs() < 1e-9);
        // A positive rim offset brings the wheel in.
        let o = knuckle(&ctx, json!({"kpi": 8, "offset": 3}));
        assert!((k.corner().scrub() - o.corner().scrub() - 3.0).abs() < 1e-9);
    }

    #[test]
    fn a_rear_steer_arm_comes_in_towards_the_bed_and_the_knuckle_is_thick_enough_for_it() {
        let ctx = Ctx::defaults();
        let k = knuckle(&ctx, json!({"arm": 15, "beta": 25}));
        let seat = k.arm_seat().unwrap();
        assert!((seat[0] - 15.0 * 25f64.to_radians().cos()).abs() < 1e-9);
        assert!(seat[2] - pilot(k.ball.thread(), 0.2) / 2.0 >= 1.2, "{seat:?}");
        // Mirrored, it points the other way along the knuckle.
        let r = knuckle(&ctx, json!({"arm": 15, "beta": 25, "side": "right"}));
        assert!((r.car(r.arm_seat().unwrap())[0] - k.car(seat)[0]).abs() < 1e-9 && (r.car(r.arm_seat().unwrap())[1] + k.car(seat)[1]).abs() < 1e-9);
        // In the car the left arm's seat is behind the axle and inboard of the kingpin.
        let c = k.car(seat);
        assert!(c[0] < 0.0 && c[1] < 0.0, "{c:?}");
    }

    #[test]
    fn the_print_face_is_clear_of_the_axle_and_the_edges_at_the_extremes() {
        for (values, label) in [
            (json!({}), "defaults"),
            (json!({"axle": "bearings", "kpi": 15}), "bearings, 15° KPI"),
            (json!({"hex": "17", "axle": "bearings", "kpi": 15}), "a 17 mm hex on bearings, 15° KPI"),
            (json!({"kpi": 15, "thickness": 40}), "15° KPI through a 40 mm body"),
            (json!({"hex": "7", "arm": 6}), "a 7 mm hex"),
            (json!({"hex": "17", "axle": "bearings"}), "a 17 mm hex on bearings"),
            (json!({"type": "rear", "pivot": "pin", "pin": "steel"}), "a pin carrier"),
            (json!({"pivot": "kingpin", "caster": 30}), "a kingpin at 30° of caster"),
            (json!({"pivot": "kingpin", "kpi": 15, "caster": 30, "side": "right"}), "a right kingpin knuckle, 15° KPI and 30° of caster"),
        ] {
            let mut h = crate::tests::Fake::default();
            h.set_param("print_elephant_foot", "0.3 mm", "mm");
            crate::entries::execute(&mut h, "knuckle", &values).unwrap();
            let mut ctx = Ctx::defaults();
            ctx.printer.elephant_foot = 0.3;
            let k = knuckle(&ctx, values.clone());
            let name = stem(&k);
            let (_, _, at) = h.print_faces.iter().find(|(body, _, _)| *body == name).unwrap();
            let f = [at[0].as_f64().unwrap(), at[1].as_f64().unwrap()];
            // Deep in the knuckle's foot as the fake recorded it, short of its ends' flats.
            let mut face = h.sketch(&format!("{name} body foot profile")).unwrap();
            face.extend(h.sketch(&format!("{name} ends profile")).unwrap());
            let depth = crate::outline::clearance(&face, f);
            assert!(depth >= crate::kit::PRINT_FACE_MARGIN, "{label}: {f:?} lies {depth} into the face");
            // Clear of the axle's mouth, its hole leaning λ through the bed.
            let mouth = k.hand().point([axle_mouth(&k)[0], axle_mouth(&k)[1], 0.0]);
            let clear = (f[0] - mouth[0]).hypot(f[1] - mouth[1]) - axle_room(&k) / k.cos_kpi();
            assert!(clear >= crate::kit::PRINT_FACE_MARGIN, "{label}: {clear} from the axle's mouth");
        }
    }

    #[test]
    fn a_kingpin_knuckle_steers_to_both_locks_clear_of_its_c_hubs_spine() {
        use crate::tests::{along, feature, placed};
        for values in [
            json!({"pivot": "kingpin"}),
            json!({"pivot": "kingpin", "lock": 45, "caster": 30, "kpi": 15, "side": "right"}),
            json!({"pivot": "kingpin", "arm": 30, "beta": 50, "steer": "front", "lock": 40}),
            json!({"pivot": "kingpin", "thickness": 30}),
        ] {
            let mut h = crate::tests::Fake::default();
            crate::entries::execute(&mut h, "knuckle", &values).unwrap();
            let k = knuckle(&Ctx::defaults(), values.clone());
            let (kn, cn) = (stem(&k), format!("C-hub {}", side_word(&k)));
            // The C-hub's frame in the knuckle's: the same, shifted back along its Z.
            let rel = placed(&h, &cn).then(&placed(&h, &kn).inverse());
            let near = |a: V3, b: V3| (0..3).all(|i| (a[i] - b[i]).abs() < 1e-9);
            assert!(near(rel.x, [1.0, 0.0, 0.0]) && near(rel.y, [0.0, 1.0, 0.0]) && near([rel.at[0], rel.at[1], 0.0], [0.0; 3]), "{values}: {rel:?}");
            let spine_top = rel.point([0.0, 0.0, C_HUB_SPINE])[2];
            let spine = h.sketch(&format!("{cn} spine profile")).unwrap();
            // The knuckle as drawn: its body's outline and its steering arm, which stand on its
            // inboard face, short of its ends' flats.
            let (q, kk) = (k.q(), k.hand().point(k.k()));
            let within = |p: V3| crate::geometry::dot(sub(p, q), kk).abs() <= k.ends + 1e-6;
            let mut points: Vec<V3> = along(&h.sketch(&format!("{kn} body profile")).unwrap()).iter().map(|p| [p[0], p[1], 0.0]).collect();
            let y_top = feature(&h, &format!("{kn} arm profile")).args["plane"]["plane"]["origin"][1].as_f64().unwrap();
            let depth = feature(&h, &format!("{kn} arm")).args["distance"].as_f64().unwrap();
            for p in along(&h.sketch(&format!("{kn} arm profile")).unwrap()) {
                points.extend((0..=4).map(|j| [p[0], y_top - depth * f64::from(j) / 4.0, p[1]]));
            }
            points.retain(|p| within(*p));
            // Turned about the kingpin to either lock, none of it comes nearer the spine's top
            // than the printer's gap.
            let mut nearest = f64::INFINITY;
            for step in -20..=20 {
                let turn = (k.lock * f64::from(step) / 20.0).to_radians();
                for p in &points {
                    let t = add(q, crate::geometry::rotate(sub(*p, q), kk, turn));
                    if crate::outline::clearance(&spine, [t[0], t[1]]) > 0.0 {
                        nearest = nearest.min(t[2] - spine_top);
                    }
                }
            }
            let g = Ctx::defaults().printer.gap;
            assert!(nearest >= g - 0.01, "{values}: {nearest} from the spine, steering ±{}°", k.lock);
        }
    }

    #[test]
    fn a_c_hub_s_relief_leaves_the_top_jaw_half_the_plain_jaw_or_the_lock_is_limited() {
        // At a 45° lock the relief would cut the top jaw to 0.16 of the plain jaw (1/16, 10° of
        // caster, PETG). Where it would leave less than half (or, where even the whole jaw carries
        // less, bite it at all), the knuckle is planned at a whole lock under it whose own relief
        // does not ([`limited_lock`]): the jaw carries half or more, or is whole, and the reply says
        // the lock is limited, from what and why. Asking one degree more gives the same, where the
        // search did not stop on its work.
        let at = |n: f64, material: &str| {
            let mut ctx = Ctx { scale: crate::settings::Scale { n }, ..Ctx::defaults() };
            ctx.printer.material = material.to_string();
            ctx
        };
        let mut limited = Vec::new();
        for (n, values) in [
            (10.0, json!({"pivot": "kingpin", "caster": 10, "lock": 45})),
            (16.0, json!({"pivot": "kingpin", "caster": 10, "lock": 45})),
            (16.0, json!({"pivot": "kingpin", "caster": 0, "lock": 45})),
            (28.0, json!({"pivot": "kingpin", "lock": 45})),
            (12.0, json!({"pivot": "kingpin", "lock": 45, "caster": 30, "kpi": 15})),
            (10.0, json!({"pivot": "kingpin"})),
            (16.0, json!({"pivot": "kingpin"})),
        ] {
            for material in ["PLA", "PETG", "ASA"] {
                let ctx = at(n, material);
                let k = knuckle(&ctx, values.clone());
                let w = k.wings.clone().unwrap();
                let c = chub_shape(&k, &ctx);
                let spine_top = -c.lift + C_HUB_SPINE;
                let whole = k.relief.as_ref().is_none_or(|r| r.edge.iter().filter(|e| e.0 >= spine_top - 1e-9).all(|e| r.keep(e.0) >= c.jaw_r - 1e-9));
                assert!(w.times >= JAW_LEAST - 1e-9 || whole, "1/{n} {values} {material}: {} with the jaw cut", w.times);
                let asked = values["lock"].as_f64().unwrap_or(30.0);
                match k.limited {
                    Some((from, _)) => {
                        assert!(from == asked && k.lock < asked && k.lock == k.lock.floor() && k.clear_lock.is_none(), "1/{n} {values} {material}: {} of {from}", k.lock);
                        // One degree more (within the form's least, 10°) steers no further, where the
                        // search was not stopped on its work.
                        if k.lock + 1.0 >= 10.0 && k.limited_budget.is_none() {
                            let mut more = values.clone();
                            more["lock"] = json!(k.lock + 1.0);
                            let next = knuckle(&ctx, more);
                            let steers = next.clear_lock.unwrap_or(next.lock);
                            assert!(steers <= k.lock, "1/{n} {values} {material}: asked {}, {steers}", k.lock + 1.0);
                        }
                        limited.push((n, values["caster"].as_f64().unwrap_or(10.0), material, k.lock));
                    }
                    None => assert!(k.lock == asked, "1/{n} {values} {material}"),
                }
            }
        }
        assert!(limited.len() >= 3, "{limited:?}");
    }

    #[test]
    fn a_limited_lock_is_clear_as_built_and_within_five_degrees_of_the_best_and_the_camber_stud_s_seat_keeps_its_wall() {
        // Over scales, casters, KPI, locks and three materials, the tie rod behind: a kingpin
        // knuckle's limited lock is clear as built (its arm's parts the print gap clear of the C-hub
        // on points a quarter millimetre apart, the top jaw half the plain jaw with its whole wing,
        // the camber stud's seat its wall), and asking for it gives exactly it; none is held
        // straight where a lock on the ladder steers; and none is more than five degrees under the
        // best lock found by asking each whole degree under the one asked. And the relief never cuts
        // within two printed lines of the camber stud's seat, as moved (three where the spine has
        // room for them either side), nor through it: its thread whole and its wall round it, the
        // spine's other side too.
        let mut cases = Vec::new();
        for n in [8.0, 10.0, 12.0, 16.0, 24.0] {
            for caster in [10.0, 25.0, 30.0] {
                for kpi in [0.0, 15.0] {
                    for material in ["PLA", "PETG", "ASA"] {
                        cases.push((n, caster, kpi, material));
                    }
                }
            }
        }
        let results: Vec<(String, usize, usize)> = std::thread::scope(|scope| {
            let handles: Vec<_> = cases
                .chunks(cases.len().div_ceil(8))
                .map(|chunk| {
                    scope.spawn(move || {
                        let mut out = Vec::new();
                        for &(n, caster, kpi, material) in chunk {
                            let mut ctx = Ctx { scale: crate::settings::Scale { n }, ..Ctx::defaults() };
                            ctx.printer.material = material.to_string();
                            let g = gap(&ctx);
                            let label = format!("1/{n} caster {caster} KPI {kpi} {material}");
                            let ask = |lock: f64| plan(&Params::check(&entry(), &json!({"pivot": "kingpin", "caster": caster, "kpi": kpi, "lock": lock})).unwrap(), &ctx).ok();
                            // Whether asking for `lock` gives exactly it, clear.
                            let keeps = |lock: f64| ask(lock).is_some_and(|k| k.lock == lock && k.limited.is_none() && k.clear_lock.is_none());
                            let (mut planned, mut limited) = (0, 0);
                            for lock in [30.0, 35.0, 40.0, 45.0] {
                                let Some(k) = ask(lock) else { continue };
                                planned += 1;
                                if let Some((asked, _)) = k.limited {
                                    limited += 1;
                                    assert!(asked == lock && k.lock < lock && k.lock == k.lock.floor(), "{label} {lock}: {}", k.lock);
                                    if k.lock > 0.0 {
                                        // Clear as built, and asking for it gives it.
                                        let mut built = k.clone();
                                        assert!(built.arm_clears && k.clear_lock.is_none() && short_of_floors(&mut built, &ctx).is_none(), "{label} {lock}: {} not clear", k.lock);
                                        assert!(chub_gap(&k, &ctx, 0.25) >= g && chub_gap(&k, &ctx, 0.5) >= g, "{label} {lock}: {} within the gap", k.lock);
                                        assert!(k.lock < 10.0 || keeps(k.lock), "{label} {lock}: asking {} does not give it", k.lock);
                                    } else {
                                        // Held straight: no lock on the ladder steers.
                                        let mut rung = lock - 5.0;
                                        while rung >= 10.0 {
                                            assert!(!keeps(rung), "{label} {lock}: held straight, {rung} steers");
                                            rung -= 5.0;
                                        }
                                    }
                                    // No whole degree under the one asked more than five over it
                                    // gives itself.
                                    let mut d = lock - 1.0;
                                    while d > k.lock + 5.0 && d >= 10.0 {
                                        assert!(!keeps(d), "{label} {lock}: {} built, {d} asked gives {d}", k.lock);
                                        d -= 1.0;
                                    }
                                }
                                let Some(r) = &k.relief else { continue };
                                let c = chub_shape(&k, &ctx);
                                let (seat, ring) = seat_ring(&k, &ctx);
                                let across = k.across();
                                let o = k.on_axis(c.stud_u);
                                let centre = [o[0] + across[0] * r.seat_across, o[1] + across[1] * r.seat_across];
                                let spine_top = -c.lift + C_HUB_SPINE;
                                let line = ctx.printer.line;
                                let room = c.spine_r - seat / 2.0 - r.seat_across.abs();
                                assert!(room >= 2.0 * line - 0.02 || r.seat_across == 0.0, "{label} {lock}: {room} on the other side");
                                // Two lines at the least (three where the spine has room for them
                                // either side, or a collar is kept).
                                let wall = if r.collar.is_some() { ring } else { seat / 2.0 + 2.0 * line };
                                for i in 0..72 {
                                    let t = std::f64::consts::TAU * f64::from(i) / 72.0;
                                    for rad in [0.0, seat / 2.0, wall - 0.02] {
                                        let mut z = -c.lift + 0.25;
                                        while z <= spine_top {
                                            let p = [centre[0] + rad * t.cos(), centre[1] + rad * t.sin(), z];
                                            let off = crate::geometry::dot(sub(p, k.on_axis(c.stud_u)), across).abs();
                                            assert!(off > c.spine_r || !r.cuts(&k, p), "{label} {lock}: the relief cuts {rad} from the seat at {z}");
                                            z += 0.5;
                                        }
                                    }
                                }
                            }
                            out.push((label, planned, limited));
                        }
                        out
                    })
                })
                .collect();
            handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        let planned: usize = results.iter().map(|r| r.1).sum();
        let limited: usize = results.iter().map(|r| r.2).sum();
        assert!(planned >= 300 && limited >= 30, "{planned} planned, {limited} limited");
    }

    #[test]
    fn the_steering_arm_s_ball_and_cup_are_measured_against_the_wheel_s_rim() {
        // At 1/10 the arms from the scale keep the ball and the cup on it the print gap clear of
        // OmiWheels' wheel to either lock, on ball studs or a kingpin. At 1/16 the knuckle's parts
        // do not scale with the wheel: the cup reaches 1 to 2 mm into the rim's barrel (clear of it
        // 2 mm further in, not 1), and the reply warns of it.
        let at = |n: f64| Ctx { scale: crate::settings::Scale { n }, ..Ctx::defaults() };
        for pivot in ["kingpin", "balls"] {
            let ctx = at(10.0);
            let k = knuckle(&ctx, json!({"pivot": pivot}));
            assert!(arm_clear_of_wheel(&k, &ctx, gap(&ctx)) && wheel_warning(&k, &ctx).is_none(), "1/10 {pivot}");
            let ctx = at(16.0);
            let k = knuckle(&ctx, json!({"pivot": pivot}));
            assert!(!arm_clear_of_wheel(&k, &ctx, gap(&ctx)) && !arm_clear_of_wheel(&k, &ctx, -1.0) && arm_clear_of_wheel(&k, &ctx, -2.0), "1/16 {pivot}");
            assert!(wheel_warning(&k, &ctx).is_some(), "1/16 {pivot}");
        }
        // A rear hub carrier does not steer into its wheel: no warning.
        let ctx = at(16.0);
        assert!(wheel_warning(&knuckle(&ctx, json!({"type": "rear"})), &ctx).is_none());
    }

    #[test]
    fn a_kingpin_knuckle_steered_far_keeps_the_arm_that_clears_or_comes_least_near_and_turns_only_as_far_as_is_clear() {
        // The least gap between the C-hub `k` is built with and what its arm carries, steered to
        // `lock` each way, on points 0.1 mm apart and poses a tenth of a degree apart, with no margin.
        fn finely(k: &Knuckle, ctx: &Ctx, lock: f64) -> f64 {
            let st = Steered::of(k, ctx).unwrap();
            let points = chub_points(k, ctx, 0.1, &st);
            let steps = (lock * 10.0).round() as i32;
            let mut least = f64::INFINITY;
            for i in -steps..=steps {
                let pose = st.pose(lock * f64::from(i) / f64::from(steps.max(1)));
                for &p in &points {
                    if st.near(&pose, p) < least {
                        least = least.min(st.gap_at(&pose, p));
                    }
                }
            }
            least
        }
        // At 1/10 with the tie rod behind, the locks and casters issue 97 left short of the C-hub
        // (45° from 5° of caster, 40° from 15°, 35° from 25°). The arm from the scale, or one as
        // long as clears the C-hub with its ball and cup clear of the wheel's rim, turns the whole
        // lock. Where no arm up to twice the scale's clears the C-hub, clear of the rim, with a
        // relief that leaves the camber stud's seat two lines of wall, the knuckle is planned whole
        // (its arm lengthened for it) at a whole lock under it that does ([`limited_lock`]), and
        // warned of (`Some`: that lock). No arm given from 15 to 30 mm turns the lock asked clear with such a relief.
        let ctx = Ctx::defaults();
        let g = gap(&ctx);
        let cases = [
            (45.0, 5.0, None), (45.0, 10.0, None), (45.0, 15.0, None), (45.0, 20.0, Some(42.0)), (45.0, 25.0, Some(36.0)), (45.0, 30.0, Some(26.0)),
            (40.0, 15.0, None), (40.0, 20.0, None), (40.0, 25.0, Some(36.0)), (40.0, 30.0, Some(27.0)),
            (35.0, 25.0, None), (35.0, 30.0, Some(27.0)),
        ];
        for (lock, caster, limited) in cases {
            let values = json!({"pivot": "kingpin", "lock": lock, "caster": caster});
            let k = knuckle(&ctx, values.clone());
            let a = k.arm.unwrap().0;
            assert!(arm_clear_of_wheel(&k, &ctx, g), "{values}: {a} mm meets the rim");
            assert_eq!(k.clear_lock, None, "{values}: {a} mm");
            assert!(k.arm_clears && chub_gap(&k, &ctx, 0.25) >= g - 1e-9, "{values}: {a} {}", chub_gap(&k, &ctx, 0.25));
            assert!(finely(&k, &ctx, k.lock) >= g, "{values} to {}°: {}", k.lock, finely(&k, &ctx, k.lock));
            match limited {
                None => assert!(k.limited.is_none() && k.lock == lock, "{values}: {:?}", k.limited),
                Some(at) => {
                    assert_eq!((k.lock, k.limited), (at, Some((lock, LockLimit::Seat))), "{values}");
                    for i in 0..=30 {
                        let mut given = values.clone();
                        given["arm"] = json!(15.0 + 0.5 * f64::from(i));
                        let other = knuckle(&ctx, given);
                        assert!(other.limited.is_some() || chub_gap(&other, &ctx, 0.5) < g || !arm_clear_of_wheel(&other, &ctx, g), "{values}: {} mm clears both", 15.0 + 0.5 * f64::from(i));
                    }
                }
            }
        }
        // A 60° arm angle at a 45° lock: no arm up to 30 mm clears it with a relief that leaves the
        // top jaw half the plain jaw. It is planned at a lock under it one does, and turns that far
        // clear: its search, each lock's arm searched up to 30 mm, stops on its work going down its
        // ladder, at the bottom rung (5°), and the reply says more may be possible.
        let values = json!({"pivot": "kingpin", "lock": 45, "beta": 60});
        let k = knuckle(&ctx, values.clone());
        assert!(k.arm_clears && k.clear_lock.is_none(), "{:?}", k.arm);
        assert!(matches!(k.limited, Some((45.0, _))) && k.lock == 5.0 && k.limited_budget == Some(Untried::Ladder), "{:?} {} {:?}", k.limited, k.lock, k.limited_budget);
        assert!(k.wings.as_ref().unwrap().times >= JAW_LEAST && chub_gap(&k, &ctx, 0.25) >= g && finely(&k, &ctx, k.lock) >= g);
        // A given arm too short is kept, warned of and turned only as far as it is clear.
        let k = knuckle(&ctx, json!({"pivot": "kingpin", "arm": 10}));
        assert!(k.arm.unwrap().0 == 10.0 && k.arm_from.is_none() && k.clear_lock.is_some());
        // Review case: at 1/12, caster 30° and a 45° lock, a 15.5 mm arm came 0.274 mm near the
        // C-hub at the 25° it was said to clear, on points 0.15 mm apart. With the margin the
        // points and poses leave, the angle it is said to clear is clear between them.
        // (It is now limited to the lock whose relief leaves the camber stud's seat its wall.)
        let small = Ctx { scale: crate::settings::Scale { n: 12.0 }, ..Ctx::defaults() };
        let k = knuckle(&small, json!({"pivot": "kingpin", "caster": 30, "lock": 45, "arm": 15.5}));
        let clear = k.clear_lock.unwrap_or(k.lock);
        assert!(clear < 25.0 && finely(&k, &small, clear) >= gap(&small), "{clear}: {}", finely(&k, &small, clear));
        // And the scale's own, clear through the whole lock with no limit, is so finely.
        let k = knuckle(&ctx, json!({"pivot": "kingpin"}));
        assert!(k.arm_clears && k.clear_lock.is_none() && finely(&k, &ctx, k.lock) >= g, "{}", finely(&k, &ctx, k.lock));
    }

    #[test]
    fn a_kingpin_knuckle_s_arm_from_the_scale_is_as_long_as_keeps_the_tie_rod_clear_of_its_c_hub() {
        // Every scale, the tie rod behind and in front, 10° and 20° of caster: the arm's ball, its
        // stud, the tie rod's cup and the tie rod, swept to either lock, stay the print gap clear
        // of the C-hub's jaws, its spine and its relief on points a quarter millimetre apart; half a
        // millimetre shorter they do not, on points half a millimetre apart; the scale's arm (the
        // steering's) is kept where it is clear. A length given is kept as given.
        let mut lengthened = Vec::new();
        for n in [8.0, 10.0, 12.0, 16.0, 18.0, 24.0, 28.0] {
            for steer in ["behind", "front"] {
                for caster in [10.0, 20.0] {
                    let ctx = Ctx { scale: crate::settings::Scale { n }, ..Ctx::defaults() };
                    let values = json!({"pivot": "kingpin", "steer": steer, "caster": caster});
                    let k = knuckle(&ctx, values.clone());
                    let g = gap(&ctx);
                    let a = k.arm.unwrap().0;
                    let scale_arm = crate::entries::steering::scale_arm(&ctx);
                    assert!(chub_gap(&k, &ctx, 0.25) >= g - 1e-9, "1/{n} {values}: {}", chub_gap(&k, &ctx, 0.25));
                    match k.arm_from {
                        Some(from) => {
                            assert!((from - scale_arm).abs() < 1e-9 && a > from, "1/{n} {values}: {a} from {from}");
                            let mut shorter = values.clone();
                            shorter["arm"] = json!(a - 0.5);
                            let s = knuckle(&ctx, shorter);
                            // Not clear, or meeting the rim, or clear only with its lock limited
                            // (its relief cutting the top jaw or the camber stud's seat too far).
                            assert!(chub_gap(&s, &ctx, 0.5) < g || chub_gap(&s, &ctx, 0.25) < g || !arm_clear_of_wheel(&s, &ctx, g) || s.limited.is_some(), "1/{n} {values}: {} mm clear at {} mm", chub_gap(&s, &ctx, 0.25), a - 0.5);
                            lengthened.push((n, steer, caster, a));
                        }
                        None => assert!((a - scale_arm).abs() < 1e-9, "1/{n} {values}: {a}"),
                    }
                    let mut given = values.clone();
                    given["arm"] = json!(scale_arm);
                    let kept = knuckle(&ctx, given);
                    assert!(kept.arm.unwrap().0 == scale_arm && kept.arm_from.is_none(), "1/{n} {values}");
                }
            }
        }
        // The C-hub relieved on the arm's side, the scale's arm clears it down to 1/12 with the
        // default 10° of caster, either way; at 20° with the tie rod behind, 15.5 mm at 1/10 (15 mm
        // clears it only with a relief that cuts the camber stud's seat too far) and 13 mm from 1/12
        // down.
        // From 1/16 the arm's parts (a ball, its cup and the tie rod as large at 1/28 as at 1/16)
        // meet the C-hub even straight on with the scale's arm (9.5 mm at 1/16, 0.46 mm into it; 5.5
        // at 1/28, 3.26 mm into it): it is lengthened to 10 or 10.5 mm, which the reply gives for the
        // steering.
        let want: Vec<(f64, &str, f64, f64)> = vec![
            (10.0, "behind", 20.0, 15.5),
            (12.0, "behind", 20.0, 13.0),
            (16.0, "behind", 10.0, 10.5),
            (16.0, "behind", 20.0, 13.0),
            (16.0, "front", 10.0, 10.0),
            (18.0, "behind", 10.0, 10.5),
            (18.0, "behind", 20.0, 13.0),
            (18.0, "front", 10.0, 10.5),
            (24.0, "behind", 10.0, 10.5),
            (24.0, "behind", 20.0, 13.0),
            (24.0, "front", 10.0, 10.5),
            (24.0, "front", 20.0, 8.5),
            (28.0, "behind", 10.0, 10.5),
            (28.0, "behind", 20.0, 13.0),
            (28.0, "front", 10.0, 10.5),
            (28.0, "front", 20.0, 8.5),
        ];
        assert_eq!(lengthened, want);
    }
}
