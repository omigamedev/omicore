//! The commands each entry sends, checked against omicore's fake host, which keeps a small model
//! of a SolidCraft design and answers from it where the plugin reads the answer.

use super::*;
use omicore::fake::Plugin;
use omicore::schema;
use serde_json::{json, Value};

/// OmiMold, as the fake host sees it.
pub(crate) struct Mold;

impl Plugin for Mold {
    const COMMANDS: &'static [&'static str] = &COMMANDS;
    const EDIT: bool = true;
}

/// The fake host, holding OmiMold to the commands its manifest lists.
pub(crate) type Fake = omicore::fake::Fake<Mold>;

fn run(h: &mut Fake, entry: &str, params: Value) -> Result<Value, Failure> {
    entries::execute(h, entry, &params)
}

/// A body pick, as the form sends it.
fn body(name: &str) -> Value {
    json!([{"type": "body", "name": name}])
}

/// A design with a part 40 × 30 × 20 at the origin.
fn with_part() -> Fake {
    let mut h = Fake::default();
    h.add_block("Part", 0, [0.0, 0.0, 0.0], [40.0, 30.0, 20.0]);
    h
}

/// `params` with the part picked.
fn on_part(mut params: Value) -> Value {
    params["part"] = body("Part");
    params
}

/// Builds `entry` with `params` round the part, or panics with why it could not.
fn built(entry: &str, params: Value) -> (Fake, Value) {
    let mut h = with_part();
    let out = run(&mut h, entry, params.clone()).unwrap_or_else(|e| panic!("{entry} {params}: {e:?}"));
    (h, out)
}

/// The field a refusal names, after checking that it built nothing.
fn refused(entry: &str, params: Value) -> &'static str {
    let mut h = with_part();
    let before = h.features().len();
    match run(&mut h, entry, params.clone()) {
        Err(Failure::Input(field, why)) => {
            assert_eq!(h.features().len(), before, "{entry} {params}: refused after building {:?}", h.features());
            assert!(!why.is_empty());
            field
        }
        other => panic!("{entry} {params}: {other:?}"),
    }
}

/// The radii of the circles of the sketch called `name`.
fn radii(h: &Fake, name: &str) -> Vec<f64> {
    let names: Vec<&Value> = h.sketches().into_iter().map(|s| &s["name"]).collect();
    let s = h.sketches().into_iter().find(|s| s["name"] == json!(name)).unwrap_or_else(|| panic!("no sketch `{name}` in {names:?}"));
    s["sketch"]["curves"].as_array().unwrap().iter().filter(|c| c["type"] == json!("circle")).map(|c| c["r"].as_f64().unwrap()).collect()
}

/// The names of the extrusions and other features sent, in order.
fn feature_names(h: &Fake) -> Vec<String> {
    h.features().into_iter().map(str::to_owned).collect()
}

fn texts(v: &Value) -> Vec<&str> {
    v.as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect()
}

