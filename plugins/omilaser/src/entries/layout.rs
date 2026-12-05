//! `layout`: the design's laser parts laid flat on sheets (plan R3.4, omicore#51). Every laser part
//! (a component holding a `<part> laser cut` sketch, as `omicore::laser` builds one) is laid by its
//! cut's bounding box on shelves ([`crate::nest`]), a gap apart and a margin in from the sheet's
//! edges, on as many sheets of the size given as it takes. Each sheet is a component of its own,
//! `Layout sheet <k>`, its outline and margin on its `laser note` sketch (never cut), holding a
//! placement of each part laid on it: the parts' role sketches are their components' own, so an
//! exporter finds every role in place on the sheet. Parts of different sheets (thickness) go on
//! sheets of their own. The reply names the sheets used and the parts that didn't fit.

use super::{form, note, readme, round, round2, short, Ctx};
use crate::nest::{lay_out, Sheets};
use crate::sketches;
use omicore::laser::{font, parse_role_name, role_name, Qualifier, Role};
use omicore::model::{placement_of, Place, Run, V3};
use omicore::outline::{enclosed_area, polygon, Piece, P};
use omicore::schema::{flag, int, num, picks, Entry, Params};
use omicore::sketch::{Plane, Sketch};
use omicore::{Failure, Host};
use serde_json::{json, Value};
use std::f64::consts::FRAC_PI_2;

/// Sheets are laid side by side, this far apart (mm).
const BETWEEN_SHEETS: f64 = 40.0;

pub fn entry() -> Entry {
    let fields = vec![
        picks("parts", "Parts", &["body"], 32)
            .optional()
            .help("The laser parts to lay out: pick any body of one. With none picked, every laser part in the design (each component holding a laser cut sketch: Plate, Box, Gear plate and Engrave jig parts) not on a layout sheet yet")
            .section("Parts")
            .link(readme::LAYOUT),
        int("copies", "Copies of each", 1, 1, 50).help("How many of each part to cut: a laminated gear's layers are parts of their own, one each"),
        num("width", "Sheet width (mm)", 300.0, 20.0, 2000.0).help("The sheet's width along X, in mm: at most your laser's work area. 300 × 200 is a common diode bed's sheet").section("Sheet"),
        num("height", "Sheet height (mm)", 200.0, 20.0, 2000.0).help("The sheet's height along Y, in mm"),
        num("margin", "Margin (mm)", 3.0, 0.0, 20.0).help("Kept clear along every edge of the sheet, in mm: the sheet's edge is seldom straight or square"),
        num("gap", "Gap between parts (mm)", 2.0, 0.0, 20.0).help("Kept between two parts' outlines, in mm: at least the kerf, and 2 or more so the sheet stays stiff and the cuts don't run into each other"),
        int("sheets", "Most sheets", 10, 1, 20).help("The most sheets to lay parts on: what doesn't fit on them is listed in the reply"),
        flag("turn", "Turn parts to fit", true).help("Lets a part lie turned a quarter: flat (no taller than wide), or to fit a sheet it would not fit otherwise"),
    ];
    form("layout", "Lay out on a sheet", "Layout", false, fields)
}

/// A laser part found in the design: its name, its component, the box its cut fills in the part's
/// own frame, and its sheet's thickness.
#[derive(Clone, Debug)]
struct Part {
    name: String,
    component: u64,
    lo: P,
    hi: P,
    thickness: f64,
}

/// A laser part as the design lists it: its name, its cut sketch's, its component, its bodies, its
/// Z (the plate's normal) in the design, and the layout sheet an earlier run laid it on, if any.
type Found = (String, String, u64, Vec<String>, V3, Option<String>);

/// What [`parts_in`] finds: the laser parts, the cut sketches whose component was not found, and
/// the note sketches of the layout sheets already in the design.
type InDesign = (Vec<Found>, Vec<String>, Vec<String>);

/// Whether a component's name is a layout sheet's, as this entry names them: `Layout sheet <k>`,
/// and the suffix a later run's takes, ` (2)`.
fn is_sheet_name(name: &str) -> bool {
    let stem = match name.rfind(" (") {
        Some(i) if name.ends_with(')') && name.len() > i + 3 && name[i + 2..name.len() - 1].bytes().all(|c| c.is_ascii_digit()) => &name[..i],
        _ => name,
    };
    stem.strip_prefix("Layout sheet ").is_some_and(|k| !k.is_empty() && k.bytes().all(|c| c.is_ascii_digit()))
}

