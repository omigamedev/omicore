//! The coupling: a rigid sleeve or a clamp, a jaw coupling with a TPU spider, an Oldham coupling,
//! a drive dog, and the RC driveline's dogbone and CVD with their cups. Each end is bored for its
//! own shaft, in any profile, and held by a set screw or a clamp screw.
//!
//! Hubs, jaws and cups print standing on their end, the axis vertical, so jaw and slot walls are
//! perimeters (the plan, section 6.2); bores that end inside a part end in a 90° cone; the spider
//! and the Oldham disc print flat; the dogbone prints lying, as a shaft does.

use super::{bore_fields, bore_of, check_flat, circle, extrude, place_fields, printed_torque, readme, rect, revolve, revolve_pieces, round, scaled, screw_length, shape_key, short, tidy, warn, BoreKeys, Ctx, Op};
use crate::{Failure, Host};
use omicore::bore::Bore;
use omicore::grain::{self, Grain};
use omicore::shaft::PRINTED_SHEAR;
use omicore::hardware::{self, Clearance, Head, Nut, NutEntry, Size};
use omicore::kit::{flat_top_hex, teardrop, Tip};
use omicore::model::{Place, Run};
use omicore::outline::{moved, polar, polygon, Move, Piece, P};
use omicore::schema::{choice, num, opt, Entry, Opt, Params, When};
use omicore::sketch::Plane;
use serde_json::{json, Value};
use std::f64::consts::{FRAC_PI_2, PI};

const KINDS: [Opt; 7] = [
    opt("rigid", "Rigid sleeve").tip("A sleeve bored for a shaft at each end, a set screw on each: for shafts in line").image("pictures/coupling-rigid.png"),
    opt("clamp", "Clamp").tip("A sleeve split along one side, a screw squeezing it onto each shaft: holds round shafts without flats").image("pictures/coupling-clamp.png"),
    opt("jaw", "Jaw with a TPU spider").tip("Two hubs whose jaws interleave with a TPU spider between them: takes up a little misalignment and damps shocks").image("pictures/coupling-jaw.png"),
    opt("oldham", "Oldham").tip("Two hubs with tongues and a disc with a slot for each, square to each other: takes up shafts offset side to side").image("pictures/coupling-oldham.png"),
    opt("dog", "Drive dog").tip("Two hubs whose dogs interleave with a little play: comes apart along the axis, as a drive engages").image("pictures/coupling-dog.png"),
    opt("dogbone", "Dogbone and cups").tip("A bone with a pinned ball at each end, plunging in slotted cups: the RC driveshaft that takes suspension travel").image("pictures/coupling-dogbone.png"),
    opt("cvd", "CVD").tip("A dogbone whose wheel end turns on a pin through its ball, in round holes: no plunge there, a steadier drive at an angle").image("pictures/coupling-cvd.png"),
];

const FIXES: [Opt; 2] = [
    opt("set_screw", "Set screw").tip("A set screw into each bore, tapping its own thread: on a D or a hex, onto a flat").image("pictures/fix-set-screw.png"),
    opt("none", "None").tip("The bore holds the shaft by its fit, a pin or glue").image("pictures/fix-none.png"),
];

const JAWS: [Opt; 3] = [opt("2", "2"), opt("3", "3"), opt("4", "4")];

pub(crate) const BORE_A: BoreKeys = BoreKeys { size: "bore_a", shape: "bore_a_shape", flat: "bore_a_flat" };
pub(crate) const BORE_B: BoreKeys = BoreKeys { size: "bore_b", shape: "bore_b_shape", flat: "bore_b_flat" };

const BONES: &[&str] = &["dogbone", "cvd"];

pub fn entry() -> Entry {
    let mut f = vec![
        choice("kind", "Kind", "rigid", &KINDS).help("What joins the two shafts: a sleeve, a clamp, a flexible coupling, or a dogbone in cups").link(readme::COUPLINGS).section("Coupling"),
        num("outside", "Outside Ø (mm, 0 = from the bores)", 0.0, 0.0, 80.0)
            .help("The hubs' or cups' outside diameter, in mm. 0: what the bores, the screws, the jaws or the ball need, at least 2.5 × the larger bore")
            .when(When::NoneOf("kind", BONES)),
        num("length", "Length (mm, 0 = from the bores)", 0.0, 0.0, 400.0)
            .help("A sleeve's or a flexible coupling's length, in mm; a dogbone's from ball to ball. 0: what the bores need; a dogbone 40 at 1/10, scaled"),
        choice("jaws", "Jaws or dogs", "3", &JAWS).help("How many jaws or dogs each hub has: 3 is the usual jaw coupling").when(When::OneOf("kind", &["jaw", "dog"])),
        num("bone", "Bone Ø (mm, 0 = from the scale)", 0.0, 0.0, 20.0).help("The dogbone's shaft, in mm. 0: 5 at 1/10, scaled").when(When::OneOf("kind", BONES)).section("Dogbone"),
        num("ball", "Ball Ø (mm, 0 = from the scale)", 0.0, 0.0, 30.0).help("The ball at each end of the bone, in mm, which the cup takes. 0: 9 at 1/10, scaled").when(When::OneOf("kind", BONES)),
        num("pin", "Cross pin Ø (mm, 0 = from the scale)", 0.0, 0.0, 6.0)
            .help("The steel pin through each ball, in mm: 2 to 2.5 on a 1/10 car. 0: 3 at 1/10, scaled, at least 1.75")
            .when(When::OneOf("kind", BONES)),
        num("plunge", "Plunge (mm, 0 = from the scale)", 0.0, 0.0, 30.0)
            .help("How far the bone slides in a cup as the suspension moves, in mm: the slots are this much longer than the pin. 0: 6 at 1/10, scaled")
            .when(When::OneOf("kind", BONES)),
        num("max_angle", "Max angle (°)", 25.0, 5.0, 40.0)
            .help("The most the bone leans in a cup, its ball in by half the plunge: the cup's mouth flares at this angle from where the leaning bone's edge meets the round, and the reply gives the angle the cup allows")
            .when(When::OneOf("kind", BONES)),
    ];
    f.extend(bore_fields(BORE_A, "Bore A (mm, 0 = from the scale)", "The first shaft's size, in mm: its diameter, or across its flats. 0: 5 at 1/10, scaled", "d").into_iter().enumerate().map(|(i, x)| if i == 0 { x.section("Bores") } else { x }));
    f.extend(bore_fields(BORE_B, "Bore B (mm, 0 = from the scale)", "The second shaft's size, in mm, as bore A's. 0: 6 at 1/10, scaled", "hex"));
    f.push(choice("fix", "Shafts held by", "set_screw", &FIXES).help("What holds each shaft in its hub; a clamp holds them with its own screws").when(When::NoneOf("kind", &["clamp"])).link(readme::BORES));
    f.extend(place_fields(Some((
        "Joints: it turns",
        "Revolute joints and the couplings between them, so turning one shaft's hub turns the other: an Oldham disc slides on two sliders, a dogbone plunges in its cup. Clear it to place them only",
    ))));
    super::entry("coupling", "Coupling", "Coupling", f)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Rigid,
    Clamp,
    Jaw,
    Oldham,
    Dog,
    Dogbone,
    Cvd,
}

impl Kind {
    fn of(key: &str) -> Kind {
        match key {
            "clamp" => Kind::Clamp,
            "jaw" => Kind::Jaw,
            "oldham" => Kind::Oldham,
            "dog" => Kind::Dog,
            "dogbone" => Kind::Dogbone,
            "cvd" => Kind::Cvd,
            _ => Kind::Rigid,
        }
    }

    fn bone(self) -> bool {
        matches!(self, Kind::Dogbone | Kind::Cvd)
    }
}

/// A screw that holds or clamps a shaft.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screw {
    pub size: Size,
    /// The tapped hole as drawn, and the clearance hole.
    pub tap: f64,
    pub clear: f64,
}

/// A dogbone's sizes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bone {
    pub bone: f64,
    pub ball: f64,
    pub pin: f64,
    pub plunge: f64,
    /// From ball centre to ball centre.
    pub length: f64,
    /// The cup's cavity radius, its wall, its outside radius, the mouth's radius at the rim, and
    /// the height where the cavity's round ends and the mouth flares out to the rim at the max
    /// angle.
    pub cavity: f64,
    pub cup_out: f64,
    pub mouth: f64,
    pub flare: f64,
    /// The cup's floor under the cavity, where the ball's centre sits at mid plunge, the cup's
    /// height, and the slots' bottom.
    pub floor: f64,
    pub ball_at: f64,
    pub height: f64,
    pub slot_bottom: f64,
    pub slot_width: f64,
    pub pin_hole: f64,
    pub bed: f64,
    pub max_angle: f64,
    /// The most the bone leans with its ball in by half the plunge, where the cup lets it lean
    /// least: [`Bone::room`] there. Degrees.
    pub angle_room: f64,
}

impl Bone {
    /// The cup's inside radius at the height `z`: the cavity's round up to the flare, then the
    /// mouth widening at the max angle to the rim.
    fn inside(&self, z: f64) -> f64 {
        if z <= self.flare {
            self.cavity
        } else {
            self.cavity + (z - self.flare) * self.max_angle.to_radians().tan()
        }
    }

