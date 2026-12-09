//! The commands each entry sends, checked against omicore's fake host, which keeps a small model
//! of a SolidCraft design and answers from it where the plugin reads the answer.

use super::*;
use omicore::fake::Plugin;
use serde_json::{json, Value};

/// OmiDrive, as the fake host sees it.
pub(crate) struct Drive;

impl Plugin for Drive {
    const COMMANDS: &'static [&'static str] = &COMMANDS;
    const EDIT: bool = true;
    const JOINTS_AT_ONCE: bool = true;
}

/// The fake host, holding OmiDrive to the commands its manifest lists.
pub(crate) type Fake = omicore::fake::Fake<Drive>;

pub(crate) fn build(h: &mut Fake, entry: &str, params: Value) -> Result<Value, Failure> {
    entries::execute(h, entry, &params)
}

/// The commands that only read: an entry may send them before it refuses.
const READS: [&str; 2] = ["parameters.list", "plugin.preview"];

/// Whether the run changed nothing in the design.
fn nothing_built(h: &Fake) -> bool {
    h.names().iter().all(|c| READS.contains(c))
}

fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("{v} is not a number"))
}

const ENTRIES: [&str; 8] = ["shaft", "ujoint", "coupling", "bearing", "adaptor", "differential", "gearbox", "axle"];

#[test]
fn the_manifest_is_written_from_the_entries() {
    let text = plugin_json();
    let m: Value = serde_json::from_str(&text).unwrap();
    assert!(text.len() < 64 * 1024, "plugin.json is {} bytes; SolidCraft reads at most 64 KiB", text.len());
    let names: Vec<&str> = m["runtime"]["entries"].as_array().unwrap().iter().map(|e| e["name"].as_str().unwrap()).collect();
    assert_eq!(names[..8], ENTRIES);
    assert_eq!(names[8], "edit");
    assert!(names.len() <= 32);
    assert_eq!((&m["id"], &m["name"], &m["version"], &m["min_host_version"]), (&json!("omidrive"), &json!("OmiDrive"), &json!("0.51.0"), &json!("0.51.0")));
    assert_eq!(m["updates"], json!({"github": "omigamedev/omidrive"}));
    assert_eq!(m["runtime"]["ribbon_groups"], json!([{"label": "Drive", "icon": "icons/drive.svg", "entries": names}]));
    assert_eq!(m["runtime"]["commands"], json!(EDIT.commands(&COMMANDS)));
    let mut sorted = COMMANDS.to_vec();
    sorted.sort_unstable();
    assert_eq!(sorted, COMMANDS, "the commands, sorted");
    // Every field, its shared definition inlined, is the field as its entry declares it, its
    // condition as an editable entry's is written (`Edit::written`).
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
    // Every entry builds with its defaults: a component, a body and a print face at least.
    for entry in entries::all() {
        let mut h = Fake::default();
        let out = build(&mut h, entry.name, json!({})).unwrap_or_else(|e| panic!("{}: {e:?}", entry.name));
        assert!(out["components"].as_array().is_some_and(|c| !c.is_empty()), "{}", entry.name);
        assert!(!h.bodies().is_empty(), "{}", entry.name);
        assert!(out["print_faces"].as_array().is_some_and(|f| !f.is_empty()), "{}: {out}", entry.name);
    }
}

#[test]
fn no_field_is_dropped_when_a_script_leaves_its_controller_out() {
    // SolidCraft drops a field whose `when` names a field the params leave out: every field must
    // show at its controllers' defaults the way it does with them left out.
    for entry in entries::all().into_iter().chain([EDIT.entry()]) {
        assert!(schema::dropped_when_left_out(&entry).is_empty(), "{}: {:?}", entry.name, schema::dropped_when_left_out(&entry));
    }
}

/// Whether `when` holds as SolidCraft reads a script's `values`: a field the script leaves out is
/// missing, which matches neither `eq` nor `in`, and a `not` turns that over.
fn holds_in_solidcraft(when: &schema::When, values: &Value) -> bool {
    use schema::When::*;
    let given = |key: &str| values.get(key).filter(|v| !v.is_null()).cloned();
    match when {
        Is(field, value) => given(field).is_some_and(|v| v.as_str() == Some(value)),
        OneOf(field, among) => given(field).is_some_and(|v| v.as_str().is_some_and(|s| among.contains(&s))),
        NoneOf(field, among) => !given(field).is_some_and(|v| v.as_str().is_some_and(|s| among.contains(&s))),
        NonZero(field) => !given(field).is_some_and(|v| v.as_f64() == Some(0.0)),
        On(field) => given(field).is_some_and(|v| v.as_bool() == Some(true)),
        NotOff(field) => !given(field).is_some_and(|v| v.as_bool() == Some(false)),
        All(all) => all.iter().all(|w| holds_in_solidcraft(w, values)),
        Any(any) => any.iter().any(|w| holds_in_solidcraft(w, values)),
    }
}

/// The clauses of `when` that name what a field's controller shows it at, and hold at the
/// controller's default: SolidCraft drops the field when a script leaves that controller out,
/// though the plugin reads the controller as its default and the field as given.
fn clauses_holding_at_default(entry: &schema::Entry, when: &schema::When, out: &mut Vec<String>) {
    use schema::When::*;
    let default_choice = |key: &str| match entry.field(key).map(|f| &f.ty) {
        Some(schema::Ty::Choice { default, .. }) => Some(*default),
        _ => None,
    };
    match when {
        Is(field, value) if default_choice(field) == Some(*value) => out.push(format!("Is({field}, {value})")),
        OneOf(field, among) if default_choice(field).is_some_and(|d| among.contains(&d)) => out.push(format!("OneOf({field}, {among:?})")),
        On(field) if matches!(entry.field(field).map(|f| &f.ty), Some(schema::Ty::Flag { default: true })) => out.push(format!("On({field})")),
        All(all) | Any(all) => all.iter().for_each(|w| clauses_holding_at_default(entry, w, out)),
        _ => {}
    }
}

#[test]
fn no_clause_of_a_condition_holds_at_its_controllers_default() {
    // Clause by clause, inside an All or an Any too: a clause that holds at its controller's
    // default is written as NoneOf the other values, or NotOff its flag.
    for entry in entries::all() {
        for field in &entry.fields {
            let mut wrong = Vec::new();
            if let Some(when) = &field.when {
                clauses_holding_at_default(&entry, when, &mut wrong);
            }
            assert!(wrong.is_empty(), "{}.{}: {wrong:?}", entry.name, field.key);
        }
    }
}

#[test]
fn a_stepped_shaft_keeps_the_steps_a_script_gives_without_their_count() {
    // The count is 3 by default: a script that gives segment 2's size and segment 3's profile but
    // leaves the count out keeps them, in SolidCraft's reading of the form and in the plugin's.
    let script = json!({"kind": "stepped", "size_2": 8, "profile_3": "hex", "size_3": 5});
    let shaft = entries::find("shaft").unwrap();
    for key in ["size_2", "profile_3", "size_3"] {
        let when = shaft.field(key).unwrap().when.as_ref().unwrap();
        assert!(holds_in_solidcraft(when, &script), "SolidCraft drops {key}");
    }
    // Segment 4 shows for 4 segments and more: given without the count, the plugin builds 3.
    assert!(!holds_in_solidcraft(shaft.field("size_4").unwrap().when.as_ref().unwrap(), &json!({"kind": "stepped", "segments": "3"})));
    assert!(holds_in_solidcraft(shaft.field("size_4").unwrap().when.as_ref().unwrap(), &json!({"kind": "stepped", "segments": "4"})));
    let mut h = Fake::default();
    let out = build(&mut h, "shaft", script).unwrap();
    let sizes: Vec<f64> = out["sections"].as_array().unwrap().iter().map(|s| num(&s["size_mm"])).collect();
    assert_eq!(sizes.len(), 3, "{out}");
    assert_eq!((sizes[1], sizes[2]), (8.0, 5.0));
    assert_eq!(out["sections"][2]["profile"], json!("hex"));
}

