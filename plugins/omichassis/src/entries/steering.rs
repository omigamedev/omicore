//! Steering (plan, section 6.2, `steering`; the visual plan's `steer` card): a bellcrank pair with
//! a drag link, or a rack and pinion, driven from a servo through a printed servo saver, the tie
//! rods made with the ball joint's links, and the knuckles they steer. The steering arms' angle is
//! solved for the Ackermann asked for from the wheelbase and the kingpins' distance, and the reply
//! gives the inside and outside wheels' angles over the steering range and the Ackermann error.
//!
//! The servo saver is one printed part: the hub on the servo's spline (printed, or a bought horn
//! screwed to it) joined to its ring by thin skewed spokes, which bend when a wheel is hit and
//! spare the servo's gears. With bellcranks it is the right bellcrank itself, on the servo's
//! output; with a rack its ring is the pinion. Every part prints flat; the saver upside down, its
//! spline opening upward.

use super::balljoint::{self, build_ball, build_link, Ball};
use super::knuckle::{self, Knuckle};
use super::{declare, deg, extrude, joints_field, mm, note, readme, reference_field, slab, Ctx, Hand, Op};
use crate::ackermann::{self, Drive, Lean, Linkage};
use crate::geometry::{add, cross, milli, round, scale, sub, unit, Axis, V3};
use crate::grain;
use crate::grid::Grid;
use crate::hardware::Size;
use crate::model::{Place, Run};
use crate::outline::{polygon, Piece, P};
use crate::parts::{circle, hull, pilot};
use crate::schema::{choice, flag, num, opt, Entry, Opt, Params, Ty, When};
use crate::servo::{self, Servo, Spline};
use crate::sketch::Plane;
use crate::{Failure, Host};
use serde_json::{json, Value};
use std::f64::consts::PI;

const MECHANISMS: [Opt; 2] = [
    opt("bellcrank", "Bellcranks and drag link").tip("Two bellcranks joined by a drag link, the right one the servo saver on the servo: the tie rods run from them").image("pictures/link-bellcrank.png"),
    opt("rack", "Rack and pinion").tip("A rack sliding across the car in two guides, its pinion the servo saver's ring: the tie rods run from its ends").image("pictures/link-rack.png"),
];

const SERVOS: [Opt; 2] = [opt("standard", "Standard (40 × 20)").tip("A 1/10 car's servo: 25T spline"), opt("micro", "Micro (9 g, SG90 class)").tip("Small models: 21T spline")];

const HORNS: [Opt; 2] = [
    opt("printed", "Printed spline").tip("The saver's hub has the servo's spline: calibrate it with a test print"),
    opt("bought", "Bought horn").tip("The servo's own horn screws to the saver's hub with two screws: no spline to print"),
];

const SPLINES: [Opt; 7] = [
    opt("auto", "The servo's usual"),
    opt("15t", "15T Ø4.0 (feather)"),
    opt("21t", "21T Ø5.0"),
    opt("25t-micro", "25T Ø5.0 (micro)"),
    opt("23t", "23T (JR, KO, Airtronics)"),
    opt("24t", "24T Ø5.76 (Hitec)"),
    opt("25t", "25T Ø6.0 (Futaba)"),
];

pub fn entry() -> Entry {
    let printed = || When::NoneOf("horn", &["bought"]);
    let mut f = vec![
        choice("mechanism", "Linkage", "bellcrank", &MECHANISMS).help("What the servo drives the tie rods through: a bellcrank pair with a drag link, or a rack and pinion").link(readme::STEERING).section("Steering"),
        num("wheelbase", "Wheelbase L (mm, 0 = from the scale)", 0.0, 0.0, 600.0).help("From the front axle to the rear axle, in mm. 0: 260 at 1/10").link(readme::ACKERMANN),
        num("kingpins", "Kingpin distance w (mm, 0 = from the scale)", 0.0, 0.0, 400.0)
            .help("From one steering axis to the other, across the car, in mm: the track at the kingpins, not the wheels'. 0: 160 at 1/10, and at least what the linkage needs: nine steering arms and 12 mm, and for a rack its rail's room past the travel")
            .link(readme::ACKERMANN),
        num("ackermann", "Ackermann (%)", 100.0, -50.0, 150.0).help("How far the inside wheel turns past the outside one: 100 is Ackermann's, every wheel round one centre; 0 parallel; below 0 anti-Ackermann, for racing").link(readme::ACKERMANN),
        num("lock", "Lock (°)", 30.0, 10.0, 45.0).help("How far the inside wheel steers at full lock, degrees: the range the arms are solved over and the reply's table runs to"),
        num("arm", "Steering arm (mm, 0 = from the scale)", 0.0, 0.0, 50.0).help("From the kingpin to the tie rod's ball, in mm: the knuckles' arms and the bellcranks' output arms. 0: 15 at 1/10, and with bellcranks long enough to put the servo saver's ball seats past its spokes, 12 on a standard servo's 25T spline").link(readme::STEERING),
        always(knuckle::entry().field("steer").expect("the knuckle's tie rod").clone()),
        choice("servo", "Servo", "standard", &SERVOS).help("The servo the saver goes on, from its makers' drawings").link(readme::SAVER).section("Servo saver"),
        choice("horn", "Saver on the servo", "printed", &HORNS).help("How the saver holds the servo's output: a printed spline, or the servo's own horn screwed to it").link(readme::SAVER),
        choice("spline", "Spline", "auto", &SPLINES).help("The output spline the saver fits: Futaba 25T, Hitec 24T, JR 23T. The servo's usual: 21T on a micro, 25T on a standard").when(printed()),
        num("spline_fit", "Spline calibration (mm)", 0.1, -0.2, 0.6)
            .help("Added to the spline's diameter, in mm, on top of the printer's hole compensation: print the saver, try it, and raise this if it is too tight. A printed spline under 6 mm is marginal on a 0.4 mm nozzle")
            .when(printed()),
        num("horn_radius", "Horn's holes (mm from its axis)", 10.5, 3.0, 30.0).help("How far from the output's axis two holes of your servo's horn are, in mm: the saver's screws go there. Hitec's arms have holes at 7.5, 10.5 and 13.5").when(When::Is("horn", "bought")),
    ];
    let joint = balljoint::entry();
    f.push(always(joint.field("rod").expect("the ball joint's rod").clone()).titled("Tie rods and drag link").section("Links"));
    for key in ["ball", "diameter", "bought_ball"] {
        f.push(joint.field(key).expect("the ball joint's field").clone());
    }
    let k = knuckle::entry();
    f.push(flag("knuckles", "Build the knuckles too", true).help("Makes the two front knuckles (ball-joint uprights) with the solved steering arms, so the linkage steers them. Clear it to make the linkage alone for knuckles of your own").link(readme::KNUCKLES).section("Knuckles"));
    for key in ["caster", "kpi", "axle", "hex", "wheel"] {
        let field = k.field(key).expect("the knuckle's field").clone();
        // The wheel sets where the linkage is with the knuckles or without them.
        f.push(if key == "wheel" {
            always(field).help("The tire's outside diameter, in mm: the knuckles' scrub radius and trail are measured at the ground, and without knuckles it sets the linkage's height, the balls 8 mm over the hub. 0: 85 at 1/10")
        } else {
            balljoint::with_when(field, When::NotOff("knuckles"))
        });
    }
    f.push(crate::grid::grid_field().link(readme::STEERING).section("Mounting"));
    f.push(reference_field("Adds the servo, and any bought balls and rods, as bodies of their own: references, not printed").section("Options"));
    f.push(joints_field("Joints: the servo steers the wheels", "Revolute joints for the saver, the bellcranks and the knuckles, a slider for a rack, and ball joints at every tie rod's end, so driving the saver steers both wheels"));
    declare("steering", "Steering linkage", "Steering", f)
}

