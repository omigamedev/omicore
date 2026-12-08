//! The `split` entry (plan R3.2): a part too big for the bed, cut into pieces that fit, joined
//! across each seam, each piece a component of its own that stands on its cut face to print.
//!
//! A run reads the part (its mesh, its faces, its print face), plans the cuts and the connectors
//! ([`crate::cutting`]) and sizes the joint for the printer ([`crate::joints`]), and refuses what it
//! cannot do before it changes anything. Then it builds:
//! 1. the cuts, `solid.split_body`, each followed by `inspect.measure` to tell which body is which
//!    planned piece (a screwed lap's cut is three cuts and two joins);
//! 2. a 0.5 × 45° chamfer round each cut face's edges (`model.edges` names them after the cut);
//! 3. the joint: holes turned from sketches through both pieces at each connector; keys, a
//!    dovetail or jigsaw tabs added to one piece and cut, with clearance, from the other
//!    (`solid.combine` with `offset`); screw holes and nut traps across a lap;
//! 4. each piece renamed by its seams (A1 ↔ A2) and made a component (`component.from_bodies`);
//!    printed dowels a component of their own, placed in their holes, printing lying on a flat;
//! 5. each piece checked as print-check checks it, standing on its cut face (or as its joint
//!    needs), turned to the next way when that needs support, and marked to print so;
//! 6. the pieces moved apart, when asked.
//!
//! A part in a component placed away from the design's origin is copied into the design first
//! (SolidCraft 0.51.2's features picked by points fail there), and the original hidden.

use super::check::{classifier, cylinder_calls, cylinders, faces_of, mesh_at, print_face_flat, probe_of, read_mesh_in, Counted, Faces, MESH_REQUESTS, MESH_TRIANGLES};
use super::fastener::{as_v3, resolve, Body, Builder};
use super::{form, note, readme};
use crate::analysis::{self, Hints, Limits, Passes, Report};
use crate::cutting::{self, Cut, Hole, Plan, Setup, Stand, Zone};
use crate::geom::{add, cross, dot, norm, round, scale, sub, unit, unit_v3, v3, Facing, Frame, V3};
use crate::holes::{self, Bridges, Site, Spec};
use crate::joints::{self, Asked, Fit, Joint, Kind};
use crate::mesh::{basis, Mesh};
use omicore::hardware::{self, Clearance, Nut, NutEntry, Size};
use omicore::mesh::Detail;
use omicore::model::{self, Place, Run};
use omicore::outline::polygon;
use omicore::schema::{choice, flag, int, num, opt, pick, picks, Entry, Opt, Params, When};
use omicore::settings;
use omicore::sketch::{Plane, Sketch};
use omicore::{Failure, Host, Level};
use serde_json::{json, Value};

const MODES: [Opt; 3] = [
    opt("bed", "Fit the bed").image("pictures/mode-bed.png").tip("Finds the fewest cuts that make every piece fit the printer's bed, standing on its cut face"),
    opt("planes", "Along lines you draw").image("pictures/mode-planes.png").tip("Cuts along up to six planes: flat faces you pick, or straight lines of a sketch, cut along the sketch's normal"),
    opt("grid", "A grid, for plates").image("pictures/mode-grid.png").tip("Cuts a plate into even tiles that each fit the bed, square to its face"),
];

const JOINTS: [Opt; 9] = [
    opt("dowel", "Printed dowels").image("pictures/joint-dowel.png").tip("Holes square to the cut in both pieces, and pins printed lying down: strong across their layers"),
    opt("steel", "Steel dowels").image("pictures/joint-steel.png").tip("Holes for bought dowel pins, pressed or glued: the strongest, for seams taken apart often"),
    opt("filament", "Filament pins").image("pictures/joint-filament.png").tip("Holes for pieces of 1.75 mm filament: they line the pieces up for glue, and hold nothing"),
    opt("key", "Keys").image("pictures/joint-key.png").tip("Square keys with 45° sides on one cut face, in pockets in the other: they line up a seam with nothing to buy"),
    opt("dovetail", "Sliding dovetail").image("pictures/joint-dovetail.png").tip("A tongue on one piece slides into a groove in the other, upright as they print: for modules taken off and on"),
    opt("jigsaw", "Jigsaw edge").image("pictures/joint-jigsaw.png").tip("Dovetail tabs along the cut of a plate printed flat, into either piece in turn"),
    opt("lap", "Screwed lap").image("pictures/joint-lap.png").tip("A plate halved in thickness over an overlap, the halves screwed together through it: for load-bearing seams"),
    opt("magnet", "Magnets").image("pictures/joint-magnet.png").tip("Disc magnets in pockets in both cut faces: covers that come off"),
    opt("glue", "Glue").image("pictures/joint-glue.png").tip("A plain butt joint, chamfered, to glue: the weakest; for shells"),
];

const STEELS: [Opt; 4] = [opt("3", "Ø3"), opt("4", "Ø4"), opt("5", "Ø5"), opt("6", "Ø6")];

const MAGNETS: [Opt; 6] = [
    opt("5x2", "Ø5 × 2"),
    opt("6x2", "Ø6 × 2"),
    opt("6x3", "Ø6 × 3"),
    opt("8x3", "Ø8 × 3"),
    opt("10x3", "Ø10 × 3"),
    opt("12x3", "Ø12 × 3"),
];

const SCREWS: [Opt; 3] = [opt("M3", "M3"), opt("M4", "M4"), opt("M5", "M5")];

const FITS: [Opt; 5] = [
    opt("auto", "The joint's own").tip("Snug for printed dowels, filament pins, keys, tabs and magnets; press for steel dowels pressed in; sliding for a dovetail"),
    opt("press", "Press").tip("The printer profile's press fit: −0.10 to 0 on the diameter, over the hole compensation"),
    opt("snug", "Snug").tip("The profile's snug fit: +0.10 to +0.20 on the diameter"),
    opt("sliding", "Sliding").tip("The profile's sliding fit: +0.30 to +0.40 on the diameter"),
    opt("loose", "Loose").tip("The profile's loose fit: +0.50 to +0.60 on the diameter"),
];

/// The most planes a run takes, and no-cut zones.
const MOST_PLANES: u32 = 6;
const MOST_ZONES: u32 = 8;
/// The host calls a run may spend: a run has 256.
pub(crate) const BUDGET: usize = 246;
/// Socket head screws' standard lengths (ISO 4762), mm.
const SCREW_LENGTHS: [f64; 14] = [6.0, 8.0, 10.0, 12.0, 16.0, 20.0, 25.0, 30.0, 35.0, 40.0, 45.0, 50.0, 55.0, 60.0];

pub fn entry() -> Entry {
    let joint_is = |k: &'static str| When::Is("joint", k);
    let fields = vec![
        pick("body", "Part", &["body", "face"])
            .optional()
            .help("The body to split: click it, or a face of it. Your own body or an Omi part; it is cut in place, or copied into the design first when its component is placed elsewhere. Editing a split, leave it empty to split the same part again")
            .section("Part")
            .link(readme::SPLIT),
        choice("mode", "Where to cut", "bed", &MODES)
            .help("Fit the bed finds the fewest cuts that make each piece fit the printer profile's bed (250 × 250 mm on a P2S); or cut along planes you place, or a grid of tiles for a plate")
            .link(readme::SPLIT_MODES),
        picks("cuts", "Cut along", &["face", "sketch_curve"], MOST_PLANES)
            .optional()
            .help("Up to six cuts: a flat face (its plane), or a straight line of a sketch (the plane through it along the sketch's normal). Each cuts every piece it crosses")
            .when(When::Is("mode", "planes")),
        int("columns", "Columns (0 = as few as fit the bed)", 0, 0, 12).help("How many tiles along the plate's long way. 0 makes as few as fit the bed").when(When::Is("mode", "grid")),
        int("rows", "Rows (0 = as few as fit the bed)", 0, 0, 12).help("How many tiles across the plate. 0 makes as few as fit the bed").when(When::Is("mode", "grid")),
        picks("keep", "Keep cuts out of", &["face", "body"], MOST_ZONES)
            .optional()
            .help("Faces or bodies no cut may pass through: bearing seats, screw bosses, hinge lines. A face keeps the cuts out of the box round it")
            .when(When::NoneOf("mode", &["planes", "grid"])),
        choice("joint", "Joint", "dowel", &JOINTS)
            .help("What joins the pieces across each seam. Printed dowels by default; jigsaw edges and screwed laps for plates printed flat")
            .section("Joint")
            .link(readme::SPLIT_JOINTS),
        num("dowel", "Dowel Ø (mm)", 5.0, 3.0, 12.0)
            .help("The printed pins' diameter, in mm: 5 is the least that prints solid (Hubs), 4 to 8 suits most parts. Their holes are this, the fit and the hole compensation")
            .when(When::NoneOf("joint", &["steel", "filament", "key", "dovetail", "jigsaw", "lap", "magnet", "glue"])),
        choice("steel", "Steel dowel", "4", &STEELS).help("The bought dowel pins' diameter (ISO 8734 or ISO 2338), in mm. Their length is the standard one nearest twice the engagement").when(joint_is("steel")),
        flag("pressed", "Pressed in", true).help("Holes a press fit for the pins (the profile's press fit, with a 0.5 mm lead-in); off, a snug fit for gluing them").when(joint_is("steel")),
        num("engage", "Engagement (× Ø)", 1.5, 1.0, 3.0)
            .help("How far each pin reaches into each piece, in diameters: 1.5 is usual. The holes go 0.3 mm deeper and end in a 90° cone")
            .when(When::NoneOf("joint", &["key", "dovetail", "jigsaw", "lap", "magnet", "glue"])),
        num("key", "Key width (mm)", 6.0, 3.0, 20.0).help("The square keys' width at their root, in mm; their sides lean 45° to a 1 mm top").when(joint_is("key")),
        num("tongue", "Dovetail depth (mm)", 5.0, 2.0, 20.0).help("How far the tongue reaches into the other piece, in mm; it is twice that wide at its root, flaring 1:6").when(joint_is("dovetail")),
        num("pitch", "Tab pitch (mm)", 15.0, 10.0, 30.0).help("How far apart the jigsaw's tabs are, in mm: 10 to 20. Each is a dovetail 0.35 × the pitch wide at its neck").when(joint_is("jigsaw")),
        choice("screw", "Screws", "M3", &SCREWS).help("The screws through the lap: a clearance hole through both halves, and a nut trap under it where the lower half is thick enough; each two diameters in from the plate's edges").when(joint_is("lap")),
        choice("magnet", "Magnets", "6x3", &MAGNETS).help("The disc magnets' size, in mm: their pockets are this, the fit and the hole compensation, a tenth deeper in whole layers").when(joint_is("magnet")),
        int("count", "Connectors on each part of a seam (0 = 10 Ø apart)", 0, 0, 8)
            .help("How many connectors go on each part of each cut's section: 0 spreads them about ten diameters apart, two at least")
            .when(When::NoneOf("joint", &["dovetail", "jigsaw", "lap", "glue"])),
        choice("fit", "Fit", "auto", &FITS)
            .help("How tight the holes, pockets and tabs are: one of the printer profile's fits, on top of its hole compensation")
            .when(When::NoneOf("joint", &["glue"])),
        num("chamfer", "Cut-edge chamfer (mm × 45°)", 0.5, 0.0, 1.0)
            .help("A 45° chamfer round each cut face's edges, in mm: it takes the elephant's foot of a piece standing on its cut face, and leaves a groove to fill. 0 for none")
            .section("Printing")
            .link(readme::SPLIT_PRINT),
        num("apart", "Pieces apart (mm)", 0.0, 0.0, 1000.0).help("Moves the pieces this far apart, away from the part's middle, to see the seams: 0 leaves them where they are"),
    ];
    form("split", "Split", "Split", false, fields)
}