#[test]
fn every_field_explains_itself_and_every_picture_is_in_the_package() {
    let mut named = std::collections::BTreeSet::new();
    for entry in entries::all().into_iter().chain([EDIT.entry()]) {
        for field in &entry.fields {
            assert!(!field.help.is_empty(), "{}.{} has no help", entry.name, field.key);
            if let Some(url) = field.link {
                assert!(url.starts_with("https://github.com/omigamedev/omidrive#") && url.len() > 40, "{}.{}: {url}", entry.name, field.key);
            }
            if let schema::Ty::Choice { options, .. } = &field.ty {
                let pictured = options.iter().filter(|o| o.image.is_some()).count();
                assert!(pictured == 0 || pictured == options.len(), "{}.{}: {pictured} of {} options have a picture", entry.name, field.key, options.len());
                named.extend(options.iter().filter_map(|o| o.image));
            }
        }
    }
    // Every choice of shapes is shown.
    for (entry, key) in [
        ("shaft", "kind"),
        ("shaft", "profile"),
        ("shaft", "end_a"),
        ("ujoint", "kind"),
        ("ujoint", "pins"),
        ("ujoint", "fix"),
        ("ujoint", "bore_a_shape"),
        ("coupling", "kind"),
        ("bearing", "kind"),
        ("bearing", "housing"),
        ("adaptor", "kind"),
        ("adaptor", "outside"),
        ("adaptor", "hold"),
        ("differential", "layout"),
        ("differential", "diff"),
        ("differential", "outdrive"),
        ("gearbox", "housing"),
        ("gearbox", "slipper"),
        ("axle", "kind"),
        ("axle", "links"),
    ] {
        let e = entries::find(entry).unwrap();
        let f = e.fields.iter().find(|f| f.key == key).unwrap_or_else(|| panic!("{entry}.{key}"));
        assert!(matches!(&f.ty, schema::Ty::Choice { options, .. } if options.iter().all(|o| o.image.is_some())), "{entry}.{key} has no pictures");
    }
    assert!(named.len() <= 256, "{} pictures", named.len());
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = root.join("pictures");
    for path in &named {
        let name = path.strip_prefix("pictures/").unwrap_or_else(|| panic!("{path} is not under pictures/"));
        assert!(name.ends_with(".png") && name.bytes().all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c)), "{path}");
        // The bore's shapes are omicore's pictures; build.sh copies them.
        let core = root.join("../../crates/omicore/pictures");
        let file = if dir.join(name).is_file() { dir.join(name) } else { core.join(name) };
        let bytes = std::fs::read(&file).unwrap_or_else(|e| panic!("{path}: {e} (tools/make_pictures.py draws it)"));
        assert!(bytes.len() <= 512 * 1024, "{path} is {} bytes", bytes.len());
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "{path} is not a PNG");
        let side = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
        assert!((1..=1024).contains(&side(16)) && (1..=1024).contains(&side(20)), "{path} is {} x {}", side(16), side(20));
    }
    // The package carries only the pictures the forms show, and every icon they name.
    for file in std::fs::read_dir(&dir).unwrap() {
        let name = file.unwrap().file_name().into_string().unwrap();
        assert!(named.contains(format!("pictures/{name}").as_str()), "pictures/{name} is shown by no option");
    }
    for icon in ["icons/shaft.svg", "icons/ujoint.svg", "icons/coupling.svg", "icons/bearing.svg", "icons/adaptor.svg", "icons/differential.svg", "icons/gearbox.svg", "icons/axle.svg", "icons/drive.svg", "icons/edit.svg"] {
        let svg = std::fs::read_to_string(root.join(icon)).unwrap_or_else(|e| panic!("{icon}: {e} (tools/make_icons.py draws it)"));
        assert!(svg.contains("viewBox=\"0 0 64 64\"") && !svg.contains("<text") && svg.len() < 64 * 1024, "{icon}");
    }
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
    let mut linked = std::collections::BTreeSet::new();
    for entry in entries::all().into_iter().chain([EDIT.entry()]) {
        for field in &entry.fields {
            if let Some(url) = field.link {
                let anchor = url.rsplit_once('#').unwrap().1;
                assert!(anchors.iter().any(|a| a == anchor), "{}.{}: no section #{anchor} in publish/README.md", entry.name, field.key);
                linked.insert(anchor);
            }
        }
    }
    // Every section the readme module names is linked from some field, Edit part's too.
    assert_eq!(linked.len(), 22, "{linked:?}");
}

#[test]
fn a_hex_shaft_lies_on_a_face_with_chamfered_ends_and_its_print_face_marked() {
    let mut h = Fake::default();
    let out = build(&mut h, "shaft", json!({})).unwrap();
    assert_eq!(out["components"], json!(["Shaft hex 6 x 60"]));
    assert_eq!(out["print"]["flat_below_axis_mm"], json!(3.0));
    // Extruded along its axis, chamfered at both ends by revolved cuts, a revolute joint.
    assert_eq!(h.features().iter().filter(|f| f.ends_with("chamfer")).count(), 2);
    let marks = h.args("body.print_face");
    assert_eq!(marks.len(), 1);
    // The point lies on the flat under it, well inside its length.
    let p = &marks[0]["point"];
    assert_eq!(num(&p[1]), -3.0);
    assert!(num(&p[2]) > 2.0 && num(&p[2]) < 58.0);
    assert_eq!(h.joints.len(), 1);
    assert!((num(&out["strength"]["torque_capacity_nm"]) - 20.0 * std::f64::consts::PI * 216.0 / 16.0 / 1000.0).abs() < 1e-3);
}

#[test]
fn a_splined_telescoping_pair_slides_its_travel_in_a_hex_tube() {
    let mut h = Fake::default();
    let out = build(&mut h, "shaft", json!({"kind": "telescoping", "profile": "spline", "size": 8, "length": 90})).unwrap();
    assert_eq!(out["components"].as_array().unwrap().len(), 2);
    // The spline cut into the shaft and into the tube, and the tube's top teeth under a roof.
    assert_eq!(h.args("shaft_spline.insert").len(), 2);
    assert!(h.features().iter().any(|f| f.ends_with("bore roof")));
    assert_eq!(out["travel_mm"], json!(20.0));
    let slider = h.args("joint.as_built").into_iter().find(|j| j["type"] == json!("slider")).unwrap();
    assert_eq!(slider["limits"], json!([[0.0, 20.0]]));
    // Pushed together and pulled out, it keeps the overlap in the tube.
    let pulled = num(&out["length_mm"]["pulled_out"]);
    assert!((pulled - num(&out["length_mm"]["pushed_together"]) - 20.0).abs() < 1e-9);
    assert_eq!(h.args("body.print_face").len(), 2);
}

#[test]
fn a_steel_shaft_is_a_reference_with_its_cut_length_and_clip() {
    let mut h = Fake::default();
    let out = build(&mut h, "shaft", json!({"material": "steel", "profile": "round", "size": 5, "end_a": "groove"})).unwrap();
    let hw = out["hardware"].as_array().unwrap();
    assert!(hw[0].as_str().unwrap().contains("Ø5 steel rod") && hw[0].as_str().unwrap().contains("cut to 60"));
    assert!(hw.iter().any(|l| l.as_str().unwrap().contains("DIN 6799")));
    assert!(h.args("body.print_face").is_empty(), "a bought rod is not printed");
    // Its body says so, so a print check over the design leaves it out (#82).
    assert_eq!(out["components"], json!(["Steel shaft round 5 x 60 (reference)"]), "{out}");
    assert!(out["bearings_that_fit"].as_array().unwrap().iter().any(|b| b == "MR105"));
}

#[test]
fn a_universal_joint_closes_a_loop_and_reports_its_ripple() {
    let mut h = Fake::default();
    let out = build(&mut h, "ujoint", json!({"angle": 20})).unwrap();
    assert_eq!(out["components"].as_array().unwrap().len(), 3);
    // Input on the design, cross on it, output on the cross, output on the design: four revolutes.
    let joints = h.args("joint.as_built");
    assert_eq!(joints.len(), 4);
    assert!(joints.iter().all(|j| j["type"] == json!("revolute")));
    // The ripple at 20°: cos 20° to 1 / cos 20°, a swing of 12.4 %.
    let (low, high, swing) = cardan::ripple(20f64.to_radians());
    assert!((num(&out["speed"]["min"]) - low).abs() < 1e-6 && (num(&out["speed"]["max"]) - high).abs() < 1e-6);
    assert!((num(&out["speed"]["ripple_percent"]) - 100.0 * swing).abs() < 1e-4);
    assert!(num(&out["angles"]["max_angle_deg"]) >= 35.0);
    // Bent: the cross and the output yoke are placed turned.
    assert!(h.args("occurrence.move").len() >= 2);
    assert_eq!(h.args("body.print_face").len(), 3);
}

