//! `engrave-jig`: a jig for batch-engraving printed parts (plan R3.4, omicore#50). A plate of
//! pockets, rows by columns, each the picked part's footprint (as it lies on the face it printed
//! on) grown by a clearance and cut through, so the parts sit on the laser's bed at known places,
//! every engraved face at one height. Two crosshairs (or four camera marks) at its corners
//! register the job. Beside the jig, its artwork: what is engraved on each part (serial numbers,
//! a text or a sketch's curves, at each pocket) and the registration targets on LightBurn's tool
//! layer, in the jig's own frame, at the parts' height.

use super::{form, note, readme, round, round2, sheet_field, Ctx};
use crate::pockets::{self, crosshair, serial, Grid};
use crate::sketches;
use omicore::laser::{self as lz, font, role_name, Drawing, Qualifier, Role};
use omicore::mesh::{cross, dot, norm, scale, sub, unit, TOLERANCES};
use omicore::model::{Run, V3};
use omicore::outline::{moved, Move, Outline, Piece, P};
use omicore::schema::{choice, int, num, opt, pick, picks, text, Entry, Opt, Params, When};
use omicore::sketch::{Plane, Sketch};
use omicore::{Failure, Host};
use serde_json::{json, Value};

const ARTWORK: [Opt; 4] = [
    opt("serial", "Serial numbers").image("pictures/jig-serial.png").tip("A1, A2… B1: each part its pocket's own, its row's letter and its column's number, scored in OmiLaser's single-stroke font"),
    opt("text", "Text").image("pictures/jig-text.png").tip("The same text on every part, scored in the same font"),
    opt("sketch", "A sketch").image("pictures/jig-sketch.png").tip("A sketch's curves, the same on every part, scored: a logo drawn or imported into a sketch, centred on each part"),
    opt("none", "None").image("pictures/jig-none.png").tip("The jig only: its pockets and its marks"),
];

const REGISTRATION: [Opt; 3] = [
    opt("crosshairs", "Two crosshairs").image("pictures/jig-crosshairs.png").tip("Scored on the jig at two opposite corners, and on LightBurn's tool layer in the artwork: Print and Cut lines the artwork up on them, wherever the jig lies (gantry lasers)"),
    opt("camera", "Four camera marks").image("pictures/jig-camera.png").tip("Four 5 mm dots engraved at the jig's corners, for LightBurn's Camera Print and Cut (a head camera) to find"),
    opt("none", "None").image("pictures/jig-unmarked.png").tip("No marks: lay the jig in the bed's origin corner and use Absolute Coordinates"),
];

/// A camera mark's radius: LightBurn's Camera Print and Cut finds dots about 5 mm across best.
const DOT: f64 = 2.5;

pub fn entry() -> Entry {
    let fields = vec![
        // Optional for Edit part, whose form opens without it and keeps the part picked; a new
        // jig without one is refused.
        pick("part", "Part", &["face", "body"])
            .optional()
            .help("The printed part to engrave: click the face it lies on in the jig, the face it printed on, or the part itself, which then lies as it is in the design. Its footprint seen from above makes the pockets")
            .section("Part")
            .link(readme::JIG),
        int("columns", "Columns", 3, 1, 20).help("Pockets along the jig, left to right: columns 1, 2, 3…").section("Pockets"),
        int("rows", "Rows", 2, 1, 20).help("Pockets up the jig, top to bottom: rows A, B, C…"),
        num("clearance", "Clearance (mm)", 0.2, 0.0, 1.0).help("Room round each part in its pocket, in mm, on top of the kerf the laser profile makes up: 0.2 drops a printed part in and holds it square"),
        num("spacing", "Between pockets (mm)", 5.0, 2.0, 50.0).help("The web of sheet between two pockets, in mm: 5 keeps 3 mm plywood stiff"),
        num("border", "Border (mm)", 12.0, 6.0, 50.0).help("The sheet round the pockets, in mm, where the registration marks go: at least 8 for camera marks"),
        choice("artwork", "Artwork", "serial", &ARTWORK).help("What is engraved on each part, in the jig's frame: LightBurn puts it on the parts where they lie").section("Artwork").link(readme::ARTWORK),
        text("text", "Text", "OMI", 24).help("Up to 24 characters, scored in capitals: letters, digits and . , - + / : % ( ) Ø °").when(When::Is("artwork", "text")),
        num("text_height", "Text height (mm, 0 = auto)", 0.0, 0.0, 30.0)
            .help("The capitals' height, in mm. Automatic: a third of the part's narrower side, from 2 to 12, and narrow enough to fit across it")
            .when(When::NoneOf("artwork", &["sketch", "none"])),
        picks("artwork_sketch", "Sketch", &["profile", "sketch_curve"], 1).optional().help("A profile or a curve of the sketch to engrave: all of that sketch's curves are scored, centred on each part").when(When::Is("artwork", "sketch")),
        choice("registration", "Registration", "crosshairs", &REGISTRATION).help("How LightBurn lines the artwork up with the jig on the bed").section("Registration").link(readme::REGISTRATION),
        sheet_field(),
    ];
    form("engrave-jig", "Engraving jig", "Engrave jig", false, fields)
}

