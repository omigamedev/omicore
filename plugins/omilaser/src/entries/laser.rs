//! The `laser` entry (plan R3.4, omicore#46): the laser profile every Omi plugin and OmiLaser Export
//! read, stored in the design as its `laser_*` parameters, and the test pieces that tune it.
//!
//! Its form opens filled with the design's profile: SolidCraft asks the plugin's dialog hook
//! ([`hook`]) for each field's default as the form opens. A number that follows the material table
//! (the sheet, the kerf, each power and speed) shows as 0 and goes on following it when the
//! material or the laser changes; one you set stays as you set it.

use super::{form, note, readme, round, Ctx};
use crate::pieces::{self, Which};
use omicore::laser::profile::{self as lp, KerfIn, Machine, Material, Profile, Setting, BLOCKED, DIODE_WARNING, MATERIALS};
use omicore::schema::{choice, int, num, opt, Entry, Field, Opt, Params, When};
use omicore::{Failure, Host};
use serde_json::{json, Map, Value};

const MODES: [Opt; 2] = [
    opt("profile", "Save the profile").tip("Writes these numbers into the design as its laser_* parameters, which every laser part and OmiLaser Export read"),
    opt("pieces", "Make test pieces").tip("Lays out the test pieces, drawn with the design's profile: cut them, read them, and save what you read here"),
];

const MACHINES: [Opt; 3] = [
    opt("diode", "Diode, blue 450 nm").tip("A 5 to 40 W blue diode module (xTool, Sculpfun, Atomstack, Ortur, Creality Falcon): the material table's machine"),
    opt("co2", "CO2 tube").tip("A CO2 laser: its kerf starts at 0.2 mm; the material table's settings are a diode's, so run the engraving grid"),
    opt("fiber", "Fibre").tip("A fibre laser marks metal and some plastics; it is not for cutting these sheets, and the table's settings are a diode's"),
];

const KERF_IN: [Opt; 2] = [
    opt("geometry", "In the parts' outlines").tip("Every outline drawn half a kerf out and every hole half a kerf in, so parts fit straight off any laser program; LightBurn's kerf offset stays 0"),
    opt("layer", "On LightBurn's layer").tip("Outlines drawn as they should come out; OmiLaser Export sets LightBurn's kerf offset on the cut layer instead. Never both"),
];

/// LightBurn's layers, with their colours: C00 to C29 and the tool layers, which are never cut.
const LAYERS: [Opt; 32] = [
    opt("C00", "C00 black").tip("#000000"),
    opt("C01", "C01 blue").tip("#0000FF"),
    opt("C02", "C02 red").tip("#FF0000"),
    opt("C03", "C03 green").tip("#00E000"),
    opt("C04", "C04 yellow").tip("#D0D000"),
    opt("C05", "C05 orange").tip("#FF8000"),
    opt("C06", "C06 cyan").tip("#00E0E0"),
    opt("C07", "C07 magenta").tip("#FF00FF"),
    opt("C08", "C08 grey").tip("#B4B4B4"),
    opt("C09", "C09 dark blue").tip("#0000A0"),
    opt("C10", "C10 dark red").tip("#A00000"),
    opt("C11", "C11 dark green").tip("#00A000"),
    opt("C12", "C12 olive").tip("#A0A000"),
    opt("C13", "C13 brown").tip("#C08000"),
    opt("C14", "C14 sky blue").tip("#00A0FF"),
    opt("C15", "C15 purple").tip("#A000A0"),
    opt("C16", "C16 dark grey").tip("#808080"),
    opt("C17", "C17").tip("#7D87B9"),
    opt("C18", "C18").tip("#BB7784"),
    opt("C19", "C19").tip("#4A6FE3"),
    opt("C20", "C20").tip("#D33F6A"),
    opt("C21", "C21").tip("#8CD78C"),
    opt("C22", "C22").tip("#F0B98D"),
    opt("C23", "C23").tip("#F6C4E1"),
    opt("C24", "C24").tip("#FA9ED4"),
    opt("C25", "C25").tip("#500A78"),
    opt("C26", "C26").tip("#B45A00"),
    opt("C27", "C27").tip("#004754"),
    opt("C28", "C28").tip("#86FA88"),
    opt("C29", "C29").tip("#FFDB66"),
    opt("T1", "T1 tool layer, not cut").tip("#F36926: shown and framed, never sent to the laser"),
    opt("T2", "T2 tool layer, not cut").tip("#0C96D9: shown and framed, never sent to the laser"),
];

