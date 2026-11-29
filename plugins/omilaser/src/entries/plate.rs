//! The `plate` entry (plan R3.4, omicore#47): flat parts from sheet. Grid plates whose holes match
//! the printed Omi parts' grid (both grids), decks with a servo's cut-out and strap slots, gaskets and
//! pads following a picked face, and trim templates for Lexan bodies, which a laser can't cut.

use super::{form, label, label_fields, note, readme, round, round2, sheet_field, short, Ctx};
use crate::plates::{self, Read};
use omicore::grid::{grid_field, Grid};
use omicore::hardware::{Clearance, Size};
use omicore::laser::font::Align;
use omicore::laser::panel::Rect;
use omicore::laser::{self as lz, Drawing};
use omicore::model::{Place, Run, V3};
use omicore::outline::{Outline, Piece, P};
use omicore::schema::{choice, flag, int, num, opt, pick, Entry, Opt, Params, When};
use omicore::servo;
use omicore::{Failure, Host};
use serde_json::{json, Value};

const KINDS: [Opt; 4] = [
    opt("grid", "Grid plate").image("pictures/plate-grid.png").tip("A plate of so many grid pitches each way, a hole in the middle of every pitch square: the holes of the printed Omi blocks, beams and mounts, so laser plates and printed parts bolt together"),
    opt("deck", "Deck").image("pictures/plate-deck.png").tip("A grid plate with a servo's cut-out and its ear holes, and slots for a battery strap; grid holes stay clear of them"),
    opt("gasket", "Gasket or pad").image("pictures/plate-gasket.png").tip("The outline of a flat face you pick, grown past its edge, with its bolt holes: in felt, cork, leather or PET film, under a motor or between two printed parts"),
    opt("template", "Trim template").image("pictures/plate-template.png").tip("The outline of a sketch you pick, or of a body seen from a side, on card or plywood: lay it on a Lexan body and trace the trim line, since polycarbonate must never go on a laser"),
];

const HOLES: [Opt; 5] = [
    opt("m3", "M3 clearance (3.4)").tip("ISO 273's normal clearance for M3 bolts: the printed parts' grid holes take M3 bolts with nuts or inserts"),
    opt("m2", "M2 clearance (2.4)").tip("ISO 273's normal clearance for M2"),
    opt("m4", "M4 clearance (4.5)").tip("ISO 273's normal clearance for M4"),
    opt("pins", "Printed grid pins").tip("The grid's hole and the printer profile's snug fit (a laser cuts to size, so no hole compensation): printed pins from the Omi blocks press in"),
    opt("none", "No holes").tip("A plain plate of the grid's size"),
];

const SERVOS: [Opt; 3] = [
    opt("micro", "Micro servo (SG90 class)").tip("A 23.1 × 11.9 mm case through the deck, its two ear holes for M2 screws 27.9 apart"),
    opt("standard", "Standard servo (40 × 20)").tip("A 40.2 × 20.2 mm case through the deck, its four ear holes for M3 screws, 49.5 × 10"),
    opt("none", "No servo").tip("No cut-out"),
];

const TRACES: [Opt; 2] = [
    opt("outline", "The shape: trace round it").image("pictures/template-outline.png").tip("The template is the outline itself: hold it on the body and run a pen round its edge"),
    opt("window", "A window: trace inside it").image("pictures/template-window.png").tip("A frame with the outline cut out of it: lay it over the body and trace inside the window, for wheel arches and cut-outs"),
];

const VIEWS: [Opt; 3] = [
    opt("top", "From above").tip("A picked body seen from above, along -Z: its outline on XY"),
    opt("side", "From the side").tip("A picked body seen from its side, along Y (the Omi vehicles face +X): wheel arches and the trim line along the sill"),
    opt("front", "From the front").tip("A picked body seen from its front, along X: the windscreen and the front's trim line"),
];