#[test]
fn the_manifest_is_written_from_the_entries() {
    let text = plugin_json();
    let m: Value = serde_json::from_str(&text).unwrap();
    let names: Vec<&str> = m["runtime"]["entries"].as_array().unwrap().iter().map(|e| e["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["mold", "mold-box", "ring-mold", "mold-check", "edit"]);
    assert!(text.len() < 64 * 1024, "plugin.json is {} bytes; SolidCraft reads at most 64 KiB", text.len());
    assert!(names.len() <= 32);
    assert_eq!((&m["id"], &m["name"], &m["version"]), (&json!("omimold"), &json!("OmiMold"), &json!("0.51.0")));
    assert_eq!(m["min_host_version"], json!("0.51.0"));
    assert_eq!(m["updates"], json!({"github": "omigamedev/omimold"}));
    assert_eq!(m["runtime"]["commands"], json!(EDIT.commands(&COMMANDS)));
    let mut sorted = COMMANDS.to_vec();
    sorted.sort_unstable();
    assert_eq!(sorted, COMMANDS, "the commands are listed sorted");
    assert_eq!(m["runtime"]["ribbon_groups"], json!([{"label": "Mold", "icon": "icons/molds.svg", "entries": ["mold", "mold-box", "ring-mold", "mold-check", "edit"]}]));
    // The check reads the design, and so does Edit part; the others build.
    let effects: Vec<&str> = m["runtime"]["entries"].as_array().unwrap().iter().map(|e| e["effect"].as_str().unwrap()).collect();
    assert_eq!((effects[3], effects[4]), ("read", "read"), "{effects:?}");
    assert!(effects[..3].iter().all(|e| *e != "read"), "{effects:?}");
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
    // Every building entry builds with its defaults, and its printed pieces are marked to print
    // on a face.
    for (entry, params) in [("mold", on_part(json!({}))), ("mold-box", on_part(json!({}))), ("ring-mold", json!({"source": "numbers"}))] {
        let (h, out) = built(entry, params);
        assert!(out["components"].as_array().is_some_and(|c| !c.is_empty()), "{entry}");
        assert!(!h.print_faces.is_empty(), "{entry}");
        assert!(out["print_faces"].as_array().is_some_and(|f| !f.is_empty()), "{entry}: {out}");
    }
}

#[test]
fn every_field_explains_itself_and_every_picture_is_in_the_package() {
    let mut named = std::collections::BTreeSet::new();
    for entry in entries::all().into_iter().chain([EDIT.entry()]) {
        for field in &entry.fields {
            assert!(!field.help.is_empty(), "{}.{} has no help", entry.name, field.key);
            if let Some(url) = field.link {
                assert!(url.starts_with("https://github.com/omigamedev/omimold#") && url.len() > 38, "{}.{}: {url}", entry.name, field.key);
            }
            if let schema::Ty::Choice { options, .. } = &field.ty {
                assert!(options.iter().all(|o| !o.tip.is_empty()), "{}.{}: an option has no tooltip", entry.name, field.key);
                let pictured = options.iter().filter(|o| o.image.is_some()).count();
                assert!(pictured == 0 || pictured == options.len(), "{}.{}: {pictured} of {} options have a picture", entry.name, field.key, options.len());
                named.extend(options.iter().filter_map(|o| o.image));
            }
        }
    }
    // The choices of shapes are shown: partings, pieces, keys, fills, vents, clamps, mould box
    // styles, holds and walls, ring splits and cores, and the check's moulds.
    for (entry, key) in [
        ("mold", "parting"),
        ("mold", "pieces"),
        ("mold", "key"),
        ("mold", "fill"),
        ("mold", "vents"),
        ("mold", "clamp"),
        ("mold-box", "style"),
        ("mold-box", "hold"),
        ("mold-box", "walls"),
        ("ring-mold", "split"),
        ("ring-mold", "core"),
        ("mold-check", "kind"),
        ("mold-check", "parting"),
    ] {
        let e = entries::find(entry).unwrap();
        let schema::Ty::Choice { options, .. } = &e.field(key).unwrap().ty else { panic!("{entry}.{key}") };
        assert!(options.iter().all(|o| o.image.is_some()), "{entry}.{key}");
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
    // Every entry's and the group's icon is in the package.
    let icons = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("icons");
    for icon in entries::all().iter().map(|e| e.icon).chain([EDIT.entry().icon, "icons/molds.svg"]) {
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
    // Every section the readme module names is linked from a field, and Edit part's.
    assert_eq!(linked.len(), 13, "{linked:?}");
}

#[test]
fn a_mold_round_a_part_is_two_pieces_each_on_its_print_face() {
    let (h, out) = built("mold", on_part(json!({})));
    assert_eq!(out["pieces"], json!(["Part mold top", "Part mold bottom"]));
    assert_eq!(out["print_faces"], json!(["Part mold top", "Part mold bottom"]));
    assert_eq!(out["components"], json!(["Part mold top", "Part mold bottom"]));
    // Each half is a block cut by a copy of the part, which the cut consumes.
    let combines = h.args("solid.combine");
    assert_eq!(combines.len(), 2, "{combines:?}");
    assert!(combines.iter().all(|c| c["operation"] == json!("cut") && c["keep_tools"] == json!(false)), "{combines:?}");
    assert_eq!(h.args("solid.move").into_iter().filter(|m| m["copy"] == json!(true)).count(), 2);
    // Pull along Z (the least undercut, the shortest), parted where the block is widest.
    assert_eq!(out["pull"], json!([0.0, 0.0, 1.0]));
    assert_eq!(out["undercut_mm2"], json!({"top": 0.0, "bottom": 0.0}));
    let names = feature_names(&h);
    for want in ["Part mold top keys", "Part mold bottom keys", "Part mold bottom screw holes", "Part mold top counterbores", "Part mold bottom nut traps", "Part mold top pry slots"] {
        assert!(names.iter().any(|n| n == want), "no {want} in {names:?}");
    }
}

#[test]
fn keys_seat_with_the_snug_fit_and_screws_pass_with_the_loose_one() {
    // The default printer: 0.2 mm hole compensation, a snug fit of 0.15 and a loose one of 0.55,
    // each on the diameter.
    let (h, out) = built("mold", on_part(json!({})));
    let (keys, sockets) = (radii(&h, "Part mold bottom keys sketch"), radii(&h, "Part mold top keys sketch"));
    assert!(!keys.is_empty() && keys.len() == sockets.len(), "{keys:?} {sockets:?}");
    assert!(keys.iter().all(|r| (r - 3.0).abs() < 1e-9), "6 mm keys: {keys:?}");
    assert!(sockets.iter().all(|r| (r - (3.0 + (0.2 + 0.15) / 2.0)).abs() < 1e-6), "sockets {sockets:?}");
    let holes = radii(&h, "Part mold bottom screw holes sketch");
    assert!(!holes.is_empty());
    assert!(holes.iter().all(|r| (r - (3.0 + 0.2 + 0.55) / 2.0).abs() < 1e-6), "M3 holes {holes:?}");
    assert_eq!(out["keys"]["kind"], json!("cone"));
    // A key clearance given is the fit itself, on top of the compensation.
    let (h, _) = built("mold", on_part(json!({"key_clearance": 0.3})));
    assert!(radii(&h, "Part mold top keys sketch").iter().all(|r| (r - (3.0 + 0.25)).abs() < 1e-6));
    // M4 screws.
    let (h, _) = built("mold", on_part(json!({"clamp": "m4"})));
    assert!(radii(&h, "Part mold bottom screw holes sketch").iter().all(|r| (r - (4.0 + 0.75) / 2.0).abs() < 1e-6));
}

#[test]
fn a_mold_in_three_or_four_pieces_splits_a_half_across_the_part() {
    let (_, out) = built("mold", on_part(json!({"pieces": "3"})));
    assert_eq!(out["pieces"].as_array().unwrap().len(), 3, "{}", out["pieces"]);
    assert_eq!(out["print_faces"].as_array().unwrap().len(), 3);
    let (_, out) = built("mold", on_part(json!({"pieces": "4", "key": "hemisphere", "layout": "print"})));
    assert_eq!(out["pieces"].as_array().unwrap().len(), 4, "{}", out["pieces"]);
    assert!(out["keys"]["across_the_split"].as_u64().unwrap() > 0, "{}", out["keys"]);
}

#[test]
fn a_mold_filled_from_the_top_vents_its_high_points_and_takes_a_rim_key() {
    let (h, out) = built("mold", on_part(json!({"fill": "top", "key": "rim", "clamp": "clamps"})));
    assert_eq!(out["sprue"]["fill"], json!("top"));
    assert_eq!(out["keys"]["kind"], json!("rim"));
    // The sprue goes in through the top piece, with a vent at each high point it does not reach:
    // the block has one, its top, which the sprue takes.
    assert_eq!(radii(&h, "Part mold top sprue sketch"), [5.0]);
    assert_eq!(out["vents"]["count"], json!(0));
    assert!(!feature_names(&h).iter().any(|n| n.contains("vents")));
    assert!(h.args("solid.cone").iter().any(|c| c["name"] == json!("Part mold top pour cup")));
    // Clamped, not screwed: no screw holes.
    assert!(!feature_names(&h).iter().any(|n| n.ends_with("screw holes")));
}

/// A part of two posts, 10 x 10 and 20 and 12 tall, 10 apart: a closed mesh of two boxes.
fn two_posts() -> Fake {
    let mut h = Fake::default();
    let (mut positions, mut triangles) = (Vec::new(), Vec::new());
    for (x, top) in [(0.0, 20.0), (20.0, 12.0)] {
        let p = |i: usize, j: usize, k: usize| [x + 10.0 * i as f64, 10.0 * j as f64, top * k as f64];
        let shift = positions.len() as u32;
        positions.extend([p(0, 0, 0), p(1, 0, 0), p(1, 1, 0), p(0, 1, 0), p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)]);
        let quads = [[0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4], [2, 3, 7, 6], [1, 2, 6, 5], [0, 4, 7, 3]];
        triangles.extend(quads.iter().flat_map(|q| [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]).map(|t: [u32; 3]| t.map(|k| k + shift)));
    }
    h.add_mesh("Part", 0, positions, triangles, Vec::new());
    h
}

#[test]
fn a_sprue_and_vents_from_the_top_stop_at_their_high_points() {
    // Pulled along Z, parted at 6.25: filled from the top, the sprue (Ø10, as wide as the taller
    // post) drops into its top, the vent into the shorter one's, each 0.5 into it; neither goes
    // through the top piece down to the parting, beside the posts.
    let mut h = two_posts();
    let out = run(&mut h, "mold", on_part(json!({"fill": "top", "pull": "z", "clamp": "clamps"}))).unwrap();
    assert_eq!(out["parting_mm"], json!(6.25));
    let depth = |name: &str| {
        let e = h.args("solid.extrude").into_iter().find(|e| e["name"] == json!(name)).unwrap_or_else(|| panic!("no {name} in {:?}", feature_names(&h)));
        assert!(e.get("through_all").is_none() && e["direction"] == json!("negative"), "{e}");
        e["distance"].as_f64().unwrap()
    };
    // The top piece stands 6 over the taller post: its top at 26.
    assert_eq!(depth("Part mold top sprue"), 26.0 - 19.5);
    assert_eq!(depth("Part mold top vents"), 26.0 - 11.5);
    assert_eq!(radii(&h, "Part mold top vents sketch"), [0.75]);
    // Filled from the bottom, the sprue runs down beside the cavity, through the top piece, which
    // stands 40 over the bottom for the sprue's head; each post has a vent, as deep as its top.
    let mut h = two_posts();
    run(&mut h, "mold", on_part(json!({"pull": "z", "clamp": "clamps"}))).unwrap();
    assert_eq!(radii(&h, "Part mold top openings sketch"), [5.0]);
    let e = h.args("solid.extrude").into_iter().find(|e| e["name"] == json!("Part mold top openings")).unwrap();
    assert_eq!(e["through_all"], json!(true));
    assert_eq!(depth_of(&h, "Part mold top vents"), 40.0 - 11.5);
    assert_eq!(depth_of(&h, "Part mold top vents 2"), 40.0 - 19.5);
}

#[test]
fn a_sprue_across_the_split_is_cut_in_both_pieces_it_crosses() {
    // A pyramid on a 40 x 30 base, its apex at (20.5, 15, 20), filled from the top in four pieces:
    // the split is at u = 20, half a millimetre beside the apex the sprue drops into, so the sprue
    // (Ø10) and its cup reach into both top pieces, and so does a vent (Ø1.5) at the apex.
    let pyramid = |h: &mut Fake| {
        let positions = vec![[0.0, 0.0, 0.0], [40.0, 0.0, 0.0], [40.0, 30.0, 0.0], [0.0, 30.0, 0.0], [20.5, 15.0, 20.0]];
        let triangles = vec![[0, 2, 1], [0, 3, 2], [0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]];
        h.add_mesh("Part", 0, positions, triangles, Vec::new());
    };
    let mut h = Fake::default();
    pyramid(&mut h);
    let out = run(&mut h, "mold", on_part(json!({"pieces": "4", "fill": "top", "pull": "z", "clamp": "clamps"}))).unwrap();
    assert_eq!(out["pieces"], json!(["Part mold top left", "Part mold top right", "Part mold bottom left", "Part mold bottom right"]));
    let names = feature_names(&h);
    for side in ["left", "right"] {
        for cut in ["sprue", "pour cup"] {
            let want = format!("Part mold top {side} {cut}");
            assert!(names.contains(&want), "no {want} in {names:?}");
        }
    }
    // Filled from the bottom, the apex's vent is cut in both.
    let mut h = Fake::default();
    pyramid(&mut h);
    run(&mut h, "mold", on_part(json!({"pieces": "4", "pull": "z", "clamp": "clamps"}))).unwrap();
    for side in ["left", "right"] {
        assert_eq!(radii(&h, &format!("Part mold top {side} vents sketch")), [0.75], "{side}");
    }
}

#[test]
fn a_rim_key_is_cut_through_where_the_bottom_sprue_crosses_it() {
    // Round the 40 x 30 x 20 part with a 6 mm wall and an 8 mm flange, the rim's ridge stands 1.7
    // to 4.3 mm out from the cavity on the bottom's parting face, 0.91 tall; the sprue (Ø10) stands
    // 7 out in front, its mouth reaching to 2 out: the ridge runs right across it. The sprue is cut
    // from over the ridge, through it, down to the runner at the part's bottom.
    let (h, out) = built("mold", on_part(json!({"key": "rim", "clamp": "clamps"})));
    let parting = out["parting_mm"].as_f64().unwrap();
    let Some(omicore::outline::Piece::Circle { c, r }) = h.sketch("Part mold bottom sprue sketch").and_then(|s| s.into_iter().next()) else { panic!("no sprue") };
    assert!((c[1] + 7.0).abs() < 1e-6 && r == 5.0 && c[1] + r > -4.3, "{c:?} {r}");
    let sketch = h.sketches().into_iter().find(|s| s["name"] == json!("Part mold bottom sprue sketch")).unwrap();
    let from = sketch["plane"]["plane"]["origin"][2].as_f64().unwrap();
    assert!((from - (parting + 0.91 + 0.5)).abs() < 1e-6, "{from} over the parting at {parting}");
    assert!((depth_of(&h, "Part mold bottom sprue") - from).abs() < 1e-6);
    // With cone keys, which keep off the sprue, it starts at the parting face.
    let (h, out) = built("mold", on_part(json!({"clamp": "clamps"})));
    let sketch = h.sketches().into_iter().find(|s| s["name"] == json!("Part mold bottom sprue sketch")).unwrap();
    assert_eq!(sketch["plane"]["plane"]["origin"][2], out["parting_mm"]);
}

/// How far the extrusion called `name` reaches.
fn depth_of(h: &Fake, name: &str) -> f64 {
    let e = h.args("solid.extrude").into_iter().find(|e| e["name"] == json!(name)).unwrap_or_else(|| panic!("no {name} in {:?}", feature_names(h)));
    e["distance"].as_f64().unwrap_or_else(|| panic!("{name} has no distance: {e}"))
}

#[test]
fn a_rigid_casting_grows_its_cavity_by_its_shrinkage() {
    let (h, out) = built("mold", on_part(json!({"material": "smoothcast300"})));
    let scales = h.args("solid.scale");
    assert_eq!(scales.len(), 2, "each half's copy of the part");
    let s = 1.0 / (1.0 - 0.01);
    assert!(scales.iter().all(|a| (a["factor"].as_f64().or_else(|| a["scale"].as_f64()).unwrap() - s).abs() < 1e-6), "{scales:?}");
    assert!((out["shrinkage"]["cavity_scale"].as_f64().unwrap() - s).abs() < 1e-6);
    // Not made up: no scale.
    let (h, _) = built("mold", on_part(json!({"material": "smoothcast300", "compensate": false})));
    assert!(h.args("solid.scale").is_empty());
}

#[test]
fn a_mold_refuses_what_it_cannot_make_before_it_builds() {
    assert_eq!(refused("mold", json!({})), "part");
    assert_eq!(refused("mold", on_part(json!({"key": "rim", "pieces": "3"}))), "key");
    assert_eq!(refused("mold", on_part(json!({"parting": "offset", "parting_offset": 50}))), "parting_offset");
    assert_eq!(refused("mold", on_part(json!({"pull": "face"}))), "pull_face");
    assert_eq!(refused("mold", on_part(json!({"parting": "face"}))), "parting_face");
    // A parting face across the part's end leaves one open piece.
    assert_eq!(refused("mold", on_part(json!({"parting": "face", "parting_face": [{"type": "face", "body": "Part", "point": [20.0, 15.0, 20.0]}]}))), "parting_face");
}

#[test]
fn a_mold_box_holds_silicone_round_the_master_and_says_how_much() {
    let (h, out) = built("mold-box", on_part(json!({})));
    assert_eq!(out["style"], json!("cut"));
    // 13 mm of silicone round the 40 x 30 x 20 master's sides (and the frame's sliding fit, 0.275
    // each side), over its top and under it.
    assert_eq!(out["box_inside_mm"], json!([66.55, 56.55, 46.0]));
    let silicone = out["silicone_volume_cm3"].as_f64().unwrap();
    let boxed = 66.55 * 56.55 * 46.0 - 40.0 * 30.0 * 20.0;
    // Less the sprue post's and pins' room, no more than a few cm³.
    assert!(silicone < boxed / 1000.0 && silicone > boxed / 1000.0 - 5.0, "{silicone} of {}", boxed / 1000.0);
    assert!(out["mix"].is_object(), "{}", out["mix"]);
    assert!(!h.print_faces.is_empty());
    // Two halves, keyed; an open-faced one with laser walls laid flat.
    let (_, two) = built("mold-box", on_part(json!({"style": "two"})));
    assert_eq!(two["style"], json!("two-part"));
    let (h, one) = built("mold-box", on_part(json!({"style": "one", "walls": "laser", "wall_t": 3})));
    assert_eq!(one["style"], json!("one-part"));
    assert!(h.args("solid.finger_joint").len() >= 3, "{:?}", h.names());
}

/// The box of each closed run of lines the sketch called `name` draws: (x0, y0, x1, y1), the
/// smallest first. The fake reads each line of a run as a piece of its own; a run is the lines
/// that meet end to end.
fn boxes(h: &Fake, name: &str) -> Vec<[f64; 4]> {
    let mut lines: Vec<[[f64; 2]; 2]> = h
        .sketch(name)
        .unwrap_or_else(|| panic!("no sketch `{name}`"))
        .into_iter()
        .filter_map(|piece| match piece {
            omicore::outline::Piece::Line(pts) if pts.len() == 2 => Some([pts[0], pts[1]]),
            _ => None,
        })
        .collect();
    let same = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-9;
    let mut out: Vec<[f64; 4]> = Vec::new();
    while let Some(first) = lines.pop() {
        let mut run = vec![first];
        while let Some(i) = lines.iter().position(|l| same(l[0], run.last().unwrap()[1]) || same(l[1], run.last().unwrap()[1])) {
            let l = lines.remove(i);
            run.push(if same(l[0], run.last().unwrap()[1]) { l } else { [l[1], l[0]] });
        }
        out.push(run.iter().flatten().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])]));
    }
    out.sort_by(|a, b| ((a[2] - a[0]) * (a[3] - a[1])).total_cmp(&((b[2] - b[0]) * (b[3] - b[1]))));
    out
}

