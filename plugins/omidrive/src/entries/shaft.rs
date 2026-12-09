//! The shaft: a printed shaft of one profile, or stepped through up to six; a telescoping pair, a
//! slip shaft in a tube; or a bought steel shaft. Printed shafts lie along their axis on a flat, so
//! their layers run along them (the RC notes: printed shafts snapped across their layers when
//! printed upright, and held when reprinted lying down). Their ends are plain, chamfered,
//! cross-drilled for a pin, or, on steel, grooved for an E-clip.

use super::{circle, extrude, place_fields, readme, rect, revolve, round, scaled, short, tidy, warn, Ctx, Op};
use crate::{Failure, Host};
use omicore::bore::Bore;
use omicore::grain::{self, Load};
use omicore::model::{Place, Run};
use omicore::outline::{polygon, Piece, P};
use omicore::schema::{choice, num, opt, Entry, Opt, Params, When};
use omicore::shaft::{eclip_for, lying_bore, lying_bridge, EClip, Profile, Section, PRINTED_SHEAR, STEEL_SHEAR};
use omicore::sketch::Plane;
use serde_json::{json, Value};
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4, SQRT_2};

/// The profiles a shaft takes, each pictured as it prints, lying on its flat.
pub(crate) const PROFILES: [Opt; 7] = [
    opt("round", "Round").tip("Round, lying on a flat cut where its sides lean 45°: for bearings and bushings, a set screw or a pin holds what goes on it").image("pictures/profile-round.png"),
    opt("d", "D (one flat)").tip("Round with a flat on top that a set screw bears on, as motor shafts have; it lies on a second flat underneath").image("pictures/profile-d.png"),
    opt("double_d", "Double D").tip("Two flats: it goes into its bore two ways only, so parts at both ends stay in phase. Lies on a flat").image("pictures/profile-double-d.png"),
    opt("hex", "Hexagon").tip("Six flats, sized across them: self-centring and strong. Lies on a face").image("pictures/profile-hex.png"),
    opt("square", "Square").tip("Four flats, sized across them. Lies on a face").image("pictures/profile-square.png"),
    opt("keyed", "Keyed").tip("Round with a printed key on top, as DIN 6885 sizes a parallel key for the diameter: fits a bore with a keyway").image("pictures/profile-keyed.png"),
    opt("spline", "Spline").tip("Involute teeth cut by SolidCraft's Shaft Spline, about 1 mm module, a wide master tooth so it fits one way").image("pictures/profile-spline.png"),
];

const KINDS: [Opt; 3] = [
    opt("plain", "Plain").tip("One profile from end to end").image("pictures/kind-plain.png"),
    opt("stepped", "Stepped").tip("Two to six segments, each with its own profile, size and length: journals for bearings, seats for gears").image("pictures/kind-stepped.png"),
    opt("telescoping", "Telescoping").tip("A slip shaft in a tube: the pair turns as one and slides to change length, as a driveshaft does when the suspension moves").image("pictures/kind-telescoping.png"),
];

const MATERIALS: [Opt; 2] = [
    opt("printed", "Printed").tip("Printed lying along its axis, so its layers run along it: about 20 MPa in torsion"),
    opt("steel", "Bought steel rod").tip("Cut from 2 to 8 mm steel rod, round, D or hex, about seven times stronger: its body is a reference, and the reply gives the cut length"),
];

const ENDS: [Opt; 4] = [
    opt("plain", "Plain").tip("Cut square").image("pictures/end-plain.png"),
    opt("chamfer", "Chamfer").tip("A 45° chamfer round the end, so it starts into its bore").image("pictures/end-chamfer.png"),
    opt("cross_hole", "Cross hole").tip("A hole across the end for a steel pin: a wheel hex's drive pin, a dogbone's pin. At most 0.4 of the shaft across").image("pictures/end-cross-hole.png"),
    opt("groove", "E-clip groove").tip("A groove for a DIN 6799 E-clip, on a steel shaft only: a printed shaft takes a shoulder instead").image("pictures/end-groove.png"),
];

/// The choice of how many segments a stepped shaft has.
const SEGMENTS: [Opt; 5] = [opt("2", "2"), opt("3", "3"), opt("4", "4"), opt("5", "5"), opt("6", "6")];

/// For segment `i + 2`, the counts that hide it. SolidCraft reads a count a script leaves out as
/// missing, which matches no `in`: a segment's fields are shown unless the count is one of these,
/// so a script that gives segment 2's or 3's size without the count (which is 3 by default) keeps
/// it. Segment 2 shows whatever the count.
const HIDDEN: [&[&str]; 5] = [&[], &["2"], &["2", "3"], &["2", "3", "4"], &["2", "3", "4", "5"]];

const PROFILE_KEYS: [&str; 5] = ["profile_2", "profile_3", "profile_4", "profile_5", "profile_6"];
const SIZE_KEYS: [&str; 5] = ["size_2", "size_3", "size_4", "size_5", "size_6"];
const LENGTH_KEYS: [&str; 5] = ["length_2", "length_3", "length_4", "length_5", "length_6"];
const PROFILE_TITLES: [&str; 5] = ["Segment 2 profile", "Segment 3 profile", "Segment 4 profile", "Segment 5 profile", "Segment 6 profile"];
const SIZE_TITLES: [&str; 5] = [
    "Segment 2 size (mm, 0 = a step less)",
    "Segment 3 size (mm, 0 = a step less)",
    "Segment 4 size (mm, 0 = a step less)",
    "Segment 5 size (mm, 0 = a step less)",
    "Segment 6 size (mm, 0 = a step less)",
];
const LENGTH_TITLES: [&str; 5] = [
    "Segment 2 length (mm, 0 = from the scale)",
    "Segment 3 length (mm, 0 = from the scale)",
    "Segment 4 length (mm, 0 = from the scale)",
    "Segment 5 length (mm, 0 = from the scale)",
    "Segment 6 length (mm, 0 = from the scale)",
];

