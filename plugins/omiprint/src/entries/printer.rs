//! The `printer` entry (plan 4.4): the printer profile every Omi plugin reads, stored in the design
//! as its `omi_scale` and `print_*` parameters, and the calibration test pieces that tune it.
//!
//! Its form opens filled with the design's profile: SolidCraft asks the plugin's dialog hook
//! ([`hook`]) for each field's default as the form opens, and the hook reads the design's
//! parameters. A script's omitted inputs take the same defaults, and the entry itself keeps any
//! value its inputs leave out, so changing one number changes only that one.

use super::{form, note, readme};
use crate::geom::round;
use crate::pieces::{self, Pieces};
use omicore::schema::{choice, flag, num, opt, Entry, Opt, Params, When};
use omicore::settings::{self, line_width, overhang_limit, side_gap, Printer, Scale, Settings};
use omicore::{Failure, Host};
use serde_json::{json, Map, Value};

const MODES: [Opt; 2] = [
    opt("profile", "Save the profile").tip("Writes these numbers into the design as its print_* parameters, which every Omi plugin reads"),
    opt("pieces", "Make test pieces").tip("Lays out the calibration pieces on the bed, drawn with the design's profile: print them, measure, and save what printed well"),
];

/// The materials a profile names, as its `print_material` holds them.
const MATERIALS: [Opt; 8] = [
    opt("PLA", "PLA").tip("Easy to print; softens at about 57 °C, so keep it away from motors and the drivetrain"),
    opt("PETG", "PETG").tip("Tough and easy: chassis, trays, brackets. Softens at about 70 °C"),
    opt("ABS", "ABS").tip("Stands heat better than PETG; needs an enclosure, as the P2S has"),
    opt("ASA", "ASA").tip("ABS that stands sunlight: parts used outdoors"),
    opt("PA", "PA (nylon)").tip("Tough and slippery: gears, arms, knuckles. Dry it before printing"),
    opt("PA-CF", "PA-CF (filled nylon)").tip("Stiff nylon filled with carbon or glass fibre; needs a hardened nozzle, as the P2S has"),
    opt("PC", "PC").tip("Stiff and heat resistant; prints hot, in an enclosure"),
    opt("TPU", "TPU 95A").tip("Flexible: tires, bumpers, seals. Holds no heat-set insert"),
];

