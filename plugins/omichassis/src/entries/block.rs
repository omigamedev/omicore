//! Blocks of the building-block grid (plan, revision 2 and R3.5, `block`; the visual plan's
//! `block` card): beams straight or bent, L and T connectors, plates, cube connectors, pins,
//! axles and spacers, on the Omi grid (10 mm at 1/10, following the scale) or the 8 mm toy grid,
//! fixed at every scale so building-block toys' pins and axles fit. Their holes are the grid's,
//! with the printer's hole compensation; a printed pin or axle fits them by the profile's classes.
//!
//! Beams, connectors and plates print flat with their holes upright, the holes' mouths on the bed
//! chamfered; a cube stands on a face, its level holes teardrops; pins and axles print lying on a
//! flat, so bending runs along their layers; a spacer stands on its end.

use super::{declare, extrude, mm, note, readme, reference_field, slab, Ctx, Hand, Op};
use crate::geometry::round;
use crate::grain;
use crate::grid::Grid;
use crate::kit::{teardrop, Tip};
use crate::outline::{moved, polygon, Move, Piece, P};
use crate::parts::{circle, cut_circle, hull, rect, PIN_FLAT};
use crate::schema::{choice, int, num, opt, Entry, Opt, Params, When};
use crate::sketch::Plane;
use crate::{Failure, Host};
use serde_json::{json, Value};
use std::f64::consts::{FRAC_PI_4, PI};

const KINDS: [Opt; 9] = [
    opt("beam", "Beam").tip("A straight beam of holes one pitch apart: the grid's bar").image("pictures/block-beam.png"),
    opt("bent", "Bent beam").tip("Two arms of holes meeting at a hole they share, at the angle you give").image("pictures/block-bent.png"),
    opt("corner", "Corner").tip("An L of two arms at 90°, sharing the corner hole: it squares a frame").image("pictures/block-corner.png"),
    opt("tee", "Tee").tip("A bar and a stem from its middle hole: three ways in a plane").image("pictures/block-tee.png"),
    opt("plate", "Plate").tip("A flat plate of rows of holes: a deck, a floor, a mount's base").image("pictures/block-plate.png"),
    opt("cube", "Cube connector").tip("A cube with a hole along each axis: beams meet it from three directions").image("pictures/block-cube.png"),
    opt("pin", "Pin").tip("A pin through two or three beams, printed lying on a flat, or bought").image("pictures/block-pin.png"),
    opt("axle", "Axle").tip("A cross or hex axle that turns in the round holes and drives what has its shape").image("pictures/block-axle.png"),
    opt("spacer", "Spacer").tip("A short sleeve that slides on a pin or an axle and keeps parts apart").image("pictures/block-spacer.png"),
];

const GRIDS: [Opt; 2] = [
    opt("omi", "Omi grid (10 mm at 1/10, scales)").tip("Holes 4.8 mm across, 10 mm apart at 1/10, following the model's scale"),
    opt("toy", "Toy grid (8 mm)").tip("Holes 4.8 mm across, 8 mm apart at every scale, for building-block toys' pins and axles"),
];

const PINS: [Opt; 3] = [
    opt("friction", "Friction pin").tip("A plain pin a press fit in the holes: it holds where it is put").image("pictures/pin-friction.png"),
    opt("snap", "Snap pin").tip("Slotted ends with a bead that snaps past the far face: it turns freely and stays in").image("pictures/pin-snap.png"),
    opt("axle_pin", "Axle-pin").tip("A friction pin on one side, an axle on the other: a wheel or gear on a beam").image("pictures/pin-axle.png"),
];

const SECTIONS: [Opt; 2] = [
    opt("cross", "Cross").tip("A + section, as building-block axles: it turns in a round hole and drives a cross hole").image("pictures/axle-cross.png"),
    opt("hex", "Hex").tip("A hexagon lying on a flat: it turns in a round hole and drives a hex hole").image("pictures/axle-hex.png"),
];

const MADE: [Opt; 2] = [
    opt("printed", "Printed").tip("Printed lying on a flat, its layers along it"),
    opt("bought", "Bought").tip("A bought steel rod, or the toy's own pin or axle: shown as a reference"),
];

pub fn entry() -> Entry {
    let kind = |k: &'static str| When::Is("kind", k);
    let lengthy = || When::NoneOf("kind", &["cube", "pin", "spacer"]);
    let pinned = || kind("pin").or(kind("axle"));
    let omi = || When::NoneOf("grid", &["toy"]);
    let fields = vec![
        choice("kind", "Block", "beam", &KINDS).help("What to make: beams, connectors, plates, pins, axles or spacers, all on one grid").link(readme::BLOCKS).section("Block"),
        choice("grid", "Grid", "omi", &GRIDS).help("The Omi grid follows the model's scale; the toy grid is 8 mm at every scale, so toys' pins and axles fit").link(readme::GRID),
        num("pitch", "Pitch (mm, 0 = the grid's)", 0.0, 0.0, 30.0).help("Between neighbouring holes, in mm: 10 at 1/10 on the Omi grid, from 5 to 30").link(readme::GRID).when(omi()),
        num("hole", "Hole Ø (mm, 0 = the grid's)", 0.0, 0.0, 10.0).help("The holes, in mm, before hole compensation: 4.8 at 1/10, from 2.5 to 10").when(omi()),
        int("holes", "Holes", 9, 1, 31).help("Along a beam, a connector's first arm or a plate's rows; an axle's length in pitches").when(lengthy()),
        int("holes_b", "Second arm or rows", 5, 1, 31).help("A bent beam's, a corner's or a tee's second arm, counting the hole it shares; a plate's rows").when(When::OneOf("kind", &["bent", "corner", "tee", "plate"])),
        num("angle", "Bend (°)", 45.0, 15.0, 150.0).help("How far the second arm turns from straight, in degrees: 45, or 53.13 for a 3-4-5 triangle").when(kind("bent")),
        num("thickness", "Thickness (mm, 0 = from the grid)", 0.0, 0.0, 30.0)
            .help("In mm. 0: a beam 0.7 of the pitch (7.2 on the toy grid), a plate 0.3 (3.2), a spacer 0.5 (4)")
            .when(When::NoneOf("kind", &["cube", "pin", "axle"])),
        choice("pin", "Pin", "friction", &PINS).help("A friction pin that holds, a snap pin that turns and stays, or an axle-pin").link(readme::PINS).section("Pin or axle").when(kind("pin")),
        int("span", "Through beams", 2, 1, 3).help("How many beams' thicknesses the pin goes through. A snap pin takes two or more, unless the beams are thick: in one its two slotted ends would meet").when(kind("pin")),
        choice("section", "Axle", "cross", &SECTIONS).help("The axle's section: a cross, or a hexagon").link(readme::PINS).when(kind("axle").or(kind("pin").and(When::Is("pin", "axle_pin")))),
        choice("made", "Made", "printed", &MADE).help("Printed lying on a flat, or bought and shown as a reference").when(pinned()),
        reference_field("Adds a bought pin or axle as a body of its own, where it goes: a reference, not printed").section("Options").when(pinned()),
    ];
    declare("block", "Grid block", "Block", fields)
}

/// What the form asks for, worked out.
#[derive(Clone, Debug)]
pub struct Plan {
    pub kind: String,
    pub grid: Grid,
    pub grid_name: String,
    /// The holes as drawn, and a beam's width and thickness.
    pub hole: f64,
    pub width: f64,
    pub thickness: f64,
    pub holes: u32,
    pub holes_b: u32,
    pub angle: f64,
    /// The holes a bent beam leaves out: beside the shared one, on its longer arm, where a steep
    /// bend would bring them closer to the other arm's than the grid's holes are to each other.
    pub left_out: Vec<P>,
    /// A pin's or an axle's section across (as printed), and its length.
    pub across: f64,
    pub length: f64,
}

