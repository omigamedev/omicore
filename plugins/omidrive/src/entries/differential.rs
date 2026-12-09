//! The differential: a bevel differential in a case of two halves, its ring gear at the side (a
//! bevel ring and its pinion at 90°, the axle's layout) or at the centre (a flat spur ring between
//! the halves, driven by a gear beside it: the gearbox's layout), open or locked as a spool. The
//! plan, section 6.2, `differential`; the visual plan's `p-diff` card.
//!
//! Inside an open case: 2, 3 or 4 spider gears on a printed cross (or steel pins), between two side
//! gears keyed to the outdrives. The case turns on the outdrives, which carry the bearings: so each
//! half stands on a flat end as it prints, its cavity open upwards, and the cross lies in
//! half-round grooves in the split face rather than in holes lying down (the plan's rule). The
//! halves are pinned together at a flange round the split; the side ring pins to half A's end.
//! The outdrives are D shafts lying on their flat, ending in a dogbone cup (the coupling's, so its
//! dogbone fits), a hex or a D.
//!
//! The joints are the case's revolute, the side gears' and the spiders' revolutes on the case, and
//! the couplings between them: the pinion turns the case, side gear A turns side gear B the other
//! way through the spiders, and each spider spins z_side / z_spider as far. So driving the pinion
//! turns both outdrives with the case, and driving side gear A on the case differentiates them.

use super::coupling::{self, build_cup};
use super::gears::{Bevel, Spur};
use super::{Held, circle, extrude, place_fields, readme, revolve, round, short, warn, Ctx, Op};
use crate::drive;
use crate::{Failure, Host};
use omicore::bore::{print_backlash, Bore};
use omicore::gear::BevelGear;
use omicore::grain::{self, Grain};
use omicore::hardware::{Bearing, BEARINGS};
use omicore::kit::{end_cone_height, print_point};
use omicore::model::{Place, Run, V3};
use omicore::outline::{polar, Piece, P};
use omicore::schema::{choice, flag, int, num, opt, Entry, Field, Opt, Params, When};
use omicore::shaft::{Profile, Section};
use omicore::sketch::Plane;
use serde_json::{json, Value};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

const LAYOUTS: [Opt; 2] = [
    opt("side", "Bevel ring at the side").tip("A bevel ring on one end of the case, a pinion at 90°: an axle's layout").image("pictures/diff-side.png"),
    opt("centre", "Spur ring at the centre").tip("A spur ring between the case's halves, a gear beside it: a gearbox's layout").image("pictures/diff-centre.png"),
];

pub(crate) const KINDS: [Opt; 2] = [
    opt("open", "Open").tip("Spiders between two side gears: in a turn the outer wheel runs faster").image("pictures/diff-open.png"),
    opt("spool", "Locked (spool)").tip("Both outdrives keyed into the case, turning together: crawlers, drag cars").image("pictures/diff-spool.png"),
];

const SPIDERS: [Opt; 3] = [opt("2", "2"), opt("3", "3"), opt("4", "4")];

pub(crate) const OUTDRIVES: [Opt; 3] = [
    opt("cup", "Dogbone cup").tip("A slotted cup the Coupling command's dogbone plunges in").image("pictures/outdrive-cup.png"),
    opt("hex", "Hex").tip("A hex end, for a hex bore").image("pictures/outdrive-hex.png"),
    opt("d", "D shaft").tip("A plain D end, for a set-screw hub").image("pictures/outdrive-d.png"),
];

/// The fields of the gears in a differential's case, which the gearbox's and the axle's forms ask
/// for too, shown when `shown` holds.
pub(crate) fn inside_fields(shown: Option<When>) -> Vec<Field> {
    let with = |w: When| match &shown {
        Some(s) => s.clone().and(w),
        None => w,
    };
    let open = || with(When::NoneOf("diff", &["spool"]));
    let always = |f: Field| match &shown {
        Some(s) => f.when(s.clone()),
        None => f,
    };
    vec![
        always(choice("diff", "Differential", "open", &KINDS).help("Open, so the wheels turn at their own speeds in a turn, or locked as a spool").link(readme::DIFFERENTIALS)),
        choice("spiders", "Spider gears", "4", &SPIDERS).help("How many spiders turn on the cross: 2 always go together, 3 need side teeth that 3 divides, 4 an even number").link(readme::DIFFERENTIALS).when(open()).section("Spiders"),
        int("spider_teeth", "Spider teeth", 10, 8, 20).help("The spider gears' teeth: 10 is usual. With the side gears' they set the cones, atan(spider / side)").when(open()),
        int("side_teeth", "Side gear teeth", 16, 10, 30).help("The side gears' teeth, keyed to the outdrives: 2 × side ÷ spiders must be whole").when(open()),
        always(num("diff_module", "Spider module (mm, 0 = from the scale)", 0.0, 0.0, 3.0).help("The spiders' and side gears' module at their large end, in mm; it sizes the case. 0: 1.25 at 1/10, scaled, at least 0.8")),
        always(num("pressure_angle", "Pressure angle (°)", 20.0, 20.0, 25.0).help("The teeth's pressure angle, in degrees: 20 is standard, 25 makes stronger printed teeth. The ring and its pinion take it too")),
        num("cross_pin", "Cross pin Ø (mm, 0 = from the gears)", 0.0, 0.0, 10.0)
            .help("The spiders' pin, in mm: 3 at 1/10, or the largest the spiders take round a wall of two lines")
            .link(readme::DIFFERENTIALS)
            .when(open()),
        always(flag("steel_pin", "Steel pins", false).help("Bought steel rod for the cross pin (2 or 4 spiders) and steel dowels joining the case, in place of printed ones").link(readme::DIFFERENTIALS)),
    ]
}

/// The ring and pinion's fields, the differential's and the axle's.
pub(crate) fn ring_fields(shown: Option<When>) -> Vec<Field> {
    let at = |f: Field| match &shown {
        Some(s) => f.when(s.clone()),
        None => f,
    };
    vec![
        at(int("ring_teeth", "Ring teeth", 40, 20, 100).help("The ring gear's teeth: the ratio is ring / pinion, 40 / 13 = 3.08 as on an RC axle").link(readme::DIFFERENTIALS).section("Ring and pinion")),
        at(int("pinion_teeth", "Pinion teeth", 13, 8, 30).help("The pinion's teeth, on the input shaft: 10 to 15 is usual")),
        at(num("ring_module", "Ring module (mm, 0 = from the scale)", 0.0, 0.0, 3.0).help("The ring's and pinion's module, at the ring's large end for a bevel ring, in mm. 0: 1 at 1/10, scaled, at least 0.8")),
    ]
}