#[test]
fn a_double_joint_runs_constant_with_its_centre_yoke_in_phase() {
    let mut h = Fake::default();
    let out = build(&mut h, "ujoint", json!({"kind": "double", "angle": 30, "pins": "steel", "fix": "cross_pin"})).unwrap();
    assert_eq!(out["components"].as_array().unwrap().len(), 5);
    assert_eq!(h.args("joint.as_built").len(), 6);
    assert_eq!(out["speed"]["ripple_percent"], json!(0.0));
    assert_eq!(out["angles"]["per_cross_deg"], json!(15.0));
    let hw = out["hardware"].as_array().unwrap();
    assert!(hw[0].as_str().unwrap().starts_with("8 × Ø2"), "{hw:?}");
}

#[test]
fn couplings_of_every_kind_turn_together() {
    for (kind, parts) in [("rigid", 1), ("clamp", 1), ("jaw", 3), ("oldham", 3), ("dog", 2), ("dogbone", 3), ("cvd", 3)] {
        let mut h = Fake::default();
        let out = build(&mut h, "coupling", json!({"kind": kind})).unwrap_or_else(|e| panic!("{kind}: {e:?}"));
        assert_eq!(out["components"].as_array().unwrap().len(), parts, "{kind}");
        assert_eq!(h.args("body.print_face").len(), parts, "{kind}");
        let links = h.args("joint.gear");
        match kind {
            "jaw" | "dog" | "dogbone" | "cvd" => assert_eq!(links.len(), 1, "{kind}"),
            _ => assert!(links.is_empty(), "{kind}"),
        }
    }
    // An Oldham disc slides on two sliders, square to each other.
    let mut h = Fake::default();
    build(&mut h, "coupling", json!({"kind": "oldham"})).unwrap();
    assert_eq!(h.args("joint.as_built").iter().filter(|j| j["type"] == json!("slider")).count(), 2);
    // A dogbone plunges in its cup within the plunge.
    let mut h = Fake::default();
    let out = build(&mut h, "coupling", json!({"kind": "dogbone", "plunge": 8})).unwrap();
    let slider = h.args("joint.as_built").into_iter().find(|j| j["type"] == json!("slider")).unwrap();
    assert_eq!(slider["limits"], json!([[-4.0, 4.0]]));
    assert!(num(&out["checks"]["angle_room_deg"]) >= 25.0);
}

#[test]
fn a_printed_bearing_turns_its_rollers_with_its_inner_race() {
    let mut h = Fake::default();
    let out = build(&mut h, "bearing", json!({})).unwrap();
    let n = num(&out["bearing"]["rolling"]["count"]) as usize;
    assert!(n >= 6);
    // One roller drawn, the rest placed copies.
    assert_eq!(h.args("occurrence.copy").len(), n - 1);
    assert_eq!(h.args("joint.gear").len(), n);
    assert!(h.args("joint.gear").iter().all(|g| g["internal"] == json!(true)));
    assert_eq!(h.args("body.print_face").len(), 3);
    // A bought bearing's seat in a flange on the toy grid.
    let mut h = Fake::default();
    let out = build(&mut h, "bearing", json!({"kind": "seat", "bearing": "608", "housing": "flange", "grid": "toy"})).unwrap();
    assert_eq!(out["bearing"]["bought"]["name"], json!("608"));
    assert_eq!(out["housing_mm"]["grid"]["pitch_mm"], json!(8.0));
    assert!(h.joints.is_empty(), "a seat does not move");
}

#[test]
fn adaptors_join_a_bought_part_to_a_printed_one() {
    for (params, word) in [
        (json!({}), "Adaptor d 5 to hex 8"),
        (json!({"kind": "bearing", "bearing": "608"}), "Adaptor d 5 to 608"),
        (json!({"kind": "ball_stud"}), "Ball-stud boss M3"),
        (json!({"kind": "spring_perch"}), "Spring perch 12 on d 5"),
    ] {
        let mut h = Fake::default();
        let out = build(&mut h, "adaptor", params.clone()).unwrap();
        assert_eq!(out["components"], json!([word]), "{params}");
        assert_eq!(h.args("body.print_face").len(), 1, "{params}");
        assert!(h.joints.is_empty(), "{params}");
    }
}

/// How deep in the face its sketches drew on the bed the print face of `body` was marked.
fn depth_in(h: &Fake, body: &str, sketches: &[String]) -> f64 {
    let (_, _, point) = h.print_faces.iter().find(|(b, _, _)| b == body).unwrap_or_else(|| panic!("{body} has no print face: {:?}", h.print_faces));
    assert_eq!(num(&point[2]), 0.0, "{body}: on the bed");
    let face: Vec<omicore::outline::Piece> = sketches.iter().flat_map(|s| h.sketch(s).unwrap_or_else(|| panic!("no sketch {s}"))).collect();
    omicore::outline::clearance(&face, [num(&point[0]), num(&point[1])])
}

/// Every standing part's print face is marked well inside the face it stands on, as the fake
/// recorded what the part drew there: clear of its bore and holes by omicore's margin, and of its
/// bed chamfer too, whatever the printer's elephant's foot (its chamfers are twice it, 0.3 to 0.6).
#[test]
fn every_standing_part_marks_its_print_face_deep_in_its_bed_face() {
    let sketches = |name: &str, whats: &[&str]| whats.iter().map(|w| format!("{name} {w} profile")).collect::<Vec<_>>();
    for ef in ["0 mm", "0.2 mm", "2 mm"] {
        let chamfer = if ef == "2 mm" { 0.6 } else { 0.4 };
        for (entry, params, body, whats, chamfered) in [
            ("coupling", json!({}), "Coupling sleeve 15 x 17.5", vec!["body", "bore A"], true),
            ("coupling", json!({"kind": "clamp", "bore_a": 8, "bore_b": 8}), "Coupling clamp 23 x 25", vec!["body", "bore A", "slit"], true),
            ("coupling", json!({"kind": "jaw"}), "Coupling jaw hub A 19", vec!["base", "bore"], true),
            ("coupling", json!({"kind": "dogbone"}), "Dogbone cup A 17.5", vec!["body", "bore"], true),
            ("adaptor", json!({}), "Adaptor d 5 to hex 8", vec!["body", "bore"], false),
            ("adaptor", json!({"kind": "bearing", "bearing": "608", "bore_shape": "hex", "bore": 5}), "Adaptor hex 5 to 608", vec!["collar", "bore"], false),
            ("adaptor", json!({"kind": "spring_perch"}), "Spring perch 12 on d 5", vec!["flange", "bore"], false),
            ("adaptor", json!({"kind": "ball_stud"}), "Ball-stud boss M3", vec!["base", "grid holes"], false),
            ("bearing", json!({"kind": "seat", "bearing": "MR63"}), "Bearing seat MR63", vec!["body", "lip hole"], false),
            ("bearing", json!({"kind": "bushing", "bore": 10}), "Bushing 10x22x7", vec!["body", "bore"], false),
        ] {
            let mut h = Fake::default();
            h.set_param("print_elephant_foot", ef, "mm");
            build(&mut h, entry, params.clone()).unwrap_or_else(|e| panic!("{entry} {params}: {e:?}"));
            let need = omicore::kit::PRINT_FACE_MARGIN + if chamfered { chamfer } else { 0.0 };
            let depth = depth_in(&h, body, &sketches(body, &whats));
            assert!(depth >= need - 1e-6, "{ef} {entry} {params}: {body}'s print face is {depth:.3} mm inside its face, not {need}");
        }
    }
}

