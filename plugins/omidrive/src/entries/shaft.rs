//! The shaft: a printed shaft of one profile, or stepped through up to six; a telescoping pair, a
//! slip shaft in a tube; or a bought steel shaft. Printed shafts lie along their axis on a flat, so
//! their layers run along them (the RC notes: printed shafts snapped across their layers when
//! printed upright, and held when reprinted lying down). Their ends are plain, chamfered,
//! cross-drilled for a pin, or, on steel, grooved for an E-clip.

use super::{circle, extrude, place_fields, readme, revolve, round, scaled, short, warn, Ctx, Op};
use crate::{Failure, Host};
use omicore::bore::Bore;
use omicore::grain::{self, Load};
use omicore::model::{Place, Run};
use omicore::outline::{polar, polygon, Piece, P};
use omicore::schema::{choice, num, opt, Entry, Opt, Params, When};
use omicore::shaft::{eclip_for, lying_bore, lying_bridge, EClip, Profile, Section, PRINTED_SHEAR, STEEL_SHEAR};
use omicore::sketch::Plane;
use serde_json::{json, Value};
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4, PI, SQRT_2};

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
        num("overlap", "Overlap at full length (× size, 0 = as needed)", 0.0, 0.0, 4.0)
            .help("How much of the slip shaft stays in the tube at full travel, as a share of its size, 1.5 at least: 1.5 to 2 keeps it straight under torque. 0: 1.5, or for a spline as long as its teeth that still carry along the layers need to carry the shaft's own torque, up to 4")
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
    /// The width across flats a tube had before a spline's bore's roof rose to keep its bridge
    /// within the printer's (#82): what sizes the bought cross pin at the tube's end, which stays
    /// the one main's tube took.
    pub pin_af: f64,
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
    let tele = if kind == Kind::Telescoping { Some(telescoping(p, ctx, &first, bed, steel, spline, &mut warnings)?) } else { None };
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
        // A slip tube's as wide as main's: its spline bore's roof rose since (#82), not its pin.
        let width = |e: &EndSpec| match tele {
            Some(t) if std::ptr::eq(e, &ends[0]) => 2.0 * Section::new(Profile::Hex, t.pin_af, 0.0).inscribed(-t.pin_af / 2.0),
            _ => 2.0 * e.section.inscribed(e.bed),
        };
        let d_end = holed.iter().map(|e| width(e)).fold(f64::MAX, f64::min);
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
fn telescoping(p: &Params, ctx: &Ctx, slip: &Section, bed: f64, steel: bool, spline: Option<Spline>, warnings: &mut Vec<String>) -> Result<Tele, Failure> {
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
    let typed = p.num("overlap");
    if typed > 0.0 && typed < 1.5 - 1e-9 {
        return Err(Failure::Input("overlap", format!("is {typed} × the size, under 1.5: too little of the slip shaft would stay in its tube")));
    }
    let least = round(if typed > 0.0 { typed } else { 1.5 } * slip.size);
    // Left at 0, a spline's as long as the teeth that still carry along the layers (#82) need to
    // carry the shaft's own torque, 4 × its size at most: engaged, less the mouth's lead-in and the
    // shaft's chamfer, z d / 4 n.
    let need = match spline {
        Some(s) if typed == 0.0 && slip.profile == Profile::Spline => {
            let n = spline_print(&s, slip.radius(), bed, pr.fit_sliding, pr.hole_comp, spline_roof(spline_top(&s, pr.hole_comp), pr.bridge), true).carrying;
            let chamfer = round((0.08 * slip.size).clamp(0.3, 1.0));
            (n > 0).then(|| (((f64::from(s.teeth) * slip.size / (4.0 * f64::from(n)) + 0.5 + chamfer) * 2.0).ceil() / 2.0).min(4.0 * slip.size))
        }
        _ => None,
    };
    let mut overlap = need.map_or(least, |n| least.max(n));
    // The slip shaft slides in a bore of its own shape: the sliding fit on top of the hole
    // compensation. A spline's bore is its hub's teeth's tips, which the Shaft Spline cuts into.
    let bore = slip.bore(pr.fit_sliding + pr.hole_comp);
    let wall = if p.num("wall") > 0.0 { p.num("wall") } else { 1.6f64.max(pr.min_wall()) };
    if wall < pr.min_wall() - 1e-9 {
        return Err(Failure::Input("wall", format!("is {wall} mm, thinner than two printed lines ({:.2} mm)", pr.min_wall())));
    }
    // The tube is a hexagon lying on a face, a wall round the farthest point of its bore (a lying
    // bore's roof, or a spline's).
    let roof_reach = |top: f64, span: f64| spline_roof(top, span).iter().map(|q| q[0].hypot(q[1])).fold(top, f64::max);
    let (reach, bridge, reach_main) = match spline {
        Some(s) if slip.profile == Profile::Spline => {
            let top = spline_top(&s, pr.hole_comp);
            (roof_reach(top, pr.bridge), spline_bridge(top, pr.bridge), roof_reach(top, f64::INFINITY))
        }
        _ => {
            let reach = lying_bore(&bore, [0.0, 0.0], pr.layer).iter().flat_map(|piece| piece.sample(0.01)).fold(0.0f64, |r, q| r.max(q[0].hypot(q[1])));
            (reach, lying_bridge(&bore), reach)
        }
    };
    let af = |reach: f64| ((2.0 * (reach + wall)) * 10.0).ceil() / 10.0;
    let (tube_af, pin_af) = (af(reach), af(reach_main));
    if bridge > pr.bridge + 1e-9 {
        warnings.push(format!("the tube's bore has a {bridge:.1} mm bridge across its top, over the printer's {} mm: it may sag a little, which the sliding fit takes up", pr.bridge));
    }
    let end = round((1.5 * slip.size).max(ctx.scale.size(6.0, 3.0, 0.5)));
    // A length given keeps the overlap it has room for, down to the least.
    if p.num("length") > 0.0 && overlap > least {
        let room = round(p.num("length") - 2.0 * end - travel - 0.5);
        if room < overlap - 1e-9 {
            overlap = room.max(least);
            warnings.push(format!("at {} mm long the spline keeps {} mm in its tube at full travel, short of the {} its teeth that still carry along the layers need to carry the shaft's own torque", short(p.num("length")), short(overlap), short(need.unwrap_or(least))));
        }
    }
    let bore_depth = round(travel + overlap + 0.5);
    let tube_length = round(end + bore_depth);
    // Left at 0, as long as the scale says and as the travel needs.
    let length = if p.num("length") > 0.0 { p.num("length") } else { ctx.scale.size(60.0, 10.0, 1.0).max((tube_length + end).ceil()) };
    let exposed = length - tube_length;
    if exposed < end - 1e-9 {
        return Err(Failure::Input("length", format!("is {length} mm, too short for {travel} mm of travel with {overlap} mm left in: at least {:.1} pushed together", tube_length + end)));
    }
    Ok(Tele { travel, overlap, bore, bore_depth, end, tube_af, pin_af, tube_bed: -tube_af / 2.0, wall: tube_af / 2.0 - reach, tube_length, shaft_length: round(bore_depth - 0.5 + exposed), seat: round(end + 0.5) })
}

/// How far a splined bore reaches up, drawn: its hub's major radius and the hole compensation.
fn spline_top(s: &Spline, hole_comp: f64) -> f64 {
    (s.hub_major() + hole_comp) / 2.0
}

/// The roof over a splined bore lying along its axis: the hub's teeth within 45° of the top would
/// print in the air, so they go, under 45° sides that meet a short bridge across the top at the
/// bore's major radius `top`, or higher where that would be longer than the printer bridges, `span`
/// (#82). The spline keeps its other teeth, and its wide master tooth, on top, still goes in one
/// way only. Counter-clockwise, from the axis.
pub(crate) fn spline_roof(top: f64, span: f64) -> [P; 5] {
    let side = top * FRAC_1_SQRT_2;
    let bridge = spline_bridge(top, span) / 2.0;
    let rise = top * (SQRT_2 - 1.0) - bridge;
    [[0.0, 0.0], [side, side], [bridge, top + rise], [-bridge, top + rise], [-side, side]]
}

/// The bridge across a splined bore's roof: where its 45° sides reach the major radius, or a little
/// under what the printer bridges, `span`, if that is shorter.
pub(crate) fn spline_bridge(top: f64, span: f64) -> f64 {
    (2.0 * top * (SQRT_2 - 1.0)).min(span - SPLINE_SPAN_SPARE)
}

/// How much shorter than the printer bridges a splined bore's roof's bridge is kept, when it is
/// cut short: its flat's facets and the tube's mouth widen it a little.
const SPLINE_SPAN_SPARE: f64 = 0.2;

/// The pressure angle of SolidCraft's involute Shaft Spline.
const SPLINE_PRESSURE: f64 = PI / 6.0;

/// The most a kept flank of a reshaped spline leans from upright: a little under the 45° of the
/// faces that replace the rest, so that its facets, which lean a little more, keep under the
/// printer's overhang (46.4° on the defaults).
const SPLINE_KEEP: f64 = 42.0 * PI / 180.0;

/// How far, in radians, a reshaped face starts past the point of the flank it replaces, so that no
/// sliver of the flank is left beside it.
const SPLINE_MARGIN: f64 = 0.3 * PI / 180.0;

/// The Shaft Spline's root fillet, which a face cut from a hub's tooth's root starts beyond.
const SPLINE_FILLET: f64 = 0.2;

/// How far a reshaped face keeps from grazing a round it passes, and goes past one it ends on: a
/// face that touches a round leaves slivers in the solid.
const SPLINE_CLEAR: f64 = 0.05;