/// The joint the form asks for.
fn asked(p: &Params) -> Asked {
    let magnet = match p.choice("magnet") {
        "5x2" => (5.0, 2.0),
        "6x2" => (6.0, 2.0),
        "8x3" => (8.0, 3.0),
        "10x3" => (10.0, 3.0),
        "12x3" => (12.0, 3.0),
        _ => (6.0, 3.0),
    };
    Asked {
        kind: Kind::from_name(p.choice("joint")),
        dowel: p.num("dowel"),
        steel: p.choice("steel").parse().unwrap_or(4.0),
        pressed: p.flag("pressed"),
        engage: p.num("engage"),
        key: p.num("key"),
        tongue: p.num("tongue"),
        pitch: p.num("pitch"),
        magnet,
        screw: Size::from_name(p.choice("screw")).unwrap_or(Size::M3),
        fit: Fit::from_name(p.choice("fit")),
        count: p.int("count"),
    }
}

/// The body a pick names: a body pick's, or a face pick's body.
fn picked_body(pick: &Value) -> Option<String> {
    pick.get("name").or_else(|| pick.get("body")).and_then(Value::as_str).map(str::to_owned)
}

/// A plane, `dot(x, n) = o`, from a pick: a flat face's, or the plane through a sketch's straight
/// line along the sketch's normal.
fn plane_of(host: &mut dyn Host, pick: &Value) -> Result<(V3, f64), Failure> {
    let refuse = |why: String| Failure::Input("cuts", why);
    match pick.get("type").and_then(Value::as_str) {
        Some("face") => {
            let body = pick.get("body").and_then(Value::as_str).ok_or_else(|| refuse("a face pick names its body".into()))?;
            let at = pick.get("point").and_then(as_v3).ok_or_else(|| refuse("a face pick gives the point picked".into()))?;
            let reply = host.run("inspect.classify_points", json!({"body": body, "points": [v3(at)]}))?;
            let r = reply.get("results").and_then(|r| r.get(0)).cloned().unwrap_or(Value::Null);
            let n = r.get("normal").and_then(as_v3).and_then(unit).filter(|_| r.get("class").and_then(Value::as_str) == Some("on")).ok_or_else(|| refuse(format!("the point picked on `{body}` is on none of its faces")))?;
            let face = r.get("face").and_then(Value::as_str).unwrap_or_default().to_owned();
            let faces = faces_of(&host.run("model.faces", json!({"body": body}))?);
            if !faces.flats.iter().any(|f| f.name == face) {
                return Err(refuse(format!("the face picked on `{body}` is not flat: pick a flat face, or a sketch line")));
            }
            Ok((n, dot(at, n)))
        }
        Some(kind) if kind.contains("sketch_curve") => {
            let sketch = pick.get("sketch").cloned().unwrap_or(Value::Null);
            let id = pick.get("id").and_then(Value::as_str).unwrap_or_default();
            let s = host.run("sketch.inspect", json!({"sketch": sketch}))?;
            let curve = s.get("curves").and_then(Value::as_array).into_iter().flatten().find(|c| c.get("id").and_then(Value::as_str) == Some(id)).cloned().ok_or_else(|| refuse(format!("the sketch has no curve `{id}`")))?;
            if curve.get("type").and_then(Value::as_str) != Some("line") {
                return Err(refuse("pick a straight line of the sketch".into()));
            }
            let world = |point: &str| s.get("points").and_then(Value::as_array).into_iter().flatten().find(|q| q.get("id").and_then(Value::as_str) == Some(point)).and_then(|q| q.get("world")).and_then(as_v3);
            let (a, b) = (curve.get("start").and_then(Value::as_str).and_then(world), curve.get("end").and_then(Value::as_str).and_then(world));
            let plane = s.get("world_plane").or_else(|| s.get("plane"));
            let x = plane.and_then(|p| p.get("x_dir")).and_then(as_v3);
            let y = plane.and_then(|p| p.get("y_dir")).and_then(as_v3);
            let (Some(a), Some(b), Some(x), Some(y)) = (a, b, x, y) else { return Err(refuse("the sketch line can't be read".into())) };
            let along = sub(b, a);
            let n = unit(cross(along, cross(x, y))).ok_or_else(|| refuse("the sketch line has no length".into()))?;
            Ok((n, dot(a, n)))
        }
        _ => Err(refuse(format!("pick flat faces or sketch lines: {pick}"))),
    }
}

/// A no-cut zone from a pick: a body's box, or the box round a face.
fn zone_of(host: &mut dyn Host, pick: &Value, measured: &Value) -> Result<Zone, Failure> {
    let refuse = |why: String| Failure::Input("keep", why);
    match pick.get("type").and_then(Value::as_str) {
        Some("body") => {
            let name = picked_body(pick).ok_or_else(|| refuse("a body pick names the body".into()))?;
            let m = host.run("inspect.measure", json!({"bodies": [name]}))?;
            let b = m.get("bodies").and_then(|b| b.get(0)).and_then(|b| b.get("bbox")).cloned().unwrap_or(Value::Null);
            let _ = measured;
            match (b.get("min").and_then(as_v3), b.get("max").and_then(as_v3)) {
                (Some(lo), Some(hi)) => Ok(Zone { lo, hi }),
                _ => Err(refuse(format!("`{name}` can't be measured"))),
            }
        }
        _ => {
            let body = pick.get("body").and_then(Value::as_str).ok_or_else(|| refuse("a face pick names its body".into()))?;
            let at = pick.get("point").and_then(as_v3).ok_or_else(|| refuse("a face pick gives the point picked".into()))?;
            let reply = host.run("inspect.classify_points", json!({"body": body, "points": [v3(at)]}))?;
            let face = reply.get("results").and_then(|r| r.get(0)).and_then(|r| r.get("face")).and_then(Value::as_str).unwrap_or_default().to_owned();
            let faces = host.run("model.faces", json!({"body": body}))?;
            let f = faces.get("faces").and_then(Value::as_array).into_iter().flatten().find(|f| f.get("name").and_then(Value::as_str) == Some(face.as_str())).cloned().unwrap_or(Value::Null);
            let centre = f.get("centroid").and_then(as_v3).unwrap_or(at);
            let area = f.get("area").and_then(Value::as_f64).unwrap_or(0.0);
            let radius = f.get("cylinder").and_then(|c| c.get("radius")).and_then(Value::as_f64).unwrap_or(0.0);
            let half = (area.sqrt() / 2.0).max(radius) + 2.0;
            Ok(Zone { lo: centre.map(|c| c - half), hi: centre.map(|c| c + half) })
        }
    }
}

/// The holes of the part, for the planner: its cylinders that are holes, as far along their axes
/// as the part runs.
fn holes_of(part: &Mesh, cyls: &[analysis::Cylinder]) -> Vec<Hole> {
    cyls.iter()
        .filter(|c| c.hole)
        .map(|c| {
            let (lo, hi) = part.range(c.axis);
            let o = dot(c.origin, c.axis);
            Hole { origin: c.origin, axis: c.axis, radius: c.radius, from: lo - o, to: hi - o }
        })
        .collect()
}

/// The way a plate lies: its thinnest way across, when it is thin. `None` for a part that is no
/// plate: more than 25 mm thick, or a quarter of its narrower side.
fn plate_up(part: &Mesh, home: V3) -> Option<V3> {
    let mut best: Option<(f64, V3)> = None;
    for d in [home, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]].into_iter().chain(part.axes()) {
        let (lo, hi) = part.range(d);
        if best.is_none_or(|(t, _)| hi - lo < t - 1e-6) {
            best = Some((hi - lo, d));
        }
    }
    let (t, up) = best?;
    let (e1, e2) = basis(up);
    let w = |d: V3| {
        let (a, b) = part.range(d);
        b - a
    };
    (t <= 25.0 && t <= w(e1).min(w(e2)) / 4.0).then(|| if dot(up, home) < 0.0 { scale(up, -1.0) } else { up })
}

/// What a run's calls depend on, besides its plan and its joint.
struct Costs {
    /// A form's preview: no chamfers, no pieces checked.
    preview: bool,
    /// The cut faces' edges are chamfered.
    chamfer: bool,
    /// The pieces are moved apart.
    apart: bool,
    /// The part is copied into the design first.
    copied: bool,
    /// The most `model.mesh` requests each piece's check takes.
    mesh: usize,
}

/// The most calls a piece's check spends classifying points on its holes, and on its curved regions
/// over all the ways it is tried standing.
pub(crate) const CYLINDER_CALLS: usize = 2;
pub(crate) const PROBE_CALLS: usize = 3;

