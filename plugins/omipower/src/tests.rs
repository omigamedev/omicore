//! The commands each entry sends, checked against omicore's fake host, which keeps a small model
//! of a SolidCraft design and answers from it where the plugin reads the answer.

use super::*;
use omicore::fake::Plugin;
use serde_json::{json, Value};

/// OmiPower, as the fake host sees it.
pub(crate) struct Power;

impl Plugin for Power {
    const COMMANDS: &'static [&'static str] = &COMMANDS;
    const EDIT: bool = true;
}

/// The fake host, holding OmiPower to the commands its manifest lists.
pub(crate) type Fake = omicore::fake::Fake<Power>;

fn build(h: &mut Fake, entry: &str, params: Value) -> Result<Value, Failure> {
    entries::execute(h, entry, &params)
}

/// Builds `entry` with `params` in a new design, or panics with why it could not.
fn built(entry: &str, params: Value) -> (Fake, Value) {
    let mut h = Fake::default();
    let out = build(&mut h, entry, params.clone()).unwrap_or_else(|e| panic!("{entry} {params}: {e:?}"));
    (h, out)
}

/// The field a refusal names, after checking that nothing was asked of the design but its
/// settings.
fn refused(entry: &str, params: Value) -> &'static str {
    let mut h = Fake::default();
    match build(&mut h, entry, params.clone()) {
        Err(Failure::Input(field, why)) => {
            assert!(h.names().iter().all(|c| *c == "parameters.list"), "{entry} {params}: refused after {:?}", h.names());
            assert!(!why.is_empty());
            field
        }
        other => panic!("{entry} {params}: {other:?}"),
    }
}

/// The names of the features of the timeline.
fn features(h: &Fake) -> Vec<String> {
    h.features().into_iter().map(str::to_owned).collect()
}

/// The sketch named `<part> <what> profile`.
fn sketch<'a>(h: &'a Fake, what: &str) -> &'a Value {
    h.sketches().into_iter().find(|s| s["name"].as_str().is_some_and(|n| n.ends_with(&format!(" {what} profile")))).unwrap_or_else(|| panic!("no {what} sketch in {:?}", features(h)))
}

/// The extrusion named `<part> <what>`.
fn extrusion<'a>(h: &'a Fake, what: &str) -> &'a Value {
    h.args("solid.extrude").into_iter().find(|a| a["name"].as_str().is_some_and(|n| n.ends_with(&format!(" {what}")))).unwrap_or_else(|| panic!("no {what} extrusion in {:?}", features(h)))
}

fn curves(sketch: &Value, kind: &str) -> usize {
    sketch["sketch"]["curves"].as_array().unwrap().iter().filter(|c| c["type"] == json!(kind)).count()
}

#[test]
fn the_manifest_is_written_from_the_entries() {
    let text = plugin_json();
    let m: Value = serde_json::from_str(&text).unwrap();
    let names: Vec<&str> = m["runtime"]["entries"].as_array().unwrap().iter().map(|e| e["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["battery", "tray", "motor-mount", "servo-mount", "edit"]);
    assert!(text.len() < 64 * 1024, "plugin.json is {} bytes; SolidCraft reads at most 64 KiB", text.len());
    assert!(names.len() <= 32);
    assert_eq!((&m["id"], &m["name"], &m["version"]), (&json!("omipower"), &json!("OmiPower"), &json!("0.51.0")));
    assert_eq!(m["min_host_version"], json!("0.51.0"));
    assert_eq!(m["updates"], json!({"github": "omigamedev/omipower"}));
    assert_eq!(m["runtime"]["commands"], json!(EDIT.commands(&COMMANDS)));
    let mut sorted = COMMANDS.to_vec();
    sorted.sort_unstable();
    assert_eq!(sorted, COMMANDS, "the commands are listed sorted");
    assert_eq!(m["runtime"]["ribbon_groups"], json!([{"label": "Power", "icon": "icons/power.svg", "entries": ["battery", "tray", "edit"]}, {"label": "Mounts", "icon": "icons/mounts.svg", "entries": ["motor-mount", "servo-mount"]}]));
    // Every field, its shared definition inlined as SolidCraft inlines it, is the field as its
    // entry declares it, its condition as an editable entry's is written (`Edit::written`).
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
    // Every entry builds with its defaults, and its printed parts are marked to print on a face.
    for entry in entries::all() {
        let (h, out) = built(entry.name, json!({}));
        assert!(out["components"].as_array().is_some_and(|c| !c.is_empty()), "{}", entry.name);
        assert!(!h.print_faces.is_empty(), "{}", entry.name);
    }
}

#[test]
fn every_field_explains_itself_and_every_picture_is_in_the_package() {
    let mut named = std::collections::BTreeSet::new();
    for entry in entries::all().into_iter().chain([EDIT.entry()]) {
        for field in &entry.fields {
            assert!(!field.help.is_empty(), "{}.{} has no help", entry.name, field.key);
            if let Some(url) = field.link {
                assert!(url.starts_with("https://github.com/omigamedev/omipower#") && url.len() > 39, "{}.{}: {url}", entry.name, field.key);
            }
            if let schema::Ty::Choice { options, .. } = &field.ty {
                let pictured = options.iter().filter(|o| o.image.is_some()).count();
                assert!(pictured == 0 || pictured == options.len(), "{}.{}: {pictured} of {} options have a picture", entry.name, field.key, options.len());
                named.extend(options.iter().filter_map(|o| o.image));
            }
        }
    }
    // The choices of shapes are shown: cells, layouts, contacts, motors, servos and packs.
    for (entry, key) in [("battery", "cell"), ("battery", "layout"), ("battery", "contact"), ("motor-mount", "motor"), ("servo-mount", "servo"), ("tray", "pack")] {
        let e = entries::find(entry).unwrap();
        let schema::Ty::Choice { options, .. } = &e.field(key).unwrap().ty else { panic!() };
        assert!(options.iter().all(|o| o.image.is_some() && !o.tip.is_empty()), "{entry}.{key}");
    }
    // What SolidCraft takes: at most 256 pictures, each a PNG of at most 512 KiB and 1024 x 1024.
    assert!(named.len() <= 256, "{} pictures", named.len());
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("pictures");
    for path in &named {
        let name = path.strip_prefix("pictures/").unwrap_or_else(|| panic!("{path} is not under pictures/"));
        assert!(name.ends_with(".png") && name.bytes().all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c)), "{path}");
        let bytes = std::fs::read(dir.join(name)).unwrap_or_else(|e| panic!("{path}: {e} (tools/make_pictures.py draws it)"));
        assert!(bytes.len() <= 512 * 1024, "{path} is {} bytes", bytes.len());
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "{path} is not a PNG");
        let side = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
        assert!((1..=1024).contains(&side(16)) && (1..=1024).contains(&side(20)), "{path} is {} x {}", side(16), side(20));
    }
    // The package carries only the pictures the forms show.
    for file in std::fs::read_dir(&dir).unwrap() {
        let name = file.unwrap().file_name().into_string().unwrap();
        assert!(named.contains(format!("pictures/{name}").as_str()), "pictures/{name} is shown by no option");
    }
    // Every entry's and group's icon is in the package.
    let icons = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("icons");
    for icon in entries::all().iter().map(|e| e.icon).chain([EDIT.entry().icon, "icons/power.svg", "icons/mounts.svg"]) {
        let svg = std::fs::read_to_string(icons.join(icon.strip_prefix("icons/").unwrap())).unwrap_or_else(|e| panic!("{icon}: {e} (tools/make_icons.py draws it)"));
        assert!(svg.contains(r#"viewBox="0 0 64 64""#) && !svg.contains("<text") && svg.len() <= 64 * 1024, "{icon}");
    }
}

/// SolidCraft reads a controlling field that a script leaves out as missing, matching neither `eq`
/// nor `in`; the plugin reads it as its default. No field may show at its controllers' defaults
/// and be dropped from a script that leaves them out.
#[test]
fn no_field_is_lost_by_a_script_that_leaves_its_controller_out() {
    for entry in entries::all().into_iter().chain([EDIT.entry()]) {
        assert!(schema::dropped_when_left_out(&entry).is_empty(), "{}: {:?}", entry.name, schema::dropped_when_left_out(&entry));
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
    let mut linked = 0;
    for entry in entries::all().into_iter().chain([EDIT.entry()]) {
        for field in &entry.fields {
            if let Some(url) = field.link {
                let anchor = url.rsplit_once('#').unwrap().1;
                assert!(anchors.iter().any(|a| a == anchor), "{}.{}: no section #{anchor} in publish/README.md", entry.name, field.key);
                linked += 1;
            }
        }
    }
    assert!(linked >= 10, "{linked} links");
}

#[test]
fn a_battery_holder_is_one_component_with_cradles_contacts_and_printed_springs() {
    let (h, out) = built("battery", json!({}));
    let names = h.names();
    assert_eq!(&names[..5], ["parameters.list", "document.inspect", "component.list", "plugin.preview", "component.create"]);
    assert_eq!(out["components"], json!(["Battery holder 2xAA"]));
    assert_eq!(h.args("component.create")[0], &json!({"name": "Battery holder 2xAA", "parent": 0, "grounded": false}));
    // The body, its base with the grid's holes, the cradles along X, the slits that free the side
    // walls and the cradles' sides cut straight outside the lips, the springs' cavities and the
    // springs themselves, the plates' slots, the wires' holes, then the bed chamfer.
    assert_eq!(
        features(&h),
        [
            "Battery holder 2xAA body profile",
            "Battery holder 2xAA body",
            "Battery holder 2xAA base profile",
            "Battery holder 2xAA base",
            "Battery holder 2xAA cradles profile",
            "Battery holder 2xAA cradles",
            "Battery holder 2xAA lip slits profile",
            "Battery holder 2xAA lip slits",
            "Battery holder 2xAA lip slit steps profile",
            "Battery holder 2xAA lip slit steps",
            "Battery holder 2xAA straight sides profile",
            "Battery holder 2xAA straight sides",
            "Battery holder 2xAA spring cavities profile",
            "Battery holder 2xAA spring cavities",
            "Battery holder 2xAA printed springs profile",
            "Battery holder 2xAA printed springs",
            "Battery holder 2xAA contact slots profile",
            "Battery holder 2xAA contact slots",
            "Battery holder 2xAA wire exit -X profile",
            "Battery holder 2xAA wire exit -X",
            "Battery holder 2xAA bed chamfer",
        ]
    );
    // Two cradles, each a circle's arc and the slot above it, on the plane square to X.
    let cradles = sketch(&h, "cradles");
    assert_eq!(cradles["plane"]["plane"]["x_dir"], json!([0.0, 1.0, 0.0]));
    assert_eq!(curves(cradles, "arc"), 2);
    let cut = extrusion(&h, "cradles");
    assert_eq!((cut["operation"].clone(), cut["targets"].clone()), (json!("cut"), json!(["Battery holder 2xAA"])));
    // From one end face to the other: 50.5 + the flexure's stand less what the longest cell presses it.
    let length = out["pocket"]["length_mm"].as_f64().unwrap();
    assert_eq!(cut["distance"].as_f64().unwrap(), length);
    assert_eq!(cut["start_offset"].as_f64().unwrap(), -length / 2.0);
    // One printed spring at each row's − end: two, one at each end.
    assert_eq!(curves(sketch(&h, "printed springs"), "line"), 2 * 18);
    // 1.0 of spread and 0.5 of preload, of the flexure's 2.0: 0.5 of slack, shared out.
    assert_eq!(out["spring_check"], json!({"cells_in_line": 1, "spread_mm": 1.0, "preload_mm": 0.5, "needed_mm": 1.5, "travel_mm": 2.0, "slack_mm": 0.5, "pressed_mm": [0.75, 1.75]}));
    // The bridge at +X across both rows; the pack's − and + ends at −X.
    let roles: Vec<(&str, &str)> = out["plates"].as_array().unwrap().iter().map(|p| (p["end"].as_str().unwrap(), p["role"].as_str().unwrap())).collect();
    assert_eq!(roles, [("-X", "pack −"), ("-X", "pack +"), ("+X", "bridge")]);
    assert_eq!(out["volts"], json!(3.0));
    // It prints on its base, its bed edge chamfered 0.4.
    assert_eq!(h.print_faces.len(), 1);
    assert_eq!(h.print_faces[0].2[2], json!(0.0));
    assert_eq!(h.args("solid.chamfer")[0]["distance"], json!(0.4));
    // The grid's holes: three a flange, 4.8 + 0.2 across, two rows a whole number of pitches apart.
    assert_eq!(out["base"]["grid_holes"], json!(6));
    assert_eq!(out["grid"], json!({"grid": "omi", "pitch_mm": 10.0, "hole_mm": 4.8, "hole_drawn_mm": 5.0}));
    assert_eq!(curves(sketch(&h, "base"), "circle"), 6);
}

#[test]
fn every_cell_builds_its_holder() {
    for cell in cells::CELLS.iter().map(|c| c.key).chain(["custom"]) {
        // Li-ion cells take a bought spring: a printed one is refused for them, and for D cells,
        // whose 2 mm of spread and preload ask more than it gives.
        let contact = if cell == "d" || matches!(cells::cell(cell).map(|c| c.chemistry), Some(cells::Chemistry::LithiumIon | cells::Chemistry::Lithium)) { "spring" } else { "flexure" };
        let (h, out) = built("battery", json!({"cell": cell, "contact": contact}));
        assert_eq!(h.print_faces.len(), 1, "{cell}");
        assert!(out["size_mm"].as_array().is_some(), "{cell}");
    }
    // 9V blocks lie in pockets with room for their clips; coin cells stack under a strip.
    let (h, out) = built("battery", json!({"cell": "9v", "series": 3}));
    assert_eq!(curves(sketch(&h, "pockets"), "line"), 3 * 4);
    assert_eq!(out["volts"], json!(27.0));
    let (h, out) = built("battery", json!({"cell": "cr2032", "series": 2, "parallel": 3}));
    assert_eq!(curves(sketch(&h, "pockets"), "circle"), 3);
    assert_eq!(out["spring_check"]["cells_in_line"], json!(2));
    assert_eq!(out["components"], json!(["Battery holder 2S3P CR2032"]));
}

#[test]
fn cells_in_line_share_one_cradle_and_add_their_spreads() {
    let (h, out) = built("battery", json!({"layout": "line", "series": 4, "contact": "spring"}));
    assert_eq!(curves(sketch(&h, "cradles"), "arc"), 1);
    // Four AA in line: 4 × 1.0 of spread; the spring from the cell, free 2 + 7 (1.5 × 4.5, to
    // the half millimetre above).
    assert_eq!(out["spring_check"]["spread_mm"], json!(4.0));
    assert_eq!(out["spring_check"]["travel_mm"], json!(7.0));
    // No printed springs: plates in both end walls, one contact at each end.
    assert!(!features(&h).iter().any(|f| f.contains("printed springs")));
    assert_eq!(out["plates"].as_array().unwrap().len(), 2);
    let length = out["pocket"]["length_mm"].as_f64().unwrap();
    // 4 × 50.5 and the spring at its longest cells: solid 2 + half the slack (2.5).
    assert!((length - (4.0 * 50.5 + 2.0 + 1.25)).abs() < 1e-9, "{length}");
}

#[test]
fn side_by_side_series_alternate_and_parallel_rows_share_contacts() {
    let (_, out) = built("battery", json!({"series": 3, "parallel": 2, "contact": "spring"}));
    assert_eq!(out["cells"], json!(6));
    let plates = out["plates"].as_array().unwrap();
    // −X: the pack's − end (rows 0–1), a bridge (rows 2–5); +X: a bridge (rows 0–3), the pack's + end (rows 4–5).
    let spans: Vec<(&str, Value)> = plates.iter().map(|p| (p["end"].as_str().unwrap(), p["rows"].clone())).collect();
    assert_eq!(spans, [("-X", json!([0, 1])), ("-X", json!([2, 5])), ("+X", json!([0, 3])), ("+X", json!([4, 5]))]);
    // A plate across several rows is as wide as they are apart and one plate more.
    let pitch = 14.5 + 0.35 + 0.2 + 1.6;
    assert!((plates[1]["width_mm"].as_f64().unwrap() - (10.0 + 3.0 * pitch)).abs() < 1e-6);
}

#[test]
fn the_contacts_are_sized_to_the_metal() {
    // A plate 12 × 8 × 0.3: its slot 0.3 + 0.1 + the 0.2 of hole compensation thick.
    let (h, out) = built("battery", json!({"plate_width": 12, "plate_height": 8, "plate_thickness": 0.3, "contact": "spring", "spring_od": 6, "spring_free": 9, "spring_solid": 2.5}));
    assert_eq!(out["pocket"]["slot_mm"], json!(0.6));
    assert!(out["hardware"].as_array().unwrap().iter().any(|h| h.as_str().unwrap().contains("coil spring Ø6 × 9 free, 2.5 solid")));
    // The slots stand from the plates' foot, the axis less half their height.
    let foot = out["pocket"]["axis_height_mm"].as_f64().unwrap() - 4.0;
    assert_eq!(sketch(&h, "contact slots")["plane"]["distance"], json!(format!("{}", (foot * 1e6).round() / 1e6)));
    // A leaf contact's travel covers the spread too.
    let (_, out) = built("battery", json!({"contact": "leaf", "leaf_free": 3, "leaf_travel": 2}));
    assert_eq!(out["spring_check"]["travel_mm"], json!(2.0));
}

/// A plate the cell pushes home stands flush with the face the cell bears on, the end wall's or
/// its printed spring's pusher's: its slot's back lies the metal's thickness behind that face, and
/// the slot's room in front of it. The interior length and the spring check run between those
/// faces. The slots lay 0.1 + the hole compensation deeper, so a flat end met plastic and the plate
/// rattled loose, and a coil spring stood 0.6 mm further from its cell than the check counted.
#[test]
fn a_cell_pushes_its_plate_home_flush_with_the_face_it_bears_on() {
    for params in [json!({}), json!({"series": 3, "parallel": 2}), json!({"contact": "spring", "plate_thickness": 0.3}), json!({"layout": "line", "series": 2, "contact": "leaf", "leaf_travel": 3}), json!({"cell": "c", "plate_thickness": 1.0})] {
        let (h, out) = built("battery", params.clone());
        let length = out["pocket"]["length_mm"].as_f64().unwrap();
        let slot = out["pocket"]["slot_mm"].as_f64().unwrap();
        let t = params["plate_thickness"].as_f64().unwrap_or(0.5);
        // The faces the cells bear on, and which way is into them.
        let mut faces = vec![(-length / 2.0, -1.0), (length / 2.0, 1.0)];
        if let Some(free) = out["flexure"]["stands_mm"].as_f64() {
            faces.extend([(-length / 2.0 + free, -1.0), (length / 2.0 - free, 1.0)]);
        }
        let outline = h.sketch(&format!("{} contact slots profile", out["body"].as_str().unwrap())).unwrap();
        for slot_loop in omicore::outline::loops(&outline, 0.05) {
            let (x0, x1) = slot_loop.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| (lo.min(p[0]), hi.max(p[0])));
            let (face, into) = *faces.iter().min_by(|a, b| ((x0 + x1) / 2.0 - a.0).abs().total_cmp(&((x0 + x1) / 2.0 - b.0).abs())).unwrap();
            let (back, front) = (face + into * t, face - into * (slot - t));
            assert!((x0 - back.min(front)).abs() < 1e-6 && (x1 - back.max(front)).abs() < 1e-6, "{params}: a slot at {x0}..{x1} for the face at {face}: {back} behind it");
        }
        // The interior runs between the faces: the longest cells and the contact as they press it,
        // a flexure's pusher's face from the end wall's, a leaf from its plate's.
        let pressed = out["spring_check"]["pressed_mm"][1].as_f64().unwrap();
        let in_line = out["spring_check"]["cells_in_line"].as_f64().unwrap();
        let cell = if params["cell"] == json!("c") { 50.0 } else { 50.5 };
        let stand = match params["contact"].as_str() {
            Some("leaf") => Some(3.5),
            Some(_) => None,
            None => out["flexure"]["stands_mm"].as_f64(),
        };
        if let Some(stand) = stand {
            assert!((length - (in_line * cell + stand - pressed)).abs() < 1e-6, "{params}: {length}");
        }
    }
    // A wire through the end wall reaches the back of its plate's slot, the metal behind the face.
    let (h, out) = built("battery", json!({"contact": "spring", "series": 1}));
    let length = out["pocket"]["length_mm"].as_f64().unwrap();
    let exit = extrusion(&h, "wire exit -X");
    let reach = exit["start_offset"].as_f64().unwrap() + exit["distance"].as_f64().unwrap();
    assert!((reach - (-length / 2.0 - 0.5 + 0.05)).abs() < 1e-6, "{reach}");
}

#[test]
fn wires_leave_by_the_ends_the_sides_or_the_floor() {
    let (h, _) = built("battery", json!({"wire_exit": "side", "contact": "spring"}));
    // Teardrops along Y, on planes square to it, pointing up.
    let exits: Vec<&Value> = h.sketches().into_iter().filter(|s| s["name"].as_str().unwrap().contains("wire exit")).collect();
    assert_eq!(exits.len(), 2);
    assert!(exits.iter().all(|s| s["plane"]["plane"]["y_dir"] == json!([0.0, 0.0, 1.0]) && s["plane"]["plane"]["x_dir"] == json!([1.0, 0.0, 0.0])));
    // At a printed spring, the − end's hole leaves past the spring's cavity, in front of its pusher,
    // beside its plate and the cell: it was drilled through the spring's second beam and middle link.
    let (h, out) = built("battery", json!({"wire_exit": "side"}));
    let body = out["body"].as_str().unwrap();
    let xs = |what: &str| -> Vec<f64> { omicore::outline::loops(&h.sketch(&format!("{body} {what} profile")).unwrap(), 0.05).into_iter().flatten().map(|p| p[0]).collect() };
    let spring = xs("printed springs").into_iter().filter(|&x| x < 0.0).fold((f64::MAX, f64::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)));
    let hole = xs("wire exit -X row 1").into_iter().fold((f64::MAX, f64::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)));
    let cavity = -out["pocket"]["length_mm"].as_f64().unwrap() / 2.0 + out["flexure"]["stands_mm"].as_f64().unwrap() + 0.3;
    assert!(hole.0 >= cavity - 1e-6 && hole.0 > spring.1, "the hole at {hole:?}, the spring at {spring:?}");
    let (h, _) = built("battery", json!({"wire_exit": "bottom", "contact": "spring"}));
    let slots = sketch(&h, "wire exits");
    assert_eq!(curves(slots, "line"), 2 * 4);
    assert_eq!(slots["plane"]["distance"], json!("-0.5"));
}