pub fn entry() -> Entry {
    let kind = |k: &'static str| When::Is("kind", k);
    let mut f = vec![
        choice("kind", "Kind", "plain", &KINDS).help("What the shaft is: one profile, stepped through several, or a telescoping pair that slides").link(readme::SHAFTS).section("Shaft"),
        choice("material", "Material", "printed", &MATERIALS).help("Printed, or a bought steel rod the reply gives the cut length of. In a telescoping pair the slip shaft is the steel one, D or hex").link(readme::STEEL),
        choice("profile", "Profile", "hex", &PROFILES)
            .help("The shaft's section: a stepped shaft's first segment, a telescoping pair's slip shaft. The pictures show each as it prints, lying on its flat")
            .link(readme::PROFILES),
        num("size", "Size (mm, 0 = from the scale)", 0.0, 0.0, 30.0).help("The diameter, or the width across flats for a hex or a square, in mm. 0: 6 at 1/10, scaled, at least 3"),
        num("flat", "Across the flat (mm, 0 = auto)", 0.0, 0.0, 30.0)
            // As a bore's flat says it, so the manifest writes the words once.
            .help("A D shaft from its flat to the far side, or a double D between its flats, in mm. Auto: 0.5 off a D (5 mm: 4.5), 0.7 of a double D")
            .when(When::OneOf("profile", &["d", "double_d"])),
        num("length", "Length (mm, 0 = from the scale)", 0.0, 0.0, 500.0)
            .help("The whole shaft's length, in mm: a stepped shaft's first segment, a telescoping pair's length pushed together. 0: 60 at 1/10, scaled"),
        choice("segments", "Segments", "3", &SEGMENTS).help("How many segments the stepped shaft has, the first being the Shaft section's").when(kind("stepped")).section("Steps"),
    ];
    for i in 0..5 {
        let shown = || if HIDDEN[i].is_empty() { When::Is("kind", "stepped") } else { When::All(vec![When::Is("kind", "stepped"), When::NoneOf("segments", HIDDEN[i])]) };
        f.push(choice(PROFILE_KEYS[i], PROFILE_TITLES[i], "round", &PROFILES).help("This segment's section. Every segment lies on the flat the smallest needs, so the shaft prints in one piece").when(shown()));
        f.push(num(SIZE_KEYS[i], SIZE_TITLES[i], 0.0, 0.0, 30.0).help("This segment's diameter or width across flats, in mm. 0: a millimetre less than the segment before at 1/10, scaled, and 2 at least: a shoulder that stops a bearing or a gear").when(shown()));
        f.push(num(LENGTH_KEYS[i], LENGTH_TITLES[i], 0.0, 0.0, 300.0).help("This segment's length, in mm. 0: 10 at 1/10, scaled").when(shown()));
    }
    f.extend([
        choice("end_a", "Start end", "chamfer", &ENDS).help("The end at the shaft's start: a telescoping pair's tube end").link(readme::ENDS).section("Ends"),
        choice("end_b", "Far end", "chamfer", &ENDS).help("The other end: a telescoping pair's slip shaft end").link(readme::ENDS),
        num("pin", "Cross pin Ø (mm, 0 = from the size)", 0.0, 0.0, 8.0)
            .help("The steel pin a cross hole takes, in mm, pressed into a printed shaft. 0: 0.35 of the shaft in half millimetres, at least 1.5; a 12 mm wheel hex's is 2")
            .when(When::Any(vec![When::Is("end_a", "cross_hole"), When::Is("end_b", "cross_hole")])),
        num("inset", "Hole or groove from the end (mm, 0 = auto)", 0.0, 0.0, 100.0)
            .help("How far the cross hole's or the groove's middle is from its end, in mm. Auto: 1.5 pins for a hole, the clip's margin for a groove")
            .when(When::Any(vec![When::OneOf("end_a", &["cross_hole", "groove"]), When::OneOf("end_b", &["cross_hole", "groove"])])),
        num("travel", "Travel (mm, 0 = from the scale)", 0.0, 0.0, 200.0)
            .help("How far the slip shaft slides out of its tube, in mm: the suspension's change of length and a fifth more. 0: 20 at 1/10, scaled")
            .when(kind("telescoping"))
            .link(readme::TELESCOPING)
            .section("Telescoping"),
        num("overlap", "Overlap at full length (× size)", 1.5, 1.5, 4.0)
            .help("How much of the slip shaft stays in the tube at full travel, as a share of its size: 1.5 to 2 keeps it straight under torque")
            .when(kind("telescoping")),
        num("wall", "Tube wall (mm, 0 = auto)", 0.0, 0.0, 10.0).help("The tube's wall round the slip shaft's bore, in mm. Auto: 1.6, at least two printed lines").when(kind("telescoping")),
        num("torque", "Torque to check (N·m, 0 = none)", 0.0, 0.0, 100.0)
            .help("The torque the shaft must carry, in N·m: the reply gives the shear stress it makes against 20 MPa printed, 150 steel, and warns past it. A 1/10 car's half shaft sees about 0.5")
            .link(readme::STRENGTH)
            .section("Strength"),
    ]);
    f.extend(place_fields(Some((
        "Joints: it turns, and a pair slides",
        "A revolute joint for the shaft (a pair's tube) and a slider with its travel for the slip shaft, so the pair turns and stretches. Clear it to place them only",
    ))));
    super::entry("shaft", "Shaft", "Shaft", f)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Plain,
    Stepped,
    Telescoping,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Plain,
    Chamfer,
    CrossHole,
    Groove,
}

impl End {
    fn of(key: &str) -> End {
        match key {
            "plain" => End::Plain,
            "cross_hole" => End::CrossHole,
            "groove" => End::Groove,
            _ => End::Chamfer,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            End::Plain => "plain",
            End::Chamfer => "chamfer",
            End::CrossHole => "cross_hole",
            End::Groove => "groove",
        }
    }
}

/// One end of a part: how it is finished, the section there, the flat it lies on, how long the
/// end's segment is, and where its hole or groove is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EndSpec {
    pub kind: End,
    pub section: Section,
    /// The print flat below the axis (negative); for steel, the section's own bottom.
    pub bed: f64,
    pub room: f64,
    pub inset: f64,
}

/// One segment of a shaft: its section, and where it runs along the axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    pub section: Section,
    pub from: f64,
    pub length: f64,
}

/// A spline cut into a shaft or a tube, as SolidCraft's Shaft Spline takes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spline {
    pub module: f64,
    pub teeth: u32,
}

impl Spline {
    /// The spline for a shaft `d` across: the teeth that make about `module` (1 at 1/10, printable on
    /// a 0.4 mm nozzle), at least 5, with its major diameter `d` exactly: m (z + 1).
    pub fn for_size(d: f64, module: f64) -> Spline {
        let teeth = ((d / module).round() as u32).saturating_sub(1).max(5);
        Spline { module: (d / f64::from(teeth + 1) * 1e4).round() / 1e4, teeth }
    }

    /// The hub's minor diameter, its teeth's tips: the pitch diameter less 0.4 module each side.
    pub fn hub_minor(&self) -> f64 {
        self.module * (f64::from(self.teeth) - 0.8)
    }

    /// The hub's major diameter: the shaft's, and the tip clearance each side.
    pub fn hub_major(&self) -> f64 {
        self.module * (f64::from(self.teeth) + 1.0) + 2.0 * SPLINE_TIP
    }
}

/// The radial room between a spline's tips and the roots opposite them.
const SPLINE_TIP: f64 = 0.1;