/// Another entry's field, shown whatever this form's other fields say.
fn always(mut field: crate::schema::Field) -> crate::schema::Field {
    field.when = None;
    field
}

/// The printed servo saver: a hub on the servo's output, a ring, and skewed spokes between that
/// bend when a wheel is hit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Saver {
    pub hub: f64,
    pub inner: f64,
    pub outer: f64,
    pub spokes: u32,
    pub spoke: f64,
    pub skew: f64,
    pub thickness: f64,
    /// The printed spline and its bore's opening, or a bought horn's holes' radius.
    pub spline: Option<(Spline, f64)>,
    pub horn: Option<f64>,
    pub depth: f64,
}

impl Saver {
    /// The pockets between the spokes, seen from above: each between two spokes, from the hub to
    /// the ring. A spoke runs from the hub at its angle to the ring `skew` further round, `spoke`
    /// thick square to its line all along: its sides are its line moved half that either way, to
    /// where they meet the hub and the ring.
    pub fn pockets(&self) -> Vec<Piece> {
        let n = self.spokes;
        let step = 2.0 * PI / f64::from(n);
        (0..n)
            .flat_map(|k| {
                let a = step * f64::from(k);
                let (h0, r0) = self.spoke_side(a, 1.0);
                let (h1, r1) = self.spoke_side(a + step, -1.0);
                vec![
                    Piece::Line(vec![h0, r0]),
                    Piece::Arc { c: [0.0, 0.0], a: r0, b: r1 },
                    Piece::Line(vec![r1, h1]),
                    Piece::Arc { c: [0.0, 0.0], a: h0, b: h1 },
                ]
            })
            .collect()
    }

    /// The radius the pockets' inner arcs are drawn at: the hub's, or, where a spoke is so skewed
    /// that the side of it away from the axis passes the hub's circle by (a 25T spline's hub, 5.4
    /// mm round, its side's line 5.59 mm from the axis at its nearest), 0.05 mm inside where that
    /// side passes, so both sides meet the arc. (Drawn to the hub's circle, the side's end was off
    /// the arc, and the sketch, closed on it, tilted the side 1.5°: the spoke tapered to 0.71 mm.)
    pub fn root(&self) -> f64 {
        let (o, d) = self.side_line(0.0, -1.0);
        let nearest = (o[0] * d[1] - o[1] * d[0]).abs();
        self.hub.max(nearest + 0.05)
    }

    /// One side of the spoke leaving the hub at angle `a`: a point on it and its way, from the
    /// hub towards the ring, the side round from the spoke's line (`side` 1) or back (-1), half the
    /// spoke's thickness off it.
    fn side_line(&self, a: f64, side: f64) -> ([f64; 2], [f64; 2]) {
        let p = [self.hub * a.cos(), self.hub * a.sin()];
        let q = [self.inner * (a + self.skew).cos(), self.inner * (a + self.skew).sin()];
        let len = (q[0] - p[0]).hypot(q[1] - p[1]);
        let d = [(q[0] - p[0]) / len, (q[1] - p[1]) / len];
        // Square to the line, round the hub's way.
        let off = [-d[1] * side * self.spoke / 2.0, d[0] * side * self.spoke / 2.0];
        ([p[0] + off[0], p[1] + off[1]], d)
    }

    /// Where one side of the spoke leaving the hub at angle `a` meets the pockets' inner arc
    /// ([`Saver::root`]) and the ring: the side round from it (`side` 1) or back (-1), half the
    /// spoke's thickness off its line.
    pub fn spoke_side(&self, a: f64, side: f64) -> ([f64; 2], [f64; 2]) {
        let (o, d) = self.side_line(a, side);
        let len = (self.inner * (a + self.skew).cos() - self.hub * a.cos()).hypot(self.inner * (a + self.skew).sin() - self.hub * a.sin());
        // Along the side from o, the point at radius r nearest `near`.
        let meet = |r: f64, near: f64| {
            let b = o[0] * d[0] + o[1] * d[1];
            let c = o[0] * o[0] + o[1] * o[1] - r * r;
            let root = (b * b - c).max(0.0).sqrt();
            let t = [-b - root, -b + root].into_iter().min_by(|x, y| (x - near).abs().total_cmp(&(y - near).abs())).unwrap_or(near);
            [o[0] + d[0] * t, o[1] + d[1] * t]
        };
        (meet(self.root(), 0.0), meet(self.inner, len))
    }
}

/// The saver the form asks for, on `servo`.
pub fn saver_of(p: &Params, ctx: &Ctx, servo: &Servo) -> Result<Saver, Failure> {
    let pr = &ctx.printer;
    let (spline, horn) = if p.choice("horn") == "bought" {
        (None, Some(p.num("horn_radius")))
    } else {
        let s = match p.choice("spline") {
            "auto" => servo::spline(servo.spline),
            key => servo::spline(key),
        }
        .ok_or_else(|| Failure::Input("spline", "is not a spline the saver knows".into()))?;
        (Some((s, s.diameter + pr.hole_comp + p.num("spline_fit"))), None)
    };
    let hub = match (spline, horn) {
        (Some((s, _)), _) => s.diameter / 2.0 + 2.4,
        (_, Some(r)) => r + 2.5,
        _ => 5.0,
    };
    // Two lines square to their length all along: the thinnest that prints, so the saver gives
    // as readily as a printed spoke can. (Three lines measured round the hub, as they were, left a
    // spoke as skewed as these 0.3 mm thick at its root on a spline, 0.09 on a horn's larger hub.)
    let spoke = pr.min_wall();
    let inner = hub + 4.0;
    Ok(Saver { hub, inner, outer: inner + 2.4, spokes: 3, spoke, skew: 40f64.to_radians(), thickness: ctx.layers(5.0), spline, horn, depth: 3.5 })
}

/// The linkage worked out: the solved arms, the range, where everything goes.
pub struct Plan {
    pub rack: bool,
    pub kingpins: f64,
    pub wheelbase: f64,
    pub target: f64,
    pub lock: f64,
    pub arm: f64,
    pub behind: bool,
    pub linkage: Linkage,
    pub range: Vec<ackermann::Point>,
    /// The input at full lock each way: the bellcranks' turn (degrees) or the rack's travel (mm).
    pub throw: f64,
    pub servo: Servo,
    pub saver: Saver,
    pub ball: Ball,
    pub knuckle: Option<Knuckle>,
    pub grid: Option<Grid>,
}

/// The wall round a ball seat's pilot, on the saver's and the bellcranks' arms.
const SEAT_WALL: f64 = 1.6;