/// The grid the form asks for: the toy grid, or the Omi grid at the scale, its pitch and hole as
/// typed when they are.
pub fn grid_of(p: &Params, ctx: &Ctx) -> Grid {
    if p.choice("grid") == "toy" {
        return Grid::TOY;
    }
    let g = Grid::omi(ctx.scale);
    Grid { pitch: if p.num("pitch") > 0.0 { p.num("pitch") } else { g.pitch }, hole: if p.num("hole") > 0.0 { p.num("hole") } else { g.hole } }
}

/// A beam's width on `grid`: 0.9 of the pitch, its holes along its middle.
pub fn beam_width(grid: &Grid) -> f64 {
    0.9 * grid.pitch
}

/// A beam's thickness on `grid` as it prints: 0.7 of the Omi grid's pitch, a toy's 7.2 on its
/// 8 mm grid, raised to whole layers as the beam is. What goes through or between beams (a pin, a
/// channel's walls) is sized from it.
pub fn beam_thickness(grid: &Grid, toy: bool, ctx: &Ctx) -> f64 {
    ctx.layers(if toy { 7.2 } else { 0.7 * grid.pitch })
}

pub fn plan(p: &Params, ctx: &Ctx) -> Result<Plan, Failure> {
    let pr = &ctx.printer;
    let kind = p.choice("kind").to_string();
    let toy = p.choice("grid") == "toy";
    let grid = grid_of(p, ctx);
    if grid.pitch < 5.0 - 1e-9 {
        return Err(Failure::Input("pitch", format!("is {} mm: the grid's pitch is 5 mm or more", mm(grid.pitch))));
    }
    if grid.hole < 2.5 - 1e-9 {
        return Err(Failure::Input("hole", format!("is {} mm: the grid's holes are 2.5 mm or more", mm(grid.hole))));
    }
    let hole = grid.drawn(pr.hole_comp);
    let width = beam_width(&grid);
    // Between neighbouring holes, two lines of wall at least.
    if hole + pr.min_wall() > grid.pitch + 1e-9 || hole + 2.0 * pr.min_wall() > width + 1e-9 {
        let field = if p.num("hole") > 0.0 { "hole" } else { "pitch" };
        return Err(Failure::Input(field, format!("leaves {} mm holes {} mm apart less than two lines of wall", mm(hole), mm(grid.pitch))));
    }
    let given = p.num("thickness");
    let thickness = ctx.layers(match kind.as_str() {
        _ if given > 0.0 => given,
        "plate" => {
            if toy {
                3.2
            } else {
                0.3 * grid.pitch
            }
        }
        "spacer" => {
            if toy {
                4.0
            } else {
                0.5 * grid.pitch
            }
        }
        _ => beam_thickness(&grid, toy, ctx),
    });
    if thickness < 3.0 * pr.layer.max(0.2) + pr.min_wall() {
        return Err(Failure::Input("thickness", format!("is {} mm: a block needs {} mm or more", mm(thickness), mm(3.0 * pr.layer.max(0.2) + pr.min_wall()))));
    }
    if kind == "cube" && cube_face(width, hole / 2.0, ctx.bed_chamfer()).is_none() {
        return Err(Failure::Input("pitch", format!("leaves a {} mm cube no flat face on the bed beside its hole's chamfered mouth: a larger pitch, or a smaller hole", mm(width))));
    }
    let (holes, holes_b) = (p.int("holes"), p.int("holes_b"));
    if kind == "tee" && holes % 2 == 0 {
        return Err(Failure::Input("holes", format!("is {holes}: a tee's bar has an odd number of holes, so its stem starts at the middle one")));
    }
    if matches!(kind.as_str(), "bent" | "corner" | "tee") && holes_b < 2 {
        return Err(Failure::Input("holes_b", "is 1: a connector's second arm has a hole besides the one it shares".into()));
    }
    // An axle no longer than the bed; flat blocks are checked on their arms and rows below.
    let usable = pr.usable();
    let bed = usable[0].min(usable[1]);
    if kind == "axle" && f64::from(holes) * grid.pitch > bed {
        return Err(Failure::Input("holes", format!("makes it {} mm long, more than the bed takes, {} mm", mm(f64::from(holes) * grid.pitch), mm(bed))));
    }
    // A pin goes through beams as they print: their thickness raised to whole layers.
    let thick = beam_thickness(&grid, toy, ctx);
    let (across, length) = match kind.as_str() {
        "pin" => {
            let pin = p.choice("pin");
            let fit = if pin == "snap" { pr.fit_sliding } else { pr.fit_press };
            let span = f64::from(p.int("span"));
            let bead = if pin == "snap" { SNAP_BEAD } else { 0.0 };
            let length = if pin == "axle_pin" { 2.0 * thick } else { span * thick + 2.0 * bead };
            (grid.hole - fit, length)
        }
        "axle" => (grid.hole - pr.fit_sliding, f64::from(holes) * grid.pitch),
        _ => (0.0, 0.0),
    };
    if across > 0.0 && across < 2.5 && p.choice("made") != "bought" {
        return Err(Failure::Input("hole", format!("leaves a printed pin or axle {} mm across, weak across its layers under 2.5: a bought one", mm(across))));
    }
    // A printed snap pin's two slotted ends, and solid pin between them that holds its halves
    // together and takes its print face.
    if kind == "pin" && p.choice("pin") == "snap" && p.choice("made") != "bought" {
        let (slot, solid) = (snap_slot(across), pr.min_wall().max(2.0 * crate::kit::PRINT_FACE_MARGIN));
        if length < 2.0 * slot + solid - 1e-9 {
            let span = p.int("span");
            let least = ((2.0 * slot + solid - 2.0 * SNAP_BEAD) / thick - 1e-9).ceil();
            let instead = if least <= 3.0 { format!("through {least} beams or more, or a friction pin") } else { "a friction pin".into() };
            return Err(Failure::Input(
                "span",
                format!("is {span}: a snap pin {} mm long has no room for its two slotted ends, {} mm each, and {} mm of solid pin between them: {instead}", mm(length), mm(slot), mm(solid)),
            ));
        }
    }
    let mut plan = Plan { kind, grid, grid_name: p.choice("grid").to_string(), hole, width, thickness, holes, holes_b, angle: p.num("angle"), left_out: Vec::new(), across, length };
    // Two lines of wall between neighbouring holes, as along an arm, across a bend too.
    plan.left_out = crowded(&plan, plan.hole + pr.min_wall());
    if let Some(alone) = arms(&plan).iter().find(|row| row.len() >= 2 && row[1..].iter().all(|c| plan.left_out.contains(c))) {
        let web = plan.hole + pr.min_wall();
        let most = 180.0 - 2.0 * (web / (2.0 * plan.grid.pitch)).min(1.0).asin().to_degrees();
        return Err(Failure::Input(
            "angle",
            format!(
                "is {}°: the holes beside the shared one would come {} mm apart, closer than {} mm holes and two lines of wall allow, and leaving one out would leave its arm of {} holes none of its own: {}° or less, or a hole more on an arm",
                mm(plan.angle),
                mm(dist(alone[1], other_first(&plan, alone))),
                mm(plan.hole),
                alone.len(),
                mm((most * 10.0).floor() / 10.0),
            ),
        ));
    }
    // A beam, a connector or a plate no larger than the bed, every arm and row of it.
    if let Some(size) = footprint(&plan) {
        if size[0] > bed + 1e-9 || size[1] > bed + 1e-9 {
            // Across X the first arm or the rows; across Y the second arm or the plate's rows. A
            // bent beam's second arm reaches along X too, and the longer arm is named.
            let field = if size[1] > bed + 1e-9 || (plan.kind == "bent" && holes_b > holes) { "holes_b" } else { "holes" };
            let what = if plan.kind == "beam" { format!("{} mm long", mm(size[0])) } else { format!("{} × {} mm", mm(size[0]), mm(size[1])) };
            return Err(Failure::Input(field, format!("makes it {what}, more than the bed takes, {} mm a side", mm(bed))));
        }
    }
    Ok(plan)
}