/// The test pieces, each drawn.
const PIECES: [Opt; 6] = [
    opt("all", "All of them").image("pictures/piece-all.png").tip("Every test piece, in rows that fit a 400 mm bed: one job to cut on the sheet you will use"),
    opt("kerf", "Kerf comb").image("pictures/piece-kerf.png").tip("Ten strips in a frame, cut as drawn: push them to the left and read the vernier; the kerf is the reading over ten"),
    opt("fits", "Fit ladder").image("pictures/piece-fits.png").tip("Slots 0.20 mm narrower to 0.20 wider than the sheet, and tabs 0 to 0.30 narrower than a finger, in finer steps in sheet under 1 mm: what your sheet slides into, and the play joints want"),
    opt("holes", "Hole gauge").image("pictures/piece-holes.png").tip("Holes for 2, 3 and 4 mm pins in 0.05 steps, M3 clearance holes, and seats for 6 to 13 mm bearings"),
    opt("joint", "Finger-joint pair").image("pictures/piece-joint.png").tip("Two plates whose fingers join at the profile's kerf and the play you give: they should press together by hand"),
    opt("engrave", "Engraving grid").image("pictures/piece-engrave.png").tip("Squares engraved at 20 to 100 % power and half to twice the profile's speed: pick the one that looks right"),
];

fn material_options() -> Vec<Opt> {
    MATERIALS.iter().map(|m| opt(m.key, m.name).tip(m.note)).collect()
}

pub fn entry() -> Entry {
    // The profile's fields show for the default mode, so a script that leaves `mode` out keeps
    // them: none of the other modes.
    let profile = || When::NoneOf("mode", &["pieces"]);
    let pieces = || When::Is("mode", "pieces");
    let mut fields = vec![choice("mode", "Mode", "profile", &MODES)
        .help("Save the laser profile into the design, or make the test pieces that tune it. The form opens with the design's profile")
        .link(readme::PROFILE)];
    let materials = material_options();
    let setting = |key: &'static str, title: &'static str, max: f64, help: &'static str| num(key, title, 0.0, 0.0, max).help(help);
    let profile_fields: Vec<Field> = vec![
        choice("machine", "Laser", "diode", &MACHINES).help("The kind of laser. The defaults are a blue diode's; a CO2 laser's kerf starts at 0.2 mm").section("Laser"),
        num("watts", "Optical power (W)", 10.0, lp::WATTS[0], lp::WATTS[1])
            .help("The laser's optical (output) power in W, not what it draws: 5 to 40 for a diode module. The material table is xTool's at 10 W; cutting speeds scale with the power, engraving powers against it"),
        choice("material", "Material", "plywood", &materials).help("The sheet the parts are cut from: it sets the usual thickness and the power and speed of each role. Never PVC, vinyl, ABS, polycarbonate (Lexan) or the other blocked sheets").section("Sheet").link(readme::MATERIALS),
        num("sheet", "Thickness (mm, 0 = the material's usual)", 0.0, 0.0, lp::SHEET[1])
            .help("The sheet's thickness, in mm, from 0.05: measure it with calipers, since 3 mm plywood is 2.8 to 3.2. Every joint is drawn for it. 0 takes the material's usual: 3 for plywood, MDF, acrylic, felt and cork"),
        num("kerf", "Kerf (mm, 0 = the laser's usual)", 0.0, 0.0, lp::KERF[1])
            .help("The width the beam burns away, in mm, from 0.01: the kerf comb measures it. 0 takes the laser's usual: 0.10 on a diode, 0.20 on a CO2 laser. Half of it is made up on each side of every cut")
            .link(readme::KERF),
        choice("kerf_in", "Kerf made up", "geometry", &KERF_IN).help("Where the kerf is made up: in the parts' outlines, which suits every laser program, or by LightBurn's kerf offset on the cut layer. Never both").link(readme::KERF),
        setting("cut_power", "Cutting power (%, 0 = the table's)", lp::POWER[1], "The cutting layer's power, in %, from 1. 0 takes the material table's for your laser's power")
            .section("Power and speed")
            .link(readme::SETTINGS),
        setting("cut_speed", "Cutting speed (mm/s, 0 = the table's)", lp::SPEED[1], "How fast the head moves while cutting, in mm/s, from 0.1 (LightBurn's own unit in its files; × 60 for mm/min). 3 mm/s for 3 mm plywood at 10 W"),
        int("cut_passes", "Cutting passes (0 = the table's)", 0, 0, lp::PASSES[1] as u32).help("How many times each cut is run: two at 10 W in 3 mm plywood. More, faster passes char less and keep the kerf narrower"),
        setting("score_power", "Scoring power (%, 0 = the table's)", lp::POWER[1], "The power of the lines marked but not cut (labels, scales), in %, from 1"),
        setting("score_speed", "Scoring speed (mm/s, 0 = the table's)", lp::SPEED[1], "How fast score lines are run, in mm/s, from 0.1"),
        setting("engrave_power", "Engraving power (%, 0 = the table's)", lp::POWER[1], "The power of the regions filled, in %, from 1: the engraving grid finds the one that looks right"),
        setting("engrave_speed", "Engraving speed (mm/s, 0 = the table's)", lp::SPEED[1], "How fast the head sweeps while filling, in mm/s, from 0.1"),
        num("interval", "Engraving line interval (mm, 0 = 0.1)", 0.0, 0.0, lp::INTERVAL[1]).help("How far apart a fill's lines are, in mm, from 0.01: 0.1 suits a diode's spot. 0 takes 0.1"),
        choice("layer_cut", "Cut layer", "C02", &LAYERS).help("The LightBurn layer OmiLaser Export puts cuts on: C02 red by default, as the plan and K40 Whisperer read red").section("LightBurn layers").link(readme::LAYERS),
        choice("layer_score", "Score layer", "C01", &LAYERS).help("The LightBurn layer score lines go on: C01 blue by default (K40 Whisperer's vector engrave)"),
        choice("layer_engrave", "Engrave layer", "C00", &LAYERS).help("The LightBurn layer filled regions go on: C00 black by default (K40 Whisperer's raster)"),
        choice("layer_note", "Note layer", "T1", &LAYERS).help("The LightBurn layer guides go on, never cut: the T1 tool layer by default"),
    ];
    fields.extend(profile_fields.into_iter().map(|f| f.when(profile())));
    fields.push(choice("piece", "Test pieces", "all", &PIECES).help("Which test pieces to lay out, drawn with the design's profile: cut them on the sheet you will use").section("Test pieces").link(readme::PIECES).when(pieces()));
    fields.push(
        num("play", "Finger-joint pair's play (mm)", 0.05, 0.0, 0.3)
            .help("How much narrower each of the finger-joint pair's fingers is than its notch, in mm, as a box's play: 0 for a press fit, 0.05 by hand, 0.1 loose. The fit ladder's tabs tell yours")
            .when(pieces().and(When::NoneOf("piece", &["kerf", "fits", "holes", "engrave"]))),
    );
    form("laser", "Laser profile and test pieces", "Laser", true, fields)
}

