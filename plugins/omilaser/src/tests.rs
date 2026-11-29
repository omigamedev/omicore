//! The commands each entry sends, checked against omicore's fake host, which keeps a small model
//! of a SolidCraft design and answers from it where the plugin reads the answer.

use super::*;
use omicore::fake::Plugin;
use omicore::laser::{parse_role_name, Role};
use omicore::outline::{clearance, Piece};
use omicore::schema;
use serde_json::{json, Value};

/// OmiLaser, as the fake host sees it.
pub(crate) struct Laser;

impl Plugin for Laser {
    const COMMANDS: &'static [&'static str] = &COMMANDS;
    const EDIT: bool = true;
    const JOINTS_AT_ONCE: bool = true;
}

/// The fake host, holding OmiLaser to the commands its manifest lists.
pub(crate) type Fake = omicore::fake::Fake<Laser>;

fn run(h: &mut Fake, entry: &str, params: Value) -> Result<Value, Failure> {
    entries::execute(h, entry, &params)
}

fn built(entry: &str, params: Value) -> (Fake, Value) {
    let mut h = Fake::default();
    let out = run(&mut h, entry, params.clone()).unwrap_or_else(|e| panic!("{entry} {params}: {e:?}"));
    (h, out)
}

/// The field a refusal names, after checking that it built nothing.
fn refused_in(h: &mut Fake, entry: &str, params: Value) -> &'static str {
    let before = h.features().len();
    match run(h, entry, params.clone()) {
        Err(Failure::Input(field, why)) => {
            assert_eq!(h.features().len(), before, "{entry} {params}: refused after building {:?}", h.features());
            assert!(!why.is_empty());
            field
        }
        other => panic!("{entry} {params}: {other:?}"),
    }
}

fn refused(entry: &str, params: Value) -> &'static str {
    refused_in(&mut Fake::default(), entry, params)
}

/// The sketches sent, by name.
fn sketch_names(h: &Fake) -> Vec<String> {
    h.sketches().iter().map(|s| s["name"].as_str().unwrap().to_owned()).collect()
}

/// The radii of the circles of the sketch called `name`.
fn radii(h: &Fake, name: &str) -> Vec<f64> {
    h.sketch(name).unwrap_or_else(|| panic!("no sketch `{name}` in {:?}", sketch_names(h))).iter().filter_map(|p| if let Piece::Circle { r, .. } = p { Some(*r) } else { None }).collect()
}

fn texts(v: &Value) -> Vec<&str> {
    v.as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect()
}

#[test]
fn the_manifest_is_written_from_the_entries() {
    let text = plugin_json();
    let m: Value = serde_json::from_str(&text).unwrap();
    let names: Vec<&str> = m["runtime"]["entries"].as_array().unwrap().iter().map(|e| e["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["laser", "plate", "box", "gear-plate", "engrave-jig", "layout", "edit"]);
    assert!(names.len() <= 32);
    assert!(text.len() < 64 * 1024, "plugin.json is {} bytes; SolidCraft reads at most 64 KiB", text.len());
    assert_eq!((&m["id"], &m["name"], &m["version"]), (&json!("omilaser"), &json!("OmiLaser"), &json!("0.51.0")));
    assert_eq!(m["min_host_version"], json!("0.51.0"));
    assert_eq!(m["updates"], json!({"github": "omigamedev/omilaser"}));
    assert_eq!(m["runtime"]["commands"], json!(EDIT.commands(&COMMANDS)));
    let mut sorted = COMMANDS.to_vec();
    sorted.sort_unstable();
    assert_eq!(sorted, COMMANDS, "the commands are listed sorted");
    assert_eq!(m["runtime"]["ribbon_groups"], json!([{"label": "Laser", "icon": "icons/laser-group.svg", "entries": names}]));
    // The laser's form asks the dialog hook for the design's profile.
    assert!(m["capabilities"].as_array().unwrap().contains(&json!("dialog@0.1")));
    assert_eq!(m["runtime"]["entries"][0]["dialog_hook"], json!(true));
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
}

#[test]
fn every_field_explains_itself_and_every_picture_is_in_the_package() {
    let mut named = std::collections::BTreeSet::new();
    for entry in entries::all().into_iter().chain([EDIT.entry()]) {
        for field in &entry.fields {
            assert!(!field.help.is_empty(), "{}.{} has no help", entry.name, field.key);
            if let Some(url) = field.link {
                assert!(url.starts_with("https://github.com/omigamedev/omilaser#") && url.len() > 39, "{}.{}: {url}", entry.name, field.key);
            }
            if let schema::Ty::Choice { options, .. } = &field.ty {
                assert!(options.iter().all(|o| !o.tip.is_empty()), "{}.{}: an option has no tooltip", entry.name, field.key);
                let pictured = options.iter().filter(|o| o.image.is_some()).count();
                assert!(pictured == 0 || pictured == options.len(), "{}.{}: {pictured} of {} options have a picture", entry.name, field.key, options.len());
                named.extend(options.iter().filter_map(|o| o.image));
            }
        }
    }
    // The choices of shapes are shown: the test pieces, the plates, the templates, the joints and
    // the lids.
    for (entry, key) in [("laser", "piece"), ("plate", "kind"), ("plate", "trace"), ("box", "style"), ("box", "lid"), ("gear-plate", "kind"), ("gear-plate", "style"), ("engrave-jig", "artwork"), ("engrave-jig", "registration")] {
        let e = entries::find(entry).unwrap();
        let schema::Ty::Choice { options, .. } = &e.field(key).unwrap().ty else { panic!("{entry}.{key}") };
        assert!(options.iter().all(|o| o.image.is_some()), "{entry}.{key}");
    }
    assert!(named.len() <= 256, "{} pictures", named.len());
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("pictures");
    // omicore's shared fields' pictures (the bore's shapes) are omicore's: build.sh copies them.
    let core = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/omicore/pictures");
    for path in &named {
        let name = path.strip_prefix("pictures/").unwrap_or_else(|| panic!("{path} is not under pictures/"));
        assert!(name.ends_with(".png") && name.bytes().all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c)), "{path}");
        let found = if dir.join(name).is_file() { dir.join(name) } else { core.join(name) };
        let bytes = std::fs::read(found).unwrap_or_else(|e| panic!("{path}: {e} (tools/make_pictures.py draws it)"));
        assert!(bytes.len() <= 512 * 1024, "{path} is {} bytes", bytes.len());
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "{path} is not a PNG");
        let side = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
        assert!((1..=1024).contains(&side(16)) && (1..=1024).contains(&side(20)), "{path} is {} x {}", side(16), side(20));
    }
    for file in std::fs::read_dir(&dir).unwrap() {
        let name = file.unwrap().file_name().into_string().unwrap();
        assert!(named.contains(format!("pictures/{name}").as_str()), "pictures/{name} is shown by no option");
    }
    let icons = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("icons");
    for icon in entries::all().iter().map(|e| e.icon).chain([EDIT.entry().icon, "icons/laser-group.svg"]) {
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
    assert_eq!(linked.len(), 21, "{linked:?}");
}

/// Every role sketch a run made, read back: (part, role, as drawn, its own settings).
fn roles(h: &Fake) -> Vec<(String, Role, bool, bool)> {
    sketch_names(h).iter().filter_map(|n| parse_role_name(n)).map(|(p, r, q)| (p, r, q.as_drawn, q.setting.is_some())).collect()
}