#[test]
fn the_silicone_fills_the_frame_it_is_poured_in() {
    // The frame stands 13 mm and a sliding fit's room (0.2 + 0.35 on the diameter) from the 40 x 30
    // x 20 master each side: its inside is the box the silicone fills, the one the reply gives and
    // the one modelled.
    let (h, out) = built("mold-box", on_part(json!({})));
    let inside = boxes(&h, "Part mold box walls frame sketch")[0];
    let (x, y) = (inside[2] - inside[0], inside[3] - inside[1]);
    assert!((x - 66.55).abs() < 1e-6 && (y - 56.55).abs() < 1e-6, "{inside:?}");
    assert_eq!(out["box_inside_mm"], json!([66.55, 56.55, 46.0]));
    assert_eq!(boxes(&h, "Part silicone sketch"), vec![inside]);
    // The box less the master and the sprue post it hangs on, Ø8 and 13 tall.
    let silicone = x * y * 46.0 - 40.0 * 30.0 * 20.0 - std::f64::consts::PI * 16.0 * 13.0;
    let replied = out["silicone_volume_cm3"].as_f64().unwrap();
    assert!((replied - silicone / 1000.0).abs() < 0.006, "{replied} cm³, not {}", silicone / 1000.0);
    // The parting block slides into the frame: the silicone asked for round the master.
    let (h, _) = built("mold-box", on_part(json!({"style": "two"})));
    let block = boxes(&h, "Part parting block block sketch")[0];
    assert!((block[2] - block[0] - 66.0).abs() < 1e-6 && (block[3] - block[1] - 56.0).abs() < 1e-6, "{block:?}");
}