/// The calls a hole's cut takes: `solid.hole`, or a sketch and the revolve or extrude it is the
/// profile of.
fn cut_calls(cut: &holes::Cut) -> usize {
    match cut {
        holes::Cut::Hole(_) => 1,
        holes::Cut::Turn(_) | holes::Cut::Prism { .. } => 2,
    }
}

/// Every call a run sends once it starts building, at most, counted before it starts, so that a run
/// that would send more than it may is refused before anything changes: SolidCraft 0.51.2 counts
/// each command, each line for the Messages panel and each progress report, and ends a run past
/// its 256. `laps` and `tabs` are each seam's lap screws or jigsaw tabs, as the run will make them.
fn calls(plan: &Plan, kind: Kind, laps: &[Lap], tabs: &[Vec<(f64, bool)>], c: &Costs) -> usize {
    let pieces = plan.pieces.len();
    let sites: usize = plan.seams.iter().map(|s| s.sites.len()).sum();
    let seams = plan.seams.len();
    // The cuts: a progress report, the copy and the original hidden, the free suffix; each cut a
    // report, its split (a lap's three and two joins) and a measure.
    let mut n = 1 + if c.copied { 2 } else { 0 } + 2;
    n += plan.cuts.len() * (2 + if kind == Kind::Lap { 5 } else { 1 });
    // The chamfers: a report, each piece's edges and its chamfer.
    if c.chamfer {
        n += 1 + 2 * pieces;
    }
    // The joints: a report, then each seam's.
    n += 1;
    n += match kind {
        Kind::Dowel | Kind::Steel | Kind::Filament | Kind::Magnet => 2 * sites,
        Kind::Key => 4 * seams,
        Kind::Dovetail => 5 * seams,
        // Each way the tabs go: a sketch, an extrude, a trim each, the sockets and the join.
        Kind::Jigsaw => tabs.iter().map(|t| [true, false].iter().map(|w| t.iter().filter(|(_, way)| way == w).count()).filter(|k| *k > 0).map(|k| 4 + k).sum::<usize>()).sum(),
        // Each screw's cuts.
        Kind::Lap => laps.iter().map(|l| l.hole.as_ref().map_or(0, |h| l.spots.len() * h.cuts.iter().map(|(_, cut)| cut_calls(cut)).sum::<usize>())).sum(),
        Kind::Glue => 0,
    };
    // The pieces: a report, the free suffix, a rename each and their components.
    n += 1 + 2 + pieces + 1;
    // Printed dowels: their run's suffix, the design made active, the component, its sketch,
    // extrude and chamfer, its print face and the chamfer's cleared, a copy and a move a dowel, the
    // component made active again, its sketches hidden and the active one back, and a report.
    if kind == Kind::Dowel && sites > 0 {
        n += 12 + 2 * sites;
    }
    // The check: a report; each piece's measure and meshes, its faces, its holes and curved
    // regions classified, its print face and its line in the Messages panel.
    n += 1;
    if !c.preview {
        n += pieces * (1 + c.mesh + 1 + CYLINDER_CALLS + PROBE_CALLS + 1 + 1);
    }
    // Apart: the components listed, each piece's placement freed and moved.
    if c.apart {
        n += 1 + 2 * pieces;
    }
    // The component that was active made so again, and the run's line in the Messages panel.
    n + 2
}

/// The field to change, and what to do, when a split would take more calls than a run may send.
fn over_budget(kind: Kind, mode: &str) -> (&'static str, String) {
    let fewer = match mode {
        "planes" => "pick fewer cuts",
        "grid" => "set fewer columns or rows",
        _ => "split it in two runs: cut it in two along a plane first (Where to cut: Along lines you draw), then fit each half to the bed",
    };
    match kind {
        Kind::Dowel | Kind::Steel | Kind::Filament | Kind::Magnet => ("count", format!("set fewer connectors on each part of a seam (Connectors, from 2), or {fewer}")),
        Kind::Lap => ("screw", format!("use larger screws, which stand further apart (Screws), or {fewer}")),
        Kind::Jigsaw => ("pitch", format!("set a longer tab pitch (Tab pitch), or {fewer}")),
        Kind::Key | Kind::Dovetail | Kind::Glue => match mode {
            "planes" => ("cuts", fewer.to_owned()),
            "grid" => ("columns", fewer.to_owned()),
            _ => ("mode", fewer.to_owned()),
        },
    }
}

#[cfg(test)]
thread_local! {
    /// The calls the last run planned, and the mesh requests it gave each piece, for the tests to
    /// hold it to.
    pub(crate) static PLANNED: std::cell::Cell<(usize, usize)> = const { std::cell::Cell::new((0, 0)) };
}

/// A piece's way up, to try in turn: how it stands, and on what, in words.
#[derive(Clone, Debug)]
struct Way {
    up: V3,
    what: String,
}

/// The ways a planned piece could stand, best first: on its cut faces, largest first (not on one
/// a key stands out of); with its joint's fixed way up, or that turned over; then the best ways the
/// orientation search finds.
fn ways(plan: &Plan, k: usize, stand: Stand, j: &Joint, mesh: &Mesh, lim: &Limits) -> Vec<Way> {
    let mut out: Vec<Way> = Vec::new();
    match stand {
        Stand::CutFace => {
            let mut faces: Vec<(f64, V3, String)> = Vec::new();
            for s in &plan.seams {
                if s.below == k && j.kind != Kind::Key {
                    faces.push((s.area, scale(s.n, -1.0), format!("on its cut face {}1", s.letter)));
                }
                if s.above == k {
                    faces.push((s.area, s.n, format!("on its cut face {}2", s.letter)));
                }
            }
            faces.sort_by(|a, b| b.0.total_cmp(&a.0));
            out.extend(faces.into_iter().map(|(_, up, what)| Way { up, what }));
        }
        Stand::Fixed(up) => {
            out.push(Way { up, what: "flat, as the part prints".into() });
            out.push(Way { up: scale(up, -1.0), what: "upside down".into() });
        }
    }
    for o in analysis::orientations(mesh, lim, true).into_iter().take(4) {
        if !out.iter().any(|w| dot(w.up, o.up) > 0.999) {
            out.push(Way { up: o.up, what: format!("its best way up, {}", analysis::turn([0.0, 0.0, 1.0], o.up)) });
        }
    }
    out
}

/// Which of `bodies` (by their centres of mass, from `inspect.measure`) is each of `planned`
/// (by their meshes' centres): the nearest each, in turn.
fn match_bodies(measured: &Value, planned: &[Mesh]) -> Vec<String> {
    let mut found: Vec<(String, V3)> = measured
        .get("bodies")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|b| {
            let name = b.get("name")?.as_str()?.to_owned();
            let c = b.get("center_of_mass").and_then(as_v3).or_else(|| {
                let bb = b.get("bbox")?;
                Some(scale(add(bb.get("min").and_then(as_v3)?, bb.get("max").and_then(as_v3)?), 0.5))
            })?;
            Some((name, c))
        })
        .collect();
    let mut out = Vec::new();
    for m in planned {
        let c = m.centre();
        let Some(i) = (0..found.len()).min_by(|a, b| norm(sub(found[*a].1, c)).total_cmp(&norm(sub(found[*b].1, c)))) else { break };
        out.push(found.remove(i).0);
    }
    out
}

/// The pieces each cut leaves, in the plan's order: replays the cuts.
fn children(part: &Mesh, cuts: &[Cut]) -> Vec<Vec<Mesh>> {
    let mut list = vec![part.clone()];
    let mut out = Vec::new();
    for c in cuts {
        let (below, above) = list[c.piece].cut(c.n, c.o);
        let mut made: Vec<Mesh> = below.components();
        made.extend(above.components());
        out.push(made.clone());
        if made.is_empty() {
            continue;
        }
        list[c.piece] = made.remove(0);
        list.extend(made);
    }
    out
}

/// The sketch plane through `origin` with axes `x` and `y`, in the design itself. Each is the
/// profile of the extrude or the revolve that follows it, which SolidCraft hides it for.
fn sketch_in_design(host: &mut dyn Host, name: &str, origin: V3, x: V3, y: V3, outline: &[omicore::outline::Piece]) -> Result<Value, Failure> {
    let mut feature = Sketch::of(name, Plane::Across(0.0), outline).feature(0);
    feature["plane"] = crate::geom::plane(&Place::HOME, origin, x, y);
    let reply = host.run("timeline.add", json!({ "feature": feature }))?;
    if let Some(e) = reply.get("error").filter(|e| !e.is_null()) {
        return Err(Failure::Command("timeline.add".into(), format!("the sketch {name} could not be added: {e}")));
    }
    Ok(reply.get("feature").filter(|f| f.is_u64()).cloned().unwrap_or_else(|| json!(name)))
}

/// The body names a feature made, from its reply.
fn created(reply: &Value) -> Vec<String> {
    reply.get("created_bodies").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()
}