pub fn entry() -> Entry {
    let gridded = || When::NoneOf("kind", &["gasket", "template"]);
    let deck = || When::Is("kind", "deck");
    let gasket = || When::Is("kind", "gasket");
    let template = || When::Is("kind", "template");
    let mut fields = vec![
        choice("kind", "Plate", "grid", &KINDS).help("What the plate is: a grid plate, a deck, a gasket or pad following a face, or a trim template").section("Plate").link(readme::GRID),
        int("columns", "Columns (grid pitches)", 12, 1, 40).help("How many grid pitches long the plate is, along X: 12 at the Omi grid's 10 mm is 120 mm. A hole sits in the middle of every pitch square").when(gridded()),
        int("rows", "Rows (grid pitches)", 8, 1, 40).help("How many grid pitches wide the plate is, along Y: 8 at 10 mm is 80").when(gridded()),
        grid_field().help("The grid the plate's holes lie on: the Omi grid (10 mm at 1/10, following the scale), or the 8 mm grid of building-block toys. None makes a plain plate of the Omi grid's size").when(gridded()).link(readme::FITS),
        choice("holes", "Holes", "m3", &HOLES).help("What goes through the grid holes: M3 bolts by default, or printed pins").when(gridded()).link(readme::FITS),
        num("corner", "Corner radius (mm)", 3.0, 0.0, 20.0).help("How round the plate's corners are, in mm: 3 is easy on the hands; 0 is square").when(gridded()),
        choice("servo", "Servo", "micro", &SERVOS).help("The servo whose case goes through the deck: its cut-out is 0.3 mm clear of the case all round, with clearance holes for the screws through its ears").section("Deck").when(deck()),
        num("servo_x", "Servo across (mm)", -30.0, -500.0, 500.0).help("Where the servo's centre is along X, in mm from the plate's middle").when(deck().and(When::NoneOf("servo", &["none"]))),
        num("servo_y", "Servo along (mm)", 0.0, -500.0, 500.0).help("Where the servo's centre is along Y, in mm from the plate's middle").when(deck().and(When::NoneOf("servo", &["none"]))),
        flag("servo_turn", "Servo along Y", false).help("Turn the servo a quarter: its length along Y instead of X").when(deck().and(When::NoneOf("servo", &["none"]))),
        int("straps", "Strap slots (pairs)", 1, 0, 3).help("How many pairs of slots a battery strap goes through, one either side of the battery").when(deck()),
        num("strap_width", "Strap width (mm)", 20.0, 6.0, 50.0).help("The strap's width, in mm: each slot is 2 mm longer, and 3 mm through. 20 for the usual hook-and-loop battery strap").when(deck().and(When::NonZero("straps"))),
        num("battery", "Battery width (mm)", 47.0, 10.0, 200.0).help("The battery's width, in mm, which the strap goes round: 47 for a 2S LiPo; the slots stand 1 mm clear of it").when(deck().and(When::NonZero("straps"))),
        num("strap_x", "Battery across (mm)", 25.0, -500.0, 500.0).help("Where the battery's middle is along X, in mm from the plate's middle; it lies along X").when(deck().and(When::NonZero("straps"))),
        num("strap_pitch", "Between strap pairs (mm)", 50.0, 10.0, 500.0).help("How far apart two or more pairs of slots are along X, in mm").when(deck().and(When::NonZero("straps"))),
        pick("face", "Face", &["face"]).optional().help("The flat face the gasket follows: a motor mount's, a printed part's under a deck. Its outline and its holes are read from it").section("Gasket").when(gasket()).link(readme::GASKET),
        num("offset", "Past the face (mm)", 2.0, 0.0, 10.0).help("How far the gasket reaches past the face's edge, in mm: 2 by default, 0 for flush. Its holes stay as they are").when(gasket()),
        flag("printed", "Its part is printed", true)
            .help("The face is a printed part's, whose holes were drawn larger by the printer profile's hole compensation: the gasket's bolt holes, up to 8 mm, are cut at the size they print at. Off: as drawn")
            .when(gasket())
            .link(readme::FITS),
        pick("source", "Outline", &["profile", "body"]).optional().help("A closed sketch profile (draw the trim line, or project the body into a sketch), or a body, whose silhouette is taken from the side you choose").section("Template").when(template()).link(readme::TEMPLATE),
        choice("view", "Seen from", "side", &VIEWS).help("The side a picked body's silhouette is taken from; a picked profile is taken as it is").when(template()),
        choice("trace", "Template", "outline", &TRACES).help("The outline itself, to trace round, or a frame with the outline as its window, to trace inside").when(template()),
        num("margin", "Frame (mm)", 15.0, 5.0, 60.0).help("How wide the window's frame is round the outline, in mm").when(template().and(When::Is("trace", "window"))),
    ];
    fields.extend(label_fields());
    fields.push(sheet_field());
    form("plate", "Plate: grid plate, deck, gasket or template", "Plate", false, fields)
}