#[test]
fn the_profile_is_saved_as_the_designs_laser_parameters() {
    let (h, out) = built("laser", json!({}));
    // Every parameter added, none changed: a 10 W diode cutting 3 mm birch plywood.
    assert_eq!(out["parameters"]["changed"], json!([]));
    assert_eq!(out["parameters"]["added"].as_array().unwrap().len(), omicore::laser::profile::parameters(&omicore::laser::Profile::default()).len());
    assert_eq!(h.param("laser_material"), Some("plywood"));
    assert_eq!(h.param("laser_kerf"), Some("0.1 mm"));
    assert_eq!(h.param("laser_cut_speed"), Some("3"));
    assert_eq!(out["outlines_grow_mm"], json!(0.05));
    assert!(texts(&out["notes"]).iter().any(|n| n.contains("clear acrylic")), "{out}");
    // MDF at 20 W, the kerf read off the comb: the settings follow the material, the kerf is the one given.
    let mut h = h;
    run(&mut h, "laser", json!({"material": "mdf", "watts": 20, "kerf": 0.12})).unwrap();
    let p = omicore::laser::read(&mut h).unwrap();
    assert_eq!((p.material.as_str(), p.watts, p.kerf, p.sheet), ("mdf", 20.0, 0.12, 3.0));
    assert_eq!((p.cut.speed, p.cut.passes, p.engrave.power), (2.0, 4, 50.0));
    // A speed set stays set when the material changes; the others follow.
    run(&mut h, "laser", json!({"cut_speed": 2.5})).unwrap();
    run(&mut h, "laser", json!({"material": "acrylic"})).unwrap();
    let p = omicore::laser::read(&mut h).unwrap();
    assert_eq!((p.cut.speed, p.cut.passes, p.score.power), (2.5, 2, 25.0));
    // The kerf made up on LightBurn's layer: the outlines are drawn as they come out.
    run(&mut h, "laser", json!({"kerf_in": "layer"})).unwrap();
    assert_eq!(omicore::laser::read(&mut h).unwrap().half_kerf(), 0.0);
}

#[test]
fn the_forms_open_with_the_designs_profile() {
    let mut h = Fake::default();
    // No profile: the defaults, the table's numbers shown as 0.
    let patch = entries::update_fields(&mut h, "laser", &json!({})).unwrap();
    assert_eq!((patch["material"]["default"].clone(), patch["cut_speed"]["default"].clone(), patch["kerf"]["default"].clone()), (json!("plywood"), json!(0.0), json!(0.0)));
    assert!(patch["cut_speed"]["hint"].as_str().unwrap().contains("3 mm/s"), "{patch}");
    run(&mut h, "laser", json!({"material": "card", "cut_speed": 12, "kerf": 0.08})).unwrap();
    let patch = entries::update_fields(&mut h, "laser", &json!({"material": "felt"})).unwrap();
    assert_eq!((patch["material"]["default"].clone(), patch["cut_speed"]["default"].clone(), patch["kerf"]["default"].clone()), (json!("card"), json!(12.0), json!(0.08)));
    // The hint follows the form's material.
    assert!(patch["sheet"]["hint"].as_str().unwrap().contains("wool felt"), "{patch}");
    assert_eq!(entries::update_fields(&mut h, "plate", &json!({})).unwrap(), json!({}));
}

#[test]
fn what_the_laser_form_saves_the_profile_reads() {
    // Under the reader's floors, a number the form took was saved, and every laser part then
    // refused the design's profile: the form refuses it, naming its field, and saves nothing.
    for (field, v) in [("kerf", 0.005), ("sheet", 0.03), ("cut_power", 0.5), ("score_speed", 0.05), ("interval", 0.005)] {
        let mut h = Fake::default();
        assert_eq!(refused_in(&mut h, "laser", json!({ field: v })), field);
        assert!(h.param("laser_kerf").is_none(), "{field} = {v}: the profile was saved");
    }
    // Every number the profile's fields take, from the least to the most: what is saved reads back.
    let e = entries::find("laser").unwrap();
    for field in e.fields.iter().filter(|f| f.when.as_ref().is_some_and(|_| f.key != "play")) {
        let values: Vec<f64> = match field.ty {
            schema::Ty::Num { min, max, .. } => [0.0, 0.001, 0.005, 0.009, 0.01, 0.03, 0.05, 0.09, 0.1, 0.5, 0.99, 1.0, 1.5, 50.0, 200.0, 2000.0].into_iter().filter(|v| (min..=max).contains(v)).collect(),
            schema::Ty::Int { min, max, .. } => vec![f64::from(min), f64::from(max)],
            _ => continue,
        };
        for v in values {
            let mut h = Fake::default();
            if run(&mut h, "laser", json!({ field.key: v })).is_ok() {
                omicore::laser::read(&mut h).unwrap_or_else(|e| panic!("{} = {v} was saved, and then: {e:?}", field.key));
            }
        }
    }
}

#[test]
fn the_test_pieces_cut_and_score_their_own_numbers() {
    let (h, out) = built("laser", json!({"mode": "pieces"}));
    assert_eq!(texts(&out["pieces"]), ["Kerf comb", "Fit ladder slots", "Fit ladder tabs", "Hole gauge", "Finger joint A", "Finger joint B", "Engrave grid"]);
    assert_eq!(out["components"], out["pieces"]);
    let r = roles(&h);
    // The kerf comb is cut as drawn, its strips by single lines; every piece scores its numbers.
    assert!(r.contains(&("Kerf comb".into(), Role::Cut, true, false)) && r.contains(&("Kerf comb".into(), Role::Lines, false, false)), "{r:?}");
    for piece in texts(&out["pieces"]) {
        assert!(r.iter().any(|(p, role, ..)| p == piece && *role == Role::Score), "{piece}: {r:?}");
        assert!(r.iter().any(|(p, role, ..)| p == piece && *role == Role::Cut), "{piece}");
    }
    // The engraving grid: 25 squares, each its own settings.
    assert_eq!(r.iter().filter(|(p, role, _, own)| p == "Engrave grid" && *role == Role::Engrave && *own).count(), 25);
    assert!(sketch_names(&h).contains(&"Engrave grid laser engrave 20% 30 mm/s".to_string()), "{:?}", sketch_names(&h));
    // The other pieces are grown for the kerf: the hole gauge's 3 mm pin hole is 2.95 drawn.
    assert!(radii(&h, "Hole gauge laser cut").iter().any(|r| (r - 1.475).abs() < 1e-9));
    assert!(radii(&h, "Kerf comb laser cut as drawn").is_empty());
    // One sheet metal rule, and every piece recognised as sheet metal of it, its top face the sheet's surface.
    assert_eq!(h.args("sheet.manage_rules"), [&json!({"name": "OmiLaser 3 mm", "thickness": "3 mm", "material": "Birch plywood"})]);
    let recognised = h.args("sheet.recognize");
    assert_eq!(recognised.len(), 7);
    assert!(recognised.iter().all(|a| a["rule"] == json!("OmiLaser 3 mm") && a["face"][2] == json!(3.0)), "{recognised:?}");
    assert_eq!(out["print_faces"].as_array().unwrap().len(), 7);
    for key in ["kerf_comb", "fit_ladder", "hole_gauge", "finger_joint_pair", "engrave_grid"] {
        assert!(out["readings"][key].is_string(), "{key}");
    }
    // Each one alone.
    for piece in ["kerf", "fits", "holes", "joint", "engrave"] {
        let (_, out) = built("laser", json!({"mode": "pieces", "piece": piece}));
        assert!(!out["pieces"].as_array().unwrap().is_empty(), "{piece}");
    }
}