pub fn build(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    // Every call counted from the first, as SolidCraft counts them.
    let mut counted = Counted::new(host);
    let host = &mut counted;
    // ---- what was asked ------------------------------------------------------------------------
    let pick_v = p.raw("body").and_then(Value::as_array).and_then(|a| a.first()).cloned().ok_or_else(|| Failure::Input("body", "pick the part to split".into()))?;
    let world = picked_body(&pick_v).ok_or_else(|| Failure::Input("body", format!("pick a body or a face of one: {pick_v}")))?;
    let mode = p.choice("mode").to_owned();
    let a = asked(p);
    let kind = a.kind;
    let chamfer = if kind.for_plates() { 0.0 } else { p.num("chamfer") };
    let apart = p.num("apart");
    let cut_picks: Vec<Value> = p.raw("cuts").and_then(Value::as_array).cloned().unwrap_or_default();
    let keep_picks: Vec<Value> = p.raw("keep").and_then(Value::as_array).cloned().unwrap_or_default();
    if mode == "planes" && cut_picks.is_empty() {
        return Err(Failure::Input("cuts", "pick where to cut: flat faces or straight sketch lines".into()));
    }
    if cut_picks.len() > MOST_PLANES as usize {
        return Err(Failure::Input("cuts", format!("takes at most {MOST_PLANES} cuts")));
    }
    let preview = host.run("plugin.preview", json!({}))?.get("preview").and_then(Value::as_bool).unwrap_or(false);
    let s = settings::read(host)?;
    let printer = s.printer.clone();
    let joint = joints::size(&a, &printer);
    let lim = Limits::of(&printer);

    // ---- the part ------------------------------------------------------------------------------
    let names = host.run("inspect.measure", json!({"names_only": true}))?;
    let comps = host.run("component.list", json!({"compact": true, "bodies": true}))?;
    let body = resolve(&world, &names, &comps).map_err(|e| match e {
        Failure::Input(_, why) => Failure::Input("body", why),
        other => other,
    })?;
    let measured = host.run("inspect.measure", json!({"bodies": [world]}))?;
    let bb = measured.get("bodies").and_then(|b| b.get(0)).and_then(|b| b.get("bbox")).cloned().unwrap_or(Value::Null);
    let (Some(lo), Some(hi)) = (bb.get("min").and_then(as_v3), bb.get("max").and_then(as_v3)) else {
        return Err(Failure::Input("body", format!("`{world}` can't be measured: is it a solid?")));
    };
    let diag = norm(sub(hi, lo));
    let listed = host.run("model.faces", json!({"body": world}))?;
    let faces: Faces = faces_of(&listed);
    let marked = host.run("body.print_faces", json!({"bodies": [world]}))?;
    let print_face = marked.get("bodies").and_then(|b| b.get(0)).filter(|b| b.get("status").and_then(Value::as_str) == Some("set")).and_then(|b| b.get("face")).and_then(Value::as_str).map(str::to_owned);
    let flat = match &print_face {
        Some(name) => print_face_flat(host, &body, name, &faces)?,
        None => None,
    };
    let home = flat.map_or([0.0, 0.0, 1.0], |f| scale(f.normal, -1.0));
    // The planner's mesh: coarse, a three-hundredth of the part's size, read by the body's own
    // name in its component and placed in the world (`read_mesh`). SolidCraft refuses a mesh of
    // more triangles than it hands a plugin, and a refused request ends the run: the chord is
    // chosen first, as coarse as the body's detail needs (`mesh_at`), up to a tenth of its size.
    let coarse = {
        let want = (diag / 300.0).clamp(0.1, 2.0);
        // Its faces tell a free-form body, held to its estimate, from a gear.
        let mut detail = Detail::of(measured.pointer("/bodies/0").unwrap_or(&Value::Null));
        detail.listed(&listed);
        match mesh_at(host, &body, want, (diag / 10.0).max(want), &detail, 1)? {
            Some(m) => m.mesh,
            None => return Err(Failure::Input("body", format!("`{world}` is too detailed to split: its mesh would be more than the {MESH_TRIANGLES} triangles SolidCraft hands a plugin"))),
        }
    };
    let cyls = cylinders(host, &world, &faces, home, &coarse)?;
    let plate = plate_up(&coarse, home);
    if kind.for_plates() && plate.is_none() {
        return Err(Failure::Input("joint", format!("{} is for plates printed flat, up to 25 mm thick: `{world}` is no plate; use dowels", kind.name())));
    }
    if mode == "grid" && plate.is_none() {
        return Err(Failure::Input("mode", format!("a grid is for plates up to 25 mm thick: `{world}` is no plate; fit the bed or place the cuts")));
    }
    // A dovetail slides along the way up the part prints, so its pieces print with their tongue
    // and groove upright, the profile in the layers.
    let slide = (kind == Kind::Dovetail).then_some(home);
    let mut zones = Vec::new();
    for k in &keep_picks {
        zones.push(zone_of(host, k, &measured)?);
    }
    let mut needs = joints::needs(&joint, &printer, plate, slide);
    // How far the joint makes a piece reach past each of its cuts: a lap half its overlap, keys,
    // a tongue or tabs their depth. A piece between two seams reaches past both, so the pieces are
    // planned on a bed short of that, twice.
    let grow = if kind == Kind::Lap { overlap(&joint, plate.map_or(5.0, |u| thickness(&coarse, u))) / 2.0 } else { joints::grows(&joint) };
    if kind == Kind::Lap {
        needs.min_piece = needs.min_piece.max(grow + 3.0);
    }
    let usable = printer.usable();
    let bed = usable.map(|b| round(b - 2.0 * grow));
    let setup = Setup { bed, needs, zones, holes: holes_of(&coarse, &cyls), overhang: printer.overhang, up: plate.unwrap_or(home) };

    // ---- the plan --------------------------------------------------------------------------------
    // Uncut, a part has no joint to reach past a cut: it is measured against the bed itself.
    let whole_up = match setup.needs.stand {
        Stand::Fixed(up) => up,
        Stand::CutFace => setup.up,
    };
    if mode == "bed" && cutting::fits(&coarse, whole_up, usable) {
        return Err(Failure::Input("mode", format!("`{world}` fits the bed already, {} × {} × {} mm usable: nothing to split", usable[0], usable[1], usable[2])));
    }
    let cuts = match mode.as_str() {
        "planes" => {
            let mut planes = Vec::new();
            for pick in &cut_picks {
                planes.push(plane_of(host, pick)?);
            }
            cutting::through_all(&coarse, &planes)
        }
        "grid" => {
            let up = plate.unwrap_or(home);
            let planes = cutting::grid(&coarse, up, p.int("columns"), p.int("rows"), bed);
            cutting::through_all(&coarse, &planes)
        }
        _ => cutting::fit_bed(&coarse, &setup).map_err(|why| Failure::Input(size_field(kind), why))?,
    };
    if cuts.is_empty() {
        return Err(match mode.as_str() {
            "bed" => Failure::Input("mode", format!("`{world}` fits the bed already, {} × {} × {} mm usable: nothing to split", usable[0], usable[1], usable[2])),
            "grid" => Failure::Input("columns", format!("`{world}` fits the bed in one tile: set columns or rows to cut it")),
            _ => Failure::Input("cuts", format!("the planes picked miss `{world}`")),
        });
    }
    let plan = cutting::plan(&coarse, cuts, &setup);
    // Every piece thick enough across each of its cuts for the joint, however the cuts were made.
    for s in &plan.seams {
        let thin = s.reach[0].min(s.reach[1]);
        if thin < setup.needs.min_piece - 1e-6 {
            let (field, change) = match mode.as_str() {
                "planes" => ("cuts", "place the cuts further apart"),
                "grid" => ("columns", "make fewer tiles"),
                _ => (size_field(kind), "use a smaller joint"),
            };
            let glue = if kind == Kind::Glue { "" } else { ", or glue" };
            return Err(Failure::Input(field, format!("a piece at seam {} is {} mm thick across its cut, and the joint, {}, needs {} mm: {change}{glue}", s.letter, round(thin), kind.name(), round(setup.needs.min_piece))));
        }
    }
    for s in &plan.seams {
        if kind.at_points() && s.sites.len() < 2 {
            return Err(Failure::Input(size_field(kind), format!("seam {} has no room for two connectors {} mm from its edges and from each other: use smaller ones, or glue", s.letter, round(joint.size.max(2.0 * printer.line + 1.0)))));
        }
    }
    // A lap's screws and a jigsaw's tabs across each seam, placed before anything changes.
    let laps: Vec<Lap> = if kind == Kind::Lap { plan.seams.iter().map(|s| lap(s, &plan, &coarse, &joint, &a, &printer, plate.unwrap_or(home))).collect() } else { Vec::new() };
    let tabs: Vec<Vec<(f64, bool)>> = if kind == Kind::Jigsaw { plan.seams.iter().map(|s| jigsaw(s, &setup, &joint, &printer, plate.unwrap_or(home))).collect() } else { Vec::new() };
    // Every call the rest of the run sends, counted before it sends one: with a piece's mesh read
    // in one request, then in as many more as the calls left over give each piece.
    let mut costs = Costs { preview, chamfer: chamfer > 0.0 && !preview, apart: apart > 0.0, copied: body.component != 0, mesh: 1 };
    let least = host.calls + calls(&plan, kind, &laps, &tabs, &costs);
    if least > BUDGET {
        let (field, change) = over_budget(kind, &mode);
        return Err(Failure::Input(
            field,
            format!(
                "{} pieces and {} seams joined by {} would take {least} SolidCraft commands, and a run may send {BUDGET} (SolidCraft's 256, less what Edit part needs to put the part back): {change}",
                plan.pieces.len(),
                plan.seams.len(),
                kind.name()
            ),
        ));
    }
    if !preview && !plan.pieces.is_empty() {
        costs.mesh = (1 + (BUDGET - least) / plan.pieces.len()).min(MESH_REQUESTS);
    }
    #[cfg(test)]
    PLANNED.with(|c| c.set((host.calls + calls(&plan, kind, &laps, &tabs, &costs), costs.mesh)));
    let copied = costs.copied;

    // ---- the cuts --------------------------------------------------------------------------------
    host.progress(0.1, "cutting");
    // The pieces are named after the body's own name: a later placement's world name is
    // `Body (Component:2)`.
    let stem = body.def.trim_end_matches(|c: char| c == ')' || c.is_ascii_digit() || c == '(' || c == ' ').to_owned();
    let stem = if stem.is_empty() { body.def.clone() } else { stem };
    let mut source = world.clone();
    let mut warnings: Vec<String> = Vec::new();
    if copied {
        // Features picked by points fail in a component placed away from the origin: work on a
        // copy in the design, and hide the original.
        let reply = host.run("component.copy_bodies", json!({"bodies": [world], "component": "root"}))?;
        source = reply.get("bodies").and_then(|b| b.get(0)).and_then(Value::as_str).map(str::to_owned).ok_or_else(|| Failure::Command("component.copy_bodies".into(), "its reply names no copy".into()))?;
        host.run("browser.visibility", json!({"visible": false, "items": [world]}))?;
        warnings.push(format!("`{world}` is in a component placed away from the design's origin: its pieces were cut from a copy of it in the design, and it is hidden"));
    }
    let made = children(&coarse, &plan.cuts);
    let mut bodies: Vec<String> = vec![source.clone()];
    let mut split_features: Vec<u64> = Vec::new();
    let (suffix, _) = model::free_suffix(host, &[format!("{stem} cut")])?;
    for (k, c) in plan.cuts.iter().enumerate() {
        host.progress(0.1 + 0.3 * k as f32 / plan.cuts.len() as f32, &format!("cut {}", k + 1));
        let name = format!("{stem} cut {}{suffix}", k + 1);
        let target = bodies[c.piece].clone();
        let mut made_bodies: Vec<String> = Vec::new();
        if kind == Kind::Lap {
            // Three cuts and two joins: the plate halved in thickness over the overlap.
            let up = plate.unwrap_or(home);
            let (zl, zh) = made[k].iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), m| {
                let (a, b) = m.range(up);
                (l.min(a), h.max(b))
            });
            let mid = (zl + zh) / 2.0;
            let half = overlap(&joint, zh - zl) / 2.0;
            let first = host.run("solid.split_body", json!({"body": target, "plane": {"origin": v3(scale(c.n, c.o - half)), "normal": unit_v3(c.n)}, "name": format!("{name} a")}))?;
            split_features.extend(first.get("feature").and_then(Value::as_u64));
            // The original keeps the side its normal points to: the rest, past the overlap's start.
            let low = created(&first);
            let rest = target.clone();
            let second = host.run("solid.split_body", json!({"body": rest, "plane": {"origin": v3(scale(c.n, c.o + half)), "normal": unit_v3(c.n)}, "name": format!("{name} b")}))?;
            split_features.extend(second.get("feature").and_then(Value::as_u64));
            // `rest` is now past the overlap's end; the middle is the new body.
            let middle = created(&second);
            let mid_name = middle.first().cloned().ok_or_else(|| Failure::Command("solid.split_body".into(), "the overlap was not cut".into()))?;
            let third = host.run("solid.split_body", json!({"body": mid_name, "plane": {"origin": v3(scale(up, mid)), "normal": unit_v3(up)}, "name": format!("{name} c")}))?;
            split_features.extend(third.get("feature").and_then(Value::as_u64));
            let lower = created(&third);
            let below = low.first().cloned().unwrap_or_default();
            let upper_middle = mid_name.clone();
            let lower_middle = lower.first().cloned().unwrap_or_default();
            host.run("solid.combine", json!({"target": below, "tools": [lower_middle], "operation": "join", "name": format!("{name} lower lap")}))?;
            host.run("solid.combine", json!({"target": rest, "tools": [upper_middle], "operation": "join", "name": format!("{name} upper lap")}))?;
            made_bodies.push(below);
            made_bodies.push(rest);
        } else {
            let reply = host.run("solid.split_body", json!({"body": target, "plane": {"origin": v3(scale(c.n, c.o)), "normal": unit_v3(c.n)}, "name": name}))?;
            split_features.extend(reply.get("feature").and_then(Value::as_u64));
            made_bodies.push(target.clone());
            made_bodies.extend(created(&reply));
        }
        let measured = host.run("inspect.measure", json!({"bodies": made_bodies}))?;
        let matched = match_bodies(&measured, &made[k]);
        if matched.len() != made[k].len() {
            return Err(Failure::Command("solid.split_body".into(), format!("cut {} made {} pieces where {} were planned", k + 1, made_bodies.len(), made[k].len())));
        }
        bodies[c.piece] = matched[0].clone();
        bodies.extend(matched[1..].iter().cloned());
    }

    // ---- chamfers round the cut faces ----------------------------------------------------------
    if chamfer > 0.0 && !preview {
        host.progress(0.45, "chamfering");
        for (k, b) in bodies.iter().enumerate() {
            // A chamfer that would meet the one across a narrow part of the cut face is refused,
            // which ends the run: an edge along a part of its cut face narrower than three chamfers
            // (a thin wall cut across, a thin rib of a wider face) keeps sharp, and a piece whose
            // cut faces are that narrow everywhere does not ask for its edges.
            let faces = cut_faces(&plan, k);
            if let Some(w) = too_narrow(&faces, chamfer) {
                warnings.push(format!("the cut edges of `{b}` are not chamfered: its cut face is about {w:.1} mm wide in places, under three {chamfer} mm chamfers"));
                continue;
            }
            let edges = host.run("model.edges", json!({"body": b}))?;
            let is_cut = |face: &str| split_features.iter().any(|f| face.starts_with(&format!("F{f}:section")));
            let (mids, narrow) = chamfered(&faces, &edges, &is_cut, chamfer);
            if let Some(w) = narrow.iter().copied().reduce(f64::min) {
                warnings.push(if mids.is_empty() {
                    format!("the cut edges of `{b}` are not chamfered: its cut face is about {w:.1} mm wide in places, under three {chamfer} mm chamfers")
                } else {
                    format!("{} of the cut edges of `{b}` are not chamfered: its cut face is about {w:.1} mm wide along them, under three {chamfer} mm chamfers", narrow.len())
                });
            }
            if mids.is_empty() {
                continue;
            }
            host.run("solid.chamfer", json!({"edges": mids, "distance": chamfer, "tangent_chain": false, "body": b, "name": format!("{b} cut chamfer{suffix}")}))?;
        }
    }

    // ---- the joints ------------------------------------------------------------------------------
    host.progress(0.55, "joints");
    let mut hardware: Vec<String> = Vec::new();
    let mut seams_out: Vec<Value> = Vec::new();
    let root = Body { world: source.clone(), def: source.clone(), component: 0, occurrence: None, place: Place::HOME, path: Vec::new() };
    for (si, s) in plan.seams.iter().enumerate() {
        let (below, above) = (bodies[s.below].clone(), bodies[s.above].clone());
        let tag = format!("{stem} seam {}{suffix}", s.letter);
        // What this seam's jigsaw tabs or lap screws come to, for the reply.
        let mut tabs_made = 0usize;
        let mut screws_made = 0usize;
        match kind {
            Kind::Dowel | Kind::Steel | Kind::Filament | Kind::Magnet => {
                let profile = joints::hole_profile(&joint);
                for (i, site) in s.sites.iter().enumerate() {
                    let name = format!("{tag} hole {}", i + 1);
                    let sk = sketch_in_design(host, &format!("{name} sketch"), *site, s.e1, s.n, &[polygon(&profile)])?;
                    host.run("solid.revolve", json!({"sketch": sk, "axis": {"origin": v3(*site), "dir": unit_v3(s.n)}, "operation": "cut", "targets": [below, above], "name": name}))?;
                }
            }
            Kind::Key => {
                let origin = scale(s.n, s.o);
                let squares: Vec<omicore::outline::Piece> = s.sites.iter().map(|q| polygon(&joints::key_square([dot(*q, s.e1), dot(*q, s.e2)], joint.size))).collect();
                let sk = sketch_in_design(host, &format!("{tag} keys sketch"), origin, s.e1, s.e2, &squares)?;
                let reply = host.run("solid.extrude", json!({"sketch": sk, "distance": joint.depth, "taper": "-45 deg", "operation": "new", "name": format!("{tag} keys"), "body_name": format!("{tag} keys")}))?;
                let keys = created(&reply);
                host.run("solid.combine", json!({"target": above, "tools": keys, "operation": "cut", "keep_tools": true, "offset": joint.side, "name": format!("{tag} key pockets")}))?;
                host.run("solid.combine", json!({"target": below, "tools": keys, "operation": "join", "name": format!("{tag} keys joined")}))?;
            }
            Kind::Dovetail => {
                let slide = slide.unwrap_or(home);
                let w = unit(cross(slide, s.n)).unwrap_or(s.e1);
                let centre = s.room.iter().fold([0.0; 3], |acc, q| add(acc, *q));
                let centre = scale(centre, 1.0 / s.room.len().max(1) as f64);
                let (lo_s, hi_s) = s.room.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), q| (l.min(dot(*q, slide)), h.max(dot(*q, slide))));
                let length = (hi_s - lo_s) + 4.0 * printer.line + 20.0;
                let sk = sketch_in_design(host, &format!("{tag} tongue sketch"), centre, w, s.n, &[polygon(&joints::tongue(joint.depth))])?;
                let reply = host.run("solid.extrude", json!({"sketch": sk, "distance": round(length), "direction": "symmetric", "operation": "new", "name": format!("{tag} tongue"), "body_name": format!("{tag} tongue")}))?;
                let tongue = created(&reply);
                host.run("solid.combine", json!({"target": tongue[0], "tools": [above], "operation": "intersect", "keep_tools": true, "name": format!("{tag} tongue trimmed")}))?;
                host.run("solid.combine", json!({"target": above, "tools": tongue, "operation": "cut", "keep_tools": true, "offset": joint.side, "name": format!("{tag} groove")}))?;
                host.run("solid.combine", json!({"target": below, "tools": tongue, "operation": "join", "name": format!("{tag} tongue joined")}))?;
            }
            Kind::Jigsaw => {
                let up = plate.unwrap_or(home);
                let along = unit(cross(up, s.n)).unwrap_or(s.e1);
                let placed = &tabs[si];
                tabs_made = placed.len();
                if placed.is_empty() {
                    warnings.push(format!("seam {} has no room for a jigsaw tab: it is a plain seam, to glue", s.letter));
                }
                // The tabs are drawn on the plate's middle and pushed through it both ways.
                let (zl, zh) = across(&plan.pieces[s.below], s.n, s.o, up);
                let thick = (zh - zl) + 10.0;
                let origin = add(scale(s.n, s.o), scale(up, (zl + zh) / 2.0));
                for (way, into, from) in [(1.0, above.clone(), below.clone()), (-1.0, below.clone(), above.clone())] {
                    let mine: Vec<omicore::outline::Piece> = placed.iter().filter(|(_, w)| (*w) == (way > 0.0)).map(|(x, _)| polygon(&joints::tab(*x, joint.size, way))).collect();
                    if mine.is_empty() {
                        continue;
                    }
                    let side = if way > 0.0 { "out" } else { "in" };
                    let sk = sketch_in_design(host, &format!("{tag} tabs {side} sketch"), origin, along, s.n, &mine)?;
                    let reply = host.run("solid.extrude", json!({"sketch": sk, "distance": round(thick), "direction": "symmetric", "operation": "new", "name": format!("{tag} tabs {side}"), "body_name": format!("{tag} tabs {side}")}))?;
                    let tabs = created(&reply);
                    for t in &tabs {
                        host.run("solid.combine", json!({"target": t, "tools": [into], "operation": "intersect", "keep_tools": true, "name": format!("{t} trimmed")}))?;
                    }
                    host.run("solid.combine", json!({"target": into, "tools": tabs, "operation": "cut", "keep_tools": true, "offset": joint.side, "name": format!("{tag} tab sockets {side}")}))?;
                    host.run("solid.combine", json!({"target": from, "tools": tabs, "operation": "join", "name": format!("{tag} tabs {side} joined")}))?;
                }
            }
            Kind::Lap => {
                let lap = &laps[si];
                let up = plate.unwrap_or(home);
                match &lap.hole {
                    Ok(hole) => {
                        for (i, q) in lap.spots.iter().enumerate() {
                            let at = add(sub(*q, scale(up, dot(*q, up))), scale(up, lap.zl));
                            let face = Frame::new(at, scale(up, -1.0), up);
                            let mut b = Builder { host: &mut *host, sketches: Vec::new() };
                            for (j, (label, cut)) in hole.cuts.iter().enumerate() {
                                let name = if j == 0 { format!("{tag} screw {}", i + 1) } else { format!("{tag} screw {} {label}", i + 1) };
                                b.cut_into(&root, &face, &name, cut, &[below.clone(), above.clone()])?;
                            }
                            screws_made += 1;
                        }
                    }
                    Err(why) => warnings.push(format!("seam {} has no screw holes: {why}", s.letter)),
                }
                if screws_made < 2 {
                    warnings.push(format!(
                        "seam {} has room for {screws_made} screw{} {} mm from the plate's edges and holes: a lap wants two at least; use smaller screws, or a longer seam",
                        s.letter,
                        if screws_made == 1 { "" } else { "s" },
                        round(lap.edge)
                    ));
                }
                if screws_made > 0 {
                    // Long enough to pass both halves, and a washer and a nut when there is no trap.
                    let nut = Nut::Iso4032.dims(a.screw).map_or(0.8 * joint.size, |d| d.height);
                    let need = if lap.nut_fits { lap.thick } else { lap.thick + 0.5 + nut + 1.0 };
                    let length = SCREW_LENGTHS.iter().copied().find(|l| *l >= need - 1e-9).unwrap_or(need.ceil());
                    hardware.push(format!("{screws_made} × {} × {length} socket head screw (ISO 4762){}", a.screw.name(), if lap.nut_fits { ", a nut (ISO 4032) pressed into the trap under each" } else { ", a washer and a nut (ISO 4032) under each" }));
                }
            }
            Kind::Glue => {}
        }
        let mut seam = json!({
            "seam": s.letter.to_string(),
            "between": [format!("{stem} {}1", s.letter), format!("{stem} {}2", s.letter)],
            "plane": {"normal": unit_v3(s.n), "at_mm": round(s.o)},
            "area_mm2": (s.area * 10.0).round() / 10.0,
            "connectors": s.sites.len(),
            "at": s.sites.iter().map(|q| v3(*q)).collect::<Vec<_>>(),
        });
        match kind {
            Kind::Jigsaw => seam["tabs"] = json!(tabs_made),
            Kind::Lap => seam["screws"] = json!(screws_made),
            _ => {}
        }
        seams_out.push(seam);
    }
    // Each sketch drawn here is the profile of the extrude or the revolve after it, which SolidCraft
    // hides it for: no Sketches folder is hidden, which would hide the user's own sketches too (#59).

    // ---- the pieces as components, named by their seams ----------------------------------------
    host.progress(0.7, "pieces");
    let mut labels: Vec<Vec<String>> = vec![Vec::new(); bodies.len()];
    for s in &plan.seams {
        labels[s.below].push(format!("{}1", s.letter));
        labels[s.above].push(format!("{}2", s.letter));
    }
    let piece_stems: Vec<String> = labels.iter().map(|l| format!("{stem} {}", l.join(" "))).collect();
    let (piece_suffix, active) = model::free_suffix(host, &piece_stems)?;
    let piece_names: Vec<String> = piece_stems.iter().map(|n| format!("{n}{piece_suffix}")).collect();
    for (b, n) in bodies.iter().zip(&piece_names) {
        if b != n {
            host.run("body.rename", json!({"body": b, "name": n}))?;
        }
    }
    let from = host.run("component.from_bodies", json!({"bodies": piece_names}))?;
    let piece_comps: Vec<u64> = from.get("components").and_then(Value::as_array).into_iter().flatten().filter_map(|c| c.get("component").and_then(Value::as_u64)).collect();
    // Seams in the reply, by the pieces' names.
    for (out, s) in seams_out.iter_mut().zip(&plan.seams) {
        out["between"] = json!([piece_names[s.below], piece_names[s.above]]);
    }

    // ---- printed dowels ------------------------------------------------------------------------
    let mut pins_out = Value::Null;
    // The pins' bodies laid on a print face; the pieces' follow.
    let mut print_faces: Vec<String> = Vec::new();
    let total_sites: usize = plan.seams.iter().map(|s| s.sites.len()).sum();
    if kind == Kind::Dowel && total_sites > 0 {
        let pin_stem = format!("{stem} pin Ø{} × {}", round(joint.size), round(joint.pin));
        let mut run = Run::start_in_design(host, std::slice::from_ref(&pin_stem), "XY")?.previewing(preview);
        let (part, pin_name) = run.part(&pin_stem)?;
        let sk = run.sketch(&Sketch::of(format!("{pin_name} sketch"), Plane::Across(0.0), &joints::dowel_outline(&joint)))?;
        run.feature("solid.extrude", json!({"sketch": sk, "distance": joint.pin, "operation": "new", "name": pin_name, "body_name": pin_name}))?;
        let r = joint.size / 2.0;
        let f = r - joint.flat;
        let ends: Vec<V3> = [0.0, joint.pin].iter().flat_map(|&z| [[r, 0.0, z], [-r, 0.0, z], [0.0, f, z], [0.0, -f, z]]).map(|q| run.world(q)).collect();
        if !preview {
            let body = run.body();
            run.feature("solid.chamfer", json!({"edges": ends, "distance": 0.5f64.min(joint.flat), "tangent_chain": false, "body": body, "name": format!("{pin_name} ends")}))?;
        }
        // It prints lying on a flat.
        run.print_face([0.0, -f, joint.pin / 2.0])?;
        let mut first = true;
        for s in &plan.seams {
            for q in &s.sites {
                let y = cross(s.n, s.e1);
                let place = Place { x: s.e1, y, z: s.n, at: sub(*q, scale(s.n, joint.pin / 2.0)) };
                if first {
                    run.place(part, place);
                    first = false;
                } else {
                    run.again(part, place)?;
                }
            }
        }
        let mut pin_reply = json!({});
        run.finish(&mut pin_reply)?;
        pins_out = json!({"component": pin_name, "count": total_sites, "diameter_mm": joint.size, "length_mm": joint.pin, "flats_mm": joint.flat, "print": "lying on a flat, its ends chamfered 0.5 mm"});
        if let Some(w) = pin_reply.get("warnings").and_then(Value::as_array) {
            warnings.extend(w.iter().filter_map(Value::as_str).map(str::to_owned));
        }
        if let Some(marked) = pin_reply.get("print_faces").and_then(Value::as_array) {
            print_faces.extend(marked.iter().filter_map(Value::as_str).map(str::to_owned));
        }
    }

    // ---- each piece checked, and marked to print so ----------------------------------------------
    host.progress(0.8, "checking the pieces");
    let mut pieces_out: Vec<Value> = Vec::new();
    let mut marked: Vec<String> = Vec::new();
    let mut all_pass = true;
    let mut all_fit = true;
    let stand = setup.needs.stand;
    for (k, name) in piece_names.iter().enumerate() {
        let planned = &plan.pieces[k];
        let mut entry = json!({"name": name});
        let (pl, ph) = planned.bbox();
        entry["size_mm"] = json!([0, 1, 2].map(|i| round(ph[i] - pl[i])));
        entry["volume_mm3"] = json!((planned.volume() * 10.0).round() / 10.0);
        if preview {
            pieces_out.push(entry);
            continue;
        }
        let piece_body = Body { world: name.clone(), def: name.clone(), component: piece_comps.get(k).copied().unwrap_or(0), occurrence: None, place: Place::HOME, path: Vec::new() };
        let listed = host.run("model.faces", json!({"body": name}))?;
        let fine = read_mesh_in(host, &piece_body, norm(sub(ph, pl)), costs.mesh, Some(&listed))?;
        let piece_faces = faces_of(&listed);
        // Its holes are told apart, and its curved regions named, in the calls planned for them:
        // a piece of more holes than they classify is checked without knowing them.
        let holes_known = cylinder_calls(&piece_faces) <= CYLINDER_CALLS;
        let mut probes = PROBE_CALLS;
        // The ways that fit the bed as made first, each kept in its order: a piece too big for the
        // bed can't be printed at all, one that needs support can. The planner took a piece that
        // fits standing on any of its cut faces, not only on its largest.
        let (fitting, too_big): (Vec<Way>, Vec<Way>) = ways(&plan, k, stand, &joint, &fine, &lim).into_iter().partition(|w| cutting::fits(&fine, w.up, usable));
        let fit_count = fitting.len();
        let mut best: Option<(Way, bool, Report)> = None;
        for (i, w) in fitting.into_iter().chain(too_big).enumerate() {
            let fits = i < fit_count;
            // Of the ways that fit, the one with fewest errors; one that does not fit only when none does.
            if !fits && best.as_ref().is_some_and(|(_, fitted, _)| *fitted) {
                break;
            }
            let hints = Hints { cylinders: if i == 0 && holes_known { cylinders(host, name, &piece_faces, w.up, &fine)? } else { Vec::new() }, probe: probe_of(name), material: None };
            let bed = fine.range(w.up).0;
            let mut failed = None;
            let mut sent = 0;
            let report = analysis::check(&fine, w.up, bed, &lim, &hints, Passes { walls: true, slices: true, necks: false }, &mut classifier(host, name, probes, &mut failed, &mut sent));
            if let Some(e) = failed {
                return Err(e);
            }
            probes -= sent;
            let better = best.as_ref().is_none_or(|(_, _, r)| report.errors() < r.errors());
            if better {
                best = Some((w, fits, report));
            }
            if best.as_ref().is_some_and(|(_, _, r)| r.errors() == 0) {
                break;
            }
        }
        let Some((way, fits, report)) = best else { continue };
        all_pass &= report.errors() == 0;
        // Its size as made, its joint's keys, tongue or tabs and all, and whether it fits the bed
        // standing so.
        let (fl, fh) = fine.bbox();
        entry["size_mm"] = json!([0, 1, 2].map(|i| round(fh[i] - fl[i])));
        all_fit &= fits;
        entry["fits_bed"] = json!(fits);
        if !fits {
            warnings.push(format!("`{name}` is larger than the bed's usable {} × {} × {} mm standing {}: cut it again, or with smaller joints", usable[0], usable[1], usable[2], way.what));
        }
        // Its print face: the flat face it stands on, lowest along its way up.
        let low = fine.range(way.up).0;
        let face = piece_faces.flats.iter().filter(|f| dot(f.normal, way.up) < -0.999 && (dot(f.point, way.up) - low).abs() < 0.05).max_by(|a, b| a.area.total_cmp(&b.area));
        match face {
            // A point `model.faces` gives on a flat face: SolidCraft marks the face it is on.
            Some(f) => {
                host.run("body.print_face", json!({"body": name, "point": v3(f.point)}))?;
                entry["print_face"] = json!(f.name);
                marked.push(name.clone());
            }
            None => warnings.push(format!("`{name}` has no flat face to stand on {}: mark its print face yourself", way.what)),
        }
        entry["standing"] = json!(way.what);
        entry["up"] = json!(way.up.map(|x| (x * 1e4).round() / 1e4 + 0.0));
        entry["status"] = json!(report.status());
        entry["errors"] = json!(report.errors());
        entry["warnings"] = json!(report.warnings());
        if report.errors() > 0 {
            entry["problems"] = json!(report.problems.iter().filter(|q| q.severity == analysis::Severity::Error).take(5).map(|q| json!({"kind": q.kind, "what": q.what, "at": v3(q.at), "fixes": q.fixes})).collect::<Vec<_>>());
        }
        let level = if report.errors() > 0 { Level::Error } else if report.warnings() > 0 { Level::Warn } else { Level::Info };
        host.log(level, &format!("{name}: {}, standing {}", report.status(), way.what));
        pieces_out.push(entry);
    }

    // ---- apart -----------------------------------------------------------------------------------
    if apart > 0.0 {
        let list = host.run("component.list", json!({"compact": true, "bodies": true}))?;
        let centre = coarse.centre();
        for (k, comp) in piece_comps.iter().enumerate() {
            let c = list.get("components").and_then(Value::as_array).into_iter().flatten().find(|c| c.get("id").and_then(Value::as_u64) == Some(*comp));
            let Some(occ) = c.and_then(|c| c.get("occurrences")).and_then(|o| o.get(0)) else { continue };
            let Some(id) = occ.get("id").and_then(Value::as_u64) else { continue };
            if occ.get("grounded").and_then(Value::as_bool) == Some(true) {
                host.run("occurrence.ground", json!({"occurrence": id, "grounded": false}))?;
            }
            let way = unit(sub(plan.pieces[k].centre(), centre)).unwrap_or([1.0, 0.0, 0.0]);
            host.run("occurrence.move", json!({"occurrence": id, "to_matrix": Place::shift(scale(way, apart)).matrix()}))?;
        }
    }
    if active != 0 {
        host.run("component.activate", json!({"component": active}))?;
    }

    // ---- the reply -------------------------------------------------------------------------------
    let mode_name = match mode.as_str() {
        "planes" => "along the planes picked",
        "grid" => "a grid of tiles",
        _ => "to fit the bed",
    };
    match kind {
        Kind::Steel => hardware.push(format!("{} × steel dowel pin Ø{} × {} (ISO 8734 or ISO 2338){}", total_sites, joint.size, joint.pin, if joint.fit == Fit::Press { ", pressed in" } else { ", glued in" })),
        Kind::Filament => hardware.push(format!("{} pieces of 1.75 mm filament, {} mm long, glued in", total_sites, joint.pin)),
        Kind::Magnet => hardware.push(format!("{} × disc magnet Ø{} × {} (N35 or stronger), glued in, their poles matched across each seam", 2 * total_sites, joint.size, joint.thickness)),
        _ => {}
    }
    let mut out = json!({
        "mode": mode_name,
        "joint": kind.name(),
        "fit": joint.fit.name(),
        "bed_mm": usable.map(round),
        "pieces": pieces_out,
        "seams": seams_out,
        "glue": joints::glue(&printer.material),
        "seam_advice": "seams belong where loads compress, or where pins carry the shear: never at a bending peak or in the middle of a span. A glued butt seam holds about 10 MPa at best",
        "passed": all_pass,
    });
    if !preview {
        out["fit_bed"] = json!(all_fit);
    }
    if grow > 0.0 {
        // The pieces were planned this much short of the bed, for what their joint adds.
        out["planned_bed_mm"] = json!(bed);
    }
    let sizes = match kind {
        Kind::Dowel | Kind::Steel | Kind::Filament => json!({"pin_mm": joint.size, "hole_mm": joint.hole, "depth_each_side_mm": joint.depth}),
        Kind::Magnet => json!({"magnet_mm": [joint.size, joint.thickness], "pocket_mm": [joint.hole, joint.depth]}),
        Kind::Key => json!({"key_mm": joint.size, "height_mm": joint.depth, "clearance_each_side_mm": joint.side}),
        Kind::Dovetail => json!({"depth_mm": joint.depth, "root_mm": 2.0 * joint.depth, "clearance_each_side_mm": joint.side}),
        Kind::Jigsaw => json!({"pitch_mm": joint.size, "clearance_each_side_mm": joint.side}),
        Kind::Lap => json!({"screw": a.screw.name(), "hole_mm": joint.hole}),
        Kind::Glue => json!({}),
    };
    out["joint_sizes"] = sizes;
    if !pins_out.is_null() {
        out["pins"] = pins_out;
    }
    marked.extend(print_faces);
    if !marked.is_empty() {
        out["print_faces"] = json!(marked);
    }
    if !hardware.is_empty() {
        out["hardware"] = json!(hardware);
    }
    if chamfer > 0.0 {
        note(&mut out, "print_notes", [format!("the cut faces' edges are chamfered {chamfer} mm × 45°: they take the elephant's foot of a piece standing on its cut face")]);
    }
    note(&mut out, "print_notes", ["each piece is marked to print the way it was checked; the holes across each seam stand upright and round".to_string()]);
    note(&mut out, "warnings", warnings);
    host.log(Level::Info, &format!("{}: {} pieces, {} seams, joined by {}; glue: {}", world, piece_names.len(), plan.seams.len(), kind.name(), joints::glue(&printer.material)));
    Ok(out)
}