/// A bolt hole's diameter, ISO 273's normal clearance.
fn bolt(size: Size) -> f64 {
    size.clearance(Clearance::Medium)
}

/// What a picked face, profile or body is: the body's name, the face's index, the point picked, or
/// the sketch a profile lies in and its index.
struct Picked {
    kind: String,
    body: Option<String>,
    index: Option<u64>,
    point: Option<V3>,
    sketch: Option<Value>,
}

fn picked(p: &Params, key: &'static str) -> Option<Picked> {
    let first = p.raw(key)?.as_array()?.first()?.clone();
    let kind = first.get("type").and_then(Value::as_str).unwrap_or("").to_owned();
    let body = first.get("body").or_else(|| first.get("name")).and_then(Value::as_str).map(str::to_owned);
    let point = first.get("point").and_then(Value::as_array).filter(|a| a.len() == 3).and_then(|a| Some([a[0].as_f64()?, a[1].as_f64()?, a[2].as_f64()?]));
    Some(Picked { kind, body, index: first.get("index").and_then(Value::as_u64), point, sketch: first.get("sketch").cloned() })
}

/// The plate's outline, holes and marks, its name, its placement and what the reply says of it.
struct Planned {
    stem: String,
    drawing: Drawing,
    place: Place,
    reply: Value,
    warnings: Vec<String>,
}

pub fn build(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let ctx = Ctx::read(host)?;
    let sheet = ctx.sheet(p);
    let planned = match p.choice("kind") {
        "gasket" => gasket(host, p, &ctx)?,
        "template" => template(host, p, &sheet)?,
        kind => gridded(p, &ctx, kind == "deck")?,
    };
    let Planned { stem, drawing, place, reply, warnings } = planned;
    let mut run = Run::start_in_design(host, std::slice::from_ref(&stem), "XY")?.previewing(ctx.preview);
    lz::make_rule(&mut run, &sheet, ctx.profile.material_row().name)?;
    let (k, name) = run.part(&stem)?;
    lz::build(&mut run, &name, &drawing, &sheet, "kind")?;
    run.place(k, place);
    let mut out = reply;
    out["plate"] = json!(name);
    out["laser"] = ctx.describe(&sheet);
    note(&mut out, "warnings", warnings.into_iter().chain(ctx.printer_warnings.iter().cloned()));
    run.finish(&mut out)?;
    Ok(out)
}