#[test]
fn inputs_are_refused_before_anything_is_built() {
    for (entry, params, field) in [
        ("shaft", json!({"size": 1}), "size"),
        ("shaft", json!({"profile": "d", "flat": 2}), "flat"),
        ("shaft", json!({"material": "steel", "profile": "square"}), "profile"),
        ("shaft", json!({"material": "steel", "size": 10}), "size"),
        ("shaft", json!({"kind": "stepped", "material": "steel"}), "kind"),
        ("shaft", json!({"kind": "telescoping", "profile": "round"}), "profile"),
        ("shaft", json!({"kind": "telescoping", "length": 40}), "length"),
        ("shaft", json!({"end_a": "groove"}), "end_a"),
        ("shaft", json!({"end_a": "cross_hole", "pin": 4}), "pin"),
        ("shaft", json!({"length": 3, "end_a": "cross_hole"}), "length"),
        ("ujoint", json!({"outside": 8}), "outside"),
        ("ujoint", json!({"length": 12}), "length"),
        ("ujoint", json!({"angle": 60}), "angle"),
        ("ujoint", json!({"gap": 0.1}), "gap"),
        ("ujoint", json!({"kind": "double", "spacing": 1.1, "max_angle": 50}), "spacing"),
        ("coupling", json!({"outside": 6}), "outside"),
        ("coupling", json!({"length": 10}), "length"),
        ("coupling", json!({"kind": "dogbone", "pin": 5}), "pin"),
        ("bearing", json!({"outside": 12}), "outside"),
        ("bearing", json!({"rollers": 32}), "rollers"),
        ("bearing", json!({"kind": "thrust", "outside": 7}), "outside"),
        ("adaptor", json!({"kind": "sleeve", "outside_size": 5}), "outside_size"),
        ("adaptor", json!({"kind": "bearing", "bearing": "MR63"}), "bearing"),
        ("adaptor", json!({"kind": "spring_perch", "spring_id": 4}), "spring_id"),
        ("differential", json!({"spiders": "3"}), "side_teeth"),
        ("differential", json!({"spiders": "3", "side_teeth": 18, "steel_pin": true}), "steel_pin"),
        ("differential", json!({"layout": "centre", "ring_teeth": 30, "ring_module": 1}), "ring_teeth"),
        ("gearbox", json!({"idlers": 0}), "spur_teeth"),
        ("gearbox", json!({"slipper": "single", "preload": 20}), "preload"),
        ("gearbox", json!({"motor": "tt"}), "motor"),
        ("axle", json!({"tube": 8}), "tube"),
        ("axle", json!({"track": 80}), "track"),
        ("axle", json!({"kind": "portal", "track": 130}), "track"),
        ("axle", json!({"kind": "portal", "portal_in": 8, "portal_out": 8, "portal_module": 0.8}), "portal_in"),
    ] {
        let mut h = Fake::default();
        match build(&mut h, entry, params.clone()) {
            Err(Failure::Input(f, _)) => assert_eq!(f, field, "{entry} {params}"),
            other => panic!("{entry} {params}: {other:?}"),
        }
        assert!(nothing_built(&h), "{entry} {params}: {:?}", h.names());
    }
}

#[test]
fn sizes_follow_the_designs_scale_and_fits_its_printer() {
    // At 1/24 a default shaft is 3 mm across and 25 long.
    let mut h = Fake::default();
    h.set_param("omi_scale", "24", "");
    let out = build(&mut h, "shaft", json!({})).unwrap();
    assert_eq!(out["components"], json!(["Shaft hex 3 x 25"]));
    // A typed size is used as it is.
    let mut h = Fake::default();
    h.set_param("omi_scale", "24", "");
    assert_eq!(build(&mut h, "shaft", json!({"size": 8})).unwrap()["sections"][0]["size_mm"], json!(8.0));
    // The printer's fits: no hole compensation, a looser sliding fit in the slip tube.
    let mut h = Fake::default();
    h.set_param("print_hole_comp", "0 mm", "mm");
    h.set_param("print_fit_sliding", "0.5 mm", "mm");
    let out = build(&mut h, "shaft", json!({"kind": "telescoping", "length": 80})).unwrap();
    assert_eq!(out["tube"]["bore"]["drawn_mm"], json!(6.5));
    // A bad parameter is refused by its name.
    let mut h = Fake::default();
    h.set_param("omi_scale", "0", "");
    assert!(matches!(build(&mut h, "shaft", json!({})), Err(Failure::Input("omi_scale", _))));
}

#[test]
fn every_entry_builds_at_every_scale() {
    for n in [8, 10, 12, 16, 18, 24, 28] {
        for (entry, params) in [
            ("shaft", json!({})),
            ("shaft", json!({"kind": "telescoping"})),
            ("shaft", json!({"kind": "stepped", "segments": "4"})),
            ("ujoint", json!({})),
            ("ujoint", json!({"kind": "double"})),
            ("coupling", json!({})),
            ("coupling", json!({"kind": "jaw"})),
            ("coupling", json!({"kind": "dogbone"})),
            ("bearing", json!({})),
            ("bearing", json!({"kind": "seat", "housing": "pillow"})),
            ("adaptor", json!({})),
            ("adaptor", json!({"kind": "ball_stud"})),
            ("differential", json!({})),
            ("differential", json!({"layout": "centre"})),
            ("gearbox", json!({})),
            ("gearbox", json!({"slipper": "dual"})),
            ("axle", json!({})),
            ("axle", json!({"kind": "portal"})),
            ("axle", json!({"kind": "dead"})),
            ("axle", json!({"kind": "stub"})),
        ] {
            let mut h = Fake::default();
            h.set_param("omi_scale", &n.to_string(), "");
            build(&mut h, entry, params.clone()).unwrap_or_else(|e| panic!("1/{n} {entry} {params}: {e:?}"));
        }
    }
}

#[test]
fn a_preview_leaves_out_print_faces_and_joints() {
    for entry in ENTRIES {
        let mut h = Fake { preview: true, ..Fake::default() };
        let out = build(&mut h, entry, json!({})).unwrap();
        assert!(h.args("body.print_face").is_empty() && h.joints.is_empty(), "{entry}");
        assert!(out["components"].as_array().is_some_and(|c| !c.is_empty()));
    }
}

#[test]
fn the_largest_inputs_stay_within_a_runs_host_calls() {
    for (entry, params) in [
        ("shaft", json!({"kind": "stepped", "segments": "6", "profile": "spline", "size": 12, "profile_2": "spline", "size_2": 12, "profile_3": "keyed", "profile_4": "d", "profile_5": "hex", "profile_6": "square", "end_a": "cross_hole", "end_b": "cross_hole"})),
        ("shaft", json!({"kind": "telescoping", "profile": "spline", "size": 12, "end_a": "cross_hole", "end_b": "cross_hole", "length": 200})),
        ("ujoint", json!({"kind": "double", "pins": "steel", "fix": "cross_pin", "angle": 40})),
        ("coupling", json!({"kind": "clamp"})),
        ("coupling", json!({"kind": "jaw", "jaws": "4"})),
        ("bearing", json!({"rollers": 0, "housing": "pillow", "outside": 80, "bore": 60})),
        ("bearing", json!({"kind": "ball", "bore": 60, "housing": "flange", "bolts": "4"})),
        ("differential", json!({"steel_pin": true, "spiders": "4"})),
        ("differential", json!({"layout": "centre", "steel_pin": true})),
        ("gearbox", json!({"idlers": 3, "slipper": "dual", "steel_pin": true})),
        ("gearbox", json!({"idlers": 3, "slipper": "dual", "outdrive": "hex", "housing": "frame"})),
        ("gearbox", json!({"idlers": 3, "slipper": "dual", "spiders": "4", "outdrive": "cup"})),
        ("axle", json!({"kind": "portal", "steel_pin": true, "links": "4link"})),
        ("axle", json!({"kind": "portal", "steel_pin": true, "links": "4link", "pinion_teeth": 20, "bushings": true})),
        ("axle", json!({"kind": "portal", "steel_pin": true, "links": "panhard", "portal_in": 13, "portal_out": 29})),
        ("axle", json!({"steel_pin": true, "links": "4link"})),
    ] {
        let mut h = Fake::default();
        build(&mut h, entry, params.clone()).unwrap_or_else(|e| panic!("{entry} {params}: {e:?}"));
        assert!(h.calls.len() <= 256, "{entry} {params}: {} host calls", h.calls.len());
    }
}

/// The gearbox that makes the most host calls, and how many: three idlers, a dual slipper and a
/// steel cross pin, its halves joined by printed pins (the posts' screws off), whose copies cost
/// one call each ([`omicore::model::Run::again_by`]). Counted exactly, so that a step more is seen
/// before a run nears its 256; with the screws on, fewer.
#[test]
fn the_largest_gearbox_leaves_room_in_a_runs_host_calls() {
    let count = |params: Value| {
        let mut h = Fake::default();
        build(&mut h, "gearbox", params.clone()).unwrap_or_else(|e| panic!("{params}: {e:?}"));
        h.calls.len()
    };
    let worst = count(json!({"idlers": 3, "slipper": "dual", "steel_pin": true}));
    assert_eq!(worst, WORST_GEARBOX_CALLS);
    for other in [json!({"idlers": 3, "slipper": "dual", "steel_pin": true, "screws": true}), json!({"idlers": 3, "slipper": "dual", "steel_pin": true, "screws": true, "bushings": true}), json!({"idlers": 3, "slipper": "dual", "outdrive": "cup", "spiders": "4", "steel_pin": true})] {
        assert!(count(other.clone()) <= worst, "{other}: {}", count(other.clone()));
    }
}

