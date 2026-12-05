//! The `mold` entry (plan R3.3): a rigid mould printed in two, three or four pieces round a body
//! you pick, to cast resin or rubber in directly.
//!
//! The pieces part on a plane square to the pull, where the part is widest unless you say
//! otherwise. Each piece is a block of the mould's wall and flange less the cavity: the part, grown
//! by the material's shrinkage and the cavity clearance. Keys on the parting face line the pieces
//! up; a sprue with a pour cup, a runner to the lowest point and a vent at every high point let the
//! resin in and the air out; screws through the flange with nuts in traps, or clamps, hold them.
//!
//! Every piece prints with its parting face up: the bottom as it lies, the top turned over. A
//! cavity with no undercut along the pull is then a bowl, which prints without support, and every
//! hole, key and socket opens upwards but the screws' counterbores and nut traps, which open on the
//! bed and are carried over by bridge layers (omicore's hanging hole).

use super::{casting, custom_fields, form, mix_reply, note, opening, part_field, picked_body, pull_fields, read_body, readme, round, round2, short, Ctx, Fit, Opening};
use crate::geom::{air_traps, lowest_near, traps_under, Frame, P3};
use crate::materials::{self, Casting, Surface};
use omicore::hardware::{self, Head, Nut, NutEntry, Size};
use omicore::kit::{self, Tip, Void};
use omicore::mesh::{add, dot, scale, sub, High, Mesh};
use omicore::model::{Place, Run, V3};
use omicore::outline::{polygon, Piece as Shape, P};
use omicore::schema::{choice, flag, int, num, opt, Entry, Opt, Params, When};
use omicore::sketch::{Plane, Sketch};
use omicore::{Failure, Host};
use serde_json::{json, Value};
use std::f64::consts::{PI, SQRT_2};

const PIECES: [Opt; 3] = [
    opt("2", "Two halves").image("pictures/pieces-2.png").tip("A top and a bottom: the usual mold"),
    opt("3", "Three: the bottom in two").image("pictures/pieces-3.png").tip("The bottom half splits in two across the part, each side pulled sideways: for a part whose lower half catches"),
    opt("4", "Four: both halves in two").image("pictures/pieces-4.png").tip("Both halves split in two across the part: for parts that catch above and below"),
];

const KEYS: [Opt; 3] = [
    opt("cone", "Cones").image("pictures/key-cone.png").tip("45° cones on the bottom's parting face, sockets in the top: they print without support and seat themselves"),
    opt("hemisphere", "Hemispheres").image("pictures/key-hemisphere.png").tip("Half balls on the bottom's parting face, cups in the top"),
    opt("rim", "A rim round the cavity").image("pictures/key-rim.png").tip("A ridge all round the cavity, a groove in the top: it lines the halves up and seals the seam; two pieces only"),
];

const FILLS: [Opt; 2] = [
    opt("bottom", "From the bottom").image("pictures/fill-bottom.png").tip("The sprue runs down beside the cavity and a runner takes the resin to its lowest point: it rises and pushes the air out ahead of it"),
    opt("top", "From the top").image("pictures/fill-top.png").tip("The sprue drops straight into the cavity's highest point: a shorter mold, but pour slowly down the side of the cup"),
];

const VENTS: [Opt; 3] = [
    opt("auto", "At every high point").image("pictures/vents-auto.png").tip("A thin hole up from every place air would be trapped"),
    opt("highest", "At the highest point").image("pictures/vents-highest.png").tip("One vent, at the highest point: for a part with one top"),
    opt("none", "None").image("pictures/vents-none.png").tip("No vents: drill them where bubbles show"),
];

const CLAMPS: [Opt; 4] = [
    opt("m3", "M3 screws").image("pictures/clamp-screws.png").tip("Socket head screws through the flange, nuts in traps, every 40 mm or as you set"),
    opt("m4", "M4 screws").image("pictures/clamp-screws.png").tip("Larger screws for larger molds"),
    opt("clamps", "Spring clamps").image("pictures/clamp-clamps.png").tip("No holes: spring clamps or a vice across the parting line"),
    opt("none", "None").image("pictures/clamp-none.png").tip("No holes: tape or rubber bands"),
];

const LAYOUTS: [Opt; 3] = [
    opt("assembled", "Assembled round the part").tip("The pieces where they meet, round the part"),
    opt("open", "Opened").tip("The pieces drawn apart along the pull, the part between them"),
    opt("print", "Laid out to print").tip("Each piece parting face up beside the part, as it goes on the bed"),
];

pub fn entry() -> Entry {
    let not = |field: &'static str, values: &'static [&'static str]| When::NoneOf(field, values);
    let mut fields = vec![part_field("Part to cast", "Click the body to cast: an Omi part, a tire, or any solid. The mold is built round it where it is; the body itself does not change. Editing a mold, leave it empty to mold the same part again")
        .optional()
        .link(readme::MOLD)];
    fields.extend(pull_fields(true));
    fields.push(choice("pieces", "Pieces", "2", &PIECES).help("How many pieces the mold comes apart into: two halves, or a half split again across the part for a casting that would catch").link(readme::MOLD));
    fields.extend([
        num("wall", "Wall round the cavity (mm)", 6.0, 3.0, 20.0)
            .help("The least mold between the cavity and the outside, and below and above it, in mm. 6 is usual; the keys and screws sit in a flange outside it")
            .section("Mold")
            .link(readme::PRINTING),
        num("clearance", "Cavity clearance (mm)", 0.0, 0.0, 1.0)
            .help("How much bigger than the part the cavity is on every face, in mm: 0.3 to 0.4 for each coat of XTC-3D you brush on, so a sealed mold still casts the part's size. 0 for none"),
        choice("material", "Casting material", "vytaflex30", &super::casting_options(true, |_| true))
            .help("What you cast in the mold: it sets the shrinkage made up, the mass to mix, the release and the warnings")
            .link(readme::MATERIALS),
    ]);
    fields.extend(custom_fields());
    fields.extend([
        flag("compensate", "Make up the shrinkage", true)
            .help("Grow the cavity by 1 / (1 − s), s the material's shrinkage, so the casting comes out the part's size: 1 % for Smooth-Cast 300. Rubbers and silicones shrink too little to matter")
            .link(readme::SHRINK),
        choice("key", "Keys", "cone", &KEYS).help("What lines the pieces up: bumps on the bottom's parting face that seat in the top's").section("Keys").link(readme::KEYS),
        int("keys", "Keys", 4, 3, 8).help("How many keys round the cavity, 3 to 8. They are spaced unevenly, so the pieces go together one way only").when(not("key", &["rim"])),
        num("key_size", "Key size (mm)", 6.0, 3.0, 12.0).help("The keys' diameter at the parting face, in mm, or the rim's width twice over: 6 is usual"),
        num("key_clearance", "Key clearance (mm, 0 = the printer's snug fit)", 0.0, 0.0, 0.5)
            .help("How much bigger than a key its socket is, on the diameter, in mm, on top of the printer's hole compensation. 0 takes the printer profile's snug fit (0.15)"),
        choice("fill", "Fill", "bottom", &FILLS).help("Where the resin goes in: from the bottom, through a runner to the cavity's lowest point, or straight in at the top").section("Pouring").link(readme::POUR),
        num("sprue", "Sprue Ø (mm)", 10.0, 6.0, 20.0).help("The pour channel's diameter, in mm: 10 for urethanes; thick silicones want more"),
        num("sprue_length", "Sprue length (mm)", 40.0, 30.0, 50.0)
            .help("How high the pour cup stands over the cavity's lowest point, in mm: the head of resin that pushes it into every corner. The mold is made at least this tall")
            .when(not("fill", &["top"])),
        flag("funnel", "Pour cup", true).help("A cone at the top of the sprue to pour into; its sides lean no more than the printer's overhang limit, so it prints on the bed"),
        choice("vents", "Vents", "auto", &VENTS).help("Thin holes that let the air out as the resin rises: the cavity is full when resin shows in every one").link(readme::POUR),
        num("vent_d", "Vent Ø (mm)", 1.5, 1.0, 3.0).help("The vents' diameter, in mm: 1.5 for urethanes, more for thick silicones").when(not("vents", &["none"])),
        choice("clamp", "Clamping", "m3", &CLAMPS).help("What holds the pieces together while the resin cures").section("Clamping").link(readme::CLAMP),
        num("spacing", "Screw spacing (mm)", 40.0, 20.0, 80.0).help("The most distance between neighbouring screws round the flange, in mm: 40 is usual, less for thin urethanes that leak").when(not("clamp", &["clamps", "none"])),
        flag("pry", "Pry slots", true).help("Notches across the parting line at the ends, for a screwdriver to open the cured mold"),
        choice("layout", "Placement", "assembled", &LAYOUTS).help("Where the pieces go: round the part as they cast, opened apart, or laid out as they print").section("Placement").link(readme::PRINTING),
    ]);
    form("mold", "Two-part mold", "Mold", false, fields)
}

/// The keys' kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Cone,
    Hemisphere,
    Rim,
}

/// The pieces' clamping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clamp {
    Screws(Size),
    Clamps,
    None,
}

/// The inputs, read and checked, before anything is asked of the design.
#[derive(Clone, Debug)]
pub struct Asked {
    pub pieces: u32,
    pub wall: f64,
    pub clearance: f64,
    pub material: Casting,
    pub compensate: bool,
    pub key: Key,
    pub keys: u32,
    pub key_size: f64,
    pub key_clearance: f64,
    pub bottom_fill: bool,
    pub sprue: f64,
    pub sprue_length: f64,
    pub funnel: bool,
    pub vents: &'static str,
    pub vent_d: f64,
    pub clamp: Clamp,
    pub spacing: f64,
    pub pry: bool,
    pub layout: &'static str,
}