/// A beam's, a connector's or a plate's size on the bed along X and Y: its holes' and the beam's
/// width round them. None for the other blocks.
fn footprint(plan: &Plan) -> Option<[f64; 2]> {
    let centres: Vec<P> = match plan.kind.as_str() {
        "beam" | "bent" | "corner" | "tee" => arms(plan).concat(),
        "plate" => plate_holes(plan),
        _ => return None,
    };
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for c in &centres {
        for k in 0..2 {
            lo[k] = lo[k].min(c[k]);
            hi[k] = hi[k].max(c[k]);
        }
    }
    Some([hi[0] - lo[0] + plan.width, hi[1] - lo[1] + plan.width])
}

/// How long a snap pin's bead is at each of its ends, past the beams' faces.
const SNAP_BEAD: f64 = 1.2;

/// How deep the slot splitting a snap pin's end reaches from it, for a pin `across` wide: through
/// its bead, 2 mm on and its radius more, so that the end springs in as it passes the holes.
fn snap_slot(across: f64) -> f64 {
    SNAP_BEAD + 2.0 + across / 2.0
}

/// The hole centres of a beam of `n` holes along X from the origin, towards `dir` (radians).
fn arm(n: u32, pitch: f64, dir: f64) -> Vec<P> {
    (0..n).map(|k| [round(f64::from(k) * pitch * dir.cos()), round(f64::from(k) * pitch * dir.sin())]).collect()
}

/// The arms of a flat block, each a row of hole centres; their holes are their union's.
fn arms(plan: &Plan) -> Vec<Vec<P>> {
    let p = plan.grid.pitch;
    match plan.kind.as_str() {
        "bent" => vec![arm(plan.holes, p, PI), arm(plan.holes_b, p, plan.angle.to_radians())],
        "corner" => vec![arm(plan.holes, p, 0.0), arm(plan.holes_b, p, PI / 2.0)],
        "tee" => {
            let half = f64::from(plan.holes / 2) * p;
            let bar: Vec<P> = arm(plan.holes, p, 0.0).iter().map(|c| [round(c[0] - half), c[1]]).collect();
            vec![bar, arm(plan.holes_b, p, -PI / 2.0)]
        }
        // A beam, centred on the origin.
        _ => {
            let half = f64::from(plan.holes - 1) * p / 2.0;
            vec![arm(plan.holes, p, 0.0).iter().map(|c| [round(c[0] - half), c[1]]).collect()]
        }
    }
}

/// Every hole of a flat block, once.
fn holes_of(arms: &[Vec<P>]) -> Vec<P> {
    let mut out: Vec<P> = Vec::new();
    for c in arms.iter().flatten() {
        if !out.iter().any(|o| dist(*o, *c) < 1e-6) {
            out.push(*c);
        }
    }
    out
}

fn dist(a: P, b: P) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// The holes a bent beam's bend crowds, to leave out: those of its longer arm (the second, when
/// they are as long) that would come nearer than `web` (centre to centre) to a hole of the other
/// arm, the one they share apart. None for the other blocks, whose arms meet at 90°.
fn crowded(plan: &Plan, web: f64) -> Vec<P> {
    if plan.kind != "bent" {
        return Vec::new();
    }
    let a = arms(plan);
    let (giving, keeping) = if plan.holes > plan.holes_b { (&a[0], &a[1]) } else { (&a[1], &a[0]) };
    giving[1..].iter().filter(|c| keeping[1..].iter().any(|k| dist(**c, *k) < web - 1e-9)).copied().collect()
}

/// The first hole past the shared one on the arm that is not `row`.
fn other_first(plan: &Plan, row: &[P]) -> P {
    let a = arms(plan);
    let other = if a[0] == row { &a[1] } else { &a[0] };
    other[1]
}

/// A plate's holes: rows along Y of columns along X, centred.
fn plate_holes(plan: &Plan) -> Vec<P> {
    let g = plan.grid;
    let (xs, ys) = (g.row(plan.holes as usize), g.row(plan.holes_b as usize));
    ys.iter().flat_map(|&y| xs.iter().map(move |&x| [x, y])).collect()
}

/// The stem of the block's part.
fn stem(plan: &Plan, p: &Params) -> String {
    let g = mm(plan.grid.pitch);
    let (a, b) = (plan.holes, plan.holes_b);
    match plan.kind.as_str() {
        "bent" => format!("Bent beam {a}-{b} x {g} {}°", mm(plan.angle)),
        "corner" => format!("Corner {a}-{b} x {g}"),
        "tee" => format!("Tee {a}-{b} x {g}"),
        "plate" => format!("Plate {a} x {b} x {g}"),
        "cube" => format!("Cube connector {g}"),
        "pin" => {
            let what = match p.choice("pin") {
                "snap" => "Snap pin",
                "axle_pin" => "Axle-pin",
                _ => "Friction pin",
            };
            let bought = if p.choice("made") == "bought" { " (reference)" } else { "" };
            format!("{what} {} x {}{bought}", mm(plan.across), mm(plan.length))
        }
        "axle" => {
            let bought = if p.choice("made") == "bought" { " (reference)" } else { "" };
            format!("{} axle {} x {}{bought}", if p.choice("section") == "hex" { "Hex" } else { "Cross" }, mm(plan.across), mm(plan.length))
        }
        "spacer" => format!("Spacer {} x {}", mm(plan.grid.hole), mm(plan.thickness)),
        _ => format!("Beam {a} x {g}"),
    }
}

/// Cuts the holes at `centres` upright through a flat part `t` thick, their mouths on the bed
/// chamfered 45°.
fn cut_holes(run: &mut crate::model::Run, name: &str, ctx: &Ctx, centres: &[P], r: f64, t: f64) -> Result<(), Failure> {
    let hand = Hand::DRAWN;
    let c = ctx.bed_chamfer();
    let holes: Vec<Piece> = centres.iter().map(|&p| circle(p, r)).collect();
    extrude(run, name, "holes", hand, Plane::Across(-0.5), &holes, 0.0, t + 1.0, Op::Cut, json!({}))?;
    if c > 0.0 {
        let mouths: Vec<Piece> = centres.iter().map(|&p| circle(p, r + c)).collect();
        extrude(run, name, "mouths", hand, Plane::Across(0.0), &mouths, 0.0, c, Op::Cut, json!({"taper": "-45 deg"}))?;
    }
    Ok(())
}

/// A point on a flat block's bed face, between two holes of its first arm (or beside its only
/// hole), on the arm's middle line: clear of the holes' chamfered mouths and the edges.
fn flat_face(arms: &[Vec<P>], plan: &Plan) -> P {
    let a = &arms[0];
    if a.len() >= 2 {
        [round((a[0][0] + a[1][0]) / 2.0), round((a[0][1] + a[1][1]) / 2.0)]
    } else {
        // One hole: off it along the arm's width... a beam of one hole is a washer; its face is
        // between the hole's mouth and the rim.
        [round(a[0][0] + (plan.hole / 2.0 + plan.width / 2.0) / 2.0), a[0][1]]
    }
}

