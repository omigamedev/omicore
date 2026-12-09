//! The commands each entry sends, checked against omicore's fake host, which keeps a small model
//! of a SolidCraft design and answers from it where the plugin reads the answer.

use super::*;
use omicore::fake::Plugin;
use serde_json::{json, Value};

/// OmiWheels, as the fake host sees it.
pub(crate) struct Wheels;

impl Plugin for Wheels {
    const COMMANDS: &'static [&'static str] = &COMMANDS;
    const EDIT: bool = true;
}

/// The fake host, holding OmiWheels to the commands its manifest lists.
pub(crate) type Fake = omicore::fake::Fake<Wheels>;

fn build(h: &mut Fake, entry: &str, params: Value) -> Result<Value, Failure> {
    entries::build(h, entry, &params)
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

/// The features made by `command`, in order.
fn made<'a>(h: &'a Fake, command: &str) -> Vec<&'a omicore::fake::Feat> {
    h.timeline.iter().filter(|f| f.kind == command).collect()
}

/// The flat face a part prints on, from the sketches the fake recorded, in the part's XY: the
/// runs of its section `section` along the bed (z = 0), each a ring about the axis, or a sketch
/// on the bed itself (a hub's foot); less what is cut through the bed, `cuts`, those it drew (a
/// small rim's face has no room for windows).
fn bed_face(h: &Fake, section: &str, cuts: &[&str]) -> Vec<omicore::outline::Piece> {
    use omicore::outline::Piece;
    let drawn = h.sketch(section).unwrap_or_else(|| panic!("no sketch {section}"));
    let revolved = h.timeline.iter().any(|f| f.kind == "sketch" && f.name == section && f.args["plane"]["type"] == json!("custom"));
    let mut face = Vec::new();
    if revolved {
        for piece in &drawn {
            if let Piece::Line(v) = piece {
                if v.iter().all(|p| p[1].abs() < 1e-9) {
                    face.extend(v.iter().map(|p| Piece::Circle { c: [0.0, 0.0], r: p[0] }));
                }
            }
        }
    } else {
        face = drawn;
    }
    for cut in cuts {
        face.extend(h.sketch(cut).unwrap_or_default());
    }
    face
}

/// How deep in its flat face (`bed_face`) the print face of `body` was marked: at least
/// omicore's margin, or the test fails.
fn assert_deep(h: &Fake, body: &str, face: &[omicore::outline::Piece]) -> f64 {
    let (_, _, point) = h.print_faces.iter().find(|(b, _, _)| b == body).unwrap_or_else(|| panic!("{body} has no print face: {:?}", h.print_faces));
    let at = [num(&point[0]), num(&point[1])];
    assert_eq!(num(&point[2]), 0.0, "{body}: on the bed");
    let depth = omicore::outline::clearance(face, at);
    assert!(depth >= omicore::kit::PRINT_FACE_MARGIN - 1e-6, "{body}'s print face at {at:?} is {depth:.3} mm inside its flat face");
    depth
}