/// A grid plate or a deck, flat on XY, centred on the origin.
fn gridded(p: &Params, ctx: &Ctx, deck: bool) -> Result<Planned, Failure> {
    let grid_name = p.choice("grid");
    let g = Grid::of(grid_name, ctx.settings.scale).unwrap_or_else(|| Grid::omi(ctx.settings.scale));
    let (columns, rows) = (p.int("columns"), p.int("rows"));
    let (w, h) = (f64::from(columns) * g.pitch, f64::from(rows) * g.pitch);
    let plate = Rect::new(-w / 2.0, -h / 2.0, w / 2.0, h / 2.0);
    let hole = match (grid_name, p.choice("holes")) {
        ("none", _) | (_, "none") => None,
        (_, "m2") => Some(bolt(Size::M2)),
        (_, "m4") => Some(bolt(Size::M4)),
        (_, "pins") => Some(g.hole + ctx.settings.printer.fit_snug),
        _ => Some(bolt(Size::M3)),
    };
    if let Some(d) = hole {
        if d > g.pitch - 1.0 {
            return Err(Failure::Input("holes", format!("are {} mm across, too large for the grid's {} mm pitch", round2(d), g.pitch)));
        }
    }
    let mut corner = p.num("corner").min(w.min(h) / 2.0 - 0.5).max(0.0);
    let mut cut: Outline = plates::rounded(w, h, corner, [0.0, 0.0]);
    let outline = cut.len();
    // What the grid holes keep clear of, and the deck's own cuts.
    let mut keep: Vec<Rect> = Vec::new();
    let mut cutouts: Vec<Rect> = Vec::new();
    let mut extra_holes: Vec<(P, f64)> = Vec::new();
    let mut reply = json!({"size_mm": [round(w), round(h)], "grid": if hole.is_some() { g.describe(grid_name, 0.0) } else { Value::Null }});
    let inside = |r: &Rect| r.x0 >= plate.x0 + 2.0 && r.x1 <= plate.x1 - 2.0 && r.y0 >= plate.y0 + 2.0 && r.y1 <= plate.y1 - 2.0;
    let mut hardware = Vec::new();
    if deck {
        if let Some(s) = servo::servo(p.choice("servo")) {
            let screw = if s.screw < 2.6 { Size::M2 } else { Size::M3 };
            let cut_out = plates::servo_cut(&s, [p.num("servo_x"), p.num("servo_y")], p.flag("servo_turn"), bolt(screw));
            if !inside(&cut_out.case) || cut_out.holes.iter().any(|(c, d)| !plate.grown(-d / 2.0 - 1.0, -d / 2.0 - 1.0).holds(*c)) {
                return Err(Failure::Input("servo_x", format!("puts the servo off the deck: its cut-out spans {:.1} to {:.1} along X and {:.1} to {:.1} along Y, on a plate {} × {}", cut_out.case.x0, cut_out.case.x1, cut_out.case.y0, cut_out.case.y1, short(w), short(h))));
            }
            cut.extend(plates::rounded(cut_out.case.width(), cut_out.case.height(), 0.5, cut_out.case.centre()));
            keep.push(cut_out.case.grown(1.0, 1.0));
            cutouts.push(cut_out.case);
            extra_holes.extend(cut_out.holes.iter().copied());
            hardware.push(format!("{} × {} × 10 screws and nuts for the servo's ears", cut_out.holes.len(), screw.name()));
            reply["servo"] = json!({"class": s.name, "cut_out_mm": [round2(cut_out.case.width()), round2(cut_out.case.height())], "ear_holes": cut_out.holes.len(), "ear_hole_mm": bolt(screw)});
        }
        let pairs = p.int("straps");
        let mut slots = Vec::new();
        for k in 0..pairs {
            let x = p.num("strap_x") + (f64::from(k) - f64::from(pairs - 1) / 2.0) * p.num("strap_pitch");
            for s in plates::strap_slots(x, p.num("battery"), p.num("strap_width")) {
                if !inside(&s) {
                    return Err(Failure::Input("strap_x", format!("puts a strap slot off the deck: it spans {:.1} to {:.1} along X and {:.1} to {:.1} along Y", s.x0, s.x1, s.y0, s.y1)));
                }
                if keep.iter().any(|k| k.overlaps(&s)) {
                    return Err(Failure::Input("strap_x", "puts a strap slot over the servo's cut-out: move the battery or the servo".into()));
                }
                cut.extend(plates::rounded(s.width(), s.height(), 0.5, s.centre()));
                keep.push(s.grown(1.0, 1.0));
                cutouts.push(s);
                slots.push(s);
            }
        }
        if pairs > 0 {
            reply["straps"] = json!({"pairs": pairs, "slot_mm": [round2(p.num("strap_width") + 2.0), 3.0]});
        }
    }
    // The grid holes, but those over a cut-out or too near one.
    let mut holes: Vec<(P, f64)> = Vec::new();
    if let Some(d) = hole {
        for c in plates::grid_holes(columns, rows, g.pitch) {
            let clear = keep.iter().all(|k| !k.grown(d / 2.0, d / 2.0).holds(c)) && extra_holes.iter().all(|(e, ed)| (c[0] - e[0]).hypot(c[1] - e[1]) > (d + ed) / 2.0 + 1.0);
            if clear {
                holes.push((c, d));
            }
        }
        let kind = match p.choice("holes") {
            "pins" => format!("for printed pins: the grid's {} mm and the printer's snug fit, {}", g.hole, round2(ctx.settings.printer.fit_snug)),
            other => format!("{} clearance (ISO 273 normal)", other.to_uppercase()),
        };
        reply["holes"] = json!({"count": holes.len(), "diameter_mm": round2(d), "for": kind});
    }
    // The rounded corners keep a wall round the holes and the cut-outs near them: rounder ones are
    // drawn only as round as that, to a tenth.
    let all_holes: Vec<(P, f64)> = holes.iter().chain(&extra_holes).copied().collect();
    let roundest = plates::roundest_corners(w, h, corner, &all_holes, &cutouts);
    let mut warnings = Vec::new();
    if roundest < corner - 1e-9 {
        let r = (roundest * 10.0 + 1e-9).floor() / 10.0;
        warnings.push(format!("the corners are rounded to {} mm, not {}: rounder, they would come within 1 mm of the holes near them, or 2 mm of a cut-out", short(r), short(p.num("corner"))));
        cut.splice(0..outline, plates::rounded(w, h, r, [0.0, 0.0]));
        corner = r;
    }
    reply["corner_mm"] = json!(round2(corner));
    for (c, d) in holes.iter().chain(&extra_holes) {
        cut.push(Piece::Circle { c: *c, r: d / 2.0 });
    }
    let what = if deck { "Deck" } else { "Grid plate" };
    let stem = format!("{what} {columns} x {rows}");
    let mut d = Drawing::cutting(cut);
    if let Some((text, size)) = label(p, &format!("{} {columns}X{rows}", if deck { "DECK" } else { "GRID" }))? {
        let between: Vec<f64> = (1..rows).map(|k| -h / 2.0 + f64::from(k) * g.pitch).chain([0.0]).collect();
        match plates::label_spot(&text, size, plate, &between, &keep, &all_holes) {
            Some((at, height)) => {
                d.score_text(&text, at, height, Align::Centre);
                reply["label"] = json!({"text": text, "height_mm": height});
            }
            None => reply["label"] = json!({"text": text, "left_out": "no room between the holes"}),
        }
    }
    if !hardware.is_empty() {
        reply["hardware"] = json!(hardware);
    }
    Ok(Planned { stem, drawing: d, place: Place::HOME, reply, warnings })
}