pub fn entry() -> Entry {
    // The profile's fields show for the default mode, so a script that leaves `mode` out (which
    // SolidCraft reads as missing) keeps them: none of the other modes.
    let profile = || When::NoneOf("mode", &["pieces"]);
    let pieces = || When::Is("mode", "pieces");
    let mut fields = vec![
        choice("mode", "Mode", "profile", &MODES)
            .help("Save the printer profile into the design, or make the test pieces that tune it. The form opens with the design's profile")
            .link(readme::PROFILE),
    ];
    let profile_fields = vec![
        num("nozzle", "Nozzle (mm)", 0.4, 0.1, 2.0)
            .help("The nozzle's diameter, in mm. A Bambu Lab P2S comes with 0.4; 0.2 draws finer detail, 0.6 prints faster")
            .section("Printer"),
        num("layer", "Layer height (mm)", 0.2, 0.02, 1.2)
            .help("How thick each layer prints, in mm: at most 0.8 × the nozzle. 0.2 with a 0.4 nozzle. Thin floors and bridge layers are drawn in whole layers"),
        num("line", "Line width (mm, 0 = 1.05 × the nozzle)", 0.0, 0.0, 2.5)
            .help("How wide the slicer lays a line, in mm: 0.8 to 2 × the nozzle. Walls are drawn at least two lines thick and features one line. 0 follows the nozzle: 0.42 with 0.4")
            .link(readme::DERIVED),
        num("bed_x", "Build volume X (mm)", 256.0, 20.0, 2000.0).help("How far the printer prints along X, in mm. A P2S prints 256 × 256 × 256"),
        num("bed_y", "Build volume Y (mm)", 256.0, 20.0, 2000.0).help("How far the printer prints along Y, in mm: 256 on a P2S"),
        num("bed_z", "Build volume Z (mm)", 256.0, 20.0, 2000.0).help("How tall the printer prints, in mm: 256 on a P2S"),
        num("margin", "Margin (mm)", 3.0, 0.0, 50.0)
            .help("Kept clear at each side of the bed, in mm: a part must fit the bed less twice this, 250 × 250 on a P2S with 3"),
        num("hole_comp", "Hole compensation (mm)", 0.2, 0.0, 1.0)
            .help("Added to the diameter of every hole drawn for printing, in mm: printed holes come out 0.1 to 0.3 small. 0.2 is usual; 0 when your slicer compensates (X-Y hole compensation). The hole ladder finds yours")
            .section("Holes and fits")
            .link(readme::FITS),
        num("fit_press", "Press fit (mm)", -0.05, -1.0, 1.0)
            .help("Added to a hole's diameter, after the compensation, for a part pressed in to stay: bearings, steel pins. −0.10 to 0; the press-fit ladder finds yours"),
        num("fit_snug", "Snug fit (mm)", 0.15, -1.0, 1.0).help("Added to a hole's diameter for a part that goes in by hand without play: hex pockets, bosses. +0.10 to +0.20"),
        num("fit_sliding", "Sliding fit (mm)", 0.35, -1.0, 2.0).help("Added to a hole's diameter for a part that slides or turns in it: telescoping shafts, turning pins. +0.30 to +0.40"),
        num("fit_loose", "Loose fit (mm)", 0.55, -1.0, 3.0).help("Added to a hole's diameter where only clearance matters. +0.50 to +0.60"),
        num("overhang", "Overhang limit (°, 0 = from the line and the layer)", 0.0, 0.0, 80.0)
            .help("The steepest overhang that prints without support, in degrees from vertical. 0 works it out as arctan(0.5 × line ÷ layer): 46° for 0.42 mm lines on 0.2 mm layers. The overhang fan finds yours")
            .section("Overhangs and bridges")
            .link(readme::DERIVED),
        num("bridge", "Longest bridge (mm)", 5.0, 0.0, 100.0)
            .help("The longest flat span that prints across air without sagging, in mm. 5 is safe, 10 on a tuned printer; the bridge ladder finds yours"),
        num("elephant_foot", "Elephant's foot (mm)", 0.2, 0.0, 2.0)
            .help("How far the first layers spread on the bed, in mm. Edges on the bed get a 45° chamfer twice this, 0.3 to 0.6 mm, and holes opening on the bed one and a half times it, 0.3 to 0.5"),
        num("gap", "Print-in-place gap (mm, 0 = from the nozzle)", 0.0, 0.0, 2.0)
            .help("The room left between parts printed together that must come apart and move, side by side, in mm. 0 follows the nozzle: 0.75 × it, at least 0.3, so 0.3 with 0.4. 0.30 in PLA, 0.35 to 0.40 in PETG; the gap card finds yours")
            .section("Print in place")
            .link(readme::DERIVED),
        num("gap_z", "Gap above (mm, 0 = two layers)", 0.0, 0.0, 4.0)
            .help("The same room between parts one above the other, in mm: at least two layers. 0 follows the layer height")
            .link(readme::DERIVED),
        choice("material", "Material", "PETG", &MATERIALS)
            .help("What the parts are printed in: it sizes the pilot holes for self-tapping screws and sets the iron's temperature for heat-set inserts")
            .section("Material"),
        num("scale", "Model scale (1 : N)", 10.0, 1.0, 100.0)
            .help("The scale of the models the Omi parts are for: 10 for 1/10, 24 for 1/24. Every part's default sizes follow it; fits, gaps, walls and bridges never do")
            .section("Model"),
    ];
    fields.extend(profile_fields.into_iter().map(|f| f.when(profile())));
    fields.extend([
        flag("ladder", "Hole ladder", true)
            .help("A plate with holes of 2 to 10 mm, each drawn its size plus the hole compensation: a drill bit or pin of each size should slide in")
            .section("Test pieces")
            .link(readme::PIECES)
            .when(pieces()),
        flag("press", "Press-fit ladder", true)
            .help("Seven holes for one pin, from 0.15 mm tight to 0.15 mm loose in steps of 0.05, each with a 0.5 mm lead-in: the one that holds the pin is your press fit")
            .when(pieces()),
        // The ladder is made by default: a script that names the pin and leaves `press` out keeps
        // it, as `NotOff` lets a missing flag through and `On` does not.
        num("pin", "Pin for the press-fit ladder (mm)", 5.0, 1.0, 30.0)
            .help("The diameter of the steel pin, dowel or drill bit you will press in, in mm. 3 or 5 are common")
            .when(pieces().and(When::NotOff("press"))),
        flag("fan", "Overhang fan", true).help("Wedges whose undersides lean 35° to 75° from vertical, in steps of 5°: the steepest that prints clean is your overhang limit").when(pieces()),
        flag("bridge_ladder", "Bridge ladder", true).help("Flat bridges of 5 to 20 mm in steps of 2.5 between pillars: the longest that does not sag is your longest bridge").when(pieces()),
        flag("gap_card", "Gap card", true)
            .help("Coins printed in place in a card, held by a 45° rim, with gaps of 0.15 to 0.5 mm: the smallest whose coin turns free is your print-in-place gap")
            .when(pieces()),
        flag("sampler", "Support-free sampler", false)
            .help("A block with each shape the Omi plugins draw so that a part prints without support: teardrops and a hexagon lying down, a counterbore, a nut pocket and an insert pocket opening on the bed with the screw hole carried over each on four bridge layers, a blind hole ended by a 90° cone, and 45° chamfers. Print it once, with no support")
            .when(pieces()),
    ]);
    form("printer", "Printer profile", "Printer", true, fields)
}