/// The inner balls' half spacing: three and a half arms in from the kingpins, so the tie rods are
/// about three arms long.
fn half_of(kingpins: f64, arm: f64) -> f64 {
    kingpins / 2.0 - 3.5 * arm
}

/// The kingpin distance that puts the inner balls `half` from the middle.
fn kingpins_for(half: f64, arm: f64) -> f64 {
    2.0 * (half + 3.5 * arm)
}

/// The shortest arm a bellcrank takes: the saver is the right bellcrank, and its arms' ball seats
/// stand past its spokes, on its arms, their pilots walled, so the spokes bend between the servo
/// and the linkage. Arms from the scale reach that far.
fn bellcrank_least(saver: &Saver, ball: &Ball, ctx: &Ctx) -> f64 {
    saver.inner + pilot(ball.thread(), ctx.printer.hole_comp) / 2.0 + SEAT_WALL
}

/// `least`, rounded up to the step a size from the scale is rounded to.
fn up_to(least: f64, step: f64) -> f64 {
    (least / step - 1e-9).ceil() * step
}

pub fn plan(p: &Params, ctx: &Ctx) -> Result<Plan, Failure> {
    let rack = p.choice("mechanism") == "rack";
    let wheelbase = super::sized(p.num("wheelbase"), 260.0, 60.0, 1.0, ctx.scale);
    let servo = servo::servo(p.choice("servo")).ok_or_else(|| Failure::Input("servo", "is not a servo the saver knows".into()))?;
    let saver = saver_of(p, ctx, &servo)?;
    let ball = balljoint::ball_of(p, ctx)?;
    let least = bellcrank_least(&saver, &ball, ctx);
    // Arms from the scale: the scale's, and on the bellcranks no shorter than their saver takes
    // (12 mm on a standard servo's 25T spline, from 1/16 down), which the reply asks the knuckles
    // to be given ([`lengthened_note`]).
    let arm = super::sized(p.num("arm"), 15.0, if rack { 5.0 } else { up_to(least.max(5.0), 0.5) }, 0.5, ctx.scale);
    // The bellcranks (or the rack's balls) an arm and 6 mm from the middle, or more: kingpins from
    // the scale are as far apart as that needs.
    let least_kingpins = kingpins_for(arm + 6.0, arm);
    let mut kingpins = super::sized(p.num("kingpins"), 160.0, up_to(least_kingpins.max(40.0), 1.0), 1.0, ctx.scale);
    let (target, lock) = (p.num("ackermann"), p.num("lock"));
    let behind = p.choice("steer") != "front";
    // The knuckles' arms' balls stand up their knuckles, which caster and KPI lean with their
    // steering axes: the linkage is solved for the balls where they are. Knuckles of your own are
    // taken as upright.
    let lean = if p.flag("knuckles") { Lean::of(Axis { caster: p.num("caster"), kpi: p.num("kpi") }, knuckle::ARM_HEIGHT / 2.0 + ball.rise()) } else { Lean::UPRIGHT };
    let steps = (lock / 5.0).round().max(2.0) as u32;
    let mut widened = 0;
    let (linkage, range, full) = loop {
        let half = half_of(kingpins, arm);
        if half < arm + 6.0 - 1e-9 {
            return Err(Failure::Input("kingpins", format!("is {} mm: with {} mm arms the linkage needs {} mm or more between the kingpins", mm(kingpins), mm(arm), mm(least_kingpins))));
        }
        let drive = if rack { Drive::Rack { half } } else { Drive::Bellcranks { half, arm } };
        let start = Linkage { kingpins, wheelbase, arm, beta: 20.0, behind, drive, lean };
        let linkage = start
            .solved(target, lock)
            .ok_or_else(|| Failure::Input("lock", format!("is {}°, and no steering arm angle reaches it with {} mm arms: a smaller lock, or a lower Ackermann", deg(lock), mm(arm))))?;
        let range = linkage.range(lock, steps).ok_or_else(|| Failure::Input("lock", "is out of the linkage's reach".into()))?;
        let full = range.last().map_or(0.0, |pt| pt.input.abs());
        // A rack's rail holds past its travel between the groove's ends: kingpins from the scale
        // are as far apart as that needs too, the linkage solved again for them.
        let need = kingpins_for(super::steering_rack::least_half(full), arm);
        if rack && p.num("kingpins") <= 0.0 && kingpins < need - 1e-9 && widened < 8 {
            kingpins = up_to(need, 1.0);
            widened += 1;
            continue;
        }
        break (linkage, range, full);
    };
    let throw = if rack { full } else { full.to_degrees() };
    // The servo turns the saver: a bellcrank turns with it, a rack moves the pinion's radius per radian.
    let servo_turn = if rack { (full / pinion_of(&saver).1).to_degrees() } else { throw };
    if servo_turn > 60.0 {
        return Err(Failure::Input("arm", format!("needs the servo to turn {}° each way to reach the lock, and servos turn about 45°: shorter steering arms, or a smaller lock", deg(servo_turn))));
    }
    if !rack && arm < least - 1e-9 {
        let what = if saver.horn.is_some() { "screwed to a bought horn" } else { "on its spline" };
        return Err(Failure::Input("arm", format!("puts the bellcranks' balls {} mm from the servo saver's axis, inside its spokes: the saver {what} takes them {} mm out or more: longer steering arms, or the rack", mm(arm), mm(least))));
    }
    let knuckle = if p.flag("knuckles") { Some(knuckle_of(p, ctx, &linkage, lock, false)?) } else { None };
    Ok(Plan { rack, kingpins, wheelbase, target, lock, arm, behind, linkage, range, throw, servo, saver, ball, knuckle, grid: Grid::of(p.choice("grid"), ctx.scale) })
}

/// The knuckle for the linkage's arm, as the knuckle's form would make it.
pub(super) fn knuckle_of(p: &Params, ctx: &Ctx, l: &Linkage, lock: f64, right: bool) -> Result<Knuckle, Failure> {
    let values = json!({
        "type": "front", "pivot": "balls", "side": if right { "right" } else { "left" },
        "caster": p.num("caster"), "kpi": p.num("kpi"), "lock": (lock + 10.0).min(45.0),
        "arm": l.arm, "beta": l.beta.clamp(-30.0, 60.0), "steer": if l.behind { "behind" } else { "front" },
        "axle": p.choice("axle"), "hex": p.choice("hex"), "wheel": p.num("wheel"),
        "ball": p.choice("ball"), "diameter": p.num("diameter"), "bought_ball": p.choice("bought_ball"),
    });
    let e = knuckle::entry();
    let q = Params::check(&e, &values)?;
    knuckle::plan(&q, ctx)
}

/// A printed pinion's module, teeth and pitch radius round a saver's ring: module 1, enough teeth
/// for the flexure inside its root circle.
pub fn pinion_of(s: &Saver) -> (f64, f64) {
    let module = 1.0;
    let teeth = (2.0 * (s.outer + 1.25 * module) / module).ceil().max(16.0);
    (teeth, teeth * module / 2.0)
}