#[test]
fn the_test_pieces_are_made_for_every_sheet_from_paper_to_20_mm() {
    // The table's thinnest, paper and PET film of 0.2 mm, cut with the diode's 0.1 kerf, card, and
    // plywood thicker than a tab's pitch was: each set is made, its fit ladder seven tabs and nine
    // slots and the tabs' notch, none of them run into another.
    for (material, sheet) in [("paper", None), ("pet", None), ("card", None), ("plywood", Some(7.0)), ("plywood", Some(20.0))] {
        let mut h = Fake::default();
        h.set_param("laser_material", material, "text");
        if let Some(s) = sheet {
            h.set_param("laser_sheet", &format!("{s} mm"), "mm");
        }
        let out = run(&mut h, "laser", json!({"mode": "pieces"})).unwrap_or_else(|e| panic!("{material} {sheet:?}: {e:?}"));
        assert_eq!(out["pieces"].as_array().unwrap().len(), 7, "{material} {sheet:?}");
        // Across each bar, how many runs of material there are between its cuts.
        let count = |name: &str, y: f64| {
            let cut = h.sketch(&format!("{name} laser cut")).unwrap();
            let end = cut.iter().flat_map(|p| p.sample(0.1)).map(|p| p[0]).fold(f64::MIN, f64::max);
            let (mut runs, mut was) = (0, false);
            for i in 0..(end * 1000.0) as usize {
                let now = clearance(&cut, [i as f64 * 0.001, y]) > 0.0;
                runs += usize::from(now && !was);
                was = now;
            }
            runs
        };
        assert_eq!(count("Fit ladder tabs", 19.0), 7, "{material} {sheet:?}: the tabs");
        assert_eq!(count("Fit ladder slots", 22.0), 11, "{material} {sheet:?}: the slots' bar");
    }
}

#[test]
fn the_kerf_comb_reads_its_kerf_as_its_reading_says() {
    let (_, out) = built("laser", json!({"mode": "pieces", "piece": "kerf"}));
    let reading = out["readings"]["kerf_comb"].as_str().unwrap();
    // The side of the strip's 0 the whole millimetres are read on, the same in the reply and in
    // the README.
    let readme = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("publish/README.md")).unwrap();
    let readme = readme.split_whitespace().collect::<Vec<_>>().join(" ");
    let bullet = &readme[readme.find("**Kerf comb.**").unwrap()..readme.find("**Fit ladder.**").unwrap()];
    let side = |text: &str| ["left", "right"].into_iter().find(|s| text.contains(&format!("just {s} of the strip's 0")));
    let said = side(reading).unwrap_or_else(|| panic!("which side of the strip's 0? {reading}"));
    assert_eq!(side(bullet), Some(said), "{bullet}");
    // The comb's scales: the frame's above the window's top edge every millimetre, from its 0 to
    // the left; the last strip's below it every 0.9, its 0 under the frame's.
    let comb = pieces::kerf_comb();
    let ticks = |y: f64| -> Vec<f64> {
        comb.score.iter().filter_map(|s| match s { Piece::Line(v) if v.len() == 2 && v[0][0] == v[1][0] && (v[0][1] - y).abs() < 1e-9 => Some(v[0][0]), _ => None }).collect()
    };
    let (frame, strip) = (ticks(26.6), ticks(25.4));
    assert_eq!((frame.len(), strip.len(), frame[0]), (14, 11, strip[0]));
    for kerf in [0.05, 0.08, 0.1, 0.12, 0.15, 0.19, 0.2, 0.25] {
        // Pushed to the left, the last strip has moved ten kerfs.
        let moved: Vec<f64> = strip.iter().map(|x| x - 10.0 * kerf).collect();
        // The whole millimetres: the frame's line on the side the reading says, counted from the
        // frame's 0; the tenths: the strip's line that meets a frame line.
        let lines = frame.iter().copied().filter(|x| if said == "right" { *x >= moved[0] - 1e-9 } else { *x <= moved[0] + 1e-9 });
        let line = if said == "right" { lines.fold(f64::MAX, f64::min) } else { lines.fold(f64::MIN, f64::max) };
        let off = |x: f64| frame.iter().map(|f| (f - x).abs()).fold(f64::MAX, f64::min);
        let tenths = (0..moved.len()).min_by(|a, b| off(moved[*a]).total_cmp(&off(moved[*b]))).unwrap();
        let read = ((frame[0] - line).round() + tenths as f64 / 10.0) / 10.0;
        assert!((read - kerf).abs() < 0.005 + 1e-9, "a kerf of {kerf} reads {read}: {reading}");
    }
}

/// The order a part was scored, made sheet metal and laid on a print face in.
fn order_of(h: &Fake, part: &str) -> Vec<&'static str> {
    h.calls
        .iter()
        .filter_map(|(c, a)| match c.as_str() {
            "sheet.recognize" if a["body"] == json!(part) => Some("recognize"),
            "solid.extrude" if a["name"] == json!(format!("{part} scoring")) => Some("scoring"),
            "body.print_face" if a["body"] == json!(part) => Some("print face"),
            _ => None,
        })
        .collect()
}

#[test]
fn a_grid_plate_has_a_hole_in_every_pitch_square_grown_for_the_kerf() {
    let (h, out) = built("plate", json!({}));
    assert_eq!(out["plate"], json!("Grid plate 12 x 8"));
    assert_eq!(out["size_mm"], json!([120.0, 80.0]));
    assert_eq!(out["holes"]["count"], json!(96));
    // M3 clearance, 3.4, cut half a kerf inside: a radius of 1.65.
    let r = radii(&h, "Grid plate 12 x 8 laser cut");
    assert_eq!(r.len(), 96);
    assert!(r.iter().all(|r| (r - 1.65).abs() < 1e-9), "{r:?}");
    assert!(sketch_names(&h).contains(&"Grid plate 12 x 8 laser score".to_string()), "the label");
    assert_eq!(out["label"]["text"], json!("GRID 12X8"));
    // The sheet body: the cut extruded 3 mm, made sheet metal, and laid to print on its bottom.
    let extrude = h.args("solid.extrude")[0];
    assert_eq!((extrude["distance"].clone(), extrude["body_name"].clone()), (json!(3.0), json!("Grid plate 12 x 8")));
    assert_eq!(out["print_faces"], json!(["Grid plate 12 x 8"]));
    // A part with holes is scored before it is made sheet metal: SolidCraft 0.51.2 refuses a cut
    // into some recognised bodies with holes.
    assert_eq!(order_of(&h, "Grid plate 12 x 8"), ["scoring", "recognize", "print face"]);
    // The toy grid: 8 mm apart; printed pins: the grid's 4.8 and the printer's snug fit.
    let (h, out) = built("plate", json!({"grid": "toy", "holes": "pins", "columns": 5, "rows": 3}));
    assert_eq!(out["size_mm"], json!([40.0, 24.0]));
    assert!(radii(&h, "Grid plate 5 x 3 laser cut").iter().all(|r| (r - (4.8 + 0.15 - 0.1) / 2.0).abs() < 1e-9));
    // At 1/24 the Omi grid is 5 mm apart: M3 clearance still fits.
    let mut h = Fake::default();
    h.set_param("omi_scale", "24", "");
    let out = run(&mut h, "plate", json!({"columns": 4, "rows": 4})).unwrap();
    assert_eq!(out["size_mm"], json!([20.0, 20.0]));
    // M4 holes are too large for a 5 mm pitch.
    assert_eq!(refused_in(&mut h, "plate", json!({"holes": "m4"})), "holes");
}

