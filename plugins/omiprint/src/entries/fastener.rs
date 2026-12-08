//! The `fastener` entry (plan R3.1): screw holes on any face of any body, picked in the viewport,
//! that print without support in the body's print orientation: +Z up, or the face the body is
//! marked to print on (`body.print_face`) down.
//!
//! A run reads the inputs and refuses what cannot be made, then reads the design: the printer
//! profile, which component holds each picked body and where it is placed, the body's print face,
//! its shape (its mesh, `model.mesh`), the picked face's normal, and for a pattern that every hole
//! lands on the picked face. On the shape it measures how much part the hole's axis passes through
//! before it first comes out, however narrow the gap it comes out into, and where a side slot comes
//! out. It plans each hole ([`crate::holes::plan`]) and refuses what would not print or fit, all
//! before it changes the design. Then it builds each hole in the component of its body, and
//! patterns it.

use super::check::{faces_of, print_face_flat, read_mesh_in};
use crate::mesh::{Grid, Mesh};
use super::{form, note, readme};
use crate::geom::{self, round, unit_v3, v3, Facing, Frame, V3};
use crate::holes::{self, Bridges, Cut, Kind, Pilot, Plan, Recess, Site, SlotWay, Spec, THREADS};
use omicore::hardware::{Clearance, Head, Insert, Material, Nut, NutEntry, Size, INSERTS};
use omicore::model::{self, Place};
use omicore::outline::{polygon, P};
use omicore::schema::{choice, int, num, opt, picks, Entry, Opt, Params, When};
use omicore::settings::{self, Printer};
use omicore::sketch::{Plane, Sketch};
use omicore::{Failure, Host};
use serde_json::{json, Value};

const TYPES: [Opt; 8] = [
    opt("clearance", "Clearance hole").image("pictures/type-clearance.png").tip("A plain hole the screw passes through, ISO 273"),
    opt("counterbore", "Counterbore").image("pictures/type-counterbore.png").tip("A clearance hole with a recess the screw's cap, button or pan head sits in, below the face"),
    opt("countersink", "Countersink").image("pictures/type-countersink.png").tip("A clearance hole with a 90° cone a countersunk head sits flush in"),
    opt("insert", "Heat-set insert").image("pictures/type-insert.png").tip("A pocket a threaded brass insert is pressed into with a soldering iron"),
    opt("nut", "Nut trap").image("pictures/type-nut.png").tip("A clearance hole and a pocket that holds a hex or square nut, from the face or a side slot"),
    opt("pilot", "Self-tapping pilot").image("pictures/type-pilot.png").tip("A small hole a thread-forming screw cuts its own thread in"),
    opt("tapped", "Printed thread").image("pictures/type-tapped.png").tip("A thread printed in the part, M6 to M12, upright only"),
    opt("slot", "Slot").image("pictures/type-slot.png").tip("A long clearance hole, so the screw can slide to adjust"),
];

const SIZES: [Opt; 6] = [opt("M2", "M2"), opt("M2.5", "M2.5"), opt("M3", "M3"), opt("M4", "M4"), opt("M5", "M5"), opt("M6", "M6")];

const THREAD_SIZES: [Opt; 4] = [opt("M6", "M6 × 1"), opt("M8", "M8 × 1.25"), opt("M10", "M10 × 1.5"), opt("M12", "M12 × 1.75")];

const FITS: [Opt; 3] = [
    opt("close", "Close (ISO 273 fine)").tip("M3: 3.2 mm. The least play; the holes must line up well"),
    opt("normal", "Normal (ISO 273 medium)").tip("M3: 3.4 mm. The usual"),
    opt("loose", "Loose (ISO 273 coarse)").tip("M3: 3.6 mm. Room to line parts up"),
];

const HEADS: [Opt; 3] = [
    opt("socket", "Socket head (ISO 4762)").image("pictures/head-socket.png").tip("A tall round head with a hex socket: the counterbore is deepest"),
    opt("button", "Button head (ISO 7380)").image("pictures/head-button.png").tip("A low domed head with a hex socket"),
    opt("pan", "Pan head (ISO 7045, DIN 7985)").image("pictures/head-pan.png").tip("A low round head with a cross recess; the counterbore takes either standard's"),
];

const CSK_HEADS: [Opt; 2] = [
    opt("iso10642", "Countersunk socket (ISO 10642)").image("pictures/head-iso10642.png").tip("A 90° countersunk head with a hex socket"),
    opt("iso7046", "Countersunk cross recess (ISO 7046)").image("pictures/head-iso7046.png").tip("A 90° countersunk head with a cross recess"),
];

/// The inserts of omicore's table, in its order, and a custom one.
const INSERT_OPTS: [Opt; 11] = [
    opt("m2x3", "M2 × 3"),
    opt("m2.5x4", "M2.5 × 4"),
    opt("m3x5.7", "M3 × 5.7"),
    opt("m3x3", "M3 × 3 (short)"),
    opt("m3x5x4", "M3 × 5 × 4 (Voron)"),
    opt("m4x8.1", "M4 × 8.1"),
    opt("m4x4", "M4 × 4 (short)"),
    opt("m5x9.5", "M5 × 9.5"),
    opt("m5x5.8", "M5 × 5.8 (short)"),
    opt("m6x12.7", "M6 × 12.7"),
    opt("custom", "Custom: from its datasheet"),
];

const NUTS: [Opt; 5] = [
    opt("iso4032", "Hex nut (ISO 4032)").image("pictures/nut-iso4032.png").tip("The everyday hex nut"),
    opt("iso4035", "Thin hex nut (ISO 4035)").image("pictures/nut-iso4035.png").tip("A thinner hex nut: a shallower pocket"),
    opt("din985", "Nylon-insert lock nut (DIN 985)").image("pictures/nut-din985.png").tip("A hex nut with a nylon ring that keeps it from shaking loose: a deeper pocket"),
    opt("din562", "Thin square nut (DIN 562)").image("pictures/nut-din562.png").tip("A thin square nut: it can't turn in a slot"),
    opt("din557", "Square nut (DIN 557)").image("pictures/nut-din557.png").tip("A full square nut, M5 and M6 only"),
];

const ENTRIES: [Opt; 2] = [
    opt("face", "From the face").image("pictures/entry-face.png").tip("The nut is pressed into a pocket that opens on the picked face"),
    opt("slot", "Side slot").image("pictures/entry-slot.png").tip("The nut slides in from the side of the part, through a slot, below the face"),
];

const SLOT_WAYS: [Opt; 7] = [
    opt("auto", "Nearest side").tip("The slot runs to the side of the part nearest the hole"),
    opt("+x", "+X"),
    opt("-x", "−X"),
    opt("+y", "+Y"),
    opt("-y", "−Y"),
    opt("+z", "+Z"),
    opt("-z", "−Z"),
];

const SCREWS: [Opt; 7] = [
    opt("pt22", "PT 2.2"),
    opt("pt25", "PT 2.5"),
    opt("pt30", "PT 3.0"),
    opt("pt35", "PT 3.5"),
    opt("pt40", "PT 4.0"),
    opt("pt50", "PT 5.0"),
    opt("metric", "Metric machine screw").tip("A machine screw driven straight into the print: a hole sized by how much of its thread it cuts"),
];