/// Builds what the form asks: the profile written into the design, or the test pieces.
pub fn build(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    match p.choice("mode") {
        "pieces" => test_pieces(host, p),
        _ => profile(host, p),
    }
}

/// Whether `value` is what a rule gives, but for rounding.
fn follows(value: f64, rule: f64) -> bool {
    (value - rule).abs() <= 1e-9 * rule.abs().max(1.0)
}

/// The settings the form asks for, from the design's `current` ones: each input given replaces
/// its value, and one left out keeps it; a derived value left out goes on following its rule when
/// it did. Refuses a combination that does not suit the printer.
fn wanted(p: &Params, current: &Settings) -> Result<Settings, Failure> {
    let c = &current.printer;
    let num = |key: &str, now: f64| if p.given(key) { p.num(key) } else { now };
    let nozzle = num("nozzle", c.nozzle);
    let layer = num("layer", c.layer);
    // 0 is the rule; left out, a value that followed the rule follows it still.
    let derived = |key: &str, now: f64, was: f64, rule: f64| {
        if p.given(key) {
            Some(p.num(key)).filter(|v| *v > 0.0).unwrap_or(rule)
        } else if follows(now, was) {
            rule
        } else {
            now
        }
    };
    let line = derived("line", c.line, line_width(c.nozzle), line_width(nozzle));
    let overhang = derived("overhang", c.overhang, overhang_limit(c.line, c.layer), overhang_limit(line, layer));
    let gap = derived("gap", c.gap, side_gap(c.nozzle), side_gap(nozzle));
    let gap_z = derived("gap_z", c.gap_z, 2.0 * c.layer, 2.0 * layer);
    let bed = [num("bed_x", c.bed[0]), num("bed_y", c.bed[1]), num("bed_z", c.bed[2])];
    let printer = Printer {
        nozzle,
        layer,
        line,
        bed,
        margin: num("margin", c.margin),
        hole_comp: num("hole_comp", c.hole_comp),
        overhang,
        bridge: num("bridge", c.bridge),
        elephant_foot: num("elephant_foot", c.elephant_foot),
        gap,
        gap_z,
        fit_press: num("fit_press", c.fit_press),
        fit_snug: num("fit_snug", c.fit_snug),
        fit_sliding: num("fit_sliding", c.fit_sliding),
        fit_loose: num("fit_loose", c.fit_loose),
        material: if p.given("material") { p.choice("material").to_owned() } else { c.material.clone() },
    };
    check(&printer, p)?;
    Ok(Settings { scale: Scale { n: num("scale", current.scale.n) }, printer, found: current.found.clone() })
}