/// A coin holder's spring strip is held down at its ends, against its bow, by the rim over its
/// edges: each strip slot, cut along X across the pocket and through the rim either side, rises
/// from the strip's floor to two lips with 45° undersides and a channel between them narrower than
/// the strip, or for a narrow strip to a 45° roof. The slots rose open through the top, so the
/// stack's push lifted the strip out; and they began 0.5 inside the pocket, whose curve left rim in
/// the strip's way at its edges.
#[test]
fn a_coin_holders_strip_is_held_down_under_lips() {
    use omicore::outline::clearance;
    for (params, w) in [(json!({"cell": "cr2032"}), 14.0), (json!({"cell": "cr2032", "parallel": 3, "series": 1, "plate_width": 5}), 5.0), (json!({"cell": "cr2032", "plate_width": 3}), 3.0)] {
        let (h, out) = built("battery", params.clone());
        let body = out["body"].as_str().unwrap();
        let (ends, slot) = (out["pocket"]["strip_ends_mm"].as_f64().unwrap(), out["pocket"]["slot_mm"].as_f64().unwrap());
        let (ox, top) = (out["size_mm"][0].as_f64().unwrap(), out["size_mm"][2].as_f64().unwrap());
        // Along X through the whole holder: the pocket and both rims.
        assert_eq!(sketch(&h, "strip slots")["plane"]["plane"]["x_dir"], json!([0.0, 1.0, 0.0]), "{params}");
        let cut = extrusion(&h, "strip slots");
        assert!((cut["start_offset"].as_f64().unwrap() + ox / 2.0 + 0.5).abs() < 1e-6 && (cut["distance"].as_f64().unwrap() - ox - 1.0).abs() < 1e-6, "{params}");
        let profile = h.sketch(&format!("{body} strip slots profile")).unwrap();
        let rows = params["parallel"].as_u64().unwrap_or(1);
        let pitch = out["pocket"]["diameter_mm"].as_f64().unwrap() + 1.6;
        for i in 0..rows {
            let y = (i as f64 - (rows as f64 - 1.0) / 2.0) * pitch;
            // The strip lies in its slot, under rim over its edges all the way up.
            assert!(clearance(&profile, [y, ends + 0.25]) > 0.0, "{params}: row {i}");
            for z in [ends + slot + 0.2, (ends + slot + top) / 2.0, top - 0.1] {
                for side in [-1.0, 1.0] {
                    assert!(clearance(&profile, [y + side * (w / 2.0 - 0.05), z]) < 0.0, "{params}: row {i}: open over the strip's edge at {z}");
                }
            }
        }
    }
}

#[test]
fn a_slide_lid_is_a_part_of_its_own_that_slides() {
    let (h, out) = built("battery", json!({"cover": "lid"}));
    assert_eq!(out["components"], json!(["Battery holder 2xAA", "Battery lid 2xAA"]));
    assert!(features(&h).iter().any(|f| f.ends_with("lid grooves")));
    // The lid lies in its grooves, its print face its underside, and slides along X.
    assert_eq!(h.print_faces.len(), 2);
    let joints = h.args("joint.as_built");
    assert_eq!(joints.len(), 1);
    assert_eq!(joints[0]["type"], json!("slider"));
    let moved: Vec<f64> = h.args("occurrence.move")[0]["to_matrix"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    assert!(moved[11] > 15.0, "the lid sits over the cells: {moved:?}");
    // Straps instead: slots either side in the base.
    let (h, out) = built("battery", json!({"cover": "strap", "strap_width": 25}));
    assert_eq!(out["base"]["strap_slots"], json!(2));
    assert!(curves(sketch(&h, "base"), "line") >= 4 + 2 * 4);
    // As many as fit along the holder with 4 mm beside each, as a tray's: their slots stay within
    // its length and apart. A 50 mm strap went round a 44 mm long holder in a 51 mm slot, and two
    // round one 94 long in slots that overlapped.
    let long = json!({"cell": "custom", "cell_length": 85, "cell_length_min": 84, "series": 1, "contact": "spring", "cover": "strap", "grid": "none"});
    for (width, straps) in [(20.0, 2), (40.0, 2), (50.0, 1)] {
        let mut params = long.clone();
        params["strap_width"] = json!(width);
        let (h, out) = built("battery", params.clone());
        let length = out["size_mm"][0].as_f64().unwrap();
        assert!(length > 90.0, "{length}");
        assert_eq!(out["base"]["strap_slots"], json!(2 * straps), "{params}");
        assert!(out["hardware"].as_array().unwrap().iter().any(|h| h.as_str().unwrap().starts_with(&format!("{straps} × hook-and-loop strap"))), "{params}");
        let mut slots: Vec<(f64, f64)> = drawn_loops(&h, &format!("{} base profile", out["body"].as_str().unwrap()))
            .iter()
            .filter(|l| l.iter().all(|p| p[1] > 0.0))
            .map(|l| l.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| (lo.min(p[0]), hi.max(p[0]))))
            .collect();
        slots.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert_eq!(slots.len(), straps as usize, "{params}: {slots:?}");
        assert!(slots[0].0 >= -length / 2.0 && slots[slots.len() - 1].1 <= length / 2.0, "{params}: {slots:?} along {length}");
        assert!(slots.windows(2).all(|w| w[0].1 < w[1].0), "{params}: {slots:?}");
    }
}

/// A design whose parameters are `params`, `(name, value)`: a text for a string, a number else.
fn design(params: &[(&str, Value)]) -> Fake {
    let mut h = Fake::default();
    for (name, value) in params {
        match value.as_str() {
            Some(text) => h.set_param(name, text, "text"),
            None => h.set_param(name, &value.to_string(), if *name == "omi_scale" { "" } else { "mm" }),
        }
    }
    h
}

#[test]
fn the_grid_follows_the_scale_or_stays_at_8_mm() {
    // At 1/16 the Omi grid is 6.5 apart, its holes 3.0 + 0.2.
    let mut h = design(&[("omi_scale", json!(16))]);
    let out = build(&mut h, "tray", json!({})).unwrap();
    assert_eq!(out["grid"], json!({"grid": "omi", "pitch_mm": 6.5, "hole_mm": 3.0, "hole_drawn_mm": 3.2}));
    // The toy grid stays 8 apart at any scale.
    let mut h = design(&[("omi_scale", json!(16))]);
    let out = build(&mut h, "tray", json!({"grid": "toy"})).unwrap();
    assert_eq!(out["grid"], json!({"grid": "toy", "pitch_mm": 8.0, "hole_mm": 4.8, "hole_drawn_mm": 5.0}));
    let (h, out) = built("tray", json!({"grid": "none"}));
    assert!(out.get("grid").is_none() && !features(&h).iter().any(|f| f.contains("grid holes")));
    // Bought parts never scale: a 1/16 holder for AA is a 1/10 one, but for its grid.
    let mut h = design(&[("omi_scale", json!(16))]);
    let small = build(&mut h, "battery", json!({})).unwrap();
    let (_, large) = built("battery", json!({}));
    assert_eq!(small["pocket"], large["pocket"]);
    // A printed horn's arm follows the scale: 15 at 1/10, 12.5 at 1/12; but never inside its hub,
    // whose spline is the servo's: 5.4 + 3 at 1/28.
    let mut h = design(&[("omi_scale", json!(12))]);
    let out = build(&mut h, "servo-mount", json!({"horn": "printed"})).unwrap();
    assert_eq!(out["horn"]["arm_mm"], json!(12.5));
    let mut h = design(&[("omi_scale", json!(28))]);
    let out = build(&mut h, "servo-mount", json!({"horn": "printed"})).unwrap();
    assert_eq!(out["horn"]["arm_mm"], json!(8.4));
}

#[test]
fn parts_follow_the_designs_printer() {
    // No hole compensation: the plates' slots are T + 0.1, the grid's holes 4.8.
    let mut h = design(&[("print_hole_comp", json!(0.0))]);
    let out = build(&mut h, "battery", json!({})).unwrap();
    assert_eq!(out["pocket"]["slot_mm"], json!(0.6));
    assert_eq!(out["grid"]["hole_drawn_mm"], json!(4.8));
    // A shallow overhang limit refuses lips that wrap further.
    let mut h = design(&[("print_overhang", json!(40))]);
    assert!(matches!(build(&mut h, "battery", json!({"lips": 42})), Err(Failure::Input("lips", _))));
    // A bracket's slots rise up its face, so no bridge limits how long they are; the longest bridge
    // sets how low its teardrops' tops are cut flat: a shorter one leaves the RS-540's vented
    // relief, 18.4 across, 2 mm taller.
    let face_top = |bridge: f64| {
        let mut h = design(&[("print_bridge", json!(bridge))]);
        build(&mut h, "motor-mount", json!({"style": "bracket", "slot": 8})).unwrap()["size_mm"][2].as_f64().unwrap()
    };
    assert!((face_top(1.0) - face_top(5.0) - 2.0).abs() < 1e-6, "{} {}", face_top(1.0), face_top(5.0));
    // A thick nozzle needs thicker walls.
    let mut h = design(&[("print_nozzle", json!(1.0)), ("print_layer", json!(0.5))]);
    assert!(matches!(build(&mut h, "battery", json!({"wall": 1.6})), Err(Failure::Input("wall", _))));
    // PLA near a motor is warned of.
    let mut h = design(&[("print_material", json!("PLA"))]);
    let out = build(&mut h, "motor-mount", json!({})).unwrap();
    assert!(out["notes"].as_array().unwrap().iter().any(|n| n.as_str().unwrap().contains("PLA")));
}