const AXES: [Opt; 3] = [opt("x", "X"), opt("y", "Y"), opt("z", "Z")];

const PATTERNS: [Opt; 3] = [
    opt("single", "One hole at each pick").image("pictures/pattern-single.png").tip("A hole where you click, for each pick"),
    opt("grid", "Grid").image("pictures/pattern-grid.png").tip("Rows and columns centred where you click"),
    opt("circle", "Circle").image("pictures/pattern-circle.png").tip("Holes round a circle centred where you click"),
];

const BRIDGES: [Opt; 3] = [
    opt("layers", "Bridge layers").image("pictures/bridges-layers.png").tip("Four layers of bridges close a pocket that opens downwards to a slot, a square, an octagon and a 16-gon: the hole goes on above with no support"),
    opt("sacrificial", "One layer to drill out").image("pictures/bridges-sacrificial.png").tip("One solid layer closes the pocket; poke or drill it through after printing"),
    opt("none", "None").image("pictures/bridges-none.png").tip("The hole goes straight on over the pocket: it needs support"),
];

/// The calls a body's mesh takes at most, with its measure: 9, as a run of 8 picks of 8 bodies
/// leaves the rest of its 256 host calls to the holes.
const FASTENER_REQUESTS: usize = 8;

/// The most faces one run takes, each a hole or a pattern: within the 256 host calls a run has.
const MOST_PICKS: u32 = 8;
/// The most holes one pattern makes: the most points SolidCraft classifies at once.
const MOST_IN_PATTERN: usize = 256;

pub fn entry() -> Entry {
    // The screw's size and fit show for the default type, a clearance hole, so they are written as
    // the types they don't show for: a script that leaves `type` out keeps them.
    let screwed = || When::NoneOf("type", &["insert", "pilot", "tapped"]);
    let grid = || When::Is("pattern", "grid");
    let circle = || When::Is("pattern", "circle");
    let custom = || When::Is("type", "insert").and(When::Is("insert", "custom"));
    let side_slot = || When::Is("type", "nut").and(When::Is("entry", "slot"));
    let fields = vec![
        picks("faces", "Faces", &["face"], MOST_PICKS)
            .optional()
            .help("Click where each hole goes, on any face of any body: the hole is drilled square to the face, centred where you click. Up to 8 picks, each a hole or a pattern's middle. Editing holes, leave it empty to keep them where they are")
            .section("Where")
            .link(readme::PATTERNS),
        choice("pattern", "Pattern", "single", &PATTERNS).help("One hole at each pick, or a grid or a circle of them centred on it. A pattern's holes are one feature you can edit"),
        int("columns", "Columns", 3, 1, 32).help("How many holes across the grid: along X on a level face, level across a wall").when(grid()),
        int("rows", "Rows", 2, 1, 32).help("How many rows of holes: along Y on a level face, up a wall").when(grid()),
        num("pitch_x", "Column spacing (mm)", 10.0, 0.5, 1000.0).help("The distance between neighbouring columns' centres, in mm").when(grid()),
        num("pitch_y", "Row spacing (mm)", 10.0, 0.5, 1000.0).help("The distance between neighbouring rows' centres, in mm").when(grid()),
        int("count", "Holes round the circle", 6, 2, 64).help("How many holes, evenly round the circle").when(circle()),
        num("radius", "Circle radius (mm)", 15.0, 0.5, 1000.0).help("The circle the holes' centres lie on, its radius in mm: half the bolt circle").when(circle()),
        num("start", "First hole's angle (°)", 0.0, -360.0, 360.0)
            .help("Where the first hole sits round the circle, in degrees from X on a level face (counter-clockwise from above), or from level on a wall")
            .when(circle()),
        choice("type", "Hole", "clearance", &TYPES).help("What the hole is for: each kind is sized from the hardware's standard").section("Hole").link(readme::TYPES),
        choice("size", "Screw size", "M3", &SIZES)
            .help("The screw's metric size, M2 to M6. M3 is the usual for parts like these")
            .when(screwed().or(When::Is("type", "pilot").and(When::Is("screw", "metric"))).or(custom())),
        choice("thread", "Thread", "M6", &THREAD_SIZES)
            .help("The thread printed in the part. Below M6 a printed thread is too fine for a 0.4 mm nozzle: use an insert, a nut or a self-tapping pilot")
            .when(When::Is("type", "tapped"))
            .link(readme::THREADS),
        choice("fit", "Fit", "normal", &FITS)
            .help("How much bigger than the screw the hole is, as ISO 273 gives it, before the printer's hole compensation is added")
            .when(screwed()),
        choice("head", "Head", "socket", &HEADS).help("The screw's head: it sets the counterbore's size, 1 mm wider than the head").when(When::Is("type", "counterbore")),
        num("sink", "Head below the face (mm)", 0.5, 0.0, 2.0).help("How far the head sits below the face in its counterbore, in mm. 0.5 is usual").when(When::Is("type", "counterbore")),
        choice("csk", "Head", "iso7046", &CSK_HEADS)
            .help("The countersunk screw's head: the countersink is its diameter + 0.3, so the head sits about 0.15 below the face")
            .when(When::Is("type", "countersink")),
        choice("insert", "Insert", "m3x5.7", &INSERT_OPTS)
            .help("The heat-set insert, as CNC Kitchen and Ruthex sell them: length and thread. Its pocket is the maker's hole + the hole compensation, a millimetre deeper than the insert")
            .when(When::Is("type", "insert"))
            .link(readme::INSERTS),
        num("ins_length", "Insert length (mm)", 4.0, 0.5, 50.0).help("The insert's length L, from its datasheet, in mm").when(custom()),
        num("ins_outer", "Insert outside (mm)", 4.6, 0.5, 30.0).help("The insert's knurl diameter D1, from its datasheet, in mm").when(custom()),
        num("ins_hole", "Hole for the insert (mm)", 4.0, 0.5, 30.0)
            .help("The hole the insert's maker gives, in mm (D3; D2 in CNC Kitchen's own sheet): the knurl's diameter less 0.3 to 0.4 when the sheet gives none")
            .when(custom()),
        num("ins_wall", "Wall round the insert (mm)", 1.6, 0.1, 20.0).help("The least wall the maker allows round the insert, in mm").when(custom()),
        choice("nut", "Nut", "iso4032", &NUTS).help("The nut the pocket holds. Its pocket is 0.2 mm wider than the nut across its flats, 0.3 in a slot, and 0.3 deeper, in whole layers").when(When::Is("type", "nut")).link(readme::NUTS),
        choice("entry", "Nut goes in", "face", &ENTRIES).help("Pressed into a pocket on the picked face, or slid in from the side of the part through a slot").when(When::Is("type", "nut")),
        num("nut_depth", "Nut depth below the face (mm)", 2.0, 0.0, 200.0)
            .help("How far below the picked face the nut's near side sits, in mm: a side slot runs there. Leave room for the four bridge layers over the slot: 0.8 mm at 0.2 mm layers")
            .when(side_slot()),
        choice("slot_to", "Slot opens towards", "auto", &SLOT_WAYS)
            .help("Which side of the part the slot runs out to: the nearest one, or the one a world axis points to")
            .when(side_slot()),
        choice("screw", "Screw", "pt30", &SCREWS)
            .help("A thread-forming screw for plastics (EJOT PT, DELTA PT) of this diameter, or a metric machine screw. The pilot is sized for the printer profile's material")
            .when(When::Is("type", "pilot"))
            .link(readme::PILOTS),
        num("engage", "Thread engagement", 0.7, 0.5, 0.85)
            .help("How much of a machine screw's thread depth it cuts into the plastic: 0.7 is usual. More holds better and drives harder")
            .when(When::Is("type", "pilot").and(When::Is("screw", "metric"))),
        num("length", "Slot length (mm)", 6.0, 0.5, 500.0).help("How far the screw can slide: the distance between the slot's end centres, in mm").when(When::Is("type", "slot")),
        choice("slot_axis", "Slot runs along", "x", &AXES)
            .help("The world axis the slot runs along, laid onto the picked face. In a wall it runs level or straight up")
            .when(When::Is("type", "slot")),
        num("depth", "Depth (mm, 0 = through, or as deep as it needs)", 0.0, 0.0, 1000.0)
            .help("How deep the hole goes from the face, in mm. 0 drills through the part, but an insert's pocket and a pilot go as deep as they need: the insert and a millimetre, or the screw's grip")
            .link(readme::FASTENER),
        num("bevel", "Entry bevel (mm × 45°)", 0.4, 0.0, 1.0)
            .help("A 45° chamfer round the hole's mouth, in mm, that leads the screw in: 0.4 is usual, 0 for none. Insert pockets take none")
            .section("Printing")
            .link(readme::SUPPORT_FREE),
        num("bed_chamfer", "Chamfer on the bed (mm × 45°)", 0.3, 0.0, 0.6)
            .help("A 45° chamfer, in mm, where a hole opens on the bed or comes out on it, so the first layers' spread (elephant's foot) does not close it. 0.3 is usual"),
        choice("bridges", "Over a pocket that opens downwards", "layers", &BRIDGES)
            .help("What carries the screw hole on over a counterbore, insert or nut pocket that opens downwards when printed, or over a side slot's ceiling")
            .link(readme::SUPPORT_FREE),
    ];
    form("fastener", "Fastener holes", "Fastener", false, fields)
}

