//! The `ring-mold` entry (plan R3.3): a ring mould for a tire, to cast it in urethane.
//!
//! The tire is a body you pick (a tire from OmiWheels' `tire`, or any round body) or one drawn from
//! its sizes. The mould stands with the tire's axis up: a core that forms its inside, a base and a
//! lid that form its sidewalls and meet at its equator, or, split into two to four sectors, a ring
//! between them that forms its tread and opens outwards, so lugs that stop short of the middle come
//! free. Cone keys line the pieces up; pins in the base and the lid centre the core. The lid has a
//! pour gate with a cup and a ring of vents over the tire's top.
//!
//! The cast tire is solid: whatever the picked tire has inside (an insert's hollow, a bead's
//! channel) the casting fills, out to the tire's outer wall. Every piece prints without support:
//! the base as it lies and the lid turned over, each a bowl; the sectors standing on their feet, the
//! tread's ribs and lugs on their walls; the core on its end.

use super::mold::OPEN_INTO;
use super::{casting, custom_fields, form, mix_reply, note, picked_body, readme, round, round2, short, Ctx, Fit};
use crate::geom::{air_traps, fill_section, fill_volume, outer_wall, revolved, ring, ring_undercuts, round_axis, tread_band, Frame, RingUndercut};
use crate::materials::{self, Casting, Surface};
use omicore::kit;
use omicore::mesh::{add, scale, sub, Mesh};
use omicore::model::{Place, Run, V3};
use omicore::outline::{polygon, Piece as Shape, P};
use omicore::schema::{choice, flag, int, num, opt, pick, Entry, Opt, Params, When};
use omicore::sketch::Sketch;
use omicore::{Failure, Host};
use serde_json::{json, Value};
use std::f64::consts::PI;

const SOURCES: [Opt; 2] = [
    opt("body", "A tire you pick").tip("Any round body: a tire made by OmiWheels' Tire, or your own"),
    opt("numbers", "A tire by its sizes").tip("A tire drawn from its outside, width, inside and shoulders, with grooves round its tread"),
];

const SPLITS: [Opt; 4] = [
    opt("equator", "At the equator").image("pictures/split-equator.png").tip("A base and a lid that meet half way across the tread: the simplest, for treads whose lugs cross the middle"),
    opt("2", "Two sectors").image("pictures/split-2.png").tip("The tread in a ring of two sectors between the base and the lid, each pulled outwards"),
    opt("3", "Three sectors").image("pictures/split-3.png").tip("Three sectors: the usual for crawler lugs, which stop short of the middle"),
    opt("4", "Four sectors").image("pictures/split-4.png").tip("Four smaller sectors: for large tires and deep lugs"),
];

const CORES: [Opt; 3] = [
    opt("seat", "The bead seat").image("pictures/core-seat.png").tip("A printed core as wide as the tire's inside at its beads: the cast tire's inside is plain, the rim's bead seat"),
    opt("diameter", "A diameter").image("pictures/core-diameter.png").tip("A printed core of the diameter you give"),
    opt("rim", "A rim you pick").image("pictures/core-rim.png").tip("Your printed rim is the core: the tire is cast straight onto it. Urethane bonds to PLA; silicone needs the rim to lock it"),
];

const LAYOUTS: [Opt; 3] = [
    opt("assembled", "Assembled round the tire").tip("The pieces where they meet, round the tire"),
    opt("open", "Opened").tip("The lid and the core lifted, the sectors drawn outwards, the base where it is"),
    opt("print", "Laid out to print").tip("Each piece as it goes on the bed, in a row beside the tire"),
];

pub fn entry() -> Entry {
    let numbers = || When::Is("source", "numbers");
    let mut fields = vec![
        choice("source", "Tire", "body", &SOURCES).help("The tire to cast: one you pick in the design, or one drawn from its sizes").section("Tire").link(readme::RING),
        pick("part", "Tire to cast", &["body", "face"])
            .optional()
            .help("Click the tire: a round body whose axis lies along X, Y or Z, such as OmiWheels' tire. The mold is built round it where it is. Editing a ring mold, leave it empty to keep the same tire")
            .when(When::NoneOf("source", &["numbers"])),
        num("diameter", "Outside Ø (mm)", 85.0, 20.0, 300.0).help("The tire's diameter over its tread, in mm: 85 for a 1/10 buggy").when(numbers()),
        num("width", "Width (mm)", 35.0, 5.0, 150.0).help("The tire's width, in mm").when(numbers()),
        num("bore", "Inside Ø (mm)", 56.0, 8.0, 280.0).help("The tire's inside diameter, in mm: the rim's bead seat, 55.9 on a 2.2 in rim").when(numbers()),
        num("shoulder", "Shoulder radius (mm)", 4.0, 0.0, 20.0).help("How round the tread's edges are, in mm").when(numbers()),
        int("grooves", "Grooves round the tread", 3, 0, 8).help("V grooves 1.5 mm deep round the tread, evenly across it: 0 for a slick").when(numbers()),
        choice("split", "Split", "equator", &SPLITS).help("How the mold comes off the tread: a base and a lid that meet at the equator, or a ring of sectors between them").section("Mold").link(readme::RING),
        num("wall", "Wall round the tire (mm)", 6.0, 3.0, 20.0).help("The least mold round the tire, in mm; the keys sit in a band outside it"),
        choice("core", "Core", "seat", &CORES).help("What forms the tire's inside: a printed core, or your rim, cast onto"),
        num("core_d", "Core Ø (mm)", 50.0, 6.0, 280.0).help("The printed core's diameter, in mm: the cast tire's inside").when(When::Is("core", "diameter")),
        pick("rim", "Rim", &["body", "face"]).optional().help("Click the printed rim the tire is cast onto, standing where it fits the tire. Editing a ring mold, leave it empty to keep the same rim").when(When::Is("core", "rim")),
        int("keys", "Keys", 4, 3, 8).help("How many cone keys line up the base and the lid, or each sector with them (two a sector at least)").link(readme::KEYS),
        num("key_size", "Key size (mm)", 5.0, 3.0, 10.0).help("The keys' diameter at their base, in mm"),
        num("key_clearance", "Key clearance (mm, 0 = the printer's snug fit)", 0.0, 0.0, 0.5)
            .help("How much bigger than a key its socket is, on the diameter, in mm, on top of the printer's hole compensation. 0 takes the printer profile's snug fit"),
        num("gate", "Pour gate Ø (mm)", 8.0, 5.0, 15.0).help("The pour channel through the lid, in mm").section("Pouring").link(readme::POUR),
        int("vents", "Vents round the ring", 8, 2, 24).help("How many vents round the tire's top, evenly, beside the gate: the mold is full when urethane shows in every one"),
        num("vent_d", "Vent Ø (mm)", 1.5, 1.0, 3.0).help("The vents' diameter, in mm"),
        flag("funnel", "Pour cup", true).help("A cone over the gate to pour into; its sides lean no more than the printer's overhang limit"),
        choice("material", "Casting material", "vytaflex30", &super::casting_options(true, |_| true))
            .help("What you cast the tire in: urethane rubber of 30 to 40A for outdoor and crawler tires, 60A for carpet")
            .section("Material")
            .link(readme::MATERIALS),
    ];
    fields.extend(custom_fields());
    fields.extend([
        flag("compensate", "Make up the shrinkage", true).help("Grow the cavity by the material's shrinkage, so the tire comes out its size").link(readme::SHRINK),
        choice("layout", "Placement", "assembled", &LAYOUTS).help("Where the pieces go: round the tire, opened, or laid out to print").section("Placement").link(readme::PRINTING),
    ]);
    form("ring-mold", "Ring mold for tires", "Ring mold", false, fields)
}