#[test]
fn a_parting_block_holds_the_master_with_the_snug_fit() {
    // The printed master in a printed pocket: the hole compensation and the snug fit, 0.2 + 0.15 on
    // the diameter, so 0.175 all round.
    let (h, out) = built("mold-box", on_part(json!({"style": "two"})));
    let pocket = h.args("solid.combine").into_iter().find(|c| c["name"] == json!("Part parting block master")).cloned().unwrap();
    assert_eq!((&pocket["tools"], &pocket["offset"]), (&json!(["Part"]), &json!(0.175)), "{pocket}");
    assert_eq!(out["parting_block"]["pocket_clearance_mm"], json!(0.18));
    assert_eq!(out["parting_mm"], json!(10.0));
    // The silicone is poured against the master itself.
    assert!(h.args("solid.combine").iter().filter(|c| c["name"] != json!("Part parting block master")).all(|c| c.get("offset").is_none()));
}

#[test]
fn a_mold_box_refuses_walls_too_thin_to_cut() {
    assert_eq!(refused("mold-box", json!({})), "part");
    assert_eq!(refused("mold-box", on_part(json!({"walls": "laser", "wall_t": 1.5}))), "wall_t");
}

#[test]
fn a_ring_mold_casts_a_tire_drawn_from_its_sizes() {
    let mut h = Fake::default();
    let out = run(&mut h, "ring-mold", json!({"source": "numbers"})).unwrap();
    assert_eq!(out["tire_mm"], json!({"outside": 85.0, "inside": 56.0, "width": 35.0}));
    assert_eq!(out["split"], json!("equator"));
    assert!(out["pieces"].as_array().unwrap().len() >= 3, "{}", out["pieces"]);
    assert!(feature_names(&h).iter().any(|n| n.starts_with("Cast tire")), "{:?}", feature_names(&h));
    let mut h = Fake::default();
    let out = run(&mut h, "ring-mold", json!({"source": "numbers", "split": "3", "layout": "open"})).unwrap();
    assert_eq!(out["split"], json!("3 sectors"));
    assert_eq!(texts(&out["print_faces"]).len(), out["pieces"].as_array().unwrap().len());
}

