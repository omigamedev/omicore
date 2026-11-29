//! The `box` entry (plan R3.4, omicore#48): boxes of flat panels with finger, tab-and-slot or T-slot
//! joints, their fingers and slots grown for the kerf, open or with a closed, lift-off, sliding or
//! living-hinge lid, mounting holes on the grid in the floor. Each panel is a laser part, laid flat
//! for cutting and placed again where it goes in the assembled box.

use super::{form, label_fields, note, readme, round, round2, row, sheet_field, short, Ctx};
use omicore::grid::{grid_field, Grid};
use omicore::hardware::{Clearance, Size};
use omicore::laser::boxes::{self as bx, Lid, Screws, Spec, Style};
use omicore::laser::font::{self, Align};
use omicore::laser::{self as lz, Drawing};
use omicore::model::{Place, Run};
use omicore::schema::{above, choice, num, opt, Entry, Opt, Params, When, FAR};
use omicore::{Failure, Host};
use serde_json::{json, Value};

const STYLES: [Opt; 3] = [
    opt("finger", "Finger joints").image("pictures/box-finger.png").tip("Fingers at every joint, the floor flush with the walls: press together and glue"),
    opt("tab", "Tab and slot").image("pictures/box-tab.png").tip("The floor's tabs go through slots in the walls, the floor a sheet off the bottom so the box stands on its walls; fingers at the corners"),
    opt("tslot", "T-slot, screwed").image("pictures/box-tslot.png").tip("Screws through the floor into T-slots in the walls' edges, each holding a captive nut: a box that comes apart. The floor stands a sheet out round the walls"),
];

const LIDS: [Opt; 5] = [
    opt("open", "No lid").image("pictures/lid-open.png").tip("An open box: a tray"),
    opt("closed", "Closed top").image("pictures/lid-closed.png").tip("A top joined like the floor: a closed box"),
    opt("lift", "Lift-off lid").image("pictures/lid-lift.png").tip("A plate on the walls, and a smaller one glued under it that locates it inside them"),
    opt("slide", "Sliding lid").image("pictures/lid-slide.png").tip("A plate that slides in from the front, over a lowered front wall, in slots near the top of the side walls"),
    opt("hinge", "Living-hinge lid").image("pictures/lid-hinge.png").tip("The back wall carried on over rows of slits that bend, into the lid: sheet of 3 mm or less"),
];

const SCREWS: [Opt; 4] = [
    opt("m3", "M3").tip("M3 socket or button heads and ISO 4032 nuts: the T-slot is 5.7 × 2.7 for the nut"),
    opt("m2", "M2").tip("M2 screws and nuts, for small boxes in thin sheet"),
    opt("m2.5", "M2.5").tip("M2.5 screws and nuts"),
    opt("m4", "M4").tip("M4 screws and nuts, for large boxes in 4 to 6 mm sheet"),
];

const MOUNT_HOLES: [Opt; 4] = [
    opt("m3", "M3 clearance (3.4)").tip("Bolt the box down to a grid plate or a printed mount with M3"),
    opt("m2", "M2 clearance (2.4)").tip("M2 bolts"),
    opt("m4", "M4 clearance (4.5)").tip("M4 bolts"),
    opt("pins", "Printed grid pins").tip("The grid's hole and the printer profile's snug fit, for printed pins"),
];

const LAYOUTS: [Opt; 3] = [
    opt("both", "Laid flat and assembled").tip("Every panel laid flat in front of the box, ready to cut, and placed again where it goes in the box"),
    opt("flat", "Laid flat only").tip("Only the panels flat, as they are cut"),
    opt("assembled", "Assembled only").tip("Only the box put together"),
];