/// How far the fill reaches under the flat, which is cut after it: a fill drawn to the flat itself
/// would meet the flat's cut face to face.
const SPLINE_UNDER: f64 = 0.5;

fn involute(a: f64) -> f64 {
    a.tan() - a
}

/// The angle each side of its centre a shaft's tooth reaches at radius `r`: its involute flanks,
/// from half the pitch at the pitch circle, radial inside the base circle. A hub's tooth reaches
/// the rest of the pitch, less its side clearance.
fn tooth_half(s: &Spline, r: f64) -> f64 {
    let z = f64::from(s.teeth);
    let base = s.module * z / 2.0 * SPLINE_PRESSURE.cos();
    PI / (2.0 * z) + involute(SPLINE_PRESSURE) - involute((base / r).min(1.0).acos())
}

/// The angles of the shaft's teeth's centres, in (−π/2, 3π/2): one in each pitch from the master's
/// gap at 90°, but for the two either side of it, which the wide master tooth joins.
fn tooth_centres(s: &Spline) -> Vec<f64> {
    let z = s.teeth as usize;
    let step = 2.0 * PI / z as f64;
    (1..z - 1).map(|k| FRAC_PI_2 + (k as f64 + 0.5) * step).map(|a| if a >= 1.5 * PI { a - 2.0 * PI } else { a }).collect()
}

/// Where `f`, below zero at `lo` and not at `hi`, comes up to zero.
fn crossing(f: impl Fn(f64) -> f64, lo: f64, hi: f64) -> f64 {
    let (mut lo, mut hi) = (lo, hi);
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if f(mid) < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// The circle `rho` from `from` to `to`, counter-clockwise, drawn on or outside it: its ends on it,
/// its corners on the tangents every 10° or less.
fn arc_outside(rho: f64, from: f64, to: f64) -> Vec<P> {
    let n = ((to - from) / 10f64.to_radians()).ceil().max(1.0);
    let da = (to - from) / n;
    let mut pts = vec![polar(rho, from)];
    for k in 0..n as usize {
        pts.push(polar(rho / (da / 2.0).cos(), from + (k as f64 + 0.5) * da));
        pts.push(polar(rho, from + (k as f64 + 1.0) * da));
    }
    pts
}

/// A splined shaft lying on its flat, and its slip tube's bore, reshaped so that they print (#82).
/// A tooth's flank leans past the printer's overhang where it faces down; each flank is followed
/// along its involute to where it does. The shaft's teeth on its sides: the gap under each lower
/// flank that does is filled up to a 45° face through the flank's farthest point, down to the tooth
/// below. Round its bottom the gaps are filled solid between 45° chamfers from the flat's ends up to
/// the round, the teeth's tips past them cut away. The tube's bore takes the same faces the sliding
/// fit out (the involutes' own side clearance), its hub's teeth cut to them, and its bottom round
/// at its roots under the shaft's solid bottom. Its hub's teeth that hang over the bore are cut
/// back under 45° faces from where their lower flanks lean past it, as the bore's roof cuts those
/// on top. The shaft still fits its tube one way only, on its wide master tooth.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SplinePrint {
    /// Joined to the shaft, round its axis: the filled gaps.
    pub fill: Vec<P>,
    /// Cut from the shaft after it: below the flat, and past its chamfers.
    pub cut: Vec<P>,
    /// Cut from the shaft last: over the teeth that take a 45° face on top as well.
    pub bevels: Vec<Vec<P>>,
    /// Cut from the tube's bore, round its axis, the bore's roof with it.
    pub relief: Vec<P>,
    /// Joined to the tube before that: its hub's teeth filled down to those top faces.
    pub hub_fill: Vec<Vec<P>>,
    /// The teeth within 30° of the layers that still carry, the fewer of the two ways the shaft is
    /// turned: see `SplineSection::carrying`.
    pub carrying: u32,
    /// Those teeth's angles, turned counter-clockwise and clockwise.
    pub carrying_at: [Vec<f64>; 2],
    /// A plain shaft's teeth all round, the wide master tooth one of them, that carry against a
    /// Shaft Spline hub's as those do, the fewer of the two ways, and their angles each way (the
    /// master's 90°). Not counted for a slip shaft.
    pub kept: u32,
    pub kept_at: [Vec<f64>; 2],
}

/// The reshaping of a spline `s` on a shaft `r` round lying on its flat at `bed`, and of its tube's
/// bore, cut with the sliding fit `fit` and the hole compensation `hole_comp`, its roof reaching
/// `top`.
pub(crate) fn spline_print(s: &Spline, r: f64, bed: f64, fit: f64, hole_comp: f64, roof: [P; 5], pair: bool) -> SplinePrint {
    let sp = if pair { spline_pair(s, r, bed, fit, hole_comp, roof) } else { spline_cut(s, r, bed) };
    let at = SplineSection::new(s, r, bed, fit, hole_comp, &sp);
    let carrying_at = [at.carrying(1.0), at.carrying(-1.0)];
    let kept_at = if pair { [Vec::new(), Vec::new()] } else { [at.carrying_all(1.0), at.carrying_all(-1.0)] };
    let fewer = |c: &[Vec<f64>; 2]| c.iter().map(|c| c.len() as u32).min().unwrap_or(0);
    SplinePrint { carrying: fewer(&carrying_at), carrying_at, kept: fewer(&kept_at), kept_at, ..sp }
}

/// A plain splined shaft lying on its flat, reshaped to print by cutting only (#82), so that it
/// still goes into a hub cut with SolidCraft's Shaft Spline, as main's did. Each tooth on its sides
/// whose lower flank leans past what is kept loses what is under a 45° face from the flank's root (a
/// little inside the shaft's own root, past its fillet) up through the tooth, out past its round or
/// into the gap over it; over a gap whose root faces the bed more steeply than 45°, from that gap's
/// lower corner. What the face would leave of the tooth as a wall thinner than two lines goes with
/// it. Lower down, where that face would run into the shaft's core more than `SPLINE_DEEPEST`, the
/// teeth stand on the flat as on main: a gap's root there that faces the bed too steeply gets a
/// roof of two 45° faces, and a tooth's top a 45° face across it.
fn spline_cut(s: &Spline, r: f64, bed: f64) -> SplinePrint {
    let z = f64::from(s.teeth);
    let step = 2.0 * PI / z;
    let base = s.module * z / 2.0 * SPLINE_PRESSURE.cos();
    let roll = |rho: f64| (base / rho).min(1.0).acos();
    let root_s = s.hub_minor() / 2.0 - SPLINE_TIP;
    // The shaft's own root, as the Shaft Spline cuts it, under the hub's teeth's tips.
    let root = s.module * (z - 1.7) / 2.0;
    let past = SPLINE_FILLET / root + SPLINE_MARGIN;
    let steep = FRAC_PI_2 - SPLINE_KEEP;
    let mut right: Vec<f64> = tooth_centres(s).into_iter().chain([FRAC_PI_2 - step / 2.0]).filter(|a| a.cos() > 1e-9).collect();
    right.sort_by(f64::total_cmp);
    let in_tooth = |q: P, a: f64| {
        let rho = q[0].hypot(q[1]);
        rho <= r && rho >= root_s && ((q[1].atan2(q[0]) - a + PI).rem_euclid(2.0 * PI) - PI).abs() <= tooth_half(s, rho)
    };
    let far = r + 0.5;
    let mirror = |pts: &[P]| -> Vec<P> { pts.iter().rev().map(|p| [-p[0], p[1]]).collect() };
    let mut bevels = Vec::new();
    // The corner under a tooth's gap, past its fillet, and whether that gap's root faces the bed
    // more steeply than 45°, low on the round.
    let lo_of = |a: f64| a - step + tooth_half(s, root) - past;
    let over = |a: f64| {
        let g = a - step / 2.0;
        g.cos() > -1e-9 && g >= -FRAC_PI_2 - 1e-9 && lo_of(a) < -FRAC_PI_4 - SPLINE_ROOF_MARGIN
    };
    let (mut from_below, mut cut_teeth) = (Vec::new(), Vec::new());
    for &a in &right {
        // Leans past at its root, if it does at all: the lean falls outwards.
        if a - tooth_half(s, root_s) + roll(root_s) >= steep {
            continue;
        }
        // Past the fillet, which rounds the root into the flank; or, over a gap whose root faces
        // the bed too steeply, from that gap's lower corner, so the one face takes both.
        let th0 = if over(a) { lo_of(a) } else { a - tooth_half(s, root) + past };
        let start = polar(root - SPLINE_CLEAR, th0);
        let c = start[0] - start[1];
        // A root below 45° on the round runs the face into the core, deepest at 45°.
        if th0 < -FRAC_PI_4 && root - c / SQRT_2 > SPLINE_DEEPEST {
            continue;
        }
        if over(a) {
            from_below.push(a);
        }
        cut_teeth.push(a);
        let g = a - step / 2.0;
        let mut poly = vec![start];
        // What the face would leave of the tooth over it, a wall thinner than two lines halfway up
        // it that still runs on above, goes with it, under a face from root to root.
        let left = |f: f64| {
            let rho = root + f * (r - root);
            let q = polar(rho, a + tooth_half(s, rho));
            (c - (q[0] - q[1])) / SQRT_2
        };
        let ga = a + step / 2.0;
        if a > -FRAC_PI_4 && left(0.5) < SPLINE_SLIVER && left(0.75) > 0.0 {
            poly.push(polar(root, ga));
            poly.extend(arc_outside(far, g, ga).into_iter().rev());
        } else {
            let up = polar(far, -FRAC_PI_4 + (c / (far * SQRT_2)).min(1.0).acos());
            // Out of the tooth into the gap over it, and no further if the face would reach the
            // next tooth up: from there straight out.
            let n = 400;
            let along = |k: usize| [start[0] + (up[0] - start[0]) * k as f64 / n as f64, start[1] + (up[1] - start[1]) * k as f64 / n as f64];
            let hits = (0..=n).any(|k| in_tooth(along(k), a + step));
            let end = if hits {
                let beyond = |q: P| !in_tooth(q, a) && q[0].hypot(q[1]) > root_s && q[1].atan2(q[0]) > a;
                let k = (1..=n).find(|&k| beyond(along(k))).unwrap_or(n);
                let q = along((k + 2).min(n));
                poly.push(q);
                q[1].atan2(q[0])
            } else {
                poly.push(up);
                up[1].atan2(up[0])
            };
            // Round outside the shaft to the middle of the gap under the tooth, and in to its root.
            poly.extend(arc_outside(far, g, end).into_iter().rev());
        }
        poly.push(polar(root, g.min(th0 - 0.01)));
        poly.dedup_by(|p, q| (p[0] - q[0]).hypot(p[1] - q[1]) < 1e-9);
        bevels.push(mirror(&poly));
        bevels.push(poly);
    }
    // Low on the round, a tooth's top faces the bed more steeply than 45° above the flat: a 45° face
    // across it from its lower corner, out into the gap over it.
    for &a in right.iter().filter(|&&a| !cut_teeth.iter().any(|b: &f64| (b - a).abs() < 1e-9)) {
        let lowest = -(-bed / r).min(1.0).asin();
        let th = (a - tooth_half(s, r)).max(lowest);
        let ga = a + step / 2.0;
        if th > -FRAC_PI_4 - SPLINE_ROOF_MARGIN || ga > FRAC_PI_4 {
            continue;
        }
        let start = polar(r - SPLINE_CLEAR, th);
        let c = start[0] - start[1];
        // Where the face meets the middle of the gap over the tooth, above its root.
        let rho = c / (ga.cos() - ga.sin());
        if rho < root + SPLINE_CLEAR {
            continue;
        }
        let mut poly = vec![start, polar(rho, ga)];
        poly.extend(arc_outside(far, th - 0.01, ga).into_iter().rev());
        bevels.push(mirror(&poly));
        bevels.push(poly);
    }
    // Low on the round, a gap's root faces the bed more steeply than 45°: unless the face under the
    // tooth over it took it, a roof of two 45° faces cut into the core over it, from its two corners
    // (their fillets with it).
    for a in tooth_centres(s) {
        if !over(a) || from_below.iter().any(|b| (b - a).abs() < 1e-9) {
            continue;
        }
        let (lo, hi) = (lo_of(a), a - tooth_half(s, root) + past);
        let (p, q) = (polar(root - SPLINE_CLEAR, lo), polar(root - SPLINE_CLEAR, hi));
        let (c1, c2) = (p[0] - p[1], q[0] + q[1]);
        let apex = [(c1 + c2) / 2.0, (c2 - c1) / 2.0];
        if apex[0].hypot(apex[1]) > root - SPLINE_CLEAR {
            continue;
        }
        let mut poly = vec![p, apex, q];
        poly.extend(arc_outside(far, hi, lo));
        if (a - step / 2.0 + FRAC_PI_2).abs() < 1e-9 {
            bevels.push(poly);
        } else {
            bevels.push(mirror(&poly));
            bevels.push(poly);
        }
    }
    let big = r + 1.0;
    SplinePrint {
        fill: Vec::new(),
        cut: vec![[-big, -big], [big, -big], [big, bed], [-big, bed]],
        bevels,
        relief: Vec::new(),
        hub_fill: Vec::new(),
        carrying: 0,
        carrying_at: [Vec::new(), Vec::new()],
        kept: 0,
        kept_at: [Vec::new(), Vec::new()],
    }
}