/// How the holes repeat at each pick.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pattern {
    Single,
    Grid { columns: u32, rows: u32, dx: f64, dy: f64 },
    Circle { count: u32, radius: f64, start: f64 },
}

impl Pattern {
    /// Each hole's centre in the face's frame, from the pick; the first is the one built.
    fn centres(&self) -> Vec<P> {
        match *self {
            Pattern::Single => vec![[0.0, 0.0]],
            Pattern::Grid { columns, rows, dx, dy } => {
                let (x0, y0) = (-(f64::from(columns) - 1.0) / 2.0 * dx, -(f64::from(rows) - 1.0) / 2.0 * dy);
                (0..rows).flat_map(|j| (0..columns).map(move |i| [round(x0 + f64::from(i) * dx), round(y0 + f64::from(j) * dy)])).collect()
            }
            Pattern::Circle { count, radius, start } => (0..count)
                .map(|k| {
                    let a = (start + 360.0 * f64::from(k) / f64::from(count)).to_radians();
                    [round(radius * a.cos()), round(radius * a.sin())]
                })
                .collect(),
        }
    }
}

/// The inputs, read and checked, before anything is asked of the design.
struct Asked {
    kind: Kind,
    spec: Spec,
    pattern: Pattern,
    picks: Vec<(String, V3)>,
    slot_to: Option<V3>,
    slot_axis: Option<V3>,
    stem: String,
    /// The type's name for the reply, and the hardware's.
    type_name: String,
}

fn world_axis(name: &str) -> V3 {
    match name {
        "+x" | "x" => [1.0, 0.0, 0.0],
        "-x" => [-1.0, 0.0, 0.0],
        "+y" | "y" => [0.0, 1.0, 0.0],
        "-y" => [0.0, -1.0, 0.0],
        "-z" => [0.0, 0.0, -1.0],
        _ => [0.0, 0.0, 1.0],
    }
}

fn ask(p: &Params) -> Result<Asked, Failure> {
    let picks: Vec<(String, V3)> = p
        .raw("faces")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|pick| {
            let body = pick.get("body").and_then(Value::as_str);
            let point = pick.get("point").and_then(Value::as_array).filter(|a| a.len() == 3).map(|a| [0, 1, 2].map(|i| a[i].as_f64().unwrap_or(f64::NAN)));
            match (pick.get("type").and_then(Value::as_str), body, point) {
                (Some("face"), Some(body), Some(point)) if point.iter().all(|c| c.is_finite()) => Ok((body.to_owned(), point)),
                _ => Err(Failure::Input("faces", format!("each pick must be a face with its body and the point picked on it: {pick}"))),
            }
        })
        .collect::<Result<_, _>>()?;
    if picks.is_empty() {
        return Err(Failure::Input("faces", "pick a face where the hole goes".into()));
    }
    let pattern = match p.choice("pattern") {
        "grid" => Pattern::Grid { columns: p.int("columns"), rows: p.int("rows"), dx: p.num("pitch_x"), dy: p.num("pitch_y") },
        "circle" => Pattern::Circle { count: p.int("count"), radius: p.num("radius"), start: p.num("start") },
        _ => Pattern::Single,
    };
    if pattern.centres().len() > MOST_IN_PATTERN {
        return Err(Failure::Input("columns", format!("makes {} holes; a pattern takes at most {MOST_IN_PATTERN}", pattern.centres().len())));
    }
    let size = Size::from_name(p.choice("size")).unwrap_or(Size::M3);
    let fit = match p.choice("fit") {
        "close" => Clearance::Fine,
        "loose" => Clearance::Coarse,
        _ => Clearance::Medium,
    };
    let (kind, size, stem, type_name) = match p.choice("type") {
        "counterbore" => {
            let head = match p.choice("head") {
                "button" => Head::Iso7380,
                "pan" => Head::Iso7045,
                _ => Head::Iso4762,
            };
            (Kind::Counterbore(head), size, format!("{} counterbore", size.name()), "counterbore")
        }
        "countersink" => {
            let head = if p.choice("csk") == "iso10642" { Head::Iso10642 } else { Head::Iso7046 };
            (Kind::Countersink(head), size, format!("{} countersink", size.name()), "countersink")
        }
        "insert" => {
            let insert = match INSERT_OPTS.iter().position(|o| o.value == p.choice("insert")) {
                Some(i) if i < INSERTS.len() => INSERTS[i],
                _ => Insert::custom(size, p.num("ins_length"), p.num("ins_outer"), p.num("ins_hole"), p.num("ins_wall"))
                    .ok_or_else(|| Failure::Input("ins_hole", "must be smaller than the insert's outside".into()))?,
            };
            (Kind::Insert(insert), insert.thread, format!("{} insert pocket", insert.thread.name()), "insert")
        }
        "nut" => {
            let nut = match p.choice("nut") {
                "iso4035" => Nut::Iso4035,
                "din985" => Nut::Din985,
                "din562" => Nut::Din562,
                "din557" => Nut::Din557,
                _ => Nut::Iso4032,
            };
            if nut.dims(size).is_none() {
                return Err(Failure::Input("nut", format!("{} nuts start at M5", nut.name())));
            }
            let entry = if p.choice("entry") == "slot" { NutEntry::Slot } else { NutEntry::Face };
            (Kind::Nut(nut, entry), size, format!("{} nut trap", size.name()), "nut")
        }
        "pilot" => {
            let screw = p.choice("screw");
            match screw.strip_prefix("pt").and_then(|d| d.parse::<f64>().ok()) {
                Some(d) => {
                    let d = d / 10.0;
                    (Kind::Pilot(Pilot::Pt(d)), size, format!("PT {d:.1} pilot"), "pilot")
                }
                None => (Kind::Pilot(Pilot::Machine { engagement: p.num("engage") }), size, format!("{} pilot", size.name()), "pilot"),
            }
        }
        "tapped" => {
            let t = THREADS.iter().copied().find(|t| t.name == p.choice("thread")).unwrap_or(THREADS[0]);
            (Kind::Tapped(t), size, format!("{} thread", t.name), "tapped")
        }
        "slot" => (Kind::Slot { length: p.num("length"), along: [1.0, 0.0] }, size, format!("{} slot", size.name()), "slot"),
        _ => (Kind::Clearance, size, format!("{} clearance hole", size.name()), "clearance"),
    };
    let bridges = match p.choice("bridges") {
        "sacrificial" => Bridges::Sacrificial,
        "none" => Bridges::None,
        _ => Bridges::Layers,
    };
    let spec = Spec { kind, size, fit, depth: p.num("depth"), bevel: p.num("bevel"), bed_chamfer: p.num("bed_chamfer"), bridges, sink: p.num("sink"), nut_depth: p.num("nut_depth") };
    let side_slot = matches!(kind, Kind::Nut(_, NutEntry::Slot));
    let slot_to = (side_slot && p.choice("slot_to") != "auto").then(|| world_axis(p.choice("slot_to")));
    let slot_axis = matches!(kind, Kind::Slot { .. }).then(|| world_axis(p.choice("slot_axis")));
    Ok(Asked { kind, spec, pattern, picks, slot_to, slot_axis, stem, type_name: type_name.into() })
}