/// A jigsaw's tabs across a seam `s` of a plate lying with `up` up ([`joints::tabs`]): each tab's
/// centre along the cut and its way. The cut's runs along the plate are its room's spread along
/// the cut, in pieces where the plate's own openings, or its holes within a tab's reach of the cut,
/// interrupt it: no tab runs into one. (Tabs stand half a pitch in from the ends of their runs,
/// more than a tab's half-width, so a run broken at a hole's edge keeps them clear of it.)
fn jigsaw(s: &cutting::Seam, setup: &Setup, j: &Joint, p: &settings::Printer, up: V3) -> Vec<(f64, bool)> {
    let along = unit(cross(up, s.n)).unwrap_or(s.e1);
    let near: Vec<(f64, f64)> = setup
        .holes
        .iter()
        .filter(|h| dot(h.axis, up).abs() > 0.9 && (dot(h.origin, s.n) - s.o).abs() < j.depth + h.radius + p.line)
        .map(|h| (dot(h.origin, along), h.radius + p.line))
        .collect();
    let mut xs: Vec<f64> = s.room.iter().map(|q| dot(*q, along)).filter(|x| near.iter().all(|(c, r)| (x - c).abs() > *r)).collect();
    xs.sort_by(f64::total_cmp);
    let mut runs: Vec<(f64, f64)> = Vec::new();
    for x in xs {
        match runs.last_mut() {
            Some(r) if x - r.1 <= 3.0 => r.1 = x,
            _ => runs.push((x, x)),
        }
    }
    joints::tabs(&runs, j.size)
}