/// How far into a cut-only shaft's core, under its roots, a tooth's 45° face may run, in mm: the
/// face from a root below 45° on the round runs into it. The teeth lower down stand on the flat,
/// as on main.
const SPLINE_DEEPEST: f64 = 0.5;

/// How far past 45° on the round a gap's lower corner is before its root gets a roof, in radians:
/// a root leaning a little past 45° prints within the printer's limit.
const SPLINE_ROOF_MARGIN: f64 = 0.02;

/// The least a cut-only shaft's tooth keeps over the 45° face under it halfway up, in mm, where
/// what it keeps runs on up the tooth: a little under two lines of a 0.4 mm nozzle, where the
/// print check finds a wall too thin. Less goes with the face.
const SPLINE_SLIVER: f64 = 0.8;

/// The share of a flank's height, from the hub's tips to the shaft's, over which it must keep its
/// mate in the bore the sliding fit away, to count as carrying.
const SPLINE_SHARE: f64 = 0.5;

/// How far from the sliding fit's gap a flank's mate may stand and still count as carrying with it.
const SPLINE_GAP_TOLERANCE: f64 = 0.02;

/// A spline's section as built, to tell shaft from bore: SolidCraft's Shaft Spline's shaft (its
/// teeth's involutes and its wide master tooth on top; its root fillets left out) on its flat, and
/// its hub's bore, the sliding fit between their flanks; then the reshaping.
pub(crate) struct SplineSection<'a> {
    s: Spline,
    r: f64,
    root_s: f64,
    tip_h: f64,
    root_h: f64,
    /// The hub's flanks stand off the shaft's by this turn; `gap` square to them.
    play: f64,
    pub gap: f64,
    step: f64,
    centres: Vec<f64>,
    #[cfg_attr(not(test), allow(dead_code))]
    bed: f64,
    sp: &'a SplinePrint,
}

/// Whether `p` is inside the polygon `poly` (even-odd).
pub(crate) fn inside(p: P, poly: &[P]) -> bool {
    let mut c = false;
    let mut j = poly.len().wrapping_sub(1);
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[j]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            c = !c;
        }
        j = i;
    }
    c
}

impl SplineSection<'_> {
    pub(crate) fn new<'a>(s: &Spline, r: f64, bed: f64, fit: f64, hole_comp: f64, sp: &'a SplinePrint) -> SplineSection<'a> {
        let z = f64::from(s.teeth);
        let pitch = s.module * z / 2.0;
        let play = fit / 2.0 / pitch;
        SplineSection {
            s: *s,
            r,
            root_s: s.hub_minor() / 2.0 - SPLINE_TIP,
            tip_h: (s.hub_minor() + hole_comp) / 2.0,
            root_h: s.hub_major() / 2.0,
            play,
            gap: play * pitch * SPLINE_PRESSURE.cos(),
            step: 2.0 * PI / z,
            centres: tooth_centres(s),
            bed,
            sp,
        }
    }

    /// Whether `p` is within a tooth's angle, widened by `extra` each side.
    fn toothy(&self, p: P, extra: f64) -> bool {
        let rho = p[0].hypot(p[1]);
        let th = p[1].atan2(p[0]);
        let half = tooth_half(&self.s, rho) + extra;
        let off = |c: f64| ((th - c + PI).rem_euclid(2.0 * PI) - PI).abs();
        off(FRAC_PI_2) <= self.step / 2.0 + half || self.centres.iter().any(|&c| off(c) <= half)
    }

    /// The Shaft Spline's shaft on its flat, as main printed it.
    #[cfg(test)]
    pub(crate) fn main_shaft(&self, p: P) -> bool {
        let rho = p[0].hypot(p[1]);
        p[1] >= self.bed && (rho <= self.root_s || (rho <= self.r && self.toothy(p, 0.0)))
    }

    /// The Shaft Spline's hub's bore: open.
    pub(crate) fn hub(&self, p: P) -> bool {
        let rho = p[0].hypot(p[1]);
        rho < self.tip_h || (rho < self.root_h && self.toothy(p, self.play))
    }

    /// The shaft as built.
    pub(crate) fn shaft(&self, p: P) -> bool {
        let rho = p[0].hypot(p[1]);
        let raw = rho <= self.root_s || (rho <= self.r && self.toothy(p, 0.0));
        (raw || (!self.sp.fill.is_empty() && inside(p, &self.sp.fill))) && !inside(p, &self.sp.cut) && !self.sp.bevels.iter().any(|b| inside(p, b))
    }

    /// Its bore as built, open: a plain shaft's is the Shaft Spline's hub; a slip tube's is
    /// reshaped with its shaft.
    pub(crate) fn bore(&self, p: P) -> bool {
        (self.hub(p) && !self.sp.hub_fill.iter().any(|f| inside(p, f))) || (!self.sp.relief.is_empty() && inside(p, &self.sp.relief))
    }

    /// At radius `rho`, round the axis `dir` (+1 counter-clockwise) from the gap behind the tooth
    /// at `a`: where the shaft ends, past the tooth's middle, and where the bore's wall starts
    /// past that, within the pitch.
    fn faces_at(&self, a: f64, rho: f64, dir: f64) -> Option<(P, P)> {
        let at = |t: f64| polar(rho, a + dir * t);
        let ds = 0.04 / rho;
        // The wide master tooth on top reaches a pitch either side of its middle, to the gaps.
        let span = if (a - FRAC_PI_2).abs() < 1e-9 { self.step } else { self.step / 2.0 };
        let mut t = -span;
        while t < span && !self.shaft(at(t)) {
            t += ds;
        }
        let bisect = |f: &dyn Fn(f64) -> bool, mut lo: f64, mut hi: f64| {
            for _ in 0..14 {
                let mid = 0.5 * (lo + hi);
                if f(mid) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            0.5 * (lo + hi)
        };
        while t < span && self.shaft(at(t + ds)) {
            t += ds;
        }
        if t >= span {
            return None;
        }
        let tb = bisect(&|u| self.shaft(at(u)), t, t + ds);
        let mut u = tb;
        while u < tb + self.step && self.bore(at(u + ds)) {
            u += ds;
        }
        if u >= tb + self.step {
            return None;
        }
        let tt = bisect(&|v| self.bore(at(v)), u, u + ds);
        Some((at(tb), at(tt)))
    }

    /// The teeth within 30° of the layers (which carry a tooth's shear along them) whose flank,
    /// pressed when the shaft is turned `dir` (+1 counter-clockwise), keeps its mate in the bore
    /// parallel to it and the sliding fit's gap away, square to it, over `SPLINE_SHARE` of the
    /// height main's flanks met over (from the hub's tips to the shaft's) or more, wherever it is
    /// between the shaft's roots and tips: their angles. An involute against the hub's, or a 45°
    /// face against the bore's own.
    pub(crate) fn carrying(&self, dir: f64) -> Vec<f64> {
        self.carrying_of(dir, self.centres.iter().copied().filter(|a| a.sin().abs() < 0.5 - 1e-9).collect())
    }

    /// Of all the teeth, the wide master tooth on top with them (at 90°), those whose flank pressed
    /// turning `dir` keeps its mate as `carrying` asks.
    pub(crate) fn carrying_all(&self, dir: f64) -> Vec<f64> {
        self.carrying_of(dir, self.centres.iter().copied().chain([FRAC_PI_2]).collect())
    }

    fn carrying_of(&self, dir: f64, teeth: Vec<f64>) -> Vec<f64> {
        let n: usize = 24;
        let depth = self.r - self.root_s;
        let mut out = Vec::new();
        for a in teeth {
            let faces: Vec<Option<(P, P)>> = (0..n).map(|k| self.faces_at(a, self.root_s + depth * (k as f64 + 0.5) / n as f64, dir)).collect();
            let kept = (0..n)
                .filter(|&k| {
                    // Along the faces from the samples either side, or from this one at an end.
                    let Some(here) = faces[k] else { return false };
                    let p = if k > 0 { faces[k - 1] } else { None }.unwrap_or(here);
                    let q = faces.get(k + 1).copied().flatten().unwrap_or(here);
                    let ts = [q.0[0] - p.0[0], q.0[1] - p.0[1]];
                    let tt = [q.1[0] - p.1[0], q.1[1] - p.1[1]];
                    let (ls, lt) = (ts[0].hypot(ts[1]), tt[0].hypot(tt[1]));
                    if ls < 1e-9 || lt < 1e-9 || (ts[0] * tt[1] - ts[1] * tt[0]).abs() > (5f64).to_radians().sin() * ls * lt {
                        return false;
                    }
                    let square = ((here.1[0] - here.0[0]) * ts[1] - (here.1[1] - here.0[1]) * ts[0]).abs() / ls;
                    (square - self.gap).abs() <= SPLINE_GAP_TOLERANCE
                })
                .count();
            if kept as f64 * depth / n as f64 >= SPLINE_SHARE * (self.r - self.tip_h) - 1e-9 {
                out.push(a);
            }
        }
        out
    }
}