pub fn ask(p: &Params) -> Result<Asked, Failure> {
    let pieces: u32 = p.choice("pieces").parse().unwrap_or(2);
    let key = match p.choice("key") {
        "hemisphere" => Key::Hemisphere,
        "rim" => Key::Rim,
        _ => Key::Cone,
    };
    if key == Key::Rim && pieces > 2 {
        return Err(Failure::Input("key", "a rim runs round the whole cavity, so it goes with two pieces: pick cones or hemispheres for three or four".into()));
    }
    let clamp = match p.choice("clamp") {
        "m3" => Clamp::Screws(Size::M3),
        "m4" => Clamp::Screws(Size::M4),
        "clamps" => Clamp::Clamps,
        _ => Clamp::None,
    };
    let vents = match p.choice("vents") {
        "highest" => "highest",
        "none" => "none",
        _ => "auto",
    };
    let layout = match p.choice("layout") {
        "open" => "open",
        "print" => "print",
        _ => "assembled",
    };
    Ok(Asked {
        pieces,
        wall: p.num("wall"),
        clearance: p.num("clearance"),
        material: casting(p, "material")?,
        compensate: p.flag("compensate"),
        key,
        keys: p.int("keys"),
        key_size: p.num("key_size"),
        key_clearance: p.num("key_clearance"),
        bottom_fill: p.choice("fill") != "top",
        sprue: p.num("sprue"),
        sprue_length: p.num("sprue_length"),
        funnel: p.flag("funnel"),
        vents,
        vent_d: p.num("vent_d"),
        clamp,
        spacing: p.num("spacing"),
        pry: p.flag("pry"),
        layout,
    })
}

/// Which half of the mould a piece is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Half {
    Top,
    Bottom,
}

/// Which side of the split across the part a piece is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Whole,
    Left,
    Right,
}

/// One piece of the mould: its half, its side, its name's stem, and the block it is cut from in
/// the mould's frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub half: Half,
    pub side: Side,
    pub stem: String,
    pub u: (f64, f64),
    pub v: (f64, f64),
    pub w: (f64, f64),
}

impl Block {
    /// Whether (u, v) lies on this piece's side of the split.
    pub fn holds(&self, at: [f64; 2]) -> bool {
        at[0] >= self.u.0 - 1e-9 && at[0] <= self.u.1 + 1e-9
    }

    /// Whether a circle about (u, v) of radius `r` reaches into this piece: a hole across the split
    /// is cut in both pieces it crosses.
    pub fn reaches(&self, at: [f64; 2], r: f64) -> bool {
        at[0] + r > self.u.0 + 1e-9 && at[0] - r < self.u.1 - 1e-9
    }

    /// The face it prints on: the bottom's bottom, the top's top.
    pub fn bed(&self) -> f64 {
        match self.half {
            Half::Bottom => self.w.0,
            Half::Top => self.w.1,
        }
    }
}

/// The screws that clamp the pieces, and the holes printed for them.
#[derive(Clone, Debug, PartialEq)]
pub struct Screws {
    pub size: Size,
    /// The clearance hole as drawn: d + the hole compensation + the profile's loose fit.
    pub hole: f64,
    /// Where each goes, (u, v).
    pub sites: Vec<[f64; 2]>,
    /// The counterbore the head sits in, from the top's top down to its floor (as drawn, its
    /// floor's height), when the top is tall enough for one.
    pub head: Option<(f64, f64)>,
    /// The nut's pocket, a hexagon across flats as drawn, from the bottom's bottom up to its
    /// ceiling's height, when the bottom is tall enough for one.
    pub nut: Option<(f64, f64)>,
    /// The screw's length, a stock one.
    pub length: f64,
}

/// The runner that takes the resin from the sprue's foot to the cavity's lowest point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Runner {
    pub from: [f64; 2],
    pub to: [f64; 2],
    /// Its floor: the lowest point's height.
    pub floor: f64,
    pub d: f64,
}

impl Runner {
    pub fn dir(&self) -> [f64; 2] {
        let (du, dv) = (self.to[0] - self.from[0], self.to[1] - self.from[1]);
        let n = du.hypot(dv).max(1e-9);
        [du / n, dv / n]
    }

    pub fn length(&self) -> f64 {
        (self.to[0] - self.from[0]).hypot(self.to[1] - self.from[1])
    }

    /// The top of its teardrop.
    pub fn top(&self) -> f64 {
        self.floor + self.d / 2.0 * (1.0 + SQRT_2)
    }
}

/// The mould worked out: every size and place, in its frame, before anything is built.
#[derive(Clone, Debug)]
pub struct Plan {
    pub frame: Frame,
    /// The cavity's scale (for the shrinkage), about `centre`.
    pub scale: f64,
    pub centre: V3,
    /// The cavity's box in the frame, with the clearance.
    pub lo: P3,
    pub hi: P3,
    /// The parting's height, and the undercut each half leaves there, mm².
    pub h: f64,
    pub undercut: (f64, f64),
    pub wall: f64,
    /// The flange outside the wall, which carries the keys and screws.
    pub band: f64,
    pub bottom: f64,
    pub top: f64,
    /// Where the pieces split across the part (u), for three or four.
    pub split: Option<f64>,
    pub pieces: Vec<Block>,
    pub key: Key,
    /// The keys' places on the parting face, (u, v); the rim's offset from the cavity's box.
    pub keys: Vec<[f64; 2]>,
    pub rim: Option<(f64, f64)>,
    /// A key's base radius, its height, and its socket's gap all round (on the radius).
    pub key_r: f64,
    pub key_h: f64,
    pub key_gap: f64,
    /// The keys on the split faces, (v, w) and the base radius of each.
    pub side_keys: Vec<[f64; 3]>,
    pub sprue: [f64; 2],
    pub sprue_d: f64,
    /// Where a top fill's sprue, dropping from the top, ends: [`OPEN_INTO`] into the cavity's
    /// highest point (w). None for a bottom fill's, which runs down beside the cavity.
    pub sprue_into: Option<f64>,
    /// The pour cup: its centre, its radius at the top and its depth.
    pub funnel: Option<([f64; 2], f64, f64)>,
    pub runner: Option<Runner>,
    /// The vents: each one's (u, v), and where it ends, dropping from the top: [`OPEN_INTO`] into
    /// the high point it lets out (w).
    pub vents: Vec<[f64; 3]>,
    pub vent_d: f64,
    /// The high points the vents (or a top sprue) let out, those at the parting, which vent
    /// through the seam, and those under it, closed in the bottom piece, which need a vent drilled.
    pub traps: Vec<High>,
    pub seam_traps: usize,
    pub closed_traps: Vec<High>,
    pub screws: Option<Screws>,
    /// The pry slots' middles on the end faces, (u, v), and which way is out (−1 or 1 along u).
    pub pry: Vec<([f64; 2], f64)>,
    pub warnings: Vec<String>,
}

/// Stock lengths of metric socket head screws, mm.
const SCREW_LENGTHS: [f64; 15] = [6.0, 8.0, 10.0, 12.0, 14.0, 16.0, 20.0, 25.0, 30.0, 35.0, 40.0, 45.0, 50.0, 55.0, 60.0];

/// A pry slot: across the parting line, this wide and deep, this tall on each side.
pub const PRY: (f64, f64, f64) = (10.0, 2.0, 1.5);

/// The least plastic round a hole, a key or a pocket, mm: four lines of a 0.42 mm line.
const MEAT: f64 = 1.7;

/// How far a sprue or a vent dropping from the top reaches into the cavity past the high point it
/// opens on, mm: enough to cut cleanly into it, and only a thin flash beside a fin or a peak
/// narrower than itself, where a cut down to the parting would leave a column of casting.
pub const OPEN_INTO: f64 = 0.5;