/// The design's laser parts: each `<part> laser cut` sketch whose part has a component of its
/// name, and the layout sheet it lies on (a placement of it in a `Layout sheet <k>` component).
/// Returns them, the cut sketches whose component was not found, and the note sketches of the
/// layout sheets already in the design (each holds its sheet's outline).
fn parts_in(host: &mut dyn Host) -> Result<InDesign, Failure> {
    let design = host.run("document.inspect", json!({"measure": false, "timeline": "summary", "bodies": false}))?;
    // Without `bodies: true` SolidCraft gives how many bodies each component has, not their names.
    let comps = host.run("component.list", json!({"compact": true, "bodies": true}))?;
    let components = comps.get("components").and_then(Value::as_array).cloned().unwrap_or_default();
    let id_of = |c: &Value| c.get("id").and_then(Value::as_u64);
    let sheets: Vec<(u64, &str)> = components.iter().filter_map(|c| Some((id_of(c)?, c.get("name")?.as_str()?))).filter(|(_, n)| is_sheet_name(n)).collect();
    let mut found = Vec::new();
    let mut lost = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    // The sketches, as the design lists them, and the timeline's features, sketches among them:
    // only role sketches have role names.
    let listed = ["sketches", "timeline"].into_iter().flat_map(|k| design.get(k).and_then(Value::as_array).cloned().unwrap_or_default());
    for s in listed {
        let Some(sketch) = s.get("name").and_then(Value::as_str) else { continue };
        let part = match parse_role_name(sketch) {
            Some((part, Role::Cut, _)) => part,
            Some((sheet, Role::Note, _)) if sheets.iter().any(|(_, n)| *n == sheet) && !notes.iter().any(|n| n == sketch) => {
                notes.push(sketch.to_owned());
                continue;
            }
            _ => continue,
        };
        if found.iter().any(|(p, ..): &Found| *p == part) {
            continue;
        }
        let comp = components.iter().find(|c| c.get("name").and_then(Value::as_str) == Some(part.as_str()));
        match comp.and_then(|c| Some((c.get("id")?.as_u64()?, c))) {
            Some((id, c)) => {
                let bodies: Vec<String> = c.get("bodies").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect();
                let normal = placement_of(&comps, id).direction([0.0, 0.0, 1.0]);
                let parents = c.get("occurrences").and_then(Value::as_array).into_iter().flatten().filter_map(|o| o.get("parent")?.as_u64());
                let on = parents.into_iter().find_map(|parent| sheets.iter().find(|(s, _)| *s == parent).map(|(_, n)| n.to_string()));
                found.push((part, sketch.to_owned(), id, bodies, normal, on));
            }
            None => lost.push(part),
        }
    }
    Ok((found, lost, notes))
}

/// How far along the design's +X a sketch reaches, from `sketch.inspect`'s reply: what it draws,
/// to its curves' extremes, on its plane in the world (its component's placement applied); or its
/// points' places in the world, where the reply gives no such plane. None for a sketch of nothing.
fn reach_x(inspected: &Value) -> Option<f64> {
    let axis = |plane: &Value, k: &str| -> Option<V3> {
        let v = plane.get(k)?.as_array()?;
        Some([v.first()?.as_f64()?, v.get(1)?.as_f64()?, v.get(2)?.as_f64()?])
    };
    let on_plane = inspected.get("world_plane").and_then(|plane| {
        let (o, x, y) = (axis(plane, "origin")?, axis(plane, "x_dir")?, axis(plane, "y_dir")?);
        let (lo, hi) = sketches::reach(&sketches::pieces(inspected))?;
        Some([lo[0], hi[0]].into_iter().flat_map(|u| [lo[1], hi[1]].map(|v| o[0] + u * x[0] + v * y[0])).fold(f64::NEG_INFINITY, f64::max))
    });
    let far = on_plane.unwrap_or_else(|| inspected.get("points").and_then(Value::as_array).into_iter().flatten().filter_map(|p| p.pointer("/world/0").and_then(Value::as_f64)).fold(f64::NEG_INFINITY, f64::max));
    far.is_finite().then_some(far)
}