/// The links' plan: a ball joint link `length` between ball centres, as the ball joint's form
/// would make it, labelled `label`.
pub(super) fn link_plan(p: &Params, ctx: &Ctx, length: f64, label: &str) -> Result<balljoint::Plan, Failure> {
    let values = json!({"kind": "link", "ball": p.choice("ball"), "diameter": p.num("diameter"), "bought_ball": p.choice("bought_ball"), "cup": "snap", "seat": "snug", "length": round(length), "rod": p.choice("rod")});
    let e = balljoint::entry();
    // The kingpins' distance and the arms set the links' lengths: a link the ball joint would refuse
    // is refused under the kingpins, the steering form's own field.
    let what = label.to_lowercase();
    if let Some(Ty::Num { max, .. }) = e.field("length").map(|f| &f.ty) {
        if length > *max {
            return Err(Failure::Input("kingpins", format!("leaves the {what} {} mm long, longer than the {} mm a link can be: closer kingpins, or longer steering arms", mm(length), mm(*max))));
        }
    }
    let to_kingpins = |f: Failure| match f {
        Failure::Input(_, why) => Failure::Input("kingpins", format!("leaves the {what} {} mm long, and it {why}", mm(length))),
        other => other,
    };
    let q = Params::check(&e, &values).map_err(to_kingpins)?;
    let mut plan = balljoint::plan(&q, ctx).map_err(to_kingpins)?;
    plan.label = label.to_string();
    Ok(plan)
}

/// Where a link's cups go so that its balls' centres are on `a` and `b`, the cups opening down onto
/// studs that stand up.
pub(super) fn link_between(a: V3, b: V3, centre: f64) -> Place {
    let x = unit(sub(b, a));
    let up = [0.0, 0.0, 1.0];
    let z = scale(unit(sub(up, scale(x, crate::geometry::dot(up, x)))), -1.0);
    let y = cross(z, x);
    Place { x, y, z, at: sub(a, scale(z, centre)) }
}

/// The servo, as a body of its own: its case, ears and output. Its output's axis on the origin's,
/// its case's base at z = 0. Returns its index.
pub(super) fn build_servo(run: &mut Run, s: &Servo) -> Result<usize, Failure> {
    let (index, name) = run.part(&servo_stem(s))?;
    let [l, w] = s.body;
    let x0 = -s.output[0] - l / 2.0;
    run.feature("solid.cylinder", json!({"diameter": round(0.45 * w), "height": round(s.output[1] - s.height), "base": [0.0, 0.0, round(s.height)], "axis": "Z", "operation": "new", "name": format!("{name} output"), "body_name": name}))?;
    let case = polygon(&[[x0, -w / 2.0], [x0 + l, -w / 2.0], [x0 + l, w / 2.0], [x0, w / 2.0]]);
    extrude(run, &name, "case", Hand::DRAWN, Plane::Across(0.0), &[case], 0.0, s.height, Op::Join, json!({}))?;
    let ears = polygon(&[[-s.output[0] - s.ear_span / 2.0, -w / 2.0], [-s.output[0] + s.ear_span / 2.0, -w / 2.0], [-s.output[0] + s.ear_span / 2.0, w / 2.0], [-s.output[0] - s.ear_span / 2.0, w / 2.0]]);
    extrude(run, &name, "ears", Hand::DRAWN, Plane::Across(s.ear_height), &[ears], 0.0, s.ear_thickness, Op::Join, json!({}))?;
    Ok(index)
}

pub(super) fn servo_stem(s: &Servo) -> String {
    format!("{} servo (reference)", if s.key == "micro" { "Micro" } else { "Standard" })
}

pub(super) fn saver_stem(s: &Saver, rack: bool) -> String {
    let what = if rack { "Servo saver pinion" } else { "Servo saver" };
    match s.spline {
        Some((spline, _)) => format!("{what} {}", spline.key.to_uppercase()),
        None => format!("{what} horn"),
    }
}

/// Builds the servo saver as it prints, upside down: its top (as used) on the bed, its spline
/// opening up. `arms`: the bellcrank's arms' ball seats (x along it, as used), or a pinion's teeth
/// for a rack. Returns its index.
pub(super) fn build_saver(run: &mut Run, ctx: &Ctx, s: &Saver, arms: &[f64], pinion: Option<(f64, f64)>, ball: &Ball, stem: &str) -> Result<usize, Failure> {
    let pr = &ctx.printer;
    let (index, name) = run.part(stem)?;
    let hand = Hand::DRAWN;
    let t = s.thickness;
    match pinion {
        None => slab(run, &name, "ring", hand, &|i: f64| vec![circle([0.0, 0.0], s.outer - i)], t, ctx.bed_chamfer(), Op::New)?,
        Some((teeth, _)) => {
            let gear = crate::gear::SpurGear { teeth: teeth as u32, module: 1.0, pressure_angle: 20.0, helix_angle: 0.0, backlash: crate::bore::print_backlash(1.0), flank_points: 5, mods: Default::default() };
            let points = gear.profile().map_err(|(_, why)| Failure::Input("servo", format!("leaves a pinion that cannot be drawn: {why}")))?;
            extrude(run, &name, "pinion", hand, Plane::Across(0.0), &[polygon(&points)], 0.0, t, Op::New, json!({}))?;
        }
    }
    if !arms.is_empty() {
        // Arms from the ring out to the ball seats, as used: printed upside down, so y turns over.
        let bar = |i: f64| {
            let mut o = Vec::new();
            for &x in arms {
                o.extend(hull(&[[x.signum() * (s.outer - 1.0), 0.0], [x, 0.0]], 4.0 - i));
            }
            o
        };
        slab(run, &name, "arms", hand, &bar, t, ctx.bed_chamfer(), Op::Join)?;
        let seat = pilot(ball.thread(), pr.hole_comp);
        extrude(run, &name, "seats", hand, Plane::Across(-0.5), &arms.iter().map(|&x| circle([x, 0.0], seat / 2.0)).collect::<Vec<_>>(), 0.0, t + 1.0, Op::Cut, json!({}))?;
    }
    // The spokes: everything between the hub and the ring but them, cut through.
    extrude(run, &name, "spokes", hand, Plane::Across(-0.5), &s.pockets(), 0.0, t + 1.0, Op::Cut, json!({}))?;
    // The hub's hold on the servo: the spline, opening up as printed, or a bought horn's screws.
    let screw = ctx.hole(2.4);
    let mut holes = vec![circle([0.0, 0.0], screw / 2.0)];
    match (s.spline, s.horn) {
        (Some((spline, bore)), _) => {
            extrude(run, &name, "spline", hand, Plane::Across(t - s.depth), &[polygon(&spline.bore(bore - spline.diameter))], 0.0, s.depth + 0.5, Op::Cut, json!({}))?;
        }
        (_, Some(r)) => {
            let hole = ctx.hole(Size::M2.clearance(crate::hardware::Clearance::Medium));
            holes.extend([circle([r, 0.0], hole / 2.0), circle([-r, 0.0], hole / 2.0)]);
        }
        _ => {}
    }
    extrude(run, &name, "screw holes", hand, Plane::Across(-0.5), &holes, 0.0, t + 1.0, Op::Cut, json!({}))?;
    // On the hub's flat, as printed, between its screw's mouth and the pockets.
    let r = (screw / 2.0 + ctx.bed_chamfer() + s.hub - ctx.bed_chamfer()) / 2.0;
    let r = if s.horn.is_some() { s.hub - 1.2 } else { r };
    run.print_face([0.0, round(r), 0.0])?;
    // Flat: the spokes and the arms bend in the layers, and the torque goes from the spline to the
    // spokes within the same layers, so nothing twists across them.
    run.layers(ctx.grain("flat, upside down").load(grain::bend("the spokes and the arms", grain::X)).load(grain::hoop("the hub round the spline", grain::Z)).load(grain::thread("the ball seats' pilots", grain::Z)));
    Ok(index)
}