pub fn entry() -> Entry {
    let mut fields = vec![
        choice("style", "Joints", "finger", &STYLES).help("How the panels join: fingers, tabs through slots, or T-slots with captive nuts and screws").section("Box").link(readme::BOXES),
        above("length", "Inside length (mm)", 80.0, 0.0, FAR).help("The box's inside along X, in mm: what it holds. The panels add a sheet each side"),
        above("width", "Inside width (mm)", 50.0, 0.0, FAR).help("The box's inside along Y, in mm"),
        above("height", "Inside height (mm)", 30.0, 0.0, FAR).help("The box's inside along Z, in mm, from the floor to the lid"),
        choice("lid", "Lid", "open", &LIDS).help("What closes the box: nothing, a top joined like the floor, a lift-off lid, a sliding lid, or a living hinge from the back wall").link(readme::LIDS),
        num("finger", "Finger width (× sheet)", 2.0, 1.0, 5.0).help("How wide each finger is, in sheet thicknesses: 2 is usual. A joint takes an odd number of fingers, as many as fit").section("Joints").link(readme::BOXES),
        num("play", "Play (mm)", 0.05, 0.0, 0.3).help("How much narrower each finger or tab is than its notch or slot, in mm, half of it each side, on top of the kerf: 0 presses together, 0.05 goes by hand, 0.1 is loose. The fit ladder's tab that goes into its notch by hand reads yours"),
        choice("screw", "T-slot screws", "m3", &SCREWS).help("The screws and nuts that hold a T-slot box together: each nut is captive in a T-slot sized from the nut trap rules").when(When::Is("style", "tslot")).link(readme::FITS),
        num("screw_length", "Screw length (mm)", 12.0, 6.0, 40.0).help("The screws' length under the head, in mm: it must pass the floor and reach a sheet and the nut into the wall. M3 × 12 suits 3 mm sheet").when(When::Is("style", "tslot")),
        num("spacing", "Screws at most (mm apart)", 60.0, 20.0, 300.0).help("How far apart the screws along an edge are at most, in mm: an edge takes one, or more to keep within this").when(When::Is("style", "tslot")),
        grid_field().help("Holes through the floor on the building-block grid, to bolt the box to a grid plate or a printed mount: the Omi grid follows the scale, the toy grid is 8 mm").section("Mounting holes").link(readme::FITS),
        choice("mount_holes", "Mounting holes", "m3", &MOUNT_HOLES).help("What goes through the floor's grid holes: bolts, or printed pins").when(When::NoneOf("grid", &["none"])),
        choice("layout", "Show", "both", &LAYOUTS).help("The panels laid flat for cutting, the box assembled, or both: the flat panels are the same parts as the box's").section("Layout"),
    ];
    let mut labels = label_fields();
    // A box's label is each panel's own name: the choice keeps its name and none.
    labels[0] = labels[0].clone().help("What is scored on each panel, on its inside face: its own name (FRONT, LEFT…), your text, or nothing");
    fields.extend(labels);
    fields.push(sheet_field());
    form("box", "Box: finger joints, tab and slot or T-slot", "Box", false, fields)
}

fn size_of(key: &str) -> Size {
    match key {
        "m2" => Size::M2,
        "m2.5" => Size::M2_5,
        "m4" => Size::M4,
        _ => Size::M3,
    }
}