/// A body revolved about Z from its section (radius, height), as a closed mesh, 64 steps round.
fn add_revolved(h: &mut Fake, name: &str, section: &[[f64; 2]]) -> f64 {
    let m = crate::geom::revolved(section, 64);
    let volume = m.volume();
    h.add_mesh(name, 0, m.positions, m.triangles.iter().map(|t| t.map(|i| i as u32)).collect(), Vec::new());
    volume
}

#[test]
fn a_ring_mold_pours_the_tire_and_all_it_fills() {
    // A tire with a hollow inside, 28 to 40 across and 2 to 28 up, which the casting fills out to
    // its tread: it casts as the solid ring 28 to 42 across, 30 tall.
    let section = [[28.0, 0.0], [42.0, 0.0], [42.0, 30.0], [28.0, 30.0], [28.0, 28.0], [40.0, 28.0], [40.0, 2.0], [28.0, 2.0]];
    let mut h = Fake::default();
    let tire = add_revolved(&mut h, "Tire", &section);
    let out = run(&mut h, "ring-mold", json!({"part": body("Tire")})).unwrap();
    let hollow = std::f64::consts::PI * (40.0f64.powi(2) - 28.0f64.powi(2)) * 26.0;
    let cast = out["cast_volume_cm3"].as_f64().unwrap() * 1000.0;
    assert!((cast - (tire + hollow)).abs() < 10.0, "{cast} mm³, not {} + {hollow}", tire);
    // Cast onto a rim that fits its inside, a plain tube casts as itself: the fill from the hub
    // out to the tire is the rim's room.
    let mut h = Fake::default();
    let tube = add_revolved(&mut h, "Tire", &[[28.0, 0.0], [42.5, 0.0], [42.5, 35.0], [28.0, 35.0]]);
    add_revolved(&mut h, "Rim", &[[6.0, 0.0], [28.0, 0.0], [28.0, 35.0], [6.0, 35.0]]);
    let out = run(&mut h, "ring-mold", json!({"part": body("Tire"), "core": "rim", "rim": body("Rim")})).unwrap();
    let cast = out["cast_volume_cm3"].as_f64().unwrap() * 1000.0;
    assert!((cast - tube).abs() < 10.0, "{cast} mm³, not {tube}");
}