pub fn build(host: &mut dyn Host, p: &Params, ctx: &Ctx) -> Result<Value, Failure> {
    let plan = plan(p, ctx)?;
    let pr = &ctx.printer;
    let bought = matches!(plan.kind.as_str(), "pin" | "axle") && p.choice("made") == "bought";
    let show = p.flag("reference") && !ctx.preview;
    let name0 = stem(&plan, p);
    let mut out = json!({"made": plan.kind, "settings": ctx.describe(), "grid": plan.grid.describe(&plan.grid_name, pr.hole_comp)});
    let mut notes: Vec<String> = Vec::new();
    let mut hardware: Vec<String> = Vec::new();
    if bought {
        // A bought pin or axle: the largest steel rod that slides in the holes, or the toy's own.
        let rod = [2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0].into_iter().filter(|d| *d <= plan.grid.hole - pr.fit_sliding + 1e-9).fold(0.0, f64::max);
        let what = if plan.grid_name == "toy" { format!("1 × the toy's own {}, {} long", plan.kind, mm(plan.length)) } else { format!("1 × steel rod Ø{} × {}", mm(rod), mm(plan.length)) };
        hardware.push(what);
        out["bought"] = json!({"rod_mm": rod, "length_mm": round(plan.length)});
        let mut run = ctx.start(host, std::slice::from_ref(&name0))?;
        if show && rod > 0.0 {
            let (_, name) = run.part(&name0)?;
            run.feature("solid.cylinder", json!({"diameter": rod, "height": round(plan.length), "base": [0.0, 0.0, 0.0], "axis": "X", "operation": "new", "name": name, "body_name": name}))?;
        }
        out["hardware"] = json!(hardware);
        run.finish(&mut out)?;
        return Ok(out);
    }
    let mut run = ctx.start(host, std::slice::from_ref(&name0))?;
    let (_, name) = run.part(&name0)?;
    let hand = Hand::DRAWN;
    let c = ctx.bed_chamfer();
    let r = plan.hole / 2.0;
    let t = plan.thickness;
    let w = plan.width / 2.0;
    match plan.kind.as_str() {
        "beam" => {
            let a = arms(&plan);
            let centres = holes_of(&a);
            slab(&mut run, &name, "beam", hand, &|i: f64| {
                let mut o = hull(&[a[0][0], *a[0].last().unwrap()], w - i);
                o.extend(centres.iter().map(|&p| circle(p, r + i)));
                o
            }, t, c, Op::New)?;
            run.print_face([flat_face(&a, &plan)[0], flat_face(&a, &plan)[1], 0.0])?;
            out["size_mm"] = json!({"length": round(f64::from(plan.holes - 1) * plan.grid.pitch + plan.width), "width": round(plan.width), "thickness": round(t)});
        }
        "bent" | "corner" | "tee" => {
            let a = arms(&plan);
            for (k, row) in a.iter().enumerate() {
                let (first, last) = (row[0], *row.last().unwrap());
                let op = if k == 0 { Op::New } else { Op::Join };
                slab(&mut run, &name, &format!("arm {}", k + 1), hand, &|i: f64| hull(&[first, last], w - i), t, c, op)?;
            }
            let centres: Vec<P> = holes_of(&a).into_iter().filter(|c| !plan.left_out.contains(c)).collect();
            cut_holes(&mut run, &name, ctx, &centres, r, t)?;
            let f = flat_face(&a, &plan);
            run.print_face([f[0], f[1], 0.0])?;
            out["arms"] = json!([plan.holes, plan.holes_b]);
            out["thickness_mm"] = json!(round(t));
            if !plan.left_out.is_empty() {
                out["holes_left_out"] = json!(plan.left_out);
                let n = plan.left_out.len();
                notes.push(format!(
                    "{} beside the shared one on the longer arm {} left out: at {}° it would come closer than two lines of wall to the other arm's",
                    if n == 1 { "the hole".to_string() } else { format!("{n} holes") },
                    if n == 1 { "is" } else { "are" },
                    mm(plan.angle)
                ));
            }
        }
        "plate" => {
            let centres = plate_holes(&plan);
            let g = plan.grid;
            let (hx, hy) = (f64::from(plan.holes - 1) * g.pitch / 2.0, f64::from(plan.holes_b - 1) * g.pitch / 2.0);
            let corners = [[-hx, -hy], [hx, -hy], [hx, hy], [-hx, hy]];
            slab(&mut run, &name, "plate", hand, &|i: f64| {
                let mut o = hull(&corners, w - i);
                o.extend(centres.iter().map(|&p| circle(p, r + i)));
                o
            }, t, c, Op::New)?;
            // Between the first two holes of the first row, or beside a lone one.
            let f = if centres.len() >= 2 { [round((centres[0][0] + centres[1][0]) / 2.0), centres[0][1]] } else { [round(centres[0][0] + (r + w) / 2.0), centres[0][1]] };
            run.print_face([f[0], f[1], 0.0])?;
            out["size_mm"] = json!({"x": round(2.0 * hx + plan.width), "y": round(2.0 * hy + plan.width), "thickness": round(t)});
            out["holes"] = json!(centres.len());
        }
        "cube" => {
            let s = plan.width;
            slab(&mut run, &name, "cube", hand, &|i: f64| vec![rect([-s / 2.0 + i, -s / 2.0 + i], [s / 2.0 - i, s / 2.0 - i])], s, c, Op::New)?;
            cut_holes(&mut run, &name, ctx, &[[0.0, 0.0]], r, s)?;
            // The level holes as teardrops, pointing up as it prints.
            let tip = if r < 2.5 { Tip::Pointed } else { Tip::Truncated };
            let drop = moved(&teardrop(r, tip, pr.layer / 2.0), Move::at(0.0, [0.0, round(s / 2.0)]));
            let across_x = Plane::Custom { origin: [round(-s / 2.0 - 0.5), 0.0, 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] };
            extrude(&mut run, &name, "hole x", hand, across_x, &drop, 0.0, s + 1.0, Op::Cut, json!({}))?;
            extrude(&mut run, &name, "hole y", hand, Plane::Front(round(-s / 2.0 - 0.5)), &drop, 0.0, s + 1.0, Op::Cut, json!({}))?;
            let at = cube_face(s, r, c).expect("a cube's face, which the plan checked");
            run.print_face([round(at[0]), round(at[1]), 0.0])?;
            out["size_mm"] = json!(round(s));
        }
        "pin" => build_pin(&mut run, &name, ctx, &plan, p, &mut out, &mut notes)?,
        "axle" => {
            build_axle(&mut run, &name, &plan, p.choice("section"), 0.0, plan.length)?;
            let foot = axle_foot(p.choice("section"), plan.across);
            run.print_face([round(plan.length / 2.0), round(foot), 0.0])?;
            out["axle"] = json!({"section": p.choice("section"), "across_mm": round(plan.across), "length_mm": round(plan.length), "turns_in_mm": round(plan.hole)});
        }
        "spacer" => {
            let ro = spacer_outside(&plan, c);
            let ri = r;
            slab(&mut run, &name, "sleeve", hand, &|i: f64| vec![circle([0.0, 0.0], ro - i), circle([0.0, 0.0], ri + i)], t, c, Op::New)?;
            run.print_face([round((ri + c + ro - c) / 2.0), 0.0, 0.0])?;
            out["spacer_mm"] = json!({"outside": round(2.0 * ro), "bore": round(2.0 * ri), "length": round(t)});
        }
        _ => {}
    }
    run.layers(block_grain(ctx, &plan, p));
    out["print"] = json!({
        "orientation": match plan.kind.as_str() {
            "pin" | "axle" => "lying on its flat: bending runs along its layers",
            "cube" => "standing on a face: its level holes are teardrops",
            "spacer" => "standing on its end",
            _ => "flat, its holes upright, their mouths on the bed chamfered",
        },
        "material": pr.material,
    });
    if !hardware.is_empty() {
        out["hardware"] = json!(hardware);
    }
    run.finish(&mut out)?;
    note(&mut out, "notes", &notes);
    Ok(out)
}

/// Where a cube connector `s` wide lies on its print face: its bed face is the square drawn in by
/// the chamfer `c`, less the upright hole's chamfered mouth; the deepest point on the diagonal.
/// None when no point there lies the margin deep.
fn cube_face(s: f64, r: f64, c: f64) -> Option<P> {
    let inset = s / 2.0 - c;
    let face = vec![rect([-inset, -inset], [inset, inset]), circle([0.0, 0.0], r + c)];
    crate::kit::print_point(&face, [0.0, 0.0], [inset, inset]).map(|(p, _)| p)
}