/// The telescoping pair: the tube's and the slip shaft's lengths, the bore and the travel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tele {
    pub travel: f64,
    /// What stays in the tube at full travel.
    pub overlap: f64,
    /// The slip shaft's bore in the tube, as drawn: the sliding fit and the hole compensation.
    pub bore: Bore,
    pub bore_depth: f64,
    /// The tube's closed end.
    pub end: f64,
    /// The tube is a hexagon this wide across its flats, lying on one: compact round its bore, and
    /// balanced as it turns.
    pub tube_af: f64,
    pub tube_bed: f64,
    /// The tube's thinnest wall, round its bore's farthest reach.
    pub wall: f64,
    pub tube_length: f64,
    pub shaft_length: f64,
    /// Where the slip shaft starts in the tube, pushed together.
    pub seat: f64,
}

/// Everything a shaft is built from, worked out and checked.
#[derive(Clone, Debug)]
pub struct Plan {
    pub kind: Kind,
    pub steel: bool,
    pub segments: Vec<Segment>,
    /// The print flat every segment lies on, below the axis; none for steel.
    pub bed: f64,
    /// The start end (a pair's tube end) and the far end (its slip shaft's).
    pub ends: [EndSpec; 2],
    pub pin: f64,
    /// The cross hole as drawn: the pin pressed into a printed shaft (the press fit on top of the
    /// hole compensation), the drill's size in steel.
    pub pin_hole: f64,
    pub chamfer: f64,
    pub clip: Option<EClip>,
    pub spline: Option<Spline>,
    pub tele: Option<Tele>,
    pub torque: f64,
    pub warnings: Vec<String>,
}

impl Plan {
    pub fn length(&self) -> f64 {
        self.segments.iter().map(|s| s.length).sum()
    }

    /// Where along a part from `from` to `to` its print-face point goes: the middle of what its ends'
    /// chamfers and holes leave, clear of them by a millimetre.
    fn face_z(&self, ends: [Option<&EndSpec>; 2], from: f64, to: f64) -> f64 {
        let clear = |e: Option<&EndSpec>| match e.map(|e| e.kind) {
            Some(End::CrossHole) => e.unwrap().inset + self.pin_hole / 2.0 + 1.0,
            Some(End::Chamfer) => self.chamfer + 1.0,
            _ => 1.0,
        };
        round((from + clear(ends[0]) + to - clear(ends[1])) / 2.0)
    }
}

