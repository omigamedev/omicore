//! The export slots, File › Export › *LightBurn project (.lbrn2)* and *Laser SVG (.svg)*, and what
//! each runs: read the profile and the parts, place them, plan the layers, write the file. What
//! the exporter could not place goes in the file's notes, where the user reads it (LightBurn shows
//! a project's notes as it opens), and in SolidCraft's log.

use crate::geom::{self, Shape};
use crate::layout::{self, Layout, Placed, SHEET_GAP};
use crate::lbrn2::{self, Drawn, Item};
use crate::plan::{self, Mode, Plan};
use crate::profile::{self, KerfIn, Profile};
use crate::read::{self, Design, RoleSketch};
use crate::roles::{plain, Role};
use crate::svg;
use omicore::manifest::Slot;
use omicore::schema::{above, choice, flag, num, opt, Entry, Field, Params, When};
use omicore::{Failure, Host, Level};
use serde_json::{json, Value};

/// The placement options, which both slots offer.
fn placement() -> Vec<Field> {
    let rows = When::NoneOf("placement", &["design"]);
    vec![
        choice(
            "placement",
            "Placement",
            "rows",
            &[
                opt("rows", "In rows on the sheet").tip("Each laser part once, side by side in rows, the tallest first, from the sheet's lower left corner"),
                opt("design", "Where the design lays them").tip("Every placement of a part lying flat and face up, where it lies in the design, seen from above: the design's X and Y are the laser's"),
            ],
        )
        .help("Where the parts go in the file: laid out in rows on sheets of the size below, or where the design has laid them flat. Parts on OmiLaser's layout sheets go on those sheets only")
        .section("Placement"),
        above("sheet_width", "Sheet width (mm)", 400.0, 10.0, 5000.0).help("The width of the sheet the parts are laid out on: your laser's bed or your material").when(rows.clone()),
        above("sheet_height", "Sheet height (mm)", 400.0, 10.0, 5000.0).help("The height of the sheet: parts that don't fit go on another sheet, to the right of it").when(rows.clone()),
        num("gap", "Gap (mm)", 3.0, 0.0, 100.0).help("Between parts, and between the parts and the sheet's edges. Leave room for the kerf offset when LightBurn makes up the kerf").when(rows),
    ]
}

/// A slot's form: `name` the slot, `title` its label in File › Export.
fn entry(name: &'static str, title: &'static str, fields: Vec<Field>) -> Entry {
    Entry { name, title, ribbon: "", group: "", icon: "", job: false, read: true, hook: false, fields }
}

/// The export slots, in File › Export's order.
pub fn slots() -> Vec<Slot> {
    let mut lbrn2 = placement();
    lbrn2.push(
        flag("notes", "Notes on the tool layer", true)
            .help("The parts' notes and registration marks, and each sheet's outline, on LightBurn's tool layer T1, which it shows and never cuts")
            .section("LightBurn"),
    );
    vec![Slot { entry: entry("lbrn2", "LightBurn project", lbrn2), extensions: &["lbrn2"] }, Slot { entry: entry("svg", "Laser SVG", placement()), extensions: &["svg"] }]
}

/// The most warnings written to SolidCraft's log, each a host call; the file's notes hold them all.
pub const MOST_LOGS: usize = 20;

/// What SolidCraft says when the design has nothing to export, after "OmiLaser Export does not
/// support <file>: ".
pub const NO_PARTS: &str = "the design has no laser parts. OmiLaser Export writes the sketches OmiLaser names after their part and their role, such as `Deck laser cut`, `Deck laser score` and `Deck laser engrave`";

/// Of a cut sketch's open paths, how many run inside its closed contours: cut through the part, as
/// an axis or a centre line drawn across it would be, since SolidCraft does not tell an exporter
/// which lines are centerlines.
fn lines_across(s: &RoleSketch) -> usize {
    if s.role.role != Role::Cut {
        return 0;
    }
    let closed: Vec<Shape> = s.shapes.iter().filter(|x| x.closed()).cloned().collect();
    if closed.is_empty() {
        return 0;
    }
    s.shapes.iter().filter(|x| matches!(x, Shape::Path(p) if !p.closed && geom::runs_inside(p, &closed))).count()
}