/// Refuses a profile whose values do not suit each other, naming the field to change.
fn check(pr: &Printer, p: &Params) -> Result<(), Failure> {
    let refuse = |field: &'static str, why: String| Err(Failure::Input(field, why));
    if pr.layer > 0.8 * pr.nozzle + 1e-9 {
        return refuse("layer", format!("is {} mm, more than 0.8 × the {} mm nozzle ({} mm)", pr.layer, pr.nozzle, round(0.8 * pr.nozzle)));
    }
    if !(0.8 * pr.nozzle - 1e-9..=2.0 * pr.nozzle + 1e-9).contains(&pr.line) {
        return refuse("line", format!("is {} mm; it must be from 0.8 to 2 × the {} mm nozzle, or 0 to follow it", pr.line, pr.nozzle));
    }
    if p.given("overhang") && p.num("overhang") > 0.0 && p.num("overhang") < 20.0 {
        return refuse("overhang", "must be 0, to work it out, or from 20 to 80 degrees".into());
    }
    if 2.0 * pr.margin >= pr.bed[0].min(pr.bed[1]) || pr.margin >= pr.bed[2] {
        return refuse("margin", format!("leaves no room on a {} × {} × {} mm bed", pr.bed[0], pr.bed[1], pr.bed[2]));
    }
    if p.given("gap") && p.num("gap") > 0.0 && p.num("gap") < 0.05 {
        return refuse("gap", "must be 0, to follow the nozzle, or at least 0.05 mm".into());
    }
    if p.given("gap_z") && p.num("gap_z") > 0.0 && p.num("gap_z") < 0.02 {
        return refuse("gap_z", "must be 0, for two layers, or at least 0.02 mm".into());
    }
    for (field, (looser, tighter)) in [
        ("fit_snug", (pr.fit_snug, pr.fit_press)),
        ("fit_sliding", (pr.fit_sliding, pr.fit_snug)),
        ("fit_loose", (pr.fit_loose, pr.fit_sliding)),
    ] {
        if looser <= tighter {
            return refuse(field, format!("is {looser} mm, not looser than the fit before it ({tighter} mm): press, snug, sliding and loose open up in turn"));
        }
    }
    Ok(())
}

/// The profile as the reply gives it.
fn describe(s: &Settings) -> Value {
    let p = &s.printer;
    json!({
        "nozzle_mm": round(p.nozzle),
        "layer_mm": round(p.layer),
        "line_mm": round(p.line),
        "bed_mm": p.bed.map(round),
        "margin_mm": round(p.margin),
        "hole_comp_mm": round(p.hole_comp),
        "fits_mm": {"press": round(p.fit_press), "snug": round(p.fit_snug), "sliding": round(p.fit_sliding), "loose": round(p.fit_loose)},
        "overhang_deg": (p.overhang * 10.0).round() / 10.0,
        "bridge_mm": round(p.bridge),
        "elephant_foot_mm": round(p.elephant_foot),
        "gap_mm": round(p.gap),
        "gap_z_mm": round(p.gap_z),
        "material": p.material,
        "scale": format!("1/{}", round(s.scale.n)),
    })
}