#[test]
fn the_manifest_is_written_from_the_entries() {
    let text = plugin_json();
    let m: Value = serde_json::from_str(&text).unwrap();
    assert!(text.len() < 64 * 1024, "plugin.json is {} bytes; SolidCraft reads at most 64 KiB", text.len());
    assert!(DESCRIPTION.chars().count() <= 240, "SolidCraft takes a description of at most 240 characters");
    let names: Vec<&str> = m["runtime"]["entries"].as_array().unwrap().iter().map(|e| e["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["rim", "tire", "hub", "track", "edit"]);
    assert_eq!((&m["id"], &m["name"], &m["version"], &m["min_host_version"]), (&json!("omiwheels"), &json!("OmiWheels"), &json!(env!("CARGO_PKG_VERSION")), &json!("0.51.0")));
    assert_eq!(m["updates"], json!({"github": "omigamedev/omiwheels"}));
    assert_eq!(m["runtime"]["ribbon_groups"], json!([{"label": "Wheels", "icon": "icons/wheels.svg", "entries": ["rim", "tire", "hub", "track", "edit"]}]));
    // The commands it may call, sorted, as the guide asks.
    let mut sorted = COMMANDS.to_vec();
    sorted.sort_unstable();
    assert_eq!(sorted, COMMANDS);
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
    // Every entry builds with its defaults, a component and a body at least.
    for entry in entries::all() {
        let mut h = Fake::default();
        let out = build(&mut h, entry.name, json!({})).unwrap_or_else(|e| panic!("{}: {e:?}", entry.name));
        assert!(out["components"].as_array().is_some_and(|c| !c.is_empty()), "{}", entry.name);
        assert!(!h.bodies().is_empty(), "{}", entry.name);
    }
}

#[test]
fn every_field_explains_itself_and_every_picture_is_in_the_package() {
    let mut named = std::collections::BTreeSet::new();
    for entry in entries::all().into_iter().chain([EDIT.entry()]) {
        for field in &entry.fields {
            assert!(!field.help.is_empty(), "{}.{} has no help", entry.name, field.key);
            if let Some(url) = field.link {
                assert!(url.starts_with("https://github.com/omigamedev/omiwheels#") && url.len() > 40, "{}.{}: {url}", entry.name, field.key);
            }
            if let schema::Ty::Choice { options, .. } = &field.ty {
                let pictured = options.iter().filter(|o| o.image.is_some()).count();
                assert!(pictured == 0 || pictured == options.len(), "{}.{}: {pictured} of {} options have a picture", entry.name, field.key, options.len());
                named.extend(options.iter().filter_map(|o| o.image));
            }
        }
    }
    // Every choice of shapes is shown: faces, drives, beadlocks, treads, inserts and hub styles;
    // a track's links, pins, grousers and sprocket drives.
    for key in ["face", "drive", "beadlock", "tread", "insert", "style", "link", "pin", "grousers", "sprocket"] {
        let pictured = entries::all().iter().flat_map(|e| e.fields.clone()).any(|f| f.key == key && matches!(&f.ty, schema::Ty::Choice { options, .. } if options.iter().all(|o| o.image.is_some())));
        assert!(pictured, "{key} has no pictures");
    }
    assert!(named.len() <= 256, "{} pictures", named.len());
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = root.join("pictures");
    for path in &named {
        let name = path.strip_prefix("pictures/").unwrap_or_else(|| panic!("{path} is not under pictures/"));
        assert!(name.ends_with(".png") && name.bytes().all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c)), "{path}");
        // A shared field's picture (the bore's shapes) is omicore's; build.sh copies it.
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
    for icon in ["icons/rim.svg", "icons/tire.svg", "icons/hub.svg", "icons/track.svg", "icons/wheels.svg"] {
        let svg = std::fs::read_to_string(root.join(icon)).unwrap_or_else(|e| panic!("{icon}: {e} (tools/make_icons.py draws it)"));
        assert!(svg.contains("viewBox=\"0 0 64 64\"") && !svg.contains("<text") && svg.len() < 64 * 1024, "{icon}");
    }
}

/// SolidCraft reads a controlling field that a script leaves out as missing, matching neither `eq`
/// nor `in`, and drops the fields it controls; the plugin reads it as its default. No field may
/// show at its controllers' defaults and be dropped from a script that leaves them out: `rim
/// {"hex": "17"}` would make the class's pocket, `hub {"pin_diameter": 3}` the hex's 2 mm slot.
#[test]
fn no_field_is_lost_by_a_script_that_leaves_its_controller_out() {
    for entry in entries::all().into_iter().chain([EDIT.entry()]) {
        assert!(schema::dropped_when_left_out(&entry).is_empty(), "{}: {:?}", entry.name, schema::dropped_when_left_out(&entry));
    }
    let when = |entry: &str, key: &str| entries::find(entry).unwrap().field(key).unwrap().schema()["x-solidcraft-visible-when"].clone();
    assert_eq!(when("rim", "hex"), json!({"not": {"field": "drive", "in": ["pin"]}}));
    assert_eq!(when("hub", "pin_diameter"), json!({"not": {"field": "style", "in": ["clamp", "setscrew", "adaptor", "free"]}}));
    assert_eq!(when("tire", "tread_layer"), json!({"not": {"field": "insert", "in": ["solid"]}}));
    // The plugin reads them so too: given alone, and not when another value hides them.
    let mut h = Fake::default();
    assert_eq!(build(&mut h, "rim", json!({"hex": "17", "class": "truck"})).unwrap()["drive"]["hex_mm"], json!(17.0));
    let mut h = Fake::default();
    assert_eq!(build(&mut h, "hub", json!({"pin_diameter": 3})).unwrap()["pin"]["diameter_mm"], json!(3.0));
    let mut h = Fake::default();
    assert_eq!(build(&mut h, "hub", json!({"style": "clamp", "pin_diameter": 3})).unwrap().get("pin"), None);
    let mut h = Fake::default();
    assert_eq!(build(&mut h, "tire", json!({"lug_height": 3})).unwrap()["lug_height_mm"], json!(3.0));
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
    // Every section the readme module names is linked from some field.
    assert_eq!(linked.len(), 16, "{linked:?}");
}

#[test]
fn a_rim_is_one_revolve_with_its_face_drive_bridges_and_vents_cut() {
    let mut h = Fake::default();
    let out = build(&mut h, "rim", json!({})).unwrap();
    assert_eq!(out["components"], json!(["Rim 55.9 x 30"]));
    // The settings first, then the run: one part, its section revolved about the sketch's y.
    assert_eq!(&h.names()[..5], ["parameters.list", "plugin.preview", "document.inspect", "component.list", "component.create"]);
    let revolve = made(&h, "solid.revolve")[0];
    assert_eq!((revolve.args["axis"].clone(), revolve.args["operation"].clone()), (json!("y"), json!("new")));
    // Cuts: the spokes' windows, the hex pocket, four layers bridging the nut's recess, the vent.
    let cuts: Vec<&str> = made(&h, "solid.extrude").iter().map(|f| f.name.as_str()).collect();
    assert_eq!(cuts, ["Rim 55.9 x 30 windows", "Rim 55.9 x 30 hex pocket", "Rim 55.9 x 30 nut bridge 1", "Rim 55.9 x 30 nut bridge 2", "Rim 55.9 x 30 nut bridge 3", "Rim 55.9 x 30 nut bridge 4", "Rim 55.9 x 30 vent"]);
    assert!(made(&h, "solid.extrude").iter().all(|f| f.args["operation"] == json!("cut") && f.args["targets"] == json!(["Rim 55.9 x 30"])));
    // Six windows of eight curves each.
    let windows = h.timeline.iter().find(|f| f.name == "Rim 55.9 x 30 windows profile").unwrap();
    assert_eq!(windows.args["sketch"]["curves"].as_array().unwrap().len(), 6 * 8);
    // The hex pocket: 12 + 0.15 snug + 0.2 compensation across, 4 deep from the hub's face at 15.
    assert_eq!(out["drive"]["pocket_across_flats_mm"], json!(12.35));
    let pocket = h.timeline.iter().find(|f| f.name == "Rim 55.9 x 30 hex pocket profile").unwrap();
    assert_eq!(pocket.args["plane"]["distance"], json!("11"));
    // The bridges, one layer each from the recess's top.
    let bridge: Vec<String> = (1..=4).map(|k| h.timeline.iter().find(|f| f.name == format!("Rim 55.9 x 30 nut bridge {k} profile")).unwrap().args["plane"]["distance"].as_str().unwrap().to_string()).collect();
    assert_eq!(bridge, ["3", "3.2", "3.4", "3.6"]);
    // Four vents: one cut across the barrel, repeated about the rim's own axis.
    let pattern = made(&h, "solid.pattern.circular")[0];
    assert_eq!((pattern.args["count"].clone(), pattern.args["features"].clone()), (json!(4), json!(["Rim 55.9 x 30 vent"])));
    assert_eq!(pattern.args["axis"], json!({"origin": [0.0, 0.0, 0.0], "dir": [0.0, 0.0, 1.0]}));
    // Its print face, deep in its face on the bed; no joints for a rim alone.
    assert_eq!(h.args("body.print_face").len(), 1);
    assert_deep(&h, "Rim 55.9 x 30", &bed_face(&h, "Rim 55.9 x 30 section", &["Rim 55.9 x 30 windows profile"]));
    assert!(h.joints.is_empty());
    assert_eq!((out["hub_face_from_outer_face_mm"].clone(), out["outside_diameter_mm"].clone()), (json!(15.0), json!(60.5)));
}

#[test]
fn a_rim_built_with_its_tire_turns_with_it_on_a_joint() {
    let mut h = Fake::default();
    let out = build(&mut h, "rim", json!({"tire": true, "tread": "chevrons", "insert": "printed"})).unwrap();
    assert_eq!(out["components"], json!(["Rim 55.9 x 30", "Tire 85 x 35", "Tire insert 85 x 35"]));
    // The tire sits 2.5 past the rim's outer face, centred; the insert in its hollow.
    let at = |i: usize| h.placement(h.comps[i].placed[0].0).unwrap();
    assert!((at(1)[11] + 2.5).abs() < 1e-9, "{:?}", at(1));
    assert!(at(2)[11] > -2.5 && at(2)[11] < 5.0, "{:?}", at(2));
    // The rim turns on a revolute to the design; the tire is held on the rim, the insert in the tire.
    let joints = h.args("joint.as_built");
    let kinds: Vec<(&str, u64, u64)> = joints.iter().map(|j| (j["type"].as_str().unwrap(), j["a"].as_u64().unwrap(), j["b"].as_u64().unwrap())).collect();
    let occ = |i: usize| h.comps[i].placed[0].0;
    assert_eq!(kinds, [("revolute", 0, occ(0)), ("rigid", occ(0), occ(1)), ("rigid", occ(1), occ(2))]);
    assert!(out["motion_note"].as_str().unwrap().contains("rim turns"));
    // The tire: its section revolved, then the chevrons drawn once and repeated round it.
    let tire = &out["tire"];
    assert_eq!((tire["tread"].clone(), tire["lugs_round"].clone()), (json!("chevrons"), json!(24)));
    let pattern = made(&h, "solid.pattern.circular").into_iter().find(|f| f.name.starts_with("Tire")).unwrap();
    assert_eq!((pattern.args["count"].clone(), pattern.args["features"].clone()), (json!(24), json!(["Tire 85 x 35 lugs"])));
    let lug = h.timeline.iter().find(|f| f.name == "Tire 85 x 35 lugs").unwrap();
    assert_eq!((lug.args["operation"].clone(), lug.args["direction"].clone()), (json!("join"), json!("negative")));
    // Three print faces: rim, tire, insert. The bead grips: 0.3 under the seat, 0.2 back for the
    // printer's compensation.
    assert_eq!(h.args("body.print_face").len(), 3);
    assert_eq!(tire["bead_diameter_mm"], json!(55.8));
    // Without joints the parts are only placed.
    let mut h = Fake::default();
    build(&mut h, "rim", json!({"tire": true, "joints": false, "insert": "printed"})).unwrap();
    assert!(h.joints.is_empty() && h.comps.len() == 3);
    // By default the tire is chambered: no insert, its chambers turned out of it and its spokes
    // repeated round it, and it is held on the rim.
    let mut h = Fake::default();
    let out = build(&mut h, "rim", json!({"tire": true})).unwrap();
    assert_eq!(out["components"], json!(["Rim 55.9 x 30", "Tire 85 x 35"]));
    assert_eq!(out["tire"]["insert"]["type"], json!("chambers"));
    let cut = h.timeline.iter().find(|f| f.name == "Tire 85 x 35 chambers").unwrap();
    assert_eq!((cut.kind.as_str(), cut.args["operation"].clone()), ("solid.revolve", json!("cut")));
    let spokes = made(&h, "solid.pattern.circular").into_iter().find(|f| f.name == "Tire 85 x 35 spokes").unwrap();
    assert_eq!(spokes.args["count"], out["tire"]["insert"]["spokes"]["count"]);
    let kinds: Vec<&str> = h.args("joint.as_built").iter().map(|j| j["type"].as_str().unwrap()).collect();
    assert_eq!((kinds, h.args("body.print_face").len()), (vec!["revolute", "rigid"], 2));
}

#[test]
fn a_beadlock_ring_is_screwed_to_the_rims_face() {
    let mut h = Fake::default();
    let out = build(&mut h, "rim", json!({"beadlock": "ring"})).unwrap();
    assert_eq!(out["components"], json!(["Rim 55.9 x 30", "Beadlock ring 55.9"]));
    let b = &out["beadlock"];
    let screws = b["screws"].as_u64().unwrap();
    assert!((5..=24).contains(&screws), "{b}");
    // The ring lies against the rim's outer face, held on the rim.
    let ring_at = h.placement(h.comps[1].placed[0].0).unwrap();
    assert!((ring_at[11] + num(&b["ring_mm"]["thickness"])).abs() < 1e-9);
    assert_eq!(h.args("joint.as_built").len(), 2);
    // The rim's screw holes and nut pockets, one each per screw; the ring's holes.
    let count = |name: &str| h.timeline.iter().find(|f| f.name == name).unwrap().args["sketch"]["curves"].as_array().unwrap().len() as u64;
    assert_eq!(count("Rim 55.9 x 30 screw holes profile"), screws);
    assert_eq!(count("Rim 55.9 x 30 nut pockets profile"), 6 * screws);
    assert_eq!(count("Beadlock ring 55.9 holes profile"), screws);
    let hardware: Vec<&str> = out["hardware"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    assert_eq!(hardware.len(), 2);
    assert!(hardware[0].starts_with(&format!("{screws} × M2 × ")) && hardware[1] == format!("{screws} × M2 hex nut (ISO 4032)"), "{hardware:?}");
    // Inserts, or screws tapped into the rim, instead of nuts.
    for (fixing, part) in [("insert", "insert holes"), ("tapped", "screw holes")] {
        let mut h = Fake::default();
        let out = build(&mut h, "rim", json!({"beadlock": "ring", "beadlock_fixing": fixing})).unwrap();
        assert!(h.timeline.iter().any(|f| f.name == format!("Rim 55.9 x 30 {part}")), "{fixing}");
        assert!(!h.timeline.iter().any(|f| f.name.ends_with("nut pockets")), "{fixing}");
        assert_eq!(out["beadlock"]["fixing"], json!(fixing));
    }
    // A tire on a beadlock is flush with the face: 0.3 past it, the ring's squeeze.
    let mut h = Fake::default();
    let out = build(&mut h, "rim", json!({"beadlock": "ring", "tire": true, "class": "crawler", "tread": "crawler"})).unwrap();
    let tire_at = h.placement(h.comps[2].placed[0].0).unwrap();
    assert!((tire_at[11] + 0.3).abs() < 1e-9);
    // As wide as the rim, the squeeze and two sidewalls (26.5 + 0.3 + 2.52), to the half millimetre.
    assert_eq!(out["tire"]["width_mm"], json!(29.5));
}

#[test]
fn faces_and_drives() {
    // Holes: round windows; solid: none; a pin drive: a slot, no recess and no bridges.
    let mut h = Fake::default();
    build(&mut h, "rim", json!({"face": "holes", "spokes": 5})).unwrap();
    let holes = h.timeline.iter().find(|f| f.name.ends_with("windows profile")).unwrap();
    assert_eq!(holes.args["sketch"]["curves"].as_array().unwrap().iter().filter(|c| c["type"] == json!("circle")).count(), 5);
    let mut h = Fake::default();
    build(&mut h, "rim", json!({"face": "solid"})).unwrap();
    assert!(!h.timeline.iter().any(|f| f.name.contains("windows")));
    let mut h = Fake::default();
    let out = build(&mut h, "rim", json!({"drive": "pin"})).unwrap();
    assert_eq!(out["drive"]["type"], json!("pin"));
    assert!(h.timeline.iter().any(|f| f.name.ends_with("pin slot")) && !h.timeline.iter().any(|f| f.name.contains("bridge")));
    // A dish needs the hub well inboard: refused centred, built at +12.
    let mut h = Fake::default();
    match build(&mut h, "rim", json!({"face": "dish"})) {
        Err(Failure::Input("offset", why)) => assert!(why.contains("offset of at least"), "{why}"),
        other => panic!("{other:?}"),
    }
    assert!(nothing_built(&h));
    let mut h = Fake::default();
    let out = build(&mut h, "rim", json!({"face": "dish", "offset": 12})).unwrap();
    assert_eq!(out["face"], json!("dish"));
    // Every hex size: its pocket and its nut.
    for (hex, nut) in [("7", "M3"), ("12", "M4"), ("14", "M4"), ("17", "M12 × 1.0"), ("24", "M17 × 1.0")] {
        let mut h = Fake::default();
        let class = if hex == "24" { "monster" } else { "truck" };
        let out = build(&mut h, "rim", json!({"hex": hex, "class": class})).unwrap_or_else(|e| panic!("{hex}: {e:?}"));
        assert_eq!((out["drive"]["hex_mm"].clone(), out["drive"]["wheel_nut"].clone()), (json!(hex.parse::<f64>().unwrap()), json!(nut)));
    }
}

#[test]
fn a_tire_alone_fits_the_rim_its_form_names() {
    let mut h = Fake::default();
    let out = build(&mut h, "tire", json!({"insert": "printed"})).unwrap();
    assert_eq!(out["components"], json!(["Tire 85 x 35", "Tire insert 85 x 35"]));
    assert_eq!((out["fits_rim"]["bead_seat_mm"].clone(), out["tread"].clone()), (json!(55.9), json!("blocks")));
    // Blocks: two rows of diamonds, each drawn once and repeated round the tire, and the chamfers
    // under their tips with them.
    let patterns = made(&h, "solid.pattern.circular");
    assert_eq!(patterns.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Tire 85 x 35 lugs 1 round", "Tire 85 x 35 lugs 2 round", "Tire 85 x 35 lug tips round"]);
    assert!(patterns.iter().all(|p| p.args["count"] == out["lugs_round"]));
    assert_eq!(patterns[2].args["features"], json!(["Tire 85 x 35 lug tip 1", "Tire 85 x 35 lug tip 2"]));
    // The insert is held in the tire.
    assert_eq!(h.args("joint.as_built")[0]["type"], json!("rigid"));
    // Foam: no insert part, its size in the reply; solid: no hollow.
    let mut h = Fake::default();
    let out = build(&mut h, "tire", json!({"insert": "foam", "tread": "slick"})).unwrap();
    assert_eq!(out["components"], json!(["Tire 85 x 35"]));
    assert!(num(&out["insert"]["outside_diameter_mm"]) > num(&out["insert"]["inside_diameter_mm"]));
    assert!(made(&h, "solid.pattern.circular").is_empty(), "a slick has no lugs");
    let mut h = Fake::default();
    let solid = build(&mut h, "tire", json!({"insert": "solid", "tread": "ribs"})).unwrap();
    assert_eq!(solid["insert"]["type"], json!("none"));
    assert!(solid["ribs"].as_u64().unwrap() >= 2);
    // Crawler lugs: two lugs a step.
    let mut h = Fake::default();
    build(&mut h, "tire", json!({"tread": "crawler", "class": "crawler", "lugs": 16})).unwrap();
    let patterns: Vec<_> = made(&h, "solid.pattern.circular").into_iter().filter(|p| p.name.contains(" lug")).collect();
    assert_eq!(patterns.len(), 3, "two lugs a step, and the one from the inner side's tip");
    assert!(patterns.iter().all(|p| p.args["count"] == json!(16)));
    // Its size typed: a larger tire.
    let mut h = Fake::default();
    let out = build(&mut h, "tire", json!({"diameter": 95, "tire_width": 40, "lug_height": 3})).unwrap();
    assert_eq!((out["outside_diameter_mm"].clone(), out["width_mm"].clone(), out["lug_height_mm"].clone()), (json!(95.0), json!(40.0), json!(3.0)));
}

/// A lug is drawn flat, so its top stands past the tire's outside circle towards its ends: the
/// tire is turned round to the outside diameter its reply gives, after its lugs.
#[test]
fn a_lugged_tire_is_turned_round_to_its_outside_diameter() {
    let at = |plane: &Value, p: omicore::outline::P| -> [f64; 3] {
        let v = |k: &str, i: usize| num(&plane["plane"][k][i]);
        let mut q = [0.0; 3];
        for (i, c) in q.iter_mut().enumerate() {
            *c = v("origin", i) + p[0] * v("x_dir", i) + p[1] * v("y_dir", i);
        }
        q
    };
    for params in [json!({"tread": "blocks"}), json!({"tread": "chevrons"}), json!({"tread": "crawler", "class": "crawler"}), json!({"tread": "chevrons", "class": "monster"}), json!({"tread": "blocks", "beadlock": "ring"})] {
        let mut h = Fake::default();
        let out = build(&mut h, "tire", params.clone()).unwrap();
        let tire = out["tire"].as_str().unwrap().to_string();
        let (outside, width) = (num(&out["outside_diameter_mm"]) / 2.0, num(&out["width_mm"]));
        // Each lug as drawn: on a plane past the outside circle, so the turning never touches its
        // top along a line, and reaching past the circle towards its ends.
        let lugs: Vec<&omicore::fake::Feat> = h.timeline.iter().filter(|f| f.kind == "sketch" && f.name.starts_with(&format!("{tire} lugs")) && f.name.ends_with(" profile")).collect();
        assert!(!lugs.is_empty(), "{params}");
        let mut farthest: f64 = 0.0;
        for lug in &lugs {
            let o = &lug.args["plane"]["plane"]["origin"];
            assert!((num(&o[0]).hypot(num(&o[1])) - outside - entries::tire::LUG_LIFT).abs() < 1e-5, "{params}: {}", lug.name);
            for piece in h.sketch(&lug.name).unwrap() {
                for p in piece.sample(0.01) {
                    let q = at(&lug.args["plane"], p);
                    farthest = farthest.max(q[0].hypot(q[1]));
                }
            }
        }
        assert!(farthest > outside + entries::tire::LUG_LIFT + 0.1, "{params}: the lugs reach {farthest:.3}, the circle is {outside}");
        // Then the tire is turned: a revolve cutting away everything past the outside circle, over
        // the whole width, after the last lug's pattern.
        let turned = h.timeline.iter().position(|f| f.name == format!("{tire} turned")).unwrap_or_else(|| panic!("{params}: not turned"));
        let cut = &h.timeline[turned];
        assert_eq!((cut.kind.as_str(), &cut.args["operation"], &cut.args["targets"], &cut.args["axis"]), ("solid.revolve", &json!("cut"), &json!([tire]), &json!("y")), "{params}");
        let last_lug = h.timeline.iter().rposition(|f| f.kind == "solid.pattern.circular" && f.name.starts_with(&format!("{tire} lugs"))).unwrap();
        assert!(turned > last_lug, "{params}");
        let ring: Vec<omicore::outline::P> = h.sketch(&format!("{tire} turned profile")).unwrap().iter().flat_map(|p| p.sample(0.01)).collect();
        let (r0, r1) = ring.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| (lo.min(p[0]), hi.max(p[0])));
        let (z0, z1) = ring.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| (lo.min(p[1]), hi.max(p[1])));
        assert!((r0 - outside).abs() < 1e-9 && r1 > farthest && z0 < 0.0 && z1 > width, "{params}: the turning cuts r {r0}..{r1}, z {z0}..{z1}");
        // The lugs still stand their height out of the band, and reach into it.
        let lug_height = num(&out["lug_height_mm"]);
        for lug in lugs {
            let extrude = h.timeline.iter().find(|f| f.kind == "solid.extrude" && format!("{} profile", f.name) == lug.name).unwrap();
            assert!(num(&extrude.args["distance"]) > entries::tire::LUG_LIFT + lug_height, "{params}");
        }
    }
    // A slick and ribs stand nothing past their circle: nothing to turn.
    for tread in ["slick", "ribs"] {
        let mut h = Fake::default();
        build(&mut h, "tire", json!({"tread": tread})).unwrap();
        assert!(!h.timeline.iter().any(|f| f.name.ends_with(" turned")), "{tread}");
    }
}

/// A wheel adaptor holds its wheel with a screw into the hex's end, under a washer that must span
/// the wheel's centre hole: the axle's clearance hole for the hex's wheel nut, 13 mm on a 17 mm hex
/// (an M12's) and 18 on a 24 (an M17's), which a plain M5 or M6 washer falls through.
#[test]
fn a_wheel_adaptors_washer_spans_its_wheels_centre_hole() {
    use omicore::hardware::Size;
    for (hex, class, screw, kind) in [("7", "truck", Size::M2, "ISO 7089"), ("12", "truck", Size::M4, "ISO 7089"), ("14", "truck", Size::M4, "ISO 7089"), ("17", "truck", Size::M5, "fender washer"), ("24", "monster", Size::M6, "fender washer")] {
        // The rim for that hex: its centre hole as drawn, and the wheel nut's recess round it.
        let mut h = Fake::default();
        let rim = build(&mut h, "rim", json!({"hex": hex, "class": class})).unwrap();
        let (hole, recess) = (num(&rim["drive"]["axle_hole_mm"]), num(&rim["drive"]["nut_recess_mm"]["diameter"]));
        let mut h = Fake::default();
        let out = build(&mut h, "hub", json!({"style": "adaptor", "hex": hex})).unwrap();
        assert_eq!(out["wheel_screw"]["size"], json!(screw.name()), "{hex}");
        let washer = &out["wheel_screw"]["washer"];
        let (inside, outside) = (num(&washer["inside_mm"]), num(&washer["outside_mm"]));
        // It spans the hole with a ring of 0.75 mm at least each side, lies in the nut's recess,
        // and the screw passes it.
        assert!(outside >= hole + 1.5 && outside <= recess && inside > screw.diameter(), "{hex}: a {inside} × {outside} washer over a {hole} mm hole in a {recess} mm recess");
        assert_eq!(washer["kind"], json!(kind), "{hex}");
        let hardware: Vec<&str> = out["hardware"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
        let line = format!("{} mm centre hole", entries::short(num(&washer["spans_mm"])));
        assert!(hardware.iter().any(|l| l.starts_with(&format!("1 × {} ", screw.name())) && l.contains("washer") && l.contains(&line)), "{hex}: {hardware:?}");
    }
    // The 17 mm hex's M5 takes a 20 mm fender washer: a plain one's 10 mm would fall through its
    // 13 mm hole, and a large one's 15 barely bear on it. The 24's M6 a 25 mm one.
    assert_eq!(entries::hub::washer(Size::M5, 13.0), (5.3, 20.0, "fender washer", 1.5));
    assert_eq!(entries::hub::washer(Size::M6, 18.0), (6.4, 25.0, "fender washer", 1.6));
    assert_eq!(entries::hub::washer(Size::M4, 4.3), (4.3, 9.0, "ISO 7089", 0.8));
}

/// An adaptor's wheel screw goes through its washer and the wheel's own hub before it reaches the
/// hex: on the 1/10 buggy rim's 12 mm hex the hub under the pocket is 15 - 4 - 3 = 8 mm, the
/// washer 0.8, so an M4 × 16 holds 7.2 mm of thread in the 8 mm hole, where the M4 × 10 it was
/// listed as before would not have reached the hex.
#[test]
fn an_adaptors_wheel_screw_reaches_through_the_wheels_hub() {
    use omicore::hardware::Size;
    // The defaults: the rim the form's defaults make, under its pocket.
    let mut h = Fake::default();
    let rim = build(&mut h, "rim", json!({})).unwrap();
    let under = num(&rim["hub_face_from_outer_face_mm"]) - num(&rim["drive"]["pocket_depth_mm"]) - num(&rim["drive"]["nut_recess_mm"]["depth"]);
    assert_eq!(under, 8.0);
    let mut h = Fake::default();
    let out = build(&mut h, "hub", json!({"style": "adaptor"})).unwrap();
    let ws = &out["wheel_screw"];
    assert_eq!((ws["size"].clone(), ws["length_mm"].clone(), ws["wheel_hub_mm"].clone(), ws["thread_depth_mm"].clone()), (json!("M4"), json!(16.0), json!(8.0), json!(8.0)));
    assert!((num(&ws["thread_engaged_mm"]) - 7.2).abs() < 1e-9, "{ws}");
    let hardware = out["hardware"].as_array().unwrap();
    assert!(hardware.iter().any(|l| l.as_str().unwrap().starts_with("1 × M4 × 16 socket head screw")), "{hardware:?}");
    // Every hex's hub is a rim's: the 7 mm's the micro crawler's (no room for the nut's recess),
    // the 14 mm's the 1/10 buggy's, the 24 mm's the 1/8 buggy's.
    let ctx = entries::Ctx::defaults();
    let hubs: Vec<Option<f64>> = [7.0, 12.0, 14.0, 17.0, 24.0].into_iter().map(|af| entries::hub::rim_hub(af, &ctx)).collect();
    assert_eq!(hubs, [Some(3.0), Some(8.0), Some(7.5), Some(11.5), Some(9.0)]);
    // Every hex's: a screw sold, through the washer and the hub, holding 1.5 d to 2 d of thread
    // when the 2 d hole takes one, else in a hole deepened to it.
    for hex in ["7", "12", "14", "17", "24"] {
        for hub in [0.0, 3.0, 11.5, 25.0] {
            let mut h = Fake::default();
            let out = match build(&mut h, "hub", json!({"style": "adaptor", "hex": hex, "wheel_hub": hub})) {
                Ok(out) => out,
                Err(e) => {
                    // The 7 mm hex's M2 is sold up to 20 mm: through a 25 mm hub, none reaches.
                    assert_eq!((hex, hub), ("7", 25.0), "{e:?}");
                    assert_eq!(entries::hub::wheel_screw_length(Size::M2, 0.3, hub, 4.0), None);
                    continue;
                }
            };
            let ws = &out["wheel_screw"];
            let d = Size::from_name(ws["size"].as_str().unwrap()).unwrap().diameter();
            let washer = entries::hub::washer(Size::from_name(ws["size"].as_str().unwrap()).unwrap(), num(&ws["washer"]["spans_mm"])).3;
            let (length, under, engaged, depth) = (num(&ws["length_mm"]), num(&ws["wheel_hub_mm"]), num(&ws["thread_engaged_mm"]), num(&ws["thread_depth_mm"]));
            if hub > 0.0 {
                assert_eq!(under, hub, "{hex}");
            }
            assert!((length - washer - under - engaged).abs() < 1e-9, "{hex} {hub}: {ws}");
            // It stops half a millimetre short of the hole's end, and is sold in its length.
            assert!(engaged >= 1.5 * d - 1e-9 && engaged <= depth - 0.5 + 1e-9, "{hex} {hub}: {ws}");
            assert!(length <= 10.0 * d + 1e-9, "{hex} {hub}: {ws}");
            assert!(depth >= 2.0 * d - 1e-9 && (depth <= 2.0 * d + 1e-9 || depth <= engaged + 0.5 + 0.2 + 1e-9), "{hex} {hub}: {ws}");
        }
    }
    // No screw sold reaches through a hub that thick: none is listed, and nothing is built.
    assert_eq!(entries::hub::wheel_screw_length(Size::M4, 0.8, 70.0, 8.0), None);
    // A 17 mm hex's on the 1/8 buggy rim: 21 - 5.5 - 4 = 11.5 under a 1.5 mm fender washer; the
    // M5 × 20 that would end in its 10 mm hole holds 7 mm, under 1.5 d, so it takes an M5 × 25 and
    // its hole is deepened to 12.5.
    assert_eq!(entries::hub::wheel_screw_length(Size::M5, 1.5, 11.5, 10.0), Some((25.0, 12.5)));
    let mut h = Fake::default();
    let out = build(&mut h, "hub", json!({"style": "adaptor", "hex": "17"})).unwrap();
    assert_eq!((out["wheel_screw"]["length_mm"].clone(), out["wheel_screw"]["wheel_hub_mm"].clone(), out["wheel_screw"]["thread_depth_mm"].clone()), (json!(25.0), json!(11.5), json!(12.6)));
}

#[test]
fn hubs_of_every_style() {
    // Pinned, with its printed pin lying in the slot, held on the hub.
    let mut h = Fake::default();
    let out = build(&mut h, "hub", json!({})).unwrap();
    assert_eq!(out["components"], json!(["Hex hub 12 x 6", "Hub pin 2 x 10"]));
    assert_eq!((out["pin_slot_mm"]["depth"].clone(), out["pin_slot_mm"]["width"].clone()), (json!(2.2), json!(2.35)));
    let foot = made(&h, "solid.extrude")[0];
    assert_eq!((foot.args["taper"].clone(), foot.args["operation"].clone()), (json!("45 deg"), json!("new")));
    let pin_at = h.placement(h.comps[1].placed[0].0).unwrap();
    assert!((pin_at[11] - (6.0 - 2.2)).abs() < 1e-9, "on the slot's floor: {pin_at:?}");
    assert_eq!(h.args("joint.as_built").len(), 1);
    // A steel pin is bought.
    let mut h = Fake::default();
    let out = build(&mut h, "hub", json!({"pin": "steel"})).unwrap();
    assert_eq!(out["components"], json!(["Hex hub 12 x 6"]));
    assert_eq!(out["hardware"], json!(["1 × steel pin Ø2 × 10"]));
    // A clamp: a slit, the screw's hole, its head's counterbore and a nut's pocket or its thread.
    for (nut, last) in [("tapped", "screw thread"), ("nut", "screw clearance")] {
        let mut h = Fake::default();
        let out = build(&mut h, "hub", json!({"style": "clamp", "nut": nut})).unwrap();
        let names: Vec<&str> = made(&h, "solid.extrude").iter().map(|f| f.name.as_str()).collect();
        assert!(names.iter().any(|n| n.ends_with("slit")) && names.iter().any(|n| n.ends_with(last)), "{names:?}");
        assert_eq!(out["screw"]["size"], json!("M3"));
        assert!(out["collar_mm"]["diameter"].as_f64().unwrap() > 12.0 / 3f64.sqrt() * 2.0);
    }
    // A set screw on a D shaft; with a nut, a slot from the collar's top.
    let mut h = Fake::default();
    let out = build(&mut h, "hub", json!({"style": "setscrew", "bore_shape": "d", "nut": "nut"})).unwrap();
    assert!(made(&h, "solid.extrude").iter().any(|f| f.name.ends_with("nut slot")));
    assert_eq!(out["bore"]["shape"], json!("d"));
    // An adaptor: bored from its ends, its wheel's screw ending in a cone.
    let mut h = Fake::default();
    let out = build(&mut h, "hub", json!({"style": "adaptor"})).unwrap();
    assert_eq!((out["shaft_mm"].clone(), out["wheel_screw"]["size"].clone()), (json!(6.0), json!("M4")));
    let cone = made(&h, "solid.extrude").into_iter().find(|f| f.name.ends_with("wheel screw end")).unwrap();
    assert_eq!(cone.args["taper"], json!("-45 deg"));
    assert!(num(&out["wheel_screw"]["shaft_bore_depth_mm"]) >= 1.6 * 6.0 - 1e-9);
    // A hex thicker than the floor over its wheel screw takes the shaft's bore into it, inside its
    // flats; a bore that would cut them is refused, and the refusal says where it enters.
    let mut h = Fake::default();
    let out = build(&mut h, "hub", json!({"style": "adaptor", "thickness": 12})).unwrap();
    let from: f64 = h.timeline.iter().find(|f| f.name == "Wheel adaptor 12 x 12 shaft bore profile").unwrap().args["plane"]["distance"].as_str().unwrap().parse().unwrap();
    assert!(from < 12.0 && num(&out["bore"]["drawn_mm"]) / 2.0 < 0.9 * 6.0, "{from}");
    let mut h = Fake::default();
    match build(&mut h, "hub", json!({"style": "adaptor", "thickness": 12, "bore": 12})) {
        Err(Failure::Input("bore", why)) => assert!(why.contains("12 mm hex's flats") && why.contains("to 10.83 mm from the hex's end"), "{why}"),
        other => panic!("{other:?}"),
    }
    // A clamp's and a set screw's bore runs through their hex: its flats leave it a wall too.
    for style in ["clamp", "setscrew"] {
        let mut h = Fake::default();
        match build(&mut h, "hub", json!({"style": style, "bore": 10.6})) {
            Err(Failure::Input("bore", why)) => assert!(why.contains("hex's flats"), "{style}: {why}"),
            other => panic!("{style}: {other:?}"),
        }
    }
    // Free-turning: on a bushing, or on two bearings with the lower seat bridged.
    let mut h = Fake::default();
    let out = build(&mut h, "hub", json!({"style": "free", "bearing": "ball", "thickness": 7})).unwrap();
    assert_eq!(out["bearings"]["bearing"], json!("MR85"));
    assert_eq!(made(&h, "solid.extrude").iter().filter(|f| f.name.contains("seat bridge")).count(), 4);
    let mut h = Fake::default();
    let out = build(&mut h, "hub", json!({"style": "free"})).unwrap();
    assert!(out.get("bearings").is_none());
    assert!((num(&out["bore"]["drawn_mm"]) - (5.0 + 0.35 + 0.2)).abs() < 1e-9, "a sliding fit");
}

/// A collar is wider than the hex under it, which prints first: it stands on a cone from just
/// inside the hex's flats, its side leaning as the slopes do, so nothing of it overhangs flat; its
/// screw, its nut and their holes go across it above the cone; the bore runs on through the cone.
#[test]
fn a_collar_stands_on_a_cone_from_its_hex() {
    use omicore::outline::Piece;
    for (layer, lean) in [(None, 45.0), (Some("0.28 mm"), 0.75f64.atan().to_degrees())] {
        for params in [json!({"style": "clamp"}), json!({"style": "clamp", "nut": "nut"}), json!({"style": "setscrew"}), json!({"style": "setscrew", "nut": "nut", "bore_shape": "d"}), json!({"style": "adaptor"}), json!({"style": "clamp", "hex": "17"}), json!({"style": "adaptor", "hex": "24"})] {
            let mut h = Fake::default();
            if let Some(layer) = layer {
                h.set_param("print_layer", layer, "mm");
            }
            let out = build(&mut h, "hub", params.clone()).unwrap();
            let hub = out["body"].as_str().unwrap().to_string();
            let (af, t) = (num(&out["hex_mm"]), num(&out["thickness_mm"]));
            let feature = |name: &str| h.timeline.iter().find(|f| f.name == format!("{hub} {name}")).unwrap_or_else(|| panic!("{params}: no {name}"));
            // On the hex's top, a circle just inside its flats (touching them would be a fragile
            // boolean), tapered out at the lean.
            let cone = feature("collar cone");
            assert_eq!((&cone.args["operation"], cone.args["taper"].as_str().unwrap().strip_suffix(" deg").map(|a| a.parse::<f64>().unwrap())), (&json!("join"), Some((lean * 1e6).round() / 1e6)), "{params}");
            assert_eq!(feature("collar cone profile").args["plane"]["distance"], json!(format!("{t}")));
            let foot = af / 2.0 - entries::hub::CONE_INSET;
            assert_eq!(h.sketch(&format!("{hub} collar cone profile")).unwrap(), vec![Piece::Circle { c: [0.0, 0.0], r: entries::round(foot) }]);
            assert!(foot < af / 2.0 - 0.05);
            // It reaches the collar's radius where the collar's cylinder starts.
            let rise = num(&cone.args["distance"]);
            let radius = num(&out["collar_mm"]["diameter"]) / 2.0;
            assert!((foot + rise * lean.to_radians().tan() - radius).abs() < 1e-5 && (num(&out["collar_mm"]["cone"]) - rise).abs() < 1e-9, "{params}: {}", out["collar_mm"]);
            let from: f64 = feature("collar profile").args["plane"]["distance"].as_str().unwrap().parse().unwrap();
            assert!((from - t - rise).abs() < 1e-6, "{params}");
            assert!((num(&feature("collar").args["distance"]) + rise - num(&out["collar_mm"]["length"])).abs() < 1e-6);
            // The screw, its head, its thread and its nut lie across the cylinder, above the cone.
            let top = t + num(&out["collar_mm"]["length"]);
            let mut crossing = 0;
            for name in ["screw hole", "screw head", "screw thread", "screw clearance", "nut pocket", "set screw hole", "set screw thread"] {
                if let Some(drawn) = h.sketch(&format!("{hub} {name} profile")) {
                    let heights: Vec<f64> = drawn.iter().flat_map(|p| p.sample(0.01)).map(|p| p[1]).collect();
                    let (lo, hi) = (heights.iter().copied().fold(f64::MAX, f64::min), heights.iter().copied().fold(f64::MIN, f64::max));
                    assert!(lo >= t + rise - 1e-6 && hi <= top + 1e-6, "{params}: the {name} runs from {lo:.2} to {hi:.2}, and the cone rises to {:.2}", t + rise);
                    crossing += 1;
                }
            }
            assert!(crossing >= 1, "{params}");
            if let Some(slot) = h.timeline.iter().find(|f| f.name == format!("{hub} nut slot profile")) {
                let bottom: f64 = slot.args["plane"]["distance"].as_str().unwrap().parse().unwrap();
                assert!(bottom >= t + rise - 1e-6, "{params}: the nut's slot starts at {bottom}");
            }
            // The bore goes on through the cone, but in an adaptor, bored from its ends.
            let bore = h.timeline.iter().find(|f| f.name == format!("{hub} collar cone bore"));
            assert_eq!(bore.is_some(), params["style"] != json!("adaptor"), "{params}");
            if let Some(bore) = bore {
                assert_eq!((&bore.args["operation"], feature("collar cone bore profile").args["plane"]["distance"].clone()), (&json!("cut"), json!(format!("{t}"))));
                assert!(num(&bore.args["distance"]) > rise);
                assert_eq!(h.sketch(&format!("{hub} collar cone bore profile")), h.sketch(&format!("{hub} collar profile")).map(|collar| collar[1..].to_vec()), "{params}: the bore as the collar has it");
            }
        }
    }
    // A collar typed too short to hold its screw over the cone is refused by its length.
    let mut h = Fake::default();
    match build(&mut h, "hub", json!({"style": "clamp", "collar": 9})) {
        Err(Failure::Input("collar", why)) => assert!(why.contains("cone"), "{why}"),
        other => panic!("{other:?}"),
    }
    assert!(nothing_built(&h));
}

/// A hub's holes across its collar lean no further from vertical than the printer's overhang limit
/// lets them, 45° at most, else a quarter degree inside it (36.6° on 0.28 mm layers of 0.42 mm
/// lines, 34.75° where a profile says 35°),
/// and a screw's clearance hole ends no higher than the roof of the counterbore or the nut's pocket
/// it runs into, so it never splits that roof into two shelves; an adaptor's wheel screw ends in a
/// cone that leans so too, under the shaft's bore. At 45° every hole is as main drew it.
/// The most host calls a clamping, set-screw or adaptor hub takes on any profile and hex.
const MOST_HUB_CALLS: usize = 30;

#[test]
fn a_hubs_holes_lean_as_the_printer_lets_them() {
    use omicore::outline::Piece;
    let profiles: [(&str, &[(&str, &str, &str)], f64); 4] = [
        ("0.2 mm layers", &[], 45.0),
        ("0.28 mm layers", &[("print_layer", "0.28 mm", "mm")], 0.75f64.atan().to_degrees()),
        ("a 35° limit", &[("print_overhang", "35 deg", "deg")], 35.0),
        ("0.32 mm layers", &[("print_layer", "0.32 mm", "mm")], 35.0),
    ];
    let mut cases = 0;
    let mut most_calls = 0;
    for (what, params, lean) in profiles {
        for hex in ["7", "12", "17", "24"] {
            for style in [json!({"style": "clamp"}), json!({"style": "clamp", "nut": "nut"}), json!({"style": "setscrew"}), json!({"style": "setscrew", "nut": "nut"}), json!({"style": "adaptor"}), json!({"style": "adaptor", "nut": "nut"})] {
                let mut input = style.clone();
                input["hex"] = json!(hex);
                let mut h = Fake::default();
                for (k, v, u) in params {
                    h.set_param(k, v, u);
                }
                let Ok(out) = build(&mut h, "hub", input.clone()) else { continue };
                cases += 1;
                most_calls = most_calls.max(h.calls.len() + 2);
                let hub = out["body"].as_str().unwrap().to_string();
                let drawn = |name: &str| h.sketch(&format!("{hub} {name} profile"));
                let top = |pieces: &[Piece]| pieces.iter().flat_map(|p| p.sample(0.01)).map(|p| p[1]).fold(f64::MIN, f64::max);
                // The teardrops a quarter degree inside a limit under 45°: a flat side at the limit
                // itself reads past it once meshed.
                let tear = if lean < 45.0 { lean - entries::hub::HOLE_LEAN_INSIDE } else { 45.0 };
                for name in ["screw hole", "screw head", "screw clearance", "set screw hole"] {
                    let Some(pieces) = drawn(name) else { continue };
                    for piece in &pieces {
                        let Piece::Line(pts) = piece else { continue };
                        for w in pts.windows(2) {
                            let (dx, dy) = ((w[1][0] - w[0][0]).abs(), (w[1][1] - w[0][1]).abs());
                            if dx > 1e-6 && dy > 1e-6 {
                                let leans = dx.atan2(dy).to_degrees();
                                assert!(leans <= tear + 1e-3, "{what}, {input}: the {name}'s side leans {leans:.2}°, past {tear:.2}°");
                                assert!(leans >= tear - 1e-3, "{what}, {input}: the {name}'s side leans {leans:.2}°, short of {tear:.2}°: steeper than it needs");
                            }
                        }
                    }
                }
                // The clearance hole's top stays under the roof of the void it runs into.
                if let (Some(hole), Some(head)) = (drawn("screw hole"), drawn("screw head")) {
                    assert!(top(&hole) <= top(&head) + 1e-6, "{what}, {input}: the screw's hole rises to {:.3}, its head's counterbore to {:.3}", top(&hole), top(&head));
                }
                if let (Some(hole), Some(pocket)) = (drawn("screw clearance"), drawn("nut pocket")) {
                    assert!(top(&hole) <= top(&pocket) + 1e-6, "{what}, {input}: the screw's clearance rises to {:.3}, the nut's pocket to {:.3}", top(&hole), top(&pocket));
                }
                // An adaptor's wheel screw ends in a cone leaning so, its tip under the shaft's bore.
                if let Some(cone) = h.timeline.iter().find(|f| f.name == format!("{hub} wheel screw end")) {
                    assert_eq!(cone.args["taper"], json!(format!("-{} deg", entries::round(lean))), "{what}, {input}");
                    let from: f64 = h.timeline.iter().find(|f| f.name == format!("{hub} wheel screw end profile")).unwrap().args["plane"]["distance"].as_str().unwrap().parse().unwrap();
                    let floor: f64 = h.timeline.iter().find(|f| f.name == format!("{hub} shaft bore profile")).unwrap().args["plane"]["distance"].as_str().unwrap().parse().unwrap();
                    let tip = from + num(&cone.args["distance"]);
                    let layer = if what.starts_with("0.28") { 0.28 } else if what.starts_with("0.32") { 0.32 } else { 0.2 };
                    assert!(tip <= floor - 2.0 * layer + 1e-6, "{what}, {input}: the cone's tip at {tip:.3}, the bore's floor at {floor:.3}");
                    // Its flat top, if any, a small bridge.
                    let flat = num(&h.sketch(&format!("{hub} wheel screw end profile")).map(|p| json!(match p[0] { Piece::Circle { r, .. } => r, _ => 0.0 })).unwrap()) - num(&cone.args["distance"]) * lean.to_radians().tan();
                    assert!((0.0..=1.0).contains(&flat), "{what}, {input}: the cone's top {flat:.3} mm in radius");
                }
            }
        }
    }
    assert!(cases >= 60, "{cases}");
    // The most host calls any of them takes, its two progress reports counted: pinned, far under 256.
    println!("most host calls: {most_calls}");
    assert!(most_calls <= MOST_HUB_CALLS, "{most_calls}");
}

/// A set screw's hole runs 0.3 mm past where the bore's edge meets it across its whole width, so it
/// leaves no crescent of skin beside it where a round bore curves away (a 24 mm hex's M5 into a 12
/// mm bore left one 0.02 mm thick), its thread never shorter than main's; and on a steep profile its
/// clearance, with a nut, stays a layer under the collar's top. On numbers, from the bore the reply
/// gives and the sketches and extrudes the fake recorded, over the hexes, bores and profiles.
#[test]
fn a_set_screws_hole_runs_into_the_bore_across_its_whole_width() {
    use omicore::bore::Shape;
    use omicore::outline::Piece;
    let profiles: [(&[(&str, &str, &str)], f64); 4] = [(&[], 0.2), (&[("print_layer", "0.28 mm", "mm")], 0.28), (&[("print_overhang", "35 deg", "deg")], 0.2), (&[("print_overhang", "20 deg", "deg")], 0.2)];
    // The inputs main refused, the only ones that may fail here, each on every profile and either
    // nut, (style, hex, bore shape, a typed 3 mm bore): a 7 mm hex has no room for its own square
    // or keyway bore's mouth on the bed (an adaptor has no bore through).
    const MAIN_FAILS: [(&str, &str, &str, bool); 4] = [("setscrew", "7", "square", false), ("clamp", "7", "square", false), ("setscrew", "7", "keyway", false), ("clamp", "7", "keyway", false)];
    let mut failed: Vec<(&str, &str, &str, bool)> = Vec::new();
    let mut drops: Vec<(f64, String, bool, String)> = Vec::new();
    let mut cases = 0;
    let mut round_cases = 0;
    let mut built = 0;
    for (params, layer) in profiles {
        for hex in ["7", "12", "14", "17", "24"] {
            for (shape, kind) in [("round", Shape::Round), ("d", Shape::D), ("double_d", Shape::DoubleD), ("hex", Shape::Hex), ("square", Shape::Square), ("keyway", Shape::Keyway)] {
                for nut in ["tapped", "nut"] {
                    for style in ["setscrew", "adaptor", "clamp"] {
                      // The hex's own bore, and a typed 3 mm one: a small bore leaves the collar
                      // shortest over the screw.
                      for typed in [None, Some(3.0)] {
                        let mut input = json!({"style": style, "hex": hex, "bore_shape": shape, "nut": nut});
                        if let Some(d) = typed {
                            input["bore"] = json!(d);
                        }
                        let typed_key = typed.is_some();
                        let mut h = Fake::default();
                        for (k, v, u) in params {
                            h.set_param(k, v, u);
                        }
                        let key = (style, hex, shape, typed_key);
                        let out = match build(&mut h, "hub", input.clone()) {
                            Ok(out) => out,
                            Err(e) => {
                                assert!(MAIN_FAILS.contains(&key), "layer {layer} {params:?} {input}: main built it, here it fails: {e:?}");
                                failed.push(key);
                                continue;
                            }
                        };
                        assert!(!MAIN_FAILS.contains(&key), "layer {layer} {params:?} {input} builds: take it off main's failures");
                        built += 1;
                        // No line a hair off square to the axes: SolidCraft builds such a face (a
                        // teardrop's plumb side turned 5e-7 rad by an arc's end moved onto its circle)
                        // and fails the next cut across it, "the radial sector search at a common edge
                        // found no face use", as main did on a clamping hub with a hexagon bore.
                        for f in h.timeline.iter().filter(|f| f.kind == "sketch") {
                            for piece in h.sketch(&f.name).unwrap() {
                                let Piece::Line(pts) = piece else { continue };
                                for w in pts.windows(2) {
                                    let (dx, dy) = ((w[1][0] - w[0][0]).abs(), (w[1][1] - w[0][1]).abs());
                                    assert!(!(dx > 0.0 && dx < 1e-6 && dy > 1e-3) && !(dy > 0.0 && dy < 1e-6 && dx > 1e-3), "layer {layer} {params:?} {input}: `{}` has a line {:?} a hair off square", f.name, w);
                                }
                            }
                        }
                        let hub = out["body"].as_str().unwrap().to_string();
                        let feature = format!("{hub} {}", if nut == "nut" { "set screw hole" } else { "set screw thread" });
                        let Some(cut) = h.timeline.iter().find(|f| f.name == feature) else { continue };
                        cases += 1;
                        // Drawn facing -Y, `from` out from the axis.
                        let from = -num(&h.timeline.iter().find(|f| f.name == format!("{feature} profile")).unwrap().args["plane"]["plane"]["origin"][1]);
                        let depth = num(&cut.args["distance"]);
                        let drawn = h.sketch(&format!("{feature} profile")).unwrap();
                        let pts: Vec<[f64; 2]> = drawn.iter().flat_map(|p| p.sample(0.005)).collect();
                        let half = pts.iter().map(|p| p[0].abs()).fold(0.0, f64::max);
                        let b = &out["bore"];
                        let r = num(&b["drawn_mm"]) / 2.0;
                        let what = format!("layer {layer} {params:?} {input}");
                        // The bore as the hub built it: the shaft's bore of an adaptor, or the inner
                        // loop of the hex's profile (the pieces well inside its flats), densified to
                        // 0.005 mm. The screw comes along -Y.
                        let af: f64 = hex.parse().unwrap();
                        let bore_sketch = if style == "adaptor" { format!("{hub} shaft bore profile") } else { format!("{hub} profile") };
                        let mut edge: Vec<[f64; 2]> = Vec::new();
                        for piece in h.sketch(&bore_sketch).unwrap() {
                            let mut s = piece.sample(0.005);
                            if style != "adaptor" && s.iter().any(|p| p[0].hypot(p[1]) > 0.45 * af) {
                                continue;
                            }
                            if matches!(piece, Piece::Closed(_) | Piece::Circle { .. }) {
                                s.push(s[0]);
                            }
                            for w in s.windows(2) {
                                let n = ((w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]) / 0.005).ceil().max(1.0) as usize;
                                edge.extend((0..=n).map(|k| {
                                    let t = k as f64 / n as f64;
                                    [w[0][0] + t * (w[1][0] - w[0][0]), w[0][1] + t * (w[1][1] - w[0][1])]
                                }));
                            }
                        }
                        assert!(!edge.is_empty(), "{what}: no bore in `{bore_sketch}`");
                        // The bore's edge across |x| <= w, its nearest point to the axis on the -Y side.
                        let across = |w: f64| edge.iter().filter(|p| p[1] < 0.0 && p[0].abs() <= w + 1e-9).map(|p| -p[1]).fold(f64::INFINITY, f64::min);
                        let ahead = across(0.0025);
                        let end = from - depth;
                        // Never at or past the axis, and never shorter than main's, which stopped
                        // 0.3 mm past the wall straight ahead.
                        assert!(end > 0.05, "{what}: the hole ends {end:.3} from the axis");
                        assert!(end <= ahead - 0.3 + 0.005, "{what}: the hole ends {end:.3} from the axis, the wall ahead at {ahead:.3}");
                        match kind {
                            // A round bore and a D's curving away beside the hole: it runs 0.3 mm past
                            // the edge across its width (0.9 of the bore's radius at most), so no
                            // crescent of skin is left there, and not 0.01 mm more.
                            Shape::Round | Shape::D | Shape::DoubleD => {
                                let least = across(half.min(0.9 * r));
                                assert!(end <= least - 0.3 + 1e-6 && least - end - 0.3 < 0.01, "{what}: the hole ends {end:.3} from the axis, the bore's edge across it {least:.3}");
                                if kind == Shape::Round {
                                    round_cases += 1;
                                    let w = half.min(0.9 * r);
                                    // Read on the edge's points 0.005 mm apart: off by up to that
                                    // times the circle's slope there.
                                    let chord = (r * r - w * w).sqrt();
                                    assert!((least - chord).abs() < 0.003 + 0.005 * w / chord, "{what}: {least:.3} against √(R² - r²) {chord:.3}");
                                }
                            }
                            // A hexagon's or square's flat, a keyway's slot: as main, 0.3 mm past the
                            // wall ahead, the corners beside it left to the shaft and the key.
                            _ => {
                                assert!((end - (ahead - 0.3)).abs() < 0.005, "{what}: the hole ends {end:.3} from the axis, main's {:.3}", ahead - 0.3);
                                if kind == Shape::Keyway {
                                    // The key's faces, the slot's sides from the round bore out, keep
                                    // their material under the hole's end.
                                    assert!(end - r > 0.1, "{what}: {:.3} mm of the key's faces left", end - r);
                                }
                            }
                        }
                        // A set-screw hub's hexagon or square bore opens on the bed as itself, the
                        // foot's inner loop a polygon as far out of the bore's flats all round.
                        if style == "setscrew" && matches!(kind, Shape::Hex | Shape::Square) {
                            let foot = h.sketch(&format!("{hub} foot profile")).unwrap();
                            assert!(!foot.iter().any(|p| matches!(p, Piece::Circle { .. } | Piece::Arc { .. })), "{what}: {foot:?}");
                            let apothem = num(&b["drawn_mm"]) / 2.0;
                            // Each side's nearest point to the axis.
                            let nearest = |a: [f64; 2], c: [f64; 2]| {
                                let d = [c[0] - a[0], c[1] - a[1]];
                                let t = (-(a[0] * d[0] + a[1] * d[1]) / (d[0] * d[0] + d[1] * d[1])).clamp(0.0, 1.0);
                                (a[0] + t * d[0]).hypot(a[1] + t * d[1])
                            };
                            let mut inner: Vec<f64> = foot.iter().flat_map(|p| p.sample(0.005).windows(2).map(|w| nearest(w[0], w[1])).collect::<Vec<_>>()).collect();
                            inner.sort_by(f64::total_cmp);
                            inner.truncate(if kind == Shape::Hex { 6 } else { 4 });
                            let ce = inner.iter().copied().fold(f64::MAX, f64::min) - apothem;
                            assert!(ce > 0.1 && ce < 1.0 && inner.iter().all(|r| (r - apothem - ce).abs() < 1e-5), "{what}: the mouth's sides {inner:?} out of the bore's flats {apothem:.3}");
                        }
                        // A clearance for a nut stays a layer under the collar's top.
                        if nut == "nut" {
                            let top = num(&out["thickness_mm"]) + num(&out["collar_mm"]["length"]);
                            let rise = pts.iter().map(|p| p[1]).fold(f64::MIN, f64::max);
                            assert!(rise <= top - layer + 1e-6, "{what}: the hole rises to {rise:.3}, the collar's top at {top:.3}");
                        }
                        // A screw that comes down from the collar's middle says so, in millimetres.
                        let drop = out["set_screw"].get("drop_mm").map(num);
                        let said = out["warnings"].as_array().into_iter().flatten().filter_map(Value::as_str).find(|w| w.contains("under the collar's middle")).map(str::to_owned);
                        match (drop, &said) {
                            (None, None) => {}
                            (Some(d), Some(w)) => {
                                assert!(d > 0.0 && w.contains(&format!("{d:.2} mm")), "{what}: {d} against {w}");
                                drops.push((d, format!("{params:?}"), typed_key, what.clone()));
                            }
                            other => panic!("{what}: the drop and its note go together: {other:?}"),
                        }
                      }
                    }
                }
            }
        }
    }
    for key in MAIN_FAILS {
        assert!(failed.contains(&key), "{key:?} builds: take it off main's failures");
    }
    // The worst drop for each profile, the hex's own bore and a typed 3 mm one (the README's table).
    drops.sort_by(|a, b| b.0.total_cmp(&a.0));
    for profile in profiles.map(|p| format!("{:?}", p.0)) {
        for typed in [false, true] {
            if let Some(d) = drops.iter().find(|d| d.1 == profile && d.2 == typed) {
                println!("worst drop {:.2} mm: {}", d.0, d.3);
            }
        }
    }
    println!("built {built}, refused {} as main, set screws measured {cases}", failed.len());
    assert!(cases >= 200 && round_cases >= 40 && built >= 900, "{cases} {round_cases} {built}");
}

/// The review of PR #102, on numbers from what the fake recorded:
/// - a limit of exactly 45° draws main's hub (the quarter degree inside the limit is for limits
///   under 45°);
/// - a set screw's clearance for its nut never rises within a layer of the collar's top: a collar
///   left at 0 grows by what is missing (a 14 mm adaptor with a 3 mm bore on 0.28 mm layers rose
///   0.12 mm through it on main), a typed one keeps its length and the reply gives the number;
/// - an adaptor keeps a floor of two layers, 0.6 mm at least, over its wheel screw's cone;
/// - a hexagon or square bore's print face lies outside the polygon mouth's corners.
#[test]
fn a_hubs_screws_and_floors_keep_their_margins_on_every_profile() {
    // 45° against the default profile (46.4°): the same features, the same sketches.
    for input in [json!({"style": "clamp"}), json!({"style": "setscrew", "nut": "nut", "hex": "24"}), json!({"style": "adaptor", "nut": "nut", "hex": "17", "bore": 3})] {
        let mut a = Fake::default();
        let mut b = Fake::default();
        b.set_param("print_overhang", "45 deg", "deg");
        build(&mut a, "hub", input.clone()).unwrap();
        build(&mut b, "hub", input.clone()).unwrap();
        let feats = |h: &Fake| h.timeline.iter().map(|f| (f.name.clone(), f.args.clone())).collect::<Vec<_>>();
        assert_eq!(feats(&a), feats(&b), "{input}: a 45° limit draws the default profile's hub");
    }
    // The nut's clearance on 0.28 mm layers, a 14 mm adaptor with a 3 mm bore.
    let input = json!({"style": "adaptor", "hex": "14", "bore": 3, "nut": "nut"});
    let rise_of = |h: &Fake, out: &Value| {
        let hub = out["body"].as_str().unwrap();
        let drawn = h.sketch(&format!("{hub} set screw hole profile")).unwrap();
        let rise = drawn.iter().flat_map(|p| p.sample(0.005)).map(|p| p[1]).fold(f64::MIN, f64::max);
        (rise, num(&out["thickness_mm"]) + num(&out["collar_mm"]["length"]))
    };
    let mut h = Fake::default();
    h.set_param("print_layer", "0.28 mm", "mm");
    let out = build(&mut h, "hub", input.clone()).unwrap();
    let (rise, top) = rise_of(&h, &out);
    assert!(rise <= top - 0.28 + 1e-6, "the hole rises to {rise:.3}, the top at {top:.3}");
    let grown = num(&out["collar_mm"]["length"]);
    // Typed 0.24 mm shorter (the least the screw over its cone takes): kept, and the reply says
    // how far the hole rises and the collar
    // that keeps it under.
    let mut h = Fake::default();
    h.set_param("print_layer", "0.28 mm", "mm");
    let typed = ((grown - 0.24) * 100.0).round() / 100.0;
    let mut short = input.clone();
    short["collar"] = json!(typed);
    let out = build(&mut h, "hub", short).unwrap();
    assert_eq!(num(&out["collar_mm"]["length"]), typed);
    let (rise, top) = rise_of(&h, &out);
    let warnings: Vec<&str> = out["warnings"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    let said = warnings.iter().find(|w| w.contains("clearance for its nut")).unwrap_or_else(|| panic!("{warnings:?}"));
    assert!(said.contains(&format!("a collar of {grown} mm")), "{said}");
    let over = rise - top;
    let number = if over > 0.0 { format!("rises {over:.2} mm through") } else { format!("comes within {:.2} mm", -over) };
    assert!(said.contains(&number), "{said}: the hole's top {rise:.3}, the collar's {top:.3}");
    // The adaptor's floor over its wheel screw's cone, and the print face outside a polygon mouth.
    for params in [&[][..], &[("print_layer", "0.28 mm", "mm")][..], &[("print_overhang", "35 deg", "deg")][..], &[("print_overhang", "20 deg", "deg")][..]] {
        let layer: f64 = if params.iter().any(|p| p.0 == "print_layer") { 0.28 } else { 0.2 };
        for hex in ["7", "12", "14", "17", "24"] {
            let mut h = Fake::default();
            for (k, v, u) in params {
                h.set_param(k, v, u);
            }
            let out = build(&mut h, "hub", json!({"style": "adaptor", "hex": hex})).unwrap();
            let hub = out["body"].as_str().unwrap();
            let feat = |name: &str| h.timeline.iter().find(|f| f.name == format!("{hub} {name}")).unwrap_or_else(|| panic!("{hub} {name}"));
            let at = |name: &str| feat(&format!("{name} profile")).args["plane"]["distance"].as_str().unwrap().parse::<f64>().unwrap();
            let (depth, floor, cone) = (at("wheel screw end"), at("shaft bore"), num(&feat("wheel screw end").args["distance"]));
            let left = floor - depth - cone;
            assert!(left >= (2.0 * layer).max(0.6) - 1e-6, "{params:?} {hex}: {left:.3} mm of floor over the cone");
            for (style, shape) in [("setscrew", "hex"), ("setscrew", "square"), ("clamp", "hex"), ("clamp", "square"), ("pinned", "hex")] {
                let mut h = Fake::default();
                for (k, v, u) in params {
                    h.set_param(k, v, u);
                }
                let input = json!({"style": style, "hex": hex, "bore_shape": shape});
                let Ok(out) = build(&mut h, "hub", input.clone()) else { continue };
                let hub = out["body"].as_str().unwrap();
                let foot = h.sketch(&format!("{hub} foot profile")).unwrap();
                // The mouth: the pieces that come nearer the axis than the foot's own sides.
                let radii = |p: &omicore::outline::Piece| p.sample(0.005).iter().map(|q| q[0].hypot(q[1])).collect::<Vec<f64>>();
                let least = |r: &Vec<f64>| r.iter().copied().fold(f64::MAX, f64::min);
                let sides = foot.iter().map(radii).map(|r| least(&r)).fold(0.0, f64::max);
                let corner = foot.iter().map(radii).filter(|r| least(r) < sides - 0.05).flatten().fold(0.0, f64::max);
                assert!(corner > 0.0, "{params:?} {input}: no mouth in {foot:?}");
                let point = &h.args("body.print_face")[0]["point"];
                let r = num(&point[0]).hypot(num(&point[1]));
                assert!(r > corner + 0.05, "{params:?} {input}: the print face at {r:.3} from the axis, the mouth's corners at {corner:.3}");
            }
        }
    }
}

/// Every part's print face is marked well inside the flat face it prints on, as the fake recorded
/// what the part drew: clear of its bed chamfers, its holes' mouths and its windows, whatever the
/// printer's elephant's foot (its chamfers are twice it, 0.3 to 0.6 mm).
#[test]
fn every_print_face_lies_deep_in_its_flat_face() {
    for ef in ["0 mm", "0.2 mm", "0.25 mm", "0.3 mm", "2 mm"] {
        let design = || {
            let mut h = Fake::default();
            h.set_param("print_elephant_foot", ef, "mm");
            h
        };
        // A free hex on two bearings in a 12 mm hex 9 thick: midway between the foot's flats and
        // the MR105's seat fell in the seat's mouth.
        let mut h = design();
        let out = build(&mut h, "hub", json!({"style": "free", "bearing": "ball", "thickness": 9})).unwrap();
        let hub = out["body"].as_str().unwrap().to_string();
        assert_deep(&h, &hub, &bed_face(&h, &format!("{hub} foot profile"), &[]));
        // A 7 mm hex on a 4.5 mm axle: its bore's mouth reached past that midpoint too. Chamfers
        // of 0.6 mm leave its foot no flat ring at all: that is refused, before anything is built.
        let mut h = design();
        match build(&mut h, "hub", json!({"hex": "7", "bore": 4.5})) {
            Ok(out) => {
                let hub = out["body"].as_str().unwrap().to_string();
                assert_deep(&h, &hub, &bed_face(&h, &format!("{hub} foot profile"), &[]));
            }
            Err(Failure::Input("bore", _)) if ["0.3 mm", "2 mm"].contains(&ef) => assert!(nothing_built(&h)),
            Err(e) => panic!("{ef}: {e:?}"),
        }
        // A beadlock ring, whose flat bottom ends where the chamfer starts: 1 − 2 × the
        // elephant's foot past the lips' tips.
        let mut h = design();
        build(&mut h, "rim", json!({"beadlock": "ring", "wall": 0.84})).unwrap();
        assert_deep(&h, "Beadlock ring 55.9", &bed_face(&h, "Beadlock ring 55.9 section", &["Beadlock ring 55.9 holes profile"]));
        assert_deep(&h, "Rim 55.9 x 30", &bed_face(&h, "Rim 55.9 x 30 section", &["Rim 55.9 x 30 windows profile", "Rim 55.9 x 30 screw holes profile"]));
        // A dish with a thin barrel: its cone meets the bed at the barrel's inside.
        let mut h = design();
        build(&mut h, "rim", json!({"face": "dish", "offset": 12, "wall": 0.84})).unwrap();
        assert_deep(&h, "Rim 55.9 x 30", &bed_face(&h, "Rim 55.9 x 30 section", &[]));
        // A rim with its tire and insert, on the scale's smallest wheel.
        let mut h = design();
        h.set_param("omi_scale", "28", "");
        let out = build(&mut h, "rim", json!({"tire": true, "face": "holes"})).unwrap();
        let rim = out["body"].as_str().unwrap().to_string();
        assert_deep(&h, &rim, &bed_face(&h, &format!("{rim} section"), &[&format!("{rim} windows profile")]));
        let (tire, insert) = (out["tire"]["tire"].as_str().unwrap().to_string(), out["tire"]["insert"]["part"].as_str().map(str::to_string));
        assert_deep(&h, &tire, &bed_face(&h, &format!("{tire} section"), &[]));
        if let Some(insert) = insert {
            assert_deep(&h, &insert, &bed_face(&h, &format!("{insert} section"), &[]));
        }
    }
}

#[test]
fn inputs_are_refused_before_anything_is_built() {
    for (entry, params, field) in [
        ("rim", json!({"bead": 5}), "bead"),
        ("rim", json!({"width": 10}), "width"),
        ("rim", json!({"wall": 0.5}), "wall"),
        ("rim", json!({"offset": 20}), "offset"),
        ("rim", json!({"offset": -12}), "offset"),
        ("rim", json!({"hex": "17", "class": "micro", "offset": 6}), "hex"),
        ("tire", json!({"insert": "foam", "class": "micro", "diameter": 40}), "insert"),
        ("rim", json!({"drive": "pin", "pin_diameter": 6, "axle": 5}), "pin_diameter"),
        ("rim", json!({"drive": "pin", "pin_length": 5, "axle": 5}), "pin_length"),
        ("rim", json!({"beadlock": "ring", "face": "dish", "offset": 12}), "beadlock"),
        ("rim", json!({"beadlock": "ring", "beadlock_screws": 3}), "beadlock_screws"),
        ("rim", json!({"beadlock": "ring", "class": "micro"}), "beadlock"),
        ("rim", json!({"spokes": 2}), "spokes"),
        ("rim", json!({"face": "wheel"}), "face"),
        ("tire", json!({"diameter": 58}), "diameter"),
        ("tire", json!({"tire_width": 30}), "tire_width"),
        ("tire", json!({"lug_height": 9}), "lug_height"),
        ("tire", json!({"lugs": 4}), "lugs"),
        ("tire", json!({"tread_layer": 0.5}), "tread_layer"),
        ("hub", json!({"thickness": 1}), "thickness"),
        ("hub", json!({"style": "free", "bore": 11}), "bore"),
        ("hub", json!({"pin_length": 14}), "pin_length"),
        ("hub", json!({"pin_diameter": 6}), "pin_diameter"),
        ("hub", json!({"style": "free", "bearing": "ball", "thickness": 4}), "bearing"),
        ("hub", json!({"style": "free", "bore_shape": "hex", "bore": 4}), "bore_shape"),
        // A bore whose chamfered mouth leaves the 7 mm hex's foot no flat ring to print on.
        ("hub", json!({"style": "free", "hex": "7", "bore": 5}), "bore"),
        ("hub", json!({"style": "setscrew", "collar": 3}), "collar"),
        // An adaptor's shaft bore comes down to the floor over its wheel screw, 10.83 mm from the
        // hex's end: in a hex 12 thick it enters the hex, and a 12 mm shaft's bore cuts its flats.
        ("hub", json!({"style": "adaptor", "hex": "12", "thickness": 12, "bore": 12}), "bore"),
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
    // At 1/24 the scaled class is a 23.3 mm wheel on a 7 mm hex, and the hub's hex follows.
    let mut h = Fake::default();
    h.set_param("omi_scale", "24", "");
    let out = build(&mut h, "rim", json!({"tire": true})).unwrap();
    assert_eq!((out["bead_seat_mm"].clone(), out["width_mm"].clone(), out["drive"]["hex_mm"].clone()), (json!(23.3), json!(12.5), json!(7.0)));
    assert_eq!(out["tire"]["outside_diameter_mm"], json!(35.0));
    let mut h = Fake::default();
    h.set_param("omi_scale", "24", "");
    let hub = build(&mut h, "hub", json!({})).unwrap();
    assert_eq!((hub["hex_mm"].clone(), hub["thickness_mm"].clone()), (json!(7.0), json!(3.0)));
    // A typed size is used as it is.
    let mut h = Fake::default();
    h.set_param("omi_scale", "24", "");
    assert_eq!(build(&mut h, "rim", json!({"bead": 40})).unwrap()["bead_seat_mm"], json!(40.0));
    // A real class keeps its real sizes at any scale.
    let mut h = Fake::default();
    h.set_param("omi_scale", "16", "");
    assert_eq!(build(&mut h, "rim", json!({"class": "crawler"})).unwrap()["bead_seat_mm"], json!(48.3));
    // The printer's fits: no hole compensation, a looser snug fit.
    let mut h = Fake::default();
    h.set_param("print_hole_comp", "0 mm", "mm");
    h.set_param("print_fit_snug", "0.25 mm", "mm");
    let out = build(&mut h, "rim", json!({})).unwrap();
    assert_eq!(out["drive"]["pocket_across_flats_mm"], json!(12.25));
    // A bad parameter is refused by its name.
    let mut h = Fake::default();
    h.set_param("omi_scale", "0", "");
    assert!(matches!(build(&mut h, "rim", json!({})), Err(Failure::Input("omi_scale", _))));
}

#[test]
fn every_entry_builds_at_every_scale() {
    for n in [8, 10, 12, 16, 18, 24, 28] {
        for (entry, params) in [("rim", json!({})), ("rim", json!({"tire": true, "tread": "crawler"})), ("rim", json!({"drive": "pin", "face": "holes"})), ("tire", json!({})), ("tire", json!({"tread": "chevrons"})), ("tire", json!({"tread": "ribs", "insert": "solid"})), ("hub", json!({})), ("hub", json!({"style": "adaptor"}))] {
            let mut h = Fake::default();
            h.set_param("omi_scale", &n.to_string(), "");
            build(&mut h, entry, params.clone()).unwrap_or_else(|e| panic!("1/{n} {entry} {params}: {e:?}"));
        }
    }
}

/// Sizes left at 0 fit on any printer: a design's printer whose slopes must be steeper (a low
/// overhang limit) or whose lips and walls are thicker (a wide nozzle) gets a wider rim, not a
/// refusal.
#[test]
fn every_class_builds_at_its_sizes_on_every_printer() {
    let profiles: [&[(&str, &str, &str)]; 7] = [
        &[],
        &[("print_layer", "0.28 mm", "mm")],
        &[("print_layer", "0.08 mm", "mm"), ("print_overhang", "35 deg", "deg")],
        &[("print_nozzle", "0.6 mm", "mm"), ("print_layer", "0.3 mm", "mm")],
        &[("print_nozzle", "0.8 mm", "mm"), ("print_layer", "0.6 mm", "mm")],
        &[("print_nozzle", "1 mm", "mm"), ("print_layer", "0.8 mm", "mm")],
        &[("print_overhang", "20 deg", "deg")],
    ];
    for profile in profiles {
        for n in ["10", "24", "28"] {
            for class in ["scale", "touring", "crawler", "buggy", "truck", "buggy8", "monster", "micro"] {
                for params in [json!({"class": class}), json!({"class": class, "tire": true, "tread": "crawler"})] {
                    // A 1 mm nozzle's tire has sidewalls three lines thick, 3.15 mm: the scale's
                    // 30 mm tire at 1/28 has no room for them over the rim's lips, and says so.
                    if n == "28" && class == "scale" && params["tire"] == json!(true) && profile.contains(&("print_nozzle", "1 mm", "mm")) {
                        continue;
                    }
                    let mut h = Fake::default();
                    h.set_param("omi_scale", n, "");
                    for (name, value, unit) in profile {
                        h.set_param(name, value, unit);
                    }
                    build(&mut h, "rim", params.clone()).unwrap_or_else(|e| panic!("1/{n} {profile:?} rim {params}: {e:?}"));
                }
            }
        }
    }
    // On 0.28 mm layers a 0.42 mm line's overhang limit is 36.9°: the micro crawler's seats need
    // 13.07 mm, so its 12 mm rim is made 13.5 wide, and its tire fits that; the reply says so.
    let layer_28 = || {
        let mut h = Fake::default();
        h.set_param("print_layer", "0.28 mm", "mm");
        h
    };
    let mut h = layer_28();
    let out = build(&mut h, "rim", json!({"class": "micro", "tire": true, "tread": "crawler"})).unwrap();
    assert_eq!((out["width_mm"].clone(), out["tire"]["fits_rim"]["width_mm"].clone()), (json!(13.5), json!(13.5)));
    assert!(out["warnings"].as_array().unwrap().iter().any(|w| w.as_str().unwrap().contains("rim is 12 mm wide") && w.as_str().unwrap().ends_with("made 13.5 wide")), "{}", out["warnings"]);
    let mut h = layer_28();
    let tire = build(&mut h, "tire", json!({"class": "micro"})).unwrap();
    assert_eq!(tire["fits_rim"]["width_mm"], json!(13.5));
    assert!(tire["warnings"].as_array().unwrap().iter().any(|w| w.as_str().unwrap().ends_with("made 13.5 wide")));
    // The scale's 12.5 mm rim at 1/24 too; and at 1/28 a 0.6 mm nozzle's lips, 1.26 mm, take its
    // 10.5 mm rim to 11.
    let mut h = layer_28();
    h.set_param("omi_scale", "24", "");
    assert_eq!(build(&mut h, "rim", json!({})).unwrap()["width_mm"], json!(13.5));
    let mut h = Fake::default();
    h.set_param("omi_scale", "28", "");
    h.set_param("print_nozzle", "0.6 mm", "mm");
    let out = build(&mut h, "rim", json!({})).unwrap();
    assert_eq!((out["width_mm"].clone(), out["lip_mm"]["thickness"].clone()), (json!(11.0), json!(1.26)));
    // Its barrel too: two of its 0.63 mm lines, over the class's 1.4.
    let mut h = Fake::default();
    h.set_param("print_nozzle", "1 mm", "mm");
    assert_eq!(build(&mut h, "rim", json!({"class": "micro"})).unwrap()["barrel_wall_mm"], json!(2.1));
    // A width or a wall typed is used as it is: too narrow, or too thin, it is refused by name.
    let mut h = layer_28();
    assert!(matches!(build(&mut h, "rim", json!({"class": "micro", "width": 12})), Err(Failure::Input("width", _))));
    assert!(nothing_built(&h));
    let mut h = Fake::default();
    h.set_param("print_nozzle", "0.6 mm", "mm");
    assert!(matches!(build(&mut h, "rim", json!({"class": "micro", "wall": 1})), Err(Failure::Input("wall", _))));
    // On the P2S each class keeps its own width, and says nothing of it.
    let mut h = Fake::default();
    let out = build(&mut h, "rim", json!({"class": "micro"})).unwrap();
    assert_eq!(out["width_mm"], json!(12.0));
    assert!(out.get("warnings").is_none_or(|w| !w.to_string().contains("it is made")), "{out}");
}

#[test]
fn a_preview_leaves_out_print_faces_joints_vents_and_bridges() {
    let mut h = Fake::default();
    h.preview = true;
    let out = build(&mut h, "rim", json!({"tire": true, "beadlock": "ring", "class": "crawler"})).unwrap();
    assert!(h.args("body.print_face").is_empty() && h.joints.is_empty());
    assert!(!h.timeline.iter().any(|f| f.name.contains("bridge") || f.name.ends_with("vent")));
    assert_eq!(out["components"].as_array().unwrap().len(), 3);
    // Nor is its lugged tire turned round, which on many lugs takes seconds; the run kept turns it.
    assert!(!h.timeline.iter().any(|f| f.name.ends_with(" turned")));
    let mut h = Fake::default();
    build(&mut h, "rim", json!({"tire": true, "beadlock": "ring", "class": "crawler"})).unwrap();
    assert!(h.timeline.iter().any(|f| f.name.ends_with(" turned")));
}

#[test]
fn parts_built_inside_a_moved_component_mark_their_faces_where_they_are() {
    let mut h = Fake::default();
    let made = h.run("component.create", json!({"name": "Car", "parent": 0})).unwrap();
    let place = omicore::model::Place::shift([100.0, 0.0, 20.0]);
    h.run("occurrence.move", json!({"occurrence": made["occurrence"], "to_matrix": place.matrix()})).unwrap();
    h.forget_calls();
    build(&mut h, "rim", json!({})).unwrap();
    let mut plain = Fake::default();
    build(&mut plain, "rim", json!({})).unwrap();
    let (moved, at) = (&h.args("body.print_face")[0]["point"], &plain.args("body.print_face")[0]["point"]);
    assert!((0..3).all(|i| (num(&moved[i]) - num(&at[i]) - [100.0, 0.0, 20.0][i]).abs() < 1e-6), "{moved} against {at}");
    let pattern = h.timeline.iter().find(|f| f.kind == "solid.pattern.circular").unwrap();
    assert_eq!(pattern.args["axis"]["origin"], json!([100.0, 0.0, 20.0]));
}

/// Other values for a field than its default: every choice, the other state of a flag, and for a
/// number a few that turn options on or stay near the default.
fn other_values(field: &schema::Field) -> Vec<Value> {
    match &field.ty {
        schema::Ty::Choice { options, .. } => options.iter().map(|o| json!(o.value)).collect(),
        schema::Ty::Flag { default } => vec![json!(!default)],
        schema::Ty::Int { default, min, max } => [*min, default + 1, 8, 12, *max].iter().filter(|v| (*min..=*max).contains(v) && *v != default).map(|v| json!(v)).collect(),
        schema::Ty::Num { default, min, max, open } => [0.0, 0.9, 2.0, 4.0, 6.0, 12.0, 30.0, 60.0, default * 1.5]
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
            "rim" => vec![json!({}), json!({"tire": true, "beadlock": "ring"}), json!({"drive": "pin", "face": "holes"}), json!({"face": "dish", "offset": 12})],
            "tire" => vec![json!({}), json!({"beadlock": "ring", "tread": "crawler"}), json!({"insert": "foam", "tread": "ribs"})],
            "track" => vec![json!({}), json!({"link": "snap", "sprocket": "pin", "bearing": "ball"}), json!({"pin": "printed", "centre": 120}), json!({"parts": "link", "horns": false})],
            _ => vec![json!({}), json!({"style": "clamp", "nut": "nut"}), json!({"style": "adaptor", "bore_shape": "d"}), json!({"style": "free", "bearing": "ball", "thickness": 8})],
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
    assert!(runs > 600, "{runs}");
}

// ---- Edit part --------------------------------------------------------------------------------

/// Runs `entry` as the plugin does: through Edit, which records the run, or, given `op`, edits
/// the parts of that record.
fn edit(h: &mut Fake, entry: &str, params: Value) -> Value {
    EDIT.execute(h, entry, &params).unwrap_or_else(|e| panic!("{entry} {params}: {e:?}"))
}

/// Where placement `occurrence` is, as a placement.
fn place(h: &Fake, occurrence: u64) -> omicore::model::Place {
    let m = h.placement(occurrence).unwrap_or_else(|| omicore::model::Place::HOME.matrix());
    let column = |c: usize| [m[c], m[4 + c], m[8 + c]];
    omicore::model::Place { x: column(0), y: column(1), z: column(2), at: column(3) }
}

fn close(a: [f64; 3], b: [f64; 3]) {
    assert!((0..3).all(|i| (a[i] - b[i]).abs() < 1e-6), "{a:?} is not {b:?}");
}

#[test]
fn edit_part_opens_the_form_that_made_the_wheel_part_picked() {
    let mut h = Fake::default();
    let rim = edit(&mut h, "rim", json!({"tire": true, "tread": "ribs"}));
    let hub = edit(&mut h, "hub", json!({"style": "clamp"}));
    assert_eq!((rim["record"].clone(), hub["record"].clone()), (json!("1"), json!("2")));
    // The tire was made with its rim: picking it opens the rim's form.
    let tire = rim["bodies"][1].as_str().unwrap().to_owned();
    let out = edit(&mut h, "edit", json!({"part": [{"type": "body", "name": tire}]}));
    assert_eq!((out["entry"].clone(), out["record"].clone()), (json!("rim"), json!("1")));
    assert_eq!(h.forms.last().unwrap(), &("rim".to_string(), json!({"tire": true, "tread": "ribs", "op": "1"})));
    let out = edit(&mut h, "edit", json!({"part": [{"type": "face", "body": hub["body"], "index": 2}]}));
    assert_eq!(out["entry"], json!("hub"));
}

#[test]
fn a_wheel_is_changed_in_place_where_the_user_put_it_and_keeps_turning() {
    use omicore::model::Place;
    let mut h = Fake::default();
    edit(&mut h, "rim", json!({"tire": true}));
    let occurrences: Vec<u64> = h.comps.iter().map(|c| c.placed[0].0).collect();
    let built: Vec<Place> = occurrences.iter().map(|o| place(&h, *o)).collect();
    // The user stands the wheel on the car's side, and turns it a quarter on its joint.
    let user = Place::about_x(std::f64::consts::FRAC_PI_2).then(&Place::shift([100.0, 50.0, 30.0]));
    for (o, at) in occurrences.iter().zip(&built) {
        h.put(*o, at.then(&user).matrix());
    }
    h.joints[0].value = 90.0;
    h.forget_calls();
    let out = edit(&mut h, "rim", json!({"width": 35, "op": "1"}));
    assert_eq!((out["edited"].clone(), out["record"].clone()), (json!("in place"), json!("1")));
    // The same parts, renamed for their new sizes, where the user put them.
    assert!(h.args("component.create").is_empty() && h.args("component.delete").is_empty());
    assert_eq!(h.comps.iter().map(|c| c.placed[0].0).collect::<Vec<_>>(), occurrences);
    assert_eq!(out["components"][0], json!("Rim 55.9 x 35"));
    assert_eq!(h.comps[0].name, "Rim 55.9 x 35");
    // The tire where a new wheel of these inputs has it on its rim, moved as the user moved it.
    let mut fresh = Fake::default();
    build(&mut fresh, "rim", json!({"tire": true, "width": 35})).unwrap();
    let on_rim = place(&fresh, fresh.comps[1].placed[0].0);
    close(place(&h, occurrences[0]).at, user.at);
    close(place(&h, occurrences[1]).at, on_rim.then(&user).at);
    assert!((on_rim.at[2] - built[1].at[2]).abs() > 0.1, "the tire moved on the wider rim");
    // Joined again, the rim turned as far as it was.
    assert_eq!(h.joints.len(), 2);
    assert_eq!(h.joints[0].value, 90.0);
    let kinds: Vec<&str> = h.args("joint.as_built").iter().map(|j| j["type"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["revolute", "rigid"]);
    // Every part marked again on its print face, where it is now.
    assert_eq!(out["print_faces"].as_array().unwrap().len(), 2);
}

#[test]
fn a_hub_of_another_style_is_built_again_in_its_component_and_loses_its_pin() {
    let mut h = Fake::default();
    let out = edit(&mut h, "hub", json!({}));
    assert_eq!(out["components"].as_array().unwrap().len(), 2, "a pinned hex and its printed pin");
    let (hub, pin) = (h.comps[0].id, h.comps[1].id);
    h.forget_calls();
    let out = edit(&mut h, "hub", json!({"style": "clamp", "op": "1"}));
    assert_eq!(out["edited"], json!("rebuilt"));
    assert_eq!(h.args("component.delete"), [&json!({"component": pin})]);
    assert_eq!((h.comps.len(), h.comps[0].id), (1, hub));
    assert!(h.timeline.iter().all(|f| f.component == hub));
    // And back: the pin is a part again, held in its slot.
    let out = edit(&mut h, "hub", json!({"style": "pinned", "op": "1"}));
    assert_eq!(out["components"].as_array().unwrap().len(), 2);
    assert_eq!(h.joints.len(), 1);
}

/// The largest tires, chambered with the most spokes and the most lugs and tips, built alone and on
/// their rims, and each edited to another insert and back: a run and an edit stay well within
/// SolidCraft's 256 host calls (the run's two progress reports counted too). A tire recorded with
/// the printed insert, the default before chambers, is still built with it, and an edit turns it
/// into a chambered one in place.
#[test]
fn the_largest_chambered_tire_takes_few_host_calls_and_an_old_insert_still_builds() {
    let mut most = 0;
    for (entry, params) in [
        ("tire", json!({"class": "monster", "tread": "crawler", "firmness": "firm", "lugs": 90})),
        ("tire", json!({"class": "monster", "tread": "blocks", "firmness": "firm", "lugs": 90})),
        ("rim", json!({"class": "monster", "tire": true, "tread": "blocks", "firmness": "firm", "beadlock": "ring"})),
    ] {
        let mut h = Fake::default();
        let out = edit(&mut h, entry, params.clone());
        let tire = if entry == "tire" { &out } else { &out["tire"] };
        assert_eq!(tire["insert"]["spokes"]["stiffness"], json!("firm"), "{params}");
        let run = h.calls.len() + 2;
        h.forget_calls();
        let mut changed = params.clone();
        changed["op"] = json!("1");
        changed["insert"] = json!("printed");
        edit(&mut h, entry, changed.clone());
        let to_printed = h.calls.len() + 2;
        h.forget_calls();
        changed["insert"] = json!("webs");
        changed["firmness"] = json!("soft");
        edit(&mut h, entry, changed);
        let back = h.calls.len() + 2;
        most = most.max(run).max(to_printed).max(back);
        assert!(run <= 200 && to_printed <= 256 && back <= 256, "{params}: {run} calls to build, {to_printed} and {back} to edit");
    }
    assert!(most > 40, "{most}");
    // An old script's printed insert.
    let mut h = Fake::default();
    let out = build(&mut h, "tire", json!({"insert": "printed", "class": "crawler", "tread": "crawler"})).unwrap();
    assert_eq!(out["insert"]["type"], json!("printed"));
    assert!(!h.timeline.iter().any(|f| f.name.contains("chambers") || f.name.contains("spoke")));
}

/// A wheel recorded before the chambered tire (format 3) by a script that left the insert out had
/// a printed insert: an edit keeps it, and says how to make the tire chambered. A record of this
/// version that leaves it out is chambered.
#[test]
fn an_older_wheel_record_without_an_insert_keeps_its_printed_insert() {
    for (entry, params) in [("rim", json!({"tire": true})), ("tire", json!({}))] {
        let mut h = Fake::default();
        edit(&mut h, entry, params.clone());
        h.storage["records"]["1"]["v"] = json!(3);
        let mut changed = params.clone();
        changed["width"] = json!(35);
        changed["op"] = json!("1");
        let out = edit(&mut h, entry, changed.clone());
        let tire = if entry == "tire" { &out } else { &out["tire"] };
        assert_eq!(tire["insert"]["type"], json!("printed"), "{entry}");
        assert!(out["components"].to_string().contains("Tire insert"), "{entry}: {}", out["components"]);
        assert!(out["warnings"].to_string().contains("keeps its printed insert"), "{entry}: {out}");
        // Edited again, its record is this version's, and keeps the insert it was spelled out as.
        let out = edit(&mut h, entry, changed);
        assert!(out["components"].to_string().contains("Tire insert"), "{entry}");
        // A wheel of this version with no insert given is chambered.
        let mut h = Fake::default();
        let out = edit(&mut h, entry, params);
        let tire = if entry == "tire" { &out } else { &out["tire"] };
        assert_eq!(tire["insert"]["type"], json!("chambers"), "{entry}");
    }
}

/// A tire in a 1/24 design recorded by OmiWheels 0.51 with its insert left out was printed solid,
/// too small for the printed insert that was the default then: edited, it is solid still, with the
/// warning 0.51 gave, not refused for the printed insert it is spelled out as. On a rim too.
#[test]
fn an_older_tire_too_small_for_an_insert_is_solid_still() {
    for (entry, params) in [("tire", json!({})), ("rim", json!({"tire": true}))] {
        let mut h = Fake::default();
        h.set_param("omi_scale", "24", "");
        edit(&mut h, entry, params.clone());
        h.storage["records"]["1"]["v"] = json!(3);
        let mut changed = params.clone();
        changed["tread"] = json!("slick");
        changed["op"] = json!("1");
        let out = edit(&mut h, entry, changed);
        assert!(out.get("error").is_none(), "{entry}: {out}");
        let tire = if entry == "tire" { &out } else { &out["tire"] };
        assert_eq!(tire["insert"]["type"], json!("none"), "{entry}: {out}");
        assert!(!out["components"].to_string().contains("Tire insert"), "{entry}: {}", out["components"]);
        assert!(out["warnings"].to_string().contains("a 35 mm tire has no room for an insert: it is printed solid, its infill its foam"), "{entry}: {}", out["warnings"]);
    }
}

#[test]
fn a_tire_takes_another_tread_and_its_lugs_follow() {
    let mut h = Fake::default();
    edit(&mut h, "tire", json!({"tread": "blocks"}));
    let tire = h.comps[0].id;
    let out = edit(&mut h, "tire", json!({"tread_layer": 1.5, "op": "1"}));
    assert_eq!(out["edited"], json!("in place"));
    let out = edit(&mut h, "tire", json!({"tread": "slick", "op": "1"}));
    assert_eq!((out["edited"].clone(), h.comps[0].id), (json!("rebuilt"), tire));
    assert!(made(&h, "solid.pattern.circular").iter().all(|p| !p.name.contains(" lug")), "a slick has no lugs");
}

// ---- track -------------------------------------------------------------------------------------

/// The track's plan for `params`, in a design like `h`'s (its parameters read from a copy).
fn track_plan(h: &Fake, params: Value) -> Result<entries::track::TrackPlan, Failure> {
    let entry = entries::find("track").unwrap();
    let p = schema::Params::check(&entry, &params)?;
    let mut probe = Fake { params: h.params.clone(), preview: h.preview, ..Fake::default() };
    let ctx = entries::Ctx::read(&mut probe)?;
    entries::track::plan(&p, &ctx)
}

/// The host calls the plan says the run makes, in `h`'s design.
fn planned_calls(h: &Fake, params: Value) -> usize {
    let plan = track_plan(h, params).unwrap();
    let mut probe = Fake { params: h.params.clone(), ..Fake::default() };
    let ctx = entries::Ctx::read(&mut probe).unwrap();
    plan.commands(h.preview, ctx.bed_chamfer(), ctx.printer.layer)
}

/// The host calls SolidCraft counts for a run that sent `h`'s commands: those and its progress
/// reports, which the fake does not record.
fn counted(h: &Fake, params: &Value) -> usize {
    h.calls.len() + track_plan(&Fake::default(), params.clone()).unwrap().progress_reports()
}

/// Where a placement puts the point `p` of its part: its matrix applied.
fn moved(m: &[f64], p: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| m[4 * i] * p[0] + m[4 * i + 1] * p[1] + m[4 * i + 2] * p[2] + m[4 * i + 3])
}

#[test]
fn a_track_is_one_link_placed_round_the_loop_with_its_wheels_geared_to_the_sprocket() {
    let mut h = Fake::default();
    let out = build(&mut h, "track", json!({})).unwrap();
    // 1/10: an 11 mm pitch, 40 wide, 12 teeth, 200 mm asked between the axles: 18 pitches, 48 links.
    assert_eq!(out["links"], json!(48));
    assert_eq!(out["centre_distance_mm"], json!({"asked": 200.0, "built": 198.0}));
    assert_eq!(out["components"], json!(["Track link 11 x 40", "Track sprocket 12T 11", "Track idler 34.45", "Road wheel 30", "Track tensioner 11"]));
    // 11 / sin 15°, the research notes' 42.5 mm; the idler's rim under the links' middles.
    assert_eq!(out["sprocket"]["pitch_diameter_mm"], json!(42.500736));
    assert_eq!(out["idler"]["diameter_mm"], json!(34.452558));
    // One link component, placed 48 times: its pins on the loop, a pitch apart, round the sprocket
    // and the idler, the runs level.
    let link = &h.comps[0];
    assert_eq!(link.placed.len(), 48);
    let r = 3.3;
    let pins: Vec<[f64; 3]> = link.placed.iter().map(|(o, _)| moved(&h.placement(*o).unwrap(), [0.0, 0.0, r])).collect();
    let far: Vec<[f64; 3]> = link.placed.iter().map(|(o, _)| moved(&h.placement(*o).unwrap(), [11.0, 0.0, r])).collect();
    let radius = 42.500736 / 2.0;
    for (a, b) in pins.iter().zip(&far) {
        assert!(a[1].abs() < 1e-9 && b[1].abs() < 1e-9, "on the track's middle: {a:?}");
        // Pin B of one link is pin A of another: every pin is shared by two links.
        assert!(pins.iter().any(|p| (0..3).all(|i| (p[i] - b[i]).abs() < 1e-5)), "{b:?} is no link's pin A");
        let on_sprocket = (a[0].hypot(a[2]) - radius).abs() < 1e-5;
        let on_idler = ((a[0] - 198.0).hypot(a[2]) - radius).abs() < 1e-5;
        let on_run = (a[2].abs() - radius).abs() < 1e-5 && (-1e-6..=198.0 + 1e-6).contains(&a[0]);
        assert!(on_sprocket || on_idler || on_run, "{a:?} is off the loop");
    }
    // The straight runs' links are copies made in one call each.
    let copies = h.args("occurrence.copy");
    assert_eq!(copies.len(), 47 + 4);
    assert_eq!(copies.iter().filter(|c| c.get("translate").is_some()).count(), 17 + 17 + 4);
    // The sprocket turns, the tensioner slides, the idler turns on it, and five road wheels turn,
    // each geared to the sprocket.
    let joints = h.args("joint.as_built");
    let kinds: Vec<&str> = joints.iter().map(|j| j["type"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["revolute", "slider", "revolute", "revolute", "revolute", "revolute", "revolute", "revolute"]);
    let occ = |part: usize| h.comps[part].placed[0].0;
    assert_eq!((joints[2]["a"].clone(), joints[2]["b"].clone()), (json!(occ(4)), json!(occ(2))), "the idler on the tensioner");
    assert_eq!(h.links.len(), 6);
    let gears = h.args("joint.gear");
    assert!(gears.iter().all(|g| g["internal"] == json!(true) && g["a"] == json!("Track sprocket 12T 11 axis")), "{gears:?}");
    assert_eq!((gears[0]["ra"].clone(), gears[0]["rb"].clone(), gears[1]["rb"].clone()), (json!(21.250368), json!(21.250368), json!(15.0)));
    let road = &out["road_wheels"];
    assert_eq!((road["count"].clone(), road["diameter_mm"].clone()), (json!(5), json!(30.0)));
    // Every part printed, each marked to print on its face; the run fits SolidCraft's 256 calls,
    // and is what the plan counted.
    assert_eq!(out["print_faces"], out["bodies"]);
    assert_eq!(out["bodies"].as_array().unwrap().len(), 5);
    assert!(counted(&h, &json!({})) <= 256 && h.calls.len() == planned_calls(&Fake::default(), json!({})), "{} calls, {} planned", h.calls.len(), planned_calls(&Fake::default(), json!({})));
    assert!(out["motion_note"].as_str().unwrap().contains("Drive Joints"));
    // Filament pins: bought, one a link.
    assert!(out["hardware"][0].as_str().unwrap().starts_with("48 pins of 1.75 mm filament"), "{}", out["hardware"]);
}

#[test]
fn a_link_is_its_side_less_its_neighbours_knuckles_with_teardrop_holes_tight_and_loose() {
    let mut h = Fake::default();
    let out = build(&mut h, "track", json!({"parts": "link"})).unwrap();
    assert_eq!(out["components"], json!(["Track link 11 x 40"]));
    let features: Vec<&str> = h.timeline.iter().filter(|f| f.kind != "sketch").map(|f| f.name.as_str()).collect();
    assert_eq!(features, ["Track link 11 x 40", "Track link 11 x 40 knuckles", "Track link 11 x 40 bevels", "Track link 11 x 40 window", "Track link 11 x 40 horns"]);
    // The holes: 1.75 filament, pressed into the centre knuckle (−0.05 + 0.2) and turning in the
    // outer knuckles (+0.35 + 0.2).
    let hinge = &out["link"]["hinge"];
    assert_eq!((hinge["tight_hole_mm"].clone(), hinge["loose_hole_mm"].clone()), (json!(1.9), json!(2.3)));
    // The bevels are the knuckles' room, 0.4 larger at the bed and cut 45° up to it.
    let bevel = made(&h, "solid.extrude").into_iter().find(|f| f.name.ends_with("bevels")).unwrap();
    assert_eq!((bevel.args["taper"].clone(), bevel.args["distance"].clone()), (json!("-45 deg"), json!(0.4)));
    // The horns stand up from the side across the whole width and are cut back between them: one
    // cut along the link, past both horns' feet, leaving each a 3.2 mm flare at 45°, and nothing
    // repeated.
    assert!(made(&h, "solid.pattern.rectangular").is_empty());
    let horns = made(&h, "solid.extrude").into_iter().find(|f| f.name.ends_with("horns")).unwrap();
    assert_eq!(horns.args["operation"], json!("cut"));
    assert_eq!(out["link"]["horns_mm"], json!({"width": 4.0, "height": 5.0, "top": out["link"]["horns_mm"]["top"].clone(), "flare": 3.2}));
    // Printed on its outer face, deep in a pad of an outer knuckle.
    let (_, _, at) = &h.print_faces[0];
    assert_eq!(at[2], json!(0.0));
    assert!(num(&at[1]) > 10.0, "{at}");
    // No other part, no joint, and nothing moved: the link lies as it prints.
    assert!(h.joints.is_empty() && h.args("occurrence.move").is_empty());
    assert_eq!(h.calls.len(), planned_calls(&Fake::default(), json!({"parts": "link"})));
    // A printed pin lies beside it.
    let mut h = Fake::default();
    let out = build(&mut h, "track", json!({"parts": "link", "pin": "printed"})).unwrap();
    assert_eq!(out["components"], json!(["Track link 11 x 40", "Track pin 3 x 39"]));
    assert_eq!((out["link"]["hinge"]["tight_hole_mm"].clone(), out["link"]["pin"]["count"].clone()), (json!(3.15), json!(48)));
    assert_eq!(h.args("occurrence.move").len(), 1);
    assert_eq!(h.calls.len(), planned_calls(&Fake::default(), json!({"parts": "link", "pin": "printed"})));
}

#[test]
fn every_kind_of_track_builds_in_the_calls_its_plan_counts() {
    for params in [
        json!({"link": "snap"}),
        json!({"pin": "filament3"}),
        json!({"pin": "printed"}),
        json!({"pin": "steel", "grousers": "flat"}),
        json!({"grousers": "flat", "horns": false}),
        json!({"sprocket": "pin", "teeth": 16}),
        json!({"bearing": "ball"}),
        json!({"tensioner": false, "wheels": 3, "wheel": 24}),
        json!({"wheels": 1}),
        json!({"plane": "XY"}),
        json!({"plane": "YZ", "joints": false}),
        json!({"teeth": 8, "pitch": 14, "width": 60, "centre": 300}),
        json!({"hex": "17", "teeth": 20}),
        json!({"pitch": 7, "width": 24, "centre": 120, "teeth": 14}),
        json!({"link": "snap", "parts": "link", "plane": "YZ"}),
    ] {
        let mut h = Fake::default();
        let out = build(&mut h, "track", params.clone()).unwrap_or_else(|e| panic!("{params}: {e:?}"));
        assert!(counted(&h, &params) <= 256, "{params}: {} calls", h.calls.len());
        assert_eq!(h.calls.len(), planned_calls(&Fake::default(), params.clone()), "{params}");
        assert_eq!(out["print_faces"], out["bodies"], "{params}");
        // Only a snap link's horns, on its arms, and a typed 7 mm pitch's knuckles are weak across
        // the layers (ACCEPTED_WEAK).
        let warnings: Vec<&str> = out["warnings"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        assert!(warnings.iter().all(|w| (params["link"] == "snap" && w.starts_with("Track link 11 x 40: the guide horns on the snap arms")) || (params["pitch"] == 7 && w.starts_with("Track link 7 x 24: the ") && w.contains("knuckle"))), "{params}: {warnings:?}");
    }
    // Snap links: studs on the arms, repeated across; their hole a teardrop over the stud's sweep.
    let mut h = Fake::default();
    let out = build(&mut h, "track", json!({"link": "snap"})).unwrap();
    assert_eq!(out["link"]["hinge"]["type"], json!("snap"));
    assert!(h.timeline.iter().any(|f| f.name == "Track link 11 x 40 studs"));
    assert!(out["link"]["hinge"]["advice"].as_str().is_some_and(|a| a.contains("nylon or TPU")));
    // A pin drive: a slot across the hub; a 17 mm hex on a 20-tooth sprocket.
    let mut h = Fake::default();
    let out = build(&mut h, "track", json!({"sprocket": "pin"})).unwrap();
    assert_eq!(out["sprocket"]["drive"]["type"], json!("pin"));
    assert!(h.timeline.iter().any(|f| f.name.ends_with("pin slot")) && !h.timeline.iter().any(|f| f.name.contains("bridge")));
    let mut h = Fake::default();
    let out = build(&mut h, "track", json!({"hex": "17", "teeth": 20})).unwrap();
    assert_eq!(out["sprocket"]["drive"]["hex_mm"], json!(17.0));
    // Ball bearings: two 624s in each wheel, seated from the inner side.
    let mut h = Fake::default();
    let out = build(&mut h, "track", json!({"bearing": "ball"})).unwrap();
    assert_eq!(out["idler"]["bearings"]["bearing"], json!("624"));
    assert!(out["hardware"].as_array().unwrap().iter().any(|v| v.as_str().unwrap().starts_with("12 × bearing 624")));
    // Without a tensioner the idler turns on its own axle; without joints nothing is joined.
    let mut h = Fake::default();
    build(&mut h, "track", json!({"tensioner": false})).unwrap();
    assert_eq!(h.args("joint.as_built").len(), 7);
    let mut h = Fake::default();
    build(&mut h, "track", json!({"joints": false})).unwrap();
    assert!(h.joints.is_empty() && h.links.is_empty());
}

#[test]
fn the_longest_track_one_run_builds_takes_at_most_256_calls_and_a_longer_one_is_refused() {
    for pin in ["filament", "printed"] {
        // Lengthen the track a pitch at a time until it is refused.
        let mut longest = 0.0;
        for k in 4..200 {
            let centre = 11.0 * f64::from(k);
            match track_plan(&Fake::default(), json!({"pin": pin, "centre": centre})) {
                Ok(_) => longest = centre,
                Err(Failure::Input("centre", why)) => {
                    assert!(why.contains("a run has 256, 254 of them for a track"), "{why}");
                    break;
                }
                Err(e) => panic!("{pin} {centre}: {e:?}"),
            }
        }
        let mut h = Fake::default();
        let out = build(&mut h, "track", json!({"pin": pin, "centre": longest})).unwrap();
        let params = json!({"pin": pin, "centre": longest});
        let host_calls = counted(&h, &params);
        assert!(host_calls <= 254 && host_calls > 240, "{pin}: {host_calls} host calls for {} links", out["links"]);
        assert_eq!(h.calls.len(), planned_calls(&Fake::default(), params.clone()));
        let links = out["links"].as_u64().unwrap();
        println!("{pin} pins: the longest track is {longest} mm between the axles, {links} links, {host_calls} host calls");
        assert!(if pin == "printed" { links >= 65 } else { links >= 145 }, "{pin}: {links} links");
        // A preview of it takes fewer.
        let mut h = Fake { preview: true, ..Fake::default() };
        build(&mut h, "track", json!({"pin": pin, "centre": longest})).unwrap();
        assert!(h.calls.len() < 256);
    }
}

#[test]
fn a_track_preview_leaves_out_print_faces_joints_bevels_and_bridges() {
    let mut h = Fake { preview: true, ..Fake::default() };
    let out = build(&mut h, "track", json!({"pin": "printed"})).unwrap();
    assert!(h.args("body.print_face").is_empty() && h.joints.is_empty() && h.links.is_empty());
    assert!(!h.timeline.iter().any(|f| f.name.contains("bridge") || f.name.ends_with("bevels")));
    assert_eq!(out["components"].as_array().unwrap().len(), 6);
    let probe = Fake { preview: true, ..Fake::default() };
    assert_eq!(h.calls.len(), planned_calls(&probe, json!({"pin": "printed"})));
}

#[test]
fn track_inputs_are_refused_before_anything_is_built() {
    for (params, field) in [
        (json!({"pitch": 4}), "pitch"),
        (json!({"width": 8}), "width"),
        (json!({"barrel": 3}), "barrel"),
        (json!({"barrel": 9}), "barrel"),
        (json!({"pin": "steel", "barrel": 3.5}), "barrel"),
        (json!({"teeth": 13}), "teeth"),
        (json!({"wheels": 9}), "wheels"),
        (json!({"wheel": 40}), "wheel"),
        (json!({"centre": 30}), "centre"),
        (json!({"centre": 1000}), "centre"),
        (json!({"pin": "printed", "centre": 600}), "centre"),
        (json!({"hex": "24", "teeth": 8}), "hex"),
        (json!({"sprocket": "pin", "drive_pin": 6, "drive_axle": 5}), "drive_pin"),
        (json!({"sprocket": "pin", "drive_pin_length": 5, "drive_axle": 5}), "drive_pin_length"),
        (json!({"bearing": "ball", "axle": 12, "wheel": 20}), "bearing"),
        (json!({"width": 14, "pitch": 8}), "width"),
        (json!({"pitch": 6}), "pitch"),
        (json!({"link": "snap", "barrel": 3.4}), "barrel"),
    ] {
        let mut h = Fake::default();
        match build(&mut h, "track", params.clone()) {
            Err(Failure::Input(f, _)) => assert_eq!(f, field, "{params}"),
            other => panic!("{params}: {other:?}"),
        }
        assert!(nothing_built(&h), "{params}: {:?}", h.names());
    }
}

#[test]
fn every_track_part_prints_deep_in_its_flat_face() {
    use omicore::outline::{clearance, Piece};
    for ef in ["0 mm", "0.2 mm", "0.3 mm"] {
        for params in [json!({}), json!({"link": "snap", "pin": "printed", "bearing": "ball"}), json!({"pitch": 7, "width": 16, "teeth": 10, "centre": 80, "wheel": 12, "hex": "7"})] {
            let mut h = Fake::default();
            h.set_param("print_elephant_foot", ef, "mm");
            let out = build(&mut h, "track", params.clone()).unwrap_or_else(|e| panic!("{ef} {params}: {e:?}"));
            assert_eq!(out["print_faces"], out["bodies"], "{ef} {params}");
            for (body, _, at) in &h.print_faces {
                let p = [num(&at[0]), num(&at[1])];
                assert_eq!(num(&at[2]), 0.0, "{body}: on the bed");
                // The wheels: on the ring between the bore's chamfered mouth and the rim's chamfer.
                let face: Vec<Piece> = if body.starts_with("Track link") {
                    // The link: inside its side's foot along it, clear of its grooves, the knuckles' room
                    // and the window.
                    let side = h.sketch(&format!("{body} side")).unwrap();
                    assert!(clearance(&side, [p[0], 0.2]) > 0.0, "{body}: over the bed at {p:?}");
                    let cuts = h.sketch(&format!("{body} knuckles profile")).unwrap();
                    let depth = -clearance(&cuts, p);
                    assert!(depth >= omicore::kit::PRINT_FACE_MARGIN, "{body}: {p:?} is {depth} from the knuckles' room");
                    continue;
                } else if body.starts_with("Track sprocket") {
                    // Its teeth, less the nut's recess cut after (a pin drive's hole is in the sketch).
                    let mut f = h.sketch(&format!("{body} teeth")).unwrap();
                    if let Some(d) = out["sprocket"]["drive"]["nut_recess_mm"]["diameter"].as_f64() {
                        f.push(Piece::Circle { c: [0.0, 0.0], r: d / 2.0 });
                    }
                    f
                } else if body.starts_with("Track tensioner") {
                    let mut f = h.sketch(&format!("{body} foot profile")).unwrap();
                    f.extend(h.sketch(&format!("{body} holes profile")).unwrap());
                    f
                } else {
                    continue;
                };
                let depth = clearance(&face, p);
                assert!(depth >= omicore::kit::PRINT_FACE_MARGIN - 1e-6, "{ef} {params}: {body}'s print face at {p:?} is {depth:.3} deep");
            }
        }
    }
}

#[test]
fn a_track_follows_the_designs_scale_and_its_printers_fits() {
    for n in [8, 10, 12, 16, 18, 24, 28] {
        for params in [json!({}), json!({"link": "snap"}), json!({"pin": "printed", "bearing": "ball"}), json!({"sprocket": "pin"})] {
            let mut h = Fake::default();
            h.set_param("omi_scale", &n.to_string(), "");
            let out = build(&mut h, "track", params.clone()).unwrap_or_else(|e| panic!("1/{n} {params}: {e:?}"));
            assert!(h.calls.len() + 3 <= 256, "1/{n} {params}: {} calls", h.calls.len());
            assert_eq!(out["print_faces"], out["bodies"], "1/{n} {params}");
        }
    }
    // At 1/16 the pitch is 8, long enough for a barrel with three lines round the pin's loose hole
    // (4.9 mm), the track 25 wide, and the hex the 7 mm one.
    let mut h = Fake::default();
    h.set_param("omi_scale", "16", "");
    let out = build(&mut h, "track", json!({})).unwrap();
    assert_eq!((out["link"]["pitch_mm"].clone(), out["link"]["barrel_mm"].clone(), out["link"]["width_mm"].clone(), out["sprocket"]["drive"]["hex_mm"].clone()), (json!(8.0), json!(4.9), json!(25.0), json!(7.0)));
    // No hole compensation: the holes are the pin and its fit.
    let mut h = Fake::default();
    h.set_param("print_hole_comp", "0 mm", "mm");
    let out = build(&mut h, "track", json!({"parts": "link"})).unwrap();
    assert_eq!((out["link"]["hinge"]["tight_hole_mm"].clone(), out["link"]["hinge"]["loose_hole_mm"].clone()), (json!(1.7), json!(2.1)));
}

/// Where `world` lies in the frame of a part placed at `m`: the placement undone.
fn unmoved(m: &[f64], world: [f64; 3]) -> [f64; 3] {
    let d = [0, 1, 2].map(|i| world[i] - m[4 * i + 3]);
    [0, 1, 2].map(|j| (0..3).map(|i| m[4 * i + j] * d[i]).sum())
}

#[test]
fn the_tensioner_stands_clear_of_every_road_wheels_axle_as_it_slides() {
    use omicore::outline::clearance;
    let mut checked = 0;
    for n in [8, 10, 12, 16, 18, 24, 28] {
        // The scale's road wheels are where they would be without a tensioner.
        let mut h = Fake::default();
        h.set_param("omi_scale", &n.to_string(), "");
        let (with, without) = (track_plan(&h, json!({})).unwrap(), track_plan(&h, json!({"tensioner": false})).unwrap());
        assert_eq!(with.wheels, without.wheels, "1/{n}");
        for base in [json!({}), json!({"teeth": 8}), json!({"teeth": 20}), json!({"wheel": 10}), json!({"bearing": "ball", "pin": "printed", "centre": 120}), json!({"plane": "XY"})] {
            // As many road wheels as fit, then every count from one up.
            let mut h = Fake::default();
            h.set_param("omi_scale", &n.to_string(), "");
            let Ok(out) = build(&mut h, "track", base.clone()) else { continue };
            let most = out["road_wheels"]["count"].as_u64().unwrap();
            for count in 1..=most {
                let mut params = base.clone();
                params["wheels"] = json!(count);
                let what = format!("1/{n} {params}");
                let mut h = Fake::default();
                h.set_param("omi_scale", &n.to_string(), "");
                let out = build(&mut h, "track", params.clone()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
                let plan = track_plan(&h, params.clone()).unwrap();
                let tn = plan.tensioner.clone().unwrap();
                // A washer twice the axle across, with the loose fit, round each road wheel's axle.
                let washer = plan.axle + num(&out["link"]["fits"]["loose_mm"]);
                let body = out["bodies"].as_array().unwrap().iter().map(|b| b.as_str().unwrap()).find(|b| b.starts_with("Track tensioner")).unwrap();
                let outline = h.sketch(&format!("{body} profile")).unwrap();
                let plate = h.comps.iter().find(|c| c.name.starts_with("Track tensioner")).unwrap();
                let m = h.placement(plate.placed[0].0).unwrap();
                let wheels = h.comps.iter().find(|c| c.name.starts_with("Road wheel")).unwrap();
                assert_eq!(wheels.placed.len() as u64, count, "{what}");
                for (occurrence, _) in &wheels.placed {
                    // The wheel's axis in the plate's frame: past the plate's face, so the axle
                    // goes through where the plate would be, and as far from it as it slides.
                    let axis = unmoved(&m, moved(&h.placement(*occurrence).unwrap(), [0.0, 0.0, 0.0]));
                    for i in 0..=20 {
                        let slide = tn.travel * (f64::from(i) / 20.0 - 0.5);
                        let depth = clearance(&outline, [axis[0] - slide, axis[1]]);
                        assert!(depth <= -washer + 1e-6, "{what}: a road wheel's axle is {:.2} from the tensioner slid {slide:.2}, and its washer {washer:.2}", -depth);
                    }
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 300, "{checked} axles checked");
    // At 1/10 the plate stands up from the idler's axle: its slots along the track over it.
    let plan = track_plan(&Fake::default(), json!({})).unwrap();
    let tn = plan.tensioner.unwrap();
    assert!(tn.slots[0] - tn.slot_r > tn.hole / 2.0 && tn.top > tn.slots[1] + tn.slot_r && tn.below > tn.hole / 2.0, "{tn:?}");
    assert_eq!(plan.wheels.len(), 5);
    // Small road wheels round a small idler stand back from the tensioner, not beside it: the
    // last is a reach and a washer from the idler's axle.
    let params = json!({"teeth": 8, "wheel": 8});
    let plan = track_plan(&Fake::default(), params.clone()).unwrap();
    let tn = plan.tensioner.as_ref().unwrap();
    let last = plan.wheels.last().unwrap();
    assert!((plan.looped.centre() - last - (tn.reach() + plan.axle + omicore::settings::Printer::default().fit_loose)).abs() < 1e-6, "{last} {tn:?}");
    // Without a tensioner they go as near the idler as its rim lets them.
    let free = track_plan(&Fake::default(), json!({"teeth": 8, "wheel": 8, "tensioner": false})).unwrap();
    assert!(free.wheels.last().unwrap() > last, "{:?} {:?}", free.wheels, plan.wheels);
    // Road wheels low enough pass under it, as near the idler as its rim lets them.
    let low = track_plan(&Fake::default(), json!({"wheel": 8})).unwrap();
    let tn = low.tensioner.as_ref().unwrap();
    let free = track_plan(&Fake::default(), json!({"wheel": 8, "tensioner": false})).unwrap();
    assert!(low.wheel_z + low.axle + omicore::settings::Printer::default().fit_loose < -tn.below && low.wheels == free.wheels, "{low:?}");
}

#[test]
fn a_tracks_defaults_build_with_every_nozzle_at_every_scale() {
    // A wide nozzle's two lines are thick: the barrel left at 0 is thinner than 0.6 of a short
    // pitch, and the width wider than the scale's, so the sprocket's teeth keep two lines between
    // the barrels and across the links' window. A 0.4 mm nozzle's track is the scale's.
    for n in [5, 8, 10, 12, 14, 16, 18, 20, 24, 28, 32, 43] {
        for (nozzle, layers) in [("0.4 mm", &["0.12 mm", "0.2 mm", "0.28 mm"][..]), ("0.6 mm", &["0.2 mm", "0.3 mm", "0.4 mm"]), ("0.8 mm", &["0.4 mm", "0.6 mm"]), ("1 mm", &["0.5 mm", "0.8 mm"])] {
            for layer in layers {
                for params in [json!({}), json!({"link": "snap"}), json!({"parts": "link"})] {
                    let mut h = Fake::default();
                    h.set_param("omi_scale", &n.to_string(), "");
                    h.set_param("print_nozzle", nozzle, "mm");
                    h.set_param("print_layer", layer, "mm");
                    let what = format!("1/{n}, a {nozzle} nozzle, {layer} layers, {params}");
                    let out = build(&mut h, "track", params.clone()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
                    assert_eq!(out["print_faces"], out["bodies"], "{what}");
                    assert!(counted(&h, &params) <= 256, "{what}: {} calls", h.calls.len());
                    let link = &out["link"];
                    let (pitch, barrel, width) = (num(&link["pitch_mm"]), num(&link["barrel_mm"]), num(&link["width_mm"]));
                    let min_wall = 2.0 * omicore::settings::line_width(nozzle.trim_end_matches(" mm").parse().unwrap());
                    assert!(pitch - barrel - 2.0 * 0.5 >= 2.0 * min_wall - 1e-6, "{what}: {barrel} mm barrels on a {pitch} mm pitch");
                    if nozzle == "0.4 mm" && params == json!({}) {
                        let scale = omicore::settings::Scale { n: f64::from(n) };
                        assert_eq!(width, scale.size(40.0, 16.0, 1.0), "{what}");
                    }
                }
            }
        }
    }
    // At 1/16 with a 0.6 mm nozzle: the pitch the thinnest barrel needed, 8.5 mm, took a barrel
    // 0.6 of it, 5.1 mm, which left the teeth 2.4 mm between the barrels' pockets, under two
    // 0.63 mm lines, and refused the defaults; then the barrel was 4.9, the teeth 2.6. Now the
    // barrel holds three of those lines round the pin's loose hole, 6.1 mm, on the pitch that
    // leaves its teeth two: 10.
    let mut h = Fake::default();
    h.set_param("omi_scale", "16", "");
    h.set_param("print_nozzle", "0.6 mm", "mm");
    let out = build(&mut h, "track", json!({})).unwrap();
    assert_eq!((out["link"]["pitch_mm"].clone(), out["link"]["barrel_mm"].clone(), out["link"]["width_mm"].clone()), (json!(10.0), json!(6.1), json!(25.0)));
    // At 1/24 the scale's 16 mm track left its teeth 0.86 mm across the window: it is wider.
    let mut h = Fake::default();
    h.set_param("omi_scale", "24", "");
    h.set_param("print_nozzle", "0.6 mm", "mm");
    let out = build(&mut h, "track", json!({})).unwrap();
    assert!(num(&out["link"]["width_mm"]) > 16.0, "{}", out["link"]);
    // A barrel or a width typed is still refused where the teeth have no room.
    let mut h = Fake::default();
    h.set_param("omi_scale", "16", "");
    h.set_param("print_nozzle", "0.6 mm", "mm");
    assert!(matches!(build(&mut h, "track", json!({"pitch": 8.5, "barrel": 5.1})), Err(Failure::Input("barrel", _))));
    assert!(matches!(build(&mut h, "track", json!({"width": 16})), Err(Failure::Input("width", _))));
    assert!(nothing_built(&h));
    assert!(nothing_built(&h));
}

/// The weak loads accepted, each its body's name's start, its line's start and why, with the
/// layer-lines audit's rank and issue (docs/audits/layer-lines.md).
const ACCEPTED_WEAK: &[(&str, &str, &str)] = &[
    ("Clamping hub", "the clamp screw's thread, cut in the jaw:", "a screw tapped across a standing collar lies in the layers; ranked 11 (#85): Screw holds in: Nut puts a nut in a pocket, which only presses the layers. Tapped stays the default, as designs and scripts recorded with it keep their raw inputs"),
    ("Set-screw hub", "the set screw's thread, cut in the collar:", "as the clamping hub's (ranked 11, #85): a nut in a slot, or a D or hex bore to carry the torque"),
    ("Wheel adaptor", "the set screw's thread, cut in the collar:", "as the clamping hub's (ranked 11, #85)"),
    ("Rim", "the barrel, bent off the beadlock's seat by knocks on the tire, its root's chamfer cut short by the seat's nut pockets:", "the nuts drop into their pockets from the seat's top, beside the barrel's root: a chamfer ring as wide as the wall (1.4 mm) would roof them over, so it stops 0.4 mm short of them, 0.5 mm wide at 1/10; ranked 19 (#85): Beadlock fixing: Tapped leaves it 1.8 mm at 1/10"),
    ("Rim", "the barrel, bent off the beadlock's seat by knocks on the tire, its root's chamfer cut short by the seat's inserts:", "as the nut pockets' (ranked 19, #85): the inserts go in from the seat's top, and the ring stops 0.4 mm short of their holes, 1 mm wide at 1/10"),
    ("Track link", "the guide horns on the snap arms,", "a snap link's horns stand on its arms, which spread to let the next link in: a flare would bridge the gap beside them, and the arm is as wide as the horn; ranked 2 (#85): pinned links, or snap links in nylon or TPU"),
    ("Track link", "the centre knuckle round its pin's press fit, its barrel as thin as the typed pitch leaves room for:", "a pitch typed short leaves room for a thinner barrel than three lines round the pin's hole: 4.3 mm on a 7 mm pitch (the sprocket's teeth between the barrels), or the barrel a 9 mm pitch had at 1/8 with printed pins (its sprocket's hub between the barrels' pockets); kept, as it built before, rather than refused (ranked 20, #85). The scale's own pitch has three lines: 8 mm from 1/16 down"),
    ("Track link", "the outer knuckles round the turning pin, pulled by the track, its barrel as thin as the typed pitch leaves room for:", "as the centre knuckle's (ranked 20, #85)"),
];

/// The scales the sweep runs every entry's defaults at.
const SWEEP_SCALES: [&str; 11] = ["5", "6", "8", "10", "12", "16", "18", "20", "24", "28", "32"];

/// The sweep's runs a scale or a class refuses, as the form would: each a run's label. From 1/16
/// down the 7 mm hex is too small for two ball bearings; from 1/20 down (and on the micro class)
/// a beadlock's screws find no room inside the barrel; at 1/32 the track's 9 mm wheels hold no
/// bearings.
const SWEEP_REFUSED: &[&str] = &[
    r#"hub {"bearing":"ball","nut":"nut","style":"free"} at 1/16"#,
    r#"hub {"bearing":"ball","nut":"nut","style":"free"} at 1/18"#,
    r#"hub {"bearing":"ball","nut":"nut","style":"free"} at 1/20"#,
    r#"hub {"bearing":"ball","nut":"nut","style":"free"} at 1/24"#,
    r#"hub {"bearing":"ball","nut":"nut","style":"free"} at 1/28"#,
    r#"hub {"bearing":"ball","nut":"nut","style":"free"} at 1/32"#,
    r#"rim {"beadlock":"ring","beadlock_fixing":"nut","tire":true} at 1/20"#,
    r#"rim {"beadlock":"ring","beadlock_fixing":"nut","tire":true} at 1/24"#,
    r#"rim {"beadlock":"ring","beadlock_fixing":"insert","tire":true} at 1/24"#,
    r#"rim {"beadlock":"ring","beadlock_fixing":"tapped","tire":true} at 1/24"#,
    r#"rim {"beadlock":"ring","beadlock_fixing":"nut","tire":true} at 1/28"#,
    r#"rim {"beadlock":"ring","beadlock_fixing":"insert","tire":true} at 1/28"#,
    r#"rim {"beadlock":"ring","beadlock_fixing":"tapped","tire":true} at 1/28"#,
    r#"rim {"beadlock":"ring","beadlock_fixing":"nut","tire":true} at 1/32"#,
    r#"rim {"beadlock":"ring","beadlock_fixing":"insert","tire":true} at 1/32"#,
    r#"rim {"beadlock":"ring","beadlock_fixing":"tapped","tire":true} at 1/32"#,
    r#"track {"bearing":"ball","sprocket":"pin"} at 1/32"#,
    "rim micro beadlock",
];

/// A design parameter: its name, expression and unit.
type Setting = (&'static str, &'static str, &'static str);

/// The printer settings each host case's design holds (plugin-tests/*.sc), as the fake takes them.
const DESIGNS: &[(&str, &[Setting])] = &[
    ("elephant-foot-0.3.sc", &[("print_elephant_foot", "0.3 mm", "mm")]),
    ("layer-0.28.sc", &[("print_layer", "0.28 mm", "mm")]),
    ("no-hole-compensation.sc", &[("print_hole_comp", "0 mm", "mm")]),
    ("nozzle-0.2.sc", &[("print_nozzle", "0.2 mm", "mm")]),
    ("nozzle-0.6-scale-16.sc", &[("print_nozzle", "0.6 mm", "mm"), ("omi_scale", "16", "")]),
    ("nozzle-0.6-scale-28.sc", &[("print_nozzle", "0.6 mm", "mm"), ("omi_scale", "28", "")]),
    ("overhang-35.sc", &[("print_overhang", "35 deg", "deg")]),
    ("scale-16.sc", &[("omi_scale", "16", "")]),
    ("scale-24.sc", &[("omi_scale", "24", "")]),
];

type SweepRun = (String, String, Value, Vec<(String, String, String)>);

/// Every printed body every entry makes, with its defaults, with each of its host cases' inputs (in
/// their design) and with the sizes a mitigation depends on, declares its loads against its layers,
/// and none is weak but those [`ACCEPTED_WEAK`] lists.
#[test]
fn every_printed_body_declares_its_loads_and_none_is_weak_unless_accepted() {
    const ENTRIES: [&str; 4] = ["hub", "rim", "tire", "track"];
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("plugin-tests");
    let mut runs: Vec<SweepRun> = ENTRIES.iter().map(|e| (format!("{e} defaults"), e.to_string(), json!({}), vec![])).collect();
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(Result::ok).map(|f| f.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    files.sort();
    for path in files {
        let case: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let design = case.get("design").and_then(Value::as_str).unwrap_or_default();
        let entry = case["entry"].as_str().unwrap_or_default().to_string();
        if entry == "edit" || case["expect"].get("error").is_some() || design.starts_with("recorded-") {
            continue;
        }
        let settings = match design {
            "" => vec![],
            d => DESIGNS.iter().find(|(n, _)| *n == d).unwrap_or_else(|| panic!("{}: no settings for {d}", path.display())).1.iter().map(|(a, b, c)| (a.to_string(), b.to_string(), c.to_string())).collect(),
        };
        runs.push((path.file_name().unwrap().to_string_lossy().into_owned(), entry, case["params"].clone(), settings));
    }
    // What the host cases leave out, where a mitigation depends on a size: every entry's defaults
    // at every scale; every hub style; the rim's faces, drives, beadlock fixings and tire; the
    // tire's printed insert; the track's links, pins, drives and bearings; and a 0.6 mm nozzle.
    let scaled = |entry: &str, params: Value, scale: &str| -> SweepRun { (format!("{entry} {params} at 1/{scale}"), entry.to_string(), params, vec![("omi_scale".to_string(), scale.to_string(), String::new())]) };
    let mut more = vec![];
    for scale in SWEEP_SCALES {
        for entry in ENTRIES {
            more.push(scaled(entry, json!({}), scale));
        }
        for style in ["clamp", "setscrew", "adaptor", "free"] {
            more.push(scaled("hub", json!({"style": style}), scale));
            more.push(scaled("hub", json!({"style": style, "nut": "nut", "bearing": "ball"}), scale));
        }
        more.push(scaled("hub", json!({"pin": "steel"}), scale));
        for face in ["holes", "solid"] {
            more.push(scaled("rim", json!({"face": face}), scale));
        }
        more.push(scaled("rim", json!({"drive": "pin"}), scale));
        for fixing in ["nut", "insert", "tapped"] {
            more.push(scaled("rim", json!({"beadlock": "ring", "beadlock_fixing": fixing, "tire": true}), scale));
        }
        more.push(scaled("tire", json!({"insert": "printed"}), scale));
        more.push(scaled("track", json!({"link": "snap"}), scale));
        more.push(scaled("track", json!({"pin": "printed"}), scale));
        more.push(scaled("track", json!({"pin": "filament3"}), scale));
        more.push(scaled("track", json!({"sprocket": "pin", "bearing": "ball"}), scale));
    }
    for scale in ["10", "16", "24", "32"] {
        for entry in ENTRIES {
            let (label, entry, params, mut settings) = scaled(entry, json!({}), scale);
            settings.push(("print_nozzle".to_string(), "0.6 mm".to_string(), "mm".to_string()));
            more.push((format!("{label}, a 0.6 mm nozzle"), entry, params, settings));
        }
    }
    runs.extend(more);
    for class in ["touring", "crawler", "buggy", "truck", "buggy8", "monster", "micro"] {
        runs.push((format!("rim {class}"), "rim".to_string(), json!({"class": class, "tire": true}), vec![]));
        runs.push((format!("rim {class} beadlock"), "rim".to_string(), json!({"class": class, "beadlock": "ring"}), vec![]));
    }
    for (entry, params) in [
        ("rim", json!({"face": "dish", "offset": 10})),
        ("rim", json!({"face": "dish", "offset": 12, "drive": "pin"})),
        ("rim", json!({"class": "truck", "face": "dish", "offset": 20})),
        ("track", json!({"pitch": 7, "width": 24, "centre": 120, "teeth": 14})),
        ("track", json!({"teeth": 8, "pitch": 14, "width": 60, "centre": 300})),
        ("track", json!({"hex": "17", "teeth": 20})),
        ("track", json!({"width": 20})),
        ("track", json!({"width": 60})),
    ] {
        runs.push((format!("{entry} {params}"), entry.to_string(), params, vec![]));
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
            // Inputs that do not fit (at a scale, or a class) are refused: those are counted, and
            // must be the ones [`SWEEP_REFUSED`] expects.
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

/// The most host calls a run makes, pinned: the longest tracks one run builds (the host case
/// track-longest, 759 mm between the axles on filament pins, and 319 mm on printed pins), and a
/// rim with its tire, insert and beadlock ring at their most: every class, fixing and insert, the
/// most screws, spokes and vents. Each must stay within the 256 a run has, two to spare; a change
/// that adds calls changes these numbers.
#[test]
fn the_worst_cases_host_calls_are_pinned() {
    for (params, calls) in [(json!({"centre": 759}), TRACK_LONGEST), (json!({"centre": 319, "pin": "printed"}), TRACK_WORST)] {
        let mut h = Fake::default();
        build(&mut h, "track", params.clone()).unwrap();
        assert_eq!(counted(&h, &params), calls, "{params}");
    }
    let mut worst = (0, Value::Null);
    for class in ["scale", "touring", "crawler", "buggy", "truck", "buggy8", "monster", "micro"] {
        for fixing in ["nut", "insert", "tapped"] {
            for insert in ["webs", "printed", "foam", "solid"] {
                for face in ["spokes", "holes", "solid"] {
                    let params = json!({"class": class, "beadlock": "ring", "beadlock_fixing": fixing, "beadlock_screws": 24, "tire": true, "insert": insert, "face": face, "spokes": 12, "vents": 8, "firmness": "firm"});
                    let mut h = Fake::default();
                    if build(&mut h, "rim", params.clone()).is_ok() {
                        // The fake does not record progress reports: the rim sends six with its beadlock and tire, and the run its last.
                        let calls = h.calls.len() + RIM_PROGRESS;
                        if calls > worst.0 {
                            worst = (calls, params);
                        }
                    }
                }
            }
        }
    }
    assert_eq!(worst.0, RIM_WORST, "{}", worst.1);
}

const _: () = assert!(TRACK_LONGEST <= 254 && TRACK_WORST <= 254 && RIM_WORST <= 254);

/// The host calls of the longest track one run builds on filament pins and on printed pins (two
/// of the run's 256 kept spare), and of the rim, tire and beadlock with the most.
const TRACK_LONGEST: usize = 253;
const TRACK_WORST: usize = 254;
const RIM_WORST: usize = 70;
/// The progress reports a rim's run sends, which SolidCraft counts as host calls.
const RIM_PROGRESS: usize = 7;

/// How many times a printed shaft's torque the load whose line starts `what` carries, as the
/// body's layer lines say it ("{x} times"); None where it is not sized.
fn times_said(out: &Value, what: &str) -> Option<f64> {
    let ll = &out["layer_lines"][0];
    let line = ll.get("mitigated").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).find(|l| l.starts_with(what))?;
    let before = line.split(" times").next()?;
    before.rsplit(' ').next()?.parse().ok()
}

/// A clamping hub's slit runs down the collar to the cone's top and stops there: the collar,
/// slit, carries the shaft's torque as an open ring, and the cone's neck carries it on into the
/// hex as a closed one. Slit through the neck too, as it was, the neck would carry 1.5 times a
/// printed 5 mm shaft at 1/10 and 0.28 of a 4 mm one from 1/16 down: weak.
#[test]
fn a_clamping_hubs_slit_stops_over_its_cones_neck() {
    for (scale, collar, neck, open) in [("10", 10.9, 5.7, 1.5), ("16", 11.3, 1.8, 0.2), ("24", 11.3, 1.8, 0.2), ("32", 11.3, 1.8, 0.2)] {
        let mut h = Fake::default();
        h.set_param("omi_scale", scale, "");
        let out = build(&mut h, "hub", json!({"style": "clamp"})).unwrap();
        assert_eq!(times_said(&out, "the collar, carrying the shaft's torque from its jaws down to the cone"), Some(collar), "1/{scale}: {}", out["layer_lines"]);
        assert_eq!(times_said(&out, "the cone's neck under the slit"), Some(neck), "1/{scale}: {}", out["layer_lines"]);
        assert!(out["layer_lines"][0]["mitigated"].as_array().unwrap().iter().any(|l| l.as_str().unwrap().contains("slit, an open ring")));
        // The slit starts at the cone's top and runs out through the collar's.
        let (cone, length) = (num(&out["collar_mm"]["cone"]), num(&out["collar_mm"]["length"]));
        let slit = h.timeline.iter().find(|f| f.name.ends_with(" slit")).unwrap();
        assert!((num(&slit.args["distance"]) - (length - cone + 0.5)).abs() < 1e-3, "1/{scale}: {}", slit.args);
        // Open, the neck would be weak from 1/16 down.
        let entry = entries::find("hub").unwrap();
        let params = json!({"style": "clamp"});
        let p = schema::Params::check(&entry, &params).unwrap();
        let mut probe = Fake::default();
        probe.set_param("omi_scale", scale, "");
        let ctx = entries::Ctx::read(&mut probe).unwrap();
        let plan = entries::hub::plan(&p, &ctx).unwrap();
        let r = plan.hex.af / 2.0 - entries::hub::CONE_INSET;
        let slit_open = ctx.twist_times(plan.bore.reach(), r, Some(entries::hub::SLIT), plan.shaft).unwrap();
        assert_eq!((slit_open * 10.0).floor() / 10.0, open, "1/{scale}: {slit_open}");
    }
}

/// A set-screw hub with its nut, typed a collar long enough before the nut's slot kept two lines at
/// its corners (10 mm on a 12 mm hex, which then needed 9.63), is raised to the 10.1 mm it needs
/// now, and says so, built or edited; a collar too short then is still refused.
#[test]
fn a_collar_typed_for_the_narrower_nut_collar_is_raised_not_refused() {
    let params = json!({"style": "setscrew", "nut": "nut", "hex": "12", "collar": 10});
    let mut h = Fake::default();
    let out = build(&mut h, "hub", params.clone()).unwrap();
    assert_eq!(out["collar_mm"]["length"], json!(10.1));
    let warnings: Vec<&str> = out["warnings"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(warnings.iter().any(|w| w.contains("collar was 10 mm") && w.contains("raised to 10.1 mm")), "{warnings:?}");
    // Its record, edited: the same collar typed, a D bore; then back.
    let mut h = Fake::default();
    let out = edit(&mut h, "hub", params.clone());
    assert_eq!(out["collar_mm"]["length"], json!(10.1));
    let out = edit(&mut h, "hub", json!({"style": "setscrew", "nut": "nut", "hex": "12", "collar": 10, "bore_shape": "d", "op": "1"}));
    assert_eq!(out["collar_mm"]["length"], json!(10.1), "{out}");
    let out = edit(&mut h, "hub", json!({"style": "setscrew", "nut": "nut", "hex": "12", "collar": 10, "op": "1"}));
    assert_eq!(out["collar_mm"]["length"], json!(10.1));
    // Under the old least, refused as before.
    let mut h = Fake::default();
    assert!(matches!(build(&mut h, "hub", json!({"style": "setscrew", "nut": "nut", "hex": "12", "collar": 9.6})), Err(Failure::Input("collar", _))));
    assert!(nothing_built(&h));
}

/// A free hub's lower bearing seat's roof is on the layer boundary nearest the bearing's width: it
/// stands at most half a layer proud of the hex's end or sunk in it.
#[test]
fn a_free_hubs_lower_bearing_sits_within_half_a_layer_of_the_hexs_end() {
    for scale in ["5", "8", "10", "12"] {
        let mut h = Fake::default();
        h.set_param("omi_scale", scale, "");
        let out = build(&mut h, "hub", json!({"style": "free", "bearing": "ball"})).unwrap();
        let name = out["bearings"]["bearing"].as_str().unwrap();
        let b = omicore::hardware::BEARINGS.iter().find(|b| b.name == name).unwrap();
        let seat = h.timeline.iter().find(|f| f.name.ends_with(" lower seat")).unwrap();
        let roof = num(&seat.args["distance"]) + entries::Ctx::defaults().bed_chamfer();
        assert!((roof - b.width_shielded).abs() <= 0.1 + 1e-6, "1/{scale}: {roof} for a {} mm bearing", b.width_shielded);
        assert!(((roof / 0.2).round() * 0.2 - roof).abs() < 1e-6, "1/{scale}: {roof} is not a whole number of layers");
    }
}

/// Between a free hub's bearing seats, the hanging hole's layers end on the upper seat's floor or a
/// layer or more under it, never a sliver of a layer: on 0.28 mm layers a 12 mm hex's last bridge
/// layer once ended 0.14 mm under the upper MR85 seat, leaving a ring that thin round the next.
#[test]
fn a_free_hubs_seat_bridges_leave_no_sliver_under_the_upper_seat() {
    let mut checked = 0;
    for layer in ["0.12 mm", "0.2 mm", "0.28 mm", "0.32 mm"] {
        for thickness in [0.0, 5.2, 6.5, 7.0, 9.0] {
            for hex in ["12", "17"] {
                let mut h = Fake::default();
                h.set_param("print_layer", layer, "mm");
                let Ok(_) = build(&mut h, "hub", json!({"style": "free", "bearing": "ball", "hex": hex, "thickness": thickness})) else { continue };
                let lh: f64 = layer.trim_end_matches(" mm").parse().unwrap();
                let at = |f: &omicore::fake::Feat| -> f64 { h.timeline.iter().find(|g| g.name == format!("{} profile", f.name)).unwrap().args["plane"]["distance"].as_str().unwrap().parse().unwrap() };
                let upper = h.timeline.iter().find(|f| f.name.ends_with(" upper seat")).unwrap();
                let upper_z = at(upper);
                let mut tops: Vec<f64> = h.timeline.iter().filter(|f| f.name.contains("seat bridge") && !f.name.ends_with("profile")).map(|f| at(f) + num(&f.args["distance"])).collect();
                if let Some(axle) = h.timeline.iter().find(|f| f.name.ends_with(" axle hole")) {
                    // The round hole goes on from the last bridge's top to the seat.
                    assert!(at(axle) >= upper_z - lh - 1e-6 || (at(axle) + num(&axle.args["distance"])) > upper_z, "{layer} {thickness} {hex}");
                    tops.push(at(axle));
                }
                let last = tops.iter().copied().fold(f64::MIN, f64::max);
                assert!(last >= upper_z - 1e-6 || upper_z - last >= lh - 1e-6, "{layer}, {thickness} mm, hex {hex}: the cuts end {:.3} mm under the upper seat", upper_z - last);
                checked += 1;
            }
        }
    }
    assert!(checked >= 20, "{checked}");
}

/// The guide horns pass a sprocket's hub at their tips, the horns' height in from the links' inner
/// faces as they wrap it: where a hub that stands past them would reach them, they are shorter. A
/// horn thickened with no room to flare is said to be sized by its thickness; a flare is a printed
/// line wide or none.
#[test]
fn horns_clear_a_sprockets_hub_and_are_sized_thick_or_flared() {
    for width in [16, 17, 18, 19, 20] {
        let mut h = Fake::default();
        h.set_param("omi_scale", "6", "");
        let plan = track_plan(&h, json!({"teeth": 8, "hex": "14", "width": width})).unwrap();
        let (wide, tall, _) = plan.link.horn.unwrap();
        let step = 2.0 * std::f64::consts::PI / 8.0;
        let inner_face = plan.sprocket.radius() * (step / 2.0).cos() - plan.link.r;
        let boss = plan.boss.unwrap();
        // The hub stands past the horns' inner edges: their tips clear it.
        let past = plan.height - plan.tooth_width / 2.0 > f64::from(width) / 2.0 - wide - plan.link.gap;
        assert!(past && boss <= inner_face - tall - 0.5 + 1e-6, "width {width}: the horns' tips {:.2} from the axle, the hub {boss:.2}", inner_face - tall);
        let out = build(&mut h, "track", json!({"teeth": 8, "hex": "14", "width": width})).unwrap();
        assert!(omicore::grain::audit(&out, &[]).is_empty(), "width {width}: {:?}", omicore::grain::audit(&out, &[]));
    }
    // Narrow links on a fine nozzle: the horns thicker, with no room for a flare, and sized.
    for scale in ["5", "6", "8"] {
        let mut h = Fake::default();
        h.set_param("omi_scale", scale, "");
        h.set_param("print_nozzle", "0.2 mm", "mm");
        let out = build(&mut h, "track", json!({"width": 10})).unwrap();
        assert_eq!(out["link"]["horns_mm"]["flare"], json!(0.0));
        let link = out["layer_lines"].as_array().unwrap().iter().find(|l| l["body"].as_str().unwrap().starts_with("Track link")).unwrap();
        let horns = link["mitigated"].as_array().unwrap().iter().filter_map(Value::as_str).find(|l| l.starts_with("the guide horns")).unwrap_or_else(|| panic!("1/{scale}: {link}"));
        assert!(horns.contains("1.5 mm thick, so across the layers"), "{horns}");
        assert!(out.get("warnings").is_none(), "1/{scale}: {}", out["warnings"]);
    }
    let link = entries::track::plan(&schema::Params::check(&entries::find("track").unwrap(), &json!({})).unwrap(), &entries::Ctx::defaults()).unwrap().link;
    let plain = link.horn_bending(0.0).unwrap();
    assert_eq!(link.flare_for(0.46, 0.3, plain, 0.42), (0.0, 0.46 * plain / plain));
}

/// A script that ran with only a tooth count still runs: many teeth on the scale's longer pitch
/// take a longer centre than the scale's. A typed pitch whose sprocket has no hub room between
/// barrels with three lines takes the barrel it had, and its knuckles are warned of.
#[test]
fn a_tooth_count_or_a_typed_pitch_that_built_still_builds() {
    for scale in ["18", "20", "24", "28"] {
        let mut h = Fake::default();
        h.set_param("omi_scale", scale, "");
        assert!(build(&mut h, "track", json!({"teeth": 30})).is_ok(), "1/{scale}");
    }
    let mut h = Fake::default();
    h.set_param("omi_scale", "8", "");
    h.set_param("print_nozzle", "0.2 mm", "mm");
    let out = build(&mut h, "track", json!({"pitch": 9, "pin": "printed"})).unwrap();
    assert_eq!(out["link"]["barrel_mm"], json!(5.4));
    let warnings: Vec<&str> = out["warnings"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(warnings.iter().any(|w| w.contains("knuckle") && w.contains("its barrel as thin as the typed pitch leaves room for")), "{warnings:?}");
    assert!(omicore::grain::audit(&out, ACCEPTED_WEAK).is_empty());
}