/// A picked body: its name in the world and its definition's, the component that holds it (0: the
/// design itself), the placement it was picked through and where that placement puts it.
#[derive(Clone, Debug)]
pub(crate) struct Body {
    pub(crate) world: String,
    pub(crate) def: String,
    pub(crate) component: u64,
    pub(crate) occurrence: Option<u64>,
    pub(crate) place: Place,
    /// The placements from the design down to the one it was picked through, outermost first: the
    /// exact placement, as `component.activate`'s `path` takes one. No command reads it since
    /// fastener stopped hiding the component's Sketches folder (#59); split's bodies carry it too.
    #[allow(dead_code)]
    pub(crate) path: Vec<u64>,
}

/// Finds the component that holds the body named `world`, from `inspect.measure`'s names and
/// `component.list`'s bodies and placements.
pub(crate) fn resolve(world: &str, names: &Value, comps: &Value) -> Result<Body, Failure> {
    let def = names
        .get("bodies")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|b| b.get("name").and_then(Value::as_str) == Some(world))
        .and_then(|b| b.get("definition").and_then(Value::as_str))
        .ok_or_else(|| Failure::Input("faces", format!("there is no body called `{world}`: pick a face of a solid body")))?
        .to_owned();
    let list: Vec<Value> = comps.get("components").and_then(Value::as_array).cloned().unwrap_or_default();
    let holds = |c: &Value| c.get("bodies").and_then(Value::as_array).is_some_and(|b| b.iter().any(|n| n.as_str() == Some(def.as_str())));
    let root = Body { world: world.into(), def: def.clone(), component: 0, occurrence: None, place: Place::HOME, path: Vec::new() };
    let Some(owner) = list.iter().find(|c| holds(c)) else { return Ok(root) };
    let id = owner.get("id").and_then(Value::as_u64).unwrap_or(0);
    if id == 0 {
        return Ok(root);
    }
    let placements: Vec<Value> = owner.get("occurrences").and_then(Value::as_array).cloned().unwrap_or_default();
    // A later placement's body is named after it: `Body (Component:2)`.
    let named = world.strip_prefix(def.as_str()).map(str::trim).and_then(|r| r.strip_prefix('(')).and_then(|r| r.strip_suffix(')'));
    let occ = match named {
        Some(occ) => placements.iter().find(|o| o.get("name").and_then(Value::as_str) == Some(occ)),
        None => placements.first(),
    }
    .ok_or_else(|| Failure::Input("faces", format!("can't tell which placement of its component `{world}` is")))?;
    let place_of = |o: &Value| o.get("transform").and_then(geom::place_of).unwrap_or(Place::HOME);
    let mut place = place_of(occ);
    let mut path: Vec<u64> = occ.get("id").and_then(Value::as_u64).into_iter().collect();
    let mut parent = occ.get("parent").and_then(Value::as_u64).unwrap_or(0);
    let mut depth = 0;
    while parent != 0 && depth < 32 {
        let outer = list.iter().find(|c| c.get("id").and_then(Value::as_u64) == Some(parent));
        let outer_placements: Vec<Value> = outer.and_then(|c| c.get("occurrences")).and_then(Value::as_array).cloned().unwrap_or_default();
        if outer_placements.len() != 1 {
            return Err(Failure::Input("faces", format!("`{world}` is in a component placed more than once inside another: open the component (activate it) and pick it there, or pick a copy in the design")));
        }
        place = place.then(&place_of(&outer_placements[0]));
        path.extend(outer_placements[0].get("id").and_then(Value::as_u64));
        parent = outer_placements[0].get("parent").and_then(Value::as_u64).unwrap_or(0);
        depth += 1;
    }
    path.reverse();
    Ok(Body { world: world.into(), def, component: id, occurrence: occ.get("id").and_then(Value::as_u64), place, path })
}

/// Which way is up when a body is printed, and the bed's height along it.
#[derive(Clone, Copy, Debug)]
struct Up {
    up: V3,
    bed: f64,
    /// The body's print face set it.
    marked: bool,
}

pub(crate) fn as_v3(v: &Value) -> Option<V3> {
    let a = v.as_array()?;
    (a.len() == 3).then(|| [0, 1, 2].map(|i| a[i].as_f64().unwrap_or(f64::NAN))).filter(|p| p.iter().all(|c| c.is_finite()))
}

/// What a run reads about one pick before it plans.
struct Found {
    body: Body,
    up: Up,
    frame: Frame,
    face: String,
    /// Each hole's site, its own: the first is the one built and patterned.
    sites: Vec<Site>,
    /// Each hole's centre in the face's frame.
    centres: Vec<P>,
    along: Option<P>,
}