/// Whether the picked body `picked` is one of `bodies`, or a placement's copy of one
/// (`<body> (<component>:<k>)`).
fn holds(bodies: &[String], picked: &str) -> bool {
    bodies.iter().any(|b| picked == b || picked.strip_prefix(b.as_str()).is_some_and(|rest| rest.starts_with(" (") && rest.ends_with(')')))
}

/// The thickness of the sheet a part is cut from. Measured: its body's box along the part's Z, the
/// plate's normal `normal` in the design, when that lies along one of the design's axes, as
/// OmiLaser lays its parts (flat, on edge in a box, turned about Z), to 0.001 mm: holes, pockets,
/// engraving and scoring change nothing. A part turned at a slant: its body's volume over the area
/// its cut encloses, to 0.05 mm. `fallback` (the profile's sheet) when neither is known.
fn thickness(bbox: Option<(V3, V3)>, normal: V3, volume: Option<f64>, area: f64, fallback: f64) -> f64 {
    if let (Some((lo, hi)), Some(axis)) = (bbox, (0..3).find(|&k| normal[k].abs() > 1.0 - 1e-6)) {
        let t = hi[axis] - lo[axis];
        if t > 0.0 {
            return (t * 1000.0).round() / 1000.0;
        }
    }
    match volume {
        Some(v) if area > 0.0 && v > 0.0 => (v / area / 0.05).round() * 0.05,
        _ => fallback,
    }
}