/// Builds what the form asks: the profile written into the design, or the test pieces.
pub fn build(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    match p.choice("mode") {
        "pieces" => test_pieces(host, p),
        _ => save(host, p),
    }
}

/// Whether two settings are one, but for rounding.
fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * b.abs().max(1.0)
}

/// The profile the form asks for, from the design's `current` one: each input given replaces its
/// value (0 the table's), and one left out keeps it, but a value that followed the table goes on
/// following it for the new material and power.
fn wanted(p: &Params, current: &Profile) -> Profile {
    let row = |key: &str| lp::material(key).unwrap_or(&MATERIALS[0]);
    let machine = if p.given("machine") { Machine::from_key(p.choice("machine")).unwrap_or(Machine::Diode) } else { current.machine };
    let watts = if p.given("watts") { p.num("watts") } else { current.watts };
    let material: &Material = if p.given("material") { row(p.choice("material")) } else { row(&current.material) };
    let was = row(&current.material);
    let (table_was, table_now) = (was.at(current.watts), material.at(watts));
    // A number given: itself, or the rule's for 0; left out: the rule's if it followed it, else as it was.
    let derived = |key: &str, now: f64, rule_was: f64, rule: f64| {
        if p.given(key) {
            Some(p.num(key)).filter(|v| *v > 0.0).unwrap_or(rule)
        } else if same(now, rule_was) {
            rule
        } else {
            now
        }
    };
    let mut out = Profile::for_material(material, machine, watts);
    out.sheet = derived("sheet", current.sheet, was.sheet, material.sheet);
    out.kerf = derived("kerf", current.kerf, current.machine.kerf(), machine.kerf());
    out.kerf_in = if p.given("kerf_in") { KerfIn::from_key(p.choice("kerf_in")).unwrap_or(KerfIn::Geometry) } else { current.kerf_in };
    let roles: [(&Setting, &mut Setting, usize, [&str; 3]); 3] = [
        (&current.cut, &mut out.cut, 0, ["cut_power", "cut_speed", "cut_passes"]),
        (&current.score, &mut out.score, 1, ["score_power", "score_speed", ""]),
        (&current.engrave, &mut out.engrave, 2, ["engrave_power", "engrave_speed", ""]),
    ];
    for (now, set, k, [power, speed, passes]) in roles {
        set.power = derived(power, now.power, table_was[k].power, table_now[k].power);
        set.speed = derived(speed, now.speed, table_was[k].speed, table_now[k].speed);
        if !passes.is_empty() {
            set.passes = derived(passes, f64::from(now.passes), f64::from(table_was[k].passes), f64::from(table_now[k].passes)).round() as u32;
        } else {
            set.passes = now.passes;
        }
    }
    out.interval = derived("interval", current.interval, 0.1, 0.1);
    for (i, key) in ["layer_cut", "layer_score", "layer_engrave", "layer_note"].iter().enumerate() {
        out.layers[i] = if p.given(key) { p.choice(key).to_owned() } else { current.layers[i].clone() };
    }
    out.found = current.found.clone();
    out
}

