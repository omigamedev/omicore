//! The commands each entry sends, checked against omicore's fake host, which keeps a small model
//! of a SolidCraft design (its parameters, components, timeline, and box-shaped bodies whose faces
//! it can answer for) and answers from it where the plugin reads the answer.

use super::*;
use omicore::fake::Plugin;
use omicore::schema;
use serde_json::{json, Value};

/// OmiPrint, as the fake host sees it.
pub(crate) struct Print;

impl Plugin for Print {
    const COMMANDS: &'static [&'static str] = &COMMANDS;
    const EDIT: bool = true;
}

/// The fake host, holding OmiPrint to the commands its manifest lists.
type Fake = omicore::fake::Fake<Print>;

fn run(h: &mut Fake, entry: &str, params: Value) -> Result<Value, Failure> {
    entries::execute(h, entry, &params)
}

/// A design holding a plate 90 × 60 × 16 from the origin, its body `Plate`.
fn plate() -> Fake {
    let mut h = Fake::default();
    h.add_block("Plate", 0, [0.0, 0.0, 0.0], [90.0, 60.0, 16.0]);
    h
}

fn face(body: &str, p: [f64; 3]) -> Value {
    json!({"type": "face", "body": body, "index": 0, "point": p})
}

/// A body made by an extrude, as far as the fake knows one: a box from `lo` to `hi` whose faces are
/// named after the extrude (`F<extrude>:…`), extruded from a sketch on the plane through the origin
/// with axes `x` and `y`, and marked to print on its `end` cap at `at`, `"low"` (facing against the
/// sketch's normal) or `"high"`, by the name SolidCraft's `body.print_faces` gives such a cap,
/// `F<extrude>:cap:low:<key>`, which is none of `model.faces`' names.
fn extruded(h: &mut Fake, name: &str, (lo, hi): ([f64; 3], [f64; 3]), (x, y): ([f64; 3], [f64; 3]), end: &str, at: [f64; 3]) {
    let profile = omicore::sketch::Sketch::of(format!("{name} profile"), omicore::sketch::Plane::Custom { origin: [0.0; 3], x, y }, &[]);
    let sketch = h.run("timeline.add", json!({"feature": profile.feature(0)})).unwrap()["feature"].clone();
    let made = h.run("solid.extrude", json!({"sketch": sketch, "distance": 10, "operation": "new", "name": name, "body_name": name})).unwrap();
    let feature = made["feature"].as_u64().unwrap();
    h.blocks.push(omicore::fake::Block { name: name.into(), feature, min: lo, max: hi, sections: Vec::new() });
    h.print_faces.push((name.into(), format!("F{feature}:cap:{end}:5e1f07"), json!(at)));
    h.forget_calls();
}

/// The commands that change the design.
fn edits(h: &Fake) -> Vec<&str> {
    h.names()
        .into_iter()
        .filter(|c| !matches!(*c, "parameters.list" | "document.inspect" | "component.list" | "inspect.measure" | "inspect.classify_points" | "body.print_faces" | "model.faces" | "model.mesh" | "timeline.inspect" | "sketch.inspect"))
        .collect()
}

#[test]
fn the_manifest_is_written_from_the_entries() {
    let text = plugin_json();
    let m: Value = serde_json::from_str(&text).unwrap();
    let names: Vec<&str> = m["runtime"]["entries"].as_array().unwrap().iter().map(|e| e["name"].as_str().unwrap()).collect();
    assert_eq!(names[..ENTRIES.len()], ENTRIES);
    assert_eq!(names[ENTRIES.len()..], ["edit"]);
    let written = |name: &str| m["runtime"]["entries"].as_array().unwrap().iter().find(|e| e["name"] == name).unwrap().clone();
    assert!(text.len() < 64 * 1024, "plugin.json is {} bytes; SolidCraft reads at most 64 KiB", text.len());
    assert!(names.len() <= 32);
    assert_eq!((&m["id"], &m["version"], &m["min_host_version"], &m["updates"]["github"]), (&json!("omiprint"), &json!("0.51.0"), &json!("0.51.0"), &json!("omigamedev/omiprint")));
    // The printer's form asks the hook for the design's values; the others have no hook.
    assert_eq!(written("printer")["dialog_hook"], json!(true));
    assert!(ENTRIES[1..].iter().all(|e| written(e).get("dialog_hook").is_none()));
    let caps = m["capabilities"].as_array().unwrap();
    assert!(caps.contains(&json!("dialog@0.1")) && caps.contains(&json!("forms@0.1")));
    assert_eq!(m["runtime"]["ribbon_groups"], json!([{"label": "Print", "icon": "icons/print.svg", "entries": ["printer", "print-check", "fastener", "split", "edit"]}]));
    // The print check edits nothing unless asked, but it may mark print faces: an edit.
    assert_eq!(written("print-check")["effect"], json!("edit"));
    assert!(written("print-check")["input_schema"].get("required").is_none(), "no body picked checks every visible one");
    assert_eq!(m["runtime"]["commands"], json!(EDIT.commands(&COMMANDS)));
    let mut sorted = COMMANDS.to_vec();
    sorted.sort_unstable();
    assert_eq!(sorted, COMMANDS, "sorted");
    // Every field, its shared definition inlined as SolidCraft inlines it, is the field as its entry
    // declares it, its condition as an editable entry's is written (`Edit::written`): the hooked
    // printer's as declared.
    assert_eq!(EDIT.written()[0].fields.iter().map(|f| f.schema()).collect::<Vec<_>>(), entries::all()[0].fields.iter().map(|f| f.schema()).collect::<Vec<_>>());
    for (entry, written) in EDIT.written().iter().zip(m["runtime"]["entries"].as_array().unwrap()) {
        for field in &entry.fields {
            let property = &written["input_schema"]["properties"][field.key];
            let mut full = match property.get("$ref").and_then(Value::as_str) {
                Some(r) => m["$defs"][r.strip_prefix("#/$defs/").unwrap()].clone(),
                None => json!({}),
            };
            for (k, v) in property.as_object().unwrap().iter().filter(|(k, _)| *k != "$ref") {
                full[k] = v.clone();
            }
            assert_eq!(full, field.schema(), "{}.{}", entry.name, field.key);
        }
    }
    // The picked faces, up to eight, may be left out: an edit keeps the holes where they are, and
    // a new run without them is refused.
    let faces = &written("fastener")["input_schema"];
    assert!(faces.get("required").is_none());
    assert_eq!(faces["properties"]["faces"]["maxItems"], json!(8));
}

/// OmiPrint's entries, in the Print menu's order.
const ENTRIES: [&str; 4] = ["printer", "print-check", "fastener", "split"];

#[test]
fn every_field_explains_itself_and_every_picture_is_in_the_package() {
    let mut named = std::collections::BTreeSet::new();
    for entry in entries::all().into_iter().chain([EDIT.entry()]) {
        assert!(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(entry.icon).is_file(), "{} (tools/make_icons.py draws it)", entry.icon);
        for field in &entry.fields {
            assert!(!field.help.is_empty(), "{}.{} has no help", entry.name, field.key);
            if let Some(url) = field.link {
                assert!(url.starts_with("https://github.com/omigamedev/omiprint#") && url.len() > 39, "{}.{}: {url}", entry.name, field.key);
            }
            if let schema::Ty::Choice { options, .. } = &field.ty {
                let pictured = options.iter().filter(|o| o.image.is_some()).count();
                assert!(pictured == 0 || pictured == options.len(), "{}.{}: {pictured} of {} options have a picture", entry.name, field.key, options.len());
                named.extend(options.iter().filter_map(|o| o.image));
            }
        }
    }
    // The choices of shapes are shown: the hole's type, the heads, the nuts and how they go in.
    for key in ["type", "head", "csk", "nut", "entry", "pattern", "bridges"] {
        let field = entries::fastener::entry().fields.into_iter().find(|f| f.key == key).unwrap();
        let schema::Ty::Choice { options, .. } = &field.ty else { panic!("{key}") };
        assert!(options.iter().all(|o| o.image.is_some() && !o.tip.is_empty()), "{key}");
    }
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("pictures");
    for path in &named {
        let name = path.strip_prefix("pictures/").unwrap_or_else(|| panic!("{path} is not under pictures/"));
        assert!(name.ends_with(".png") && name.bytes().all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c)), "{path}");
        let bytes = std::fs::read(dir.join(name)).unwrap_or_else(|e| panic!("{path}: {e} (tools/make_pictures.py draws it)"));
        assert!(bytes.len() <= 512 * 1024, "{path} is {} bytes", bytes.len());
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "{path} is not a PNG");
        let side = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
        assert_eq!((side(16), side(20)), (512, 384), "{path}");
    }
    for file in std::fs::read_dir(&dir).unwrap() {
        let name = file.unwrap().file_name().into_string().unwrap();
        assert!(named.contains(format!("pictures/{name}").as_str()), "pictures/{name} is shown by no option");
    }
}

/// SolidCraft reads a controlling field that a script leaves out as missing, matching neither `eq`
/// nor `in`; the plugin reads it as its default. No field may show at its controllers' defaults
/// and be dropped from a script that leaves them out: the printer's profile fields and the
/// fastener's size and fit once were.
#[test]
fn no_field_is_lost_by_a_script_that_leaves_its_controller_out() {
    for entry in entries::all().into_iter().chain([EDIT.entry()]) {
        assert!(schema::dropped_when_left_out(&entry).is_empty(), "{}: {:?}", entry.name, schema::dropped_when_left_out(&entry));
    }
}

/// The clauses of a condition: its `Is`, `OneOf`, `On`, `NoneOf`, `NotOff` and `NonZero`.
fn clauses(when: &schema::When) -> Vec<&schema::When> {
    match when {
        schema::When::All(all) | schema::When::Any(all) => all.iter().flat_map(clauses).collect(),
        clause => vec![clause],
    }
}

/// Each clause on its own, even inside an `All` that fails at the defaults: one that holds for
/// its field's default is written `NoneOf` the other values or `NotOff` the flag, which a field a
/// script leaves out passes too. Written `Is`, `OneOf` or `On`, it fails for a script that sets
/// the other fields and leaves that one out: SolidCraft drops the field, and the plugin takes its
/// default. `printer {"mode": "pieces", "pin": 3}` once made a 5 mm press-fit ladder so.
#[test]
fn no_clause_holds_at_its_fields_default_and_fails_when_the_field_is_left_out() {
    for entry in entries::all() {
        let default = |key: &str| entry.field(key).unwrap_or_else(|| panic!("{}: no field `{key}`", entry.name)).schema()["default"].clone();
        for field in &entry.fields {
            for clause in field.when.iter().flat_map(clauses) {
                let holds = match *clause {
                    schema::When::Is(key, value) => default(key) == json!(value),
                    schema::When::OneOf(key, values) => values.iter().any(|v| default(key) == json!(v)),
                    schema::When::On(key) => default(key) == json!(true),
                    _ => false,
                };
                assert!(!holds, "{}.{}: {clause:?} holds at its field's default and fails when a script leaves it out: write it NoneOf or NotOff", entry.name, field.key);
            }
        }
    }
}

/// What SolidCraft hands `entry` of a script's `params`, as it reads the form's conditions
/// (`x-solidcraft-visible-when`): the fields a condition names first, then each field whose
/// condition fails dropped. A field the script leaves out matches no `eq` and no `in`; `not` turns
/// that over.
fn as_sent(entry: &schema::Entry, params: &Value) -> Value {
    fn holds(c: &Value, values: &serde_json::Map<String, Value>) -> bool {
        let same = |a: &Value, b: &Value| a == b || a.as_f64().zip(b.as_f64()).is_some_and(|(a, b)| a == b);
        if let Some(all) = c.get("all").and_then(Value::as_array) {
            return all.iter().all(|c| holds(c, values));
        }
        if let Some(any) = c.get("any").and_then(Value::as_array) {
            return any.iter().any(|c| holds(c, values));
        }
        if let Some(not) = c.get("not") {
            return !holds(not, values);
        }
        let given = c["field"].as_str().and_then(|f| values.get(f));
        match (c.get("eq"), c.get("in").and_then(Value::as_array)) {
            (Some(eq), _) => given.is_some_and(|v| same(v, eq)),
            (_, Some(among)) => given.is_some_and(|v| among.iter().any(|a| same(v, a))),
            _ => panic!("{c} is no condition SolidCraft reads"),
        }
    }
    fn named(c: &Value) -> Vec<String> {
        let mut out: Vec<String> = c["field"].as_str().map(str::to_owned).into_iter().collect();
        for inner in ["all", "any"].iter().flat_map(|k| c.get(*k).and_then(Value::as_array)).flatten().chain(c.get("not")) {
            out.extend(named(inner));
        }
        out
    }
    let mut values = params.as_object().cloned().unwrap_or_default();
    let mut left: Vec<(&str, Value)> = entry.fields.iter().filter_map(|f| f.schema().get("x-solidcraft-visible-when").map(|c| (f.key, c.clone()))).collect();
    while !left.is_empty() {
        let ready = left.iter().position(|(_, c)| named(c).iter().all(|n| !left.iter().any(|(k, _)| *k == n.as_str()))).unwrap_or_else(|| panic!("{}: its conditions loop", entry.name));
        let (key, c) = left.remove(ready);
        // Only a scalar controls: a pick never matches.
        let scalars: serde_json::Map<String, Value> = values.iter().filter(|(_, v)| !v.is_array() && !v.is_object()).map(|(k, v)| (k.clone(), v.clone())).collect();
        if !holds(&c, &scalars) {
            values.remove(key);
        }
    }
    Value::Object(values)
}

/// A field the plugin reads from a script, SolidCraft hands it, whichever of its condition's fields
/// the script gives, and with which value: every field, with its controllers left out or given
/// each of their values.
#[test]
fn every_field_the_plugin_reads_from_a_script_is_one_solidcraft_hands_it() {
    use schema::Ty;
    let candidates = |f: &schema::Field| -> Vec<Value> {
        let mut out = vec![Value::Null];
        match &f.ty {
            Ty::Choice { options, .. } => out.extend(options.iter().map(|o| json!(o.value))),
            Ty::Flag { .. } => out.extend([json!(true), json!(false)]),
            Ty::Num { min, max, .. } => out.extend([json!(min), json!(max)]),
            Ty::Int { min, max, .. } => out.extend([json!(min), json!(max)]),
            Ty::Pick { .. } | Ty::Text { .. } => {}
        }
        out
    };
    for entry in entries::all() {
        for field in entry.fields.iter().filter(|f| f.when.is_some()) {
            let mut controllers: Vec<&str> = Vec::new();
            for clause in field.when.iter().flat_map(clauses) {
                let (schema::When::Is(key, _) | schema::When::OneOf(key, _) | schema::When::NoneOf(key, _) | schema::When::On(key) | schema::When::NotOff(key) | schema::When::NonZero(key)) = *clause else { continue };
                if !controllers.contains(&key) {
                    controllers.push(key);
                }
            }
            let own = match &field.ty {
                Ty::Pick { .. } => json!([]),
                _ => field.schema()["default"].clone(),
            };
            // Every combination of the controllers' candidates, left out (null) or given.
            let choices: Vec<Vec<Value>> = controllers.iter().map(|k| candidates(entry.field(k).unwrap())).collect();
            let mut at = vec![0usize; choices.len()];
            loop {
                let mut script = json!({ field.key: own.clone() });
                for (k, (key, i)) in controllers.iter().zip(&at).enumerate() {
                    if !choices[k][*i].is_null() {
                        script[*key] = choices[k][*i].clone();
                    }
                }
                if schema::Params::check(&entry, &script).is_ok_and(|p| p.given(field.key)) {
                    assert!(as_sent(&entry, &script).get(field.key).is_some(), "{}.{}: the plugin reads it from {script}, and SolidCraft drops it", entry.name, field.key);
                }
                // The next combination.
                let Some(k) = (0..at.len()).find(|&k| at[k] + 1 < choices[k].len()) else { break };
                at[k] += 1;
                at[..k].iter_mut().for_each(|i| *i = 0);
            }
        }
    }
}