#[test]
fn a_plates_corners_round_no_further_than_the_holes_at_them_keep_a_wall() {
    // Every hole keeps 1 mm of wall, or what the plate's sides leave it when that is less, and the
    // kerf's.
    let walls = |h: &Fake, name: &str, w: f64, l: f64| {
        let cut = h.sketch(&format!("{name} laser cut")).unwrap();
        let outline: Vec<Piece> = cut.iter().filter(|p| !matches!(p, Piece::Circle { .. })).cloned().collect();
        for p in &cut {
            if let Piece::Circle { c, r } = p {
                let sides = (w / 2.0 + 0.05 - c[0].abs()).min(l / 2.0 + 0.05 - c[1].abs()) - r;
                let wall = clearance(&outline, *c) - r;
                assert!(wall >= sides.min(1.1) - 1e-6, "{name}: a hole at {c:?} keeps {wall}, its sides {sides}");
            }
        }
    };
    // 20 mm corners would leave a 12 × 8 plate's corner holes outside it: they are rounded only as
    // far as leaves those holes 1 mm of wall, and the reply says so.
    let (h, out) = built("plate", json!({"corner": 20}));
    walls(&h, "Grid plate 12 x 8", 120.0, 80.0);
    assert_eq!(out["corner_mm"], json!(10.5), "{out}");
    assert!(texts(&out["warnings"]).iter().any(|w| w.contains("rounded to 10.5 mm, not 20")), "{out}");
    // A small plate's corners as round as they go, printed pins' holes on the toy grid, and M3
    // holes 0.8 mm in from the sides at 1/24.
    for (params, name, w, l) in [(json!({"corner": 20, "columns": 2, "rows": 2}), "Grid plate 2 x 2", 20.0, 20.0), (json!({"corner": 20, "grid": "toy", "holes": "pins", "columns": 3, "rows": 2}), "Grid plate 3 x 2", 24.0, 16.0)] {
        let (h, _) = built("plate", params);
        walls(&h, name, w, l);
    }
    let mut h = Fake::default();
    h.set_param("omi_scale", "24", "");
    let out = run(&mut h, "plate", json!({"columns": 4, "rows": 4})).unwrap();
    assert_eq!(out["corner_mm"], json!(2.5), "{out}");
    walls(&h, "Grid plate 4 x 4", 20.0, 20.0);
    // A deck's strap slot keeps 2 mm to a rounded corner: its outer corner 3 in from the side and
    // 12.5 from the top, 1.4 inside corners of 20, 2 inside corners of 18.1.
    let (_, out) = built("plate", json!({"kind": "deck", "holes": "none", "strap_x": 46, "corner": 20}));
    assert_eq!(out["corner_mm"], json!(18.0), "{out}");
}

#[test]
fn the_kerf_follows_the_profile_and_is_never_made_up_twice() {
    let mut h = Fake::default();
    h.set_param("laser_kerf", "0.2 mm", "mm");
    run(&mut h, "plate", json!({"columns": 2, "rows": 2})).unwrap();
    assert!(radii(&h, "Grid plate 2 x 2 laser cut").iter().all(|r| (r - 1.6).abs() < 1e-9));
    let mut h = Fake::default();
    h.set_param("laser_kerf_in", "layer", "text");
    run(&mut h, "plate", json!({"columns": 2, "rows": 2})).unwrap();
    assert!(radii(&h, "Grid plate 2 x 2 laser cut").iter().all(|r| (r - 1.7).abs() < 1e-9));
    // A bad profile is refused before anything is built.
    let mut h = Fake::default();
    h.set_param("laser_material", "PVC", "text");
    assert_eq!(refused_in(&mut h, "plate", json!({})), "sheet");
    // A sheet of the form's own: its own rule.
    let (h, _) = built("plate", json!({"sheet": 6}));
    assert_eq!(h.args("sheet.manage_rules")[0]["name"], json!("OmiLaser 6 mm"));
    assert_eq!(h.args("solid.extrude")[0]["distance"], json!(6.0));
}

#[test]
fn a_deck_takes_a_servo_and_strap_slots_and_keeps_its_grid_holes_clear_of_them() {
    let (h, out) = built("plate", json!({"kind": "deck"}));
    assert_eq!(out["plate"], json!("Deck 12 x 8"));
    assert_eq!(out["servo"]["ear_holes"], json!(2));
    assert_eq!(out["straps"]["pairs"], json!(1));
    let holes = out["holes"]["count"].as_u64().unwrap();
    assert!(holes < 96 && holes > 60, "{holes}");
    let cut = h.sketch("Deck 12 x 8 laser cut").unwrap();
    // The servo's case is a hole in the deck: the middle of where it sits is outside the material.
    assert!(clearance(&cut, [-30.0, 0.0]) < 0.0);
    assert!(clearance(&cut, [25.0, 25.0]) < 0.0, "a strap slot");
    assert!(out["hardware"][0].as_str().unwrap().starts_with("2 × M2"));
    // A standard servo turned along Y, two pairs of slots.
    let (_, out) = built("plate", json!({"kind": "deck", "servo": "standard", "servo_turn": true, "servo_x": -35, "straps": 2, "strap_x": 25, "strap_pitch": 40, "columns": 14, "rows": 10}));
    assert_eq!((out["servo"]["ear_holes"].clone(), out["straps"]["pairs"].clone()), (json!(4), json!(2)));
    // Off the deck, or over the servo, is refused.
    assert_eq!(refused("plate", json!({"kind": "deck", "servo_x": 80})), "servo_x");
    assert_eq!(refused("plate", json!({"kind": "deck", "strap_x": 80})), "strap_x");
    assert_eq!(refused("plate", json!({"kind": "deck", "strap_x": -30, "battery": 10})), "strap_x");
}

/// A printed part's flat top, 40 × 30, with two M3 holes drawn 3.6 across, as the fake gives a box
/// its faces and edges: the holes come in as SolidCraft lists a hole's edges.
fn with_mount() -> Fake {
    let mut h = Fake::default();
    h.add_block("Mount", 0, [0.0, 0.0, 0.0], [40.0, 30.0, 10.0]);
    h
}

#[test]
fn a_gasket_follows_its_face_past_its_edge() {
    let mut h = with_mount();
    let face = json!([{"type": "face", "body": "Mount", "index": 0, "point": [20.0, 15.0, 10.0]}]);
    let out = run(&mut h, "plate", json!({"kind": "gasket", "face": face, "offset": 2})).unwrap();
    assert_eq!(out["plate"], json!("Mount gasket"));
    // The top face, 40 × 30, grown 2 and half a kerf: 44.1 × 34.1.
    let cut = h.sketch("Mount gasket laser cut").unwrap();
    let pts: Vec<[f64; 2]> = cut.iter().flat_map(|p| p.sample(0.05)).collect();
    let span = |k: usize| pts.iter().map(|p| p[k]).fold(f64::MIN, f64::max) - pts.iter().map(|p| p[k]).fold(f64::MAX, f64::min);
    assert!((span(0) - 44.1).abs() < 1e-6 && (span(1) - 34.1).abs() < 1e-6, "{} × {}", span(0), span(1));
    // It lies on the face: its component placed with its bottom on the top of the mount.
    let moved = h.args("occurrence.move");
    let m = moved[0]["to_matrix"].as_array().unwrap();
    assert_eq!((m[2].as_f64(), m[6].as_f64(), m[10].as_f64(), m[11].as_f64()), (Some(0.0), Some(0.0), Some(1.0), Some(10.0)));
    // A pick without an index, near the top face's corner: nearer a side face's middle than the
    // top's, but only the top's plane holds it.
    let mut h = with_mount();
    let corner = json!([{"type": "face", "body": "Mount", "point": [3.0, 3.0, 10.0]}]);
    run(&mut h, "plate", json!({"kind": "gasket", "face": corner, "offset": 2})).unwrap();
    let pts: Vec<[f64; 2]> = h.sketch("Mount gasket laser cut").unwrap().iter().flat_map(|p| p.sample(0.05)).collect();
    let wide = pts.iter().map(|p| p[0]).fold(f64::MIN, f64::max) - pts.iter().map(|p| p[0]).fold(f64::MAX, f64::min);
    assert!((wide - 44.1).abs() < 1e-6, "{wide}");
    // A side face is flat too; no face picked is refused.
    let side = json!([{"type": "face", "body": "Mount", "index": 2, "point": [0.0, 15.0, 5.0]}]);
    assert!(run(&mut with_mount(), "plate", json!({"kind": "gasket", "face": side})).is_ok());
    assert_eq!(refused_in(&mut with_mount(), "plate", json!({"kind": "gasket"})), "face");
}