/// A picked body's shape, read once for all its picks: its mesh in the world, as print-check reads
/// one, and the grid rays are cast through it by.
pub(crate) struct Shape {
    mesh: Mesh,
    grid: Grid,
}

impl Shape {
    pub(crate) fn of(mesh: Mesh) -> Shape {
        let grid = Grid::new(&mesh);
        Shape { mesh, grid }
    }

    /// How far the ray from `from` along the unit `dir` runs before it leaves the part, as the mesh
    /// has it: to the nearest triangle it meets that faces the way it goes, whatever it met before
    /// (the face it starts on). None: it does not leave within `max`.
    pub(crate) fn leaves(&self, from: V3, dir: V3, max: f64) -> Option<f64> {
        self.grid.cast(&self.mesh, from, dir, max, &|i| geom::dot(self.mesh.normal(i), dir) > 0.0).map(|(t, _)| t)
    }

    /// Where the ray from `from` along the unit `dir`, past `after`, first comes back into the
    /// part before `until`: the nearest triangle past `after` that faces against the way it goes.
    pub(crate) fn enters(&self, from: V3, dir: V3, after: f64, until: f64) -> Option<f64> {
        let start = after + 1e-6;
        if until <= start {
            return None;
        }
        let at = geom::add(from, geom::scale(dir, start));
        self.grid.cast(&self.mesh, at, dir, until - start, &|i| geom::dot(self.mesh.normal(i), dir) < 0.0).map(|(t, _)| start + t)
    }
}

/// Reads what the plan needs at one pick: the face's normal there, the hole's site from the body's
/// shape (how much part its axis passes through before it first comes out, however narrow the gap
/// it comes out into, and where a side slot comes out) and, for a pattern, that every hole lands on
/// the picked face.
#[allow(clippy::too_many_arguments)]
fn find(host: &mut dyn Host, a: &Asked, p: &Printer, body: Body, up: Up, at: V3, diag: f64, shape: &Shape) -> Result<Found, Failure> {
    let refuse = |why: String| Failure::Input("faces", why);
    let on = host.run("inspect.classify_points", json!({"body": body.world, "points": [v3(at)], "face": v3(at)}))?;
    let first = on.get("results").and_then(|r| r.get(0)).cloned().unwrap_or(Value::Null);
    if first.get("class").and_then(Value::as_str) != Some("on") {
        return Err(refuse(format!("the point picked, {:?}, is not on `{}`'s surface: pick it again", at.map(round), body.world)));
    }
    let n = first.get("normal").and_then(as_v3).and_then(geom::unit).ok_or_else(|| refuse("the picked face has no normal there".into()))?;
    let face = first.get("face").and_then(Value::as_str).unwrap_or_default().to_owned();
    let frame = Frame::new(at, n, up.up);
    let (facing, tilt, level) = geom::facing(n, up.up, p.overhang);
    // The slot of a nut slid in from the side: the ways it could run, at the nut's middle.
    let side_slot = matches!(a.kind, Kind::Nut(_, NutEntry::Slot));
    let ways: Vec<P> = match a.slot_to {
        _ if !side_slot => Vec::new(),
        Some(w) => {
            let flat = frame.flat(w);
            if flat[0].hypot(flat[1]) < 0.5 {
                return Err(Failure::Input("slot_to", "points along the screw: pick an axis that lies across it".into()));
            }
            vec![snap(flat, facing == Facing::Side)]
        }
        None => vec![[0.0, 1.0], [1.0, 0.0], [-1.0, 0.0], [0.0, -1.0]],
    };
    let reach = if ways.len() == 1 { 128.0 } else { 32.0 };
    let (pocket, width) = match a.kind {
        Kind::Nut(nut, NutEntry::Slot) => omicore::hardware::nut_pocket(a.spec.size, nut, NutEntry::Slot, p.layer).map_or((0.0, 0.0), |k| (k.depth, omicore::hardware::compensated(k.across_flats, p.hole_comp))),
        _ => (0.0, 0.0),
    };
    let mid = a.spec.nut_depth + pocket / 2.0;
    // The slot's way along the face, for a slot hole.
    let along = match a.slot_axis {
        Some(w) => {
            let flat = frame.flat(w);
            if flat[0].hypot(flat[1]) < 0.5 {
                return Err(Failure::Input("slot_axis", "points along the screw: pick an axis that lies along the face".into()));
            }
            Some(snap(flat, false))
        }
        None => None,
    };
    let centres = a.pattern.centres();
    if centres.len() > 1 {
        let points: Vec<Value> = centres.iter().map(|c| v3(frame.point(c[0], c[1], 0.0))).collect();
        let checked = host.run("inspect.classify_points", json!({"body": body.world, "points": points, "face": v3(at)}))?;
        for (c, r) in centres.iter().zip(checked.get("results").and_then(Value::as_array).into_iter().flatten()) {
            let same = r.get("class").and_then(Value::as_str) == Some("on") && r.get("face").and_then(Value::as_str) == Some(face.as_str());
            if !same {
                let at = frame.point(c[0], c[1], 0.0).map(round);
                return Err(Failure::Input("pattern", format!("the hole at {at:?} falls off the picked face: make the pattern smaller, or pick nearer its middle")));
            }
        }
    }
    // Each hole's own site: its axis into the part, where it first comes out of it, out to the far
    // side of its box. A pattern's holes are measured each where it is, not where the pattern was
    // picked: the pick of a circle has no hole at all.
    let drill = body.place.is_home();
    let down = geom::scale(frame.n, -1.0);
    let mut sites = Vec::with_capacity(centres.len());
    for c in &centres {
        let origin = frame.point(c[0], c[1], 0.0);
        let out = shape.leaves(origin, down, diag + 1.0).ok_or_else(|| refuse(format!("the hole's axis at {:?} never leaves `{}`: is it a closed solid?", origin.map(round), body.world)))?;
        let height = geom::dot(origin, up.up) - up.bed;
        // Through to the bed: there exactly.
        let exit_on_bed = facing == Facing::Up && level && (out - height).abs() <= 0.02;
        let thickness = round(if exit_on_bed { height } else { out });
        sites.push(Site { facing, level, tilt, height: round(height), thickness, exit_on_bed, slot: None, drill });
    }
    if side_slot {
        let slot = slot_way(shape, &frame, &centres, &ways, (mid, width), reach)?;
        sites.iter_mut().for_each(|s| s.slot = Some(slot));
    }
    Ok(Found { body, up, frame, face, sites, centres, along })
}