/// A screwed lap's screws across one seam.
struct Lap {
    /// The plate's underside along its way up at the seam, and its thickness there (mm).
    zl: f64,
    thick: f64,
    /// A nut trap fits in the lower half, under each screw.
    nut_fits: bool,
    /// How far each screw's axis keeps from the plate's edges and holes (mm): [`lap_edge`].
    edge: f64,
    /// Where each screw goes through the seam, on the plate's middle.
    spots: Vec<V3>,
    /// The holes each takes, or why it can have none.
    hole: Result<holes::Plan, String>,
}

/// How far a lap's screw keeps its axis from the plate's edges and holes (mm): twice its diameter,
/// the usual edge distance for a screw through a plate, or its nut pocket's (or its hole's) radius
/// and two perimeters and a millimetre of wall, whichever is more.
fn lap_edge(j: &Joint, screw: Size, nut_fits: bool, p: &settings::Printer) -> f64 {
    let wall = 2.0 * p.line + 1.0;
    let widest = if nut_fits { hardware::nut_pocket(screw, Nut::Iso4032, NutEntry::Face, p.layer).map_or(j.hole, |n| n.across_corners) } else { j.hole };
    (2.0 * j.size).max(widest / 2.0 + wall)
}

/// The screws across a lap seam `s` of `part`, a plate lying with `up` up: at least two, about ten
/// screw diameters apart, each at least [`lap_edge`] from the plate's edges and its holes all
/// round, on the plate's middle where the overlap is; fewer, or none, where the seam is too short.
fn lap(s: &cutting::Seam, plan: &Plan, part: &Mesh, j: &Joint, a: &Asked, p: &settings::Printer, up: V3) -> Lap {
    // The plate at the seam, from its cut face: its underside and its top along up.
    let (zl, zh) = across(&plan.pieces[s.below], s.n, s.o, up);
    let thick = zh - zl;
    // A nut trap in the lower half, under each screw, where that half is thick enough for the
    // pocket and two layers over it; else a clearance hole through both halves, for a washer and
    // a nut.
    let nut_fits = hardware::nut_pocket(a.screw, Nut::Iso4032, NutEntry::Face, p.layer).is_some_and(|pocket| pocket.depth + 2.0 * p.layer <= thick / 2.0 + 1e-9);
    let kind_of = if nut_fits { holes::Kind::Nut(Nut::Iso4032, NutEntry::Face) } else { holes::Kind::Clearance };
    let spec = Spec { kind: kind_of, size: a.screw, fit: Clearance::Medium, depth: 0.0, bevel: 0.4, bed_chamfer: 0.3, bridges: Bridges::Layers, sink: 0.5, nut_depth: 2.0 };
    let site = Site { facing: Facing::Down, level: true, tilt: 0.0, height: 0.0, thickness: thick, exit_on_bed: false, slot: None, drill: false };
    let hole = holes::plan(&spec, &site, p).map_err(|(_, why)| why);
    let edge = lap_edge(j, a.screw, nut_fits, p);
    // The seam's points on the plate's middle with plate all round them, `edge` out, across the
    // plate's face: none nearer an edge or a hole than that.
    let mid = (zl + zh) / 2.0;
    let along = unit(cross(up, s.n)).unwrap_or(s.e1);
    let round: Vec<V3> = (0..16)
        .map(|k| {
            let t = std::f64::consts::TAU * k as f64 / 16.0;
            add(scale(along, edge * t.cos()), scale(s.n, edge * t.sin()))
        })
        .collect();
    let line: Vec<V3> = s.room.iter().copied().filter(|q| (dot(*q, up) - mid).abs() < 1.5).filter(|q| round.iter().all(|d| cutting::contains(part, add(*q, *d)))).collect();
    let mut spots = cutting::spread(&line, 8, (10.0 * j.size).max(4.0 * j.hole));
    if spots.len() < 2 {
        // Two closer together, as near as their holes' and nut pockets' walls allow.
        spots = cutting::spread(&line, 2, 2.0 * j.hole + 2.0 * p.line + 1.0);
    }
    Lap { zl, thick, nut_fits, edge, spots, hole }
}