/// The profile's numbers the form gives, each with the range the profile is read in.
const NUMBERS: [(&str, [f64; 2]); 9] = [
    ("sheet", lp::SHEET),
    ("kerf", lp::KERF),
    ("cut_power", lp::POWER),
    ("cut_speed", lp::SPEED),
    ("score_power", lp::POWER),
    ("score_speed", lp::SPEED),
    ("engrave_power", lp::POWER),
    ("engrave_speed", lp::SPEED),
    ("interval", lp::INTERVAL),
];

fn save(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    // A number is 0, for the table's, or one the profile is read with: one under the reader's floor
    // is refused here, naming its field, where saved it would have every laser part refuse the
    // design's profile until it was saved again.
    for (key, [lo, hi]) in NUMBERS {
        let v = p.num(key);
        if p.given(key) && v != 0.0 && !(lo - 1e-12..=hi + 1e-12).contains(&v) {
            return Err(Failure::Input(key, format!("is {v}; it must be 0, which takes the usual, or from {lo} to {hi}")));
        }
    }
    let listed = host.run("parameters.list", json!({"filter": "user"}))?;
    let (current, bad) = lp::parse(&listed);
    let new = wanted(p, &current);
    lp::write(host, &new, &current, false)?;
    let (mut added, mut changed) = (Vec::new(), Vec::new());
    for (name, ..) in lp::parameters(&new) {
        if current.found.iter().any(|f| f == name) {
            changed.push(json!(name));
        } else {
            added.push(json!(name));
        }
    }
    let m = new.material_row();
    let mut out = json!({
        "profile": new.describe(),
        "table": {"row": m.source, "at_watts": new.watts, "note": m.note},
        "parameters": {"added": added, "changed": changed},
        "outlines_grow_mm": round(new.half_kerf()),
        "never_on_a_laser": BLOCKED.iter().map(|(names, _)| names[0]).collect::<Vec<_>>(),
    });
    if !bad.is_empty() {
        out["repaired"] = json!(bad.iter().map(|(name, why)| json!({"parameter": name, "was": why})).collect::<Vec<_>>());
    }
    let mut notes = vec![m.note.to_string()];
    match new.machine {
        Machine::Diode => notes.push(DIODE_WARNING.into()),
        _ => notes.push("the material table's settings are a blue diode's: run the engraving grid and the kerf comb on this laser".into()),
    }
    note(&mut out, "notes", notes);
    Ok(out)
}

fn test_pieces(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let which = match p.choice("piece") {
        "kerf" => Which::only(pieces::Test::Kerf),
        "fits" => Which::only(pieces::Test::Fits),
        "holes" => Which::only(pieces::Test::Holes),
        "joint" => Which::only(pieces::Test::Joint),
        "engrave" => Which::only(pieces::Test::Engrave),
        _ => Which::all(),
    };
    let ctx = Ctx::read(host)?;
    let mut out = pieces::build(host, &ctx, &which, p.num("play"))?;
    note(&mut out, "warnings", ctx.printer_warnings.clone());
    Ok(out)
}

