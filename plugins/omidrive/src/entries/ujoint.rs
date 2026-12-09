//! The universal joint: a single Cardan joint, or a double one with a centre yoke, printed in place
//! and lying on its side, as the shafts it joins print.
//!
//! The parts lie on one flat, the joint's axis along it, with the two pin axes at 45° either side
//! of up: every ear then leans 45°, and so does every pin, so nothing hangs. The cross is a square
//! ring standing on a corner: its two upper sides carry pins out into the upper ears, and the lower
//! ears carry pins in, through holes in its lower sides, so no pin starts in the air. With bought
//! pins (steel or 1.75 mm filament) the ring and every ear have holes instead, the ring's a press
//! fit, the ears' a sliding one, and four short pins go in from outside once it is printed.

use super::{
    bore_fields, bore_of, check_flat, circle, extrude, place_fields, readme, round, shape_key, short, warn, BoreKeys, Ctx, Op,
};
use crate::cardan;
use crate::{Failure, Host};
use omicore::bore::Bore;
use omicore::grain;
use omicore::kit;
use omicore::hardware::{self, Size};
use omicore::model::{Place, Run, V3};
use omicore::outline::{polygon, Piece};
use omicore::schema::{choice, num, opt, Entry, Opt, Params, When};
use omicore::shaft::{lying_bore, Section, Profile};
use omicore::sketch::Plane;
use serde_json::{json, Value};
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4, SQRT_2};

const KINDS: [Opt; 2] = [
    opt("single", "Single").tip("Two yokes and a cross: its output speeds up and slows down twice a turn when bent").image("pictures/ujoint-single.png"),
    opt("double", "Double (with a centre yoke)").tip("Two joints sharing a centre yoke, in phase: bent equally, each cancels the other's ripple").image("pictures/ujoint-double.png"),
];

const PINS: [Opt; 3] = [
    opt("in_place", "Printed in place").tip("Printed assembled, the cross's pins in their ears with the printer's gap: break it free and it turns").image("pictures/pins-in-place.png"),
    opt("filament", "1.75 mm filament").tip("Printed assembled with holes, then four short lengths of 1.75 mm filament pushed in: stiffer than printed pins").image("pictures/pins-filament.png"),
    opt("steel", "Steel pins").tip("Printed assembled with holes, then four steel dowels (or M2/M3 screw shanks) pressed in: the strongest").image("pictures/pins-steel.png"),
];

const FIXES: [Opt; 3] = [
    opt("set_screw", "Set screw").tip("A set screw from the top into each bore, tapping its own thread: on a D, onto the flat").image("pictures/fix-set-screw.png"),
    opt("cross_pin", "Cross pin").tip("A hole straight across each hub, for a pin through the shaft's cross hole (OmiDrive's shaft makes one)").image("pictures/fix-cross-pin.png"),
    opt("none", "None").tip("The bore holds the shaft by its fit, or glue").image("pictures/fix-none.png"),
];

pub(crate) const BORE_A: BoreKeys = BoreKeys { size: "bore_a", shape: "bore_a_shape", flat: "bore_a_flat" };
pub(crate) const BORE_B: BoreKeys = BoreKeys { size: "bore_b", shape: "bore_b_shape", flat: "bore_b_flat" };