/// The inputs, read and checked.
#[derive(Clone, Debug)]
pub struct Asked {
    pub numbers: Option<Numbers>,
    pub sectors: u32,
    pub wall: f64,
    pub core: Core,
    pub keys: u32,
    pub key_size: f64,
    pub key_clearance: f64,
    pub gate: f64,
    pub vents: u32,
    pub vent_d: f64,
    pub funnel: bool,
    pub material: Casting,
    pub compensate: bool,
    pub layout: &'static str,
}

/// A tire drawn from its sizes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Numbers {
    pub diameter: f64,
    pub width: f64,
    pub bore: f64,
    pub shoulder: f64,
    pub grooves: u32,
}

/// The core.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Core {
    Seat,
    Diameter(f64),
    Rim,
}

/// How deep and wide a groove round the tread is.
const GROOVE: (f64, f64) = (1.5, 3.0);

impl Numbers {
    /// The tire's section in (radius, height): its inside, its shoulders rounded, its grooves cut
    /// round the tread, counter-clockwise. Arcs as arcs.
    pub fn section(&self) -> Vec<Shape> {
        let (ri, ro, w) = (self.bore / 2.0, self.diameter / 2.0, self.width);
        let s = self.shoulder.min((ro - ri) / 2.0 - 0.5).min(w / 2.0 - 0.5).max(0.0);
        let (depth, wide) = GROOVE;
        let mut tread: Vec<P> = vec![[ro, s]];
        let n = self.grooves;
        for k in 0..n {
            let z = w * (k + 1) as f64 / (n + 1) as f64;
            tread.extend([[ro, z - wide / 2.0], [ro - depth, z], [ro, z + wide / 2.0]]);
        }
        tread.push([ro, w - s]);
        let mut out = vec![Shape::Line(vec![[ri, 0.0], [ro - s, 0.0]])];
        if s > 0.0 {
            out.push(Shape::Arc { c: [ro - s, s], a: [ro - s, 0.0], b: [ro, s] });
        }
        out.push(Shape::Line(tread));
        if s > 0.0 {
            out.push(Shape::Arc { c: [ro - s, w - s], a: [ro, w - s], b: [ro - s, w] });
        }
        out.push(Shape::Line(vec![[ro - s, w], [ri, w], [ri, 0.0]]));
        out
    }

    /// The section as points, its arcs in short steps: for the tire's mesh.
    pub fn points(&self) -> Vec<P> {
        let mut pts: Vec<P> = Vec::new();
        for piece in self.section() {
            let more: Vec<P> = match piece {
                Shape::Line(v) => v,
                Shape::Arc { c, a, b } => {
                    let (a0, a1) = ((a[1] - c[1]).atan2(a[0] - c[0]), (b[1] - c[1]).atan2(b[0] - c[0]));
                    let r = (a[0] - c[0]).hypot(a[1] - c[1]);
                    (0..=8).map(|k| [c[0] + r * (a0 + (a1 - a0) * k as f64 / 8.0).cos(), c[1] + r * (a0 + (a1 - a0) * k as f64 / 8.0).sin()]).collect()
                }
                _ => Vec::new(),
            };
            for p in more {
                if pts.last().is_none_or(|q: &P| (q[0] - p[0]).hypot(q[1] - p[1]) > 1e-9) {
                    pts.push(p);
                }
            }
        }
        if pts.len() > 1 && (pts[0][0] - pts[pts.len() - 1][0]).hypot(pts[0][1] - pts[pts.len() - 1][1]) < 1e-9 {
            pts.pop();
        }
        pts
    }
}

pub fn ask(p: &Params) -> Result<Asked, Failure> {
    let numbers = (p.choice("source") == "numbers").then(|| Numbers { diameter: p.num("diameter"), width: p.num("width"), bore: p.num("bore"), shoulder: p.num("shoulder"), grooves: p.int("grooves") });
    if let Some(n) = numbers {
        if n.bore + 2.0 * (GROOVE.0 + 2.0) >= n.diameter {
            return Err(Failure::Input("bore", format!("is {} mm: a tire {} across needs an inside at least {} mm smaller, for its rubber", n.bore, n.diameter, 2.0 * (GROOVE.0 + 2.0))));
        }
    }
    let core = match p.choice("core") {
        "diameter" => Core::Diameter(p.num("core_d")),
        "rim" => Core::Rim,
        _ => Core::Seat,
    };
    let sectors = match p.choice("split") {
        "2" => 2,
        "3" => 3,
        "4" => 4,
        _ => 0,
    };
    let layout = match p.choice("layout") {
        "open" => "open",
        "print" => "print",
        _ => "assembled",
    };
    Ok(Asked {
        numbers,
        sectors,
        wall: p.num("wall"),
        core,
        keys: p.int("keys"),
        key_size: p.num("key_size"),
        key_clearance: p.num("key_clearance"),
        gate: p.num("gate"),
        vents: p.int("vents"),
        vent_d: p.num("vent_d"),
        funnel: p.flag("funnel"),
        material: casting(p, "material")?,
        compensate: p.flag("compensate"),
        layout,
    })
}

/// What a piece is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Core,
    Base,
    Sector(u32),
    Lid,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RPiece {
    pub kind: Kind,
    pub stem: String,
    /// Its heights along the axis.
    pub z: (f64, f64),
}

/// The mould worked out, in the tire's frame: w up its axis, the origin on it.
#[derive(Clone, Debug)]
pub struct Plan {
    pub frame: Frame,
    /// The tire's radii and heights, the cavity grown by the shrinkage.
    pub inner: f64,
    pub outer: f64,
    pub z0: f64,
    pub z1: f64,
    /// The printed core's radius; none when a rim is the core.
    pub core: Option<f64>,
    /// The radius the fill and the pieces start from.
    pub hub: f64,
    pub r_out: f64,
    pub bottom: f64,
    pub top: f64,
    /// Where the base meets the ring or the lid, and the ring meets the lid.
    pub split: (f64, f64),
    pub sectors: u32,
    pub pieces: Vec<RPiece>,
    /// The keys: their angles at each joint, the radius they stand at, their base radius, height
    /// and socket gap.
    pub keys: Vec<f64>,
    pub key_at: f64,
    pub key_r: f64,
    pub key_h: f64,
    pub key_gap: f64,
    /// The core's pins: radius and height; the core's holes' radius, and whether one hole goes
    /// through it for both pins (a core too short for a hole in each end).
    pub pin: (f64, f64),
    pub pin_hole: f64,
    pub pin_through: bool,
    /// The gate and vents: the radius they stand at, the gate's angle, the vents' angles.
    pub ring_at: f64,
    pub gate_angle: f64,
    pub vents: Vec<f64>,
    pub gate_d: f64,
    pub vent_d: f64,
    /// Where the gate and each vent end, dropping from the top (w): [`OPEN_INTO`] into the
    /// casting's top under their middles, so that beside the cavity the lid stays whole.
    pub gate_end: f64,
    pub vent_ends: Vec<f64>,
    /// The pour cup: its radius at the top and its depth.
    pub funnel: Option<(f64, f64)>,
    /// The section the casting fills inside the tire, (radius, height), and what it adds to the
    /// tire's own volume, mm³: all of it but where it overlaps the tire, or a rim cast in.
    pub fill: Vec<P>,
    pub fill_volume: f64,
    /// What faces against each piece's pull on the casting.
    pub undercut: RingUndercut,
    pub warnings: Vec<String>,
}