/// Works the mould out from the cavity's mesh (the part, grown by the shrinkage) and where it opens.
pub fn plan(a: &Asked, cavity: &Mesh, op: &Opening, ctx: &Ctx, scale_by: f64, centre: V3) -> Result<Plan, Failure> {
    let f = op.frame;
    let pr = &ctx.printer;
    let (lo, hi) = f.bounds(cavity).ok_or_else(|| Failure::Input("part", "has no mesh".into()))?;
    let c = a.clearance;
    let (lo, hi) = ([lo[0] - c, lo[1] - c, lo[2] - c], [hi[0] + c, hi[1] + c, hi[2] + c]);
    let h = op.parting.h;
    let m = a.wall;
    let mut warnings = Vec::new();
    // The keys: a cone's base and height (its top 0.3 of the base), a hemisphere's radius, a rim.
    let fit = if a.key_clearance > 0.0 { pr.hole_comp + a.key_clearance } else { ctx.fit(Fit::Snug) };
    let key_gap = fit / 2.0;
    let key_r = a.key_size / 2.0;
    let key_h = match a.key {
        Key::Cone => 0.7 * key_r,
        Key::Hemisphere => key_r,
        // A rim as tall as a third of its width: its 45° sides leave a flat top.
        Key::Rim => 0.35 * key_r.min(m - 2.0 * MEAT).max(1.6),
    };
    // The screws: a clearance hole of the loose fit, a socket head's counterbore, a nut's pocket.
    let screw = match a.clamp {
        Clamp::Screws(size) => Some(size),
        _ => None,
    };
    let bolt_site = screw.map_or(0.0, |size| {
        let cb = hardware::compensated(hardware::counterbore(size, Head::Iso4762).map_or(0.0, |c| c.diameter), pr.hole_comp);
        let nut = hardware::compensated(hardware::nut_pocket(size, Nut::Iso4032, NutEntry::Face, pr.layer).map_or(0.0, |n| n.across_corners), pr.hole_comp);
        cb.max(nut)
    });
    let key_site = match a.key {
        Key::Rim => 0.0,
        _ => 2.0 * (key_r + key_gap),
    };
    // The flange: room for the widest of them with plastic either side.
    let mut band = (key_site.max(bolt_site) + 2.0 * MEAT).max(8.0);
    // A bottom sprue stands between the cavity and the flange's middle.
    if a.bottom_fill && m + band < a.sprue + 2.0 * MEAT {
        band = a.sprue + 2.0 * MEAT - m;
    }
    let band = (band * 2.0).ceil() / 2.0;
    let (u0, u1) = (lo[0] - m - band, hi[0] + m + band);
    let (v0, v1) = (lo[1] - m - band, hi[1] + m + band);
    let bottom = lo[2] - m;
    let mut top = hi[2] + m;
    if a.bottom_fill {
        top = top.max(lo[2] + a.sprue_length);
    }
    let (bottom, top) = (round(bottom), round(top));
    if h - bottom < 2.0 || top - h < 2.0 {
        return Err(Failure::Input("parting", "leaves a piece too thin: move the parting into the part".into()));
    }
    // The pieces.
    let split = (a.pieces > 2).then(|| round((lo[0] + hi[0]) / 2.0));
    let name = |half: Half, side: Side| {
        let h = if half == Half::Top { "top" } else { "bottom" };
        match side {
            Side::Whole => h.to_string(),
            Side::Left => format!("{h} left"),
            Side::Right => format!("{h} right"),
        }
    };
    let mut pieces = Vec::new();
    for half in [Half::Top, Half::Bottom] {
        let w = if half == Half::Top { (h, top) } else { (bottom, h) };
        let splits = matches!((a.pieces, half), (4, _) | (3, Half::Bottom));
        if let (true, Some(s)) = (splits, split) {
            pieces.push(Block { half, side: Side::Left, stem: name(half, Side::Left), u: (u0, s), v: (v0, v1), w });
            pieces.push(Block { half, side: Side::Right, stem: name(half, Side::Right), u: (s, u1), v: (v0, v1), w });
        } else {
            pieces.push(Block { half, side: Side::Whole, stem: name(half, Side::Whole), u: (u0, u1), v: (v0, v1), w });
        }
    }
    // The flange's middle, round which the keys and screws go: a rectangle, walked from its
    // front-left corner along u.
    let (ua, ub, va, vb) = (lo[0] - m - band / 2.0, hi[0] + m + band / 2.0, lo[1] - m - band / 2.0, hi[1] + m + band / 2.0);
    let (ea, eb) = (ub - ua, vb - va);
    let perimeter = 2.0 * (ea + eb);
    let at = |s: f64| -> [f64; 2] {
        let s = s.rem_euclid(perimeter);
        if s < ea {
            [ua + s, va]
        } else if s < ea + eb {
            [ub, va + (s - ea)]
        } else if s < 2.0 * ea + eb {
            [ub - (s - ea - eb), vb]
        } else {
            [ua, vb - (s - 2.0 * ea - eb)]
        }
    };
    // Fixed places on the flange: the sprue, and where the split crosses it; each with the room
    // it takes along the flange.
    let side_r = key_r + key_gap;
    let mut fixed: Vec<(f64, f64)> = Vec::new();
    let traps_all = air_traps(cavity, f.w, h + 0.3, (2.0 * a.vent_d).max(3.0), 24);
    // Where a cut from the top that opens on a high point at `w` ends: the point grown by the
    // clearance, and a little into it.
    let opens = |w: f64| round(w + c - OPEN_INTO);
    let sprue_d = a.sprue;
    let (sprue, sprue_into): ([f64; 2], Option<f64>) = if a.bottom_fill {
        let su = match split {
            Some(s) => (lo[0] + s) / 2.0,
            None => (lo[0] + hi[0]) / 2.0,
        };
        let s = [su, lo[1] - (m + band) / 2.0];
        fixed.push((su - ua, sprue_d / 2.0));
        (s, None)
    } else {
        // Into the highest point: the first trap, or the cavity's highest corner.
        let top_at = traps_all.first().map(|t| f.local(t.at)).or_else(|| cavity.positions.iter().map(|&p| f.local(p)).max_by(|p, q| p[2].total_cmp(&q[2]))).unwrap_or([(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, hi[2] - c]);
        ([top_at[0], top_at[1]], Some(opens(top_at[2])))
    };
    if let Some(s) = split {
        fixed.push((s - ua, side_r + 1.0));
        fixed.push((2.0 * ea + eb - (s - ua), side_r + 1.0));
    }
    // The keys, spaced evenly from the sprue but the first, set off so they fit one way.
    let mut keys = Vec::new();
    if a.key != Key::Rim {
        let n = a.keys as usize;
        let start = fixed.first().map_or(0.0, |f| f.0);
        let step = perimeter / n as f64;
        for k in 0..n {
            let mut s = start + (k as f64 + 0.5) * step + if k == 0 { 0.2 * step } else { 0.0 };
            // Off the split and the sprue.
            for &(fs, fr) in &fixed {
                let need = fr + key_r + key_gap + MEAT;
                let d = (s - fs + perimeter / 2.0).rem_euclid(perimeter) - perimeter / 2.0;
                if d.abs() < need {
                    s = fs + need.copysign(if d == 0.0 { 1.0 } else { d });
                }
            }
            keys.push((s.rem_euclid(perimeter), at(s)));
        }
    }
    // The screws, in the gaps between keys and fixed places, none more than `spacing` apart.
    let screws = match screw {
        Some(size) => {
            let hole = size.diameter() + ctx.fit(Fit::Loose);
            let mut stops: Vec<(f64, f64)> = fixed.clone();
            stops.extend(keys.iter().map(|&(s, _)| (s, key_r + key_gap)));
            stops.sort_by(|x, y| x.0.total_cmp(&y.0));
            let mut sites = Vec::new();
            let r_site = bolt_site / 2.0;
            if stops.is_empty() {
                let n = (perimeter / a.spacing).ceil().max(4.0) as usize;
                sites.extend((0..n).map(|k| at(perimeter * k as f64 / n as f64)));
            }
            for i in 0..stops.len() {
                let (s0, r0) = stops[i];
                let (s1, r1) = if i + 1 < stops.len() { stops[i + 1] } else { (stops[0].0 + perimeter, stops[0].1) };
                let gap = s1 - s0;
                let (from, to) = (s0 + r0 + r_site + MEAT, s1 - r1 - r_site - MEAT);
                if to < from {
                    continue;
                }
                let n = ((gap / a.spacing).ceil() as usize).saturating_sub(1).max(if gap > a.spacing * 0.75 { 1 } else { 0 });
                if n == 0 {
                    continue;
                }
                for j in 0..n {
                    let s = if n == 1 { (from + to) / 2.0 } else { from + (to - from) * j as f64 / (n - 1) as f64 };
                    sites.push(at(s));
                }
            }
            // A screw's grip: the flange each side, but no more than the piece allows over its
            // pocket. The pockets' ends on the layer grid of each piece as it prints.
            let flange = m.clamp(3.0, 8.0);
            let cb = hardware::counterbore(size, Head::Iso4762).unwrap();
            let nut = hardware::nut_pocket(size, Nut::Iso4032, NutEntry::Face, pr.layer).unwrap();
            // Their room is in omicore::hardware's sizes (a counterbore is HEAD_ROOM wider than
            // the head, a pocket wider than the nut), so they take only the compensation, as
            // OmiPrint draws them; the screw's hole is the loose fit's.
            let head_d = hardware::compensated(cb.diameter, pr.hole_comp);
            let af = hardware::compensated(nut.across_flats, pr.hole_comp);
            let up_room = top - h - flange;
            let head = (up_room >= cb.depth).then(|| (head_d, round(top - pr.snap_up(top - h - flange))));
            let down_room = h - bottom - flange;
            let nut_at = (down_room >= nut.depth).then(|| (af, round(bottom + pr.snap_up(h - bottom - flange) - 0.0)));
            let grip = head.map_or(top - h, |(_, floor)| floor - h) + nut_at.map_or(h - bottom, |(_, ceiling)| h - ceiling);
            let nut_h = Nut::Iso4032.dims(size).map_or(2.4, |n| n.height);
            let need = grip + nut_h + 1.0;
            let length = SCREW_LENGTHS.iter().copied().find(|l| *l >= need).unwrap_or(need.ceil());
            if need > 60.0 {
                warnings.push(format!("the screws need to be {need:.0} mm long: make the wall thinner, or clamp the mold"));
            }
            Some(Screws { size, hole: round(hole), sites, head, nut: nut_at, length })
        }
        None => None,
    };
    // The keys on the split faces: front and back, half way up each split half, as large as the
    // keys on the parting face when the piece is tall enough, smaller when it is not.
    let mut side_keys = Vec::new();
    if split.is_some() {
        for piece in pieces.iter().filter(|p| p.side == Side::Left) {
            let mid = (piece.w.0 + piece.w.1) / 2.0;
            let r = key_r.min((piece.w.1 - piece.w.0) / 2.0 - MEAT - key_gap);
            if r < 1.5 {
                return Err(Failure::Input("parting", format!("leaves a piece {:.1} mm tall across the split: too thin for the keys that hold the split pieces together. Move the parting, or make the wall thicker", piece.w.1 - piece.w.0)));
            }
            side_keys.push([va, mid, r]);
            side_keys.push([vb, mid, r]);
        }
        if pr.overhang < 44.9 {
            warnings.push(format!("the keys across the split are 45° cones lying down: their undersides lean past the printer's {:.0}° limit", pr.overhang));
        }
    }
    // The rim: a ridge half way out the wall.
    let rim = (a.key == Key::Rim).then(|| (m / 2.0, key_r.min(m - 2.0 * MEAT).max(1.6)));
    // The vents: up from every high point, or the highest; a top sprue takes the first.
    let mut traps: Vec<High> = traps_all.clone();
    let mut vents: Vec<[f64; 3]> = Vec::new();
    match a.vents {
        "none" => traps.clear(),
        "highest" => traps.truncate(1),
        _ => {}
    }
    for (i, t) in traps.iter().enumerate() {
        if !a.bottom_fill && i == 0 && a.vents != "none" {
            continue;
        }
        let l = f.local(t.at);
        vents.push([round(l[0]), round(l[1]), opens(l[2])]);
    }
    if !a.bottom_fill && a.vents == "none" {
        traps.clear();
    }
    let (seam, closed_traps) = traps_under(cavity, f.w, h);
    let seam_traps = seam.len();
    // The runner, from the sprue's foot to the lowest point nearest it.
    let runner = if a.bottom_fill {
        let low = lowest_near(cavity, f.w, f.world([sprue[0], sprue[1], 0.0])).ok_or_else(|| Failure::Input("part", "has no lowest point".into()))?;
        let l = f.local(low);
        let d = (0.6 * a.sprue).max(4.0);
        let r = Runner { from: sprue, to: [l[0], l[1]], floor: round(l[2]), d };
        Some(r)
    } else {
        None
    };
    // The pour cup: as wide as the sprue twice over, but within the flange, its sides leaning no
    // more than the overhang limit, as it prints on the bed. Over a top fill's cavity it stays in
    // the roof, a millimetre clear of the cavity's top, as the ring mould's does.
    let funnel = if a.funnel {
        let edge = [sprue[0] - u0, u1 - sprue[0], sprue[1] - v0, v1 - sprue[1]].into_iter().fold(f64::MAX, f64::min);
        let lean = (kit::countersink_fallback(pr.overhang) / 2.0).to_radians();
        let r_top = sprue_d.min(edge - MEAT);
        let depth = (r_top - sprue_d / 2.0) / lean.tan();
        let depth = depth.min(top - h - 2.0);
        let depth = if a.bottom_fill { depth } else { depth.min(top - hi[2] - 1.0) };
        let r_top = sprue_d / 2.0 + depth * lean.tan();
        if r_top - sprue_d / 2.0 >= 1.0 {
            Some((sprue, round(r_top), round(depth)))
        } else {
            warnings.push("no room for a pour cup over the sprue: pour slowly, or use a larger wall".into());
            None
        }
    } else {
        None
    };
    // The pry slots: at both ends, half way across.
    let pry = if a.pry {
        let mid = (lo[1] + hi[1]) / 2.0;
        vec![([u0, mid], -1.0), ([u1, mid], 1.0)]
    } else {
        Vec::new()
    };
    let (up, down) = (op.parting.upper, op.parting.lower);
    Ok(Plan {
        frame: f,
        scale: scale_by,
        centre,
        lo,
        hi,
        h,
        undercut: (up, down),
        wall: m,
        band,
        bottom,
        top,
        split,
        pieces,
        key: a.key,
        keys: keys.into_iter().map(|(_, p)| p).collect(),
        rim,
        key_r,
        key_h,
        key_gap,
        side_keys,
        sprue,
        sprue_d,
        sprue_into,
        funnel,
        runner,
        vents,
        vent_d: a.vent_d,
        traps,
        seam_traps,
        closed_traps,
        screws,
        pry,
        warnings,
    })
}

impl Plan {
    /// The holes that open on `piece`'s print face, as (u, v, radius): what its print face must
    /// keep clear of.
    pub fn openings(&self, piece: &Block) -> Vec<(f64, f64, f64)> {
        let mut out = Vec::new();
        if piece.half == Half::Top {
            for v in &self.vents {
                out.push((v[0], v[1], self.vent_d / 2.0));
            }
            let r = self.funnel.map_or(self.sprue_d / 2.0, |(_, r, _)| r);
            out.push((self.sprue[0], self.sprue[1], r));
            if let Some(s) = &self.screws {
                let r = s.head.map_or(s.hole / 2.0, |(d, _)| d / 2.0);
                out.extend(s.sites.iter().map(|p| (p[0], p[1], r)));
            }
        } else if let Some(s) = &self.screws {
            let r = s.nut.map_or(s.hole / 2.0, |(af, _)| hardware::hex_corners(af) / 2.0);
            out.extend(s.sites.iter().map(|p| (p[0], p[1], r)));
        }
        out.retain(|o| piece.reaches([o.0, o.1], o.2));
        out
    }

    /// A point well inside `piece`'s print face, as far as can be from its edges and from every
    /// hole that opens on it: (u, v), and how far it is from the nearest of them.
    pub fn print_point(&self, piece: &Block) -> ([f64; 2], f64) {
        let holes = self.openings(piece);
        let mut best = ([(piece.u.0 + piece.u.1) / 2.0, (piece.v.0 + piece.v.1) / 2.0], f64::MIN);
        let n = 24;
        for i in 1..n {
            for j in 1..n {
                let p = [piece.u.0 + (piece.u.1 - piece.u.0) * i as f64 / n as f64, piece.v.0 + (piece.v.1 - piece.v.0) * j as f64 / n as f64];
                let edge = [p[0] - piece.u.0, piece.u.1 - p[0], p[1] - piece.v.0, piece.v.1 - p[1]].into_iter().fold(f64::MAX, f64::min);
                let hole = holes.iter().map(|&(u, v, r)| (p[0] - u).hypot(p[1] - v) - r).fold(f64::MAX, f64::min);
                let clear = edge.min(hole);
                if clear > best.1 + 1e-9 {
                    best = (p, clear);
                }
            }
        }
        best
    }

    /// The pour: what fills over the cavity, sprue, runner, vents and cup, in mm³. The sprue's
    /// column ends where the cup starts: the cup, a cone's frustum from the sprue out to its top,
    /// holds what is poured over it.
    pub fn pour_extra(&self) -> f64 {
        let r = self.sprue_d / 2.0;
        let cup = self.funnel.map_or(0.0, |(_, _, depth)| depth);
        let mut extra = 0.0;
        match self.runner {
            Some(run) => {
                extra += PI * r * r * (self.top - cup - run.floor);
                // A pointed teardrop's area: (3π/4 + 1) r².
                let rr = run.d / 2.0;
                extra += (0.75 * PI + 1.0) * rr * rr * run.length();
            }
            None => extra += PI * r * r * (self.top - cup - self.hi[2]),
        }
        if let Some((_, rt, depth)) = self.funnel {
            extra += PI * depth / 3.0 * (rt * rt + rt * r + r * r);
        }
        // A vent over every high point but the one a top fill's sprue takes, counted above.
        let rv = self.vent_d / 2.0;
        let sprue_takes = usize::from(self.sprue_into.is_some());
        extra += self.traps.iter().skip(sprue_takes).map(|t| PI * rv * rv * (self.top - dot(t.at, self.frame.w))).sum::<f64>();
        extra
    }
}

/// The sketches and features one piece is built from, in its own component.
struct Builder<'r, 'h> {
    run: &'r mut Run<'h>,
    /// The mould's frame where this piece is built.
    frame: Frame,
    preview: bool,
    /// The piece's body.
    body: String,
    /// The piece's features' names' stem.
    name: String,
}

impl Builder<'_, '_> {
    /// A sketch named after the feature made from it: `<piece> <label> sketch`.
    fn sketch(&mut self, label: &str, plane: Plane, shapes: &[Shape]) -> Result<Value, Failure> {
        self.run.sketch(&Sketch::of(format!("{} {label} sketch", self.name), plane, shapes))
    }

    /// Extrudes `sketch` `distance` along its normal (or against it), `op` on the piece.
    fn extrude(&mut self, label: &str, sketch: Value, distance: Option<f64>, negative: bool, op: &str, taper: Option<f64>) -> Result<(), Failure> {
        let mut args = json!({"sketch": sketch, "operation": op, "targets": [self.body], "name": format!("{} {label}", self.name)});
        match distance {
            Some(d) => args["distance"] = json!(round(d)),
            None => args["through_all"] = json!(true),
        }
        if negative {
            args["direction"] = json!("negative");
        }
        if let Some(t) = taper {
            args["taper"] = json!(t);
        }
        self.run.feature("solid.extrude", args)?;
        Ok(())
    }

    /// Circles about (u, v) points of radius `r`.
    fn circles(at: &[[f64; 2]], r: f64) -> Vec<Shape> {
        at.iter().map(|p| Shape::Circle { c: [round(p[0]), round(p[1])], r: round(r) }).collect()
    }
}

/// A rounded rectangle about the box (u0, v0)–(u1, v1) grown by `grow`, its corners rounded by
/// `grow` (a square corner when `grow` is 0): one closed run of lines and arcs.
fn rounded(u0: f64, v0: f64, u1: f64, v1: f64, grow: f64) -> Vec<Shape> {
    let (a0, b0, a1, b1) = (u0 - grow, v0 - grow, u1 + grow, v1 + grow);
    if grow <= 1e-9 {
        return vec![polygon(&[[a0, b0], [a1, b0], [a1, b1], [a0, b1]].map(tidy))];
    }
    // Sides and corners in turn, counter-clockwise; each corner an arc about the box's corner.
    vec![
        Shape::Line(vec![tidy([u0, b0]), tidy([u1, b0])]),
        Shape::Arc { c: tidy([u1, v0]), a: tidy([u1, b0]), b: tidy([a1, v0]) },
        Shape::Line(vec![tidy([a1, v0]), tidy([a1, v1])]),
        Shape::Arc { c: tidy([u1, v1]), a: tidy([a1, v1]), b: tidy([u1, b1]) },
        Shape::Line(vec![tidy([u1, b1]), tidy([u0, b1])]),
        Shape::Arc { c: tidy([u0, v1]), a: tidy([u0, b1]), b: tidy([a0, v1]) },
        Shape::Line(vec![tidy([a0, v1]), tidy([a0, v0])]),
        Shape::Arc { c: tidy([u0, v0]), a: tidy([a0, v0]), b: tidy([u0, b0]) },
    ]
}

fn tidy(p: P) -> P {
    [round(p[0]), round(p[1])]
}

/// Builds one piece where `place` puts it: its block, the cavity, the keys, the openings, the
/// screws' holes and their bridges, the pry slots, and its print face.
///
/// SolidCraft reads a tool from another component where that tool stands each time the design
/// updates, so a piece whose placement moved after its cavity was cut would lose the cavity. Each
/// piece is therefore built where its layout puts it, in its component's own frame, its cavity cut
/// with a copy of the part moved there; no placement moves afterwards.
fn build_piece(run: &mut Run, plan: &Plan, piece: &Block, place: &Place, part: &str, a: &Asked, ctx: &Ctx) -> Result<(String, Value), Failure> {
    let f = plan.frame.placed(place);
    let pr = &ctx.printer;
    let (_, name) = run.part(&piece.stem)?;
    // The block: a rectangle on the piece's lower face, extruded up.
    let block = Sketch::of(format!("{name} block"), f.level(piece.w.0), &[polygon(&[[piece.u.0, piece.v.0], [piece.u.1, piece.v.0], [piece.u.1, piece.v.1], [piece.u.0, piece.v.1]].map(tidy))]);
    let s = run.sketch(&block)?;
    let body = run.feature("solid.extrude", json!({"sketch": s, "distance": round(piece.w.1 - piece.w.0), "operation": "new", "name": name, "body_name": name}))?;
    let mut b = Builder { run, frame: f, preview: ctx.preview, body: body.clone(), name: name.clone() };
    // The cavity: a copy of the part moved where the piece is built, grown by the shrinkage when
    // there is any, cut with the clearance and used up. The copy is named as SolidCraft named it:
    // an edit keeps the name the copy had.
    let mut moved = json!({"bodies": [part], "copy": true, "name": format!("{name} cast shape copy"), "body_name": format!("{name} cast shape")});
    if !place.is_home() {
        moved["matrix"] = json!(place.matrix());
    }
    let copy = b.run.beside("solid.move", moved)?;
    if plan.scale > 1.0 + 1e-9 {
        b.run.beside("solid.scale", json!({"bodies": [copy], "factor": plan.scale, "origin": super::v3(place.point(plan.centre)), "name": format!("{name} shrinkage")}))?;
    }
    let mut cut = json!({"target": body, "tools": [copy], "keep_tools": false, "operation": "cut", "name": format!("{name} cavity")});
    if a.clearance > 0.0 {
        cut["offset"] = json!(round(a.clearance));
    }
    b.run.feature("solid.combine", cut)?;
    let h = plan.h;
    // The keys on the parting face: bumps on the bottom, sockets in the top.
    let keys: Vec<[f64; 2]> = plan.keys.iter().copied().filter(|k| piece.holds(*k)).collect();
    let top = piece.half == Half::Top;
    match plan.key {
        Key::Cone if !keys.is_empty() => {
            let (r, d) = if top { (plan.key_r + plan.key_gap, plan.key_h + plan.key_gap) } else { (plan.key_r, plan.key_h) };
            let s = b.sketch("keys", f.level(h), &Builder::circles(&keys, r))?;
            b.extrude("keys", s, Some(d), false, if top { "cut" } else { "join" }, Some(-45.0))?;
        }
        Key::Hemisphere => {
            let r = if top { plan.key_r + plan.key_gap } else { plan.key_r };
            for (i, k) in keys.iter().enumerate() {
                let label = format!("{name} key {}", i + 1);
                b.run.feature("solid.sphere", json!({"radius": round(r), "center": super::v3(f.world([k[0], k[1], h])), "operation": if top { "cut" } else { "join" }, "targets": [b.body], "name": label}))?;
            }
        }
        Key::Rim => {
            let (offset, width) = plan.rim.unwrap_or((plan.wall / 2.0, 2.0));
            let grow = if top { plan.key_gap } else { 0.0 };
            let (half, height) = (width / 2.0 + grow, plan.key_h + grow);
            let (lo, hi) = (plan.lo, plan.hi);
            let mut ring = rounded(lo[0], lo[1], hi[0], hi[1], offset + half);
            ring.extend(rounded(lo[0], lo[1], hi[0], hi[1], (offset - half).max(0.0)));
            let s = b.sketch("rim", f.level(h), &ring)?;
            b.extrude("rim", s, Some(height), false, if top { "cut" } else { "join" }, Some(-45.0))?;
        }
        _ => {}
    }
    // The keys across the split: cones on the left piece's face, sockets in the right's.
    if let Some(u) = plan.split {
        let mine: Vec<[f64; 3]> = plan.side_keys.iter().copied().filter(|k| k[1] > piece.w.0 && k[1] < piece.w.1).collect();
        if let (Some(first), false) = (mine.first(), piece.side == Side::Whole) {
            // A cone 45° lying down, its top 0.3 of its base: its underside leans 45°.
            let (r0, h0) = (first[2], 0.7 * first[2]);
            let right = piece.side == Side::Right;
            let (r, d) = if right { (r0 + plan.key_gap, h0 + plan.key_gap) } else { (r0, h0) };
            let at: Vec<[f64; 2]> = mine.iter().map(|k| [k[0], k[1]]).collect();
            let s = b.sketch("split keys", f.side(u), &Builder::circles(&at, r))?;
            b.extrude("split keys", s, Some(d), false, if right { "cut" } else { "join" }, Some(-45.0))?;
        }
    }
    // The openings through the top, beside the cavity: a bottom fill's sprue and the screws' holes,
    // at once. The sprue, the vents and the cup are cut in each piece they reach into: one across
    // the split is cut in both.
    let screws = plan.screws.as_ref();
    let sprue_here = piece.reaches(plan.sprue, plan.sprue_d / 2.0);
    if top {
        let mut through: Vec<Shape> = Vec::new();
        if plan.sprue_into.is_none() && sprue_here {
            through.extend(Builder::circles(&[plan.sprue], plan.sprue_d / 2.0));
        }
        if let Some(s) = screws {
            let sites: Vec<[f64; 2]> = s.sites.iter().copied().filter(|p| piece.holds(*p)).collect();
            through.extend(Builder::circles(&sites, s.hole / 2.0));
        }
        if !through.is_empty() {
            let s = b.sketch("openings", f.level(piece.w.1), &through)?;
            b.extrude("openings", s, None, true, "cut", None)?;
        }
        // Down into the cavity, each only to the high point it opens on, so that beside a fin or a
        // peak narrower than itself the mould stays whole: a top fill's sprue, and the vents, those
        // that end as deep in one cut.
        if let (Some(end), true) = (plan.sprue_into, sprue_here) {
            let s = b.sketch("sprue", f.level(piece.w.1), &Builder::circles(&[plan.sprue], plan.sprue_d / 2.0))?;
            b.extrude("sprue", s, Some(piece.w.1 - end), true, "cut", None)?;
        }
        let vents: Vec<[f64; 3]> = plan.vents.iter().copied().filter(|v| piece.reaches([v[0], v[1]], plan.vent_d / 2.0)).collect();
        let mut ends: Vec<f64> = vents.iter().map(|v| v[2]).collect();
        ends.sort_by(f64::total_cmp);
        ends.dedup();
        for (k, end) in ends.iter().enumerate() {
            let at: Vec<[f64; 2]> = vents.iter().filter(|v| v[2] == *end).map(|v| [v[0], v[1]]).collect();
            let label = if k == 0 { "vents".to_string() } else { format!("vents {}", k + 1) };
            let s = b.sketch(&label, f.level(piece.w.1), &Builder::circles(&at, plan.vent_d / 2.0))?;
            b.extrude(&label, s, Some(piece.w.1 - end), true, "cut", None)?;
        }
        if let Some((c, r_top, depth)) = plan.funnel.filter(|(c, r_top, depth)| piece.reaches(*c, r_top + 0.5 * (r_top - plan.sprue_d / 2.0) / depth)) {
            // Started half a millimetre over the face, so it cuts the face cleanly.
            let lean = (r_top - plan.sprue_d / 2.0) / depth;
            b.run.feature(
                "solid.cone",
                json!({"radius": round(r_top + 0.5 * lean), "top_radius": round(plan.sprue_d / 2.0), "height": round(-(depth + 0.5)), "base": super::v3(f.world([c[0], c[1], piece.w.1 + 0.5])), "axis": f.w.map(round), "operation": "cut", "targets": [b.body], "name": format!("{name} pour cup")}),
            )?;
        }
    } else if let Some(run) = plan.runner {
        // The sprue on down to the runner, and the runner to the lowest point. A rim's ridge on the
        // parting face can run across the sprue's mouth: the sprue starts over it, and cuts it away.
        if sprue_here {
            let from = h + if plan.key == Key::Rim { plan.key_h + 0.5 } else { 0.0 };
            let s = b.sketch("sprue", f.level(from), &Builder::circles(&[plan.sprue], plan.sprue_d / 2.0))?;
            b.extrude("sprue", s, Some(from - run.floor), true, "cut", None)?;
        }
    }
    if let Some(run) = plan.runner {
        // Its reach across: half its width either side, and the half millimetre it runs on past the
        // lowest point.
        let side = run.d / 2.0 + 0.5;
        let (a0, a1) = (run.from[0].min(run.to[0]) - side, run.from[0].max(run.to[0]) + side);
        let crosses = a1 > piece.u.0 + 1e-9 && a0 < piece.u.1 - 1e-9;
        let reaches = !top || run.top() > h;
        if crosses && reaches {
            let r = run.d / 2.0;
            let drop: Vec<Shape> = kit::teardrop(r, Tip::Pointed, 0.0).into_iter().map(|s| s.moved(omicore::outline::Move::at(0.0, [0.0, round(run.floor + r)]))).collect();
            let s = b.sketch("runner", f.upright(run.from, run.dir()), &drop)?;
            b.extrude("runner", s, Some(run.length() + 0.5), false, "cut", None)?;
        }
    }
    // The screws: holes through the bottom, a counterbore in the top and a nut trap in the
    // bottom, each opening on the bed as the piece prints, so each carried over on bridge layers.
    if let Some(s) = screws {
        let sites: Vec<[f64; 2]> = s.sites.iter().copied().filter(|p| piece.holds(*p)).collect();
        if !sites.is_empty() {
            if !top {
                let sk = b.sketch("screw holes", f.level(h), &Builder::circles(&sites, s.hole / 2.0))?;
                b.extrude("screw holes", sk, None, true, "cut", None)?;
            }
            let pocket = if top { s.head } else { s.nut };
            if let Some((size, end)) = pocket {
                let shapes: Vec<Shape> = if top {
                    Builder::circles(&sites, size / 2.0)
                } else {
                    sites.iter().map(|p| hex(*p, size)).collect()
                };
                let (plane, depth, negative) = if top { (f.level(piece.w.1), piece.w.1 - end, true) } else { (f.level(piece.w.0), end - piece.w.0, false) };
                let label = if top { "counterbores" } else { "nut traps" };
                let sk = b.sketch(label, plane, &shapes)?;
                b.extrude(label, sk, Some(depth), negative, "cut", None)?;
                if !b.preview {
                    bridges(&mut b, piece, &sites, s, size, end, pr.layer)?;
                }
            }
        }
    }
    // The pry slots, across the parting line at the ends.
    if !plan.pry.is_empty() && !ctx.preview {
        let (wide, deep, tall) = PRY;
        let mine: Vec<Shape> = plan
            .pry
            .iter()
            .filter(|(c, _)| (c[0] - piece.u.0).abs() < 1e-6 || (c[0] - piece.u.1).abs() < 1e-6)
            .map(|(c, out)| {
                let (x0, x1) = if *out < 0.0 { (c[0] - 0.5, c[0] + deep) } else { (c[0] - deep, c[0] + 0.5) };
                polygon(&[[x0, c[1] - wide / 2.0], [x1, c[1] - wide / 2.0], [x1, c[1] + wide / 2.0], [x0, c[1] + wide / 2.0]].map(tidy))
            })
            .collect();
        if !mine.is_empty() {
            let sk = b.sketch("pry slots", f.level(h), &mine)?;
            b.extrude("pry slots", sk, Some(tall), !top, "cut", None)?;
        }
    }
    // Its print face: its outer face, the parting face up, clear of every hole.
    let (point, clear) = plan.print_point(piece);
    b.run.print_face(f.world([point[0], point[1], piece.bed()]))?;
    let orientation = if top { "turned over, its top on the bed and its parting face up" } else { "as it lies, its bottom on the bed and its parting face up" };
    Ok((name.clone(), json!({"piece": name, "body": body, "prints": orientation, "print_face_clear_mm": round2(clear)})))
}

/// A hexagon `af` across flats about `c`, two flats along u.
fn hex(c: [f64; 2], af: f64) -> Shape {
    let corner = hardware::hex_corners(af) / 2.0;
    let pts: Vec<P> = (0..6).map(|k| {
        let a = PI / 6.0 + PI / 3.0 * k as f64;
        tidy([c[0] + corner * a.cos(), c[1] + corner * a.sin()])
    }).collect();
    polygon(&pts)
}

/// The bridge layers over a pocket that opens on the bed (omicore's hanging hole): the top's
/// counterbores (it prints turned over) and the bottom's nut traps. Each layer of every site is
/// one sketch and one cut.
fn bridges(b: &mut Builder, piece: &Block, sites: &[[f64; 2]], s: &Screws, size: f64, end: f64, layer: f64) -> Result<(), Failure> {
    let f = b.frame;
    let top = piece.half == Half::Top;
    // The print frame: the bottom as it lies, from its bottom face; the top turned over about u,
    // from its top face.
    let to_print = |p: [f64; 2]| if top { [p[0], -p[1]] } else { p };
    let from_print = |p: P| if top { [p[0], -p[1]] } else { p };
    let void_top = if top { piece.w.1 - end } else { end - piece.w.0 };
    let mut layers: Vec<(f64, f64, Vec<Shape>)> = Vec::new();
    for site in sites {
        let c = to_print(*site);
        let void = if top {
            Void::Circle { c, r: size / 2.0 }
        } else {
            let Shape::Line(pts) = hex(*site, size) else { unreachable!() };
            Void::Polygon(pts[..6].iter().map(|p| to_print(*p)).collect())
        };
        for (k, l) in kit::hanging_hole(c, s.hole / 2.0, &void, void_top, layer).into_iter().enumerate() {
            let shapes: Vec<Shape> = l.outline.iter().map(|sh| flip(sh, &from_print)).collect();
            if layers.len() <= k {
                layers.push((l.z.0, l.z.1, Vec::new()));
            }
            layers[k].2.extend(shapes);
        }
    }
    for (k, (z0, z1, shapes)) in layers.into_iter().enumerate() {
        if shapes.is_empty() {
            continue;
        }
        // Each layer as a slab from its lower face up, in the mould's frame.
        let (w0, w1) = if top { (piece.w.1 - z1, piece.w.1 - z0) } else { (piece.w.0 + z0, piece.w.0 + z1) };
        let label = format!("bridge layer {}", k + 1);
        let sk = b.sketch(&label, f.level(w0), &shapes)?;
        b.extrude(&label, sk, Some(w1 - w0), false, "cut", None)?;
    }
    Ok(())
}

/// A shape drawn in a piece's print frame, back in the mould's frame.
fn flip(s: &Shape, from_print: &impl Fn(P) -> P) -> Shape {
    let t = |p: &P| tidy(from_print(*p));
    match s {
        Shape::Line(v) => Shape::Line(v.iter().map(t).collect()),
        Shape::Fit(v) => Shape::Fit(v.iter().map(t).collect()),
        Shape::Closed(v) => Shape::Closed(v.iter().map(t).collect()),
        Shape::Circle { c, r } => Shape::Circle { c: t(c), r: *r },
        // A mirror turns an arc's sense: its ends swap.
        Shape::Arc { c, a, b } => {
            let (a2, b2) = (t(a), t(b));
            let mirrored = from_print([0.0, 1.0])[1] < 0.0;
            if mirrored {
                Shape::Arc { c: t(c), a: b2, b: a2 }
            } else {
                Shape::Arc { c: t(c), a: a2, b: b2 }
            }
        }
    }
}

/// Where each piece goes: as built, drawn apart along the pull, or laid out to print.
fn placements(plan: &Plan, layout: &str, beside: f64) -> Vec<Place> {
    let f = plan.frame;
    let height = plan.top - plan.bottom;
    let mut x = beside;
    plan.pieces
        .iter()
        .map(|piece| match layout {
            "open" => {
                let up = if piece.half == Half::Top { 0.6 * height + 10.0 } else { 0.0 };
                let side = match piece.side {
                    Side::Left => -8.0,
                    Side::Right => 8.0,
                    Side::Whole => 0.0,
                };
                Place::shift(f.world([side, 0.0, up]))
            }
            "print" => {
                let flip = piece.half == Half::Top;
                // Laid so the piece's corner sits at x, beside the part, on the bed.
                let (v_lo, w_lo) = if flip { (-piece.v.1, -piece.w.1) } else { (piece.v.0, piece.w.0) };
                let shift = [x - piece.u.0, -v_lo - (piece.v.1 - piece.v.0) / 2.0, -w_lo];
                x += piece.u.1 - piece.u.0 + 10.0;
                f.laid(flip, shift)
            }
            _ => Place::HOME,
        })
        .collect()
}

pub fn build(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let a = ask(p)?;
    let name = picked_body(p, "part")?.ok_or_else(|| Failure::Input("part", "pick the body to cast".into()))?;
    let ctx = Ctx::read(host, true)?;
    let body = read_body(host, "part", &name)?;
    // The cavity: the part grown by the shrinkage about its box's middle.
    let s = if a.compensate { materials::shrink_scale(&[a.material.shrink.to_make_up()]) } else { 1.0 };
    let (blo, bhi) = body.mesh.bounds().unwrap();
    let centre = scale(add(blo, bhi), 0.5);
    let cavity = Mesh { positions: body.mesh.positions.iter().map(|&q| add(centre, scale(sub(q, centre), s))).collect(), triangles: body.mesh.triangles.clone() };
    let op = opening(host, p, &cavity, 0.5)?;
    let plan = plan(&a, &cavity, &op, &ctx, s, centre)?;
    let stems: Vec<String> = plan.pieces.iter().map(|b| format!("{name} mold {}", b.stem)).collect();
    let pieces: Vec<Block> = plan.pieces.iter().zip(&stems).map(|(b, stem)| Block { stem: stem.clone(), ..b.clone() }).collect();
    let places = placements(&plan, a.layout, bhi[0] + 20.0);
    let mut run = Run::start_in_design(host, &stems, "XY")?.previewing(ctx.preview);
    let mut built = Vec::new();
    for (i, (piece, place)) in pieces.iter().zip(&places).enumerate() {
        run.progress(i as f32 / pieces.len() as f32, &piece.stem);
        built.push(build_piece(&mut run, &plan, piece, place, &name, &a, &ctx)?);
    }
    let f = plan.frame;
    let world_dir = |d: V3| d.map(|c| (c * 1e6).round() / 1e6 + 0.0);
    let cavity_volume = body.volume * s.powi(3);
    let pour = cavity_volume + plan.pour_extra();
    let surface = Surface::printed(&ctx.printer.material);
    let pairing = materials::pair(&a.material, surface);
    let mut out = json!({
        "part": body.name,
        "pieces": built.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>(),
        "pull": world_dir(f.w),
        "pull_from": op.pull,
        "undercut_by_axis_mm2": op.tried.iter().map(|(axis, u)| (axis.to_string(), json!(u))).collect::<serde_json::Map<String, Value>>(),
        "parting_mm": round2(plan.h),
        "parting_point": super::v3(f.world([(plan.lo[0] + plan.hi[0]) / 2.0, (plan.lo[1] + plan.hi[1]) / 2.0, plan.h])),
        "undercut_mm2": {"top": round2(plan.undercut.0), "bottom": round2(plan.undercut.1)},
        "mold_size_mm": [round2(plan.pieces[0].u.1.max(plan.pieces.last().unwrap().u.1) - plan.pieces[0].u.0.min(plan.pieces.last().unwrap().u.0)), round2(plan.pieces[0].v.1 - plan.pieces[0].v.0), round2(plan.top - plan.bottom)],
        "wall_mm": plan.wall,
        "flange_mm": plan.band,
        "cavity_volume_cm3": round2(cavity_volume / 1000.0),
        "pour_volume_cm3": round2(pour / 1000.0),
        "mix": mix_reply(&a.material, pour),
        "shrinkage": {"material": a.material.shrink.describe(), "cavity_scale": (s * 1e6).round() / 1e6},
        "keys": {"kind": match plan.key { Key::Cone => "cone", Key::Hemisphere => "hemisphere", Key::Rim => "rim" }, "count": if plan.key == Key::Rim { 1 } else { plan.keys.len() }, "size_mm": a.key_size, "socket_gap_mm": round2(plan.key_gap), "across_the_split": plan.side_keys.len()},
        "sprue": {"fill": if a.bottom_fill { "bottom" } else { "top" }, "diameter_mm": plan.sprue_d, "head_mm": round2(plan.top - plan.runner.map_or(plan.hi[2], |r| r.floor)), "pour_cup_mm": plan.funnel.map(|(_, r, _)| round2(2.0 * r))},
        "vents": {"count": plan.vents.len(), "diameter_mm": plan.vent_d, "at": plan.traps.iter().map(|t| super::v3(t.at)).collect::<Vec<_>>()},
        "pieces_print": built.iter().map(|(_, v)| v.clone()).collect::<Vec<_>>(),
        "pairing": {"mold": surface.name(), "verdict": pairing.verdict.name(), "release": pairing.release, "notes": pairing.notes},
        "safety": materials::safety(&a.material),
        "settings": ctx.describe(),
    });
    if let Some(r) = plan.runner {
        out["sprue"]["runner_mm"] = json!({"diameter": round2(r.d), "length": round2(r.length())});
    }
    match (&plan.screws, a.clamp) {
        (Some(s), _) => {
            let n = s.sites.len();
            out["clamping"] = json!({
                "screws": n,
                "hardware": [format!("{n} × {} × {} socket head screw (ISO 4762)", s.size.name(), short(s.length)), format!("{n} × {} nut (ISO 4032)", s.size.name())],
                "hole_mm": s.hole,
                "nut_traps": s.nut.is_some(),
                "counterbores": s.head.is_some(),
            });
        }
        (None, Clamp::Clamps) => out["clamping"] = json!({"clamps": "2 to 4 spring clamps across the parting line, or a vice; clamp starting in the direction of the draw"}),
        _ => out["clamping"] = json!({"none": "tape or strong rubber bands round the mold; urethanes as thin as Smooth-Cast leak through a loose seam"}),
    }
    let mut warnings = plan.warnings.clone();
    warnings.extend(pairing.warnings.iter().cloned());
    if plan.undercut.0 + plan.undercut.1 > 1.0 {
        warnings.push(format!("the part has {:.0} mm² of undercut along the pull ({:.0} in the top, {:.0} in the bottom): those faces catch, and print over air. Run mold-check for where, or try another pull or more pieces", plan.undercut.0 + plan.undercut.1, plan.undercut.0, plan.undercut.1));
    }
    if plan.seam_traps > 0 {
        warnings.push(format!("{} high point(s) lie at the parting line: they vent only through the seam", plan.seam_traps));
    }
    if !plan.closed_traps.is_empty() {
        let at: Vec<String> = plan.closed_traps.iter().map(|t| format!("({})", t.at.map(|c| format!("{:.1}", c + 0.0)).join(", "))).collect();
        warnings.push(format!(
            "{} high point(s) lie below the parting, at {}: pockets the bottom piece closes over, which keep their air. Drill a vent up from each through the bottom piece, or move the parting below them",
            plan.closed_traps.len(),
            at.join(", ")
        ));
        out["vents"]["closed_below_parting"] = json!(plan.closed_traps.iter().map(|t| super::v3(t.at)).collect::<Vec<_>>());
    }
    if a.vents == "none" && !plan.traps.is_empty() {
        warnings.push("no vents: drill them where bubbles show after the first pour".into());
    }
    if a.material.family.is_rigid() {
        let (fail, want) = a.material.draft();
        note(&mut out, "print_notes", [format!("{} is rigid: faces along the pull want {want}° of draft, at least {fail}°; mold-check measures them", a.material.name)]);
    }
    note(&mut out, "print_notes", [
        "print each piece with its parting face up, as its print face is marked: a cavity without undercut is then a bowl, which needs no support".to_string(),
        format!("a smooth cavity wants fine layers (0.08 to 0.12 mm) or a coat of {}", materials::XTC_3D),
    ]);
    note(&mut out, "warnings", warnings);
    run.finish(&mut out)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::best_parting;
    use omicore::settings::{Printer, Scale};

    fn cube(lo: V3, hi: V3) -> Mesh {
        let p = |x: usize, y: usize, z: usize| [if x == 0 { lo[0] } else { hi[0] }, if y == 0 { lo[1] } else { hi[1] }, if z == 0 { lo[2] } else { hi[2] }];
        let positions = vec![p(0, 0, 0), p(1, 0, 0), p(1, 1, 0), p(0, 1, 0), p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)];
        let quads = [[0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4], [2, 3, 7, 6], [1, 2, 6, 5], [0, 4, 7, 3]];
        Mesh { positions, triangles: quads.iter().flat_map(|q| [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]).collect() }
    }

    fn ctx() -> Ctx {
        Ctx { printer: Printer::default(), scale: Scale::DEFAULT, preview: false }
    }

    fn asked() -> Asked {
        Asked {
            pieces: 2,
            wall: 6.0,
            clearance: 0.0,
            material: *materials::find("vytaflex30").unwrap(),
            compensate: true,
            key: Key::Cone,
            keys: 4,
            key_size: 6.0,
            key_clearance: 0.0,
            bottom_fill: true,
            sprue: 10.0,
            sprue_length: 40.0,
            funnel: true,
            vents: "auto",
            vent_d: 1.5,
            clamp: Clamp::Screws(Size::M3),
            spacing: 40.0,
            pry: true,
            layout: "assembled",
        }
    }

    fn plan_for(a: &Asked, m: &Mesh) -> Plan {
        let parting = best_parting(m, [0.0, 0.0, 1.0], 0.5).unwrap();
        let op = Opening { frame: Frame::Z, parting, pull: "Z", tried: Vec::new() };
        plan(a, m, &op, &ctx(), 1.0, [0.0; 3]).unwrap()
    }

    #[test]
    fn a_plate_gets_two_halves_a_flange_keys_screws_a_sprue_and_a_vent() {
        let m = cube([0.0, 0.0, 0.0], [40.0, 30.0, 10.0]);
        let p = plan_for(&asked(), &m);
        assert_eq!(p.h, 5.0);
        assert_eq!(p.pieces.len(), 2);
        assert_eq!((p.pieces[0].half, p.pieces[1].half), (Half::Top, Half::Bottom));
        // The flange holds an M3 nut's pocket (6.58 + 0.2 across corners) with plastic either side.
        assert!(p.band >= 6.78 + 2.0 * MEAT && p.band <= 12.0, "{}", p.band);
        // The block: the cavity, the wall and the flange each side; 40 above the bottom of the
        // cavity for the sprue's head.
        assert_eq!(p.pieces[0].u, (-6.0 - p.band, 46.0 + p.band));
        assert_eq!((p.bottom, p.top), (-6.0, 40.0));
        // Four keys, every one in the flange, none two alike apart (it goes together one way).
        assert_eq!(p.keys.len(), 4);
        let mut gaps: Vec<f64> = (0..4).map(|i| (p.keys[i][0] - p.keys[(i + 1) % 4][0]).hypot(p.keys[i][1] - p.keys[(i + 1) % 4][1])).collect();
        gaps.sort_by(f64::total_cmp);
        assert!(gaps[0] < gaps[3] - 1.0, "{gaps:?}");
        // The sprue between the cavity and the flange, in front; the runner from it to the bottom.
        assert_eq!(p.sprue, [20.0, -(6.0 + p.band) / 2.0]);
        let r = p.runner.unwrap();
        assert_eq!((r.floor, r.from), (0.0, p.sprue));
        assert!(r.to[1] >= 0.0 && r.to[1] < 30.0, "{r:?}");
        // One vent, at the top.
        assert_eq!(p.vents.len(), 1);
        assert_eq!(p.traps[0].height, 10.0);
        // Screws all round, none nearer than the spacing allows.
        let s = p.screws.as_ref().unwrap();
        assert!(s.sites.len() >= 4, "{}", s.sites.len());
        assert!((s.hole - (3.0 + 0.2 + 0.55)).abs() < 1e-9, "the loose fit on the hole compensation");
        assert!(s.head.is_some() && s.nut.is_some());
        assert!(s.length >= 12.0 && s.length <= 25.0, "{}", s.length);
        // Every screw clears every key and the sprue.
        for site in &s.sites {
            for k in &p.keys {
                assert!((site[0] - k[0]).hypot(site[1] - k[1]) > p.key_r + 3.0, "{site:?} {k:?}");
            }
            assert!((site[0] - p.sprue[0]).hypot(site[1] - p.sprue[1]) > p.sprue_d / 2.0 + 3.0);
        }
        // The keys' sockets take the snug fit on the hole compensation, on the diameter.
        assert!((p.key_gap - (0.2 + 0.15) / 2.0).abs() < 1e-9);
    }

    #[test]
    fn every_print_face_point_clears_its_holes_and_edges() {
        let m = cube([0.0, 0.0, 0.0], [40.0, 30.0, 10.0]);
        for (pieces, vents, fill) in [(2, "auto", true), (4, "auto", false), (3, "highest", true)] {
            let a = Asked { pieces, vents, bottom_fill: fill, ..asked() };
            let p = plan_for(&a, &m);
            for piece in &p.pieces {
                let (_, clear) = p.print_point(piece);
                assert!(clear >= 3.0, "{} pieces, {}: {clear}", pieces, piece.stem);
            }
        }
    }

    #[test]
    fn many_vents_leave_a_print_face_clear() {
        // A slab with a 7 x 5 grid of posts: 35 high points, capped at 24 vents, all in the top.
        let mut m = cube([0.0, 0.0, 0.0], [70.0, 50.0, 4.0]);
        for i in 0..7 {
            for j in 0..5 {
                let post = cube([5.0 + 10.0 * i as f64 - 1.0, 5.0 + 10.0 * j as f64 - 1.0, 4.0], [5.0 + 10.0 * i as f64 + 1.0, 5.0 + 10.0 * j as f64 + 1.0, 8.0]);
                let shift = m.positions.len();
                m.positions.extend(post.positions);
                m.triangles.extend(post.triangles.iter().map(|t| t.map(|k| k + shift)));
            }
        }
        let p = plan_for(&asked(), &m);
        assert_eq!(p.vents.len(), 24);
        let top = p.pieces.iter().find(|b| b.half == Half::Top).unwrap();
        let (_, clear) = p.print_point(top);
        assert!(clear >= 2.0, "{clear}");
    }

    #[test]
    fn three_and_four_pieces_split_across_the_part_with_keys_on_the_split() {
        let m = cube([0.0, 0.0, 0.0], [40.0, 30.0, 20.0]);
        let p = plan_for(&Asked { pieces: 3, ..asked() }, &m);
        assert_eq!(p.split, Some(20.0));
        let stems: Vec<&str> = p.pieces.iter().map(|b| b.stem.as_str()).collect();
        assert_eq!(stems, ["top", "bottom left", "bottom right"]);
        // Two keys on the bottom's split face, front and back.
        assert_eq!(p.side_keys.len(), 2);
        // The sprue in the left piece.
        assert!(p.pieces[1].holds(p.sprue) && !p.pieces[2].holds(p.sprue));
        // No key straddles the split.
        for k in &p.keys {
            assert!((k[0] - 20.0).abs() > p.key_r + p.key_gap, "{k:?}");
        }
        let p = plan_for(&Asked { pieces: 4, ..asked() }, &m);
        assert_eq!(p.pieces.len(), 4);
        assert_eq!(p.side_keys.len(), 4);
    }

    #[test]
    fn a_top_fill_drops_into_the_highest_point_and_needs_no_head() {
        let m = cube([0.0, 0.0, 0.0], [40.0, 30.0, 10.0]);
        let p = plan_for(&Asked { bottom_fill: false, ..asked() }, &m);
        assert!(p.runner.is_none());
        assert_eq!(p.top, 16.0);
        // The sprue over the top's plateau; its vent dropped: the sprue lets the air out.
        assert!(p.sprue[0] > 0.0 && p.sprue[0] < 40.0 && p.sprue[1] > 0.0 && p.sprue[1] < 30.0);
        assert!(p.vents.is_empty());
        // It drops through the roof, half a millimetre into the cavity's top: with a clearance, the
        // top grown by it.
        assert_eq!(p.sprue_into, Some(9.5));
        let p = plan_for(&Asked { bottom_fill: false, clearance: 0.3, ..asked() }, &m);
        assert_eq!(p.sprue_into, Some(9.8));
    }

    #[test]
    fn a_top_pour_cup_stays_in_the_roof_over_the_cavity() {
        // A 3 mm wall over the plate's top: a 45° cup from Ø20 to the Ø10 sprue would be 5 deep,
        // through the roof and into the cavity round the sprue. It stops a millimetre over it.
        let m = cube([0.0, 0.0, 0.0], [40.0, 30.0, 10.0]);
        let p = plan_for(&Asked { wall: 3.0, bottom_fill: false, ..asked() }, &m);
        assert_eq!(p.top, 13.0);
        let (_, r_top, depth) = p.funnel.unwrap();
        assert!((depth - 2.0).abs() < 1e-9 && (r_top - 7.0).abs() < 1e-9, "{:?}", p.funnel);
        assert!(depth <= p.top - p.hi[2] - 1.0 + 1e-9);
        // Filled from the bottom, the cup stands over the wall and the flange, the cavity nowhere
        // under it: as deep as its lean takes it.
        let p = plan_for(&asked(), &m);
        let (c, r_top, depth) = p.funnel.unwrap();
        assert!(c[1] + r_top < p.lo[1] && (depth - (r_top - p.sprue_d / 2.0)).abs() < 1e-9, "{:?}", p.funnel);
    }

    /// What the pour fills over the cavity, worked out by hand for the 40 × 30 × 10 plate: each of
    /// the sprue, the cup, the runner and the vents once, the sprue's column ending where the cup
    /// starts.
    #[test]
    fn the_pour_counts_the_sprue_and_its_cup_once() {
        let m = cube([0.0, 0.0, 0.0], [40.0, 30.0, 10.0]);
        // From the bottom: the Ø10 sprue from the runner's floor (0) up to the cup's foot, 40 − 1.55;
        // the 45° cup from r 5 to 6.55, 1.55 deep; the Ø6 pointed teardrop runner, 8.25 long; the
        // Ø1.5 vent from the plate's top (10) up to 40.
        let p = plan_for(&asked(), &m);
        assert_eq!((p.top, p.funnel.map(|f| (f.1, f.2)), p.runner.map(|r| (r.floor, r.d, r.length()))), (40.0, Some((6.55, 1.55)), Some((0.0, 6.0, 8.25))));
        let sprue = PI * 25.0 * (40.0 - 1.55);
        let cup = PI * 1.55 / 3.0 * (6.55 * 6.55 + 6.55 * 5.0 + 25.0);
        let runner = (0.75 * PI + 1.0) * 9.0 * 8.25;
        let vent = PI * 0.75 * 0.75 * 30.0;
        assert!((p.pour_extra() - (sprue + cup + runner + vent)).abs() < 1e-9, "{}", p.pour_extra());
        assert!((p.pour_extra() - 3485.44).abs() < 0.01, "{}", p.pour_extra());
        // From the top: the sprue from the plate's top (10) up to the cup's foot, 16 − 5, under a
        // cup from r 5 to 10, 5 deep. The sprue takes the plate's high point, so no vent is.
        let p = plan_for(&Asked { bottom_fill: false, ..asked() }, &m);
        assert_eq!((p.top, p.funnel.map(|f| (f.1, f.2)), p.vents.len()), (16.0, Some((10.0, 5.0)), 0));
        let sprue = PI * 25.0 * (16.0 - 5.0 - 10.0);
        let cup = PI * 5.0 / 3.0 * (100.0 + 50.0 + 25.0);
        assert!((p.pour_extra() - (sprue + cup)).abs() < 1e-9, "{}", p.pour_extra());
        // Without a cup the sprue runs to the top.
        let p = plan_for(&Asked { bottom_fill: false, funnel: false, ..asked() }, &m);
        assert!((p.pour_extra() - PI * 25.0 * 6.0).abs() < 1e-9, "{}", p.pour_extra());
    }

    #[test]
    fn a_high_point_under_the_parting_is_no_seam_trap_but_a_closed_one() {
        // Two posts, 20 and 12 tall, parted at 14.25: the shorter one's top is 2.25 under the
        // parting, closed in the bottom piece, not at the parting line.
        let mut m = cube([0.0, 0.0, 0.0], [10.0, 10.0, 20.0]);
        let short = cube([20.0, 0.0, 0.0], [30.0, 10.0, 12.0]);
        let shift = m.positions.len();
        m.positions.extend(short.positions);
        m.triangles.extend(short.triangles.iter().map(|t| t.map(|k| k + shift)));
        let op = Opening { frame: Frame::Z, parting: crate::geom::undercuts(&m, [0.0, 0.0, 1.0], 14.25), pull: "Z", tried: Vec::new() };
        let p = plan(&asked(), &m, &op, &ctx(), 1.0, [0.0; 3]).unwrap();
        assert_eq!(p.seam_traps, 0);
        assert_eq!(p.closed_traps.iter().map(|t| t.height).collect::<Vec<_>>(), [12.0]);
        // The taller one's top is vented as ever.
        assert_eq!(p.vents.len(), 1);
    }

    #[test]
    fn a_thin_piece_gets_no_pocket_and_a_longer_screw() {
        // A plate 4 thick parted in the middle with a 3 mm wall: each half is 5 tall.
        let m = cube([0.0, 0.0, 0.0], [40.0, 30.0, 4.0]);
        let p = plan_for(&Asked { wall: 3.0, bottom_fill: false, ..asked() }, &m);
        let s = p.screws.as_ref().unwrap();
        assert!(s.nut.is_none() && s.head.is_none(), "{s:?}");
        assert!(s.length >= 10.0 + 2.4);
    }

    #[test]
    fn pockets_end_on_the_layer_grid_as_each_piece_prints() {
        let m = cube([0.0, 0.0, 0.0], [40.0, 30.0, 20.0]);
        let p = plan_for(&asked(), &m);
        let s = p.screws.as_ref().unwrap();
        let (_, floor) = s.head.unwrap();
        let (_, ceiling) = s.nut.unwrap();
        let on_grid = |x: f64| ((x / 0.2) - (x / 0.2).round()).abs() < 1e-6;
        assert!(on_grid(p.top - floor), "{}", p.top - floor);
        assert!(on_grid(ceiling - p.bottom), "{}", ceiling - p.bottom);
    }
}