#[test]
fn a_script_that_names_the_pin_and_not_the_press_fit_ladder_keeps_the_pin() {
    let entry = entries::find("printer").unwrap();
    assert_eq!(entry.field("pin").unwrap().schema()["x-solidcraft-visible-when"], json!({"all": [{"field": "mode", "eq": "pieces"}, {"not": {"field": "press", "eq": false}}]}));
    // `press` left out: on by default, and SolidCraft hands the pin over.
    let script = json!({"mode": "pieces", "pin": 3, "ladder": false, "fan": false, "bridge_ladder": false, "gap_card": false});
    let sent = as_sent(&entry, &script);
    assert_eq!(sent["pin"], json!(3));
    let mut h = Fake::default();
    let out = run(&mut h, "printer", sent).unwrap();
    assert_eq!(out["components"], json!(["Press-fit ladder 3 mm -0.15 to +0.15"]));
    assert_eq!(out["pieces"][0]["pin_mm"], json!(3.0));
    // Turned off, there is no ladder and no pin to hand over.
    assert!(as_sent(&entry, &json!({"mode": "pieces", "press": false, "pin": 3})).get("pin").is_none());
}

#[test]
fn every_help_link_opens_a_section_of_the_readme() {
    // GitHub's anchors: a heading in lower case, without its punctuation, spaces made hyphens.
    let readme = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("publish/README.md")).unwrap();
    let anchors: Vec<String> = readme
        .lines()
        .filter_map(|l| l.strip_prefix('#'))
        .map(|h| h.trim_start_matches('#').trim().to_lowercase().chars().filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-' || *c == '_').collect::<String>().replace(' ', "-"))
        .collect();
    for entry in entries::all().into_iter().chain([EDIT.entry()]) {
        for field in &entry.fields {
            if let Some(url) = field.link {
                let anchor = url.rsplit_once('#').unwrap().1;
                assert!(anchors.iter().any(|a| a == anchor), "{}.{}: no section #{anchor} in publish/README.md", entry.name, field.key);
            }
        }
    }
}

// ---- printer --------------------------------------------------------------------------------

/// The design's parameter `name`'s value.
fn value(h: &Fake, name: &str) -> f64 {
    h.param_value(name).unwrap_or_else(|e| panic!("{name}: {e}"))
}

#[test]
fn a_new_design_gets_the_p2s_profile_with_its_rules() {
    let mut h = Fake::default();
    let out = run(&mut h, "printer", json!({})).unwrap();
    assert_eq!(h.params.len(), 19, "omi_scale and the 18 print_ parameters");
    assert_eq!((value(&h, "print_nozzle"), value(&h, "print_layer"), value(&h, "print_hole_comp")), (0.4, 0.2, 0.2));
    // The derived values are rules, so they follow the nozzle and the layer.
    assert_eq!(h.param("print_line"), Some("1.05 * print_nozzle"));
    assert_eq!(h.param("print_gap_z"), Some("2 * print_layer"));
    assert!(h.param("print_overhang").unwrap().starts_with("max(35 deg"));
    assert_eq!(h.param("print_material"), Some("PETG"));
    assert_eq!(out["profile"]["overhang_deg"], json!(46.4));
    assert_eq!(out["usable_bed_mm"], json!([250.0, 250.0, 253.0]));
    assert_eq!(out["parameters"]["added"].as_array().unwrap().len(), 19);
    // All added, none changed: one add each.
    assert_eq!(h.args("parameters.add").len(), 19);
    assert!(h.args("parameters.change").is_empty());
}

#[test]
fn an_input_left_out_keeps_the_designs_value_and_a_rule_keeps_following() {
    let mut h = Fake::default();
    run(&mut h, "printer", json!({})).unwrap();
    h.set_param("print_nozzle", "0.6 mm", "mm");
    h.set_param("print_bridge", "8 mm", "mm");
    h.forget_calls();
    let out = run(&mut h, "printer", json!({"hole_comp": 0.15, "layer": 0.3})).unwrap();
    assert_eq!((value(&h, "print_nozzle"), value(&h, "print_bridge"), value(&h, "print_hole_comp"), value(&h, "print_layer")), (0.6, 8.0, 0.15, 0.3));
    // The line still follows the nozzle, the gap above the layer.
    assert_eq!(h.param("print_line"), Some("1.05 * print_nozzle"));
    assert!((value(&h, "print_line") - 0.63).abs() < 1e-9 && (value(&h, "print_gap_z") - 0.6).abs() < 1e-9);
    assert_eq!(out["profile"]["nozzle_mm"], json!(0.6));
    // One change for all the parameters the design holds.
    assert_eq!(h.args("parameters.change").len(), 1);
    // A value set apart from its rule stays set: a 0.5 mm line on the 0.6 nozzle.
    run(&mut h, "printer", json!({"line": 0.5})).unwrap();
    assert_eq!(h.param("print_line"), Some("0.5 mm"));
    run(&mut h, "printer", json!({"nozzle": 0.5})).unwrap();
    assert_eq!(h.param("print_line"), Some("0.5 mm"), "not following the nozzle any more");
    // 0 gives the rule back.
    run(&mut h, "printer", json!({"line": 0})).unwrap();
    assert_eq!(h.param("print_line"), Some("1.05 * print_nozzle"));
    // The gap side by side follows the nozzle the form sets: 0.75 × it, at least 0.3 (plan 4.4).
    let mut h = Fake::default();
    run(&mut h, "printer", json!({})).unwrap();
    assert_eq!((h.param("print_gap"), value(&h, "print_gap")), (Some("max(0.3 mm, 0.75 * print_nozzle)"), 0.75 * 0.4));
    run(&mut h, "printer", json!({"nozzle": 0.6})).unwrap();
    assert_eq!(h.param("print_gap"), Some("max(0.3 mm, 0.75 * print_nozzle)"));
    assert!((value(&h, "print_gap") - 0.45).abs() < 1e-9);
    run(&mut h, "printer", json!({"gap": 0.35})).unwrap();
    assert_eq!(h.param("print_gap"), Some("0.35 mm"));
}

#[test]
fn a_bad_parameter_is_repaired() {
    let mut h = Fake::default();
    h.set_param("print_layer", "5 mm", "mm");
    h.set_param("print_material", "", "text");
    let out = run(&mut h, "printer", json!({})).unwrap();
    assert_eq!(value(&h, "print_layer"), 0.2);
    assert_eq!(h.param("print_material"), Some("PETG"));
    let repaired: Vec<&str> = out["repaired"].as_array().unwrap().iter().map(|r| r["parameter"].as_str().unwrap()).collect();
    assert_eq!(repaired, ["print_layer", "print_material"]);
}

#[test]
fn a_profile_that_does_not_hold_together_is_refused_before_it_is_written() {
    for (params, field) in [
        (json!({"layer": 0.4}), "layer"),
        (json!({"nozzle": 0.6, "line": 0.3}), "line"),
        (json!({"overhang": 10}), "overhang"),
        (json!({"margin": 40, "bed_x": 60}), "margin"),
        (json!({"fit_snug": -0.1}), "fit_snug"),
        (json!({"fit_loose": 0.3}), "fit_loose"),
        (json!({"gap_z": 0.01}), "gap_z"),
        (json!({"nozzle": 5}), "nozzle"),
    ] {
        let mut h = Fake::default();
        match run(&mut h, "printer", params.clone()) {
            Err(Failure::Input(f, _)) => assert_eq!(f, field, "{params}"),
            other => panic!("{params}: {other:?}"),
        }
        assert!(edits(&h).is_empty(), "{params}: {:?}", h.names());
    }
}

#[test]
fn the_form_opens_with_the_designs_profile() {
    let mut h = Fake::default();
    // A new design: the P2S, the derived values at 0.
    let p = entries::update_fields(&mut h, "printer", &json!({})).unwrap();
    assert_eq!((p["nozzle"]["default"].clone(), p["line"]["default"].clone(), p["overhang"]["default"].clone(), p["material"]["default"].clone()), (json!(0.4), json!(0.0), json!(0.0), json!("PETG")));
    assert!(p["overhang"]["hint"].as_str().unwrap().contains("46.4°"));
    // A design with its own profile: its values, and a line set apart shown as set.
    run(&mut h, "printer", json!({"nozzle": 0.6, "line": 0.7, "material": "ASA", "scale": 24})).unwrap();
    h.set_param("print_bridge", "oops", "mm");
    let p = entries::update_fields(&mut h, "printer", &json!({"nozzle": 0.6})).unwrap();
    assert_eq!((p["nozzle"]["default"].clone(), p["line"]["default"].clone(), p["material"]["default"].clone(), p["scale"]["default"].clone()), (json!(0.6), json!(0.7), json!("ASA"), json!(24.0)));
    assert_eq!(p["gap_z"]["default"], json!(0.0), "still two layers");
    assert_eq!(p["gap"]["default"], json!(0.0), "still from the nozzle");
    assert!(p["gap"]["hint"].as_str().unwrap().contains("0.45 mm"));
    // The hint follows the form's nozzle; the unusable parameter is named on its field.
    assert!(p["line"]["hint"].as_str().unwrap().contains("0.63 mm"));
    assert!(p["bridge"]["hint"].as_str().unwrap().contains("print_bridge"));
    assert_eq!(p["bridge"]["default"], json!(5.0));
    // A material the list lacks shows PETG and says so.
    h.set_param("print_material", "PEEK", "text");
    let p = entries::update_fields(&mut h, "printer", &json!({})).unwrap();
    assert_eq!(p["material"]["default"], json!("PETG"));
    assert!(p["material"]["hint"].as_str().unwrap().contains("PEEK"));
    // The hook reads only: its one command is parameters.list. Other entries have no hook.
    assert!(h.names().iter().rev().take(1).all(|c| *c == "parameters.list"));
    assert_eq!(entries::update_fields(&mut h, "fastener", &json!({})).unwrap(), json!({}));
}

#[test]
fn the_test_pieces_are_components_laid_out_on_the_bed() {
    let mut h = Fake::default();
    let out = run(&mut h, "printer", json!({"mode": "pieces"})).unwrap();
    let names: Vec<&str> = out["components"].as_array().unwrap().iter().map(|c| c.as_str().unwrap()).collect();
    assert_eq!(names, ["Hole ladder 2-10 mm +0.2", "Press-fit ladder 5 mm -0.15 to +0.15", "Overhang fan 35-75 deg", "Bridge ladder 5-20 mm", "Gap card 0.15-0.5 mm"]);
    // Each is placed on the bed, and every body is marked to print on its bottom: the four pieces,
    // the gap card and its seven coins.
    assert_eq!(h.args("occurrence.move").len(), 5);
    assert_eq!(h.args("body.print_face").len(), 12);
    assert!(h.args("body.print_face").iter().all(|a| a["point"][2] == json!(0.0)));
    // The hole ladder's holes are drawn with the profile's compensation; the press-fit ladder's in
    // 0.05 steps round the pin.
    assert_eq!(out["pieces"][0]["holes"][2], json!({"nominal_mm": 3.0, "drawn_mm": 3.2}));
    let drawn: Vec<f64> = out["pieces"][1]["holes"].as_array().unwrap().iter().map(|h| h["drawn_mm"].as_f64().unwrap()).collect();
    assert_eq!(drawn, [5.05, 5.1, 5.15, 5.2, 5.25, 5.3, 5.35]);
    // The coins are revolved bodies of their own, the card cut round them.
    let revolves = h.args("solid.revolve");
    assert_eq!(revolves.iter().filter(|r| r["operation"] == "new").count(), 7);
    assert_eq!(revolves.iter().filter(|r| r["operation"] == "cut").count(), 7);
    assert!(out.get("warnings").is_none());
    // The profile's compensation is in the ladder's name.
    let mut h = Fake::default();
    h.set_param("print_hole_comp", "0.1 mm", "mm");
    let out = run(&mut h, "printer", json!({"mode": "pieces", "press": false, "fan": false, "bridge_ladder": false, "gap_card": false})).unwrap();
    assert_eq!(out["components"], json!(["Hole ladder 2-10 mm +0.1"]));
    // On a small bed they don't fit, and the reply says so.
    let mut h = Fake::default();
    run(&mut h, "printer", json!({"bed_x": 100, "bed_y": 100})).unwrap();
    let out = run(&mut h, "printer", json!({"mode": "pieces"})).unwrap();
    assert!(out["warnings"][0].as_str().unwrap().contains("two goes"));
}

#[test]
fn the_test_pieces_are_made_in_the_design_when_a_moved_component_is_active() {
    let mut h = Fake::default();
    // A bracket placed 100 along X and 50 along Y, active.
    let (bracket, occurrence) = h.add_component("Bracket", Some(vec![1.0, 0.0, 0.0, 100.0, 0.0, 1.0, 0.0, 50.0, 0.0, 0.0, 1.0, 0.0]));
    h.run("component.activate", json!({"component": bracket, "occurrence": occurrence})).unwrap();
    let out = run(&mut h, "printer", json!({"mode": "pieces"})).unwrap();
    // Made in the design, then the bracket active again.
    let activations = h.args("component.activate");
    assert_eq!(activations[1], &json!({"component": "root"}));
    assert_eq!(activations.last().unwrap(), &&json!({"component": bracket}));
    assert!(h.args("component.create").iter().all(|c| c["parent"] == json!(0)));
    // The coins and their holes turn about axes in their sketches' plane, through the card's
    // middle, as the pieces are drawn; the print faces are on the pieces' bottoms as drawn.
    let revolves = h.args("solid.revolve");
    assert_eq!(revolves.len(), 2 * 7, "a hole and a coin for each of the card's seven gaps");
    assert!(revolves.iter().all(|r| r["axis"]["origin"][1] == json!(7.0) && r["axis"]["dir"] == json!([0.0, 0.0, 1.0])), "{revolves:?}");
    let marks = h.args("body.print_face");
    assert_eq!(marks.len(), 12);
    assert!(marks.iter().all(|m| m["point"][0].as_f64().unwrap() < 100.0 && m["point"][1].as_f64().unwrap() < 50.0), "{marks:?}");
    assert_eq!(out["print_faces"].as_array().unwrap().len(), 12);
}

#[test]
fn a_preview_of_the_test_pieces_marks_no_print_face() {
    let mut h = Fake::default();
    h.preview = true;
    let out = run(&mut h, "printer", json!({"mode": "pieces"})).unwrap();
    assert!(h.args("body.print_face").is_empty());
    assert!(out.get("print_faces").is_none());
    // A run marks each body, and the reply lists them.
    let mut h = Fake::default();
    let out = run(&mut h, "printer", json!({"mode": "pieces"})).unwrap();
    assert_eq!(out["print_faces"].as_array().unwrap().len(), 12);
}

/// The plates' chamfers on the bed grow with the elephant's foot only so far, the foot's from 0.3
/// to 0.6 mm and the holes' from 0.3 to 0.5, so the profile's largest, 2 mm, eats neither a plate's
/// foot nor its holes. Each plate's print face lies deep in what is left of its bottom, clear of
/// the foot's chamfer and of every hole's, whatever the elephant's foot.
#[test]
fn the_plates_chamfers_on_the_bed_are_bounded_and_their_print_faces_lie_deep_in_their_bottoms() {
    use omicore::outline::{clearance, Piece};
    for ef in [0.0f64, 0.05, 0.1, 0.2, 0.25, 0.3, 0.5, 1.0, 1.5, 2.0] {
        let mut h = Fake::default();
        h.set_param("print_elephant_foot", &format!("{ef} mm"), "mm");
        let out = run(&mut h, "printer", json!({"mode": "pieces"})).unwrap();
        assert!(out.get("warnings").is_none(), "elephant's foot {ef}: {out}");
        assert_eq!(out["print_faces"].as_array().unwrap().len(), 12, "elephant's foot {ef}");
        let chamfer = |name: String| h.args("solid.chamfer").into_iter().find(|c| c["name"] == json!(name)).map_or(0.0, |c| c["distance"].as_f64().unwrap());
        for plate in ["Hole ladder 2-10 mm +0.2", "Press-fit ladder 5 mm -0.15 to +0.15"] {
            let (foot, hole) = (chamfer(format!("{plate} foot chamfer")), chamfer(format!("{plate} hole chamfer")));
            let want = if ef > 0.0 { ((2.0 * ef).clamp(0.3, 0.6), (1.5 * ef).clamp(0.3, 0.5)) } else { (0.0, 0.0) };
            assert!((foot - want.0).abs() < 1e-9 && (hole - want.1).abs() < 1e-9, "elephant's foot {ef}: {plate}'s chamfers are {foot} and {hole}");
            // Its bottom: the plate drawn in by the foot's chamfer, less each hole opened by its own.
            let (edges, holes): (Vec<Piece>, Vec<Piece>) = h.sketch(&format!("{plate} sketch")).unwrap().into_iter().partition(|p| !matches!(p, Piece::Circle { .. }));
            let (_, _, point) = h.print_faces.iter().find(|(body, _, _)| body == plate).unwrap();
            let at = [point[0].as_f64().unwrap(), point[1].as_f64().unwrap()];
            assert_eq!(point[2], json!(0.0));
            let depth = holes.iter().fold(clearance(&edges, at) - foot, |d, c| match c {
                Piece::Circle { c, r } => d.min((at[0] - c[0]).hypot(at[1] - c[1]) - r - hole),
                _ => d,
            });
            assert!(depth >= omicore::kit::PRINT_FACE_MARGIN, "elephant's foot {ef}: {plate}'s print face is {depth:.3} mm inside its bottom");
        }
    }
}