pub fn entry() -> Entry {
    let mut f = vec![
        choice("kind", "Kind", "single", &KINDS).help("A single joint, or a double joint whose two halves cancel each other's speed ripple").link(readme::UJOINTS).section("Joint"),
        choice("pins", "Cross pins", "in_place", &PINS).help("How the cross turns in the yokes: printed in place, or on bought pins pushed in afterwards").link(readme::PINS),
        num("pin", "Pin Ø (mm, 0 = from the size)", 0.0, 0.0, 8.0)
            .help("The cross pins' diameter, in mm: printed ones, or the steel dowels you have. 0: a quarter of the outside Ø in half millimetres, at least 2 printed; 2 steel")
            .when(When::NoneOf("pins", &["filament"])),
        num("outside", "Outside Ø (mm, 0 = 2 × bore)", 0.0, 0.0, 60.0)
            .help("The yokes' outside diameter, in mm. 0: twice the larger bore (DIN 808's proportion), and more where the cross and its pins need it"),
        num("length", "Length (mm, 0 = 2.1 × Ø)", 0.0, 0.0, 300.0)
            .help("From end to end, in mm: a single joint 2.1 × its outside Ø by DIN 808; a double one adds its cross spacing. 0: that, or what the bores and the angle need"),
        num("spacing", "Cross spacing (× outside Ø)", 1.25, 1.1, 2.0)
            .help("A double joint's distance between its two crosses, as a share of the outside Ø: 1.1 to 1.4 keeps it short")
            .when(When::Is("kind", "double")),
        num("max_angle", "Max angle (°)", 35.0, 10.0, 50.0)
            .help("The most each cross bends before an ear meets the other yoke's hub: the yokes' ears are made long enough for it. The reply gives the angle the parts allow")
            .link(readme::ANGLES)
            .section("Angles"),
        num("angle", "Bend (°)", 0.0, 0.0, 90.0)
            .help("The bend it runs at, between its two shafts: it is placed bent this far, and the reply gives the speed ripple that makes. 0 places it straight, as it prints. A double joint takes half at each cross"),
        num("rpm", "Speed (rpm, 0 = not given)", 0.0, 0.0, 50000.0)
            .help("How fast it turns: the reply warns past Spicer's advisory angle for that speed, about 31.6 / ω, which heavy shafts should keep under"),
        num("gap", "Joint gap (mm, 0 = from the printer)", 0.0, 0.0, 0.6)
            .help("The gap between parts printed together, in mm: the printer profile's print-in-place gap when 0. 0.2 to 0.6")
            .link(readme::PRINTING)
            .section("Fits"),
    ];
    f.extend(bore_fields(BORE_A, "Bore A (mm, 0 = from the scale)", "The input shaft's size, in mm: its diameter, or across its flats. 0: 6 at 1/10, scaled", "hex").into_iter().enumerate().map(|(i, x)| if i == 0 { x.section("Bores") } else { x }));
    f.extend(bore_fields(BORE_B, "Bore B (mm, 0 = from the scale)", "The output shaft's size, in mm, as bore A's", "hex"));
    f.extend([
        choice("fix", "Shafts held by", "set_screw", &FIXES).help("What holds each shaft in its yoke").link(readme::BORES),
        num("fix_pin", "Cross pin Ø (mm, 0 = from the bore)", 0.0, 0.0, 6.0)
            .help("The pin through each hub and its shaft, in mm. 0: 0.35 of the bore in half millimetres, at least 1.5, as OmiDrive's shaft drills it")
            .when(When::Is("fix", "cross_pin")),
    ]);
    f.extend(place_fields(Some((
        "Joints: it turns and bends",
        "Revolute joints from yoke to cross to yoke, closing a loop with the output's bearing: drive the input and the output follows, with the ripple of the bend. Clear it to place them only",
    ))));
    super::entry("ujoint", "Universal joint", "U-joint", f)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pins {
    InPlace,
    Filament,
    Steel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fix {
    SetScrew,
    CrossPin,
    None,
}

/// The joint's sizes, worked out and checked: every length along the axis from its input end.
#[derive(Clone, Debug)]
pub struct Plan {
    pub double: bool,
    pub pins: Pins,
    pub pin: f64,
    /// The holes in the ears and in the cross ring, as drawn.
    pub ear_hole: f64,
    pub ring_hole: f64,
    pub gap: f64,
    /// The yokes' radius, and the flat every part lies on (below the axis, negative).
    pub radius: f64,
    pub bed: f64,
    /// The cross ring: its half width to an outer side, its wall, its depth along the axis.
    pub c: f64,
    pub wall: f64,
    pub depth: f64,
    /// The ears' thickness along their pin.
    pub ear: f64,
    /// From a cross's centre to the hub face it faces: room for the max angle.
    pub reach: f64,
    pub hub: f64,
    pub centres: Vec<f64>,
    pub length: f64,
    pub bores: [Bore; 2],
    pub bore_depth: f64,
    pub fix: Fix,
    pub fix_pin: f64,
    pub screw: Size,
    pub max_angle: f64,
    /// The angle each cross may bend before a part meets another.
    pub geometric_max: f64,
    /// The bend between the shafts, degrees, and at each cross.
    pub angle: f64,
    pub per_joint: f64,
    pub rpm: f64,
    /// The printer's layer, hole compensation and press fit, for the holes drawn.
    pub layer: f64,
    pub comp: f64,
    pub press: f64,
    /// The printer's longest bridge, for a wide bore's roof.
    pub bridge: f64,
    pub warnings: Vec<String>,
}

/// The two pin axes: the input yoke's at 45° (up and towards +X), the output's at 135°.
const A_AXIS: f64 = FRAC_PI_4;
const B_AXIS: f64 = 3.0 * FRAC_PI_4;

pub fn axis_dir(angle: f64) -> V3 {
    [angle.cos(), angle.sin(), 0.0]
}

impl Plan {
    /// How far along the axis the parts reach towards the hub a cross faces while it bends from
    /// straight to `beta` (radians): the ring turning on one yoke's pins, and the other yoke's ears
    /// with it. The most over the whole swing, so it only grows with the bend.
    pub fn swing(&self, beta: f64) -> f64 {
        let at = |b: f64| {
            let (s, c) = b.sin_cos();
            let ring = self.c * s + self.depth / 2.0 * c;
            let ears = self.c * c + (self.c + self.gap + self.ear) * s;
            ring.max(ears)
        };
        (0..=90).map(|k| at(beta * f64::from(k) / 90.0)).fold(0.0, f64::max)
    }

    /// The largest bend each cross takes before something meets a hub (`reach` minus the gap).
    pub fn bend_room(&self) -> f64 {
        let room = self.reach - self.gap;
        let (mut lo, mut hi) = (0.0, std::f64::consts::FRAC_PI_2);
        if self.swing(lo) > room {
            return 0.0;
        }
        for _ in 0..60 {
            let mid = (lo + hi) / 2.0;
            if self.swing(mid) <= room {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo
    }

    /// The lowest a bore's outline reaches below the axis, lying: what the flat must stay under.
    fn bore_bottom(bore: &Bore, layer: f64, bridge: f64) -> f64 {
        yoke_bore(bore, layer, bridge).iter().flat_map(|p| p.sample(0.01)).fold(0.0f64, |b, q| b.min(q[1]))
    }

    fn bore_reach(bore: &Bore, layer: f64, bridge: f64) -> f64 {
        yoke_bore(bore, layer, bridge).iter().flat_map(|p| p.sample(0.01)).fold(0.0f64, |r, q| r.max(q[0].hypot(q[1])))
    }
}

/// A yoke's bore lying along its axis, as cut: [`lying_bore`]'s, and over a hex's top flat wider
/// than the printer bridges, 45° sides up to a flat [`ROOF_FLAT`] of the bridge (#82: a 16 mm hex's
/// is 9.4 mm). The hex keeps its other five faces round the shaft, so it is still keyed; the set
/// screw reaches the shaft's top flat through the roof.
pub(crate) fn yoke_bore(bore: &Bore, layer: f64, bridge: f64) -> Vec<Piece> {
    let drawn = lying_bore(bore, [0.0, 0.0], layer);
    if bore.shape != omicore::bore::Shape::Hex {
        return drawn;
    }
    let Some((top, lo, hi)) = bore_ceiling(&drawn) else { return drawn };
    let half = (hi - lo) / 2.0;
    if 2.0 * half <= bridge + 1e-9 {
        return drawn;
    }
    // A hex on a face: its corners at 0° and 180° twice its top flat's half out.
    let (corner, b) = (2.0 * half, ROOF_FLAT * bridge / 2.0);
    let roof = top + half - b;
    vec![polygon(&[[corner, 0.0], [half, top], [b, roof], [-b, roof], [-half, top], [-corner, 0.0], [-half, -top], [half, -top]])]
}

/// The flat over a wide hex bore's roof, as a share of the printer's bridge.
const ROOF_FLAT: f64 = 0.9;

pub fn plan(p: &Params, ctx: &Ctx) -> Result<Plan, Failure> {
    let pr = &ctx.printer;
    let double = p.choice("kind") == "double";
    let pins = match p.choice("pins") {
        "filament" => Pins::Filament,
        "steel" => Pins::Steel,
        _ => Pins::InPlace,
    };
    let fix = match p.choice("fix") {
        "cross_pin" => Fix::CrossPin,
        "none" => Fix::None,
        _ => Fix::SetScrew,
    };
    let gap = if p.num("gap") > 0.0 { p.num("gap") } else { ctx.gap() };
    if gap < 0.15 {
        return Err(Failure::Input("gap", format!("is {gap} mm; parts printed together need at least 0.15 between them")));
    }
    let shaft_default = ctx.scale.size(6.0, 2.0, 0.5);
    let fit = pr.fit_snug + pr.hole_comp;
    let bores = [bore_of(p, BORE_A, shaft_default, fit), bore_of(p, BORE_B, shaft_default, fit)];
    for (b, keys) in bores.iter().zip([BORE_A, BORE_B]) {
        check_flat(b, keys.flat)?;
        if b.size < 2.0 {
            return Err(Failure::Input(keys.size, format!("is {} mm; a yoke's bore is at least 2", b.size)));
        }
    }
    let largest = bores[0].size.max(bores[1].size);
    // The pins, and the holes they turn and sit in.
    let given_od = p.num("outside");
    let od_guess = if given_od > 0.0 { given_od } else { 2.0 * largest };
    let pin = match pins {
        Pins::Filament => 1.75,
        _ if p.num("pin") > 0.0 => p.num("pin"),
        Pins::Steel => 2.0,
        Pins::InPlace => ((od_guess / 4.0) * 2.0).round().max(4.0) / 2.0,
    };
    if pin < 1.5 {
        return Err(Failure::Input("pin", format!("is {pin} mm; a cross pin is at least 1.5")));
    }
    let (ear_hole, ring_hole) = match pins {
        Pins::InPlace => (pin + 2.0 * gap + pr.hole_comp, pin + 2.0 * gap + pr.hole_comp),
        _ => (ctx.sliding(pin), ctx.press(pin)),
    };
    let wall_min = pr.min_wall().max(0.8);
    // The ring's wall: room round its holes, and for a bought pin a grip of 1.2 pins.
    let wall = match pins {
        Pins::InPlace => (0.5 * pin).max(1.2),
        _ => (1.2 * pin).max(1.2),
    };
    // The pins' holes lie in the layers (at 45°), pushed open by the pins: three printed lines of
    // wall round each, in the ring above and below it and in the ears round it.
    let hole_wall = (grain::WALL_LINES * pr.line).max(1.0);
    let depth = round(2.0 * (ring_hole.max(pin) / 2.0 + hole_wall));
    // Under the bores, a floor of two lines and more.
    let floor = (2.0 * pr.line).max(1.0);
    let layer = pr.layer;
    let bottom = bores.iter().map(|b| -Plan::bore_bottom(b, layer, pr.bridge)).fold(0.0, f64::max);
    let bore_reach = bores.iter().map(|b| Plan::bore_reach(b, layer, pr.bridge)).fold(0.0, f64::max);
    let ear_min = (4.0 * pr.line).max(1.6);
    // Bought pins go in from outside through holes in the lower ears, which the flat cuts: a hole
    // runs along its pin, 45° below level, and reaches lowest at the ear's outer face, (c + gap +
    // ear + hole / 2) / √2 under the axis. With two lines of wall under that of an ear ear_min
    // thick, under_hole(c) / √2. The flat (`bed`) lies where the ring's corner stands on it, c √2 −
    // 0.5 under the axis, which is that deep for c ≥ under_hole(0) + 1/√2, unless the hubs' round
    // would lean past 45° above it, which it does not for a radius of under_hole(c) at least.
    let under_hole = |c: f64| c + gap + ear_min + ear_hole / 2.0 + SQRT_2 * wall_min;
    let bought = pins != Pins::InPlace;
    // The ring's half width: room round the ear holes, the ring's wall and its middle, and a corner
    // low enough that the flat it stands on passes under the bores and the lower ears' holes.
    let c = [ear_hole / 2.0 + hole_wall, wall + 0.6, ring_hole / 2.0 + wall_min, (bottom + floor + 0.5) / SQRT_2, pin / 2.0 + gap + 0.75, if bought { under_hole(0.0) + FRAC_1_SQRT_2 } else { 0.0 }]
        .into_iter()
        .fold(0.0, f64::max);
    let c = (c * 10.0).ceil() / 10.0;
    let needed = ((c + gap + ear_min).powi(2) + c * c).sqrt().max(bore_reach + 1.2).max(SQRT_2 * (bottom + floor)).max(if bought { under_hole(c) } else { 0.0 });
    let radius = if given_od > 0.0 {
        if given_od / 2.0 < needed - 1e-9 {
            return Err(Failure::Input("outside", format!("is {given_od} mm; the cross, its {pin} mm pins and the bores need at least {:.1}", 2.0 * needed)));
        }
        given_od / 2.0
    } else {
        // Twice the bore, raised to half millimetres where the cross needs more.
        ((2.0 * largest).max(2.0 * needed) * 2.0 - 1e-9).ceil() / 4.0
    };
    let bed = -(c * SQRT_2 - 0.5).min(radius * FRAC_1_SQRT_2);
    // The ears as thick as the round allows, in twentieths; with bought pins no thicker than keeps
    // the wall under the lower ears' holes.
    let round_allows = ((radius * radius - c * c).sqrt() - c - gap).min(0.5 * radius);
    let thickest = if bought { round_allows.min(SQRT_2 * (-bed - wall_min) - ear_hole / 2.0 - c - gap) } else { round_allows };
    let ear = (thickest * 20.0 + 1e-9).floor() / 20.0;
    let max_angle = p.num("max_angle");
    let mut plan = Plan {
        double,
        pins,
        pin,
        ear_hole,
        ring_hole,
        gap,
        radius,
        bed,
        c,
        wall,
        depth,
        ear,
        reach: 0.0,
        hub: 0.0,
        centres: Vec::new(),
        length: 0.0,
        bores,
        bore_depth: 0.0,
        fix,
        fix_pin: 0.0,
        screw: Size::M3,
        max_angle,
        geometric_max: 0.0,
        angle: p.num("angle"),
        per_joint: 0.0,
        rpm: p.num("rpm"),
        layer,
        comp: pr.hole_comp,
        press: pr.fit_press,
        bridge: pr.bridge,
        warnings: Vec::new(),
    };
    plan.reach = round(plan.swing(max_angle.to_radians()) + gap + 0.2);
    // The hubs: a bore 1.2 shafts deep, and a millimetre past it.
    plan.bore_depth = round((1.2 * largest).max(4.0));
    let hub_min = plan.bore_depth + 1.0;
    let od = 2.0 * radius;
    let spacing = if double { round(p.num("spacing") * od) } else { 0.0 };
    if double && spacing - 2.0 * plan.reach < 1.5 - 1e-9 {
        return Err(Failure::Input("spacing", format!("puts the crosses {spacing} mm apart; {max_angle}° at each needs at least {:.1} ({:.2} × Ø)", 2.0 * plan.reach + 1.5, (2.0 * plan.reach + 1.5) / od)));
    }
    let core = 2.0 * plan.reach + spacing;
    let auto = if double { core + 2.0 * hub_min } else { (2.1 * od).max(core + 2.0 * hub_min) };
    let length = if p.num("length") > 0.0 { p.num("length") } else { (auto * 2.0).ceil() / 2.0 };
    plan.hub = round((length - core) / 2.0);
    if plan.hub < hub_min - 1e-9 {
        return Err(Failure::Input("length", format!("is {length} mm; the bores and {max_angle}° need at least {:.1}", core + 2.0 * hub_min)));
    }
    plan.length = round(length);
    let first = plan.hub + plan.reach;
    plan.centres = if double { vec![round(first), round(first + spacing)] } else { vec![round(first)] };
    plan.geometric_max = plan.bend_room().to_degrees();
    plan.per_joint = if double { plan.angle / 2.0 } else { plan.angle };
    if plan.per_joint > plan.geometric_max + 1e-6 {
        return Err(Failure::Input("angle", format!("bends each cross {:.1}°, more than the {:.1}° its ears allow: raise the max angle", plan.per_joint, plan.geometric_max)));
    }
    // What holds the shafts.
    plan.fix_pin = if p.num("fix_pin") > 0.0 { p.num("fix_pin") } else { (((0.35 * largest) * 2.0).round() / 2.0).max(1.5) };
    let smallest = bores[0].size.min(bores[1].size);
    if fix == Fix::CrossPin && plan.fix_pin > 0.4 * smallest + 1e-9 {
        return Err(Failure::Input("fix_pin", format!("is {} mm, more than 0.4 of the {smallest} mm shaft it crosses", plan.fix_pin)));
    }
    plan.screw = if largest < 4.0 { Size::M2 } else if largest <= 10.0 { Size::M3 } else { Size::M4 };
    let mut warnings = Vec::new();
    if ctx.printer.overhang < 45.0 - 1e-9 {
        warnings.push(format!(
            "the ears and pins lean 45°, past this printer's {:.0}° overhang limit: they may droop a little underneath",
            ctx.printer.overhang
        ));
    }
    if plan.rpm > 0.0 {
        let limit = cardan::spicer_limit(plan.rpm).to_degrees();
        if plan.per_joint > limit {
            warnings.push(format!("{:.1}° at {} rpm is past Spicer's advisory of {limit:.1}° for heavy shafts: expect vibration", plan.per_joint, plan.rpm));
        }
    }
    if given_od <= 0.0 && radius > largest + 1e-9 {
        warnings.push(format!("the outside Ø is {} mm, more than twice the bore, for the cross and its {} mm pins", short(2.0 * radius), short(pin)));
    }
    plan.warnings = warnings;
    Ok(plan)
}

pub fn build(host: &mut dyn Host, p: &Params, ctx: &Ctx) -> Result<Value, Failure> {
    let plan = plan(p, ctx)?;
    let od = short(2.0 * plan.radius);
    let stems: Vec<String> = if plan.double {
        vec![
            format!("U-joint yoke A {od}"),
            format!("U-joint cross 1 {od}"),
            format!("U-joint centre yoke {od}"),
            format!("U-joint cross 2 {od}"),
            format!("U-joint yoke B {od}"),
        ]
    } else {
        vec![format!("U-joint yoke A {od}"), format!("U-joint cross {od}"), format!("U-joint yoke B {od}")]
    };
    let mut run = ctx.start(host, &stems, p.choice("plane"))?;
    let l = plan.length;
    let c1 = plan.centres[0];
    let last = *plan.centres.last().unwrap();
    // The input yoke, its ears towards +Z; the crosses; the centre yoke; the output yoke.
    run.progress(0.1, "yoke A");
    let (a, _) = run.part(&stems[0])?;
    build_yoke(&mut run, ctx, &plan, &YokeSpec { from: 0.0, to: plan.hub, end: Some(0), ears: vec![(c1, A_AXIS, 1.0)] })?;
    let mut crosses = Vec::new();
    let mut centre = None;
    for (k, &zc) in plan.centres.iter().enumerate() {
        run.progress(0.3 + 0.2 * k as f32, "cross");
        let stem = if plan.double { &stems[1 + 2 * k] } else { &stems[1] };
        let (x, _) = run.part(stem)?;
        build_ring(&mut run, ctx, &plan, zc, if k == 0 { A_AXIS } else { B_AXIS })?;
        crosses.push(x);
        if plan.double && k == 0 {
            run.progress(0.45, "centre yoke");
            let (cy, _) = run.part(&stems[2])?;
            build_yoke(
                &mut run,
                ctx,
                &plan,
                &YokeSpec { from: c1 + plan.reach, to: plan.centres[1] - plan.reach, end: None, ears: vec![(c1, B_AXIS, -1.0), (plan.centres[1], B_AXIS, 1.0)] },
            )?;
            centre = Some(cy);
        }
    }
    run.progress(0.8, "yoke B");
    let (b, _) = run.part(stems.last().unwrap())?;
    build_yoke(&mut run, ctx, &plan, &YokeSpec { from: l - plan.hub, to: l, end: Some(1), ears: vec![(last, if plan.double { A_AXIS } else { B_AXIS }, -1.0)] })?;
    // Bent: each cross turns half the bend (a double joint) or all of it about the input pin, and
    // every part past it goes with it.
    let beta = plan.per_joint.to_radians();
    if beta > 0.0 {
        let u = axis_dir(A_AXIS);
        let first = bend_about(u, [0.0, 0.0, c1], beta);
        run.place(crosses[0], first);
        match centre {
            Some(cy) => {
                run.place(cy, first);
                run.place(crosses[1], first);
                let moved = first.point([0.0, 0.0, plan.centres[1]]);
                let second = first.then(&bend_about(first.direction(u), moved, beta));
                run.place(b, second);
            }
            None => run.place(b, first),
        }
    }
    // Joints: the input turns on the design, each cross on the yoke before it, each yoke after on
    // its cross, and the output on the design, closing the loop.
    if p.flag("joints") && !ctx.preview {
        run.turns(a);
        let mut before = a;
        let chain: Vec<(usize, f64, usize, f64)> = match centre {
            Some(cy) => vec![(crosses[0], A_AXIS, cy, B_AXIS), (crosses[1], B_AXIS, b, A_AXIS)],
            None => vec![(crosses[0], A_AXIS, b, B_AXIS)],
        };
        for (k, &(cross, in_axis, after, out_axis)) in chain.iter().enumerate() {
            let at = [0.0, 0.0, plan.centres[k]];
            let (cross_name, after_name) = (run.parts()[cross].name.clone(), run.parts()[after].name.clone());
            let j = run.turns_about_own(cross, Some(before), at, axis_dir(in_axis));
            run.name_joint(j, &format!("{cross_name} pins in"));
            let j = run.turns_about_own(after, Some(cross), at, axis_dir(out_axis));
            run.name_joint(j, &format!("{after_name} on {cross_name}"));
            before = after;
        }
        run.turns(b);
    }
    let mut out = json!({
        "kind": p.choice("kind"),
        "pins": p.choice("pins"),
        "settings": ctx.describe(),
        "outside_diameter_mm": round(2.0 * plan.radius),
        "length_mm": plan.length,
        "cross": {
            "pin_diameter_mm": plan.pin, "ring_width_mm": round(2.0 * plan.c), "ring_depth_mm": plan.depth,
            "ear_hole_drawn_mm": round(plan.ear_hole), "ring_hole_drawn_mm": round(plan.ring_hole), "gap_mm": plan.gap,
        },
        "ears": {"thickness_mm": round(plan.ear), "width_mm": round(2.0 * plan.c)},
        "bores": [bore_reply(&plan.bores[0], plan.bore_depth), bore_reply(&plan.bores[1], plan.bore_depth)],
        "angles": angle_reply(&plan),
        "speed": speed_reply(&plan),
        "print": {
            "orientation": "all parts together, as built, lying on the flat under them: the ears and pins lean 45°, so nothing hangs",
            "flat_below_axis_mm": round(-plan.bed),
            "straight": "print it straight (Bend 0): the parts are placed bent only to show it",
            "settings": "PETG or nylon; break the parts free by turning the yokes against each other before use",
            "slicer": "the parts print together where they are: send them as they lie, not laid one by one on their print faces",
        },
    });
    if plan.double {
        out["cross_spacing_mm"] = json!(round(plan.centres[1] - plan.centres[0]));
    }
    let hardware = hardware_list(&plan);
    if !hardware.is_empty() {
        out["hardware"] = json!(hardware);
    }
    run.finish(&mut out)?;
    if out.get("joints").is_some() {
        out["motion_note"] = json!(
            "drive the input yoke's joint (Assemble > Drive Joints): at a bend the output follows with the ripple the reply gives; the crosses turn on their pins"
        );
    }
    warn(&mut out, &plan.warnings);
    Ok(out)
}

/// The placement that turns a part by `beta` about the line through `at` along `dir`.
pub fn bend_about(dir: V3, at: V3, beta: f64) -> Place {
    let n = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    let k = [dir[0] / n, dir[1] / n, dir[2] / n];
    let (s, c) = beta.sin_cos();
    // Rodrigues: v' = v cos β + (k × v) sin β + k (k · v)(1 − cos β).
    let turn = |v: V3| -> V3 {
        let cross = [k[1] * v[2] - k[2] * v[1], k[2] * v[0] - k[0] * v[2], k[0] * v[1] - k[1] * v[0]];
        let dot = k[0] * v[0] + k[1] * v[1] + k[2] * v[2];
        [0, 1, 2].map(|i| v[i] * c + cross[i] * s + k[i] * dot * (1.0 - c))
    };
    let (x, y, z) = (turn([1.0, 0.0, 0.0]), turn([0.0, 1.0, 0.0]), turn([0.0, 0.0, 1.0]));
    let moved = turn(at);
    Place { x, y, z, at: [at[0] - moved[0], at[1] - moved[1], at[2] - moved[2]] }
}

/// A yoke: a hub from `from` to `to` along the axis, and pairs of ears reaching to crosses at
/// `(centre, pin axis angle, +1 towards +Z or −1)`. `end`: which bore it carries (none for a
/// centre yoke).
pub struct YokeSpec {
    pub from: f64,
    pub to: f64,
    pub end: Option<usize>,
    pub ears: Vec<(f64, f64, f64)>,
}

fn build_yoke(run: &mut Run, ctx: &Ctx, plan: &Plan, y: &YokeSpec) -> Result<(), Failure> {
    let name = run.body();
    let hub = Section::new(Profile::Round, 2.0 * plan.radius, 0.0);
    extrude(run, &name, "hub", Plane::Across(y.from), &hub.outline(plan.bed), y.to - y.from, Op::New, json!({}))?;
    let c = plan.c;
    for (k, &(zc, axis, dir)) in y.ears.iter().enumerate() {
        let face = if dir > 0.0 { y.to } else { y.from };
        for (side, angle) in [(0, axis), (1, axis + std::f64::consts::PI)] {
            let outline = ear_outline(c, face - dir, zc, dir);
            let what = format!("ear {}", 2 * k + side + 1);
            extrude(run, &name, &what, Plane::Facing(angle, plan.c + plan.gap), &outline, plan.ear, Op::Join, json!({}))?;
        }
    }
    // Everything below the flat goes: the lower ears' outer edges, to their tips.
    let big = plan.radius + 2.0;
    let lo = y.ears.iter().map(|e| e.0 - c).fold(y.from, f64::min) - 1.0;
    let hi = y.ears.iter().map(|e| e.0 + c).fold(y.to, f64::max) + 1.0;
    extrude(run, &name, "flat", Plane::Across(lo), &[super::rect([-big, -big], [big, plan.bed])], hi - lo, Op::Cut, json!({}))?;
    // The pins' holes and, printed in place, the lower ears' pins.
    for (k, &(zc, axis, _)) in y.ears.iter().enumerate() {
        let (upper, lower) = upper_lower(axis);
        let hole = [circle([0.0, zc], plan.ear_hole / 2.0)];
        if plan.pins == Pins::InPlace {
            extrude(run, &name, &format!("pin hole {}", 2 * k + 1), Plane::Facing(upper, plan.c + plan.gap - 0.2), &hole, plan.ear + 0.4, Op::Cut, json!({}))?;
        } else {
            // Both ears' holes in one cut, through the room between them the cross turns in.
            let out = plan.c + plan.gap + plan.ear + 0.2;
            extrude(run, &name, &format!("pin holes {}", k + 1), Plane::Facing(upper, out), &hole, 2.0 * out, Op::Cut, json!({"direction": "negative"}))?;
        }
        if plan.pins == Pins::InPlace {
            // From inside the ear, through the gap, into the ring's lower wall, short of its inside.
            // The other yoke's lower pin lies square to it in the ring's lower corner, reaching its
            // radius from the axis: this one ends that and the gap from the axis, still most of a
            // millimetre into the wall (c holds the ear hole's half and a wall past the gap).
            let from = plan.c + plan.gap + 0.5;
            let to = (plan.c - plan.wall + 0.2).max(plan.pin / 2.0 + plan.gap);
            extrude(run, &name, &format!("pin {}", k + 1), Plane::Facing(lower, from), &[circle([0.0, zc], plan.pin / 2.0)], from - to, Op::Join, json!({"direction": "negative"}))?;
        }
    }
    // The bore from the outer end, and what holds the shaft.
    let mut holes_at = Vec::new();
    if let Some(e) = y.end {
        let bore = &plan.bores[e];
        let (z0, sign) = if e == 0 { (y.from, 1.0) } else { (y.to, -1.0) };
        let extra = if sign > 0.0 { json!({}) } else { json!({"direction": "negative"}) };
        extrude(run, &name, "bore", Plane::Across(z0), &yoke_bore(bore, plan.layer, plan.bridge), plan.bore_depth, Op::Cut, extra)?;
        let z = z0 + sign * plan.bore_depth / 2.0;
        // From the bore's mouth to its far end.
        let along = (z0, z0 + sign * plan.bore_depth);
        match plan.fix {
            Fix::SetScrew => {
                let hole = hardware::machine_screw_cad_hole(plan.screw, hardware::ENGAGEMENT, plan.comp).unwrap_or(2.5 + plan.comp);
                fix_hole(run, &name, "set screw", plan, bore, along, z, hole / 2.0, false)?;
                holes_at.push((z, hole / 2.0));
            }
            Fix::CrossPin => {
                let hole = plan.fix_pin + plan.press + plan.comp;
                fix_hole(run, &name, "cross pin hole", plan, bore, along, z, hole / 2.0, true)?;
                holes_at.push((z, hole / 2.0));
            }
            Fix::None => {}
        }
    }
    let z = print_face_z(y.from, y.to, &holes_at);
    run.print_face([0.0, round(plan.bed), z])?;
    // Lying on its flat, +Y up: the hub and the ears run along the axis, in the layers; the pins
    // lie at 45° to them, as they must to print in place.
    let pin_axis = axis_dir(y.ears[0].1);
    let mut g = ctx
        .grain("lying on a flat along it")
        .up(grain::Y)
        .load(grain::twist("the hub", grain::Z))
        .load(grain::bend("the ears", grain::Z))
        .load(ctx.walled(grain::hoop("the ears' pin holes", pin_axis), plan.c - plan.ear_hole / 2.0));
    if plan.pins == Pins::InPlace {
        g = g.load(grain::shear("the printed pins", pin_axis));
    }
    if let Some(e) = y.end {
        let bore = &plan.bores[e];
        g = g.load(ctx.walled(grain::hoop("the bore, which the shaft's torque pushes open", grain::Z), plan.radius - Plan::bore_reach(bore, plan.layer, plan.bridge)));
        match plan.fix {
            Fix::SetScrew => g = g.load(grain::thread("the set screw's thread", grain::Y)),
            Fix::CrossPin => g = g.load(grain::hoop("the cross pin's hole", grain::Y)),
            Fix::None => {}
        }
    }
    run.layers(g);
    Ok(())
}

/// Where on a hub's flat, from `from` to `to`, its print-face point goes: as far from the fixing
/// holes as the flat allows, at least a millimetre in from its ends.
pub fn print_face_z(from: f64, to: f64, holes: &[(f64, f64)]) -> f64 {
    if holes.is_empty() {
        return round((from + to) / 2.0);
    }
    let (lo, hi) = (from + 1.0, to - 1.0);
    let n = 40;
    (0..=n)
        .map(|i| lo + (hi - lo) * f64::from(i) / f64::from(n))
        .max_by(|a, b| {
            let clear = |z: f64| holes.iter().map(|(h, r)| (z - h).abs() - r).fold(f64::MAX, f64::min);
            clear(*a).total_cmp(&clear(*b))
        })
        .map_or((from + to) / 2.0, round)
}

/// The flat ceiling of a bore's `outline` lying along its axis, drawn about the axis: its height
/// and its ends across (x), where it has one wider than a few hundredths. A pointed roof (a small
/// teardrop, a diamond) has none.
pub(crate) fn bore_ceiling(outline: &[Piece]) -> Option<(f64, f64, f64)> {
    let pts: Vec<[f64; 2]> = outline.iter().flat_map(|p| p.sample(0.01)).collect();
    let top = pts.iter().map(|p| p[1]).fold(f64::MIN, f64::max);
    let (lo, hi) = pts.iter().filter(|p| p[1] > top - 1e-6).fold((f64::MAX, f64::MIN), |(l, h), p| (l.min(p[0]), h.max(p[0])));
    (hi - lo > 0.05).then_some((top, lo, hi))
}

/// The hole for what holds the shaft, radius `r`, down onto the bore at `z` along the axis from
/// above (+Y), the bore running `along` the axis; `through`, on through the bore's floor and out
/// of the flat (a cross pin's). A hole straight into a flat ceiling left it a shelf, held along
/// its sides but not at the bore's mouth (#82). Over a flat ceiling the hole starts on two bridge
/// layers, as [`kit::hanging_hole`]'s first two but square to the bore: a strip as wide as the
/// hole straight across the ceiling, a layer or two thick to the layer grid, then the square round
/// the hole a layer more. The bore's ceiling, cut in two by the strip, is a bridge across it either
/// side of it; the strip's top a bridge across the strip either side of the square; the square's
/// top four corners round the hole, each narrower than a line. The hole, cut as before, goes round
/// from the square's top: under it, it runs within the square and the strip.
#[allow(clippy::too_many_arguments)]
fn fix_hole(run: &mut Run, name: &str, what: &str, plan: &Plan, bore: &Bore, along: (f64, f64), z: f64, r: f64, through: bool) -> Result<(), Failure> {
    let up = std::f64::consts::FRAC_PI_2;
    let top = plan.radius + 1.0;
    if let Some((ceiling, lo, hi)) = bore_ceiling(&yoke_bore(bore, plan.layer, plan.bridge)) {
        // The plane facing +Y runs its x along −X, its y along +Z; each cut within the ceiling,
        // across it and along it between the bore's mouth and its far end.
        let (near, far) = (along.0.min(along.1), along.0.max(along.1));
        let (z0, z1) = ((z - r).max(near), (z + r).min(far));
        let strip = super::rect([-hi, z0], [-lo, z1]);
        let (x0, x1) = (lo.max(-r), hi.min(r));
        // From the ceiling up to the layer grid, a whole layer at least; then a layer.
        let grid = |h: f64| plan.bed + kit::snap_up(h - plan.bed, plan.layer);
        let first = grid(ceiling + plan.layer - 1e-6);
        extrude(run, name, &format!("{what} bridge 1"), Plane::Facing(up, round(ceiling)), &[strip], round(first - ceiling), Op::Cut, json!({}))?;
        if x1 - x0 < hi - lo - 1e-6 {
            let square = super::rect([-x1, z0], [-x0, z1]);
            extrude(run, name, &format!("{what} bridge 2"), Plane::Facing(up, round(first)), &[square], plan.layer, Op::Cut, json!({}))?;
        }
    }
    let depth = if through { 2.0 * top } else { top };
    extrude(run, name, what, Plane::Facing(up, top), &[circle([0.0, z], r)], depth, Op::Cut, json!({"direction": "negative"}))
}

/// Of a pin axis's two ears, the one above the axis and the one below (angles).
fn upper_lower(axis: f64) -> (f64, f64) {
    let other = axis + std::f64::consts::PI;
    if axis.sin() > 0.0 {
        (axis, other)
    } else {
        (other, axis)
    }
}

/// An ear in its own plane (x round the axis, y along it): from `base` to the pin at `zc`, `c`
/// either side of the pin, rounded about it; `dir` +1 reaches towards +Z.
pub fn ear_outline(c: f64, base: f64, zc: f64, dir: f64) -> Vec<Piece> {
    if dir > 0.0 {
        vec![
            Piece::Line(vec![[-c, base], [c, base], [c, zc]]),
            Piece::Arc { c: [0.0, zc], a: [c, zc], b: [-c, zc] },
            Piece::Line(vec![[-c, zc], [-c, base]]),
        ]
    } else {
        vec![
            Piece::Line(vec![[c, base], [-c, base], [-c, zc]]),
            Piece::Arc { c: [0.0, zc], a: [-c, zc], b: [c, zc] },
            Piece::Line(vec![[c, zc], [c, base]]),
        ]
    }
}

/// The cross: a square ring standing on a corner at `zc`, its sides square to the two pin axes;
/// its upper sides carry pins out (printed in place) or every side has a hole (bought pins).
/// `axis` is the pin axis of the yoke before it.
fn build_ring(run: &mut Run, ctx: &Ctx, plan: &Plan, zc: f64, axis: f64) -> Result<(), Failure> {
    let name = run.body();
    let (c, w) = (plan.c, plan.wall);
    let diamond = |h: f64| -> Piece { polygon(&super::tidy(&[[h * SQRT_2, 0.0], [0.0, h * SQRT_2], [-h * SQRT_2, 0.0], [0.0, -h * SQRT_2]])) };
    extrude(run, &name, "ring", Plane::Across(zc - plan.depth / 2.0), &[diamond(c), diamond(c - w)], plan.depth, Op::New, json!({}))?;
    let big = c * SQRT_2 + 1.0;
    extrude(run, &name, "flat", Plane::Across(zc - plan.depth / 2.0 - 1.0), &[super::rect([-big, -big], [big, plan.bed])], plan.depth + 2.0, Op::Cut, json!({}))?;
    let other = if (axis - A_AXIS).abs() < 1e-9 { B_AXIS } else { A_AXIS };
    match plan.pins {
        Pins::InPlace => {
            // Pins out of the upper sides, flush with the ears' outsides; holes through the lower.
            for (k, a) in [upper_lower(axis).0, upper_lower(other).0].into_iter().enumerate() {
                let out = c + plan.gap + plan.ear;
                extrude(run, &name, &format!("pin {}", k + 1), Plane::Facing(a, out), &[circle([0.0, zc], plan.pin / 2.0)], out - (c - w / 2.0), Op::Join, json!({"direction": "negative"}))?;
            }
            for (k, a) in [upper_lower(axis).1, upper_lower(other).1].into_iter().enumerate() {
                extrude(run, &name, &format!("pin hole {}", k + 1), Plane::Facing(a, c + 0.2), &[circle([0.0, zc], plan.ring_hole / 2.0)], w + 0.4, Op::Cut, json!({"direction": "negative"}))?;
            }
        }
        _ => {
            // A hole through both sides along each pin axis.
            for (k, a) in [axis, other].into_iter().enumerate() {
                extrude(run, &name, &format!("pin holes {}", k + 1), Plane::Facing(a, c + 0.2), &[circle([0.0, zc], plan.ring_hole / 2.0)], 2.0 * c + 0.4, Op::Cut, json!({"direction": "negative"}))?;
            }
        }
    }
    run.print_face([0.0, round(plan.bed), round(zc)])?;
    // Lying as the yokes do: its sides and pins at 45° to the layers.
    let side = axis_dir(axis + std::f64::consts::FRAC_PI_2);
    // The wall round a pin's hole: above and below it in the ring's depth.
    let hole_wall = (plan.depth - plan.ring_hole.max(plan.pin)) / 2.0;
    let mut g = ctx.grain("lying on a flat, printed in place with the yokes").up(grain::Y).load(grain::bend("the ring's sides", side));
    g = match plan.pins {
        Pins::InPlace => g.load(grain::shear("the printed pins", axis_dir(axis))).load(ctx.walled(grain::hoop("the pins' holes", axis_dir(axis)), hole_wall)),
        _ => g.load(ctx.walled(grain::hoop("the pressed pins' holes", axis_dir(axis)), hole_wall)),
    };
    run.layers(g);
    Ok(())
}

fn bore_reply(b: &Bore, depth: f64) -> Value {
    let mut v = b.describe();
    v["depth_mm"] = json!(depth);
    v["shape"] = json!(shape_key(b.shape));
    v
}

fn angle_reply(plan: &Plan) -> Value {
    json!({
        "max_angle_asked_deg": plan.max_angle,
        "max_angle_deg": (plan.geometric_max * 10.0).floor() / 10.0,
        "bend_deg": plan.angle,
        "per_cross_deg": round(plan.per_joint),
        "check": "the largest bend at each cross before a ring's corner, a pin or the other yoke's ears comes within the gap of a hub",
    })
}

/// The output's speed over the input's at the bend, and the ripple at other bends.
fn speed_reply(plan: &Plan) -> Value {
    let beta = plan.per_joint.to_radians();
    let (low, high, swing) = cardan::ripple(beta);
    let table: Vec<Value> = (1..=((plan.geometric_max / 5.0).floor() as i32).min(10))
        .map(|k| {
            let b = f64::from(5 * k);
            json!([b, round(cardan::ripple(b.to_radians()).2 * 100.0)])
        })
        .collect();
    let mut v = json!({
        "formula": "w2 / w1 = cos b / (1 - sin^2 b cos^2 g), g the input's turn from its pin lying in the plane of the bend",
        "ripple_percent_by_bend": table,
    });
    if plan.double {
        v["each_joint"] = json!({"min": round(low), "max": round(high), "ripple_percent": round(swing * 100.0)});
        v["output"] = json!("the centre yoke's pins are in phase and both crosses bend alike, so the second joint undoes the first's ripple: the output keeps the input's speed");
        v["ripple_percent"] = json!(0.0);
    } else {
        v["min"] = json!(round(low));
        v["max"] = json!(round(high));
        v["ripple_percent"] = json!(round(swing * 100.0));
        v["twice_a_turn"] = json!(true);
    }
    if plan.rpm > 0.0 {
        v["spicer_limit_deg"] = json!(round(cardan::spicer_limit(plan.rpm).to_degrees()));
    }
    v
}

fn hardware_list(plan: &Plan) -> Vec<String> {
    let mut out = Vec::new();
    let crosses = plan.centres.len();
    let pin_length = (plan.ear + plan.gap + plan.wall).ceil();
    match plan.pins {
        Pins::Steel => out.push(format!("{} × Ø{} × {} steel dowel pins (or M{} screw shanks), pressed into the ring through the ears", 4 * crosses, short(plan.pin), short(pin_length), plan.pin.round())),
        Pins::Filament => out.push(format!("{} × 1.75 mm filament, {} mm lengths, pushed into the ring through the ears", 4 * crosses, short(pin_length))),
        Pins::InPlace => {}
    }
    match plan.fix {
        Fix::SetScrew => out.push(format!("2 × {} set screws, {} long", plan.screw.name(), short(super::screw_length(plan.radius - plan.bores[0].reach().min(plan.bores[1].reach()) + 1.0)))),
        Fix::CrossPin => out.push(format!("2 × Ø{} steel pins, {} long, through the hubs and the shafts", short(plan.fix_pin), short((2.0 * plan.radius).ceil()))),
        Fix::None => {}
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use omicore::schema::Params;

    fn plan_of(v: Value) -> Result<Plan, Failure> {
        let e = entry();
        let p = Params::check(&e, &v).unwrap();
        plan(&p, &Ctx::defaults())
    }

    #[test]
    fn the_default_joint_keeps_din_808s_proportions_and_its_max_angle() {
        let p = plan_of(json!({})).unwrap();
        // A 6 mm hex at 1/10: about twice the bore outside, 2.1 times that long.
        assert!(p.radius >= 6.0 && p.radius <= 7.0, "{}", p.radius);
        assert!((p.length - 2.1 * 2.0 * p.radius).abs() < 3.0, "{}", p.length);
        assert!(p.geometric_max >= 35.0 - 1e-9, "{}", p.geometric_max);
        assert_eq!(p.pin, 3.0);
        // The ears and the ring fit inside the hubs' round.
        assert!(((p.c + p.gap + p.ear).powi(2) + p.c * p.c).sqrt() <= p.radius + 1e-9);
        assert!(p.ear >= 1.6 - 1e-9);
    }

    #[test]
    fn the_flat_passes_under_the_bores_and_the_ring_stands_on_it() {
        for bore in [3.0, 6.0, 10.0, 16.0] {
            let p = plan_of(json!({"bore_a": bore, "bore_b": bore, "bore_a_shape": "round", "bore_b_shape": "hex"})).unwrap();
            let bottom = p.bores.iter().map(|b| -Plan::bore_bottom(b, 0.2, 5.0)).fold(0.0, f64::max);
            assert!(-p.bed >= bottom + 0.9, "{bore}: flat {} under a bore reaching {bottom}", p.bed);
            // The ring's corner reaches the flat; the hubs lean no more than 45° above it.
            assert!(p.c * SQRT_2 >= -p.bed - 1e-9 && -p.bed <= p.radius * FRAC_1_SQRT_2 + 1e-9);
            // The lower ears' pins, from the ears' insides up into the ring, stay above the flat.
            assert!((p.c + p.gap + p.pin / 2.0) * FRAC_1_SQRT_2 < -p.bed, "{bore}");
        }
    }

    #[test]
    fn the_hubs_stand_clear_of_the_ring_and_the_ears_at_the_max_angle() {
        for max in [10.0f64, 25.0, 35.0, 50.0] {
            let p = plan_of(json!({"max_angle": max})).unwrap();
            assert!(p.swing(max.to_radians()) + p.gap <= p.reach + 1e-9, "{max}");
            assert!(p.geometric_max >= max - 1e-6, "{max}: {}", p.geometric_max);
            // A bend past the room puts a part within the gap of a hub.
            if p.geometric_max < 89.0 {
                assert!(p.swing((p.geometric_max + 1.0).to_radians()) + p.gap > p.reach);
            }
        }
    }

    #[test]
    fn bought_pins_take_a_press_fit_in_the_ring_and_a_sliding_one_in_the_ears() {
        let ctx = Ctx::defaults();
        let p = plan_of(json!({"pins": "steel", "pin": 2})).unwrap();
        assert!((p.ring_hole - ctx.press(2.0)).abs() < 1e-12 && (p.ear_hole - ctx.sliding(2.0)).abs() < 1e-12);
        let f = plan_of(json!({"pins": "filament"})).unwrap();
        assert_eq!(f.pin, 1.75);
        // Printed in place, both holes leave the gap all round on top of the hole compensation.
        let q = plan_of(json!({})).unwrap();
        assert!((q.ear_hole - (3.0 + 2.0 * q.gap + 0.2)).abs() < 1e-12);
    }

    #[test]
    fn a_double_joint_spaces_its_crosses_and_halves_the_bend() {
        let p = plan_of(json!({"kind": "double", "angle": 30})).unwrap();
        assert_eq!(p.centres.len(), 2);
        assert!((p.centres[1] - p.centres[0] - (1.25 * 2.0 * p.radius)).abs() < 1e-6);
        assert_eq!(p.per_joint, 15.0);
        assert!((p.length - (p.centres[1] + p.reach + p.hub)).abs() < 1e-6);
    }

    #[test]
    fn refusals_name_the_field() {
        let field = |v: Value| match plan_of(v) {
            Err(Failure::Input(f, _)) => f,
            other => panic!("{other:?}"),
        };
        assert_eq!(field(json!({"outside": 8})), "outside");
        assert_eq!(field(json!({"length": 12})), "length");
        assert_eq!(field(json!({"angle": 60})), "angle");
        assert_eq!(field(json!({"kind": "double", "spacing": 1.1, "max_angle": 50})), "spacing");
        assert_eq!(field(json!({"pin": 1})), "pin");
        assert_eq!(field(json!({"gap": 0.1})), "gap");
        assert_eq!(field(json!({"fix": "cross_pin", "fix_pin": 4})), "fix_pin");
        assert_eq!(field(json!({"bore_a_shape": "d", "bore_a_flat": 2})), "bore_a_flat");
    }

    #[test]
    fn a_bend_turns_parts_about_the_pin_through_the_cross() {
        let u = axis_dir(A_AXIS);
        let at = [0.0, 0.0, 10.0];
        let p = bend_about(u, at, 0.3);
        // The centre and the pin axis stay; the axis tips by the bend.
        let c = p.point(at);
        assert!((0..3).all(|i| (c[i] - at[i]).abs() < 1e-12));
        let d = p.direction(u);
        assert!((0..3).all(|i| (d[i] - u[i]).abs() < 1e-12));
        let z = p.direction([0.0, 0.0, 1.0]);
        assert!((z[2] - 0.3f64.cos()).abs() < 1e-12);
    }

    #[test]
    fn printed_in_place_the_two_yokes_lower_pins_keep_the_gap_between_them() {
        // Each cross has two lower pins, one from each yoke's lower ear, square to each other in
        // the ring's lower corner and both reaching in towards the axis: each must end the other's
        // radius and the gap from the axis, or the two yokes print fused.
        use crate::tests::{build, Fake};
        for v in [json!({}), json!({"bore_a": 16, "bore_b": 16}), json!({"bore_a": 12, "bore_b": 12}), json!({"bore_a": 10, "bore_b": 10}), json!({"pin": 4}), json!({"kind": "double", "bore_a": 16, "bore_b": 16})] {
            let p = plan_of(v.clone()).unwrap();
            let mut h = Fake::default();
            build(&mut h, "ujoint", v.clone()).unwrap();
            let mut pins = 0;
            for f in h.timeline.iter().filter(|f| f.kind == "sketch" && f.name.contains(" yoke ") && f.name.contains(" pin ") && !f.name.contains(" pin hole")) {
                // Drawn on a plane facing out along the pin, extruded back towards the axis.
                let o = &f.args["plane"]["plane"]["origin"];
                let from = o[0].as_f64().unwrap().hypot(o[1].as_f64().unwrap());
                let feature = f.name.strip_suffix(" profile").unwrap();
                let depth = h.args("solid.extrude").iter().find(|a| a["name"] == json!(feature)).unwrap()["distance"].as_f64().unwrap();
                let end = from - depth;
                assert!(end >= p.pin / 2.0 + p.gap - 1e-6, "{v}: {feature} ends {end:.3} from the axis; the other yoke's {} mm pin reaches {} from it", p.pin, p.pin / 2.0);
                // Still well into the ring's wall.
                assert!(p.c - end >= 0.75, "{v}: {feature} goes {:.3} into the ring", p.c - end);
                pins += 1;
            }
            assert_eq!(pins, 2 * p.centres.len(), "{v}");
        }
    }

    #[test]
    fn bought_pins_lower_ear_holes_keep_a_wall_over_the_flat() {
        // The flat the joint lies on cuts the lower ears; their pin holes run along the pins, 45°
        // below level, and reach lowest at the ears' outer faces, (c + gap + ear + hole / 2) / √2
        // below the axis: two printed lines of plastic stay under them there.
        let wall = Ctx::defaults().printer.min_wall();
        let mut seen = 0;
        for (pins, pin) in [("steel", 0.0), ("steel", 1.5), ("steel", 3.0), ("steel", 4.0), ("steel", 6.0), ("filament", 0.0)] {
            for bore in [3.0, 6.0, 10.0, 16.0] {
                for outside in [0.0, 60.0] {
                    let mut v = json!({"pins": pins, "bore_a": bore, "bore_b": bore, "outside": outside});
                    if pin > 0.0 {
                        v["pin"] = json!(pin);
                    }
                    let Ok(p) = plan_of(v.clone()) else { continue };
                    let lowest = (p.c + p.gap + p.ear + p.ear_hole / 2.0) * FRAC_1_SQRT_2;
                    assert!(lowest + wall <= -p.bed + 1e-9, "{v}: the lower holes reach {lowest:.3} under the axis, the flat is {:.3}", -p.bed);
                    assert!(p.ear >= 1.6, "{v}: {}", p.ear);
                    seen += 1;
                }
            }
        }
        assert!(seen >= 40, "{seen}");
        // The defaults among them: a 2 mm steel pin, a length of filament.
        assert!(plan_of(json!({"pins": "steel"})).is_ok() && plan_of(json!({"pins": "filament"})).is_ok());
    }

    #[test]
    fn the_print_face_point_keeps_clear_of_the_fixing_holes() {
        let z = print_face_z(0.0, 8.2, &[(3.6, 1.4)]);
        assert!((z - 3.6).abs() > 1.4 + 0.5 && (1.0..=7.2).contains(&z));
        assert_eq!(print_face_z(0.0, 10.0, &[]), 5.0);
    }

    #[test]
    fn a_hex_bore_wider_on_top_than_a_bridge_takes_a_45_degree_roof_over_a_short_flat() {
        let ctx = Ctx::defaults();
        let (layer, bridge) = (ctx.printer.layer, ctx.printer.bridge);
        let p = plan_of(json!({"bore_a": 16, "bore_b": 16})).unwrap();
        let bore = &p.bores[0];
        let drawn = lying_bore(bore, [0.0, 0.0], layer);
        let (top, lo, hi) = bore_ceiling(&drawn).unwrap();
        // A 16 mm hex lying on a flat: its top flat is wider than a bridge.
        assert!(hi - lo > bridge, "{lo} {hi}");
        let roofed = yoke_bore(bore, layer, bridge);
        let (roof, a, b) = bore_ceiling(&roofed).unwrap();
        assert!((b - a - ROOF_FLAT * bridge).abs() < 1e-6, "{a} {b}");
        // The roof's sides rise 45° from the hex's top corners to the flat.
        let half = (hi - lo) / 2.0;
        assert!(((roof - top) - (half - b)).abs() < 1e-6, "{roof} {top} {half} {b}");
        // The hex's other sides as drawn: its width across the corners and its floor.
        let span = |o: &[Piece]| {
            let pts: Vec<[f64; 2]> = o.iter().flat_map(|p| p.sample(0.01)).collect();
            let x = pts.iter().map(|q| q[0]).fold(f64::MIN, f64::max);
            let y = pts.iter().map(|q| q[1]).fold(f64::MAX, f64::min);
            (x, y)
        };
        let (dx, dy) = span(&drawn);
        let (rx, ry) = span(&roofed);
        assert!((dx - rx).abs() < 1e-6 && (dy - ry).abs() < 1e-6, "{dx} {rx} {dy} {ry}");
        // An 8 mm hex's flat is a bridge already: drawn as before.
        let small = &plan_of(json!({"bore_a": 8, "bore_b": 8})).unwrap().bores[0];
        let (_, lo, hi) = bore_ceiling(&lying_bore(small, [0.0, 0.0], layer)).unwrap();
        assert!(hi - lo <= bridge, "{lo} {hi} {:?}", small.shape);
        assert_eq!(yoke_bore(small, layer, bridge), lying_bore(small, [0.0, 0.0], layer));
    }

    #[test]
    fn a_set_screw_into_a_flat_ceiling_starts_on_two_bridge_layers_to_the_layer_grid() {
        use crate::tests::{build, Fake};
        let p = plan_of(json!({})).unwrap();
        let bore = &p.bores[0];
        let (ceiling, lo, hi) = bore_ceiling(&yoke_bore(bore, p.layer, p.bridge)).expect("the default bore has a flat ceiling");
        assert!(hi - lo <= p.bridge);
        let mut h = Fake::default();
        build(&mut h, "ujoint", json!({})).unwrap();
        let cuts = h.args("solid.extrude");
        let named = |n: &str| cuts.iter().filter(|a| a["name"].as_str().is_some_and(|s| s.ends_with(n))).map(|a| a["distance"].as_f64().unwrap()).collect::<Vec<f64>>();
        let (first, second) = (named("set screw bridge 1"), named("set screw bridge 2"));
        assert_eq!(first.len(), 2, "one per yoke");
        assert_eq!(second.len(), 2);
        for d in first {
            // From the ceiling up to the layer grid, a whole layer at least and under two.
            let top = ceiling + d - p.bed;
            assert!((top / p.layer - (top / p.layer).round()).abs() < 1e-4, "{top}");
            assert!(d >= p.layer - 1e-6 && d < 2.0 * p.layer, "{d}");
        }
        assert!(second.iter().all(|d| (d - p.layer).abs() < 1e-9), "{second:?}");
        // The hole itself after its bridge layers.
        let names: Vec<&str> = cuts.iter().filter_map(|a| a["name"].as_str()).collect();
        let hole = names.iter().position(|n| n.ends_with("yoke A 13 set screw")).unwrap();
        let bridge = names.iter().position(|n| n.ends_with("yoke A 13 set screw bridge 2")).unwrap();
        assert!(bridge < hole, "{names:?}");
    }
}