/// The way a nut's side slot runs, and how far, `ways` the ways it could. From each hole's nut, its
/// middle `mid` deep, the slot's middle and both its sides (the slot `width` wide) are cast along
/// each way to where they come out of the part, within `reach`. A pattern's holes all copy one
/// slot, so it runs as far as the farthest of them comes out (a millimetre further, its end), and
/// must come back into no part before its end from any of them. The way it is shortest; refused
/// when none does.
fn slot_way(shape: &Shape, frame: &Frame, centres: &[P], ways: &[P], (mid, width): (f64, f64), reach: f64) -> Result<SlotWay, Failure> {
    let side = (width / 2.0 - 0.05).max(0.0);
    let mut best: Option<SlotWay> = None;
    let mut blocked: Option<V3> = None;
    'ways: for w in ways {
        let dir = frame.dir(*w);
        let across = [-w[1], w[0]];
        // Each ray, where it starts and where it comes out.
        let mut rays: Vec<(V3, f64)> = Vec::new();
        for c in centres {
            for s in [-side, 0.0, side] {
                let from = frame.point(c[0] + across[0] * s, c[1] + across[1] * s, mid);
                match shape.leaves(from, dir, reach) {
                    Some(t) => rays.push((from, t)),
                    None => continue 'ways,
                }
            }
        }
        let out = rays.iter().map(|r| r.1).fold(0.0, f64::max);
        // Past where each comes out, to the slot's end, no part.
        if let Some((from, _)) = rays.iter().find(|(from, t)| shape.enters(*from, dir, *t, out + 1.0).is_some()) {
            blocked.get_or_insert(*from);
            continue;
        }
        let way = SlotWay { dir: *w, out: round(out) };
        if best.is_none_or(|b| way.out < b.out) {
            best = Some(way);
        }
    }
    best.ok_or_else(|| match blocked {
        Some(at) => Failure::Input("slot_to", format!("the slot would run on into the part past its side, from the nut at {:?}: a pattern's slots are as long as the one farthest from the side; make the pattern a row along the side, pick another way, or pick each hole", at.map(round))),
        None => Failure::Input("slot_to", format!("no side of the part lies within {reach} mm of the hole that way: pick another way, or a nut from the face")),
    })
}

/// What a pick's holes cut: each hole's own site planned, refused as its plan is (naming the hole,
/// in a pattern), and all alike, as a pattern copies its first hole: a hole whose site plans other
/// cuts, more part or less under it, is refused.
fn plan_holes(spec: &Spec, f: &Found, p: &Printer) -> Result<Plan, Failure> {
    let many = f.centres.len() > 1;
    let mut first: Option<Plan> = None;
    for (c, site) in f.centres.iter().zip(&f.sites) {
        let at = f.frame.point(c[0], c[1], 0.0).map(round);
        let plan = holes::plan(spec, site, p).map_err(|(field, why)| Failure::Input(field, if many { format!("the hole at {at:?}: {why}") } else { why }))?;
        match &first {
            None => first = Some(plan),
            Some(one) if one.cuts != plan.cuts => {
                return Err(Failure::Input("pattern", format!("the part is {:.2} mm thick under the pattern's first hole and {:.2} mm under the one at {at:?}, so they would be cut differently, but a pattern copies its first hole: make the pattern smaller, or pick each hole", f.sites[0].thickness, site.thickness)));
            }
            Some(_) => {}
        }
    }
    first.ok_or(Failure::Input("pattern", "makes no hole".into()))
}

/// A direction along the face made one of its frame's: in a wall the axes are level and up, the
/// only ways a wall's slots run.
fn snap(flat: P, wall: bool) -> P {
    let n = flat[0].hypot(flat[1]);
    let d = [flat[0] / n, flat[1] / n];
    if !wall {
        return d;
    }
    if d[0].abs() >= d[1].abs() {
        [d[0].signum(), 0.0]
    } else {
        [0.0, d[1].signum()]
    }
}

/// The feature names a run gives, and the commands it sends, for one pick.
pub(crate) struct Builder<'a> {
    pub(crate) host: &'a mut dyn Host,
    pub(crate) sketches: Vec<Value>,
}

impl Builder<'_> {
    /// Adds a sketch of `outline` on the plane through `origin` with axes `x` and `y` (world), in
    /// `body`'s component. Returns its id.
    pub(crate) fn sketch(&mut self, body: &Body, name: &str, plane: (V3, V3, V3), outline: &[omicore::outline::Piece]) -> Result<Value, Failure> {
        let mut feature = Sketch::of(name, Plane::Across(0.0), outline).feature(body.component);
        feature["plane"] = geom::plane(&body.place, plane.0, plane.1, plane.2);
        let reply = self.host.run("timeline.add", json!({ "feature": feature }))?;
        if let Some(e) = reply.get("error").filter(|e| !e.is_null()) {
            return Err(Failure::Command("timeline.add".into(), format!("the sketch {name} could not be added: {e}")));
        }
        let id = reply.get("feature").filter(|f| f.is_u64()).cloned().unwrap_or_else(|| json!(name));
        self.sketches.push(id.clone());
        Ok(id)
    }

    /// Makes one cut at `frame`, named `name`.
    fn cut(&mut self, body: &Body, frame: &Frame, name: &str, cut: &Cut) -> Result<(), Failure> {
        self.cut_into(body, frame, name, cut, std::slice::from_ref(&body.def))
    }

    /// Makes one cut at `frame`, named `name`, into each of `targets`: bodies of `body`'s
    /// component, whose frame its sketches are drawn in.
    pub(crate) fn cut_into(&mut self, body: &Body, frame: &Frame, name: &str, cut: &Cut, targets: &[String]) -> Result<(), Failure> {
        let target = json!(targets);
        match cut {
            Cut::Hole(d) => {
                let mut args = json!({"position": v3(frame.at), "diameter": d.diameter, "targets": target, "name": name});
                if let Some(depth) = d.depth {
                    args["depth"] = json!(depth);
                }
                match &d.recess {
                    Recess::Plain if d.tip.is_some() => args["type"] = json!("drilled"),
                    Recess::Plain => {}
                    Recess::Counterbore { diameter, depth, bridge } => {
                        (args["type"], args["cb_diameter"], args["cb_depth"]) = (json!("counterbore"), json!(diameter), json!(depth));
                        if let Some(b) = bridge {
                            args["bridge"] = json!(b);
                        }
                    }
                    Recess::Countersink { diameter, angle } => {
                        (args["type"], args["cs_diameter"], args["cs_angle"]) = (json!("countersink"), json!(diameter), json!(angle));
                    }
                }
                if let Some(tip) = d.tip {
                    args["tip_angle"] = json!(tip);
                }
                if let Some(t) = d.thread {
                    (args["thread"], args["modeled"]) = (json!(t), json!(true));
                }
                self.host.run("solid.hole", args)?;
            }
            Cut::Turn(profile) => {
                let down = geom::scale(frame.n, -1.0);
                let sketch = self.sketch(body, &format!("{name} sketch"), (frame.at, frame.x, down), &[polygon(profile)])?;
                self.host.run("solid.revolve", json!({"sketch": sketch, "axis": {"origin": v3(frame.at), "dir": unit_v3(down)}, "operation": "cut", "targets": target, "name": name}))?;
            }
            Cut::Prism { outline, from, to } => {
                let sketch = self.sketch(body, &format!("{name} sketch"), (frame.point(0.0, 0.0, *from), frame.x, frame.y), outline)?;
                let mut args = json!({"sketch": sketch, "direction": "negative", "operation": "cut", "targets": target, "name": name});
                match to {
                    Some(to) => args["distance"] = json!(round(to - from)),
                    None => args["through_all"] = json!(true),
                }
                self.host.run("solid.extrude", args)?;
            }
        }
        Ok(())
    }
}

