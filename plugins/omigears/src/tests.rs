//! The commands each entry sends, checked against omicore's fake host, which keeps a small model
//! of a SolidCraft design and answers from it where the plugin reads the answer.

use super::*;
use omicore::fake::*;
use serde_json::{json, Value};

/// OmiGears, as the fake host sees it.
pub(crate) struct Gears;

impl Plugin for Gears {
    const COMMANDS: &'static [&'static str] = &COMMANDS;
    const EDIT: bool = true;
    const JOINTS_AT_ONCE: bool = true;
}

/// The fake host, holding OmiGears to the commands its manifest lists.
pub(crate) type Fake = omicore::fake::Fake<Gears>;

fn build(h: &mut Fake, entry: &str, params: Value) -> Result<Value, Failure> {
    entries::build(h, entry, &params)
}

/// Whether the design is as it was: a refusal may come after the run's reads (whether it is a
/// preview, the printer profile), never after a command that changes anything.
pub(crate) fn untouched(h: &Fake) -> bool {
    h.names().iter().all(|c| entries::READS.contains(c))
}

/// Each body marked to print on a face, and the point that marked it, in the order marked.
pub(crate) fn print_points(h: &Fake) -> Vec<(String, [f64; 3])> {
    h.print_faces.iter().map(|(body, _, p)| (body.clone(), [0, 1, 2].map(|i| p[i].as_f64().unwrap_or(f64::NAN)))).collect()
}

/// The radii of the circles of the sketch whose name ends with `sketch`, in its order.
fn circles(h: &Fake, sketch: &str) -> Vec<f64> {
    let sketch = h.timeline.iter().find(|f| f.name.ends_with(sketch)).unwrap_or_else(|| panic!("no {sketch}"));
    sketch.args["sketch"]["curves"].as_array().unwrap().iter().filter(|c| c["type"] == json!("circle")).map(|c| c["r"].as_f64().unwrap()).collect()
}

/// The radius of the first circle of the sketch whose name ends with `sketch`: a part's bore.
fn circle(h: &Fake, sketch: &str) -> f64 {
    circles(h, sketch)[0]
}

#[test]
fn the_manifest_is_written_from_the_entries() {
    let text = plugin_json();
    let m: Value = serde_json::from_str(&text).unwrap();
    let names: Vec<&str> = m["runtime"]["entries"].as_array().unwrap().iter().map(|e| e["name"].as_str().unwrap()).collect();
    assert_eq!(names.last(), Some(&"edit"));
    assert!(text.len() < 64 * 1024, "plugin.json is {} bytes; SolidCraft reads at most 64 KiB", text.len());
    assert!(names.len() <= 32, "{} entries; a plugin holds at most 32", names.len());
    // SolidCraft 0.51 counts only the plugin's own computing against an entry's 30 s: every entry
    // is an ordinary one, previewed as its form changes, none a long job.
    assert_eq!((m["version"].clone(), m["min_host_version"].clone()), (json!(env!("CARGO_PKG_VERSION")), json!("0.51.0")));
    assert!(m["runtime"]["entries"].as_array().unwrap().iter().all(|e| e.get("job").is_none()));
    // The commands are listed in order, each once.
    assert!(COMMANDS.windows(2).all(|w| w[0] < w[1]), "{COMMANDS:?}");
    // Every field, its shared definition inlined as SolidCraft inlines it (the keys beside `$ref`
    // over the definition's), is the field as its entry declares it, its condition as an editable
    // entry's is written (`Edit::written`).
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
    // Every entry builds with its defaults.
    for entry in entries::all() {
        let mut h = Fake::default();
        let out = build(&mut h, entry.name, json!({})).unwrap_or_else(|e| panic!("{}: {e:?}", entry.name));
        assert!(out["components"].as_array().is_some_and(|c| !c.is_empty()), "{}", entry.name);
    }
}

#[test]
fn every_field_explains_itself_and_every_picture_is_in_the_package() {
    let mut all = entries::all();
    all.push(EDIT.entry());
    let mut named = std::collections::BTreeSet::new();
    for entry in &all {
        for field in &entry.fields {
            assert!(!field.help.is_empty(), "{}.{} has no help", entry.name, field.key);
            // A "More about this field" link opens a section of the README.
            if let Some(url) = field.link {
                assert!(url.starts_with("https://github.com/omigamedev/omigears#") && url.len() > 39, "{}.{}: {url}", entry.name, field.key);
            }
            if let schema::Ty::Choice { options, .. } = &field.ty {
                // A choice is drawn whole or not at all: the list shows every option's picture.
                let pictured = options.iter().filter(|o| o.image.is_some()).count();
                assert!(pictured == 0 || pictured == options.len(), "{}.{}: {pictured} of {} options have a picture", entry.name, field.key, options.len());
                named.extend(options.iter().filter_map(|o| o.image));
            }
        }
    }
    // What SolidCraft takes: at most 256 pictures, each a PNG of at most 512 KiB and 1024 x 1024
    // under a plain relative name.
    assert!(named.len() <= 256, "{} pictures", named.len());
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("pictures");
    for path in &named {
        let name = path.strip_prefix("pictures/").unwrap_or_else(|| panic!("{path} is not under pictures/"));
        assert!(name.ends_with(".png") && name.bytes().all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c)), "{path}");
        // A shared field's picture is omicore's; build.sh copies it into the package.
        let core = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/omicore/pictures");
        let file = if dir.join(name).is_file() { dir.join(name) } else { core.join(name) };
        let bytes = std::fs::read(&file).unwrap_or_else(|e| panic!("{path}: {e} (tools/make_pictures.py draws it)"));
        assert!(bytes.len() <= 512 * 1024, "{path} is {} bytes", bytes.len());
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "{path} is not a PNG");
        // The IHDR chunk comes first: its width and height.
        let side = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
        assert!((1..=1024).contains(&side(16)) && (1..=1024).contains(&side(20)), "{path} is {} x {}", side(16), side(20));
    }
    // The package carries only the pictures the forms show.
    for file in std::fs::read_dir(&dir).unwrap() {
        let name = file.unwrap().file_name().into_string().unwrap();
        assert!(named.contains(format!("pictures/{name}").as_str()), "pictures/{name} is shown by no option");
    }
}

#[test]
fn a_spur_gear_is_a_component_with_one_sketch_and_one_extrude() {
    let mut h = Fake::default();
    let out = build(&mut h, "spur", json!({"teeth": 24, "module": 1.5, "thickness": 8, "bore": 5, "fit": "exact"})).unwrap();
    // Machined, it needs no printer profile; it asks only whether it is a preview.
    assert_eq!(
        h.names(),
        ["plugin.preview", "document.inspect", "component.list", "component.create", "timeline.add", "solid.extrude", "body.print_face", "component.activate", "browser.visibility"]
    );
    assert_eq!(h.args("component.create")[0], &json!({"name": "Spur gear z24 m1.5", "parent": 0, "grounded": false}));
    let sketch = h.sketches()[0];
    assert_eq!((sketch["name"].clone(), sketch["component"].clone(), sketch["plane"].clone()), (json!("Spur gear z24 m1.5 profile"), json!(1), json!({"type": "origin", "name": "XY"})));
    // Per tooth: two flanks, each a straight foot, a fillet and a curve, and two lands; then the bore.
    let curves = sketch["sketch"]["curves"].as_array().unwrap();
    let count = |kind: &str| curves.iter().filter(|c| c["type"] == json!(kind)).count();
    assert_eq!((count("spline"), count("circle")), (48, 1));
    assert_eq!(count("arc"), 24 * 4, "tip land, root land and two fillets a tooth");
    assert!(curves.iter().all(|c| c["fixed"] == json!(true)));
    let extrude = h.args("solid.extrude")[0];
    assert_eq!(extrude, &json!({"sketch": 3, "distance": 8.0, "operation": "new", "name": "Spur gear z24 m1.5", "body_name": "Spur gear z24 m1.5"}));
    assert_eq!(h.args("component.activate")[0], &json!({"component": "root"}));
    assert_eq!(out["body"], json!("Spur gear z24 m1.5"));
    assert_eq!(out["components"], json!(["Spur gear z24 m1.5"]));
    assert_eq!(out["pitch_diameter_mm"], json!(36.0));
    assert_eq!(out["fit"]["backlash_mm"], json!(0.0));
    // Nothing is placed or joined: one gear on XY stays where it is drawn.
    assert!(h.args("occurrence.move").is_empty() && h.args("joint.as_built").is_empty());
    // It lies on its bottom face, marked midway between the bore (2.5) and the root circle (16.125).
    assert_eq!(print_points(&h), [("Spur gear z24 m1.5".to_string(), [9.3125, 0.0, 0.0])]);
    assert_eq!(out["print_faces"], json!(["Spur gear z24 m1.5"]));
    // Its sketches are hidden with its Sketches folder (placement 2).
    assert_eq!(h.args("browser.visibility")[0], &json!({"visible": false, "tree_folders": ["o:2/sketches"]}));
}