/// A spacer's outside radius: half the pitch's beam width, or enough round its hole for a flat
/// face on the bed beside the hole's mouth.
fn spacer_outside(plan: &Plan, c: f64) -> f64 {
    (plan.width / 2.0).max(plan.hole / 2.0 + c + 1.2)
}

/// Where an axle lying on the bed touches it, across the axle: a hex on its flat's middle, a
/// cross on the middle of the foot under one of its lower arms.
fn axle_foot(section: &str, across: f64) -> f64 {
    let pts: Vec<P> = axle_corners(section, across).iter().map(|q| [q[0], q[1] + axle_height(section, across)]).collect();
    let clipped = clip_above(&pts, 0.0);
    // The bed's segments of the clipped outline; the first one's middle.
    (0..clipped.len())
        .map(|i| (clipped[i], clipped[(i + 1) % clipped.len()]))
        .find(|(a, b)| a[1].abs() < 1e-9 && b[1].abs() < 1e-9 && (a[0] - b[0]).abs() > 1e-6)
        .map_or(0.0, |(a, b)| (a[0] + b[0]) / 2.0)
}

/// The part of a polygon at or above `y0` (Sutherland and Hodgman against one line): a section
/// cut flat by the bed.
fn clip_above(pts: &[P], y0: f64) -> Vec<P> {
    let mut out: Vec<P> = Vec::new();
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        let (ina, inb) = (a[1] >= y0 - 1e-12, b[1] >= y0 - 1e-12);
        if ina {
            out.push(a);
        }
        if ina != inb {
            let t = (y0 - a[1]) / (b[1] - a[1]);
            out.push([a[0] + t * (b[0] - a[0]), y0]);
        }
    }
    let mut clean: Vec<P> = Vec::new();
    for q in out {
        if clean.last().is_none_or(|c: &P| (c[0] - q[0]).hypot(c[1] - q[1]) > 1e-9) {
            clean.push(q);
        }
    }
    clean
}

/// The corners of an axle's section `across` wide about its axis: a cross of arms 0.375 of it wide
/// (a toy axle's 1.8 in 4.8) turned 45°, so every face leans 45°; or a hexagon with flats top and
/// bottom, its corners on the hole's circle.
fn axle_corners(section: &str, across: f64) -> Vec<P> {
    let r = across / 2.0;
    if section == "hex" {
        let af = across * (PI / 6.0).cos();
        let corner = af / 3f64.sqrt();
        return (0..6).map(|k| crate::outline::polar(corner, f64::from(k) * PI / 3.0)).collect();
    }
    let a = 0.1875 * across;
    (0..4).flat_map(|k| [[a, a], [r, a], [r, -a], [a, -a]].map(|q| Move::turn(FRAC_PI_4 + f64::from(k) * PI / 2.0).point(q))).collect()
}

/// An axle's own height lying on the bed: a cross stands on its lower arms' tips cut flat at
/// [`PIN_FLAT`] of its radius, a hexagon on a flat.
fn axle_height(section: &str, across: f64) -> f64 {
    if section == "hex" {
        across * (PI / 6.0).cos() / 2.0
    } else {
        PIN_FLAT * across / 2.0
    }
}

/// An axle's section lying on the bed, its axis `height` up, cut flat where it would go under.
fn axle_section(section: &str, across: f64, height: f64) -> Vec<Piece> {
    let pts: Vec<P> = axle_corners(section, across).iter().map(|q| [q[0], q[1] + height]).collect();
    vec![polygon(&clip_above(&pts, 0.0))]
}

/// An axle lying on its flat along +X from `from`, `length` long.
fn build_axle(run: &mut crate::model::Run, name: &str, plan: &Plan, section: &str, from: f64, length: f64) -> Result<(), Failure> {
    let pieces = axle_section(section, plan.across, axle_height(section, plan.across));
    let plane = Plane::Custom { origin: [round(from), 0.0, 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] };
    extrude(run, name, "axle", Hand::DRAWN, plane, &pieces, 0.0, length, Op::New, json!({}))
}

/// A block's grain, as it prints: beams, connectors and plates flat with their pins' holes
/// upright; a cube on a face, its level holes lying in the layers in walls a whole pitch thick; pins
/// and axles lying on a flat; a spacer on its end.
fn block_grain(ctx: &Ctx, plan: &Plan, p: &Params) -> grain::Grain {
    match plan.kind.as_str() {
        "cube" => {
            let wall = format!("{} mm of wall round each", mm((plan.width - plan.hole) / 2.0));
            ctx.grain("on a face").load(grain::hoop("the upright hole", grain::Z)).load(grain::hoop("the level holes", grain::X).sized(wall))
        }
        "pin" => {
            let g = ctx.grain("lying on its flat").load(grain::shear("the pin", grain::X)).load(grain::bend("the pin", grain::X));
            if p.choice("pin") == "snap" {
                g.load(grain::snap("the slotted ends", grain::X))
            } else {
                g
            }
        }
        "axle" => ctx.grain("lying on its flat").load(grain::twist("the axle", grain::X)).load(grain::bend("the axle", grain::X)),
        "spacer" => ctx.grain("standing on its end").load(grain::press("the spacer", grain::Z)).load(grain::hoop("its bore", grain::Z)),
        _ => ctx.grain("flat").load(grain::bend("the beam", grain::X)).load(grain::hoop("the holes", grain::Z)),
    }
}