/// Where a sketch drawn across the part lies along Z: the XY plane, or the plane it is offset to.
fn across_z(sketch: &Value) -> f64 {
    let plane = &sketch["plane"];
    if plane["type"] == "origin" {
        return 0.0;
    }
    assert_eq!(plane["type"], "offset", "{plane}");
    plane["distance"].as_str().unwrap().parse().unwrap()
}

/// The highest a sketch's outline reaches, and the outline's points that high: its top.
fn top_of(h: &Fake, sketch: &str) -> (f64, Vec<[f64; 2]>) {
    let points: Vec<[f64; 2]> = h.sketch(sketch).unwrap_or_else(|| panic!("no sketch `{sketch}`")).iter().flat_map(|p| p.sample(0.001)).collect();
    let top = points.iter().map(|p| p[1]).fold(f64::MIN, f64::max);
    (top, points.into_iter().filter(|p| (p[1] - top).abs() < 1e-9).collect())
}

/// The support-free sampler, made when asked, holds each shape of omicore's kit (#9), sized for M3
/// hardware with the profile's compensation and layer: the teardrops and the hexagon lying down,
/// the voids opening on the bed with their ceilings on the layer grid and the screw hole hung over
/// each on four bridge layers, the blind hole's cone, and the chamfers on the bed. Print check in
/// SolidCraft finds no problem with it (a host case).
#[test]
fn the_sampler_holds_each_shape_of_the_support_free_kit() {
    use omicore::kit;
    use omicore::outline::{clearance, polygon, Piece};
    let only = json!({"mode": "pieces", "ladder": false, "press": false, "fan": false, "bridge_ladder": false, "gap_card": false, "sampler": true});
    let mut h = Fake::default();
    let out = run(&mut h, "printer", only.clone()).unwrap();
    let name = "Support-free sampler M3";
    assert_eq!(out["components"], json!([name]));
    assert_eq!(out["print_faces"], json!([name]));
    let (lh, r, r5, af) = (0.2, 1.8, 2.85, 5.9);
    let (length, width) = pieces::SAMPLER;
    let (height, zc) = (12.0, 6.0);
    assert_eq!(out["pieces"][0]["height_mm"], json!(height));
    let extrude = |label: &str| h.args("solid.extrude").into_iter().find(|e| e["name"] == json!(format!("{name} {label}"))).unwrap_or_else(|| panic!("no {label}")).clone();
    let sketch = |label: &str| h.sketches().into_iter().find(|s| s["name"] == json!(format!("{name} {label} sketch"))).unwrap_or_else(|| panic!("no {label} sketch")).clone();
    // Lying along Y through the block at mid-height: a pointed teardrop, a truncated one, half a
    // layer taller, and a hexagon with a flat on top, a bridge af/√3 long.
    for (label, x, top) in [("pointed teardrop", 58.0, zc + std::f64::consts::SQRT_2 * r + lh / 2.0), ("truncated teardrop", 70.0, zc + r5 + lh / 2.0), ("hexagon", 83.0, zc + af / 2.0)] {
        let e = extrude(label);
        assert_eq!((e["direction"].clone(), e["distance"].clone(), e["operation"].clone()), (json!("negative"), json!(width + 2.0), json!("cut")), "{label}");
        let (highest, flat) = top_of(&h, &format!("{name} {label} sketch"));
        assert!((highest - top).abs() < 1e-6, "{label}: its top is at {highest}, not {top}");
        let span = flat.iter().map(|p| p[0]).fold(f64::MIN, f64::max) - flat.iter().map(|p| p[0]).fold(f64::MAX, f64::min);
        let want = match label {
            "pointed teardrop" => 0.0,
            "truncated teardrop" => kit::teardrop_flat(r5),
            _ => kit::hex_bridge(af),
        };
        assert!((span - want).abs() < 1e-6 && flat.iter().all(|p| (p[0] - x).abs() <= want / 2.0 + 1e-6), "{label}: its top is {span} wide");
    }
    // The voids on the bed, each from under the bed up to a ceiling on the layer grid, then the four
    // bridge layers of the hanging hole, a layer each, and the screw hole on up through the top.
    for (label, ceiling) in [("counterbore", 3.6), ("nut pocket", 2.8), ("insert pocket", 6.8)] {
        assert_eq!(across_z(&sketch(label)), -1.0, "{label}");
        assert!((extrude(label)["distance"].as_f64().unwrap() - (ceiling + 1.0)).abs() < 1e-9, "{label}");
        for k in 1..=4 {
            let layer = format!("{label} bridge {k}");
            let z = across_z(&sketch(&layer));
            assert!((z - (ceiling + lh * f64::from(k - 1))).abs() < 1e-9 && (z / lh - (z / lh).round()).abs() < 1e-9, "{layer} at {z}");
            assert_eq!(extrude(&layer)["distance"], json!(lh), "{layer}");
        }
        let hole = format!("{label} screw hole");
        assert!((across_z(&sketch(&hole)) - (ceiling + 4.0 * lh)).abs() < 1e-9, "{hole}");
        let drawn = h.sketch(&format!("{name} {hole} sketch")).unwrap();
        assert!(matches!(&drawn[..], [Piece::Circle { r: radius, .. }] if (radius - r).abs() < 1e-9), "{hole}: {drawn:?}");
    }
    // The blind hole: turned about its axis, 6 mm up from the bed, then a 90° cone as high as its
    // radius.
    let revolve = h.args("solid.revolve").into_iter().find(|e| e["name"] == json!(format!("{name} blind hole"))).unwrap();
    assert_eq!((revolve["operation"].clone(), revolve["axis"]["dir"].clone()), (json!("cut"), json!([0.0, 0.0, 1.0])));
    let (apex, _) = top_of(&h, &format!("{name} blind hole sketch"));
    assert!((apex - (6.0 + kit::end_cone_height(r))).abs() < 1e-9);
    // The chamfers on the bed: round the foot, and round the three round mouths and the hexagon's.
    let chamfer = |label: &str| h.args("solid.chamfer").into_iter().find(|c| c["name"] == json!(format!("{name} {label}"))).unwrap().clone();
    assert_eq!((chamfer("foot chamfer")["distance"].clone(), chamfer("foot chamfer")["edges"].as_array().unwrap().len()), (json!(0.4), 4));
    assert_eq!((chamfer("mouth chamfer")["distance"].clone(), chamfer("mouth chamfer")["edges"].as_array().unwrap().len()), (json!(0.3), 9));
    // Its print face lies deep in its bottom, clear of the foot's chamfer and of every mouth's, at
    // any elephant's foot.
    for ef in [0.0f64, 0.2, 2.0] {
        let mut h = Fake::default();
        h.set_param("print_elephant_foot", &format!("{ef} mm"), "mm");
        run(&mut h, "printer", only.clone()).unwrap();
        let (foot, mouth) = if ef > 0.0 { ((2.0 * ef).clamp(0.3, 0.6), (1.5 * ef).clamp(0.3, 0.5)) } else { (0.0, 0.0) };
        let (_, _, point) = h.print_faces.iter().find(|(body, _, _)| body == name).unwrap();
        let at = [point[0].as_f64().unwrap(), point[1].as_f64().unwrap()];
        let bottom = [polygon(&[[foot, foot], [length - foot, foot], [length - foot, width - foot], [foot, width - foot]])];
        let mut depth = clearance(&bottom, at);
        for label in ["counterbore", "nut pocket", "insert pocket"] {
            depth = depth.min(-clearance(&h.sketch(&format!("{name} {label} sketch")).unwrap(), at) - mouth);
        }
        depth = depth.min((at[0] - 46.0).hypot(at[1] - width / 2.0) - r - mouth);
        assert!(depth >= kit::PRINT_FACE_MARGIN, "elephant's foot {ef}: the sampler's print face is {depth:.3} mm inside its bottom");
    }
    // It is made only when asked: the pieces by default are the five that tune the profile.
    let mut h = Fake::default();
    assert_eq!(run(&mut h, "printer", json!({"mode": "pieces"})).unwrap()["components"].as_array().unwrap().len(), 5);
    assert!(!h.features().iter().any(|f| f.starts_with(name)));
}

#[test]
fn no_test_piece_is_refused_before_anything() {
    let mut h = Fake::default();
    let none = json!({"mode": "pieces", "ladder": false, "press": false, "fan": false, "bridge_ladder": false, "gap_card": false});
    assert!(matches!(run(&mut h, "printer", none), Err(Failure::Input("ladder", _))));
    assert!(h.names().is_empty());
}

// ---- fastener -------------------------------------------------------------------------------

fn holes(h: &Fake) -> Vec<&Value> {
    h.args("solid.hole")
}

/// The run hides nothing (#59): every sketch it drew is the profile of an extrude or a revolve
/// after it, which SolidCraft hides it for, and it hides no Sketches folder, which would hide the
/// user's own sketches in it too.
fn hides_only_its_own_sketches(h: &Fake) {
    assert!(h.args("browser.visibility").is_empty(), "{:?}", h.args("browser.visibility"));
    for drawn in h.sketches() {
        let i = h.timeline.iter().position(|f| f.kind == "sketch" && json!(f.name) == drawn["name"]).unwrap();
        let used = h.timeline[i + 1..].iter().any(|f| matches!(f.kind.as_str(), "solid.extrude" | "solid.revolve") && f.args["sketch"] == json!(h.timeline[i].id));
        assert!(used, "the sketch {} is the profile of no extrude or revolve after it, so SolidCraft would show it", drawn["name"]);
    }
}

#[test]
fn a_clearance_hole_from_the_top_is_solidcrafts_hole_with_a_bevel() {
    let mut h = plate();
    let out = run(&mut h, "fastener", json!({"faces": [face("Plate", [10.0, 10.0, 16.0])]})).unwrap();
    assert_eq!(holes(&h), [&json!({"position": [10.0, 10.0, 16.0], "diameter": 3.6, "targets": ["Plate"], "name": "M3 clearance hole", "type": "countersink", "cs_diameter": 4.4, "cs_angle": 90.0})]);
    // Through to the bed: the chamfer where it comes out, turned about the hole's axis.
    let revolve = h.args("solid.revolve")[0];
    assert_eq!((revolve["axis"].clone(), revolve["name"].clone()), (json!({"origin": [10.0, 10.0, 16.0], "dir": [0.0, 0.0, -1.0]}), json!("M3 clearance hole exit chamfer")));
    assert_eq!(out["picks"][0]["facing"], json!("up"));
    assert_eq!(out["picks"][0]["thickness_mm"], json!(16.0));
    assert_eq!(out["hole"], json!({"diameter_mm": 3.6, "depth_mm": "through"}));
    assert_eq!(out["holes"], json!(1));
    // Its sketch is the design's own, naming no component, and hides itself behind its revolve.
    assert!(h.sketches().iter().all(|s| s.get("component").is_none()));
    hides_only_its_own_sketches(&h);
}

#[test]
fn a_counterbore_on_the_bed_lands_on_the_layer_grid_with_bridge_layers() {
    let mut h = plate();
    let out = run(&mut h, "fastener", json!({"type": "counterbore", "faces": [face("Plate", [25.0, 10.0, 0.0])]})).unwrap();
    let hole = holes(&h)[0];
    assert_eq!((hole["type"].clone(), hole["cb_diameter"].clone(), hole["cb_depth"].clone(), hole["bridge"].clone()), (json!("counterbore"), json!(6.7), json!(3.6), json!(0.2)));
    assert_eq!(out["picks"][0]["facing"], json!("down"));
    // Its mouth on the bed takes the larger of the bevel and the bed chamfer, turned.
    assert_eq!(h.args("solid.revolve").len(), 1);
    // A pan head's counterbore, and a sacrificial layer instead of bridges.
    let mut h = plate();
    run(&mut h, "fastener", json!({"type": "counterbore", "head": "pan", "bridges": "sacrificial", "faces": [face("Plate", [25.0, 10.0, 0.0])]})).unwrap();
    assert_eq!(holes(&h)[0], &json!({"position": [25.0, 10.0, 0.0], "diameter": 7.2, "depth": 3.2, "targets": ["Plate"], "name": "M3 counterbore"}));
}