/// A slip shaft and its tube's bore, reshaped to print (#82): see `SplinePrint`.
fn spline_pair(s: &Spline, r: f64, bed: f64, fit: f64, hole_comp: f64, roof: [P; 5]) -> SplinePrint {
    let z = f64::from(s.teeth);
    let step = 2.0 * PI / z;
    let pitch = s.module * z / 2.0;
    let base = pitch * SPLINE_PRESSURE.cos();
    let roll = |rho: f64| (base / rho).min(1.0).acos();
    // The shaft's roots; the hub's tips and roots.
    let root_s = s.hub_minor() / 2.0 - SPLINE_TIP;
    let tip_h = (s.hub_minor() + hole_comp) / 2.0;
    let root_h = s.hub_major() / 2.0;
    // The hub's flanks stand off the shaft's by half the side clearance along the pitch circle: a
    // turn of `play`, `gap` square to them.
    let play = fit / 2.0 / pitch;
    let gap = play * base;
    // The lower flanks of a shaft's tooth at `a` and of a hub's tooth at `a`, at radius rho.
    let shaft_flank = |a: f64, rho: f64| a - tooth_half(s, rho);
    let hub_flank = |a: f64, rho: f64| a - PI / z + tooth_half(s, rho) + play;
    // The flat's corner on the round, and the 45° chamfer from it: x − y = c_bed, up to the round.
    let xb = (r * r - bed * bed).max(0.0).sqrt();
    let corner = bed.atan2(xb);
    let c_bed = xb - bed;
    let chamfer_top = -FRAC_PI_4 + (c_bed / (r * SQRT_2)).min(1.0).acos();
    let chamfered = chamfer_top > corner + 1e-6;
    // The right side's lower flanks: each tooth's, and the master's.
    let mut right: Vec<f64> = tooth_centres(s).into_iter().chain([FRAC_PI_2 - step / 2.0]).filter(|a| a.cos() > 1e-9).collect();
    right.sort_by(f64::total_cmp);
    // A shaft's lower flank leans past what is kept where θ + φ < 90° − that (θ its angle, φ its
    // involute's roll), which rises outwards: the radius to which it does, if it does at all.
    let steep = FRAC_PI_2 - SPLINE_KEEP;
    let drip_at = |a: f64| -> Option<f64> {
        let lean = |rho: f64| shaft_flank(a, rho) + roll(rho) - steep;
        if lean(root_s) >= 0.0 {
            None
        } else if lean(r) <= 0.0 {
            Some(r)
        } else {
            Some(crossing(lean, root_s, r))
        }
    };
    let drips: Vec<(f64, f64)> = right.iter().copied().filter(|&a| a >= chamfer_top - 1e-9).map_while(|a| drip_at(a).map(|rho| (a, rho))).collect();
    let below = |a: f64| right.iter().copied().filter(|&b| b < a - 1e-9).fold(-FRAC_PI_2, f64::max);
    let bottom = below(drips.first().map_or(chamfer_top + 1e-6, |d| d.0));
    let on_ray = |c: f64, a: f64| polar(c / (a.cos() - a.sin()), a);
    let mirror = |pts: &[P]| -> Vec<P> { pts.iter().rev().map(|p| [-p[0], p[1]]).collect() };
    let o = [0.0, 0.0];
    let low = bed - SPLINE_UNDER;
    let mut fill = Vec::new();
    let mut relief = vec![roof.to_vec()];
    // The bottom: up the chamfers to the tooth below the lowest drip, if it stands above the flat's
    // corner; else straight down its centre to under the flat. Counter-clockwise from the centre.
    let side: Vec<P> = if bottom > corner + 1e-9 {
        vec![[xb - SPLINE_UNDER, low], [xb, bed], on_ray(c_bed, bottom)]
    } else if bottom > -FRAC_PI_2 + 1e-9 {
        vec![[low / bottom.tan(), low]]
    } else {
        Vec::new()
    };
    if !side.is_empty() {
        let mut b = vec![o];
        b.extend(mirror(&side));
        b.extend(side.iter().copied());
        fill.push(b);
        // The tube's bottom: round at its roots, from that tooth's centre round under.
        let mut sector = vec![o];
        sector.extend(arc_outside(root_h, -PI - bottom, bottom));
        relief.push(sector);
    }
    // A point well inside the shaft's roots, where a 45° face x − y = c comes down to.
    let core = 0.9 * root_s;
    let down_to = |c: f64, prev: f64| -> P {
        let reach = c / (core * SQRT_2);
        let a = if reach < 1.0 { (-FRAC_PI_4 + reach.acos()).max(prev) } else { prev };
        on_ray(c, a)
    };
    // The hub's teeth over the bore's sides: a lower flank leans past what is kept where
    // |θ − φ| < 90° − that, θ − φ falling outwards. It is cut back under a 45° face x + y = k over all
    // of it that does, from the farthest point it does, its root (past the fillet) if it does there.
    let mut held = Vec::new();
    let mut roofs: Vec<(f64, bool, Vec<P>)> = Vec::new();
    for k in 1..s.teeth {
        let ah = FRAC_PI_2 + f64::from(k) * step;
        let ah = if ah >= 1.5 * PI { ah - 2.0 * PI } else { ah };
        if !(ah.cos() > 1e-9 && ah > bottom) {
            continue;
        }
        let d = |rho: f64| hub_flank(ah, rho) - roll(rho);
        let (d_tip, d_root) = (d(tip_h), d(root_h));
        if d_tip < -steep || d_root > steep {
            held.push(ah);
            continue;
        }
        // From the farthest point of the flank that leans past it to its tip side, x + y the most.
        let at_root = d_root >= -steep;
        let far = if at_root { root_h } else { crossing(|x| -(d(x) + steep), tip_h, root_h) };
        let near = if d_tip <= steep { tip_h } else { crossing(|x| steep - d(x), tip_h, root_h) };
        let th = if at_root { hub_flank(ah, root_h) - (SPLINE_FILLET / 2.0 / root_h + SPLINE_MARGIN) } else { hub_flank(ah, far) };
        if th >= FRAC_PI_4 {
            continue;
        }
        if !at_root {
            held.push(ah);
        }
        let kk = (0..=40)
            .map(|i| near + (far - near) * f64::from(i) / 40.0)
            .map(|rho| polar(rho, hub_flank(ah, rho)))
            .chain([polar(root_h, th)])
            .map(|p| p[0] + p[1])
            .fold(f64::MIN, f64::max)
            + 0.01 * SQRT_2;
        let first = polar(kk / (th.cos() + th.sin()), th);
        let gap_at = ah + step / 2.0;
        let den = gap_at.cos() + gap_at.sin();
        let head = if den > 1e-9 && kk / den <= root_h { polar(kk / den, gap_at) } else { polar(root_h, FRAC_PI_4 + (kk / (root_h * SQRT_2)).min(1.0).acos()) };
        roofs.push((ah, at_root, vec![o, first, head]));
    }
    // Under each drip tooth: the gap filled to its 45° face, and the tube cut to the same face the
    // sliding fit out, round at its roots where that passes them. Where the hub's tooth over it
    // loses all its lower flank to its roof, the tooth takes a 45° face on top as well, down to its
    // roots at the hub's tooth, and that hub's tooth is filled down to it the fit out: the tooth
    // carries both ways on 45° faces.
    let mut bevels = Vec::new();
    let mut hub_fill = Vec::new();
    let mut topped = Vec::new();
    let out_h = root_h + 0.5;
    // Where a drip tooth's 45° face x − y = c leaves its flank: a little past the flank's farthest
    // leaning point; if the whole flank leans, on the tip's round a little past its corner, which is
    // trimmed to the face (a face ended at the corner, or past the round, leaves a sliver or a lip).
    let face_at = |a: f64, rho: f64| -> f64 {
        if rho >= r - 1e-9 {
            shaft_flank(a, r) + SPLINE_MARGIN
        } else {
            shaft_flank(a, rho) - SPLINE_MARGIN
        }
    };
    // The face's c, clear of the roots it passes: a face that grazes them leaves slivers. It is
    // moved out from them, or in where its tooth's corner is trimmed to it.
    let face_c = |a: f64, rho: f64| -> f64 {
        let th = face_at(a, rho);
        let p = polar(rho, th);
        let graze = root_s * SQRT_2 * (below(a).max(-FRAC_PI_4).min(th) + FRAC_PI_4).cos();
        let c = (p[0] - p[1]).min(c_bed);
        if (c - graze).abs() >= SPLINE_CLEAR {
            c
        } else if rho >= r - 1e-9 {
            graze - SPLINE_CLEAR
        } else {
            graze + SPLINE_CLEAR
        }
    };
    for &(a, rho) in &drips {
        let th = face_at(a, rho);
        let prev = below(a);
        let c = face_c(a, rho);
        // Where it leaves the flank, or the round if it is moved out past that.
        let q = on_ray(c, th);
        let q = if q[0].hypot(q[1]) > r { on_ray(c, -FRAC_PI_4 + (c / (r * SQRT_2)).min(1.0).acos()) } else { q };
        let drip = vec![o, down_to(c, prev), q, polar(r, a)];
        fill.push(mirror(&drip));
        fill.push(drip);
        if rho >= r - 1e-9 {
            // The tip's corner past the face, cut away: across the face from inside the tooth to
            // past the round.
            let on_face = |rho: f64| on_ray(c, -FRAC_PI_4 + (c / (rho * SQRT_2)).min(1.0).acos());
            let (from, to) = (on_face(r - 0.3), on_face(r + 0.3));
            let trim = vec![from, [to[0] + 0.3 * FRAC_1_SQRT_2, to[1] - 0.3 * FRAC_1_SQRT_2], to];
            bevels.push(mirror(&trim));
            bevels.push(trim);
        }
        let c_off = c + gap * SQRT_2;
        let start = down_to(c_off, prev);
        let mut face = vec![o];
        if start[0].hypot(start[1]) > root_h + 1e-9 {
            let x = -FRAC_PI_4 - (c_off / (root_h * SQRT_2)).min(1.0).acos();
            face.extend(arc_outside(root_h, prev, x.max(prev + 1e-6)));
        } else {
            face.push(start);
        }
        let ah = a + step / 2.0;
        if roofs.iter().any(|(h, at_root, _)| *at_root && (h - ah).abs() < 1e-6) {
            topped.push(ah);
            held.push(ah);
            // The top face: x + y = ct through the shaft's roots at the hub's tooth, or if that is
            // past 45°, just clear of them (a face that touched them would leave a sliver); the
            // hub's the fit out.
            let ct = if ah < FRAC_PI_4 { root_s * (ah.cos() + ah.sin()) } else { (root_s + SPLINE_CLEAR) * SQRT_2 };
            let ct_off = ct + gap * SQRT_2;
            let on_top = |k: f64, a: f64| polar(k / (a.cos() + a.sin()), a);
            let apex = |c: f64, k: f64| [(c + k) / 2.0, (k - c) / 2.0];
            let tip = apex(c, ct);
            let th_tip = tip[1].atan2(tip[0]);
            let far = r + 0.5;
            // Ended where the face meets the next tooth's 45° face under it, if that drips too, the
            // gap between them a V; else just over the roots, where the face leaves them. A cut
            // ended across the fill, or touching the roots, would leave a ledge or a sliver.
            let bevel = match drips.iter().find(|d| (d.0 - a - step).abs() < 1e-6) {
                Some(&(a2, rho2)) => {
                    let c2 = face_c(a2, rho2);
                    vec![tip, apex(c2, ct), on_ray(c2, -FRAC_PI_4 + (c2 / (far * SQRT_2)).min(1.0).acos()), polar(far, th_tip)]
                }
                None => {
                    let off_roots = if ah < FRAC_PI_4 { FRAC_PI_4 - (ct / ((root_s + SPLINE_CLEAR) * SQRT_2)).min(1.0).acos() } else { ah };
                    // On round over the roots past the tooth's upper flank and its fillet: ended
                    // short of them, the cut would leave a sliver of the flank standing over the
                    // top face, a hair from the hub's filled tooth.
                    let past = a + tooth_half(s, root_s) + SPLINE_FILLET / root_s + SPLINE_MARGIN;
                    let mut b = vec![tip, on_top(ct, off_roots)];
                    if past > off_roots {
                        b.extend(arc_outside(root_s + SPLINE_CLEAR, off_roots, past).into_iter().skip(1));
                        b.push(polar(far, past));
                    } else {
                        b.push(polar(far, ah));
                    }
                    b.push(polar(far, th_tip));
                    b
                }
            };
            bevels.push(mirror(&bevel));
            bevels.push(bevel);
            // The hub's tooth's upper flank where it meets the top face, the face's end.
            let upper = |rho: f64| ah + PI / z - tooth_half(s, rho) - play;
            let sum = |rho: f64| {
                let u = polar(rho, upper(rho));
                u[0] + u[1] - ct_off
            };
            let meet = if sum(tip_h) >= 0.0 { tip_h } else if sum(root_h) <= 0.0 { root_h } else { crossing(sum, tip_h, root_h) };
            let end = on_top(ct_off, upper(meet));
            let corner = apex(c_off, ct_off);
            face.push(corner);
            face.push(end);
            // The hub filled down to the top face, from where it leaves the bore's roots (or the
            // drip face does, under a corner inside them).
            let mut hub = if corner[0].hypot(corner[1]) >= root_h {
                vec![polar(root_h, FRAC_PI_4 - (ct_off / (root_h * SQRT_2)).min(1.0).acos())]
            } else {
                vec![polar(root_h, -FRAC_PI_4 + (c_off / (root_h * SQRT_2)).min(1.0).acos()), corner]
            };
            let from = hub[0][1].atan2(hub[0][0]);
            hub.extend([on_top(ct_off, ah), polar(out_h, ah), polar(out_h, from)]);
            hub_fill.push(mirror(&hub));
            hub_fill.push(hub);
        } else {
            // Ended at the flank by a 45° face, which its trimmed tooth's sliver leans at, past the
            // shaft's face's end by the fit at least.
            let out = on_ray(c_off, th);
            let reach = (q[0] + q[1]) + (gap + SPLINE_CLEAR) * SQRT_2;
            let out = if out[0] + out[1] < reach { [(c_off + reach) / 2.0, (reach - c_off) / 2.0] } else { out };
            let back = 2.0 * gap + 0.1;
            face.push(out);
            face.push([out[0] - back * FRAC_1_SQRT_2, out[1] + back * FRAC_1_SQRT_2]);
        }
        relief.push(mirror(&face));
        relief.push(face);
    }
    for (ah, _, roof) in roofs {
        if !topped.iter().any(|t| (t - ah).abs() < 1e-6) {
            relief.push(mirror(&roof));
            relief.push(roof);
        }
    }
    let big = r + 1.0;
    let cut = if chamfered {
        vec![[-big, -big], [big, -big], [big, big - c_bed], [xb, bed], [-xb, bed], [-big, big - c_bed]]
    } else {
        vec![[-big, -big], [big, -big], [big, bed], [-big, bed]]
    };
    SplinePrint { fill: star_union(&fill, 0.5 * root_s), cut, bevels, relief: star_union(&relief, 0.5 * tip_h), hub_fill, carrying: 0, carrying_at: [Vec::new(), Vec::new()], kept: 0, kept_at: [Vec::new(), Vec::new()] }
}