/// The lid's gate and vents drop from its top only half a millimetre into the casting under them,
/// as the mold's sprue and vents do. A tire with a lip round its top, 84 across from 25 to 30 up
/// and 70 below it: the gate and vents stand over the lip, 37 from the axis, where under it the lid
/// is solid down to the equator; cut through the whole lid, they drilled channels there down to
/// the base.
#[test]
fn a_ring_molds_gate_and_vents_stop_at_the_cavity() {
    let section = [[28.0, 0.0], [35.0, 0.0], [35.0, 25.0], [42.0, 25.0], [42.0, 30.0], [28.0, 30.0]];
    let mut h = Fake::default();
    add_revolved(&mut h, "Tire", &section);
    let out = run(&mut h, "ring-mold", json!({"part": body("Tire"), "compensate": false})).unwrap();
    let ring_at = out["vents"]["radius_mm"].as_f64().unwrap();
    assert!(ring_at > 35.3 && ring_at + 4.0 < 42.0, "{ring_at}");
    let cuts: Vec<&Value> = h.args("solid.extrude").into_iter().filter(|a| a["name"].as_str().unwrap().contains("lid gate and vents")).collect();
    assert_eq!(cuts.len(), 1, "{cuts:?}");
    // The lid's top is the wall over the tire's, 36: down 6.5, to 29.5.
    assert_eq!((cuts[0].get("through_all"), &cuts[0]["distance"], &cuts[0]["direction"]), (None, &json!(6.5), &json!("negative")), "{}", cuts[0]);
    // A tire whose top is flat, from its sizes: the same, over its 35 mm width.
    let mut h = Fake::default();
    run(&mut h, "ring-mold", json!({"source": "numbers", "compensate": false})).unwrap();
    let cuts: Vec<&Value> = h.args("solid.extrude").into_iter().filter(|a| a["name"].as_str().unwrap().contains("lid gate and vents")).collect();
    assert_eq!(cuts.iter().map(|c| c["distance"].clone()).collect::<Vec<_>>(), [json!(6.5)]);
}

#[test]
fn a_ring_mold_checks_its_tire_against_each_pieces_pull() {
    // The grooves of the tire by numbers face against the base's and the lid's pull at the equator:
    // a rubber stretches out of them, with a warning; a rigid casting is refused, the split that
    // frees it named; split into sectors, nothing catches.
    let mut h = Fake::default();
    let out = run(&mut h, "ring-mold", json!({"source": "numbers"})).unwrap();
    let u = &out["undercut_mm2"];
    assert!(u["base"].as_f64().unwrap() > 1000.0 && u["lid"].as_f64().unwrap() > 1000.0 && u["sectors"] == json!(0.0), "{u}");
    assert!(texts(&out["warnings"]).iter().any(|w| w.starts_with("the tire faces against the pull of the base")), "{}", out["warnings"]);
    assert_eq!(refused("ring-mold", json!({"source": "numbers", "material": "smoothcast300"})), "split");
    let mut h = Fake::default();
    let out = run(&mut h, "ring-mold", json!({"source": "numbers", "material": "smoothcast300", "split": "3"})).unwrap();
    assert_eq!(out["undercut_mm2"], json!({"base": 0.0, "sectors": 0.0, "lid": 0.0}));
}

#[test]
fn a_narrow_tires_core_is_held_by_pins_that_fit_it() {
    // A tire 5 wide: one hole through its core, Ø4 + 0.35 for the Ø4 pins, which stand 2 up from the
    // base and 2 down from the lid, a millimetre apart.
    let mut h = Fake::default();
    run(&mut h, "ring-mold", json!({"source": "numbers", "diameter": 30, "width": 5, "bore": 16, "shoulder": 1, "grooves": 0})).unwrap();
    let names = feature_names(&h);
    assert!(!names.iter().any(|n| n.ends_with("pin hole end") || n.ends_with("top pin hole")), "{names:?}");
    let hole = h.args("solid.extrude").into_iter().find(|e| e["name"] == json!("Cast tire 30 x 5 ring mold core pin hole")).cloned().unwrap();
    assert_eq!(hole["through_all"], json!(true), "{hole}");
    assert_eq!(radii(&h, "Cast tire 30 x 5 ring mold core pin holes sketch"), [2.175]);
    for piece in ["base", "lid"] {
        assert_eq!(depth_of(&h, &format!("Cast tire 30 x 5 ring mold {piece} pin")), 2.0, "{piece}");
    }
}