pub fn build(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let ctx = Ctx::read(host)?;
    let (w, h, margin, gap) = (p.num("width"), p.num("height"), p.num("margin"), p.num("gap"));
    if 2.0 * margin >= w.min(h) - 1.0 {
        return Err(Failure::Input("margin", format!("leaves no room on a {} × {} mm sheet", short(w), short(h))));
    }
    if gap < ctx.profile.kerf - 1e-9 {
        return Err(Failure::Input("gap", format!("is narrower than the {} mm kerf: two parts' cuts would run into each other", short(ctx.profile.kerf))));
    }
    let (mut found, lost, notes) = parts_in(host)?;
    if found.is_empty() {
        return Err(Failure::Input("parts", "the design has no laser parts to lay out: make them with Plate, Box, Gear plate or Engrave jig".into()));
    }
    if p.given("parts") {
        let picked: Vec<String> = p.raw("parts").and_then(Value::as_array).into_iter().flatten().filter_map(|v| v.get("name").or_else(|| v.get("body")).and_then(Value::as_str)).map(str::to_owned).collect();
        if let Some(not) = picked.iter().find(|b| !found.iter().any(|(.., bodies, _, _)| holds(bodies, b))) {
            return Err(Failure::Input("parts", format!("`{not}` is not a laser part: pick a body of a part with a laser cut sketch (Plate, Box, Gear plate, Engrave jig)")));
        }
        found.retain(|(.., bodies, _, _)| picked.iter().any(|b| holds(bodies, b)));
        // A part laid out again would be cut twice: OmiLaser Export writes every sheet.
        if let Some((part, .., Some(sheet))) = found.iter().find(|f| f.5.is_some()) {
            return Err(Failure::Input("parts", format!("`{part}` is already laid on `{sheet}`, and OmiLaser Export would cut it from both sheets: pick parts not laid out yet, or delete the layout sheets to lay the parts out again")));
        }
    }
    // With none picked, the parts not laid out yet: a second run lays out what was added since.
    let already: Vec<String> = found.iter().filter_map(|(part, .., on)| Some(format!("{part} (on {})", on.as_ref()?))).collect();
    if !already.is_empty() && already.len() == found.len() {
        return Err(Failure::Input(
            "parts",
            format!("every laser part is already laid on a layout sheet ({}): delete the layout sheets (their components) to lay the parts out again", already.join(", ")),
        ));
    }
    found.retain(|f| f.5.is_none());
    let copies = p.int("copies") as usize;
    let most = p.int("sheets") as usize;
    // Each placement is a copy and a move, each earlier sheet read once: what a run's 256 host
    // calls allow.
    let calls = 2 * found.len() * copies + found.len() + notes.len() + 3 * most + 16;
    if calls > 250 {
        // What room is left once the parts are read and the sheets made: none for very many parts.
        let room = 250usize.saturating_sub(found.len() + notes.len() + 3 * most + 16) / 2;
        return Err(Failure::Input("copies", format!("lays out {} parts: at most about {room} fit one run, so lay them out in a few (pick some parts each time)", found.len() * copies)));
    }
    // Each part's box, read from its cut, and its sheet's thickness: its body's box across it.
    let measured = host.run("inspect.measure", json!({}))?;
    let bodies = measured.get("bodies").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut parts = Vec::new();
    let mut not_laid: Vec<Value> = Vec::new();
    for (name, sketch, component, held, normal, _) in found {
        let drawn = sketches::pieces(&host.run("sketch.inspect", json!({"sketch": sketch}))?);
        let Some((lo, hi)) = sketches::reach(&drawn) else {
            not_laid.push(json!({"part": name, "why": format!("`{sketch}` draws nothing")}));
            continue;
        };
        let area = enclosed_area(&drawn, 0.01);
        let body = held.first().and_then(|b| bodies.iter().find(|m| m.get("name").and_then(Value::as_str) == Some(b.as_str())));
        let volume = body.and_then(|m| m.get("volume_mm3")).and_then(Value::as_f64);
        let corner = |k: &str| -> Option<V3> {
            let v = body?.pointer(&format!("/bbox/{k}"))?.as_array()?;
            Some([v.first()?.as_f64()?, v.get(1)?.as_f64()?, v.get(2)?.as_f64()?])
        };
        let bbox = corner("min").zip(corner("max"));
        let thickness = thickness(bbox, normal, volume, area, ctx.profile.sheet);
        parts.push(Part { name, component, lo, hi, thickness });
    }
    // The sheets' thicknesses, in the order the parts first need them.
    let mut thicknesses: Vec<f64> = Vec::new();
    for part in &parts {
        if !thicknesses.iter().any(|t| (t - part.thickness).abs() < 1e-6) {
            thicknesses.push(part.thickness);
        }
    }
    // Lay each thickness's parts out, on sheets after the last one's.
    struct Laid {
        part: usize,
        sheet: usize,
        at: P,
        turned: bool,
    }
    let mut laid: Vec<Laid> = Vec::new();
    let mut sheet_t: Vec<f64> = Vec::new();
    if parts.is_empty() {
        return Err(Failure::Input("parts", "none of the laser parts' cut sketches can be read: they draw nothing".into()));
    }
    for &t in &thicknesses {
        let members: Vec<usize> = (0..parts.len()).filter(|&i| (parts[i].thickness - t).abs() < 1e-6).collect();
        let items: Vec<usize> = members.iter().flat_map(|&i| std::iter::repeat_n(i, copies)).collect();
        let sizes: Vec<[f64; 2]> = items.iter().map(|&i| [parts[i].hi[0] - parts[i].lo[0], parts[i].hi[1] - parts[i].lo[1]]).collect();
        let sheets = Sheets { size: [w, h], margin, gap, most: most.saturating_sub(sheet_t.len()), turn: p.flag("turn") };
        let l = lay_out(&sizes, &sheets);
        let first = sheet_t.len();
        sheet_t.extend(std::iter::repeat_n(t, l.sheets));
        for q in &l.placed {
            laid.push(Laid { part: items[q.item], sheet: first + q.sheet, at: q.at, turned: q.turned });
        }
        for &i in &l.too_big {
            let part = &parts[items[i]];
            not_laid.push(json!({"part": part.name, "why": format!("{:.1} × {:.1} mm: too big for a {} × {} mm sheet less its {} mm margins", sizes[i][0], sizes[i][1], short(w), short(h), short(margin))}));
        }
        for &i in &l.left_over {
            not_laid.push(json!({"part": parts[items[i]].name, "why": format!("no room left on the {most} sheets")}));
        }
    }
    if laid.is_empty() {
        return Err(Failure::Input("width", format!("no part fits a {} × {} mm sheet: make it larger", short(w), short(h))));
    }
    // The sheets go beside everything there is, along +X.
    let (mut x0, mut y0) = (f64::NEG_INFINITY, f64::INFINITY);
    for b in &bodies {
        if let (Some(hi), Some(lo)) = (b.pointer("/bbox/max/0").and_then(Value::as_f64), b.pointer("/bbox/min/1").and_then(Value::as_f64)) {
            x0 = x0.max(hi);
            y0 = y0.min(lo);
        }
    }
    // An earlier run's sheets hold only their notes and the parts laid on them: their outlines
    // reach past those parts, as far as the notes draw, and the new sheets go beyond them.
    for sketch in &notes {
        if let Some(far) = reach_x(&host.run("sketch.inspect", json!({"sketch": sketch}))?) {
            x0 = x0.max(far);
        }
    }
    let origin = if x0.is_finite() { [round(x0 + BETWEEN_SHEETS), if y0.is_finite() { round(y0) } else { 0.0 }] } else { [0.0, 0.0] };

    let stems: Vec<String> = (1..=sheet_t.len()).map(|k| format!("Layout sheet {k}")).collect();
    let mut run = Run::start_in_design(host, &stems, "XY")?.previewing(ctx.preview);
    let material = ctx.profile.material_row().name.to_uppercase();
    let mut sheets_out = Vec::new();
    let mut shown = Vec::new();
    for (k, &t) in sheet_t.iter().enumerate() {
        run.progress(k as f32 / sheet_t.len() as f32, &format!("sheet {} of {}", k + 1, sheet_t.len()));
        let (idx, name) = run.part(&stems[k])?;
        let component = run.parts()[idx].component;
        // The sheet's edge and its margin, and what it is, below it: notes, never cut.
        let mut notes = vec![polygon(&[[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]])];
        if margin > 0.0 {
            notes.push(polygon(&[[margin, margin], [w - margin, margin], [w - margin, h - margin], [margin, h - margin]]));
        }
        let label = format!("{} {} X {} {} MM {}", name.to_uppercase(), short(w), short(h), short(t), material);
        let label: String = label.chars().filter(|c| font::missing(&c.to_string()).is_empty()).collect();
        notes.extend(font::strokes(&label, [0.0, -8.0], 5.0, font::Align::Left, 0.0).into_iter().map(Piece::Line));
        run.sketch(&Sketch::of(role_name(&name, Role::Note, &Qualifier::default()), Plane::Across(round(t)), &notes))?;
        let mut on: Vec<String> = Vec::new();
        let mut used = 0.0;
        for q in laid.iter().filter(|q| q.sheet == k) {
            let part = &parts[q.part];
            let (lo, hi) = (part.lo, part.hi);
            // The part's box's lower left corner goes to the place found; turned a quarter
            // counter-clockwise, its box runs from (−hi.y, lo.x) to (−lo.y, hi.x).
            let place = if q.turned {
                Place::about_z(FRAC_PI_2).then(&Place::shift([round(q.at[0] + hi[1]), round(q.at[1] - lo[0]), 0.0]))
            } else {
                Place::shift([round(q.at[0] - lo[0]), round(q.at[1] - lo[1]), 0.0])
            };
            let copy = run.modify("occurrence.copy", json!({"component": part.component, "parent": component}))?;
            let occurrence = copy.get("occurrence").cloned().ok_or_else(|| Failure::Command("occurrence.copy".into(), "its reply has no occurrence".into()))?;
            run.modify("occurrence.move", json!({"occurrence": occurrence, "to_matrix": place.matrix()}))?;
            on.push(part.name.clone());
            used += (hi[0] - lo[0]) * (hi[1] - lo[1]);
        }
        run.place(idx, Place::shift([round(origin[0] + k as f64 * (w + BETWEEN_SHEETS)), origin[1], 0.0]));
        shown.push(run.parts()[idx].occurrence);
        sheets_out.push(json!({"name": name, "thickness_mm": round2(t), "parts": on, "boxes_cover_percent": round2(100.0 * used / (w * h))}));
    }
    let placed = laid.len();
    let mut out = json!({
        "sheet_mm": [w, h],
        "margin_mm": margin,
        "gap_mm": gap,
        "copies": copies,
        "placed": placed,
        "sheets": sheets_out,
        "laser": {"machine": ctx.profile.machine.key(), "material": ctx.profile.material_row().name, "kerf_mm": ctx.profile.kerf, "kerf_in": ctx.profile.kerf_in.key()},
    });
    if !not_laid.is_empty() {
        out["not_laid_out"] = json!(not_laid);
    }
    if !lost.is_empty() {
        note(&mut out, "warnings", lost.iter().map(|n| format!("`{n} laser cut` has no component named `{n}`: renamed parts are left out")));
    }
    if !already.is_empty() {
        out["already_laid_out"] = json!(already);
        note(&mut out, "notes", ["The parts already on a layout sheet were left where they are, so nothing is cut twice: delete the layout sheets to lay every part out again".to_string()]);
    }
    if !ctx.printer_warnings.is_empty() {
        note(&mut out, "warnings", ctx.printer_warnings.clone());
    }
    note(
        &mut out,
        "notes",
        [
            "Each sheet holds a placement of each part laid on it, its cut, score and engrave sketches in place. OmiLaser Export writes the sheets, each a group with its parts where they lie on it, and leaves out the parts where they were made, so nothing is cut twice".to_string(),
            "The sheets' outlines and labels are notes, on LightBurn's tool layer: never cut".to_string(),
            format!("Parts are laid by their boxes, {} mm apart: move them closer by hand where their shapes allow", short(gap)),
        ],
    );
    run.finish(&mut out)?;
    // The sheets' outlines show where the parts lie.
    let folders: Vec<String> = shown.iter().map(|o| format!("o:{o}/sketches")).collect();
    host.run("browser.visibility", json!({"visible": true, "tree_folders": folders}))?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::super::execute;
    use super::*;

    struct Laser;
    impl omicore::fake::Plugin for Laser {
        const COMMANDS: &'static [&'static str] = &crate::COMMANDS;
    }
    type Fake = omicore::fake::Fake<Laser>;

    /// A design with a gear plate's three layers, laid out by gear-plate itself.
    fn with_gears() -> Fake {
        let mut h = Fake::default();
        execute(&mut h, "gear-plate", &json!({})).unwrap();
        h
    }

    #[test]
    fn every_laser_part_goes_on_a_sheet_a_gap_apart() {
        let mut h = with_gears();
        h.forget_calls();
        let out = execute(&mut h, "layout", &json!({})).unwrap();
        assert_eq!(out["placed"], json!(3));
        assert_eq!(out["components"], json!(["Layout sheet 1"]));
        let sheet = &out["sheets"][0];
        assert_eq!(sheet["parts"].as_array().unwrap().len(), 3);
        // The layers' sheet, measured across their bodies: the profile's 3 mm.
        assert_eq!(sheet["thickness_mm"], json!(3.0));
        // Three copies of the layers' components, placed in the sheet, a gap apart: each 52.1 mm
        // gear (its cut, grown by half the kerf) beside the last.
        let copies = h.args("occurrence.copy");
        assert_eq!(copies.len(), 3);
        let sheet_component = h.comps.iter().find(|c| c.name == "Layout sheet 1").unwrap().id;
        assert!(copies.iter().all(|c| c["parent"] == json!(sheet_component)));
        let moves: Vec<Vec<f64>> = h.args("occurrence.move").iter().map(|m| m["to_matrix"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect()).collect();
        let xs: Vec<f64> = moves.iter().take(3).map(|m| m[3]).collect();
        assert!((xs[0] - (3.0 + 26.05)).abs() < 1e-6, "{xs:?}");
        assert!((xs[1] - xs[0] - (52.1 + 2.0)).abs() < 1e-6, "{xs:?}");
        // The sheet's outline is a note, shown.
        assert!(h.sketch("Layout sheet 1 laser note").is_some());
        assert_eq!(h.args("browser.visibility").last().unwrap()["visible"], json!(true));
    }

    #[test]
    fn copies_overflow_onto_more_sheets_and_what_is_left_is_reported() {
        let mut h = with_gears();
        // 54.1 mm pitches on a 120 × 120 sheet with 3 mm margins: four gears a sheet.
        let out = execute(&mut h, "layout", &json!({"copies": 4, "width": 120, "height": 120, "sheets": 2})).unwrap();
        assert_eq!(out["placed"], json!(8));
        assert_eq!(out["sheets"].as_array().unwrap().len(), 2);
        assert_eq!(out["not_laid_out"].as_array().unwrap().len(), 4);
        assert!(out["not_laid_out"][0]["why"].as_str().unwrap().contains("no room"));
        // A sheet too small for any of them: refused.
        let mut h = with_gears();
        assert!(matches!(execute(&mut h, "layout", &json!({"width": 40, "height": 40})), Err(Failure::Input("width", _))));
    }

    #[test]
    fn a_part_is_as_thick_as_its_body_across_it() {
        const Z: V3 = [0.0, 0.0, 1.0];
        // A 40 × 30 plate of 3.175 mm (1/8") lying flat, engraved and pocketed half through over
        // half its face: its box, not its volume (which would say 2.4), gives its sheet.
        let plate = Some(([10.0, 20.0, 5.0], [50.0, 50.0, 8.175]));
        let pocketed = 1200.0 * 3.175 - 600.0 * 1.6;
        assert!((thickness(plate, Z, Some(pocketed), 1200.0, 3.0) - 3.175).abs() < 1e-9);
        // A box's side standing on its edge, its Z along the design's -Y: its box along Y.
        let side = Some(([0.0, -3.0, 0.0], [80.0, 0.0, 40.0]));
        assert!((thickness(side, [0.0, -1.0, 0.0], Some(1.0), 3200.0, 4.0) - 3.0).abs() < 1e-9);
        // Turned at a slant: its volume over its area, to 0.05 mm; a 6 mm plate a little off in
        // its last digits.
        let slant = [0.0, 0.6, 0.8];
        assert!((thickness(plate, slant, Some(6.0 * 1200.0 + 0.4), 1200.0, 3.0) - 6.0).abs() < 1e-9);
        // Neither known: the profile's sheet.
        assert!((thickness(None, Z, None, 1200.0, 4.0) - 4.0).abs() < 1e-9);
        assert!((thickness(None, slant, Some(100.0), 0.0, 4.0) - 4.0).abs() < 1e-9);
    }

    #[test]
    fn the_most_parts_a_run_lays_out_stay_within_256_host_calls() {
        // Two stacks of 16 layers: 32 parts. Three copies each is 96 placements, past what a run
        // can place: refused before anything is built. Two each fit.
        let mut h = Fake::default();
        let tall = json!({"teeth": 30, "compound": true, "teeth2": 20, "layers": 12, "layers2": 4});
        execute(&mut h, "gear-plate", &tall).unwrap();
        execute(&mut h, "gear-plate", &tall).unwrap();
        let before = h.features().len();
        assert!(matches!(execute(&mut h, "layout", &json!({"copies": 3, "sheets": 20})), Err(Failure::Input("copies", _))));
        assert_eq!(h.features().len(), before);
        h.forget_calls();
        let out = execute(&mut h, "layout", &json!({"copies": 2, "sheets": 20})).unwrap();
        assert_eq!(out["placed"], json!(64));
        assert!(h.calls.len() <= 256, "{} host calls", h.calls.len());
    }

    #[test]
    fn very_many_parts_are_refused_in_plain_words() {
        // 176 layers on up to 20 sheets: reading them and making the sheets alone fill a run.
        let mut h = Fake::default();
        let tall = json!({"teeth": 30, "compound": true, "teeth2": 20, "layers": 12, "layers2": 4});
        for _ in 0..11 {
            execute(&mut h, "gear-plate", &tall).unwrap();
        }
        match execute(&mut h, "layout", &json!({"sheets": 20})) {
            Err(Failure::Input("copies", why)) => assert!(why.starts_with("lays out 176 parts: at most about 0 fit one run"), "{why}"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_second_run_lays_out_only_the_parts_not_laid_out_yet() {
        let mut h = with_gears();
        execute(&mut h, "layout", &json!({})).unwrap();
        // Run again: every part is on the first run's sheet, so nothing is laid twice.
        let features = h.features().len();
        match execute(&mut h, "layout", &json!({})) {
            Err(Failure::Input("parts", why)) => assert!(why.starts_with("every laser part is already laid on a layout sheet (Gear z24 m2 layer 1 (on Layout sheet 1)"), "{why}"),
            other => panic!("{other:?}"),
        }
        // Nor one picked.
        match execute(&mut h, "layout", &json!({"parts": [{"type": "body", "name": "Gear z24 m2 layer 2"}]})) {
            Err(Failure::Input("parts", why)) => assert!(why.starts_with("`Gear z24 m2 layer 2` is already laid on `Layout sheet 1`"), "{why}"),
            other => panic!("{other:?}"),
        }
        assert_eq!(h.features().len(), features);
        // A gear plate made since: its layers alone, on a sheet of their own, the others named.
        execute(&mut h, "gear-plate", &json!({"teeth": 12})).unwrap();
        h.forget_calls();
        let out = execute(&mut h, "layout", &json!({})).unwrap();
        assert_eq!(out["placed"], json!(3));
        assert_eq!(out["sheets"][0]["name"], json!("Layout sheet 1 (2)"));
        assert!(out["sheets"][0]["parts"].as_array().unwrap().iter().all(|p| p.as_str().unwrap().starts_with("Gear z12")), "{}", out["sheets"]);
        assert_eq!(out["already_laid_out"].as_array().unwrap().len(), 3);
        assert_eq!(h.args("occurrence.copy").len(), 3);
        assert!(is_sheet_name("Layout sheet 1") && is_sheet_name("Layout sheet 12 (2)"));
        assert!(!is_sheet_name("Layout sheet") && !is_sheet_name("Layout sheet 1 (x)") && !is_sheet_name("Layout sheet (2)") && !is_sheet_name("My layout sheet 1"));
    }

    #[test]
    fn a_second_runs_sheets_go_beyond_the_outlines_of_the_first_runs() {
        // The first run's sheet, 300 mm wide, holds three gears along its left edge: its outline
        // reaches far past them, which hold only its note sketch, no body.
        let mut h = with_gears();
        h.forget_calls();
        execute(&mut h, "layout", &json!({})).unwrap();
        // Where the gears lie on the sheet, their copies' placements in it.
        let gears_end = h.args("occurrence.move").iter().take(3).filter_map(|m| m["to_matrix"][3].as_f64()).fold(f64::NEG_INFINITY, f64::max) + 26.05;
        execute(&mut h, "gear-plate", &json!({"teeth": 12})).unwrap();
        h.forget_calls();
        let out = execute(&mut h, "layout", &json!({})).unwrap();
        assert_eq!(out["sheets"][0]["name"], json!("Layout sheet 1 (2)"));
        // The new sheet lies 40 mm past the first one's outline, not past its gears.
        let x_of = |name: &str| -> f64 {
            let c = h.comps.iter().find(|c| c.name == name).unwrap();
            c.placed.first().and_then(|(_, m)| m.as_ref()).map_or(0.0, |m| m[3])
        };
        let (first, second) = (x_of("Layout sheet 1"), x_of("Layout sheet 1 (2)"));
        assert!(gears_end + BETWEEN_SHEETS < 300.0, "the first sheet is mostly empty: its gears end {gears_end} mm in");
        assert!((second - (first + 300.0 + BETWEEN_SHEETS)).abs() < 1e-6, "{first} {second}");
        // Its note was read once for that.
        assert_eq!(h.args("sketch.inspect").iter().filter(|a| a["sketch"] == json!("Layout sheet 1 laser note")).count(), 1);
    }

    #[test]
    fn picks_choose_the_parts_and_bad_inputs_are_refused() {
        let mut h = with_gears();
        let out = execute(&mut h, "layout", &json!({"parts": [{"type": "body", "name": "Gear z24 m2 layer 2"}]})).unwrap();
        assert_eq!(out["placed"], json!(1));
        assert_eq!(out["sheets"][0]["parts"], json!(["Gear z24 m2 layer 2"]));
        let mut h = with_gears();
        h.add_block("Bracket", 0, [0.0; 3], [10.0; 3]);
        assert!(matches!(execute(&mut h, "layout", &json!({"parts": [{"type": "body", "name": "Bracket"}]})), Err(Failure::Input("parts", _))));
        assert!(matches!(execute(&mut h, "layout", &json!({"gap": 0.05})), Err(Failure::Input("gap", _))));
        assert!(matches!(execute(&mut h, "layout", &json!({"margin": 15, "width": 25})), Err(Failure::Input("margin", _))));
        let mut empty = Fake::default();
        assert!(matches!(execute(&mut empty, "layout", &json!({})), Err(Failure::Input("parts", _))));
        assert!(holds(&["Gear".to_string()], "Gear (Gear:2)") && !holds(&["Gear".to_string()], "Gear 2"));
    }
}