/// Builds the left bellcrank as it prints and is used: its pivot's bore at the origin, its arms'
/// ball seats along X. Returns its index.
fn build_bellcrank(run: &mut Run, ctx: &Ctx, arms: &[f64], ball: &Ball, thickness: f64, stem: &str) -> Result<usize, Failure> {
    let pr = &ctx.printer;
    let (index, name) = run.part(stem)?;
    let hand = Hand::DRAWN;
    let mut centres: Vec<P> = arms.iter().map(|&x| [x, 0.0]).collect();
    centres.push([0.0, 0.0]);
    let bore = ctx.hole(3.0 + pr.fit_sliding);
    let seat = pilot(ball.thread(), pr.hole_comp);
    let outline = |i: f64| {
        let mut o = hull(&centres, 4.0 - i);
        o.push(circle([0.0, 0.0], bore / 2.0 + i));
        o.extend(arms.iter().map(|&x| circle([x, 0.0], seat / 2.0 + i)));
        o
    };
    slab(run, &name, "bar", hand, &outline, thickness, ctx.bed_chamfer(), Op::New)?;
    let x = arms.iter().copied().fold(0.0f64, |m, v| if v.abs() > m.abs() { v } else { m }) / 2.0;
    run.print_face([round(x), 0.0, 0.0])?;
    run.layers(ctx.grain("flat").load(grain::bend("the arms", grain::X)).load(grain::hoop("the pivot's bore", grain::Z)).load(grain::thread("the ball seats' pilots", grain::Z)));
    Ok(index)
}

/// The radius of a bellcrank post's boss, round the pivot screw's M3 pilot.
pub(super) const POST_BOSS: f64 = 4.5;

/// How far a bellcrank post's grid holes stand either side of its boss's axis, on the grid's
/// points: one pitch, or as many more as keep each hole (`hole` as drawn) two lines of wall
/// (`wall`) clear of the boss, which a fine grid's first points would put it over (1/14 and
/// smaller on the Omi grid).
pub(super) fn post_holes(grid: &Grid, hole: f64, wall: f64) -> f64 {
    let least = POST_BOSS + wall + hole / 2.0;
    round((least / grid.pitch - 1e-9).ceil().max(1.0) * grid.pitch)
}

/// Builds a bellcrank's post: a base with the grid's holes either side and a boss with the pivot
/// screw's pilot. Returns its index.
pub(super) fn build_post(run: &mut Run, ctx: &Ctx, grid: Option<Grid>, boss: f64, stem: &str) -> Result<usize, Failure> {
    let pr = &ctx.printer;
    let (index, name) = run.part(stem)?;
    let hand = Hand::DRAWN;
    let hole = grid.map_or(0.0, |g| g.drawn(pr.hole_comp));
    let out = grid.map_or(10.0, |g| post_holes(&g, hole, pr.min_wall()));
    let holes: Vec<P> = if grid.is_some() { vec![[-out, 0.0], [out, 0.0]] } else { Vec::new() };
    let base = |i: f64| {
        let mut o = hull(&[[-out, 0.0], [out, 0.0]], (hole / 2.0 + 2.5).max(5.5) - i);
        o.extend(holes.iter().map(|&c| circle(c, hole / 2.0 + i)));
        o
    };
    slab(run, &name, "base", hand, &base, 3.0, ctx.bed_chamfer(), Op::New)?;
    extrude(run, &name, "boss", hand, Plane::Across(3.0), &[circle([0.0, 0.0], POST_BOSS)], 0.0, boss, Op::Join, json!({}))?;
    let seat = pilot(Size::M3, pr.hole_comp);
    extrude(run, &name, "pivot pilot", hand, Plane::Across(-0.5), &[circle([0.0, 0.0], seat / 2.0)], 0.0, 3.0 + boss + 1.0, Op::Cut, json!({}))?;
    run.print_face([round(out / 2.0), 0.0, 0.0])?;
    // The drag link pulls the bellcrank sideways, bending the boss off its base: the pivot screw
    // runs down its whole length into the base.
    run.layers(ctx.grain("standing on its base").load(grain::bend("the boss", grain::Z).steel("the M3 pivot screw down its whole length")).load(grain::thread("the pivot screw's pilot", grain::Z)));
    Ok(index)
}

pub fn build(host: &mut dyn Host, p: &Params, ctx: &Ctx) -> Result<Value, Failure> {
    let plan = plan(p, ctx)?;
    if plan.rack {
        return super::steering_rack::build(host, p, ctx, &plan);
    }
    build_bellcranks(host, p, ctx, &plan)
}

/// The linkage's numbers for the reply.
pub fn describe(out: &mut Value, plan: &Plan) {
    let l = &plan.linkage;
    let worst = plan.range.iter().map(|pt| pt.error.abs()).fold(0.0, f64::max);
    let lock = plan.range.last().copied();
    out["ackermann"] = json!({
        "target_pct": plan.target,
        "wheelbase_mm": round(plan.wheelbase),
        "kingpins_mm": round(plan.kingpins),
        "arm_angle_deg": (l.beta * 100.0).round() / 100.0,
        "textbook_angle_deg": deg((plan.kingpins / (2.0 * plan.wheelbase)).atan().to_degrees()),
        "range": plan.range.iter().map(|pt| json!({
            "inside_deg": deg(pt.inner),
            "outside_deg": deg(pt.outer),
            "ideal_outside_deg": deg(pt.ideal),
            "ackermann_pct": deg(pt.percent),
            "error_deg": (pt.error * 100.0).round() / 100.0 + 0.0,
        })).collect::<Vec<_>>(),
        "worst_error_deg": (worst * 100.0).round() / 100.0,
        "turning_radius_mm": lock.map(|pt| round(ackermann::turning_radius(pt.inner.to_radians(), plan.kingpins, plan.wheelbase).round())),
    });
    // The arm as drawn, and its ball where the knuckle puts it, from the point of the steering axis
    // it turns about: what the table is solved for.
    let (ball_arm, ball_angle) = l.ball_arm();
    out["steering_arm"] = json!({"length_mm": round(plan.arm), "angle_deg": (l.beta * 100.0).round() / 100.0, "tie_rod": if plan.behind { "behind the axle" } else { "in front" }, "ball": {"length_mm": milli(ball_arm), "angle_deg": (ball_angle * 100.0).round() / 100.0}});
}