fn profile(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let listed = host.run("parameters.list", json!({"filter": "user"}))?;
    let (current, bad) = settings::parse(&listed);
    let new = wanted(p, &current)?;
    settings::write(host, &new, &current, false)?;
    let written = settings::parameters(&new);
    let (mut added, mut changed) = (Vec::new(), Vec::new());
    for (name, ..) in &written {
        if current.found.iter().any(|f| f == name) {
            changed.push(json!(name));
        } else {
            added.push(json!(name));
        }
    }
    let pr = &new.printer;
    let rule = |name: &str| written.iter().find(|w| w.0 == name).map(|w| w.1.clone()).unwrap_or_default();
    let mut out = json!({
        "profile": describe(&new),
        "derived": {"print_line": rule("print_line"), "print_overhang": rule("print_overhang"), "print_gap": rule("print_gap"), "print_gap_z": rule("print_gap_z")},
        "thinnest_wall_mm": round(pr.min_wall()),
        "thinnest_feature_mm": round(pr.min_feature()),
        "usable_bed_mm": pr.usable().map(round),
        "parameters": {"added": added, "changed": changed},
    });
    if !bad.is_empty() {
        out["repaired"] = json!(bad.iter().map(|(name, why)| json!({"parameter": name, "was": why})).collect::<Vec<_>>());
    }
    if pr.material_kind().is_none() {
        note(&mut out, "notes", [format!("no pilot-hole rule covers {}: fastener refuses self-tapping pilots until the material is PLA, PETG, ABS, ASA or nylon", pr.material)]);
    }
    Ok(out)
}

fn test_pieces(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let which = Pieces { ladder: p.flag("ladder"), press: p.flag("press").then(|| p.num("pin")), fan: p.flag("fan"), bridges: p.flag("bridge_ladder"), gaps: p.flag("gap_card"), sampler: p.flag("sampler") };
    if !(which.ladder || which.press.is_some() || which.fan || which.bridges || which.gaps || which.sampler) {
        return Err(Failure::Input("ladder", "choose at least one test piece".into()));
    }
    let listed = host.run("parameters.list", json!({"filter": "user"}))?;
    let (s, bad) = settings::parse(&listed);
    let mut out = pieces::build(host, &which, &s)?;
    note(&mut out, "warnings", bad.iter().map(|(name, why)| format!("the design's {name} {why}: the pieces use the default; save the profile to repair it")));
    Ok(out)
}

/// The form field a profile parameter is set by.
fn field_of(parameter: &str) -> &'static str {
    match parameter {
        "omi_scale" => "scale",
        "print_nozzle" => "nozzle",
        "print_layer" => "layer",
        "print_line" => "line",
        "print_bed_x" => "bed_x",
        "print_bed_y" => "bed_y",
        "print_bed_z" => "bed_z",
        "print_margin" => "margin",
        "print_hole_comp" => "hole_comp",
        "print_overhang" => "overhang",
        "print_bridge" => "bridge",
        "print_elephant_foot" => "elephant_foot",
        "print_gap" => "gap",
        "print_gap_z" => "gap_z",
        "print_fit_press" => "fit_press",
        "print_fit_snug" => "fit_snug",
        "print_fit_sliding" => "fit_sliding",
        "print_fit_loose" => "fit_loose",
        _ => "material",
    }
}

/// The material choice a profile's material text stands for; `None` for one the list lacks.
pub fn material_choice(text: &str) -> Option<&'static str> {
    use omicore::hardware::Material;
    let upper = text.trim().to_ascii_uppercase();
    match Material::from_name(text) {
        Some(Material::Pla) => Some("PLA"),
        Some(Material::Petg) => Some("PETG"),
        Some(Material::Abs) => Some("ABS"),
        Some(Material::Asa) => Some("ASA"),
        Some(Material::Pa) => Some("PA"),
        Some(Material::PaFilled) => Some("PA-CF"),
        None if upper.starts_with("TPU") => Some("TPU"),
        None if upper == "PC" => Some("PC"),
        None => None,
    }
}