/// The least plastic round a key or a hole, mm.
const MEAT: f64 = 1.7;


/// How close the ends of the lid's gate and vents may be and still be cut as one, mm.
const ENDS_ALIKE: f64 = 0.2;

/// `ends`, each moved down to the deepest end within [`ENDS_ALIKE`] above it (walking up from the
/// deepest), so ends a sloped or faceted top puts microns apart share one cut. Each still opens
/// into the casting, as deep as it was or deeper.
fn alike_ends(ends: &[f64]) -> Vec<f64> {
    let mut sorted = ends.to_vec();
    sorted.sort_by(f64::total_cmp);
    let mut groups: Vec<f64> = Vec::new();
    for e in sorted {
        if groups.last().is_none_or(|g| e - g > ENDS_ALIKE + 1e-9) {
            groups.push(e);
        }
    }
    ends.iter().map(|e| groups.iter().copied().filter(|g| *g <= e + 1e-9).fold(f64::NEG_INFINITY, f64::max)).collect()
}
/// The core's pins: the room past a pin's end in its hole, the gap between the two pins' ends in
/// a hole through the core, and the least a pin reaches in to centre it, mm.
const PIN_END: f64 = 0.4;
const PIN_GAP: f64 = 1.0;
const PIN_LEAST: f64 = 1.5;

/// Where the first sector starts, radians from u: off the seam a revolved tire has at 0 (and off
/// the quarter turns), where a cut face lying along the seam leaves the kernel an edge it refuses.
pub const SECTOR_START: f64 = 0.3;

/// Works the mould out round the cavity's mesh `m` (the tire grown by the shrinkage) in `frame`
/// (w along the tire's axis, its origin on it).
pub fn plan(a: &Asked, m: &Mesh, frame: Frame, ctx: &Ctx, stem: &str) -> Result<Plan, Failure> {
    let pr = &ctx.printer;
    let r = ring(m, &frame, [0.0, 0.0]).ok_or_else(|| Failure::Input("part", "has no mesh".into()))?;
    let (inner, outer, z0, z1) = (r.inner, r.outer, r.bottom, r.top);
    let mut warnings = Vec::new();
    let core = match a.core {
        Core::Seat => Some(inner),
        Core::Diameter(d) => {
            if d / 2.0 >= outer - 2.0 {
                return Err(Failure::Input("core_d", format!("is {d} mm: as wide as the tire ({:.1} mm across)", 2.0 * outer)));
            }
            if d / 2.0 > inner + 0.05 {
                warnings.push(format!("the core is wider than the tire's inside ({:.1} mm): the cast tire's inside is cut back to it", 2.0 * inner));
            }
            Some(d / 2.0)
        }
        Core::Rim => None,
    };
    let hub = core.unwrap_or((inner - 3.0).max(1.0));
    if let Some(c) = core {
        if c < 4.0 {
            return Err(Failure::Input("core", "leaves a core under 8 mm across: too thin to print and to pull".into()));
        }
    }
    let fit = if a.key_clearance > 0.0 { pr.hole_comp + a.key_clearance } else { ctx.fit(Fit::Snug) };
    let key_gap = fit / 2.0;
    let key_r = a.key_size / 2.0;
    let key_h = 0.7 * key_r;
    let band = a.wall.max(2.0 * (key_r + key_gap) + 2.0 * MEAT);
    let r_out = outer + band;
    let key_at = outer + band / 2.0;
    let bottom = round(z0 - a.wall);
    let top = round(z1 + a.wall);
    // Where it splits: the equator, or round the tread's band; none for sectors when the tread has
    // no band to stand round.
    let split_for = |sectors: u32| -> Option<(f64, f64)> {
        if sectors == 0 {
            let mid = round((z0 + z1) / 2.0);
            return Some((mid, mid));
        }
        let depth = (0.15 * (outer - inner)).max(1.0);
        match tread_band(m, &frame, [0.0, 0.0], outer, depth) {
            Some((s0, s1)) if s1 - s0 >= 2.0 => Some((round(s0.max(z0 + 1.0)), round(s1.min(z1 - 1.0)))),
            _ => None,
        }
    };
    let mut sectors = a.sectors;
    let split = match split_for(sectors) {
        Some(s) => s,
        None => {
            warnings.push("the tread has no band to split into sectors: the mold splits at the equator".into());
            sectors = 0;
            split_for(0).unwrap_or_default()
        }
    };
    // The pieces, bottom up.
    let mut pieces = Vec::new();
    if core.is_some() {
        pieces.push(RPiece { kind: Kind::Core, stem: format!("{stem} core"), z: (round(z0), round(z1)) });
    }
    pieces.push(RPiece { kind: Kind::Base, stem: format!("{stem} base"), z: (bottom, split.0) });
    for j in 0..sectors {
        pieces.push(RPiece { kind: Kind::Sector(j), stem: format!("{stem} sector {}", j + 1), z: split });
    }
    pieces.push(RPiece { kind: Kind::Lid, stem: format!("{stem} lid"), z: (split.1, top) });
    // The keys: round the joints, unevenly, so the lid goes on one way; with sectors, at least
    // two a sector, each sector's set apart from the others' so it fits its own place only.
    let mut keys = Vec::new();
    if sectors == 0 {
        let n = a.keys as usize;
        for k in 0..n {
            let step = 2.0 * PI / n as f64;
            keys.push((k as f64 + 0.5) * step + if k == 0 { 0.2 * step } else { 0.0 });
        }
    } else {
        let each = (a.keys as usize).div_ceil(sectors as usize).max(2);
        let width = 2.0 * PI / f64::from(sectors);
        for j in 0..sectors {
            let shift = 0.06 * f64::from(j) / f64::from(sectors);
            for i in 0..each {
                keys.push(SECTOR_START + width * (f64::from(j) + (i as f64 + 0.5) / each as f64 + shift));
            }
        }
    }
    // The core's pins and the holes they go in: a hole in each end, the bottom one ended with a 90°
    // cone as the core prints on that end, when the core is long enough for both with plastic
    // between them; else one hole through it, each pin reaching in short of half way.
    let pin_r = core.map_or(0.0, |c| (0.15 * c).clamp(2.0, 5.0));
    let pin_hole = pin_r + ctx.fit(Fit::Snug) / 2.0;
    let length = z1 - z0;
    let pin_h = (length / 4.0).clamp(3.0, 8.0);
    let pin_through = 2.0 * (pin_h + PIN_END) + kit::end_cone_height(pin_hole) + MEAT > length;
    let pin_h = if pin_through { pin_h.min((length - PIN_GAP) / 2.0) } else { pin_h };
    if core.is_some() && pin_h < PIN_LEAST {
        let field = if a.numbers.is_some() { "width" } else { "part" };
        return Err(Failure::Input(field, format!("is {length:.1} mm wide: too narrow for the pins that centre the core, which take {:.1} mm", 2.0 * PIN_LEAST + PIN_GAP)));
    }
    // The gate and the vents round the tire's top.
    let traps = air_traps(m, frame.w, split.1 + 0.3, 3.0, 4);
    let ring_at = match traps.first() {
        Some(t) => {
            let l = frame.local(t.at);
            let near = l[0].hypot(l[1]);
            ((near + t.reach / 2.0) / 2.0).clamp(hub + a.gate / 2.0 + 1.0, (outer - a.gate / 2.0 - 1.0).max(hub + a.gate / 2.0 + 1.0))
        }
        None => (hub + outer) / 2.0,
    };
    let gate_angle = 0.0;
    let vents: Vec<f64> = (1..=a.vents).map(|k| 2.0 * PI * f64::from(k) / f64::from(a.vents + 1)).collect();
    let funnel = if a.funnel {
        let lean = (kit::countersink_fallback(pr.overhang) / 2.0).to_radians();
        let room = (r_out - ring_at - MEAT).min(a.gate);
        let depth = ((room - a.gate / 2.0) / lean.tan()).min(top - z1 - 1.0);
        let r_top = a.gate / 2.0 + depth * lean.tan();
        (depth >= 1.0).then_some((round(r_top), round(depth)))
    } else {
        None
    };
    // What the casting fills inside the tire, from the core out to its outer wall.
    let step = ((z1 - z0) / 200.0).max(0.25);
    let n = ((z1 - z0) / step).ceil() as usize;
    let zs: Vec<f64> = (0..=n).map(|k| z0 + step * k as f64).collect();
    let walls = outer_wall(m, &frame, [0.0, 0.0], &zs);
    let fill = fill_section(hub, z0, step, &walls, 0.3);
    // A rim cast onto stands where the tire's inside is: the fill from the hub out to it is the
    // rim's room, not the casting's.
    let from = if a.core == Core::Rim { inner } else { hub };
    let fill_volume = fill_volume(m, &frame, [0.0, 0.0], &fill, from, step / 4.0);
    // Where the gate and the vents end: half a millimetre into the casting's top under each one's
    // middle, the tire's (the first surface down from over the lid) or the fill's inside it, as
    // the mold's sprue and vents do; through the lid where nothing of the casting lies under it.
    let ends_at = |angle: f64| -> f64 {
        let c = Plan::at(angle, ring_at);
        let over = top + 1.0;
        let tire = m.ray(frame.world([c[0], c[1], over]), scale(frame.w, -1.0), None).map(|d| over - d);
        let filled = fill.iter().filter(|q| q[0] >= ring_at - 1e-9).map(|q| q[1]).reduce(f64::max);
        tire.into_iter().chain(filled).reduce(f64::max).map_or(split.1, |z| round(z - OPEN_INTO))
    };
    // Ends within ENDS_ALIKE of each other are cut as one, to the deepest of them, so a sloped
    // or faceted top doesn't give each hole a sketch and a cut of its own (two host calls each).
    let raw: Vec<f64> = std::iter::once(gate_angle).chain(vents.iter().copied()).map(ends_at).collect();
    let alike = alike_ends(&raw);
    let (gate_end, vent_ends) = (alike[0], alike[1..].to_vec());
    // What catches the base and the lid as they pull off along the axis, and the sectors as they
    // pull outwards: a tread's grooves, or lugs that stop short of the split. A rigid casting
    // can't come out past them; a rubber stretches out of shallow ones.
    let caught = |sectors: u32, split: (f64, f64)| ring_undercuts(m, &frame, &fill, from, split, sectors, SECTOR_START);
    let undercut = caught(sectors, split);
    if undercut.total() > 1.0 {
        let frees = [0, 2, 3, 4].into_iter().filter(|n| *n != sectors).find(|n| split_for(*n).is_some_and(|s| caught(*n, s).total() <= 1.0));
        let fix = match frees {
            Some(0) => "Split: At the equator frees it".to_string(),
            Some(n) => format!("Split: {n} sectors frees it"),
            None => "no split frees it".to_string(),
        };
        let which: Vec<String> = [(undercut.base, "the base"), (undercut.sectors, "the sectors"), (undercut.lid, "the lid")].iter().filter(|(area, _)| *area > 1.0).map(|(area, piece)| format!("{piece} ({area:.0} mm²)")).collect();
        let which = which.join(" and ");
        if a.material.family.is_rigid() {
            return Err(Failure::Input("split", format!("leaves the tire facing against the pull of {which}: {}, rigid, can't come out of them. {fix}, or cast a urethane rubber", a.material.name)));
        }
        warnings.push(format!("the tire faces against the pull of {which} (grooves, or lugs short of the split): {} stretches out of shallow ones, but tears on deep ones. {fix}", a.material.name));
    }
    Ok(Plan {
        frame,
        inner,
        outer,
        z0,
        z1,
        core,
        hub,
        r_out,
        bottom,
        top,
        split,
        sectors,
        pieces,
        keys,
        key_at,
        key_r,
        key_h,
        key_gap,
        pin: (pin_r, pin_h),
        pin_hole,
        pin_through,
        ring_at,
        gate_angle,
        vents,
        gate_d: a.gate,
        vent_d: a.vent_d,
        gate_end,
        vent_ends,
        funnel,
        fill,
        fill_volume,
        undercut,
        warnings,
    })
}