#[test]
fn a_trim_template_is_a_bodys_silhouette_on_card_beside_it() {
    let mut h = Fake::default();
    h.add_block("Body", 0, [-50.0, -25.0, 0.0], [50.0, 25.0, 40.0]);
    let out = run(&mut h, "plate", json!({"kind": "template", "source": [{"type": "body", "name": "Body"}]})).unwrap();
    assert_eq!(out["plate"], json!("Body trim template"));
    // Seen from the side (the Omi vehicles face +X): 100 long, 40 tall, a kerf grown; the
    // projection's sketch deleted again.
    let cut = h.sketch("Body trim template laser cut").unwrap();
    let pts: Vec<[f64; 2]> = cut.iter().flat_map(|p| p.sample(0.05)).collect();
    let span = |k: usize| pts.iter().map(|p| p[k]).fold(f64::MIN, f64::max) - pts.iter().map(|p| p[k]).fold(f64::MAX, f64::min);
    assert!((span(0) - 100.1).abs() < 1e-6 && (span(1) - 40.1).abs() < 1e-6, "{} × {}", span(0), span(1));
    assert_eq!(h.args("sketch.create")[0]["plane"], json!("XZ"));
    // Beside it, on its right (-Y), a sheet clear of it: the part's frame is the sketch's, moved along
    // its normal (+Y) to 10 mm past the body's side.
    let moved = h.args("occurrence.move");
    let m = moved[0]["to_matrix"].as_array().unwrap();
    assert_eq!(m[7].as_f64(), Some(-25.0 - 10.0 - 3.0));
    assert_eq!(h.args("timeline.delete").len(), 1);
    assert!(out["note"].as_str().unwrap().contains("never go on a laser"));
    // A window to trace inside, seen from above.
    let mut h = Fake::default();
    h.add_block("Body", 0, [-50.0, -25.0, 0.0], [50.0, 25.0, 40.0]);
    run(&mut h, "plate", json!({"kind": "template", "source": [{"type": "body", "name": "Body"}], "view": "top", "trace": "window", "margin": 10})).unwrap();
    let cut = h.sketch("Body trim template laser cut").unwrap();
    assert!(clearance(&cut, [0.0, 0.0]) < 0.0 && clearance(&cut, [55.0, 0.0]) > 0.0, "a frame round a window");
    assert_eq!(refused("plate", json!({"kind": "template"})), "source");
}

#[test]
fn a_finger_box_is_its_panels_laid_flat_and_put_together() {
    let (h, out) = built("box", json!({}));
    let panels = texts(&out["panels"]);
    assert_eq!(panels, ["Box 80 x 50 x 30 floor", "Box 80 x 50 x 30 front", "Box 80 x 50 x 30 back", "Box 80 x 50 x 30 left", "Box 80 x 50 x 30 right"]);
    assert_eq!(out["outside_mm"], json!([86.0, 56.0, 33.0]));
    // Each panel twice: laid flat, and in the box.
    assert_eq!(h.args("occurrence.copy").len(), 5);
    assert_eq!(h.args("occurrence.move").len(), 10);
    // Each a sheet body with its role sketches; the mounting holes on the Omi grid through the floor.
    let r = roles(&h);
    for p in &panels {
        assert!(r.contains(&(p.to_string(), Role::Cut, false, false)), "{p}");
    }
    assert_eq!(h.args("sheet.recognize").len(), 5);
    // A wall without holes is scored once it is sheet metal: SolidCraft 0.51.2 fails to recognise
    // some faces already scored (the fit ladder's slot bar). The floor's holes leave its label no
    // room.
    assert_eq!(order_of(&h, "Box 80 x 50 x 30 front"), ["recognize", "scoring", "print face"]);
    assert_eq!(order_of(&h, "Box 80 x 50 x 30 floor"), ["recognize", "print face"]);
    // 8 × 5 on the Omi grid's 10 mm, each a hole's room clear of the walls.
    assert_eq!(out["mounting_holes"]["count"], json!(40));
    assert_eq!(radii(&h, "Box 80 x 50 x 30 floor laser cut").len(), 40);
    assert_eq!(out["print_faces"].as_array().unwrap().len(), 5);
    // Laid flat only, or assembled only: one placement each.
    for layout in ["flat", "assembled"] {
        let (h, _) = built("box", json!({"layout": layout}));
        assert!(h.args("occurrence.copy").is_empty(), "{layout}");
    }
}

/// SolidCraft 0.51.2 refuses a thin cut from a sketch with no closed profile once a body of the
/// design is sheet metal: a role sketch of open strokes alone is cut from a copy holding a square
/// the cut leaves out, and the role sketch stays as the exporter reads it.
#[test]
fn open_strokes_are_cut_from_a_copy_that_holds_a_closed_square() {
    let (h, _) = built("box", json!({"lid": "hinge"}));
    let names = sketch_names(&h);
    // "LEFT" has no closed letter; "FRONT" has an O, and is cut from its role sketch.
    assert!(names.contains(&"Box 80 x 50 x 30 left scoring sketch".to_string()), "{names:?}");
    assert!(!names.contains(&"Box 80 x 50 x 30 front scoring sketch".to_string()), "{names:?}");
    assert_eq!(parse_role_name("Box 80 x 50 x 30 left scoring sketch"), None);
    // The hinge's slits, single lines.
    assert!(names.contains(&"Box 80 x 50 x 30 back cut lines sketch".to_string()), "{names:?}");
    let scoring = h.args("solid.extrude").into_iter().find(|a| a["name"] == json!("Box 80 x 50 x 30 left scoring")).unwrap();
    let copy = h.sketch("Box 80 x 50 x 30 left scoring sketch").unwrap();
    let role = h.sketch("Box 80 x 50 x 30 left laser score").unwrap();
    assert!(copy.len() > role.len(), "the strokes and a square");
    assert_eq!(&copy[..role.len()], &role[..]);
    assert_eq!(scoring["curves"].as_array().unwrap().len(), h.sketches().iter().find(|s| s["name"] == json!("Box 80 x 50 x 30 left laser score")).unwrap()["sketch"]["curves"].as_array().unwrap().len());
    let front = h.args("solid.extrude").into_iter().find(|a| a["name"] == json!("Box 80 x 50 x 30 front scoring")).unwrap();
    assert!(front.get("curves").is_none());
}