/// The axle that makes the most host calls, and how many: a portal axle with a 20-tooth pinion,
/// printed bushings and steel pins (main 249, 253 with the print-defects pass's bands and bore
/// before the differential's pins became shifted copies and the housing's end seats, bore spans
/// and screw holes took their sketches again). Counted exactly, as the gearbox's is.
#[test]
fn the_largest_axle_leaves_room_in_a_runs_host_calls() {
    let count = |params: Value| {
        let mut h = Fake::default();
        build(&mut h, "axle", params.clone()).unwrap_or_else(|e| panic!("{params}: {e:?}"));
        h.calls.len()
    };
    let worst = count(json!({"kind": "portal", "steel_pin": true, "links": "4link", "pinion_teeth": 20, "bushings": true}));
    assert_eq!(worst, WORST_AXLE_CALLS);
    const { assert!(WORST_AXLE_CALLS <= 252) };
    for other in [
        json!({"kind": "portal", "steel_pin": true, "links": "panhard", "pinion_teeth": 20, "bushings": true}),
        json!({"kind": "portal", "steel_pin": true, "links": "3link", "pinion_teeth": 20, "bushings": true, "spiders": "4"}),
        json!({"kind": "portal", "steel_pin": true, "links": "4link", "pinion_teeth": 20, "bushings": true, "ring_teeth": 100}),
        json!({"kind": "portal", "links": "4link", "pinion_teeth": 20, "bushings": true}),
        json!({"steel_pin": true, "links": "4link", "pinion_teeth": 20, "bushings": true}),
    ] {
        assert!(count(other.clone()) <= worst, "{other}: {}", count(other.clone()));
    }
}

/// [`the_largest_axle_leaves_room_in_a_runs_host_calls`]'s count.
const WORST_AXLE_CALLS: usize = 247;

/// [`the_largest_gearbox_leaves_room_in_a_runs_host_calls`]'s count.
const WORST_GEARBOX_CALLS: usize = 248;

/// Other values for a field than its default: every choice, the other state of a flag, and for a
/// number a few that turn options on or stay near the default.
fn other_values(field: &schema::Field) -> Vec<Value> {
    match &field.ty {
        schema::Ty::Choice { options, .. } => options.iter().map(|o| json!(o.value)).collect(),
        schema::Ty::Flag { default } => vec![json!(!default)],
        schema::Ty::Int { default, min, max } => [*min, default + 1, 8, 12, *max].iter().filter(|v| (*min..=*max).contains(v) && *v != default).map(|v| json!(v)).collect(),
        schema::Ty::Num { default, min, max, open } => [0.0, 0.3, 1.2, 2.0, 4.0, 6.0, 12.0, 30.0, 60.0, default * 1.5]
            .iter()
            .filter(|v| **v <= *max && (if *open { **v > *min } else { **v >= *min }) && **v != *default)
            .map(|v| json!(v))
            .collect(),
        schema::Ty::Pick { .. } | schema::Ty::Text { .. } => Vec::new(),
    }
}

#[test]
fn every_input_of_every_entry_can_change_without_the_plugin_failing() {
    // Each input alone, and with the options that show more fields turned on: an input may be
    // refused, nothing may panic, and a refusal builds nothing.
    let mut runs = 0;
    for entry in entries::all() {
        let bases = match entry.name {
            "shaft" => vec![json!({}), json!({"kind": "stepped", "segments": "6"}), json!({"kind": "telescoping", "profile": "spline", "size": 8}), json!({"material": "steel", "profile": "round", "size": 5})],
            "ujoint" => vec![json!({}), json!({"kind": "double", "angle": 20}), json!({"pins": "steel", "fix": "cross_pin"})],
            "coupling" => vec![json!({}), json!({"kind": "jaw"}), json!({"kind": "oldham"}), json!({"kind": "dogbone"}), json!({"kind": "clamp"})],
            "bearing" => vec![json!({}), json!({"kind": "ball", "housing": "pillow"}), json!({"kind": "seat", "housing": "flange"}), json!({"kind": "bushing"})],
            "adaptor" => vec![json!({}), json!({"kind": "bearing"}), json!({"kind": "ball_stud"}), json!({"kind": "spring_perch"})],
            "differential" => vec![json!({}), json!({"layout": "centre"}), json!({"diff": "spool"})],
            "gearbox" => vec![json!({}), json!({"slipper": "dual"}), json!({"housing": "frame", "idlers": 2})],
            "axle" => vec![json!({}), json!({"kind": "portal"}), json!({"kind": "dead"}), json!({"kind": "stub"})],
            _ => vec![json!({})],
        };
        for base in bases {
            for field in &entry.fields {
                for value in other_values(field) {
                    let mut params = base.clone();
                    params[field.key] = value;
                    let mut h = Fake::default();
                    match build(&mut h, entry.name, params.clone()) {
                        Ok(out) => assert!(out["components"].as_array().is_some_and(|c| !c.is_empty()), "{} {params}", entry.name),
                        Err(Failure::Input(..)) => assert!(nothing_built(&h), "{} {params}: refused after {:?}", entry.name, h.names()),
                        Err(other) => panic!("{} {params}: {other:?}", entry.name),
                    }
                    runs += 1;
                }
            }
        }
    }
    assert!(runs > 1000, "{runs}");
}

#[test]
fn a_differential_drives_its_case_and_lets_its_outdrives_differ() {
    let mut h = Fake::default();
    let out = build(&mut h, "differential", json!({})).unwrap();
    let d = &out["differential"];
    // Four spiders between 16-tooth side gears: twice 16 shares out among four.
    assert_eq!(d["spiders"]["assembly"], json!("2 × 16 ÷ 4 = 8, whole"));
    assert_eq!(d["ratio"], json!(3.076923));
    // Revolutes for the case, the pinion, both side gears and the four spiders; couplings from the
    // pinion to the case, and from side gear A to side gear B and to each spider.
    let joints = h.args("joint.as_built");
    assert_eq!(joints.iter().filter(|j| j["type"] == json!("revolute")).count(), 8);
    assert_eq!(h.args("joint.gear").len(), 6);
    // The case's other half, the ring, the cross and the eight pins, held on half A by one group.
    let groups = h.args("joint.rigid_group");
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0]["occurrences"].as_array().unwrap().len(), 1 + 2 + 1 + 8);
    // The dogbone that plunges in its cups leans as far as Bone::room lets it.
    assert!(num(&d["outdrives"]["cup"]["angle_room_deg"]) >= 20.0, "{d}");
    // A spool: no spiders, the outdrives keyed in the case, nothing to couple but the pinion.
    let mut h = Fake::default();
    let out = build(&mut h, "differential", json!({"diff": "spool"})).unwrap();
    assert!(out["components"].as_array().unwrap().iter().all(|c| !c.as_str().unwrap().contains("spider")));
    assert_eq!(h.args("joint.gear").len(), 1);
}

#[test]
fn a_gearbox_reports_its_ratio_speed_torque_and_slipper_force() {
    let mut h = Fake::default();
    let out = build(&mut h, "gearbox", json!({"slipper": "single", "bought_spring": true, "spring_rate": 10, "preload": 2})).unwrap();
    let g = &out["gearbox"];
    // 60 / 15 × 52 / 20.
    assert_eq!(g["ratio"], json!(10.4));
    assert!((num(&g["output_speed_rpm"]) - 3000.0 * 7.4 / 10.4).abs() < 1e-3, "{g}");
    // One idler: two meshes inside, and the spur's: three, each losing its share.
    assert!((num(&g["torque"]["multiplier"]) - 10.4 * drive::MESH_EFFICIENCY.powi(3)).abs() < 1e-3);
    // 10 N/mm squeezed 2 mm: 20 N, slipping at n μ F r.
    let sl = &g["slipper"];
    assert_eq!(sl["spring"]["force_n"], json!(20.0));
    let r = num(&sl["pad_mean_radius_mm"]);
    assert!((num(&sl["slip_torque_nm"]) - drive::slip_torque(1, drive::PAD_FRICTION, 20.0, r)).abs() < 1e-6);
    // The pinion drives the top shaft, the top gear the idler, the idler the differential.
    assert!(h.args("joint.gear").len() >= 3);
    // A printed spring's force follows its rate, worked from the wire.
    let mut h = Fake::default();
    let out = build(&mut h, "gearbox", json!({"slipper": "dual"})).unwrap();
    let sp = &out["gearbox"]["slipper"]["spring"];
    assert!((num(&sp["force_n"]) - num(&sp["rate_n_per_mm"]) * num(&sp["squeeze_mm"])).abs() < 0.01, "{sp}");
    assert_eq!(out["gearbox"]["slipper"]["faces"], json!(2));
}