/// The bellcrank linkage, built: the servo and its saver (the right bellcrank), the left bellcrank
/// on its post, the drag link, the tie rods and the knuckles.
fn build_bellcranks(host: &mut dyn Host, p: &Params, ctx: &Ctx, plan: &Plan) -> Result<Value, Failure> {
    let pr = &ctx.printer;
    let show = p.flag("reference") && !ctx.preview;
    let joints = p.flag("joints") && !ctx.preview;
    let l = &plan.linkage;
    let (half, a) = match l.drive {
        Drive::Bellcranks { half, arm } => (half, arm),
        _ => unreachable!("a bellcrank linkage"),
    };
    let ball = plan.ball;
    let rise = ball.rise();
    // The knuckles, left and right, where the linkage has their kingpins.
    let knuckles: Option<(Knuckle, Knuckle)> = match &plan.knuckle {
        Some(k) => Some((k.clone(), knuckle_of(p, ctx, l, plan.lock, true)?)),
        None => None,
    };
    let places = |k: &Knuckle, y: f64| k.to_car().then(&Place::shift([0.0, y, 0.0]));
    // The steering arms' balls in the car: the knuckles' own, or the linkage's at hub height.
    let (arm_l, arm_r) = match &knuckles {
        Some((kl, kr)) => {
            let at = |k: &Knuckle, y: f64| places(k, y).point(k.hand().point(add(k.arm_seat().expect("a front knuckle's arm"), [0.0, rise, 0.0])));
            (at(kl, plan.kingpins / 2.0), at(kr, -plan.kingpins / 2.0))
        }
        None => {
            let (bl, br) = l.arm_balls();
            let z = super::sized(p.num("wheel"), 85.0, 20.0, 1.0, ctx.scale) / 2.0 + 8.0;
            ([bl[0], bl[1], z], [br[0], br[1], z])
        }
    };
    let z_ball = (arm_l[2] + arm_r[2]) / 2.0;
    let x_t = (arm_l[0] + arm_r[0]) / 2.0;
    // The bellcranks: pivots on the axle's side of the tie rods, the output arm pointing at them,
    // the drag link's arm the other way, as long.
    let e = if plan.behind { 1.0 } else { -1.0 };
    let pivot_x = x_t + e * a;
    let (pl, pr_) = ([pivot_x, half], [pivot_x, -half]);
    let out_arm = -e * a;
    let in_arm = e * a;
    let arms = [out_arm, in_arm];
    let thickness = ctx.layers(5.0);
    let top = z_ball - rise;
    // The tie rods: from the bellcranks' output balls to the arms' balls.
    let out_l = [pl[0] + out_arm, pl[1], z_ball];
    let out_r = [pr_[0] + out_arm, pr_[1], z_ball];
    let in_l = [pl[0] + in_arm, pl[1], z_ball];
    let in_r = [pr_[0] + in_arm, pr_[1], z_ball];
    let tie = (crate::geometry::norm(sub(arm_l, out_l)) + crate::geometry::norm(sub(arm_r, out_r))) / 2.0;
    let tie_plan = link_plan(p, ctx, tie, "Tie rod")?;
    let drag_plan = link_plan(p, ctx, 2.0 * half, "Drag link")?;
    // The tie rods' cups take the arms' studs as caster and KPI tilt them, every way to the lock.
    let tilt = match &knuckles {
        Some(k) => {
            let output = |input: f64, right: bool| {
                let (pivot, ball) = if right { (pr_, out_r) } else { (pl, out_l) };
                let pivot = [pivot[0], pivot[1], z_ball];
                add(pivot, crate::geometry::rotate(sub(ball, pivot), [0.0, 0.0, 1.0], input))
            };
            Some(check_tilt(p, ctx, plan, k, &tie_plan, &output)?)
        }
        None => None,
    };
    // The stems.
    let saver_name = saver_stem(&plan.saver, false);
    let mut stems = vec![saver_name.clone(), "Bellcrank".to_string(), "Bellcrank post".to_string(), servo_stem(&plan.servo), balljoint::stud_stem(&ball)];
    stems.extend(balljoint::link_stems(&tie_plan, false));
    stems.extend(balljoint::link_stems(&drag_plan, false));
    if let Some((kl, kr)) = &knuckles {
        stems.extend(knuckle::stems(kl));
        stems.extend(knuckle::stems(kr));
    }
    stems.sort();
    stems.dedup();
    let mut run = ctx.start(host, &stems)?;
    let mut out = json!({"mechanism": "bellcrank", "settings": ctx.describe()});
    // The servo under the saver, its output up into the saver's spline.
    let servo = if show {
        let s = build_servo(&mut run, &plan.servo)?;
        let base = top - thickness + plan.saver.depth - plan.servo.output[1];
        run.place(s, Place::shift([round(pr_[0]), round(pr_[1]), round(base)]));
        Some(s)
    } else {
        None
    };
    // The saver: the right bellcrank, upside down as it prints, its top as used at `top`.
    let saver = build_saver(&mut run, ctx, &plan.saver, &arms, None, &ball, &saver_name)?;
    run.place(saver, Place::about_x(PI).then(&Place::shift([round(pr_[0]), round(pr_[1]), round(top)])));
    let bell = build_bellcrank(&mut run, ctx, &arms, &ball, thickness, "Bellcrank")?;
    run.place(bell, Place::shift([round(pl[0]), round(pl[1]), round(top - thickness)]));
    let boss = 8.0;
    let post = build_post(&mut run, ctx, plan.grid, boss, "Bellcrank post")?;
    run.place(post, Place::shift([round(pl[0]), round(pl[1]), round(top - thickness - 0.3 - boss - 3.0)]));
    // The studs on the bellcranks' arms: output, then the drag link's, each side.
    let first = build_ball(&mut run, ctx, &ball, show)?;
    let stud_at = |at: V3| Place::shift([round(at[0]), round(at[1]), round(at[2] - rise)]);
    let mut studs: Vec<Option<usize>> = Vec::new();
    for (k, at) in [out_r, in_r, out_l, in_l].iter().enumerate() {
        studs.push(match first {
            Some(s) if k == 0 => {
                run.place(s, stud_at(*at));
                Some(s)
            }
            Some(s) => Some(run.again(s, stud_at(*at))?),
            None => None,
        });
    }
    // The links: the drag link between the drag link's balls, the tie rods out to the arms.
    let drag = build_link(&mut run, ctx, &drag_plan, false, show)?;
    let place_link = |run: &mut Run, built: &balljoint::Built, w: Place| {
        let mut parts: Vec<usize> = built.ends.to_vec();
        parts.extend(built.rod);
        parts.extend(built.rings.iter().copied());
        parts.sort_unstable();
        parts.dedup();
        for part in parts {
            let own = run.parts()[part].place;
            run.place(part, own.then(&w));
        }
    };
    let centre = drag_plan.cup.map_or(0.0, |c| c.centre());
    place_link(&mut run, &drag, link_between(in_r, in_l, centre));
    let tie_l = build_link(&mut run, ctx, &tie_plan, false, show)?;
    // The right tie rod: the left one's parts again, between the right's balls.
    let w_l = link_between(out_l, arm_l, centre);
    let w_r = link_between(out_r, arm_r, centre);
    let mut tie_r_parts = Vec::new();
    {
        let mut parts: Vec<usize> = tie_l.ends.to_vec();
        parts.extend(tie_l.rod);
        parts.extend(tie_l.rings.iter().copied());
        parts.sort_unstable();
        parts.dedup();
        for part in parts {
            let own = run.parts()[part].place;
            tie_r_parts.push((part, run.again(part, own.then(&w_r))?));
        }
    }
    place_link(&mut run, &tie_l, w_l);
    let tie_r_end = |part: usize| tie_r_parts.iter().find(|(p, _)| *p == part).map_or(part, |(_, c)| *c);
    // The knuckles.
    let mut built_knuckles = Vec::new();
    if let Some((kl, kr)) = &knuckles {
        let mut shared = Vec::new();
        for (k, y) in [(kl, plan.kingpins / 2.0), (kr, -plan.kingpins / 2.0)] {
            let mut kout = json!({});
            let b = knuckle::build_knuckle(&mut run, ctx, k, places(k, y), first, &mut shared, show, &mut kout)?;
            built_knuckles.push((k.clone(), y, b, kout));
        }
    }
    if joints {
        if let Some(s) = servo {
            run.fixed(s);
        }
        let turn = Some((-(plan.throw + 5.0), plan.throw + 5.0));
        run.turns_about(saver, None, [pr_[0], pr_[1], top], [0.0, 0.0, 1.0], turn);
        run.fixed(post);
        run.turns_about(bell, Some(post), [pl[0], pl[1], top], [0.0, 0.0, 1.0], turn);
        let holders = [saver, saver, bell, bell];
        for (stud, holder) in studs.iter().zip(holders) {
            if let Some(s) = stud {
                run.fixed_on(*s, holder);
            }
        }
        // Each link swings on the ball at each end: closed loops through the saver and the knuckles.
        let ball_on = |run: &mut Run, part: usize, stud: Option<usize>, holder: usize, at: V3| run.ball(part, Some(stud.unwrap_or(holder)), at);
        ball_on(&mut run, drag.ends[0], studs[1], saver, in_r);
        if drag.ends[1] != drag.ends[0] {
            run.fixed_on(drag.ends[1], drag.ends[0]);
        }
        ball_on(&mut run, drag.ends[0], studs[3], bell, in_l);
        for part in drag.rod.iter().chain(drag.rings.iter()) {
            run.fixed_on(*part, drag.ends[0]);
        }
        let tie_parts_l: Vec<usize> = tie_l.rod.iter().chain(tie_l.rings.iter()).copied().collect();
        for (end, stud, holder, at, arm_ball, right) in [(tie_l.ends[0], studs[2], bell, out_l, arm_l, false), (tie_r_end(tie_l.ends[0]), studs[0], saver, out_r, arm_r, true)] {
            ball_on(&mut run, end, stud, holder, at);
            let other = if right { tie_r_end(tie_l.ends[1]) } else { tie_l.ends[1] };
            if other != end {
                run.fixed_on(other, end);
            }
            for part in &tie_parts_l {
                run.fixed_on(if right { tie_r_end(*part) } else { *part }, end);
            }
            if let Some((_, _, b, _)) = built_knuckles.get(if right { 1 } else { 0 }) {
                let arm_stud = b.studs.last().copied();
                ball_on(&mut run, end, arm_stud, b.knuckle, arm_ball);
            }
        }
        for (k, y, b, _) in &built_knuckles {
            let q = add(k.car(k.q()), [0.0, *y, 0.0]);
            let axis = k.car_dir(k.k());
            run.turns_about(b.knuckle, None, q, axis, Some((-k.lock, k.lock)));
            for s in &b.studs {
                run.fixed_on(*s, b.knuckle);
            }
            for e in &b.extra {
                run.fixed_on(*e, b.knuckle);
            }
        }
    }
    describe(&mut out, plan);
    out["linkage"] = json!({
        "bellcrank_pivots_mm": [[round(pl[0]), round(pl[1])], [round(pr_[0]), round(pr_[1])]],
        "bellcrank_arms_mm": round(a),
        "drag_link_mm": round(2.0 * half),
        "tie_rods_mm": round(tie),
        "balls_height_mm": round(z_ball),
    });
    if let Some((tilt, swing)) = tilt {
        out["linkage"]["tie_rod_cups_deg"] = json!({"tilt_to_lock": deg(tilt), "swing": deg(swing)});
    }
    out["servo"] = json!({"servo": plan.servo.name, "turn_each_way_deg": deg(plan.throw), "saver": saver_description(&plan.saver)});
    if let Some((kl, _)) = &knuckles {
        let mut k = json!({});
        knuckle::describe(&mut k, kl, &built_knuckles[0].2, ctx);
        out["knuckle"] = json!({"scrub_radius_mm": k["scrub_radius_mm"], "trail_mm": k["trail_mm"], "camber_at_lock_deg": k["camber_at_lock_deg"], "thickness_mm": round(kl.thickness)});
        if let Some(w) = knuckle::wheel_warning(kl, ctx) {
            note(&mut out, "warnings", &[format!("the knuckles: {w}")]);
        }
    }
    let mut hardware = vec![ball.hardware(4 + 3 * built_knuckles.len())];
    hardware.push("1 × M3 × 20 screw, partly threaded or a shoulder screw: the left bellcrank turns on its plain shank, into the post".into());
    if plan.saver.horn.is_some() {
        hardware.push("2 × M2 × 8 screw through the saver's hub into the servo's horn".into());
    }
    hardware.push(format!("the servo's own screw through the saver's hub into its output (Ø{})", mm(2.4)));
    for (pl_, count) in [(&tie_plan, 2), (&drag_plan, 1)] {
        if pl_.rod != "printed" {
            let shank = pl_.shank.expect("a link's shank");
            let (rod, _) = balljoint::rod_length(&shank, pl_.length);
            hardware.push(format!("{count} × {} {} {} mm ({})", shank.thread.name(), if pl_.rod == "turnbuckle" { "turnbuckle" } else { "threaded rod" }, mm(rod), pl_.label.to_lowercase()));
        }
    }
    out["hardware"] = json!(hardware);
    out["print"] = json!({"orientation": "every part flat: the saver upside down, its spline opening upward; the links' cups opening up; the knuckles on their inboard faces", "material": pr.material});
    run.finish(&mut out)?;
    if joints {
        out["motion_note"] = json!(format!("drive the saver's joint ({}) to steer: the bellcranks, the drag link and the tie rods follow in closed loops, and both knuckles turn", out["joints"].as_array().and_then(|j| j.iter().find(|n| n.as_str().is_some_and(|s| s.starts_with("Servo saver")))).and_then(Value::as_str).unwrap_or("the saver's axis")));
    }
    let mut notes = vec![solved_note(plan)];
    if let Some(n) = lengthened_note(p, ctx, plan.arm) {
        notes.push(n);
    }
    if plan.knuckle.is_none() {
        notes.push(format!("give your knuckles {} mm steering arms at {}°, their balls at the tie rods' ends", mm(plan.arm), (l.beta * 10.0).round() / 10.0));
    }
    if plan.throw > 45.0 {
        notes.push(format!("the servo turns {}° each way at full lock: more than most servos' 45°", deg(plan.throw)));
    }
    note(&mut out, "notes", &notes);
    Ok(out)
}