/// A gasket or pad on a picked face.
fn gasket(host: &mut dyn Host, p: &Params, ctx: &Ctx) -> Result<Planned, Failure> {
    let Some(face) = picked(p, "face") else { return Err(Failure::Input("face", "pick the flat face the gasket follows".into())) };
    let body = face.body.ok_or_else(|| Failure::Input("face", "the pick names no body".into()))?;
    let Read { frame, pieces, warnings } = plates::face_outline(host, "face", &body, face.index, face.point)?;
    let comp = p.flag("printed").then_some(ctx.settings.printer.hole_comp);
    let cut = plates::gasket(&pieces, p.num("offset"), comp, 8.0).map_err(|why| Failure::Input("offset", format!("can't grow the face's outline: {why}")))?;
    let bolts = cut.iter().filter(|q| matches!(q, Piece::Circle { r, .. } if 2.0 * r <= 8.0)).count();
    let mut d = Drawing::cutting(cut.clone());
    let mut reply = json!({"face_of": body, "offset_mm": p.num("offset"), "bolt_holes": bolts, "holes": if comp.is_some() { format!("as they print: drawn less the printer's {} mm hole compensation", round2(ctx.settings.printer.hole_comp)) } else { "as drawn".to_string() }});
    if let Some((text, size)) = label(p, &format!("GASKET {}", body.to_uppercase()))? {
        match plates::label_in(&text, size, &cut) {
            Some((at, h)) => {
                d.score_text(&text, at, h, Align::Centre);
                reply["label"] = json!({"text": text, "height_mm": h});
            }
            None => reply["label"] = json!({"text": text, "left_out": "no room on the gasket"}),
        }
    }
    reply["materials"] = json!("felt, cork, vegetable-tanned leather or dark PET film: never neoprene, foam rubber or PVC");
    Ok(Planned { stem: format!("{body} gasket"), drawing: d, place: frame, reply, warnings })
}