/// The dialog hook: each profile field's default is the design's value, a number that follows the
/// material table shown as 0, so the form opens with the profile the design holds (a 10 W diode
/// and birch plywood where it holds none). Hints say what the table gives for the form's material
/// and power as they stand. A design that can't be read leaves the form as declared.
pub fn hook(host: &mut dyn Host, values: &Value) -> Value {
    let Ok(listed) = host.run("parameters.list", json!({"filter": "user"})) else { return json!({}) };
    let (pr, bad) = lp::parse(&listed);
    let row = pr.material_row();
    let table = row.at(pr.watts);
    let mut out = Map::new();
    let mut put = |key: &str, v: Value| {
        out.insert(key.into(), json!({"default": v}));
    };
    put("machine", json!(pr.machine.key()));
    put("watts", json!(round(pr.watts)));
    put("material", json!(row.key));
    put("sheet", json!(if same(pr.sheet, row.sheet) { 0.0 } else { round(pr.sheet) }));
    put("kerf", json!(if same(pr.kerf, pr.machine.kerf()) { 0.0 } else { round(pr.kerf) }));
    put("kerf_in", json!(pr.kerf_in.key()));
    for (s, k, [power, speed, passes]) in [(&pr.cut, 0, ["cut_power", "cut_speed", "cut_passes"]), (&pr.score, 1, ["score_power", "score_speed", ""]), (&pr.engrave, 2, ["engrave_power", "engrave_speed", ""])] {
        put(power, json!(if same(s.power, table[k].power) { 0.0 } else { s.power }));
        put(speed, json!(if same(s.speed, table[k].speed) { 0.0 } else { s.speed }));
        if !passes.is_empty() {
            put(passes, json!(if s.passes == table[k].passes { 0 } else { s.passes }));
        }
    }
    put("interval", json!(if same(pr.interval, 0.1) { 0.0 } else { pr.interval }));
    for (i, key) in ["layer_cut", "layer_score", "layer_engrave", "layer_note"].iter().enumerate() {
        put(key, json!(pr.layers[i]));
    }
    // What the table gives with the form's material and power as they stand.
    let form_row = values.get("material").and_then(Value::as_str).and_then(lp::material).unwrap_or(row);
    let form_watts = values.get("watts").and_then(Value::as_f64).filter(|w| *w > 0.0).unwrap_or(pr.watts);
    let [cut, score, engrave] = form_row.at(form_watts);
    let watts = round(form_watts);
    let mut hints: Vec<(&str, String)> = vec![
        ("sheet", format!("0 takes {}'s usual {} mm", form_row.name.to_lowercase(), form_row.sheet)),
        ("cut_speed", format!("0 takes {} mm/s at {} %, {} pass(es): {} at {watts} W", cut.speed, cut.power, cut.passes, form_row.source)),
        ("score_speed", format!("0 takes {} mm/s at {} %", score.speed, score.power)),
        ("engrave_speed", format!("0 takes {} mm/s at {} %", engrave.speed, engrave.power)),
    ];
    for (name, why) in &bad {
        let field = name.strip_prefix("laser_").unwrap_or(name);
        let field = match field {
            "layer_cut" | "layer_score" | "layer_engrave" | "layer_note" | "machine" | "watts" | "material" | "sheet" | "kerf" | "kerf_in" => field,
            f if f.starts_with("cut_") || f.starts_with("score_") || f.starts_with("engrave_") => f,
            _ => "mode",
        };
        hints.push((field, format!("The design's {name} {why}: the form shows the default")));
    }
    for (key, hint) in hints {
        let field = out.entry(key.to_owned()).or_insert_with(|| json!({}));
        let text = match field.get("hint").and_then(Value::as_str) {
            Some(before) => format!("{before}. {hint}"),
            None => hint,
        };
        field["hint"] = json!(text.chars().take(1000).collect::<String>());
    }
    Value::Object(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_profile_parameter_has_its_field() {
        let e = entry();
        for (name, ..) in lp::parameters(&Profile::default()) {
            let field = name.strip_prefix("laser_").unwrap();
            let field = match field {
                "engrave_interval" => "interval",
                "score_passes" | "engrave_passes" => continue,
                f => f,
            };
            assert!(e.field(field).is_some(), "{name}");
        }
        // The layer choices are LightBurn's every layer.
        assert!(LAYERS.iter().all(|o| omicore::laser::profile::is_layer(o.value)));
    }
}