impl Plan {
    /// The keys at the joints a piece meets: (angle, its top joint?) for those on its faces. A
    /// sector's keys are its own.
    fn sector_keys(&self, j: u32) -> Vec<f64> {
        let width = 2.0 * PI / f64::from(self.sectors.max(1));
        let (a0, a1) = (SECTOR_START + width * f64::from(j), SECTOR_START + width * f64::from(j + 1));
        self.keys.iter().copied().filter(|a| *a >= a0 && *a < a1).collect()
    }

    /// A point (u, v) at `angle` and `radius`.
    fn at(angle: f64, radius: f64) -> [f64; 2] {
        [radius * angle.cos(), radius * angle.sin()]
    }

    /// Where each piece's print face is: (u, v, w) in the frame, well inside the face it prints
    /// on, clear of its holes and keys.
    pub fn print_point(&self, piece: &RPiece) -> [f64; 3] {
        let band = (self.outer + self.r_out) / 2.0;
        match piece.kind {
            Kind::Core => {
                let c = self.core.unwrap_or(self.hub);
                let p = Plan::at(0.0, (self.pin_hole + c) / 2.0);
                [p[0], p[1], piece.z.0]
            }
            // The base's bottom is whole.
            Kind::Base => [0.0, 0.0, piece.z.0],
            Kind::Sector(j) => {
                let width = 2.0 * PI / f64::from(self.sectors);
                // Half way between its keys at the middle of its foot's band.
                let keys = self.sector_keys(j);
                let mid = SECTOR_START + width * (f64::from(j) + 0.5);
                let angle = if keys.len() >= 2 { (keys[0] + keys[1]) / 2.0 } else { mid };
                let p = Plan::at(angle, band);
                [p[0], p[1], piece.z.0]
            }
            Kind::Lid => {
                // On its top, over the key band, between two keys, away from the gate and vents.
                let angle = if self.keys.len() >= 2 { (self.keys[0] + self.keys[1]) / 2.0 } else { PI };
                let p = Plan::at(angle, band);
                [p[0], p[1], piece.z.1]
            }
        }
    }
}