/// Each placed part's shapes on their layers, in the file's coordinates, and why any were left out:
/// each layout sheet one, its notes its own and the parts laid on it held in it.
fn draw(design: &Design, layout: &Layout, plan: &Plan, profile: &Profile, svg: bool, warnings: &mut Vec<String>) -> Vec<Drawn> {
    // Each sketch's lines across its outline, counted once however many times its part is placed.
    let lines: Vec<Vec<usize>> = design.parts.iter().map(|p| p.sketches.iter().map(lines_across).collect()).collect();
    let mut out: Vec<Drawn> = Vec::new();
    // Where each layout sheet is in `out`, once its first placement came.
    let mut sheet_at: Vec<Option<usize>> = vec![None; design.sheets.len()];
    for placed in &layout.placed {
        let part = &design.parts[placed.part];
        let artwork = design.is_artwork(placed.part);
        let mut items = Vec::new();
        for (k, s) in part.sketches.iter().enumerate() {
            let Some(layer) = plan.layer_of(profile, s, artwork) else { continue };
            if svg && layer.role == Role::Note {
                continue;
            }
            let mut open = 0;
            for shape in &s.shapes {
                if !shape.closed() {
                    if layer.mode == Mode::Fill {
                        open += 1;
                        continue;
                    }
                    if s.role.role == Role::Cut {
                        open += 1;
                    }
                }
                items.push(Item { layer: layer.layer, role: layer.role, shape: shape.mapped(&placed.map) });
            }
            let across = lines[placed.part][k];
            if across > 0 {
                let what = if across == 1 { "a line that runs".to_string() } else { format!("{across} lines that run") };
                warnings.push(format!(
                    "The sketch `{}` has {what} inside its outline, cut through the part. SolidCraft does not tell an exporter which lines are centerlines: make an axis or a centre line a construction line, or draw it in a laser score or laser note sketch",
                    s.name
                ));
            }
            let open = open - across;
            if open > 0 {
                let what = if open == 1 { "an open contour".to_string() } else { format!("{open} open contours") };
                warnings.push(if layer.mode == Mode::Fill {
                    format!("The sketch `{}` has {what}, which can't be filled: left out. Close it to engrave it", s.name)
                } else {
                    format!("The sketch `{}` has {what}: cut as a line, with no kerf offset. Close it to cut it as an outline", s.name)
                });
            }
        }
        let drawn = Drawn { part: part.name.clone(), items, artwork, held: Vec::new() };
        match placed.on {
            None => out.push(drawn),
            Some(k) => {
                let at = *sheet_at[k].get_or_insert_with(|| {
                    out.push(Drawn { part: design.parts[design.sheets[k].part].name.clone(), ..Drawn::default() });
                    out.len() - 1
                });
                if placed.part == design.sheets[k].part {
                    out[at].items = drawn.items;
                } else {
                    out[at].held.push(drawn);
                }
            }
        }
    }
    out
}

/// The notes a file carries: what was exported, how, and the warnings. `sheet` is the sheet's
/// width, height and gap for parts in rows, `None` for parts where the design lays them.
fn summary(design: &Design, layout: &Layout, plan: &Plan, profile: &Profile, svg: bool, sheet: Option<[f64; 3]>, warnings: &[String]) -> String {
    let mut lines = vec![format!("OmiLaser Export {}: {}", env!("CARGO_PKG_VERSION"), if design.name.is_empty() { "the design" } else { &design.name })];
    let s = |n: usize| if n == 1 { "" } else { "s" };
    // The parts placed, in the design's order: on a layout sheet, or not.
    let on_sheet = |p: &Placed| p.on.is_some();
    let names = |which: &dyn Fn(&Placed) -> bool| -> Vec<&str> {
        (0..design.parts.len()).filter(|&i| !design.is_sheet(i) && layout.placed.iter().any(|p| p.part == i && which(p))).map(|i| design.parts[i].name.as_str()).collect()
    };
    let others: Vec<&Placed> = layout.placed.iter().filter(|p| !on_sheet(p)).collect();
    let placed = |n: usize| match sheet {
        None => format!("{n} placement{}, where the design lays them flat", s(n)),
        Some(sheet) => {
            let sheets = layout.sheets.len();
            format!("in rows on {sheets} sheet{} of {} × {} mm, {} mm apart", s(sheets), plain(sheet[0]), plain(sheet[1]), plain(sheet[2]))
        }
    };
    // The layout sheets written, each with its parts, a part laid more than once counted.
    let sheets: Vec<String> = (0..design.sheets.len())
        .filter(|&k| layout.placed.iter().any(|p| p.on == Some(k)))
        .map(|k| {
            let mut held: Vec<(usize, usize)> = Vec::new();
            for p in layout.placed.iter().filter(|p| p.on == Some(k) && p.part != design.sheets[k].part) {
                match held.iter_mut().find(|(i, _)| *i == p.part) {
                    Some((_, n)) => *n += 1,
                    None => held.push((p.part, 1)),
                }
            }
            let held: Vec<String> = held.iter().map(|&(i, n)| if n == 1 { design.parts[i].name.clone() } else { format!("{} ×{n}", design.parts[i].name) }).collect();
            format!("  {}: {}", design.parts[design.sheets[k].part].name, held.join(", "))
        })
        .collect();
    if sheets.is_empty() {
        lines.push(format!("Parts: {} ({})", names(&|_| true).join(", "), placed(layout.placed.len())));
    } else {
        let n = sheets.len();
        let laid = if sheet.is_none() { "where the design lays them".to_string() } else { format!("side by side from the origin, {} mm apart", plain(SHEET_GAP)) };
        lines.push(format!("Parts: {} (on {n} layout sheet{} from OmiLaser's Layout, {laid}, and not also where they were made)", names(&on_sheet).join(", "), s(n)));
        lines.extend(sheets);
        if !others.is_empty() {
            let to_the_right = if sheet.is_some() { ", to the right of the layout sheets" } else { "" };
            lines.push(format!("  On no layout sheet: {} ({}{to_the_right})", names(&|p: &Placed| !on_sheet(p)).join(", "), placed(others.len())));
        }
    }
    lines.extend(layout.notes.iter().map(|n| format!("  {n}")));
    lines.push(format!("Laser profile: {}", profile.describe()));
    if svg {
        let c = |r: Role| format!("{} ({})", profile.layer(r).colour(), profile.layer(r).name());
        let artwork: Vec<String> = plan.artwork_layers().iter().map(|l| format!("{} ({})", l.layer.colour(), l.layer.name())).collect();
        let artwork = if artwork.is_empty() { String::new() } else { format!(", the jig's artwork {}", artwork.join(" and ")) };
        lines.push(format!("Colours: cut {}, score {}, engrave {} filled{artwork}; notes left out", c(Role::Cut), c(Role::Score), c(Role::Engrave)));
    } else {
        lines.push("Layers, in the order they run:".into());
        for l in plan.distinct() {
            lines.push(format!("  {}", plan::describe(l)));
        }
    }
    if !warnings.is_empty() {
        lines.push("Warnings:".into());
        lines.extend(warnings.iter().map(|w| format!("  - {w}")));
    }
    lines.join("\n")
}