#[test]
fn a_nut_trap_on_the_bed_hangs_its_hole_on_four_layers() {
    let mut h = plate();
    let out = run(&mut h, "fastener", json!({"type": "nut", "faces": [face("Plate", [10.0, 30.0, 0.0])]})).unwrap();
    let extrudes = h.args("solid.extrude");
    let names: Vec<&str> = extrudes.iter().map(|e| e["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["M3 nut trap", "M3 nut trap bridge 1", "M3 nut trap bridge 2", "M3 nut trap bridge 3", "M3 nut trap bridge 4", "M3 nut trap bed relief"]);
    assert!(extrudes.iter().all(|e| e["direction"] == "negative" && e["operation"] == "cut" && e["targets"] == json!(["Plate"])));
    // The layers stack from the pocket's top, on the 0.2 mm grid.
    let distances: Vec<f64> = extrudes[1..5].iter().map(|e| e["distance"].as_f64().unwrap()).collect();
    assert_eq!(distances, [0.2, 0.2, 0.2, 0.2]);
    let planes: Vec<f64> = h.sketches()[1..5].iter().map(|s| s["plane"]["plane"]["origin"][2].as_f64().unwrap()).collect();
    assert_eq!(planes, [2.8, 3.0, 3.2, 3.4]);
    assert_eq!(out["hole"]["pocket_mm"]["across_flats"], json!(5.9));
    assert_eq!(out["hardware"], json!(["1 × M3 nut (ISO 4032)", "1 × M3 screw"]));
}

#[test]
fn a_hole_in_a_wall_is_a_teardrop_cut_through() {
    let mut h = plate();
    let out = run(&mut h, "fastener", json!({"size": "M5", "faces": [face("Plate", [10.0, 0.0, 8.0])]})).unwrap();
    assert!(holes(&h).is_empty(), "no round hole lying down");
    let extrude = h.args("solid.extrude")[0];
    assert_eq!(extrude["through_all"], json!(true));
    // The sketch lies on the wall, its y up, so the teardrop's tip points up.
    let sketch = h.sketches()[0];
    assert_eq!(sketch["plane"]["plane"], json!({"origin": [10.0, 0.0, 8.0], "x_dir": [1.0, 0.0, 0.0], "y_dir": [0.0, 0.0, 1.0]}));
    let top = sketch["sketch"]["points"].as_array().unwrap().iter().map(|p| p["pos"][1].as_f64().unwrap()).fold(f64::MIN, f64::max);
    assert!((top - (2.85 + 0.1)).abs() < 1e-6, "a truncated teardrop, raised half a layer: {top}");
    assert_eq!(out["picks"][0]["facing"], json!("side"));
}

#[test]
fn inserts_pilots_threads_and_slots_take_their_sizes_from_the_tables() {
    let cases = [
        (json!({"type": "insert"}), json!({"position": [40.0, 30.0, 16.0], "diameter": 4.2, "depth": 6.7, "targets": ["Plate"], "name": "M3 insert pocket"})),
        (json!({"type": "pilot"}), json!({"position": [40.0, 30.0, 16.0], "diameter": 2.45, "depth": 7.5, "targets": ["Plate"], "name": "PT 3.0 pilot", "type": "counterbore", "cb_diameter": 3.35, "cb_depth": 1.0})),
        (json!({"type": "tapped", "thread": "M8"}), json!({"position": [40.0, 30.0, 16.0], "diameter": 6.8, "targets": ["Plate"], "name": "M8 thread", "type": "countersink", "cs_diameter": 9.25, "cs_angle": 90.0, "thread": "M8", "modeled": true})),
    ];
    for (params, want) in cases {
        let mut h = plate();
        let mut params = params;
        params["faces"] = json!([face("Plate", [40.0, 30.0, 16.0])]);
        run(&mut h, "fastener", params.clone()).unwrap();
        assert_eq!(holes(&h)[0], &want, "{params}");
    }
    // An insert from the bed: a 90° cone at its end and the bed chamfer.
    let mut h = plate();
    let out = run(&mut h, "fastener", json!({"type": "insert", "insert": "m4x8.1", "faces": [face("Plate", [40.0, 30.0, 0.0])]})).unwrap();
    assert_eq!((holes(&h)[0]["type"].clone(), holes(&h)[0]["tip_angle"].clone(), holes(&h)[0]["diameter"].clone()), (json!("drilled"), json!(90.0), json!(5.9)));
    assert_eq!(out["insert_iron"], json!("245 °C for PETG"));
    assert_eq!(out["hardware"], json!(["1 × heat-set insert M4 × 8.1 (CNC Kitchen, Ruthex)", "1 × M4 screw"]));
    // A slot along X on the top: a stadium, through.
    let mut h = plate();
    run(&mut h, "fastener", json!({"type": "slot", "length": 8, "faces": [face("Plate", [40.0, 30.0, 16.0])]})).unwrap();
    let sketch = h.sketches()[0];
    let xs: Vec<f64> = sketch["sketch"]["points"].as_array().unwrap().iter().map(|p| p["pos"][0].as_f64().unwrap()).collect();
    assert!(xs.iter().any(|x| (x - 4.0).abs() < 1e-9) && xs.iter().any(|x| (x + 4.0).abs() < 1e-9));
    assert_eq!(h.args("solid.extrude")[0]["through_all"], json!(true));
}

#[test]
fn a_nut_slid_in_from_the_side_runs_to_the_nearest_side() {
    let mut h = plate();
    let out = run(&mut h, "fastener", json!({"type": "nut", "entry": "slot", "nut_depth": 3, "faces": [face("Plate", [25.0, 50.0, 16.0])]})).unwrap();
    // The nearest side is +Y, 10 mm away: the slot runs a millimetre past it.
    assert_eq!(out["hole"]["slot_mm"], json!({"width": 6.0, "height": 2.8, "from": 3.0, "length": 11.0}));
    let slot = h.sketches()[0];
    assert_eq!(slot["plane"]["plane"]["origin"], json!([25.0, 50.0, 13.0]));
    let ys: Vec<f64> = slot["sketch"]["points"].as_array().unwrap().iter().map(|p| p["pos"][1].as_f64().unwrap()).collect();
    assert!(ys.iter().any(|y| (y - 11.0).abs() < 1e-9), "{ys:?}");
    // The bridge layers over the slot lie between it and the face.
    let layers: Vec<f64> = h.sketches()[1..5].iter().map(|s| s["plane"]["plane"]["origin"][2].as_f64().unwrap()).collect();
    assert_eq!(layers, [13.2, 13.4, 13.6, 13.8]);
    assert_eq!(out["warnings"].as_array().unwrap().len(), 1, "a 6 mm ceiling is over the 5 mm bridge");
    // Asked to run -X, it does.
    let mut h = plate();
    let out = run(&mut h, "fastener", json!({"type": "nut", "entry": "slot", "slot_to": "-x", "faces": [face("Plate", [25.0, 30.0, 16.0])]})).unwrap();
    assert_eq!(out["hole"]["slot_mm"]["length"], json!(26.0));
    // Along the screw, it can't.
    let mut h = plate();
    assert!(matches!(run(&mut h, "fastener", json!({"type": "nut", "entry": "slot", "slot_to": "+z", "faces": [face("Plate", [25.0, 30.0, 16.0])]})), Err(Failure::Input("slot_to", _))));
}

#[test]
fn patterns_are_solidcrafts_own_and_start_at_their_first_hole() {
    let mut h = plate();
    let out = run(&mut h, "fastener", json!({"pattern": "grid", "columns": 3, "rows": 2, "pitch_x": 10, "pitch_y": 8, "faces": [face("Plate", [45.0, 30.0, 16.0])]})).unwrap();
    assert_eq!(holes(&h)[0]["position"], json!([35.0, 26.0, 16.0]), "the grid's corner");
    let pattern = h.args("solid.pattern.rectangular")[0];
    assert_eq!(
        pattern,
        &json!({"features": ["M3 clearance hole", "M3 clearance hole exit chamfer"], "name": "M3 clearance hole pattern", "dir1": [1.0, 0.0, 0.0], "count1": 3, "spacing1": 10.0, "dir2": [0.0, 1.0, 0.0], "count2": 2, "spacing2": 8.0})
    );
    assert_eq!(out["holes"], json!(6));
    assert_eq!(out["hardware"], json!(["6 × M3 screw, with a nut, an insert or a thread on the other side"]));
    // Every hole was checked to land on the picked face.
    assert_eq!(h.args("inspect.classify_points").last().unwrap()["points"].as_array().unwrap().len(), 6);
    // A circle: the first hole at its angle, the pattern about the pick, square to the face.
    let mut h = plate();
    run(&mut h, "fastener", json!({"pattern": "circle", "count": 4, "radius": 10, "start": 90, "faces": [face("Plate", [45.0, 30.0, 16.0])]})).unwrap();
    assert_eq!(holes(&h)[0]["position"], json!([45.0, 40.0, 16.0]));
    let circle = h.args("solid.pattern.circular")[0];
    assert_eq!((circle["axis"].clone(), circle["count"].clone()), (json!({"origin": [45.0, 30.0, 16.0], "dir": [0.0, 0.0, 1.0]}), json!(4)));
    // A grid that runs off the face is refused before anything is cut.
    let mut h = plate();
    let off = run(&mut h, "fastener", json!({"pattern": "grid", "columns": 5, "pitch_x": 30, "faces": [face("Plate", [45.0, 30.0, 16.0])]}));
    assert!(matches!(off, Err(Failure::Input("pattern", _))), "{off:?}");
    assert!(edits(&h).is_empty(), "{:?}", h.names());
}

#[test]
fn each_hole_of_a_pattern_is_measured_where_it_is() {
    // A 3 x 2 grid of M3 nut traps 10 apart round (45, 30) on the plate's top, slid in from +X:
    // the column at x = 35 is 55 mm from that side, the pick 45. One slot is copied to every hole,
    // so it runs from each to a millimetre past the side from the farthest: 56 mm.
    let mut h = plate();
    let out = run(&mut h, "fastener", json!({"type": "nut", "entry": "slot", "slot_to": "+x", "nut_depth": 3, "pattern": "grid", "columns": 3, "rows": 2, "pitch_x": 10, "faces": [face("Plate", [45.0, 30.0, 16.0])]})).unwrap();
    assert_eq!(out["hole"]["slot_mm"]["length"], json!(56.0));
    let slot = h.sketches()[0];
    assert_eq!(slot["plane"]["plane"]["origin"], json!([35.0, 25.0, 13.0]), "the first hole's");
    let reach = slot["sketch"]["points"].as_array().unwrap().iter().map(|p| p["pos"][0].as_f64().unwrap()).fold(f64::MIN, f64::max);
    assert!(35.0 + reach >= 91.0 - 1e-9, "the first hole's slot ends at x = {}", 35.0 + reach);
    // A plate 16 thick for x < 60 and 8 beyond, its steps below: four M3 x 5.7 insert pockets from
    // the bed round a 20 mm circle about (45, 30), whose middle stands on 16 mm of part. The one at
    // x = 65 has 8 mm over it, too little for its 6.7 mm, its cone and a layer: refused, by name.
    let stepped = [[0.0, 0.0], [90.0, 0.0], [90.0, 8.0], [60.0, 8.0], [60.0, 16.0], [0.0, 16.0]];
    let (p, t) = upright(&stepped, 60.0);
    let mut h = Fake::default();
    h.add_mesh("Step", 0, p, t, vec![]);
    match run(&mut h, "fastener", json!({"type": "insert", "pattern": "circle", "count": 4, "radius": 20, "faces": [face("Step", [45.0, 30.0, 0.0])]})) {
        Err(Failure::Input("faces", why)) => assert!(why.starts_with("the hole at [65.0, 30.0, 0.0]") && why.contains("8.00 mm thick"), "{why}"),
        other => panic!("{other:?}"),
    }
    assert!(edits(&h).is_empty(), "{:?}", h.names());
    // A plate with a notch 8 tall under x = 60 to 80: a row of three clearance holes 20 apart from the
    // top, the last over the notch, comes out there, not on the bed as the others do and get the
    // bed's chamfer: copies of one hole can't be both, so it is refused.
    let notched = [[0.0, 0.0], [60.0, 0.0], [60.0, 8.0], [80.0, 8.0], [80.0, 0.0], [90.0, 0.0], [90.0, 16.0], [0.0, 16.0]];
    let (p, t) = upright(&notched, 60.0);
    let mut h = Fake::default();
    h.add_mesh("Notched", 0, p, t, vec![]);
    match run(&mut h, "fastener", json!({"pattern": "grid", "columns": 3, "rows": 1, "pitch_x": 20, "faces": [face("Notched", [45.0, 30.0, 16.0])]})) {
        Err(Failure::Input("pattern", why)) => assert!(why.contains("16.00 mm") && why.contains("8.00 mm") && why.contains("[65.0, 30.0, 16.0]"), "{why}"),
        other => panic!("{other:?}"),
    }
    // Clear of the notch, the row is made, each hole with the bed's chamfer.
    let out = run(&mut h, "fastener", json!({"pattern": "grid", "columns": 3, "rows": 1, "pitch_x": 20, "faces": [face("Notched", [30.0, 30.0, 16.0])]})).unwrap();
    assert_eq!(out["holes"], json!(3));
}

#[test]
fn a_narrow_gap_under_the_face_is_where_the_part_ends() {
    // A plate 600 x 60 x 16 with a gap 2 mm tall inside it, 5 mm under its top: an insert's pocket,
    // 6.7 mm deep, would break into it. Points sampled along the axis 2.4 mm apart, as far as the
    // plate's box reaches, stepped over the gap; the body's shape does not.
    let outer = mesh::cuboid([0.0; 3], [600.0, 60.0, 16.0]);
    let mut gap = mesh::cuboid([10.0, 10.0, 9.0], [590.0, 50.0, 11.0]);
    for t in gap.t.iter_mut() {
        t.swap(1, 2);
    }
    let hollow = mesh::join(&[outer, gap]);
    let mut h = Fake::default();
    h.add_mesh("Plate", 0, hollow.p, hollow.t, vec![]);
    match run(&mut h, "fastener", json!({"type": "insert", "faces": [face("Plate", [300.0, 30.0, 16.0])]})) {
        Err(Failure::Input("faces", why)) => assert!(why.contains("5.00 mm thick"), "{why}"),
        other => panic!("{other:?}"),
    }
    assert!(edits(&h).is_empty(), "{:?}", h.names());
    // A clearance hole goes through, and the reply says how much part there is above the gap.
    let out = run(&mut h, "fastener", json!({"faces": [face("Plate", [300.0, 30.0, 16.0])]})).unwrap();
    assert_eq!(out["picks"][0]["thickness_mm"], json!(5.0));
}

#[test]
fn several_picks_make_several_holes_with_names_of_their_own() {
    let mut h = plate();
    let out = run(&mut h, "fastener", json!({"faces": [face("Plate", [10.0, 10.0, 16.0]), face("Plate", [80.0, 50.0, 16.0])]})).unwrap();
    let names: Vec<&str> = holes(&h).iter().map(|a| a["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["M3 clearance hole 1", "M3 clearance hole 2"]);
    assert_eq!(out["holes"], json!(2));
    // A second run keeps clear of the first's names.
    let out = run(&mut h, "fastener", json!({"faces": [face("Plate", [30.0, 10.0, 16.0])]})).unwrap();
    assert_eq!(out["picks"][0]["features"][0], json!("M3 clearance hole (2)"));
}

#[test]
fn a_body_in_a_placed_component_is_drilled_in_its_component() {
    let mut h = Fake::default();
    // A bracket drawn about its own origin, placed 100 along X and 50 along Y.
    let (bracket, occurrence) = h.add_component("Bracket", Some(vec![1.0, 0.0, 0.0, 100.0, 0.0, 1.0, 0.0, 50.0, 0.0, 0.0, 1.0, 0.0]));
    h.add_block("Bracket", bracket, [100.0, 50.0, 0.0], [140.0, 70.0, 10.0]);
    // A sketch of the user's own in the bracket, beside the body.
    h.run("timeline.add", json!({"feature": {"name": "Bracket outline", "component": bracket}})).unwrap();
    h.forget_calls();
    run(&mut h, "fastener", json!({"type": "nut", "faces": [face("Bracket", [110.0, 60.0, 10.0])]})).unwrap();
    // Activated through its placement, built, then the design itself again.
    let activations = h.args("component.activate");
    assert_eq!(activations, [&json!({"component": bracket, "occurrence": occurrence}), &json!({"component": 0})]);
    // From a plugin, SolidCraft 0.51.2's solid.hole can't drill a body placed away from the
    // origin: the hole is turned instead, about its axis in the world, from a sketch in the
    // component's own frame, as the pocket is.
    assert!(holes(&h).is_empty());
    assert_eq!(h.args("solid.revolve")[0]["axis"], json!({"origin": [110.0, 60.0, 10.0], "dir": [0.0, 0.0, -1.0]}));
    assert!(h.sketches().iter().all(|s| s["component"] == json!(bracket)));
    // Its sketches hide themselves behind their cuts; the bracket's Sketches folder, and the
    // user's outline in it, stay as they were.
    hides_only_its_own_sketches(&h);
    assert!(h.timeline.iter().any(|f| f.name == "Bracket outline"));
    let pocket = h.sketches()[1];
    assert_eq!((pocket["name"].clone(), pocket["plane"]["plane"]["origin"].clone()), (json!("M3 nut trap pocket sketch"), json!([10.0, 10.0, 10.0])));
    // In the design itself, or a component where it was made, solid.hole drills.
    let mut h = Fake::default();
    let (part, _) = h.add_component("Part", None);
    h.add_block("Part", part, [0.0, 0.0, 0.0], [40.0, 20.0, 10.0]);
    run(&mut h, "fastener", json!({"faces": [face("Part", [10.0, 10.0, 10.0])]})).unwrap();
    assert_eq!(holes(&h)[0]["position"], json!([10.0, 10.0, 10.0]));
}

#[test]
fn a_bodys_print_face_sets_which_way_is_up() {
    let mut h = plate();
    // Printed standing on its -Y face: the top face is a wall, so its hole is a teardrop.
    h.run("body.print_face", json!({"body": "Plate", "point": [45.0, 0.0, 8.0]})).unwrap();
    h.forget_calls();
    let out = run(&mut h, "fastener", json!({"faces": [face("Plate", [45.0, 30.0, 16.0])]})).unwrap();
    assert_eq!((out["picks"][0]["facing"].clone(), out["picks"][0]["print_up"].clone()), (json!("side"), json!([0.0, 1.0, 0.0])));
    assert!(holes(&h).is_empty());
    let sketch = h.sketches()[0];
    assert_eq!(sketch["plane"]["plane"]["y_dir"], json!([0.0, 1.0, 0.0]), "the teardrop's tip points up the print");
    // Its +Y face looks up: a plain hole there, which comes out on the bed.
    let out = run(&mut h, "fastener", json!({"faces": [face("Plate", [45.0, 60.0, 8.0])]})).unwrap();
    assert_eq!(out["picks"][0]["facing"], json!("up"));
    assert_eq!(out["picks"][0]["features"][1], json!("M3 clearance hole (2) exit chamfer"));
}

#[test]
fn holes_that_would_not_print_or_fit_are_refused_before_anything_changes() {
    for (params, field) in [
        // A printed thread lying in a wall.
        (json!({"type": "tapped", "faces": [face("Plate", [10.0, 0.0, 8.0])]}), "faces"),
        // A point off the body, and a body the design lacks.
        (json!({"faces": [face("Plate", [10.0, 10.0, 20.0])]}), "faces"),
        (json!({"faces": [face("Lid", [10.0, 10.0, 16.0])]}), "faces"),
        // A pick that is not a face.
        (json!({"faces": [{"type": "edge", "body": "Plate", "point": [0.0, 0.0, 0.0]}]}), "faces"),
        // A DIN 557 square nut under M5, a custom insert whose hole is its outside.
        (json!({"type": "nut", "nut": "din557", "faces": [face("Plate", [10.0, 10.0, 16.0])]}), "nut"),
        (json!({"type": "insert", "insert": "custom", "ins_hole": 5, "ins_outer": 4.6, "faces": [face("Plate", [10.0, 10.0, 16.0])]}), "ins_hole"),
        // An insert too long for the part, a counterbore deeper than it.
        (json!({"type": "insert", "insert": "m6x12.7", "faces": [face("Plate", [10.0, 10.0, 16.0])], "depth": 20}), "faces"),
        // Too many picks.
        (json!({"faces": vec![face("Plate", [10.0, 10.0, 16.0]); 9]}), "faces"),
        // A blind slot from below wider than the bridge limit.
        (json!({"type": "slot", "size": "M6", "depth": 5, "faces": [face("Plate", [40.0, 30.0, 0.0])]}), "depth"),
    ] {
        let mut h = plate();
        match run(&mut h, "fastener", params.clone()) {
            Err(Failure::Input(f, _)) => assert_eq!(f, field, "{params}"),
            other => panic!("{params}: {other:?}"),
        }
        assert!(edits(&h).is_empty(), "{params}: {:?}", h.names());
    }
    // TPU holds no insert, and a pilot needs a material EJOT's table has.
    let mut h = plate();
    h.set_param("print_material", "TPU", "text");
    assert!(matches!(run(&mut h, "fastener", json!({"type": "insert", "faces": [face("Plate", [10.0, 10.0, 16.0])]})), Err(Failure::Input("type", _))));
    assert!(matches!(run(&mut h, "fastener", json!({"type": "pilot", "faces": [face("Plate", [10.0, 10.0, 16.0])]})), Err(Failure::Input("screw", _))));
}

#[test]
fn eight_picks_of_the_heaviest_hole_stay_within_a_runs_host_calls() {
    // Nut traps from the bed, carried on bridge layers, in grids: the most commands a run sends.
    let mut h = plate();
    let picks: Vec<Value> = (0..8).map(|k| face("Plate", [10.0 + 10.0 * f64::from(k), 30.0, 0.0])).collect();
    run(&mut h, "fastener", json!({"type": "nut", "pattern": "grid", "columns": 1, "rows": 2, "pitch_y": 12, "faces": picks})).unwrap();
    assert!(h.calls.len() <= 240, "{} host calls; a run has 256", h.calls.len());
}

#[test]
fn every_kind_of_hole_builds_in_every_orientation() {
    let kinds = [
        json!({"type": "clearance"}),
        json!({"type": "counterbore", "head": "button"}),
        json!({"type": "countersink", "csk": "iso10642"}),
        json!({"type": "insert", "insert": "m3x3"}),
        json!({"type": "nut", "nut": "din562"}),
        json!({"type": "nut", "entry": "slot"}),
        json!({"type": "pilot", "screw": "metric"}),
        json!({"type": "tapped"}),
        json!({"type": "slot", "slot_axis": "z"}),
    ];
    // The top, the bottom on the bed, and a wall.
    let spots = [[45.0, 30.0, 16.0], [45.0, 30.0, 0.0], [45.0, 0.0, 8.0]];
    for kind in &kinds {
        for spot in spots {
            let mut params = kind.clone();
            params["faces"] = json!([face("Plate", spot)]);
            let mut h = plate();
            let out = run(&mut h, "fastener", params.clone());
            let wall = spot[1] == 0.0;
            // A printed thread can't lie in a wall; a slot runs along Z, the screw's axis, on the
            // top and the bottom.
            let refused = (kind["type"] == "tapped" && wall) || (kind["type"] == "slot" && !wall);
            assert_eq!(out.is_err(), refused, "{params}: {out:?}");
            if let Ok(out) = out {
                assert_eq!(out["holes"], json!(1), "{params}");
                assert!(!out["picks"][0]["features"].as_array().unwrap().is_empty(), "{params}");
                hides_only_its_own_sketches(&h);
            }
        }
    }
}

// ---- print-check -----------------------------------------------------------------------------

/// A profile drawn in XZ (x along X, y up Z) pushed `depth` along Y, as a mesh body's corners and
/// triangles.
fn upright(outline: &[[f64; 2]], depth: f64) -> (Vec<[f64; 3]>, Vec<[u32; 3]>) {
    let m = mesh::prism(outline, 0.0, depth);
    (m.p.iter().map(|q| [q[0], q[2], q[1]]).collect(), m.t.iter().map(|t| [t[0], t[2], t[1]]).collect())
}

/// A wall 5 thick and 30 tall with a shelf 20 long and 4 thick sticking out at 20 up.
const SHELF: [[f64; 2]; 8] = [[0.0, 0.0], [5.0, 0.0], [5.0, 20.0], [25.0, 20.0], [25.0, 24.0], [5.0, 24.0], [5.0, 30.0], [0.0, 30.0]];

fn shelf() -> Fake {
    let mut h = Fake::default();
    let (p, t) = upright(&SHELF, 10.0);
    h.add_mesh("Shelf", 0, p, t, vec![]);
    h
}

#[test]
fn a_box_prints_without_support_and_the_check_changes_nothing() {
    let mut h = plate();
    let out = run(&mut h, "print-check", json!({})).unwrap();
    let body = &out["bodies"][0];
    assert_eq!((body["body"].clone(), body["status"].clone(), body["errors"].clone()), (json!("Plate"), json!("prints without support"), json!(0)));
    assert_eq!(body["standing"], json!("+Z: it has no print face"));
    assert_eq!(out["passed"], json!(true));
    // Its convention, and the slicers' settings that match the profile's limit.
    assert!(out["convention"].as_str().unwrap().contains("from vertical"));
    assert_eq!(out["slicers"], json!({"cura_support_overhang_angle_deg": 46.4, "prusa_orca_bambu_support_threshold_deg": 43.6}));
    // It reads only, and says so in the Messages panel.
    assert!(edits(&h).iter().all(|c| matches!(*c, "plugin.preview" | "model.mesh")), "{:?}", edits(&h));
    assert_eq!(h.messages, [(omicore::Level::Info, "Plate: prints without support, standing on +Z: it has no print face".to_string())]);
}

#[test]
fn a_shelf_needs_support_and_the_best_way_up_lays_it_on_its_side() {
    let mut h = shelf();
    let out = run(&mut h, "print-check", json!({})).unwrap();
    let body = &out["bodies"][0];
    assert_eq!((body["status"].clone(), out["passed"].clone()), (json!("needs support"), json!(false)));
    let problem = &body["problems"][0];
    assert_eq!((problem["kind"].clone(), problem["severity"].clone()), (json!("shelf"), json!("error")));
    assert_eq!(problem["area_mm2"], json!(200.0));
    // Each problem says where: a point on it and the box round it.
    assert_eq!((problem["box"]["min"][2].clone(), problem["box"]["max"][0].clone()), (json!(20.0), json!(25.0)));
    // Turning it is the first fix, with how much better it prints so.
    let fixes: Vec<&str> = problem["fixes"].as_array().unwrap().iter().map(|f| f.as_str().unwrap()).collect();
    assert!(fixes[0].starts_with("turn 90° about") && fixes[0].contains("cost"), "{fixes:?}");
    assert!(fixes.iter().any(|f| f.contains("gusset")));
    assert!(body["ways_up"].as_array().unwrap().len() >= 2);
    assert!(h.messages.iter().any(|(l, m)| *l == omicore::Level::Error && m.starts_with("Shelf: needs support")));
    // The best way up: on its side, and marked so when asked.
    let mut h = shelf();
    let out = run(&mut h, "print-check", json!({"up": "best", "set_face": true})).unwrap();
    let body = &out["bodies"][0];
    assert_eq!(body["status"], json!("prints without support"), "{body}");
    assert!(body["up"][1].as_f64().unwrap().abs() > 0.99, "it lies on a face square to Y: {}", body["up"]);
    let marked = h.args("body.print_face");
    assert_eq!(marked.len(), 1);
    assert_eq!(marked[0]["point"][1].as_f64().unwrap().abs() % 10.0, 0.0, "on its front or its back: {}", marked[0]);
    assert!(body["print_face_set"].is_string());
    assert_eq!(out["print_faces"], json!(["Shelf"]));
}

#[test]
fn a_print_face_on_an_extruded_bodys_cap_sets_the_way_it_stands() {
    // A slab 90 x 60 x 16 extruded along +X from a sketch on YZ, marked to print on its low cap,
    // its -X end: print-check stands it there, +X up, and Fastener drills its top as a wall.
    let mut h = Fake::default();
    extruded(&mut h, "Slab", ([0.0; 3], [90.0, 60.0, 16.0]), ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]), "low", [0.0, 30.0, 8.0]);
    let out = run(&mut h, "print-check", json!({})).unwrap();
    let body = &out["bodies"][0];
    assert_eq!((body["up"].clone(), body["height_mm"].clone()), (json!([1.0, 0.0, 0.0]), json!(90.0)), "{body}");
    assert!(body["standing"].as_str().unwrap().starts_with("its print face F"), "{body}");
    let out = run(&mut h, "fastener", json!({"faces": [face("Slab", [45.0, 30.0, 16.0])]})).unwrap();
    assert_eq!((out["picks"][0]["facing"].clone(), out["picks"][0]["print_up"].clone()), (json!("side"), json!([1.0, 0.0, 0.0])));
    // Marked on its high cap, its +X end, it stands upside down from that: -X up.
    let mut h = Fake::default();
    extruded(&mut h, "Slab", ([0.0; 3], [90.0, 60.0, 16.0]), ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]), "high", [90.0, 30.0, 8.0]);
    assert_eq!(run(&mut h, "print-check", json!({})).unwrap()["bodies"][0]["up"], json!([-1.0, 0.0, 0.0]));
    // A beam extruded along +Y, marked on its low cap, its -Y side: split slides its dovetail along
    // the way it prints, so the pieces print standing so, +Y up.
    let mut h = Fake::default();
    extruded(&mut h, "Beam", ([0.0; 3], [400.0, 60.0, 40.0]), ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]), "low", [200.0, 0.0, 20.0]);
    let out = run(&mut h, "split", json!({"body": body_pick("Beam"), "joint": "dovetail"})).unwrap();
    for p in out["pieces"].as_array().unwrap() {
        assert_eq!(p["up"], json!([0.0, 1.0, 0.0]), "{p}");
    }
}