/// The hardware a run's holes take, for the reply.
fn hardware(kind: &Kind, size: Size, n: usize) -> Vec<String> {
    let s = size.name();
    match kind {
        Kind::Clearance => vec![format!("{n} × {s} screw, with a nut, an insert or a thread on the other side")],
        Kind::Counterbore(head) => {
            let what = match head {
                Head::Iso7380 => "button head screw (ISO 7380)",
                Head::Iso7045 | Head::Din7985 => "pan head screw (ISO 7045 or DIN 7985)",
                _ => "socket head screw (ISO 4762)",
            };
            vec![format!("{n} × {s} {what}")]
        }
        Kind::Countersink(head) => vec![format!("{n} × {s} countersunk screw ({})", head.name())],
        Kind::Insert(insert) => vec![format!("{n} × heat-set insert {} (CNC Kitchen, Ruthex)", insert.name), format!("{n} × {} screw", insert.thread.name())],
        Kind::Nut(nut, _) => vec![format!("{n} × {s} nut ({})", nut.name()), format!("{n} × {s} screw")],
        Kind::Pilot(Pilot::Pt(d)) => vec![format!("{n} × PT {d:.1} thread-forming screw for plastics (EJOT PT or DELTA PT)")],
        Kind::Pilot(Pilot::Machine { .. }) => vec![format!("{n} × {s} machine screw")],
        Kind::Tapped(t) => vec![format!("{n} × {} screw", t.name)],
        Kind::Slot { .. } => vec![format!("{n} × {s} screw and washer")],
    }
}

/// The iron's temperature for heat-set inserts in the profile's material (the fastener notes,
/// section 1).
fn iron(p: &Printer) -> String {
    match p.material_kind() {
        Some(Material::Pla) => "225–240 °C for PLA".into(),
        Some(Material::Petg) => "245 °C for PETG".into(),
        Some(Material::Abs) => "265 °C for ABS".into(),
        Some(Material::Asa) => "about 260–265 °C for ASA, as for ABS".into(),
        _ => format!("10–20 °C over the temperature {} prints at", p.material),
    }
}

/// What the joint holds, as far as the notes measured it.
fn torque(kind: &Kind, size: Size) -> Option<String> {
    match kind {
        Kind::Insert(i) if i.thread == Size::M3 => Some("an M3 insert holds 3–4 N·m: the screw's head shears before it lets go (CNC Kitchen, in PLA)".into()),
        Kind::Insert(i) => Some(format!("CNC Kitchen's M3 inserts held 3–4 N·m before the screw's head sheared; no figure was found for {}", i.thread.name())),
        Kind::Pilot(Pilot::Machine { .. }) => Some(format!("an M3 screw driven straight into PLA holds about 1 N·m; {} a little more, but a joint taken apart often wants a nut or an insert", size.name())),
        Kind::Pilot(Pilot::Pt(_)) => Some("EJOT rates PT screws for moulded bosses; no figure was found for printed ones: tighten by hand and stop when the head seats".into()),
        Kind::Nut(..) => Some("the screw's own: in CNC Kitchen's M5 tests the plastic round a nut trap gave way before the thread".into()),
        _ => None,
    }
}