/// Writes the design's laser parts in the format of `slot` (`lbrn2` or `svg`) with the options
/// its form gave, and returns the file's bytes.
pub fn export<H: Host + ?Sized>(h: &mut H, slot: &str, options: &Value) -> Result<Vec<u8>, Failure> {
    let slots = slots();
    let Some(s) = slots.iter().find(|s| s.entry.name == slot) else {
        return Err(Failure::Input("format", format!("OmiLaser Export has no slot `{slot}`: it writes lbrn2 and svg")));
    };
    let params = Params::check(&s.entry, options)?;
    let svg = slot == "svg";
    h.progress(0.0, "Reading the laser profile");
    let (profile, mut warnings) = profile::parse(&h.run("parameters.list", json!({"filter": "user"}))?);
    h.progress(0.05, "Finding the laser parts");
    let mut design = read::read(h)?;
    warnings.append(&mut design.warnings);
    if design.parts.is_empty() {
        return Err(Failure::Unsupported(NO_PARTS.into()));
    }
    let by_design = params.choice("placement") == "design";
    let sheet = [params.num("sheet_width"), params.num("sheet_height"), params.num("gap")];
    let mut lay = layout::lay_out(&design, by_design, sheet[0], sheet[1], sheet[2]);
    warnings.append(&mut lay.warnings);
    if lay.placed.is_empty() {
        return Err(Failure::Unsupported(
            "none of the design's laser parts lies flat and face up. Lay them flat, or export them in rows on the sheet".into(),
        ));
    }
    let notes = !svg && params.flag("notes");
    let mut parts: Vec<usize> = lay.placed.iter().map(|p| p.part).collect();
    parts.dedup();
    let plan = Plan::new(&profile, &design, &parts, notes, notes && !by_design, &mut warnings);
    let drawn = draw(&design, &lay, &plan, &profile, svg, &mut warnings);
    if svg && profile.kerf_in == KerfIn::Layer {
        warnings.push("The design makes up the kerf on the LightBurn layer (laser_kerf_in is layer), which an SVG can't carry: the outlines are as drawn. Set the kerf offset in your laser software, or make up the kerf in the geometry".into());
    }
    if !svg && profile.found == 0 {
        warnings.push("The design has no laser profile (OmiLaser's laser_* parameters): the layers take LightBurn's own speed and power. Run OmiLaser's Laser profile, or set them in LightBurn".into());
    }
    if lbrn2::all_items(&drawn).iter().all(|i| i.role == Role::Note) {
        return Err(Failure::Unsupported("the design's laser parts hold nothing to cut, score or engrave".into()));
    }
    // A warning once, however many placements it came from.
    let mut seen = Vec::new();
    warnings.retain(|w| {
        let new = !seen.contains(w);
        if new {
            seen.push(w.clone());
        }
        new
    });
    // A log line is a host call: the first MOST_LOGS, then how many more the notes hold.
    for w in warnings.iter().take(MOST_LOGS) {
        h.log(Level::Warn, w);
    }
    if warnings.len() > MOST_LOGS {
        h.log(Level::Warn, &format!("{} more warnings: the file's notes list them all", warnings.len() - MOST_LOGS));
    }
    let notes_text = summary(&design, &lay, &plan, &profile, svg, (!by_design).then_some(sheet), &warnings);
    h.progress(0.9, "Writing the file");
    let text = if svg {
        svg::write(&design.name, &drawn, &profile, &notes_text)
    } else {
        let sheet_layer = (notes && !by_design).then(|| plan.notes_layer().map(|l| l.layer)).flatten();
        lbrn2::write(&plan.distinct(), &drawn, &lay.sheets, sheet_layer, &notes_text, !warnings.is_empty())
    };
    h.progress(1.0, "Done");
    Ok(text.into_bytes())
}