#[test]
fn an_axle_turns_both_wheel_ends_through_its_differential() {
    let mut h = Fake::default();
    let out = build(&mut h, "axle", json!({})).unwrap();
    let a = &out["axle"];
    assert_eq!(a["ring_and_pinion"], json!("40 / 13 = 3.08"));
    // The halves join with four M3 screws; the half-shafts turn with their side gears.
    assert!(a["hardware"].as_array().unwrap().iter().any(|l| l.as_str().unwrap().starts_with("4 × M3")));
    assert!(h.args("joint.rigid_group").len() >= 4);
    // A portal's wheel stubs follow the half-shafts' own turns, 12 to 24, a loop through the case.
    let mut h = Fake::default();
    let out = build(&mut h, "axle", json!({"kind": "portal"})).unwrap();
    let portal = h.args("joint.gear").into_iter().filter(|g| g["ra"] == json!(12.0) && g["rb"] == json!(24.0)).count();
    assert_eq!(portal, 2);
    assert_eq!(out["axle"]["portal"]["drop_mm"], json!(18.0));
    assert!((num(&out["axle"]["overall_ratio"]) - 40.0 / 13.0 * 2.0).abs() < 1e-3);
    // A stub axle: a stub and its cup, turning on the design.
    let mut h = Fake::default();
    let out = build(&mut h, "axle", json!({"kind": "stub"})).unwrap();
    assert_eq!(out["components"].as_array().unwrap().len(), 2);
    assert!(num(&out["axle"]["cup"]["angle_room_deg"]) >= 20.0);
}

// ---- Edit part -----------------------------------------------------------------------------------

/// Runs `entry` as the plugin does: through Edit, which records the run, or, given `op`, edits
/// the parts of that record.
fn edit(h: &mut Fake, entry: &str, params: Value) -> Value {
    EDIT.execute(h, entry, &params).unwrap_or_else(|e| panic!("{entry} {params}: {e:?}"))
}

/// Where placement `occurrence` is, as a placement.
fn place(h: &Fake, occurrence: u64) -> model::Place {
    let m = h.placement(occurrence).unwrap_or_else(|| model::Place::HOME.matrix());
    let column = |c: usize| [m[c], m[4 + c], m[8 + c]];
    model::Place { x: column(0), y: column(1), z: column(2), at: column(3) }
}

fn close(a: model::Place, b: model::Place, what: &str) {
    let pairs = [(a.at, b.at), (a.x, b.x), (a.y, b.y), (a.z, b.z)];
    assert!(pairs.iter().all(|(p, q)| (0..3).all(|i| (p[i] - q[i]).abs() < 1e-6)), "{what}: {a:?} is not {b:?}");
}

/// `into` with the keys of `from` laid over it.
fn merged(into: &Value, from: &Value) -> Value {
    let mut out = into.clone();
    for (k, v) in from.as_object().unwrap() {
        out[k] = v.clone();
    }
    out
}

#[test]
fn every_entry_is_editable_and_edit_part_opens_the_form_that_made_a_part() {
    assert_eq!(EDITABLE, ENTRIES);
    let mut h = Fake::default();
    assert_eq!(edit(&mut h, "differential", json!({"ring_teeth": 42}))["record"], json!("1"));
    assert_eq!(edit(&mut h, "shaft", json!({"length": 80}))["record"], json!("2"));
    // A spider opens the differential's form, filled in; a face of the shaft the shaft's.
    let spider = h.bodies().into_iter().map(|(b, _)| b).find(|b| b.contains("spider")).unwrap();
    let opened = edit(&mut h, "edit", json!({"part": [{"type": "body", "name": spider}]}));
    assert_eq!((opened["entry"].clone(), opened["record"].clone()), (json!("differential"), json!("1")));
    assert_eq!(h.forms.last().unwrap(), &("differential".to_string(), json!({"ring_teeth": 42, "op": "1"})));
    let shaft = h.bodies().into_iter().map(|(b, _)| b).find(|b| b.starts_with("Shaft")).unwrap();
    let opened = edit(&mut h, "edit", json!({"part": [{"type": "face", "body": shaft, "index": 2}]}));
    assert_eq!((opened["entry"].clone(), opened["record"].clone()), (json!("shaft"), json!("2")));
}

#[test]
fn every_entry_is_changed_where_the_user_put_it_and_its_joints_turn_as_far_again() {
    use model::Place;
    for (entry, first, change) in [
        ("shaft", json!({}), json!({"length": 80})),
        ("shaft", json!({"kind": "telescoping", "profile": "spline", "size": 8}), json!({"travel": 25})),
        ("ujoint", json!({"kind": "double", "angle": 20}), json!({"bore_a": 5})),
        ("coupling", json!({"kind": "jaw"}), json!({"bore_b": 6})),
        ("coupling", json!({"kind": "dogbone"}), json!({"length": 50})),
        ("bearing", json!({"housing": "pillow", "rollers": 6}), json!({"outside": 26})),
        ("bearing", json!({"kind": "seat", "housing": "flange"}), json!({"bearing": "608"})),
        ("adaptor", json!({"kind": "bearing"}), json!({"length": 12})),
        ("differential", json!({}), json!({"ring_teeth": 42})),
        ("differential", json!({"layout": "centre"}), json!({"outdrive": "hex"})),
        ("gearbox", json!({}), json!({"spur_teeth": 70})),
        ("gearbox", json!({"slipper": "single"}), json!({"preload": 3})),
        ("axle", json!({}), json!({"track": 220})),
        ("axle", json!({"kind": "portal"}), json!({"portal_in": 13})),
        ("axle", json!({"kind": "stub"}), json!({"knuckle": 12})),
    ] {
        let what = format!("{entry} {first} + {change}");
        let mut h = Fake::default();
        edit(&mut h, entry, first.clone());
        // The user moves the whole set half a radian round and away, and turns its first joint
        // that nothing else drives 15 degrees (a slider 2 mm).
        let user = Place::about_z(0.5).then(&Place::shift([12.0, 34.0, 56.0]));
        let occurrences: Vec<u64> = h.comps.iter().flat_map(|c| c.placed.iter().map(|p| p.0)).collect();
        for o in &occurrences {
            let at = place(&h, *o).then(&user);
            h.put(*o, at.matrix());
        }
        let followers: Vec<u64> = h.links.iter().map(|(_, b)| *b).collect();
        let turned = h.joints.iter().position(|j| (j.kind == "revolute" || j.kind == "slider") && !followers.contains(&j.id));
        let value = |i: usize, h: &Fake| if h.joints[i].kind == "slider" { 2.0 } else { 15.0 };
        if let Some(i) = turned {
            h.joints[i].value = value(i, &h);
        }
        h.forget_calls();
        let out = edit(&mut h, entry, merged(&change, &json!({"op": "1"})));
        assert!(out["edited"] == json!("in place") || out["edited"] == json!("rebuilt"), "{what}: {out}");
        // As a new run of the edited inputs makes it: its parts, bodies, joints and couplings.
        let mut fresh = Fake::default();
        let made = build(&mut fresh, entry, merged(&first, &change)).unwrap();
        assert_eq!(out["components"], made["components"], "{what}");
        assert_eq!((h.bodies().len(), h.joints.len(), h.links.len()), (fresh.bodies().len(), fresh.joints.len(), fresh.links.len()), "{what}");
        assert_eq!(h.args("joint.rigid_group").len(), fresh.args("joint.rigid_group").len(), "{what}");
        // Every placement where a new run puts it, then where the user put the set.
        for c in &fresh.comps {
            let now = h.comps.iter().find(|d| d.name == c.name).unwrap_or_else(|| panic!("{what}: no {}", c.name));
            assert_eq!(now.placed.len(), c.placed.len(), "{what}: {}", c.name);
            for (k, (o, _)) in c.placed.iter().enumerate() {
                close(place(&h, now.placed[k].0), place(&fresh, *o).then(&user), &format!("{what}: {} {k}", c.name));
            }
        }
        // The joint the user turned is turned as far again.
        if let Some(i) = turned {
            let v = value(i, &fresh);
            assert!(h.joints.iter().any(|j| j.value == v), "{what}: {:?}", h.joints);
        }
        assert_eq!(out["print_faces"].as_array().map(Vec::len), made["print_faces"].as_array().map(Vec::len), "{what}");
    }
}