/// A slab 60 x 90 x 16 swept along -Y from a sketch on XZ whose profile runs (0, 0), (60, 0),
/// (60, 16), (0, 16): its lines l1 along the bottom, l2 up the +X side, l3 along the top and l4 down
/// the -X side. A mesh body `Slab`, the extrude's, whose faces `model.faces` lists as `faces` gives
/// them (each its name, outward normal and a point on it), marked to print on its +X side by the
/// name `print_face`, `{F}` standing for the extrude's `F<id>`.
fn swept_slab(faces: &[(&str, [f64; 3], [f64; 3])], print_face: &str) -> Fake {
    use omicore::sketch::{Plane, Sketch};
    let mut h = Fake::default();
    let profile = Sketch::of("Slab profile", Plane::Custom { origin: [0.0; 3], x: [1.0, 0.0, 0.0], y: [0.0, 0.0, 1.0] }, &[omicore::outline::Piece::Line(vec![[0.0, 0.0], [60.0, 0.0], [60.0, 16.0], [0.0, 16.0], [0.0, 0.0]])]);
    let sketch = h.run("timeline.add", json!({"feature": profile.feature(0)})).unwrap()["feature"].clone();
    let made = h.run("solid.extrude", json!({"sketch": sketch, "distance": 90, "operation": "new", "name": "Slab", "body_name": "Slab"})).unwrap();
    let f = format!("F{}", made["feature"].as_u64().unwrap());
    let slab = mesh::cuboid([0.0, -90.0, 0.0], [60.0, 0.0, 16.0]);
    let listed: Vec<Value> = faces.iter().map(|(name, n, p)| json!({"name": name.replace("{F}", &f), "plane_normal": n, "point": p, "area": 100.0})).collect();
    h.meshes.push(omicore::fake::MeshBody { name: "Slab".into(), feature: made["feature"].as_u64().unwrap(), positions: slab.p, triangles: slab.t, faces: listed });
    h.print_faces.push(("Slab".into(), print_face.replace("{F}", &f), json!([60.0, -45.0, 8.0])));
    h.forget_calls();
    h
}

/// The swept slab's caps, bottom, top and -X side, and its +X side as `side`.
fn slab_faces<'a>(side: &[(&'a str, [f64; 3], [f64; 3])]) -> Vec<(&'a str, [f64; 3], [f64; 3])> {
    let mut faces = vec![
        ("{F}:start", [0.0, 1.0, 0.0], [30.0, 0.0, 8.0]),
        ("{F}:end", [0.0, -1.0, 0.0], [30.0, -90.0, 8.0]),
        ("{F}:side:l1", [0.0, 0.0, -1.0], [30.0, -45.0, 0.0]),
        ("{F}:side:l3", [0.0, 0.0, 1.0], [30.0, -45.0, 16.0]),
        ("{F}:side:l4", [-1.0, 0.0, 0.0], [0.0, -45.0, 8.0]),
    ];
    faces.extend_from_slice(side);
    faces
}

#[test]
fn a_print_face_split_into_pieces_is_found_by_the_face_they_are_pieces_of() {
    // A later cut split the +X side in two: SolidCraft names the print face as the side was,
    // `F2:side:l2`, and lists the pieces each by the faces round it (OmiWheels' track link, whose
    // print face is `F4:side:l4`).
    let pieces = [("{F}:side:l2#[F5:+y]", [1.0, 0.0, 0.0], [60.0, -20.0, 8.0]), ("{F}:side:l2#[F5:-y]", [1.0, 0.0, 0.0], [60.0, -70.0, 8.0])];
    let mut h = swept_slab(&slab_faces(&pieces), "{F}:side:l2");
    let out = run(&mut h, "print-check", json!({})).unwrap();
    let body = &out["bodies"][0];
    assert_eq!(body["up"], json!([-1.0, 0.0, 0.0]), "{body}");
    assert!(body["standing"].as_str().unwrap().starts_with("its print face F2:side:l2#["), "{body}");
    assert_eq!(body["height_mm"], json!(60.0));
    // Found by their names: nothing more is asked.
    assert!(!h.names().contains(&"timeline.inspect"), "{:?}", h.names());
}

#[test]
fn a_side_named_otherwise_is_found_by_the_plane_of_the_line_it_was_swept_from() {
    // In an extrude of several profiles `model.faces` names a side `F2:side:s1.l2`, and the print
    // face is still `F2:side:l2`: the face whose plane holds the line l2, across the sketch.
    let faces = [
        ("{F}:start", [0.0, 1.0, 0.0], [30.0, 0.0, 8.0]),
        ("{F}:end", [0.0, -1.0, 0.0], [30.0, -90.0, 8.0]),
        ("{F}:side:s1.l1", [0.0, 0.0, -1.0], [30.0, -45.0, 0.0]),
        ("{F}:side:s1.l2", [1.0, 0.0, 0.0], [60.0, -45.0, 8.0]),
        ("{F}:side:s1.l3", [0.0, 0.0, 1.0], [30.0, -45.0, 16.0]),
        ("{F}:side:s1.l4", [-1.0, 0.0, 0.0], [0.0, -45.0, 8.0]),
    ];
    let mut h = swept_slab(&faces, "{F}:side:l2");
    let out = run(&mut h, "print-check", json!({})).unwrap();
    let body = &out["bodies"][0];
    assert_eq!((body["up"].clone(), body["standing"].clone()), (json!([-1.0, 0.0, 0.0]), json!("its print face F2:side:s1.l2")), "{body}");
    // Marked on a line no face holds (l9: none), it is none of the flat faces: +Z.
    let mut h = swept_slab(&faces, "{F}:side:l9");
    let out = run(&mut h, "print-check", json!({})).unwrap();
    assert_eq!(out["bodies"][0]["standing"], json!("+Z: its print face is none of its flat faces"));
    // A face known by its index only, `F2:face:3`, is model.faces' fourth, the +X side.
    let mut h = swept_slab(&faces, "{F}:face:3");
    let out = run(&mut h, "print-check", json!({})).unwrap();
    assert_eq!(out["bodies"][0]["up"], json!([-1.0, 0.0, 0.0]), "{}", out["bodies"][0]);
}

/// The fake, its `body.print_faces` saying each set face is lost, as SolidCraft says of one cut
/// away since it was marked.
struct Lost(Fake);