    /// The most the bone leans in its cup, degrees, with its ball's centre at the height `centre`:
    /// leaning β, its edge is h tan β + (bone / 2) / cos β out from the axis at a height h over the
    /// centre. Against the round that grows with h, so it first meets the round where the mouth
    /// flares (or level with the centre, when that is higher); against the mouth it grows faster
    /// than the mouth only when β is past the flare's angle, so then it meets the rim.
    pub fn room(&self, centre: f64) -> f64 {
        let r = self.bone / 2.0;
        let heights = [self.flare.max(centre).min(self.height), self.height];
        let fits = |b: f64| heights.iter().all(|&z| (z - centre) * b.tan() + r / b.cos() <= self.inside(z) + 1e-9);
        let (mut lo, mut hi) = (0.0, 0.999 * FRAC_PI_2);
        if !fits(lo) {
            return 0.0;
        }
        for _ in 0..60 {
            let mid = (lo + hi) / 2.0;
            if fits(mid) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo.to_degrees()
    }
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub kind: Kind,
    pub radius: f64,
    pub length: f64,
    pub bores: [Bore; 2],
    pub depths: [f64; 2],
    pub screw: Option<Screw>,
    pub chamfer: f64,
    /// Jaw, Oldham and dog couplings: each hub's base, and what stands on it.
    pub base: f64,
    pub jaws: u32,
    pub jaw_inner: f64,
    pub jaw_height: f64,
    pub tongue: [f64; 2],
    pub slot: f64,
    pub disc: f64,
    pub gap_z: f64,
    pub bone: Option<Bone>,
    pub layer: f64,
    pub comp: f64,
    /// The sliding fit on top of the hole compensation: a CVD's pin turning in its cup.
    pub sliding: f64,
    pub warnings: Vec<String>,
}

/// A jaw's share of its half of the pitch: the spider's arm takes the rest.
const JAW_SHARE: f64 = 0.6;
/// A drive dog's play either side, degrees.
const DOG_PLAY: f64 = 2.0;

/// The screw for a bore of `size`: M2 under 4 mm, M3 to 10, M4 above.
fn screw_for(size: f64, comp: f64) -> Screw {
    let s = if size < 4.0 {
        Size::M2
    } else if size <= 10.0 {
        Size::M3
    } else {
        Size::M4
    };
    Screw {
        size: s,
        tap: hardware::machine_screw_cad_hole(s, hardware::ENGAGEMENT, comp).unwrap_or(s.diameter() * 0.85 + comp),
        clear: hardware::compensated(s.clearance(Clearance::Medium), comp),
    }
}

pub fn plan(p: &Params, ctx: &Ctx) -> Result<Plan, Failure> {
    let pr = &ctx.printer;
    let kind = Kind::of(p.choice("kind"));
    let fit = pr.fit_snug + pr.hole_comp;
    let bores = [bore_of(p, BORE_A, ctx.scale.size(5.0, 2.0, 0.5), fit), bore_of(p, BORE_B, ctx.scale.size(6.0, 2.0, 0.5), fit)];
    for (b, keys) in bores.iter().zip([BORE_A, BORE_B]) {
        check_flat(b, keys.flat)?;
        if b.size < 2.0 {
            return Err(Failure::Input(keys.size, format!("is {} mm; a coupling's bore is at least 2", b.size)));
        }
    }
    let largest = bores[0].size.max(bores[1].size);
    let reach = bores[0].reach().max(bores[1].reach());
    let depths = bores.map(|b| round((1.5 * b.size).max(5.0)));
    let set_screw = !matches!(kind, Kind::Clamp) && p.choice("fix") == "set_screw";
    let screw = (set_screw || kind == Kind::Clamp).then(|| screw_for(largest, pr.hole_comp));
    let mut warnings = Vec::new();
    let chamfer = ctx.bed_chamfer();
    let gap_z = ctx.layers(0.4);
    let mut plan = Plan {
        kind,
        radius: 0.0,
        length: 0.0,
        bores,
        depths,
        screw,
        chamfer,
        base: 0.0,
        jaws: p.choice("jaws").parse().unwrap_or(3),
        jaw_inner: 0.0,
        jaw_height: 0.0,
        tongue: [0.0; 2],
        slot: 0.0,
        disc: 0.0,
        gap_z,
        bone: None,
        layer: pr.layer,
        comp: pr.hole_comp,
        sliding: pr.fit_sliding + pr.hole_comp,
        warnings: Vec::new(),
    };
    let given = p.num("outside");
    let given_length = p.num("length");
    if kind.bone() {
        let b = bone_plan(p, ctx, &bores, &mut warnings)?;
        plan.radius = b.cup_out;
        plan.length = b.length;
        plan.bone = Some(b);
        plan.warnings = warnings;
        return Ok(plan);
    }
    // The radius: room for the bores, and for what each kind adds round them.
    let wall = 2.0f64.max(0.3 * largest);
    let mut need = reach + wall;
    if let Some(s) = screw {
        // A set screw's thread needs a screw's diameter of plastic round the bore.
        need = need.max(reach + 1.2 * s.size.diameter());
    }
    if kind == Kind::Clamp {
        let s = screw.unwrap();
        let x = reach + 0.8 + s.clear / 2.0;
        let head = hardware::counterbore(s.size, Head::Iso4762).map_or(2.0 * s.size.diameter(), |c| c.diameter);
        need = need.max(x + head / 2.0 + 0.8);
    }
    if matches!(kind, Kind::Jaw | Kind::Dog) {
        // The jaws stand outside the shafts, a third of the radius deep at least.
        need = need.max((reach + 1.5) / 0.55);
    }
    let auto = (2.5 * largest).max(2.0 * need);
    let mut od = if given > 0.0 {
        if given / 2.0 < need - 1e-9 {
            return Err(Failure::Input("outside", format!("is {given} mm; the bores{} need at least {:.1}", if screw.is_some() { " and their screws" } else { "" }, 2.0 * need)));
        }
        given
    } else {
        (auto * 2.0).ceil() / 2.0
    };
    plan.radius = od / 2.0;
    match kind {
        Kind::Rigid | Kind::Clamp => {
            let auto_len = depths[0] + depths[1] + 1.0;
            plan.length = if given_length > 0.0 { given_length } else { auto_len };
            if plan.length < depths[0] + depths[1] + 1.0 - 1e-9 {
                return Err(Failure::Input("length", format!("is {} mm; the two bores, {} and {} deep, need {:.1}", plan.length, depths[0], depths[1], auto_len)));
            }
            // A clamp's sunk head pockets keep two lines to each other and to the ends: on small
            // bores the sleeve grows between them (#82), as little as that takes.
            if let Some((head, true)) = clamp_head(&plan) {
                let room = clamp_room(&plan, pr.line, head);
                if given_length <= 0.0 && room > plan.length + 1e-9 {
                    plan.length = (room * 100.0).ceil() / 100.0;
                } else if room > plan.length + 1e-9 {
                    warnings.push(format!("at {} mm long the clamp screws' head pockets come within two lines of each other or of an end; {:.2} keeps them apart", short(plan.length), (room * 100.0).ceil() / 100.0));
                }
            }
            plan.base = plan.length;
        }
        Kind::Jaw | Kind::Dog | Kind::Oldham => {
            plan.base = depths[0].max(depths[1]);
            // The jaws, the dogs or the tongue stand on the base, across their layers: left to the
            // scale, jaw and dog hubs grow half a millimetre at a time until they break no sooner
            // than the smaller printed shaft ([`Plan::raised_stress`], [`Ctx::against_shaft`]).
            // An Oldham's tongue is held to the printer's bridge whatever the hub, so it does not
            // grow: with large bores it is accepted as weak.
            let holds = omicore::grain::across(&pr.material).map(|(share, _)| share * PRINTED_SHEAR);
            loop {
                plan.radius = od / 2.0;
                plan.jaw_inner = (reach + 1.5).max(0.45 * plan.radius);
                plan.jaw_height = round((0.3 * od).max(4.0));
                if kind == Kind::Oldham {
                    // A tongue whose slot the printer bridges, printed flat.
                    let t = (((0.3 * od).max(2.4)).min(pr.bridge - pr.fit_sliding - pr.hole_comp) * 10.0).floor() / 10.0;
                    let h = ((0.2 * od).max(2.0) * 10.0).round() / 10.0;
                    plan.tongue = [t, h];
                }
                match holds {
                    Some(holds) if given <= 0.0 && kind != Kind::Oldham && plan.raised_stress() > holds && od < 4.0 * need => od += 0.5,
                    _ => break,
                }
            }
            if kind == Kind::Oldham {
                let [t, h] = plan.tongue;
                plan.slot = t + pr.fit_sliding + pr.hole_comp;
                plan.disc = round(2.0 * (h + 0.3) + 2.0);
                if plan.slot > pr.bridge + 1e-9 {
                    warnings.push(format!("the disc's lower slot is a {:.1} mm bridge, over the printer's {} mm", plan.slot, pr.bridge));
                }
            }
            let stack = match kind {
                Kind::Oldham => 2.0 * plan.base + plan.disc + 2.0 * gap_z,
                _ => 2.0 * plan.base + plan.jaw_height + gap_z,
            };
            plan.length = if given_length > 0.0 { given_length } else { round(stack) };
            if (plan.length - stack).abs() > 1e-6 {
                if plan.length < stack {
                    return Err(Failure::Input("length", format!("is {} mm; the hubs, their bores and the {} between them need {:.1}", plan.length, if kind == Kind::Oldham { "disc" } else { "jaws" }, stack)));
                }
                // Longer: the hubs grow, the bores stay as deep.
                plan.base = round(plan.base + (plan.length - stack) / 2.0);
            }
        }
        Kind::Dogbone | Kind::Cvd => unreachable!(),
    }
    if kind == Kind::Jaw && !matches!(pr.material.as_str(), "TPU") {
        warnings.push("print the spider in TPU (95A or softer), the hubs in PETG or nylon".to_string());
    }
    plan.warnings = warnings;
    Ok(plan)
}

impl Plan {
    /// The stress at the roots of a jaw, dog or Oldham hub's jaws, dogs or tongue, standing across
    /// their layers, while the smaller printed shaft carries its allowable torque: both ends carry
    /// the same torque, which the smaller shaft limits. MPa.
    pub fn raised_stress(&self) -> f64 {
        let torque = printed_torque(self.bores[0].size.min(self.bores[1].size));
        let r = self.radius;
        match self.kind {
            Kind::Oldham => {
                let (w, h) = (self.tongue[0], self.tongue[1]);
                let x = (r * r - (w / 2.0).powi(2)).sqrt() - 0.3;
                tongue_stress(torque, x, w, h)
            }
            _ => {
                let width = if self.kind == Kind::Jaw { JAW_SHARE * PI / f64::from(self.jaws) } else { PI / f64::from(self.jaws) - DOG_PLAY.to_radians() };
                jaw_stress(torque, self.jaws, self.jaw_inner, r, width, self.jaw_height)
            }
        }
    }
}

/// The dogbone's and its cups' sizes, checked: the bone engaged at full droop, the pin clear of
/// the slot's end at full bump, and the mouth open enough for the angle.
fn bone_plan(p: &Params, ctx: &Ctx, bores: &[Bore; 2], warnings: &mut Vec<String>) -> Result<Bone, Failure> {
    let pr = &ctx.printer;
    let bone = scaled(p, "bone", ctx, 5.0, 2.0, 0.5);
    let ball = scaled(p, "ball", ctx, 9.0, 4.0, 0.5);
    let pin = scaled(p, "pin", ctx, 3.0, 1.75, 0.25);
    let plunge = if p.num("plunge") > 0.0 { p.num("plunge") } else { ctx.scale.size(6.0, 1.0, 0.5) };
    let length = scaled(p, "length", ctx, 40.0, 10.0, 1.0);
    if ball < bone + 1.0 {
        return Err(Failure::Input("ball", format!("is {ball} mm; it must be larger than the {bone} mm bone, by a millimetre at least")));
    }
    if pin > 0.45 * ball {
        return Err(Failure::Input("pin", format!("is {pin} mm, more than 0.45 of the {ball} mm ball it goes through")));
    }
    let cavity = (ball + pr.fit_loose + pr.hole_comp) / 2.0;
    let wall = (0.25 * ball).max(1.6);
    let cup_out = round(((cavity + wall) * 2.0 * 2.0).ceil() / 4.0);
    let slot_width = pin + pr.fit_loose + pr.hole_comp;
    let pin_hole = ctx.press(pin);
    let reach = bores[0].reach().max(bores[1].reach());
    if reach + 1.2 > cup_out {
        return Err(Failure::Input("ball", format!("makes cups {:.1} mm across, too small round the bores: a larger ball", 2.0 * cup_out)));
    }
    let depth_a = (1.5 * bores[0].size.max(bores[1].size)).max(5.0);
    // The cup: its shaft's bore under a floor, the cavity over it.
    let floor = round(depth_a + reach + 1.0);
    // The ball's centre at mid plunge: half the plunge and a pin's radius above the slot's lowest
    // reach, so the pin bottoms out only past full bump.
    let slot_bottom = round(floor + ball / 2.0);
    let ball_at = round(slot_bottom + pin / 2.0 + plunge / 2.0 + 0.5);
    // Engaged at full droop: the pin still a pin's width under the mouth.
    let height = round(ball_at + plunge / 2.0 + pin + 1.0);
    let max_angle = p.num("max_angle");
    let lean = max_angle.to_radians();
    // The bone's edge, leaning the max angle, out from the axis level with the ball's centre.
    let edge = bone / 2.0 / lean.cos();
    if edge >= cavity {
        return Err(Failure::Input("max_angle", format!("is {max_angle}°: a {bone} mm bone leaning that far is {:.1} mm across, more than the {:.1} mm cavity its ball turns in: a larger ball or a thinner bone", 2.0 * edge, 2.0 * cavity)));
    }
    // In by half the plunge the ball is deepest, and the bone leaning the max angle from there meets
    // the cavity's round this far over the ball's centre: the mouth flares from there to the rim at
    // that angle, along the bone's edge.
    let deepest = ball_at - plunge / 2.0;
    let flare = (deepest + (cavity - edge) / lean.tan()).min(height);
    // The round still reaches the ball's centre at mid plunge, so the cup centres the ball.
    if flare < ball_at - 1e-9 {
        return Err(Failure::Input("max_angle", format!("is {max_angle}°: leaning that far with the ball in by half the {plunge} mm plunge, the bone meets the cup's round {:.1} mm over the ball's centre, which must hold the ball round up to its centre at mid plunge: a larger ball, a thinner bone or less plunge", flare - deepest)));
    }
    let mouth = cavity + (height - flare) * lean.tan();
    // A wide mouth widens the cup, so a wall stays round it.
    let cup_out = cup_out.max(((mouth + 1.2) * 4.0).ceil() / 4.0);
    if length < 2.0 * (height - ball_at) + 4.0 {
        return Err(Failure::Input("length", format!("is {length} mm from ball to ball; the cups' mouths need at least {:.1}", 2.0 * (height - ball_at) + 4.0)));
    }
    let bed = -(bone / 2.0) * ctx.lean().to_radians().sin();
    if pr.material.as_str() == "PLA" {
        warnings.push("a dogbone takes the wheel's torque in shocks: print it in PETG, nylon or PC, or buy a steel one".into());
    }
    let mut b = Bone {
        bone,
        ball,
        pin,
        plunge,
        length,
        cavity,
        cup_out,
        mouth,
        flare,
        floor,
        ball_at,
        height,
        slot_bottom,
        slot_width,
        pin_hole,
        bed,
        max_angle,
        angle_room: 0.0,
    };
    b.angle_room = b.room(deepest);
    // The prongs between the slots stand across their layers: the cup grows a quarter millimetre
    // at a time until they break no sooner than the printed bone ([`prong_stress`],
    // [`Ctx::against_shaft`]). A CVD's cup A has round pin holes and no prongs, but its cup B is
    // slotted as a dogbone's, and both cups are drawn from the one outside size.
    if let Some((share, _)) = omicore::grain::across(&pr.material) {
        while prong_stress(&b) > share * PRINTED_SHEAR && b.cup_out < 2.0 * cup_out {
            b.cup_out += 0.25;
        }
    }
    Ok(b)
}

pub fn build(host: &mut dyn Host, p: &Params, ctx: &Ctx) -> Result<Value, Failure> {
    let plan = plan(p, ctx)?;
    let od = short(2.0 * plan.radius);
    let mut out = json!({"kind": p.choice("kind"), "settings": ctx.describe()});
    let joints = p.flag("joints") && !ctx.preview;
    match plan.kind {
        Kind::Rigid | Kind::Clamp => {
            let stem = format!("Coupling {} {od} x {}", if plan.kind == Kind::Rigid { "sleeve" } else { "clamp" }, short(plan.length));
            let mut run = ctx.start(host, std::slice::from_ref(&stem), p.choice("plane"))?;
            let (part, name) = run.part(&stem)?;
            build_sleeve(&mut run, ctx, &plan, &name, &mut out)?;
            if joints {
                run.turns(part);
            }
            out["print"] = json!({"orientation": "standing on bore A's end, the axis vertical: bores end in 90° cones, screw holes across it are teardrops", "material": "PETG or nylon"});
            run.finish(&mut out)?;
        }
        Kind::Jaw | Kind::Dog | Kind::Oldham => {
            let word = match plan.kind {
                Kind::Jaw => "jaw",
                Kind::Dog => "dog",
                _ => "Oldham",
            };
            let mut stems = vec![format!("Coupling {word} hub A {od}"), format!("Coupling {word} hub B {od}")];
            match plan.kind {
                Kind::Jaw => stems.push(format!("Coupling spider {od}")),
                Kind::Oldham => stems.push(format!("Coupling Oldham disc {od}")),
                _ => {}
            }
            let mut run = ctx.start(host, &stems, p.choice("plane"))?;
            let (a, a_name) = run.part(&stems[0])?;
            build_hub(&mut run, ctx, &plan, &a_name, 0, &mut out)?;
            let (b, b_name) = run.part(&stems[1])?;
            build_hub(&mut run, ctx, &plan, &b_name, 1, &mut out)?;
            // Hub B stands on its own end and goes in upside down, its jaws or tongue down.
            run.place(b, Place::about_x(PI).then(&Place::shift([0.0, 0.0, plan.length])));
            let middle = if stems.len() > 2 {
                let (m, m_name) = run.part(&stems[2])?;
                if plan.kind == Kind::Jaw {
                    build_spider(&mut run, ctx, &plan, &m_name)?;
                    run.place(m, Place::shift([0.0, 0.0, plan.base + plan.gap_z / 2.0]));
                } else {
                    build_disc(&mut run, ctx, &plan, &m_name)?;
                    run.place(m, Place::shift([0.0, 0.0, plan.base + plan.gap_z]));
                }
                Some(m)
            } else {
                None
            };
            if joints {
                run.turns(a);
                match (plan.kind, middle) {
                    (Kind::Oldham, Some(m)) => {
                        let j = run.slides_along(m, Some(a), [0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
                        run.name_joint(j, &format!("{} slides on hub A", run.parts()[m].name));
                        let j = run.slides_along(b, Some(m), [0.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
                        run.name_joint(j, &format!("{b_name} slides on the disc"));
                        run.turns(b);
                    }
                    (_, spider) => {
                        run.turns(b);
                        // Hub B is upside down: turning the other way about its own axis turns it
                        // with hub A.
                        run.geared(a, b, 1.0, 1.0, false, false);
                        if let Some(s) = spider {
                            run.fixed_on(s, a);
                        }
                    }
                }
            }
            out["hubs"] = json!({"outside_diameter_mm": round(2.0 * plan.radius), "base_mm": plan.base, "overall_length_mm": plan.length});
            match plan.kind {
                Kind::Jaw | Kind::Dog => {
                    out["jaws"] = json!({"count": plan.jaws, "height_mm": plan.jaw_height, "inner_radius_mm": round(plan.jaw_inner)});
                }
                _ => {
                    out["disc"] = json!({"thickness_mm": plan.disc, "tongue_mm": {"width": plan.tongue[0], "height": plan.tongue[1]}, "slot_drawn_mm": round(plan.slot)});
                }
            }
            out["print"] = json!({
                "hubs": "each standing on its bore's end, the jaws or tongue up: their walls are perimeters",
                "middle": if plan.kind == Kind::Jaw { "the spider flat, in TPU 95A or softer" } else { "the disc flat: its lower slot is a short bridge" },
                "material": "PETG or nylon for the hubs",
            });
            run.finish(&mut out)?;
        }
        Kind::Dogbone | Kind::Cvd => {
            let b = plan.bone.unwrap();
            let cvd = plan.kind == Kind::Cvd;
            let stems = vec![
                format!("{} cup A {}", if cvd { "CVD" } else { "Dogbone" }, short(2.0 * b.cup_out)),
                format!("{} bone {} x {}", if cvd { "CVD" } else { "Dogbone" }, short(b.bone), short(b.length)),
                format!("{} cup B {}", if cvd { "CVD" } else { "Dogbone" }, short(2.0 * b.cup_out)),
            ];
            let mut run = ctx.start(host, &stems, p.choice("plane"))?;
            let (ca, _) = run.part(&stems[0])?;
            build_cup(&mut run, ctx, &plan, &b, 0, cvd)?;
            let (bone, bone_name) = run.part(&stems[1])?;
            build_bone(&mut run, ctx, &b)?;
            run.place(bone, Place::shift([0.0, 0.0, b.ball_at]));
            let (cb, _) = run.part(&stems[2])?;
            build_cup(&mut run, ctx, &plan, &b, 1, false)?;
            run.place(cb, Place::about_x(PI).then(&Place::shift([0.0, 0.0, 2.0 * b.ball_at + b.length])));
            if joints {
                run.turns(ca);
                if cvd {
                    // Cup A's pin holds the ball at mid plunge: the bone turns on it as far as
                    // the cup lets it lean there.
                    let j = run.turns_about_own(bone, Some(ca), [0.0; 3], [0.0, 1.0, 0.0]);
                    let room = round(b.room(b.ball_at));
                    run.limit(j, -room, room);
                    run.name_joint(j, &format!("{bone_name} on its pin"));
                } else {
                    let j = run.slides_along(bone, Some(ca), [0.0; 3], [0.0, 0.0, 1.0]);
                    run.limit(j, -b.plunge / 2.0, b.plunge / 2.0);
                    run.name_joint(j, &format!("{bone_name} plunge"));
                }
                run.turns(cb);
                run.geared(ca, cb, 1.0, 1.0, false, false);
            }
            out["bone"] = json!({
                "diameter_mm": b.bone, "ball_mm": b.ball, "ball_to_ball_mm": b.length, "pin_mm": b.pin, "pin_hole_drawn_mm": round(b.pin_hole),
                "print": "lying on a flat along it, the pin holes upright",
            });
            out["cups"] = json!({
                "outside_diameter_mm": round(2.0 * b.cup_out), "height_mm": b.height, "cavity_mm": round(2.0 * b.cavity), "mouth_mm": round(2.0 * b.mouth),
                "mouth_flares_from_mm": round(b.flare), "flare_deg": b.max_angle,
                "slot_width_mm": round(b.slot_width), "slot_from_mouth_mm": round(b.height - b.slot_bottom),
                "print": "standing on the bore's end, mouth up: the slots' walls are perimeters",
            });
            out["checks"] = json!({
                "plunge_mm": b.plunge,
                "engaged_at_full_droop": format!("the pin stays {:.1} mm inside the mouth with the bone out by half the plunge", b.height - (b.ball_at + b.plunge / 2.0) - b.pin / 2.0),
                "clear_at_full_bump": format!("the pin stops {:.1} mm short of the slot's end with the bone in by half the plunge", (b.ball_at - b.plunge / 2.0 - b.pin / 2.0) - b.slot_bottom),
                "angle_room_deg": round(b.angle_room),
                "formula": "leaning b, the bone's edge is h tan b + bone / (2 cos b) out at a height h over its ball's centre: it stays inside the cavity's round up to where the mouth flares and inside the mouth at its rim, with the ball in by half the plunge",
            });
            if cvd {
                out["cvd"] = json!("cup A's holes are round: its pin turns the bone about it, as a CVD's wheel end does, and does not plunge");
                out["checks"]["pinned_angle_room_deg"] = json!(round(b.room(b.ball_at)));
            }
            let hw = vec![format!("2 × Ø{} steel pins, {} long, pressed through the balls", short(b.pin), short((2.0 * b.cup_out - 0.5).floor()))];
            out["hardware"] = json!(hw);
            run.finish(&mut out)?;
        }
    }
    if let Some(s) = plan.screw {
        let mut hw: Vec<Value> = out.get("hardware").and_then(Value::as_array).cloned().unwrap_or_default();
        let n = 2;
        if plan.kind == Kind::Clamp {
            let head = hardware::counterbore(s.size, Head::Iso4762).map_or(2.0 * s.size.diameter(), |c| c.diameter);
            let l = screw_length(2.0 * (plan.radius * plan.radius - (plan.bores[0].reach().max(plan.bores[1].reach()) + 0.8 + s.clear / 2.0).powi(2)).sqrt() - 1.0);
            hw.push(json!(format!("{n} × {} × {} socket head screws (ISO 4762) and {n} hex nuts (ISO 4032): head pocket Ø{}", s.size.name(), short(l), short(head))));
        } else {
            let l = screw_length(plan.radius - plan.bores[0].reach().min(plan.bores[1].reach()) - 0.5);
            hw.push(json!(format!("{n} × {} × {} set screws, cup point (ISO 4029)", s.size.name(), short(l))));
        }
        out["hardware"] = json!(hw);
    }
    out["bores"] = json!(plan.bores.iter().zip(plan.depths).map(|(b, d)| {
        let mut v = b.describe();
        v["shape"] = json!(shape_key(b.shape));
        v["depth_mm"] = json!(d);
        v
    }).collect::<Vec<_>>());
    if out.get("joints").is_some() {
        out["motion_note"] = json!("drive hub A's (or cup A's) joint: the other end turns with it");
    }
    warn(&mut out, &plan.warnings);
    Ok(out)
}

/// A bore from the end at `z0`, `depth` deep into the part (upwards, or down from the top with
/// `down`), ending in a 90° cone when it ends inside the part facing the bed.
#[allow(clippy::too_many_arguments)]
fn bore_cut(run: &mut Run, name: &str, what: &str, bore: &Bore, z0: f64, depth: f64, down: bool, cone: bool) -> Result<(), Failure> {
    let extra = if down { json!({"direction": "negative"}) } else { json!({}) };
    extrude(run, name, what, Plane::Across(z0), &bore.outline([0.0, 0.0], 0.0), depth, Op::Cut, extra)?;
    if cone && !down {
        let r = bore.reach();
        extrude(run, name, &format!("{what} end"), Plane::Across(z0 + depth), &[circle([0.0, 0.0], r)], round(r - 0.05), Op::Cut, json!({"taper": "-45 deg"}))?;
    }
    Ok(())
}

/// A set screw's thread, from the side facing +Y (onto a D's or a hex's flat) into the bore at
/// height `z`, round: a teardrop would leave the screw nothing to cut at its top.
fn set_screw(run: &mut Run, name: &str, what: &str, s: &Screw, radius: f64, bore: &Bore, z: f64) -> Result<(), Failure> {
    let from = radius + 0.5;
    extrude(run, name, what, Plane::Facing(FRAC_PI_2, from), &[circle([0.0, z], s.tap / 2.0)], from - bore.wall(FRAC_PI_2, 0.0) + 0.3, Op::Cut, json!({"direction": "negative"}))
}

/// The 45° chamfer round the bottom edge, which the first layers would spread.
fn bed_chamfer(run: &mut Run, name: &str, radius: f64, c: f64) -> Result<(), Failure> {
    revolve(run, name, "bed chamfer", &[[radius - c, -0.5], [radius + 1.0, -0.5], [radius + 1.0, c + 1.0], [radius - c, 0.0]], Op::Cut)
}

/// The side of a clamp screw's head pocket, drawn about the screw's axis as the plane facing +Y
/// draws it (x along −X, y up), for the teardrop of radius `r` the pocket is: out to `out` beyond
/// the screw's axis, out of the sleeve's side. Its floor runs straight out from the teardrop's
/// bottom; its roof runs on from where the teardrop's side touches its round, at 45° down and out.
/// Sunk into the round side, a round pocket breaks out of it at a graze and left a sliver of wall
/// a few tenths thick between them (#82); opened so, nothing is left between them. Nothing when
/// `out` does not reach past the round.
pub(crate) fn head_pocket_side(r: f64, out: f64) -> Vec<Piece> {
    let s = r * std::f64::consts::FRAC_1_SQRT_2;
    if out <= r + 1e-9 {
        return Vec::new();
    }
    let eave = (2.0 * s - out).max(-r);
    let reach = if eave > -r { out } else { r + 2.0 * s };
    let mut pts = vec![[0.0, -r], [-out, -r], [-out, eave], [-reach, eave], [-s, s], [0.0, 0.0]];
    pts.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9);
    vec![polygon(&pts)]
}

/// The heights of a clamp's two screws: half way along each bore, unless the head's pocket (`head`
/// across, when the head is sunk) would come within two lines (`line` wide) of the bed chamfer's
/// top below it or of the sleeve's top above it; then as far in as that. A 5 mm bore's M3 head
/// pocket, half way along its 7.5 mm, ran out 0.4 mm over the bed, on the chamfer's top: the open
/// pocket's floor would end in a knife edge there.
///
/// The two pockets also keep two lines between them: A's top and B's bottom. Where pushing them
/// in would close that, they part again as far as the room between the ends allows, A nearer its
/// bore's middle; with no such room (a length typed shorter than [`clamp_room`]), the middles.
pub(crate) fn clamp_screw_heights(plan: &Plan, line: f64, head: f64, sunk: bool) -> [f64; 2] {
    let mid = [plan.depths[0] / 2.0, plan.length - plan.depths[1] / 2.0];
    if !sunk {
        return mid;
    }
    let (below, above) = clamp_pocket(plan, head);
    let low = below + plan.chamfer + 2.0 * line;
    let high = plan.length - above - 2.0 * line;
    let sep = below + above + 2.0 * line;
    let a = mid[0].max(low).min(plan.depths[0]);
    let b = mid[1].min(high).max(plan.length - plan.depths[1]);
    if b - a >= sep - 1e-9 {
        return [a, b];
    }
    let b = (a + sep).min(high);
    if b - sep >= low.min(a) - 1e-9 {
        return [b - sep, b];
    }
    mid
}

/// A clamp screw's head pocket's reach below and above its axis: the teardrop's round, and its
/// point or flat top.
fn clamp_pocket(plan: &Plan, head: f64) -> (f64, f64) {
    let r = head / 2.0;
    let tip = if head < 5.0 { Tip::Pointed } else { Tip::Truncated };
    (r, omicore::kit::teardrop_top(r, tip, plan.layer / 2.0))
}

/// The length a clamp needs for [`clamp_screw_heights`] to keep its two sunk head pockets two
/// lines apart and two lines from the bed chamfer's top and from the sleeve's top: pocket A as
/// low as it may go, B two lines over it.
pub(crate) fn clamp_room(plan: &Plan, line: f64, head: f64) -> f64 {
    let (below, above) = clamp_pocket(plan, head);
    let a = (plan.depths[0] / 2.0).max(below + plan.chamfer + 2.0 * line).min(plan.depths[0]);
    a + below + 2.0 * above + 4.0 * line
}

/// A clamp's screw head as drawn (the hole compensation on its counterbore), and whether it is
/// sunk into the sleeve's side, which it is where the side leaves more than one and a half
/// screw diameters to the screw's axis. None for a coupling with no clamp screws.
pub(crate) fn clamp_head(plan: &Plan) -> Option<(f64, bool)> {
    let s = plan.screw.filter(|_| plan.kind == Kind::Clamp)?;
    let r = plan.radius;
    let x = plan.bores[0].reach().max(plan.bores[1].reach()) + 0.8 + s.clear / 2.0;
    let side = (r * r - x * x).max(0.0).sqrt();
    let head = hardware::counterbore(s.size, Head::Iso4762).map_or(2.0 * s.size.diameter(), |c| c.diameter) + plan.comp;
    Some((head, side - 1.5 * s.size.diameter() > 0.0))
}

/// The sleeve: bore A from the bottom, bore B from the top, a set screw onto each; or, a clamp,
/// split along +X and squeezed by a screw across each bore.
fn build_sleeve(run: &mut Run, ctx: &Ctx, plan: &Plan, name: &str, out: &mut Value) -> Result<(), Failure> {
    let r = plan.radius;
    extrude(run, name, "body", Plane::Across(0.0), &[circle([0.0, 0.0], r)], plan.length, Op::New, json!({}))?;
    bore_cut(run, name, "bore A", &plan.bores[0], 0.0, plan.depths[0], false, true)?;
    bore_cut(run, name, "bore B", &plan.bores[1], plan.length, plan.depths[1], true, false)?;
    bed_chamfer(run, name, r, plan.chamfer)?;
    let zs = [plan.depths[0] / 2.0, plan.length - plan.depths[1] / 2.0];
    if let Some(s) = plan.screw {
        if plan.kind == Kind::Clamp {
            let slit = 1.0;
            extrude(run, name, "slit", Plane::Across(-0.5), &[rect([0.0, -slit / 2.0], [r + 1.0, slit / 2.0])], plan.length + 1.0, Op::Cut, json!({}))?;
            let reach = plan.bores[0].reach().max(plan.bores[1].reach());
            let x = reach + 0.8 + s.clear / 2.0;
            let side = (r * r - x * x).sqrt();
            let head = hardware::counterbore(s.size, Head::Iso4762).map_or(2.0 * s.size.diameter(), |c| c.diameter) + plan.comp;
            let nut = Nut::Iso4032.dims(s.size).map_or(2.0 * s.size.diameter(), |n| n.across_flats);
            let pocket = hardware::pocket_width(nut, NutEntry::Face) + plan.comp;
            let nut_h = Nut::Iso4032.dims(s.size).map_or(0.8 * s.size.diameter(), |n| n.height);
            let tip = |d: f64| if d < 5.0 { Tip::Pointed } else { Tip::Truncated };
            let tear = |d: f64, at: P| moved(&teardrop(d / 2.0, tip(d), plan.layer / 2.0), Move::at(0.0, at));
            let sink = (side - 1.5 * s.size.diameter()).max(0.0);
            let zs = clamp_screw_heights(plan, ctx.printer.line, head, sink > 0.0);
            for (k, &z) in zs.iter().enumerate() {
                let tag = if k == 0 { "A" } else { "B" };
                // Clear through the +Y jaw and across the slit, its head sunk from the side; the nut
                // in the −Y jaw, a flat on top.
                extrude(run, name, &format!("clamp screw {tag}"), Plane::Facing(FRAC_PI_2, r + 0.5), &tear(s.clear, [-x, z]), 2.0 * (r + 0.5), Op::Cut, json!({"direction": "negative"}))?;
                if sink > 0.0 {
                    extrude(run, name, &format!("clamp head {tag}"), Plane::Facing(FRAC_PI_2, r + 0.5), &tear(head, [-x, z]), r + 0.5 - side + sink, Op::Cut, json!({"direction": "negative"}))?;
                    let opening = head_pocket_side(head / 2.0, r + 1.0 - x);
                    if !opening.is_empty() {
                        extrude(run, name, &format!("clamp head {tag} side"), Plane::Facing(FRAC_PI_2, r + 0.5), &moved(&opening, Move::at(0.0, [-x, z])), r + 0.5 - side + sink, Op::Cut, json!({"direction": "negative"}))?;
                    }
                }
                extrude(run, name, &format!("clamp nut {tag}"), Plane::Facing(-FRAC_PI_2, r + 0.5), &moved(&flat_top_hex(pocket), Move::at(0.0, [x, z])), r + 0.5 - side + nut_h + 0.3, Op::Cut, json!({"direction": "negative"}))?;
            }
            out["clamp"] = json!({"screw": s.size.name(), "slit_mm": slit, "screw_from_axis_mm": round(x)});
        } else {
            for (k, &z) in zs.iter().enumerate() {
                set_screw(run, name, &format!("set screw {}", if k == 0 { "A" } else { "B" }), &s, r, &plan.bores[k], z)?;
            }
        }
    }
    let at = (plan.bores[0].reach() + plan.chamfer + r) / 2.0 + 0.25;
    // Clear of the clamp's slit along +X: on −X.
    run.print_face([-round(at), 0.0, 0.0])?;
    let reach = plan.bores[0].reach().max(plan.bores[1].reach());
    let shaft = plan.bores[0].size.max(plan.bores[1].size) / 2.0;
    let mut g = ctx.grain("standing on bore A's end").load(ctx.hub_twist(grain::twist("the sleeve", grain::Z), reach, r, shaft)).load(grain::hoop("the bores", grain::Z));
    if plan.kind == Kind::Clamp {
        g = g.load(grain::bend("the jaws either side of the slit", grain::X)).load(grain::press("the jaws under the clamp screws", grain::Y));
    } else if plan.screw.is_some() {
        g = g.load(grain::thread("the set screws' thread", grain::Y));
    }
    run.layers(g);
    Ok(())
}

/// A jaw, dog or Oldham hub, standing on its bore's end: its base with the bore through it, and
/// on top the jaws, the dogs or the tongue. Hub B's jaws sit between hub A's once it is turned
/// over.
fn build_hub(run: &mut Run, ctx: &Ctx, plan: &Plan, name: &str, end: usize, _out: &mut Value) -> Result<(), Failure> {
    let r = plan.radius;
    let top = plan.base;
    extrude(run, name, "base", Plane::Across(0.0), &[circle([0.0, 0.0], r)], top, Op::New, json!({}))?;
    // The bore through the base before what stands on it: an Oldham's tongue then roofs it at the
    // base's top. Cut after, it ran half a millimetre on into the tongue's root, and where the
    // tongue's side lay within a line of the bore's flat it left a sliver of wall (#82).
    let bore = &plan.bores[end];
    bore_cut(run, name, "bore", bore, 0.0, plan.base + 0.5, false, false)?;
    match plan.kind {
        Kind::Oldham => {
            let (w, h) = (plan.tongue[0], plan.tongue[1]);
            // Along X on hub A, along Y on hub B; turned over, B's runs along −Y, still Y.
            let turn = if end == 0 { 0.0 } else { FRAC_PI_2 };
            let x = (r * r - (w / 2.0).powi(2)).sqrt() - 0.3;
            let bar = moved(&[polygon(&tidy(&[[-x, -w / 2.0], [x, -w / 2.0], [x, w / 2.0], [-x, w / 2.0]]))], Move::turn(turn));
            extrude(run, name, "tongue", Plane::Across(top), &bar, h, Op::Join, json!({}))?;
        }
        _ => {
            let n = plan.jaws;
            let pitch = 2.0 * PI / f64::from(n);
            // Jaws take most of their share; dogs leave a degree of play either side, jaws the
            // spider's arms.
            let width = if plan.kind == Kind::Jaw { JAW_SHARE * pitch / 2.0 } else { pitch / 2.0 - DOG_PLAY.to_radians() };
            let phase = if end == 0 { 0.0 } else { pitch / 2.0 };
            let pieces: Vec<Piece> = (0..n).flat_map(|k| sector(plan.jaw_inner, r, phase + pitch * f64::from(k), width)).collect();
            extrude(run, name, if plan.kind == Kind::Jaw { "jaws" } else { "dogs" }, Plane::Across(top), &pieces, plan.jaw_height, Op::Join, json!({}))?;
        }
    }
    bed_chamfer(run, name, r, plan.chamfer)?;
    if let Some(s) = plan.screw {
        set_screw(run, name, "set screw", &s, r, bore, plan.base / 2.0)?;
    }
    let at = (bore.reach() + plan.chamfer + r) / 2.0;
    run.print_face([-round(at), 0.0, 0.0])?;
    let what = match plan.kind {
        Kind::Oldham => "the tongue",
        Kind::Jaw => "the jaws",
        _ => "the dogs",
    };
    let raised = ctx.against_shaft(grain::bend(what, grain::Z), plan.raised_stress());
    let mut g = ctx.grain("standing on its bore's end").load(ctx.hub_twist(grain::twist("the hub", grain::Z), bore.reach(), r, bore.size / 2.0)).load(grain::hoop("the bore", grain::Z)).load(raised);
    if plan.screw.is_some() {
        g = g.load(grain::thread("the set screw's thread", grain::Y));
    }
    run.layers(g);
    Ok(())
}

/// The stress at the roots of `n` jaws standing from `r0` to `r1`, each `width` radians wide and
/// `height` tall, driving `torque` (N·mm): each takes torque / n at its middle radius, half its
/// height up, which bends its sector root about its radius, θ² (r1³ − r0³) / 18 of section. MPa.
pub fn jaw_stress(torque: f64, n: u32, r0: f64, r1: f64, width: f64, height: f64) -> f64 {
    let force = torque / f64::from(n) / ((r0 + r1) / 2.0);
    let section = width * width * (r1.powi(3) - r0.powi(3)) / 18.0;
    force * height / 2.0 / section
}

/// The stress at the root of an Oldham hub's tongue, `x` either side of the axis, `w` wide and
/// `h` tall, driving `torque` (N·mm): the disc's slot pushes on it in proportion to the distance
/// from the axis, 3 T / 2 x² at its ends, half its height up: 9 T h / 2 x² w². MPa.
pub fn tongue_stress(torque: f64, x: f64, w: f64, h: f64) -> f64 {
    9.0 * torque * h / (2.0 * x * x * w * w)
}

/// A ring sector from `r0` to `r1`, `width` radians wide about the angle `mid`.
fn sector(r0: f64, r1: f64, mid: f64, width: f64) -> Vec<Piece> {
    let (a, b) = (mid - width / 2.0, mid + width / 2.0);
    vec![
        Piece::Line(vec![polar(r0, a), polar(r1, a)]),
        Piece::Arc { c: [0.0, 0.0], a: polar(r1, a), b: polar(r1, b) },
        Piece::Line(vec![polar(r1, b), polar(r0, b)]),
        Piece::Arc { c: [0.0, 0.0], a: polar(r0, a), b: polar(r0, b) },
    ]
}

/// The spider: a ring inside the jaws with an arm in every gap between them, flat, in TPU. Its
/// arms fill the gaps exactly: TPU gives.
fn build_spider(run: &mut Run, ctx: &Ctx, plan: &Plan, name: &str) -> Result<(), Failure> {
    let n = plan.jaws;
    let pitch = 2.0 * PI / f64::from(n);
    let arm = (1.0 - JAW_SHARE) * pitch / 2.0;
    let inner = plan.bores[0].reach().max(plan.bores[1].reach()) + 0.5;
    let ring = plan.jaw_inner;
    let outer = plan.radius - 0.5;
    let h = plan.jaw_height - plan.gap_z;
    // The arms sit between A's jaws (at 0, pitch…) and B's (half a pitch on): at a quarter pitch.
    let mut pieces = Vec::new();
    for k in 0..(2 * n) {
        let mid = pitch / 4.0 + pitch / 2.0 * f64::from(k);
        let (a, b) = (mid - arm / 2.0, mid + arm / 2.0);
        let next = mid + pitch / 2.0 - arm / 2.0;
        pieces.push(Piece::Line(vec![polar(ring, a), polar(outer, a)]));
        pieces.push(Piece::Arc { c: [0.0, 0.0], a: polar(outer, a), b: polar(outer, b) });
        pieces.push(Piece::Line(vec![polar(outer, b), polar(ring, b)]));
        pieces.push(Piece::Arc { c: [0.0, 0.0], a: polar(ring, b), b: polar(ring, next) });
    }
    pieces.push(circle([0.0, 0.0], inner));
    extrude(run, name, "body", Plane::Across(0.0), &pieces, h, Op::New, json!({}))?;
    run.print_face([round((inner + ring) / 2.0), 0.0, 0.0])?;
    run.layers(ctx.grain("flat, in TPU").load(grain::press("the arms, squeezed between the jaws", grain::X)));
    Ok(())
}

/// The Oldham disc: a slot along X across its lower face for hub A's tongue, one along Y across
/// its upper face for hub B's; printed flat, the lower slot is a short bridge.
fn build_disc(run: &mut Run, ctx: &Ctx, plan: &Plan, name: &str) -> Result<(), Failure> {
    let r = plan.radius;
    let t = plan.disc;
    let depth = plan.tongue[1] + 0.3;
    extrude(run, name, "body", Plane::Across(0.0), &[circle([0.0, 0.0], r)], t, Op::New, json!({}))?;
    let w = plan.slot / 2.0;
    extrude(run, name, "lower slot", Plane::Across(-0.5), &[rect([-r - 1.0, -w], [r + 1.0, w])], depth + 0.5, Op::Cut, json!({}))?;
    extrude(run, name, "upper slot", Plane::Across(t - depth), &[rect([-w, -r - 1.0], [w, r + 1.0])], depth + 0.5, Op::Cut, json!({}))?;
    // On the bottom face, beside the slot.
    run.print_face([0.0, round((w + r) / 2.0), 0.0])?;
    // Flat: the slots' walls stand in it, and the torque passes from the lower slot's to the upper's
    // through the layers of the web between them.
    let shaft = plan.bores[0].size.max(plan.bores[1].size) / 2.0;
    run.layers(ctx.grain("flat").load(grain::bend("the slots' walls", grain::X)).load(ctx.hub_twist(grain::twist("the web between the slots", grain::Z), 0.0, r, shaft)));
    Ok(())
}

/// A dogbone's cup, standing, mouth up: the shaft's bore under a floor, the cavity the ball plunges
/// in, two slots for its pin along ±Y (round holes on a CVD's), and the mouth opened for the angle.
pub(crate) fn build_cup(run: &mut Run, ctx: &Ctx, plan: &Plan, b: &Bone, end: usize, cvd: bool) -> Result<(), Failure> {
    let name = run.body();
    let r = b.cup_out;
    extrude(run, &name, "body", Plane::Across(0.0), &[circle([0.0, 0.0], r)], b.height, Op::New, json!({}))?;
    let bore = &plan.bores[end];
    let depth = b.floor - bore.reach() - 1.0;
    bore_cut(run, &name, "bore", bore, 0.0, depth, false, true)?;
    // The cavity, from the floor to the mouth; then the mouth, flaring at the max angle from where
    // the bone leaning that far with the ball deepest meets the round.
    extrude(run, &name, "cavity", Plane::Across(b.floor), &[circle([0.0, 0.0], b.cavity)], b.height - b.floor + 0.5, Op::Cut, json!({}))?;
    if b.mouth > b.cavity + 1e-3 {
        revolve(run, &name, "mouth", &[[0.0, b.flare], [b.cavity, b.flare], [b.mouth, b.height], [b.mouth, b.height + 0.5], [0.0, b.height + 0.5]], Op::Cut)?;
    }
    if cvd {
        // Round holes for the pin, along Y: across the cup, teardrops pointing up.
        let d = b.pin + plan.sliding;
        let tear = moved(&teardrop(d / 2.0, if d < 5.0 { Tip::Pointed } else { Tip::Truncated }, plan.layer / 2.0), Move::at(0.0, [0.0, b.ball_at]));
        extrude(run, &name, "pin holes", Plane::Facing(FRAC_PI_2, r + 0.5), &tear, 2.0 * r + 1.0, Op::Cut, json!({"direction": "negative"}))?;
    } else {
        let w = b.slot_width / 2.0;
        extrude(run, &name, "slots", Plane::Across(b.slot_bottom), &[rect([-w, -r - 1.0], [w, r + 1.0])], b.height - b.slot_bottom + 0.5, Op::Cut, json!({}))?;
    }
    bed_chamfer(run, &name, r, plan.chamfer)?;
    if let Some(s) = plan.screw {
        set_screw(run, &name, "set screw", &s, r, bore, depth / 2.0)?;
    }
    let at = (bore.reach() + plan.chamfer + r) / 2.0;
    run.print_face([-round(at), 0.0, 0.0])?;
    run.layers(cup_grain(ctx, plan, b, bore, cvd));
    Ok(())
}

/// A cup's grain, standing mouth up: its body twisted about its axis, at the printed bone's torque
/// (the bone is what it drives); its prongs between the slots bent and twisted by the pin, or a
/// CVD's pin holes lying in the layers; its bore; its set screw.
fn cup_grain(ctx: &Ctx, plan: &Plan, b: &Bone, bore: &Bore, cvd: bool) -> Grain {
    let mut g = ctx.grain("standing on its bore's end, mouth up").load(ctx.hub_twist(grain::twist("the cup", grain::Z), b.cavity.max(bore.reach()), b.cup_out, b.bone / 2.0)).load(grain::hoop("the bore", grain::Z));
    if cvd {
        let d = b.pin + plan.sliding;
        g = g.load(ctx.walled(grain::hoop("the pin's holes", grain::Y), b.height - b.ball_at - d / 2.0));
    } else {
        g = g.load(ctx.against_shaft(grain::bend("the prongs between the slots", grain::Z), prong_stress(b)));
    }
    if plan.screw.is_some() {
        g = g.load(grain::thread("the set screw's thread", grain::Y));
    }
    g
}

/// The stress at the root of a cup's prong, the slots' bottom, while the printed bone carries its
/// allowable torque: the pin pushes each prong's end square to the slot, a force torque / 2 r at
/// the middle of the wall r out, as high over the root as the pin rides at full droop. That bends
/// the prong, a half ring beside the slot (its section summed on a grid: the moment over its
/// section's modulus about its centroid), and twists it by half the torque (an open section,
/// 3 T / Σ b t²); the two stresses are added, on the safe side. MPa.
pub fn prong_stress(b: &Bone) -> f64 {
    let torque = printed_torque(b.bone);
    let (ri, ro, w) = (b.cavity, b.cup_out, b.slot_width / 2.0);
    let rc = (ri + ro) / 2.0;
    let force = torque / (2.0 * rc);
    let arm = (b.ball_at + b.plunge / 2.0 - b.slot_bottom).max(0.0);
    // The prong on +X: x from the slot's side out, y either side.
    let n = 200;
    let step = 2.0 * ro / f64::from(n);
    let cells: Vec<(f64, f64)> = (0..n)
        .flat_map(|i| (0..n).map(move |j| (-ro + (f64::from(i) + 0.5) * step, -ro + (f64::from(j) + 0.5) * step)))
        .filter(|&(x, y)| x > w && (ri..=ro).contains(&x.hypot(y)))
        .collect();
    let area = cells.len() as f64 * step * step;
    let xc = cells.iter().map(|c| c.0).sum::<f64>() * step * step / area;
    let inertia: f64 = cells.iter().map(|c| (c.0 - xc).powi(2)).sum::<f64>() * step * step;
    let far = cells.iter().map(|c| (c.0 - xc).abs()).fold(0.0, f64::max);
    let bending = force * arm * far / inertia;
    let wall = ro - ri;
    let length = PI * rc - 2.0 * w;
    let twist = 3.0 * (torque / 2.0) / (length * wall * wall);
    bending + twist
}

/// The bone, drawn along its own Z from ball centre to ball centre and printed lying on a flat
/// along it (+Y up): its shaft, a ball at each end, flattened with it, and the pin holes through
/// the balls, upright as it prints.
fn build_bone(run: &mut Run, ctx: &Ctx, b: &Bone) -> Result<(), Failure> {
    let name = run.body();
    let r = b.bone / 2.0;
    extrude(run, &name, "shaft", Plane::Across(0.0), &[circle([0.0, 0.0], r)], b.length, Op::New, json!({}))?;
    let rb = b.ball / 2.0;
    for (k, z) in [0.0, b.length].into_iter().enumerate() {
        let ball = [Piece::Arc { c: [0.0, z], a: [0.0, z - rb], b: [0.0, z + rb] }, Piece::Line(vec![[0.0, z + rb], [0.0, z - rb]])];
        revolve_pieces(run, &name, &format!("ball {}", k + 1), &ball, Op::Join)?;
    }
    let big = rb + 1.0;
    extrude(run, &name, "flat", Plane::Across(-rb - 1.0), &[rect([-big, -big], [big, b.bed])], b.length + b.ball + 2.0, Op::Cut, json!({}))?;
    for (k, z) in [0.0, b.length].into_iter().enumerate() {
        extrude(run, &name, &format!("pin hole {}", k + 1), Plane::Facing(FRAC_PI_2, rb + 0.5), &[circle([0.0, z], b.pin_hole / 2.0)], 2.0 * rb + 1.0, Op::Cut, json!({"direction": "negative"}))?;
    }
    run.print_face([0.0, round(b.bed), round(b.length / 2.0)])?;
    run.layers(ctx.grain("lying on a flat along it").up(grain::Y).load(grain::twist("the bone", grain::Z)).load(grain::hoop("the pins' holes", grain::Y)));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan_of(v: Value) -> Result<Plan, Failure> {
        let e = entry();
        let p = Params::check(&e, &v).unwrap();
        plan(&p, &Ctx::defaults())
    }

    #[test]
    fn a_sleeve_holds_both_bores_and_their_set_screws() {
        let p = plan_of(json!({})).unwrap();
        // D 5 and hex 6 at 1/10: 1.5 bores deep each, and a millimetre between.
        assert_eq!(p.depths, [7.5, 9.0]);
        assert!((p.length - 17.5).abs() < 1e-9);
        let s = p.screw.unwrap();
        assert_eq!(s.size, Size::M3);
        assert!(p.radius >= p.bores[1].reach() + 1.2 * 3.0 - 1e-9);
    }

    #[test]
    fn a_set_screw_cuts_to_the_flat_and_0_3_mm_past_it_not_to_the_bores_reach() {
        // The screw is drawn from 0.5 mm outside the part, in along -Y: its cut ends this far
        // from the axis. A D's flat and a hex's flat are nearer the axis than the bore's reach,
        // and the cut must stop 0.3 mm beyond the flat, not beyond the reach.
        use crate::tests::{build, Fake};
        let cuts = |v: Value, outside: f64| {
            let mut h = Fake::default();
            build(&mut h, "coupling", v).unwrap();
            h.args("solid.extrude")
                .into_iter()
                .filter(|a| a["name"].as_str().is_some_and(|n| n.contains("set screw")))
                .map(|a| outside + 0.5 - a["distance"].as_f64().unwrap())
                .collect::<Vec<f64>>()
        };
        // A sleeve with a D bore in A and a hex bore in B (the defaults).
        let v = json!({});
        let p = plan_of(v.clone()).unwrap();
        let ends = cuts(v, p.radius);
        assert_eq!(ends.len(), 2, "{ends:?}");
        for (end, bore) in ends.iter().zip(&p.bores) {
            let flat = bore.wall(FRAC_PI_2, 0.0);
            assert!(flat < bore.reach() - 0.1, "{:?}: the flat is not nearer than the reach", bore.shape);
            assert!((end - (flat - 0.3)).abs() < 2e-3, "{:?}: the cut ends {end} from the axis, the flat is at {flat}", bore.shape);
        }
        // A dogbone's cup with a D bore.
        let v = json!({"kind": "dogbone", "bore_a_shape": "d"});
        let p = plan_of(v.clone()).unwrap();
        let ends = cuts(v, p.bone.as_ref().unwrap().cup_out);
        assert!(!ends.is_empty());
        let flat = p.bores[0].wall(FRAC_PI_2, 0.0);
        assert!(flat < p.bores[0].reach() - 0.1);
        assert!(ends.iter().any(|e| (e - (flat - 0.3)).abs() < 2e-3), "{ends:?} against the flat at {flat}");
    }

    #[test]
    fn a_clamp_has_room_for_its_screw_heads() {
        let p = plan_of(json!({"kind": "clamp", "bore_a_shape": "round", "bore_b_shape": "round"})).unwrap();
        let s = p.screw.unwrap();
        let x = p.bores[0].reach().max(p.bores[1].reach()) + 0.8 + s.clear / 2.0;
        assert!(p.radius > x + 2.5);
    }

    #[test]
    fn a_clamps_head_pockets_open_out_of_its_side_and_keep_two_lines_to_its_ends() {
        use crate::tests::{build, Fake};
        let ctx = Ctx::defaults();
        let line = ctx.printer.line;
        let p = plan_of(json!({"kind": "clamp"})).unwrap();
        let s = p.screw.unwrap();
        let head = hardware::counterbore(s.size, Head::Iso4762).unwrap().diameter + p.comp;
        let r = head / 2.0;
        // The 5 mm bore's M3 head pocket, 6.7 across, half way along its 7.5 mm bore, ran 0.4
        // over the bed, on the 0.4 chamfer's top: it rises to 0.84 over that, 4.59 up. Bore B's
        // keeps the middle of its 9, 13 up: its flat top, 3.45 over it, leaves 1.05 to the top.
        let z = clamp_screw_heights(&p, line, head, true);
        assert!((r - 3.35).abs() < 1e-9 && (p.chamfer - 0.4).abs() < 1e-9, "{r} {}", p.chamfer);
        assert!((z[0] - 4.59).abs() < 1e-9 && (z[1] - 13.0).abs() < 1e-9, "{z:?}");
        assert!(z[0] - r - p.chamfer >= 2.0 * line - 1e-9);
        assert!(p.length - (z[1] + omicore::kit::teardrop_top(r, Tip::Truncated, p.layer / 2.0)) >= 2.0 * line - 1e-9);
        // Not sunk: the middles, as before.
        assert_eq!(clamp_screw_heights(&p, line, head, false), [3.75, 13.0]);
        // The opening, about the screw's axis: its floor at the round's bottom out past the side,
        // its roof down at 45° from where the teardrop's side touches the round.
        let out = 5.0;
        let side = head_pocket_side(r, out);
        let pts: Vec<[f64; 2]> = side.iter().flat_map(|p| p.sample(0.1)).collect();
        assert!(pts.iter().any(|q| (q[0] + out).abs() < 1e-9 && (q[1] + r).abs() < 1e-9), "{pts:?}");
        let t = r * std::f64::consts::FRAC_1_SQRT_2;
        let eave = pts.iter().filter(|q| (q[0] + out).abs() < 1e-9).map(|q| q[1]).fold(f64::MIN, f64::max);
        assert!((eave - (2.0 * t - out)).abs() < 1e-9, "{eave}");
        assert!(head_pocket_side(r, r).is_empty());
        // Built: each pocket's side cut right after its pocket, out a millimetre past the sleeve.
        let mut h = Fake::default();
        build(&mut h, "coupling", json!({"kind": "clamp"})).unwrap();
        let names: Vec<String> = h.args("solid.extrude").iter().filter_map(|a| a["name"].as_str().map(String::from)).collect();
        for tag in ["A", "B"] {
            let at = names.iter().position(|n| n.ends_with(&format!("clamp head {tag}"))).unwrap();
            assert!(names[at + 1].ends_with(&format!("clamp head {tag} side")), "{names:?}");
        }
    }

    #[test]
    fn a_clamps_two_head_pockets_keep_two_lines_apart_on_small_bores() {
        use crate::tests::{build, Fake};
        let line = Ctx::defaults().printer.line;
        // (bores, the sleeve's length on main, its length now, the screws' heights now): main put
        // the screws half way along each bore, its pockets 0.90 apart on 2/2 and 3/3, 0.45 on 3/5,
        // 0.20 on 4/4; pushed in from the ends alone they overlapped. Each sleeve that had no room
        // grows between its bores, as little as keeps them two lines apart.
        let cases = [
            ((2.0, 2.0), 11.0, 13.12, [3.74, 9.68]),
            ((3.0, 3.0), 11.0, 13.12, [3.74, 9.68]),
            ((4.0, 4.0), 13.0, 16.52, [4.59, 12.23]),
            ((3.0, 5.0), 13.5, 16.52, [4.59, 12.23]),
            ((5.0, 5.0), 16.0, 16.52, [4.59, 12.23]),
            ((5.0, 6.0), 17.5, 17.5, [4.59, 13.0]),
            ((25.0, 25.0), 76.0, 76.0, [18.75, 57.25]),
        ];
        for ((a, b), main_len, len, z) in cases {
            for shape in ["round", "hex"] {
                for n in [5.0, 10.0, 28.0] {
                    let ctx = Ctx { scale: omicore::settings::Scale { n }, ..Ctx::defaults() };
                    let e = entry();
                    let v = json!({"kind": "clamp", "bore_a": a, "bore_b": b, "bore_a_shape": shape, "bore_b_shape": shape});
                    let p = plan(&Params::check(&e, &v).unwrap(), &ctx).unwrap();
                    assert!((p.length - len).abs() < 1e-9, "{a}/{b} {shape} 1/{n}: {} (main {main_len})", p.length);
                    let (head, sunk) = clamp_head(&p).unwrap();
                    assert!(sunk, "{a}/{b}");
                    let got = clamp_screw_heights(&p, line, head, true);
                    assert!((got[0] - z[0]).abs() < 0.005 && (got[1] - z[1]).abs() < 0.005, "{a}/{b} {shape} 1/{n}: {got:?}");
                    assert!(p.warnings.iter().all(|w| !w.contains("head pockets")), "{:?}", p.warnings);
                }
            }
            // Built: the pockets' outlines, pocket and opening, drawn about each screw (y up).
            let mut h = Fake::default();
            build(&mut h, "coupling", json!({"kind": "clamp", "bore_a": a, "bore_b": b})).unwrap();
            let p = plan_of(json!({"kind": "clamp", "bore_a": a, "bore_b": b})).unwrap();
            let span = |tag: &str| {
                let ys: Vec<f64> = h.sketches().iter().filter_map(|s| s["name"].as_str()).filter(|n| n.ends_with(&format!("clamp head {tag} profile")) || n.ends_with(&format!("clamp head {tag} side profile"))).flat_map(|n| h.sketch(n).unwrap().iter().flat_map(|q| q.sample(0.05)).map(|q| q[1]).collect::<Vec<_>>()).collect();
                assert!(!ys.is_empty(), "{a}/{b} {tag}");
                (ys.iter().cloned().fold(f64::MAX, f64::min), ys.iter().cloned().fold(f64::MIN, f64::max))
            };
            let (a_lo, a_hi) = span("A");
            let (b_lo, b_hi) = span("B");
            assert!(a_lo - p.chamfer >= 2.0 * line - 0.01, "{a}/{b}: pocket A {a_lo} over the chamfer's top {}", p.chamfer);
            assert!(b_lo - a_hi >= 2.0 * line - 0.01, "{a}/{b}: pockets {a_hi} to {b_lo}");
            assert!(p.length - b_hi >= 2.0 * line - 0.01, "{a}/{b}: pocket B {b_hi} under the top {}", p.length);
            // Each screw still in its own bore's length.
            assert!(z[0] <= p.depths[0] + 1e-9 && z[1] >= p.length - p.depths[1] - 1e-9, "{a}/{b} {z:?} {:?}", p.depths);
        }
        // A length typed shorter than the pockets need: built as typed, at the bores' middles,
        // with a warning.
        let p = plan_of(json!({"kind": "clamp", "bore_a": 4, "bore_b": 4, "length": 13})).unwrap();
        assert_eq!(p.length, 13.0);
        assert_eq!(clamp_screw_heights(&p, line, clamp_head(&p).unwrap().0, true), [3.0, 10.0]);
        assert!(p.warnings.iter().any(|w| w.contains("16.52 keeps them apart")), "{:?}", p.warnings);
    }

    #[test]
    fn an_oldham_hubs_bore_goes_through_its_base_before_its_tongue_roofs_it() {
        use crate::tests::{build, Fake};
        let mut h = Fake::default();
        build(&mut h, "coupling", json!({"kind": "oldham"})).unwrap();
        let names: Vec<String> = h.args("solid.extrude").iter().filter_map(|a| a["name"].as_str().map(String::from)).collect();
        for hub in ["hub A", "hub B"] {
            let at = |what: &str| names.iter().position(|n| n.contains(hub) && n.ends_with(what)).unwrap();
            assert!(at(" bore") < at(" tongue"), "{names:?}");
        }
    }

    #[test]
    fn a_dogbone_stays_engaged_at_full_droop_and_clear_at_full_bump() {
        // 12 mm of plunge at 30° would open the mouth under the ball's centre at mid plunge.
        assert!(matches!(plan_of(json!({"kind": "dogbone", "plunge": 12, "max_angle": 30})), Err(Failure::Input("max_angle", _))));
        for (plunge, angle) in [(6.0, 25.0), (2.0, 10.0), (12.0, 15.0)] {
            let p = plan_of(json!({"kind": "dogbone", "plunge": plunge, "max_angle": angle})).unwrap();
            let b = p.bone.unwrap();
            // Out by half the plunge, the pin is still under the mouth by a pin's width.
            assert!(b.height - (b.ball_at + b.plunge / 2.0) - b.pin / 2.0 >= b.pin / 2.0 - 1e-9);
            // In by half the plunge, the pin stops short of the slot's end.
            assert!(b.ball_at - b.plunge / 2.0 - b.pin / 2.0 >= b.slot_bottom);
            // The mouth lets the bone lean as far as asked.
            assert!(b.angle_room >= angle - 1e-6, "{angle}: {}", b.angle_room);
            assert!(b.mouth <= b.cup_out - 0.8);
        }
    }

    #[test]
    fn refusals_name_the_field() {
        let field = |v: Value| match plan_of(v) {
            Err(Failure::Input(f, _)) => f,
            other => panic!("{other:?}"),
        };
        assert_eq!(field(json!({"outside": 6})), "outside");
        assert_eq!(field(json!({"length": 10})), "length");
        assert_eq!(field(json!({"kind": "jaw", "length": 10})), "length");
        assert_eq!(field(json!({"kind": "dogbone", "ball": 5, "bone": 5})), "ball");
        assert_eq!(field(json!({"kind": "dogbone", "pin": 5})), "pin");
        assert_eq!(field(json!({"bore_b_shape": "d", "bore_b_flat": 1})), "bore_b_flat");
    }

    #[test]
    fn the_bone_leans_as_far_as_its_cup_lets_it_and_no_further() {
        // The cup as drawn: a round cavity, and a mouth cut from where it starts to widen to its
        // rim. The bone pivots about its ball's centre; leaning β, its edge is h tan β + (bone / 2)
        // / cos β out from the cup's axis at a height h over that centre, and must stay inside the
        // cup up to the rim. The reply's angle room holds with the ball in by half the plunge,
        // where it is least, and is at least the angle asked; a CVD's pin keeps its ball at mid
        // plunge in cup A, and its joint turns as far as the cup lets it there.
        use crate::tests::{build, Fake};
        for (kind, plunge, angle) in [("dogbone", 6.0, 25.0), ("cvd", 6.0, 25.0), ("dogbone", 8.0, 25.0), ("dogbone", 2.0, 10.0), ("dogbone", 12.0, 15.0), ("cvd", 4.0, 35.0)] {
            let v = json!({"kind": kind, "plunge": plunge, "max_angle": angle});
            let b = plan_of(v.clone()).unwrap().bone.unwrap();
            let mut h = Fake::default();
            let out = build(&mut h, "coupling", v.clone()).unwrap();
            let cup = format!("{} cup A {}", if kind == "cvd" { "CVD" } else { "Dogbone" }, short(2.0 * b.cup_out));
            let cavity = match h.sketch(&format!("{cup} cavity profile")).unwrap()[..] {
                [Piece::Circle { r, .. }] => r,
                ref other => panic!("{other:?}"),
            };
            let mut mouth: Vec<P> = h.sketch(&format!("{cup} mouth profile")).unwrap_or_default().iter().flat_map(|q| q.sample(0.1)).filter(|q| q[0] > 1e-9 && q[1] <= b.height + 1e-9).collect();
            mouth.sort_by(|p, q| p[1].total_cmp(&q[1]));
            let inside = |z: f64| match (mouth.first(), mouth.last()) {
                (Some(a), Some(c)) if z > a[1] && c[1] > a[1] => a[0] + (z - a[1]) * (c[0] - a[0]) / (c[1] - a[1]),
                _ => cavity,
            };
            let fits = |lean: f64, centre: f64| {
                let beta = lean.to_radians();
                (0..=4000).all(|k| {
                    let z = centre + (b.height - centre) * f64::from(k) / 4000.0;
                    (z - centre) * beta.tan() + b.bone / 2.0 / beta.cos() <= inside(z) + 1e-6
                })
            };
            let room = out["checks"]["angle_room_deg"].as_f64().unwrap();
            let deepest = b.ball_at - b.plunge / 2.0;
            assert!(room >= angle - 1e-6, "{v}: the cup lets the bone lean {room}°");
            assert!(fits(room - 0.01, deepest), "{v}: leaning {room}° in by half the plunge, the bone's edge leaves the cup");
            assert!(!fits(room + 0.05, deepest), "{v}: the bone leans past {room}°");
            if kind == "cvd" {
                let limits = h.args("joint.as_built").into_iter().find_map(|j| j.get("limits").cloned()).unwrap();
                let most = limits[0][1].as_f64().unwrap();
                assert_eq!(limits[0][0].as_f64().unwrap(), -most);
                assert!(most >= angle - 1e-6 && fits(most - 0.01, b.ball_at) && !fits(most + 0.05, b.ball_at), "{v}: the pin's joint turns to {most}°");
            }
        }
    }

    #[test]
    fn a_sector_closes_on_itself() {
        let s = sector(2.0, 5.0, 0.3, 0.5);
        let ends: Vec<(P, P)> = s.iter().filter_map(Piece::ends).collect();
        assert_eq!(ends.len(), 4);
        let near = |a: P, b: P| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-9;
        // Each piece meets two others at its ends.
        for (a, b) in &ends {
            assert!(ends.iter().filter(|(c, d)| near(*a, *c) || near(*a, *d)).count() >= 2);
            assert!(ends.iter().filter(|(c, d)| near(*b, *c) || near(*b, *d)).count() >= 2);
        }
    }
}