#[test]
fn a_mating_gear_is_placed_in_mesh_and_geared_to_the_first() {
    let mut h = Fake::default();
    let out = build(&mut h, "spur", json!({"teeth": 20, "mate_teeth": 30, "plane": "XZ"})).unwrap();
    assert_eq!(out["components"], json!(["Spur gear z20 m2", "Spur gear z30 m2"]));
    assert_eq!(out["centre_distance_mm"], json!(50.0));
    assert_eq!(out["ratio"], json!(1.5));
    // Printing is the default fit: 0.1 mm off every tooth, bores the hole compensation and the
    // snug fit larger, holes parts turn on the hole compensation and the sliding fit.
    assert_eq!(out["fit"], json!({"made_by": "print", "backlash_mm": 0.1, "bore_clearance_mm": 0.35, "running_clearance_mm": 0.55}));
    let moves = h.args("occurrence.move");
    assert_eq!(moves.len(), 2, "both parts are laid on XZ, the mate also moved out");
    // On XZ the axis is along Y, the set's x along X: the mate sits 50 out on X.
    let m: Vec<f64> = moves[1]["to_matrix"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    assert_eq!((m[3], m[7], m[11]), (50.0, 0.0, 0.0));
    assert_eq!((m[2], m[6], m[10]), (0.0, 1.0, 0.0), "its axis along Y");
    let joints = h.args("joint.as_built");
    assert_eq!(joints.len(), 2);
    assert_eq!(joints[0]["type"], json!("revolute"));
    assert_eq!((joints[0]["a"].clone(), joints[0]["b"].clone()), (json!(0), json!(2)), "from the design to the gear's placement");
    let gear = h.args("joint.gear")[0];
    assert_eq!((gear["a"].clone(), gear["b"].clone()), (json!("Spur gear z20 m2 axis"), json!("Spur gear z30 m2 axis")));
    assert_eq!((gear["ra"].clone(), gear["rb"].clone()), (json!(20.0), json!(30.0)));
    assert_eq!(out["joints"], json!(["Spur gear z20 m2 axis", "Spur gear z30 m2 axis"]));
    // Without joints the parts are only placed.
    let mut h = Fake::default();
    build(&mut h, "spur", json!({"mate_teeth": 30, "joints": false})).unwrap();
    assert!(h.args("joint.as_built").is_empty() && h.args("joint.gear").is_empty());
    // Two gears of the same teeth have names of their own.
    let mut h = Fake::default();
    let out = build(&mut h, "spur", json!({"mate_teeth": 20})).unwrap();
    assert_eq!(out["components"], json!(["Spur gear z20 m2", "Spur gear z20 m2 mate"]));
    // Both parts go into the design, not the second into the first, which is active by then.
    assert!(h.args("component.create").iter().all(|c| c["parent"] == json!(0)));
}

#[test]
fn helical_and_herringbone_gears_are_swept_with_a_twist() {
    let mut h = Fake::default();
    let out = build(&mut h, "helical", json!({"helix_angle": 30, "hand": "left", "thickness": 20, "mate_teeth": 40})).unwrap();
    let sweeps = h.args("solid.sweep");
    assert_eq!(sweeps.len(), 2);
    let t = out["lead_mm"].as_f64().unwrap();
    assert!(t > 0.0);
    assert!(sweeps[0]["twist"].as_str().unwrap().starts_with('-'), "left hand twists the other way");
    assert!(!sweeps[1]["twist"].as_str().unwrap().starts_with('-'), "the mate has the other hand");
    assert_eq!(sweeps[0]["path"], json!(["axis"]));
    assert_eq!(out["components"], json!(["Helical gear z20 m2 LH30", "Helical gear z40 m2 RH30"]));
    // The path is drawn through the axis: sketch y is the height.
    let path = h.sketches()[1];
    assert_eq!(path["plane"]["plane"]["y_dir"], json!([0.0, 0.0, 1.0]));
    assert_eq!(path["sketch"]["curves"][0]["id"], json!("axis"));

    let mut h = Fake::default();
    let out = build(&mut h, "herringbone", json!({"thickness": 20, "bore": 8, "bore_shape": "hex", "hub": 6})).unwrap();
    let sweeps = h.args("solid.sweep");
    assert_eq!(sweeps.len(), 2);
    assert_eq!((sweeps[0]["operation"].clone(), sweeps[1]["operation"].clone()), (json!("new"), json!("join")));
    assert_eq!(sweeps[1]["targets"], json!([out["body"].clone()]));
    assert_eq!((sweeps[0]["path"].clone(), sweeps[1]["path"].clone()), (json!(["up"]), json!(["down"])));
    // Both halves start at mid-width.
    assert_eq!(h.sketches()[0]["plane"]["distance"], json!("10"));
    // The hub is joined on the top face, round the hexagonal bore.
    let hub = h.args("solid.extrude")[0];
    assert_eq!((hub["operation"].clone(), hub["distance"].clone()), (json!("join"), json!(6.0)));
    let hub_sketch = h.sketches()[3];
    assert_eq!(hub_sketch["plane"]["distance"], json!("20"));
    assert_eq!(out["bore"]["shape"], json!("hex"));
    assert_eq!(out["bore"]["drawn_mm"], json!(8.35), "0.2 mm of hole compensation and 0.15 of snug fit for a printed hole");
}

#[test]
fn inputs_are_refused_before_anything_changes() {
    for (entry, params, field) in [
        ("spur", json!({"teeth": 3}), "teeth"),
        ("spur", json!({"bore": 100}), "bore"),
        ("spur", json!({"mate_teeth": 3}), "mate_teeth"),
        ("spur", json!({"mate_teeth": 30, "mate_bore": 100}), "mate_bore"),
        ("spur", json!({"crowning": 1}), "crowning"),
        ("spur", json!({"bore": 5, "bore_shape": "d", "bore_flat": 9}), "bore_flat"),
        ("spur", json!({"hub": 5, "hub_diameter": 500}), "hub_diameter"),
        ("helical", json!({"helix_angle": 0}), "helix_angle"),
        ("helical", json!({"hand": "up"}), "hand"),
        ("worm-wheel", json!({"starts": 9}), "starts"),
        ("spur", json!({"fit": "custom", "backlash": 3}), "backlash"),
    ] {
        let mut h = Fake::default();
        match build(&mut h, entry, params.clone()) {
            Err(Failure::Input(f, _)) => assert_eq!(f, field, "{entry} {params}"),
            other => panic!("{entry} {params}: {other:?}"),
        }
        assert!(untouched(&h), "{entry} {params}: nothing changed, but {:?} ran", h.names());
    }
}

#[test]
fn a_shifted_pair_keeps_its_root_clearance_and_advice_can_be_followed() {
    // x = 0.8 on 20 teeth against 20: the centre distance grows by less than 0.8 modules, and
    // both gears' tips come down by the rest.
    let mut h = Fake::default();
    let out = build(&mut h, "spur", json!({"profile_shift": 0.8, "mate_teeth": 20, "fit": "exact"})).unwrap();
    let grown = out["centre_distance_mm"].as_f64().unwrap() - 40.0;
    let cut = out["tip_shortening_mm"].as_f64().unwrap();
    assert!(grown > 1.2 && grown < 1.6, "{grown}");
    assert!((cut - (1.6 - grown)).abs() < 1e-9);
    assert_eq!(out["mate"]["tip_shortening_mm"], out["tip_shortening_mm"]);
    assert!((out["tip_diameter_mm"].as_f64().unwrap() - (2.0 * (20.0 + 2.0 * 1.8) - 2.0 * cut)).abs() < 1e-9);
    // No shift, no shortening.
    let mut h = Fake::default();
    assert!(build(&mut h, "spur", json!({"mate_teeth": 20})).unwrap().get("tip_shortening_mm").is_none());
    // Six teeth: the shift that would avoid undercut points the teeth, so less is advised.
    let mut h = Fake::default();
    let out = build(&mut h, "spur", json!({"teeth": 6})).unwrap();
    let warning = out["warnings"][0].as_str().unwrap();
    assert!(warning.contains("reduces it") || warning.contains("use more teeth"), "{warning}");
    let mut h = Fake::default();
    let out = build(&mut h, "spur", json!({"teeth": 14})).unwrap();
    assert!(out["warnings"][0].as_str().unwrap().contains("A profile shift of 0.181 avoids it"), "{}", out["warnings"][0]);
}

#[test]
fn what_solidcraft_or_the_mesh_cannot_take_is_refused_by_its_own_input() {
    for (entry, params, field) in [
        // 6 teeth of module 1 at 45 degrees over 110 mm: more than four turns of twist.
        ("helical", json!({"teeth": 6, "module": 1, "helix_angle": 45, "thickness": 110}), "thickness"),
        // Five starts on q = 5: a 45 degree lead.
        ("worm-wheel", json!({"starts": 5, "diameter_factor": 5}), "starts"),
    ] {
        let mut h = Fake::default();
        match build(&mut h, entry, params.clone()) {
            Err(Failure::Input(f, _)) => assert_eq!(f, field, "{entry} {params}"),
            other => panic!("{entry} {params}: {other:?}"),
        }
        assert!(untouched(&h));
    }
}

#[test]
fn a_second_gear_of_the_same_inputs_gets_names_of_its_own() {
    let mut h = Fake::default();
    let a = build(&mut h, "spur", json!({})).unwrap();
    let b = build(&mut h, "spur", json!({})).unwrap();
    assert_eq!((a["body"].clone(), b["body"].clone()), (json!("Spur gear z20 m2"), json!("Spur gear z20 m2 (2)")));
    assert_eq!(b["components"], json!(["Spur gear z20 m2 (2)"]));
}

#[test]
fn a_printed_gear_is_told_what_a_nozzle_makes_of_it() {
    // Module 0.5: finer than a 0.4 mm nozzle prints well, and its tips are thinner than a line.
    let mut h = Fake::default();
    let out = build(&mut h, "spur", json!({"module": 0.5})).unwrap();
    let warnings: Vec<&str> = out["warnings"].as_array().unwrap().iter().map(|w| w.as_str().unwrap()).collect();
    assert!(warnings.iter().any(|w| w.contains("small for a 0.4 mm nozzle")), "{warnings:?}");
    assert!(warnings.iter().any(|w| w.contains("less than one printed line")), "{warnings:?}");
    // A machined one is not.
    let mut h = Fake::default();
    assert_eq!(build(&mut h, "spur", json!({"module": 0.5, "fit": "exact"})).unwrap()["warnings"], json!([]));
    // Module 2 prints as it is.
    let mut h = Fake::default();
    assert_eq!(build(&mut h, "spur", json!({})).unwrap()["warnings"], json!([]));
    // A helical gear too narrow for its teeth to overlap along the face says so, whatever the fit.
    let mut h = Fake::default();
    let out = build(&mut h, "helical", json!({"thickness": 5, "fit": "exact"})).unwrap();
    assert!(out["warnings"][0].as_str().unwrap().contains("18.4 mm"), "{}", out["warnings"]);
    let mut h = Fake::default();
    assert_eq!(build(&mut h, "helical", json!({"fit": "exact"})).unwrap()["warnings"], json!([]));
    let mut h = Fake::default();
    assert_eq!(build(&mut h, "worm-wheel", json!({"fit": "exact"})).unwrap()["warnings"], json!([]), "a worm wheel's lean is its worm's lead");
}

#[test]
fn a_printed_ring_and_its_pinion_are_told_what_a_nozzle_makes_of_them() {
    let warnings = |out: &Value| -> Vec<String> { out["warnings"].as_array().unwrap().iter().map(|w| w.as_str().unwrap().to_owned()).collect() };
    // A 64P ring and its 20-tooth pinion: what a 64P spur pair is told, the module once, and the
    // pinion's tips, the narrower, as a spur's.
    let mut h = Fake::default();
    let out = build(&mut h, "internal", json!({"tooth_size": "64p", "pinion_teeth": 20})).unwrap();
    let mut h = Fake::default();
    let spur = build(&mut h, "spur", json!({"tooth_size": "64p"})).unwrap();
    assert_eq!(warnings(&out), warnings(&spur), "{}", out["warnings"]);
    assert_eq!(warnings(&out).len(), 2, "{}", out["warnings"]);
    assert!(warnings(&out)[0].contains("module 0.396875 is small for a 0.4 mm nozzle"), "{}", out["warnings"]);
    assert!(warnings(&out)[1].contains("less than one printed line"), "{}", out["warnings"]);
    // A 64P ring alone: its own tips, wider than a pinion's, still under a line.
    let mut h = Fake::default();
    let alone = warnings(&build(&mut h, "internal", json!({"tooth_size": "64p"})).unwrap());
    assert_eq!(alone.len(), 2, "{alone:?}");
    assert!(alone[1].contains("less than one printed line") && alone[1] != warnings(&out)[1], "{alone:?}");
    // Machined, or of module 2, nothing is said.
    for params in [json!({"tooth_size": "64p", "pinion_teeth": 20, "fit": "exact"}), json!({"pinion_teeth": 20}), json!({})] {
        let mut h = Fake::default();
        assert_eq!(build(&mut h, "internal", params.clone()).unwrap()["warnings"], json!([]), "{params}");
    }
}

/// The note on teeth whose tips are under one printed line, on numbers: it follows the design's
/// printer profile (its line, 1.05 × the nozzle), gives the tips' width and the line's, and is
/// given exactly when the tips are narrower than the line.
#[test]
fn a_gear_whose_tips_are_under_one_line_of_the_profile_is_told_so_with_both_widths() {
    use omicore::settings::{line_width, Printer};
    for nozzle in [0.15, 0.25, 0.4, 0.6, 0.8] {
        let printer = Printer { nozzle, line: line_width(nozzle), ..Printer::default() };
        let line = printer.line;
        for land in [0.5 * line, line - 0.01, line + 0.01, 2.0 * line] {
            let notes = crate::entries::print_notes(2.0, land, &printer);
            let under = notes.iter().filter(|n| n.contains(&format!("{land:.2} mm wide")) && n.contains(&format!("({line:.2} mm, a {nozzle} mm nozzle)"))).count();
            assert_eq!((notes.len(), under), if land < line { (1, 1) } else { (0, 0) }, "{nozzle} {land}: {notes:?}");
        }
        // The module note at 2.5 nozzles, the 1 mm main gave a 0.4 mm nozzle.
        assert_eq!(crate::entries::print_notes(2.5 * nozzle - 0.01, 0.0, &printer).len(), 1, "{nozzle}");
        assert!(crate::entries::print_notes(2.5 * nozzle, 0.0, &printer).is_empty(), "{nozzle}");
    }
    // A 64P ring and its 20-tooth pinion: under a 0.4 mm nozzle's 0.42 mm line, so told; on a
    // 0.15 mm nozzle's 0.16 mm line, their 0.17 mm tips print, and nothing is said of them.
    let notes = |nozzle: f64| -> Vec<String> {
        let mut h = Fake::default();
        h.set_param("print_nozzle", &format!("{nozzle} mm"), "mm");
        h.set_param("print_layer", "0.08 mm", "mm");
        let out = build(&mut h, "internal", json!({"tooth_size": "64p", "pinion_teeth": 20})).unwrap();
        out["warnings"].as_array().unwrap().iter().map(|w| w.as_str().unwrap().to_owned()).filter(|w| w.contains("tips are")).collect()
    };
    let coarse = notes(0.4);
    assert!(coarse.len() == 1 && coarse[0].contains("(0.42 mm, a 0.4 mm nozzle)"), "{coarse:?}");
    let land: f64 = coarse[0].split("tips are ").nth(1).and_then(|s| s.split(' ').next()).unwrap().parse().unwrap();
    assert!(land < 0.42 && land > 0.15, "{land}");
    assert!(notes(0.15).is_empty(), "{:?}", notes(0.15));
}

#[test]
fn a_printed_bore_takes_the_hole_compensation_and_a_fit_class_from_the_designs_printer() {
    let near = |v: &Value, x: f64| (v.as_f64().unwrap() - x).abs() < 1e-9;
    // A design without the printer's parameters takes the P2S's: a bore on its shaft the hole
    // compensation and the snug fit, 0.2 + 0.15 (the plan, section 4.4).
    let mut h = Fake::default();
    let out = build(&mut h, "spur", json!({"bore": 5})).unwrap();
    assert!(near(&out["bore"]["drawn_mm"], 5.35), "{}", out["bore"]);
    assert_eq!(out["fit"], json!({"made_by": "print", "backlash_mm": 0.1, "bore_clearance_mm": 0.35, "running_clearance_mm": 0.55}));
    assert_eq!(h.args("parameters.list"), [&json!({"filter": "user"})], "read once");
    // A slicer that compensates its holes itself (print_hole_comp 0) still leaves the snug fit.
    let mut h = Fake::default();
    h.set_param("print_hole_comp", "0 mm", "mm");
    assert!(near(&build(&mut h, "spur", json!({"bore": 5})).unwrap()["bore"]["drawn_mm"], 5.15));
    // A printer whose holes come out 0.35 mm small: every bore of a printed part takes that too.
    let loose = || {
        let mut h = Fake::default();
        h.set_param("print_hole_comp", "0.35 mm", "mm");
        h
    };
    let mut h = loose();
    let out = build(&mut h, "spur", json!({"bore": 5, "mate_teeth": 30, "mate_bore": 6})).unwrap();
    assert!(near(&out["bore"]["drawn_mm"], 5.5) && near(&out["mate"]["bore"]["drawn_mm"], 6.5), "{out}");
    assert!(near(&out["fit"]["bore_clearance_mm"], 0.5) && near(&out["fit"]["backlash_mm"], 0.1), "the backlash stays");
    assert!(near(&json!(circle(&h, "Spur gear z20 m2 profile")), 2.75));
    // A part that turns on a pin takes the sliding fit instead: 0.35 + 0.35 round a planet's pin,
    // a train's compound gears on their shafts, a pawl on its pivot.
    let mut h = loose();
    let out = build(&mut h, "planetary-gearbox", json!({})).unwrap();
    assert!(near(&out["fit"]["running_clearance_mm"], 0.7));
    assert!(near(&json!(circle(&h, "planet z12/18/48 m1.5 profile")), (3.0 + 0.7) / 2.0));
    let mut h = loose();
    build(&mut h, "gear-train", json!({"frame": false})).unwrap();
    assert!(near(&json!(circle(&h, "Train compound gear z36/12 m2 gear profile")), (5.0 + 0.7) / 2.0));
    let mut h = loose();
    let out = build(&mut h, "ratchet", json!({})).unwrap();
    assert!(near(&out["pawl"]["pivot_hole_mm"], 3.0 + 0.7), "{}", out["pawl"]);
    assert!(near(&json!(circle(&h, "Pawl z16 d50 profile")), (3.0 + 0.7) / 2.0));
    let mut h = loose();
    build(&mut h, "planetary", json!({"planet_bore": 3})).unwrap();
    assert!(near(&json!(circle(&h, "Planet z12/18/48 m2 profile")), (3.0 + 0.7) / 2.0));
    // A bearing's seat takes the press fit: 0.35 − 0.05.
    let mut h = loose();
    let out = build(&mut h, "cycloidal-drive", json!({"disc_bore": 22})).unwrap();
    assert!(near(&out["disc_bore"]["drawn_mm"], 22.3), "{}", out["disc_bore"]);
    // A machined or custom part does not read the profile: its bore clearance, and 0.1 more for
    // one that turns.
    for (fit, clearance) in [(json!({"bore": 5, "fit": "exact"}), 0.0), (json!({"bore": 5, "fit": "custom", "clearance": 0.1}), 0.1)] {
        let mut h = loose();
        let out = build(&mut h, "spur", fit.clone()).unwrap();
        assert!(h.args("parameters.list").is_empty(), "{fit}");
        assert!(near(&out["bore"]["drawn_mm"], 5.0 + clearance) && near(&out["fit"]["bore_clearance_mm"], clearance) && near(&out["fit"]["running_clearance_mm"], clearance + 0.1), "{fit}: {}", out["fit"]);
    }
    // A profile with a value no printer has refuses the run, naming the parameter, before anything changes.
    let mut h = Fake::default();
    h.set_param("print_hole_comp", "5 mm", "mm");
    assert!(matches!(build(&mut h, "spur", json!({})), Err(Failure::Input("fit", why)) if why.contains("print_hole_comp")));
    assert!(untouched(&h));
}

#[test]
fn a_bad_profile_parameter_refuses_only_the_parts_whose_holes_take_it() {
    // A scale, a bed and a material no printer has: a gear uses none of them, so it is made with
    // the P2S's fits, and the reply names each.
    let bad = || {
        let mut h = Fake::default();
        h.set_param("omi_scale", "200", "");
        h.set_param("print_bed_x", "5 mm", "mm");
        h.set_param("print_material", "", "text");
        h
    };
    let named = |out: &Value| {
        let warnings: Vec<&str> = out["warnings"].as_array().unwrap().iter().map(|w| w.as_str().unwrap()).collect();
        ["omi_scale", "print_bed_x", "print_material"].iter().all(|name| warnings.iter().any(|w| w.starts_with(&format!("the design's {name} ")) && w.contains("does not use it")))
    };
    let mut h = bad();
    let out = build(&mut h, "spur", json!({"bore": 5})).unwrap();
    assert_eq!(out["fit"], json!({"made_by": "print", "backlash_mm": 0.1, "bore_clearance_mm": 0.35, "running_clearance_mm": 0.55}));
    assert!(named(&out), "{}", out["warnings"]);
    // A preview and a set are made so too, and a design without bad parameters warns of none.
    let mut h = bad();
    h.preview = true;
    assert!(named(&build(&mut h, "spur", json!({})).unwrap()));
    let mut h = bad();
    assert!(named(&build(&mut h, "planetary-gearbox", json!({})).unwrap()));
    let mut h = Fake::default();
    assert_eq!(build(&mut h, "spur", json!({})).unwrap()["warnings"], json!([]));
    // The hole compensation and the fits a printed part's holes take: a bad one refuses the run,
    // named in the message and blamed on Made by, which can leave the profile unread, before
    // anything changes.
    for (name, value) in [("print_hole_comp", "5 mm"), ("print_fit_press", "3 mm"), ("print_fit_snug", "x"), ("print_fit_sliding", "9 mm")] {
        let mut h = Fake::default();
        h.set_param(name, value, "mm");
        match build(&mut h, "spur", json!({})) {
            Err(Failure::Input("fit", why)) => assert!(why.starts_with(&format!("the design's {name} ")), "{name}: {why}"),
            other => panic!("{name}: {other:?}"),
        }
        assert!(untouched(&h), "{name}");
        let mut h = Fake::default();
        h.set_param(name, value, "mm");
        assert!(build(&mut h, "spur", json!({"fit": "custom"})).is_ok(), "{name}");
    }
}

#[test]
fn a_machined_or_custom_part_turns_on_the_holes_it_had_before_the_fit_classes() {
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    let with = |fit: &Value, extra: Value| {
        let mut params = fit.clone();
        params.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        params
    };
    for (fit, clearance) in [(json!({"fit": "exact"}), 0.0), (json!({"fit": "custom", "clearance": 0.1}), 0.1), (json!({"fit": "custom", "clearance": 0.02}), 0.02)] {
        // A planetary set's planets: the bore clearance alone, as 0.50.3 drew them.
        let mut h = Fake::default();
        let out = build(&mut h, "planetary", with(&fit, json!({"planet_bore": 3}))).unwrap();
        assert!(near(circle(&h, "Planet z12/18/48 m2 profile"), (3.0 + clearance) / 2.0), "{fit}");
        assert!(near(out["fit"]["running_clearance_mm"].as_f64().unwrap(), clearance), "{fit}: {}", out["fit"]);
        // A pawl on its pivot: the bore clearance, and never less than 0.05 mm.
        let play = clearance.max(0.05);
        let mut h = Fake::default();
        let out = build(&mut h, "ratchet", fit.clone()).unwrap();
        assert!(near(out["pawl"]["pivot_hole_mm"].as_f64().unwrap(), 3.0 + play), "{fit}: {}", out["pawl"]);
        assert!(near(circle(&h, "Pawl z16 d50 profile"), (3.0 + play) / 2.0), "{fit}");
        assert!(near(out["fit"]["running_clearance_mm"].as_f64().unwrap(), play), "{fit}: {}", out["fit"]);
        // A gearbox's planets, a gear train's compound gears and a reducer's disc: 0.1 mm more, as
        // they always had.
        let mut h = Fake::default();
        build(&mut h, "planetary-gearbox", fit.clone()).unwrap();
        assert!(near(circle(&h, "planet z12/18/48 m1.5 profile"), (3.0 + clearance + 0.1) / 2.0), "{fit}");
        let mut h = Fake::default();
        build(&mut h, "gear-train", with(&fit, json!({"frame": false}))).unwrap();
        assert!(near(circle(&h, "Train compound gear z36/12 m2 gear profile"), (5.0 + clearance + 0.1) / 2.0), "{fit}");
        let mut h = Fake::default();
        let out = build(&mut h, "cycloidal-reducer", fit.clone()).unwrap();
        assert!(near(out["disc_bore_mm"].as_f64().unwrap(), 15.0 + clearance + 0.1), "{fit}: {}", out["disc_bore_mm"]);
    }
    // A printed pawl keeps the 0.05 mm too, on a profile whose fits leave less.
    let mut h = Fake::default();
    h.set_param("print_hole_comp", "0 mm", "mm");
    h.set_param("print_fit_sliding", "0 mm", "mm");
    let out = build(&mut h, "ratchet", json!({})).unwrap();
    assert!(near(out["pawl"]["pivot_hole_mm"].as_f64().unwrap(), 3.05), "{}", out["pawl"]);
}

#[test]
fn a_pin_pressed_into_a_printed_plate_takes_the_press_fit() {
    // The plate's outline, then a hole for each pin.
    let pin_holes = |h: &Fake, sketch: &str| circles(h, sketch)[1..].to_vec();
    let near = |holes: &[f64], r: f64| !holes.is_empty() && holes.iter().all(|x| (x - r).abs() < 1e-9);
    let loose = || {
        let mut h = Fake::default();
        h.set_param("print_hole_comp", "0.35 mm", "mm");
        h
    };
    // The planets' pins in their carriers: the hole compensation and the press fit, 0.2 − 0.05 on
    // the P2S, 0.35 − 0.05 on a printer whose holes come out 0.35 mm small. Every carrier is the
    // same part, the output's plate too.
    for (mut h, room) in [(Fake::default(), 0.15), (loose(), 0.3)] {
        build(&mut h, "planetary-gearbox", json!({"stages": 2})).unwrap();
        for plate in ["Gearbox output z12/18/48 m1.5 plate profile", "Gearbox carrier z12/18/48 m1.5 plate profile"] {
            let holes = pin_holes(&h, plate);
            assert!(holes.len() == 3 && near(&holes, (3.0 + room) / 2.0), "{plate}: {holes:?}");
        }
        // The output pins in the cycloidal reducer's output plate.
        build(&mut h, "cycloidal-reducer", json!({})).unwrap();
        let holes = pin_holes(&h, "Reducer output 12 pins plate profile");
        assert!(holes.len() == 6 && near(&holes, (5.0 + room) / 2.0), "{holes:?}");
    }
    // A machined or custom plate's holes are the pins' size, as they were.
    for fit in [json!({"fit": "exact"}), json!({"fit": "custom", "clearance": 0.3})] {
        let mut h = Fake::default();
        build(&mut h, "planetary-gearbox", fit.clone()).unwrap();
        assert!(near(&pin_holes(&h, "Gearbox output z12/18/48 m1.5 plate profile"), 1.5), "{fit}");
        build(&mut h, "cycloidal-reducer", fit.clone()).unwrap();
        assert!(near(&pin_holes(&h, "Reducer output 12 pins plate profile"), 2.5), "{fit}");
    }
}

#[test]
fn a_preview_builds_the_slow_gears_lighter_and_marks_no_print_faces() {
    let kinds = |h: &Fake| h.timeline.iter().map(|f| f.kind.clone()).collect::<Vec<_>>();
    // A herringbone's halves are left apart: joining them takes most of the run's time.
    let mut preview = Fake { preview: true, ..Fake::default() };
    let out = build(&mut preview, "herringbone", json!({"hub": 5, "mate_teeth": 30})).unwrap();
    let lower = preview.args("solid.sweep")[1];
    assert_eq!((lower["operation"].clone(), lower.get("targets"), lower["body_name"].clone()), (json!("new"), None, json!("Herringbone gear z20 m2 20deg RH lower half")));
    assert_eq!(out["body"], json!("Herringbone gear z20 m2 20deg RH"), "the upper half stays the part's body");
    assert_eq!(preview.args("solid.extrude")[0]["targets"], json!([out["body"].clone()]), "the hub joins it");
    assert!(preview.args("body.print_face").is_empty() && out.get("print_faces").is_none());
    // The run that is kept joins them, in the same kinds of steps: an edit's preview changes
    // the gear in place as its Apply does.
    let mut full = Fake::default();
    build(&mut full, "herringbone", json!({"hub": 5, "mate_teeth": 30})).unwrap();
    assert_eq!(full.args("solid.sweep")[1]["operation"], json!("join"));
    assert_eq!(kinds(&preview), kinds(&full));
    assert_eq!(full.print_faces.len(), 2);
    // A bevel's flanks are drawn straight: one line from the base cone to the tip, where the kept
    // run's follow the involute through Automatic's points.
    let lines = |h: &Fake| h.sketches()[0]["sketch"]["curves"].as_array().unwrap().iter().filter(|c| c["type"] == json!("line")).count();
    for params in [json!({}), json!({"teeth": 30, "mate_teeth": 10, "bore": 6, "bore_shape": "hex"})] {
        let (mut preview, mut full) = (Fake { preview: true, ..Fake::default() }, Fake::default());
        build(&mut preview, "bevel", params.clone()).unwrap();
        build(&mut full, "bevel", params.clone()).unwrap();
        assert!(3 * lines(&preview) <= lines(&full), "{params}: {} lines, {} in the kept run", lines(&preview), lines(&full));
        assert_eq!(kinds(&preview), kinds(&full), "{params}");
    }
    // A miter gear's preview lofts its teeth to a section beyond the toe, not to the apex point:
    // the same faces, cut to the blank faster. A flat gear's, and every kept run's, go to the apex.
    let loft_end = |h: &Fake| h.args("solid.loft")[0]["sections"][1].get("point").cloned();
    let (mut preview, mut full, mut flat) = (Fake { preview: true, ..Fake::default() }, Fake::default(), Fake { preview: true, ..Fake::default() });
    build(&mut preview, "bevel", json!({"mate": false})).unwrap();
    build(&mut full, "bevel", json!({"mate": false})).unwrap();
    build(&mut flat, "bevel", json!({"teeth": 40, "mate_teeth": 10, "mate": false})).unwrap();
    assert_eq!((loft_end(&preview), loft_end(&full), loft_end(&flat)), (None, Some(json!("origin")), Some(json!("origin"))));
    assert_eq!(kinds(&preview), kinds(&full));
    let (mut preview, mut full) = (Fake { preview: true, ..Fake::default() }, Fake::default());
    build(&mut preview, "hypoid", json!({})).unwrap();
    build(&mut full, "hypoid", json!({})).unwrap();
    assert!(lines(&preview) < lines(&full));
    // Every entry asks once, and a preview of any leaves its print faces out.
    for entry in entries::all() {
        let mut h = Fake { preview: true, ..Fake::default() };
        build(&mut h, entry.name, json!({})).unwrap();
        assert_eq!(h.args("plugin.preview").len(), 1, "{}", entry.name);
        assert!(h.print_faces.is_empty(), "{}", entry.name);
    }
}

#[test]
fn teeth_can_be_sized_by_a_diametral_pitch_or_tamiyas_module() {
    let mut h = Fake::default();
    let out = build(&mut h, "spur", json!({"tooth_size": "48p", "teeth": 24, "mate_teeth": 72, "module": 3})).unwrap();
    // 48 teeth per inch of pitch diameter: 24 teeth are half an inch across; the module typed is
    // not the size.
    assert!((out["pitch_diameter_mm"].as_f64().unwrap() - 12.7).abs() < 1e-9, "{}", out["pitch_diameter_mm"]);
    assert!((out["module_mm"].as_f64().unwrap() - 25.4 / 48.0).abs() < 1e-12);
    assert_eq!((out["diametral_pitch"].clone(), out["components"].clone()), (json!(48), json!(["Spur gear z24 48P", "Spur gear z72 48P"])));
    assert!((out["centre_distance_mm"].as_f64().unwrap() - 25.4).abs() < 1e-9, "two inches of pitch diameter, an inch apart");
    // Tamiya's module 0.6.
    let mut h = Fake::default();
    let out = build(&mut h, "spur", json!({"tooth_size": "tamiya", "teeth": 20})).unwrap();
    assert_eq!((out["module_mm"].clone(), out["components"].clone()), (json!(0.6), json!(["Spur gear z20 m0.6"])));
    assert!(out.get("diametral_pitch").is_none());
    // The choice offers omicore's tooth sizes, after the module typed in mm.
    let offered = entries::find("spur").unwrap().field("tooth_size").unwrap().schema()["oneOf"].as_array().unwrap().iter().map(|o| o["const"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    assert_eq!(offered, std::iter::once("module").chain(gear::TOOTH_SIZES.iter().map(|s| s.key)).collect::<Vec<_>>());
    // Every entry that takes it, and each size (a gear train on shafts that fit its fine teeth).
    for entry in entries::all().iter().filter(|e| e.field("tooth_size").is_some()) {
        for gear::ToothSize { key: size, module, .. } in gear::TOOTH_SIZES {
            let mut params = json!({"tooth_size": size});
            if entry.name == "gear-train" {
                params["shaft"] = json!(1.5);
            }
            let mut h = Fake::default();
            let out = build(&mut h, entry.name, params).unwrap_or_else(|e| panic!("{} {size}: {e:?}", entry.name));
            assert_eq!(out["module_mm"], json!(module), "{} {size}", entry.name);
        }
    }
    // A module given alone is the size, as before there was a choice.
    let mut h = Fake::default();
    assert_eq!(build(&mut h, "rack", json!({"module": 1.25})).unwrap()["module_mm"], json!(1.25));
    // The worm, the wheel, the bevel and the cycloidal gears keep a module of their own.
    for name in ["worm", "worm-wheel", "bevel", "hypoid", "cycloidal"] {
        assert!(entries::find(name).unwrap().field("tooth_size").is_none(), "{name}");
    }
}

#[test]
fn a_slanted_gears_diametral_pitch_is_its_normal_pitch_and_says_so() {
    // 20 teeth of 48P at 20 degrees: square to the teeth the module is 25.4 / 48, so the gear is
    // 20 / 48 / cos 20° inches across, and across the axis its pitch is 48 cos 20°, 45.1 teeth per
    // inch of pitch diameter.
    let cos = 20f64.to_radians().cos();
    for entry in ["helical", "herringbone"] {
        let mut h = Fake::default();
        let out = build(&mut h, entry, json!({"tooth_size": "48p"})).unwrap();
        assert!((out["pitch_diameter_mm"].as_f64().unwrap() - 20.0 * 25.4 / 48.0 / cos).abs() < 1e-9, "{entry}: {}", out["pitch_diameter_mm"]);
        assert_eq!((out["diametral_pitch"].clone(), out["normal_diametral_pitch"].clone()), (json!(48), json!(48)), "{entry}");
        assert!((out["transverse_diametral_pitch"].as_f64().unwrap() - 48.0 * cos).abs() < 1e-6, "{entry}: {}", out["transverse_diametral_pitch"]);
        // The form says so: the choice's help, and each pitch's tip.
        let field = entries::find(entry).unwrap().field("tooth_size").unwrap().schema();
        assert!(field["description"].as_str().unwrap().contains("normal diametral pitch P"), "{entry}: {}", field["description"]);
        for option in field["oneOf"].as_array().unwrap().iter().filter(|o| o["const"].as_str().unwrap().ends_with('p')) {
            assert!(option["description"].as_str().unwrap().contains("square to the teeth when they slant"), "{entry}: {option}");
        }
    }
    // A spur gear's is teeth per inch of pitch diameter, the only one it has.
    let mut h = Fake::default();
    let out = build(&mut h, "spur", json!({"tooth_size": "48p"})).unwrap();
    assert_eq!(out["diametral_pitch"], json!(48));
    assert!(out.get("normal_diametral_pitch").is_none() && out.get("transverse_diametral_pitch").is_none());
    let field = entries::find("spur").unwrap().field("tooth_size").unwrap().schema();
    assert!(!field["description"].as_str().unwrap().contains("normal"), "{}", field["description"]);
}

#[test]
fn a_field_sent_without_the_flag_or_choice_it_hangs_off_is_kept() {
    // SolidCraft drops a field whose condition fails, and a controlling field a script leaves out
    // matches nothing: a mate's bore, a pawl's pivot or the plates' thickness would be lost on a
    // flag that defaults to on, and the module on a choice that defaults to it.
    let mut all = entries::all();
    all.push(EDIT.entry());
    for entry in &all {
        assert_eq!(schema::dropped_when_left_out(entry), Vec::<&str>::new(), "{}", entry.name);
    }
    let when = |entry: &str, key: &str| entries::find(entry).unwrap().field(key).unwrap().schema()["x-solidcraft-visible-when"].clone();
    for (entry, key, flag) in [("bevel", "mate_bore", "mate"), ("bevel", "joints", "mate"), ("cycloidal", "mate_bore", "mate"), ("ratchet", "pawl_pivot", "pawl"), ("ratchet", "joints", "pawl"), ("gear-train", "plate", "frame")] {
        assert_eq!(when(entry, key), json!({"not": {"field": flag, "eq": false}}), "{entry}.{key}");
    }
    // The plugin reads them so too: the mate's bore without `mate`, and none when it is off.
    let mut h = Fake::default();
    let out = build(&mut h, "cycloidal", json!({"mate_bore": 5})).unwrap();
    assert!(out["components"].as_array().unwrap().len() == 2 && h.sketches()[1]["sketch"]["curves"].as_array().unwrap().iter().any(|c| c["type"] == json!("circle")));
    let mut h = Fake::default();
    build(&mut h, "cycloidal", json!({"mate": false, "mate_bore": 5})).unwrap();
    assert_eq!(h.comps.len(), 1);
}

#[test]
fn every_part_lies_on_a_flat_face_away_from_its_edges() {
    // Each part is marked once, on its bottom (its back, for a cone), at a point inside it.
    let face = |entry: &str, params: Value| {
        let mut h = Fake::default();
        let out = build(&mut h, entry, params).unwrap();
        assert_eq!(out["print_faces"].as_array().unwrap().len(), h.comps.len(), "{entry}: {out}");
        print_points(&h)
    };
    // A ring between its tooth spaces' roots (62.5) and its outside (68.5).
    assert_eq!(face("internal", json!({})), [("Internal gear z60 m2".to_string(), [65.5, 0.0, 0.0])]);
    // A rack on a side, in the middle of its bar: under the roots (-2.5) by half its depth (5).
    let rack = face("rack", json!({"pinion_teeth": 0, "teeth": 10}));
    assert!((rack[0].1[0] - 10.0 * std::f64::consts::PI).abs() < 1e-6 && (rack[0].1[1] + 5.0).abs() < 1e-9 && rack[0].1[2] == 0.0, "{rack:?}");
    // A bevel gear on its back face, inside the back cone, round its bore.
    let bevel = face("bevel", json!({"mate": false, "bore": 8, "fit": "exact"}));
    assert!(bevel[0].1[0] > 4.0 && bevel[0].1[0] < 17.0 && bevel[0].1[1] == 0.0 && bevel[0].1[2] == 0.0, "{bevel:?}");
    // A machined worm is a reference body with no print face (its own test); a printed one's
    // halves each lie on their cut (theirs).
    // A planetary gearbox: ring, sun, the planets' one part, the output and the carrier, each once.
    let gearbox = face("planetary-gearbox", json!({"stages": 2}));
    assert_eq!(gearbox.len(), 5);
    assert!(gearbox.iter().all(|(_, p)| p[2] == 0.0));
}

#[test]
fn the_largest_inputs_stay_within_the_host_calls_an_entry_has() {
    // SolidCraft gives an ordinary entry 256 host calls (a job had a million): a new gear with the
    // largest inputs the forms take, and an edit of it, which deletes its joints and makes them
    // again. Twelve planets in each of four stages (48 joints and couplings) is made, but its edit
    // takes some 260 calls, as it did in OmiGears 0.50: ten planets a stage are edited.
    for (entry, params, edited) in [
        ("planetary-gearbox", json!({"sun_teeth": 150, "planet_teeth": 60, "planets": 10, "stages": 4, "module": 1}), true),
        ("planetary-gearbox", json!({"sun_teeth": 150, "planet_teeth": 30, "planets": 12, "stages": 4, "module": 1}), false),
        ("gear-train", json!({"pinion_teeth": 150, "gear_teeth": 150, "stages": 6}), true),
        ("planetary", json!({"sun_teeth": 150, "planet_teeth": 60, "planets": 10}), true),
        ("herringbone", json!({"teeth": 150, "mate_teeth": 150, "thickness": 60, "bore": 8, "hub": 6}), true),
        ("bevel", json!({"teeth": 150, "mate_teeth": 150, "bore": 8, "bore_shape": "hex"}), true),
        ("worm", json!({"starts": 6, "diameter_factor": 14, "wheel_teeth": 150, "bore": 6, "wheel_bore": 8}), true),
        ("spur", json!({"teeth": 150, "mate_teeth": 150, "crowning": 0.2, "bore": 8, "hub": 6}), true),
    ] {
        let mut h = Fake::default();
        crate::EDIT.execute(&mut h, entry, &params).unwrap_or_else(|e| panic!("{entry} {params}: {e:?}"));
        assert!(h.calls.len() <= 256, "{entry} {params}: {} host calls", h.calls.len());
        if edited {
            let mut again = params.clone();
            again["op"] = json!("1");
            let before = h.calls.len();
            crate::EDIT.execute(&mut h, entry, &again).unwrap_or_else(|e| panic!("{entry} {again}: {e:?}"));
            assert!(h.calls.len() - before <= 256, "{entry} {again}: {} host calls", h.calls.len() - before);
        }
    }
}

#[test]
fn a_d_bore_has_the_flat_motor_shafts_have() {
    for (size, flat) in [(3.0, 2.5), (4.0, 3.5), (5.0, 4.5), (6.35, 5.85), (8.0, 7.5), (1.0, 0.75), (20.0, 19.0)] {
        let mut h = Fake::default();
        let out = build(&mut h, "spur", json!({"teeth": 60, "bore": size, "bore_shape": "d", "fit": "exact"})).unwrap();
        assert!((out["bore"]["across_flat_mm"].as_f64().unwrap() - flat).abs() < 1e-9, "{size}: {}", out["bore"]);
    }
    // One given is kept.
    let mut h = Fake::default();
    let out = build(&mut h, "spur", json!({"bore": 5, "bore_shape": "double_d", "bore_flat": 3, "fit": "exact"})).unwrap();
    assert_eq!(out["bore"]["across_flat_mm"], json!(3.0));
}

#[test]
fn a_pulley_is_a_stack_of_solids() {
    let mut h = Fake::default();
    let out = build(&mut h, "pulley", json!({"bore": 5, "fit": "exact"})).unwrap();
    // GT2, 20 teeth: 12.73 pitch and 12.22 outside; a 6 mm belt between two flanges.
    assert!((out["pitch_diameter_mm"].as_f64().unwrap() - 12.732395).abs() < 1e-6);
    assert!((out["outside_diameter_mm"].as_f64().unwrap() - 12.224395).abs() < 1e-6);
    assert_eq!((out["face_width_mm"].clone(), out["height_mm"].clone()), (json!(7.0), json!(10.5)));
    // The plain parts first (lower flange, core, the upper flange's slope and rim), the teeth last.
    assert_eq!(h.features(), [
        "Pulley GT2 2 mm z20 lower flange profile", "Pulley GT2 2 mm z20 lower flange", "Pulley GT2 2 mm z20 core profile", "Pulley GT2 2 mm z20 core",
        "Pulley GT2 2 mm z20 upper flange foot", "Pulley GT2 2 mm z20 upper flange top", "Pulley GT2 2 mm z20 upper flange slope",
        "Pulley GT2 2 mm z20 upper flange profile", "Pulley GT2 2 mm z20 upper flange", "Pulley GT2 2 mm z20 teeth profile", "Pulley GT2 2 mm z20 teeth",
    ]);
    let kinds: Vec<&str> = h.timeline.iter().filter(|f| f.kind != "sketch").map(|f| f.kind.as_str()).collect();
    assert_eq!(kinds, ["solid.extrude", "solid.extrude", "solid.loft", "solid.extrude", "solid.extrude"]);
    assert_eq!(h.bodies().len(), 1, "one body, which the later solids join");
    // The core and the teeth start on the lower flange, and the slope rises as far as it stands
    // out: 45 degrees.
    let plane = |i: usize| h.timeline[i].args["plane"]["distance"].clone();
    assert_eq!((plane(2), plane(9)), (json!("1"), json!("1")));
    assert_eq!((plane(4), plane(5), plane(7)), (json!("8"), json!("9.5"), json!("9.5")));
    // Twenty grooves in the teeth's profile, a ring round the core; the bore is in the core.
    let curves = h.timeline[9].args["sketch"]["curves"].as_array().unwrap();
    assert_eq!(curves.iter().filter(|c| c["type"] == json!("circle")).count(), 1);
    assert_eq!(curves.len() - 1, 20 * 6, "a bottom, two flanks, two roundings and a land for each groove");
    assert_eq!(h.timeline[2].args["sketch"]["curves"].as_array().unwrap().len(), 2, "the core's circle and the bore");
    // A pulley of many teeth has sharp ones: four curves a groove.
    let mut big = Fake::default();
    build(&mut big, "pulley", json!({"teeth": 100, "flanges": "none"})).unwrap();
    assert_eq!(big.timeline[0].args["sketch"]["curves"].as_array().unwrap().len(), 100 * 4);
    let mut big = Fake::default();
    assert!(matches!(build(&mut big, "pulley", json!({"teeth": 151})), Err(Failure::Input("teeth", _))));
    // Without flanges it is one extrude, wider to keep the belt on.
    let mut h = Fake::default();
    let out = build(&mut h, "pulley", json!({"flanges": "none", "belt": "htd_5m", "belt_width": 15})).unwrap();
    assert_eq!(h.features(), ["Pulley HTD 5M z20 profile", "Pulley HTD 5M z20"]);
    assert_eq!((out["face_width_mm"].clone(), out["flange_diameter_mm"].clone()), (json!(20.0), Value::Null));
    // Too few teeth for the belt to bend round.
    let mut h = Fake::default();
    assert!(matches!(build(&mut h, "pulley", json!({"teeth": 9})), Err(Failure::Input("teeth", _))));
    assert!(untouched(&h));
}

#[test]
fn mechanisms_are_parts_in_their_places() {
    // A ratchet and its pawl, each turning on its own axis.
    let mut h = Fake::default();
    let out = build(&mut h, "ratchet", json!({})).unwrap();
    assert_eq!(out["components"], json!(["Ratchet z16 d50", "Pawl z16 d50"]));
    let pivot: Vec<f64> = out["pawl"]["pivot_mm"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    let m = h.placement(h.comps[1].placed[0].0).unwrap();
    assert!((m[3] - pivot[0]).abs() < 1e-6 && (m[7] - pivot[1]).abs() < 1e-6, "the pawl is drawn about its pivot and put there");
    assert!(pivot[0].hypot(pivot[1]) > 25.0 + 4.0, "outside the teeth");
    assert_eq!(h.joints.len(), 2);
    assert!(h.links.is_empty(), "a pawl is not geared to its wheel");
    // A Geneva drive: the wheel a centre distance away, over the driver's base.
    let mut h = Fake::default();
    let out = build(&mut h, "geneva", json!({"fit": "exact"})).unwrap();
    assert_eq!((out["crank_radius_mm"].clone(), out["pin_diameter_mm"].clone(), out["step_deg"].clone()), (json!(20.0), json!(4.0), json!(60.0)));
    let m = h.placement(h.comps[1].placed[0].0).unwrap();
    assert_eq!((m[3], m[7]), (40.0, 0.0));
    assert!((m[11] - 6.1).abs() < 1e-9, "the base, the dowel's 3 mm boss and a gap under the wheel");
    assert_eq!(
        h.features(),
        [
            "Geneva driver 6 slots c40 base profile",
            "Geneva driver 6 slots c40 base",
            "Geneva driver 6 slots c40 boss profile",
            "Geneva driver 6 slots c40 boss",
            "Geneva driver 6 slots c40 disc profile",
            "Geneva driver 6 slots c40 locking disc",
            "Geneva wheel 6 slots c40 profile",
            "Geneva wheel 6 slots c40"
        ]
    );
    // Its pin is a 4 mm steel dowel pressed through the base and a boss 8 mm across, 6 mm deep in
    // all, the hole on the crank; a printed one stands on the base as OmiGears 0.51 made it.
    assert_eq!(out["pin_hold"], json!({"depth_mm": 6.0, "boss_diameter_mm": 8.0, "boss_height_mm": 3.0, "times_printed_pin": 3.6}));
    let base = h.timeline.iter().find(|f| f.name.ends_with("base profile")).unwrap();
    let curves = base.args["sketch"]["curves"].as_array().unwrap();
    assert!(curves.iter().any(|c| c["type"] == json!("circle") && c["r"] == json!(2.0)), "{curves:?}");
    assert!(out["hardware"][0].as_str().unwrap().starts_with("1 × 4 mm steel dowel pin, 14 mm long: pressed up through the driver's base and its boss"), "{out}");
    let mut h = Fake::default();
    let out = build(&mut h, "geneva", json!({"fit": "exact", "pin": "printed"})).unwrap();
    assert_eq!((out["pin_diameter_mm"].clone(), out.get("hardware")), (json!(4.0), None));
    assert_eq!(h.features(), ["Geneva driver 6 slots c40 base profile", "Geneva driver 6 slots c40 base", "Geneva driver 6 slots c40 pin profile", "Geneva driver 6 slots c40 pin and disc", "Geneva wheel 6 slots c40 profile", "Geneva wheel 6 slots c40"]);
    let m = h.placement(h.comps[1].placed[0].0).unwrap();
    assert!((m[11] - 3.1).abs() < 1e-9, "the base and a gap under the wheel, as OmiGears 0.51 had it");
    // A sprocket for a half-inch chain.
    let mut h = Fake::default();
    let out = build(&mut h, "sprocket", json!({"fit": "exact"})).unwrap();
    assert!((out["pitch_diameter_mm"].as_f64().unwrap() - 73.136385).abs() < 1e-5);
    assert_eq!(out["thickness_mm"], json!(7.2075));
    for (entry, params, field) in [
        ("ratchet", json!({"tooth_height": 20}), "tooth_height"),
        ("geneva", json!({"pin_diameter": 9}), "pin_diameter"),
        ("geneva", json!({"driver_bore": 12}), "driver_bore"),
        ("sprocket", json!({"chain": "custom", "roller_diameter": 12}), "roller_diameter"),
        ("sprocket", json!({"thickness": 9}), "thickness"),
    ] {
        let mut h = Fake::default();
        match build(&mut h, entry, params.clone()) {
            Err(Failure::Input(f, _)) => assert_eq!(f, field, "{entry} {params}"),
            other => panic!("{entry} {params}: {other:?}"),
        }
        assert!(untouched(&h), "{entry} {params}");
    }
}

#[test]
fn a_planetary_gearbox_turns_its_planets_on_their_carriers() {
    let mut h = Fake::default();
    let out = build(&mut h, "planetary-gearbox", json!({"stages": 2})).unwrap();
    assert_eq!((out["ratio_per_stage"].clone(), out["ratio"].clone()), (json!(5.0), json!(25.0)));
    assert_eq!(out["components"], json!(["Gearbox ring z12/18/48 m1.5", "Gearbox sun z12/18/48 m1.5", "Gearbox planet z12/18/48 m1.5", "Gearbox output z12/18/48 m1.5", "Gearbox carrier z12/18/48 m1.5"]));
    // One planet part placed six times: three in each stage.
    let placed: Vec<usize> = h.comps.iter().map(|c| c.placed.len()).collect();
    assert_eq!(placed, [1, 1, 6, 1, 1]);
    // The ring is held; the sun and both carriers turn in the design; each planet turns on the
    // carrier of its stage.
    let joints = h.args("joint.as_built");
    assert_eq!(joints.len(), 1 + 1 + 2 + 6);
    assert_eq!((joints[0]["type"].clone(), joints[0]["a"].clone()), (json!("rigid"), json!(0)));
    let carrier = |stage: usize| if stage == 0 { h.comps[4].placed[0].0 } else { h.comps[3].placed[0].0 };
    let on: Vec<u64> = joints.iter().filter(|j| j["a"] != json!(0)).map(|j| j["a"].as_u64().unwrap()).collect();
    assert_eq!(on, [carrier(0), carrier(0), carrier(0), carrier(1), carrier(1), carrier(1)]);
    // A carrier follows its sun the same way, 12 / 60 as far; a planet turns back 12 x 48 / (18 x 60).
    let links = h.args("joint.gear");
    assert_eq!(links.len(), 2 + 6);
    assert_eq!((links[0]["ra"].clone(), links[0]["rb"].clone(), links[0]["internal"].clone()), (json!(12.0), json!(60.0), json!(true)));
    assert_eq!((links[1]["ra"].clone(), links[1]["rb"].clone(), links[1]["internal"].clone()), (json!(576.0), json!(1080.0), json!(false)));
    // The second stage is driven by the first carrier, which bears its sun.
    assert_eq!(links[4]["a"], links[0]["b"]);
    // The carrier is a plate with a hole for each planet's pin and the next sun on it; the stages
    // are a face, a gap, a plate and a gap apart.
    let plate = h.timeline.iter().find(|f| f.name == "Gearbox carrier z12/18/48 m1.5 plate profile").unwrap();
    assert_eq!(plate.args["sketch"]["curves"].as_array().unwrap().len(), 4);
    let second_stage_planet = h.placement(h.comps[2].placed[3].0).unwrap();
    assert!((second_stage_planet[11] - (8.0 + 0.45 + 4.0 + 0.45)).abs() < 1e-9);
    // Pins too thick for a planet are refused.
    let mut h = Fake::default();
    assert!(matches!(build(&mut h, "planetary-gearbox", json!({"planet_pin": 30})), Err(Failure::Input("planet_pin", _))));
    assert!(untouched(&h));
}

#[test]
fn a_gear_train_alternates_compound_gears_between_two_shafts() {
    let mut h = Fake::default();
    let out = build(&mut h, "gear-train", json!({"stages": 3, "fit": "exact"})).unwrap();
    assert_eq!(out["ratio"], json!(27.0));
    assert_eq!(out["components"], json!(["Train pinion z12 m2", "Train output gear z36 m2", "Train compound gear z36/12 m2", "Train plate z12/36 m2"]));
    assert_eq!(h.comps.iter().map(|c| c.placed.len()).collect::<Vec<_>>(), [1, 1, 2, 2]);
    // The compound gears: on the second shaft at the bottom, then on the first a level up; the
    // output gear on the second, another level up.
    let at = |component: usize, placement: usize| h.placement(h.comps[component].placed[placement].0).unwrap();
    let level = 10.0 + 0.2;
    assert_eq!((at(2, 0)[3], at(2, 0)[11]), (48.0, 0.0));
    assert!((at(2, 1)[3]).abs() < 1e-9 && (at(2, 1)[11] - level).abs() < 1e-9);
    assert!((at(1, 0)[3] - 48.0).abs() < 1e-9 && (at(1, 0)[11] - 2.0 * level).abs() < 1e-9);
    // Each is geared to the one before it, 12 to 36.
    let links = h.args("joint.gear");
    assert_eq!(links.len(), 3);
    assert!(links.iter().all(|l| l["ra"] == json!(12.0) && l["rb"] == json!(36.0) && l["internal"] == json!(false)));
    assert_eq!(h.args("joint.as_built").iter().filter(|j| j["type"] == json!("rigid")).count(), 2, "the two plates are held");
    // The plates: under the gears and over them.
    assert!((at(3, 0)[11] + 4.2).abs() < 1e-9 && (at(3, 1)[11] - (3.0 * 10.0 + 2.0 * 0.2 + 0.2)).abs() < 1e-9);
    // One stage is a pair; no compound gear is made.
    let mut h = Fake::default();
    let out = build(&mut h, "gear-train", json!({"stages": 1, "frame": false})).unwrap();
    assert_eq!(out["components"], json!(["Train pinion z12 m2", "Train output gear z36 m2"]));
}

#[test]
fn a_cycloidal_reducer_turns_its_disc_on_the_eccentric() {
    let mut h = Fake::default();
    let out = build(&mut h, "cycloidal-reducer", json!({"bore": 5})).unwrap();
    assert_eq!(out["ratio"], json!(11.0));
    assert_eq!(out["components"], json!(["Reducer housing 12 pins", "Reducer disc 12 pins", "Reducer eccentric 12 pins", "Reducer output 12 pins"]));
    let occurrence = |i: usize| h.comps[i].placed[0].0;
    // The disc sits off the axis by the eccentricity, on the journal.
    assert_eq!(h.placement(occurrence(1)).unwrap()[3], 1.5);
    let joints = h.args("joint.as_built");
    assert_eq!(joints.iter().map(|j| (j["type"].as_str().unwrap(), j["a"].as_u64().unwrap(), j["b"].as_u64().unwrap())).collect::<Vec<_>>(), [
        ("rigid", 0, occurrence(0)),
        ("revolute", 0, occurrence(2)),
        ("revolute", occurrence(2), occurrence(1)),
        ("revolute", 0, occurrence(3)),
    ]);
    // On the journal the disc turns back 12 / 11 of the eccentric's turn; the output 1 / 11.
    let links = h.args("joint.gear");
    assert_eq!((links[0]["ra"].clone(), links[0]["rb"].clone()), (json!(12.0), json!(11.0)));
    assert_eq!((links[1]["ra"].clone(), links[1]["rb"].clone()), (json!(1.0), json!(11.0)));
    // Each output pin's hole is the pin and twice the eccentricity, with the fit's clearance.
    assert_eq!(out["output"]["hole_diameter_mm"], json!(8.35));
    for (params, field) in [(json!({"bore": 12}), "bore"), (json!({"output_pins": 20}), "output_pins"), (json!({"output_diameter": 90}), "output_diameter"), (json!({"eccentricity": 4}), "eccentricity")] {
        let mut h = Fake::default();
        match build(&mut h, "cycloidal-reducer", params.clone()) {
            Err(Failure::Input(f, _)) => assert_eq!(f, field, "{params}"),
            other => panic!("{params}: {other:?}"),
        }
        assert!(untouched(&h), "{params}");
    }
}

#[test]
fn a_cycloidal_reducers_disc_on_a_ball_bearing_takes_the_bearings_press_fit() {
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    // On the journal alone the disc's hole takes the sliding fit, 15 + 0.55 on the P2S.
    let mut h = Fake::default();
    let out = build(&mut h, "cycloidal-reducer", json!({})).unwrap();
    assert!(near(circle(&h, "Reducer disc 12 pins profile"), 15.55 / 2.0) && near(out["disc_bore_mm"].as_f64().unwrap(), 15.55), "{}", out["disc_bore_mm"]);
    assert!(out.get("bearing_mm").is_none());
    // A 608 on an 8 mm journal: the disc's hole is the bearing's seat, 22 + 0.15 on the P2S, as the
    // cycloidal drive's disc bore for it is; the eccentric's journal is the bearing's bore.
    let mut h = Fake::default();
    let out = build(&mut h, "cycloidal-reducer", json!({"bearing": 22, "journal": 8})).unwrap();
    assert!(near(circle(&h, "Reducer disc 12 pins profile"), 22.15 / 2.0) && near(out["disc_bore_mm"].as_f64().unwrap(), 22.15), "{}", out["disc_bore_mm"]);
    assert!(near(circle(&h, "Reducer eccentric 12 pins journal profile"), 4.0));
    assert_eq!((out["bearing_mm"].clone(), out["journal_mm"].clone()), (json!(22.0), json!(8.0)));
    assert!(out["assembly_note"].as_str().unwrap().contains("pressed onto a ball bearing of 22 mm outside"), "{}", out["assembly_note"]);
    let mut h = Fake::default();
    let drive = build(&mut h, "cycloidal-drive", json!({"disc_bore": 22})).unwrap();
    assert!(near(drive["disc_bore"]["drawn_mm"].as_f64().unwrap(), 22.15), "{}", drive["disc_bore"]);
    // Machined, the seat is the bearing's size; custom, it takes the bore clearance, as the drive's.
    for (fit, clearance) in [(json!({"fit": "exact"}), 0.0), (json!({"fit": "custom", "clearance": 0.1}), 0.1)] {
        let mut params = json!({"bearing": 22, "journal": 8});
        params.as_object_mut().unwrap().extend(fit.as_object().unwrap().clone());
        let mut h = Fake::default();
        let out = build(&mut h, "cycloidal-reducer", params).unwrap();
        assert!(near(out["disc_bore_mm"].as_f64().unwrap(), 22.0 + clearance), "{fit}: {}", out["disc_bore_mm"]);
    }
    // A bearing no larger than the journal, which is its bore, is refused before anything changes.
    let mut h = Fake::default();
    assert!(matches!(build(&mut h, "cycloidal-reducer", json!({"bearing": 15})), Err(Failure::Input("bearing", _))));
    assert!(untouched(&h));
}

/// Other values for a field than its default: every choice, the other state of a flag, and for a
/// number a few that turn options on (a bore, a mate, a hub) or stay near the default.
fn other_values(field: &schema::Field) -> Vec<Value> {
    match &field.ty {
        schema::Ty::Choice { options, .. } => options.iter().map(|o| json!(o.value)).collect(),
        schema::Ty::Flag { default } => vec![json!(!default)],
        schema::Ty::Int { default, min, max } => [*min, default + 1, 20, 30].iter().filter(|v| (*min..=*max).contains(v) && *v != default).map(|v| json!(v)).collect(),
        schema::Ty::Num { default, min, max, open } => [0.0, 0.05, 0.3, 3.0, 5.0, 8.0, default * 1.5, default * 0.5]
            .iter()
            .filter(|v| **v <= *max && (if *open { **v > *min } else { **v >= *min }) && **v != *default)
            .map(|v| json!(v))
            .collect(),
        schema::Ty::Pick { .. } | schema::Ty::Text { .. } => Vec::new(),
    }
}

#[test]
fn every_input_of_every_entry_can_change_without_the_plugin_failing() {
    // An entry reads only inputs it declares (reading another is a bug that stops the plugin),
    // whatever branch the inputs take: each input alone, and with everything optional turned on.
    // An input may be refused; nothing may panic, and a refusal sends no command.
    let mut runs = 0;
    for entry in entries::all() {
        let mut everything = serde_json::Map::new();
        for field in &entry.fields {
            let on = match &field.ty {
                schema::Ty::Num { default, max, .. } if *default == 0.0 && *max >= 5.0 => Some(json!(5.0)),
                schema::Ty::Int { default: 0, max, .. } if *max >= 20 => Some(json!(20)),
                schema::Ty::Flag { .. } => Some(json!(true)),
                _ => None,
            };
            if let Some(value) = on {
                everything.insert(field.key.to_owned(), value);
            }
        }
        let mut bases = vec![json!({}), Value::Object(everything)];
        // With a bore, so that its shape and flat show.
        for key in ["bore", "sun_bore"] {
            if entry.field(key).is_some() {
                bases.push(json!({key: 6.0, "teeth": 40}));
            }
        }
        for base in bases {
            let base = if entry.field("teeth").is_none() { base.as_object().map(|m| m.iter().filter(|(k, _)| *k != "teeth").map(|(k, v)| (k.clone(), v.clone())).collect::<serde_json::Map<_, _>>()).map_or(base.clone(), Value::Object) } else { base };
            for field in &entry.fields {
                for value in other_values(field) {
                    let mut params = base.clone();
                    params[field.key] = value;
                    let mut h = Fake::default();
                    match build(&mut h, entry.name, params.clone()) {
                        Ok(out) => {
                            assert!(out["components"].as_array().is_some_and(|c| !c.is_empty()), "{} {params}", entry.name);
                            // Every printed part's body is laid on a print face (a printed worm's two
                            // halves each on its own): SolidCraft was asked for each. A machined
                            // worm, a reference body, has none.
                            assert!(out.get("warnings").and_then(Value::as_array).is_none_or(|w| w.iter().all(|w| !w.as_str().unwrap_or("").contains("print face"))), "{} {params}: {out}", entry.name);
                            let printed = h.bodies().iter().filter(|(b, _)| !b.ends_with(" (reference)")).count();
                            assert_eq!(h.print_faces.len(), printed, "{} {params}: a print face for each printed body", entry.name);
                            assert!(h.print_faces.iter().all(|f| !f.0.ends_with(" (reference)")), "{} {params}", entry.name);
                        }
                        Err(Failure::Input(..)) => assert!(untouched(&h), "{} {params}: refused after {:?}", entry.name, h.names()),
                        Err(other) => panic!("{} {params}: {other:?}", entry.name),
                    }
                    runs += 1;
                }
            }
        }
    }
    assert!(runs > 900, "{runs}");
}

/// The weak loads accepted, each its body's name's start, its line's start and why, with the
/// layer-lines audit's rank and issue (docs/audits/layer-lines.md).
const ACCEPTED_WEAK: &[(&str, &str, &str)] = &[
    ("Gearbox output", "the printed shaft,", "Output: Printed, OmiGears 0.51's shaft standing on the plate, kept for the designs and scripts recorded with it (written into older records), and made where a steel shaft's hub has no room inside the pins' holes (64P), with a warning; ranked 4 (#85): Output: Steel shaft in a hub is the default"),
    ("Reducer output", "the printed shaft,", "as the gearbox's (ranked 4, #85)"),
    ("Gearbox output", "the hub, twisted between the plate and the shaft, ", "the pins' holes leave the hub less room than it needs to carry a printed shaft's torque of the output's size (48P with an 8 mm shaft); the steel shaft still spans its root (ranked 4, #85): a smaller output shaft, or a larger module"),
    ("Gearbox output", "the hub, bent at its root by what the shaft carries, ", "as its twist (ranked 4, #85)"),
    ("Reducer output", "the hub, twisted between the plate and the shaft, ", "as the gearbox's: a 16 mm shaft in ASA (ranked 4, #85)"),
    ("Reducer output", "the hub, bent at its root by what the shaft carries, ", "as its twist (ranked 4, #85)"),
    ("Gearbox output", "the round shaft's grip,", "Output shaft: Round, a steel shaft pressed and glued: only the glue turns it, and a warning says how much of the plastic's shear strength it must hold (ranked 4, #85): D is the default"),
    ("Reducer output", "the round shaft's grip,", "as the gearbox's (ranked 4, #85)"),
    ("Gearbox output", "the set screw's thread,", "where the hub has no room inside the pins' holes for the set screw's nut (a 12 or 16 mm shaft at a small size), the screw taps the hub: it only holds the shaft along its axis, the flat carries the torque (ranked 4, #85): a smaller shaft, a larger module"),
    ("Reducer output", "the set screw's thread,", "as the gearbox's (ranked 4, #85)"),
    ("Gearbox output", "the pins' holds,", "the planets' pins pressed into a plate as thick as the carrier, as OmiGears 0.51 had them; where the planets' teeth or the output push them harder than the holes' mouths bear (small modules, outputs of 12 mm and more, a long face), the line says how much they bear (ranked 4, #85): a thicker carrier, thicker pins"),
    ("Gearbox output", "the bore's flat,", "Output shaft: D, the default: a D shaft's one flat, 0.5 mm deep on 8 mm, bears 0.18 of the printed shaft's torque the hub is sized for (the set screw's hole taken out of its middle), and the set screw's grip holds past that; a warning says so and points to the hexagon, whose six flats bear 2.2 times. Stepper and gear motor shafts are D, so D stays the default (review 2, #91)"),
    ("Reducer output", "the bore's flat,", "as the gearbox's (review 2, #91)"),
    ("Reducer eccentric", "the input bore's flat,", "a 5 mm D input shaft against the torque an output of 12 mm or more carries, the reducer's ratio less: the motor's shaft is what it is (review 2, #91)"),
    ("Reducer output", "the pins' holds,", "as the gearbox's, half the output pins sharing the torque: an output of 12 mm or more on 5 mm pins (ranked 4, #85)"),
    ("Geneva driver", "the pin, pushed by every slot it enters,", "Driver's pin: Printed, OmiGears 0.51's pin, kept for the designs and scripts recorded with it, and made where a steel dowel would hold less or none fits, with a warning (ranked 13, #85): Steel dowel is the default"),
    ("Geneva driver", "the dowel's hold,", "Driver's pin: Steel dowel asked for where its boss, as wide as the base reaches round it, holds less at its root than the printed pin (a 3-slot drive at an 80 mm centre distance); left to itself such a drive prints its pin (ranked 13, #85)"),
    ("Bevel gear", "the teeth, bent at their roots by the mesh, rising", "a cone gear prints on its back, and its teeth rise out of the layers with its pitch cone: 45° on a mitre pair, more on a ring gear; no orientation fixes it (ranked 12, #85): a 25° pressure angle, a bigger module, PA or PETG"),
    ("Hypoid gear", "the teeth, bent at their roots by the mesh, rising", "as a steep bevel gear's (ranked 12, #85); the hypoid pinion's teeth lie in the layers"),
    ("Worm", "the thread at the half's crown,", "a printed worm lies on its cut, its core and most of its thread in the layers; at each half's crown the thread stands, as it must somewhere on a helix (ranked 25, #85): a larger module, or the worm machined"),
    ("Train compound gear", "the pinion, twisted between its teeth and the gear", "a pinion of few teeth on a long face, in ASA or at a small module, carries less across its layers than its teeth do along them; the defaults carry several times (ranked 17, #85): a shorter face, more pinion teeth, or PLA or PETG"),
    ("Gearbox carrier", "the next sun, twisted between its teeth and the plate", "the next stage's sun stands on its carrier, its root as large as its teeth leave; many planets on a long face, or ASA, push it harder than it carries across its layers (ranked 25, #85): fewer planets, a shorter face, a larger module"),
    ("Reducer eccentric", "the journal, pushed sideways by the disc,", "with no input bore (asked for, or a journal too small for the 5 mm default) the journal's root carries the disc's push across the layers (ranked 25, #85): an input bore, whose shaft runs the journal's height"),
];

/// The tooth sizes the forms offer.
const SWEEP_SIZES: [&str; 5] = ["module", "32p", "48p", "64p", "tamiya"];

/// The sweep's runs refused, as the form would refuse them: each a run's label. A gear train's default 5 mm
/// shafts leave no wall in its 12-tooth pinion at 48P, 64P and the Tamiya size, as they did in OmiGears 0.51.
const SWEEP_REFUSED: &[&str] = &["gear-train 48p", "gear-train 64p", "gear-train tamiya"];

/// A design parameter: its name, expression and unit.
type Setting = (&'static str, &'static str, &'static str);

/// The printer settings each host case's design holds (plugin-tests/*.sc), as the fake takes them.
const DESIGNS: &[(&str, &[Setting])] = &[
    ("printer-profile.sc", &[("print_hole_comp", "0.35 mm", "mm")]),
    ("slicer-compensates.sc", &[("print_hole_comp", "0 mm", "mm")]),
    ("taken-names.sc", &[]),
];

/// The materials the sweep prints in besides the default PLA: PETG and ASA hold least across
/// their layers.
const SWEEP_MATERIALS: [&str; 2] = ["\"PETG\"", "\"ASA\""];

type SweepRun = (String, String, Value, Vec<(String, String, String)>);

/// Every printed body every entry makes, with its defaults, at every tooth size, made each way
/// (printed, exact, custom), in the weakest materials across the layers, with each of its host
/// cases' inputs (in their design) and with the sizes a mitigation depends on, declares its loads
/// against its layers, and none is weak but those [`ACCEPTED_WEAK`] lists.
#[test]
fn every_printed_body_declares_its_loads_and_none_is_weak_unless_accepted() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("plugin-tests");
    let plain = |label: String, entry: &str, params: Value| -> SweepRun { (label, entry.to_string(), params, vec![]) };
    let mut runs: Vec<SweepRun> = Vec::new();
    for entry in crate::EDITABLE {
        let declared = entries::find(entry).unwrap();
        runs.push(plain(format!("{entry} defaults"), entry, json!({})));
        if declared.field("tooth_size").is_some() {
            for size in SWEEP_SIZES {
                runs.push(plain(format!("{entry} {size}"), entry, json!({"tooth_size": size})));
            }
        }
        for fit in ["exact", "custom"] {
            runs.push(plain(format!("{entry} {fit}"), entry, json!({"fit": fit})));
        }
        for material in SWEEP_MATERIALS {
            runs.push((format!("{entry} in {material}"), entry.to_string(), json!({}), vec![("print_material".into(), material.into(), "text".into())]));
        }
    }
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(Result::ok).map(|f| f.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    files.sort();
    for path in files {
        let case: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let design = case.get("design").and_then(Value::as_str).unwrap_or_default();
        let entry = case["entry"].as_str().unwrap_or_default().to_string();
        if entry == "edit" || case["expect"].get("error").is_some() || design.starts_with("recorded-") || case["params"].get("op").is_some() {
            continue;
        }
        let settings = match design {
            "" => vec![],
            d => DESIGNS.iter().find(|(n, _)| *n == d).unwrap_or_else(|| panic!("{}: no settings for {d}", path.display())).1.iter().map(|(a, b, c)| (a.to_string(), b.to_string(), c.to_string())).collect(),
        };
        runs.push((path.file_name().unwrap().to_string_lossy().into_owned(), entry, case["params"].clone(), settings));
    }
    // What the host cases leave out, where a mitigation depends on a size: the gearboxes' outputs
    // at every shape and size, the planets and stages, face widths, pins; the gear train's pinions
    // and faces; the Geneva drive's slots and sizes; the worm made each way, with and without its
    // bore; the cone gears' angles.
    let mut extra: Vec<(&str, Value)> = Vec::new();
    for output in ["steel", "printed"] {
        for shape in ["round", "d", "hex", "square"] {
            for size in [3.0, 5.0, 8.0, 12.0, 16.0] {
                extra.push(("planetary-gearbox", json!({"output": output, "output_shape": shape, "output_diameter": size})));
                extra.push(("cycloidal-reducer", json!({"output": output, "output_shape": shape, "output_diameter": size})));
            }
        }
    }
    for planets in [2, 3, 4] {
        for stages in [1, 2, 4] {
            for face in [4, 8, 16, 30] {
                extra.push(("planetary-gearbox", json!({"sun_teeth": 24, "planet_teeth": 24, "planets": planets, "stages": stages, "thickness": face})));
            }
        }
    }
    for (sun, planet, planets) in [(6, 6, 3), (12, 12, 4), (30, 15, 6), (150, 30, 12), (8, 40, 2)] {
        extra.push(("planetary-gearbox", json!({"sun_teeth": sun, "planet_teeth": planet, "planets": planets, "stages": 2, "thickness": 12})));
    }
    for module in [0.5, 1.0, 3.0] {
        extra.push(("planetary-gearbox", json!({"module": module, "stages": 2, "output_diameter": 4.0 * module})));
    }
    for (journal, bore, bearing) in [(8.0, 0.0, 0.0), (12.0, 3.0, 0.0), (15.0, 0.0, 22.0), (20.0, 8.0, 0.0), (10.0, -1.0, 0.0)] {
        let mut params = json!({"journal": journal, "bearing": bearing});
        if bore >= 0.0 {
            params["bore"] = json!(bore);
        }
        extra.push(("cycloidal-reducer", params));
    }
    extra.push(("cycloidal-reducer", json!({"output_pins": 24, "pins": 60, "pin_circle_diameter": 400})));
    extra.push(("cycloidal-reducer", json!({"output_pins": 3, "output_pin_diameter": 3})));
    for pinion in [6, 8, 12, 20] {
        for face in [5, 10, 20, 40] {
            extra.push(("gear-train", json!({"pinion_teeth": pinion, "thickness": face})));
        }
    }
    extra.push(("gear-train", json!({"pinion_teeth": 10, "module": 0.5, "shaft": 2, "thickness": 6})));
    extra.push(("gear-train", json!({"stages": 6, "frame": false})));
    for slots in [3, 4, 6, 8, 12] {
        for centre in [20, 40, 80] {
            for pin in ["steel", "printed"] {
                extra.push(("geneva", json!({"slots": slots, "centre_distance": centre, "pin": pin})));
            }
        }
    }
    extra.push(("geneva", json!({"pin_diameter": 3, "driver_bore": 6})));
    extra.push(("geneva", json!({"pin": "steel", "pin_diameter": 2.5})));
    for fit in ["print", "exact"] {
        for bore in [0, 6] {
            extra.push(("worm", json!({"fit": fit, "bore": bore})));
        }
    }
    for (teeth, mate) in [(12, 48), (48, 12), (20, 20), (13, 40)] {
        extra.push(("bevel", json!({"teeth": teeth, "mate_teeth": mate, "bore": 5})));
    }
    for entry in ["spur", "helical", "herringbone", "pulley", "sprocket", "ratchet", "worm-wheel"] {
        extra.push((entry, json!({"bore": 5, "bore_shape": "d", "hub": 8})));
    }
    for (entry, params) in extra {
        runs.push(plain(format!("{entry} {params}"), entry, params.clone()));
        if matches!(entry, "planetary-gearbox" | "cycloidal-reducer" | "gear-train" | "geneva") {
            runs.push((format!("{entry} {params} in ASA"), entry.to_string(), params, vec![("print_material".into(), "\"ASA\"".into(), "text".into())]));
        }
    }
    let mut broken = Vec::new();
    let mut refused = Vec::new();
    let mut seen = vec![false; ACCEPTED_WEAK.len()];
    for (label, entry, params, settings) in &runs {
        let mut h = Fake::default();
        for (name, expression, unit) in settings {
            h.set_param(name, expression, unit);
        }
        let out = match build(&mut h, entry, params.clone()) {
            Ok(out) => out,
            // Inputs that do not fit are refused: those are counted, and must be the ones
            // [`SWEEP_REFUSED`] expects.
            Err(Failure::Input(field, why)) => {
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
    let mut got: Vec<String> = refused.iter().map(|r| r.split(": ").next().unwrap_or_default().to_string()).collect();
    got.sort();
    let mut want: Vec<String> = SWEEP_REFUSED.iter().map(|s| s.to_string()).collect();
    want.sort();
    assert_eq!(got, want, "the runs refused:\n{}", refused.join("\n"));
    // An acceptance no run needs any more comes off the list.
    for (k, seen) in seen.iter().enumerate() {
        assert!(seen, "{:?} accepts a weak load no run has", ACCEPTED_WEAK[k]);
    }
}

/// The weak lines each entry's defaults leave, exactly: a default that goes weak fails here even
/// where [`ACCEPTED_WEAK`] would let it pass. Each its body's name's start and its line's start.
const DEFAULTS_WEAK: &[(&str, &str, &str)] = &[
    ("bevel", "Bevel gear", "the teeth, bent at their roots by the mesh, rising"),
    ("bevel", "Bevel gear", "the teeth, bent at their roots by the mesh, rising"),
    ("hypoid", "Hypoid gear", "the teeth, bent at their roots by the mesh, rising"),
    ("worm", "Worm", "the thread at the half's crown,"),
    ("worm", "Worm", "the thread at the half's crown,"),
    ("planetary-gearbox", "Gearbox output", "the bore's flat,"),
    ("cycloidal-reducer", "Reducer output", "the bore's flat,"),
];

/// Every entry's defaults, in the default PETG: the weak lines are exactly [`DEFAULTS_WEAK`], and
/// the gearboxes' and the Geneva drive's mitigations come out as sized, not weak.
#[test]
fn the_defaults_are_weak_only_where_pinned() {
    let mut weak = Vec::new();
    let mut sized = Vec::new();
    for entry in crate::EDITABLE {
        let mut h = Fake::default();
        let out = build(&mut h, entry, json!({})).unwrap_or_else(|e| panic!("{entry}: {e:?}"));
        for l in out["layer_lines"].as_array().into_iter().flatten() {
            let body = l["body"].as_str().unwrap_or_default().to_string();
            for line in l.get("weak").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
                weak.push((entry.to_string(), body.clone(), line.to_string()));
            }
            for line in l.get("mitigated").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
                sized.push(format!("{body}: {line}"));
            }
        }
    }
    let got: Vec<(&str, &str, &str)> = weak
        .iter()
        .map(|(e, b, l)| {
            let pinned = DEFAULTS_WEAK.iter().find(|(pe, pb, pl)| pe == e && b.starts_with(pb) && l.starts_with(pl));
            pinned.copied().unwrap_or_else(|| panic!("{e}: {b}: {l} is weak by default"))
        })
        .collect();
    assert_eq!(got, DEFAULTS_WEAK, "{weak:#?}");
    for want in [
        "Gearbox output z12/18/48 m1.5: the pins' holds, 4 mm deep",
        "Gearbox output z12/18/48 m1.5: the hub, twisted between the plate and the shaft: twisted about an axis across the layers, so each layer carries all the torque in shear, but sized for it: 18.6 mm across, it carries across its layers 5.5 times",
        "Gearbox output z12/18/48 m1.5: the hub, bent at its root by what the shaft carries: standing across the layers and bent, which pulls them apart, but sized for it: 18.6 mm across, its root carries across its layers 4.3 times",
        "Reducer output 12 pins: the pins' holds, 4 mm deep",
        "Reducer eccentric 12 pins: the journal, pushed sideways by the disc, at its root on the base: standing across the layers and bent, which pulls them apart, but steel carries it",
        "Train compound gear",
        "Geneva driver 6 slots c40: the dowel's hold, 6 mm deep in the base and a boss 8 mm across, tilted by every slot it enters: standing across the layers and bent, which pulls them apart, but sized for it: the hole's mouth bears along the layers 3.7 times, and the boss's root across its layers 6.3 times",
        "Geneva driver 6 slots c40: the locking disc",
    ] {
        assert!(sized.iter().any(|s| s.starts_with(want)), "{want}:\n{}", sized.join("\n"));
    }
}

/// A Geneva drive's steel dowel is held 1.5 times its diameter deep by the base and a boss, and
/// the hold is sized against the printed pin it replaces, at each slot count's automatic size; a
/// thin base warns; where the hold would be weaker than the printed pin, or no dowel sold fits,
/// the automatic pin is printed, and a steel one asked for is kept, weak.
#[test]
fn a_geneva_dowel_is_held_deep_enough_to_beat_the_printed_pin() {
    for (params, dowel, depth, boss, times) in [
        (json!({}), 4.0, 6.0, 3.0, 3.7),
        (json!({"slots": 4}), 5.0, 7.6, 4.6, 2.2),
        (json!({"slots": 3}), 6.0, 9.0, 6.0, 1.9),
        (json!({"base": 0.5}), 4.0, 6.0, 5.5, 2.8),
        (json!({"base": 8}), 4.0, 8.0, 0.0, 5.6),
    ] {
        let mut h = Fake::default();
        let out = build(&mut h, "geneva", params.clone()).unwrap();
        assert_eq!((out["pin"].clone(), out["pin_diameter_mm"].clone()), (json!("steel"), json!(dowel)), "{params}");
        let hold = &out["pin_hold"];
        assert_eq!((hold["depth_mm"].clone(), hold["boss_height_mm"].clone(), hold["times_printed_pin"].clone()), (json!(depth), json!(boss), json!(times)), "{params}: {out}");
        assert!(out["hardware"][0].as_str().unwrap().contains(&format!("held {depth} mm deep")), "{out}");
        assert_eq!(h.features().iter().any(|f| f.ends_with(" boss")), boss > 0.0, "{params}");
        let thin = out["warnings"].as_array().into_iter().flatten().any(|w| w.as_str().unwrap_or_default().starts_with("the driver's base is"));
        assert_eq!(thin, params.get("base") == Some(&json!(0.5)), "{params}: {out}");
        let lines = lines_of(&out, "Geneva driver");
        assert!(lines.contains("the dowel's hold") && !lines.contains("[weak]"), "{params}: {lines}");
    }
    // A large three-slot drive: its 12 mm dowel's boss holds less at its root than the 13.9 mm
    // printed pin, so the automatic pin is printed, whether Automatic is left out or sent, as the
    // form sends every field; Steel dowel chosen, the dowel is kept, weak, and a warning says so.
    for params in [json!({"slots": 3, "centre_distance": 80}), json!({"slots": 3, "centre_distance": 80, "pin": "auto"})] {
        let mut h = Fake::default();
        let out = build(&mut h, "geneva", params.clone()).unwrap();
        assert_eq!((out["pin"].clone(), out["pin_diameter_mm"].clone()), (json!("printed"), json!(13.9)), "{params}: {out}");
        assert!(out["warnings"].to_string().contains("a 12 mm steel dowel held 18 mm deep takes 0.9 of what a printed 13.9 mm pin takes at its root: the pin is printed"), "{out}");
    }
    let mut h = Fake::default();
    let out = build(&mut h, "geneva", json!({"slots": 3, "centre_distance": 80, "pin": "steel"})).unwrap();
    assert_eq!(out["pin"], json!("steel"));
    assert!(lines_of(&out, "Geneva driver").contains("[weak] the dowel's hold"), "{out}");
    assert!(out["warnings"].to_string().contains("it is weaker than the printed pin. Driver's pin: Automatic prints it"), "{out}");
    // A hold sized says what it is measured against: the printed pin it replaces, itself weak
    // across its layers, and what it comes to against that pin's strength along them.
    let out = build(&mut Fake::default(), "geneva", json!({})).unwrap();
    assert!(lines_of(&out, "Geneva driver").contains("against that pin's strength along its layers, 1.7"), "{}", lines_of(&out, "Geneva driver"));
    let out = build(&mut Fake::default(), "geneva", json!({"slots": 3})).unwrap();
    let lines = lines_of(&out, "Geneva driver");
    assert!(lines.contains("what a printed 6.9 mm pin carries at its root across them, the pin it replaces, itself weak there") && lines.contains("against that pin's strength along its layers, 0.89 times"), "{lines}");
    // Too small a drive for a dowel sold: printed, said, and no hardware listed.
    let mut h = Fake::default();
    let out = build(&mut h, "geneva", json!({"centre_distance": 10})).unwrap();
    assert_eq!((out["pin"].clone(), out.get("hardware")), (json!("printed"), None), "{out}");
    assert!(out["warnings"].to_string().contains("no steel dowel sold"), "{out}");
    // A pin size given that no dowel is sold in: steel, cut from rod, and said.
    let mut h = Fake::default();
    let out = build(&mut h, "geneva", json!({"pin_diameter": 3.5})).unwrap();
    assert!(out["hardware"][0].as_str().unwrap().starts_with("1 × 3.5 mm steel pin cut from rod"), "{out}");
    assert!(out["warnings"].to_string().contains("3.5 mm is not a dowel pin's size sold"), "{out}");
}

/// The lines of the bodies whose names start with `body`, each with its verdict.
fn lines_of(out: &Value, body: &str) -> String {
    let mut s = String::new();
    for l in out["layer_lines"].as_array().into_iter().flatten().filter(|l| l["body"].as_str().unwrap_or_default().starts_with(body)) {
        for verdict in ["strong", "mitigated", "weak"] {
            for line in l.get(verdict).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
                s.push_str(&format!("[{verdict}] {line}\n"));
            }
        }
    }
    s
}

/// A steel output shaft is a D by default, keyed in its bore and held along its axis by a set
/// screw through a nut in a slot from the hub's top; a round one is pressed and glued and warned
/// of; the hub is sized bent as well as twisted, its bend computed from the shaft's lever; the
/// bore's floor is whole layers, two at least.
#[test]
fn a_steel_output_is_keyed_held_and_sized_bent() {
    for entry in ["planetary-gearbox", "cycloidal-reducer"] {
        let mut h = Fake::default();
        let out = build(&mut h, entry, json!({})).unwrap();
        let o = &out["output_shaft"];
        assert_eq!((o["bore"]["shape"].clone(), o["held_by"].clone(), o["floor_mm"].clone()), (json!("d"), json!("set screw and nut"), json!(1.0)), "{entry}: {o}");
        assert!(h.features().iter().any(|f| f.ends_with(" set screw hole")) && h.features().iter().any(|f| f.ends_with(" nut slot")), "{entry}");
        let hw: Vec<&str> = out["hardware"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
        assert_eq!(hw.len(), 3, "{entry}: {hw:?}");
        assert!(hw[1].starts_with("1 × M3 × 5 set screw") && hw[2].starts_with("1 × M3 hex nut"), "{entry}: {hw:?}");
        // Round: glued, warned, and its grip weak.
        let mut h = Fake::default();
        let out = build(&mut h, entry, json!({"output_shape": "round"})).unwrap();
        assert_eq!(out["output_shaft"]["held_by"], json!("press fit and glue"));
        assert!(out["warnings"].to_string().contains("held by its press fit and glue alone"), "{out}");
        assert!(!h.features().iter().any(|f| f.ends_with(" nut slot")), "{entry}");
    }
    // The D's flat is rated, the set screw's hole out of its middle: 0.18 of the printed shaft's
    // torque, weak, with a warning that points to the hexagon, whose six flats are sized.
    let out = build(&mut Fake::default(), "planetary-gearbox", json!({})).unwrap();
    let lines = lines_of(&out, "Gearbox output");
    assert!(lines.contains("[weak] the bore's flat, which the shaft's bears on to turn the hub, 11 mm deep, it bears 0.18 times what a printed 8 mm shaft carries"), "{lines}");
    assert!(out["warnings"].to_string().contains("Output shape: Hexagon bears 2.2 times"), "{out}");
    let out = build(&mut Fake::default(), "planetary-gearbox", json!({"output_shape": "hex"})).unwrap();
    let lines = lines_of(&out, "Gearbox output");
    assert!(lines.contains("[strong] the bore's flats, which the shaft's bears on to turn the hub, 11 mm deep, they bear 2.2"), "{lines}");
    // The reducer's 5 mm D input turns the eccentric with what the output's torque asks of it, 11
    // times less.
    let out = build(&mut Fake::default(), "cycloidal-reducer", json!({})).unwrap();
    let lines = lines_of(&out, "Reducer eccentric");
    assert!(lines.contains("[strong] the input bore's flat, which the shaft's bears on to turn the eccentric: 12.45 mm deep, "), "{lines}");
    // Short of it, against a 16 mm output, the line says what bears more, and no longer that the
    // motor's shaft is the limit, which its weak verdict denied (#93); a hexagon input is sized.
    for (input, more) in [("d", "a hexagon input bore, or a deeper flat, bears more"), ("double_d", "a hexagon input bore, or a deeper flat, bears more")] {
        let out = build(&mut Fake::default(), "cycloidal-reducer", json!({"output_diameter": 16, "bore_shape": input})).unwrap();
        let lines = lines_of(&out, "Reducer eccentric");
        let flat = lines.split('\n').find(|l| l.contains("the input bore's flat")).unwrap_or_else(|| panic!("{lines}"));
        assert!(flat.starts_with("[weak]") && flat.contains(&format!("short of its load: it turns the eccentric with less than the output's torque needs: {more}: weak")), "{input}: {flat}");
        assert!(!lines.contains("the motor's shaft is the limit"), "{lines}");
    }
    let out = build(&mut Fake::default(), "cycloidal-reducer", json!({"output_diameter": 16, "bore_shape": "hex"})).unwrap();
    let lines = lines_of(&out, "Reducer eccentric");
    assert!(!lines.contains("[weak] the input bore's flat") && !lines.contains("the motor's shaft is the limit"), "{lines}");
    // A short shaft levers the hub's root harder: (L + d) h / (d L) = 2.33 at 5 mm out.
    let mut h = Fake::default();
    let out = build(&mut h, "planetary-gearbox", json!({"output_length": 5})).unwrap();
    assert!(lines_of(&out, "Gearbox output").contains("(L + d) h / (d L) = 2.33 times"), "{out}");
    // At 48P in PLA the hub the pins' holes leave carries the twist (1.0 times) but not the bend.
    let mut h = Fake::default();
    h.set_param("print_material", "\"PLA\"", "text");
    let out = build(&mut h, "planetary-gearbox", json!({"tooth_size": "48p", "output_shape": "round"})).unwrap();
    let lines = lines_of(&out, "Gearbox output");
    assert!(lines.contains("[mitigated] the hub, twisted") && lines.contains("[weak] the hub, bent at its root by what the shaft carries, 11.045 mm across"), "{lines}");
    // A 1 mm carrier keeps a floor of two whole layers.
    let mut h = Fake::default();
    let out = build(&mut h, "planetary-gearbox", json!({"carrier": 1})).unwrap();
    assert_eq!(out["output_shaft"]["floor_mm"], json!(0.4), "{out}");
}

/// A steel output's hub, as drawn: as high as its set screw and nut need. For every shaft from 3 to
/// 8 mm and every printer the sweep's profiles stand for, read from the sketches and features the
/// run sent: the screw's hole is roofed by two layers under the hub's top, the nut (on a corner, its
/// corners its height) is centred on the screw and inside the hub's height, and the slot's floor
/// is above the plate's top, the hub's root that the twist and the bend are rated at.
#[test]
fn a_steel_outputs_hub_holds_its_set_screw_and_nut_inside_it() {
    use omicore::hardware::{hex_corners, Nut, Size};
    let profiles: [(f64, f64, f64); 5] = [(0.4, 0.2, 0.1), (0.4, 0.12, 0.35), (0.6, 0.3, 0.0), (0.25, 0.08, 0.1), (0.8, 0.4, 0.2)];
    let mut table = Vec::new();
    for (nozzle, layer, comp) in profiles {
        for size in [3.0, 4.0, 5.0, 6.0, 6.35, 8.0] {
            for (entry, stem) in [("planetary-gearbox", "Gearbox output"), ("cycloidal-reducer", "Reducer output")] {
                let mut h = Fake::default();
                h.set_param("print_nozzle", &format!("{nozzle} mm"), "mm");
                h.set_param("print_layer", &format!("{layer} mm"), "mm");
                h.set_param("print_hole_comp", &format!("{comp} mm"), "mm");
                let out = build(&mut h, entry, json!({"output_diameter": size, "output_shape": "d", "joints": false})).unwrap_or_else(|e| panic!("{entry} {size}: {e:?}"));
                let at = |suffix: &str| h.timeline.iter().find(|f| f.name.starts_with(stem) && f.name.ends_with(suffix)).unwrap_or_else(|| panic!("{entry} {size}: no{suffix}: {out}"));
                let plane_z = |suffix: &str| at(suffix).args["plane"]["distance"].as_str().map_or(0.0, |d| d.parse::<f64>().unwrap());
                let plate_top = plane_z(" hub profile");
                let hub_top = plate_top + at(" hub").args["distance"].as_f64().unwrap();
                let hole = h.sketch(&at(" set screw hole profile").name).unwrap();
                use omicore::outline::Piece;
                let top = hole
                    .iter()
                    .flat_map(|p| match p {
                        Piece::Line(v) | Piece::Fit(v) | Piece::Closed(v) => v.iter().map(|q| q[1]).collect::<Vec<_>>(),
                        Piece::Arc { a, b, .. } => vec![a[1], b[1]],
                        Piece::Circle { c, r } => vec![c[1] + r],
                    })
                    .fold(f64::MIN, f64::max);
                let axis = hole.iter().find_map(|p| if let omicore::outline::Piece::Arc { c, .. } = p { Some(c[1]) } else { None }).unwrap();
                let floor = plane_z(" nut slot profile");
                let screw = if size < 4.0 { Size::M2 } else { Size::M3 };
                let corners = hex_corners(Nut::Iso4032.dims(screw).unwrap().across_flats);
                let label = format!("{entry} {size} mm, nozzle {nozzle}, layer {layer}");
                assert!(hub_top - top >= 2.0 * layer - 1e-6, "{label}: the screw's hole roofed by {} mm", hub_top - top);
                assert!((floor + corners / 2.0 - axis).abs() < 1e-6, "{label}: the nut's centre {} off the screw's axis", floor + corners / 2.0 - axis);
                assert!(floor + corners <= hub_top + 1e-6, "{label}: the nut {} mm past the hub's top", floor + corners - hub_top);
                assert!(floor >= plate_top - 1e-6, "{label}: the slot {} mm into the plate", plate_top - floor);
                assert!((out["output_shaft"]["hub_height_mm"].as_f64().unwrap() - (hub_top - plate_top)).abs() < 1e-3, "{label}");
                if entry == "planetary-gearbox" {
                    table.push(format!("{label}: hub {:.2}, roof {:.2}, nut {:.2} below the top, slot floor {:.2} above the plate", hub_top - plate_top, hub_top - top, hub_top - floor - corners, floor - plate_top));
                }
            }
        }
    }
    println!("{}", table.join("\n"));
    // The default 8 mm D shaft's hub is as high as the shaft is thick, as it was.
    let out = build(&mut Fake::default(), "planetary-gearbox", json!({})).unwrap();
    assert_eq!(out["output_shaft"]["hub_height_mm"], json!(8.0));
}

/// The host calls SolidCraft counts for a run on the fake host `h`: its commands, its progress
/// reports, the lines it logged and the forms it opened.
fn counted(h: &Fake) -> usize {
    h.calls.len() + h.progress + h.messages.len() + h.forms.len()
}

/// The most host calls a planetary gearbox and a cycloidal reducer make, pinned: every planet
/// count in every stage count, every output, with and without joints, recorded for Edit gear: a
/// later stage's planets and carrier are copies of the first's moved up, one call each.
/// Each must stay within the 256 a run has, two to spare; a change that adds calls changes these
/// numbers.
#[test]
fn the_gearboxes_worst_host_calls_are_pinned() {
    let mut worst = (0, Value::Null);
    for planets in 2..=12 {
        for stages in 1..=4 {
            for output in ["steel", "printed"] {
                for joints in [true, false] {
                    let params = json!({"sun_teeth": 150, "planet_teeth": 30, "planets": planets, "stages": stages, "module": 1, "output": output, "joints": joints});
                    let mut h = Fake::default();
                    if crate::EDIT.execute(&mut h, "planetary-gearbox", &params).is_err() {
                        // Planets that cannot be spaced evenly round this sun.
                        continue;
                    }
                    if counted(&h) > worst.0 {
                        worst = (counted(&h), params);
                    }
                }
            }
        }
    }
    assert_eq!((worst.0, worst.1.clone()), (GEARBOX_WORST, json!({"sun_teeth": 150, "planet_teeth": 30, "planets": 12, "stages": 4, "module": 1, "output": "steel", "joints": true})));
    let mut worst = (0, Value::Null);
    for output in ["steel", "printed"] {
        for (bore, bearing) in [(0.0, 0.0), (5.0, 0.0), (5.0, 22.0)] {
            for joints in [true, false] {
                let params = json!({"output": output, "bore": bore, "bearing": bearing, "joints": joints, "output_pins": 24, "pins": 60, "pin_circle_diameter": 400});
                let mut h = Fake::default();
                crate::EDIT.execute(&mut h, "cycloidal-reducer", &params).unwrap_or_else(|e| panic!("{params}: {e:?}"));
                if counted(&h) > worst.0 {
                    worst = (counted(&h), params);
                }
            }
        }
    }
    assert_eq!(worst.0, REDUCER_WORST, "{}", worst.1);
}

/// The most host calls an edit of a planetary gearbox makes, pinned: from every planet count, one
/// stage or four, steel or printed, joined or not, to the most planets and stages with other
/// teeth (which renames every part, sketch and feature) or the same, from the most down to fewer,
/// joints off, a round shaft made D, and an OmiGears 0.51 record
/// edited to steel. Each part keeps its component; the planets' and carriers' copies are made
/// anew, every joint made again, and the old joints deleted in one call
/// ([`omicore::edit::Edit::joints_at_once`]).
#[test]
fn a_gearboxs_worst_edit_is_pinned() {
    let gearbox = |sun: u32, planet: u32, planets: u32, stages: u32, output: &str, joints: bool| json!({"sun_teeth": sun, "planet_teeth": planet, "planets": planets, "stages": stages, "module": 1, "output": output, "joints": joints});
    let mut edits = Vec::new();
    for planets in [2, 3, 4, 5, 6, 8, 9, 10, 12] {
        for stages in [1, 4] {
            for output in ["steel", "printed"] {
                for joints in [true, false] {
                    for (sun, planet) in [(150, 30), (144, 36)] {
                        for to in ["steel", "printed"] {
                            edits.push((gearbox(150, 30, planets, stages, output, joints), gearbox(sun, planet, 12, 4, to, true), false));
                        }
                    }
                }
            }
        }
    }
    // OmiGears 0.51's record, its output printed, made steel and given other teeth.
    edits.push((gearbox(150, 30, 12, 4, "printed", true), gearbox(144, 36, 12, 4, "steel", true), true));
    // The other ways: down to fewer planets and stages, joints taken off, a round shaft made D.
    for (planets, stages) in [(2, 1), (3, 2), (6, 4), (12, 1)] {
        for joints in [true, false] {
            edits.push((gearbox(150, 30, 12, 4, "steel", true), gearbox(144, 36, planets, stages, "steel", joints), false));
        }
    }
    let mut round = gearbox(150, 30, 12, 4, "steel", true);
    round["output_shape"] = json!("round");
    let mut keyed = gearbox(144, 36, 12, 4, "steel", true);
    keyed["output_shape"] = json!("d");
    edits.push((round, keyed, false));
    let mut worst = (0, String::new());
    for (from, to, older) in edits {
        let mut h = Fake::default();
        if crate::EDIT.execute(&mut h, "planetary-gearbox", &from).is_err() {
            // Planets that cannot be spaced evenly round this sun.
            continue;
        }
        if older {
            h.storage["records"]["1"]["v"] = json!(4);
            h.storage["records"]["1"]["params"].as_object_mut().unwrap().remove("output");
        }
        let made = counted(&h);
        let mut again = to.clone();
        again["op"] = json!("1");
        crate::EDIT.execute(&mut h, "planetary-gearbox", &again).unwrap_or_else(|e| panic!("{from} -> {to}: {e:?}"));
        if counted(&h) - made > worst.0 {
            worst = (counted(&h) - made, format!("{from} -> {to}"));
        }
    }
    assert_eq!(worst.0, GEARBOX_EDIT_WORST, "{}", worst.1);
}

const _: () = assert!(GEARBOX_WORST <= 254 && REDUCER_WORST <= 254 && GEARBOX_EDIT_WORST <= 254);

/// The host calls of the planetary gearbox and the cycloidal reducer with the most, progress
/// reports included (two of the run's 256 kept spare); and of a gearbox's edit.
const GEARBOX_WORST: usize = 215;
const REDUCER_WORST: usize = 48;
const GEARBOX_EDIT_WORST: usize = 243;