#[test]
fn a_motor_mount_bolts_the_face_and_checks_the_screws() {
    let (h, out) = built("motor-mount", json!({}));
    assert_eq!(out["components"], json!(["Motor plate 540", "540 motor (reference)"]));
    // The plate is one sketch: its outline, two slotted screw holes, the slotted relief and a ring
    // of grid holes.
    let plate = sketch(&h, "plate");
    assert_eq!(curves(plate, "arc"), 4 + 2 * 2 + 2);
    assert_eq!(extrusion(&h, "plate")["distance"], json!(4.0));
    // A 4 mm plate on an RS-540 takes M3 × 8 at most: 4 mm into the motor of the 5 it allows.
    assert_eq!(out["screws"], json!({"screw": "M3 × 8", "reaches_in_mm": 4.0, "drawing_allows_mm": 5.0, "least_mm": 1.5}));
    assert_eq!(out["slot"]["pinions_covered"]["module 0.6"], json!(13.333333));
    // The motor is a reference, not printed: one print face, the plate's.
    assert_eq!(h.print_faces.len(), 1);
    assert!(h.print_faces[0].0.starts_with("Motor plate"));
    assert_eq!(h.args("solid.cylinder").len(), 3, "body, boss and shaft");
    // Without it, the mount alone.
    let (h, out) = built("motor-mount", json!({"reference": false}));
    assert_eq!(out["components"], json!(["Motor plate 540"]));
    assert!(h.args("solid.cylinder").is_empty());
}