/// A trim template from a picked profile, or from a body's silhouette.
fn template(host: &mut dyn Host, p: &Params, sheet: &lz::Sheet) -> Result<Planned, Failure> {
    let Some(src) = picked(p, "source") else { return Err(Failure::Input("source", "pick a closed sketch profile or a body to make the template from".into())) };
    let (read, name, along) = if src.kind == "profile" {
        let sketch = src.sketch.clone().ok_or_else(|| Failure::Input("source", "the profile pick names no sketch".into()))?;
        let read = plates::sketch_outline(host, "source", &sketch, src.index)?;
        let name = sketch.as_str().map(str::to_owned).unwrap_or_else(|| "Sketch".into());
        (read, name, 5.0)
    } else {
        let body = src.body.clone().ok_or_else(|| Failure::Input("source", "the pick names no body".into()))?;
        let measured = host.run("inspect.measure", json!({"bodies": [body]}))?;
        let bbox = measured.pointer("/bodies/0/bbox").cloned().unwrap_or(Value::Null);
        let get = |k: &str, i: usize| bbox.get(k).and_then(|v| v.get(i)).and_then(Value::as_f64).unwrap_or(0.0);
        let plane = plates::view_plane(p.choice("view"));
        let read = plates::silhouette(host, "source", &body, plane)?;
        // Beside the body, on the side it is seen from, along the sketch's normal: under it (XY,
        // +Z), to its right (XZ, +Y) or before its nose (YZ, +X).
        let along = match plane {
            "XZ" => get("min", 1) - 10.0 - sheet.t,
            "YZ" => get("max", 0) + 10.0,
            _ => get("min", 2) - 10.0 - sheet.t,
        };
        (read, body, along)
    };
    let Read { frame, pieces, warnings } = read;
    let cut = match p.choice("trace") {
        "window" => plates::window(&pieces, p.num("margin")),
        _ => pieces.clone(),
    };
    let mut d = Drawing::cutting(cut.clone());
    let mut reply = json!({"source": name, "trace": p.choice("trace"), "note": "polycarbonate (Lexan) must never go on a laser: lay the template on the body, trace it with a fine marker, then score and snap the Lexan or cut it with curved scissors"});
    if let Some((text, size)) = label(p, "TRIM TEMPLATE")? {
        match plates::label_in(&text, size, &cut) {
            Some((at, h)) => {
                d.score_text(&text, at, h, Align::Centre);
                reply["label"] = json!({"text": text, "height_mm": h});
            }
            None => reply["label"] = json!({"text": text, "left_out": "no room on the template"}),
        }
    }
    let n = frame.z;
    let place = Place { at: [0, 1, 2].map(|k| frame.at[k] + n[k] * along), ..frame };
    Ok(Planned { stem: format!("{name} trim template"), drawing: d, place, reply, warnings })
}