/// The outline of the union of `regions`, each a polygon the origin sees the whole of, as one
/// polygon round the origin, counter-clockwise: at each angle as far out as the farthest region
/// reaches, and at least `floor`. Its seam is straight up, where no region reaches past `floor`.
fn star_union(regions: &[Vec<P>], floor: f64) -> Vec<P> {
    let tau = 2.0 * PI;
    // Angles from straight up, counter-clockwise, in [0, 2π).
    let t = |p: P| (p[1].atan2(p[0]) - FRAC_PI_2).rem_euclid(tau);
    let cross = |a: P, b: P| a[0] * b[1] - a[1] * b[0];
    // Each edge that does not run through the origin: its span of angles and its line.
    let mut edges: Vec<(f64, f64, P, P)> = Vec::new();
    for poly in regions {
        for k in 0..poly.len() {
            let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
            if cross(a, b).abs() < 1e-12 {
                continue;
            }
            let (a, b) = if cross(a, b) > 0.0 { (a, b) } else { (b, a) };
            let (ta, tb) = (t(a), t(b));
            let tb = if tb < ta { tb + tau } else { tb };
            edges.push((ta, tb, a, b));
        }
    }
    let reach = |e: &(f64, f64, P, P), th: f64| -> f64 {
        let u = [(th + FRAC_PI_2).cos(), (th + FRAC_PI_2).sin()];
        let d = [e.3[0] - e.2[0], e.3[1] - e.2[1]];
        cross(e.2, d) / cross(u, d)
    };
    let covers = |e: &(f64, f64, P, P), th: f64| (th >= e.0 - 1e-12 && th <= e.1 + 1e-12) || (th + tau >= e.0 - 1e-12 && th + tau <= e.1 + 1e-12);
    let mut cuts = vec![0.0, tau];
    for e in &edges {
        cuts.extend([e.0.rem_euclid(tau), e.1.rem_euclid(tau)]);
    }
    for (i, e) in edges.iter().enumerate() {
        for f in &edges[i + 1..] {
            let (d, g) = ([e.3[0] - e.2[0], e.3[1] - e.2[1]], [f.3[0] - f.2[0], f.3[1] - f.2[1]]);
            let den = cross(d, g);
            if den.abs() < 1e-12 {
                continue;
            }
            let s = cross([f.2[0] - e.2[0], f.2[1] - e.2[1]], g) / den;
            let x = [e.2[0] + s * d[0], e.2[1] + s * d[1]];
            if x[0].hypot(x[1]) > 1e-9 {
                let th = t(x);
                if covers(e, th) && covers(f, th) {
                    cuts.push(th);
                }
            }
        }
        // Where it crosses the floor.
        let d = [e.3[0] - e.2[0], e.3[1] - e.2[1]];
        let (aa, bb, cc) = (d[0] * d[0] + d[1] * d[1], 2.0 * (e.2[0] * d[0] + e.2[1] * d[1]), e.2[0] * e.2[0] + e.2[1] * e.2[1] - floor * floor);
        let disc = bb * bb - 4.0 * aa * cc;
        if disc >= 0.0 {
            for s in [(-bb - disc.sqrt()) / (2.0 * aa), (-bb + disc.sqrt()) / (2.0 * aa)] {
                if (0.0..=1.0).contains(&s) {
                    cuts.push(t([e.2[0] + s * d[0], e.2[1] + s * d[1]]));
                }
            }
        }
    }
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    // The farthest reach over each span between cuts: an edge, or the floor.
    let active: Vec<Option<usize>> = cuts
        .windows(2)
        .map(|w| {
            let mid = (w[0] + w[1]) / 2.0;
            let mut best: (f64, Option<usize>) = (floor, None);
            for (i, e) in edges.iter().enumerate() {
                if covers(e, mid) {
                    let r = reach(e, mid);
                    if r > best.0 + 1e-12 {
                        best = (r, Some(i));
                    }
                }
            }
            best.1
        })
        .collect();
    let at = |k: Option<usize>, th: f64| match k {
        Some(i) => reach(&edges[i], th),
        None => floor,
    };
    let point = |r: f64, th: f64| polar(r, th + FRAC_PI_2);
    let mut out: Vec<P> = Vec::new();
    let n = active.len();
    for i in 0..n {
        let th = cuts[i];
        let before = at(active[(i + n - 1) % n], th);
        let after = at(active[i], th);
        out.push(point(before, th));
        if (after - before).abs() > 1e-9 {
            out.push(point(after, th));
        }
    }
    // Drop repeats and points in line with their neighbours.
    let mut pts: Vec<P> = Vec::new();
    for p in out {
        if pts.last().is_none_or(|q: &P| (q[0] - p[0]).hypot(q[1] - p[1]) > 1e-7) {
            pts.push(p);
        }
    }
    while pts.len() > 3 && (pts[0][0] - pts[pts.len() - 1][0]).hypot(pts[0][1] - pts[pts.len() - 1][1]) <= 1e-7 {
        pts.pop();
    }
    let mut k = 0;
    while pts.len() > 3 && k < pts.len() {
        let n = pts.len();
        let (a, b, c) = (pts[(k + n - 1) % n], pts[k], pts[(k + 1) % n]);
        if cross([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]).abs() < 1e-9 {
            pts.remove(k);
        } else {
            k += 1;
        }
    }
    pts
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
                "roof": "the hub's teeth within 45° of the top are cut away under a 45° roof, which prints without supports; the master tooth's gap is under it, so the shaft still goes in one way; its sides take the slip shaft's 45° faces the sliding fit out",
                "bridge_mm": round(spline_bridge(spline_top(&s, ctx.printer.hole_comp), ctx.printer.bridge)),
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
        if let Some(sec) = first_spline(&plan) {
            let sp = spline_shape(&s, &sec, &plan, ctx);
            v["printed"] = json!(if plan.tele.is_some() {
                "the teeth's flanks that would lean past the printer's overhang are filled or cut to 45° faces, so it prints lying on its flat; the slip tube's bore takes the same faces"
            } else {
                "what would lean past the printer's overhang is cut away, never added to: the side teeth's lower flanks under 45° faces (a tooth whole where less than two lines would be left), low gaps' roots under 45° roofs, low teeth's tops across 45° faces; so it prints lying on its flat and still goes into a hub cut with the Shaft Spline"
            });
            if plan.tele.is_some() {
                v["carrying_teeth"] = json!(sp.carrying);
                v["carrying_note"] = json!(format!("of the {} teeth within 30° of the layers, {} still carry each way: their flank keeps its mate the sliding fit away over half its height or more", spline_band(&s), sp.carrying));
            } else {
                let total = s.teeth - 1;
                v["carrying_teeth"] = json!(sp.kept);
                v["of_teeth"] = json!(total);
                v["carrying_in_layers"] = json!(sp.carrying);
                v["carrying_note"] = json!(format!(
                    "of its {total} teeth (the wide master tooth one), {} carry each way in a Shaft Spline hub: their flank keeps the hub's the sliding fit away over half its height or more. The rest lose a flank or more to the cuts that let it print on its flat. Of the {} within 30° of the layers, which alone carry along them, {}",
                    sp.kept,
                    spline_band(&s),
                    sp.carrying
                ));
            }
        }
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
            // Reshaped to print lying on its flat (#82): its gaps under its sides and round its
            // bottom filled, then the flat and the tips past its chamfers cut.
            let sp = spline_shape(&spec, &seg.section, plan, ctx);
            if !sp.fill.is_empty() {
                extrude(run, name, &format!("spline fill {}", k + 1), Plane::Across(seg.from), &[polygon(&sp.fill)], seg.length, Op::Join, json!({}))?;
            }
            extrude(run, name, &format!("spline flat {}", k + 1), Plane::Across(seg.from), &[polygon(&sp.cut)], seg.length, Op::Cut, json!({}))?;
            if !sp.bevels.is_empty() {
                let bevels: Vec<Piece> = sp.bevels.iter().map(|b| polygon(b)).collect();
                extrude(run, name, &format!("spline bevels {}", k + 1), Plane::Across(seg.from), &bevels, seg.length, Op::Cut, json!({}))?;
            }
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
        // On a spline with an even count, a gap stands over the bed's middle: the face is a tooth's
        // beside it.
        let on_spline = plan.segments.iter().any(|g| g.section.profile == Profile::Spline && z >= g.from - 1e-9 && z <= g.from + g.length + 1e-9);
        let x = match plan.spline {
            Some(s) if on_spline && s.teeth % 2 == 0 => round(-plan.bed * (PI / f64::from(s.teeth)).tan()),
            _ => 0.0,
        };
        run.print_face([x, round(plan.bed), z])?;
        let mut g = ctx.grain("lying on a flat along it").up(grain::Y).load(grain::twist("the shaft", grain::Z));
        let profiles: Vec<Profile> = plan.segments.iter().map(|s| s.section.profile).collect();
        if profiles.contains(&Profile::Keyed) {
            g = g.load(grain::bend("the key", grain::Y));
        }
        if let (Some(spec), Some(s)) = (plan.spline, first_spline(plan)) {
            g = g.load(spline_teeth(engaged(plan), &spec, &s, plan, ctx));
        }
        if plan.ends.iter().any(|e| e.kind == End::CrossHole) {
            g = g.load(grain::hoop("the cross hole's pressed pin", grain::Y));
        }
        run.layers(g);
    }
    Ok(spline_reply)
}