/// The shaft's plan from its form.
pub fn plan(p: &Params, ctx: &Ctx) -> Result<Plan, Failure> {
    let kind = match p.choice("kind") {
        "stepped" => Kind::Stepped,
        "telescoping" => Kind::Telescoping,
        _ => Kind::Plain,
    };
    let steel = p.choice("material") == "steel";
    let profile = Profile::from_key(p.choice("profile")).unwrap_or(Profile::Hex);
    let size = scaled(p, "size", ctx, 6.0, 3.0, 0.5);
    let length = scaled(p, "length", ctx, 60.0, 10.0, 1.0);
    let first = Section::new(profile, size, p.num("flat"));
    check_section(&first, "size", "flat")?;
    let mut warnings = Vec::new();
    if steel {
        if !matches!(profile, Profile::Round | Profile::D | Profile::Hex) {
            return Err(Failure::Input("profile", "must be round, D or hex on a steel shaft, as steel rod is sold; choose Printed for the others".into()));
        }
        if !(2.0..=8.0).contains(&size) {
            return Err(Failure::Input("size", format!("is {size} mm; a steel shaft here is 2 to 8 mm")));
        }
        if kind == Kind::Stepped {
            return Err(Failure::Input("kind", "must be plain or telescoping with a steel rod, which is one size: a stepped shaft is printed".into()));
        }
    }
    let mut segments = vec![Segment { section: first, from: 0.0, length }];
    if kind == Kind::Stepped {
        let count: usize = p.choice("segments").parse().unwrap_or(3);
        for i in 0..count.saturating_sub(1) {
            let before = segments[i];
            let profile = Profile::from_key(p.choice(PROFILE_KEYS[i])).unwrap_or(Profile::Round);
            // A shoulder of a millimetre at 1/10, scaled; no thinner than 2 mm.
            let step = ctx.scale.size(1.0, 0.5, 0.5);
            let size = if p.num(SIZE_KEYS[i]) > 0.0 { p.num(SIZE_KEYS[i]) } else { (before.section.size - step).max(2.0) };
            if size < 2.0 {
                return Err(Failure::Input(SIZE_KEYS[i], format!("is {size} mm; a segment is 2 across at least")));
            }
            let section = Section::new(profile, size, 0.0);
            check_section(&section, SIZE_KEYS[i], SIZE_KEYS[i])?;
            let length = scaled(p, LENGTH_KEYS[i], ctx, 10.0, 3.0, 0.5);
            segments.push(Segment { section, from: before.from + before.length, length });
        }
    }
    let lean = ctx.lean();
    // Every segment lies on one flat: the highest any of them needs.
    let bed = segments.iter().map(|s| s.section.bed(lean)).fold(f64::MIN, f64::max);
    // A spline, shared by the splined segments.
    let mut spline = None;
    if let Some(s) = segments.iter().find(|s| s.section.profile == Profile::Spline) {
        if steel {
            return Err(Failure::Input("profile", "must not be a spline on a steel shaft".into()));
        }
        let d = s.section.size;
        if segments.iter().any(|t| t.section.profile == Profile::Spline && (t.section.size - d).abs() > 1e-9) {
            return Err(Failure::Input("size", "gives the splined segments two sizes: they share one spline, so give them one size".into()));
        }
        spline = Some(Spline::for_size(d, ctx.scale.size(1.0, 0.8, 0.05)));
    }
    let tele = if kind == Kind::Telescoping { Some(telescoping(p, ctx, &first, steel, spline, &mut warnings)?) } else { None };
    if let Some(t) = tele {
        segments[0].length = t.shaft_length;
    }
    let steel_bed = |s: &Section| -s.size;
    let last = *segments.last().unwrap();
    let mut ends = match tele {
        Some(t) => {
            let tube = Section::new(Profile::Hex, t.tube_af, 0.0);
            [
                EndSpec { kind: End::of(p.choice("end_a")), section: tube, bed: t.tube_bed, room: t.end, inset: 0.0 },
                EndSpec { kind: End::of(p.choice("end_b")), section: first, bed: if steel { steel_bed(&first) } else { bed }, room: t.shaft_length - t.bore_depth + 0.5, inset: 0.0 },
            ]
        }
        None => [
            EndSpec { kind: End::of(p.choice("end_a")), section: first, bed: if steel { steel_bed(&first) } else { bed }, room: segments[0].length, inset: 0.0 },
            EndSpec { kind: End::of(p.choice("end_b")), section: last.section, bed: if steel { steel_bed(&last.section) } else { bed }, room: last.length, inset: 0.0 },
        ],
    };
    let min_size = segments.iter().map(|s| s.section.size).fold(f64::MAX, f64::min);
    let chamfer = round((0.08 * min_size).clamp(0.3, 1.0));
    // The cross pin, sized for the thinnest end that takes one.
    let (mut pin, mut pin_hole) = (0.0, 0.0);
    let holed: Vec<&EndSpec> = ends.iter().filter(|e| e.kind == End::CrossHole).collect();
    if !holed.is_empty() {
        let d_end = holed.iter().map(|e| 2.0 * e.section.inscribed(e.bed)).fold(f64::MAX, f64::min);
        let auto = (((0.35 * d_end) * 2.0).round() / 2.0).max(1.5);
        pin = if p.num("pin") > 0.0 { p.num("pin") } else { auto };
        if pin > 0.4 * d_end + 1e-9 {
            return Err(Failure::Input("pin", format!("is {pin} mm, more than 0.4 of the {d_end:.1} mm the shaft has round the hole: it would cut the shaft too thin")));
        }
        pin_hole = if steel && tele.is_none() { pin } else { ctx.press(pin) };
    }
    let mut clip = None;
    if let Some(k) = ends.iter().position(|e| e.kind == End::Groove) {
        let field = if k == 0 { "end_a" } else { "end_b" };
        let on_steel = steel && !(tele.is_some() && k == 0);
        if !on_steel {
            return Err(Failure::Input(field, "must not be an E-clip groove on a printed part: a 0.6 mm groove snaps it there. Use a stepped shaft's shoulder, or a steel shaft".into()));
        }
        let d = ends[k].section.size;
        clip = Some(eclip_for(d).ok_or_else(|| Failure::Input("size", format!("is {d} mm, which no DIN 6799 E-clip fits")))?);
    }
    for (k, e) in ends.iter_mut().enumerate() {
        let auto = match e.kind {
            End::CrossHole => 1.5 * pin,
            End::Groove => clip.map_or(1.0, |c| c.margin + c.width / 2.0),
            _ => 0.0,
        };
        e.inset = if p.num("inset") > 0.0 { p.num("inset") } else { round(auto) };
        if matches!(e.kind, End::CrossHole | End::Groove) {
            // From the end: a wall of two printed lines round a cross hole, DIN 6799's shoulder n
            // before a groove.
            let (least, what) = match (e.kind, clip) {
                (End::Groove, Some(c)) => (c.margin + c.width / 2.0, format!("DIN 6799 keeps the E-clip's {} mm groove {} from the end", short(c.width), short(c.margin))),
                _ => (pin_hole / 2.0 + ctx.printer.min_wall(), format!("its {} mm hole needs a {:.2} mm wall to the end", short(pin_hole), ctx.printer.min_wall())),
            };
            if e.inset < least - 1e-9 {
                return Err(Failure::Input("inset", format!("is {} mm at the {} end; {what}, its middle {least:.2} in at least", e.inset, if k == 0 { "start" } else { "far" })));
            }
            let need = e.inset + pin_hole.max(clip.map_or(0.0, |c| c.width)) / 2.0 + 0.5;
            if need > e.room + 1e-9 {
                let field = if p.num("inset") > 0.0 { "inset" } else { "length" };
                return Err(Failure::Input(field, format!("leaves {:.1} mm at the {} end for a hole or a groove {:.1} mm in", e.room, if k == 0 { "start" } else { "far" }, e.inset)));
            }
        }
    }
    let plan_bed = if steel { steel_bed(&first) } else { bed };
    let mut plan = Plan { kind, steel, segments, bed: plan_bed, ends, pin, pin_hole, chamfer, clip, spline, tele, torque: p.num("torque"), warnings: Vec::new() };
    // A flat a stepped shaft's smaller segments need, cut across a larger hex, takes its bottom face.
    if !steel {
        for s in &plan.segments {
            if s.section.profile == Profile::Hex && bed > -s.section.size / 2.0 + 1e-9 {
                warnings.push(format!("the {} mm hex lies on the flat the smaller segments need: its bottom face is cut {:.2} mm away", short(s.section.size), bed + s.section.size / 2.0));
            }
        }
    }
    let face = plan.face_z([Some(&plan.ends[0]), Some(&plan.ends[1])], 0.0, plan.length());
    if plan.tele.is_none() && !(face > 0.5 && face < plan.length() - 0.5) {
        return Err(Failure::Input("length", format!("is {} mm, too short for its ends' holes and chamfers", plan.length())));
    }
    if plan.torque > 0.0 {
        let allowed = if steel { STEEL_SHEAR } else { PRINTED_SHEAR };
        let worst = plan.segments.iter().map(|s| s.section.shear_stress(plan.torque, section_bed(&plan, &s.section))).fold(0.0, f64::max);
        if worst > allowed {
            warnings.push(format!("{} N·m puts {worst:.0} MPa on the thinnest section, over the {allowed:.0} MPa it should carry: a larger size{}", plan.torque, if steel { "" } else { ", or a steel shaft" }));
        }
    }
    plan.warnings = warnings;
    Ok(plan)
}

/// The flat a section of the plan's shaft lies on: the shared print flat, or a steel section's own
/// bottom.
fn section_bed(plan: &Plan, s: &Section) -> f64 {
    if plan.steel {
        -s.size
    } else {
        plan.bed
    }
}

/// Refuses a section that is not one: a flat outside the shaft, a size too small to print.
fn check_section(s: &Section, size: &'static str, flat: &'static str) -> Result<(), Failure> {
    if s.size < 2.0 {
        return Err(Failure::Input(size, format!("is {} mm; a shaft needs at least 2", s.size)));
    }
    if matches!(s.profile, Profile::D | Profile::DoubleD) && s.flat > 0.0 {
        let least = if s.profile == Profile::D { 0.5 * s.size } else { 0.2 * s.size };
        if !(s.flat > least && s.flat < s.size) {
            return Err(Failure::Input(flat, format!("is {} mm; a {} mm shaft's flat lies between {least:.2} and {} mm across", s.flat, s.size, s.size)));
        }
    }
    Ok(())
}