impl Host for Lost {
    fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
        let mut reply = self.0.run(command, args)?;
        if command == "body.print_faces" {
            for b in reply["bodies"].as_array_mut().unwrap() {
                if b["status"] == "set" {
                    b["status"] = json!("lost");
                    b["problem"] = json!("the -z side of Box1 on `Plate` no longer exists");
                }
            }
        }
        Ok(reply)
    }
    fn progress(&mut self, fraction: f32, message: &str) {
        self.0.progress(fraction, message);
    }
    fn cancelled(&mut self) -> bool {
        self.0.cancelled()
    }
    fn open_form(&mut self, entry: &str, params: &Value) -> Result<(), Failure> {
        self.0.open_form(entry, params)
    }
}

#[test]
fn a_print_face_that_is_lost_says_so() {
    let mut h = plate();
    h.run("body.print_face", json!({"body": "Plate", "point": [45.0, 30.0, 0.0]})).unwrap();
    let mut lost = Lost(h);
    let out = entries::execute(&mut lost, "print-check", &json!({})).unwrap();
    assert_eq!(out["bodies"][0]["standing"], json!("+Z: its print face is lost (the -z side of Box1 on `Plate` no longer exists)"));
}

/// The fake, counting the calls a run makes as SolidCraft 0.51.2 counts them against its 256:
/// commands, lines for the Messages panel and progress reports; and `inspect.measure` counting
/// `corners` for each body named there, as SolidCraft counts a body's vertices.
struct Counting {
    fake: Fake,
    calls: usize,
    corners: Vec<(&'static str, f64)>,
}

impl Host for Counting {
    fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
        self.calls += 1;
        let mut reply = self.fake.run(command, args)?;
        if command == "inspect.measure" {
            for b in reply["bodies"].as_array_mut().into_iter().flatten() {
                if let Some((_, v)) = self.corners.iter().find(|(name, _)| b["name"] == *name) {
                    b["vertices"] = json!(v);
                }
            }
        }
        Ok(reply)
    }
    fn progress(&mut self, fraction: f32, message: &str) {
        self.calls += 1;
        self.fake.progress(fraction, message);
    }
    fn cancelled(&mut self) -> bool {
        self.fake.cancelled()
    }
    fn open_form(&mut self, entry: &str, params: &Value) -> Result<(), Failure> {
        self.fake.open_form(entry, params)
    }
    fn log(&mut self, level: omicore::Level, message: &str) {
        self.calls += 1;
        self.fake.log(level, message);
    }
}

#[test]
fn a_body_too_detailed_to_check_is_said_so_and_the_others_are_checked() {
    // The shelf has more corners than SolidCraft hands a plugin in a mesh: it is never asked for,
    // and the run goes on to check the plate.
    let mut h = plate();
    let (p, t) = upright(&SHELF, 10.0);
    h.add_mesh("Shelf", 0, p, t, vec![]);
    let mut host = Counting { fake: h, calls: 0, corners: vec![("Shelf", 9000.0)] };
    let out = entries::execute(&mut host, "print-check", &json!({})).unwrap();
    let bodies = out["bodies"].as_array().unwrap();
    assert_eq!((bodies[0]["body"].clone(), bodies[0]["status"].clone()), (json!("Plate"), json!("prints without support")));
    assert_eq!((bodies[1]["body"].clone(), bodies[1]["status"].clone()), (json!("Shelf"), json!("not checked")), "{out}");
    assert!(bodies[1]["why"].as_str().unwrap().contains("too detailed"), "{out}");
    assert_eq!((out["passed"].clone(), out["checked"].clone()), (json!(false), json!(1)));
    assert!(host.fake.args("model.mesh").iter().all(|a| a["body"] != "Shelf"), "{:?}", host.fake.args("model.mesh"));
}

#[test]
fn twenty_four_bodies_with_many_errors_stay_within_a_runs_host_calls() {
    // Each body a bar with eight blocks floating over it: eight islands, eight errors each. A line
    // for every error of every body would be more host calls than a run has.
    let mut h = Fake::default();
    for k in 0..24 {
        let x = 100.0 * f64::from(k);
        let mut parts = vec![mesh::cuboid([x, 0.0, 0.0], [x + 90.0, 10.0, 5.0])];
        parts.extend((0..8).map(|i| mesh::cuboid([x + 10.0 * f64::from(i), 0.0, 10.0], [x + 10.0 * f64::from(i) + 5.0, 10.0, 15.0])));
        let comb = mesh::join(&parts);
        h.add_mesh(&format!("Comb {}", k + 1), 0, comb.p, comb.t, vec![]);
    }
    let mut host = Counting { fake: h, calls: 0, corners: Vec::new() };
    let out = entries::execute(&mut host, "print-check", &json!({})).unwrap();
    assert_eq!(out["checked"], json!(24));
    assert!(out["bodies"].as_array().unwrap().iter().all(|b| b["errors"] == json!(8)), "{out}");
    assert!(host.calls <= 256, "{} host calls; a run has 256", host.calls);
    // Every body has its line in the Messages panel.
    let lines: Vec<&String> = host.fake.messages.iter().map(|(_, m)| m).collect();
    assert!((1..=24).all(|k| lines.iter().any(|m| m.starts_with(&format!("Comb {k}: needs support")))), "{lines:?}");
}

#[test]
fn a_bodys_print_face_sets_the_way_it_stands() {
    let mut h = plate();
    h.run("body.print_face", json!({"body": "Plate", "point": [45.0, 0.0, 8.0]})).unwrap();
    let out = run(&mut h, "print-check", json!({})).unwrap();
    let body = &out["bodies"][0];
    assert_eq!(body["standing"], json!(format!("its print face {}", h.print_faces[0].1)));
    assert_eq!(body["up"], json!([0.0, 1.0, 0.0]));
    assert_eq!(body["height_mm"], json!(60.0));
    // As it lies, it is the plate on the bed.
    let out = run(&mut h, "print-check", json!({"up": "z"})).unwrap();
    assert_eq!(out["bodies"][0]["height_mm"], json!(16.0));
}

#[test]
fn a_round_hole_lying_down_needs_a_teardrop() {
    // A 40 x 20 x 20 block with a Ø6 hole along Y at x = 20, z = 10, the hole 24-sided.
    let ring: Vec<[f64; 2]> = (0..24).map(|k| {
        let a = std::f64::consts::TAU * k as f64 / 24.0;
        [20.0 + 3.0 * a.cos(), 10.0 + 3.0 * a.sin()]
    }).collect();
    let block = mesh::with_hole([0.0, 0.0, 0.0], [40.0, 20.0, 20.0], &ring);
    // Drilled along Z; turned so that it runs along Y.
    let p: Vec<[f64; 3]> = block.p.iter().map(|q| [q[0], q[2], q[1]]).collect();
    let t: Vec<[u32; 3]> = block.t.iter().map(|t| [t[0], t[2], t[1]]).collect();
    let hole = json!({"name": "F2:side", "cylinder": {"origin": [20.0, 0.0, 10.0], "axis": [0.0, 1.0, 0.0], "radius": 3.0}, "plane_normal": null, "point": [23.0, 10.0, 10.0], "centroid": [20.0, 10.0, 10.0], "area": 377.0});
    let mut faces: Vec<Value> = Vec::new();
    for (name, n, point) in [("F1:-z", [0.0, 0.0, -1.0], [5.0, 5.0, 0.0]), ("F1:+z", [0.0, 0.0, 1.0], [5.0, 5.0, 20.0]), ("F1:-y", [0.0, -1.0, 0.0], [5.0, 0.0, 5.0]), ("F1:+y", [0.0, 1.0, 0.0], [5.0, 20.0, 5.0]), ("F1:-x", [-1.0, 0.0, 0.0], [0.0, 5.0, 5.0]), ("F1:+x", [1.0, 0.0, 0.0], [40.0, 5.0, 5.0])] {
        faces.push(json!({"name": name, "plane_normal": n, "point": point, "area": 400.0}));
    }
    faces.push(hole);
    let mut h = Fake::default();
    h.add_mesh("Block", 0, p, t, faces);
    let out = run(&mut h, "print-check", json!({"walls": false})).unwrap();
    let problems = out["bodies"][0]["problems"].as_array().unwrap();
    let hole = problems.iter().find(|q| q["kind"] == "hole").unwrap_or_else(|| panic!("{problems:?}"));
    assert_eq!(hole["severity"], json!("error"));
    assert!(hole["what"].as_str().unwrap().contains("Ø6"));
    assert!(hole["fixes"].as_array().unwrap().iter().any(|f| f.as_str().unwrap().contains("teardrop")));
    assert!(!problems.iter().any(|q| q["kind"] == "overhang"), "{problems:?}");
}

#[test]
fn marks_are_spheres_in_a_component_of_their_own_and_the_preview_shows_them() {
    let mut h = shelf();
    let out = run(&mut h, "print-check", json!({"marks": true})).unwrap();
    assert_eq!(out["marks"], json!({"component": "Print check marks", "count": 1}));
    let made = h.args("component.create");
    assert_eq!((made[0]["name"].clone(), made[0]["grounded"].clone()), (json!("Print check marks"), json!(false)));
    let sphere = h.args("solid.sphere")[0];
    assert_eq!(sphere["center"][2], json!(20.0), "on the shelf's underside");
    assert_eq!(h.args("appearance.assign")[0]["color"], json!("#d1495b"));
    assert_eq!(h.args("component.activate").last().unwrap()["component"], json!("root"));
    // A second check marks again beside the first, and leaves the first's marks unchecked.
    let out = run(&mut h, "print-check", json!({"marks": true})).unwrap();
    assert_eq!(out["checked"], json!(1));
    assert_eq!(out["marks"]["component"], json!("Print check marks (2)"));
    // In a form's preview without marks there is nothing to show: it reads nothing.
    let mut h = shelf();
    h.preview = true;
    assert_eq!(run(&mut h, "print-check", json!({})).unwrap(), json!({"preview": true}));
    assert_eq!(h.names(), ["plugin.preview"]);
    // With marks, the preview draws them.
    let out = run(&mut h, "print-check", json!({"marks": true})).unwrap();
    assert_eq!(out["marks"]["count"], json!(1));
}

#[test]
fn hidden_bodies_are_left_out_and_picked_ones_checked() {
    let mut h = plate();
    let (p, t) = upright(&SHELF, 10.0);
    h.add_mesh("Shelf", 0, p, t, vec![]);
    h.run("browser.visibility", json!({"visible": false, "items": ["Shelf"]})).unwrap();
    let out = run(&mut h, "print-check", json!({})).unwrap();
    assert_eq!((out["checked"].clone(), out["passed"].clone()), (json!(1), json!(true)));
    let out = run(&mut h, "print-check", json!({"bodies": [{"type": "body", "name": "Shelf"}]})).unwrap();
    assert_eq!((out["bodies"][0]["body"].clone(), out["passed"].clone()), (json!("Shelf"), json!(false)));
    for (params, field) in [(json!({"bodies": [{"type": "body", "name": "Lid"}]}), "bodies"), (json!({"overhang": 90}), "overhang")] {
        match run(&mut h, "print-check", params.clone()) {
            Err(Failure::Input(f, _)) => assert_eq!(f, field, "{params}"),
            other => panic!("{params}: {other:?}"),
        }
    }
}