/// The shaft's first splined section.
fn first_spline(plan: &Plan) -> Option<Section> {
    plan.segments.iter().map(|s| s.section).find(|s| s.profile == Profile::Spline)
}

/// A spline on section `s` of the shaft, reshaped to print lying on its flat, and its tube's bore.
fn spline_shape(spec: &Spline, s: &Section, plan: &Plan, ctx: &Ctx) -> SplinePrint {
    let pr = &ctx.printer;
    spline_print(spec, s.radius(), plan.bed, pr.fit_sliding, pr.hole_comp, spline_roof(spline_top(spec, pr.hole_comp), pr.bridge), plan.tele.is_some())
}

/// How far a slip shaft's teeth are engaged in its tube at full travel: the overlap left in, less
/// the tube's 0.5 mm lead-in at its mouth and the shaft's chamfer at its inner end.
fn engaged(plan: &Plan) -> Option<f64> {
    plan.tele.map(|t| round(t.overlap - 0.5 - plan.chamfer))
}

/// The spline's teeth on top and below, standing across the layers of a part lying along it: a
/// tooth's flank load shears it along a layer. The teeth within 30° of the layers lie in them; on
/// main's spline a third of the teeth, whose roots, about half the round, carry τ π d² L / 12 over
/// a length `L` engaged, against the shaft's own τ π d³ / 16 over the same root. Reshaped to print
/// (#82), `n` of them still carry each way: τ π d² L n / 4 z, sized when 4 n L / z d is 1 or more,
/// `engaged` the least length in its hub, known only in a telescoping pair (its overlap at full
/// travel).
fn spline_teeth(engaged: Option<f64>, spec: &Spline, s: &Section, plan: &Plan, ctx: &Ctx) -> Load {
    let load = grain::shear("the spline's teeth on top and below", grain::Y);
    let n = f64::from(spline_shape(spec, s, plan, ctx).carrying);
    match engaged {
        Some(l) if spline_rating(n, f64::from(spec.teeth), l, s.size) >= 1.0 - 1e-9 => {
            load.sized(format!("the {n} teeth lying within 30° of the layers that carry each way, over the {} mm engaged at full travel, carry the shaft's own torque", short(l)))
        }
        _ => load,
    }
}