/// The scale's steering arm (15 mm at 1/10, 9.5 at 1/16, 5.5 at 1/28): a knuckle's from the scale,
/// and a rack's.
pub fn scale_arm(ctx: &Ctx) -> f64 {
    super::sized(0.0, 15.0, 5.0, 0.5, ctx.scale)
}

/// Where the bellcranks' arms from the scale are longer than the scale's (from 1/16 down on a
/// standard servo): the note that says so and asks for the same arm on the knuckles, which take
/// the scale's from the scale.
pub fn lengthened_note(p: &Params, ctx: &Ctx, arm: f64) -> Option<String> {
    let plain = scale_arm(ctx);
    (p.num("arm") <= 0.0 && arm > plain + 1e-9).then(|| {
        format!(
            "the steering arms are {} mm, the scale's {} lengthened so that the bellcranks' balls stand past the servo saver's spokes: give knuckles of your own the same arm (Steering arm {} mm), as these are",
            mm(arm),
            mm(plain),
            mm(arm)
        )
    })
}

/// Where a kingpin knuckle from the scale, planned for this rack (its lock, its tie rod's side, the
/// arm angle it solves, the knuckles' caster and KPI), lengthens its arm past the rack's (from 1/16
/// down its ball, the tie rod's cup and the tie rod meet the C-hub straight on with the scale's): the
/// note that gives that arm, which the rack is then to be given; ball-stud knuckles keep the rack's.
pub fn kingpin_note(p: &Params, ctx: &Ctx, plan: &Plan) -> Option<String> {
    if !plan.rack || p.num("arm") > 0.0 {
        return None;
    }
    let l = &plan.linkage;
    let values = json!({
        "type": "front", "pivot": "kingpin",
        "caster": p.num("caster"), "kpi": p.num("kpi"), "lock": plan.lock,
        "beta": ((l.beta * 10.0).round() / 10.0).clamp(-30.0, 60.0), "steer": if l.behind { "behind" } else { "front" },
        "axle": p.choice("axle"), "hex": p.choice("hex"), "wheel": p.num("wheel"),
        "ball": p.choice("ball"), "diameter": p.num("diameter"), "bought_ball": p.choice("bought_ball"),
    });
    let k = knuckle::planned_arm(&Params::check(&knuckle::entry(), &values).ok()?, ctx).ok()?;
    let a = k.arm?.0;
    (k.arm_from.is_some() && k.arm_clears && a > plan.arm + 1e-9).then(|| {
        format!(
            "a kingpin knuckle from the scale has a {} mm steering arm here, the scale's {} lengthened so that its ball, the tie rod's cup and the tie rod clear its C-hub: give this rack the same arm (Steering arm {} mm) to go with it; ball-stud knuckles keep the rack's {} mm",
            mm(a),
            mm(plan.arm),
            mm(a),
            mm(plan.arm)
        )
    })
}