#[test]
fn a_ring_mold_refuses_a_tire_it_cannot_cast() {
    assert_eq!(refused("ring-mold", json!({})), "part");
    assert_eq!(refused("ring-mold", json!({"source": "numbers", "bore": 90})), "bore");
    assert_eq!(refused("ring-mold", json!({"source": "numbers", "core": "diameter", "core_d": 90})), "core_d");
    assert_eq!(refused("ring-mold", json!({"part": body("Part"), "core": "rim"})), "rim");
}

/// The commands a check may send: it reads, and changes nothing.
const READS: [&str; 8] = ["body.print_faces", "component.list", "document.inspect", "inspect.classify_points", "inspect.measure", "model.faces", "model.mesh", "parameters.list"];

#[test]
fn a_check_reads_the_part_and_ranks_what_it_finds() {
    let (h, out) = built("mold-check", on_part(json!({"material": "smoothcast300"})));
    assert_eq!(h.features(), ["Part"], "it adds nothing");
    assert!(h.names().iter().all(|c| READS.contains(c)), "{:?}", h.names());
    // A rigid casting in a box with square walls: draft too small all round, an error; its flat
    // top an air trap with no vent picked, a warning.
    let findings = out["findings"].as_array().unwrap();
    assert_eq!(findings[0]["severity"], json!("error"));
    assert!(findings[0]["what"].as_str().unwrap().contains("too little draft"), "{}", findings[0]);
    assert!(findings.iter().any(|f| f["what"].as_str().unwrap().starts_with("air trap") && f["severity"] == json!("warning")));
    let ranks: Vec<u64> = findings.iter().map(|f| f["rank"].as_u64().unwrap()).collect();
    assert_eq!(ranks, (1..=findings.len() as u64).collect::<Vec<_>>());
    let order: Vec<&str> = findings.iter().map(|f| f["severity"].as_str().unwrap()).collect();
    let mut sorted = order.clone();
    sorted.sort_by_key(|s| ["error", "warning", "note"].iter().position(|x| x == s));
    assert_eq!(order, sorted, "errors, then warnings, then notes");
    assert_eq!(out["draft_analysis"]["params"], json!({"pull": [0.0, 0.0, 1.0], "angle": 1.0}));
    // A urethane rubber needs no draft: the only finding left is the trap.
    let (_, out) = built("mold-check", on_part(json!({})));
    assert!(out["findings"].as_array().unwrap().iter().all(|f| !f["what"].as_str().unwrap().contains("draft")), "{}", out["findings"]);
}

#[test]
fn a_check_of_the_pieces_finds_an_unvented_trap_and_a_thin_wall() {
    // Two blocks round the part, as a mould's pieces; neither has a vent over the part's top. The
    // top block stands 1 mm clear of the part's sides, under the 3 mm a printed mould needs.
    let mut h = with_part();
    h.add_block("Top", 0, [-1.0, -1.0, 10.0], [41.0, 31.0, 30.0]);
    h.add_block("Bottom", 0, [-10.0, -10.0, -10.0], [50.0, 40.0, 10.0]);
    let out = run(&mut h, "mold-check", on_part(json!({"with_pieces": true, "pieces": [{"type": "body", "name": "Top"}, {"type": "body", "name": "Bottom"}]}))).unwrap();
    assert_eq!(h.features(), ["Part", "Top", "Bottom"], "it adds nothing");
    assert!(h.names().iter().all(|c| READS.contains(c)), "{:?}", h.names());
    let whats: Vec<&str> = out["findings"].as_array().unwrap().iter().map(|f| f["what"].as_str().unwrap()).collect();
    assert!(whats.contains(&"air trap: a high point with no vent over it"), "{whats:?}");
    assert!(whats.contains(&"the mold's wall is thinner than the least round the cavity"), "{whats:?}");
    // Each block lies flat on a face, with nothing hanging over: no support.
    let pieces = out["pieces_checked"].as_array().unwrap();
    assert_eq!(pieces.len(), 2);
    assert!(pieces.iter().all(|p| p["overhang_mm2"] == json!(0.0)), "{pieces:?}");
    // Neither has a print face: a note each.
    assert_eq!(whats.iter().filter(|w| w.ends_with("has no print face")).count(), 2, "{whats:?}");
}

#[test]
fn a_high_point_under_the_parting_is_a_closed_trap_to_the_mold_and_the_check() {
    // The two posts parted 8 mm over their widest run, at 14.25: the shorter one's top, at 12,
    // is a pocket the bottom piece closes over, not a high point at the parting line.
    let params = on_part(json!({"pull": "z", "parting": "offset", "parting_offset": 8.0, "clamp": "clamps"}));
    let mut h = two_posts();
    let out = run(&mut h, "mold", params.clone()).unwrap();
    assert_eq!(out["parting_mm"], json!(14.25));
    let warnings = texts(&out["warnings"]);
    assert!(warnings.iter().any(|w| w.starts_with("1 high point(s) lie below the parting, at (26.7, 3.3, 12.0): ")), "{warnings:?}");
    assert!(!warnings.iter().any(|w| w.contains("at the parting line")), "{warnings:?}");
    assert_eq!(out["vents"]["closed_below_parting"].as_array().map(Vec::len), Some(1));
    // The check finds it too: a warning, as nothing says yet whether a vent was drilled.
    let mut h = two_posts();
    let out = run(&mut h, "mold-check", params).unwrap();
    let below: Vec<&Value> = out["findings"].as_array().unwrap().iter().filter(|f| f["what"].as_str().unwrap().starts_with("air trap below the parting")).collect();
    assert_eq!(below.len(), 1, "{}", out["findings"]);
    assert_eq!((&below[0]["severity"], &below[0]["value"]), (&json!("warning"), &json!("12.0 mm up the pull, 2.2 under the parting")));
    assert!((below[0]["at"][2].as_f64().unwrap() - 12.0).abs() < 1e-9);
}