/// The part's footprint, as the laser sees it lying on the face it sits on: its convex hull about
/// its box's middle, its box, and its height above that face.
#[derive(Clone, Debug, PartialEq)]
pub struct Footprint {
    pub hull: Vec<P>,
    pub size: [f64; 2],
    pub height: f64,
}

/// The footprint of `points` seen from `up` (a unit vector), the part lying on the plane through
/// `base` square to it: the points projected on it, their hull made fewer within 0.01 mm. Refuses
/// a part that reaches below that plane.
pub fn footprint(points: &[V3], up: V3, base: V3) -> Result<Footprint, String> {
    // The view's x and y: the design's X laid on the plane, or its Y when X is nearly square to it.
    let lay = |d: V3| sub(d, scale(up, dot(d, up)));
    let x = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]].into_iter().map(lay).find(|d| norm(*d) > 0.3).and_then(unit).ok_or("the face has no direction")?;
    let y = cross(up, x);
    let h0 = dot(base, up);
    let mut flat = Vec::with_capacity(points.len());
    let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
    for &p in points {
        let h = dot(p, up) - h0;
        low = low.min(h);
        high = high.max(h);
        flat.push([dot(p, x), dot(p, y)]);
    }
    if flat.len() < 3 {
        return Err("has no mesh".into());
    }
    if low < -0.05 {
        return Err(format!("reaches {:.2} mm below the face it would lie on: pick the face it sits on, its print face", -low));
    }
    let hull = pockets::simplify(&pockets::hull(&flat), 0.01);
    if hull.len() < 3 {
        return Err("is flat seen from above: it has no footprint".into());
    }
    let (lo, hi) = pockets::bounds(&hull);
    let mid = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
    let hull = hull.into_iter().map(|p| [p[0] - mid[0], p[1] - mid[1]]).collect();
    Ok(Footprint { hull, size: [hi[0] - lo[0], hi[1] - lo[1]], height: high })
}

/// The body the pick names, and the way up and a point on the face it lies on: a picked face's
/// (`model.faces`), or, for a picked body, the design's Z and its lowest point. A body the design
/// lacks is refused before anything reads it: SolidCraft ends a run at the first command that
/// fails, even one the plugin would catch.
fn lies_on(host: &mut dyn Host, p: &Params) -> Result<(String, Option<(V3, V3)>), Failure> {
    let picked = p.raw("part").and_then(Value::as_array).and_then(|a| a.first()).cloned().ok_or_else(|| Failure::Input("part", "pick the printed part, or the face it lies on".into()))?;
    let body = picked.get("name").or_else(|| picked.get("body")).and_then(Value::as_str).filter(|s| !s.is_empty()).ok_or_else(|| Failure::Input("part", format!("the pick names no body: {picked}")))?.to_owned();
    let listed = host.run("inspect.measure", json!({"names_only": true}))?;
    if !listed.get("bodies").and_then(Value::as_array).into_iter().flatten().any(|b| b.get("name").and_then(Value::as_str) == Some(body.as_str())) {
        return Err(Failure::Input("part", format!("there is no body called `{body}`: pick a printed part")));
    }
    if picked.get("type").and_then(Value::as_str) != Some("face") {
        return Ok((body, None));
    }
    let as_v3 = |v: &Value| -> Option<V3> {
        let a = v.as_array()?;
        Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?, a.get(2)?.as_f64()?])
    };
    let point = picked.get("point").and_then(as_v3);
    let faces = host.run("model.faces", json!({"body": body}))?;
    let faces = faces.get("faces").and_then(Value::as_array).cloned().unwrap_or_default();
    let found = picked
        .get("index")
        .and_then(Value::as_u64)
        .and_then(|i| faces.iter().find(|f| f.get("index").and_then(Value::as_u64) == Some(i)))
        .or_else(|| {
            let at = point?;
            faces.iter().min_by(|a, b| {
                let d = |f: &Value| f.get("point").and_then(as_v3).map_or(f64::MAX, |q| norm(sub(q, at)));
                d(a).total_cmp(&d(b))
            })
        })
        .ok_or_else(|| Failure::Input("part", format!("`{body}` has no such face")))?;
    let n = found.get("plane_normal").and_then(as_v3).and_then(unit).ok_or_else(|| Failure::Input("part", "is not flat: pick the flat face the part lies on".into()))?;
    let at = point.or_else(|| found.get("point").and_then(as_v3)).unwrap_or([0.0; 3]);
    // The face's outward normal points down into the bed: up is the other way.
    Ok((body, Some((scale(n, -1.0), at))))
}

/// The strokes of `text` centred on `at`, capitals `h` tall.
fn centred(text: &str, at: P, h: f64) -> Vec<Piece> {
    font::strokes(text, [at[0], at[1] - h / 2.0], h, font::Align::Centre, 0.0).into_iter().map(Piece::Line).collect()
}