/// A sector's outline: between angles `a0` and `a1`, from radius `r0` out to `r1`. An arc runs
/// counter-clockwise from its first end, so the inner one is drawn from `a0` too.
fn sector(a0: f64, a1: f64, r0: f64, r1: f64) -> Vec<Shape> {
    let p = |a: f64, r: f64| [round(r * a.cos()), round(r * a.sin())];
    vec![
        Shape::Line(vec![p(a0, r0), p(a0, r1)]),
        Shape::Arc { c: [0.0, 0.0], a: p(a0, r1), b: p(a1, r1) },
        Shape::Line(vec![p(a1, r1), p(a1, r0)]),
        Shape::Arc { c: [0.0, 0.0], a: p(a0, r0), b: p(a1, r0) },
    ]
}

/// Where each piece goes: as built, opened, or laid out to print.
fn placements(plan: &Plan, layout: &str, beside: f64) -> Vec<Place> {
    let f = plan.frame;
    let height = plan.top - plan.bottom;
    let mut x = beside;
    plan.pieces
        .iter()
        .map(|piece| match layout {
            "open" => match piece.kind {
                Kind::Lid => Place::shift(scale(f.w, 0.7 * height + 10.0)),
                Kind::Core => Place::shift(scale(f.w, 1.5 * height + 20.0)),
                Kind::Sector(j) => {
                    let mid = SECTOR_START + 2.0 * PI / f64::from(plan.sectors) * (f64::from(j) + 0.5);
                    let d = Plan::at(mid, 18.0);
                    Place::shift(add(scale(f.u, d[0]), scale(f.v, d[1])))
                }
                Kind::Base => Place::HOME,
            },
            "print" => {
                // The frame turned onto the world's axes (the lid over), then moved so the
                // tire's axis stands at x beside the last piece and the piece's foot on the bed.
                let flip = piece.kind == Kind::Lid;
                let reach = if piece.kind == Kind::Core { plan.core.unwrap_or(plan.hub) } else { plan.r_out };
                let (w_lo, w_hi) = piece.z;
                let target = [x + reach, 0.0, if flip { w_hi } else { -w_lo }];
                x += 2.0 * reach + 10.0;
                let laid = f.laid(flip, [0.0; 3]);
                Place { at: sub(target, laid.point(f.o)), ..laid }
            }
            _ => Place::HOME,
        })
        .collect()
}

/// The commands that build one piece where `place` puts it.
#[allow(clippy::too_many_arguments)]
fn build_piece(run: &mut Run, plan: &Plan, piece: &RPiece, place: &Place, tire: &str, rim: Option<&str>, scale_by: f64, centre: V3) -> Result<Value, Failure> {
    let f = plan.frame.placed(place);
    let (_, name) = run.part(&piece.stem)?;
    let circle = |r: f64| Shape::Circle { c: [0.0, 0.0], r: round(r) };
    let sk = |run: &mut Run, label: &str, plane, shapes: &[Shape]| run.sketch(&Sketch::of(format!("{name} {label} sketch"), plane, shapes));
    let extrude = |run: &mut Run, label: &str, s: Value, d: Option<f64>, negative: bool, op: &str, target: Option<&str>, taper: Option<f64>| -> Result<String, Failure> {
        let feature = if label.is_empty() { name.clone() } else { format!("{name} {label}") };
        let mut args = json!({"sketch": s, "operation": op, "name": feature});
        match d {
            Some(d) => args["distance"] = json!(round(d)),
            None => args["through_all"] = json!(true),
        }
        if negative {
            args["direction"] = json!("negative");
        }
        if let Some(t) = taper {
            args["taper"] = json!(t);
        }
        match target {
            Some(t) => args["targets"] = json!([t]),
            None => args["body_name"] = json!(name),
        }
        run.feature("solid.extrude", args)
    };
    let (z0, z1) = piece.z;
    // The piece's block.
    let shapes: Vec<Shape> = match piece.kind {
        Kind::Core => vec![circle(plan.core.unwrap_or(plan.hub))],
        Kind::Sector(j) => {
            let w = 2.0 * PI / f64::from(plan.sectors);
            sector(SECTOR_START + w * f64::from(j), SECTOR_START + w * f64::from(j + 1), plan.hub, plan.r_out)
        }
        _ => vec![circle(plan.r_out)],
    };
    let s = sk(run, "block", f.level(z0), &shapes)?;
    let body = extrude(run, "", s, Some(z1 - z0), false, "new", None, None)?;
    let body_ref = body.clone();
    let target = Some(body_ref.as_str());
    if piece.kind == Kind::Core && plan.pin_through {
        // One hole through it for both pins: it prints standing, nothing over it.
        let s = sk(run, "pin holes", f.level(z0), &[circle(plan.pin_hole)])?;
        extrude(run, "pin hole", s, None, false, "cut", target, None)?;
    } else if piece.kind == Kind::Core {
        // Holes for the pins at both ends: the bottom one's end a 90° cone, as it prints on the bed.
        let depth = plan.pin.1 + PIN_END;
        let s = sk(run, "pin holes", f.level(z0), &[circle(plan.pin_hole)])?;
        extrude(run, "pin hole", s, Some(depth), false, "cut", target, None)?;
        run.feature("solid.cone", json!({"radius": round(plan.pin_hole), "height": round(kit::end_cone_height(plan.pin_hole)), "base": super::v3(f.world([0.0, 0.0, z0 + depth])), "axis": f.w.map(round), "operation": "cut", "targets": [body], "name": format!("{name} pin hole end")}))?;
        let s = sk(run, "top pin hole", f.level(z1), &[circle(plan.pin_hole)])?;
        extrude(run, "top pin hole", s, Some(depth), true, "cut", target, None)?;
    } else {
        // The cavity: a copy of the tire moved where the piece is built and grown by the
        // shrinkage, the fill inside it, and the rim when it is the core. Each copy is named as
        // SolidCraft named it: an edit keeps the name the copy had.
        let mut moved = json!({"bodies": [tire], "copy": true, "name": format!("{name} cast shape copy"), "body_name": format!("{name} cast shape")});
        if !place.is_home() {
            moved["matrix"] = json!(place.matrix());
        }
        let copy = run.beside("solid.move", moved)?;
        if scale_by > 1.0 + 1e-9 {
            run.beside("solid.scale", json!({"bodies": [copy], "factor": scale_by, "origin": super::v3(place.point(centre)), "name": format!("{name} shrinkage")}))?;
        }
        run.feature("solid.combine", json!({"target": body, "tools": [copy], "keep_tools": false, "operation": "cut", "name": format!("{name} cavity")}))?;
        // The fill, where it reaches past the core within this piece's heights.
        let fills = plan.fill.iter().any(|q| q[0] > plan.hub + 0.01 && q[1] >= z0 - 1e-9 && q[1] <= z1 + 1e-9);
        if plan.fill.len() >= 3 && fills {
            let fill: Vec<P> = plan.fill.iter().map(|p| [round(p[0]), round(p[1])]).collect();
            let s = sk(run, "fill", f.axial([0.0, 0.0]), &[polygon(&fill)])?;
            run.feature("solid.revolve", json!({"sketch": s, "axis": "y", "operation": "cut", "targets": [body], "name": format!("{name} fill")}))?;
        }
        if let Some(rim) = rim {
            let mut moved = json!({"bodies": [rim], "copy": true, "name": format!("{name} rim shape copy"), "body_name": format!("{name} rim shape")});
            if !place.is_home() {
                moved["matrix"] = json!(place.matrix());
            }
            let copy = run.beside("solid.move", moved)?;
            run.feature("solid.combine", json!({"target": body, "tools": [copy], "keep_tools": false, "operation": "cut", "name": format!("{name} rim")}))?;
        }
    }
    // The core's room in the base and the lid, and their pins.
    if let (Some(c), Kind::Base | Kind::Lid) = (plan.core, piece.kind) {
        let base = piece.kind == Kind::Base;
        let (from, to) = if base { (plan.z0, z1) } else { (z0, plan.z1) };
        if to > from {
            let s = sk(run, "core room", f.level(from), &[circle(c)])?;
            extrude(run, "core room", s, Some(to - from), false, "cut", target, None)?;
        }
        let (pin_r, pin_h) = plan.pin;
        let (level, negative) = if base { (plan.z0, false) } else { (plan.z1, true) };
        let s = sk(run, "pin", f.level(level), &[circle(pin_r)])?;
        extrude(run, "pin", s, Some(pin_h), negative, "join", target, None)?;
    }
    // Keys: cones on a piece's top joint, sockets in its bottom joint.
    let gap = plan.key_gap;
    let my_keys: Vec<f64> = match piece.kind {
        Kind::Sector(j) => plan.sector_keys(j),
        _ => plan.keys.clone(),
    };
    let cones = |angles: &[f64], r: f64| -> Vec<Shape> { angles.iter().map(|a| Shape::Circle { c: Plan::at(*a, plan.key_at).map(round), r: round(r) }).collect() };
    let joint_above = matches!(piece.kind, Kind::Base | Kind::Sector(_));
    let joint_below = matches!(piece.kind, Kind::Sector(_) | Kind::Lid);
    if joint_above && !my_keys.is_empty() {
        let s = sk(run, "keys", f.level(z1), &cones(&my_keys, plan.key_r))?;
        extrude(run, "keys", s, Some(plan.key_h), false, "join", target, Some(-45.0))?;
    }
    if joint_below && !my_keys.is_empty() {
        let s = sk(run, "key sockets", f.level(z0), &cones(&my_keys, plan.key_r + gap))?;
        extrude(run, "key sockets", s, Some(plan.key_h + gap), false, "cut", target, Some(-45.0))?;
    }
    // The lid's gate, vents and pour cup: down into the cavity, each only as far as it ends, those
    // that end as deep in one cut.
    if piece.kind == Kind::Lid {
        let mut holes = vec![(plan.gate_end, Shape::Circle { c: Plan::at(plan.gate_angle, plan.ring_at).map(round), r: round(plan.gate_d / 2.0) })];
        holes.extend(plan.vents.iter().zip(&plan.vent_ends).map(|(a, end)| (*end, Shape::Circle { c: Plan::at(*a, plan.ring_at).map(round), r: round(plan.vent_d / 2.0) })));
        let mut ends: Vec<f64> = holes.iter().map(|h| h.0).collect();
        ends.sort_by(|a, b| b.total_cmp(a));
        ends.dedup();
        for (k, end) in ends.iter().enumerate() {
            let label = if k == 0 { "gate and vents".to_string() } else { format!("gate and vents {}", k + 1) };
            let shapes: Vec<Shape> = holes.iter().filter(|h| h.0 == *end).map(|h| h.1.clone()).collect();
            let s = sk(run, &label, f.level(z1), &shapes)?;
            extrude(run, &label, s, Some(z1 - end), true, "cut", target, None)?;
        }
        if let Some((r_top, depth)) = plan.funnel {
            let lean = (r_top - plan.gate_d / 2.0) / depth;
            let c = Plan::at(plan.gate_angle, plan.ring_at);
            run.feature(
                "solid.cone",
                json!({"radius": round(r_top + 0.5 * lean), "top_radius": round(plan.gate_d / 2.0), "height": round(-(depth + 0.5)), "base": super::v3(f.world([c[0], c[1], z1 + 0.5])), "axis": f.w.map(round), "operation": "cut", "targets": [body], "name": format!("{name} pour cup")}),
            )?;
        }
    }
    let p = plan.print_point(piece);
    run.print_face(f.world(p))?;
    let prints = match piece.kind {
        Kind::Core => "standing on its end",
        Kind::Base => "as it lies, its parting face up",
        Kind::Sector(_) => "standing on its foot, the tread on its inner wall",
        Kind::Lid => "turned over, its top on the bed",
    };
    Ok(json!({"piece": name, "body": body, "prints": prints}))
}