/// Piece `k`'s cut faces: its section by each of its seams' planes.
fn cut_faces(plan: &Plan, k: usize) -> Vec<cutting::CutFace> {
    plan.seams.iter().filter(|s| s.below == k || s.above == k).map(|s| cutting::CutFace::new(&plan.pieces[s.below], s.n, s.o)).collect()
}

/// How wide a piece's cut faces are at their widest, when each is under three chamfers of
/// `chamfer` everywhere (a thin wall cut across): no edge of them takes one.
fn too_narrow(faces: &[cutting::CutFace], chamfer: f64) -> Option<f64> {
    if faces.is_empty() {
        return None;
    }
    faces.iter().try_fold(0.0, |w: f64, f| f.too_narrow(chamfer).map(|x| w.max(x)))
}

/// A piece's cut edges, from `model.edges`' reply (`is_cut` tells its cut faces by name), that
/// take a chamfer of `chamfer`: their midpoints, for `solid.chamfer`; and, for each of the others
/// that is long enough for one, how wide its cut face is along it. A chamfer along an edge where
/// the face is under three chamfers wide would meet the one across, and SolidCraft would refuse
/// them: those edges keep sharp, the chamfers on the face's wider parts stay. An edge on none of
/// the `faces` the planner knows keeps its chamfer.
fn chamfered(faces: &[cutting::CutFace], edges: &Value, is_cut: &dyn Fn(&str) -> bool, chamfer: f64) -> (Vec<Value>, Vec<f64>) {
    let (mut mids, mut narrow) = (Vec::new(), Vec::new());
    for e in edges.get("edges").and_then(Value::as_array).into_iter().flatten() {
        let name = e.get("name").and_then(Value::as_str).unwrap_or_default();
        let mut sides = name.split('|');
        let (x, y) = (sides.next().unwrap_or_default(), sides.next().unwrap_or_default());
        let length = e.get("length").and_then(Value::as_f64).unwrap_or(0.0);
        if is_cut(x) == is_cut(y) || length < 2.0 * chamfer {
            continue;
        }
        let Some(mid) = e.get("mid").and_then(as_v3) else { continue };
        // The face it runs along: the one on its plane whose outline passes nearest.
        let face = faces.iter().map(|f| (f, f.off(mid))).filter(|(_, d)| *d < 1.0).min_by(|a, b| a.1.total_cmp(&b.1));
        match face.and_then(|(f, _)| f.narrow_along(mid, length, chamfer)) {
            Some(w) => narrow.push(w),
            None => mids.push(v3(mid)),
        }
    }
    (mids, narrow)
}