#[test]
fn a_check_refuses_without_a_part_or_its_pieces() {
    assert_eq!(refused("mold-check", json!({})), "part");
    assert_eq!(refused("mold-check", on_part(json!({"with_pieces": true}))), "pieces");
}

// ---- Edit part --------------------------------------------------------------------------------

/// Runs `entry` as the plugin does: through Edit, which records the run, or, given `op`, edits
/// the parts of that record.
fn edit(h: &mut Fake, entry: &str, params: Value) -> Value {
    EDIT.execute(h, entry, &params).unwrap_or_else(|e| panic!("{entry} {params}: {e:?}"))
}

#[test]
fn the_molds_are_editable_and_edit_part_opens_the_form_that_made_a_piece() {
    assert_eq!(EDITABLE.to_vec(), ["mold", "mold-box", "ring-mold"]);
    let mut h = with_part();
    assert_eq!(edit(&mut h, "mold", on_part(json!({"wall": 7}))), run(&mut with_part(), "mold", on_part(json!({"wall": 7}))).map(|mut o| {
        o["record"] = json!("1");
        o
    }).unwrap());
    // The check makes nothing to keep.
    assert!(edit(&mut h, "mold-check", on_part(json!({}))).get("record").is_none());
    // A piece opens the mold's form, without the part picked: the edit keeps it.
    let opened = edit(&mut h, "edit", json!({"part": [{"type": "body", "name": "Part mold bottom"}]}));
    assert_eq!((opened["entry"].clone(), opened["record"].clone()), (json!("mold"), json!("1")));
    assert_eq!(h.forms.last().unwrap(), &("mold".to_string(), json!({"wall": 7, "op": "1"})));
    // The part itself was never OmiMold's.
    assert!(matches!(EDIT.execute(&mut h, "edit", &json!({"part": [{"type": "body", "name": "Part"}]})), Err(Failure::Input("part", _))));
}

#[test]
fn a_mold_is_changed_round_the_same_part_which_stays_as_it_was() {
    let mut h = with_part();
    edit(&mut h, "mold", on_part(json!({})));
    // The mold cuts a copy of the part: the part is not one the run changed, and an edit changes
    // the pieces in place.
    assert!(h.storage["records"]["1"].get("undo").is_none(), "{}", h.storage["records"]["1"]);
    let comps: Vec<u64> = h.comps.iter().map(|c| c.id).collect();
    h.forget_calls();
    let out = edit(&mut h, "mold", json!({"wall": 8, "op": "1"}));
    assert_eq!((out["edited"].clone(), out["record"].clone()), (json!("in place"), json!("1")));
    assert_eq!(h.comps.iter().map(|c| c.id).collect::<Vec<_>>(), comps);
    assert!(h.args("component.create").is_empty());
    // Each piece's cavity is cut again by a copy of the part the record picked, which is there
    // as it was.
    let copies: Vec<&Value> = h.args("timeline.redefine").into_iter().filter(|r| r["command"] == json!("solid.move")).collect();
    assert!(copies.is_empty() || copies.iter().all(|c| c["params"]["bodies"] == json!(["Part"])), "{copies:?}");
    assert!(h.bodies().iter().any(|(b, _)| b == "Part"));
    let blocks: Vec<&Value> = h.args("timeline.redefine").into_iter().filter(|r| r["command"] == json!("solid.extrude")).collect();
    assert!(!blocks.is_empty());
    let mut fresh = with_part();
    let made = run(&mut fresh, "mold", on_part(json!({"wall": 8}))).unwrap();
    assert_eq!((out["pieces"].clone(), out["print_faces"].clone()), (made["pieces"].clone(), made["print_faces"].clone()));
    assert_eq!(h.bodies().len(), fresh.bodies().len());
    // Other keys: other steps, built again in the pieces' components.
    let out = edit(&mut h, "mold", json!({"key": "hemisphere", "op": "1"}));
    assert_eq!(out["edited"], json!("rebuilt"));
    assert_eq!(h.comps.iter().map(|c| c.id).collect::<Vec<_>>(), comps);
}

#[test]
fn mold_boxes_and_ring_molds_change_in_place_or_are_built_again() {
    for (entry, first, change) in [
        ("mold-box", on_part(json!({})), json!({"top": 15})),
        ("mold-box", on_part(json!({})), json!({"style": "two"})),
        ("mold-box", on_part(json!({"walls": "laser"})), json!({"wall_t": 4})),
        ("ring-mold", json!({"source": "numbers"}), json!({"width": 30})),
        ("ring-mold", json!({"source": "numbers"}), json!({"split": "3"})),
        ("mold", on_part(json!({})), json!({"pieces": "4"})),
    ] {
        let mut h = with_part();
        edit(&mut h, entry, first.clone());
        assert!(h.storage["records"]["1"].get("undo").is_none(), "{entry}");
        let mut given = change.clone();
        given["op"] = json!("1");
        h.forget_calls();
        let out = edit(&mut h, entry, given);
        assert!(out["edited"] == json!("in place") || out["edited"] == json!("rebuilt"), "{entry} {change}: {out}");
        assert!(h.calls.len() <= 230, "{entry} {change}: {} host calls", h.calls.len());
        let mut whole = first.clone();
        for (k, v) in change.as_object().unwrap() {
            whole[k] = v.clone();
        }
        let mut fresh = with_part();
        let made = run(&mut fresh, entry, whole.clone()).unwrap();
        assert_eq!(out["components"], made["components"], "{entry} {whole}");
        assert_eq!(h.bodies().len(), fresh.bodies().len(), "{entry} {whole}");
        assert_eq!(out["print_faces"], made["print_faces"], "{entry} {whole}");
    }
}