/// A reference body (a machined worm, a steel shaft: "… (reference)") is not printed: the check
/// leaves it out unless it is picked, lists it as skipped, and a picked one is checked.
#[test]
fn reference_bodies_are_skipped_unless_picked() {
    let mut h = plate();
    let (p, t) = upright(&SHELF, 10.0);
    h.add_mesh("Worm (reference)", 0, p, t, vec![]);
    let out = run(&mut h, "print-check", json!({})).unwrap();
    assert_eq!((out["checked"].clone(), out["passed"].clone()), (json!(1), json!(true)), "{out}");
    assert!(out["bodies"].as_array().unwrap().iter().all(|b| b["body"] != json!("Worm (reference)")));
    assert_eq!(out["skipped"].as_array().map(|s| s.iter().map(|b| b["body"].clone()).collect::<Vec<_>>()), Some(vec![json!("Worm (reference)")]));
    let out = run(&mut h, "print-check", json!({"bodies": [{"type": "body", "name": "Worm (reference)"}]})).unwrap();
    assert_eq!((out["checked"].clone(), out["bodies"][0]["body"].clone(), out["passed"].clone()), (json!(1), json!("Worm (reference)"), json!(false)));
    assert!(out.get("skipped").is_none());
    // Only reference bodies shown: nothing to check, and the refusal names them.
    let mut h = Fake::default();
    let (p, t) = upright(&SHELF, 10.0);
    h.add_mesh("Shaft (reference)", 0, p, t, vec![]);
    match run(&mut h, "print-check", json!({})) {
        Err(Failure::Input("bodies", why)) => assert!(why.contains("Shaft (reference)"), "{why}"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_profiles_limits_can_be_overridden_and_test_pieces_pass() {
    // A shelf held by a 50° slope: past the 46.4° limit, within a 60° one.
    let a = 50f64.to_radians();
    let slope = [[0.0, 0.0], [5.0, 0.0], [5.0 + 10.0 * a.tan(), 10.0], [0.0, 10.0]];
    let mut h = Fake::default();
    let (p, t) = upright(&slope, 6.0);
    h.add_mesh("Wedge", 0, p, t, vec![]);
    assert_eq!(run(&mut h, "print-check", json!({})).unwrap()["passed"], json!(false));
    let out = run(&mut h, "print-check", json!({"overhang": 60})).unwrap();
    assert_eq!((out["passed"].clone(), out["limits"]["overhang_deg"].clone()), (json!(true), json!(60.0)));
    // The overhang fan's wedges lean past the limit on purpose: what it measures.
    let mut h = Fake::default();
    let (p, t) = upright(&slope, 6.0);
    h.add_mesh("Overhang fan 35-75 deg", 0, p, t, vec![]);
    let out = run(&mut h, "print-check", json!({})).unwrap();
    assert_eq!(out["passed"], json!(true));
    assert_eq!(out["bodies"][0]["problems"][0]["kind"], json!("probe"));
}
// ---- split -----------------------------------------------------------------------------------

fn body_pick(name: &str) -> Value {
    json!([{"type": "body", "name": name}])
}

/// A design holding a beam 400 × 60 × 40 from the origin, its body `Beam`.
fn beam() -> Fake {
    let mut h = Fake::default();
    h.add_block("Beam", 0, [0.0, 0.0, 0.0], [400.0, 60.0, 40.0]);
    h
}

#[test]
fn a_long_beam_is_cut_once_and_joined_by_printed_dowels() {
    let mut h = beam();
    let out = run(&mut h, "split", json!({"body": body_pick("Beam")})).unwrap();
    // One cut, square to the beam's length, in its middle.
    let cut = h.args("solid.split_body");
    assert_eq!(cut.len(), 1);
    assert_eq!(cut[0]["plane"]["normal"][0].as_f64().unwrap().abs(), 1.0);
    assert_eq!(cut[0]["plane"]["origin"][0].as_f64().unwrap().abs(), 200.0);
    // Its pieces, named by the seam, are components, each standing on its cut face and passing.
    let names: Vec<&str> = out["pieces"].as_array().unwrap().iter().map(|p| p["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["Beam A1", "Beam A2"]);
    assert_eq!(h.args("component.from_bodies")[0]["bodies"], json!(["Beam A1", "Beam A2"]));
    for p in out["pieces"].as_array().unwrap() {
        assert_eq!(p["status"], json!("prints without support"), "{p}");
        assert!(p["standing"].as_str().unwrap().starts_with("on its cut face A"), "{p}");
        assert!(p["print_face"].as_str().unwrap().ends_with(":section"), "{p}");
    }
    assert_eq!(out["passed"], json!(true));
    // The bodies marked to print: both pieces, and the pin.
    assert_eq!(out["print_faces"], json!(["Beam A1", "Beam A2", out["pins"]["component"]]));
    // The cut faces' edges are chamfered, each piece's four.
    let chamfers = h.args("solid.chamfer");
    let pieces_chamfered: Vec<&Value> = chamfers.iter().filter(|c| c.get("body").is_some_and(|b| !b.as_str().unwrap().contains(" pin "))).copied().collect();
    assert_eq!(pieces_chamfered.len(), 2);
    assert!(pieces_chamfered.iter().all(|c| c["edges"].as_array().unwrap().len() == 4 && c["distance"] == json!(0.5)));
    // A hole through both pieces at each dowel, turned from a sketch, with its cone and its mouth.
    let seam = &out["seams"][0];
    let sites = seam["connectors"].as_u64().unwrap() as usize;
    assert!(sites >= 2);
    let holes: Vec<&Value> = h.args("solid.revolve").into_iter().filter(|r| r["operation"] == "cut").collect();
    assert_eq!(holes.len(), sites);
    assert!(holes.iter().all(|r| r["targets"] == json!(["Beam", "Beam (1)"]) || r["targets"] == json!(["Beam (1)", "Beam"])));
    assert_eq!(seam["between"], json!(["Beam A1", "Beam A2"]));
    // The pins: one component placed in each hole, printing lying on a flat.
    assert_eq!(out["pins"]["count"], json!(sites));
    assert_eq!((out["pins"]["diameter_mm"].clone(), out["pins"]["length_mm"].clone()), (json!(5.0), json!(14.6)));
    assert_eq!(h.args("occurrence.copy").len(), sites - 1);
    assert_eq!(out["joint_sizes"], json!({"pin_mm": 5.0, "hole_mm": 5.35, "depth_each_side_mm": 7.8}));
    assert!(out["glue"].as_str().unwrap().starts_with("CA or epoxy"));
    // Its sketches hide themselves behind their cuts; one line for each piece in the Messages panel.
    split_hides_no_sketches_folder(&h);
    assert!(h.messages.iter().any(|(_, m)| m.starts_with("Beam A1: prints without support")));
}

/// A split hides no Sketches folder of the design, which would hide the user's own sketches in it
/// too (#59): every sketch it draws is the profile of an extrude or a revolve after it, which
/// SolidCraft hides it for. (The printed pins' own component hides its folder, as every Omi part's
/// does.)
fn split_hides_no_sketches_folder(h: &Fake) {
    for v in h.args("browser.visibility") {
        let folders: Vec<&str> = v["tree_folders"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        assert!(!folders.contains(&"c0/sketches"), "{v}");
    }
    assert!(!h.sketches().is_empty());
    for drawn in h.sketches() {
        let i = h.timeline.iter().position(|f| f.kind == "sketch" && json!(f.name) == drawn["name"]).unwrap();
        let used = h.timeline[i + 1..].iter().any(|f| matches!(f.kind.as_str(), "solid.extrude" | "solid.revolve") && f.args["sketch"] == json!(h.timeline[i].id));
        assert!(used, "the sketch {} is the profile of no extrude or revolve after it, so SolidCraft would show it", drawn["name"]);
    }
}

#[test]
fn pieces_go_apart_when_asked() {
    let mut h = beam();
    run(&mut h, "split", json!({"body": body_pick("Beam"), "apart": 30})).unwrap();
    let moves = h.args("occurrence.move");
    // The pieces' two placements, the first ungrounded first; the pins move as they are placed.
    assert!(h.args("occurrence.ground").len() == 1);
    let apart: Vec<&Value> = moves.iter().filter(|m| m["to_matrix"][3].as_f64().unwrap().abs() == 30.0).copied().collect();
    assert_eq!(apart.len(), 2, "{moves:?}");
}

#[test]
fn a_plate_too_thin_for_dowels_is_refused_and_a_jigsaw_edge_joins_it() {
    let mut h = Fake::default();
    h.add_block("Chassis", 0, [0.0, 0.0, 0.0], [320.0, 120.0, 5.0]);
    match run(&mut h, "split", json!({"body": body_pick("Chassis")})) {
        Err(Failure::Input("dowel", why)) => assert!(why.contains("room for two"), "{why}"),
        other => panic!("{other:?}"),
    }
    assert!(edits(&h).iter().all(|c| matches!(*c, "plugin.preview" | "model.mesh")), "{:?}", edits(&h));
    let out = run(&mut h, "split", json!({"body": body_pick("Chassis"), "joint": "jigsaw"})).unwrap();
    assert_eq!(h.args("solid.split_body").len(), 1);
    // Tabs both ways: each a body cut from one piece, with clearance, and joined to the other.
    let extrudes: Vec<&Value> = h.args("solid.extrude").into_iter().filter(|e| e["name"].as_str().unwrap().contains("tabs")).collect();
    assert_eq!(extrudes.len(), 2);
    let cuts: Vec<&Value> = h.args("solid.combine").into_iter().filter(|c| c["operation"] == "cut").collect();
    assert!(cuts.iter().all(|c| c["offset"] == json!(0.175)), "{cuts:?}");
    assert_eq!(h.args("solid.combine").iter().filter(|c| c["operation"] == "join").count(), 2);
    // No chamfer on a jigsaw seam; each piece prints flat.
    assert!(h.args("solid.chamfer").iter().all(|c| c.get("body").is_none()));
    for p in out["pieces"].as_array().unwrap() {
        assert_eq!(p["up"], json!([0.0, 0.0, 1.0]), "{p}");
    }
    assert_eq!(out["joint"], json!("a jigsaw edge"));
    // Its tabs reach 6 mm past the cut, at both ends of a piece between two seams: the pieces are
    // planned 12 mm short of the bed, and each fits it.
    assert_eq!((out["bed_mm"].clone(), out["planned_bed_mm"].clone()), (json!([250.0, 250.0, 253.0]), json!([238.0, 238.0, 241.0])));
    assert_eq!(out["fit_bed"], json!(true));
    split_hides_no_sketches_folder(&h);
}

#[test]
fn a_grid_tiles_a_plate() {
    let mut h = Fake::default();
    h.add_block("Base", 0, [0.0, 0.0, 0.0], [600.0, 400.0, 6.0]);
    let out = run(&mut h, "split", json!({"body": body_pick("Base"), "mode": "grid", "joint": "glue"})).unwrap();
    assert_eq!(out["pieces"].as_array().unwrap().len(), 6);
    assert_eq!(h.args("solid.split_body").len(), 5);
    assert_eq!(out["seams"].as_array().unwrap().len(), 7);
    assert_eq!(out["passed"], json!(true));
}

#[test]
fn keys_steel_pins_and_magnets_build_their_own_way() {
    // Keys: one body of keys on the cut, pockets cut with clearance, then joined.
    let mut h = beam();
    let out = run(&mut h, "split", json!({"body": body_pick("Beam"), "joint": "key"})).unwrap();
    let keys = h.args("solid.extrude").into_iter().find(|e| e["name"].as_str().unwrap().ends_with("keys")).unwrap();
    assert_eq!(keys["taper"], json!("-45 deg"));
    // The piece with the keys does not stand on them.
    let a1 = out["pieces"].as_array().unwrap().iter().find(|p| p["name"] == "Beam A1").unwrap();
    assert!(!a1["standing"].as_str().unwrap().contains("A1"), "{a1}");
    split_hides_no_sketches_folder(&h);
    // Steel dowels: holes only, and the pins to buy.
    let mut h = beam();
    let out = run(&mut h, "split", json!({"body": body_pick("Beam"), "joint": "steel", "steel": "5"})).unwrap();
    assert!(h.args("component.create").is_empty(), "no printed pins");
    assert!(out["hardware"][0].as_str().unwrap().contains("steel dowel pin Ø5 × 16"), "{}", out["hardware"]);
    // Magnets: pockets, and two magnets a connector.
    let mut h = beam();
    let out = run(&mut h, "split", json!({"body": body_pick("Beam"), "joint": "magnet"})).unwrap();
    let n = out["seams"][0]["connectors"].as_u64().unwrap();
    assert!(out["hardware"][0].as_str().unwrap().starts_with(&format!("{} × disc magnet Ø6 × 3", 2 * n)));
}

#[test]
fn a_part_that_fits_or_cannot_be_split_so_is_refused_before_anything_changes() {
    for (shape, params, field) in [
        ([100.0, 60.0, 40.0], json!({}), "mode"),
        ([400.0, 60.0, 40.0], json!({"joint": "jigsaw"}), "joint"),
        ([400.0, 60.0, 40.0], json!({"mode": "grid"}), "mode"),
        ([400.0, 60.0, 40.0], json!({"mode": "planes"}), "cuts"),
        // A bar 30 x 20: no cut, square or slanting, leaves room for two Ø12 dowels 12 mm in.
        ([400.0, 30.0, 20.0], json!({"dowel": 12}), "dowel"),
    ] {
        let mut h = Fake::default();
        h.add_block("Part", 0, [0.0; 3], shape);
        let mut params = params;
        params["body"] = body_pick("Part");
        match run(&mut h, "split", params.clone()) {
            Err(Failure::Input(f, _)) => assert_eq!(f, field, "{params}"),
            other => panic!("{params}: {other:?}"),
        }
        assert!(edits(&h).iter().all(|c| matches!(*c, "plugin.preview" | "model.mesh")), "{params}: {:?}", edits(&h));
    }
}

#[test]
fn a_seam_with_no_room_for_two_connectors_apart_is_refused_along_picked_faces_too() {
    // A bar 300 x 20 x 20 cut across along a marker's face: Ø5 dowels' holes 5 mm clear of the
    // section's edges could stand 6.6 mm apart at most, closer than a hole and its margin.
    let mut h = Fake::default();
    h.add_block("Bar", 0, [0.0; 3], [300.0, 20.0, 20.0]);
    h.add_block("Marker", 0, [150.0, -20.0, -20.0], [151.0, 40.0, 40.0]);
    let cuts = json!([{"type": "face", "body": "Marker", "index": 2, "point": [150.0, 10.0, 10.0]}]);
    match run(&mut h, "split", json!({"body": body_pick("Bar"), "mode": "planes", "cuts": cuts})) {
        Err(Failure::Input("dowel", why)) => assert!(why.contains("from each other"), "{why}"),
        other => panic!("{other:?}"),
    }
    assert!(edits(&h).iter().all(|c| matches!(*c, "plugin.preview" | "model.mesh")), "{:?}", edits(&h));
}

#[test]
fn cuts_too_close_for_the_joint_are_refused_in_every_mode() {
    // Two markers 8 mm apart across the beam: the slab between their planes is thinner than a
    // dowel's hole from each seam and its wall, 12.3 mm.
    let mut h = beam();
    h.add_block("Near", 0, [195.0, -20.0, -20.0], [196.0, 80.0, 60.0]);
    h.add_block("Far", 0, [204.0, -20.0, -20.0], [205.0, 80.0, 60.0]);
    let cuts = json!([{"type": "face", "body": "Near", "index": 4, "point": [196.0, 30.0, 20.0]}, {"type": "face", "body": "Far", "index": 2, "point": [204.0, 30.0, 20.0]}]);
    match run(&mut h, "split", json!({"body": body_pick("Beam"), "mode": "planes", "cuts": cuts.clone()})) {
        Err(Failure::Input("cuts", why)) => assert!(why.contains("8 mm thick"), "{why}"),
        other => panic!("{other:?}"),
    }
    assert!(edits(&h).iter().all(|c| matches!(*c, "plugin.preview" | "model.mesh")), "{:?}", edits(&h));
    // Glued, 8 mm is thick enough.
    assert!(run(&mut h, "split", json!({"body": body_pick("Beam"), "mode": "planes", "joint": "glue", "cuts": cuts})).is_ok());
}

#[test]
fn a_piece_stands_on_a_cut_face_it_fits_the_bed_on() {
    // A block 352 x 300 x 200 cut at x = 252 and y = 100: the corner piece 252 x 100 x 200 fits
    // the 250 x 250 x 253 bed standing on its smaller cut face (252 tall), not on its larger one
    // (a 252 x 200 footprint). Both print without support.
    let mut h = Fake::default();
    h.add_block("Block", 0, [0.0; 3], [352.0, 300.0, 200.0]);
    h.add_block("Across", 0, [252.0, -20.0, -20.0], [253.0, 320.0, 220.0]);
    h.add_block("Along", 0, [-20.0, 100.0, -20.0], [372.0, 101.0, 220.0]);
    let cuts = json!([{"type": "face", "body": "Across", "index": 2, "point": [252.0, 150.0, 100.0]}, {"type": "face", "body": "Along", "index": 3, "point": [176.0, 100.0, 100.0]}]);
    let out = run(&mut h, "split", json!({"body": body_pick("Block"), "mode": "planes", "joint": "glue", "cuts": cuts})).unwrap();
    assert_eq!(out["pieces"].as_array().unwrap().len(), 4);
    for p in out["pieces"].as_array().unwrap() {
        assert_eq!((p["fits_bed"].clone(), p["status"].clone()), (json!(true), json!("prints without support")), "{p}");
    }
    assert_eq!(out["fit_bed"], json!(true));
    assert!(out.get("warnings").is_none_or(|w| !w.to_string().contains("larger than the bed")), "{}", out["warnings"]);
}

#[test]
fn cuts_along_a_picked_sketch_line() {
    // A line of a sketch of the user's own on XY, across the beam 150 mm along, picked as
    // SolidCraft's form sends a sketch's curve (#60): the plane through it along the sketch's
    // normal cuts the beam there.
    let mut h = beam();
    let line = omicore::sketch::Sketch::of("Cut line", omicore::sketch::Plane::Across(0.0), &[omicore::outline::Piece::Line(vec![[150.0, -20.0], [150.0, 80.0]]), omicore::outline::Piece::Circle { c: [300.0, 30.0], r: 5.0 }]);
    let sketch = h.run("timeline.add", json!({"feature": line.feature(0)})).unwrap()["feature"].clone();
    h.forget_calls();
    let pick = |id: &str| json!([{"type": "external_sketch_curve", "sketch": sketch, "id": id}]);
    let out = run(&mut h, "split", json!({"body": body_pick("Beam"), "mode": "planes", "joint": "glue", "cuts": pick("l1")})).unwrap();
    let cut = h.args("solid.split_body");
    assert_eq!(cut.len(), 1);
    assert_eq!((cut[0]["plane"]["origin"][0].as_f64().unwrap().abs(), cut[0]["plane"]["normal"][0].as_f64().unwrap().abs()), (150.0, 1.0));
    assert_eq!(out["seams"].as_array().unwrap().len(), 1);
    // The sketch's circle is no line, and the sketch has no curve l9: each is refused.
    for id in ["c1", "l9"] {
        let mut h = beam();
        h.run("timeline.add", json!({"feature": line.feature(0)})).unwrap();
        match run(&mut h, "split", json!({"body": body_pick("Beam"), "mode": "planes", "joint": "glue", "cuts": pick(id)})) {
            Err(Failure::Input("cuts", _)) => {}
            other => panic!("{id}: {other:?}"),
        }
    }
}

#[test]
fn cuts_along_picked_faces() {
    let mut h = beam();
    // A marker plate standing across the beam at x = 120: its face is where to cut.
    h.add_block("Marker", 0, [120.0, -20.0, -20.0], [121.0, 80.0, 60.0]);
    let out = run(&mut h, "split", json!({"body": body_pick("Beam"), "mode": "planes", "joint": "glue", "cuts": [{"type": "face", "body": "Marker", "index": 2, "point": [120.0, 30.0, 20.0]}]})).unwrap();
    let cut = h.args("solid.split_body");
    assert_eq!(cut.len(), 1);
    assert_eq!(cut[0]["plane"]["origin"][0].as_f64().unwrap().abs(), 120.0);
    assert_eq!(out["mode"], json!("along the planes picked"));
}

// ---- Edit part --------------------------------------------------------------------------------

/// Runs `entry` as the plugin does: through Edit, which records the run, or, given `op`, edits
/// what that record made.
fn edit(h: &mut Fake, entry: &str, params: Value) -> Value {
    EDIT.execute(h, entry, &params).unwrap_or_else(|e| panic!("{entry} {params}: {e:?}"))
}

#[test]
fn test_pieces_are_edited_where_they_lie_and_a_saved_profile_leaves_nothing_to_edit() {
    let mut h = Fake::default();
    // Saving the profile makes no part: nothing is recorded.
    assert!(edit(&mut h, "printer", json!({})).get("record").is_none());
    assert!(h.storage.is_null());
    let out = edit(&mut h, "printer", json!({"mode": "pieces", "fan": false, "bridge_ladder": false, "gap_card": false}));
    assert_eq!((out["record"].clone(), out["components"].as_array().unwrap().len()), (json!("1"), 2));
    let ladder = h.comps[0].clone();
    // Edit part on the hole ladder opens the printer's form on its test pieces.
    let ladder_body = h.bodies()[0].0.clone();
    let opened = edit(&mut h, "edit", json!({"part": [{"type": "body", "name": ladder_body}]}));
    assert_eq!(opened["entry"], json!("printer"));
    assert_eq!(h.forms[0].1["mode"], json!("pieces"));
    // Another pin: the press-fit ladder changes in place, both pieces lying where they lay; their
    // chamfers change with each piece back at its origin.
    h.forget_calls();
    let out = edit(&mut h, "printer", json!({"mode": "pieces", "pin": 3, "op": "1"}));
    assert_eq!(out["edited"], json!("in place"));
    assert!(h.args("component.create").is_empty());
    assert_eq!(h.comps[1].name, "Press-fit ladder 3 mm -0.15 to +0.15");
    assert!(h.args("occurrence.move").iter().any(|m| m["to_matrix"] == json!(omicore::model::Place::HOME.matrix())));
    // SolidCraft fills what a script leaves out of the printer's form with defaults before it
    // runs: given `op`, the hook defaults each field to its recorded value, over its own.
    let patches = EDIT.hook(&mut h, "printer", &json!({"op": "1", "mode": "pieces"}), entries::update_fields).unwrap();
    assert_eq!((patches["fan"]["default"].clone(), patches["gap_card"]["default"].clone(), patches["pin"]["default"].clone()), (json!(false), json!(false), json!(3)));
    assert!(patches["nozzle"]["default"].is_number(), "the profile's own defaults stay");
    let plain = EDIT.hook(&mut h, "printer", &json!({"mode": "pieces"}), entries::update_fields).unwrap();
    assert!(plain.get("fan").is_none(), "a new run's form takes the declared defaults");
    // A profile with less hole compensation, and the ladder left out: the ladder goes with its
    // component.
    h.set_param("print_hole_comp", "0.1 mm", "mm");
    h.forget_calls();
    edit(&mut h, "printer", json!({"mode": "pieces", "ladder": false, "op": "1"}));
    assert_eq!(h.args("component.delete"), [&json!({"component": ladder.id})]);
    assert_eq!(h.comps.len(), 1);
}

#[test]
fn fastener_holes_in_a_body_of_the_users_change_in_place_and_stay_where_they_were_cut() {
    let mut h = plate();
    let out = edit(&mut h, "fastener", json!({"faces": [face("Plate", [10.0, 10.0, 16.0])]}));
    assert_eq!(out["record"], json!("1"));
    let record = h.storage["records"]["1"].clone();
    assert_eq!(record["picked"], json!([["Plate", h.timeline[0].id]]));
    assert!(record.get("undo").is_none(), "holes in a body are changed, not remade");
    let later = h.add_later("Lid");
    // Edit part on the plate: its own feature is not OmiPrint's, so it says to pick a hole's face.
    match EDIT.execute(&mut h, "edit", &json!({"part": [{"type": "body", "name": "Plate"}]})) {
        Err(Failure::Input("part", why)) => assert!(why.contains("pick one of the faces it cut"), "{why}"),
        other => panic!("{other:?}"),
    }
    // An M4 hole: the same features, redefined where they are in the history, at the same place.
    h.forget_calls();
    let out = edit(&mut h, "fastener", json!({"size": "M4", "op": "1"}));
    assert_eq!(out["edited"], json!("in place"));
    let hole = h.args("timeline.redefine")[0];
    assert_eq!((hole["command"].clone(), hole["params"]["position"].clone(), hole["params"]["targets"].clone()), (json!("solid.hole"), json!([10.0, 10.0, 16.0]), json!(["Plate"])));
    assert!(hole["params"]["diameter"].as_f64().unwrap() > 4.0);
    assert_eq!(h.features().last(), Some(&"Lid"));
    assert!(h.timeline.iter().any(|f| f.id == later));
    assert_eq!(h.features()[1], "M4 clearance hole");
    // A counterbore takes other steps: cut again where the hole was in the history.
    let out = edit(&mut h, "fastener", json!({"type": "counterbore", "op": "1"}));
    assert_eq!(out["edited"], json!("rebuilt"));
    assert_eq!(h.features().last(), Some(&"Lid"));
    assert_eq!(holes(&h).last().unwrap()["type"], json!("counterbore"));
    // New places picked: the holes go there instead.
    h.forget_calls();
    edit(&mut h, "fastener", json!({"faces": [face("Plate", [60.0, 30.0, 16.0])], "op": "1"}));
    let moved = h.args("timeline.redefine").into_iter().find(|r| r["command"] == json!("solid.hole")).unwrap();
    assert_eq!(moved["params"]["position"], json!([60.0, 30.0, 16.0]));
    // A new run still needs a pick.
    assert!(matches!(EDIT.execute(&mut h, "fastener", &json!({})), Err(Failure::Input("faces", _))));
}

#[test]
fn a_split_part_is_put_back_together_and_split_again() {
    let mut h = beam();
    let out = edit(&mut h, "split", json!({"body": body_pick("Beam"), "joint": "glue"}));
    assert_eq!(out["record"], json!("1"));
    let undo = h.storage["records"]["1"]["undo"].clone();
    // The beam itself is one of the pieces, renamed: the other is a body the cut made.
    let piece = undo["renamed"][0][1].as_str().unwrap().to_owned();
    assert_eq!(undo["renamed"], json!([["Beam", piece]]));
    assert_eq!(undo["components"].as_array().unwrap().len(), 2);
    // Edit part on either piece opens Split's form, without the part picked.
    for piece in ["Beam A1", "Beam A2"] {
        let opened = edit(&mut h, "edit", json!({"part": [{"type": "body", "name": piece}]}));
        assert_eq!((opened["entry"].clone(), opened["record"].clone()), (json!("split"), json!("1")));
    }
    assert!(h.forms.iter().all(|(_, f)| f.get("body").is_none() && f["joint"] == json!("glue")));
    // Keys instead of glue: the beam is whole again, under its own name, and split anew.
    h.forget_calls();
    let out = edit(&mut h, "split", json!({"joint": "key", "op": "1"}));
    assert_eq!((out["edited"].clone(), out["record"].clone(), out["joint"].clone()), (json!("rebuilt"), json!("1"), json!("keys")));
    assert_eq!(h.args("body.rename")[0], &json!({"body": piece, "name": "Beam"}));
    assert_eq!(h.args("solid.split_body")[0]["body"], json!("Beam"));
    let pieces: Vec<&str> = out["pieces"].as_array().unwrap().iter().map(|p| p["name"].as_str().unwrap()).collect();
    assert_eq!(pieces, ["Beam A1", "Beam A2"]);
    assert_eq!(h.comps.len(), 2, "the old pieces' components went, the new ones are there");
    assert!(h.args("solid.combine").len() >= 2, "the keys are cut and joined");
}

#[test]
fn a_cut_face_too_narrow_for_its_chamfers_keeps_its_edges_sharp_and_nothing_is_sent_to_fail() {
    // A wall 1.2 mm thick cut across: a 0.5 mm chamfer round each edge of its cut face would meet
    // the one across it, which SolidCraft refuses, ending the run. The pieces keep their edges.
    let mut h = Fake::default();
    h.add_block("Wall", 0, [0.0; 3], [400.0, 1.2, 40.0]);
    let out = run(&mut h, "split", json!({"body": body_pick("Wall"), "joint": "glue"})).unwrap();
    assert!(h.args("solid.chamfer").is_empty() && h.args("model.edges").is_empty(), "{:?}", h.names());
    let warned: Vec<&str> = out["warnings"].as_array().unwrap().iter().filter_map(Value::as_str).filter(|w| w.contains("are not chamfered")).collect();
    assert_eq!(warned.len(), 2, "{}", out["warnings"]);
    assert!(warned[0].contains("about 1.2 mm wide in places"), "{warned:?}");
    // Thicker, its edges are chamfered.
    let mut h = Fake::default();
    h.add_block("Wall", 0, [0.0; 3], [400.0, 4.0, 40.0]);
    run(&mut h, "split", json!({"body": body_pick("Wall"), "joint": "glue"})).unwrap();
    assert_eq!(h.args("solid.chamfer").len(), 2);
}

#[test]
fn a_part_too_detailed_to_mesh_is_refused_before_its_mesh_is_asked_for() {
    // SolidCraft refuses a mesh of more than 16384 triangles, which ends the run: the planner's
    // mesh is asked for at a chord the body's detail says fits, or not at all.
    let mut host = Counting { fake: beam(), calls: 0, corners: vec![("Beam", 9000.0)] };
    match entries::execute(&mut host, "split", &json!({"body": body_pick("Beam")})) {
        Err(Failure::Input("body", why)) => assert!(why.contains("too detailed to split"), "{why}"),
        other => panic!("{other:?}"),
    }
    assert!(host.fake.args("model.mesh").is_empty());
    // A box meshes the same at any chord: it is asked for once, at a three-hundredth of its size.
    let mut h = beam();
    run(&mut h, "split", json!({"body": body_pick("Beam")})).unwrap();
    assert_eq!(h.args("model.mesh")[0]["tolerance"], json!(1.354827));
}

/// Where a split's lap screws go through the plate, across it: the origin of the sketch each
/// screw's first cut is made from (`… screw <n> sketch`), its X and Y.
fn lap_screws(h: &Fake) -> Vec<[f64; 2]> {
    h.sketches()
        .into_iter()
        .filter(|s| s["name"].as_str().and_then(|n| n.strip_suffix(" sketch")).and_then(|n| n.rsplit_once(" screw ")).is_some_and(|(_, k)| k.parse::<u32>().is_ok()))
        .map(|s| {
            let o = &s["plane"]["plane"]["origin"];
            [o[0].as_f64().unwrap(), o[1].as_f64().unwrap()]
        })
        .collect()
}

#[test]
fn lap_screws_keep_twice_their_diameter_from_the_plates_edges() {
    // The chassis plate, 320 × 120 × 5, halved over a lap across its length: its seam runs along Y,
    // and every screw stands at least two diameters in from either side, its nut pocket or its
    // hole and a wall too.
    for (screw, edge, count) in [("M3", 6.0, 3), ("M5", 10.0, 2)] {
        let mut h = Fake::default();
        h.add_block("Chassis", 0, [0.0; 3], [320.0, 120.0, 5.0]);
        let out = run(&mut h, "split", json!({"body": body_pick("Chassis"), "joint": "lap", "screw": screw})).unwrap();
        let at = lap_screws(&h);
        assert_eq!((at.len(), out["seams"][0]["screws"].clone()), (count, json!(count)), "{at:?}");
        assert!(at.iter().all(|q| q[1] >= edge - 1e-9 && q[1] <= 120.0 - edge + 1e-9), "{screw}: {at:?}");
        assert!(out.get("warnings").is_none(), "{}", out["warnings"]);
    }
    // A plate thick enough for nut traps under M3 screws: the pocket, 6.58 mm across its corners,
    // and a wall come to less than two diameters.
    let mut h = Fake::default();
    h.add_block("Chassis", 0, [0.0; 3], [320.0, 120.0, 12.0]);
    let out = run(&mut h, "split", json!({"body": body_pick("Chassis"), "joint": "lap"})).unwrap();
    assert!(out["hardware"][0].as_str().unwrap().contains("pressed into the trap"), "{}", out["hardware"]);
    assert!(lap_screws(&h).iter().all(|q| q[1] >= 6.0 - 1e-9 && q[1] <= 114.0 + 1e-9));
    // A lap across a strip 20 mm wide holds one M3 screw 6 mm from both sides, and says so; M5s,
    // 10 mm in from each, none.
    for (screw, count) in [("M3", 1), ("M5", 0)] {
        let mut h = Fake::default();
        h.add_block("Strip", 0, [0.0; 3], [500.0, 20.0, 5.0]);
        let out = run(&mut h, "split", json!({"body": body_pick("Strip"), "joint": "lap", "screw": screw, "mode": "grid", "columns": 1, "rows": 2})).unwrap();
        let at = lap_screws(&h);
        assert_eq!(at.len(), count, "{screw}: {at:?}");
        assert!(at.iter().all(|q| (6.0..=14.0).contains(&q[1])), "{at:?}");
        let edge = if screw == "M3" { 6 } else { 10 };
        let warned = format!("seam A has room for {count} screw{} {edge} mm from the plate's edges and holes: a lap wants two at least", if count == 1 { "" } else { "s" });
        assert!(out["warnings"].as_array().unwrap().iter().any(|w| w.as_str().unwrap().starts_with(&warned)), "{}", out["warnings"]);
    }
}

/// A split of a box `size` with `params`, counted as SolidCraft counts its calls: the calls it
/// sent, the calls it planned before sending any, the mesh requests it gave each piece, its reply
/// and the design.
fn split_counted(size: [f64; 3], params: Value) -> (usize, usize, usize, Result<Value, Failure>, Fake) {
    let mut h = Fake::default();
    h.add_block("Part", 0, [0.0; 3], size);
    let mut p = params;
    p["body"] = body_pick("Part");
    entries::split::PLANNED.with(|c| c.set((0, 0)));
    let mut host = Counting { fake: h, calls: 0, corners: vec![] };
    let out = entries::execute(&mut host, "split", &p);
    let (planned, mesh) = entries::split::PLANNED.with(|c| c.get());
    (host.calls, planned, mesh, out, host.fake)
}

#[test]
fn a_split_counts_every_call_before_it_sends_one_and_stays_within_a_run() {
    use entries::split::{BUDGET, CYLINDER_CALLS, PROBE_CALLS};
    const { assert!(BUDGET <= 256) };
    // The largest runs of each kind of joint: a lap with eight nut-trapped M3 screws on its seam,
    // or M5s on two seams; a grid of six tiles with jigsaw edges; four pieces with eight dowels or
    // magnets on each seam; keys.
    for (size, params) in [
        ([320.0, 120.0, 12.0], json!({"joint": "lap", "mode": "grid", "columns": 2, "rows": 1, "apart": 10})),
        ([320.0, 120.0, 12.0], json!({"joint": "lap", "mode": "grid", "columns": 3, "rows": 1, "screw": "M5"})),
        ([320.0, 120.0, 5.0], json!({"joint": "lap"})),
        ([600.0, 400.0, 6.0], json!({"joint": "jigsaw", "mode": "grid"})),
        ([800.0, 200.0, 200.0], json!({"count": 8})),
        ([800.0, 200.0, 200.0], json!({"joint": "magnet", "count": 8, "apart": 10})),
        ([400.0, 60.0, 40.0], json!({"joint": "key"})),
    ] {
        let (sent, planned, mesh, out, _) = split_counted(size, params.clone());
        let pieces = out.as_ref().unwrap_or_else(|e| panic!("{params}: {e:?}"))["pieces"].as_array().unwrap().len();
        assert!(sent <= planned && planned <= BUDGET, "{params}: {sent} sent, {planned} planned");
        // A box's pieces mesh in one request and have no holes or curved regions to classify, no
        // component was active to make so again, and only the design's first part is grounded, to
        // be freed before it moves apart: a lap's run sends every other call it planned.
        if params["joint"] == "lap" {
            let grounded = if params.get("apart").is_some() { pieces - 1 } else { 0 };
            assert_eq!(sent + pieces * (mesh - 1 + CYLINDER_CALLS + PROBE_CALLS) + 1 + grounded, planned, "{params}");
        }
    }
    // Eight nut-trapped M3 screws on each of two seams: more than a run may send, so it is refused
    // for the screws (larger ones stand further apart) before anything changes. M5s fit, above.
    let (sent, _, _, out, h) = split_counted([320.0, 120.0, 12.0], json!({"joint": "lap", "mode": "grid", "columns": 3, "rows": 1}));
    match out {
        Err(Failure::Input("screw", why)) => assert!(why.contains("would take 290 SolidCraft commands") && why.contains("use larger screws") && why.contains("fewer columns or rows"), "{why}"),
        other => panic!("{other:?}"),
    }
    assert!(edits(&h).iter().all(|c| *c == "plugin.preview"), "{:?}", edits(&h));
    assert!(sent < 20, "{sent}");
    // Twelve pieces with eight dowels on each part of their seams: refused for the connectors.
    let (_, _, _, out, h) = split_counted([1000.0, 300.0, 300.0], json!({"count": 8}));
    match out {
        Err(Failure::Input("count", why)) => assert!(why.contains("set fewer connectors on each part of a seam"), "{why}"),
        other => panic!("{other:?}"),
    }
    assert!(edits(&h).iter().all(|c| *c == "plugin.preview"), "{:?}", edits(&h));
}