#[test]
fn a_sets_joints_go_in_one_call_and_its_rigid_groups_and_couplings_are_made_again() {
    let mut h = Fake::default();
    edit(&mut h, "gearbox", json!({}));
    let old: Vec<u64> = h.joints.iter().map(|j| j.id).collect();
    assert!(h.joints.iter().filter(|j| j.kind == "rigid").count() >= 10);
    h.forget_calls();
    edit(&mut h, "gearbox", json!({"spur_teeth": 70, "op": "1"}));
    // Every joint, the rigid groups' too, in one call; then the groups and the gears made again.
    let deleted = h.args("selection.delete");
    assert_eq!(deleted.len(), 1);
    let mut gone: Vec<u64> = deleted[0]["joints"].as_array().unwrap().iter().map(|j| j.as_u64().unwrap()).collect();
    gone.sort_unstable();
    assert_eq!(gone, old);
    assert!(h.args("joint.delete").is_empty());
    let mut fresh = Fake::default();
    build(&mut fresh, "gearbox", json!({"spur_teeth": 70})).unwrap();
    assert_eq!(h.args("joint.rigid_group"), fresh.args("joint.rigid_group"));
    assert_eq!(h.args("joint.gear").len(), fresh.args("joint.gear").len());
    assert!(h.joints.iter().all(|j| !old.contains(&j.id)));
}

#[test]
fn a_shafts_spline_is_changed_in_place_with_the_shaft_at_its_origin() {
    use model::Place;
    let mut h = Fake::default();
    edit(&mut h, "shaft", json!({"profile": "spline", "size": 8}));
    let occurrence = h.comps[0].placed[0].0;
    let user = Place::shift([40.0, 0.0, 10.0]);
    h.put(occurrence, place(&h, occurrence).then(&user).matrix());
    h.forget_calls();
    let out = edit(&mut h, "shaft", json!({"length": 80, "op": "1"}));
    assert_eq!(out["edited"], json!("in place"));
    // No new spline: the shaft's own is redefined, with the shaft back at its origin.
    assert!(h.args("shaft_spline.insert").is_empty());
    let names = h.names();
    let spline = names.iter().enumerate().position(|(i, n)| *n == "timeline.redefine" && h.calls[i].1["command"] == json!("shaft_spline.insert")).unwrap();
    let home = names.iter().enumerate().position(|(i, n)| *n == "occurrence.move" && h.calls[i].1["to_matrix"] == json!(Place::HOME.matrix())).unwrap();
    assert!(home < spline, "{names:?}");
    assert_eq!(h.calls[spline].1["params"]["length"], json!(80.0));
    close(place(&h, occurrence), user, "the shaft where the user put it");
}

#[test]
fn an_edit_stays_within_the_host_calls_a_run_has() {
    // SolidCraft gives a run 256 host calls. An edit deletes the joints in one call and makes
    // them again, changes only the sketches and features that changed, and moves only the parts
    // that move: one size of the largest sets at a time. The axle's differential's module and
    // gears touch most of its parts, and come nearest (about 240 calls).
    for (entry, first, changes) in [
        ("differential", json!({"steel_pin": true, "spiders": "4"}), vec![json!({"ring_teeth": 42}), json!({"side_teeth": 18}), json!({"diff_module": 1.2}), json!({"spider_teeth": 8}), json!({"outdrive": "hex"})]),
        ("gearbox", json!({"idlers": 3, "slipper": "dual", "steel_pin": true}), vec![json!({"spur_teeth": 70}), json!({"top_teeth": 22}), json!({"gear_module": 1.2}), json!({"diff_module": 1.2}), json!({"preload": 3})]),
        ("axle", json!({}), vec![json!({"track": 220}), json!({"ring_teeth": 42}), json!({"diff_module": 1.2}), json!({"spider_teeth": 8}), json!({"side_teeth": 12})]),
        ("axle", json!({"kind": "portal", "steel_pin": true, "links": "4link"}), vec![json!({"track": 220}), json!({"ring_module": 1.2}), json!({"pinion_teeth": 8}), json!({"diff_module": 1.2}), json!({"spider_teeth": 8}), json!({"portal_module": 1.2})]),
        ("ujoint", json!({"kind": "double", "pins": "steel", "fix": "cross_pin", "angle": 40}), vec![json!({"pins": "filament"}), json!({"angle": 30})]),
        ("bearing", json!({"kind": "ball", "bore": 60, "housing": "flange", "bolts": "4"}), vec![json!({"bore": 55}), json!({"kind": "roller"})]),
    ] {
        for change in changes {
            let mut h = Fake::default();
            edit(&mut h, entry, first.clone());
            h.forget_calls();
            edit(&mut h, entry, merged(&merged(&first, &change), &json!({"op": "1"})));
            assert!(h.calls.len() <= 245, "{entry} {first} + {change}: {} host calls", h.calls.len());
        }
    }
}

/// The weak loads OmiDrive knows of and keeps, each a body's name's start, the start of its line
/// and why, with the issue or the fix it waits on (docs/audits/layer-lines.md lists them). A
/// fix that lands takes its line off this list.
const ACCEPTED_WEAK: &[(&str, &str, &str)] = &[
    ("Half-shaft", "the hex screw's pilot in its end:", "an M3 screw cuts its thread in a pilot along the shaft, which lies in the layers; ranked 21 (#85): the steel shaft option, or an E-clip or a cross pin"),
    ("Axle stub", "the hex screw's pilot in its end:", "as the half-shafts' (ranked 21, #85)"),
    ("Axle wheel stub", "the hex screw's pilot in its end:", "as the half-shafts' (ranked 21, #85)"),
    ("Stub axle", "the hex screw's pilot in its end:", "as the half-shafts' (ranked 21, #85)"),
    ("Diff ring", "the teeth:", "no way up lays a steep bevel's teeth in the layers; ranked 12 (#85): a 25° pressure angle, a bigger module, PA or PETG"),
    ("Axle diff ring", "the teeth:", "as the differential's ring (ranked 12, #85)"),
    ("Diff side gear", "the teeth:", "a side gear's pitch angle is about 58°: as the ring's (ranked 12, #85)"),
    ("Axle diff side gear", "the teeth:", "as the differential's side gears (ranked 12, #85)"),
    ("Gearbox diff side gear", "the teeth:", "as the differential's side gears (ranked 12, #85)"),
    ("Diff spider", "the teeth:", "a spider's teeth slant about 32° from the layers, on its back or its toe: as the ring's (ranked 12, #85)"),
    ("Axle diff spider", "the teeth:", "as the differential's spiders (ranked 12, #85)"),
    ("Gearbox diff spider", "the teeth:", "as the differential's spiders (ranked 12, #85)"),
    ("Coupling sleeve", "the set screws' thread:", "a set screw lying in a standing hub only keeps the shaft from sliding out, the D or hex carries the torque; ranked 11 (#85): a captive nut or an insert"),
    ("Coupling jaw hub", "the set screw's thread:", "as the sleeve's (ranked 11, #85)"),
    ("Coupling dog hub", "the set screw's thread:", "as the sleeve's (ranked 11, #85)"),
    ("Coupling Oldham hub", "the set screw's thread:", "as the sleeve's (ranked 11, #85)"),
    ("Dogbone cup", "the set screw's thread:", "as the sleeve's (ranked 11, #85)"),
    ("CVD cup", "the set screw's thread:", "as the sleeve's (ranked 11, #85)"),
    ("Diff cup", "the set screw's thread:", "as the sleeve's (ranked 11, #85)"),
    ("Gearbox diff cup", "the set screw's thread:", "as the sleeve's (ranked 11, #85)"),
    ("Stub axle cup", "the set screw's thread:", "as the sleeve's (ranked 11, #85)"),
    ("Coupling Oldham hub", "the tongue:", "with bores of 8 mm and more the tongue's width is held to the printer's longest bridge, so its root takes more than a printed shaft's torque across the layers; ranked 22 (#85): a jaw coupling, or steel pins through the tongue"),
    ("U-joint yoke", "the printed pins:", "pins printed in place lie at 45° to print at all; ranked 22 (#85): the filament or steel pins option"),
    ("U-joint centre yoke", "the printed pins:", "as the yokes' (ranked 22, #85)"),
    ("U-joint cross", "the printed pins:", "as the yokes' (ranked 22, #85)"),
    ("U-joint cross", "the ring's sides:", "the ring prints in place with the pins, at 45° (ranked 22, #85)"),
    ("Stepped shaft", "the key:", "as the keyed shaft's (ranked 22, #85, and #82)"),
    ("Slip shaft keyed", "the key:", "as the keyed shaft's (ranked 22, #85, and #82)"),
    ("Shaft keyed", "the key:", "the key stands on top to print without support, and is for bought keyed hubs; ranked 22 (#85) and #82: the key drawn at 3 o'clock"),
    ("Shaft spline", "the spline's teeth on top and below:", "a plain spline lying on its flat is cut to print, and few of its teeth carry against a Shaft Spline hub, fewer still within 30° of the layers; the line gives the count (ranked 22, #85, and #82): a hex or square shaft, or steel"),
    ("Slip shaft spline", "the spline's teeth on top and below:", "the teeth that print lying do not bear in the layers: their 45° faces stand farther off along the turn than the involutes, so the reshaped spline is the printable one, not a strong one (#82): a hex or square slip shaft"),
    ("Slip tube", "the spline's teeth on top and below:", "as the slip shaft's: the bore's teeth take the same 45° faces, which do not bear in the layers (#82): a hex or square slip shaft"),
    ("Slip tube", "the bore, which", "a wall typed under three lines (the default is sized); the wall field is the user's"),
    ("Gearbox half", "the posts, joined by printed pins:", "printed pins join the halves when Screws is off (#85): Screws on runs an M3 through each post into half A's floor"),
    ("Gearbox half", "the idlers' journals and shoulders, too thin round an M3 for a screw:", "where the idlers' shaft is 4 mm or less (1/12 and smaller), its journal leaves less than two lines round an M3; ranked 16 (#85)"),
    ("Gearbox half", "the idlers' shoulders, too thin round an M3 for a screw:", "as half A's journals (ranked 16, #85)"),
];