/// The telescoping pair's sizes: the bore its slip shaft slides in, the tube round it, and the
/// lengths that leave the overlap in the tube at full travel.
fn telescoping(p: &Params, ctx: &Ctx, slip: &Section, steel: bool, spline: Option<Spline>, warnings: &mut Vec<String>) -> Result<Tele, Failure> {
    let pr = &ctx.printer;
    if slip.profile == Profile::Round {
        return Err(Failure::Input("profile", "must not be round on a telescoping pair: a round slip shaft turns in its tube. A double D goes together in phase".into()));
    }
    if steel && !matches!(slip.profile, Profile::D | Profile::Hex) {
        return Err(Failure::Input("profile", "must be D or hex on a steel slip shaft".into()));
    }
    if slip.profile.ways() > 2 {
        warnings.push(format!(
            "a {} slip shaft goes into its tube {} ways: mark both, so the joints at its ends go together in phase. A double D or a spline goes in phase only",
            slip.profile.key(),
            slip.profile.ways()
        ));
    }
    let travel = scaled(p, "travel", ctx, 20.0, 2.0, 1.0);
    let overlap = round(p.num("overlap") * slip.size);
    // The slip shaft slides in a bore of its own shape: the sliding fit on top of the hole
    // compensation. A spline's bore is its hub's teeth's tips, which the Shaft Spline cuts into.
    let bore = slip.bore(pr.fit_sliding + pr.hole_comp);
    let wall = if p.num("wall") > 0.0 { p.num("wall") } else { 1.6f64.max(pr.min_wall()) };
    if wall < pr.min_wall() - 1e-9 {
        return Err(Failure::Input("wall", format!("is {wall} mm, thinner than two printed lines ({:.2} mm)", pr.min_wall())));
    }
    // The tube is a hexagon lying on a face, a wall round the farthest point of its bore (a lying
    // bore's roof, or a spline's).
    let (reach, bridge) = match spline {
        Some(s) if slip.profile == Profile::Spline => {
            let top = spline_top(&s, pr.hole_comp);
            (spline_roof(top).iter().map(|q| q[0].hypot(q[1])).fold(top, f64::max), spline_bridge(top))
        }
        _ => (lying_bore(&bore, [0.0, 0.0], pr.layer).iter().flat_map(|piece| piece.sample(0.01)).fold(0.0f64, |r, q| r.max(q[0].hypot(q[1]))), lying_bridge(&bore)),
    };
    let tube_af = ((2.0 * (reach + wall)) * 10.0).ceil() / 10.0;
    if bridge > pr.bridge + 1e-9 {
        warnings.push(format!("the tube's bore has a {bridge:.1} mm bridge across its top, over the printer's {} mm: it may sag a little, which the sliding fit takes up", pr.bridge));
    }
    let bore_depth = round(travel + overlap + 0.5);
    let end = round((1.5 * slip.size).max(ctx.scale.size(6.0, 3.0, 0.5)));
    let tube_length = round(end + bore_depth);
    // Left at 0, as long as the scale says and as the travel needs.
    let length = if p.num("length") > 0.0 { p.num("length") } else { ctx.scale.size(60.0, 10.0, 1.0).max((tube_length + end).ceil()) };
    let exposed = length - tube_length;
    if exposed < end - 1e-9 {
        return Err(Failure::Input("length", format!("is {length} mm, too short for {travel} mm of travel with {overlap} mm left in: at least {:.1} pushed together", tube_length + end)));
    }
    Ok(Tele { travel, overlap, bore, bore_depth, end, tube_af, tube_bed: -tube_af / 2.0, wall: tube_af / 2.0 - reach, tube_length, shaft_length: round(bore_depth - 0.5 + exposed), seat: round(end + 0.5) })
}

/// How far a splined bore reaches up, drawn: its hub's major radius and the hole compensation.
fn spline_top(s: &Spline, hole_comp: f64) -> f64 {
    (s.hub_major() + hole_comp) / 2.0
}

/// The roof over a splined bore lying along its axis: the hub's teeth within 45° of the top would
/// print in the air, so they go, under 45° sides that meet a short bridge across the top at the
/// bore's major radius `top`. The spline keeps its other teeth, and its wide master tooth, on top,
/// still goes in one way only. Counter-clockwise, from the axis.
pub(crate) fn spline_roof(top: f64) -> [P; 5] {
    let side = top * FRAC_1_SQRT_2;
    let bridge = spline_bridge(top) / 2.0;
    [[0.0, 0.0], [side, side], [bridge, top], [-bridge, top], [-side, side]]
}

/// The bridge across a splined bore's roof: where its 45° sides reach the major radius.
pub(crate) fn spline_bridge(top: f64) -> f64 {
    2.0 * top * (SQRT_2 - 1.0)
}