/// A pin lying on its flat along X, centred: a plain friction pin, a snap pin with slotted, beaded
/// ends, or an axle-pin, a friction pin on one side and an axle on the other.
fn build_pin(run: &mut crate::model::Run, name: &str, ctx: &Ctx, plan: &Plan, p: &Params, out: &mut Value, notes: &mut Vec<String>) -> Result<(), Failure> {
    let pr = &ctx.printer;
    let hand = Hand::DRAWN;
    let r = plan.across / 2.0;
    let l = plan.length;
    let plane = |x: f64| Plane::Custom { origin: [round(x), 0.0, 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] };
    let pin = p.choice("pin");
    match pin {
        "axle_pin" => {
            // The pin's half on −X, the axle's on +X, their axes level and both on the bed: the
            // lower of the axle's own height and the pin's, its sides then leaning at most 44°.
            let section = p.choice("section");
            let across = plan.grid.hole - pr.fit_sliding;
            let height = axle_height(section, across).min(PIN_FLAT * r);
            extrude(run, name, "pin", hand, plane(-l / 2.0), &cut_circle(r, height), 0.0, l / 2.0 + 0.01, Op::New, json!({}))?;
            extrude(run, name, "axle", hand, plane(0.0), &axle_section(section, across, height), 0.0, l / 2.0, Op::Join, json!({}))?;
            run.print_face([round(-l / 4.0), 0.0, 0.0])?;
        }
        _ => {
            let centre = PIN_FLAT * r;
            extrude(run, name, "shank", hand, plane(-l / 2.0), &crate::parts::pin_section(r), 0.0, l, Op::New, json!({}))?;
            if pin == "snap" {
                // A bead 1.2 long at each end, 0.3 proud of the hole as printed, and a slot two lines
                // wide splitting each end so that it springs in; the plan leaves solid pin between
                // the slots.
                let bead = (plan.grid.hole + 0.6) / 2.0;
                for (what, from) in [("bead a", -l / 2.0), ("bead b", l / 2.0 - SNAP_BEAD)] {
                    extrude(run, name, what, hand, plane(from), &cut_circle(bead, centre), 0.0, SNAP_BEAD, Op::Join, json!({}))?;
                }
                let slot = 2.0 * pr.line;
                let depth = snap_slot(plan.across);
                for (what, x) in [("slot a", -l / 2.0 - 0.5), ("slot b", l / 2.0 - depth)] {
                    extrude(run, name, what, hand, Plane::Across(-0.5), &[rect([x, -slot / 2.0], [x + depth + 0.5, slot / 2.0])], 0.0, 2.0 * (centre + r) + 1.0, Op::Cut, json!({}))?;
                }
                notes.push("push the pin in until both beads snap past the beams' far faces; squeeze a slotted end to pull it out".into());
            }
            // In the middle of the flat, clear of both slots.
            run.print_face([0.0, 0.0, 0.0])?;
        }
    }
    let fit = if pin == "snap" { "sliding: it turns" } else { "press: it holds" };
    out["pin"] = json!({"kind": pin, "diameter_mm": round(plan.across), "length_mm": round(l), "hole_mm": round(plan.hole), "fit": fit});
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outline::{enclosed_area, loops};
    use crate::settings::Scale;

    fn plan_at(values: Value, n: f64) -> Result<Plan, Failure> {
        plan_in(values, &Ctx { scale: Scale { n }, ..Ctx::defaults() })
    }

    fn plan_in(values: Value, ctx: &Ctx) -> Result<Plan, Failure> {
        let e = entry();
        let p = Params::check(&e, &values)?;
        plan(&p, ctx)
    }

    #[test]
    fn the_omi_grid_scales_and_the_toy_grid_does_not() {
        // The Omi grid's pitch at several scales: 12.5 at 1/8, 10 at 1/10, 6.5 at 1/16, 5 at 1/28.
        for (n, pitch, hole) in [(8.0, 12.5, 6.0), (10.0, 10.0, 4.8), (16.0, 6.5, 3.0), (24.0, 5.0, 2.5), (28.0, 5.0, 2.5)] {
            let plan = plan_at(json!({}), n).unwrap();
            assert_eq!((plan.grid.pitch, plan.grid.hole), (pitch, hole), "1/{n}");
            // A beam 0.9 of the pitch wide and 0.7 of it thick, its holes the hole and the
            // printer's compensation.
            assert!((plan.width - 0.9 * pitch).abs() < 1e-9 && (plan.hole - hole - 0.2).abs() < 1e-9, "1/{n}");
        }
        for n in [8.0, 10.0, 24.0] {
            let plan = plan_at(json!({"grid": "toy"}), n).unwrap();
            assert_eq!((plan.grid.pitch, plan.grid.hole, plan.thickness), (8.0, 4.8, 7.2));
        }
        // A pitch typed is the pitch, the hole too.
        let plan = plan_at(json!({"pitch": 15, "hole": 6}), 10.0).unwrap();
        assert_eq!((plan.grid.pitch, plan.grid.hole), (15.0, 6.0));
    }

    #[test]
    fn connectors_share_their_corner_hole_and_stay_on_the_grid() {
        let corner = plan_at(json!({"kind": "corner", "holes": 3, "holes_b": 4}), 10.0).unwrap();
        let a = arms(&corner);
        // Three holes along X and four along Y, the corner's counted once: six.
        assert_eq!(holes_of(&a).len(), 6);
        assert!(holes_of(&a).iter().all(|c| (c[0] / 10.0).fract().abs() < 1e-9 && (c[1] / 10.0).fract().abs() < 1e-9));
        let tee = plan_at(json!({"kind": "tee", "holes": 5, "holes_b": 3}), 10.0).unwrap();
        assert_eq!(holes_of(&arms(&tee)).len(), 7);
        assert!(holes_of(&arms(&tee)).contains(&[0.0, -20.0]));
        // A bent beam's second arm leaves at its angle: a 3-4-5 triangle's 53.13°, its third hole
        // 20 along it.
        let bent = plan_at(json!({"kind": "bent", "holes": 3, "holes_b": 3, "angle": 53.13}), 10.0).unwrap();
        let b = &arms(&bent)[1];
        assert!((b[2][0] - 12.0).abs() < 0.01 && (b[2][1] - 16.0).abs() < 0.01, "{b:?}");
        // A plate of 9 by 5 has 45 holes on the grid, centred.
        let plate = plan_at(json!({"kind": "plate"}), 10.0).unwrap();
        let h = plate_holes(&plate);
        assert_eq!(h.len(), 45);
        assert_eq!((h[0], h[44]), ([-40.0, -20.0], [40.0, 20.0]));
        assert_eq!(plate.thickness, 3.0);
    }

    #[test]
    fn pins_and_axles_fit_the_holes_by_the_profile_s_classes() {
        // A friction pin is the hole and the press fit's interference: 4.8 + 0.05; a snap pin the
        // sliding fit less, 4.45; an axle turns in the hole, 4.45 across.
        assert!((plan_at(json!({"kind": "pin"}), 10.0).unwrap().across - 4.85).abs() < 1e-9);
        let snap = plan_at(json!({"kind": "pin", "pin": "snap"}), 10.0).unwrap();
        assert!((snap.across - 4.45).abs() < 1e-9);
        // Through two 7 mm beams, a bead each side.
        assert!((snap.length - (2.0 * 7.0 + 2.4)).abs() < 1e-9);
        let axle = plan_at(json!({"kind": "axle", "holes": 4}), 10.0).unwrap();
        assert!((axle.across - 4.45).abs() < 1e-9 && axle.length == 40.0);
        // A cross axle's section: one loop standing on the bed, cut there; its arms' faces lean
        // 45°, so every face it has is upright, level or at 45°.
        let h = axle_height("cross", 4.45);
        let cross = axle_section("cross", 4.45, h);
        assert_eq!(loops(&cross, 1e-6).len(), 1);
        let pts: Vec<P> = cross.iter().flat_map(|p| p.sample(0.1)).collect();
        assert!(pts.iter().all(|p| p[1] >= -1e-9) && pts.iter().any(|p| p[1].abs() < 1e-9));
        assert!((h - PIN_FLAT * 2.225).abs() < 1e-9 && enclosed_area(&cross, 0.001) > 0.0);
        for w in pts.windows(2) {
            let (dx, dy) = ((w[1][0] - w[0][0]).abs(), (w[1][1] - w[0][1]).abs());
            assert!(dx < 1e-9 || dy < 1e-9 || (dx - dy).abs() < 1e-9, "{w:?}");
        }
        // A hex axle's corners lie on the circle it turns in; it stands on a flat.
        let h = axle_height("hex", 4.45);
        let hex = axle_section("hex", 4.45, h);
        let far = hex.iter().flat_map(|p| p.sample(0.1)).map(|p| p[0].hypot(p[1] - h)).fold(0.0, f64::max);
        assert!((far - 2.225).abs() < 1e-6, "{far}");
        // Cut lower for an axle-pin, the axle still stands on the bed, its section only clipped.
        let low = axle_section("hex", 4.45, h - 0.3);
        assert!(low.iter().flat_map(|p| p.sample(0.1)).all(|p| p[1] >= -1e-9));
    }

    #[test]
    fn pins_go_through_the_beams_as_they_print_at_every_scale_and_layer() {
        // A beam's thickness is raised to whole layers as it prints, 8.75 to 8.8 at 1/8 and 7 to
        // 7.2 on 0.3 mm layers: a pin is as long as the beams it spans, a snap pin's beads past
        // both faces of the stack, an axle-pin's halves a beam each.
        for n in [8.0, 10.0, 12.0, 16.0, 28.0] {
            for layer in [0.2, 0.3] {
                let mut ctx = Ctx { scale: Scale { n }, ..Ctx::defaults() };
                ctx.printer.layer = layer;
                let beam = plan_in(json!({}), &ctx).unwrap().thickness;
                assert!((beam / layer - (beam / layer).round()).abs() < 1e-9, "1/{n} {layer}: {beam}");
                let toy = plan_in(json!({"grid": "toy"}), &ctx).unwrap().thickness;
                for span in 1..=3 {
                    for (grid, thick) in [("omi", beam), ("toy", toy)] {
                        let pin = plan_in(json!({"kind": "pin", "grid": grid, "span": span}), &ctx).unwrap();
                        assert!((pin.length - f64::from(span) * thick).abs() < 1e-9, "1/{n} {layer} {grid} {span}: {} for {thick}", pin.length);
                    }
                }
                let axle_pin = plan_in(json!({"kind": "pin", "pin": "axle_pin"}), &ctx).unwrap();
                assert!((axle_pin.length - 2.0 * beam).abs() < 1e-9, "1/{n} {layer}");
                if n <= 16.0 {
                    for span in 2..=3 {
                        let snap = plan_in(json!({"kind": "pin", "pin": "snap", "span": span}), &ctx).unwrap();
                        assert!((snap.length - 2.4 - f64::from(span) * beam).abs() < 1e-9, "1/{n} {layer} snap {span}: {}", snap.length);
                    }
                }
            }
        }
    }

    #[test]
    fn a_snap_pin_keeps_solid_pin_between_its_slotted_ends_or_is_refused() {
        use crate::kit::PRINT_FACE_MARGIN;
        // Each end's slot reaches 1.2 + 2 + r: through one 7 mm beam at 1/10 the pin is 9.4 long
        // and its 5.425 mm slots would meet, cutting it in two; through one 7.2 mm toy beam too.
        for (n, extra) in [(8.0, json!({})), (10.0, json!({})), (12.0, json!({})), (16.0, json!({})), (10.0, json!({"grid": "toy"})), (10.0, json!({"pitch": 25}))] {
            for span in 1..=3 {
                let mut values = json!({"kind": "pin", "pin": "snap", "span": span});
                values.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
                let solid = |pin: &Plan| pin.length - 2.0 * snap_slot(pin.across);
                match plan_at(values.clone(), n) {
                    Ok(pin) => assert!(solid(&pin) >= 0.84 - 1e-9 && solid(&pin) / 2.0 >= PRINT_FACE_MARGIN, "1/{n} {values}: {}", solid(&pin)),
                    Err(Failure::Input(field, why)) => {
                        assert_eq!(field, "span", "1/{n} {values}: {why}");
                        // Refused only where it would have been cut through or nearly.
                        let bought = plan_at(json!({"kind": "pin", "pin": "snap", "span": span, "made": "bought"}), n).unwrap();
                        assert!(extra.get("pitch").is_some() || solid(&bought) < 0.84, "1/{n} {values}: {}", solid(&bought));
                    }
                    other => panic!("1/{n} {values}: {other:?}"),
                }
            }
        }
        let refused = |values: Value| matches!(plan_at(values, 10.0), Err(Failure::Input("span", _)));
        assert!(refused(json!({"kind": "pin", "pin": "snap", "span": 1})) && refused(json!({"kind": "pin", "pin": "snap", "span": 1, "grid": "toy"})));
        // Through two 7 mm beams: 16.4 long, 5.55 of it solid; one beam 17.6 thick takes it too.
        let two = plan_at(json!({"kind": "pin", "pin": "snap", "span": 2}), 10.0).unwrap();
        assert!((two.length - 2.0 * snap_slot(two.across) - 5.55).abs() < 1e-9);
        assert!(plan_at(json!({"kind": "pin", "pin": "snap", "span": 1, "pitch": 25}), 10.0).is_ok());
        // A bought pin has no slots, and a friction pin none either.
        assert!(plan_at(json!({"kind": "pin", "pin": "snap", "span": 1, "made": "bought"}), 10.0).is_ok());
        assert!(plan_at(json!({"kind": "pin", "span": 1}), 10.0).is_ok());
    }

    #[test]
    fn a_snap_pin_is_marked_on_its_flat_between_its_slots() {
        use crate::kit::PRINT_FACE_MARGIN;
        for (values, scale) in [(json!({"kind": "pin", "pin": "snap", "span": 2}), "10"), (json!({"kind": "pin", "pin": "snap", "span": 2, "grid": "toy"}), "10"), (json!({"kind": "pin", "pin": "snap", "span": 2}), "16")] {
            let mut h = crate::tests::Fake::default();
            h.set_param("omi_scale", scale, "");
            let out = super::super::execute(&mut h, "block", &values).unwrap();
            let name = out["components"][0].as_str().unwrap().to_string();
            let at = h.print_faces[0].2.clone();
            let at = [at[0].as_f64().unwrap(), at[1].as_f64().unwrap()];
            for slot in ["slot a", "slot b"] {
                let pieces = h.sketch(&format!("{name} {slot} profile")).unwrap_or_else(|| panic!("{name}: no {slot}"));
                // Outside the slot by the margin at least: on the flat, not in the cut.
                assert!(crate::outline::clearance(&pieces, at) <= -PRINT_FACE_MARGIN, "1/{scale} {values}: {slot} {at:?}");
            }
        }
        // Through one beam it is refused before anything is made.
        let mut h = crate::tests::Fake::default();
        assert!(matches!(super::super::execute(&mut h, "block", &json!({"kind": "pin", "pin": "snap", "span": 1})), Err(Failure::Input("span", _))));
        assert!(h.names().iter().all(|c| ["parameters.list", "plugin.preview"].contains(c)), "{:?}", h.names());
    }

    #[test]
    fn print_points_lie_deep_in_their_bed_faces_at_both_grids() {
        use crate::kit::PRINT_FACE_MARGIN;
        for (s, r) in [(9.0, 2.5), (7.2, 2.5), (4.5, 1.35)] {
            for c in [0.3, 0.4, 0.6] {
                // A cube's bed face: the square drawn in by the chamfer, less the hole's mouth.
                let Some(p) = cube_face(s, r, c) else {
                    // Only the smallest cube with the widest chamfer has none, which is refused.
                    assert!(s < 5.0 && c > 0.5, "cube {s} {r} {c}");
                    continue;
                };
                let inset = s / 2.0 - c;
                let depth = (inset - p[0].abs()).min(inset - p[1].abs()).min(p[0].hypot(p[1]) - r - c);
                assert!(depth >= PRINT_FACE_MARGIN - 1e-6, "cube {s} {r} {c}: {p:?} {depth}");
            }
        }
        // A spacer's ring, between its hole's mouth and its rim's chamfer, on the toy grid too.
        for values in [json!({"kind": "spacer"}), json!({"kind": "spacer", "grid": "toy"})] {
            let plan = plan_at(values, 10.0).unwrap();
            for c in [0.4, 0.6] {
                let (ri, ro) = (plan.hole / 2.0 + c, spacer_outside(&plan, c) - c);
                assert!((ro - ri) / 2.0 >= PRINT_FACE_MARGIN, "{ri} {ro}");
            }
        }
        // An axle's foot: a cross stands on two, each wide enough to mark.
        for (section, across) in [("cross", 4.45), ("hex", 4.45), ("cross", 2.65)] {
            let y = axle_foot(section, across);
            let h = axle_height(section, across);
            let pts: Vec<P> = axle_corners(section, across).iter().map(|q| [q[0], q[1] + h]).collect();
            let clipped = clip_above(&pts, 0.0);
            let foot = (0..clipped.len()).map(|i| (clipped[i], clipped[(i + 1) % clipped.len()])).find(|(a, b)| a[1].abs() < 1e-9 && b[1].abs() < 1e-9 && (a[0] - b[0]).abs() > 1e-6).unwrap();
            let half = (foot.0[0] - foot.1[0]).abs() / 2.0;
            assert!((y - (foot.0[0] + foot.1[0]) / 2.0).abs() < 1e-9 && half >= PRINT_FACE_MARGIN, "{section} {across}: {half}");
        }
    }

    #[test]
    fn every_arm_and_row_of_a_flat_block_fits_the_bed() {
        // 25 holes along each of a corner's arms is 249 mm a side, on a 250 mm bed; a bent beam's
        // second arm of 31 turned 45° reaches 221 × 241; both are made. Each is as large as its
        // holes and the beam's width round them.
        for values in [json!({"kind": "corner", "holes": 25, "holes_b": 25}), json!({"kind": "bent", "holes": 3, "holes_b": 31, "angle": 45}), json!({"kind": "plate", "holes": 25, "holes_b": 25})] {
            let plan = plan_at(values.clone(), 10.0).unwrap();
            let size = footprint(&plan).unwrap();
            assert!(size[0] <= 250.0 && size[1] <= 250.0, "{values}: {size:?}");
        }
        let corner = footprint(&plan_at(json!({"kind": "corner", "holes": 3, "holes_b": 4}), 10.0).unwrap()).unwrap();
        assert!((corner[0] - 29.0).abs() < 1e-9 && (corner[1] - 39.0).abs() < 1e-9, "{corner:?}");
        let bent = footprint(&plan_at(json!({"kind": "bent", "holes": 3, "holes_b": 31, "angle": 45}), 10.0).unwrap()).unwrap();
        assert!((bent[0] - (20.0 + 300.0 * FRAC_PI_4.cos() + 9.0)).abs() < 0.01 && (bent[1] - (300.0 * FRAC_PI_4.sin() + 9.0)).abs() < 0.01, "{bent:?}");
        // Refused before anything is made.
        let mut h = crate::tests::Fake::default();
        assert!(matches!(super::super::execute(&mut h, "block", &json!({"kind": "plate", "holes": 5, "holes_b": 31})), Err(Failure::Input("holes_b", _))));
        assert!(h.names().iter().all(|c| ["parameters.list", "plugin.preview"].contains(c)), "{:?}", h.names());
    }

    #[test]
    fn a_bent_beam_keeps_two_lines_of_wall_between_its_holes_at_every_bend() {
        use crate::kit::PRINT_FACE_MARGIN;
        // Bent to 150°, the arms' holes beside the shared one would come 2 sin 15° of the pitch
        // apart, 5.18 mm at 1/10: their 5 mm holes all but merge. The longer arm's is left out.
        let wall = Ctx::defaults().printer.min_wall();
        for n in [8.0, 10.0, 12.0, 16.0, 18.0, 24.0, 28.0] {
            for grid in ["omi", "toy"] {
                for (a, b) in [(2, 2), (2, 3), (3, 2), (3, 3), (5, 5), (9, 5), (2, 9)] {
                    for k in 0..=27 {
                        let angle = if k == 27 { 150.0 } else { 15.0 + 5.0 * f64::from(k) };
                        let values = json!({"kind": "bent", "grid": grid, "holes": a, "holes_b": b, "angle": angle});
                        let plan = match plan_at(values.clone(), n) {
                            Ok(plan) => plan,
                            Err(Failure::Input(field, why)) => {
                                // Refused only where both arms have one hole of their own beside
                                // the shared one and nothing else.
                                assert_eq!((field, a, b), ("angle", 2, 2), "1/{n} {values}: {why}");
                                continue;
                            }
                            Err(other) => panic!("1/{n} {values}: {other:?}"),
                        };
                        let rows = arms(&plan);
                        let kept: Vec<P> = holes_of(&rows).into_iter().filter(|c| !plan.left_out.contains(c)).collect();
                        for (i, p) in kept.iter().enumerate() {
                            for q in &kept[i + 1..] {
                                assert!(dist(*p, *q) >= plan.hole + wall - 1e-9, "1/{n} {values}: {p:?} {q:?} {}", dist(*p, *q));
                            }
                        }
                        // Each arm keeps a hole of its own, and only the longer one gives any up.
                        for row in &rows {
                            assert!(row.len() < 2 || row[1..].iter().any(|c| kept.contains(c)), "1/{n} {values}");
                        }
                        let longer = if a > b { &rows[0] } else { &rows[1] };
                        assert!(plan.left_out.iter().all(|c| longer.contains(c)), "1/{n} {values}");
                        // Its print face stays clear of every hole's chamfered mouth.
                        let f = flat_face(&rows, &plan);
                        for c in [0.3, 0.6] {
                            for h in &kept {
                                assert!(dist(f, *h) - plan.hole / 2.0 - c >= PRINT_FACE_MARGIN, "1/{n} {values}: {f:?} {h:?}");
                            }
                        }
                    }
                }
            }
        }
        // At 1/10 the default beam's second arm leaves its hole beside the bend out past 146°.
        assert!(plan_at(json!({"kind": "bent", "angle": 146}), 10.0).unwrap().left_out.is_empty());
        assert_eq!(plan_at(json!({"kind": "bent", "angle": 147}), 10.0).unwrap().left_out.len(), 1);
    }

    #[test]
    fn a_steep_bent_beam_is_made_without_the_crowded_hole() {
        let mut h = crate::tests::Fake::default();
        let out = super::super::execute(&mut h, "block", &json!({"kind": "bent", "holes": 4, "holes_b": 5, "angle": 150})).unwrap();
        let name = out["components"][0].as_str().unwrap().to_string();
        // Seven holes: the first arm's four, the shared one among them, and three of the second
        // arm's own four, the one beside the bend left out.
        let holes = h.sketch(&format!("{name} holes profile")).unwrap();
        assert_eq!(holes.len(), 7, "{holes:?}");
        let left = [round(10.0 * 150f64.to_radians().cos()), round(10.0 * 150f64.to_radians().sin())];
        assert_eq!(out["holes_left_out"], json!([left]));
        assert!(out["notes"].to_string().contains("left out"), "{}", out["notes"]);
        let mut h = crate::tests::Fake::default();
        let out = super::super::execute(&mut h, "block", &json!({"kind": "bent", "holes": 4, "holes_b": 5, "angle": 45})).unwrap();
        assert!(out.get("holes_left_out").is_none() && out.get("notes").is_none());
    }

    #[test]
    fn blocks_refuse_what_cannot_be_built() {
        let refused = |values: Value| match plan_at(values.clone(), 10.0) {
            Err(Failure::Input(field, _)) => field,
            other => panic!("{values}: {other:?}"),
        };
        assert_eq!(refused(json!({"kind": "tee", "holes": 4})), "holes");
        assert_eq!(refused(json!({"kind": "corner", "holes_b": 1})), "holes_b");
        assert_eq!(refused(json!({"holes": 31, "pitch": 12})), "holes");
        // The bed takes 250 mm a side: a plate's rows, a connector's second arm and a bent beam
        // whose arms reach past it together are refused too.
        assert_eq!(refused(json!({"kind": "plate", "holes": 5, "holes_b": 31})), "holes_b");
        assert_eq!(refused(json!({"kind": "plate", "holes": 31, "holes_b": 5})), "holes");
        assert_eq!(refused(json!({"kind": "corner", "holes": 3, "holes_b": 31})), "holes_b");
        assert_eq!(refused(json!({"kind": "tee", "holes": 3, "holes_b": 31})), "holes_b");
        assert_eq!(refused(json!({"kind": "bent", "holes": 3, "holes_b": 31, "angle": 15})), "holes_b");
        assert_eq!(refused(json!({"kind": "bent", "holes": 15, "holes_b": 15, "angle": 15})), "holes");
        // Two holes on each arm, bent so far that their own holes crowd each other: leaving one out
        // would leave an arm none.
        assert_eq!(refused(json!({"kind": "bent", "holes": 2, "holes_b": 2, "angle": 150})), "angle");
        assert_eq!(refused(json!({"pitch": 6, "hole": 5})), "hole");
        assert_eq!(refused(json!({"thickness": 1})), "thickness");
        // Under 2.5 mm a printed pin is too weak; a bought one is fine.
        assert_eq!(refused(json!({"kind": "pin", "pin": "snap", "hole": 2.5})), "hole");
        assert!(plan_at(json!({"kind": "pin", "pin": "snap", "hole": 2.5, "made": "bought"}), 10.0).is_ok());
    }
}