#[test]
fn every_style_and_lid_builds_and_a_t_slot_box_lists_its_screws() {
    for style in ["finger", "tab", "tslot"] {
        for lid in ["open", "closed", "lift", "slide", "hinge"] {
            let (_, out) = built("box", json!({"style": style, "lid": lid}));
            assert!(!out["panels"].as_array().unwrap().is_empty(), "{style} {lid}");
        }
    }
    let (h, out) = built("box", json!({"style": "tslot", "grid": "none"}));
    assert_eq!(out["hardware"], json!(["6 × M3 × 12 screws (ISO 4762 or ISO 7380)", "6 × M3 nuts (ISO 4032)"]));
    // The floor's screw holes, M3's normal clearance less the kerf.
    assert_eq!(radii(&h, "Box 80 x 50 x 30 floor laser cut").iter().filter(|r| (*r - 1.65).abs() < 1e-9).count(), 6);
    let (h, _) = built("box", json!({"lid": "hinge"}));
    assert!(sketch_names(&h).contains(&"Box 80 x 50 x 30 back laser cut lines".to_string()), "the hinge's slits");
}

#[test]
fn a_hinges_back_is_labelled_below_its_slits_or_the_reply_says_it_is_not() {
    // A tall box: the back's label on its wall, under the hinge; every panel labelled.
    let (h, out) = built("box", json!({"lid": "hinge", "height": 60, "grid": "none"}));
    let score = h.sketch("Box 80 x 50 x 60 back laser score").unwrap();
    let lines = h.sketch("Box 80 x 50 x 60 back laser cut lines").unwrap();
    let top = score.iter().flat_map(|p| p.sample(0.1)).map(|p| p[1]).fold(f64::MIN, f64::max);
    let slits = lines.iter().flat_map(|p| p.sample(0.1)).map(|p| p[1]).fold(f64::MAX, f64::min);
    assert!(top + 3.0 < slits, "the label reaches {top}, the slits start at {slits}");
    assert!(!texts(&out["notes"]).iter().any(|n| n.contains("no room for a label")), "{out}");
    // A low one has no room under its bend: the back is left unlabelled, and the reply says so (its
    // other walls are as low); the default box's floor, all holes, too.
    let (h, out) = built("box", json!({"lid": "hinge", "height": 9}));
    assert!(h.sketch("Box 80 x 50 x 9 back laser score").is_none());
    assert!(texts(&out["notes"]).iter().any(|n| n.starts_with("no room for a label on the ") && n.contains("back")), "{out}");
    let (_, out) = built("box", json!({}));
    assert!(texts(&out["notes"]).contains(&"no room for a label on the floor: left out"), "{out}");
}

#[test]
fn boxes_that_cant_be_made_are_refused_naming_the_field() {
    assert_eq!(refused("box", json!({"height": 5})), "height");
    assert_eq!(refused("box", json!({"lid": "hinge", "sheet": 4})), "lid");
    assert_eq!(refused("box", json!({"style": "tslot", "screw_length": 8})), "screw_length");
    // A closed T-slot box's T-slots come into the walls from the floor and from the top at the same
    // places: they must leave a sheet between them, or the walls are cut through.
    assert_eq!(refused("box", json!({"style": "tslot", "lid": "closed", "height": 15})), "height");
    assert_eq!(refused("box", json!({"style": "tslot", "lid": "closed", "screw_length": 20})), "screw_length");
    assert_eq!(refused("box", json!({"label": "text", "label_text": "BOÎTE"})), "label_text");
}

#[test]
fn a_preview_marks_no_print_face_and_recognises_no_sheet_metal() {
    for (entry, params) in [("plate", json!({})), ("box", json!({})), ("laser", json!({"mode": "pieces"}))] {
        let mut h = Fake { preview: true, ..Fake::default() };
        run(&mut h, entry, params).unwrap();
        assert!(h.args("body.print_face").is_empty() && h.args("sheet.recognize").is_empty() && h.args("sheet.manage_rules").is_empty(), "{entry}");
    }
}

#[test]
fn the_largest_inputs_stay_within_256_host_calls() {
    for (entry, params) in [
        ("plate", json!({"columns": 40, "rows": 40})),
        ("plate", json!({"kind": "deck", "columns": 40, "rows": 40, "straps": 3})),
        ("box", json!({"style": "tslot", "lid": "lift", "length": 400, "width": 300, "height": 200, "spacing": 20})),
        ("box", json!({"lid": "closed", "grid": "toy", "length": 300, "width": 300})),
        ("laser", json!({"mode": "pieces"})),
    ] {
        let mut h = Fake::default();
        run(&mut h, entry, params.clone()).unwrap_or_else(|e| panic!("{entry} {params}: {e:?}"));
        assert!(h.calls.len() <= 256, "{entry} {params}: {} host calls", h.calls.len());
    }
}

/// Other values for a field than its default: every choice, the other state of a flag, and for a
/// number a few that stay near the default.
fn other_values(field: &schema::Field) -> Vec<Value> {
    match &field.ty {
        schema::Ty::Choice { options, .. } => options.iter().map(|o| json!(o.value)).collect(),
        schema::Ty::Flag { default } => vec![json!(!default)],
        schema::Ty::Int { default, min, max } => [*min, default + 1, *max].iter().filter(|v| (*min..=*max).contains(v) && *v != default).map(|v| json!(v)).collect(),
        schema::Ty::Num { default, min, max, open } => [0.0, 0.1, 2.0, 6.0, 30.0, default * 1.5].iter().filter(|v| **v <= *max && (if *open { **v > *min } else { **v >= *min }) && **v != *default).map(|v| json!(v)).collect(),
        schema::Ty::Pick { .. } => Vec::new(),
        schema::Ty::Text { .. } => vec![json!("DECK 1/10"), json!("")],
    }
}

#[test]
fn every_input_of_every_entry_can_change_without_the_plugin_failing() {
    // Each input alone: it may be refused, nothing may panic, and a refusal builds nothing.
    for entry in entries::all() {
        for field in &entry.fields {
            for v in other_values(field) {
                let mut params = json!({ field.key: v });
                // A field another shows is given with it, as the form would.
                if entry.name == "laser" && matches!(field.key, "piece" | "play") {
                    params["mode"] = json!("pieces");
                }
                let mut h = with_mount();
                match run(&mut h, entry.name, params.clone()) {
                    Ok(_) => {}
                    Err(Failure::Input(..)) => {}
                    Err(e) => panic!("{} {params}: {e:?}", entry.name),
                }
            }
        }
    }
}

// ---- Edit part -----------------------------------------------------------------------------------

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