pub fn build(host: &mut dyn Host, p: &Params, ctx: &Ctx) -> Result<Value, Failure> {
    let plan = plan(p, ctx)?;
    let first = plan.segments[0].section;
    let what = match (plan.steel, plan.kind) {
        (true, Kind::Telescoping) => "Steel slip shaft",
        (true, _) => "Steel shaft",
        (_, Kind::Stepped) => "Stepped shaft",
        (_, Kind::Telescoping) => "Slip shaft",
        _ => "Shaft",
    };
    let stem = match plan.kind {
        Kind::Stepped => format!("{what} {} x {}", short(first.size), short(plan.length())),
        _ => format!("{what} {} {} x {}", first.profile.key().replace('_', "-"), short(first.size), short(plan.length())),
    };
    // A bought rod is not printed: its body says so, as OmiChassis's bought parts do, so a print
    // check run over the design leaves it out (#82).
    let stem = if plan.steel { format!("{stem} (reference)") } else { stem };
    let tube_stem = plan.tele.map(|t| format!("Slip tube hex {} x {}", short(t.tube_af), short(t.tube_length)));
    let mut stems = vec![stem.clone()];
    stems.extend(tube_stem.clone());
    let mut run = ctx.start(host, &stems, p.choice("plane"))?;
    let mut out = json!({"kind": p.choice("kind"), "material": if plan.steel { "steel" } else { "printed" }, "settings": ctx.describe()});
    let mut hardware: Vec<String> = Vec::new();
    // A telescoping pair's tube first: the slip shaft goes into it.
    let mut tube_part = None;
    if let (Some(t), Some(tube_stem)) = (plan.tele, &tube_stem) {
        run.progress(0.1, "tube");
        let (tube, name) = run.part(tube_stem)?;
        build_tube(&mut run, &plan, &t, ctx, &name)?;
        let bore = match plan.spline.filter(|_| first.profile == Profile::Spline) {
            Some(s) => json!({
                "shape": "spline", "teeth": s.teeth, "module": s.module,
                "roof": "the hub's teeth within 45° of the top are cut away under a 45° roof, which prints without supports; the master tooth's gap is under it, so the shaft still goes in one way",
                "bridge_mm": round(spline_bridge(spline_top(&s, ctx.printer.hole_comp))),
            }),
            None => t.bore.describe(),
        };
        out["tube"] = json!({
            "part": name, "hex_across_flats_mm": t.tube_af, "length_mm": t.tube_length,
            "bore": bore, "bore_depth_mm": t.bore_depth, "closed_end_mm": t.end,
            "print": "lying on a face, the bore along it: PETG or nylon slides best",
        });
        tube_part = Some(tube);
    }
    run.progress(0.4, "shaft");
    let (shaft, name) = run.part(&stem)?;
    let spline_reply = build_shaft(&mut run, &plan, ctx, &name)?;
    if let Some(t) = plan.tele {
        // The tube's bore lies as it prints, a square one turned to a diamond; the slip shaft,
        // drawn on its face as it prints, goes in turned to match.
        let turn = if first.profile == Profile::Square { FRAC_PI_4 } else { 0.0 };
        run.place(shaft, Place::about_z(turn).then(&Place::shift([0.0, 0.0, t.seat])));
        out["travel_mm"] = json!(t.travel);
        out["overlap_at_full_travel_mm"] = json!(t.overlap);
        out["length_mm"] = json!({"pushed_together": round(t.seat + t.shaft_length), "pulled_out": round(t.seat + t.shaft_length + t.travel)});
        out["phase"] = json!(match first.profile.ways() {
            1 => "goes together one way only: the joints at its ends stay in phase",
            2 => "goes together two ways, half a turn apart: both keep the joints at its ends in phase",
            _ => "goes together several ways: mark the halves to keep the joints at its ends in phase",
        });
    } else {
        out["length_mm"] = json!(round(plan.length()));
    }
    out["shaft"] = json!(name);
    out["sections"] = json!(plan.segments.iter().map(section_reply).collect::<Vec<_>>());
    if let Some(s) = plan.spline {
        let mut v = json!({"module": s.module, "teeth": s.teeth, "master_tooth": "wide, on top"});
        if let Some(r) = &spline_reply {
            for key in ["pitch_diameter", "shaft_major_diameter", "shaft_minor_diameter", "hub_major_diameter", "hub_minor_diameter", "turning_play"] {
                if let Some(x) = r.get(key) {
                    v[key] = x.clone();
                }
            }
        }
        out["spline"] = v;
    }
    out["ends"] = json!([end_reply(&plan, 0), end_reply(&plan, 1)]);
    // Strength: what the thinnest section carries.
    let allowed = if plan.steel { STEEL_SHEAR } else { PRINTED_SHEAR };
    let capacity = plan.segments.iter().map(|s| s.section.torque_capacity(allowed, section_bed(&plan, &s.section))).fold(f64::MAX, f64::min);
    let mut strength = json!({"allowable_shear_mpa": allowed, "torque_capacity_nm": (capacity * 1000.0).round() / 1000.0, "formula": "tau = 16 T / (pi d^3), d across the section's inscribed circle"});
    if plan.torque > 0.0 {
        let stress = plan.segments.iter().map(|s| s.section.shear_stress(plan.torque, section_bed(&plan, &s.section))).fold(0.0, f64::max);
        strength["torque_nm"] = json!(plan.torque);
        strength["shear_stress_mpa"] = json!((stress * 10.0).round() / 10.0);
    }
    out["strength"] = strength;
    if plan.steel {
        hardware.extend(steel_hardware(&plan));
        out["bearings_that_fit"] = json!(omicore::hardware::BEARINGS.iter().filter(|b| (b.bore - first.size).abs() < 1e-9).map(|b| b.name).collect::<Vec<_>>());
        out["seats"] = json!("the parts it goes into take it as a bought shaft: the coupling's, ujoint's and adaptor's bores of its size and shape with the snug fit, held by a set screw on its flat, a cross pin or a clamp; the bearing seats for the bearings listed");
    } else {
        let pins = plan.ends.iter().filter(|e| e.kind == End::CrossHole).count();
        if pins > 0 {
            hardware.push(format!("{pins} × Ø{} steel pin, pressed into the cross hole{}", short(plan.pin), if pins > 1 { "s" } else { "" }));
        }
    }
    if !hardware.is_empty() {
        out["hardware"] = json!(hardware);
    }
    out["print"] = if plan.steel && plan.tele.is_none() {
        json!({"steel": "the shaft is bought: its body is a reference for the assembly, not printed"})
    } else {
        let flat = match plan.tele {
            Some(t) if plan.steel => t.tube_bed,
            _ => plan.bed,
        };
        json!({
            "orientation": "lying along its axis on its flat, so its layers run along it and carry the torque",
            "flat_below_axis_mm": round(-flat),
            "material": "PETG, nylon or PC; PLA softens near a motor",
            "settings": "4 walls or more, 50 to 100 % infill: a shaft is mostly walls",
        })
    };
    // Joints: the shaft (a pair's tube) turns; a slip shaft slides in its tube.
    if p.flag("joints") && !ctx.preview {
        match (tube_part, plan.tele) {
            (Some(tube), Some(t)) => {
                run.turns(tube);
                let slide = run.slides_along(shaft, Some(tube), [0.0; 3], [0.0, 0.0, 1.0]);
                run.limit(slide, 0.0, t.travel);
            }
            _ => run.turns(shaft),
        }
    }
    run.finish(&mut out)?;
    if out.get("joints").is_some() {
        out["motion_note"] = json!(if plan.tele.is_some() {
            "the tube turns on a revolute joint, and the slip shaft slides in it on a slider from pushed together to its full travel: drive either (Assemble > Drive Joints)"
        } else {
            "the shaft turns on a revolute joint about its axis"
        });
    }
    warn(&mut out, &plan.warnings);
    Ok(out)
}

fn section_reply(s: &Segment) -> Value {
    let mut v = json!({"profile": s.section.profile.key(), "size_mm": s.section.size, "from_mm": round(s.from), "length_mm": round(s.length)});
    match s.section.profile {
        Profile::D | Profile::DoubleD => v["across_flat_mm"] = json!(round(s.section.across_flat())),
        Profile::Keyed => v["key_mm"] = json!({"width": s.section.key().0, "height": s.section.key().1}),
        _ => {}
    }
    v
}

/// What to buy and do for a steel shaft: the rod, and the holes and grooves to make in it.
fn steel_hardware(plan: &Plan) -> Vec<String> {
    let s = plan.segments[0].section;
    let mut out = Vec::new();
    let flat = if s.profile == Profile::D { format!(", a flat filed to {} across", short(s.across_flat())) } else { String::new() };
    let rod = if s.profile == Profile::Hex { format!("{} mm hex steel", short(s.size)) } else { format!("Ø{} steel rod (silver steel, or a ground shaft)", short(s.size)) };
    out.push(format!("1 × {rod}, cut to {}{flat}", short(plan.segments[0].length)));
    for (k, e) in plan.ends.iter().enumerate() {
        let side = if k == 0 { "start" } else { "far" };
        let on_rod = !(plan.tele.is_some() && k == 0);
        match e.kind {
            End::CrossHole if on_rod => out.push(format!("drill a Ø{} hole across it, {} from the {side} end, for a Ø{} × {} steel pin", short(plan.pin), short(e.inset), short(plan.pin), short(s.size + 2.0 * plan.pin))),
            End::Groove => {
                if let Some(c) = plan.clip {
                    out.push(format!("cut a Ø{} × {} groove {} from the {side} end for a DIN 6799 E-clip, size {} (Ø{} over it)", short(c.groove), short(c.width), short(e.inset), short(c.groove), short(c.outer)));
                }
            }
            _ => {}
        }
    }
    out
}