pub fn build(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let a = ask(p)?;
    let ctx = Ctx::read(host, true)?;
    // The tire: picked, or drawn from its sizes (then built first, round Z at the origin).
    let (tire_name, mesh, volume, made_here) = match a.numbers {
        Some(n) => {
            let pts = n.points();
            let mesh = revolved(&pts, 96);
            let name = format!("Cast tire {} x {}", short(n.diameter), short(n.width));
            let v = mesh.volume();
            (name, mesh, v, Some(n))
        }
        None => {
            let name = picked_body(p, "part")?.ok_or_else(|| Failure::Input("part", "pick the tire to cast".into()))?;
            let body = super::read_body(host, "part", &name)?;
            (name, body.mesh, body.volume, None)
        }
    };
    let rim = match a.core {
        Core::Rim => Some(picked_body(p, "rim")?.ok_or_else(|| Failure::Input("rim", "pick the rim the tire is cast onto".into()))?),
        _ => None,
    };
    let (lo, hi) = mesh.bounds().ok_or_else(|| Failure::Input("part", "has no mesh".into()))?;
    let (axis, centre) = round_axis(lo, hi).ok_or_else(|| Failure::Input("part", "is not round about X, Y or Z: lay the tire's axis along one of them".into()))?;
    let s = if a.compensate { materials::shrink_scale(&[a.material.shrink.to_make_up()]) } else { 1.0 };
    let cavity = Mesh { positions: mesh.positions.iter().map(|&q| add(centre, scale(sub(q, centre), s))).collect(), triangles: mesh.triangles.clone() };
    // The tire's frame: w up its axis, the origin on the axis level with the design's origin.
    let base = Frame::along(axis);
    let on_axis = sub(centre, scale(base.w, omicore::mesh::dot(centre, base.w)));
    let frame = Frame { o: on_axis, ..base };
    let stem = format!("{tire_name} ring mold");
    let plan = plan(&a, &cavity, frame, &ctx, &stem)?;
    let places = placements(&plan, a.layout, hi[0] + plan.r_out + 20.0);
    let mut stems: Vec<String> = plan.pieces.iter().map(|p| p.stem.clone()).collect();
    if made_here.is_some() {
        stems.insert(0, tire_name.clone());
    }
    let mut run = Run::start_in_design(host, &stems, "XY")?.previewing(ctx.preview);
    // A tire by numbers: its section revolved round Z.
    let mut tire_body = tire_name.clone();
    if let Some(n) = made_here {
        let (_, name) = run.part(&tire_name)?;
        let s = run.sketch(&Sketch::of(format!("{name} section"), Frame::Z.axial([0.0, 0.0]), &n.section()))?;
        tire_body = run.feature("solid.revolve", json!({"sketch": s, "axis": "y", "operation": "new", "name": name, "body_name": name}))?;
    }
    let mut built = Vec::new();
    for (i, (piece, place)) in plan.pieces.iter().zip(&places).enumerate() {
        run.progress(i as f32 / plan.pieces.len() as f32, &piece.stem);
        built.push(build_piece(&mut run, &plan, piece, place, &tire_body, rim.as_deref(), s, centre)?);
    }
    // The casting: the tire, and what it fills inside.
    let cast = volume * s.powi(3) + plan.fill_volume;
    let pour = cast + PI * (plan.gate_d / 2.0).powi(2) * (plan.top - plan.z1) + plan.vents.len() as f64 * PI * (plan.vent_d / 2.0).powi(2) * (plan.top - plan.z1);
    let surface = Surface::printed(&ctx.printer.material);
    let pairing = materials::pair(&a.material, surface);
    let world = |d: V3| d.map(|c| (c * 1e6).round() / 1e6 + 0.0);
    let mut out = json!({
        "tire": tire_name,
        "axis": world(plan.frame.w),
        "tire_mm": {"outside": round2(2.0 * plan.outer), "inside": round2(2.0 * plan.inner), "width": round2(plan.z1 - plan.z0)},
        "split": if plan.sectors == 0 { "equator".to_string() } else { format!("{} sectors", plan.sectors) },
        "undercut_mm2": {"base": round2(plan.undercut.base), "sectors": round2(plan.undercut.sectors), "lid": round2(plan.undercut.lid)},
        "core": match (a.core, plan.core) { (Core::Rim, _) => json!({"rim": rim}), (_, Some(c)) => json!({"diameter_mm": round2(2.0 * c)}), _ => Value::Null },
        "mold_mm": {"diameter": round2(2.0 * plan.r_out), "height": round2(plan.top - plan.bottom)},
        "pieces": built,
        "keys": {"count": plan.keys.len(), "size_mm": a.key_size, "socket_gap_mm": round2(plan.key_gap)},
        "gate_mm": plan.gate_d,
        "vents": {"count": plan.vents.len(), "diameter_mm": plan.vent_d, "radius_mm": round2(plan.ring_at)},
        "cast_volume_cm3": round2(cast / 1000.0),
        "pour_volume_cm3": round2(pour / 1000.0),
        "mix": mix_reply(&a.material, pour),
        "shrinkage": {"material": a.material.shrink.describe(), "cavity_scale": (s * 1e6).round() / 1e6},
        "pairing": {"mold": surface.name(), "verdict": pairing.verdict.name(), "release": pairing.release, "notes": pairing.notes},
        "safety": materials::safety(&a.material),
        "settings": ctx.describe(),
    });
    let mut notes = vec![
        "brush release on every piece before each pour: urethane bonds to printed plastic".to_string(),
        "stack the mold on the base, the core on its pin, then the sectors or the lid; hold it with strong rubber bands or a strap round the sectors, and pour slowly into the gate until urethane rises in every vent".to_string(),
        "RC tires: 30 to 40A urethane for outdoor and crawler tires, 60A for carpet; a matt (unpolished) mold gives more grip than a glassy one".to_string(),
    ];
    if a.core == Core::Rim {
        notes.push("cast onto the rim: urethane bonds to PLA, so leave the rim bare where the tire meets it and release the rest of the mold".into());
    }
    if plan.fill.len() >= 3 {
        notes.push("the cast tire is solid: its insert's hollow and the space between its beads are filled out to its outer wall".into());
    }
    note(&mut out, "notes", notes);
    let mut warnings = plan.warnings.clone();
    warnings.extend(pairing.warnings);
    note(&mut out, "warnings", warnings);
    run.finish(&mut out)?;
    Ok(out)
}