fn close(a: omicore::model::Place, b: omicore::model::Place, what: &str) {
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

/// A design holding what the entries pick: a printed mount (a gasket's face), a Lexan body (a
/// template's silhouette) and a printed tag (an engraving jig's part).
fn with_parts() -> Fake {
    let mut h = Fake::default();
    h.add_block("Mount", 0, [0.0, 0.0, 0.0], [40.0, 30.0, 10.0]);
    h.add_block("Shell", 0, [200.0, -25.0, 0.0], [300.0, 25.0, 40.0]);
    h.add_block("Tag", 0, [100.0, 50.0, 0.0], [130.0, 70.0, 8.0]);
    h
}

/// What OmiLaser Export finds a part by, and what it reads: every sketch by its name with what it
/// draws, every component's name and every body's, each sorted. Features SolidCraft names itself
/// (a sheet metal recognition) are left out.
fn exported(h: &Fake) -> (Vec<(String, String)>, Vec<String>, Vec<String>) {
    let mut sketches: Vec<(String, String)> = h.timeline.iter().filter(|f| f.kind == "sketch").map(|f| (f.name.clone(), format!("{:?}", omicore::fake::sketch_pieces(&f.args)))).collect();
    sketches.sort();
    let mut comps: Vec<String> = h.comps.iter().map(|c| c.name.clone()).collect();
    comps.sort();
    let mut bodies: Vec<String> = h.bodies().into_iter().map(|(b, _)| b).collect();
    bodies.sort();
    (sketches, comps, bodies)
}

/// The face of the mount a gasket follows, or a body picked: the shell or the tag.
fn picked(name: &str) -> Value {
    match name {
        "Mount" => json!([{"type": "face", "body": "Mount", "index": 0, "point": [20.0, 15.0, 10.0]}]),
        other => json!([{"type": "body", "name": other}]),
    }
}

#[test]
fn every_entry_that_makes_parts_is_editable_and_edit_part_opens_the_form_that_made_a_part() {
    assert_eq!(EDITABLE, ["laser", "plate", "box", "gear-plate", "engrave-jig"]);
    let mut h = with_parts();
    // Saving the laser profile makes no part: nothing is recorded.
    assert!(edit(&mut h, "laser", json!({"kerf": 0.12})).get("record").is_none());
    assert_eq!(edit(&mut h, "plate", json!({"columns": 6, "rows": 4}))["record"], json!("1"));
    assert_eq!(edit(&mut h, "box", json!({"length": 60}))["record"], json!("2"));
    assert_eq!(edit(&mut h, "laser", json!({"mode": "pieces", "piece": "joint"}))["record"], json!("3"));
    assert_eq!(edit(&mut h, "engrave-jig", json!({"part": picked("Tag"), "rows": 1}))["record"], json!("4"));
    // A layout is made as before, unrecorded.
    assert!(edit(&mut h, "layout", json!({})).get("record").is_none());
    // A box's panel opens the box's form, filled in; the plate's face the plate's.
    let opened = edit(&mut h, "edit", json!({"part": [{"type": "body", "name": "Box 60 x 50 x 30 left"}]}));
    assert_eq!((opened["entry"].clone(), opened["record"].clone()), (json!("box"), json!("2")));
    assert_eq!(h.forms.last().unwrap(), &("box".to_string(), json!({"length": 60, "op": "2"})));
    let opened = edit(&mut h, "edit", json!({"part": [{"type": "face", "body": "Grid plate 6 x 4", "index": 0}]}));
    assert_eq!((opened["entry"].clone(), opened["record"].clone()), (json!("plate"), json!("1")));
    // The jig's form opens without its pick, which the edit keeps.
    edit(&mut h, "edit", json!({"part": [{"type": "body", "name": "Engrave jig 1x3"}]}));
    assert_eq!(h.forms.last().unwrap(), &("engrave-jig".to_string(), json!({"rows": 1, "op": "4"})));
    // The test pieces open the laser's form on its test pieces.
    edit(&mut h, "edit", json!({"part": [{"type": "body", "name": "Finger joint B"}]}));
    assert_eq!(h.forms.last().unwrap(), &("laser".to_string(), json!({"mode": "pieces", "piece": "joint", "op": "3"})));
    // A new jig with no part picked is refused, as before.
    assert_eq!(refused_in(&mut with_parts(), "engrave-jig", json!({})), "part");
}

/// The inputs of a run of each kind of part, and one change of each: (entry, first, change).
fn kinds() -> Vec<(&'static str, Value, Value)> {
    vec![
        ("plate", json!({}), json!({"columns": 10})),
        ("plate", json!({"kind": "deck"}), json!({"servo": "standard", "servo_x": -20})),
        ("plate", json!({"kind": "gasket", "face": picked("Mount")}), json!({"offset": 3})),
        ("plate", json!({"kind": "template", "source": picked("Shell")}), json!({"trace": "window"})),
        ("box", json!({}), json!({"height": 40})),
        ("box", json!({"lid": "hinge"}), json!({"width": 60})),
        ("box", json!({"style": "tslot", "lid": "closed", "grid": "none"}), json!({"length": 100})),
        ("box", json!({"layout": "flat"}), json!({"layout": "both"})),
        ("gear-plate", json!({}), json!({"teeth": 30})),
        ("gear-plate", json!({"compound": true}), json!({"layers2": 3})),
        ("gear-plate", json!({"kind": "rack", "teeth": 12}), json!({"layers": 2})),
        ("engrave-jig", json!({"part": picked("Tag")}), json!({"columns": 4})),
        ("engrave-jig", json!({"part": picked("Tag"), "artwork": "text", "text": "OMI"}), json!({"text": "RC"})),
        ("laser", json!({"mode": "pieces"}), json!({"play": 0.1})),
        ("laser", json!({"mode": "pieces", "piece": "kerf"}), json!({"piece": "fits"})),
    ]
}

#[test]
fn every_kind_of_part_is_changed_where_the_user_put_it_and_named_as_a_new_run_names_it() {
    use omicore::model::Place;
    for (entry, first, change) in kinds() {
        let what = format!("{entry} {first} + {change}");
        let mut h = with_parts();
        edit(&mut h, entry, first.clone());
        // The user moves every part half a radian round and away, and turns a gear's stack 15
        // degrees on its joint (slides a rack 2 mm).
        let user = Place::about_z(0.5).then(&Place::shift([12.0, 34.0, 56.0]));
        let occurrences: Vec<u64> = h.comps.iter().flat_map(|c| c.placed.iter().map(|p| p.0)).collect();
        for o in &occurrences {
            let at = place(&h, *o).then(&user);
            h.put(*o, at.matrix());
        }
        let turned = h.joints.iter().position(|j| j.kind == "revolute" || j.kind == "slider");
        let value = |i: usize, h: &Fake| if h.joints[i].kind == "slider" { 2.0 } else { 15.0 };
        if let Some(i) = turned {
            h.joints[i].value = value(i, &h);
        }
        h.forget_calls();
        let out = edit(&mut h, entry, merged(&change, &json!({"op": "1"})));
        assert!(out["edited"] == json!("in place") || out["edited"] == json!("rebuilt"), "{what}: {out}");
        // As a new run of the edited inputs makes it: its sketches (by name, drawing the same), its
        // components and bodies, each placement where the new run puts it and then where the user
        // put the parts, its joints and its print faces.
        let mut fresh = with_parts();
        let made = run(&mut fresh, entry, merged(&first, &change)).unwrap();
        assert_eq!(exported(&h), exported(&fresh), "{what}");
        assert_eq!(h.joints.len(), fresh.joints.len(), "{what}");
        for c in &fresh.comps {
            let now = h.comps.iter().find(|d| d.name == c.name).unwrap_or_else(|| panic!("{what}: no {}", c.name));
            assert_eq!(now.placed.len(), c.placed.len(), "{what}: {}", c.name);
            for (k, (o, _)) in c.placed.iter().enumerate() {
                close(place(&h, now.placed[k].0), place(&fresh, *o).then(&user), &format!("{what}: {} {k}", c.name));
            }
        }
        if let Some(i) = turned {
            let v = value(i, &fresh);
            assert!(h.joints.iter().any(|j| j.value == v), "{what}: {:?}", h.joints);
        }
        assert_eq!(out["print_faces"], made["print_faces"], "{what}");
        // No sketch the edit drew from, or read a silhouette with, is left.
        assert_eq!(h.timeline.len(), fresh.timeline.len(), "{what}: {:?} against {:?}", h.features(), fresh.features());
    }
}

#[test]
fn a_parts_sheet_metal_is_changed_in_place_with_the_part_at_its_origin() {
    use omicore::model::Place;
    let mut h = Fake::default();
    edit(&mut h, "plate", json!({}));
    let occurrence = h.comps[0].placed[0].0;
    let user = Place::shift([40.0, 0.0, 10.0]);
    h.put(occurrence, user.matrix());
    h.forget_calls();
    let out = edit(&mut h, "plate", json!({"columns": 10, "op": "1"}));
    assert_eq!(out["edited"], json!("in place"));
    // No new recognition: the plate's own is redefined, picking the sheet's face by a point where
    // a new run gives it, with the plate back at its origin.
    assert!(h.args("sheet.recognize").is_empty());
    let names = h.names();
    let recognised = names.iter().enumerate().position(|(i, n)| *n == "timeline.redefine" && h.calls[i].1["command"] == json!("sheet.recognize")).unwrap();
    let home = names.iter().enumerate().position(|(i, n)| *n == "occurrence.move" && h.calls[i].1["to_matrix"] == json!(Place::HOME.matrix())).unwrap();
    assert!(home < recognised, "{names:?}");
    // Its body by the name it has until the edit renames it.
    let mut fresh = Fake::default();
    run(&mut fresh, "plate", json!({"columns": 10})).unwrap();
    let mut wanted = fresh.args("sheet.recognize")[0].clone();
    wanted["body"] = json!("Grid plate 12 x 8");
    assert_eq!(h.calls[recognised].1["params"], wanted);
    close(place(&h, occurrence), user, "the plate where the user put it");
    // Its print face, marked where the plate is now.
    assert_eq!(out["print_faces"], json!(["Grid plate 10 x 8"]));
}

#[test]
fn a_template_traced_from_a_body_is_traced_again_and_the_silhouettes_sketches_go() {
    let mut h = with_parts();
    edit(&mut h, "plate", json!({"kind": "template", "source": picked("Shell"), "view": "top"}));
    let before = h.timeline.len();
    h.forget_calls();
    // The plan reads the silhouette as the run will, each from a sketch it deletes again.
    edit(&mut h, "plate", json!({"margin": 20, "trace": "window", "op": "1"}));
    assert_eq!(h.args("sketch.create").len(), 2);
    let deleted: Vec<&Value> = h.args("timeline.delete").into_iter().filter(|a| a.get("feature").is_some()).collect();
    assert_eq!(deleted.len(), 2);
    assert_eq!(h.timeline.len(), before);
    let cut = h.sketch("Shell trim template laser cut").unwrap();
    assert!(clearance(&cut, [250.0, 0.0]) < 0.0 && clearance(&cut, [310.0, 0.0]) > 0.0, "a frame round a window");
}

#[test]
fn an_edit_stays_within_the_host_calls_a_run_has() {
    // SolidCraft gives a run 256 host calls. One input at a time of the largest parts, each within
    // `most`: a box with a living hinge and a tab-and-slot box with a lift-off lid (about 120), a
    // laminated gear of 24 teeth (its three layers about 80), the largest jig and the test pieces
    // (about 40). A gear's teeth or module rename and redraw every layer, about 22 calls a layer:
    // 11 layers come nearest (about 245); 12, or a compound gear of more than 11 in all, run out,
    // as the README says.
    for (entry, first, changes, most) in [
        ("box", json!({"lid": "hinge"}), vec![json!({"height": 40}), json!({"length": 100}), json!({"finger": 3}), json!({"play": 0.1}), json!({"label": "none"})], 120),
        ("box", json!({"style": "tab", "lid": "lift", "grid": "toy"}), vec![json!({"height": 40}), json!({"length": 120}), json!({"play": 0.1})], 125),
        ("gear-plate", json!({}), vec![json!({"teeth": 30}), json!({"module": 2.5}), json!({"pins": 3}), json!({"layers": 4}), json!({"style": "helical"})], 90),
        ("gear-plate", json!({"layers": 11}), vec![json!({"teeth": 30}), json!({"module": 2.5}), json!({"pins": 3}), json!({"bore": 6})], 250),
        ("gear-plate", json!({"layers": 12}), vec![json!({"pins": 3}), json!({"style": "helical"}), json!({"numbers": false}), json!({"pin_d": 2.5}), json!({"bore": 6})], 200),
        ("gear-plate", json!({"compound": true, "layers": 4, "layers2": 4}), vec![json!({"teeth2": 14}), json!({"teeth": 40}), json!({"pins": 3})], 200),
        ("engrave-jig", json!({"part": picked("Tag"), "rows": 20, "columns": 20, "spacing": 2}), vec![json!({"clearance": 0.3}), json!({"artwork": "text", "text": "OMI"}), json!({"registration": "camera"})], 40),
        ("laser", json!({"mode": "pieces"}), vec![json!({"play": 0.1}), json!({"piece": "joint"})], 40),
    ] {
        for change in changes {
            let mut h = with_parts();
            edit(&mut h, entry, first.clone());
            let calls = counted(&mut h, entry, merged(&merged(&first, &change), &json!({"op": "1"})));
            assert!(calls <= most, "{entry} {first} + {change}: {calls} host calls");
        }
    }
    // Every part drawn again, its inputs as they were, for another laser profile: every test piece
    // for its kerf (about 70), a box and a gear for their sheet or kerf (under 90).
    for (entry, first, profile, most) in [
        ("laser", json!({"mode": "pieces"}), json!({"kerf": 0.15}), 80),
        ("box", json!({"lid": "hinge"}), json!({"sheet": 2.5}), 100),
        ("box", json!({"lid": "hinge"}), json!({"kerf": 0.15}), 70),
        ("gear-plate", json!({}), json!({"sheet": 2.5}), 70),
        ("gear-plate", json!({"layers": 8}), json!({"kerf": 0.15}), 80),
    ] {
        let mut h = with_parts();
        edit(&mut h, entry, first.clone());
        edit(&mut h, "laser", profile.clone());
        let calls = counted(&mut h, entry, merged(&first, &json!({"op": "1"})));
        assert!(calls <= most, "{entry} {first} after {profile}: {calls} host calls");
    }
}

/// The fake host, counting the progress reports SolidCraft 0.51.2 counts as host calls too.
struct Counting<'a> {
    fake: &'a mut Fake,
    reports: usize,
}

impl Host for Counting<'_> {
    fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
        self.fake.run(command, args)
    }
    fn progress(&mut self, _: f32, _: &str) {
        self.reports += 1;
    }
    fn cancelled(&mut self) -> bool {
        false
    }
    fn open_form(&mut self, entry: &str, params: &Value) -> Result<(), Failure> {
        self.fake.open_form(entry, params)
    }
    fn read_data(&mut self, offset: u64, len: u32) -> Result<Vec<u8>, Failure> {
        self.fake.read_data(offset, len)
    }
}

/// The host calls a run of `entry` through Edit takes in SolidCraft 0.51.2: the commands and the
/// reads of the data, and each progress report.
fn counted(h: &mut Fake, entry: &str, params: Value) -> usize {
    h.forget_calls();
    let mut counting = Counting { fake: h, reports: 0 };
    EDIT.execute(&mut counting, entry, &params).unwrap_or_else(|e| panic!("{entry} {params}: {e:?}"));
    let reports = counting.reports;
    h.calls.len() + reports
}