/// The scales the sweep runs every entry's defaults at.
const SWEEP_SCALES: [&str; 11] = ["5", "6", "8", "12", "14", "16", "18", "20", "24", "28", "32"];

/// The sweep's runs a scale refuses, as the form would: each a run's label. At 1/5 and 1/6 the
/// default 540 can is larger than the default spur and pinion leave room for; at 1/24 and smaller
/// a panhard's lug does not fit on the short tube.
const SWEEP_REFUSED: &[&str] = &[
    r#"axle {"links":"panhard"} at 1/24"#,
    r#"axle {"links":"panhard"} at 1/28"#,
    r#"axle {"links":"panhard"} at 1/32"#,
    r#"gearbox {} at 1/5"#,
    r#"gearbox {} at 1/6"#,
    r#"gearbox {"idlers":2,"screws":true} at 1/5"#,
    r#"gearbox {"idlers":2,"screws":true} at 1/6"#,
    r#"gearbox {"bushings":true,"screws":true} at 1/5"#,
    r#"gearbox {"bushings":true,"screws":true} at 1/6"#,
];

/// Every printed body every entry makes, with its defaults, with each of its host cases' inputs (at
/// their scale) and with the sizes a mitigation depends on, declares its loads against its layers,
/// and none is weak but those [`ACCEPTED_WEAK`] lists.
#[test]
fn every_printed_body_declares_its_loads_and_none_is_weak_unless_accepted() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("plugin-tests");
    let mut runs: Vec<(String, String, Value, Option<String>)> = ENTRIES.iter().map(|e| (format!("{e} defaults"), e.to_string(), json!({}), None)).collect();
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(Result::ok).map(|f| f.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    files.sort();
    for path in files {
        let case: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let design = case.get("design").and_then(Value::as_str).map(str::to_owned);
        let entry = case["entry"].as_str().unwrap_or_default().to_string();
        if entry == "edit" || case["expect"].get("error").is_some() || design.as_deref().is_some_and(|d| d.starts_with("recorded-")) {
            continue;
        }
        runs.push((path.file_name().unwrap().to_string_lossy().into_owned(), entry, case["params"].clone(), design));
    }
    // What the host cases leave out, where a mitigation depends on a size: every entry's defaults
    // at every scale; the axle's lugs and fin, every link set on a dead beam; the cups' prongs and
    // the couplings' jaws; the gearbox's idlers and posts with screws.
    let scaled = |entry: &str, params: Value, scale: &str| (format!("{entry} {params} at 1/{scale}"), entry.to_string(), params, Some(format!("scale-{scale}.sc")));
    let mut more = vec![];
    for scale in SWEEP_SCALES {
        for entry in ENTRIES.iter().filter(|e| **e != "edit") {
            more.push(scaled(entry, json!({}), scale));
        }
        more.push(scaled("shaft", json!({"profile": "keyed", "size": 10}), scale));
        more.push(scaled("ujoint", json!({"pins": "steel"}), scale));
        more.push(scaled("bearing", json!({"housing": "flange"}), scale));
        more.push(scaled("bearing", json!({"kind": "seat", "housing": "flange"}), scale));
        for links in ["3link", "4link", "panhard"] {
            more.push(scaled("axle", json!({"links": links}), scale));
            more.push(scaled("axle", json!({"kind": "dead", "links": links}), scale));
        }
        more.push(scaled("coupling", json!({"kind": "dogbone"}), scale));
        more.push(scaled("coupling", json!({"kind": "jaw"}), scale));
        more.push(scaled("gearbox", json!({"idlers": 2, "screws": true}), scale));
        more.push(scaled("gearbox", json!({"screws": true, "bushings": true}), scale));
    }
    runs.extend(more);
    for (entry, params) in [
        ("coupling", json!({"kind": "dogbone", "ball": 12, "bone": 4, "pin": 2, "plunge": 8})),
        ("coupling", json!({"kind": "jaw", "jaws": "4", "bore_a": 8, "bore_b": 8})),
        ("coupling", json!({"kind": "dog", "bore_a": 8, "bore_b": 8})),
        ("coupling", json!({"kind": "oldham", "bore_a": 8, "bore_b": 8})),
        ("shaft", json!({"kind": "telescoping", "profile": "hex", "size": 10, "wall": 1.2})),
        ("shaft", json!({"kind": "telescoping", "profile": "keyed", "size": 10})),
        // The pairs a recorded design carries: the default spline pair, 6 mm, and a 10 mm pair
        // with main's overlap typed.
        ("shaft", json!({"kind": "telescoping", "profile": "spline"})),
        ("shaft", json!({"kind": "telescoping", "profile": "spline", "size": 10, "overlap": 1.5})),
        ("shaft", json!({"profile": "spline"})),
        ("shaft", json!({"kind": "stepped", "segments": "2", "profile": "keyed", "size": 10, "profile_2": "round"})),
        ("gearbox", json!({"idlers": 3, "housing": "frame", "screws": true})),
        ("axle", json!({"kind": "stub"})),
    ] {
        runs.push((format!("{entry} {params}"), entry.to_string(), params, None));
    }
    let mut broken = Vec::new();
    let mut refused = Vec::new();
    let mut seen = vec![false; ACCEPTED_WEAK.len()];
    for (label, entry, params, design) in &runs {
        let mut h = Fake::default();
        if let Some(d) = design.as_deref() {
            h.set_param("omi_scale", d.trim_start_matches("scale-").trim_end_matches(".sc"), "");
        }
        let out = match build(&mut h, entry, params.clone()) {
            Ok(out) => out,
            // A scale the inputs do not fit at (a 540 can at 1/5, a panhard's lug on a short tube)
            // is refused: those are counted, and must be the ones [`SWEEP_REFUSED`] expects.
            Err(Failure::Input(field, why)) if label.contains(" at 1/") => {
                refused.push(format!("{label}: {field} {why}"));
                continue;
            }
            Err(e) => panic!("{label}: {e:?}"),
        };
        broken.extend(omicore::grain::audit(&out, ACCEPTED_WEAK).into_iter().map(|b| format!("{label}: {b}")));
        for l in out["layer_lines"].as_array().into_iter().flatten() {
            let body = l["body"].as_str().unwrap_or_default();
            for line in l.get("weak").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
                for (k, (b, start, _)) in ACCEPTED_WEAK.iter().enumerate() {
                    seen[k] |= body.starts_with(b) && line.starts_with(start);
                }
            }
        }
    }
    broken.sort();
    broken.dedup();
    assert!(broken.is_empty(), "{} weak or undeclared:\n{}", broken.len(), broken.join("\n"));
    let labels: Vec<String> = refused.iter().map(|r| r.split(": ").next().unwrap_or_default().to_string()).collect();
    let mut want: Vec<String> = SWEEP_REFUSED.iter().map(|s| s.to_string()).collect();
    want.sort();
    let mut got = labels.clone();
    got.sort();
    assert_eq!(got, want, "the runs refused:\n{}", refused.join("\n"));
    // An acceptance no run needs any more comes off the list.
    for (k, seen) in seen.iter().enumerate() {
        assert!(seen, "{:?} accepts a weak load no run has", ACCEPTED_WEAK[k]);
    }
}