#[cfg(test)]
mod tests {

    #[test]
    fn ends_a_sloped_top_puts_microns_apart_share_one_cut() {
        // Facets a few hundredths apart join the deepest; one 0.8 mm higher keeps its own cut.
        let ends = [5.0, 5.05, 5.1, 5.8, 4.95, 5.000001];
        assert_eq!(super::alike_ends(&ends), vec![4.95, 4.95, 4.95, 5.8, 4.95, 4.95]);
        // No end moves up, and none moves down more than ENDS_ALIKE, step by step.
        let ramp: Vec<f64> = (0..25).map(|k| 3.0 + 0.01 * k as f64).collect();
        let joined = super::alike_ends(&ramp);
        assert!(joined.iter().zip(&ramp).all(|(j, e)| *j <= *e + 1e-12 && e - j <= super::ENDS_ALIKE + 1e-9));
        let mut distinct = joined.clone();
        distinct.dedup();
        assert_eq!(distinct.len(), 2, "{joined:?}");
    }
    use super::*;
    use omicore::settings::{Printer, Scale};

    fn ctx() -> Ctx {
        Ctx { printer: Printer::default(), scale: Scale::DEFAULT, preview: false }
    }

    fn asked(sectors: u32) -> Asked {
        Asked {
            numbers: None,
            sectors,
            wall: 6.0,
            core: Core::Seat,
            keys: 4,
            key_size: 5.0,
            key_clearance: 0.0,
            gate: 8.0,
            vents: 8,
            vent_d: 1.5,
            funnel: true,
            material: *materials::find("vytaflex30").unwrap(),
            compensate: true,
            layout: "assembled",
        }
    }

    fn buggy() -> Numbers {
        Numbers { diameter: 85.0, width: 35.0, bore: 56.0, shoulder: 4.0, grooves: 3 }
    }

    #[test]
    fn a_tire_by_its_sizes_is_a_closed_section_with_its_grooves() {
        let pts = buggy().points();
        // The inside at 28, the tread at 42.5, three V grooves 1.5 deep.
        assert!(pts.iter().all(|p| p[0] >= 28.0 - 1e-9 && p[0] <= 42.5 + 1e-9 && p[1] >= 0.0 && p[1] <= 35.0));
        let grooves = pts.iter().filter(|p| (p[0] - 41.0).abs() < 1e-9).count();
        assert_eq!(grooves, 3);
        let m = revolved(&pts, 96);
        assert!(m.volume() > 0.0);
        let r = ring(&m, &Frame::Z, [0.0, 0.0]).unwrap();
        assert!((r.outer - 42.5).abs() < 1e-6 && (r.inner - 28.0).abs() < 0.01 && r.top == 35.0);
    }

    #[test]
    fn an_equator_mold_is_a_core_a_base_and_a_lid() {
        let m = revolved(&buggy().points(), 96);
        let p = plan(&asked(0), &m, Frame::Z, &ctx(), "Tire ring mold").unwrap();
        let kinds: Vec<Kind> = p.pieces.iter().map(|x| x.kind).collect();
        assert_eq!(kinds, [Kind::Core, Kind::Base, Kind::Lid]);
        assert_eq!(p.split, (17.5, 17.5));
        assert!((p.core.unwrap() - 28.0).abs() < 0.01);
        // The keys stand in a band outside the wall, room for them and plastic round them.
        assert!(p.r_out - p.outer >= 6.0 && p.key_at > p.outer + p.key_r + p.key_gap);
        assert_eq!(p.keys.len(), 4);
        // The gate and vents over the tire's top, between the core and the tread.
        assert!(p.ring_at > 28.0 && p.ring_at < 42.5, "{}", p.ring_at);
        assert_eq!(p.vents.len(), 8);
        // A solid tire needs no fill.
        assert!(p.fill.is_empty());
    }