/// What `n` of a spline's `z` teeth, engaged `l` along a shaft `d` across, carry against the
/// shaft's own torque.
pub(crate) fn spline_rating(n: f64, z: f64, l: f64, d: f64) -> f64 {
    4.0 * n * l / (z * d)
}

/// How many of a spline's teeth lie within 30° of the layers, on both sides.
fn spline_band(s: &Spline) -> usize {
    tooth_centres(s).iter().filter(|a| a.sin().abs() < 0.5 - 1e-9).count()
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
        // Its roof, and the faces the slip shaft's reshaped teeth take (#82).
        let sp = spline_shape(&s, &slip, plan, ctx);
        if !sp.hub_fill.is_empty() {
            let fills: Vec<Piece> = sp.hub_fill.iter().map(|f| polygon(f)).collect();
            extrude(run, name, "bore fill", Plane::Across(t.end), &fills, t.bore_depth, Op::Join, json!({}))?;
        }
        extrude(run, name, "bore roof", Plane::Across(t.end), &[polygon(&sp.relief)], t.bore_depth + 0.5, Op::Cut, json!({}))?;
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
    if let Some(s) = spline {
        g = g.load(spline_teeth(engaged(plan), &s, &slip, plan, ctx));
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

    /// The polygon's signed area, counter-clockwise positive.
    fn area(pts: &[P]) -> f64 {
        (0..pts.len()).map(|k| (pts[k], pts[(k + 1) % pts.len()])).map(|(a, b)| a[0] * b[1] - a[1] * b[0]).sum::<f64>() / 2.0
    }

    #[test]
    fn a_splines_reshaped_teeth_are_rated_on_those_that_still_carry() {
        let pr = Ctx::defaults().printer;
        // Scale, size, the teeth within 30° of the layers that still carry each way in a slip tube
        // (counted honestly: SplineSection::carrying), the overlap left at 0 makes and what those
        // teeth carry over it, engaged less the mouth and the chamfer, against the shaft's own
        // torque. Main counted a third of all the teeth over 1.5 × the size, 2.00 at every size;
        // where 1.5 × leaves them short the overlap grows (10 mm at 1/10: 15 to 24 mm), but for
        // five teeth, whose two in the band both lose their flanks (0).
        for (n, d, carrying, overlap, rating) in [
            (10.0, 6.0, 0, 9.0, 0.0),
            (10.0, 8.0, 2, 12.0, 1.551),
            (10.0, 10.0, 1, 24.0, 1.009),
            (10.0, 12.0, 2, 18.0, 1.002),
            (10.0, 16.0, 3, 24.0, 1.125),
            (10.0, 20.0, 4, 30.0, 1.2),
            (10.0, 30.0, 6, 45.0, 1.2),
            (16.0, 12.5, 2, 25.0, 1.003),
            (5.0, 20.0, 1, 46.5, 1.0),
        ] {
            let ctx = Ctx { scale: omicore::settings::Scale { n }, ..Ctx::defaults() };
            let v = json!({"kind": "telescoping", "profile": "spline", "size": d});
            let plan = plan(&Params::check(&entry(), &v).unwrap(), &ctx).unwrap();
            let (s, t) = (plan.spline.unwrap(), plan.tele.unwrap());
            let sp = spline_shape(&s, &plan.segments[0].section, &plan, &ctx);
            let got = spline_rating(f64::from(sp.carrying), f64::from(s.teeth), engaged(&plan).unwrap(), d);
            assert_eq!((sp.carrying, t.overlap), (carrying, overlap), "1/{n} {d}");
            assert!((got - rating).abs() < 5e-4, "1/{n} {d}: {got}");
            let r = d / 2.0;
            // The fill keeps inside the shaft's round, but under the flat, which is cut after it.
            assert!(sp.fill.iter().all(|q| q[0].hypot(q[1]) <= r + 1e-9 || q[1] < plan.bed), "{d}");
            // Each outline drawn counter-clockwise round the axis, as one region.
            assert!(area(&sp.fill) > 0.0 && area(&sp.relief) > 0.0, "{d}");
            for b in sp.bevels.iter().chain(&sp.hub_fill) {
                assert!(area(b).abs() > 1e-4, "{d}: {b:?}");
            }
            // The tube's bore's roof bridges no more than the printer does.
            assert!(spline_bridge(spline_top(&s, pr.hole_comp), pr.bridge) <= pr.bridge, "{d}");
        }
        // An overlap given is kept; a length given keeps what it has room for, with a warning,
        // where main's 1.5 × fitted.
        let typed = plan_of(json!({"kind": "telescoping", "profile": "spline", "size": 10, "overlap": 1.5})).unwrap();
        assert_eq!(typed.tele.unwrap().overlap, 15.0);
        let long = plan_of(json!({"kind": "telescoping", "profile": "spline", "size": 10, "length": 70})).unwrap();
        assert_eq!(long.tele.unwrap().overlap, 19.5);
        assert!(long.warnings.iter().any(|w| w.contains("keeps 19.5 mm in its tube") && w.contains("the 24")), "{:?}", long.warnings);
        assert!(plan_of(json!({"kind": "telescoping", "profile": "spline", "size": 10, "length": 65})).is_err());
        assert!(matches!(plan_of(json!({"kind": "telescoping", "profile": "spline", "size": 10, "overlap": 1.2})), Err(Failure::Input("overlap", _))));
        // A plain shaft states its count: of the 4 teeth in the band at 16 mm, 1 still carries each way.
        let plain = Spline::for_size(16.0, 1.0);
        let sp = spline_print(&plain, 8.0, -7.2, pr.fit_sliding, pr.hole_comp, spline_roof(spline_top(&plain, pr.hole_comp), pr.bridge), false);
        assert_eq!((spline_band(&plain), sp.carrying), (4, 1));
        // All round, against the Shaft Spline's hub: 6 of its 14 teeth each way.
        assert_eq!((plain.teeth - 1, sp.kept), (14, 6));
        assert!(sp.fill.is_empty() && sp.relief.is_empty() && sp.hub_fill.is_empty());
    }

    /// Points on the edge of what `f` holds, in the ring from `lo` to `hi` about the axis: a polar
    /// grid `h` apart, each change between neighbours narrowed down to a point on the edge.
    fn edge(f: &dyn Fn(P) -> bool, lo: f64, hi: f64, h: f64) -> Vec<P> {
        let rings = ((hi - lo) / h).ceil() as usize + 1;
        let around = (2.0 * PI * hi / h).ceil() as usize;
        let at = |i: usize, j: usize| polar(lo + i as f64 * h, 2.0 * PI * j as f64 / around as f64);
        let grid: Vec<Vec<bool>> = (0..rings).map(|i| (0..around).map(|j| f(at(i, j))).collect()).collect();
        let mut out = Vec::new();
        let mut narrow = |a: P, b: P, fa: bool| {
            let (mut p, mut q) = (a, b);
            for _ in 0..14 {
                let m = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0];
                if f(m) == fa {
                    p = m;
                } else {
                    q = m;
                }
            }
            out.push([(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0]);
        };
        for i in 0..rings {
            for j in 0..around {
                let here = grid[i][j];
                if here != grid[i][(j + 1) % around] {
                    narrow(at(i, j), at(i, (j + 1) % around), here);
                }
                if i + 1 < rings && here != grid[i + 1][j] {
                    narrow(at(i, j), at(i + 1, j), here);
                }
            }
        }
        out
    }

    /// The nearest of `pts` to each of `of`, binned in squares `cell` wide: its distance, and the
    /// point, if one is within `cell`.
    fn nearest(of: &[P], pts: &[P], cell: f64) -> Vec<Option<(f64, P)>> {
        let key = |p: P| ((p[0] / cell).floor() as i64, (p[1] / cell).floor() as i64);
        let mut bins: std::collections::HashMap<(i64, i64), Vec<P>> = std::collections::HashMap::new();
        for &p in pts {
            bins.entry(key(p)).or_default().push(p);
        }
        of.iter()
            .map(|&p| {
                let (kx, ky) = key(p);
                let mut best: Option<(f64, P)> = None;
                for dx in -1..=1 {
                    for dy in -1..=1 {
                        for &q in bins.get(&(kx + dx, ky + dy)).map(|v| v.as_slice()).unwrap_or(&[]) {
                            let d = (q[0] - p[0]).hypot(q[1] - p[1]);
                            if d <= cell && best.is_none_or(|b| d < b.0) {
                                best = Some((d, q));
                            }
                        }
                    }
                }
                best
            })
            .collect()
    }

    /// The way the edge through `p` runs, from the points of `pts` within `reach` of it: their
    /// principal axis, if they are spread along one.
    fn running(pts: &[P], p: P, reach: f64) -> Option<P> {
        let near: Vec<P> = pts.iter().copied().filter(|q| (q[0] - p[0]).hypot(q[1] - p[1]) <= reach).collect();
        if near.len() < 3 {
            return None;
        }
        let n = near.len() as f64;
        let (mx, my) = (near.iter().map(|q| q[0]).sum::<f64>() / n, near.iter().map(|q| q[1]).sum::<f64>() / n);
        let (sxx, syy, sxy) = near.iter().fold((0.0, 0.0, 0.0), |a, q| (a.0 + (q[0] - mx).powi(2), a.1 + (q[1] - my).powi(2), a.2 + (q[0] - mx) * (q[1] - my)));
        let th = 0.5 * (2.0 * sxy).atan2(sxx - syy);
        Some([th.cos(), th.sin()])
    }

    fn turned(p: P, a: f64) -> P {
        let (s, c) = a.sin_cos();
        [c * p[0] - s * p[1], s * p[0] + c * p[1]]
    }

    /// The splines the sizes and scales make: module 1 at 1/10 and larger sizes, 0.8 at 1/12 and
    /// smaller (12.5 mm there, where a reviewer found the least gap), 2 at 1/5.
    const SPLINES: [(f64, f64); 9] = [(6.0, 1.0), (8.0, 1.0), (10.0, 1.0), (12.0, 1.0), (12.5, 0.8), (16.0, 1.0), (20.0, 1.0), (30.0, 1.0), (20.0, 2.0)];

    #[test]
    fn a_splines_sections_go_together_one_way_the_fit_apart_and_carry_on_the_flanks_counted() {
        let pr = Ctx::defaults().printer;
        for (d, m) in SPLINES {
            let s = Spline::for_size(d, m);
            let r = d / 2.0;
            let bed = -0.9 * r;
            let roof = spline_roof(spline_top(&s, pr.hole_comp), pr.bridge);
            for pair in [true, false] {
                let w = format!("{d} mm, module {m}, {}", if pair { "slip shaft in its tube" } else { "plain shaft in a Shaft Spline hub" });
                let sp = spline_print(&s, r, bed, pr.fit_sliding, pr.hole_comp, roof, pair);
                let sec = SplineSection::new(&s, r, bed, pr.fit_sliding, pr.hole_comp, &sp);
                let (lo, hi) = (sec.root_s - 0.4, sec.root_h + 0.4);
                let shaft = edge(&|p| sec.shaft(p), lo, hi, 0.02);
                let wall = edge(&|p| sec.bore(p), lo, hi, 0.02);
                // In its bore, and at least the tip clearance from its walls all round (the flanks
                // keep the sliding fit's gap, more where they are cut back).
                let near = nearest(&shaft, &wall, 0.5);
                let least = near.iter().zip(&shaft).filter_map(|(n, p)| n.map(|n| (n.0, *p))).fold((f64::MAX, [0.0, 0.0]), |a, b| if b.0 < a.0 { b } else { a });
                assert!(shaft.iter().all(|&p| sec.bore(p)), "{w}: the shaft reaches into its bore's wall at {:?}", shaft.iter().find(|&&p| !sec.bore(p)));
                assert!(least.0 >= SPLINE_TIP - 0.005, "{w}: {:.3} mm from the wall at {:?}", least.0, least.1);
                // It goes in one way only: turned a pitch or more, it meets the wall.
                let step = 2.0 * PI / f64::from(s.teeth);
                let ways: Vec<u32> = (0..s.teeth).filter(|&k| shaft.iter().all(|&p| sec.bore(turned(p, f64::from(k) * step)))).collect();
                assert_eq!(ways, [0], "{w}");
                // The flanks counted keep their mate the gap away over half main's flank height or
                // more; those not counted do not.
                // A slip shaft's teeth within 30° of the layers; a plain shaft's all round, its
                // wide master tooth on top (a pitch either side of 90°) with them.
                let height = sec.r - sec.tip_h;
                let band = |a: &f64| a.sin().abs() < 0.5 - 1e-9;
                let teeth: Vec<f64> = if pair { sec.centres.iter().copied().filter(band).collect() } else { sec.centres.iter().copied().chain([FRAC_PI_2]).collect() };
                let window = |a: f64| if (a - FRAC_PI_2).abs() < 1e-9 { step } else { step / 2.0 };
                for (k, dir) in [1.0, -1.0].into_iter().enumerate() {
                    let counted_at = if pair { &sp.carrying_at[k] } else { &sp.kept_at[k] };
                    if !pair {
                        // The band's count is the same teeth's, within it.
                        let in_band: Vec<f64> = sp.kept_at[k].iter().copied().filter(band).collect();
                        assert_eq!(in_band, sp.carrying_at[k], "{w}");
                    }
                    let mut kept: Vec<(f64, Vec<f64>)> = teeth.iter().map(|&a| (a, Vec::new())).collect();
                    for (p, n) in shaft.iter().zip(&near) {
                        let Some((dist, q)) = *n else { continue };
                        let rho = p[0].hypot(p[1]);
                        let push = (q[0] - p[0]) * -p[1] * dir + (q[1] - p[1]) * p[0] * dir;
                        if (dist - sec.gap).abs() > SPLINE_GAP_TOLERANCE || push <= 0.0 || rho <= sec.root_s + 1e-6 {
                            continue;
                        }
                        // The wall there runs with the shaft's face, not round a corner of it.
                        let (Some(u), Some(v)) = (running(&shaft, *p, 0.05), running(&wall, q, 0.05)) else { continue };
                        if (u[0] * v[1] - u[1] * v[0]).abs() > (10f64).to_radians().sin() {
                            continue;
                        }
                        let th = p[1].atan2(p[0]);
                        if let Some(t) = kept.iter_mut().find(|t| ((th - t.0 + PI).rem_euclid(2.0 * PI) - PI).abs() < window(t.0)) {
                            t.1.push(rho);
                        }
                    }
                    for (a, mut radii) in kept {
                        radii.sort_by(f64::total_cmp);
                        let span: f64 = radii.windows(2).map(|w| w[1] - w[0]).filter(|g| *g <= 0.06).sum();
                        let counted = counted_at.iter().any(|&c| (c - a).abs() < 1e-9);
                        let wanted = SPLINE_SHARE * height;
                        assert!(if counted { span >= wanted - 0.05 } else { span <= wanted + 0.05 }, "{w}: the tooth at {:.1}° turned {dir}: {span:.2} mm kept, {wanted:.2} wanted, counted {counted}", a.to_degrees());
                    }
                }
                if !pair {
                    // Of its teeth all round, those that carry each way; of those within 30° of the
                    // layers, the band's: the side teeth lose a flank to the 45° faces under them,
                    // the whole tooth where less than two lines would be left (8 and 10 mm).
                    let want = [(6.0, 1, 4, 0), (8.0, 1, 6, 0), (10.0, 3, 8, 0), (12.0, 5, 10, 1), (12.5, 5, 14, 0), (16.0, 6, 14, 1), (20.0, 10, 18, 2), (30.0, 14, 28, 2)];
                    let want = if m == 2.0 { (20.0, 5, 8, 1) } else { *want.iter().find(|x| x.0 == d).unwrap() };
                    assert_eq!((sp.kept, s.teeth - 1, sp.carrying), (want.1, want.2, want.3), "{w}");
                    // Cut only: inside main's shaft.
                    for i in 0..=200 {
                        for j in 0..=200 {
                            let p = [-r + d * f64::from(i) / 200.0, -r + d * f64::from(j) / 200.0];
                            assert!(!sec.shaft(p) || sec.main_shaft(p), "{w}: {p:?} is not in main's shaft");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_slip_tubes_cross_pin_is_the_bought_one_main_sized() {
        // The tube grew round its spline bore's risen roof (#82); its cross pin is sized on the tube
        // main had, so the pin bought for it is the same: 7.5, 9 and 12.5 mm, not 8, 9.5 and 14.5.
        for (d, af_main, pin) in [(16.0, 21.0, 7.5), (20.0, 25.3, 9.0), (30.0, 36.2, 12.5)] {
            let p = plan_of(json!({"kind": "telescoping", "profile": "spline", "size": d, "end_a": "cross_hole"})).unwrap();
            let t = p.tele.unwrap();
            assert!((t.pin_af - af_main).abs() < 1e-9 && t.tube_af > t.pin_af, "{d}: {} {}", t.pin_af, t.tube_af);
            assert_eq!(p.pin, pin, "{d}");
        }
        // Below 12 mm the roof keeps to the major radius and the tube is main's.
        let t = plan_of(json!({"kind": "telescoping", "profile": "spline", "size": 10, "end_a": "cross_hole"})).unwrap().tele.unwrap();
        assert_eq!(t.pin_af, t.tube_af);
    }

    #[test]
    fn a_splined_bores_roof_rises_to_keep_its_bridge_within_the_printers() {
        // Up to the bridge the 45° sides reach at the major radius, the roof is as it was.
        let low = spline_roof(4.2, 5.0);
        assert!((low[2][1] - 4.2).abs() < 1e-12 && (2.0 * low[2][0] - 2.0 * 4.2 * (SQRT_2 - 1.0)).abs() < 1e-12);
        // Past it, the sides go on up until the bridge is 0.2 under the printer's.
        let high = spline_roof(8.2, 5.0);
        assert!((2.0 * high[2][0] - 4.8).abs() < 1e-12);
        assert!((high[2][1] - (8.2 + 8.2 * (SQRT_2 - 1.0) - 2.4)).abs() < 1e-12);
        // The sides stay at 45°.
        assert!(((high[2][1] - high[1][1]) - (high[1][0] - high[2][0])).abs() < 1e-12);
    }
}