/// The field to change when a joint does not fit: its size.
fn size_field(kind: Kind) -> &'static str {
    match kind {
        Kind::Dowel => "dowel",
        Kind::Steel => "steel",
        Kind::Key => "key",
        Kind::Dovetail => "tongue",
        Kind::Jigsaw => "pitch",
        Kind::Lap => "screw",
        Kind::Magnet => "magnet",
        Kind::Filament | Kind::Glue => "joint",
    }
}

/// Where a piece's cut face, on the plane `dot(x, n) = o`, runs along `up`: its lowest and its
/// highest, from the piece's points on the plane (its whole range, should it have none there).
fn across(m: &Mesh, n: V3, o: f64, up: V3) -> (f64, f64) {
    let on: Vec<f64> = m.p.iter().filter(|q| (dot(**q, n) - o).abs() < 1e-6).map(|q| dot(*q, up)).collect();
    if on.is_empty() {
        return m.range(up);
    }
    (on.iter().copied().fold(f64::INFINITY, f64::min), on.iter().copied().fold(f64::NEG_INFINITY, f64::max))
}

/// How thick a plate is across `up`.
fn thickness(m: &Mesh, up: V3) -> f64 {
    let (lo, hi) = m.range(up);
    hi - lo
}

/// A lap's overlap: three times the plate's thickness, and room for its screws' nuts.
fn overlap(j: &Joint, thickness: f64) -> f64 {
    (3.0 * thickness).max(4.0 * j.hole + 4.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plate_is_known_by_its_thinness() {
        let plate = crate::mesh::cuboid([0.0; 3], [320.0, 120.0, 5.0]);
        assert_eq!(plate_up(&plate, [0.0, 0.0, 1.0]), Some([0.0, 0.0, 1.0]));
        assert_eq!(plate_up(&crate::mesh::cuboid([0.0; 3], [400.0, 60.0, 40.0]), [0.0, 0.0, 1.0]), None);
    }

    #[test]
    fn a_thin_rib_keeps_its_cut_edges_sharp_and_the_rest_of_the_face_is_chamfered() {
        // A 40 × 40 block with a rib 1 mm thick and 30 long out of its side, cut across at 25 mm:
        // 0.5 mm chamfers along the rib would meet across it, which SolidCraft refuses, ending
        // the run. Measured as a whole (twice its area over its perimeter) the face is 14.8 mm wide.
        let part = crate::mesh::prism(&[[0.0, 0.0], [40.0, 0.0], [40.0, 19.5], [70.0, 19.5], [70.0, 20.5], [40.0, 20.5], [40.0, 40.0], [0.0, 40.0]], 0.0, 50.0);
        let faces = vec![cutting::CutFace::new(&part, [0.0, 0.0, 1.0], 25.0)];
        assert_eq!(too_narrow(&faces, 0.5), None);
        let edge = |mid: [f64; 3], length: f64, cut: bool| json!({"name": if cut { "F7:section:0|F2:side" } else { "F2:side|F3:side" }, "mid": mid, "length": length});
        let edges = json!({"edges": [
            edge([20.0, 0.0, 25.0], 40.0, true),
            edge([40.0, 9.75, 25.0], 19.5, true),
            edge([55.0, 19.5, 25.0], 30.0, true),
            edge([70.0, 20.0, 25.0], 1.0, true),
            edge([55.0, 20.5, 25.0], 30.0, true),
            edge([40.0, 30.25, 25.0], 19.5, true),
            edge([20.0, 40.0, 25.0], 40.0, true),
            edge([0.0, 20.0, 25.0], 40.0, true),
            // Not on the cut face, and too short for a chamfer.
            edge([0.0, 0.0, 10.0], 50.0, false),
            edge([10.0, 0.0, 25.0], 0.6, true),
        ]});
        let is_cut = |face: &str| face.starts_with("F7:section");
        let (mids, narrow) = chamfered(&faces, &edges, &is_cut, 0.5);
        assert_eq!(mids, [json!([20.0, 0.0, 25.0]), json!([40.0, 9.75, 25.0]), json!([40.0, 30.25, 25.0]), json!([20.0, 40.0, 25.0]), json!([0.0, 20.0, 25.0])]);
        assert_eq!(narrow.len(), 3, "the rib's sides and its end: {narrow:?}");
        assert!(narrow.iter().all(|w| (w - 1.0).abs() < 1e-6), "{narrow:?}");
        // A post 4 × 4 takes 0.8 mm chamfers all round, 2.4 mm of its face left flat; 2 × 2 none.
        let post = vec![cutting::CutFace::new(&crate::mesh::cuboid([0.0; 3], [4.0, 4.0, 20.0]), [0.0, 0.0, 1.0], 10.0)];
        let edges = json!({"edges": [edge([2.0, 0.0, 10.0], 4.0, true), edge([4.0, 2.0, 10.0], 4.0, true), edge([2.0, 4.0, 10.0], 4.0, true), edge([0.0, 2.0, 10.0], 4.0, true)]});
        assert_eq!(too_narrow(&post, 0.8), None);
        assert_eq!(chamfered(&post, &edges, &is_cut, 0.8).0.len(), 4);
        let thin = vec![cutting::CutFace::new(&crate::mesh::cuboid([0.0; 3], [2.0, 2.0, 20.0]), [0.0, 0.0, 1.0], 10.0)];
        assert!(too_narrow(&thin, 0.8).is_some());
    }

    #[test]
    fn bodies_are_told_apart_by_their_centres() {
        let a = crate::mesh::cuboid([0.0; 3], [10.0; 3]);
        let b = crate::mesh::cuboid([20.0, 0.0, 0.0], [30.0, 10.0, 10.0]);
        let measured = json!({"bodies": [{"name": "Right", "center_of_mass": [25.0, 5.0, 5.0]}, {"name": "Left", "center_of_mass": [5.0, 5.0, 5.0]}]});
        assert_eq!(match_bodies(&measured, &[a, b]), ["Left", "Right"]);
    }
}