/// A custom motor whose boss is 0 has a flat face: no boss on its reference body, and the relief
/// through the plate or the bracket's face clears its shaft by 0.6, as a boss's does it. It was a
/// Ø0.8 hole the shaft could not go through, and the reference a boss 0 across.
#[test]
fn a_custom_motor_without_a_boss_has_its_shaft_through_the_relief() {
    for style in ["plate", "bracket"] {
        let params = json!({"motor": "custom", "boss": 0, "shaft": 5, "style": style});
        let (h, out) = built("motor-mount", params.clone());
        // 5 + 0.6 + the hole compensation, 0.2.
        assert_eq!(out["relief_mm"], json!(5.8), "{params}");
        let what = if style == "plate" { "plate" } else { "face" };
        let loops = drawn_loops(&h, &format!("{} {what} profile", out["body"].as_str().unwrap()));
        // The smallest opening the shaft could go through is the relief, 5.8 across at least.
        let across = |l: &[omicore::outline::P], i: usize| l.iter().map(|p| p[i]).fold(f64::MIN, f64::max) - l.iter().map(|p| p[i]).fold(f64::MAX, f64::min);
        let smallest = loops.iter().skip(1).map(|l| across(l, 0).min(across(l, 1))).fold(f64::MAX, f64::min);
        assert!(smallest > 3.0, "{params}: an opening {smallest:.2} across");
        // The reference: its body and its shaft from the face, no boss.
        let cylinders = h.args("solid.cylinder");
        let names: Vec<&str> = cylinders.iter().map(|c| c["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["custom motor (reference) body", "custom motor (reference) shaft"], "{params}");
        assert!(cylinders.iter().all(|c| c["diameter"].as_f64().unwrap() > 0.0));
        assert_eq!((cylinders[1]["base"][2].clone(), cylinders[1]["height"].clone()), (json!(0.0), json!(10.0)));
    }
    // A boss keeps its relief, 0.6 larger than it, and stands on the reference.
    let (h, out) = built("motor-mount", json!({"motor": "custom", "boss": 10}));
    assert_eq!(out["relief_mm"], json!(10.8));
    assert_eq!(h.args("solid.cylinder").len(), 3, "body, boss and shaft");
}

#[test]
fn every_motor_takes_the_mounts_that_suit_it() {
    // Round holes: how long a slot each face takes is every_face_keeps_a_seat_round_its_screws'.
    for m in motors::MOTORS.iter().map(|m| m.key).chain(["custom"]) {
        for style in ["plate", "bracket", "clamp"] {
            let params = json!({"motor": m, "style": style, "thickness": 4, "slot": 0});
            let mut h = Fake::default();
            match build(&mut h, "motor-mount", params.clone()) {
                Ok(out) => assert_eq!(h.print_faces.len(), 1, "{params}: {out}"),
                Err(Failure::Input(field, why)) => {
                    let motor = motors::motor(m);
                    let ok = matches!(field, "style") && (style != "clamp") == motor.is_some_and(|m| !m.bolts()) || style == "clamp" && motor.is_some_and(|m| m.kind == motors::Kind::Outrunner);
                    assert!(ok, "{params}: {field}: {why}");
                }
                Err(e) => panic!("{params}: {e:?}"),
            }
        }
    }
}

/// The closed loops a sketch of the part being built draws, as polygons, largest first: a plate's
/// outline, then the openings cut through it.
fn drawn_loops(h: &Fake, name: &str) -> Vec<Vec<omicore::outline::P>> {
    use omicore::outline::{area, loops};
    let outline = h.sketch(name).unwrap_or_else(|| panic!("no sketch {name} in {:?}", features(h)));
    let mut found = loops(&outline, 0.05);
    found.sort_by(|a, b| area(b).abs().total_cmp(&area(a).abs()));
    found
}

/// The wall between two of [`drawn_loops`]' openings ([`shapes::gap`]), or none when their boxes lie
/// a millimetre apart or more.
fn wall_between(a: &[omicore::outline::P], b: &[omicore::outline::P]) -> Option<f64> {
    let span = |l: &[omicore::outline::P], i: usize| l.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| (lo.min(p[i]), hi.max(p[i])));
    let apart = (0..2).map(|i| {
        let ((a0, a1), (b0, b1)) = (span(a, i), span(b, i));
        (b0 - a1).max(a0 - b1)
    });
    if apart.fold(f64::MIN, f64::max) >= 1.0 {
        return None;
    }
    Some(shapes::gap(&[omicore::outline::polygon(a)], &[omicore::outline::polygon(b)]))
}

/// Every face a motor bolts to, a plate's or a bracket's, keeps a wall of one printed line at least
/// round each screw's slot: between it and the boss relief, the other screws' slots and the grid's
/// holes, so each slot stays closed and narrower than its screw's head, which bears all round it. A
/// slot too long for that is refused, naming the longest that keeps it, which builds. On a plate
/// the 2845's screws on the slot's line ran into its relief at the default 4 mm, and the 22xx's,
/// the 28xx's, the 4274's and the 37D's. On a bracket, whose slots ran along its pair of screws,
/// every face did: the RS-540's left its M3 heads a 7 mm opening.
#[test]
fn every_face_keeps_a_seat_round_its_screws() {
    let web = omicore::settings::Printer::default().min_feature() - 0.02;
    let seated = |params: &Value, what: &str| -> Result<(), (&'static str, String)> {
        let mut h = Fake::default();
        let out = match build(&mut h, "motor-mount", params.clone()) {
            Ok(out) => out,
            Err(Failure::Input(field, why)) => return Err((field, why)),
            Err(e) => panic!("{params}: {e:?}"),
        };
        let loops = drawn_loops(&h, &format!("{} {what} profile", out["body"].as_str().unwrap()));
        for (i, a) in loops.iter().enumerate().skip(1) {
            for b in &loops[i + 1..] {
                if let Some(wall) = wall_between(a, b) {
                    assert!(wall >= web, "{params}: two openings in its {what} {wall:.3} mm apart");
                }
            }
        }
        Ok(())
    };
    for m in motors::MOTORS.iter().filter(|m| m.bolts()).map(|m| m.key).chain(["custom"]) {
        for (style, what) in [("plate", "plate"), ("bracket", "face")] {
            for slot in [0.0, 1.0, 4.0, 8.0] {
                let params = json!({"motor": m, "style": style, "slot": slot, "reference": false});
                match seated(&params, what) {
                    Ok(()) => {}
                    Err(("slot", why)) => {
                        // The longest it names builds, and a little longer is refused.
                        let longest: f64 = why.rsplit("; ").next().unwrap().trim_end_matches(" mm at most").parse().unwrap_or_else(|_| panic!("{params}: {why}"));
                        assert!(longest < slot, "{params}: {why}");
                        seated(&json!({"motor": m, "style": style, "slot": longest, "reference": false}), what).unwrap_or_else(|e| panic!("{params}: {longest} mm: {e:?}"));
                        assert_eq!(seated(&json!({"motor": m, "style": style, "slot": longest + 0.2, "reference": false}), what).map_err(|e| e.0), Err("slot"), "{params}: {why}");
                    }
                    Err(e) => panic!("{params}: {e:?}"),
                }
            }
        }
    }
    // A 2845's two holes 8 from its axis lie on the slot's line, 0.8 from its relief as round
    // holes: a 4 mm slot given is refused, naming the 0.3 it takes.
    let why = match build(&mut Fake::default(), "motor-mount", json!({"motor": "2845", "slot": 4})) {
        Err(Failure::Input("slot", why)) => why,
        other => panic!("{other:?}"),
    };
    assert!(why.ends_with("; 0.3 mm at most"), "{why}");
    assert_eq!(refused("motor-mount", json!({"motor": "2212", "slot": 4})), "slot");
    assert_eq!(refused("motor-mount", json!({"motor": "37d", "slot": 4})), "slot");
}

/// Every motor builds with the form's defaults, on a plate and on a bracket: the mesh slot left at
/// 0 is the longest that keeps each screw's seat, up to 4 mm, as the check that refuses a longer
/// one given works it out, and the reply gives it. A 4 mm default refused the 2845, the 22xx, the
/// 28xx, the 4274 and the 37D.
#[test]
fn every_motor_builds_with_the_defaults_on_a_plate_and_a_bracket() {
    // Every one builds first; then the slot each was cut with.
    let mut made = Vec::new();
    for m in motors::MOTORS.iter().filter(|m| m.bolts()).map(|m| m.key).chain(["custom"]) {
        for style in ["plate", "bracket"] {
            let params = json!({"motor": m, "style": style});
            let mut h = Fake::default();
            match build(&mut h, "motor-mount", params.clone()) {
                Ok(out) => made.push((params, h, out)),
                Err(e) => panic!("{params}: {e:?}"),
            }
        }
    }
    for (params, h, out) in made {
        assert_eq!(h.print_faces.len(), 1, "{params}");
        // The longest each face takes, as every_face_keeps_a_seat_round_its_screws finds it.
        let want = match (params["motor"].as_str().unwrap(), params["style"].as_str().unwrap()) {
            ("2845", _) => 0.3,
            ("2212", _) => 1.3,
            ("2830", _) => 1.8,
            ("4274", "bracket") => 1.2,
            ("4274", _) | ("37d", _) => 2.0,
            _ => 4.0,
        };
        assert_eq!(out["slot"]["mm"], json!(want), "{params}");
        assert_eq!(out["slot"]["longest_that_fits"], json!(true), "{params}");
        assert!((out["slot"]["pinions_covered"]["module 1"].as_f64().unwrap() - 2.0 * want).abs() < 1e-6, "{params}");
        // A slot given is the slot used.
        let mut given = params.clone();
        given["slot"] = json!(want / 2.0);
        let (_, out) = built("motor-mount", given.clone());
        assert_eq!((out["slot"]["mm"].as_f64().unwrap(), out["slot"]["longest_that_fits"].clone()), (want / 2.0, json!(false)), "{given}");
    }
}

#[test]
fn brackets_lay_their_holes_flat_and_clamps_wrap_the_body() {
    let (h, out) = built("motor-mount", json!({"style": "bracket", "slot": 3}));
    // The face plate stands across X: its holes and relief are teardrops slotted up the face, each
    // a half circle, straight sides and a teardrop's top (three arcs). The RS-540's pair of screws
    // lies along Y, beside its relief, so the slots rise across it.
    let face = sketch(&h, "face");
    assert_eq!(face["plane"]["plane"]["x_dir"], json!([0.0, 1.0, 0.0]));
    assert_eq!(curves(face, "arc"), 3 * 3);
    assert!(features(&h).iter().any(|f| f.ends_with("gusset +Y")));
    assert_eq!(out["axis_height_mm"], json!(4.0 + 1.0 + 17.9));
    assert!(out["mesh_direction"].as_str().unwrap().starts_with("+Z"));
    let rs540 = h.sketch("Motor bracket 540 face profile").unwrap();
    let arcs: Vec<(omicore::outline::P, f64)> = rs540.iter().filter_map(|p| if let omicore::outline::Piece::Arc { c, a, .. } = p { Some((*c, (a[0] - c[0]).hypot(a[1] - c[1]))) } else { None }).collect();
    for y in [-12.5, 12.5] {
        // Each screw's hole: its lower and upper centres 3 apart, straight up, on the axis.
        let at: Vec<f64> = arcs.iter().filter(|(c, r)| (c[0] - y).abs() < 1e-4 && (r - 1.8).abs() < 1e-4).map(|(c, _)| c[1]).collect();
        assert!(at.len() == 3 && at.iter().any(|&v| (v - 22.9).abs() < 1e-4) && at.iter().any(|&v| (v - 25.9).abs() < 1e-4), "{y}: {at:?}");
    }
    // The motor turned to lie along X, its face at the plate.
    let moved: Vec<f64> = h.args("occurrence.move")[0]["to_matrix"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    assert_eq!((moved[2], moved[6], moved[10]), (1.0, 0.0, 0.0), "its axis along X");
    let (h, out) = built("motor-mount", json!({"style": "clamp", "motor": "130"}));
    assert_eq!(curves(sketch(&h, "cradle"), "arc"), 1);
    assert_eq!(out["hardware"], json!(["1 × cable tie 4 mm wide round the motor and the base"]));
    // An N20's can goes in the cradle and its 12 × 10 gearbox past the block's end, turned so the
    // can's flats lie top and bottom under the lips: its gearbox stood 2.6 mm into the round cradle.
    for n20 in ["n20", "n20-clone"] {
        let (h, out) = built("motor-mount", json!({"style": "clamp", "motor": n20}));
        let block = h.sketch(&format!("{} cradle block profile", out["body"].as_str().unwrap())).unwrap();
        let half = omicore::outline::loops(&block, 0.05)[0].iter().map(|p| p[0]).fold(f64::MIN, f64::max);
        let moved: Vec<f64> = h.args("occurrence.move").last().unwrap()["to_matrix"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        // The motor's face, at its +X end: the gearbox from 9 behind it, the can from there to 25.6.
        let face = moved[3];
        assert!(face - 9.0 >= half + 0.5 - 1e-9 && face - 25.6 <= -half, "{n20}: the face at {face}, the block to {half}");
        // Its axis along X, its face's x (the gearbox's 12) along Y, its y (the 10) up.
        assert_eq!([moved[2], moved[6], moved[10]], [1.0, 0.0, 0.0], "{n20}");
        assert_eq!([moved[0], moved[4], moved[8]], [0.0, 1.0, 0.0], "{n20}");
        assert_eq!(out["cradle_mm"]["length"], json!(2.0 * half));
        assert!(out["notes"][0].as_str().unwrap().contains("gearbox past the clamp's +X end"), "{n20}");
    }
    let (_, out) = built("motor-mount", json!({"style": "clamp", "motor": "tt"}));
    assert_eq!(out["hardware"], json!(["2 × M3 × 30 screw through the gearbox, with 2 × M3 nut"]));
}

#[test]
fn a_servo_stands_on_posts_or_drops_through_a_bracket() {
    let (h, out) = built("servo-mount", json!({}));
    assert_eq!(out["components"], json!(["Servo mount standard", "Standard servo (reference)"]));
    // Four printed pins under the standard's four ear holes, on posts 26.5 high.
    assert_eq!(curves(sketch(&h, "pins"), "circle"), 4);
    assert_eq!(out["posts_mm"]["height"], json!(26.5));
    assert!(features(&h).iter().any(|f| f.ends_with("wire notch")));
    // Its own screws instead: pilot holes.
    let (h, out) = built("servo-mount", json!({"fixing": "screws", "servo": "micro"}));
    assert_eq!(curves(sketch(&h, "pilot holes"), "circle"), 2);
    assert_eq!(out["hardware"][0], json!("2 × the servo's own self-tapping screw (Ø2.2)"));
    let (h, out) = built("servo-mount", json!({"style": "bracket"}));
    assert!(features(&h).iter().any(|f| f.ends_with("leg holes")));
    assert_eq!(out["cut_out_mm"], json!([41.0, 21.0]));
}

#[test]
fn a_printed_horn_fits_the_spline_and_turns() {
    let (h, out) = built("servo-mount", json!({"horn": "printed"}));
    assert_eq!(out["components"], json!(["Servo mount standard", "Servo horn 25T", "Standard servo (reference)"]));
    // 25 teeth: a 50-point serration, opened by the hole compensation and the calibration.
    assert_eq!(curves(sketch(&h, "spline"), "line"), 50);
    assert_eq!(out["horn"]["bore_mm"], json!(6.3));
    assert_eq!(out["horn"]["holes_at_mm"], json!([15.0, 12.0, 9.0]));
    // The horn turns, and the servo shown is held on the mount.
    let joints: Vec<Value> = h.args("joint.as_built").iter().map(|j| j["type"].clone()).collect();
    assert_eq!(joints, [json!("revolute"), json!("rigid")]);
    // A micro's usual spline is its own.
    let (_, out) = built("servo-mount", json!({"horn": "printed", "servo": "micro"}));
    assert_eq!(out["horn"]["spline"], json!("21T Ø5.0"));
    let (_, out) = built("servo-mount", json!({"horn": "adaptor"}));
    assert!(out["horn_plate"]["grid_holes"].as_u64().unwrap() >= 2);
}

/// The placement of the component whose name starts with `stem`, or ends with it: a reference
/// body's "(reference)".
fn placed(h: &Fake, stem: &str) -> u64 {
    h.comps.iter().find(|c| c.name.starts_with(stem) || c.name.ends_with(stem)).unwrap_or_else(|| panic!("no component {stem}")).placed[0].0
}

#[test]
fn a_lid_slides_on_its_holder_a_horn_turns_on_its_mount_and_a_reference_is_held_on_it_so_they_go_where_it_is_moved() {
    const REF: &str = "(reference)";
    for (entry, params, holder, carried) in [
        ("battery", json!({"cover": "lid"}), "Battery holder", vec![("Battery lid", "slider")]),
        ("battery", json!({"cell": "9v", "cover": "lid"}), "Battery holder", vec![("Battery lid", "slider")]),
        ("tray", json!({"style": "box"}), "Battery box", vec![("Battery lid", "slider")]),
        ("tray", json!({"pack": "esc", "style": "box", "straps": 0}), "Electronics box", vec![("Electronics lid", "slider")]),
        ("servo-mount", json!({"horn": "printed"}), "Servo mount", vec![("Servo horn", "revolute"), (REF, "rigid")]),
        ("servo-mount", json!({"horn": "printed", "servo": "micro", "style": "bracket"}), "Servo bracket", vec![("Servo horn", "revolute"), (REF, "rigid")]),
        // The plate on a bought horn turns as the horn under it does.
        ("servo-mount", json!({"horn": "adaptor"}), "Servo mount", vec![("Servo horn plate", "revolute"), (REF, "rigid")]),
        ("servo-mount", json!({"horn": "adaptor", "reference": false}), "Servo mount", vec![("Servo horn plate", "revolute")]),
        ("servo-mount", json!({}), "Servo mount", vec![(REF, "rigid")]),
        // The motor shown is held on its plate, bracket, clamp or cradle.
        ("motor-mount", json!({}), "Motor plate", vec![(REF, "rigid")]),
        ("motor-mount", json!({"style": "bracket"}), "Motor bracket", vec![(REF, "rigid")]),
        ("motor-mount", json!({"motor": "n20", "style": "clamp"}), "Motor clamp", vec![(REF, "rigid")]),
        ("motor-mount", json!({"motor": "tt", "style": "clamp"}), "Motor cradle", vec![(REF, "rigid")]),
        ("motor-mount", json!({"style": "bracket", "reference": false}), "Motor bracket", vec![]),
    ] {
        let (h, out) = built(entry, params.clone());
        // A joint for each part carried, holding it to the part that carries it, not to the design:
        // SolidCraft moves a chain of joints joined to nothing fixed as one. The lid's or the horn's
        // comes first.
        assert_eq!(h.joints.len(), carried.len(), "{entry} {params}");
        for (k, (part, kind)) in carried.iter().enumerate() {
            let joint = &h.joints[k];
            assert_eq!((joint.a, joint.b, joint.kind.as_str()), (placed(&h, holder), placed(&h, part), *kind), "{entry} {params}");
            // It moves as it did: a slider along the lid's X through its origin, the horn about its
            // own Z; a rigid joint holds the part where it is built.
            let at = &h.args("joint.as_built")[k]["at"];
            if *kind == "slider" {
                assert_eq!(at["z"], json!([1.0, 0.0, 0.0]), "{entry} {params}");
                assert_eq!(at["occurrence"], json!(joint.b), "{entry} {params}");
            } else {
                assert!(at.is_null(), "{entry} {params}: {at}");
            }
        }
        let names: Vec<&str> = h.joints.iter().map(|j| j.name.as_str()).collect();
        if names.is_empty() {
            assert!(out.get("joints").is_none(), "{entry} {params}");
        } else {
            assert_eq!(out["joints"], json!(names), "{entry} {params}");
        }
    }
    // An edit makes the joints again on the part that carries them: a horn and the servo on their
    // mount, built again in their components for a micro servo; a box's lid on the longer box; the
    // motor on a bracket instead of a plate.
    for (entry, first, change, holder, carried) in [
        ("servo-mount", json!({"horn": "printed"}), json!({"servo": "micro", "op": "1"}), "Servo mount", vec!["Servo horn", REF]),
        ("tray", json!({"style": "box"}), json!({"pack": "2s-shorty", "op": "1"}), "Battery box", vec!["Battery lid"]),
        ("motor-mount", json!({}), json!({"style": "bracket", "op": "1"}), "Motor plate", vec![REF]),
    ] {
        let mut h = Fake::default();
        edit(&mut h, entry, first);
        let holder_at = placed(&h, holder);
        let carried_at: Vec<u64> = carried.iter().map(|c| placed(&h, c)).collect();
        edit(&mut h, entry, change.clone());
        let joints: Vec<(u64, u64)> = h.joints.iter().map(|j| (j.a, j.b)).collect();
        assert_eq!(joints, carried_at.iter().map(|&c| (holder_at, c)).collect::<Vec<_>>(), "{entry} {change}");
    }
}

#[test]
fn a_tray_holds_its_pack_with_straps_and_a_box_has_a_lid() {
    let (h, out) = built("tray", json!({}));
    assert_eq!(out["components"], json!(["Battery tray 2S"]));
    // 139 × 47 and the printer's loose fit, 0.55.
    assert_eq!(out["inside_mm"], json!([139.55, 47.55, 8.0]));
    assert_eq!(curves(sketch(&h, "strap flanges"), "line"), 4 + 2 * 2 * 4);
    assert!(out["notes"].as_array().unwrap().iter().any(|n| n.as_str().unwrap().contains("3.80 V")));
    // A small pack takes the straps that fit along it.
    let (_, out) = built("tray", json!({"pack": "esc"}));
    assert_eq!(out["notes"], json!(["1 of the 2 straps asked for fit along the pack"]));
    let (h, out) = built("tray", json!({"pack": "receiver", "style": "box", "straps": 0}));
    assert_eq!(out["components"], json!(["Electronics box receiver", "Electronics lid receiver"]));
    assert!(out.get("notes").is_none(), "no LiPo notes for a receiver");
    assert_eq!(h.args("joint.as_built").len(), 1);
}

#[test]
fn inputs_are_refused_before_anything_is_built() {
    for (entry, params, field) in [
        // A printed spring is for alkaline and NiMH cells.
        ("battery", json!({"cell": "18650-flat"}), "contact"),
        // The spring must cover the spread: 18650s from flat to protected need 6.8.
        ("battery", json!({"cell": "18650-any", "contact": "spring", "spring_free": 7, "spring_solid": 2}), "spring_free"),
        ("battery", json!({"cell": "aaa", "flex_travel": 1.5}), "flex_travel"),
        ("battery", json!({"cell": "d"}), "contact"),
        ("battery", json!({"contact": "leaf", "leaf_free": 2, "leaf_travel": 3}), "leaf_travel"),
        ("battery", json!({"contact": "spring", "spring_free": 5, "spring_solid": 5}), "spring_solid"),
        ("battery", json!({"contact": "spring", "spring_od": 16}), "spring_od"),
        ("battery", json!({"lips": 50}), "lips"),
        ("battery", json!({"plate_width": 30}), "plate_width"),
        ("battery", json!({"plate_width": 2}), "plate_width"),
        // A plate 12 wide fits a single AAA's end walls but not its printed spring's pusher, 10.45
        // wide: its slot was narrowed to the pusher, leaving the plate no slot it fitted.
        ("battery", json!({"cell": "aaa", "series": 1, "plate_width": 12}), "plate_width"),
        ("battery", json!({"plate_height": 20}), "plate_height"),
        ("battery", json!({"cell": "custom", "cell_length": 40, "cell_length_min": 41}), "cell_length_min"),
        ("battery", json!({"wall": 0.8}), "wall"),
        ("battery", json!({"cover": "lid", "wall": 1.2}), "cover"),
        // A 50 mm strap round a single 16340's holder, 44 mm long.
        ("battery", json!({"cell": "16340", "series": 1, "contact": "spring", "cover": "strap", "strap_width": 50}), "strap_width"),
        ("battery", json!({"series": 9}), "series"),
        ("battery", json!({"cell": "cr2032", "leaf_free": 1, "leaf_travel": 1.5}), "leaf_travel"),
        // The screws stay within the motor's drawing.
        ("motor-mount", json!({"screw_length": 10}), "screw_length"),
        ("motor-mount", json!({"motor": "37d", "screw_length": 8}), "screw_length"),
        // No depth in the drawing: 1.5 × d at most, 4.5 for M3, not the 12 an M3 × 16 would reach.
        ("motor-mount", json!({"motor": "2212", "thickness": 4, "screw_length": 16}), "screw_length"),
        ("motor-mount", json!({"motor": "130"}), "style"),
        ("motor-mount", json!({"motor": "tt", "style": "bracket"}), "style"),
        ("motor-mount", json!({"motor": "2212", "style": "clamp"}), "style"),
        // A 4274's cross on a bracket: the relief's top, cut flat within the bridge, sits closer to
        // the screw above it than a plate's round relief does.
        ("motor-mount", json!({"motor": "4274", "style": "bracket", "slot": 2}), "slot"),
        ("motor-mount", json!({"style": "clamp", "lips": 50}), "lips"),
        ("motor-mount", json!({"motor": "custom", "hole_spacing": 10, "boss": 12}), "boss"),
        ("servo-mount", json!({"horn": "printed", "arm": 4}), "arm"),
        ("servo-mount", json!({"servo": "giant"}), "servo"),
        ("tray", json!({"rail_height": 30}), "rail_height"),
        ("tray", json!({"pack": "esc", "strap_width": 40}), "strap_width"),
        ("tray", json!({"pack": "custom", "pack_length": 20, "pack_width": 15, "pack_height": 10, "lead_notch": "side", "straps": 0}), "lead_notch"),
        // The 16 mm end notch took the whole end wall of a tray for a pack 12 wide, and its corners.
        ("tray", json!({"pack": "custom", "pack_length": 60, "pack_width": 12, "pack_height": 10, "straps": 0}), "lead_notch"),
        ("tray", json!({"pack": "custom", "pack_length": 60, "pack_width": 19, "pack_height": 10, "straps": 0, "style": "box"}), "lead_notch"),
        ("tray", json!({"style": "box", "wall": 1.2}), "style"),
    ] {
        assert_eq!(refused(entry, params.clone()), field, "{entry} {params}");
    }
}

/// How deep in the flat face it prints on the print face of `body` was marked, from the sketches
/// the fake recorded (`<body> <what> profile`): inside the `footprints` that make the body on the
/// bed, less the chamfer cut round its bed edge, and outside every hole of `cuts`, cut up through
/// the bed. The deepest footprint stands for their union: the union's edge is no nearer.
fn depth_on_bed(h: &Fake, body: &str, footprints: &[&str], cuts: &[&str]) -> f64 {
    use omicore::outline::clearance;
    let (_, _, point) = h.print_faces.iter().find(|(b, _, _)| b == body).unwrap_or_else(|| panic!("{body} has no print face"));
    let at = [point[0].as_f64().unwrap(), point[1].as_f64().unwrap()];
    assert_eq!(point[2], json!(0.0), "{body}: on the bed");
    let drawn = |what: &str| h.sketch(&format!("{body} {what} profile"));
    let chamfer = h.args("solid.chamfer").into_iter().find(|a| a["body"] == json!(body)).map_or(0.0, |a| a["distance"].as_f64().unwrap());
    let inside = footprints.iter().filter_map(|f| drawn(f)).map(|f| clearance(&f, at)).fold(f64::MIN, f64::max) - chamfer;
    let outside = cuts.iter().filter_map(|c| drawn(c)).map(|c| -clearance(&c, at)).fold(f64::MAX, f64::min);
    inside.min(outside)
}

/// Every printed part's print face is marked well inside the flat face it prints on: clear of the
/// bed chamfer, whatever the elephant's foot makes it (0.3 to 0.6 mm), and of every hole through
/// the bed. `wall / 2` in from the edge was on the chamfer with walls of 0.84 to 1.2 mm, and
/// midway between a horn plate's screw and the grid's next hole was in that hole.
#[test]
fn every_print_face_lies_deep_in_its_flat_face() {
    let margin = omicore::kit::PRINT_FACE_MARGIN - 1e-6;
    for ef in [0.0, 0.2, 0.25, 0.3, 1.0] {
        let check = |entry: &str, params: Value, footprints: &[&str], cuts: &[&str]| {
            let mut h = design(&[("print_elephant_foot", json!(ef))]);
            let out = build(&mut h, entry, params.clone()).unwrap_or_else(|e| panic!("{entry} {params}: {e:?}"));
            let body = out["body"].as_str().unwrap();
            let depth = depth_on_bed(&h, body, footprints, cuts);
            assert!(depth >= margin, "elephant's foot {ef}: {entry} {params}: {body}'s print face is {depth:.3} mm inside its flat face");
        };
        for grid in ["omi", "toy", "none"] {
            for wall in [0.84, 1.2, 2.0] {
                check("tray", json!({"wall": wall, "grid": grid}), &["body", "strap flanges"], &["grid holes"]);
                check("tray", json!({"wall": wall, "grid": grid, "straps": 0, "pack": "esc"}), &["body", "strap flanges"], &["grid holes"]);
                check("battery", json!({"cell": "9v", "wall": wall, "grid": grid}), &["body", "base"], &[]);
                check("battery", json!({"cell": "cr2032", "wall": wall, "grid": grid}), &["body", "base"], &["push holes"]);
                check("battery", json!({"cell": "cr2032", "wall": wall, "grid": grid, "parallel": 3}), &["body", "base"], &["push holes"]);
            }
            for params in [json!({}), json!({"series": 3}), json!({"wall": 0.84, "contact": "spring", "wire_exit": "bottom"}), json!({"series": 1, "cover": "strap"})] {
                let mut params = params;
                params["grid"] = json!(grid);
                check("battery", params, &["body", "base"], &["spring cavities", "wire exits"]);
            }
            for radius in [7.5, 10.5, 11.0, 11.2, 13.5] {
                let mut h = design(&[("print_elephant_foot", json!(ef))]);
                build(&mut h, "servo-mount", json!({"horn": "adaptor", "horn_radius": radius, "grid": grid})).unwrap();
                let depth = depth_on_bed(&h, "Servo horn plate", &["bar"], &[]);
                assert!(depth >= margin, "elephant's foot {ef}: a horn plate for holes {radius} from the axis on the {grid} grid: {depth:.3}");
            }
            for (style, base) in [("posts", "base"), ("bracket", "plate")] {
                for servo in ["micro", "standard"] {
                    check("servo-mount", json!({"style": style, "servo": servo, "grid": grid, "fixing": "screws"}), &[base], &[]);
                }
            }
            for (motor, style, base) in [("540", "plate", "plate"), ("540", "bracket", "base"), ("280", "clamp", "base"), ("tt", "clamp", "base"), ("n20", "plate", "plate")] {
                check("motor-mount", json!({"motor": motor, "style": style, "grid": grid, "reference": false}), &[base, "cradle block", "walls"], &[]);
            }
        }
    }
}

#[test]
fn a_preview_leaves_out_the_chamfers_and_the_print_faces() {
    for entry in entries::all() {
        let mut h = Fake { preview: true, ..Fake::default() };
        build(&mut h, entry.name, json!({})).unwrap();
        assert!(h.args("solid.chamfer").is_empty() && h.print_faces.is_empty(), "{}", entry.name);
    }
}

/// SolidCraft 0.51.2 fails a chamfer picked in a component placed away from the origin, so the
/// parts go into the design itself, and the component that was active is active again.
#[test]
fn the_parts_go_into_the_design_and_the_active_component_stays_active() {
    for entry in entries::all() {
        let mut h = Fake::default();
        let chassis = h.run("component.create", json!({"name": "Chassis", "parent": 0, "grounded": false})).unwrap()["component"].as_u64().unwrap();
        build(&mut h, entry.name, json!({})).unwrap();
        let made = h.args("component.create");
        assert!(made.len() > 1 && made[1..].iter().all(|a| a["parent"] == json!(0)), "{}: {made:?}", entry.name);
        let activated = h.args("component.activate");
        assert_eq!(activated.first().copied(), Some(&json!({"component": "root"})), "{}", entry.name);
        assert_eq!(activated.last().copied(), Some(&json!({"component": chassis})), "{}", entry.name);
        assert_eq!(h.active, chassis, "{}", entry.name);
    }
}

// ---- Edit part --------------------------------------------------------------------------------

/// Runs `entry` as the plugin does: through Edit, which records the run, or, given `op`, edits
/// the parts of that record.
fn edit(h: &mut Fake, entry: &str, params: Value) -> Value {
    EDIT.execute(h, entry, &params).unwrap_or_else(|e| panic!("{entry} {params}: {e:?}"))
}

/// Where placement `occurrence` is, as a placement.
fn place(h: &Fake, occurrence: u64) -> crate::model::Place {
    let m = h.placement(occurrence).unwrap_or_else(|| crate::model::Place::HOME.matrix());
    let column = |c: usize| [m[c], m[4 + c], m[8 + c]];
    crate::model::Place { x: column(0), y: column(1), z: column(2), at: column(3) }
}

fn close(a: [f64; 3], b: [f64; 3]) {
    assert!((0..3).all(|i| (a[i] - b[i]).abs() < 1e-6), "{a:?} is not {b:?}");
}

#[test]
fn every_entry_is_editable_and_edit_part_opens_the_form_that_made_a_part() {
    assert_eq!(EDITABLE.to_vec(), entries::all().iter().map(|e| e.name).collect::<Vec<_>>());
    let mut h = Fake::default();
    let out = edit(&mut h, "servo-mount", json!({"servo": "micro", "horn": "printed"}));
    assert_eq!(out["record"], json!("1"));
    let horn = h.bodies().into_iter().map(|(b, _)| b).find(|b| b.contains("horn")).unwrap();
    let opened = edit(&mut h, "edit", json!({"part": [{"type": "body", "name": horn}]}));
    assert_eq!((opened["entry"].clone(), opened["record"].clone()), (json!("servo-mount"), json!("1")));
    assert_eq!(h.forms[0], ("servo-mount".to_string(), json!({"servo": "micro", "horn": "printed", "op": "1"})));
}

/// A motor clamp recorded before its lips were left to it (format 5) by a script that left them out
/// had 20° lips: an edit keeps them, and says how to have the steepest its walls take. A clamp of
/// this version that leaves them out takes the steepest up to 20° whose walls take the snap and the
/// knock, 17° in PLA round a 280; and another mount of format 5 is read as it was.
#[test]
fn an_older_clamp_record_without_lips_keeps_its_20_degree_lips() {
    let mut h = design(&[("print_material", json!("PLA"))]);
    edit(&mut h, "motor-mount", json!({"motor": "280", "style": "clamp"}));
    h.storage["records"]["1"]["v"] = json!(5);
    let out = edit(&mut h, "motor-mount", json!({"motor": "280", "style": "clamp", "grid": "toy", "op": "1"}));
    assert_eq!(out["cradle_mm"]["lips_deg"], json!(20.0), "{out}");
    assert!(out["warnings"].to_string().contains("the clamp keeps its 20° lips, the default when it was made"), "{}", out["warnings"]);
    // Edited again, its record is this version's, and keeps the lips it was spelled out as.
    let out = edit(&mut h, "motor-mount", json!({"grid": "omi", "op": "1"}));
    assert_eq!(out["cradle_mm"]["lips_deg"], json!(20.0));
    assert!(!out["warnings"].to_string().contains("keeps its 20° lips"), "{}", out["warnings"]);
    // A clamp of this version with no lips given takes the steepest its walls take.
    let mut h = design(&[("print_material", json!("PLA"))]);
    let out = edit(&mut h, "motor-mount", json!({"motor": "280", "style": "clamp"}));
    assert_eq!((out["cradle_mm"]["lips_deg"].clone(), out["cradle_mm"]["walls"].clone()), (json!(17.0), json!(2.0)));
    // A plate, a clamp whose lips were given, and a TT's cradle, which has no lips, recorded at
    // format 5: as they were, no word, and no lips written into the TT's record.
    for params in [json!({}), json!({"motor": "280", "style": "clamp", "lips": 15}), json!({"motor": "tt", "style": "clamp"})] {
        let mut h = design(&[("print_material", json!("PLA"))]);
        let made = edit(&mut h, "motor-mount", params.clone());
        h.storage["records"]["1"]["v"] = json!(5);
        let mut changed = params.clone();
        changed["op"] = json!("1");
        let out = edit(&mut h, "motor-mount", changed);
        assert_eq!(out["cradle_mm"], made["cradle_mm"], "{params}");
        assert!(!out["warnings"].to_string().contains("keeps its 20° lips"), "{params}: {}", out["warnings"]);
        assert_eq!(out["size_mm"], made["size_mm"], "{params}");
    }
    let mut map = json!({"motor": "tt", "style": "clamp"}).as_object().unwrap().clone();
    assert_eq!(crate::older("motor-mount", 5, &mut map, &crate::entries::motor::entry()), None);
    assert!(!map.contains_key("lips"));
}


#[test]
fn a_battery_holder_moved_and_opened_is_changed_where_it_is_its_lid_still_sliding() {
    use crate::model::Place;
    let mut h = Fake::default();
    // Made while the user's chassis is active: the holder goes into the design.
    let chassis = h.run("component.create", json!({"name": "Chassis", "parent": 0, "grounded": false})).unwrap()["component"].as_u64().unwrap();
    edit(&mut h, "battery", json!({"cover": "lid"}));
    let holder = h.comps.iter().find(|c| c.name.starts_with("Battery holder")).unwrap().clone();
    let lid = h.comps.iter().find(|c| c.name.starts_with("Battery lid")).unwrap().clone();
    let (holder_at, lid_at) = (holder.placed[0].0, lid.placed[0].0);
    let built = place(&h, lid_at);
    // The user turns the holder over on the car's floor and slides its lid half open.
    let user = Place::about_z(std::f64::consts::FRAC_PI_2).then(&Place::shift([40.0, -20.0, 5.0]));
    h.put(holder_at, user.matrix());
    h.put(lid_at, built.then(&user).matrix());
    h.joints[0].value = 12.0;
    h.forget_calls();
    let out = edit(&mut h, "battery", json!({"series": 3, "op": "1"}));
    assert_eq!(out["record"], json!("1"));
    // The same components, renamed for three cells; still in the design, the chassis active again.
    assert!(h.args("component.create").is_empty());
    assert!(h.comps.iter().any(|c| c.id == holder.id && c.name.contains("3")) && h.comps.iter().any(|c| c.id == lid.id));
    assert!(h.comps.iter().filter(|c| c.id != chassis).all(|c| c.parent == 0));
    assert_eq!(h.active, chassis);
    // Its chamfers changed with the holder back at its origin, then it went back where it was.
    assert_eq!(h.args("occurrence.move")[0], &json!({"occurrence": holder_at, "to_matrix": Place::HOME.matrix()}));
    close(place(&h, holder_at).at, user.at);
    close(place(&h, holder_at).z, user.z);
    // The lid on its slider again, as far open as it was, in the grooves of the longer holder:
    // on the holder, so the lid still goes wherever the holder is moved.
    assert_eq!(h.joints.len(), 1);
    assert_eq!(h.joints[0].value, 12.0);
    assert_eq!((h.joints[0].a, h.joints[0].b), (holder_at, lid_at));
    let slider = h.args("joint.as_built")[0];
    assert_eq!(slider["type"], json!("slider"));
    // Along the holder's X, which the user's quarter turn laid along the design's Y, through the
    // lid where it is now.
    let axis: Vec<f64> = slider["at"]["z"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    close([axis[0], axis[1], axis[2]], user.direction([1.0, 0.0, 0.0]));
    let point: Vec<f64> = slider["at"]["point"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    close([point[0], point[1], point[2]], place(&h, lid_at).at);
    let mut fresh = Fake::default();
    build(&mut fresh, "battery", json!({"cover": "lid", "series": 3})).unwrap();
    let in_grooves = place(&fresh, fresh.comps.iter().find(|c| c.name.starts_with("Battery lid")).unwrap().placed[0].0);
    close(place(&h, lid_at).at, in_grooves.then(&user).at);
    // Both laid on their print faces again.
    assert_eq!(out["print_faces"].as_array().unwrap().len(), 2);
}

#[test]
fn mounts_and_trays_change_in_place_or_are_built_again_in_their_components() {
    for (entry, first, change) in [
        ("motor-mount", json!({"motor": "540"}), json!({"motor": "380"})),
        ("motor-mount", json!({"motor": "540"}), json!({"style": "bracket"})),
        ("servo-mount", json!({"horn": "printed"}), json!({"servo": "micro"})),
        ("tray", json!({}), json!({"rail_height": 12})),
        ("tray", json!({}), json!({"style": "box"})),
        ("battery", json!({}), json!({"cell": "aaa", "parallel": 2})),
    ] {
        let mut h = Fake::default();
        edit(&mut h, entry, first.clone());
        let before: Vec<u64> = h.comps.iter().map(|c| c.id).collect();
        let joints = h.joints.len();
        let mut changed = change.clone();
        changed["op"] = json!("1");
        let out = edit(&mut h, entry, changed);
        assert!(out["edited"] == json!("in place") || out["edited"] == json!("rebuilt"), "{entry} {change}: {out}");
        // The first part keeps its component; joints are made again for the parts that move.
        assert_eq!(h.comps[0].id, before[0], "{entry} {change}");
        let mut fresh = Fake::default();
        let mut whole = first.clone();
        merge(&mut whole, &change);
        let made = build(&mut fresh, entry, whole.clone()).unwrap();
        assert_eq!(h.comps.len(), fresh.comps.len(), "{entry} {whole}: as many parts as a new run makes");
        assert_eq!(h.joints.len(), fresh.joints.len(), "{entry} {whole}: joints, {joints} before");
        assert_eq!(out["components"], made["components"], "{entry} {whole}");
        assert_eq!(h.bodies().len(), fresh.bodies().len(), "{entry} {whole}");
    }
}

#[test]
fn a_scripts_edit_changes_a_custom_cells_size_alone_and_an_aa_holder_refuses_one() {
    let mut h = Fake::default();
    edit(&mut h, "battery", json!({"cell": "custom", "cell_diameter": 14.5, "cell_length": 50}));
    // The diameter alone: SolidCraft hands it on, the record says the cell is custom.
    let script = json!({"cell_diameter": 16, "op": "1"});
    assert_eq!(omicore::fake::passed(&plugin_json(), "battery", &script), script);
    edit(&mut h, "battery", script);
    assert_eq!(h.storage["records"]["1"]["params"]["cell_diameter"], json!(16));
    // An AA holder reads no cell size: refused before anything changes, with the field to give.
    edit(&mut h, "battery", json!({}));
    match EDIT.execute(&mut h, "battery", &json!({"cell_diameter": 16, "op": "2"})) {
        Err(omicore::Failure::Input("cell_diameter", why)) => assert!(why.contains("when cell is custom, and its cell is aa. Give cell with it"), "{why}"),
        other => panic!("{other:?}"),
    }
}

/// `into` with the keys of `from` laid over it.
fn merge(into: &mut Value, from: &Value) {
    for (k, v) in from.as_object().unwrap() {
        into[k] = v.clone();
    }
}

// ---- Layer lines ------------------------------------------------------------------------------

/// The weak loads OmiPower keeps, each a body's exact name, the exact words of its load (its line
/// up to the first ": "), the materials it is weak in, the inputs of the runs it is weak in as the
/// sweep's labels spell them (none: any run), and why, with the issue that schedules its fix. A
/// load accepted for lips asked steeper than the default is keyed on them, so the same holder at
/// the default lips turning weak fails the sweep.
type Accepted = (&'static str, &'static str, &'static [&'static str], &'static [&'static str], &'static str);

/// [`Accepted`] loads.
const ACCEPTED_WEAK: &[Accepted] = &[
    ("Servo mount standard", "the printed pins, the ears pushing on them", &["PETG", "PLA", "ABS", "ASA", "PA", "PC"], &[], "printed pins only locate the ears (the form says so): at stall, with the horn 10 mm out, they bend off across their layers; the reply says so and names the servo's screws, the other fixing, which cut their thread in pilots standing along the layers; #85: a steel pin through each ear"),
    ("Servo mount micro", "the printed pins, the ears pushing on them", &["PETG", "PLA", "ABS", "ASA", "PA", "PA-CF", "PC"], &[], "as the standard servo's ear mount's (#85)"),
    ("Servo bracket standard", "the printed pins, the ears pushing on them", &["PETG", "PLA", "ABS", "ASA", "PA", "PC"], &[], "as the standard servo's ear mount's (#85)"),
    ("Servo bracket micro", "the printed pins, the ears pushing on them", &["PETG", "PLA", "ABS", "ASA", "PA", "PA-CF", "PC"], &[], "as the standard servo's ear mount's (#85)"),
    ("Motor clamp 130", "the walls' lips, flexed out as the motor snaps in", &["PETG", "PLA", "ABS", "ASA", "PA", "PA-CF", "PC"], &["\"lips\":20", "\"lips\":23", "\"lips\":24", "\"lips\":25", "\"lips\":26", "\"lips\":28", "\"lips\":30", "\"lips\":45"], "lips asked steeper than its walls take: PETG from 23°; PLA from 20°; ABS from 20°; ASA from 20°; PA from 45°; PA-CF from 24°; PC from 20°. The reply names the steepest they take; left to it, the clamp takes the steepest up to 20° whose walls, 1.6 mm or more, take the snap and the knock, and none is weak. Even walls two lines thick strain more than the material takes at these (#85)"),
    ("Motor clamp 180", "the walls' lips, flexed out as the motor snaps in", &["PETG", "PLA", "ABS", "ASA", "PA", "PA-CF", "PC"], &["\"lips\":20", "\"lips\":23", "\"lips\":24", "\"lips\":25", "\"lips\":26", "\"lips\":28", "\"lips\":30", "\"lips\":45"], "as the 130's clamp's: PETG from 23°; PLA from 20°; ABS from 20°; ASA from 20°; PA from 45°; PA-CF from 24°; PC from 20° (#85)"),
    ("Motor clamp 25D", "the walls' lips, flexed out as the motor snaps in", &["PETG", "PLA", "ABS", "ASA", "PA", "PA-CF", "PC"], &["\"lips\":20", "\"lips\":23", "\"lips\":24", "\"lips\":25", "\"lips\":26", "\"lips\":28", "\"lips\":30", "\"lips\":45"], "as the 130's clamp's: PETG from 24°; PLA from 20°; ABS from 20°; ASA from 20°; PA from 45°; PA-CF from 25°; PC from 20° (#85)"),
    ("Motor clamp 280", "the walls' lips, flexed out as the motor snaps in", &["PETG", "PLA", "ABS", "ASA", "PA", "PA-CF", "PC"], &["\"lips\":20", "\"lips\":23", "\"lips\":24", "\"lips\":25", "\"lips\":26", "\"lips\":28", "\"lips\":30", "\"lips\":45"], "as the 130's clamp's: PETG from 24°; PLA from 20°; ABS from 20°; ASA from 20°; PA from 45°; PA-CF from 24°; PC from 20° (#85)"),
    ("Motor clamp 37D", "the walls' lips, flexed out as the motor snaps in", &["PETG", "PLA", "ABS", "ASA", "PA", "PA-CF", "PC"], &["\"lips\":20", "\"lips\":23", "\"lips\":24", "\"lips\":25", "\"lips\":26", "\"lips\":28", "\"lips\":30", "\"lips\":45"], "as the 130's clamp's: PETG from 25°; PLA from 23°; ABS from 20°; ASA from 20°; PA from 45°; PA-CF from 26°; PC from 20° (#85)"),
    ("Motor clamp 380", "the walls' lips, flexed out as the motor snaps in", &["PETG", "PLA", "ABS", "ASA", "PA", "PA-CF", "PC"], &["\"lips\":20", "\"lips\":23", "\"lips\":24", "\"lips\":25", "\"lips\":26", "\"lips\":28", "\"lips\":30", "\"lips\":45"], "as the 130's clamp's: PETG from 24°; PLA from 20°; ABS from 20°; ASA from 20°; PA from 45°; PA-CF from 25°; PC from 20° (#85)"),
    ("Motor clamp 445", "the walls' lips, flexed out as the motor snaps in", &["PETG", "PLA", "ABS", "ASA", "PA", "PA-CF", "PC"], &["\"lips\":20", "\"lips\":23", "\"lips\":24", "\"lips\":25", "\"lips\":26", "\"lips\":28", "\"lips\":30", "\"lips\":45"], "as the 130's clamp's: PETG from 25°; PLA from 23°; ABS from 20°; ASA from 20°; PA from 45°; PA-CF from 26°; PC from 20° (#85)"),
    ("Motor clamp 540", "the walls' lips, flexed out as the motor snaps in", &["PETG", "PLA", "ABS", "ASA", "PA", "PA-CF", "PC"], &["\"lips\":20", "\"lips\":23", "\"lips\":24", "\"lips\":25", "\"lips\":26", "\"lips\":28", "\"lips\":30", "\"lips\":45"], "as the 130's clamp's: PETG from 25°; PLA from 23°; ABS from 20°; ASA from 20°; PA from 45°; PA-CF from 26°; PC from 20° (#85)"),
    ("Motor clamp 550", "the walls' lips, flexed out as the motor snaps in", &["PETG", "PLA", "ABS", "ASA", "PA", "PA-CF", "PC"], &["\"lips\":20", "\"lips\":23", "\"lips\":24", "\"lips\":25", "\"lips\":26", "\"lips\":28", "\"lips\":30", "\"lips\":45"], "as the 130's clamp's: PETG from 24°; PLA from 23°; ABS from 20°; ASA from 20°; PA from 45°; PA-CF from 28°; PC from 20° (#85)"),
    ("Motor clamp 775", "the walls' lips, flexed out as the motor snaps in", &["PETG", "PLA", "ABS", "ASA", "PA", "PA-CF", "PC"], &["\"lips\":15", "\"lips\":20", "\"lips\":23", "\"lips\":24", "\"lips\":25", "\"lips\":26", "\"lips\":28", "\"lips\":30", "\"lips\":45"], "as the 130's clamp's: PETG from 23°; PLA from 20°; ABS from 15°; ASA from 15°; PA from 45°; PA-CF from 28°; PC from 20° (#85)"),
    ("Motor clamp Brushless 2845", "the walls' lips, flexed out as the motor snaps in", &["PETG", "PLA", "ABS", "ASA", "PA", "PA-CF", "PC"], &["\"lips\":20", "\"lips\":23", "\"lips\":24", "\"lips\":25", "\"lips\":26", "\"lips\":28", "\"lips\":30", "\"lips\":45"], "as the 130's clamp's: PETG from 24°; PLA from 23°; ABS from 20°; ASA from 20°; PA from 45°; PA-CF from 25°; PC from 20° (#85)"),
    ("Motor clamp Brushless 42 mm", "the walls' lips, flexed out as the motor snaps in", &["PETG", "PLA", "ABS", "ASA", "PA", "PA-CF", "PC"], &["\"lips\":20", "\"lips\":23", "\"lips\":24", "\"lips\":25", "\"lips\":26", "\"lips\":28", "\"lips\":30", "\"lips\":45"], "as the 130's clamp's: PETG from 23°; PLA from 20°; ABS from 20°; ASA from 20°; PA from 45°; PA-CF from 28°; PC from 20° (#85)"),
    ("Motor clamp Brushless 540", "the walls' lips, flexed out as the motor snaps in", &["PETG", "PLA", "ABS", "ASA", "PA", "PA-CF", "PC"], &["\"lips\":20", "\"lips\":23", "\"lips\":24", "\"lips\":25", "\"lips\":26", "\"lips\":28", "\"lips\":30", "\"lips\":45"], "as the 130's clamp's: PETG from 25°; PLA from 23°; ABS from 20°; ASA from 20°; PA from 45°; PA-CF from 26°; PC from 20° (#85)"),
    ("Motor clamp N20", "the walls' lips, flexed out as the motor snaps in", &["PETG", "PLA", "ABS", "ASA", "PA", "PA-CF", "PC"], &["\"lips\":20", "\"lips\":23", "\"lips\":24", "\"lips\":25", "\"lips\":26", "\"lips\":28", "\"lips\":30", "\"lips\":45"], "as the 130's clamp's: PETG from 23°; PLA from 23°; ABS from 20°; ASA from 20°; PA from 45°; PA-CF from 24°; PC from 20° (#85)"),
    ("Battery holder 2x9V", "the pockets' walls, a block knocked against them", &["ABS", "ASA"], &[], "walls of 1.2 mm, asked for, thinner than the 1.6 mm default, which carries the knock in every material: in ABS and ASA they bend across their layers past the 11.6 MPa those hold; #85"),
    ("Servo horn 15T", "the hub, from the spline down to the arm", &["PETG", "PLA", "ABS", "ASA", "PA", "PA-CF", "PC"], &["\"spline\":\"15t\""], "a 15T feather spline on a standard servo, asked for: the hub grows only to 8.9 mm, short of the arm's innermost hole as main lays it, and the 20 kg·cm stall puts 15 MPa of shear across its layers; the reply says so; the standard's own 25T spline is sized (#85)"),
    ("Battery holder 1x18650", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["TPU"], &[], "TPU walls are too soft to hold the cells against the knock with no cover: the reply gives the hold and warns, naming a cover; #85"),
    ("Battery holder 1x21700", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["TPU"], &[], "TPU walls are too soft to hold the cells against the knock with no cover: the reply gives the hold and warns, naming a cover; #85"),
    ("Battery holder 1xAA", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["TPU"], &[], "TPU walls are too soft to hold the cells against the knock with no cover: the reply gives the hold and warns, naming a cover; #85"),
    ("Battery holder 1xcustom", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["TPU"], &[], "TPU walls are too soft to hold the cells against the knock with no cover: the reply gives the hold and warns, naming a cover; #85"),
    ("Battery holder 2S2P AA", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["TPU"], &[], "TPU walls are too soft to hold the cells against the knock with no cover: the reply gives the hold and warns, naming a cover; #85"),
    ("Battery holder 2S4P AA", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["TPU"], &[], "TPU walls are too soft to hold the cells against the knock with no cover: the reply gives the hold and warns, naming a cover; #85"),
    ("Battery holder 2x14500", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["PETG", "PLA", "ABS", "ASA", "PA-CF", "PC"], &["\"lips\":30", "\"lips\":45"], "lips of 30° or 45°, asked for, not the 20° default, flex the walls past what the material takes again and again: the reply gives the strain and warns, naming fewer degrees and a cover; #85"),
    ("Battery holder 2x14500", "the side walls, twisted as their lips flex", &["PETG", "PLA", "ABS", "ASA"], &["\"lips\":45"], "lips of 45°, asked for, not the 20° default, twist the walls past what their layers hold across them: the reply gives the shear and warns, naming fewer degrees and a cover; #85"),
    ("Battery holder 2x16340", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["PLA", "PC"], &["\"cover\":\"lid\""], "two 16340 side by side open the wall between them by the whole reach, which strains it past the 1% PLA and PC take again and again; thicker it strains more, so no walls fit: the reply gives the strain and warns, naming fewer degrees of lip; #85"),
    ("Battery holder 2x16340", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["PETG", "PLA", "ABS", "ASA", "PA", "PA-CF", "PC"], &["\"lips\":30", "\"lips\":45"], "lips of 30° or 45°, asked for, not the 20° default, flex the walls past what the material takes again and again: the reply gives the strain and warns, naming fewer degrees and a cover; #85"),
    ("Battery holder 2x16340", "the side walls, twisted as their lips flex", &["PETG", "PLA", "ABS", "ASA", "PA", "PA-CF", "PC"], &["\"lips\":30", "\"lips\":45"], "lips of 30° or 45°, asked for, not the 20° default, twist the walls past what their layers hold across them: the reply gives the shear and warns, naming fewer degrees and a cover; #85"),
    ("Battery holder 2x18650", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["PETG", "PLA", "ABS", "ASA", "PA-CF", "PC"], &["\"lips\":45"], "lips of 45°, asked for, not the 20° default, flex the walls past what the material takes again and again: the reply gives the strain and warns, naming fewer degrees and a cover; #85"),
    ("Battery holder 2x18650", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["TPU"], &[], "TPU walls are too soft to hold the cells against the knock with no cover: the reply gives the hold and warns, naming a cover; #85"),
    ("Battery holder 2x18650", "the side walls, twisted as their lips flex", &["PLA", "ABS", "ASA"], &["\"lips\":45"], "lips of 45°, asked for, not the 20° default, twist the walls past what their layers hold across them: the reply gives the shear and warns, naming fewer degrees and a cover; #85"),
    ("Battery holder 2x21700", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["PETG", "PLA", "ABS", "ASA", "PA-CF", "PC"], &["\"lips\":45"], "lips of 45°, asked for, not the 20° default, flex the walls past what the material takes again and again: the reply gives the strain and warns, naming fewer degrees and a cover; #85"),
    ("Battery holder 2x21700", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["TPU"], &[], "TPU walls are too soft to hold the cells against the knock with no cover: the reply gives the hold and warns, naming a cover; #85"),
    ("Battery holder 2x21700", "the side walls, twisted as their lips flex", &["PLA", "ABS", "ASA"], &["\"lips\":45"], "lips of 45°, asked for, not the 20° default, twist the walls past what their layers hold across them: the reply gives the shear and warns, naming fewer degrees and a cover; #85"),
    ("Battery holder 2xAA", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["PETG", "PLA", "ABS", "ASA", "PA-CF", "PC"], &["\"lips\":30", "\"lips\":45"], "lips of 30° or 45°, asked for, not the 20° default, flex the walls past what the material takes again and again: the reply gives the strain and warns, naming fewer degrees and a cover; #85"),
    ("Battery holder 2xAA", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["TPU"], &[], "TPU walls are too soft to hold the cells against the knock with no cover: the reply gives the hold and warns, naming a cover; #85"),
    ("Battery holder 2xAA", "the side walls, twisted as their lips flex", &["PETG", "PLA", "ABS", "ASA"], &["\"lips\":45"], "lips of 45°, asked for, not the 20° default, twist the walls past what their layers hold across them: the reply gives the shear and warns, naming fewer degrees and a cover; #85"),
    ("Battery holder 2xAAA", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["PETG", "PLA", "ABS", "ASA", "PA-CF", "PC"], &["\"lips\":30", "\"lips\":45"], "lips of 30° or 45°, asked for, not the 20° default, flex the walls past what the material takes again and again: the reply gives the strain and warns, naming fewer degrees and a cover; #85"),
    ("Battery holder 2xAAA", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["TPU"], &[], "TPU walls are too soft to hold the cells against the knock with no cover: the reply gives the hold and warns, naming a cover; #85"),
    ("Battery holder 2xAAA", "the side walls, twisted as their lips flex", &["PLA", "ABS", "ASA"], &["\"lips\":45"], "lips of 45°, asked for, not the 20° default, twist the walls past what their layers hold across them: the reply gives the shear and warns, naming fewer degrees and a cover; #85"),
    ("Battery holder 2xC", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["PETG", "PLA", "ABS", "ASA", "PA-CF", "PC"], &["\"lips\":30", "\"lips\":45"], "lips of 30° or 45°, asked for, not the 20° default, flex the walls past what the material takes again and again: the reply gives the strain and warns, naming fewer degrees and a cover; #85"),
    ("Battery holder 2xC", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["TPU"], &[], "TPU walls are too soft to hold the cells against the knock with no cover: the reply gives the hold and warns, naming a cover; #85"),
    ("Battery holder 2xC", "the side walls, twisted as their lips flex", &["PETG", "PLA", "ABS", "ASA", "PA", "PA-CF", "PC"], &["\"lips\":30", "\"lips\":45"], "lips of 30° or 45°, asked for, not the 20° default, twist the walls past what their layers hold across them: the reply gives the shear and warns, naming fewer degrees and a cover; #85"),
    ("Battery holder 2xD", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["PETG", "PLA", "ABS", "ASA", "PA-CF", "PC"], &["\"lips\":30", "\"lips\":45"], "lips of 30° or 45°, asked for, not the 20° default, flex the walls past what the material takes again and again: the reply gives the strain and warns, naming fewer degrees and a cover; #85"),
    ("Battery holder 2xD", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["TPU"], &[], "TPU walls are too soft to hold the cells against the knock with no cover: the reply gives the hold and warns, naming a cover; #85"),
    ("Battery holder 2xD", "the side walls, twisted as their lips flex", &["PETG", "PLA", "ABS", "ASA", "PA", "PA-CF", "PC"], &["\"lips\":30", "\"lips\":45"], "lips of 30° or 45°, asked for, not the 20° default, twist the walls past what their layers hold across them: the reply gives the shear and warns, naming fewer degrees and a cover; #85"),
    ("Battery holder 2xcustom", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["PETG", "PLA", "ABS", "ASA", "PA-CF", "PC"], &["\"lips\":30", "\"lips\":45"], "lips of 30° or 45°, asked for, not the 20° default, flex the walls past what the material takes again and again: the reply gives the strain and warns, naming fewer degrees and a cover; #85"),
    ("Battery holder 2xcustom", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["TPU"], &[], "TPU walls are too soft to hold the cells against the knock with no cover: the reply gives the hold and warns, naming a cover; #85"),
    ("Battery holder 2xcustom", "the side walls, twisted as their lips flex", &["PETG", "PLA", "ABS", "ASA"], &["\"lips\":45"], "lips of 45°, asked for, not the 20° default, twist the walls past what their layers hold across them: the reply gives the shear and warns, naming fewer degrees and a cover; #85"),
    ("Battery holder 4S2P 14500", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["TPU"], &[], "TPU walls are too soft to hold the cells against the knock with no cover: the reply gives the hold and warns, naming a cover; #85"),
    ("Battery holder 4S2P 18650", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["TPU"], &[], "TPU walls are too soft to hold the cells against the knock with no cover: the reply gives the hold and warns, naming a cover; #85"),
    ("Battery holder 4S2P 21700", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["TPU"], &[], "TPU walls are too soft to hold the cells against the knock with no cover: the reply gives the hold and warns, naming a cover; #85"),
    ("Battery holder 4S2P AA", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["TPU"], &[], "TPU walls are too soft to hold the cells against the knock with no cover: the reply gives the hold and warns, naming a cover; #85"),
    ("Battery holder 4S2P C", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["TPU"], &[], "TPU walls are too soft to hold the cells against the knock with no cover: the reply gives the hold and warns, naming a cover; #85"),
    ("Battery holder 4S2P D", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["TPU"], &[], "TPU walls are too soft to hold the cells against the knock with no cover: the reply gives the hold and warns, naming a cover; #85"),
    ("Battery holder 4S2P custom", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["TPU"], &[], "TPU walls are too soft to hold the cells against the knock with no cover: the reply gives the hold and warns, naming a cover; #85"),
    ("Battery holder 8xAA", "the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells", &["TPU"], &[], "TPU walls are too soft to hold the cells against the knock with no cover: the reply gives the hold and warns, naming a cover; #85"),
];

/// The scales the sweep runs every entry's defaults at.
const SWEEP_SCALES: [&str; 11] = ["5", "6", "8", "12", "14", "16", "18", "20", "24", "28", "32"];

/// The sweep's runs that are refused, as the form refuses them: each a run's label. None: every
/// scale takes every entry's defaults and its largest, and the presets are built as the form
/// offers them.
const SWEEP_REFUSED: &[&str] = &[];

/// The materials a printer profile offers, besides the default PETG: the sweep runs every run in
/// each.
const SWEEP_MATERIALS: [&str; 7] = ["PLA", "ABS", "ASA", "PA", "PA-CF", "PC", "TPU"];

/// The values a choice field of `entry` offers.
fn choices(entry: &str, key: &str) -> Vec<&'static str> {
    let e = entries::find(entry).unwrap();
    match &e.fields.iter().find(|f| f.key == key).unwrap().ty {
        schema::Ty::Choice { options, .. } => options.iter().map(|o| o.value).collect(),
        _ => panic!("{entry} {key} is not a choice"),
    }
}

/// A run of the sweep: its label, the entry, its inputs, and the design's parameters it runs in.
type SweepRun = (String, &'static str, Value, Vec<(&'static str, String)>);

/// Every run the layer-lines sweep makes: each entry's defaults; every host case's inputs (at its
/// design's printer), but edits, refusals and recorded designs; each entry's defaults and its
/// largest at every scale; every preset an entry offers (every cell, motor, servo and pack) with
/// every way to mount, contact, cover and fix it; and the sizes a verdict depends on. Each in the
/// default material, and again in every other [`SWEEP_MATERIALS`] names.
fn sweep_runs() -> Vec<SweepRun> {
    let mut runs: Vec<SweepRun> = Vec::new();
    let mut add = |entry: &'static str, params: Value, design: Vec<(&'static str, String)>| {
        let at = design.iter().find(|(k, _)| *k == "omi_scale").map(|(_, v)| format!(" at 1/{v}")).unwrap_or_default();
        runs.push((format!("{entry} {params}{at}"), entry, params, design));
    };
    for e in entries::all() {
        add(e.name, json!({}), vec![]);
    }
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("plugin-tests");
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(Result::ok).map(|f| f.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    files.sort();
    for path in files {
        let case: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let design = case.get("design").and_then(Value::as_str).unwrap_or_default();
        let entry = entries::all().into_iter().map(|e| e.name).find(|n| Some(*n) == case["entry"].as_str());
        let Some(entry) = entry else { continue };
        if case["expect"].get("error").is_some() || design.starts_with("recorded-") {
            continue;
        }
        let params = case["params"].clone();
        match design {
            "" => add(entry, params, vec![]),
            "elephant-foot-0.3.sc" => add(entry, params, vec![("print_elephant_foot", "0.3".into())]),
            other => panic!("{}: a design the sweep does not know, {other}", path.display()),
        }
    }
    for scale in SWEEP_SCALES {
        for (entry, params) in [
            ("battery", json!({})),
            ("battery", json!({"cell": "18650-any", "contact": "spring", "parallel": 2, "cover": "lid"})),
            ("tray", json!({})),
            ("tray", json!({"style": "box"})),
            ("motor-mount", json!({})),
            ("motor-mount", json!({"style": "bracket"})),
            ("motor-mount", json!({"style": "clamp", "motor": "280"})),
            ("servo-mount", json!({"fixing": "screws"})),
            ("servo-mount", json!({"style": "bracket", "fixing": "screws", "horn": "adaptor"})),
        ] {
            add(entry, params, vec![("omi_scale", scale.to_string())]);
        }
    }
    for cell in choices("battery", "cell") {
        // A contact the form refuses for a cell (a printed spring for a Li-ion, a leaf for 18650s
        // of every top) is left out: its refusal is another test's.
        let takes = |contact: &str| build(&mut Fake::default(), "battery", json!({"cell": cell, "contact": contact})).is_ok();
        for contact in choices("battery", "contact").into_iter().filter(|c| takes(c)) {
            for cover in choices("battery", "cover") {
                for exit in choices("battery", "wire_exit") {
                    add("battery", json!({"cell": cell, "contact": contact, "cover": cover, "wire_exit": exit}), vec![]);
                }
            }
        }
        for lips in [0, 30, 45] {
            add("battery", json!({"cell": cell, "contact": "spring", "lips": lips}), vec![]);
        }
        add("battery", json!({"cell": cell, "contact": "spring", "layout": "line", "series": 4, "parallel": 2}), vec![]);
    }
    for (series, parallel) in [(1, 1), (8, 1), (2, 4), (4, 2)] {
        add("battery", json!({"series": series, "parallel": parallel}), vec![]);
        add("battery", json!({"series": series, "parallel": parallel, "cover": "strap", "grid": "none"}), vec![]);
    }
    for motor in choices("motor-mount", "motor") {
        let m = motors::motor(motor);
        for style in choices("motor-mount", "style") {
            // The styles the form refuses a motor are refused before anything is built.
            let fits = match (style, m) {
                ("clamp", Some(m)) => m.kind != motors::Kind::Outrunner,
                (_, Some(m)) => m.bolts(),
                _ => true,
            };
            if fits {
                add("motor-mount", json!({"motor": motor, "style": style}), vec![]);
            }
        }
        if m.is_some_and(|m| m.bolts()) {
            add("motor-mount", json!({"motor": motor, "style": "bracket", "thickness": 2}), vec![]);
            add("motor-mount", json!({"motor": motor, "style": "bracket", "thickness": 10}), vec![]);
        }
        if m.is_some_and(|m| m.kind != motors::Kind::Outrunner && m.kind != motors::Kind::Tt) {
            for lips in [0, 15, 20, 23, 24, 25, 26, 28, 30, 45] {
                add("motor-mount", json!({"motor": motor, "style": "clamp", "lips": lips}), vec![]);
            }
        }
    }
    for servo in choices("servo-mount", "servo") {
        for style in choices("servo-mount", "style") {
            for fixing in choices("servo-mount", "fixing") {
                for horn in choices("servo-mount", "horn") {
                    add("servo-mount", json!({"servo": servo, "style": style, "fixing": fixing, "horn": horn}), vec![]);
                }
                add("servo-mount", json!({"servo": servo, "style": style, "fixing": fixing, "thickness": 2}), vec![]);
                add("servo-mount", json!({"servo": servo, "style": style, "fixing": fixing, "thickness": 10, "grid": "toy"}), vec![]);
            }
        }
        for spline in choices("servo-mount", "spline") {
            add("servo-mount", json!({"servo": servo, "fixing": "screws", "horn": "printed", "spline": spline}), vec![]);
        }
    }
    for pack in choices("tray", "pack") {
        for style in choices("tray", "style") {
            for notch in choices("tray", "lead_notch") {
                add("tray", json!({"pack": pack, "style": style, "lead_notch": notch}), vec![]);
            }
            // Thin walls: a box's need room for its lid's grooves.
            add("tray", json!({"pack": pack, "style": style, "wall": if style == "box" { 1.5 } else { 1.2 }, "straps": 4}), vec![]);
        }
    }
    let base = runs.clone();
    for material in SWEEP_MATERIALS {
        for (label, entry, params, design) in &base {
            // A run whose design names its material keeps it.
            if design.iter().any(|(k, _)| *k == "print_material") {
                continue;
            }
            let mut design = design.clone();
            design.push(("print_material", material.to_string()));
            runs.push((format!("{label} in {material}"), entry, params.clone(), design));
        }
    }
    runs
}

/// Builds a sweep's run, in a design holding its parameters.
fn sweep_build(entry: &str, params: &Value, design: &[(&'static str, String)]) -> Result<Value, Failure> {
    let mut h = Fake::default();
    for (k, v) in design {
        h.set_param(k, v, match *k {
            "omi_scale" => "",
            "print_material" => "text",
            _ => "mm",
        });
    }
    build(&mut h, entry, params.clone())
}

/// The weak lines of a reply: its body and the line, each.
fn weak_lines(out: &Value) -> Vec<(String, String)> {
    let mut weak = Vec::new();
    for l in out["layer_lines"].as_array().into_iter().flatten() {
        let body = l["body"].as_str().unwrap_or_default();
        for line in l.get("weak").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
            weak.push((body.to_string(), line.to_string()));
        }
    }
    weak
}

/// Whether [`ACCEPTED_WEAK`]'s `k`th entry is `body`'s `line` in `material`, made by the run
/// `label`: the body's whole name, the load's whole words, a material it names, and one of the
/// inputs it names as the run's label spells them (any run, when it names none).
fn accepts(k: usize, label: &str, material: &str, body: &str, line: &str) -> bool {
    let (b, what, materials, runs, why) = ACCEPTED_WEAK[k];
    body == b
        && materials.contains(&material)
        && (runs.is_empty() || runs.iter().any(|r| label.contains(r)))
        && line.strip_prefix(what).is_some_and(|rest| rest.starts_with(": "))
        && !why.is_empty()
}

/// The material a sweep's run prints in: the one its label ends with, or the default PETG.
fn run_material(label: &str) -> &str {
    SWEEP_MATERIALS.iter().find(|m| label.ends_with(&format!(" in {m}"))).copied().unwrap_or("PETG")
}

/// Every printed body every run of the sweep makes declares its loads against its layers, none is
/// weak but those [`ACCEPTED_WEAK`] lists, every acceptance is needed by a run, and the runs
/// refused are those [`SWEEP_REFUSED`] lists.
#[test]
fn every_printed_body_declares_its_loads_and_none_is_weak_unless_accepted() {
    let runs = sweep_runs();
    assert!(runs.len() > 700, "{} runs", runs.len());
    let mut broken = Vec::new();
    let mut refused = Vec::new();
    let mut seen = vec![false; ACCEPTED_WEAK.len()];
    for (label, entry, params, design) in &runs {
        let out = match sweep_build(entry, params, design) {
            Ok(out) => out,
            Err(Failure::Input(field, why)) => {
                refused.push((label.clone(), format!("{field} {why}")));
                continue;
            }
            Err(e) => panic!("{label}: {e:?}"),
        };
        assert!(out["print_faces"].as_array().is_some_and(|f| !f.is_empty()), "{label}: nothing printed");
        broken.extend(omicore::grain::audit(&out, &[]).into_iter().filter(|b| b.ends_with("declares no loads")).map(|b| format!("{label}: {b}")));
        for (body, line) in weak_lines(&out) {
            let material = run_material(label);
            match (0..ACCEPTED_WEAK.len()).find(|&k| accepts(k, label, material, &body, &line)) {
                Some(k) => seen[k] = true,
                None => broken.push(format!("{label}: {body}: {line}")),
            }
        }
    }
    broken.sort();
    broken.dedup();
    assert!(broken.is_empty(), "{} weak or undeclared:\n{}", broken.len(), broken.join("\n"));
    let mut got: Vec<&str> = refused.iter().map(|(l, _)| l.as_str()).collect();
    got.sort();
    let mut want = SWEEP_REFUSED.to_vec();
    want.sort();
    assert_eq!(got, want, "the runs refused:\n{}", refused.iter().map(|(l, why)| format!("{l}: {why}")).collect::<Vec<_>>().join("\n"));
    for (k, seen) in seen.iter().enumerate() {
        assert!(seen, "{:?} accepts a weak load no run has", ACCEPTED_WEAK[k]);
    }
}

/// The parts this audit fixed print with no weak load at all, with their defaults and the presets
/// that were weak: every body printed declares its loads under its own name.
#[test]
fn the_fixed_parts_print_with_no_weak_load() {
    for (entry, params) in [
        ("battery", json!({})),
        ("battery", json!({"cover": "lid"})),
        ("battery", json!({"cover": "strap"})),
        ("battery", json!({"cell": "9v", "cover": "lid"})),
        ("battery", json!({"cell": "cr2032"})),
        ("tray", json!({})),
        ("tray", json!({"style": "box"})),
        ("motor-mount", json!({})),
        ("motor-mount", json!({"style": "bracket"})),
        ("motor-mount", json!({"style": "bracket", "motor": "775", "thickness": 2})),
        ("motor-mount", json!({"style": "clamp"})),
        ("motor-mount", json!({"style": "clamp", "motor": "n20"})),
        ("motor-mount", json!({"style": "clamp", "motor": "130"})),
        ("motor-mount", json!({"style": "clamp", "motor": "tt"})),
        ("servo-mount", json!({"fixing": "screws", "horn": "printed"})),
        ("servo-mount", json!({"style": "bracket", "fixing": "screws", "horn": "adaptor"})),
    ] {
        let (_, out) = built(entry, params.clone());
        assert_eq!(weak_lines(&out), vec![], "{entry} {params}");
        let declared: Vec<&str> = out["layer_lines"].as_array().unwrap().iter().map(|l| l["body"].as_str().unwrap()).collect();
        let printed: Vec<&str> = out["print_faces"].as_array().unwrap().iter().map(|b| b.as_str().unwrap()).collect();
        assert_eq!(declared, printed, "{entry} {params}");
        assert!(out.get("warnings").is_none(), "{entry} {params}: {}", out["warnings"]);
    }
}

/// What the fixes come to, in the replies: the battery's lips flex along the layers, the tray's
/// end walls and the TT cradle's walls are thick enough across them, the brackets' gussets reach
/// up their faces, a clamp's walls are as thin as its lips need, and a servo's pins say so.
#[test]
fn the_standing_parts_are_sized_for_their_loads() {
    // Two AA cells side by side, a printed spring at each's − end: webs past the springs' cavities
    // tie the floor under the cells to the walls, which spares more than walls free to the end
    // walls would. The outer walls twist as well as bend, softer, and the wall between the rows
    // takes less of the give: 0.73% of the 1.6% PETG takes, the cells held to 38 g, friction
    // counted, and the twist shears them 2.9 MPa of the 9.2 PETG holds across its layers.
    let (_, out) = built("battery", json!({}));
    assert_eq!(
        out["lips"],
        json!({"reach_mm": 0.272782, "walls_give_mm": [0.391494, 0.15407], "slits_mm": 0.7, "slit_stretches_mm": [[-18.727, 18.727]], "lipped_mm": [14.723334], "strain_pct": 0.73, "material_takes_pct": 1.6, "hold_cells_to_g": 38.6, "twist_shear_mpa": 2.9})
    );
    let lines = &out["layer_lines"][0];
    assert!(lines["strong"].as_array().unwrap().iter().any(|l| l.as_str().unwrap().starts_with("the side walls, flexed out by the lips at each cell change, beams along X between the end walls and the webs between cells: ")));
    // A 377 g 2S pack knocked at 20 g: each end wall on its own section, the +X one beside the
    // lead notch thicker; the sides as asked.
    let (_, out) = built("tray", json!({}));
    assert_eq!(out["walls_mm"], json!({"sides": 2.0, "ends": [2.0, 2.34]}));
    let (_, out) = built("tray", json!({"style": "box"}));
    assert_eq!(out["walls_mm"], json!({"sides": 2.0, "ends": [2.38, 2.93]}));
    assert!(out["notes"].as_array().unwrap().iter().any(|n| n.as_str().unwrap().starts_with("its −X end wall 2.38 mm, +X end wall 2.93 mm, beside the lead notch, not 2")), "{}", out["notes"]);
    // The TT's cradle walls carry a 0.4 kg car knocked sideways at 20 g on the gearmotor's wheel:
    // 3 mm in PLA, nylon and PC, 3.1 in PETG, 4.1 in ABS and ASA, whose screws grow to 35 mm.
    for (m, wall, screw) in [("PLA", 3.0, 30), ("PETG", 3.1, 30), ("ABS", 4.1, 35), ("ASA", 4.1, 35), ("PA", 3.0, 30), ("PC", 3.0, 30)] {
        let mut h = design(&[("print_material", json!(m))]);
        let out = build(&mut h, "motor-mount", json!({"style": "clamp", "motor": "tt"})).unwrap();
        assert_eq!(out["walls_mm"], json!(wall), "{m}");
        assert_eq!(out["hardware"], json!([format!("2 × M3 × {screw} screw through the gearbox, with 2 × M3 nut")]), "{m}");
    }
    // The 540's bracket: its face stands 37.8 over a 4 mm base, the gussets 21.8 up it.
    let (_, out) = built("motor-mount", json!({"style": "bracket"}));
    assert_eq!(out["gussets_mm"], json!({"along_base": 15.0, "up_face": 21.8}));
    // The standard servo's bracket: its leg over the gussets would not carry the knock and the
    // horn's pull, so they reach its top.
    let (_, out) = built("servo-mount", json!({"style": "bracket"}));
    assert_eq!(out["gussets_mm"], json!({"along_plate": 9.6, "up_leg": 20.0}));
    // A 280's clamp: its lips left to it, 20° in PETG with 1.7 mm walls, 17° in PLA with 2 mm and
    // 16° in ABS with 1.6; at 30° the thinnest walls strain too much, and the reply names the
    // steepest they take.
    for (m, lips, wall) in [("PETG", 20.0, 1.7), ("PLA", 17.0, 2.0), ("ABS", 16.0, 1.6)] {
        let mut h = design(&[("print_material", json!(m))]);
        let out = build(&mut h, "motor-mount", json!({"style": "clamp", "motor": "280"})).unwrap();
        assert_eq!((out["cradle_mm"]["lips_deg"].clone(), out["cradle_mm"]["walls"].clone()), (json!(lips), json!(wall)), "{m}");
        assert!(out.get("warnings").is_none(), "{m}: {}", out["warnings"]);
    }
    let (_, out) = built("motor-mount", json!({"style": "clamp", "motor": "280", "lips": 30}));
    assert!(out["notes"].as_array().unwrap().iter().any(|n| n.as_str().unwrap().starts_with("its lips at 30° strain its walls 2.85% as the 280 can (RE-280RA) snaps in, more than the 1.22% PETG takes across its layers: 23° at most")), "{}", out["notes"]);
    assert_eq!(out["warnings"].as_array().unwrap().len(), 1);
    let (_, out) = built("servo-mount", json!({}));
    assert!(out["notes"].as_array().unwrap().iter().any(|n| n.as_str().unwrap().starts_with("the printed pins locate the ears but bend off")), "{}", out["notes"]);
}

/// SolidCraft gives a run 256 host calls, a progress report one of them. The runs that make the
/// most, found by building every combination of every entry's choices, flags and its counts' ends
/// (6,318 holders, 1,764 mounts, 504 servo mounts and 252 trays build), and the edits that make the
/// most, from the defaults to them: counted exactly, so that a step more is seen, with the progress reports
/// added (a holder reports twice, and once more for its lid, and every run once when done).
#[test]
fn the_largest_runs_leave_room_in_a_runs_host_calls() {
    let worst = json!({"cell": "aa", "contact": "flexure", "cover": "lid", "grid": "omi", "series": 1, "parallel": 4, "layout": "side"});
    let mut h = Fake::default();
    build(&mut h, "battery", worst).unwrap();
    assert_eq!(h.calls.len() + 3, WORST_CREATE_CALLS);
    let mut h = Fake::default();
    edit(&mut h, "battery", json!({}));
    h.forget_calls();
    edit(&mut h, "battery", json!({"contact": "spring", "cover": "lid", "grid": "none", "series": 1, "op": "1"}));
    assert_eq!(h.calls.len() + 3, WORST_EDIT_CALLS);
    for (entry, params) in [
        ("tray", json!({"style": "box", "straps": 0, "grid": "none"})),
        ("motor-mount", json!({"motor": "180", "style": "bracket"})),
        ("servo-mount", json!({"servo": "standard", "style": "bracket", "fixing": "screws", "horn": "printed", "grid": "none"})),
    ] {
        let mut h = Fake::default();
        edit(&mut h, entry, json!({}));
        h.forget_calls();
        let mut given = params.clone();
        given["op"] = json!("1");
        edit(&mut h, entry, given);
        assert!(h.calls.len() < WORST_EDIT_CALLS, "{entry} {params}: {} host calls", h.calls.len());
    }
    assert!(WORST_EDIT_CALLS.max(WORST_CREATE_CALLS) + 2 <= 256);
}

/// [`the_largest_runs_leave_room_in_a_runs_host_calls`]'s counts.
const WORST_CREATE_CALLS: usize = 48;
const WORST_EDIT_CALLS: usize = 90;

/// The circles a sketch draws: their centres, rounded to a micrometre, sorted.
fn circle_centres(h: &Fake, what: &str) -> Vec<[f64; 2]> {
    let mut out: Vec<[f64; 2]> = omicore::fake::sketch_pieces(sketch(h, what))
        .into_iter()
        .filter_map(|p| match p {
            omicore::outline::Piece::Circle { c, .. } => Some([entries::round(c[0]), entries::round(c[1])]),
            _ => None,
        })
        .collect();
    out.sort_by(|a, b| a.partial_cmp(b).unwrap());
    out
}

/// A clamp's and a TT cradle's grid holes, and their bases' sizes, are main's on every grid, scale
/// and material and at every lip angle, whatever their walls come to: laid out, as main lays them,
/// from 2.4 mm walls round a clamp's cradle and 3 mm walls beside a TT's gearbox, as main's
/// `clamp` and `tt_cradle` call [`end_flanges`] and [`strap_slots`].
#[test]
fn clamps_and_tt_cradles_keep_their_holes_where_main_lays_them() {
    use entries::{end_flanges, round, strap_slots};
    let mut runs = 0;
    for material in ["PETG", "PLA", "ABS", "ASA", "PA", "PA-CF", "PC", "TPU"] {
        for scale in ["5", "8", "12", "16", "20", "32"] {
            for grid in choices("motor-mount", "grid") {
                for motor in choices("motor-mount", "motor") {
                    let lips: &[f64] = if motor == "tt" { &[20.0] } else { &[-1.0, 0.0, 15.0, 20.0, 23.0, 25.0, 30.0, 45.0] };
                    for &lip in lips {
                        let mut h = design(&[("print_material", json!(material)), ("omi_scale", json!(scale.parse::<f64>().unwrap()))]);
                        let Ok(out) = build(&mut h, "motor-mount", json!({"motor": motor, "style": "clamp", "grid": grid, "lips": lip})) else { continue };
                        let s = entries::settings(&mut h).unwrap();
                        let g = omicore::grid::Grid::of(grid, s.scale);
                        let hole = g.map_or(0.0, |g| g.drawn(s.printer.hole_comp));
                        // Main's widths: 2.4 mm round a clamp's cradle; 3 mm beside a TT's gearbox,
                        // whose base reaches 2 mm past walls that grew thicker.
                        let (long, width, half_y) = if motor == "tt" {
                            let gap = 18.6 + s.printer.fit_sliding + s.printer.hole_comp;
                            (14.0, gap + 6.0, gap / 2.0 + out["walls_mm"].as_f64().unwrap().max(3.0) + 2.0)
                        } else {
                            let r = out["cradle_mm"]["diameter"].as_f64().unwrap() / 2.0;
                            (out["cradle_mm"]["length"].as_f64().unwrap(), 2.0 * (r + 2.4), strap_slots(&[0.0], r + 2.4, 4.0).1)
                        };
                        let (mut want, half_x) = match g {
                            Some(g) => end_flanges(&g, [long, width], hole),
                            None => (Vec::new(), long / 2.0 + 4.0),
                        };
                        want.sort_by(|a, b| a.partial_cmp(b).unwrap());
                        let label = format!("{motor} {lip}° on {grid} at {scale} in {material}");
                        assert_eq!(circle_centres(&h, "base"), want, "{label}");
                        assert_eq!(out["grid_holes"], json!(want.len()), "{label}");
                        assert_eq!(out["size_mm"][0], json!(round(2.0 * half_x)), "{label}");
                        assert_eq!(out["size_mm"][1], json!(round(2.0 * half_y)), "{label}");
                        runs += 1;
                    }
                }
            }
        }
    }
    assert!(runs > 3000, "{runs} runs");
}

/// A printed horn keeps every linkage hole main gives it, whatever its servo, spline, arm, scale
/// and material: its hub grows for the stall torque only as far as the innermost hole leaves it
/// 1.5 mm, and where that hub is too thin to take the torque its twist is short, with the number.
#[test]
fn a_printed_horn_keeps_the_holes_main_gives_it() {
    use entries::round;
    let mut runs = 0;
    for material in ["PETG", "PLA", "ABS", "ASA", "PA", "PA-CF", "PC", "TPU"] {
        for scale in ["5", "10", "20"] {
            for servo in choices("servo-mount", "servo") {
                for spline in choices("servo-mount", "spline") {
                    for arm in [0.0, 7.0, 8.0, 9.5, 10.0, 12.0, 15.0, 20.0, 25.0, 40.0, 60.0] {
                        let mut h = design(&[("print_material", json!(material)), ("omi_scale", json!(scale.parse::<f64>().unwrap()))]);
                        let p = json!({"servo": servo, "horn": "printed", "spline": spline, "arm": arm});
                        let Ok(out) = build(&mut h, "servo-mount", p) else { continue };
                        let key = if spline == "auto" { crate::servos::servo(servo).unwrap().spline } else { spline };
                        // Main's: from the arm's end inward every 3 mm, clear of the plain hub by 1.5 mm.
                        let plain = crate::servos::spline(key).unwrap().diameter + 2.0 * 2.4;
                        let mut at = out["horn"]["arm_mm"].as_f64().unwrap();
                        let mut want = Vec::new();
                        while at > plain / 2.0 + 1.5 {
                            want.push(round(at));
                            at -= 3.0;
                        }
                        let label = format!("{servo} {spline} arm {arm} at {scale} in {material}");
                        assert_eq!(out["horn"]["holes_at_mm"], json!(want), "{label}");
                        let hub = out["horn"]["hub_mm"].as_f64().unwrap();
                        assert!(hub >= plain - 1e-9 && want.last().is_none_or(|&inner| hub / 2.0 + 1.5 < inner), "{label}: hub {hub}");
                        let lines = out["layer_lines"].to_string();
                        if material != "TPU" {
                            assert!(lines.contains("MPa of shear across its layers round the spline"), "{label}: {lines}");
                        }
                        runs += 1;
                    }
                }
            }
        }
    }
    assert!(runs > 1000, "{runs} runs");
}

/// A holder's lips, on every cell, in line 1 to 4 and in rows: the slits stop at each joint between
/// cells in line, so each cell's walls are a beam of their own and the strain and the hold are the
/// same whatever the count; the lips flex the walls no more than the material takes again and
/// again and, with no cover, hold the cells against the knock, or the reply warns of the one they
/// fail and the load is short.
#[test]
fn a_holders_lips_hold_each_cell_alike_and_warn_where_they_cannot() {
    // The holders whose lips do not fit, and the walls that would: material, cell, contact,
    // cover, layout, series x parallel.
    const FAILS: &[&str] = &[
        "ASA 16340 spring lid side 3x1: no walls fit",
        "ASA d leaf none side 3x1: 2.5 mm walls fit",
        "ASA d spring none side 3x1: 2.5 mm walls fit",
        "PETG d leaf none side 3x1: 2.6 mm walls fit",
        "PETG d spring none side 3x1: 2.5 mm walls fit",
        "PLA 16340 leaf lid side 3x1: no walls fit",
        "PLA 16340 leaf none side 3x1: no walls fit",
        "PLA 16340 spring lid side 2x1: no walls fit",
        "PLA 16340 spring lid side 3x1: no walls fit",
        "PLA 16340 spring none side 3x1: no walls fit",
        "PLA c leaf lid side 3x1: no walls fit",
        "PLA c leaf none side 3x1: no walls fit",
        "PLA c spring lid side 3x1: no walls fit",
        "PLA c spring none side 3x1: no walls fit",
        "PLA d leaf none side 3x1: no walls fit",
        "PLA d spring lid side 3x1: no walls fit",
        "PLA d spring none side 3x1: no walls fit",
    ];
    let mut fails = Vec::new();
    for material in ["PETG", "PLA", "ASA"] {
        for cell in choices("battery", "cell") {
            if matches!(cell, "9v" | "cr2032") {
                continue;
            }
            for contact in ["spring", "flexure", "leaf"] {
                for cover in ["none", "lid"] {
                    let mut in_line = Vec::new();
                    for (series, parallel, layout) in [(1, 1, "line"), (2, 1, "line"), (3, 1, "line"), (4, 1, "line"), (2, 1, "side"), (1, 2, "side"), (2, 2, "line"), (3, 1, "side")] {
                        let mut h = design(&[("print_material", json!(material))]);
                        let params = json!({"cell": cell, "contact": contact, "cover": cover, "series": series, "parallel": parallel, "layout": layout});
                        let Ok(out) = build(&mut h, "battery", params.clone()) else { continue };
                        let label = format!("{params} in {material}");
                        let lips = &out["lips"];
                        let (strain, takes, hold) = (lips["strain_pct"].as_f64().unwrap(), lips["material_takes_pct"].as_f64().unwrap(), lips["hold_cells_to_g"].as_f64().unwrap());
                        // A stretch of slits for each cell in line.
                        let n = if layout == "line" { series } else { 1 };
                        assert_eq!(lips["slit_stretches_mm"].as_array().unwrap().len(), n, "{label}");
                        if layout == "line" && parallel == 1 {
                            in_line.push((series, strain, hold, label.clone()));
                        }
                        let warnings: Vec<&str> = out["warnings"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
                        let weak = weak_lines(&out);
                        let snap = weak.iter().any(|(_, l)| l.starts_with("the side walls, flexed out by the lips"));
                        let twisted = weak.iter().any(|(_, l)| l.starts_with("the side walls, twisted as their lips flex"));
                        let over = strain > takes;
                        let loose = cover == "none" && hold < layers::KNOCK;
                        // The twist's shear, rounded up to a tenth, against what the layers hold.
                        let (shear, holds) = (lips["twist_shear_mpa"].as_f64().unwrap(), layers::twist_holds(material).unwrap());
                        assert!(shear <= holds + 0.1 || twisted, "{label}: {shear} MPa of {holds}");
                        assert!(shear > holds || !twisted, "{label}: {shear} MPa of {holds}");
                        assert_eq!(snap, over || loose, "{label}: {strain}% of {takes}%, {hold} g");
                        assert_eq!(warnings.iter().any(|w| w.contains("more than") && w.contains("takes again and again")), over, "{label}: {warnings:?}");
                        assert_eq!(warnings.iter().any(|w| w.contains("holds twisted across them")), twisted, "{label}: {warnings:?}");
                        assert_eq!(warnings.iter().any(|w| w.contains("under the 20 g of a hard landing or a tumble")), loose, "{label}: {warnings:?}");
                        // Walls grown for the lips are at most the clamp's 2.4 mm; those that fail
                        // name the walls that would fit.
                        let walls = out["print"]["walls_mm"].as_f64().unwrap();
                        assert!(walls <= 2.4 + 1e-9, "{label}: {walls} mm walls");
                        if over || loose || twisted {
                            // The walls that would fit, where some 2 mm thicker do.
                            let named = warnings.iter().find_map(|w| w.split_once("walls of ").and_then(|(_, x)| x.split_once(" mm")).map(|(x, _)| x.to_string()));
                            fails.push(format!("{material} {cell} {contact} {cover} {layout} {series}x{parallel}: {}", named.map_or("no walls fit".into(), |w| format!("{w} mm walls fit"))));
                        }
                    }
                    // One to four in line: the same strain and hold.
                    for w in in_line.windows(2) {
                        assert_eq!((w[0].1, w[0].2), (w[1].1, w[1].2), "{} and {}", w[0].3, w[1].3);
                    }
                }
            }
        }
    }
    // Side walls too thin for the lips to fit grow, up to 2.4 mm. What stays weak: three rows side
    // by side of D cells, whose outer walls would need 2.5 or 2.6 mm, and rows of C, D and 16340
    // in PLA, whose middle cell opens the two walls between rows by the whole reach: thicker,
    // they strain more, so no walls fit and the reply asks for fewer degrees of lip.
    fails.sort();
    assert_eq!(fails, FAILS, "{fails:#?}");
}