/// What the reply says the Ackermann table is solved for.
pub(super) fn solved_note(plan: &Plan) -> String {
    if plan.knuckle.is_some() {
        "the Ackermann table is the knuckles turning about their steering axes, leaned by the caster and KPI, their arms' balls where the knuckles put them".into()
    } else {
        "the Ackermann table is for steering axes standing upright: your knuckles' caster and KPI, and their balls' height, move it a little".into()
    }
}

/// The saver's numbers for the reply.
pub fn saver_description(s: &Saver) -> Value {
    let mut v = json!({"hub_mm": round(2.0 * s.root()), "ring_mm": round(2.0 * s.outer), "spokes": s.spokes, "spoke_mm": round(s.spoke)});
    if let Some((spline, bore)) = s.spline {
        v["spline"] = json!(spline.name);
        v["bore_mm"] = json!(round(bore));
    }
    if let Some(r) = s.horn {
        v["horn_screws_at_mm"] = json!(round(r));
    }
    v
}

/// How far the tie rods' cups must let their balls swing over a left turn to the lock, degrees,
/// the cups square to the rods as the links are built: at the knuckles, against the steering
/// arms' studs, which stand up the knuckles' Y, tilted by the KPI and turned with the knuckles
/// about their steering axes, which caster leans; at the drive, against its upright studs as the
/// rods tilt. Each knuckle turns as the range has it, and `inner(input, right)` is where the drive
/// puts a tie rod's inner ball. A right turn is the left one mirrored.
pub(super) fn tie_rod_tilt(plan: &Plan, knuckles: &(Knuckle, Knuckle), rise: f64, inner: &dyn Fn(f64, bool) -> V3) -> f64 {
    let up = [0.0, 0.0, 1.0];
    let angle = |a: V3, b: V3| crate::geometry::dot(a, b).clamp(-1.0, 1.0).acos().to_degrees();
    let rest = ackermann::Point { input: 0.0, inner: 0.0, outer: 0.0, ideal: 0.0, percent: 0.0, error: 0.0 };
    let mut most: f64 = 0.0;
    for pt in std::iter::once(&rest).chain(&plan.range) {
        for (k, y, turn, right) in [(&knuckles.0, plan.kingpins / 2.0, pt.inner, false), (&knuckles.1, -plan.kingpins / 2.0, pt.outer, true)] {
            let place = k.to_car().then(&Place::shift([0.0, y, 0.0]));
            let (axis, q) = (k.car_dir(k.k()), place.point(k.hand().point(k.q())));
            let seat = k.arm_seat().expect("a front knuckle's arm");
            let (ball, stud) = (place.point(k.hand().point(add(seat, [0.0, rise, 0.0]))), place.direction(k.hand().point([0.0, 1.0, 0.0])));
            let t = turn.to_radians();
            let ball = add(q, crate::geometry::rotate(sub(ball, q), axis, t));
            let stud = crate::geometry::rotate(stud, axis, t);
            let rod = unit(sub(ball, inner(pt.input, right)));
            let square = unit(sub(up, scale(rod, crate::geometry::dot(up, rod))));
            most = most.max(angle(stud, square)).max(angle(up, square));
        }
    }
    most
}

/// The tie rods' cups must let their balls swing as far as the knuckles tilt the arms' studs
/// against them ([`tie_rod_tilt`]): that tilt and the cups' swing, or a refusal naming the KPI (or
/// the caster, without KPI).
pub(super) fn check_tilt(p: &Params, ctx: &Ctx, plan: &Plan, knuckles: &(Knuckle, Knuckle), tie: &balljoint::Plan, inner: &dyn Fn(f64, bool) -> V3) -> Result<(f64, f64), Failure> {
    let tilt = tie_rod_tilt(plan, knuckles, tie.ball.rise(), inner);
    let swing = balljoint::swing(&tie.cup.expect("a link's cups"), &tie.ball, ctx);
    if tilt > swing {
        let field = if p.num("kpi") > 0.0 { "kpi" } else { "caster" };
        return Err(Failure::Input(field, format!("tilts the steering arms' ball studs {:.1}° against their tie rods' cups by full lock, past the {:.1}° the cups let them swing: less KPI or caster, or a smaller lock", tilt, swing)));
    }
    Ok((tilt, swing))
}

/// The point a rack's or a bellcrank's ball stud stands at, its ball's centre `rise` above.
pub fn stud_place(at: V3, rise: f64) -> Place {
    Place::shift([round(at[0]), round(at[1]), round(at[2] - rise)])
}