pub fn entry() -> Entry {
    let mut f = vec![choice("layout", "Ring gear", "side", &LAYOUTS).help("What drives the case: a bevel ring at one end, or a spur ring round the middle").link(readme::DIFFERENTIALS).section("Differential")];
    f.extend(inside_fields(None).into_iter().take(1));
    f.extend(ring_fields(None));
    f.extend(inside_fields(None).into_iter().skip(1));
    f.push(choice("outdrive", "Outdrives", "cup", &OUTDRIVES).help("What the outdrive shafts end in, outside the bearings").link(readme::OUTDRIVES).section("Outdrives"));
    f.extend(place_fields(Some((
        "Joints: it turns and differentiates",
        "Drive the pinion and the case turns; drive side gear A on the case and the outdrives turn opposite ways",
    ))));
    super::entry("differential", "Differential", "Differential", f)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    Side,
    Centre,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outdrive {
    Cup,
    Hex,
    D,
    /// No outdrives: the axle's half-shafts go into the side gears and through the case.
    Shafts,
}

/// What a differential is asked for, from a form: its own, a gearbox's or an axle's.
#[derive(Clone, Debug)]
pub struct Spec {
    pub layout: Layout,
    pub open: bool,
    pub spiders: u32,
    pub spider_teeth: u32,
    pub side_teeth: u32,
    pub module: f64,
    pub pressure_angle: f64,
    /// The cross pin, 0 for the largest the spiders take.
    pub pin: f64,
    pub steel: bool,
    pub ring_teeth: u32,
    /// The ring's module: 0 for 1 at 1/10, scaled, or larger where the ring needs it to fit.
    pub ring_module: f64,
    /// The pinion's teeth; none when a gearbox's train drives the ring.
    pub pinion_teeth: Option<u32>,
    pub outdrive: Outdrive,
    /// The outdrive shafts' size: a D whose round is a bearing's bore.
    pub shaft: f64,
    /// How far beyond the case's (or the side ring's) outer face the outdrives' ends start: the
    /// bearing and its gaps, or a gearbox's floor.
    pub outboard: f64,
    /// A centre ring's face width, 0 for six modules.
    pub ring_face: f64,
    /// The stems' first word: "Diff", or the part that holds it.
    pub tag: &'static str,
    /// Whether the pinion's shaft runs in bearings, as an axle's does: its size a bearing's bore.
    pub pinion_bearings: bool,
}

/// The bearing whose bore is `d`: the one whose outside is nearest twice the bore, as RC cars'
/// outdrive bearings are (5 × 10 × 4 on a 5 mm shaft). None when the table has no such bore.
pub fn bearing_for(d: f64) -> Option<Bearing> {
    BEARINGS.iter().filter(|b| (b.bore - d).abs() < 1e-9).min_by(|a, b| (a.outer - 2.0 * d).abs().total_cmp(&(b.outer - 2.0 * d).abs())).copied()
}

/// The largest bearing whose bore is `d`: a wheel's, which carries the car.
pub fn largest_bearing_for(d: f64) -> Option<Bearing> {
    BEARINGS.iter().filter(|b| (b.bore - d).abs() < 1e-9).max_by(|a, b| a.outer.total_cmp(&b.outer)).copied()
}

/// The shaft size from the scale that a bearing of the table takes: of the bores there are, the
/// nearest to `tenth` at this scale, and at least 3.
pub fn bearing_bore(ctx: &Ctx, tenth: f64) -> f64 {
    let want = (tenth * ctx.scale.factor()).max(3.0);
    let mut bores: Vec<f64> = BEARINGS.iter().map(|b| b.bore).collect();
    bores.sort_by(f64::total_cmp);
    bores.dedup();
    bores.into_iter().min_by(|a, b| (a - want).abs().total_cmp(&(b - want).abs())).unwrap_or(5.0)
}

/// The spec a differential's own form asks for.
pub fn spec_of(p: &Params, ctx: &Ctx) -> Spec {
    let layout = if p.choice("layout") == "centre" { Layout::Centre } else { Layout::Side };
    let outdrive = match p.choice("outdrive") {
        "hex" => Outdrive::Hex,
        "d" => Outdrive::D,
        _ => Outdrive::Cup,
    };
    let shaft = bearing_bore(ctx, 5.0);
    let bearing = bearing_for(shaft).map_or(4.0, |b| b.width_shielded);
    Spec {
        layout,
        pinion_teeth: Some(p.int("pinion_teeth")),
        ring_teeth: p.int("ring_teeth"),
        // 0: from the scale, larger where the ring needs it to fit the case.
        ring_module: p.num("ring_module"),
        outdrive,
        shaft,
        outboard: round(bearing + 1.0),
        ring_face: 0.0,
        tag: "Diff",
        pinion_bearings: false,
        ..inside_spec(p, ctx)
    }
}

/// The gears inside, from the fields [`inside_fields`] declares; the rest left to the caller.
pub fn inside_spec(p: &Params, ctx: &Ctx) -> Spec {
    Spec {
        layout: Layout::Centre,
        open: p.choice("diff") != "spool",
        spiders: p.choice("spiders").parse().unwrap_or(4),
        spider_teeth: p.int("spider_teeth"),
        side_teeth: p.int("side_teeth"),
        module: module_of(p.num("diff_module"), ctx, 1.25),
        pressure_angle: p.num("pressure_angle"),
        pin: p.num("cross_pin"),
        steel: p.flag("steel_pin"),
        ring_teeth: 40,
        ring_module: 1.0,
        pinion_teeth: None,
        outdrive: Outdrive::Cup,
        shaft: 5.0,
        outboard: 5.0,
        ring_face: 0.0,
        tag: "Diff",
        pinion_bearings: false,
    }
}

/// A module typed, or `tenth` at 1/10 scaled, to 0.05 mm, at least 0.8.
pub fn module_of(given: f64, ctx: &Ctx, tenth: f64) -> f64 {
    if given > 0.0 {
        given
    } else {
        ctx.scale.size(tenth, 0.8, 0.05)
    }
}

/// Pins: their diameter, the hole they press into, how many, where, and how long.
#[derive(Clone, Debug)]
pub struct Pins {
    pub d: f64,
    pub hole: f64,
    pub at: Vec<P>,
    /// How deep each blind hole is, from the face it opens on.
    pub depth: f64,
    pub length: f64,
}

/// The case's two halves: each a pot turned about the axis, standing on its flat outer end as it
/// prints, the split face up.
#[derive(Clone, Debug)]
pub struct Case {
    /// The outdrive shaft's hole through each end: round with the sliding fit, or a spool's keyed.
    pub bore: Bore,
    pub r_out: f64,
    /// The cavity's radius and depth from the split face (none in a spool).
    pub cavity: f64,
    pub depth: f64,
    /// The flange round the split: its radius and thickness, and the case pins in it.
    pub flange: (f64, f64),
    /// A centre ring's thickness: the flanges stand this far apart, the ring between them.
    pub ring_gap: f64,
    /// Each half's height, from its outer end to the split face.
    pub h: [f64; 2],
    /// The groove each cross arm lies in, its radius, from the cavity to `groove_end`.
    pub groove: f64,
    pub groove_end: f64,
    pub pins: Pins,
    /// A side ring's pins, into half A's end.
    pub ring_pins: Option<Pins>,
    pub chamfer: f64,
}

/// The spider cross: its arms' angles, radius as printed, the flat it lies on, and their length
/// from the axis.
#[derive(Clone, Debug)]
pub struct Cross {
    pub arms: Vec<f64>,
    pub pin: f64,
    pub bed: f64,
    pub reach: f64,
}

/// An outdrive shaft: a D lying on its flat, from its inner end in the side gear (or the case) out
/// through the bearing to its end, and the hex it ends in.
#[derive(Clone, Debug)]
pub struct Stub {
    pub section: Section,
    pub length: f64,
    pub bed: f64,
    pub hex: Option<(Section, f64)>,
    /// Where its inner end is along the axis, from the centre: −z on side A.
    pub inner: f64,
}

#[derive(Clone, Debug)]
pub enum Ring {
    Bevel(Bevel),
    Spur(Spur),
}

#[derive(Clone, Debug)]
pub struct Diff {
    pub spec: Spec,
    pub spider: Option<Bevel>,
    pub side: Option<Bevel>,
    /// The side gear's hub on its front face: its radius and height.
    pub side_hub: Option<(f64, f64)>,
    pub ring: Ring,
    pub pinion: Option<Ring>,
    /// A centre pinion's distance from the axis.
    pub centre_distance: f64,
    pub cross: Option<Cross>,
    pub case: Case,
    pub stubs: Vec<Stub>,
    pub cup: Option<(coupling::Plan, coupling::Bone)>,
    pub bearing: Bearing,
    /// The pinion's bore: a D on its shaft.
    pub pinion_bore: Bore,
    pub warnings: Vec<String>,
}

/// The spider's and side gears' refusals, named by their fields.
fn blame_spider(f: &'static str) -> &'static str {
    match f {
        "mate_teeth" => "side_teeth",
        "teeth" => "spider_teeth",
        _ => "diff_module",
    }
}

fn blame_side(f: &'static str) -> &'static str {
    match f {
        "mate_teeth" => "spider_teeth",
        "teeth" => "side_teeth",
        _ => "diff_module",
    }
}

fn blame_ring(f: &'static str) -> &'static str {
    match f {
        "mate_teeth" => "pinion_teeth",
        "teeth" => "ring_teeth",
        _ => "ring_module",
    }
}

fn blame_pinion(f: &'static str) -> &'static str {
    match f {
        "mate_teeth" => "ring_teeth",
        "teeth" => "pinion_teeth",
        _ => "ring_module",
    }
}

/// `x` down to a multiple of `step`.
fn floor_to(x: f64, step: f64) -> f64 {
    ((x / step) + 1e-9).floor() * step
}

fn bevel(teeth: u32, mate: u32, module: f64, pressure_angle: f64) -> BevelGear {
    BevelGear { teeth, mate_teeth: mate, module, pressure_angle, backlash: print_backlash(module), flank_points: 8, face_width: 0.0, back_thickness: 0.0 }
}

/// The angles of `n` pins between the cross's arms, the same seen from either half.
fn pin_angles(spiders: u32) -> Vec<f64> {
    if spiders == 3 {
        (0..3).map(|k| PI / 3.0 + 2.0 * PI / 3.0 * f64::from(k)).collect()
    } else {
        (0..4).map(|k| FRAC_PI_4 + FRAC_PI_2 * f64::from(k)).collect()
    }
}

/// Works out the differential `spec` asks for and checks it, before any command.
pub fn plan(spec: &Spec, ctx: &Ctx) -> Result<Diff, Failure> {
    let pr = &ctx.printer;
    let wall = pr.min_wall().max(0.9);
    let snug = pr.fit_snug + pr.hole_comp;
    let sliding = pr.fit_sliding + pr.hole_comp;
    let press = pr.fit_press + pr.hole_comp;
    let mut warnings = Vec::new();
    if spec.open && !drive::spiders_assemble(spec.side_teeth, spec.spiders) {
        let fits: Vec<String> = (10..=30).filter(|z: &u32| drive::spiders_assemble(*z, spec.spiders) && z.abs_diff(spec.side_teeth) <= 2).map(|z| z.to_string()).collect();
        return Err(Failure::Input("side_teeth", format!("is {}: {} spiders go together only when 2 × side teeth ÷ {} is whole: {} would", spec.side_teeth, spec.spiders, spec.spiders, fits.join(" or "))));
    }
    if spec.open && spec.steel && spec.spiders == 3 {
        return Err(Failure::Input("steel_pin", "is on, but three spiders turn on the printed Y cross: two or four take steel rods".into()));
    }
    let s = spec.shaft;
    let bearing = bearing_for(s).ok_or_else(|| Failure::Input("diff_module", format!("finds no bearing for a {s} mm outdrive in the table")))?;
    // The gears inside: a spider first without its bore, to find the largest pin it takes.
    let m = spec.module;
    let preview = ctx.preview;
    let probe = Bevel::of(format!("{} spider z{} m{}", spec.tag, spec.spider_teeth, short(m)), bevel(spec.spider_teeth, spec.side_teeth, m, spec.pressure_angle), Bore::NONE, blame_spider, "cross_pin", wall, preview)?;
    let most = floor_to(2.0 * (probe.room() - wall) - sliding, 0.25);
    let pin = if spec.pin > 0.0 { spec.pin } else { floor_to(ctx.scale.size(3.0, 1.0, 0.5).min(most), 0.25) };
    if spec.open && pin < 1.0 - 1e-9 {
        return Err(Failure::Input("diff_module", format!("is {} mm: a {}-tooth spider then takes a pin of {} mm at most round a {wall} mm wall; use a larger module or more spider teeth", short(m), spec.spider_teeth, short(most.max(0.0)))));
    }
    let spider = Bevel::of(probe.stem.clone(), probe.gear.clone(), Bore::round(pin, sliding), blame_spider, "cross_pin", wall, preview)?;
    let key = Section::new(Profile::D, s, 0.0).bore(snug);
    // A spool has no side gears: the case is sized as an open one's, the shafts keyed into it.
    let side_key = if spec.open { key } else { Bore::NONE };
    let side = Bevel::of(format!("{} side gear z{} m{}", spec.tag, spec.side_teeth, short(m)), bevel(spec.side_teeth, spec.spider_teeth, m, spec.pressure_angle), side_key, blame_side, "side_teeth", wall, preview)?;
    let a_sp = spider.apex();
    let a_sd = side.apex();
    // The side gears' hub, on their front faces towards the cross: as wide as the spiders' toes
    // allow. A side gear smaller than its spiders prints on the flat across its toe, where a hub
    // would stand: it has none.
    let hub_r = (side.front_radius() - 0.2).min(a_sp - spider.toe_z() - 0.5);
    let hub_h = round(a_sd - side.front_z() - (pin / 2.0 + 0.8));
    let side_hub = (spec.open && !side.toe_down && hub_r >= key.reach() + wall && hub_h >= 0.6).then(|| (round(hub_r), hub_h));
    // The case: its cavity round the spiders' backs and the side gears, the side gears' backs on a
    // floor behind a 0.5 mm thrust washer.
    let gap = pr.gap.max(0.3);
    // The farthest the spiders reach from the axis: their back faces' rims, turned about it.
    let spider_reach = spider.corners.iter().map(|c| (a_sp - c[1]).hypot(c[0])).fold(0.0, f64::max);
    let cavity = round(spider_reach.max(side.outside()) + gap);
    let depth = round(a_sd + 0.5 + gap);
    let r_out = round(cavity + 2.0f64.max(4.0 * pr.line));
    let groove = round((pin + sliding) / 2.0);
    let groove_end = round(r_out - 1.0);
    let chamfer = ctx.bed_chamfer();
    // Pins joining the halves, pressed into blind holes in the flange round the split.
    let pin_d = if spec.steel { ctx.scale.size(2.5, 1.5, 0.5).min(3.0) } else { ctx.scale.size(2.5, 1.5, 0.5) };
    let hole = round(pin_d + press);
    let pin_depth = ctx.layers((1.5 * pin_d).max(3.0));
    let r_pin = round(r_out + 1.2 + hole / 2.0);
    let r_fl = round(r_pin + hole / 2.0 + 1.2);
    let t_fl = ctx.layers(pin_depth + 1.2);
    // The outdrives' ends, which the pinion must clear beside a side ring.
    let section = Section::new(Profile::D, s, 0.0);
    let bed = section.bed(ctx.lean());
    let cup = match spec.outdrive {
        Outdrive::Cup => {
            let entry = coupling::entry();
            let values = json!({"kind": "dogbone", "bore_a": s, "bore_a_shape": "d", "bore_b": s, "bore_b_shape": "d", "fix": "set_screw"});
            let p = Params::check(&entry, &values)?;
            let plan = coupling::plan(&p, ctx)?;
            let bone = plan.bone.ok_or_else(|| Failure::Input("outdrive", "makes no cup".into()))?;
            warnings.extend(plan.warnings.iter().cloned());
            Some((plan, bone))
        }
        _ => None,
    };
    let hex = (spec.outdrive == Outdrive::Hex).then(|| (Section::new(Profile::Hex, ctx.scale.size(6.0, 3.0, 0.5).max(s + 1.0), 0.0), (2.0 * s).max(8.0)));
    let beside = match &cup {
        Some((_, b)) => b.cup_out,
        None => hex.as_ref().map_or(s / 2.0, |(hs, _)| hs.reach()),
    }
    .max(bearing.outer / 2.0);
    // The ring and its pinion, at the module asked for, or from the scale's up until they fit.
    let set = |m_r: f64| ring_set(spec, ctx, m_r, s, r_out, r_pin, hole, pin_depth, beside, wall);
    let ring = if spec.ring_module > 0.0 {
        set(spec.ring_module)?
    } else {
        let first = ctx.scale.size(1.0, 0.8, 0.05);
        let mut found = set(first);
        let mut m = first;
        while found.is_err() && m < 3.0 - 1e-9 {
            m = round(m + 0.05);
            if let Ok(r) = set(m) {
                found = Ok(r);
            }
        }
        found?
    };
    let RingSet { ring, ring_gap, ring_pins, pinion, centre_distance, pinion_bore } = ring;
    // Each half's height: room for its cavity and its end, and for the flange and the 45° cone
    // under it above the bed's chamfer.
    let t_end_b = ctx.layers(3.0);
    let t_end_a = match &ring_pins {
        Some(rp) => ctx.layers((rp.depth + end_cone_height(rp.hole / 2.0) + 1.2).max(3.0)),
        None => t_end_b,
    };
    let flange_room = chamfer + (r_fl - r_out) + t_fl + ring_gap / 2.0;
    let half = |t_end: f64| -> f64 {
        let need = if spec.open { depth + t_end } else { (2.0 * s).max(6.0) };
        ctx.layers(need.max(flange_room + 0.6))
    };
    let h = [half(t_end_a), half(t_end_b)];
    let case_bore = if spec.open { Bore::round(s, sliding) } else { key };
    let pins = Pins {
        d: pin_d,
        hole,
        at: pin_angles(spec.spiders).into_iter().map(|a| polar(r_pin, a)).map(|p| [round(p[0]), round(p[1])]).collect(),
        depth: pin_depth,
        length: round(ring_gap + 2.0 * pin_depth - 0.4),
    };
    let case = Case { bore: case_bore, r_out, cavity, depth, flange: (r_fl, t_fl), ring_gap, h, groove, groove_end, pins, ring_pins, chamfer };
    let cross = spec.open.then(|| {
        let n = spec.spiders;
        let arms = (0..n).map(|k| 2.0 * PI * f64::from(k) / f64::from(n)).collect();
        Cross { arms, pin, bed: omicore::shaft::round_bed(pin / 2.0, ctx.lean()), reach: round(groove_end - 0.3) }
    });
    // The outdrives: from the side gears' hubs (or near the split, in a spool) out through the
    // case's ends and the bearings to their ends.
    let inner = match (&side_hub, spec.open) {
        (Some(_), true) => round(pin / 2.0 + 1.1),
        (None, true) => round(a_sd - side.front_z() + 0.3),
        _ => 0.5,
    };
    let ends = match spec.layout {
        Layout::Side => [h[0] + ring_height(&ring), h[1]],
        Layout::Centre => [h[0], h[1]],
    };
    let reach = |end: f64| -> f64 {
        match (&spec.outdrive, &cup) {
            (Outdrive::Cup, Some((plan, _))) => end + spec.outboard + plan.depths[0] - 0.5,
            (Outdrive::Hex, _) => end + spec.outboard + (2.0 * s).max(8.0),
            _ => end + spec.outboard + (2.0 * s).max(10.0),
        }
    };
    let stubs = if spec.outdrive == Outdrive::Shafts {
        Vec::new()
    } else {
        let lengths: Vec<f64> = ends.iter().map(|e| round(reach(*e) - inner)).collect();
        let n = if (lengths[0] - lengths[1]).abs() < 1e-9 { 1 } else { 2 };
        lengths.iter().take(n).map(|l| Stub { section, length: *l, bed: hex.as_ref().map_or(bed, |(hs, _)| bed.max(hs.bed(ctx.lean()))), hex: hex.clone(), inner }).collect()
    };
    if pr.material.as_str() == "PLA" {
        warnings.push("a differential's gears heat as they work: print them in PETG, nylon or PC, not PLA, which softened within seconds in the research".into());
    }
    let open = spec.open;
    let mut spec = spec.clone();
    spec.ring_module = ring_module_of(&ring);
    Ok(Diff {
        spec,
        spider: open.then_some(spider),
        side: open.then_some(side),
        side_hub,
        ring,
        pinion,
        centre_distance,
        cross,
        case,
        stubs,
        cup,
        bearing,
        pinion_bore,
        warnings,
    })
}

/// How far a ring stands along the axis beyond half A's end: a bevel ring's height, none for a
/// spur ring between the halves.
fn ring_height(ring: &Ring) -> f64 {
    match ring {
        Ring::Bevel(b) => b.height(),
        Ring::Spur(_) => 0.0,
    }
}

/// A differential's ring and pinion, sized: what [`plan`] keeps of them.
struct RingSet {
    ring: Ring,
    ring_gap: f64,
    ring_pins: Option<Pins>,
    pinion: Option<Ring>,
    centre_distance: f64,
    pinion_bore: Bore,
}

/// The ring's module, as built.
fn ring_module_of(r: &Ring) -> f64 {
    match r {
        Ring::Bevel(b) => b.gear.module,
        Ring::Spur(s) => s.gear.module,
    }
}

/// The ring and its pinion at module `m_r`, checked against the case: a bevel ring's back on half
/// A's end, pinned through its web, its pinion's toe clear of the outdrive (`beside` from the
/// axis); or a spur ring round the case's middle, its roots outside the case's pins.
#[allow(clippy::too_many_arguments)]
fn ring_set(spec: &Spec, ctx: &Ctx, m_r: f64, s: f64, r_out: f64, r_pin: f64, hole: f64, pin_depth: f64, beside: f64, wall: f64) -> Result<RingSet, Failure> {
    let pr = &ctx.printer;
    let snug = pr.fit_snug + pr.hole_comp;
    let sliding = pr.fit_sliding + pr.hole_comp;
    let loose = pr.fit_loose + pr.hole_comp;
    let preview = ctx.preview;
    let pin_d = round(hole - (pr.fit_press + pr.hole_comp));
    // The pinion's shaft: a D from the scale, or the largest its roots leave a wall round; on a
    // bearing's bore when it runs in bearings, as an axle's does (3 mm at the least).
    let shaft = |room: f64, zp: u32| -> Result<Bore, Failure> {
        let fits = 2.0 * (room - wall) - snug;
        let from_scale = ctx.scale.size(5.0, 2.0, 0.5);
        let d = if spec.pinion_bearings {
            BEARINGS.iter().map(|b| b.bore).filter(|b| *b <= fits.min(from_scale.max(3.0)) + 1e-9).fold(0.0, f64::max)
        } else {
            from_scale.min(floor_to(fits, 0.5))
        };
        if d < 2.0 {
            return Err(Failure::Input("pinion_teeth", format!("is {zp}: the pinion then has no room for a 2 mm shaft; use more pinion teeth or a larger ring module")));
        }
        Ok(Section::new(Profile::D, d, 0.0).bore(snug))
    };
    match spec.layout {
        Layout::Side => {
            let zp = spec.pinion_teeth.unwrap_or(13);
            let ring_bore = Bore::round(s, loose);
            let ring = Bevel::of(format!("{} ring z{} m{}", spec.tag, spec.ring_teeth, short(m_r)), bevel(spec.ring_teeth, zp, m_r, spec.pressure_angle), ring_bore, blame_ring, "ring_teeth", wall, preview)?;
            // Pins through the ring's web into half A's end, clear of its bore and inside both.
            let lo = ring_bore.reach().max((s + sliding) / 2.0) + 1.2 + hole / 2.0;
            let hi = ring.front_radius().min(r_out) - 1.2 - hole / 2.0;
            if lo > hi {
                return Err(Failure::Input("ring_teeth", format!("leaves no room in the ring's web for its pins: {:.1} mm between its bore and its roots; use more ring teeth or a larger ring module", (ring.front_radius() - ring_bore.reach()).max(0.0))));
            }
            let r = round((lo + hi) / 2.0);
            let at: Vec<P> = (0..4).map(|k| polar(r, FRAC_PI_2 * f64::from(k))).map(|p| [round(p[0]), round(p[1])]).collect();
            // As long as the case's pins, when that leaves them deep enough in half A, so one part
            // serves both.
            let case_length = round(2.0 * pin_depth - 0.4);
            let shared = case_length - ring.front_z() + 0.3;
            let depth = if shared >= (1.5 * pin_d).max(3.0) - 1e-9 { round(shared) } else { pin_depth };
            let ring_pins = Pins { d: pin_d, hole, at, depth, length: round(ring.front_z() + depth - 0.3) };
            let (pinion, pinion_bore) = match spec.pinion_teeth {
                Some(zp) => {
                    let gear = bevel(zp, spec.ring_teeth, m_r, spec.pressure_angle);
                    let probe = Bevel::of(format!("{} pinion z{} m{}", spec.tag, zp, short(m_r)), gear, Bore::NONE, blame_pinion, "pinion_teeth", wall, preview)?;
                    let bore = shaft(probe.room(), zp)?;
                    let p = Bevel::of(probe.stem.clone(), probe.gear.clone(), bore, blame_pinion, "pinion_teeth", wall, preview)?;
                    // The pinion meets the ring beyond half A's end, beside the outdrive: its toe
                    // must clear the bearing and the cup there.
                    let toe = p.apex() - p.height();
                    if toe < beside + 1.0 {
                        return Err(Failure::Input("ring_teeth", format!("puts the pinion's toe {:.1} mm from the axis, against the outdrive's {:.1} mm: use more ring teeth or a larger ring module", toe, beside)));
                    }
                    (Some(Ring::Bevel(p)), bore)
                }
                None => (None, Bore::NONE),
            };
            Ok(RingSet { ring: Ring::Bevel(ring), ring_gap: 0.0, ring_pins: Some(ring_pins), pinion, centre_distance: 0.0, pinion_bore })
        }
        Layout::Centre => {
            let face = if spec.ring_face > 0.0 { spec.ring_face } else { ctx.layers(6.0 * m_r) };
            let ring = Spur::new(format!("{} spur ring z{} m{}", spec.tag, spec.ring_teeth, short(m_r)), spec.ring_teeth, m_r, spec.pressure_angle, print_backlash(m_r), face, Bore::round(2.0 * r_out, snug));
            ring.check("ring_teeth", "ring_teeth", 0.0)?;
            if ring.root() < r_pin + hole / 2.0 + 1.2 {
                return Err(Failure::Input("ring_teeth", format!("is {}: a spur ring of {} teeth at module {} has its roots {:.1} mm out, inside the case's flange and pins ({:.1}); use more teeth or a larger module", spec.ring_teeth, spec.ring_teeth, short(m_r), ring.root(), r_pin + hole / 2.0 + 1.2)));
            }
            let (pinion, pinion_bore, a) = match spec.pinion_teeth {
                Some(zp) => {
                    let probe = Spur::new(String::new(), zp, m_r, spec.pressure_angle, 0.0, face, Bore::NONE);
                    let bore = shaft(probe.root(), zp)?;
                    let p = Spur::new(format!("{} pinion z{} m{}", spec.tag, zp, short(m_r)), zp, m_r, spec.pressure_angle, print_backlash(m_r), face, bore);
                    p.check("pinion_teeth", "pinion_teeth", wall)?;
                    (Some(Ring::Spur(p)), bore, m_r * f64::from(spec.ring_teeth + zp) / 2.0)
                }
                None => (None, Bore::NONE, 0.0),
            };
            Ok(RingSet { ring: Ring::Spur(ring), ring_gap: face, ring_pins: None, pinion, centre_distance: a, pinion_bore })
        }
    }
}

/// The parts' stems, for the run's names.
pub fn stems(d: &Diff) -> Vec<String> {
    let t = d.spec.tag;
    let od = short(2.0 * d.case.flange.0);
    let word = if d.spec.open { "case" } else { "spool" };
    let mut out = match d.spec.layout {
        Layout::Side => vec![format!("{t} {word} A {od}"), format!("{t} {word} B {od}")],
        Layout::Centre => vec![format!("{t} {word} {od}")],
    };
    out.push(ring_stem(&d.ring).to_string());
    if let Some(p) = &d.pinion {
        out.push(ring_stem(p).to_string());
    }
    if let (Some(side), Some(spider)) = (&d.side, &d.spider) {
        out.push(side.stem.clone());
        out.push(spider.stem.clone());
    }
    if let Some(c) = &d.cross {
        if d.spec.steel {
            out.push(format!("{t} cross pin {} x {} (steel)", short(c.pin), short(2.0 * c.reach)));
            if c.arms.len() == 4 {
                out.push(format!("{t} half pin {} x {} (steel)", short(c.pin), short(half_pin(c))));
            }
        } else {
            out.push(format!("{t} cross {} x {}", c.arms.len(), short(c.pin)));
        }
    }
    for (k, s) in d.stubs.iter().enumerate() {
        out.push(stub_stem(d, k, s));
    }
    if let Some((_, b)) = &d.cup {
        out.push(format!("{t} cup {}", short(2.0 * b.cup_out)));
    }
    out.push(pin_stem(d, &d.case.pins, "case"));
    if let Some(rp) = d.case.ring_pins.as_ref().filter(|rp| !shares_pins(d, rp)) {
        out.push(pin_stem(d, rp, "ring"));
    }
    out
}

/// Whether the side ring's pins are the case's: as long, so one part placed in all their holes.
fn shares_pins(d: &Diff, rp: &Pins) -> bool {
    (rp.length - d.case.pins.length).abs() < 1e-9
}

fn ring_stem(r: &Ring) -> &str {
    match r {
        Ring::Bevel(b) => &b.stem,
        Ring::Spur(s) => &s.stem,
    }
}

fn stub_stem(d: &Diff, k: usize, s: &Stub) -> String {
    let which = if d.stubs.len() == 1 { String::new() } else if k == 0 { " A".to_string() } else { " B".to_string() };
    format!("{} outdrive{which} d {} x {}", d.spec.tag, short(s.section.size), short(s.length))
}

fn pin_stem(d: &Diff, p: &Pins, what: &str) -> String {
    format!("{} {what} pin {} x {}{}", d.spec.tag, short(p.d), short(p.length), if d.spec.steel { " (steel)" } else { "" })
}

/// A 4-spider cross's steel half pins: from the through pin out to the grooves' end.
fn half_pin(c: &Cross) -> f64 {
    round(c.reach - c.pin / 2.0 - 0.2)
}

/// What a built differential made, for the caller's joints and couplings.
pub struct Parts {
    pub case: usize,
    pub ring: usize,
    pub pinion: Option<usize>,
    /// Each side's output: its side gear, or in a spool the case.
    pub sides: [usize; 2],
    /// The outdrive shafts, side A's and side B's.
    pub outdrives: Vec<usize>,
    /// The case's first pin, whose part a housing may place again in its own holes.
    pub pin: Option<usize>,
    /// The parts held where they are on the case: its other half, the ring, the cross and the
    /// pins, for the caller's [`Held`] (none without joints).
    pub held: Vec<usize>,
}

/// The joint a part turns on: on `on`, or on the design.
fn turn(run: &mut Run, part: usize, on: Option<usize>) {
    match on {
        Some(h) => run.turns_on(part, h),
        None => run.turns(part),
    }
}

/// Builds the differential into `run`, its centre at `at` in the set's frame, its axis along `at`'s
/// Z. With `joints`, the case turns on `on` (or the design) and every part is joined.
pub fn build(run: &mut Run, ctx: &Ctx, d: &Diff, at: Place, on: Option<usize>, joints: bool, out: &mut Value) -> Result<Parts, Failure> {
    let c = &d.case;
    let stems = stems(d);
    let mut names = stems.iter();
    let mut next = || names.next().cloned().unwrap_or_default();
    // The case's halves.
    let (ca, _) = run.part(&next())?;
    build_half(run, d, 0)?;
    run.layers(case_grain(ctx, d));
    run.place(ca, Place::shift([0.0, 0.0, -c.h[0]]).then(&at));
    let place_b = Place::about_x(PI).then(&Place::shift([0.0, 0.0, c.h[1]])).then(&at);
    let cb = match d.spec.layout {
        Layout::Side => {
            let (cb, _) = run.part(&next())?;
            build_half(run, d, 1)?;
            run.layers(case_grain(ctx, d));
            run.place(cb, place_b);
            cb
        }
        Layout::Centre => run.again(ca, place_b)?,
    };
    // The ring, and the pinion that drives it.
    let (ring, ring_place) = match &d.ring {
        Ring::Bevel(b) => {
            let (part, name) = b.build(run)?;
            build_ring_extras(run, ctx, d, b, &name)?;
            run.layers(ctx.grain("on its back face").load(b.teeth()).load(grain::hoop("the case's pins' holes", grain::Z)));
            (part, Place::about_x(PI).then(&Place::shift([0.0, 0.0, -c.h[0]])))
        }
        Ring::Spur(s) => {
            let (part, name) = s.build(run, 0.0)?;
            let holes: Vec<Piece> = c.pins.at.iter().map(|p| circle(*p, c.pins.hole / 2.0)).collect();
            extrude(run, &name, "pin holes", Plane::Across(-0.5), &holes, s.face + 1.0, Op::Cut, json!({}))?;
            run.print_face(s.print_point(0.0))?;
            run.layers(ctx.grain("flat").load(s.teeth()).load(grain::hoop("the case's pins' holes", grain::Z)));
            (part, Place::shift([0.0, 0.0, -s.face / 2.0]))
        }
    };
    next();
    run.place(ring, ring_place.then(&at));
    // The pinion: at 90° through the ring's apex beyond half A, or beside a spur ring.
    let pinion = match &d.pinion {
        Some(Ring::Bevel(p)) => {
            let (part, _) = p.build(run)?;
            run.print_face(p.print_point(FRAC_PI_4))?;
            run.layers(gear_grain(ctx, p.toe_down, p.teeth()));
            let Ring::Bevel(r) = &d.ring else { unreachable!() };
            let z_apex = -c.h[0] - r.apex();
            let zp = f64::from(p.gear.teeth);
            run.place(part, Place::about_z(PI / zp).then(&Place::about_y(-FRAC_PI_2)).then(&Place::shift([p.apex(), 0.0, z_apex])).then(&at));
            next();
            Some(part)
        }
        Some(Ring::Spur(p)) => {
            let (part, _) = p.build(run, PI - PI / f64::from(p.gear.teeth))?;
            run.print_face(p.print_point(0.0))?;
            run.layers(gear_grain(ctx, false, p.teeth()));
            run.place(part, Place::shift([d.centre_distance, 0.0, -p.face / 2.0]).then(&at));
            next();
            Some(part)
        }
        None => None,
    };
    // The gears inside, the cross and the outdrives.
    let mut sides = [ca, ca];
    let mut spiders = Vec::new();
    let mut cross_parts = Vec::new();
    let side_places = side_places(d);
    if let (Some(side), Some(spider), Some(cross)) = (&d.side, &d.spider, &d.cross) {
        let (sa, name) = side.build(run)?;
        if let Some((r, hh)) = d.side_hub {
            let mut hub = vec![circle([0.0, 0.0], r)];
            hub.extend(side.bore.outline([0.0, 0.0], 0.0));
            extrude(run, &name, "hub", Plane::Across(side.front_z()), &hub, hh, Op::Join, json!({}))?;
        }
        run.print_face(side.print_point(0.0))?;
        run.layers(gear_grain(ctx, side.toe_down, side.teeth()));
        run.place(sa, side_places[0].then(&at));
        let sb = run.again(sa, side_places[1].then(&at))?;
        sides = [sa, sb];
        next();
        let (s0, _) = spider.build(run)?;
        run.print_face(spider.print_point(0.0))?;
        run.layers(gear_grain(ctx, spider.toe_down, spider.teeth()).load(grain::hoop("the cross's arm in its bore", grain::Z)));
        next();
        for (k, place) in spider_places(d).into_iter().enumerate() {
            let place = place.then(&at);
            if k == 0 {
                run.place(s0, place);
                spiders.push(s0);
            } else {
                spiders.push(run.again(s0, place)?);
            }
        }
        cross_parts = build_cross(run, ctx, d, cross, &at, &mut next)?;
    }
    // The outdrive shafts, their flats where the side gears' (or the case's) keys are.
    let mut outdrives = Vec::new();
    let flats = outdrive_flats(d);
    let mut built = Vec::new();
    for s in &d.stubs {
        let (part, _) = run.part(&next())?;
        build_stub(run, s)?;
        run.layers(ctx.grain("lying on its flat").up(grain::Y).load(grain::twist("the shaft", grain::Z)));
        built.push(part);
    }
    for k in 0..if d.stubs.is_empty() { 0 } else { 2 } {
        let s = &d.stubs[k.min(d.stubs.len() - 1)];
        let orient = if k == 0 { Place::about_x(PI) } else { Place::HOME };
        let z = if k == 0 { -s.inner } else { s.inner };
        let place = Place::about_z(spin_for(&orient, flats[k])).then(&orient).then(&Place::shift([0.0, 0.0, z])).then(&at);
        let part = if k < built.len() {
            run.place(built[k], place);
            built[k]
        } else {
            run.again(built[0], place)?
        };
        outdrives.push(part);
    }
    // The cups on their ends.
    let mut cups = Vec::new();
    if let Some((plan, bone)) = &d.cup {
        let (cup, _) = run.part(&next())?;
        build_cup(run, ctx, plan, bone, 0, false)?;
        for k in 0..2 {
            let end = if k == 0 { -(c.h[0] + ring_height(&d.ring) + d.spec.outboard) } else { c.h[1] + d.spec.outboard };
            let orient = if k == 0 { Place::about_x(PI) } else { Place::HOME };
            let place = Place::about_z(spin_for(&orient, flats[k])).then(&orient).then(&Place::shift([0.0, 0.0, end])).then(&at);
            if k == 0 {
                run.place(cup, place);
                cups.push(cup);
            } else {
                cups.push(run.again(cup, place)?);
            }
        }
    }
    // The pins joining the case, and the side ring's.
    let mut pins: Vec<usize> = Vec::new();
    let z0 = -(c.ring_gap / 2.0 + c.pins.depth - 0.2);
    pins.extend(build_pins(run, ctx, d, &c.pins, &next(), z0, &at)?);
    if let Some(rp) = &c.ring_pins {
        let Ring::Bevel(r) = &d.ring else { unreachable!() };
        let z0 = -c.h[0] - r.front_z() + 0.1;
        if shares_pins(d, rp) {
            // Shifted copies of the case's first pin: from its hole to each of the ring's.
            let first = pins[0];
            let (from, z_case) = (c.pins.at[0], round(-(c.ring_gap / 2.0 + c.pins.depth - 0.2)));
            for xy in &rp.at {
                pins.push(run.again_by(first, at.direction([xy[0] - from[0], xy[1] - from[1], round(z0) - z_case]))?);
            }
        } else {
            pins.extend(build_pins(run, ctx, d, rp, &next(), z0, &at)?);
        }
    }
    let mut held = Vec::new();
    if joints {
        turn(run, ca, on);
        held.extend([cb, ring]);
        let ring_teeth = f64::from(d.spec.ring_teeth);
        if let Some(p) = pinion {
            turn(run, p, on);
            let same = pinion_turns_case_same_way(d);
            run.geared(p, ca, d.pinion.as_ref().map_or(1.0, |r| f64::from(ring_teeth_of(r))), ring_teeth, same, false);
        }
        if d.spec.open {
            run.turns_on(sides[0], ca);
            run.turns_on(sides[1], ca);
            let (zs, zp) = (f64::from(d.spec.side_teeth), f64::from(d.spec.spider_teeth));
            // Side gear B turns the other way in the case, through the spiders: the same way as its
            // joint counts, its axis being the other way round.
            run.geared(sides[0], sides[1], 1.0, 1.0, side_b_same_way(d), false);
            for (k, s) in spiders.iter().enumerate() {
                run.turns_on(*s, ca);
                run.geared(sides[0], *s, zs, zp, spider_same_way(d, k), false);
            }
            held.extend(&cross_parts);
        }
        for (k, o) in outdrives.iter().enumerate() {
            run.fixed_on(*o, if d.spec.open { sides[k] } else { ca });
        }
        for (k, cup) in cups.iter().enumerate() {
            run.fixed_on(*cup, outdrives[k]);
        }
        held.extend(&pins);
    }
    describe(d, out);
    Ok(Parts { case: ca, ring, pinion, sides, outdrives, pin: pins.first().copied(), held })
}

fn ring_teeth_of(r: &Ring) -> u32 {
    match r {
        Ring::Bevel(b) => b.gear.teeth,
        Ring::Spur(s) => s.gear.teeth,
    }
}

/// The turn about its own Z that brings a part's +Y, placed by `orient`, onto `target`: an
/// outdrive's D flat onto its side gear's.
pub fn spin_for(orient: &Place, target: V3) -> f64 {
    let local = orient.inverse().direction(target);
    (-local[0]).atan2(local[1])
}

/// Where the side gears go in the case's frame: A on −Z, its back on the floor behind its washer,
/// a tooth on +X (or a gap, when the spiders' teeth are odd); B turned over on +Z.
/// Which way the flats of the shafts out of each side face, A's and B's: where the side gears'
/// keys have theirs, or a spool's case halves', the second turned over.
pub fn outdrive_flats(d: &Diff) -> [[f64; 3]; 2] {
    if d.spec.open {
        let s = side_places(d);
        [s[0].direction([0.0, 1.0, 0.0]), s[1].direction([0.0, 1.0, 0.0])]
    } else {
        [[0.0, 1.0, 0.0], [0.0, -1.0, 0.0]]
    }
}

pub fn side_places(d: &Diff) -> [Place; 2] {
    let Some(side) = &d.side else { return [Place::HOME, Place::HOME] };
    let a = side.apex();
    let zs = f64::from(d.spec.side_teeth);
    let spin = if d.spec.spider_teeth % 2 == 1 { PI / zs } else { 0.0 };
    [Place::about_z(spin).then(&Place::shift([0.0, 0.0, -a])), Place::about_x(PI).then(&Place::shift([0.0, 0.0, a]))]
}

/// Where the spiders go: their apexes at the centre, their axes along the cross's arms pointing in,
/// each turned so its teeth go between both side gears' (the assembly check makes that possible):
/// spider k by a half tooth less z_side / z_spider of its arm's angle.
pub fn spider_places(d: &Diff) -> Vec<Place> {
    let (Some(spider), Some(cross)) = (&d.spider, &d.cross) else { return Vec::new() };
    let (zs, zp) = (f64::from(d.spec.side_teeth), f64::from(d.spec.spider_teeth));
    cross.arms.iter().map(|&theta| Place::about_z(PI / zp - zs / zp * theta).then(&Place::about_y(-FRAC_PI_2)).then(&Place::shift([spider.apex(), 0.0, 0.0])).then(&Place::about_z(theta))).collect()
}

/// Whether the case's joint turns the same way as the pinion's, as their axes count them.
fn pinion_turns_case_same_way(d: &Diff) -> bool {
    match (&d.ring, &d.pinion) {
        (Ring::Bevel(r), Some(Ring::Bevel(p))) => {
            let z_apex = -d.case.h[0] - r.apex();
            let (rc, delta) = (r.gear.cone_distance(), r.gear.pitch_angle());
            let contact = [rc * delta.sin(), 0.0, z_apex + rc * delta.cos()];
            let _ = p;
            drive::same_way([0.0, 0.0, 1.0], [0.0; 3], [-1.0, 0.0, 0.0], [0.0, 0.0, z_apex], contact)
        }
        (Ring::Spur(r), _) => drive::same_way([0.0, 0.0, 1.0], [0.0; 3], [0.0, 0.0, 1.0], [d.centre_distance, 0.0, 0.0], [r.pitch(), 0.0, 0.0]),
        _ => false,
    }
}

/// The contact of side gear A (or B) and spider k, from the centre.
fn side_contact(d: &Diff, k: usize, b: bool) -> V3 {
    let Some(side) = &d.side else { return [0.0; 3] };
    let (rc, delta) = (side.gear.cone_distance(), side.gear.pitch_angle());
    let theta = d.cross.as_ref().map_or(0.0, |c| c.arms[k]);
    let z = if b { rc * delta.cos() } else { -rc * delta.cos() };
    let r = rc * delta.sin();
    [r * theta.cos(), r * theta.sin(), z]
}

fn spider_same_way(d: &Diff, k: usize) -> bool {
    let theta = d.cross.as_ref().map_or(0.0, |c| c.arms[k]);
    drive::same_way([0.0, 0.0, 1.0], [0.0; 3], [-theta.cos(), -theta.sin(), 0.0], [0.0; 3], side_contact(d, k, false))
}

fn side_b_same_way(d: &Diff) -> bool {
    let into_b = drive::same_way([-1.0, 0.0, 0.0], [0.0; 3], [0.0, 0.0, -1.0], [0.0; 3], side_contact(d, 0, true));
    spider_same_way(d, 0) == into_b
}

/// One half of the case, standing on its outer end: turned from its half section, the cross's
/// grooves and the case pins' holes cut in its split face, a spool's keyed bore, a side ring's pin
/// holes in half A's end, and its print face on its end.
fn build_half(run: &mut Run, d: &Diff, k: usize) -> Result<(), Failure> {
    let c = &d.case;
    let name = run.body();
    let h = c.h[k];
    let rb = if d.spec.open { c.bore.reach() } else { 0.0 };
    let mouth = if rb > 0.0 { 0.3 } else { 0.0 };
    let (r_fl, t_fl) = c.flange;
    let fl_top = h - c.ring_gap / 2.0;
    let fl_bottom = fl_top - t_fl;
    let mut s: Vec<P> = vec![[rb + mouth, 0.0], [c.r_out - c.chamfer, 0.0], [c.r_out, c.chamfer], [c.r_out, fl_bottom - (r_fl - c.r_out)], [r_fl, fl_bottom], [r_fl, fl_top]];
    if c.ring_gap > 0.0 {
        s.extend([[c.r_out, fl_top], [c.r_out, h]]);
    }
    if d.spec.open {
        s.extend([[c.cavity, h], [c.cavity, h - c.depth], [rb, h - c.depth], [rb, mouth]]);
    } else {
        s.push([0.0, h]);
    }
    let s: Vec<P> = s.into_iter().map(|p| [round(p[0]), round(p[1])]).collect();
    revolve(run, &name, "body", &s, Op::New)?;
    if !d.spec.open {
        // A spool's shafts are keyed in: their D through each end.
        extrude(run, &name, "key", Plane::Across(-0.5), &c.bore.outline([0.0, 0.0], 0.0), h + 1.0, Op::Cut, json!({}))?;
    }
    if let Some(cross) = &d.cross {
        // Half-round grooves for the cross's arms, open upwards in the split face.
        let n = cross.arms.len();
        let through = n % 2 == 0;
        let arms: Vec<f64> = if through { cross.arms.iter().take(n / 2).copied().collect() } else { cross.arms.clone() };
        for (j, a) in arms.iter().enumerate() {
            let length = if through { 2.0 * c.groove_end } else { c.groove_end };
            extrude(run, &name, &format!("groove {}", j + 1), Plane::Facing(*a, c.groove_end), &[circle([0.0, h], c.groove)], length, Op::Cut, json!({"direction": "negative"}))?;
        }
    }
    let holes: Vec<Piece> = c.pins.at.iter().map(|p| circle(*p, c.pins.hole / 2.0)).collect();
    extrude(run, &name, "pin holes", Plane::Across(fl_top), &holes, c.pins.depth, Op::Cut, json!({"direction": "negative"}))?;
    let mut bed_face: Vec<Piece> = vec![circle([0.0, 0.0], c.r_out - c.chamfer)];
    if rb > 0.0 {
        bed_face.push(circle([0.0, 0.0], rb + mouth));
    } else {
        bed_face.extend(c.bore.outline([0.0, 0.0], 0.0));
    }
    if let (0, Some(rp), Layout::Side) = (k, &c.ring_pins, d.spec.layout) {
        // The side ring's pins, up into half A's end from the bed, ending in 90° cones.
        let holes: Vec<Piece> = rp.at.iter().map(|p| circle(*p, rp.hole / 2.0)).collect();
        extrude(run, &name, "ring pin holes", Plane::Across(-0.5), &holes, rp.depth + 0.5, Op::Cut, json!({}))?;
        let r = rp.hole / 2.0;
        extrude(run, &name, "ring pin ends", Plane::Across(rp.depth), &holes, round(end_cone_height(r) - 0.05), Op::Cut, json!({"taper": "-45 deg"}))?;
        bed_face.extend(holes);
    }
    // Midway round between the ring's pins, on the end it stands on.
    let a = FRAC_PI_4;
    let from = polar(rb + mouth, a);
    let to = polar(c.r_out - c.chamfer, a);
    match print_point(&bed_face, from, to) {
        Some((p, _)) => run.print_face([round(p[0]), round(p[1]), 0.0])?,
        None => return Err(Failure::Input("diff_module", "leaves the case's ends no flat to print on".into())),
    }
    Ok(())
}

/// A case half's grain, standing on its outer end: the ring's torque twists it about its axis across
/// its layers, to the cross's grooves in its split face (or a spool's keys), against what both
/// printed outdrive shafts carry together; the cross presses on its grooves' sides; its pins and
/// shafts stand in their holes.
fn case_grain(ctx: &Ctx, d: &Diff) -> Grain {
    let c = &d.case;
    let inner = if d.spec.open { c.cavity } else { c.bore.reach() };
    // Two shafts' torque: a shaft 2^(1/3) as thick.
    let shaft = d.spec.shaft / 2.0 * 2f64.cbrt();
    let mut g = ctx.grain("standing on its outer end").load(ctx.hub_twist(grain::twist("the case", grain::Z), inner, c.r_out, shaft)).load(grain::hoop("the pins' and shafts' holes", grain::Z));
    if d.cross.is_some() {
        g = g.load(grain::press("the cross's grooves", grain::X));
    }
    g
}

/// A gear's grain: flat on a face, or a bevel on its back or its toe, and its teeth.
fn gear_grain(ctx: &Ctx, toe_down: bool, teeth: omicore::grain::Load) -> Grain {
    ctx.grain(if toe_down { "on the flat across its toe" } else { "on its back face" }).load(teeth)
}

/// The side ring's pin holes through its web, at the same angles seen turned over, and its print
/// face on its back, between them.
fn build_ring_extras(run: &mut Run, _ctx: &Ctx, d: &Diff, ring: &Bevel, name: &str) -> Result<(), Failure> {
    if let Some(rp) = &d.case.ring_pins {
        let holes: Vec<Piece> = rp.at.iter().map(|p| circle([p[0], -p[1]], rp.hole / 2.0)).collect();
        extrude(run, name, "pin holes", Plane::Across(-0.5), &holes, ring.front_z() + 1.0, Op::Cut, json!({}))?;
    }
    run.print_face(ring.print_point(FRAC_PI_4))?;
    Ok(())
}

/// The cross: arms lying on a flat in the split plane, printed flat; or bought steel rods, a
/// through pin and, with four spiders, two half pins.
fn build_cross(run: &mut Run, ctx: &Ctx, d: &Diff, cross: &Cross, at: &Place, next: &mut dyn FnMut() -> String) -> Result<Vec<usize>, Failure> {
    let n = cross.arms.len();
    let r = cross.pin / 2.0;
    let mut parts = Vec::new();
    if d.spec.steel {
        // A through pin along the first arm, and with four spiders two halves along the others.
        let (through, name) = run.part(&next())?;
        let round_pin = Bore::round(cross.pin, 0.0).outline([0.0, 0.0], 0.0);
        extrude(run, &name, "rod", Plane::Across(0.0), &round_pin, 2.0 * cross.reach, Op::New, json!({}))?;
        run.place(through, Place::about_y(FRAC_PI_2).then(&Place::shift([-cross.reach, 0.0, 0.0])).then(at));
        parts.push(through);
        if n == 4 {
            let (half, name) = run.part(&next())?;
            extrude(run, &name, "rod", Plane::Across(0.0), &round_pin, half_pin(cross), Op::New, json!({}))?;
            for (k, a) in [FRAC_PI_2, -FRAC_PI_2].into_iter().enumerate() {
                let place = Place::about_y(FRAC_PI_2).then(&Place::shift([r + 0.2, 0.0, 0.0])).then(&Place::about_z(a)).then(at);
                if k == 0 {
                    run.place(half, place);
                    parts.push(half);
                } else {
                    parts.push(run.again(half, place)?);
                }
            }
        }
        let _ = ctx;
        return Ok(parts);
    }
    let (part, name) = run.part(&next())?;
    let section = Section::new(Profile::Round, cross.pin, 0.0).outline(cross.bed);
    let through = n % 2 == 0;
    for (k, a) in cross.arms.iter().enumerate().take(if through { n / 2 } else { n }) {
        let (u, w) = ([a.cos(), a.sin(), 0.0], [-a.sin(), a.cos(), 0.0]);
        let start = if through { -cross.reach } else { 0.0 };
        let length = if through { 2.0 * cross.reach } else { cross.reach };
        let plane = Plane::Custom { origin: [start * u[0], start * u[1], 0.0], x: w, y: [0.0, 0.0, 1.0] };
        extrude(run, &name, &format!("arm {}", k + 1), plane, &section, length, if k == 0 { Op::New } else { Op::Join }, json!({}))?;
    }
    // On the first arm's flat, halfway out.
    run.print_face([round(cross.reach / 2.0), 0.0, round(cross.bed)])?;
    // Flat on its arms, which the spiders shear and bend where they leave the case's grooves.
    let a = cross.arms[0];
    let arm = [a.cos(), a.sin(), 0.0];
    run.layers(ctx.grain("flat on its arms").load(grain::shear("the arms", arm)).load(grain::bend("the arms", arm)));
    run.place(part, *at);
    parts.push(part);
    Ok(parts)
}

/// An outdrive shaft: its D lying on the flat the hex end (if any) needs too, drawn from its inner
/// end along +Z, a hex beyond the bearing.
fn build_stub(run: &mut Run, s: &Stub) -> Result<(), Failure> {
    let name = run.body();
    let shaft_length = s.length - s.hex.as_ref().map_or(0.0, |h| h.1);
    extrude(run, &name, "shaft", Plane::Across(0.0), &s.section.outline(s.bed), shaft_length, Op::New, json!({}))?;
    if let Some((hex, l)) = &s.hex {
        extrude(run, &name, "hex", Plane::Across(shaft_length), &hex.outline(s.bed), *l, Op::Join, json!({}))?;
    }
    run.print_face([0.0, round(s.bed), round(shaft_length / 2.0)])?;
    Ok(())
}

/// Pins along the case's axis at `p.at`, their ends from `z0`: one part, placed in every hole,
/// printed lying on a flat (or bought steel dowels, as reference bodies).
fn build_pins(run: &mut Run, ctx: &Ctx, d: &Diff, p: &Pins, stem: &str, z0: f64, at: &Place) -> Result<Vec<usize>, Failure> {
    let (part, name) = run.part(stem)?;
    if d.spec.steel {
        extrude(run, &name, "dowel", Plane::Across(0.0), &Bore::round(p.d, 0.0).outline([0.0, 0.0], 0.0), p.length, Op::New, json!({}))?;
    } else {
        let s = Section::new(Profile::Round, p.d, 0.0);
        let bed = s.bed(ctx.lean());
        extrude(run, &name, "pin", Plane::Across(0.0), &s.outline(bed), p.length, Op::New, json!({}))?;
        run.print_face([0.0, round(bed), round(p.length / 2.0)])?;
        run.layers(ctx.grain("lying on a flat").up(grain::Y).load(grain::shear("the pin", grain::Z)));
    }
    // The first in its place, the others its placement shifted: one call each, where a copy
    // then moved takes two.
    let mut parts = Vec::new();
    for (k, xy) in p.at.iter().enumerate() {
        if k == 0 {
            run.place(part, Place::shift([xy[0], xy[1], round(z0)]).then(at));
            parts.push(part);
        } else {
            let first = p.at[0];
            parts.push(run.again_by(part, at.direction([xy[0] - first[0], xy[1] - first[1], 0.0]))?);
        }
    }
    Ok(parts)
}

/// The differential's numbers, for the reply.
pub fn describe(d: &Diff, out: &mut Value) {
    let c = &d.case;
    let s = &d.spec;
    let mut v = json!({
        "layout": if s.layout == Layout::Side { "side" } else { "centre" },
        "kind": if s.open { "open" } else { "spool" },
        "case": {"outside_mm": round(2.0 * c.flange.0), "body_mm": round(2.0 * c.r_out), "length_mm": round(c.h[0] + c.h[1]), "halves_mm": c.h},
        "outdrives": {"shaft": format!("D {}", short(s.shaft)), "kind": match s.outdrive { Outdrive::Cup => "cup", Outdrive::Hex => "hex", Outdrive::D => "d", Outdrive::Shafts => "half-shafts" }},
    });
    if let Some((_, b)) = &d.cup {
        // The dogbone the Coupling command makes for this shaft leans as far as its cup lets it,
        // with its ball in by half the plunge: Bone::room, as the Coupling command reports it.
        v["outdrives"]["cup"] = json!({
            "outside_diameter_mm": round(2.0 * b.cup_out), "height_mm": b.height,
            "dogbone": format!("the Coupling command's dogbone with a {} D bore at this end: Ø{} bone, {} ball, {} plunge", short(s.shaft), short(b.bone), short(b.ball), short(b.plunge)),
            "angle_room_deg": round(b.angle_room),
        });
    }
    let ring_teeth = f64::from(s.ring_teeth);
    if let Some(p) = &d.pinion {
        v["ratio"] = json!(round(ring_teeth / f64::from(ring_teeth_of(p))));
        v["pinion"] = json!({"teeth": ring_teeth_of(p), "bore": d.pinion_bore.describe()});
    }
    v["ring"] = match &d.ring {
        Ring::Bevel(b) => json!({"teeth": s.ring_teeth, "module_mm": s.ring_module, "outside_diameter_mm": round(2.0 * b.outside()), "pitch_angle_deg": round(b.gear.pitch_angle().to_degrees())}),
        Ring::Spur(r) => json!({"teeth": s.ring_teeth, "module_mm": s.ring_module, "outside_diameter_mm": round(2.0 * r.tip()), "face_mm": r.face}),
    };
    if let (Some(sp), Some(sd), Some(cross)) = (&d.spider, &d.side, &d.cross) {
        let (a, b) = drive::cone_angles(s.spider_teeth, s.side_teeth);
        v["spiders"] = json!({
            "count": s.spiders, "teeth": s.spider_teeth, "side_teeth": s.side_teeth, "module_mm": s.module,
            "assembly": format!("2 × {} ÷ {} = {}, whole", s.side_teeth, s.spiders, 2 * s.side_teeth / s.spiders),
            "cone_angles_deg": {"spider": round(a), "side": round(b)},
            "cross_pin_mm": cross.pin, "spider_bore_drawn_mm": round(2.0 * sp.bore.reach()),
            "side_gear_outside_mm": round(2.0 * sd.outside()),
        });
        v["speeds"] = json!({
            "rule": "the case turns at the mean of its outdrives: hold one and the other turns twice as fast as the case",
            "spider_spin": format!("(ω_A − ω_B) / 2 × {} / {}", s.side_teeth, s.spider_teeth),
        });
    }
    v["bearings"] = json!(format!("2 × {} ({} × {} × {} shielded), one on each outdrive by the case", d.bearing.name, d.bearing.bore, d.bearing.outer, d.bearing.width_shielded));
    let mut hw = vec![format!("2 × bearing {}ZZ ({} × {} × {})", d.bearing.name, d.bearing.bore, d.bearing.outer, d.bearing.width_shielded)];
    if let Some(sd) = &d.side {
        hw.push(format!("2 × PTFE or brass thrust washers Ø{} × 0.5 behind the side gears", short(2.0 * sd.back_radius()).as_str()));
    }
    if let (Some(cross), true) = (&d.cross, s.steel) {
        hw.push(format!("1 × Ø{} steel rod, {} long (the cross pin)", short(cross.pin), short(2.0 * cross.reach)));
        if cross.arms.len() == 4 {
            hw.push(format!("2 × Ø{} steel rod, {} long (half pins)", short(cross.pin), short(half_pin(cross))));
        }
    }
    if s.steel {
        let n = c.pins.at.len() + c.ring_pins.as_ref().map_or(0, |p| p.at.len());
        hw.push(format!("{n} × Ø{} steel dowels, {} and {} long", short(c.pins.d), short(c.pins.length), short(c.ring_pins.as_ref().map_or(c.pins.length, |p| p.length))));
    }
    if let Some((plan, _)) = &d.cup {
        if let Some(sc) = plan.screw {
            hw.push(format!("2 × {} × {} set screws in the cups, onto the outdrives' flats", sc.size.name(), short(super::screw_length(plan.radius - plan.bores[0].reach() - 0.5))));
        }
    }
    v["hardware"] = json!(hw);
    v["print"] = json!({
        "case": "each half standing on its outer end, its cavity and the cross's grooves open upwards, the flange's underside a 45° cone",
        "gears": "the side gears and the ring on their back faces; the spiders and a bevel pinion on the flat across their toes, upside down, so their back cones face up",
        "cross_and_shafts": "lying on their flats",
        "material": "PETG, nylon or PC; not PLA",
    });
    if let Some(o) = out.as_object_mut() {
        o.insert("differential".into(), v);
    }
    warn(out, &d.warnings);
}

/// The differential command: the spec its form asks for, built on its own.
pub fn build_entry(host: &mut dyn Host, p: &Params, ctx: &Ctx) -> Result<Value, Failure> {
    let spec = spec_of(p, ctx);
    let d = plan(&spec, ctx)?;
    let joints = p.flag("joints") && !ctx.preview;
    let mut out = json!({"settings": ctx.describe()});
    let mut run = ctx.start(host, &stems(&d), p.choice("plane"))?;
    let parts = build(&mut run, ctx, &d, Place::HOME, None, joints, &mut out)?;
    let mut held = Held::default();
    held.hold(&run, parts.case, &parts.held);
    run.finish(&mut out)?;
    held.make(host, &mut out)?;
    if out.get("joints").is_some() {
        out["motion_note"] = json!("drive the pinion's joint and the case turns both outdrives with it; drive side gear A's joint on the case and the outdrives turn opposite ways, the spiders spinning: together, one outdrive held, the other turns twice as fast as the case");
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan_of(v: Value) -> Result<Diff, Failure> {
        let e = entry();
        let p = Params::check(&e, &v).unwrap();
        let ctx = Ctx::defaults();
        plan(&spec_of(&p, &ctx), &ctx)
    }

    /// The fraction of a tooth by which `turn` and the gear's teeth leave a point: 0 a tooth's
    /// middle, 0.5 a gap's.
    fn phase(angle: f64, teeth: f64) -> f64 {
        (angle * teeth / (2.0 * PI)).rem_euclid(1.0)
    }

    #[test]
    fn every_spider_meshes_with_both_side_gears() {
        // At each contact a tooth of one gear meets a gap of the other: the side gear's phase at the
        // spider's angle and the spider's at the contact's direction in its own frame add to half a
        // tooth, which rolling keeps.
        for (spiders, spider_teeth, side_teeth) in [(4, 10, 16), (2, 11, 15), (3, 10, 18), (4, 12, 14), (3, 9, 18), (2, 10, 13)] {
            let d = plan_of(json!({"spiders": spiders.to_string(), "spider_teeth": spider_teeth, "side_teeth": side_teeth})).unwrap();
            let (zp, zs) = (f64::from(spider_teeth), f64::from(side_teeth));
            let sides = side_places(&d);
            // Side A's teeth at angles spin + 2πj/z; side B's, turned over, at −2πj/z.
            let spin_a = (sides[0].direction([1.0, 0.0, 0.0])[1]).atan2(sides[0].direction([1.0, 0.0, 0.0])[0]);
            for (k, theta) in d.cross.as_ref().unwrap().arms.iter().enumerate() {
                let spin = PI / zp - zs / zp * theta;
                // Towards side A the contact lies at the spider's own angle π, towards B at 0.
                let to_a = phase(PI - spin, zp) + phase(theta - spin_a, zs);
                let to_b = phase(-spin, zp) + phase(-theta, zs);
                for (to, side) in [(to_a, "A"), (to_b, "B")] {
                    let off = (to - 0.5).rem_euclid(1.0);
                    assert!(off < 1e-9 || off > 1.0 - 1e-9, "{spiders} × {spider_teeth}/{side_teeth}: spider {k} meets side {side} {off} of a tooth off");
                }
                let _ = spider_places(&d)[k];
            }
        }
    }

    #[test]
    fn the_case_holds_the_gears_and_stands_on_its_ends() {
        let d = plan_of(json!({})).unwrap();
        let (sp, sd, c) = (d.spider.as_ref().unwrap(), d.side.as_ref().unwrap(), &d.case);
        // The cavity clears the spiders' backs, rims and all, and the side gears; the floor is past
        // the side gear's back and its washer.
        assert!(c.cavity > sp.apex().hypot(sp.back_radius()) && c.cavity > sd.outside());
        assert!(c.depth > sd.apex() + 0.5);
        // The case pins sit in the flange, outside the body; the grooves end inside it.
        assert!(c.pins.at.iter().all(|p| p[0].hypot(p[1]) > c.r_out && p[0].hypot(p[1]) < c.flange.0));
        assert!(c.groove_end < c.r_out && c.groove_end > c.cavity);
        // Each half is tall enough for its cavity and end, and the flange's cone clears the bed.
        for h in c.h {
            assert!(h >= c.depth + 3.0 - 1e-9);
        }
        // 4 spiders of 10 on sides of 16, module 1.25 at 1/10, a 3 mm cross pin, a 40/13 ring.
        assert_eq!((d.spec.spiders, d.spec.module, d.cross.as_ref().unwrap().pin), (4, 1.25, 3.0));
        assert!(matches!(&d.pinion, Some(Ring::Bevel(p)) if p.toe_down));
        assert_eq!(d.bearing.name, "MR105");
        // The side gears' hubs reach towards the cross, and the outdrives start in them.
        let (_, hub_h) = d.side_hub.unwrap();
        assert!(hub_h > 1.0);
        assert!(d.stubs.iter().all(|s| (s.inner - (1.5 + 1.1)).abs() < 1e-9));
        // Two outdrive shafts in the side layout, one placed twice at the centre.
        assert_eq!(d.stubs.len(), 2);
        assert_eq!(plan_of(json!({"layout": "centre"})).unwrap().stubs.len(), 1);
    }

    #[test]
    fn the_pinion_drives_the_case_and_the_side_gears_turn_through_the_spiders() {
        let d = plan_of(json!({})).unwrap();
        // The bevel pinion along +X under a ring on −Z turns the case's joint the same way.
        assert!(pinion_turns_case_same_way(&d));
        // Side A turns its spiders the other way, and side B (turned over) its joint's same way.
        assert!((0..4).all(|k| !spider_same_way(&d, k)));
        assert!(side_b_same_way(&d));
        // A spur ring and the gear beside it turn opposite ways.
        let c = plan_of(json!({"layout": "centre"})).unwrap();
        assert!(!pinion_turns_case_same_way(&c));
    }

    #[test]
    fn refusals_name_the_field() {
        let field = |v: Value| match plan_of(v) {
            Err(Failure::Input(f, _)) => f,
            other => panic!("{:?}", other.map(|_| ())),
        };
        assert_eq!(field(json!({"spiders": "3", "side_teeth": 16})), "side_teeth");
        assert_eq!(field(json!({"spiders": "4", "side_teeth": 15})), "side_teeth");
        assert_eq!(field(json!({"spiders": "3", "side_teeth": 18, "steel_pin": true})), "steel_pin");
        assert_eq!(field(json!({"cross_pin": 6})), "cross_pin");
        assert_eq!(field(json!({"ring_teeth": 20, "pinion_teeth": 13, "ring_module": 1})), "ring_teeth");
        assert_eq!(field(json!({"layout": "centre", "ring_teeth": 30, "ring_module": 1})), "ring_teeth");
        // From the scale, the ring grows to fit the case: a 40 tooth spur ring at module 1.05.
        let d = plan_of(json!({"layout": "centre"})).unwrap();
        assert!(d.spec.ring_module > 1.0 && d.spec.ring_module < 1.2, "{}", d.spec.ring_module);
    }

    #[test]
    fn a_side_gear_printed_on_its_toe_has_no_hub_there() {
        // Smaller than its spiders, a side gear leans under 45° and prints on the flat across its
        // toe: a hub on that face would stand off the bed.
        for (spider, side) in [(18, 16), (20, 14), (16, 16), (10, 16)] {
            let d = plan_of(json!({"diff": "open", "spiders": "2", "spider_teeth": spider, "side_teeth": side})).unwrap();
            let s = d.side.as_ref().unwrap();
            assert!(!s.toe_down || d.side_hub.is_none(), "{spider}/{side}");
            if let Some((_, h)) = d.side_hub {
                assert!(s.front_z() + h <= s.apex(), "{spider}/{side}");
            }
        }
        assert!(plan_of(json!({})).unwrap().side_hub.is_some());
    }

    #[test]
    fn a_spool_is_not_refused_on_the_side_gears_it_has_none_of() {
        // A 12 mm shaft's D in a 16-tooth side gear leaves no wall: an open differential refuses
        // it on side_teeth, a spool, with no side gears, does not.
        let e = super::super::axle::entry();
        let ctx = Ctx::defaults();
        for (diff, refused) in [("open", true), ("spool", false)] {
            let v = json!({"diff": diff, "hex": "24"});
            let p = Params::check(&e, &v).unwrap();
            let got = super::super::axle::plan(&p, &ctx);
            assert_eq!(matches!(got, Err(Failure::Input("side_teeth", _))), refused, "{diff}: {:?}", got.err());
        }
    }
}