pub fn build(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let ctx = Ctx::read(host)?;
    let sheet = ctx.sheet(p);
    let t = sheet.t;
    let style = match p.choice("style") {
        "tab" => Style::Tab,
        "tslot" => Style::TSlot,
        _ => Style::Finger,
    };
    let lid = match p.choice("lid") {
        "closed" => Lid::Closed,
        "lift" => Lid::Lift,
        "slide" => Lid::Slide,
        "hinge" => Lid::Hinge,
        _ => Lid::Open,
    };
    let inside = [p.num("length"), p.num("width"), p.num("height")];
    // Mounting holes on the grid, inside the walls with a sheet and a hole's room to spare.
    let mut mount = Vec::new();
    let mut mount_reply = Value::Null;
    if let Some(g) = Grid::of(p.choice("grid"), ctx.settings.scale) {
        let d = match p.choice("mount_holes") {
            "m2" => Size::M2.clearance(Clearance::Medium),
            "m4" => Size::M4.clearance(Clearance::Medium),
            "pins" => g.hole + ctx.settings.printer.fit_snug,
            _ => Size::M3.clearance(Clearance::Medium),
        };
        let margin = d / 2.0 + 1.0;
        for h in g.holes([inside[0], inside[1]], margin) {
            mount.push((h, d));
        }
        mount_reply = json!({"grid": g.describe(p.choice("grid"), 0.0), "count": mount.len(), "diameter_mm": round2(d)});
    }
    let spec = Spec {
        inside,
        t,
        finger: p.num("finger") * t,
        play: p.num("play"),
        style,
        lid,
        screws: Screws { size: size_of(p.choice("screw")), length: p.num("screw_length"), spacing: p.num("spacing") },
        mount,
    };
    let plan = bx::plan(&spec).map_err(|(field, why)| Failure::Input(field, why))?;
    // Each panel's label: its own name, the form's text, or none.
    let label_for = |title: &str| -> Result<Option<String>, Failure> {
        match p.choice("label") {
            "none" => Ok(None),
            "text" => {
                let text = p.text("label_text").trim().to_uppercase();
                let missing = font::missing(&text);
                if !missing.is_empty() {
                    return Err(Failure::Input("label_text", format!("has {} the label's font can't draw", missing.iter().map(|c| format!("`{c}`")).collect::<Vec<_>>().join(", "))));
                }
                Ok((!text.is_empty()).then(|| format!("{text} {title}")))
            }
            _ => Ok(Some(title.to_owned())),
        }
    };
    let name = format!("Box {} x {} x {}", short(inside[0]), short(inside[1]), short(inside[2]));
    let stems: Vec<String> = plan.panels.iter().map(|q| format!("{name} {}", q.key)).collect();
    let mut drawings = Vec::new();
    // The panels whose label has no room: none clear of their holes, a hinge's back none below its
    // bend, or too narrow for the text.
    let mut unlabelled = Vec::new();
    for q in &plan.panels {
        let mut d = Drawing::cutting(q.cut.clone());
        d.lines = q.lines.clone();
        if let Some(text) = label_for(q.title)? {
            match q.label.map(|(at, h)| (at, h.min(p.num("label_size")))) {
                Some((at, h)) if font::width(&text, h) < q.size[0] - 4.0 * t => d.score_text(&text, at, h, Align::Centre),
                _ => unlabelled.push(q.key),
            }
        }
        drawings.push(d);
    }
    let layout = p.choice("layout");
    let (flat, assembled) = (layout != "assembled", layout != "flat");
    let mut run = Run::start_in_design(host, &stems, "XY")?.previewing(ctx.preview);
    lz::make_rule(&mut run, &sheet, ctx.profile.material_row().name)?;
    // Laid flat in front of the box: the floor and the lids in a row, the walls in a row before it.
    let gap = 10.0;
    let front_of = -plan.outside[1] / 2.0 - 20.0;
    let lying: Vec<usize> = (0..plan.panels.len()).filter(|&k| matches!(plan.panels[k].key, "floor" | "top" | "lid" | "lip")).collect();
    let standing: Vec<usize> = (0..plan.panels.len()).filter(|k| !lying.contains(k)).collect();
    let first_h = lying.iter().map(|&k| plan.panels[k].size[1]).fold(0.0, f64::max);
    let second_h = standing.iter().map(|&k| plan.panels[k].size[1]).fold(0.0, f64::max);
    let mut spots = vec![[0.0; 2]; plan.panels.len()];
    for (k, at) in lying.iter().zip(row(&lying.iter().map(|&k| plan.panels[k].size).collect::<Vec<_>>(), gap, front_of - first_h)) {
        spots[*k] = at;
    }
    for (k, at) in standing.iter().zip(row(&standing.iter().map(|&k| plan.panels[k].size).collect::<Vec<_>>(), gap, front_of - first_h - gap - second_h)) {
        spots[*k] = at;
    }
    let mut parts = Vec::new();
    for (k, (q, d)) in plan.panels.iter().zip(&drawings).enumerate() {
        let (part, pname) = run.part(&format!("{name} {}", q.key))?;
        lz::build(&mut run, &pname, d, &sheet, "finger")?;
        let flat_place = Place::shift([round(spots[k][0]), round(spots[k][1]), 0.0]);
        match (flat, assembled) {
            (true, true) => {
                run.place(part, flat_place);
                run.again(part, q.place)?;
            }
            (true, false) => run.place(part, flat_place),
            _ => run.place(part, q.place),
        }
        parts.push(pname);
    }
    let mut out = json!({
        "box": name,
        "panels": parts,
        "style": p.choice("style"),
        "lid": p.choice("lid"),
        "inside_mm": inside.map(round2),
        "outside_mm": plan.outside.map(round2),
        "sheet_mm": round2(t),
        "finger_mm": round2(spec.finger),
        "play_mm": spec.play,
        "steps": plan.notes,
        "laser": ctx.describe(&sheet),
    });
    if !mount_reply.is_null() {
        out["mounting_holes"] = mount_reply;
    }
    if plan.screws > 0 {
        let s = spec.screws;
        out["hardware"] = json!([format!("{} × {} × {} screws (ISO 4762 or ISO 7380)", plan.screws, s.size.name(), short(s.length)), format!("{} × {} nuts (ISO 4032)", plan.screws, s.size.name())]);
    }
    if lid == Lid::Hinge {
        note(&mut out, "notes", ["a living hinge wants a sheet that bends: birch plywood or MDF of 3 mm or less, never acrylic".to_string()]);
    }
    if !unlabelled.is_empty() {
        note(&mut out, "notes", [format!("no room for a label on the {}: left out", unlabelled.join(", "))]);
    }
    note(&mut out, "warnings", ctx.printer_warnings.iter().cloned());
    run.finish(&mut out)?;
    Ok(out)
}