/// How tall a text goes on a part of footprint `size`: a third of its narrower side, from 2 to 12
/// mm, and no wider than 80 % of it.
fn text_height(text: &str, size: [f64; 2]) -> f64 {
    let h = (size[0].min(size[1]) / 3.0).clamp(2.0, 12.0);
    let per_mm = font::width(text, 1.0).max(1e-9);
    h.min(0.8 * size[0] / per_mm)
}

pub fn build(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let ctx = Ctx::read(host)?;
    let sheet = ctx.sheet(p);
    let (body, face) = lies_on(host, p)?;
    let measured = host.run("inspect.measure", json!({"bodies": [body]}))?;
    if measured.pointer("/bodies/0/closed").and_then(Value::as_bool) == Some(false) {
        return Err(Failure::Input("part", format!("`{body}` is not a closed solid")));
    }
    // Its mesh at the finest chord SolidCraft will hand over (omicore's rule): a coarser one
    // reads the footprint up to that much small where it is curved, which the pockets' clearance
    // makes up. A part too detailed for any is refused before anything is asked.
    let comps = host.run("component.list", json!({"compact": true}))?;
    let (mesh, tolerance) = omicore::mesh::read(host, "part", &body, measured.pointer("/bodies/0").unwrap_or(&Value::Null), &comps, TOLERANCES[0])?;
    let (up, base, lies) = match face {
        Some((up, at)) => (up, at, "on the face picked"),
        None => {
            let low = mesh.span([0.0, 0.0, 1.0]).map_or(0.0, |s| s.0);
            ([0.0, 0.0, 1.0], [0.0, 0.0, low], "as it lies in the design, on its lowest face")
        }
    };
    let foot = footprint(&mesh.positions, up, base).map_err(|why| Failure::Input("part", why))?;
    let clearance = p.num("clearance");
    let registration = p.choice("registration");
    let border = p.num("border");
    if registration == "camera" && border < 2.0 * DOT + 3.0 {
        return Err(Failure::Input("border", format!("is too narrow for {} mm camera marks: make it at least {} mm", 2.0 * DOT, 2.0 * DOT + 3.0)));
    }
    // The pocket, about its middle: rounded at its corners by the clearance, unless the kerf the
    // geometry makes up would take more than that off a round (it is then mitred). A mesh read
    // coarser than the finest lies up to its tolerance inside a curved outline: that much more.
    let coarser = tolerance - TOLERANCES[0];
    let play = clearance + coarser.max(0.0);
    let pocket = if play > sheet.grow + 0.005 { pockets::grown(&foot.hull, play) } else { pockets::grown_mitred(&foot.hull, play) };
    let (lo, hi) = pockets::bounds(&pocket.iter().flat_map(|q| q.sample(0.05)).collect::<Vec<_>>());
    let centre = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
    let grid = Grid { rows: p.int("rows"), columns: p.int("columns"), pocket: [hi[0] - lo[0], hi[1] - lo[1]], spacing: p.num("spacing"), border };
    let size = grid.size();
    if size[0] > 1000.0 || size[1] > 1000.0 {
        let field = if size[0] > 1000.0 { "columns" } else { "rows" };
        return Err(Failure::Input(field, format!("makes a jig {:.0} × {:.0} mm: no laser's bed takes more than a metre", size[0], size[1])));
    }
    // The artwork, at each pocket's middle, and the largest any part gets.
    let artwork = p.choice("artwork");
    let mut art: Vec<Piece> = Vec::new();
    let mut serials = Vec::new();
    let mut art_height = 0.0;
    let mut art_size = [0.0f64; 2];
    let mut add_art = |art: &mut Vec<Piece>, pieces: Vec<Piece>| {
        let (lo, hi) = pockets::bounds(&pieces.iter().flat_map(|q| q.sample(0.05)).collect::<Vec<_>>());
        art_size = [art_size[0].max(hi[0] - lo[0]), art_size[1].max(hi[1] - lo[1])];
        art.extend(pieces);
    };
    match artwork {
        "serial" | "text" => {
            let words: Vec<(u32, u32, String)> = grid.pockets().iter().map(|&(r, c, _)| (r, c, if artwork == "serial" { serial(r, c) } else { p.text("text").trim().to_uppercase() })).collect();
            if artwork == "text" {
                let t = &words[0].2;
                if t.is_empty() {
                    return Err(Failure::Input("text", "is empty: type the text to engrave, or choose serial numbers".into()));
                }
                let missing = font::missing(t);
                if !missing.is_empty() {
                    return Err(Failure::Input("text", format!("has {} the font can't draw: use capitals, digits and . , - + / : % ( ) Ø °", missing.iter().map(|c| format!("`{c}`")).collect::<Vec<_>>().join(", "))));
                }
            }
            let widest = words.iter().map(|w| w.2.clone()).max_by(|a, b| font::width(a, 1.0).total_cmp(&font::width(b, 1.0))).unwrap_or_default();
            let given = p.num("text_height");
            let h = if given > 0.0 { given } else { text_height(&widest, foot.size) };
            if h < 1.5 {
                return Err(Failure::Input("text_height", format!("leaves the text under 1.5 mm on a part {:.1} mm across: use fewer letters", foot.size[0])));
            }
            art_height = h;
            for (r, c, w) in words {
                let at = grid.centre(r, c);
                add_art(&mut art, centred(&w, at, h));
                if artwork == "serial" {
                    serials.push(w);
                }
            }
        }
        "sketch" => {
            let picked = p.raw("artwork_sketch").and_then(Value::as_array).and_then(|a| a.first()).cloned().ok_or_else(|| Failure::Input("artwork_sketch", "pick a profile or a curve of the sketch to engrave".into()))?;
            let id = picked.get("sketch").cloned().ok_or_else(|| Failure::Input("artwork_sketch", format!("the pick names no sketch: {picked}")))?;
            // A sketch the design lacks is refused before it is read, as a run ends at a failed read:
            // SolidCraft lists the design's sketches (a host that doesn't, its timeline's features).
            let design = host.run("document.inspect", json!({"measure": false, "timeline": "summary", "bodies": false}))?;
            let listed = design.get("sketches").filter(|v| v.is_array()).or_else(|| design.get("timeline"));
            let there = listed.and_then(Value::as_array).into_iter().flatten().any(|s| s.get("id") == Some(&id) || s.get("name") == Some(&id));
            if !there {
                return Err(Failure::Input("artwork_sketch", format!("the design has no sketch {id}: pick one of its sketches")));
            }
            let drawn = sketches::pieces(&host.run("sketch.inspect", json!({"sketch": id}))?);
            let (alo, ahi) = sketches::reach(&drawn).ok_or_else(|| Failure::Input("artwork_sketch", "the sketch draws nothing".into()))?;
            let mid = [(alo[0] + ahi[0]) / 2.0, (alo[1] + ahi[1]) / 2.0];
            for (_, _, at) in grid.pockets() {
                add_art(&mut art, moved(&drawn, Move::at(0.0, [at[0] - mid[0], at[1] - mid[1]])));
            }
            art_height = ahi[1] - alo[1];
        }
        _ => {}
    }
    // The registration marks: crosshairs scored on the jig, dots engraved, both its tool layer's.
    let spots = if registration == "none" { Vec::new() } else { grid.marks(registration == "camera") };
    let arm = (border / 2.0 - 1.0).min(5.0);
    let (marks, dots, targets): (Vec<Piece>, Outline, Vec<Piece>) = match registration {
        "crosshairs" => {
            let m: Vec<Piece> = spots.iter().flat_map(|c| crosshair(*c, arm)).collect();
            (m.clone(), Vec::new(), m)
        }
        "camera" => {
            let d: Outline = spots.iter().map(|c| Piece::Circle { c: *c, r: DOT }).collect();
            (Vec::new(), d.clone(), d)
        }
        _ => (Vec::new(), Vec::new(), Vec::new()),
    };

    let (rows, columns) = (grid.rows, grid.columns);
    let jig_stem = format!("Engrave jig {rows}x{columns}");
    let art_stem = format!("{jig_stem} artwork");
    let stems = if art.is_empty() { vec![jig_stem.clone()] } else { vec![jig_stem.clone(), art_stem.clone()] };
    let mut run = Run::start_in_design(host, &stems, "XY")?.previewing(ctx.preview);
    lz::make_rule(&mut run, &sheet, &ctx.profile.material)?;
    let (_, jig) = run.part(&jig_stem)?;
    let mut cut = pockets::rounded_rect([0.0, 0.0], size, 3.0);
    for (_, _, at) in grid.pockets() {
        cut.extend(moved(&pocket, Move::at(0.0, [at[0] - centre[0], at[1] - centre[1]])));
    }
    let mut d = Drawing::cutting(cut);
    d.score = marks;
    d.engrave = dots;
    // The sheet's surface and the print face are picked in the middle of the bottom border.
    d.pieces = vec![[size[0] / 2.0, border / 2.0]];
    lz::build(&mut run, &jig, &d, &sheet, "clearance")?;
    if !targets.is_empty() {
        run.sketch(&Sketch::of(role_name(&jig, Role::Note, &Qualifier::default()), Plane::Across(sheet.t), &targets))?;
    }
    let mut shown = None;
    if !art.is_empty() {
        let (k, name) = run.part(&art_stem)?;
        let top = Plane::Across(round(foot.height));
        run.sketch(&Sketch::of(role_name(&name, Role::Score, &Qualifier::default()), top, &art))?;
        if !targets.is_empty() {
            run.sketch(&Sketch::of(role_name(&name, Role::Note, &Qualifier::default()), top, &targets))?;
        }
        shown = Some(run.parts()[k].occurrence);
    }
    let mut out = json!({
        "part": body,
        "lies": lies,
        "footprint_mm": [round2(foot.size[0]), round2(foot.size[1])],
        "part_height_mm": round2(foot.height),
        "focus_height_mm": round2(foot.height),
        "rows": rows,
        "columns": columns,
        "pockets": rows * columns,
        "pocket_mm": [round2(grid.pocket[0]), round2(grid.pocket[1])],
        "pitch_mm": [round2(grid.pocket[0] + grid.spacing), round2(grid.pocket[1] + grid.spacing)],
        "clearance_mm": clearance,
        "jig_mm": [round2(size[0]), round2(size[1])],
        "artwork": artwork,
        "registration": registration,
        "laser": ctx.describe(&sheet),
    });
    if !serials.is_empty() {
        out["serials"] = json!(serials);
    }
    if art_height > 0.0 {
        out["artwork_height_mm"] = json!(round2(art_height));
    }
    if !art.is_empty() {
        out["artwork_mm"] = json!([round2(art_size[0]), round2(art_size[1])]);
    }
    if !spots.is_empty() {
        out["marks_mm"] = json!(spots.iter().map(|s| [round2(s[0]), round2(s[1])]).collect::<Vec<_>>());
    }
    let mut notes = vec![format!(
        "Cut the jig ({}, the pockets through), leave it where it lies on the bed and drop a part in each pocket: every engraved face is then {} mm above the bed, so focus there once",
        jig,
        round2(foot.height)
    )];
    notes.push(match registration {
        "crosshairs" => "Engrave the artwork with LightBurn's Print and Cut (Laser Tools › Print and Cut): jog the laser to the two crosshairs scored on the jig; they are on tool layer T1 in the artwork, so they are never cut".to_string(),
        "camera" => "Engrave the artwork with LightBurn's Camera Print and Cut: the camera finds the four dots engraved on the jig; they are on tool layer T1 in the artwork".to_string(),
        _ => "Lay the jig in the bed's origin corner, square to the axes, and engrave the artwork with LightBurn's Absolute Coordinates".to_string(),
    });
    if ctx.profile.machine == lz::profile::Machine::Diode {
        notes.push("A blue diode won't mark white or clear filament: print the parts in a dark or warm colour".into());
    }
    if coarser > 1e-9 {
        notes.push(format!(
            "`{body}` is detailed: its mesh was read at {tolerance} mm (SolidCraft hands a plugin at most 16384 triangles of one), so its pockets were made {} mm larger all round for it to fit",
            round2(coarser)
        ));
    }
    note(&mut out, "notes", notes);
    if !ctx.printer_warnings.is_empty() {
        note(&mut out, "warnings", ctx.printer_warnings.clone());
    }
    run.finish(&mut out)?;
    // The artwork is for seeing where it goes: its sketches stay shown.
    if let Some(occurrence) = shown {
        host.run("browser.visibility", json!({"visible": true, "tree_folders": [format!("o:{occurrence}/sketches")]}))?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::super::execute;
    use super::*;
    use omicore::outline::{clearance, loops};

    struct Laser;
    impl omicore::fake::Plugin for Laser {
        const COMMANDS: &'static [&'static str] = &crate::COMMANDS;
    }
    type Fake = omicore::fake::Fake<Laser>;

    /// A design holding a printed part, a 30 × 20 × 8 block standing on the XY plane at (100, 50).
    fn with_part() -> Fake {
        let mut h = Fake::default();
        h.add_block("Tag", 0, [100.0, 50.0, 0.0], [130.0, 70.0, 8.0]);
        h
    }

    fn on_part(mut params: Value) -> Value {
        params["part"] = json!([{"type": "body", "name": "Tag"}]);
        params
    }

    fn built(params: Value) -> (Fake, Value) {
        let mut h = with_part();
        let out = execute(&mut h, "engrave-jig", &params).unwrap_or_else(|e| panic!("{params}: {e:?}"));
        (h, out)
    }

    fn refused(params: Value) -> &'static str {
        let mut h = with_part();
        let before = h.features().len();
        match execute(&mut h, "engrave-jig", &params) {
            Err(Failure::Input(field, _)) => {
                assert_eq!(h.features().len(), before, "{params}: refused after building");
                field
            }
            other => panic!("{params}: {other:?}"),
        }
    }

    #[test]
    fn a_footprint_is_the_parts_hull_seen_from_above_the_face_it_lies_on() {
        // A box standing on z = 2: 10 × 4 seen from above, 6 tall.
        let corners: Vec<V3> = [[0.0, 0.0, 2.0], [10.0, 0.0, 2.0], [10.0, 4.0, 2.0], [0.0, 4.0, 2.0], [0.0, 0.0, 8.0], [10.0, 0.0, 8.0], [10.0, 4.0, 8.0], [0.0, 4.0, 8.0]].to_vec();
        let f = footprint(&corners, [0.0, 0.0, 1.0], [0.0, 0.0, 2.0]).unwrap();
        assert_eq!((f.size, f.height, f.hull.len()), ([10.0, 4.0], 6.0, 4));
        // Lying on its side face (x = 10, normal +X, so up is -X): 4 × 6 seen from there, 10 tall.
        let f = footprint(&corners, [-1.0, 0.0, 0.0], [10.0, 2.0, 5.0]).unwrap();
        assert!((f.height - 10.0).abs() < 1e-12);
        let mut s = f.size;
        s.sort_by(f64::total_cmp);
        assert_eq!(s, [4.0, 6.0]);
        // A face the part reaches below is refused.
        assert!(footprint(&corners, [0.0, 0.0, 1.0], [0.0, 0.0, 5.0]).unwrap_err().contains("below"));
    }

    #[test]
    fn the_defaults_cut_six_pockets_round_the_part_with_crosshairs_and_serials() {
        let (h, out) = built(on_part(json!({})));
        assert_eq!(out["components"], json!(["Engrave jig 2x3", "Engrave jig 2x3 artwork"]));
        assert_eq!(out["print_faces"], json!(["Engrave jig 2x3"]));
        assert_eq!((out["pockets"].clone(), out["part_height_mm"].clone(), out["focus_height_mm"].clone()), (json!(6), json!(8.0), json!(8.0)));
        // Pockets 30.4 × 20.4: the part and 0.2 all round; the jig three of them and two 5 mm
        // webs wide, plus 12 each side.
        assert_eq!(out["pocket_mm"], json!([30.4, 20.4]));
        assert_eq!(out["jig_mm"], json!([round2(3.0 * 30.4 + 10.0 + 24.0), round2(2.0 * 20.4 + 5.0 + 24.0)]));
        assert_eq!(out["serials"], json!(["A1", "A2", "A3", "B1", "B2", "B3"]));
        // Serials a third of the tag's 20 mm tall; the widest, 10 mm across.
        assert_eq!(out["artwork_mm"], json!([10.0, 6.67]));
        // The cut: the plate and six pockets, grown half the kerf (the pockets shrink by it).
        let cut = h.sketch("Engrave jig 2x3 laser cut").unwrap();
        assert_eq!(loops(&cut, 0.01).len(), 7);
        // Every pocket's edge lies 0.15 mm outside the part's box once cut: 0.2 less half the kerf.
        let first = [12.0 + 15.2, out["jig_mm"][1].as_f64().unwrap() - 12.0 - 10.2];
        let tag = vec![omicore::outline::polygon(&[[first[0] - 15.0, first[1] - 10.0], [first[0] + 15.0, first[1] - 10.0], [first[0] + 15.0, first[1] + 10.0], [first[0] - 15.0, first[1] + 10.0]])];
        let near: Vec<f64> = cut.iter().flat_map(|q| q.sample(0.01)).filter(|q| (q[0] - first[0]).abs() < 20.0 && (q[1] - first[1]).abs() < 15.0).map(|q| -clearance(&tag, q)).collect();
        assert!(!near.is_empty() && near.iter().all(|d| (*d - 0.15).abs() < 1e-6), "{:?}", near.iter().fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(*x), b.max(*x))));
        // Crosshairs scored on the jig and on its tool layer; the artwork's serials scored at the
        // parts' height, with the same targets.
        assert!(h.sketch("Engrave jig 2x3 laser score").is_some() && h.sketch("Engrave jig 2x3 laser note").is_some());
        let art = h.sketches().into_iter().find(|s| s["name"] == json!("Engrave jig 2x3 artwork laser score")).unwrap().clone();
        assert_eq!(art["plane"]["distance"], json!("8"));
        assert_eq!(h.sketch("Engrave jig 2x3 artwork laser note"), h.sketch("Engrave jig 2x3 laser note"));
        // The artwork stays shown.
        assert_eq!(h.args("browser.visibility").last().unwrap()["visible"], json!(true));
        assert!(out["notes"].as_array().unwrap().iter().any(|n| n.as_str().unwrap().contains("Print and Cut")));
    }

    #[test]
    fn a_picked_face_lays_the_part_on_it() {
        let mut h = with_part();
        // The block's +X face, the face at x = 130: the part lies on its end, 30 tall.
        let faces = h.run("model.faces", json!({"body": "Tag"})).unwrap();
        let end = faces["faces"].as_array().unwrap().iter().find(|f| f["plane_normal"] == json!([1.0, 0.0, 0.0])).unwrap().clone();
        let params = json!({"part": [{"type": "face", "body": "Tag", "index": end["index"], "point": end["point"]}], "rows": 1, "columns": 2, "artwork": "text", "text": "Omi"});
        h.forget_calls();
        let out = execute(&mut h, "engrave-jig", &params).unwrap();
        assert_eq!(out["part_height_mm"], json!(30.0));
        let mut f: Vec<f64> = out["footprint_mm"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        f.sort_by(f64::total_cmp);
        assert_eq!(f, [8.0, 20.0]);
        assert!(out.get("serials").is_none());
        let h_text = out["artwork_height_mm"].as_f64().unwrap();
        assert!(h_text >= 2.0);
        // The artwork's size on each part: OMI across the 8 mm end, no taller than its letters.
        let size: Vec<f64> = out["artwork_mm"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        assert!(size[0] > size[1] && size[0] <= 0.8 * 20.0 + 1e-6 && size[1] <= h_text + 1e-6, "{size:?}");
    }

    #[test]
    fn camera_marks_are_engraved_dots_and_no_marks_leave_no_note() {
        let (h, out) = built(on_part(json!({"registration": "camera"})));
        assert_eq!(out["marks_mm"].as_array().unwrap().len(), 4);
        let dots = h.sketch("Engrave jig 2x3 laser engrave").unwrap();
        assert_eq!(dots.len(), 4);
        assert!(dots.iter().all(|d| matches!(d, Piece::Circle { r, .. } if (*r - DOT).abs() < 1e-12)));
        assert!(h.sketch("Engrave jig 2x3 laser score").is_none());
        let (h, out) = built(on_part(json!({"registration": "none", "artwork": "none"})));
        assert_eq!(out["components"], json!(["Engrave jig 2x3"]));
        assert!(h.sketch("Engrave jig 2x3 laser note").is_none() && out.get("marks_mm").is_none());
    }

    #[test]
    fn what_does_not_fit_is_refused_before_anything_is_built() {
        assert_eq!(refused(json!({})), "part");
        assert_eq!(refused(on_part(json!({"registration": "camera", "border": 6}))), "border");
        assert_eq!(refused(on_part(json!({"artwork": "text", "text": "  "}))), "text");
        assert_eq!(refused(on_part(json!({"artwork": "text", "text": "☺"}))), "text");
        assert_eq!(refused(on_part(json!({"artwork": "sketch"}))), "artwork_sketch");
        assert_eq!(refused(on_part(json!({"columns": 20, "rows": 20, "spacing": 50}))), "columns");
        assert_eq!(refused(json!({"part": [{"type": "body", "name": "Nothing"}]})), "part");
    }

    /// The part, and a five-pointed star 14 mm across sketched 40 mm up: the host cases' logo.
    fn with_logo() -> Fake {
        let mut h = with_part();
        let star = (0..10).map(|k| {
            let r = if k % 2 == 0 { 7.0 } else { 3.0 };
            let t = std::f64::consts::FRAC_PI_2 + f64::from(k) * std::f64::consts::PI / 5.0;
            json!({"id": format!("p{}", k + 1), "pos": [r * t.cos(), r * t.sin()], "fixed": true})
        });
        let points: Vec<Value> = std::iter::once(json!({"id": "origin", "pos": [0.0, 0.0], "fixed": true})).chain(star).collect();
        let curves: Vec<Value> = (0..10).map(|i| json!({"id": format!("l{}", i + 1), "type": "line", "a": i + 1, "b": (i + 1) % 10 + 1, "construction": false, "fixed": true})).collect();
        let plane = json!({"type": "offset", "base": {"type": "origin", "name": "XY"}, "distance": "40"});
        let sketch = json!({"points": points, "curves": curves, "constraints": [], "counters": {"p": 10, "l": 10}});
        h.run("timeline.add", json!({"feature": {"type": "sketch", "name": "Logo", "plane": plane, "sketch": sketch}})).unwrap();
        h
    }

    #[test]
    fn a_sketch_is_scored_on_every_part_as_large_as_it_is_drawn() {
        let mut h = with_logo();
        let out = execute(&mut h, "engrave-jig", &on_part(json!({"artwork": "sketch", "artwork_sketch": [{"type": "profile", "sketch": "Logo", "index": 0}]}))).unwrap();
        // The star's points 7 mm out, at 90° and every 72° on: 13.31 across and 12.66 tall.
        assert_eq!(out["artwork_mm"], json!([13.31, 12.66]));
        assert_eq!(h.sketch("Engrave jig 2x3 artwork laser score").unwrap().len(), 60);
    }

    #[test]
    fn a_body_or_sketch_the_design_lacks_is_refused_before_any_command_names_it() {
        // SolidCraft ends a run at the first command that fails, even one the plugin catches: no
        // command may name a body or a sketch that is not there.
        for params in [
            json!({"part": [{"type": "body", "name": "Nothing"}]}),
            json!({"part": [{"type": "face", "body": "Nothing", "point": [0.0, 0.0, 0.0]}]}),
            on_part(json!({"artwork": "sketch", "artwork_sketch": [{"type": "profile", "sketch": "Nothing", "index": 0}]})),
        ] {
            let mut h = with_logo();
            let before = h.features().len();
            let field = match execute(&mut h, "engrave-jig", &params) {
                Err(Failure::Input(field, _)) => field,
                other => panic!("{params}: {other:?}"),
            };
            assert!(["part", "artwork_sketch"].contains(&field), "{field}");
            assert_eq!(h.features().len(), before);
            assert!(!h.calls.iter().any(|(_, a)| a.to_string().contains("Nothing")), "{params}: {:?}", h.calls);
        }
    }

    /// The chords `model.mesh` was asked at.
    fn mesh_chords(h: &Fake) -> Vec<f64> {
        h.calls.iter().filter(|(c, _)| c == "model.mesh").map(|(_, a)| a["tolerance"].as_f64().unwrap()).collect()
    }

    #[test]
    fn a_detailed_part_is_read_coarser_and_one_past_any_chord_refused() {
        // The tag, a box: at the finest chord.
        let (h, _) = built(on_part(json!({"rows": 1, "columns": 1})));
        assert_eq!(mesh_chords(&h), [TOLERANCES[0]]);
        // A ball 300 mm across: its mesh at 0.05 mm is past what SolidCraft hands a plugin, which
        // would end the run. It is read coarser, in a few requests each for a mesh its estimate or
        // the counts before it say fits, and its pocket grown by the difference.
        let mut h = Fake::default();
        h.add_ball("Ball", 0, [0.0, 0.0, 150.0], 150.0);
        let out = execute(&mut h, "engrave-jig", &json!({"part": [{"type": "body", "name": "Ball"}], "rows": 1, "columns": 1, "artwork": "none"})).unwrap();
        let asked = mesh_chords(&h);
        let last = *asked.last().unwrap();
        assert!(asked.len() <= omicore::mesh::READ_REQUESTS && last > TOLERANCES[0], "{asked:?}");
        assert!(out["notes"].to_string().contains(&format!("read at {last} mm")), "{out}");
        // A scanned part of more corners than SolidCraft hands over, each in its mesh at any chord:
        // refused, naming it, before any mesh is asked.
        let n = 72;
        let mut positions = vec![[0.0, 0.0, 0.0]];
        for i in 1..n {
            let lat = std::f64::consts::PI * i as f64 / n as f64;
            for j in 0..2 * n {
                let lon = std::f64::consts::PI * j as f64 / n as f64;
                positions.push([30.0 * lat.sin() * lon.cos(), 30.0 * lat.sin() * lon.sin(), 30.0 - 30.0 * lat.cos()]);
            }
        }
        positions.push([0.0, 0.0, 60.0]);
        let ring = |i: usize, j: usize| (1 + (i - 1) * 2 * n + j % (2 * n)) as u32;
        let top = (positions.len() - 1) as u32;
        let mut triangles = Vec::new();
        for j in 0..2 * n {
            triangles.push([0, ring(1, j + 1), ring(1, j)]);
            triangles.push([top, ring(n - 1, j), ring(n - 1, j + 1)]);
        }
        for i in 1..n - 1 {
            for j in 0..2 * n {
                triangles.push([ring(i, j), ring(i, j + 1), ring(i + 1, j + 1)]);
                triangles.push([ring(i, j), ring(i + 1, j + 1), ring(i + 1, j)]);
            }
        }
        assert!(positions.len() > 8192);
        let mut h = Fake::default();
        h.add_mesh("Scan", 0, positions, triangles, vec![json!({"name": "F1:scan", "plane_normal": null, "point": [0.0, 0.0, 0.0]})]);
        let before = h.features().len();
        match execute(&mut h, "engrave-jig", &json!({"part": [{"type": "body", "name": "Scan"}]})) {
            Err(Failure::Input("part", why)) => assert!(why.contains("`Scan` is too detailed"), "{why}"),
            other => panic!("{other:?}"),
        }
        assert!(mesh_chords(&h).is_empty() && h.features().len() == before);
    }

    #[test]
    fn the_largest_jig_stays_within_256_host_calls() {
        let (h, out) = built(on_part(json!({"rows": 20, "columns": 20, "registration": "camera"})));
        assert_eq!(out["pockets"], json!(400));
        assert_eq!(out["serials"].as_array().unwrap().last(), Some(&json!("T20")));
        assert!(h.calls.len() <= 256, "{} host calls", h.calls.len());
    }

    #[test]
    fn no_clearance_cuts_the_pockets_to_the_part_itself() {
        let (h, out) = built(on_part(json!({"clearance": 0, "rows": 1, "columns": 1})));
        assert_eq!(out["pocket_mm"], json!([30.0, 20.0]));
        // The cut runs half a kerf inside the pocket, so its edge comes out on the part's.
        let cut = h.sketch("Engrave jig 1x1 laser cut").unwrap();
        let tag = vec![omicore::outline::polygon(&[[12.0, 12.0], [42.0, 12.0], [42.0, 32.0], [12.0, 32.0]])];
        for q in cut.iter().flat_map(|q| q.sample(0.01)).filter(|q| q[0] > 5.0 && q[0] < 49.0 && q[1] > 5.0 && q[1] < 39.0) {
            assert!((clearance(&tag, q) - 0.05).abs() < 1e-6, "{q:?}");
        }
    }
}