    #[test]
    fn sectors_split_round_the_tread_with_keys_in_each() {
        let m = revolved(&buggy().points(), 96);
        let p = plan(&asked(3), &m, Frame::Z, &ctx(), "Tire ring mold").unwrap();
        assert_eq!(p.sectors, 3);
        assert_eq!(p.pieces.len(), 1 + 1 + 3 + 1);
        // The band lies inside the tire's height, the base and the lid each holding some of it.
        assert!(p.split.0 > p.z0 && p.split.1 < p.z1 && p.split.0 < p.split.1, "{:?}", p.split);
        // Two keys a sector, each sector's own.
        for j in 0..3 {
            assert_eq!(p.sector_keys(j).len(), 2);
        }
        let offsets: Vec<f64> = (0..3).map(|j| p.sector_keys(j)[0] - 2.0 * PI / 3.0 * f64::from(j)).collect();
        assert!((offsets[0] - offsets[1]).abs() > 1e-3, "sectors fit their own places only");
    }

    #[test]
    fn every_print_face_point_is_clear() {
        let m = revolved(&buggy().points(), 96);
        for sectors in [0, 2, 4] {
            let p = plan(&asked(sectors), &m, Frame::Z, &ctx(), "T").unwrap();
            for piece in &p.pieces {
                let q = p.print_point(piece);
                let r = q[0].hypot(q[1]);
                match piece.kind {
                    Kind::Core => assert!(r > p.pin_hole + 1.0 && r < p.core.unwrap() - 1.0),
                    Kind::Base => assert_eq!(r, 0.0),
                    _ => {
                        // In the key band, between the keys.
                        assert!(r > p.outer + 1.0 && r < p.r_out - 1.0, "{r}");
                        let angle = q[1].atan2(q[0]).rem_euclid(2.0 * PI);
                        for k in &p.keys {
                            let d = (angle - k).abs().min(2.0 * PI - (angle - k).abs()) * r;
                            assert!(d > p.key_r + p.key_gap + 1.0, "{sectors}: {:?} at {d}", piece.kind);
                        }
                        // And off the gate's and vents' circle.
                        assert!(r - p.ring_at > p.gate_d / 2.0 + 1.0);
                    }
                }
            }
        }
    }

    #[test]
    fn grooves_round_the_tread_catch_a_mold_split_at_the_equator() {
        // Three V grooves, 1.5 deep and 3 wide: pulled along the axis, the base catches on the
        // lower flanks of the two in its half, the lid on the upper flanks of the two in its; each
        // flank is pi (42.5 + 41) 1.5 √2 = 556.5 mm².
        let m = revolved(&buggy().points(), 96);
        let p = plan(&asked(0), &m, Frame::Z, &ctx(), "T").unwrap();
        assert!((p.undercut.base - 1112.7).abs() < 2.0 && (p.undercut.lid - 1112.7).abs() < 2.0 && p.undercut.sectors == 0.0, "{:?}", p.undercut);
        assert!(p.warnings.iter().any(|w| w.starts_with("the tire faces against the pull of the base (1112 mm²) and the lid (1112 mm²)") && w.ends_with("Split: 2 sectors frees it")), "{:?}", p.warnings);
        // Sectors pull outwards, off the grooves' flanks, and the base and the lid hold only the
        // shoulders' edges.
        for sectors in [2, 3, 4] {
            let p = plan(&asked(sectors), &m, Frame::Z, &ctx(), "T").unwrap();
            assert!(p.undercut.total() < 1e-9, "{sectors}: {:?}", p.undercut);
        }
        // A slick tire has none.
        let slick = revolved(&Numbers { grooves: 0, ..buggy() }.points(), 96);
        assert!(plan(&asked(0), &slick, Frame::Z, &ctx(), "T").unwrap().undercut.total() < 1e-9);
        // A rigid casting can't come out of the grooves: refused, naming the split that frees it.
        let rigid = Asked { material: *materials::find("smoothcast300").unwrap(), ..asked(0) };
        match plan(&rigid, &m, Frame::Z, &ctx(), "T") {
            Err(Failure::Input("split", why)) => assert!(why.contains("Smooth-Cast 300, rigid") && why.contains("Split: 2 sectors frees it"), "{why}"),
            other => panic!("{other:?}"),
        }
        assert!(plan(&Asked { sectors: 3, ..rigid }, &m, Frame::Z, &ctx(), "T").is_ok());
    }

    #[test]
    fn a_narrow_tires_core_takes_short_pins_through_one_hole() {
        // The buggy tire's core, 35 long, has a hole 8.4 deep in each end for 8 mm pins, the bottom
        // one ended with a cone, and plastic between them.
        let m = revolved(&buggy().points(), 96);
        let p = plan(&asked(0), &m, Frame::Z, &ctx(), "T").unwrap();
        assert!(!p.pin_through && p.pin.1 == 8.0, "{:?}", p.pin);
        assert!(2.0 * (p.pin.1 + PIN_END) + kit::end_cone_height(p.pin_hole) + MEAT <= p.z1 - p.z0);
        // A tire 5 wide has room for no two such holes: the pins, each 3 long, would meet in its
        // core. One hole goes through it, and each pin reaches 2 in, a millimetre short of the other.
        let narrow = Numbers { diameter: 30.0, width: 5.0, bore: 16.0, shoulder: 1.0, grooves: 0 };
        let p = plan(&asked(0), &revolved(&narrow.points(), 96), Frame::Z, &ctx(), "T").unwrap();
        assert!(2.0 * p.pin.1 + 1.0 <= p.z1 - p.z0 + 1e-9, "{:?} in {}", p.pin, p.z1 - p.z0);
        assert!(p.pin_through && (p.pin.1 - 2.0).abs() < 1e-9, "{:?}", p.pin);
    }

    #[test]
    fn a_hollow_tire_is_filled_from_the_core_to_its_outer_wall() {
        // A C section open to the inside, as a tire with an insert's hollow.
        let section = [[28.0, 0.0], [42.0, 0.0], [42.0, 30.0], [28.0, 30.0], [28.0, 28.0], [40.0, 28.0], [40.0, 2.0], [28.0, 2.0]];
        let m = revolved(&section, 64);
        let p = plan(&asked(0), &m, Frame::Z, &ctx(), "T").unwrap();
        assert!(p.fill.len() >= 4);
        assert!(p.fill.iter().any(|q| q[0] > 40.0));
        // The hollow's ceiling faces down over the lid's half, and its floor up in the base's, but
        // both are inside the casting: nothing catches.
        assert!(p.undercut.total() < 1e-9, "{:?}", p.undercut);
    }

    #[test]
    fn a_sectors_arcs_span_its_own_angle() {
        // Arcs run counter-clockwise from their first end: both span the sector, not the rest.
        let width = 2.0 * PI / 3.0;
        for piece in sector(SECTOR_START, SECTOR_START + width, 23.0, 43.0) {
            if let Shape::Arc { c, a, b } = piece {
                let span = ((b[1] - c[1]).atan2(b[0] - c[0]) - (a[1] - c[1]).atan2(a[0] - c[0])).rem_euclid(2.0 * PI);
                assert!((span - width).abs() < 1e-5, "{span}");
            }
        }
    }

    #[test]
    fn a_core_wider_than_the_tire_is_refused() {
        let m = revolved(&buggy().points(), 96);
        let a = Asked { core: Core::Diameter(90.0), ..asked(0) };
        assert!(matches!(plan(&a, &m, Frame::Z, &ctx(), "T"), Err(Failure::Input("core_d", _))));
        let a = Asked { core: Core::Diameter(60.0), ..asked(0) };
        assert!(plan(&a, &m, Frame::Z, &ctx(), "T").unwrap().warnings.iter().any(|w| w.contains("cut back")));
    }
}