/// What the reply says about end `k`.
fn end_reply(plan: &Plan, k: usize) -> Value {
    let e = &plan.ends[k];
    let mut v = json!({"end": if k == 0 { "start" } else { "far" }, "type": e.kind.key()});
    match e.kind {
        End::Chamfer => v["chamfer_mm"] = json!(plan.chamfer),
        End::CrossHole => v["cross_hole_mm"] = json!({"pin": plan.pin, "hole_drawn": round(plan.pin_hole), "from_end": e.inset}),
        End::Groove => {
            if let Some(c) = plan.clip {
                v["eclip"] = json!({"din_6799": c.groove, "groove_diameter_mm": c.groove, "groove_width_mm": c.width, "from_end_mm": e.inset});
            }
        }
        End::Plain => {}
    }
    v
}

/// A steel section as bought: no print flat, its D's flat or its hex all round.
fn steel_outline(s: &Section) -> Vec<Piece> {
    s.bore(0.0).outline([0.0, 0.0], 0.0)
}

/// The shaft's body: each segment's section extruded along the axis on the shared print flat, its
/// splines cut, its ends finished, and its print face marked. Returns the spline's reply.
fn build_shaft(run: &mut Run, plan: &Plan, ctx: &Ctx, name: &str) -> Result<Option<Value>, Failure> {
    let pr = &ctx.printer;
    for (k, seg) in plan.segments.iter().enumerate() {
        let s = seg.section;
        let outline = if plan.steel { steel_outline(&s) } else { s.outline(plan.bed) };
        let label = if plan.segments.len() > 1 { format!("segment {}", k + 1) } else { "section".to_string() };
        extrude(run, name, &label, Plane::Across(seg.from), &outline, seg.length, if k == 0 { Op::New } else { Op::Join }, json!({}))?;
    }
    // Splines, then the flat they print on.
    let mut spline_reply = None;
    if let Some(spec) = plan.spline {
        for (k, seg) in plan.segments.iter().enumerate().filter(|(_, s)| s.section.profile == Profile::Spline) {
            let r = seg.section.radius();
            // A point on the round near the segment's start: the teeth run from that end.
            let face = run.world([r, 0.0, seg.from + 1.0]).map(round);
            let body = run.body();
            let args = json!({
                "shaft_face": face, "type": "involute", "teeth": spec.teeth, "module": spec.module, "length": round(seg.length),
                "side_clearance": round(pr.fit_sliding), "tip_clearance": SPLINE_TIP, "root_fillet": 0.2, "hub_addendum": 0.4,
                "master_spline": "wide_tooth", "master_angle": 90, "name": format!("{name} spline {}", k + 1), "targets": [body],
            });
            spline_reply = Some(run.modify("shaft_spline.insert", args)?);
            let big = r + 1.0;
            extrude(run, name, &format!("spline flat {}", k + 1), Plane::Across(seg.from), &[rect([-big, -big], [big, plan.bed])], seg.length, Op::Cut, json!({}))?;
        }
    }
    // A slip shaft's inner end is chamfered, to start into its tube; its outer end is the far end.
    let start = match plan.tele {
        Some(_) => EndSpec { kind: End::Chamfer, ..plan.ends[1] },
        None => plan.ends[0],
    };
    finish_end(run, plan, name, &start, 0.0, 1.0)?;
    finish_end(run, plan, name, &plan.ends[1], plan.length(), -1.0)?;
    if !plan.steel {
        let z = plan.face_z([Some(&start), Some(&plan.ends[1])], 0.0, plan.length());
        run.print_face([0.0, round(plan.bed), z])?;
        let mut g = ctx.grain("lying on a flat along it").up(grain::Y).load(grain::twist("the shaft", grain::Z));
        let profiles: Vec<Profile> = plan.segments.iter().map(|s| s.section.profile).collect();
        if profiles.contains(&Profile::Keyed) {
            g = g.load(grain::bend("the key", grain::Y));
        }
        if profiles.contains(&Profile::Spline) {
            g = g.load(spline_teeth(plan.tele.map(|t| t.overlap), first_spline(plan)));
        }
        if plan.ends.iter().any(|e| e.kind == End::CrossHole) {
            g = g.load(grain::hoop("the cross hole's pressed pin", grain::Y));
        }
        run.layers(g);
    }
    Ok(spline_reply)
}

/// The size of the shaft's first splined segment.
fn first_spline(plan: &Plan) -> f64 {
    plan.segments.iter().map(|s| s.section).find(|s| s.profile == Profile::Spline).map_or(0.0, |s| s.size)
}

/// The spline's teeth on top and below, standing across the layers of a part lying along it: a
/// tooth's flank load shears it along a layer. The teeth within 30° of the layers lie in them: a
/// third of the teeth, whose roots, about half the round, carry τ π d² L / 12 over a length `L`
/// engaged, against the shaft's own τ π d³ / 16 over the same root: sized when 4 L / 3 d is 1 or
/// more, `engaged` the least length in its hub, known only in a telescoping pair (its overlap at
/// full travel).
fn spline_teeth(engaged: Option<f64>, size: f64) -> Load {
    let load = grain::shear("the spline's teeth on top and below", grain::Y);
    match engaged {
        Some(l) if 4.0 * l >= 3.0 * size - 1e-9 => load.sized(format!("the teeth lying within 30° of the layers alone, over the {} mm engaged at full travel, carry the shaft's own torque", short(l))),
        _ => load,
    }
}

/// An end of a part: at z = `z0`, the part running from it towards `dir` (+1 at its start, −1 at
/// its far end). A chamfer is a cone cut round the end, so a round is chamfered 45° and a hex's or a
/// square's corners more, as a lathe turns them.
fn finish_end(run: &mut Run, plan: &Plan, name: &str, e: &EndSpec, z0: f64, dir: f64) -> Result<(), Failure> {
    let r = e.section.radius();
    let big = e.section.reach() + 1.0;
    let label = if dir > 0.0 { "start" } else { "far" };
    match e.kind {
        End::Plain => {}
        End::Chamfer => {
            let c = plan.chamfer;
            let section = [[r - c, z0 - dir * 0.5], [big + 1.0, z0 - dir * 0.5], [big + 1.0, z0 + dir * (big + 1.0 - r + c)], [r - c, z0]];
            revolve(run, name, &format!("{label} chamfer"), &section, Op::Cut)?;
        }
        End::CrossHole => {
            // Across the end, along Y: upright as the part prints, so the hole is round.
            let z = z0 + dir * e.inset;
            extrude(run, name, &format!("{label} cross hole"), Plane::Facing(FRAC_PI_2, big), &[circle([0.0, z], plan.pin_hole / 2.0)], 2.0 * big, Op::Cut, json!({"direction": "negative"}))?;
        }
        End::Groove => {
            if let Some(c) = plan.clip {
                let z = z0 + dir * e.inset;
                let section = [[c.groove / 2.0, z - c.width / 2.0], [big + 1.0, z - c.width / 2.0], [big + 1.0, z + c.width / 2.0], [c.groove / 2.0, z + c.width / 2.0]];
                revolve(run, name, &format!("{label} groove"), &section, Op::Cut)?;
            }
        }
    }
    Ok(())
}