/// The dialog hook: each profile field's default is the design's value, so the form opens filled
/// with the profile the design holds (the P2S defaults where it holds none), and a script's
/// omitted inputs keep the design's values. Hints say what the derived values come to with the
/// form's nozzle and layer as they stand, and which of the design's parameters were unusable. Its
/// one command, `parameters.list`, reads the design and is never refused; were it, SolidCraft
/// 0.51.2 would end the run whatever the hook did after it.
pub fn hook(host: &mut dyn Host, values: &Value) -> Result<Value, Failure> {
    let listed = host.run("parameters.list", json!({"filter": "user"}))?;
    let (s, bad) = settings::parse(&listed);
    let pr = &s.printer;
    let mut out = Map::new();
    let mut put = |key: &str, v: f64| {
        out.insert(key.into(), json!({"default": round(v)}));
    };
    put("nozzle", pr.nozzle);
    put("layer", pr.layer);
    put("line", if follows(pr.line, line_width(pr.nozzle)) { 0.0 } else { pr.line });
    put("bed_x", pr.bed[0]);
    put("bed_y", pr.bed[1]);
    put("bed_z", pr.bed[2]);
    put("margin", pr.margin);
    put("hole_comp", pr.hole_comp);
    put("fit_press", pr.fit_press);
    put("fit_snug", pr.fit_snug);
    put("fit_sliding", pr.fit_sliding);
    put("fit_loose", pr.fit_loose);
    put("overhang", if follows(pr.overhang, overhang_limit(pr.line, pr.layer)) { 0.0 } else { (pr.overhang * 1e4).round() / 1e4 });
    put("bridge", pr.bridge);
    put("elephant_foot", pr.elephant_foot);
    put("gap", if follows(pr.gap, side_gap(pr.nozzle)) { 0.0 } else { pr.gap });
    put("gap_z", if follows(pr.gap_z, 2.0 * pr.layer) { 0.0 } else { pr.gap_z });
    put("scale", s.scale.n);
    let material = material_choice(&pr.material);
    out.insert("material".into(), json!({"default": material.unwrap_or("PETG")}));
    // What the rules give with the form's numbers as they stand.
    let given = |key: &str| values.get(key).and_then(Value::as_f64);
    let nozzle = given("nozzle").filter(|v| *v > 0.0).unwrap_or(pr.nozzle);
    let layer = given("layer").filter(|v| *v > 0.0).unwrap_or(pr.layer);
    let line = given("line").filter(|v| *v > 0.0).unwrap_or(line_width(nozzle));
    let mut hints: Vec<(&str, String)> = vec![
        ("line", format!("0 follows the nozzle: {} mm", round(line_width(nozzle)))),
        ("overhang", format!("0 works it out: {:.1}° for {} mm lines on {} mm layers", overhang_limit(line, layer), round(line), round(layer))),
        ("gap", format!("0 follows the nozzle: {} mm", round(side_gap(nozzle)))),
        ("gap_z", format!("0 follows the layer: {} mm", round(2.0 * layer))),
    ];
    for (name, why) in &bad {
        hints.push((field_of(name), format!("The design's {name} {why}: the form shows the default")));
    }
    if material.is_none() {
        hints.push(("material", format!("The design names {}, which this list lacks: PETG is shown", pr.material)));
    }
    for (key, hint) in hints {
        let field = out.entry(key.to_owned()).or_insert_with(|| json!({}));
        let text = match field.get("hint").and_then(Value::as_str) {
            Some(before) => format!("{before}. {hint}"),
            None => hint,
        };
        field["hint"] = json!(text.chars().take(1000).collect::<String>());
    }
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn materials_map_to_the_forms_choices() {
        for (text, choice) in [("PETG", Some("PETG")), ("pla", Some("PLA")), ("PA12-GF30", Some("PA-CF")), ("Nylon 6", Some("PA")), ("TPU 95A", Some("TPU")), ("PC", Some("PC")), ("PEEK", None)] {
            assert_eq!(material_choice(text), choice, "{text}");
        }
        // Every choice maps to itself.
        for o in MATERIALS {
            assert_eq!(material_choice(o.value), Some(o.value));
        }
    }

    #[test]
    fn every_profile_parameter_has_its_field() {
        let e = entry();
        for (name, ..) in settings::parameters(&Settings::default()) {
            assert!(e.field(field_of(name)).is_some(), "{name}");
        }
    }
}