pub fn build(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let a = ask(p)?;
    let printer = settings::read(host)?.printer;
    let stems: Vec<String> = if a.picks.len() == 1 { vec![a.stem.clone()] } else { (1..=a.picks.len()).map(|k| format!("{} {k}", a.stem)).collect() };
    let (suffix, active) = model::free_suffix(host, &stems)?;
    // The picked bodies: where each is, and which way is up when it prints.
    let names = host.run("inspect.measure", json!({"names_only": true}))?;
    let comps = host.run("component.list", json!({"compact": true, "bodies": true}))?;
    let mut worlds: Vec<String> = a.picks.iter().map(|(b, _)| b.clone()).collect();
    worlds.dedup();
    worlds.sort();
    worlds.dedup();
    let bodies: Vec<Body> = worlds.iter().map(|w| resolve(w, &names, &comps)).collect::<Result<_, _>>()?;
    let measured = host.run("inspect.measure", json!({ "bodies": worlds }))?;
    let marked = host.run("body.print_faces", json!({ "bodies": worlds }))?;
    let mut ups: Vec<(Up, f64)> = Vec::new();
    for (w, body) in worlds.iter().zip(&bodies) {
        let m = measured.get("bodies").and_then(Value::as_array).into_iter().flatten().find(|b| b.get("name").and_then(Value::as_str) == Some(w.as_str()));
        let bbox = m.and_then(|b| b.get("bbox"));
        let (lo, hi) = (bbox.and_then(|b| b.get("min")).and_then(as_v3), bbox.and_then(|b| b.get("max")).and_then(as_v3));
        let (Some(lo), Some(hi)) = (lo, hi) else { return Err(Failure::Input("faces", format!("`{w}` can't be measured: pick a face of a solid body"))) };
        let diag = geom::norm(geom::sub(hi, lo));
        let face = marked.get("bodies").and_then(Value::as_array).into_iter().flatten().find(|b| b.get("body").and_then(Value::as_str) == Some(w.as_str()));
        let set = face.filter(|f| f.get("status").and_then(Value::as_str) == Some("set")).and_then(|f| f.get("face")).and_then(Value::as_str);
        let flat = match set {
            Some(name) => {
                let faces = faces_of(&host.run("model.faces", json!({"body": w}))?);
                print_face_flat(host, body, name, &faces)?
            }
            None => None,
        };
        let up = match flat {
            Some(f) => {
                let up = geom::scale(f.normal, -1.0);
                Up { up, bed: geom::dot(f.point, up), marked: true }
            }
            None => Up { up: [0.0, 0.0, 1.0], bed: lo[2], marked: false },
        };
        ups.push((up, diag));
    }
    // Each body's shape, which every hole's site is measured on.
    let mut shapes: Vec<Shape> = Vec::new();
    for (body, (_, diag)) in bodies.iter().zip(&ups) {
        let mesh = read_mesh_in(host, body, *diag, FASTENER_REQUESTS, None).map_err(|e| match e {
            Failure::Input(_, why) => Failure::Input("faces", why),
            other => other,
        })?;
        shapes.push(Shape::of(mesh));
    }
    // Every pick, read and planned before anything changes.
    let mut found = Vec::new();
    let mut plans: Vec<Plan> = Vec::new();
    for (body_name, at) in &a.picks {
        let i = worlds.iter().position(|w| w == body_name).unwrap();
        let (up, diag) = ups[i];
        let f = find(host, &a, &printer, bodies[i].clone(), up, *at, diag, &shapes[i])?;
        let mut spec = a.spec;
        if let (Kind::Slot { length, .. }, Some(along)) = (spec.kind, f.along) {
            spec.kind = Kind::Slot { length, along };
        }
        let plan = plan_holes(&spec, &f, &printer)?;
        found.push(f);
        plans.push(plan);
    }
    // Build each pick's hole in its body's component, then pattern it.
    let mut b = Builder { host: &mut *host, sketches: Vec::new() };
    let mut current = active;
    let mut reply_picks = Vec::new();
    let mut total = 0;
    // The holes' sketches are left as they are: each is used by its cut, a revolve or an extrude,
    // and SolidCraft hides a sketch that a later extrude or revolve uses. A Sketches folder hidden
    // here would hide the user's own sketches in it too.
    for (k, (f, plan)) in found.iter().zip(&plans).enumerate() {
        b.host.progress(k as f32 / found.len() as f32, &format!("hole {}", k + 1));
        if f.body.component != current {
            let mut args = json!({"component": f.body.component});
            if let Some(o) = f.body.occurrence {
                args["occurrence"] = json!(o);
            }
            b.host.run("component.activate", args)?;
            current = f.body.component;
        }
        let name = format!("{}{suffix}", stems[k]);
        let first = f.frame.moved(f.centres[0]);
        let mut features = Vec::new();
        for (j, (label, cut)) in plan.cuts.iter().enumerate() {
            let feature = if j == 0 { name.clone() } else { format!("{name} {label}") };
            b.cut(&f.body, &first, &feature, cut)?;
            features.push(feature);
        }
        let mut pattern = json!({"kind": "single"});
        match a.pattern {
            Pattern::Grid { columns, rows, dx, dy } if columns * rows > 1 => {
                let mut args = json!({"features": features, "name": format!("{name} pattern")});
                let dirs = [(f.frame.x, columns, dx), (f.frame.y, rows, dy)];
                let used: Vec<&(V3, u32, f64)> = dirs.iter().filter(|(_, n, _)| *n > 1).collect();
                for (i, (dir, n, s)) in used.iter().enumerate() {
                    let k = i + 1;
                    args[format!("dir{k}")] = unit_v3(*dir);
                    args[format!("count{k}")] = json!(n);
                    args[format!("spacing{k}")] = json!(s);
                }
                b.host.run("solid.pattern.rectangular", args)?;
                pattern = json!({"kind": "grid", "columns": columns, "rows": rows, "spacing_mm": [dx, dy]});
            }
            Pattern::Circle { count, radius, start } => {
                b.host.run("solid.pattern.circular", json!({"features": features, "axis": {"origin": v3(f.frame.at), "dir": unit_v3(f.frame.n)}, "count": count, "name": format!("{name} pattern")}))?;
                pattern = json!({"kind": "circle", "count": count, "radius_mm": radius, "start_deg": start});
            }
            _ => {}
        }
        total += f.centres.len();
        reply_picks.push(json!({
            "body": f.body.world,
            "at": v3(f.frame.at),
            "face": f.face,
            "facing": f.sites[0].facing.name(),
            "tilt_deg": (f.sites[0].tilt * 10.0).round() / 10.0,
            "height_mm": f.sites[0].height,
            "thickness_mm": f.sites[0].thickness,
            "holes": f.centres.len(),
            "pattern": pattern,
            "features": features,
            "print_up": unit_v3(f.up.up),
            "print_up_from": if f.up.marked { "its print face" } else { "+Z: it has no print face" },
        }));
    }
    if current != active {
        b.host.run("component.activate", json!({"component": active}))?;
    }
    let mut out = json!({
        "type": a.type_name,
        "holes": total,
        "hole": plans[0].sizes,
        "hole_comp_mm": printer.hole_comp,
        "picks": reply_picks,
        "hardware": hardware(&a.kind, a.spec.size, total),
    });
    if let Kind::Insert(_) = a.kind {
        out["insert_iron"] = json!(iron(&printer));
    }
    if let Some(t) = torque(&a.kind, a.spec.size) {
        out["torque"] = json!(t);
    }
    note(&mut out, "print_notes", plans.iter().flat_map(|p| p.notes.clone()));
    note(&mut out, "warnings", plans.iter().flat_map(|p| p.warnings.clone()));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_patterns_holes_are_centred_on_the_pick() {
        assert_eq!(Pattern::Single.centres(), [[0.0, 0.0]]);
        let grid = Pattern::Grid { columns: 3, rows: 2, dx: 10.0, dy: 8.0 }.centres();
        assert_eq!(grid, [[-10.0, -4.0], [0.0, -4.0], [10.0, -4.0], [-10.0, 4.0], [0.0, 4.0], [10.0, 4.0]]);
        let circle = Pattern::Circle { count: 4, radius: 5.0, start: 90.0 }.centres();
        assert_eq!(circle, [[0.0, 5.0], [-5.0, 0.0], [0.0, -5.0], [5.0, 0.0]]);
    }

    #[test]
    fn a_slot_in_a_wall_runs_level_or_upright() {
        assert_eq!(snap([0.9, 0.2], true), [1.0, 0.0]);
        assert_eq!(snap([-0.2, -0.9], true), [0.0, -1.0]);
        let free = snap([3.0, 4.0], false);
        assert!((free[0] - 0.6).abs() < 1e-12 && (free[1] - 0.8).abs() < 1e-12);
    }

    #[test]
    fn a_body_in_a_placed_component_is_found_with_its_placement() {
        let names = json!({"bodies": [{"name": "Plate", "definition": "Plate"}, {"name": "Bracket", "definition": "Bracket"}, {"name": "Bracket (Bracket:2)", "definition": "Bracket"}]});
        let comps = json!({"active": 0, "components": [
            {"id": 0, "name": "Design", "bodies": ["Plate"], "occurrences": []},
            {"id": 1, "name": "Bracket", "bodies": ["Bracket"], "occurrences": [
                {"id": 2, "name": "Bracket:1", "parent": 0},
                {"id": 4, "name": "Bracket:2", "parent": 0, "transform": [[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0], [100, 0, 0, 1]]}]}]});
        let plate = resolve("Plate", &names, &comps).unwrap();
        assert_eq!((plate.component, plate.occurrence), (0, None));
        let first = resolve("Bracket", &names, &comps).unwrap();
        assert_eq!((first.component, first.occurrence, first.place.is_home()), (1, Some(2), true));
        let second = resolve("Bracket (Bracket:2)", &names, &comps).unwrap();
        assert_eq!((second.def.as_str(), second.occurrence, second.place.at), ("Bracket", Some(4), [100.0, 0.0, 0.0]));
        // The placement it was picked through, from the design down; none for the plate's.
        assert_eq!((second.path.clone(), plate.path.clone()), (vec![4], Vec::new()));
        assert!(matches!(resolve("Lid", &names, &comps), Err(Failure::Input("faces", _))));
    }

    #[test]
    fn the_hardware_and_the_iron_follow_the_hole() {
        assert_eq!(hardware(&Kind::Counterbore(Head::Iso4762), Size::M3, 4), ["4 × M3 socket head screw (ISO 4762)"]);
        assert_eq!(hardware(&Kind::Insert(INSERTS[2]), Size::M3, 2), ["2 × heat-set insert M3 × 5.7 (CNC Kitchen, Ruthex)", "2 × M3 screw"]);
        assert_eq!(iron(&Printer::default()), "245 °C for PETG");
        assert!(iron(&Printer { material: "PC".into(), ..Printer::default() }).contains("PC prints at"));
        assert!(torque(&Kind::Insert(INSERTS[2]), Size::M3).unwrap().contains("3–4 N·m"));
        assert!(torque(&Kind::Clearance, Size::M3).is_none());
    }
}