/// The tube of a telescoping pair: a hexagon lying on a face, closed at z = 0, the slip shaft's bore
/// from its open end (a spline's teeth cut into it, and the top ones under a 45° roof, which would
/// print in the air), its closed end finished as the start end, and a lead-in at its mouth.
fn build_tube(run: &mut Run, plan: &Plan, t: &Tele, ctx: &Ctx, name: &str) -> Result<(), Failure> {
    let pr = &ctx.printer;
    let tube = Section::new(Profile::Hex, t.tube_af, 0.0);
    extrude(run, name, "section", Plane::Across(0.0), &tube.outline(t.tube_bed), t.tube_length, Op::New, json!({}))?;
    let slip = plan.segments[0].section;
    let spline = plan.spline.filter(|_| slip.profile == Profile::Spline);
    let bore: Vec<Piece> = match spline {
        Some(s) => vec![circle([0.0, 0.0], (s.hub_minor() + pr.hole_comp) / 2.0)],
        None => lying_bore(&t.bore, [0.0, 0.0], pr.layer),
    };
    extrude(run, name, "bore", Plane::Across(t.end), &bore, t.bore_depth + 0.5, Op::Cut, json!({}))?;
    if let Some(s) = spline {
        let face = run.world([(s.hub_minor() + pr.hole_comp) / 2.0, 0.0, t.tube_length - 1.0]).map(round);
        let body = run.body();
        let args = json!({
            "bore_face": face, "type": "involute", "teeth": s.teeth, "module": s.module, "length": round(t.bore_depth),
            "side_clearance": round(pr.fit_sliding), "tip_clearance": SPLINE_TIP, "root_fillet": 0.2, "hub_addendum": 0.4,
            "master_spline": "wide_tooth", "master_angle": 90, "name": format!("{name} spline"), "targets": [body],
        });
        run.modify("shaft_spline.insert", args)?;
        let roof = spline_roof(spline_top(&s, pr.hole_comp));
        extrude(run, name, "bore roof", Plane::Across(t.end), &[polygon(&tidy(&roof))], t.bore_depth + 0.5, Op::Cut, json!({}))?;
    }
    finish_end(run, plan, name, &plan.ends[0], 0.0, 1.0)?;
    // A 45° lead-in at the mouth, so the slip shaft starts in.
    let c = 0.5;
    let reach = t.bore.reach().max(spline.map_or(0.0, |s| spline_top(&s, pr.hole_comp)));
    let l = t.tube_length;
    revolve(run, name, "mouth", &[[0.0, l - c], [reach, l - c], [reach + c, l], [reach + c, l + 0.5], [0.0, l + 0.5]], Op::Cut)?;
    let mouth = EndSpec { kind: End::Chamfer, ..plan.ends[0] };
    let z = plan.face_z([Some(&plan.ends[0]), Some(&mouth)], 0.0, l);
    run.print_face([0.0, round(t.tube_bed), z])?;
    let mut g = ctx
        .grain("lying on a face along it")
        .up(grain::Y)
        .load(grain::twist("the tube", grain::Z))
        .load(ctx.walled(grain::hoop("the bore, which the slip shaft's torque pushes open", grain::Z), t.wall));
    if spline.is_some() {
        g = g.load(spline_teeth(Some(t.overlap), slip.size));
    }
    if plan.ends[0].kind == End::CrossHole {
        g = g.load(grain::hoop("the cross hole's pressed pin", grain::Y));
    }
    run.layers(g);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{build, Fake};

    fn plan_of(v: Value) -> Result<Plan, Failure> {
        let e = entry();
        let p = Params::check(&e, &v).unwrap();
        plan(&p, &Ctx::defaults())
    }

    #[test]
    fn a_cross_hole_or_a_groove_keeps_its_shoulder_to_the_end() {
        let field = |v: Value| match plan_of(v.clone()) {
            Err(Failure::Input(f, _)) => f,
            other => panic!("{v}: {other:?}"),
        };
        // A cross hole keeps two printed lines of wall to the end it is near: a 2 mm pin's hole,
        // drawn 2.15, 1.915 from it at least.
        let auto = plan_of(json!({"end_a": "cross_hole", "pin": 2})).unwrap();
        let least = auto.pin_hole / 2.0 + Ctx::defaults().printer.min_wall();
        assert!(auto.ends[0].inset >= least);
        assert_eq!(field(json!({"end_a": "cross_hole", "pin": 2, "inset": 0.2})), "inset");
        assert_eq!(field(json!({"end_b": "cross_hole", "pin": 2, "inset": least - 0.01})), "inset");
        assert!(plan_of(json!({"end_b": "cross_hole", "pin": 2, "inset": least + 0.01})).is_ok());
        // An E-clip's groove keeps DIN 6799's shoulder n to the end: on 5 mm, n 1.2 before a groove
        // 0.74 wide, its middle 1.57 from the end.
        let steel = |inset: f64| json!({"material": "steel", "profile": "round", "size": 5, "end_a": "groove", "inset": inset});
        assert_eq!(plan_of(steel(0.0)).unwrap().ends[0].inset, 1.57);
        assert_eq!(field(steel(0.5)), "inset");
        assert_eq!(field(steel(1.56)), "inset");
        assert!(plan_of(steel(1.6)).is_ok());
    }

    #[test]
    fn a_slip_shaft_lies_inside_its_tubes_bore_as_it_is_placed() {
        // Each part is drawn as it prints: the tube's bore as it lies (a square one as a diamond),
        // the slip shaft on its own face. Placed in the tube, the shaft's section lies inside the
        // bore, as the slider between them says.
        for profile in ["square", "hex", "d", "double_d", "keyed"] {
            let mut h = Fake::default();
            build(&mut h, "shaft", json!({"kind": "telescoping", "profile": profile, "size": 6, "length": 80})).unwrap();
            let sketch = |part: &str, what: &str| {
                let f = h.timeline.iter().find(|f| f.kind == "sketch" && f.name.starts_with(part) && f.name.ends_with(what)).unwrap();
                omicore::fake::sketch_pieces(&f.args)
            };
            let (section, bore) = (sketch("Slip shaft", " section profile"), sketch("Slip tube", " bore profile"));
            let m = h.comps.iter().find(|c| c.name.starts_with("Slip shaft")).and_then(|c| c.placed[0].1.clone()).unwrap();
            for q in section.iter().flat_map(|p| p.sample(0.01)) {
                let at = [m[0] * q[0] + m[1] * q[1] + m[3], m[4] * q[0] + m[5] * q[1] + m[7]];
                assert!(omicore::outline::clearance(&bore, at) > 0.0, "{profile}: the slip shaft's {q:?} lies at {at:?}, outside its bore");
            }
        }
    }
}
