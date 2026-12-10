//! The commands each entry sends, checked against omicore's fake host, which keeps a small model
//! of a SolidCraft design and answers from it where the plugin reads the answer.

use super::*;
use omicore::fake::Plugin;
use serde_json::{json, Value};

/// OmiChassis, as the fake host sees it.
pub(crate) struct Chassis;

impl Plugin for Chassis {
    const COMMANDS: &'static [&'static str] = &COMMANDS;
    const EDIT: bool = true;
}

/// The fake host, holding OmiChassis to the commands its manifest lists.
pub(crate) type Fake = omicore::fake::Fake<Chassis>;

fn build(h: &mut Fake, entry: &str, params: Value) -> Result<Value, Failure> {
    entries::execute(h, entry, &params)
}

/// Builds `entry` with `params` in a new design, or panics with why it could not.
fn built(entry: &str, params: Value) -> (Fake, Value) {
    let mut h = Fake::default();
    let out = build(&mut h, entry, params.clone()).unwrap_or_else(|e| panic!("{entry} {params}: {e:?}"));
    (h, out)
}

/// Builds `entry` with `params` at the scale 1/`n`, or panics with why it could not.
fn built_at(n: u32, entry: &str, params: Value) -> (Fake, Value) {
    let mut h = Fake::default();
    h.set_param("omi_scale", &n.to_string(), "");
    let out = build(&mut h, entry, params.clone()).unwrap_or_else(|e| panic!("1/{n} {entry} {params}: {e:?}"));
    (h, out)
}

/// The field a refusal names, after checking that nothing was asked of the design but its
/// settings and whether the run is a preview.
fn refused(entry: &str, params: Value) -> &'static str {
    let mut h = Fake::default();
    match build(&mut h, entry, params.clone()) {
        Err(Failure::Input(field, why)) => {
            assert!(h.names().iter().all(|c| ["parameters.list", "plugin.preview"].contains(c)), "{entry} {params}: refused after {:?}", h.names());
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

/// The joints made, with their arguments.
fn joints(h: &Fake) -> Vec<&Value> {
    h.args("joint.as_built")
}

fn kinds(h: &Fake, kind: &str) -> usize {
    joints(h).iter().filter(|j| j["type"] == json!(kind)).count()
}

fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("{v} is not a number"))
}

/// Where the first placement of the component named `name` puts it: the matrix `occurrence.move`
/// was given, row by row.
pub(crate) fn placed(h: &Fake, name: &str) -> model::Place {
    let c = h.comps.iter().find(|c| c.name == name).unwrap_or_else(|| panic!("no component {name}"));
    let m = h.placement(c.placed[0].0).unwrap_or_else(|| panic!("{name} is where it was made"));
    model::Place { x: [m[0], m[4], m[8]], y: [m[1], m[5], m[9]], z: [m[2], m[6], m[10]], at: [m[3], m[7], m[11]] }
}

/// The feature or sketch named `name`, as the fake keeps it.
pub(crate) fn feature<'h>(h: &'h Fake, name: &str) -> &'h omicore::fake::Feat {
    h.timeline.iter().find(|f| f.name == name).unwrap_or_else(|| panic!("no feature {name}"))
}

/// Points along an outline's pieces, its straight runs every quarter millimetre and its arcs and
/// circles every 0.05 radians: what to sample a part's sides by.
/// An outline's corners and curves: its lines' points, and its arcs and curves sampled as
/// [`along`] samples them.
fn corners_of(o: &[outline::Piece]) -> Vec<outline::P> {
    o.iter()
        .flat_map(|piece| match piece {
            outline::Piece::Line(v) => v.clone(),
            other => other.sample(0.05),
        })
        .collect()
}

pub(crate) fn along(o: &[outline::Piece]) -> Vec<outline::P> {
    let mut out = Vec::new();
    for piece in o {
        match piece {
            outline::Piece::Line(v) => {
                for w in v.windows(2) {
                    let n = ((w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]) / 0.25).ceil().max(1.0) as usize;
                    out.extend((0..=n).map(|i| {
                        let t = i as f64 / n as f64;
                        [w[0][0] + t * (w[1][0] - w[0][0]), w[0][1] + t * (w[1][1] - w[0][1])]
                    }));
                }
            }
            other => out.extend(other.sample(0.05)),
        }
    }
    out
}

#[test]
fn the_manifest_is_written_from_the_entries() {
    let text = plugin_json();
    let m: Value = serde_json::from_str(&text).unwrap();
    let names: Vec<&str> = m["runtime"]["entries"].as_array().unwrap().iter().map(|e| e["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["balljoint", "arm", "knuckle", "shock", "steering", "block", "bracket", "edit"]);
    assert!(text.len() < 64 * 1024, "plugin.json is {} bytes; SolidCraft reads at most 64 KiB", text.len());
    assert!(names.len() <= 32);
    assert_eq!((&m["id"], &m["name"], &m["version"]), (&json!("omichassis"), &json!("OmiChassis"), &json!("0.51.0")));
    assert_eq!(m["min_host_version"], json!("0.51.0"));
    assert_eq!(m["updates"], json!({"github": "omigamedev/omichassis"}));
    assert_eq!(m["runtime"]["commands"], json!(EDIT.commands(&COMMANDS)));
    let mut sorted = COMMANDS.to_vec();
    sorted.sort_unstable();
    assert_eq!(sorted, COMMANDS, "the commands are listed sorted");
    assert_eq!(
        m["runtime"]["ribbon_groups"],
        json!([{"label": "Corners", "icon": "icons/corners.svg", "entries": ["balljoint", "arm", "knuckle", "shock", "steering", "edit"]}, {"label": "Frame", "icon": "icons/frame.svg", "entries": ["block", "bracket"]}])
    );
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
    // Every entry builds with its defaults, and each of its printed parts is marked to print on a
    // face: the reply names them.
    for entry in entries::all() {
        let (h, out) = built(entry.name, json!({}));
        assert!(out["components"].as_array().is_some_and(|c| !c.is_empty()), "{}", entry.name);
        assert!(!h.print_faces.is_empty(), "{}", entry.name);
        assert_eq!(out["print_faces"].as_array().unwrap().len(), h.print_faces.len(), "{}", entry.name);
    }
}

#[test]
fn every_field_explains_itself_and_every_picture_is_in_the_package() {
    let mut named = std::collections::BTreeSet::new();
    for entry in entries::all().into_iter().chain([EDIT.entry()]) {
        for field in &entry.fields {
            assert!(!field.help.is_empty(), "{}.{} has no help", entry.name, field.key);
            if let Some(url) = field.link {
                assert!(url.starts_with("https://github.com/omigamedev/omichassis#") && url.len() > 41, "{}.{}: {url}", entry.name, field.key);
            }
            if let schema::Ty::Choice { options, .. } = &field.ty {
                let pictured = options.iter().filter(|o| o.image.is_some()).count();
                assert!(pictured == 0 || pictured == options.len(), "{}.{}: {pictured} of {} options have a picture", entry.name, field.key, options.len());
                named.extend(options.iter().filter_map(|o| o.image));
            }
        }
    }
    // The choices of shapes are shown, each option with its tip.
    for (entry, key) in [
        ("balljoint", "kind"),
        ("balljoint", "ball"),
        ("balljoint", "cup"),
        ("balljoint", "rod"),
        ("arm", "type"),
        ("arm", "outer"),
        ("arm", "pin"),
        ("arm", "bushing"),
        ("knuckle", "type"),
        ("knuckle", "pivot"),
        ("knuckle", "axle"),
        ("knuckle", "steer"),
        ("shock", "damper"),
        ("shock", "shaft"),
        ("shock", "upper_end"),
        ("shock", "lower_end"),
        ("shock", "spring"),
        ("shock", "spring_print"),
        ("steering", "mechanism"),
        ("block", "kind"),
        ("block", "pin"),
        ("block", "section"),
        ("bracket", "kind"),
    ] {
        let e = entries::find(entry).unwrap();
        let schema::Ty::Choice { options, .. } = &e.field(key).unwrap().ty else { panic!("{entry}.{key}") };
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
    // Every entry's and the group's icon is in the package.
    let icons = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("icons");
    for icon in entries::all().iter().map(|e| e.icon).chain([EDIT.entry().icon, "icons/corners.svg", "icons/frame.svg"]) {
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
    // Every section the forms know of is linked from some field, Edit part's too.
    assert_eq!(linked.len(), 24, "{linked:?}");
}

// ---- ball joints ---------------------------------------------------------------------------------

#[test]
fn a_rod_end_is_a_cup_on_a_shank_with_its_ball_stud_in_it() {
    let (h, out) = built("balljoint", json!({}));
    assert_eq!(out["components"], json!(["Rod end 6 snap M3", "Ball stud 6"]));
    assert_eq!(out["print_faces"], out["components"]);
    // The seat: the ball, the hole compensation and the profile's snug fit, 6 + 0.2 + 0.15.
    assert_eq!(out["cup"]["seat_mm"], json!(6.35));
    assert_eq!(out["cup"]["seat_fit_mm"], json!(0.15));
    // The lip leans within the overhang limit, and the ball swings 10° and more.
    assert!(num(&out["cup"]["lip_overhang_deg"]) <= 46.4);
    assert!(num(&out["cup"]["misalignment_deg"]) >= 10.0);
    // The cup and its seat turned about Z, the fingers' slots cut down from the lip.
    let f = features(&h);
    for what in ["cup", "seat", "fingers"] {
        assert!(f.iter().any(|n| n == &format!("Rod end 6 snap M3 {what}")), "{what}: {f:?}");
    }
    // The rod end turns on a ball joint about the ball's centre; the stud is held to the design.
    assert_eq!((kinds(&h, "ball"), kinds(&h, "rigid")), (1, 1));
    let ball = joints(&h).into_iter().find(|j| j["type"] == json!("ball")).unwrap();
    assert_eq!(num(&ball["at"]["point"][2]), 4.375);
}

#[test]
fn a_seat_fits_its_ball_by_the_profile_s_fit_class() {
    for (seat, fit) in [("snug", 0.15), ("sliding", 0.35), ("press", -0.05)] {
        let (_, out) = built("balljoint", json!({"seat": seat}));
        assert_eq!(out["cup"]["seat_fit_mm"], json!(fit), "{seat}");
        assert!((num(&out["cup"]["seat_mm"]) - (6.0 + 0.2 + fit)).abs() < 1e-9, "{seat}");
    }
    // A printer that takes more compensation draws the seat larger by as much.
    let mut h = Fake::default();
    h.set_param("print_hole_comp", "0.35 mm", "mm");
    let out = build(&mut h, "balljoint", json!({})).unwrap();
    assert!((num(&out["cup"]["seat_mm"]) - (6.0 + 0.35 + 0.15)).abs() < 1e-9, "{}", out["cup"]);
}

#[test]
fn a_screwed_cup_has_a_ring_that_holds_the_ball() {
    let (h, out) = built("balljoint", json!({"cup": "screwed"}));
    assert_eq!(out["components"], json!(["Rod end 6 screwed M3", "Cup ring 6", "Ball stud 6"]));
    assert_eq!(out["cup"]["retainer"], json!("screwed ring"));
    assert!(out["hardware"].as_array().unwrap().iter().any(|l| l.as_str().unwrap().contains("M2 × 6 screw for the ring")));
    // The ring is held on its cup.
    assert_eq!(kinds(&h, "rigid"), 2);
    assert_eq!(h.print_faces.len(), 3);
}

#[test]
fn a_printed_link_is_one_part_with_a_cup_at_each_end() {
    let (h, out) = built("balljoint", json!({"kind": "link", "length": 60}));
    assert_eq!(out["components"], json!(["Link 6 x 60", "Ball stud 6"]));
    let f = features(&h);
    for what in ["cup A", "cup B", "seat A", "seat B", "fingers A", "fingers B"] {
        assert!(f.iter().any(|n| n == &format!("Link 6 x 60 {what}")), "{what}: {f:?}");
    }
    // Its balls a link's length apart: the link swings on the first, the second in its cup.
    let balls: Vec<&Value> = joints(&h).into_iter().filter(|j| j["type"] == json!("ball")).collect();
    assert_eq!(balls.len(), 2);
    let x: Vec<f64> = balls.iter().map(|j| num(&j["at"]["point"][0])).collect();
    assert_eq!((x[0] - x[1]).abs(), 60.0, "{x:?}");
}

#[test]
fn a_turnbuckle_link_on_bought_balls_shows_them_and_lists_the_rod() {
    let (_, out) = built("balljoint", json!({"kind": "link", "rod": "turnbuckle", "ball": "bought"}));
    let components = out["components"].as_array().unwrap();
    assert!(components.iter().any(|c| c.as_str().unwrap().starts_with("M3 turnbuckle")));
    assert!(components.iter().any(|c| c == "Pivot ball 4.8 (reference)"));
    // Only the rod ends print.
    assert_eq!(out["print_faces"], json!(["Rod end 4.8 snap M3"]));
    let (_, out) = built("balljoint", json!({"kind": "link", "rod": "turnbuckle", "ball": "bought", "reference": false}));
    assert_eq!(out["components"], json!(["Rod end 4.8 snap M3"]));
}

#[test]
fn a_ball_stud_prints_on_its_flange_its_face_off_the_screw_s_pilot() {
    for d in [4.8, 6.0, 9.0] {
        let (h, out) = built("balljoint", json!({"kind": "stud", "diameter": d}));
        assert_eq!(out["components"].as_array().unwrap().len(), 1);
        let face = &h.print_faces[0].2;
        assert_eq!(num(&face[2]), 0.0);
        let r = num(&face[0]).hypot(num(&face[1]));
        assert!(r > 1.5 && r < d, "{d}: {r}");
    }
}

#[test]
fn ball_joints_refuse_what_cannot_be_printed() {
    assert_eq!(refused("balljoint", json!({"diameter": 4})), "diameter");
    assert_eq!(refused("balljoint", json!({"kind": "link", "length": 8})), "length");
    assert_eq!(refused("balljoint", json!({"kind": "stud", "ball": "bought"})), "ball");
}

#[test]
fn a_link_from_the_scale_is_as_long_as_its_ends_need() {
    // At 1/24 the scale's 21 mm is shorter than a turnbuckle's two cups on bought balls and their
    // shanks need, ball to ball: the link from the scale is that long.
    let (_, out) = built_at(24, "balljoint", json!({"kind": "link", "rod": "turnbuckle", "ball": "bought"}));
    assert_eq!(num(&out["length_mm"]), 27.0);
    let (_, out) = built_at(10, "balljoint", json!({"kind": "link", "rod": "turnbuckle", "ball": "bought"}));
    assert_eq!(num(&out["length_mm"]), 50.0);
}

// ---- arms ----------------------------------------------------------------------------------------

#[test]
fn a_lower_arm_swings_on_its_pin_in_its_mount() {
    let (h, out) = built("arm", json!({}));
    assert_eq!(out["components"], json!(["Lower arm 70", "Arm mount 30", "Hinge pin 3 x 41.6", "Pin clip 3"]));
    assert_eq!(out["print_faces"], out["components"]);
    // The pin is held in the mount's ears snug and turns in the arm's bore sliding: 3 + 0.2 + the
    // profile's fit.
    assert_eq!(out["pivot"]["held_in_mm"], json!(3.35));
    assert_eq!(out["pivot"]["bore_mm"], json!(3.55));
    // The cup at the outer end, as a ball joint's.
    assert_eq!(out["cup"]["seat_mm"], json!(6.35));
    // It swings ±30° about the pin, along X at the mount's pin height.
    let axis = joints(&h).into_iter().find(|j| j["type"] == json!("revolute")).unwrap();
    assert_eq!(axis["limits"], json!([[-30.0, 30.0]]));
    assert_eq!(num(&axis["at"]["point"][2]), num(&out["mount"]["pin_height_mm"]));
    assert_eq!(out["mount"]["grid_holes"], json!(4));
    assert_eq!(out["shock_holes_mm"].as_array().unwrap().len(), 3);
}

#[test]
fn an_upper_arm_prints_upside_down_and_its_cup_opens_down() {
    let (h, out) = built("arm", json!({"type": "upper"}));
    assert_eq!(out["length_mm"], json!(55.0));
    assert!(out["print"]["orientation"].as_str().unwrap().contains("upside down"));
    // Placed turned over: its matrix's Z column points down.
    let arm = h.comps.iter().find(|c| c.name == "Upper arm 55").unwrap();
    let m = h.placement(arm.placed[0].0).unwrap();
    assert!(m[10] < -0.99, "{m:?}");
}

#[test]
fn a_trailing_arm_carries_the_axle_and_swings_across_the_car() {
    let (h, out) = built("arm", json!({"type": "trailing"}));
    assert_eq!(out["components"], json!(["Trailing arm 80", "Arm mount 16", "Hinge pin 3 x 27.6", "Pin clip 3"]));
    // The axle turns in the arm's bore: 5 + 0.2 + the sliding fit.
    assert_eq!(out["axle"]["hole_mm"], json!(5.55));
    assert_eq!(out["pivot"]["axis"]["direction"], json!([0.0, 1.0, 0.0]));
    assert!(out["print"]["orientation"].as_str().unwrap().contains("on its side"));
    assert_eq!(h.print_faces.len(), 4);
}

#[test]
fn a_pin_s_clip_opens_within_what_its_material_takes_once() {
    use crate::entries::arm::{clip_strain, ring_strain, strain_once, PinRetainer, CLIP_GRIP, CLIP_GRIP_LEAST};
    // The model: a thin ring split at one point, its ends pushed apart δ, strains δ t / (3 π R²) at
    // its back (Roark's split ring); a curved beam as thin as this is a straight one.
    let thin = ring_strain(10.0, 10.1, 0.0, 0.01);
    let roark = 0.01 * 0.1 / (3.0 * std::f64::consts::PI * 10.05_f64.powi(2));
    assert!((thin / roark - 1.0).abs() < 0.01, "{thin} for {roark}");
    // A ring as thick as its radius, pushed apart at its inside tips (a = 1.2 from the centre, its
    // middle R = 1.7 round): as a straight beam, δ = 2 F R ∫ (a − R cos θ)² dθ / E I over half a
    // turn, π (a² + R² / 2), and the back bent by F (a + R); at its inside a curved beam strains
    // more than that (Winkler, 1.24 times at t / R = 0.59).
    let (a, r, t) = (1.2_f64, 1.7_f64, 1.0_f64);
    let pi = std::f64::consts::PI;
    let straight = 0.01 * (a + r) * t / (4.0 * r * pi * (a * a + r * r / 2.0));
    let rn = t / (2.2_f64 / 1.2).ln();
    let winkler = (rn - a) * (t * t / 12.0) / ((r - rn) * a * t / 2.0);
    let k = ring_strain(1.2, 2.2, 0.0, 0.01) / straight;
    assert!((k - winkler).abs() < 0.01 && winkler > 1.2 && winkler < 1.3, "{k} {winkler}");
    // What a part flexed once takes: the research's repeated design strains over 0.6.
    for (material, once) in [("PLA", 0.01 / 0.6), ("PETG", 0.016 / 0.6), ("ASA", 0.015 / 0.6), ("TPU", 0.1 / 0.6)] {
        assert!((strain_once(material) - once).abs() < 1e-12, "{material}");
    }
    // Each pin with a clip, in each material: the largest grip, 0.05 mm at a time from 0.4, that
    // opens the ring within that; 0.4 at 3 and 2.5 mm, as the first draw had, strained it 3.9 and
    // 5.5 %, past every one of these but TPU.
    let mut grips = Vec::new();
    for material in ["PLA", "PETG", "ASA"] {
        let mut ctx = crate::entries::Ctx::defaults();
        ctx.printer.material = material.to_string();
        for d in [2.5, 3.0, 4.0] {
            let c = PinRetainer::of(d, &ctx).clip().unwrap_or_else(|| panic!("{d}: no clip"));
            let core = d / 2.0 - 0.3;
            assert!(c.strain <= c.limit && c.grip >= CLIP_GRIP_LEAST - 1e-9, "{material} {d}: {} at {}", c.strain, c.grip);
            assert!(c.grip >= CLIP_GRIP - 1e-9 || clip_strain(core, c.outer, c.grip + 0.05) > c.limit, "{material} {d}: {} would do", c.grip + 0.05);
            assert!((c.strain - clip_strain(core, c.outer, c.grip)).abs() < 1e-12 && (c.mouth - (2.0 * core - c.grip)).abs() < 1e-3, "{material} {d}");
            grips.push((material, d, c.grip));
        }
        assert!(clip_strain(1.2, 2.5, 0.4) > 0.038 && clip_strain(0.95, 2.25, 0.4) > 0.054, "{material}");
    }
    assert_eq!(
        grips,
        [("PLA", 2.5, 0.1), ("PLA", 3.0, 0.15), ("PLA", 4.0, 0.3), ("PETG", 2.5, 0.2), ("PETG", 3.0, 0.3), ("PETG", 4.0, 0.4), ("ASA", 2.5, 0.15), ("ASA", 3.0, 0.25), ("ASA", 4.0, 0.4)]
    );
}

#[test]
fn a_printed_pin_takes_the_retainer_its_end_has_room_for_and_comes_out_again() {
    // A hole across the pin's end, upright through it lying on its flat, 1.5 mm past the rear
    // ear, for filament where it leaves two printed lines (2 × 0.42 mm) either side on the bed,
    // where the pin is narrowest (0.714 of its radius either side), else for a 1 mm wire or an
    // R-clip; in a thinner pin, a groove 0.3 mm deep round its end for a printed C-clip, its core
    // two printed lines wide or more on the bed. The pin stands 3 mm past the ear for either (38.6
    // mm between the ears' outer faces here). Measured on the sketches drawn.
    for (d, hole, what) in [(3.0_f64, None, "printed C-clip"), (4.5, Some(1.5), "1 mm wire or R-clip"), (5.5, Some(2.15), "1.75 mm filament")] {
        let (h, out) = built("arm", json!({"pin_diameter": d}));
        let name = format!("Hinge pin {} x 41.6", crate::entries::mm(d));
        assert!(out["components"].as_array().unwrap().iter().any(|c| c == &json!(name)), "{d}: {}", out["components"]);
        let shank = num(&feature(&h, &format!("{name} shank")).args["distance"]);
        let hardware: Vec<&str> = out["hardware"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
        assert!(hardware.iter().any(|l| l.contains(what)), "{d}: {hardware:?}");
        let warned = out["warnings"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|w| w.starts_with("the hinge pin is a printed pin"));
        let drawn = ["filament hole", "wire hole"].iter().find_map(|w| h.sketch(&format!("{name} {w} profile")));
        let groove = h.sketch(&format!("{name} clip groove profile"));
        let clip_name = format!("Pin clip {}", crate::entries::mm(d));
        let has_clip = out["components"].as_array().unwrap().iter().any(|c| c == &json!(clip_name));
        assert!(!warned && (shank - 41.6).abs() < 1e-9, "{d}: {shank}");
        let r = d / 2.0;
        match hole {
            None => {
                assert!(drawn.is_none() && has_clip, "{d}: {}", out["components"]);
                // The groove: from the rear ear's outer face (3 mm short of the shank's end), the
                // clip's thickness and the print gap wide, its core 0.3 mm under the shank.
                let (origin, _, _) = custom_plane(&h, &format!("{name} clip groove profile"));
                let width = num(&feature(&h, &format!("{name} clip groove")).args["distance"]);
                assert!((origin[0] - (shank - 3.0)).abs() < 0.01 && (width - 1.3).abs() < 0.01, "{d}: {} {width}", origin[0]);
                let o = groove.unwrap();
                let pts = along(&o);
                // What is left of the pin in it: its section less the groove's.
                let section = |q: [f64; 2]| (q[0].hypot(q[1] - 0.7 * r) < r) && q[1] > 0.0 && outline::clearance(&o, q) < -1e-6;
                let core: Vec<[f64; 2]> = (-200..=200).flat_map(|i| (0..=300).map(move |j| [f64::from(i) * 0.01, f64::from(j) * 0.01])).filter(|q| section(*q)).collect();
                let top = core.iter().map(|q| q[1]).fold(0.0, f64::max);
                assert!((top - (0.7 * r + r - 0.3)).abs() < 0.02, "{d}: the core's top {top}");
                // On the bed, two printed lines wide or more; and no face of the core overhangs
                // more than 45°: each row is no wider than the one under it and a step more.
                let row = |y: f64| core.iter().filter(|q| (q[1] - y).abs() < 0.005).count() as f64 * 0.01;
                assert!(row(0.01) >= 0.84, "{d}: {} on the bed", row(0.01));
                for j in 1..300 {
                    let (y0, y1) = (f64::from(j) * 0.01, f64::from(j + 1) * 0.01);
                    if row(y1) > 0.0 {
                        assert!(row(y1) <= row(y0) + 2.0 * 0.01 + 0.021, "{d}: {} at {y1} on {} under it", row(y1), row(y0));
                    }
                }
                assert!(pts.iter().all(|q| q[1] >= -1e-9), "{d}");
                // The clip: a flat ring a millimetre thick, its inside the core's (with the hole
                // compensation), 0.7 mm past the pin outside, its mouth narrower than the core by
                // its grip, so that it opens over it once and holds there.
                let ring = h.sketch(&format!("{clip_name} ring profile")).unwrap();
                let thick = num(&feature(&h, &format!("{clip_name} ring")).args["distance"]);
                let radii: Vec<f64> = along(&ring).iter().map(|q| q[0].hypot(q[1])).collect();
                let (inner, outer) = (radii.iter().copied().fold(f64::INFINITY, f64::min), radii.iter().copied().fold(0.0, f64::max));
                // The mouth's width at a radius `rho`, open along +Y: the chord the ring leaves open
                // round the circle there.
                let open = |rho: f64| {
                    let gap = (-1571..=1571).map(|i| f64::from(i) * 0.001).filter(|&t| outline::clearance(&ring, [rho * t.sin(), rho * t.cos()]) < 0.0).count() as f64 * 0.001;
                    2.0 * rho * (gap / 2.0).sin()
                };
                // At its inside; its ends square to the ring, along its radii, so that it opens out
                // towards the outside and no corner of it is sharper than square (a wall the print
                // check would find thinner than two lines at its tips).
                let (rin, rout) = (inner + 0.01, outer - 0.01);
                let mouth = open(rin) * inner / rin;
                assert!((open(rout) * inner / rout - mouth).abs() < 0.03, "{d}: the mouth's ends are not along the radii: {} at {rout}, {mouth} at the inside", open(rout));
                let core = r - 0.3;
                let clip = crate::entries::arm::PinRetainer::of(d, &crate::entries::Ctx::defaults()).clip().unwrap();
                assert!((thick - 1.0).abs() < 1e-9 && (outer - (r + 0.7)).abs() < 0.01 && inner >= core - 1e-6, "{d}: {thick} {inner} {outer}");
                // The mouth as drawn at the inside: the core's width less the grip, not the
                // compensated inside's.
                assert!((mouth - (2.0 * core - clip.grip)).abs() < 0.03, "{d}: the mouth {mouth} for a {} grip on a {} core", clip.grip, 2.0 * core);
                assert!(outer - inner >= 0.84, "{d}: the ring {} wide", outer - inner);
                // Its grain line gives the strain opening it takes, within what PETG takes once.
                let lines = out["layer_lines"].as_array().unwrap();
                let clip_line = lines.iter().find(|l| l["body"].as_str() == Some(clip_name.as_str())).unwrap_or_else(|| panic!("{d}: no grain line for the clip: {lines:?}"));
                assert!(clip_line.get("weak").is_none_or(|w| w.as_array().is_none_or(Vec::is_empty)), "{d}: {clip_line}");
                let said = format!("opened {} mm over the pin's groove: {} % at its back, of the 2.7 % PETG takes once", crate::entries::mm(clip.grip), (clip.strain * 1000.0).round() / 10.0);
                assert!(clip_line.to_string().contains(&said), "{d}: {clip_line} for {said}");
            }
            Some(want) => {
                assert!(groove.is_none() && !has_clip, "{d}");
                let o = drawn.unwrap_or_else(|| panic!("{d}: no hole"));
                let pts = along(&o);
                let (x0, x1) = pts.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, p| (a.0.min(p[0]), a.1.max(p[0])));
                let across = x1 - x0;
                assert!((across - want).abs() < 0.01, "{d}: {across} {shank}");
                // Its centre 1.5 mm past the rear ear's outer face, at the shank's end less 1.5.
                assert!(((x0 + x1) / 2.0 - (shank - 1.5)).abs() < 0.01, "{d}: {x0} {x1}");
                let side = (r * r - (0.7 * r) * (0.7 * r)).sqrt();
                assert!(side - across / 2.0 >= 0.84 - 1e-9, "{d}: {} beside it", side - across / 2.0);
            }
        }
    }
}

#[test]
fn a_pin_clevis_takes_a_steel_pin_and_the_bore_bearings() {
    let (h, out) = built("arm", json!({"outer": "pin", "bushing": "bearing", "pin": "steel"}));
    // A steel pin is bought: no printed pin part.
    assert_eq!(out["components"], json!(["Lower arm 70", "Arm mount 30"]));
    assert_eq!(out["clevis"]["pin_hole_mm"], json!(3.35));
    // A flanged bearing's seat at each end of the pin's bore.
    let f = features(&h);
    assert!(f.iter().any(|n| n == "Lower arm 70 front seat") && f.iter().any(|n| n == "Lower arm 70 rear seat"), "{f:?}");
}

#[test]
fn arms_refuse_what_cannot_be_printed() {
    assert_eq!(refused("arm", json!({"length": 12})), "length");
    assert_eq!(refused("arm", json!({"thickness": 1})), "thickness");
    assert_eq!(refused("arm", json!({"pin": "screw", "pin_diameter": 2.5})), "pin_diameter");
    assert_eq!(refused("arm", json!({"pin_diameter": 2})), "pin_diameter");
    assert_eq!(refused("arm", json!({"shocks": 6, "length": 40})), "shocks");
}

#[test]
fn an_arm_s_pin_from_the_scale_is_one_its_parts_take() {
    // A printed pin 2.5 mm and up, a steel one 2 and up, a screw an M3 or an M4, and on bearings a
    // flanged bearing's bore: the scale's 2 mm at 1/16 and 3.5 at 1/9 were refused.
    let cases = [
        (10, json!({}), 3.0),
        (8, json!({}), 4.0),
        (16, json!({}), 2.5),
        (16, json!({"pin": "steel"}), 2.0),
        (9, json!({"pin": "screw"}), 3.0),
        (8, json!({"pin": "screw"}), 4.0),
        (9, json!({"bushing": "bearing"}), 3.0),
        (16, json!({"pin": "steel", "bushing": "bearing"}), 3.0),
    ];
    for (n, params, d) in cases {
        let (_, out) = built_at(n, "arm", params.clone());
        let pin = &out["pivot"]["pin"];
        let got = if pin["kind"] == "screw" { pin["size"].as_str().unwrap().trim_start_matches('M').parse().unwrap() } else { num(&pin["diameter_mm"]) };
        assert_eq!(got, d, "1/{n} {params}: {pin}");
    }
    // The rear carrier's pin is the arm's.
    built_at(16, "knuckle", json!({"type": "rear", "pivot": "pin"}));
}

#[test]
fn a_short_arm_s_shock_holes_start_further_in_and_one_from_the_scale_has_room_for_them() {
    // At 1/10 the holes run from 55 % of the arm to 85 %, as before.
    let (_, out) = built("arm", json!({}));
    assert_eq!(out["shock_holes_mm"], json!([38.5, 49.0, 59.5]));
    // At 1/20 the scale's 35 mm arm leaves them too close together from 55 %: they start further
    // in. At 1/28 its 25 mm leaves them too close even from 40 %: the arm is as long as they need.
    for (n, length) in [(20, 35.0), (28, 28.0)] {
        let (_, out) = built_at(n, "arm", json!({}));
        assert_eq!(num(&out["length_mm"]), length, "1/{n}");
        let holes: Vec<f64> = out["shock_holes_mm"].as_array().unwrap().iter().map(num).collect();
        assert_eq!(holes.len(), 3, "1/{n}");
        assert!(holes[0] >= 0.4 * length - 1e-6 && holes[0] < 0.55 * length, "1/{n}: {holes:?}");
        assert!(holes.windows(2).all(|w| w[1] - w[0] >= 4.5 - 1e-6), "1/{n}: {holes:?}");
    }
}

#[test]
fn a_thick_arm_s_cup_is_no_deeper_than_its_ball_stud_lets_it_swing() {
    // The plate stands round the cup, so a thick one raises the cup's top past the knuckle's ball
    // stud's flange: refused, under the thickness.
    assert_eq!(refused("arm", json!({"thickness": 12})), "thickness");
    let mut h = Fake::default();
    let Err(Failure::Input(_, why)) = build(&mut h, "arm", json!({"thickness": 12})) else { panic!() };
    let most: f64 = why.split("at most ").nth(1).unwrap().split(" mm").next().unwrap().parse().unwrap();
    // As thick as it says it may be, the cup lets the stud swing 10° and more, less than a thin
    // plate's, and the reply says so; a layer more is refused.
    let (_, out) = built("arm", json!({"thickness": most}));
    let (raised, thin) = (num(&out["cup"]["misalignment_deg"]), num(&built("arm", json!({})).1["cup"]["misalignment_deg"]));
    assert!(raised >= 10.0 && raised < thin && most > 6.0 && most < 12.0, "{most}: {raised} {thin}");
    assert_eq!(refused("arm", json!({"thickness": most + 0.2})), "thickness");
}

/// The z range a feature's sketch on a plane across its part was extruded through: from the
/// plane, as far as the feature's distance.
fn extruded(h: &Fake, feature_name: &str) -> (f64, f64) {
    let sketch = feature(h, &format!("{feature_name} profile"));
    let z = sketch.args["plane"]["distance"].as_str().map_or(0.0, |d| d.parse().unwrap());
    (z, z + num(&feature(h, feature_name).args["distance"]))
}

#[test]
fn an_arm_swings_through_its_travel_clear_of_its_mount() {
    for params in [
        json!({}),
        json!({"type": "upper"}),
        json!({"type": "trailing"}),
        json!({"outer": "pin", "bushing": "bearing", "pin": "steel"}),
        json!({"pin": "screw", "yaw": 8, "pitch": 4}),
        json!({"yaw": -15, "pitch": 15, "spacing": 40}),
        json!({"type": "trailing", "axle_bearing": "ball", "spacing": 20, "shocks": 1}),
    ] {
        let (h, out) = built("arm", params.clone());
        let arm = out["components"][0].as_str().unwrap().to_string();
        let mount = out["components"][1].as_str().unwrap().to_string();
        // The arm as drawn: a lower or upper arm's plate on its bed and top and its boss along its
        // pin, or a trailing arm's body through its width.
        let mut points: Vec<[f64; 3]> = Vec::new();
        if arm.starts_with("Trailing") {
            let (z0, z1) = extruded(&h, &format!("{arm} arm"));
            for p in along(&h.sketch(&format!("{arm} arm profile")).unwrap()) {
                points.extend([0.0, z1].map(|z| [p[0], p[1], z]));
            }
            assert_eq!(z0, ctx_chamfer());
        } else {
            let (_, top) = extruded(&h, &format!("{arm} plate"));
            for p in along(&h.sketch(&format!("{arm} plate profile")).unwrap()) {
                points.extend([0.0, top].map(|z| [p[0], p[1], z]));
            }
            let boss = feature(&h, &format!("{arm} boss profile"));
            let x0 = num(&boss.args["plane"]["plane"]["origin"][0]);
            let length = num(&feature(&h, &format!("{arm} boss")).args["distance"]);
            for p in along(&omicore::fake::sketch_pieces(&boss.args)) {
                points.extend([x0, x0 + length / 2.0, x0 + length].map(|x| [x, p[0], p[1]]));
            }
        }
        // Into the design, swung about the joint through its limits, then into the mount's frame.
        let (arm_at, mount_at) = (placed_or_home(&h, &arm), placed_or_home(&h, &mount));
        let joint = joints(&h).into_iter().find(|j| j["type"] == json!("revolute")).unwrap().clone();
        let at = |k: usize| [0, 1, 2].map(|i| num(&joint["at"][if k == 0 { "point" } else { "z" }][i]));
        let (pivot, axis) = (at(0), at(1));
        let (least, most) = (num(&joint["limits"][0][0]), num(&joint["limits"][0][1]));
        let base = h.sketch(&format!("{mount} base profile")).unwrap();
        let (_, base_top) = extruded(&h, &format!("{mount} base"));
        let into_mount = mount_at.inverse();
        let mut nearest = f64::INFINITY;
        for k in 0..=60 {
            let turn = (least + (most - least) * f64::from(k) / 60.0).to_radians();
            for p in &points {
                let w = arm_at.point(*p);
                let w = geometry::add(pivot, geometry::rotate(geometry::sub(w, pivot), axis, turn));
                let m = into_mount.point(w);
                if outline::clearance(&base, [m[0], m[1]]) > 0.0 {
                    nearest = nearest.min(m[2] - base_top);
                }
            }
        }
        let gap = settings::Printer::default().gap;
        assert!(nearest >= gap - 0.01, "{params}: the arm comes {nearest} mm from its mount's base, swinging from {least}° to {most}°");
    }
}

#[test]
fn an_arm_swings_clear_of_its_mount_s_ears_however_its_pin_is_turned() {
    // The ears stand square to the grid, the boss's ends square to the pin: turned 15° on bearings
    // (a 4.35 mm boss), the boss's corners reached 1.1 mm past its end along the grid and into the
    // ears, whose gap is 0.3. The ears now stand the gap clear of the arm through its swing.
    let gap = settings::Printer::default().gap;
    for n in [10, 16] {
        for (yaw, pitch) in [(0, 0), (15, 0), (-15, 0), (8, 4), (0, 15), (0, -15), (15, 15), (-15, 15), (15, -15)] {
            for (kind, bushing, outer) in [("lower", "bearing", "cup"), ("lower", "printed", "pin"), ("upper", "bearing", "cup"), ("upper", "printed", "cup")] {
                let params = json!({"type": kind, "bushing": bushing, "outer": outer, "pin": "steel", "yaw": yaw, "pitch": pitch});
                let (h, out) = built_at(n, "arm", params.clone());
                let arm = out["components"][0].as_str().unwrap().to_string();
                let mount = out["components"][1].as_str().unwrap().to_string();
                // The arm as drawn: its plate's outline and inside at its bed, its top and between,
                // and its boss's ends.
                let mut points: Vec<[f64; 3]> = Vec::new();
                let plate = h.sketch(&format!("{arm} plate profile")).unwrap();
                let (_, top) = extruded(&h, &format!("{arm} plate"));
                let mut flat = along(&plate);
                for i in -40..=40 {
                    for j in -20..=30 {
                        let q = [f64::from(i) * 0.5, f64::from(j) * 0.5];
                        if outline::clearance(&plate, q) > 0.0 {
                            flat.push(q);
                        }
                    }
                }
                for p in flat {
                    points.extend((0..=4).map(|k| [p[0], p[1], top * f64::from(k) / 4.0]));
                }
                let boss = feature(&h, &format!("{arm} boss profile"));
                let x0 = num(&boss.args["plane"]["plane"]["origin"][0]);
                let length = num(&feature(&h, &format!("{arm} boss")).args["distance"]);
                for p in along(&omicore::fake::sketch_pieces(&boss.args)) {
                    points.extend([x0, x0 + length].map(|x| [x, p[0], p[1]]));
                }
                // The ears: each one's arch, seen along X, and the face it turns to the arm.
                let ear = |what: &str| {
                    let f = feature(&h, &format!("{mount} {what} profile"));
                    let x = num(&f.args["plane"]["plane"]["origin"][0]);
                    (omicore::fake::sketch_pieces(&f.args), x, x + num(&feature(&h, &format!("{mount} {what}")).args["distance"]))
                };
                let (front, front_x, front_end) = ear("front ear");
                let (rear, rear_start, rear_x) = ear("rear ear");
                // Their buttresses, where the ear has them, over its thickness.
                let buttresses = |what: &str, x0: f64, x1: f64| h.sketch(&format!("{mount} {what} buttresses profile")).map(|b| (b, x0, x1));
                let buttressed: Vec<_> = [buttresses("front ear", front_x, front_end), buttresses("rear ear", rear_start, rear_x)].into_iter().flatten().collect();
                let (arm_at, mount_at) = (placed_or_home(&h, &arm), placed_or_home(&h, &mount));
                let joint = joints(&h).into_iter().find(|j| j["type"] == json!("revolute")).unwrap().clone();
                let at = |k: usize| [0, 1, 2].map(|i| num(&joint["at"][if k == 0 { "point" } else { "z" }][i]));
                let (pivot, axis) = (at(0), at(1));
                let (least, most) = (num(&joint["limits"][0][0]), num(&joint["limits"][0][1]));
                let into_mount = mount_at.inverse();
                // In an ear's arch, seen along X: just above and just below, as a point level with
                // its corners can be counted on either side of them.
                let inside = |arch: &[outline::Piece], m: [f64; 3]| [-1e-6, 1e-6].iter().all(|dz| outline::clearance(arch, [m[1], m[2] + dz]) > 0.0);
                let (mut front_room, mut rear_room) = (f64::INFINITY, f64::INFINITY);
                for k in 0..=60 {
                    let turn = (least + (most - least) * f64::from(k) / 60.0).to_radians();
                    for p in &points {
                        let w = geometry::add(pivot, geometry::rotate(geometry::sub(arm_at.point(*p), pivot), axis, turn));
                        let m = into_mount.point(w);
                        if m[0] > front_x - 1.0 && inside(&front, m) {
                            front_room = front_room.min(front_x - m[0]);
                        }
                        if m[0] < rear_x + 1.0 && inside(&rear, m) {
                            rear_room = rear_room.min(m[0] - rear_x);
                        }
                        // Beside a buttress along X, or over it, the gap clear of it.
                        for (b, x0, x1) in &buttressed {
                            if m[0] > x0 - gap + 0.02 && m[0] < x1 + gap - 0.02 {
                                let depth = outline::clearance(b, [m[1], m[2]]);
                                assert!(depth <= -(gap - 0.02), "1/{n} {params}: the arm comes {} mm into an ear's buttress at {m:?}", depth + gap);
                            }
                        }
                    }
                }
                assert!(front_room.min(rear_room) >= gap - 0.02, "1/{n} {params}: the arm comes {front_room} mm from its front ear and {rear_room} from its rear one");
                // Square to the grid, the ears stand as far apart as the boss is long and the gap.
                if yaw == 0 && pitch == 0 {
                    assert!((front_x - rear_x - length - 2.0 * gap).abs() < 1e-6, "1/{n} {params}");
                }
            }
        }
    }
}

/// The bed chamfer of a design without settings.
fn ctx_chamfer() -> f64 {
    entries::Ctx::defaults().bed_chamfer()
}

/// Where a component's first placement puts it: where it was made when it was not moved.
fn placed_or_home(h: &Fake, name: &str) -> model::Place {
    let c = h.comps.iter().find(|c| c.name == name).unwrap_or_else(|| panic!("no component {name}"));
    match h.placement(c.placed[0].0) {
        Some(_) => placed(h, name),
        None => model::Place::HOME,
    }
}

// ---- knuckles ------------------------------------------------------------------------------------

#[test]
fn a_knuckle_gives_its_scrub_radius_and_trail() {
    let (h, out) = built("knuckle", json!({}));
    assert_eq!(out["components"], json!(["Knuckle left", "Stub axle 5 x 20.2", "Ball stud 6"]));
    // 10° of caster and no KPI: the trail is r tan 10°, the scrub the wheel's offset.
    assert!((num(&out["trail_mm"]) - 42.5 * 10f64.to_radians().tan()).abs() < 0.01, "{}", out["trail_mm"]);
    assert_eq!(out["scrub_radius_mm"], out["kingpin_offset_mm"]);
    // KPI takes r tan λ off the scrub.
    let (_, kpi) = built("knuckle", json!({"kpi": 8}));
    let d = num(&kpi["kingpin_offset_mm"]);
    assert!((num(&kpi["scrub_radius_mm"]) - (d - 42.5 * 8f64.to_radians().tan())).abs() < 0.01, "{kpi}");
    // The stub is pressed in (5 + 0.2 − 0.05) and the knuckle steers ±30° about its axis.
    assert_eq!(out["axle"]["hole_mm"], json!(5.15));
    let axis = joints(&h).into_iter().find(|j| j["type"] == json!("revolute")).unwrap();
    assert_eq!(axis["limits"], json!([[-30.0, 30.0]]));
    // Three ball studs: top, bottom and the steering arm's, one part placed three times.
    assert_eq!(h.comps.iter().find(|c| c.name == "Ball stud 6").unwrap().placed.len(), 3);
}

#[test]
fn a_right_knuckle_is_the_left_one_mirrored() {
    let (_, left) = built("knuckle", json!({"kpi": 6}));
    let (_, right) = built("knuckle", json!({"kpi": 6, "side": "right"}));
    assert_eq!(right["components"][0], json!("Knuckle right"));
    let (l, r) = (&left["wheel"]["centre_mm"], &right["wheel"]["centre_mm"]);
    assert_eq!((num(&l[0]), num(&l[1]), num(&l[2])), (num(&r[0]), -num(&r[1]), num(&r[2])));
    assert_eq!(left["scrub_radius_mm"], right["scrub_radius_mm"]);
    let (la, ra) = (&left["steering_arm"]["ball_mm"], &right["steering_arm"]["ball_mm"]);
    assert!((num(&la[1]) + num(&ra[1])).abs() < 1e-6 && (num(&la[0]) - num(&ra[0])).abs() < 1e-6, "{la} {ra}");
}

#[test]
fn bearing_seats_are_a_press_fit_and_the_axle_passes_clear() {
    let (h, out) = built("knuckle", json!({"axle": "bearings"}));
    assert_eq!(out["axle"]["bearing"], json!("MR115"));
    assert_eq!(out["axle"]["seat_mm"], json!(11.15));
    assert_eq!(out["axle"]["bore_mm"], json!(5.75));
    assert!(features(&h).iter().any(|f| f.ends_with("axle seats")));
    assert!(out["hardware"].as_array().unwrap().iter().any(|l| l.as_str().unwrap().contains("MR115")));
}

#[test]
fn a_kingpin_knuckle_turns_in_its_c_hub() {
    let (h, out) = built("knuckle", json!({"pivot": "kingpin"}));
    // The printed kingpin, 3 mm across, too thin for a retainer's hole, has a 3 mm end past the
    // bottom jaw (as main's 34.8 mm had) with a groove for a printed C-clip, and the clip beside it:
    // nothing to warn of.
    assert_eq!(out["components"], json!(["Knuckle left", "C-hub left", "Kingpin 3 x 34.8", "Pin clip 3", "Stub axle 5 x 21", "Ball stud 6"]));
    assert!(out["warnings"].as_array().into_iter().flatten().filter_map(Value::as_str).all(|w| !w.starts_with("the kingpin is a printed pin")), "{}", out["warnings"]);
    assert!(out["hardware"].as_array().unwrap().iter().filter_map(Value::as_str).any(|l| l.contains("printed C-clip")), "{}", out["hardware"]);
    // The C-hub holds the pin snug; the knuckle turns on it sliding.
    assert_eq!(out["c_hub"]["kingpin_hole_mm"], json!(3.35));
    assert_eq!(out["c_hub"]["pin_bore_mm"], json!(3.55));
    assert_eq!(h.print_faces.len(), 6);
}

/// A custom plane's origin and directions, as a sketch's feature gives them.
/// The height of a sketch on a plane across Z.
fn custom_plane_z(h: &Fake, sketch: &str) -> f64 {
    let args = &feature(h, sketch).args["plane"];
    if args["plane"].is_object() { num(&args["plane"]["origin"][2]) } else { args["distance"].as_str().map_or(0.0, |d| d.parse().unwrap()) }
}

/// A body extruded from a sketch on a custom plane: whether a point lies in it, its plane's x and
/// y in the sketch's coordinates and its depth along the plane's normal, and the points of its
/// sides every quarter millimetre through its depth.
use crate::geometry::{add, cross, dot, scale, sub};
struct Prism {
    origin: [f64; 3],
    x: [f64; 3],
    y: [f64; 3],
    n: [f64; 3],
    depth: f64,
    outline: Vec<outline::Piece>,
}

impl Prism {
    fn of(h: &Fake, name: &str) -> Option<Prism> {
        let outline = h.sketch(&format!("{name} profile"))?;
        let (origin, x, y) = custom_plane(h, &format!("{name} profile"));
        let depth = num(&feature(h, name).args["distance"]);
        Some(Prism { origin, x, y, n: cross(x, y), depth, outline })
    }

    fn local(&self, p: [f64; 3]) -> ([f64; 2], f64) {
        let r = sub(p, self.origin);
        ([dot(r, self.x), dot(r, self.y)], dot(r, self.n))
    }

    fn holds(&self, p: [f64; 3]) -> bool {
        let (q, d) = self.local(p);
        d > 1e-6 && d < self.depth - 1e-6 && outline::clearance(&self.outline, q) > 1e-6
    }

    fn sides(&self) -> Vec<[f64; 3]> {
        let n = (self.depth / 0.25).ceil().max(1.0) as i32;
        along(&self.outline)
            .iter()
            .flat_map(|q| (0..=n).map(move |i| add(add(self.origin, add(scale(self.x, q[0]), scale(self.y, q[1]))), scale(self.n, self.depth * f64::from(i) / f64::from(n)))))
            .collect()
    }
}

fn custom_plane(h: &Fake, sketch: &str) -> ([f64; 3], [f64; 3], [f64; 3]) {
    let p = &feature(h, sketch).args["plane"]["plane"];
    let v = |k: &str| [0, 1, 2].map(|i| num(&p[k][i]));
    (v("origin"), v("x_dir"), v("y_dir"))
}

#[test]
fn a_c_hub_s_top_jaw_is_winged_away_from_the_steering_arm_clear_of_its_ball_and_tie_rod_to_either_lock() {
    // Measured on the sketches drawn. The wing stands on the side across the kingpin away from the
    // steering arm, in the top jaw's thickness, on the spine or its foot. Seen along the kingpin,
    // its width at each height over the spine added to the jaw's, the kingpin's push at its holes'
    // centre: in the printer's material s · k · lever / (lever − z) at the least, k the width over
    // the plain jaw's. The arm's ball, its stud, the tie rod's cup and its shank as the ball joint
    // makes a steering link (snap, snug), the rod running level in towards the car's middle, are
    // turned about the kingpin to either lock: every point of the wing and its foot stays the
    // printer's gap from them, and from the wheel: OmiWheels' buggy wheel (a 55.9 mm bead seat, a
    // 30 mm rim with 1.4 mm walls, a 35 mm tire, at 1/10) for the knuckle's wheel diameter, at its
    // offset, turned with the knuckle. The foot runs along the kingpin from the jaw at least as far
    // as it reaches out from the spine. Every scale and material, both sides, the tie rod behind
    // and in front.
    use crate::entries::{knuckle, Ctx};
    use crate::schema::Params;
    use geometry::{add, cross, dot, norm, rotate, scale, sub};
    let mut cases = Vec::new();
    for n in [8, 10, 12, 16, 18, 24, 28] {
        for material in ["PLA", "PETG", "ASA"] {
            for steer in ["behind", "front"] {
                for side in ["left", "right"] {
                    cases.push((n, json!({"pivot": "kingpin", "steer": steer, "side": side}), material));
                }
            }
        }
    }
    for params in [
        json!({"pivot": "kingpin", "lock": 45, "caster": 30, "kpi": 15}),
        json!({"pivot": "kingpin", "lock": 45, "kpi": 15, "steer": "front", "side": "right"}),
        json!({"pivot": "kingpin", "arm": 20}),
        json!({"pivot": "kingpin", "lock": 20}),
        json!({"pivot": "kingpin", "arm": 30, "beta": 50, "steer": "front", "lock": 40}),
        json!({"pivot": "kingpin", "beta": 60, "lock": 45}),
        json!({"pivot": "kingpin", "beta": -30, "lock": 45}),
    ] {
        cases.push((10, params, "PETG"));
    }
    cases.push((10, json!({"pivot": "kingpin"}), "TPU"));
    let mut weak = Vec::new();
    let mut feet = Vec::new();
    let mut labels = Vec::new();
    for (n, params, material) in cases {
        let mut h = Fake::default();
        h.set_param("omi_scale", &n.to_string(), "");
        h.set_param("print_material", material, "");
        let out = build(&mut h, "knuckle", params.clone()).unwrap();
        let label = format!("1/{n} {params} {material}");
        labels.push(label.clone());
        let ctx = Ctx::read(&mut h).unwrap();
        let k = knuckle::plan(&Params::check(&knuckle::entry(), &params).unwrap(), &ctx).unwrap();
        let share = omicore::grain::across(material).map_or(1.0, |a| a.0);
        let (kn, hub) = (out["components"][0].as_str().unwrap().to_string(), out["components"][1].as_str().unwrap().to_string());
        let (verdict, line) = grain_line(&out, "C-hub", "the top jaw, pushed at the kingpin along it and across it:");
        // The jaws and the spine as drawn, in the C-hub's frame: the jaws' sides every quarter
        // millimetre up to their tops, and their tops; the spine's sides, and its top every half
        // millimetre. None of them comes within the print gap of the arm's parts through the lock.
        {
            let jaws = h.sketch(&format!("{hub} jaws profile")).unwrap();
            let spine = h.sketch(&format!("{hub} spine profile")).unwrap();
            let jaw_top = num(&feature(&h, &format!("{hub} jaws")).args["distance"]);
            // Their edges every quarter millimetre ([`along`]).
            let rim = along;
            let fill = |o: &omicore::outline::Outline, step: f64| -> Vec<[f64; 2]> {
                let pts = along(o);
                let (x0, x1) = pts.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, p| (a.0.min(p[0]), a.1.max(p[0])));
                let (y0, y1) = pts.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, p| (a.0.min(p[1]), a.1.max(p[1])));
                let (nx, ny) = (((x1 - x0) / step).ceil() as i32, ((y1 - y0) / step).ceil() as i32);
                (0..=nx).flat_map(|i| (0..=ny).map(move |j| [x0 + f64::from(i) * step, y0 + f64::from(j) * step])).filter(|p| outline::clearance(o, *p) >= 0.0).collect()
            };
            let mut points = Vec::new();
            let n = (jaw_top / 0.25).ceil() as i32;
            for p in rim(&jaws) {
                points.extend((0..=n).map(|i| [p[0], p[1], jaw_top * f64::from(i) / f64::from(n)]));
            }
            points.extend(fill(&jaws, 0.25).into_iter().map(|p| [p[0], p[1], jaw_top]));
            for p in rim(&spine) {
                points.extend((0..=8).map(|i| [p[0], p[1], 4.0 * f64::from(i) / 8.0]));
            }
            points.extend(fill(&spine, 0.5).into_iter().map(|p| [p[0], p[1], 4.0]));
            // The relief on the arm's side: what it cuts is not there, and its faces within the
            // jaws and the spine are; the top jaw's leg set over on the other side is.
            let relief = Prism::of(&h, &format!("{hub} relief"));
            assert_eq!(relief.is_some(), k.relief.is_some(), "{label}");
            // The collar kept round the camber stud's seat, where the relief would cut within three
            // lines of it: its side and its top are the C-hub's.
            let collar = Prism::of(&h, &format!("{hub} stud collar"));
            assert_eq!(collar.is_some(), k.relief.as_ref().is_some_and(|r| r.collar.is_some()), "{label}");
            if let Some(r) = &relief {
                points.retain(|p| !r.holds(*p));
                let solid = |p: &[f64; 3]| (p[2] <= jaw_top + 1e-6 && outline::clearance(&jaws, [p[0], p[1]]) >= -1e-6) || (p[2] <= 4.0 + 1e-6 && outline::clearance(&spine, [p[0], p[1]]) >= -1e-6);
                points.extend(r.sides().into_iter().filter(|p| p[2] >= -1e-6 && solid(p)));
                if let Some(c) = &collar {
                    points.extend(c.sides());
                    let (o, ring) = (c.origin, outline::clearance(&c.outline, [0.0, 0.0]));
                    let n = (ring / 0.25).ceil() as i32;
                    for i in -n..=n {
                        for j in -n..=n {
                            let (x, y) = (ring * f64::from(i) / f64::from(n), ring * f64::from(j) / f64::from(n));
                            if x.hypot(y) <= ring {
                                points.push([o[0] + x, o[1] + y, c.depth]);
                            }
                        }
                    }
                }
                // The seat's wall through the spine: how far round its hole all is the C-hub's (in
                // the spine, not cut by the relief or kept by the collar), every 5° and every
                // millimetre up: three printed lines or more, the lock limited where the relief
                // for it would cut nearer. The reply gives how far the seat is moved.
                let seat = h.sketch(&format!("{hub} stud seat profile")).unwrap();
                let pts = corners_of(&seat);
                let so = pts.iter().fold([0.0, 0.0], |a, p| [a[0] + p[0] / pts.len() as f64, a[1] + p[1] / pts.len() as f64]);
                let sr = outline::clearance(&seat, so);
                let held = |w: f64| {
                    (0..72).all(|i| {
                        let t = std::f64::consts::TAU * f64::from(i) / 72.0;
                        [0.5, 1.5, 2.5, 3.5, 3.95].iter().all(|&z| {
                            let p = [so[0] + (sr + w) * t.cos(), so[1] + (sr + w) * t.sin(), z];
                            outline::clearance(&spine, [p[0], p[1]]) >= 0.0 && (!r.holds(p) || collar.as_ref().is_some_and(|c| c.holds(p)))
                        })
                    })
                };
                let lines = 3.0 * ctx.printer.line;
                let wall = (0..=((lines / 0.01).round() as i32)).map(|i| f64::from(i) * 0.01).take_while(|&w| held(w)).last().unwrap_or(0.0);
                assert!(wall >= lines - 0.02, "{label}: the camber stud's seat keeps {wall:.2} mm of wall round it");
                let moved = k.relief.as_ref().map_or(0.0, |r| r.seat_across.abs());
                assert_eq!(out["c_hub"].get("camber_stud_seat_moved_mm").map(num), (moved > 0.0).then_some((moved * 1e6).round() / 1e6), "{label}");
            }
            if let Some(set) = Prism::of(&h, &format!("{hub} jaw set over")) {
                points.extend(set.sides().into_iter().filter(|p| relief.as_ref().is_none_or(|r| !r.holds(*p))));
            }
            let nearest = steered_nearest(&h, &out, &k, &ctx, &kn, &hub, &points);
            // An arm from the scale is as long as clears them, at every scale with the tie rod
            // behind and in front; one given is kept, and where no length up to the form's most
            // clears, the one that comes least near; the reply warns where they do not clear, and
            // the knuckle's joint turns only as far as they do, which is measured clear here.
            let noted = out["warnings"].as_array().into_iter().flatten().filter_map(Value::as_str).find(|n| n.starts_with("the tie rod's cup or the tie rod comes "));
            assert_eq!(noted.is_some(), k.clear_lock.is_some(), "{label}: {noted:?}");
            if let Some(clear) = k.clear_lock {
                let limits = h.args("joint.as_built").into_iter().find(|j| j["type"] == "revolute").map(|j| j["limits"].clone()).unwrap();
                assert!(limits == json!([[-clear, clear]]) && clear < k.lock, "{label}: {limits} for {clear}");
                let said = if clear > 0.0 { format!("it is clear to {clear}° each way") } else { "it is not clear even straight on, and the knuckle's joint is held straight".to_string() };
                assert!(noted.unwrap().contains(&said), "{label}: {noted:?}");
                let mut within = k.clone();
                within.lock = clear;
                let inside = steered_nearest(&h, &out, &within, &ctx, &kn, &hub, &points);
                assert!(inside.0 >= ctx.printer.gap - 0.05, "{label}: {:.2} from {} at {:.1}°, inside the {clear}° it is said clear to", inside.0, inside.2, inside.1);
            }
            let default = params.as_object().unwrap().keys().all(|key| ["pivot", "steer", "side"].contains(&key.as_str()));
            assert!(!default || noted.is_none(), "{label}: {noted:?}");
            if noted.is_none() {
                assert!(nearest.0 >= ctx.printer.gap - 0.05, "{label}: the C-hub's jaws or spine come {:.2} from {} at {:.1}° (lock {})", nearest.0, nearest.2, nearest.1, k.lock);
            } else {
                // Measured here within the gap too, and inside where the reply says into: the
                // depths differ, the cup here measured from its side only.
                // Where the reply finds it not so near but not sure of the gap between its points
                // and poses, nearer than the gap and that margin.
                let note = noted.unwrap();
                let into = note.contains(" mm into ");
                if note.contains("not sure of the") {
                    let (said, wants) = (number_after(note, "comes "), number_after(note, "which wants "));
                    assert!(said >= ctx.printer.gap && said < wants && nearest.0 < wants + 0.05, "{label}: {noted:?}, measured {:.2}", nearest.0);
                } else {
                    assert!(nearest.0 < ctx.printer.gap && (!into || nearest.0 < 0.0), "{label}: {noted:?}, measured {:.2}", nearest.0);
                }
            }
        }
        let wings = h.sketch(&format!("{hub} wing profile"));
        let relief = Prism::of(&h, &format!("{hub} relief"));
        if share >= 1.0 || (wings.is_none() && relief.is_none()) {
            if share >= 1.0 {
                // In TPU nothing is weak across its layers, but a section short of the plain jaw's
                // (the relief's bite the set-over and the thickening do not make up) is short
                // along them too (#93).
                if relief.is_some() && line.contains("short of its load") {
                    let said = number_after(&line, "carries across its layers ");
                    assert!(said < 1.0 && verdict == "weak", "{label}: {verdict}: {line}");
                    weak.push((label.clone(), said, false));
                } else {
                    assert_eq!(verdict, "strong", "{label}: {line}");
                }
            } else {
                let said = number_after(&line, "carries across its layers ");
                assert!((said + 0.005 - share).abs() < 0.01 && verdict == "weak", "{label}: no wing, {verdict}: {line}");
                weak.push((label.clone(), share, false));
            }
            continue;
        }
        // The jaws as drawn on the bed: their width across the kingpin.
        let jaws = h.sketch(&format!("{hub} jaws profile")).unwrap();
        let w = num(&out["c_hub"]["kingpin_hole_mm"]) * 1.42 + 4.0;
        // The kingpin's axis, at its holes' sketch: its point and its way, in the C-hub's frame.
        let (axis, ax, ay) = custom_plane(&h, &format!("{hub} kingpin holes profile"));
        let way = cross(ax, ay);
        let lever = axis[2] - 4.0;
        // The wing's plane, on the top jaw's outer face; with no wing, the relief's, drawn across
        // the kingpin as the wing's is, moved along it to where the top jaw starts: of the jaws'
        // stretches along it, the one the relief reaches furthest into.
        let thick = 3.6;
        let (origin, x, y) = match (&wings, &relief) {
            (Some(_), _) => {
                assert!((num(&feature(&h, &format!("{hub} wing")).args["distance"]) - thick).abs() < 1e-9, "{label}");
                custom_plane(&h, &format!("{hub} wing profile"))
            }
            (None, Some(r)) => {
                let n = cross(r.x, r.y);
                let inside = |d: f64| outline::clearance(&jaws, [r.origin[0] + n[0] * d, r.origin[1] + n[1] * d]) > 0.0;
                let mut stretches: Vec<(f64, f64)> = Vec::new();
                for i in -8000..8000 {
                    let d = f64::from(i) * 0.005;
                    if inside(d) {
                        match stretches.last_mut() {
                            Some(s) if (d - s.1) < 0.006 => s.1 = d,
                            _ => stretches.push((d, d)),
                        }
                    }
                }
                let into = |s: &(f64, f64)| (s.1.min(r.depth) - s.0.max(0.0)).max(0.0);
                let top = stretches.iter().copied().max_by(|a, b| into(a).total_cmp(&into(b))).unwrap();
                assert!(into(&top) > 0.0 && (top.1 - top.0 - thick).abs() < 0.03, "{label}: the jaws along the kingpin {stretches:?}");
                (add(r.origin, scale(n, top.0 - 0.0025)), r.x, r.y)
            }
            (None, None) => unreachable!(),
        };
        let nrm = cross(x, y);
        // In the top jaw's thickness along the kingpin.
        let at = |d: f64| outline::clearance(&jaws, [origin[0] + nrm[0] * d, origin[1] + nrm[1] * d]);
        assert!(at(0.0).abs() < 0.02 && at(thick).abs() < 0.02 && at(thick / 2.0) > 1.7, "{label}: {} {} {}", at(0.0), at(thick / 2.0), at(thick));
        // The relief and the set-over, drawn on planes across the kingpin as the wing's is: the
        // section at a height over the spine, in the middle of the jaw's thickness, the jaw, the
        // wing and the set-over less the relief.
        let set = Prism::of(&h, &format!("{hub} jaw set over"));
        for prism in relief.iter().chain(set.iter()) {
            assert!(dot(prism.x, x) > 1.0 - 1e-9 && dot(prism.y, y) > 1.0 - 1e-9 && dot(sub(prism.origin, origin), x).abs() < 0.01, "{label}: drawn across the kingpin as the wing is");
        }
        // The jaw's back, on its outer face along the kingpin, drawn across it as the wing is.
        let back = Prism::of(&h, &format!("{hub} jaw back"));
        if let Some(b) = &back {
            assert!(dot(b.x, x) > 1.0 - 1e-9 && dot(b.y, y) > 1.0 - 1e-9 && dot(sub(b.origin, origin), x).abs() < 0.01, "{label}: the back drawn across the kingpin as the wing is");
        }
        // Across the kingpin at a height over the spine, through `mid`, where `held` holds less the
        // relief: from where to where, all held between.
        let span = |mid: [f64; 3], z: f64, held: &dyn Fn(f64, f64, [f64; 3]) -> bool| -> Option<(f64, f64)> {
            let cells: Vec<f64> = (-2500..2500)
                .map(|i| f64::from(i) * 0.02 + 0.01)
                .filter(|&u| {
                    let p = add(mid, add(scale(x, u), scale(y, 4.0 + z)));
                    held(u, z, p) && !relief.as_ref().is_some_and(|r| r.holds(p))
                })
                .collect();
            let (lo, hi) = (cells.first()? - 0.01, cells.last()? + 0.01);
            assert!((cells.len() as f64 * 0.02 - (hi - lo)).abs() < 0.03, "{label}: held in pieces at {z}");
            Some((lo, hi))
        };
        // Pieces from `a` to `b` along the kingpin (from the wing's plane, on the jaw's outer face,
        // inwards), cut where the relief starts or ends: the section is measured in the middle of
        // each.
        let pieces = |a: f64, b: f64| -> Vec<(f64, f64)> {
            let mut cuts = vec![a, b];
            if let Some(r) = &relief {
                let d0 = dot(sub(r.origin, origin), nrm);
                cuts.extend([d0, d0 + dot(r.n, nrm) * r.depth].into_iter().filter(|&c| c > a + 1e-6 && c < b - 1e-6));
            }
            cuts.sort_by(f64::total_cmp);
            cuts.windows(2).map(|c| (c[0], c[1])).collect()
        };
        let in_jaw = |u: f64, z: f64, p: [f64; 3]| u.abs() < w / 2.0 || wings.as_ref().is_some_and(|o| outline::clearance(o, [u, 4.0 + z]) > 0.0) || set.as_ref().is_some_and(|s| s.holds(p));
        // Its section: the jaw's, and the back's beside it along the kingpin, bent along the kingpin
        // and across it against the plain jaw's, as the reply rates it.
        let (pu, pv) = (w * thick * thick / 6.0, thick * w * w / 6.0);
        // Every hundredth of the lever, and either side of each corner of the wing, the set-over,
        // the back and the relief, where the section changes its way.
        let corners: Vec<f64> = [wings.as_ref(), set.as_ref().map(|s| &s.outline), back.as_ref().map(|b| &b.outline), relief.as_ref().map(|r| &r.outline)]
            .into_iter()
            .flatten()
            .flat_map(|o| corners_of(o).into_iter().map(|q| q[1] - 4.0).collect::<Vec<_>>())
            .flat_map(|z| [z - 0.001, z + 0.001])
            .filter(|&z| z > 0.0 && z < lever)
            .collect();
        let least = (0..100)
            .map(|i| lever * f64::from(i) / 100.0 + 0.005)
            .chain(corners)
            .map(|z| {
                let mut rects = Vec::new();
                for (a, b) in pieces(0.0, thick) {
                    if let Some((lo, hi)) = span(add(origin, scale(nrm, (a + b) / 2.0)), z, &in_jaw) {
                        rects.push([a, b, lo, hi]);
                    }
                }
                if let Some(bk) = &back {
                    // On the jaw's outer face, where the wing's plane lies: the other way along it.
                    for (a, b) in pieces(-(bk.depth - 0.01), 0.0) {
                        if let Some((lo, hi)) = span(add(origin, scale(nrm, (a + b) / 2.0)), z, &|_, _, p| bk.holds(p)) {
                            rects.push([a, b, lo, hi]);
                        }
                    }
                }
                let (zu, zv) = crate::entries::knuckle::section_moduli(&rects);
                share * (zu / pu).min(zv / pv) * lever / (lever - z)
            })
            .fold(f64::INFINITY, f64::min);
        // Said to the hundredth below: what it stands for is said + 0.005, give or take 0.005.
        let said = number_after(&line, "carries across its layers ");
        assert!((said + 0.005 - least).abs() < 0.02, "{label}: {said} said, {least} measured: {line}");
        // Not winged: rated by its section, the jaw less the relief, and nothing more drawn.
        let Some(wings) = wings else {
            assert!(set.is_none() && back.is_none() && line.contains("not winged") && verdict == if least >= 0.995 { "strong" } else { "weak" }, "{label}: {verdict}: {line}");
            if least < 0.995 {
                weak.push((label.clone(), least, false));
            }
            continue;
        };
        assert_eq!(verdict == "mitigated", least >= 0.995, "{label}: {least} {verdict}: {line}");
        if least < 0.995 {
            weak.push((label.clone(), least, true));
        }
        // On one side of the jaw only.
        let us: Vec<f64> = along(&wings).iter().map(|p| p[0]).collect();
        let (umin, umax) = (us.iter().copied().fold(f64::INFINITY, f64::min), us.iter().copied().fold(f64::NEG_INFINITY, f64::max));
        assert!(umin > -0.02 || umax < 0.02, "{label}: the wing spans {umin} to {umax}");
        let width = |z: f64| (-2500..2500).filter(|i| outline::clearance(&wings, [f64::from(*i) * 0.02, 4.0 + z]) > 0.0).count() as f64 * 0.02;
        let top = along(&wings).iter().map(|p| p[1]).fold(0.0, f64::max);
        assert!(top < axis[2] - 2.0 && width(0.0) <= 3.0 * w + 0.04, "{label}: {top} {}", width(0.0));
        // The wing's points, every quarter millimetre, through its thickness, in the C-hub's frame;
        // where it meets the spine's top, every point is over the spine or the wing's foot.
        let spine = h.sketch(&format!("{hub} spine profile")).unwrap();
        let foot = h.sketch(&format!("{hub} wing foot profile"));
        let mut points = Vec::new();
        for i in -200..=200 {
            for j in 0..=80 {
                let (u, v) = (f64::from(i) * 0.25 + 0.013, f64::from(j) * 0.25 + 3.99);
                if outline::clearance(&wings, [u, v]) <= 0.0 {
                    continue;
                }
                for d in 0..=6 {
                    let p = add(add(origin, add(scale(x, u), scale(y, v))), scale(nrm, 0.02 + (thick - 0.04) * f64::from(d) / 6.0));
                    if j == 0 {
                        let held = outline::clearance(&spine, [p[0], p[1]]) > 0.0 || foot.as_ref().is_some_and(|f| outline::clearance(f, [p[0], p[1]]) > 0.0);
                        assert!(held || outline::clearance(&jaws, [p[0], p[1]]) > 0.0, "{label}: the wing's root at {p:?} stands off the spine");
                    }
                    points.push(p);
                }
            }
        }
        // The set-over's sides where it stands out of the plain jaw (where it sets over nothing,
        // they are the jaw's own side, which the wing does not move).
        if let Some(s) = &set {
            points.extend(s.sides().into_iter().filter(|p| relief.as_ref().is_none_or(|r| !r.holds(*p)) && outline::clearance(&jaws, [p[0], p[1]]) < -0.01));
        }
        if let Some(f) = &foot {
            // Along the kingpin at least as long as it reaches out past the spine's side (a
            // millimetre inside it), and the jaw's thickness at the least.
            let pts = along(f);
            let flat = |v: [f64; 3]| {
                let l = v[0].hypot(v[1]);
                [v[0] / l, v[1] / l]
            };
            let wu = flat(way);
            let span = |d: [f64; 2]| {
                let t: Vec<f64> = pts.iter().map(|p| p[0] * d[0] + p[1] * d[1]).collect();
                t.iter().copied().fold(f64::NEG_INFINITY, f64::max) - t.iter().copied().fold(f64::INFINITY, f64::min)
            };
            let (long, wide) = (span(wu), span([-wu[1], wu[0]]));
            assert!(long >= (wide - 1.0).max(3.6) - 0.06, "{label}: the foot is {long} along the kingpin and reaches {wide}");
            feet.push((label.clone(), long));
            let (x0, x1) = pts.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, p| (a.0.min(p[0]), a.1.max(p[0])));
            let (y0, y1) = pts.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, p| (a.0.min(p[1]), a.1.max(p[1])));
            for i in 0..=40 {
                for j in 0..=40 {
                    let p = [x0 + (x1 - x0) * f64::from(i) / 40.0, y0 + (y1 - y0) * f64::from(j) / 40.0];
                    if outline::clearance(f, p) > 0.0 {
                        // Its top, halfway down and on the bed.
                        points.extend([4.0, 2.0, 0.0].map(|z| [p[0], p[1], z]));
                    }
                }
            }
        }
        // The C-hub's frame in the world, and the arm's ball stud in it.
        let chub = placed(&h, &hub);
        let world: Vec<[f64; 3]> = points.iter().map(|p| chub.point(*p)).collect();
        let (pin, kway) = (chub.point(axis), chub.direction(way));
        let g = ctx.printer.gap;
        let steps = (k.lock.ceil() as i32) * 2;
        let nearest = steered_nearest(&h, &out, &k, &ctx, &kn, &hub, &points);
        assert!(nearest.0 >= g - 0.05, "{label}: the wing comes {:.2} from {} at {:.1}° (lock {})", nearest.0, nearest.2, nearest.1, k.lock);
        // The wheel, turned with the knuckle about the kingpin: no point of the wing or its foot
        // inside its rim's barrel, its tire, or its hub's face and all outboard of it.
        let knp = placed(&h, &kn);
        let f = k.wheel / 85.0;
        let axle = knp.direction(k.axle_dir());
        let centre = knp.point(add(k.q(), scale(k.axle_dir(), k.wheel_offset())));
        let (barrel, bead, tire) = (55.9 / 2.0 * f - 1.4, 55.9 / 2.0 * f, k.wheel / 2.0);
        let (rim, tread) = (15.0 * f, 17.5 * f);
        for s in -steps..=steps {
            let turn = (k.lock * f64::from(s) / f64::from(steps)).to_radians();
            let (c, a) = (add(pin, rotate(sub(centre, pin), kway, turn)), rotate(axle, kway, turn));
            for p in &world {
                let rel = sub(*p, c);
                let x = dot(rel, a);
                let r = norm(sub(rel, scale(a, x)));
                // Within the gap by more than the 0.05 mm the knuckle's own points and degree
                // steps leave, on every bound.
                let inside = (x.abs() < rim + g - 0.05 && r > barrel - g + 0.05 && r < tire + g - 0.05)
                    || (x.abs() < tread + g - 0.05 && r > bead - g + 0.05 && r < tire + g - 0.05)
                    || (x > k.offset - g + 0.05 && x < tread.max(k.offset) + g - 0.05 && r < tire + g - 0.05);
                assert!(!inside, "{label}: the wing meets the wheel at {:.1}°: {x:.2} along its axle from its middle, {r:.2} out", turn.to_degrees());
            }
        }
        if verdict == "weak" {
            assert!(line.contains("as far out as its foot can run") || line.contains("the tie rod and the wheel through the lock"), "{label}: {line}");
        }
    }
    assert!(feet.iter().any(|(_, l)| *l > 3.7), "{feet:?}");
    // Short where the wheel, the steering arm's ball or the tie rod leave no room, or where the
    // wing would reach further than the spine has room for its foot: pinned at 1/10, and every
    // short one says which. With the tie rod behind, the relief on the arm's side bites the leg
    // low down; the wing, the set-over and the leg thickened along the kingpin
    // make it up in PLA and PETG, and in ASA to 0.78 (0.48 before them). With no wing, the jaw
    // less the relief: in PETG at a 60° arm angle and a 45° lock it would carry 0.46, and the lock is
    // limited instead, the search stopping on its work at its ladder's bottom rung (5°), where the
    // relief leaves the jaw as it is sized.
    let expected = [
        (r#"1/10 {"pivot":"kingpin","side":"left","steer":"behind"} PETG"#, None),
        (r#"1/10 {"pivot":"kingpin","side":"left","steer":"front"} PETG"#, None),
        (r#"1/10 {"pivot":"kingpin","side":"left","steer":"behind"} PLA"#, None),
        (r#"1/10 {"pivot":"kingpin","side":"left","steer":"behind"} ASA"#, Some(0.785)),
        (r#"1/10 {"pivot":"kingpin","side":"left","steer":"front"} ASA"#, None),
        (r#"1/10 {"caster":30,"kpi":15,"lock":45,"pivot":"kingpin"} PETG"#, None),
        (r#"1/10 {"beta":60,"lock":45,"pivot":"kingpin"} PETG"#, None),
    ];
    for (want, number) in expected {
        assert!(labels.iter().any(|l| l == want), "{want}: not built");
        let got = weak.iter().find(|(label, ..)| label == want);
        match (got, number) {
            (Some((_, times, _)), Some(n)) => assert!((times - n).abs() < 0.005, "{want}: {times}, not {n}"),
            (None, None) => {}
            _ => panic!("{want}: {got:?}, not {number:?}"),
        }
    }
}

#[test]
fn a_rear_carrier_does_not_steer() {
    let (h, out) = built("knuckle", json!({"type": "rear", "pivot": "pin"}));
    assert_eq!(out["components"], json!(["Hub carrier left", "Stub axle 5 x 14.8", "Ball stud 6"]));
    assert_eq!(kinds(&h, "revolute"), 0);
    assert_eq!(out["hinge_pin"]["bore_mm"], json!(3.55));
}

#[test]
fn knuckles_refuse_what_cannot_steer_or_be_printed() {
    assert_eq!(refused("knuckle", json!({"pivot": "pin"})), "pivot");
    assert_eq!(refused("knuckle", json!({"type": "rear", "pivot": "kingpin"})), "pivot");
    assert_eq!(refused("knuckle", json!({"pivot": "kingpin", "axle": "bearings"})), "axle");
    assert_eq!(refused("knuckle", json!({"offset": -30})), "offset");
}

// ---- shocks --------------------------------------------------------------------------------------

#[test]
fn a_shock_slides_on_its_body_and_its_spring_closes_up_with_it() {
    let (h, out) = built("shock", json!({}));
    let components: Vec<&str> = out["components"].as_array().unwrap().iter().map(|c| c.as_str().unwrap()).collect();
    for part in ["Shock body 95", "Shock cap 95", "Shock collar 95", "Shock piston 95", "Shock end 95"] {
        assert!(components.contains(&part), "{part}: {components:?}");
    }
    assert!(components.iter().any(|c| c.starts_with("Shock shaft 4 x")), "{components:?}");
    // The spring to print, and the one fitted, a reference of its coils: one part placed once a
    // coil, four for the default corner at 1/10.
    let spring = components.iter().find(|c| c.starts_with("Spring ") && !c.ends_with("(reference)")).unwrap();
    let coils = h.comps.iter().find(|c| c.name == format!("{spring} (reference)")).unwrap();
    let n = out["spring"]["coils"].as_f64().unwrap() as usize;
    assert_eq!((coils.placed.len(), n), (4, 4));
    // Every printed part lies on a print face; the coils do not.
    assert_eq!(out["print_faces"].as_array().unwrap().len(), 7, "{}", out["print_faces"]);
    assert!(!out["print_faces"].as_array().unwrap().iter().any(|f| f.as_str().unwrap().ends_with("(reference)")));
    // The body turns about the upper eye's axis, along X at the top; the lower end slides the
    // stroke on it; each coil slides too, linked to the end by its share.
    let axis = joints(&h).into_iter().find(|j| j["type"] == json!("revolute")).unwrap();
    assert_eq!(axis["at"]["point"], json!([0.0, 0.0, 95.0]));
    assert_eq!(axis["at"]["z"], json!([1.0, 0.0, 0.0]));
    let slide = joints(&h).into_iter().find(|j| j["name"] == json!("Shock end 95 slide")).unwrap();
    assert_eq!(slide["limits"], json!([[0.0, 29.5]]));
    assert_eq!(kinds(&h, "slider"), n + 1);
    let links = h.args("joint.motion_link");
    assert_eq!(links.len(), n);
    let ratios: Vec<f64> = links.iter().map(|l| num(&l["ratio"])).collect();
    assert!((ratios[0] - 1.0).abs() < 1e-9 && (ratios[n - 1] - 1.0 / n as f64).abs() < 1e-9, "{ratios:?}");
    assert!(links.iter().all(|l| l["a"] == json!("Shock end 95 slide")));
    // The reply: the travel, the lengths, the rate and the wheel.
    assert_eq!(out["travel_mm"], json!(29.5));
    assert_eq!(out["length_mm"], json!({"extended": 95.0, "compressed": 65.5}));
    let fitted = &out["spring"]["installed_mm"];
    assert!((num(&fitted[0]) - num(&fitted[1]) - 29.5).abs() < 1e-6);
    assert!(num(&out["spring"]["rate_n_per_mm"]) > 0.05 && out["spring"]["material"] == json!("PETG"));
    assert!(num(&out["wheel"]["ride_frequency_hz"]) > 0.0);
    assert!(out["motion_note"].as_str().unwrap().starts_with("drive Shock end 95 slide from 0 to 29.5 mm"));
    assert!(h.calls.len() < 256, "{} calls", h.calls.len());
}

#[test]
fn an_oil_shock_seals_a_steel_rod_and_its_piston_has_holes() {
    let (h, out) = built("shock", json!({"damper": "oil", "shaft": "steel"}));
    // The steel rod is a reference; the body's floor has the seal's groove, the piston its holes.
    assert!(out["components"].as_array().unwrap().iter().any(|c| c.as_str().unwrap().starts_with("Steel rod 3 x")));
    let hardware: Vec<&str> = out["hardware"].as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect();
    assert!(hardware.iter().any(|l| l.starts_with("1 × O-ring 3 × 1 on the shaft")), "{hardware:?}");
    assert!(hardware.iter().any(|l| l.contains("bladder")), "{hardware:?}");
    assert_eq!(out["piston"]["holes"]["count"], json!(3));
    assert!(features(&h).iter().any(|f| f == "Shock piston 95 holes"));
    // An air gap instead: a bleed screw.
    let (_, out) = built("shock", json!({"damper": "oil", "shaft": "steel", "oil_cap": "emulsion"}));
    assert!(out["hardware"].as_array().unwrap().iter().any(|l| l.as_str().unwrap().contains("M2 × 4 screw to bleed")));
}

#[test]
fn a_bought_spring_is_a_reference_and_its_rate_is_the_one_given() {
    let (h, out) = built("shock", json!({"spring": "bought", "spring_rate": 0.6}));
    assert_eq!(out["spring"]["rate_n_per_mm"], json!(0.6));
    assert_eq!(out["spring"]["rate_from"], json!("given"));
    // No spring to print: only its eight coils, fitted.
    let components: Vec<&str> = out["components"].as_array().unwrap().iter().map(|c| c.as_str().unwrap()).collect();
    assert!(!components.iter().any(|c| c.starts_with("Spring ") && !c.ends_with("(reference)")), "{components:?}");
    assert_eq!(h.comps.iter().find(|c| c.name.starts_with("Spring ")).unwrap().placed.len(), 8);
    assert!(out["hardware"].as_array().unwrap().iter().any(|l| l.as_str().unwrap().starts_with("1 × compression spring")));
}

#[test]
fn a_shock_s_ends_fit_an_arm_s_ball_stud_and_a_tower_s_screw() {
    // A cup at both ends: the body turns on a ball at the top.
    let (h, out) = built("shock", json!({"upper_end": "cup"}));
    assert_eq!(out["ends"]["upper"]["kind"], json!("ball cup"));
    assert_eq!(out["ends"]["lower"]["ball_mm"], json!(6.0));
    assert!(num(&out["ends"]["lower"]["misalignment_deg"]) >= 10.0);
    assert_eq!(kinds(&h, "ball"), 1);
    // The arm's shock holes take the same M3 thread the ball stud is held by.
    let (_, arm) = built("arm", json!({}));
    assert!(arm["hardware"].as_array().unwrap().iter().any(|l| l.as_str().unwrap().contains("M3 screw in the shock hole")));
    // Eyes at both ends: an M3 screw through each, with the sliding fit.
    let (_, out) = built("shock", json!({"lower_end": "eye"}));
    assert_eq!(out["ends"]["lower"], json!({"kind": "eye", "hole_mm": 3.55, "screw": "M3", "width_mm": 6.75}));
}

#[test]
fn a_shock_follows_the_printer_s_fits() {
    let mut h = Fake::default();
    h.set_param("print_hole_comp", "0.35 mm", "mm");
    let out = build(&mut h, "shock", json!({})).unwrap();
    // The bore as drawn is the bore and the hole compensation; the eye the screw, the sliding fit
    // and the compensation.
    assert_eq!(out["body"]["bore_drawn_mm"], json!(12.35));
    assert_eq!(out["ends"]["upper"]["hole_mm"], json!(3.7));
    assert!((num(&out["thread"]["clearance_mm"]) - 0.35).abs() < 1e-9);
}

#[test]
fn shocks_refuse_what_cannot_be_built_before_they_build() {
    assert_eq!(refused("shock", json!({"stroke": 15})), "stroke");
    assert_eq!(refused("shock", json!({"stroke": 36})), "stroke");
    assert_eq!(refused("shock", json!({"damper": "oil"})), "shaft");
    assert_eq!(refused("shock", json!({"length": 40})), "length");
    assert_eq!(refused("shock", json!({"coils": 15, "wire": 4})), "coils");
    assert_eq!(refused("shock", json!({"spring": "bought", "spring_od": 16})), "spring_od");
}

// ---- blocks --------------------------------------------------------------------------------------

#[test]
fn a_beam_lies_flat_its_holes_on_the_grid() {
    let (h, out) = built("block", json!({}));
    assert_eq!(out["components"], json!(["Beam 9 x 10"]));
    assert_eq!(out["print_faces"], out["components"]);
    assert_eq!(out["grid"], json!({"grid": "omi", "pitch_mm": 10.0, "hole_mm": 4.8, "hole_drawn_mm": 5.0}));
    // Nine holes 10 apart and half a pitch's 0.9 at each end: 89 long, 9 wide, 7 thick.
    assert_eq!(out["size_mm"], json!({"length": 89.0, "width": 9.0, "thickness": 7.0}));
    // Laid on its bed face between its first two holes.
    assert_eq!(h.print_faces[0].2, json!([-35.0, 0.0, 0.0]));
    // A beam has no joints: it is pinned to what it holds.
    assert!(joints(&h).is_empty());
}

#[test]
fn the_toy_grid_is_8_mm_at_every_scale_and_the_omi_grid_follows_the_scale() {
    for n in ["8", "10", "24"] {
        let mut h = Fake::default();
        h.set_param("omi_scale", n, "");
        let out = build(&mut h, "block", json!({"grid": "toy"})).unwrap();
        assert_eq!((out["grid"]["pitch_mm"].clone(), out["size_mm"]["thickness"].clone()), (json!(8.0), json!(7.2)), "1/{n}");
        let out = build(&mut h, "block", json!({})).unwrap();
        let pitch = num(&out["grid"]["pitch_mm"]);
        assert_eq!(pitch, match n {
            "8" => 12.5,
            "10" => 10.0,
            _ => 5.0,
        });
    }
}

#[test]
fn connectors_and_plates_cut_their_holes_with_chamfered_mouths() {
    let (h, out) = built("block", json!({"kind": "corner", "holes": 3, "holes_b": 3}));
    assert_eq!(out["components"], json!(["Corner 3-3 x 10"]));
    let f = features(&h);
    for what in ["arm 1", "arm 2", "holes", "mouths"] {
        assert!(f.iter().any(|n| n == &format!("Corner 3-3 x 10 {what}")), "{what}: {f:?}");
    }
    let mouths = h.args("solid.extrude").into_iter().find(|a| a["name"] == json!("Corner 3-3 x 10 mouths")).unwrap();
    assert_eq!(mouths["taper"], json!("-45 deg"));
    let (_, out) = built("block", json!({"kind": "plate", "holes": 5, "holes_b": 3}));
    assert_eq!((out["holes"].clone(), out["size_mm"]["x"].clone(), out["size_mm"]["thickness"].clone()), (json!(15), json!(49.0), json!(3.0)));
    let (h, out) = built("block", json!({"kind": "cube"}));
    assert_eq!(out["size_mm"], json!(9.0));
    assert!(features(&h).iter().any(|n| n.ends_with("hole x")) && features(&h).iter().any(|n| n.ends_with("hole y")));
    let (_, out) = built("block", json!({"kind": "tee", "holes": 3, "holes_b": 3}));
    assert_eq!(out["arms"], json!([3, 3]));
}

#[test]
fn pins_and_axles_lie_on_a_flat_and_fit_by_the_profile() {
    let (h, out) = built("block", json!({"kind": "pin"}));
    assert_eq!(out["components"], json!(["Friction pin 4.85 x 14"]));
    assert_eq!(out["pin"]["fit"], json!("press: it holds"));
    assert_eq!(num(&h.print_faces[0].2[2]), 0.0);
    let (h, out) = built("block", json!({"kind": "pin", "pin": "snap", "span": 3}));
    assert_eq!(out["pin"]["diameter_mm"], json!(4.45));
    assert_eq!(out["pin"]["length_mm"], json!(23.4));
    let f = features(&h);
    assert!(["bead a", "bead b", "slot a", "slot b"].iter().all(|w| f.iter().any(|n| n.ends_with(w))), "{f:?}");
    let (_, out) = built("block", json!({"kind": "pin", "pin": "axle_pin", "section": "hex"}));
    assert_eq!(out["components"], json!(["Axle-pin 4.85 x 14"]));
    let (_, out) = built("block", json!({"kind": "axle", "holes": 4, "section": "hex"}));
    assert_eq!(out["components"], json!(["Hex axle 4.45 x 40"]));
    assert_eq!(out["axle"]["turns_in_mm"], json!(5.0));
    let (_, out) = built("block", json!({"kind": "spacer"}));
    assert_eq!(out["spacer_mm"], json!({"outside": 9.0, "bore": 5.0, "length": 5.0}));
    // Bought: no print, a reference of the steel rod that slides in the holes, and the hardware.
    let (h, out) = built("block", json!({"kind": "pin", "made": "bought"}));
    assert_eq!(out["components"], json!(["Friction pin 4.85 x 14 (reference)"]));
    assert!(h.print_faces.is_empty() && out.get("print_faces").is_none());
    assert_eq!(out["hardware"], json!(["1 × steel rod Ø4 × 14"]));
}

#[test]
fn blocks_refuse_what_cannot_be_built_before_they_build() {
    assert_eq!(refused("block", json!({"kind": "tee", "holes": 4})), "holes");
    assert_eq!(refused("block", json!({"holes": 31, "pitch": 12})), "holes");
    assert_eq!(refused("block", json!({"pitch": 6, "hole": 5})), "hole");
    assert_eq!(refused("block", json!({"thickness": 1})), "thickness");
}

// ---- brackets ------------------------------------------------------------------------------------

/// The print point the fake recorded for `body`, and how deep it lies in the sketch `face` drew.
fn depth_in(h: &Fake, face: &str) -> f64 {
    let pieces = h.sketch(face).unwrap_or_else(|| panic!("no sketch {face}: {:?}", h.features()));
    let at = &h.print_faces.last().unwrap().2;
    omicore::outline::clearance(&pieces, [num(&at[0]), num(&at[1])])
}

#[test]
fn an_angle_bracket_lies_on_its_leg_its_standing_holes_teardrops() {
    let (h, out) = built("bracket", json!({}));
    assert_eq!(out["components"], json!(["Angle bracket 3-3 x 10"]));
    assert_eq!(out["print_faces"], out["components"]);
    let f = features(&h);
    for what in ["lying leg foot", "lying leg", "standing leg", "fillet", "gusset a", "gusset b", "standing holes"] {
        assert!(f.iter().any(|n| n == &format!("Angle bracket 3-3 x 10 {what}")), "{what}: {f:?}");
    }
    // One hole wide, its gussets at the ends, a 1.5 fillet inside: half the 3 mm plate.
    assert_eq!(out["legs_mm"], json!({"width": 16.0, "lying": 33.0, "standing": 33.0}));
    assert_eq!((out["fillet_mm"].clone(), out["gussets_mm"]["legs"].clone()), (json!(1.5), json!(24.0)));
    // The standing leg's 5 mm holes lie level: teardrops, a circle's arc and lines to the tip.
    let holes = h.sketch("Angle bracket 3-3 x 10 standing holes profile").unwrap();
    assert!(holes.iter().any(|p| matches!(p, omicore::outline::Piece::Line(_))), "{holes:?}");
    // Marked on its lying leg's bed face, beside its first hole and clear of the mouths.
    assert!(depth_in(&h, "Angle bracket 3-3 x 10 lying leg foot profile") >= omicore::kit::PRINT_FACE_MARGIN);
    let notes = out["notes"].as_array().unwrap();
    assert!(notes.iter().any(|n| n.as_str().unwrap().contains("grid's pins")), "{notes:?}");
    // Screw holes: M3's clearance, a 4.6 plate and the screws and nuts to buy.
    let (_, out) = built("bracket", json!({"fixing": "screw", "across": 2}));
    assert_eq!(out["components"], json!(["Angle bracket 3-3 x 10 (2 wide)"]));
    assert_eq!((out["holes"]["diameter_drawn_mm"].clone(), out["thickness_mm"].clone()), (json!(3.6), json!(4.6)));
    assert_eq!(out["hardware"], json!(["M3 screws and nuts through its holes"]));
}

#[test]
fn a_shock_tower_takes_the_shocks_eyes_on_the_arms_m3_pilots() {
    let (h, out) = built("bracket", json!({"kind": "tower"}));
    // The tower, and the standoffs its shocks' eyes go on, both printed.
    assert_eq!(out["components"], json!(["Shock tower 3 x 50", "Shock standoff 13.2"]));
    assert_eq!(out["print_faces"], out["components"]);
    // Three rows of three M3 pilots, as the arms' shock holes, round under 3 mm.
    assert_eq!(out["tower_mm"]["shock_holes"], json!(9));
    assert_eq!(out["tower_mm"]["shock_pilot"], json!(geometry::round(parts::pilot(hardware::Size::M3, 0.2))));
    let holes = h.sketch("Shock tower 3 x 50 standing holes profile").unwrap();
    assert!(holes.iter().all(|p| matches!(p, omicore::outline::Piece::Circle { .. })));
    // A shock's eye on a screw long enough for it, a washer, its standoff and the 4.6 plate.
    let hardware = out["hardware"].as_array().unwrap();
    assert!(hardware[0].as_str().unwrap().starts_with("M3 × 30 screws, one through each shock's eye, a washer and its printed standoff"), "{hardware:?}");
    // It prints on its −X end: its print face's point on that end's section, the margin in.
    let pieces = h.sketch("Shock tower 3 x 50 end profile").unwrap();
    let at = &h.print_faces[0].2;
    assert!((num(&at[0]) + num(&out["tower_mm"]["width"]) / 2.0).abs() < 1e-6, "{at:?}");
    assert!(omicore::outline::clearance(&pieces, [num(&at[1]), num(&at[2])]) >= omicore::kit::PRINT_FACE_MARGIN);
}

#[test]
fn a_shock_tower_prints_on_its_end_its_plate_and_foot_bending_along_their_layers() {
    for (n, params) in [(10, json!({"kind": "tower"})), (8, json!({"kind": "tower", "fixing": "screw", "thickness": 6})), (16, json!({"kind": "tower", "gussets": false}))] {
        let (h, out) = built_at(n, "bracket", params.clone());
        let tower = out["components"][0].as_str().unwrap().to_string();
        let label = format!("1/{n} {params}");
        let (width, height, foot) = (num(&out["tower_mm"]["width"]), num(&out["tower_mm"]["height"]), num(&out["tower_mm"]["foot"]));
        let t = num(&out["thickness_mm"]);
        // Its L, seen from its −X end: the foot along −Y, t thick, the plate up to its height.
        let l = h.sketch(&format!("{tower} L profile")).unwrap();
        let (lo, hi) = along(&l).iter().fold(([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]));
        assert!((lo[0] + foot - t).abs() < 0.01 && (hi[0] - t).abs() < 0.01 && lo[1].abs() < 0.01 && (hi[1] - height).abs() < 0.01, "{label}: {lo:?} {hi:?}");
        assert!(outline::clearance(&l, [-foot / 2.0, t + 0.2]) < 0.0 && outline::clearance(&l, [t / 2.0, height - 1.0]) > 0.0, "{label}");
        // Extruded along X from its end, all its width: on the bed there.
        let (origin, ..) = custom_plane(&h, &format!("{tower} end profile"));
        let (start, ..) = custom_plane(&h, &format!("{tower} L profile"));
        let length = num(&feature(&h, &format!("{tower} L")).args["distance"]);
        assert!((origin[0] + width / 2.0).abs() < 1e-6 && (start[0] + length - width / 2.0).abs() < 1e-6, "{label}");
        // Its holes lie, so each is a teardrop pointing +X (up as it prints) or round under 3 mm.
        for what in ["foot holes", "standing holes"] {
            let holes = h.sketch(&format!("{tower} {what} profile")).unwrap();
            for p in &holes {
                if let outline::Piece::Arc { c, a, .. } = p {
                    let r = (a[0] - c[0]).hypot(a[1] - c[1]);
                    let reach = |d: [f64; 2]| along(&holes).iter().filter(|q| (q[0] - c[0]).hypot(q[1] - c[1]) < 2.0 * r).map(|q| (q[0] - c[0]) * d[0] + (q[1] - c[1]) * d[1]).fold(f64::NEG_INFINITY, f64::max);
                    assert!(reach([1.0, 0.0]) > r + 0.05 && (reach([-1.0, 0.0]) - r).abs() < 0.02 && (reach([0.0, 1.0]) - r).abs() < 0.02, "{label}: {what} at {c:?} r {r} {} {} {} {}", reach([1.0, 0.0]), reach([-1.0, 0.0]), reach([0.0, 1.0]), reach([0.0, -1.0]));
                }
            }
        }
        // Its gussets, where it has them: a wedge at each end, the full gusset there, grown at 45°
        // from a small triangle whose legs stay inside the plate and the foot as it grows.
        if params["gussets"] != json!(false) {
            let g = num(&out["gussets_mm"]["legs"]);
            for what in ["top gusset", "bed gusset"] {
                let small = h.sketch(&format!("{tower} {what} profile")).unwrap();
                let f = feature(&h, &format!("{tower} {what}"));
                let grow = num(&f.args["distance"]);
                assert_eq!(f.args["taper"], json!("45 deg"), "{label}");
                let (o, x, _) = custom_plane(&h, &format!("{tower} {what} profile"));
                // Its sketch's y the part's, its x ±Y; its end at the tower's end.
                let end = o[0] + grow * if x[1] > 0.0 { 1.0 } else { -1.0 };
                assert!((end.abs() - width / 2.0).abs() < 1e-6, "{label}: {what} ends at {end}");
                let pts: Vec<[f64; 2]> = along(&small).iter().map(|p| [p[0] * x[1], p[1]]).collect();
                let corner = pts.iter().copied().fold([f64::NEG_INFINITY, f64::INFINITY], |c, p| [c[0].max(p[0]), c[1].min(p[1])]);
                let hyp = pts.iter().map(|p| p[1] - p[0]).fold(f64::NEG_INFINITY, f64::max);
                // Grown by `grow` all round: the corner `grow` further into the L, the 45° side
                // grow √2 further out, at z − y = t + g.
                assert!(outline::clearance(&l, [corner[0] + grow, corner[1] - grow]) > 0.0 && corner[0] + grow < t, "{label}: {what} {corner:?}");
                assert!((hyp + grow * std::f64::consts::SQRT_2 - t - g).abs() < 0.02, "{label}: {what} {hyp} {grow} {g}");
                // Its sharp ends, where the grown legs meet the grown 45° side, inside the L.
                let side = hyp + grow * std::f64::consts::SQRT_2;
                let (on_foot, on_plate) = ([corner[1] - grow - side, corner[1] - grow], [corner[0] + grow, corner[0] + grow + side]);
                assert!(outline::clearance(&l, on_foot) > 0.1 && outline::clearance(&l, on_plate) > 0.1, "{label}: {what} {on_foot:?} {on_plate:?}");
            }
        } else {
            assert!(h.sketch(&format!("{tower} top gusset profile")).is_none(), "{label}");
        }
        assert_eq!(grain_line(&out, "Shock tower", "the tower's plate:").0, "strong", "{label}");
        assert_eq!(grain_line(&out, "Shock tower", "the foot:").0, "strong", "{label}");
        // Its holes lie in its layers, pushed by their screws or pins: the wall the reply gives
        // round them is no more than the drawn holes leave to the L's sides, the plate's top or the
        // foot's end, and to each other, and three printed lines or more.
        let line = crate::entries::Ctx::defaults().printer.line;
        let w = width / 2.0;
        for (what, load, edges) in [
            ("standing holes", "the shock screws' pilots, the shocks pushing their screws:", [-w, w, f64::NEG_INFINITY, height]),
            ("foot holes", "the foot's holes, the chassis pushing their pins or screws:", [-w, w, lo[0], f64::INFINITY]),
        ] {
            let holes = h.sketch(&format!("{tower} {what} profile")).unwrap();
            let centres: Vec<[f64; 2]> = holes.iter().filter_map(|p| match p { outline::Piece::Arc { c, .. } | outline::Piece::Circle { c, .. } => Some(*c), _ => None }).collect();
            let pts = along(&holes);
            let nearest = |q: &[f64; 2]| (0..centres.len()).min_by(|&a, &b| (q[0] - centres[a][0]).hypot(q[1] - centres[a][1]).total_cmp(&(q[0] - centres[b][0]).hypot(q[1] - centres[b][1]))).unwrap();
            let mut least = f64::INFINITY;
            for q in &pts {
                least = least.min(q[0] - edges[0]).min(edges[1] - q[0]).min(q[1] - edges[2]).min(edges[3] - q[1]);
                for o in &pts {
                    if nearest(q) != nearest(o) {
                        least = least.min((q[0] - o[0]).hypot(q[1] - o[1]));
                    }
                }
            }
            let (verdict, said) = grain_line(&out, "Shock tower", load);
            if verdict == "weak" {
                assert!(least < 3.0 * line, "{label}: {what}: {least} drawn: {said}");
                continue;
            }
            let wall = number_after(&said, "sized for it: ");
            assert!(verdict == "mitigated" && wall <= least + 0.02 && wall >= 3.0 * line - 1e-9, "{label}: {what}: {wall} said, {least} drawn: {said}");
        }
    }
}

/// The least section modulus of a disc `radius` across less a strip `half` either side of its
/// middle along Y, bent either way, summed over a grid of cells 0.01 mm square: for checking
/// against omichassis' own, which integrates the strip.
fn disc_modulus(radius: f64, half: f64) -> f64 {
    let cell = 0.01;
    let n = (radius / cell).ceil() as i32;
    let (mut ix, mut iy, mut far_y) = (0.0, 0.0, 0.0_f64);
    for i in -n..n {
        for j in -n..n {
            let (x, y) = ((f64::from(i) + 0.5) * cell, (f64::from(j) + 0.5) * cell);
            if x * x + y * y > radius * radius || x.abs() < half {
                continue;
            }
            ix += y * y * cell * cell;
            iy += x * x * cell * cell;
            far_y = far_y.max(y.abs());
        }
    }
    (ix / far_y).min(iy / radius)
}

#[test]
fn a_body_post_flares_to_carry_across_its_layers_what_the_plain_post_carries_along_them() {
    // Measured on the section revolved and the clips' holes cut: at each height over the base its
    // radius, less the strip a clip's hole takes out of it there (as wide as its centre from r
    // under it to √2 r over it, which the drawn hole keeps within), the body's push at the top
    // clip's hole: s · Z(z) / Z(plain root) · lever / (lever − z) at the least, Z summed over the
    // section's cells. Every clip's hole main makes stays, cut through the flare's width, and the
    // root and its foot stand a millimetre clear of the base's holes.
    for (n, params, material, share, sized, kept) in [
        (10, json!({"kind": "post"}), "PETG", 0.46, true, 5),
        (10, json!({"kind": "post"}), "PLA", 0.55, true, 5),
        (10, json!({"kind": "post"}), "ASA", 0.29, true, 5),
        (8, json!({"kind": "post", "grid": "toy"}), "PETG", 0.46, false, 5),
        (16, json!({"kind": "post"}), "PETG", 0.46, true, 5),
        (28, json!({"kind": "post"}), "PETG", 0.46, false, 3),
        (10, json!({"kind": "post", "post_diameter": 9, "height": 40}), "PETG", 0.46, true, 5),
    ] {
        let mut h = Fake::default();
        h.set_param("omi_scale", &n.to_string(), "");
        h.set_param("print_material", material, "");
        let out = build(&mut h, "bracket", params.clone()).unwrap();
        let label = format!("1/{n} {params} {material}");
        let post = out["components"][0].as_str().unwrap().to_string();
        let section = h.sketch(&format!("{post} post section")).unwrap();
        let t = num(&out["thickness_mm"]);
        let d = num(&out["post_mm"]["diameter"]);
        // The clips' holes, their centres up the post and their radius.
        let clips = h.sketch(&format!("{post} clip holes profile")).unwrap();
        let holes: Vec<(f64, f64)> = clips.iter().filter_map(|p| match p {
            outline::Piece::Circle { c, r } => Some((c[1], *r)),
            _ => None,
        }).collect();
        assert_eq!(holes.len(), kept, "{label}: {holes:?}");
        let top_clip = holes.iter().map(|h| h.0).fold(f64::NEG_INFINITY, f64::max);
        let lever = top_clip - t;
        // Its radius at a height: the section's furthest point out there, every 0.01 mm.
        let radius = |z: f64| (0..2000).map(|i| f64::from(i) * 0.01).filter(|r| outline::clearance(&section, [*r, z]) > 0.0).fold(0.0, f64::max) + 0.005;
        // The holes cut through it all: from a plane past the post at its widest hole, towards −Y,
        // past its far side.
        let cut = feature(&h, &format!("{post} clip holes"));
        let (origin, ..) = custom_plane(&h, &format!("{post} clip holes profile"));
        let widest = holes.iter().map(|&(c, _)| radius(c)).fold(0.0, f64::max);
        assert!(origin[1] >= widest && num(&cut.args["distance"]) - origin[1] >= widest, "{label}: {origin:?} {} {widest}", cut.args["distance"]);
        // The drawn holes within their bands.
        for p in along(&clips) {
            let (c, r) = holes.iter().copied().min_by(|a, b| (a.0 - p[1]).abs().total_cmp(&(b.0 - p[1]).abs())).unwrap();
            assert!(p[1] >= c - r - 0.02 && p[1] <= c + r * std::f64::consts::SQRT_2 + 0.02 && p[0].abs() <= r + 0.02, "{label}: {p:?} {c} {r}");
        }
        let strip = |z: f64| holes.iter().filter(|&&(c, r)| z >= c - r && z <= c + r * std::f64::consts::SQRT_2).map(|h| h.1).fold(0.0, f64::max);
        let plain = disc_modulus(d / 2.0, 0.0);
        let at = |z: f64| share * disc_modulus(radius(t + z), strip(t + z)) / plain * lever / (lever - z);
        let mut heights: Vec<f64> = (0..60).map(|i| lever * f64::from(i) / 60.0 + 0.01).collect();
        heights.extend(holes.iter().flat_map(|&(c, r)| (0..=6).map(move |k| c - t - r + 0.001 + (r * (1.0 + std::f64::consts::SQRT_2) - 0.002) * f64::from(k) / 6.0)).filter(|z| *z < lever - 0.01));
        let least = heights.iter().map(|&z| at(z)).fold(f64::INFINITY, f64::min);
        let (verdict, line) = grain_line(&out, "Body post", "the post:");
        let said = number_after(&line, "carries across its layers ");
        assert!((least - said).abs() < 0.03 + 0.02 * said, "{label}: {said} said, {least} measured: {line}");
        assert_eq!(verdict == "mitigated", sized, "{label}: {line}");
        assert_eq!(least >= 0.97, sized, "{label}: {least}");
        // Never wider going up, and the post's own diameter where the reply says it narrows to it.
        let taper = num(&out["post_mm"]["taper"]);
        let widths: Vec<f64> = (1..80).map(|i| radius(t + lever * f64::from(i) / 80.0)).collect();
        assert!(widths.windows(2).all(|w| w[1] <= w[0] + 0.011), "{label}: {widths:?}");
        assert!((radius(t + taper + 0.05) - d / 2.0).abs() < 0.02, "{label}: {}", radius(t + taper + 0.05));
        // The root and its foot a millimetre clear of the base's holes, a pitch either side.
        let base = h.sketch(&format!("{post} base profile")).unwrap();
        let hole = base.iter().filter_map(|p| match p {
            outline::Piece::Circle { c, r } => Some((c[0].abs() - r, *r)),
            _ => None,
        }).fold(f64::INFINITY, |m, (edge, _)| m.min(edge));
        assert!(hole - radius(t) >= 1.0 - 0.02, "{label}: {} {}", hole, radius(t));
    }
}

#[test]
fn a_servo_mount_s_posts_are_gusseted_to_carry_across_their_layers_what_a_plain_post_carries_along_them() {
    // Measured on the sketches drawn: each post's thickness along X and its gusset's width at
    // each height over the base, the servo's push at its ears on the posts' tops: in the printer's
    // material s · k · lever / (lever − z) at the least, k the thickness over the plain post's
    // (pushed along X it is k², never less); where the ear screws' pilots go down into the post,
    // its section less them, summed over cells 0.05 mm square, against the plain post's. The base
    // grows under the gussets; its holes do not move.
    for (n, params, material, share) in [
        (10, json!({"kind": "servo"}), "PETG", 0.46),
        (10, json!({"kind": "servo", "servo": "micro", "fixing": "pilot"}), "PETG", 0.46),
        (10, json!({"kind": "servo"}), "ASA", 0.29),
        (8, json!({"kind": "servo", "grid": "toy"}), "PLA", 0.55),
    ] {
        let run = |material: &str| {
            let mut h = Fake::default();
            h.set_param("omi_scale", &n.to_string(), "");
            h.set_param("print_material", material, "");
            let out = build(&mut h, "bracket", params.clone()).unwrap();
            (h, out)
        };
        let (h, out) = run(material);
        let label = format!("1/{n} {params} {material}");
        let mount = out["components"][0].as_str().unwrap().to_string();
        let t = num(&out["thickness_mm"]);
        let lever = num(&out["servo"]["post_height_mm"]);
        let post = along(&h.sketch(&format!("{mount} post a profile")).unwrap());
        let (x0, x1) = post.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p[0]), hi.max(p[0])));
        let w = post.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max);
        let thick = x1 - x0;
        let gussets = h.sketch(&format!("{mount} gussets profile")).unwrap();
        // On a plane at the posts' +Y side, through their width.
        let (origin, ..) = custom_plane(&h, &format!("{mount} gussets profile"));
        assert!((origin[1] - w).abs() < 1e-6 && (num(&feature(&h, &format!("{mount} gussets")).args["distance"]) - 2.0 * w).abs() < 1e-6, "{label}");
        let reach = |z: f64| (0..4000).map(|i| x1 + f64::from(i) * 0.005).filter(|x| outline::clearance(&gussets, [*x, z]) > 0.0).fold(x1, f64::max) - x1;
        // The pilots in post a, and how far down they go.
        let pilots: Vec<([f64; 2], f64)> = h.sketch(&format!("{mount} screw pilots profile")).unwrap().iter().filter_map(|p| match p {
            outline::Piece::Circle { c, r } if c[0] > 0.0 => Some((*c, *r)),
            _ => None,
        }).collect();
        assert!(!pilots.is_empty() && pilots.iter().all(|(c, r)| c[0] - r > x0 && c[0] + r < x1), "{label}: {pilots:?}");
        let from = custom_plane_z(&h, &format!("{mount} screw pilots profile")) - t;
        // A section's moduli about X and Y, by its cells: the post (and gusset) less the pilots.
        let moduli = |deep: f64, holed: bool| {
            let cell = 0.05;
            let (nx, ny) = ((deep / cell).round() as i32, (2.0 * w / cell).round() as i32);
            let mut cells = Vec::new();
            for i in 0..nx {
                for j in 0..ny {
                    let (x, y) = (x0 + (f64::from(i) + 0.5) * cell, -w + (f64::from(j) + 0.5) * cell);
                    if holed && pilots.iter().any(|(c, r)| (x - c[0]).hypot(y - c[1]) < *r) {
                        continue;
                    }
                    cells.push((x, y));
                }
            }
            let a = cells.len() as f64;
            let xc = cells.iter().map(|c| c.0).sum::<f64>() / a;
            let ixx: f64 = cells.iter().map(|c| c.1 * c.1).sum::<f64>() * cell * cell;
            let iyy: f64 = cells.iter().map(|c| (c.0 - xc).powi(2)).sum::<f64>() * cell * cell;
            [ixx / w, iyy / (xc - x0).max(x0 + deep - xc)]
        };
        let plain = moduli(thick, false);
        let mut least = (0..200).map(|i| lever * f64::from(i) / 200.0 + 0.01).filter(|z| *z < from).map(|z| {
            let k = (thick + reach(t + z)) / thick;
            share * k.min(k * k) * lever / (lever - z)
        }).fold(f64::INFINITY, f64::min);
        for z in [from + 0.01, from + (lever - from) / 3.0] {
            let [zx, zy] = moduli(thick + reach(t + z), true);
            least = least.min(share * (zx / plain[0]).min(zy / plain[1]) * lever / (lever - z));
        }
        let (verdict, line) = grain_line(&out, "Servo mount", "the posts:");
        let said = number_after(&line, "carries across its layers ");
        assert!((said - least).abs() < 0.02 && least >= 0.995 && verdict == "mitigated", "{label}: {said} said, {least} measured: {line}");
        // Both posts' gussets, mirrored.
        assert!(outline::clearance(&gussets, [-x1 - 0.2, t + 0.2]) > 0.0, "{label}");
        // The base reaches to the gussets' toes; its holes are where a mount without them has them.
        let base = h.sketch(&format!("{mount} base profile")).unwrap();
        let ends = along(&base).iter().map(|p| p[0]).fold(0.0, f64::max);
        assert!((ends - x1 - reach(t + 0.01)).abs() < 0.05, "{label}: {ends} {x1}");
        let holes = |h: &Fake| -> Vec<[f64; 2]> { h.sketch(&format!("{mount} base profile")).unwrap().iter().filter_map(|p| match p { outline::Piece::Circle { c, .. } => Some(*c), _ => None }).collect() };
        let (plain, _) = run("TPU 95A");
        assert_eq!(holes(&h), holes(&plain), "{label}");
    }
}

#[test]
fn channels_gussets_and_bumpers_lie_flat_on_their_widest_face() {
    let (h, out) = built("bracket", json!({"kind": "channel"}));
    assert_eq!(out["components"], json!(["U channel 3 x 10"]));
    // A 7 mm beam on edge between the walls, with the sliding fit and the compensation.
    assert_eq!(out["channel_mm"], json!({"length": 30.0, "inside": 7.55, "walls": 9.0, "outside": 13.55}));
    assert!(depth_in(&h, "U channel 3 x 10 base foot profile") >= omicore::kit::PRINT_FACE_MARGIN);
    let (h, out) = built("bracket", json!({"kind": "gusset"}));
    assert_eq!(out["gusset"], json!({"legs": [3, 3], "holes": 6}));
    assert!(depth_in(&h, "Gusset plate 3-3 x 10 plate foot profile") >= omicore::kit::PRINT_FACE_MARGIN);
    let (h, out) = built("bracket", json!({"kind": "bumper"}));
    assert_eq!(out["print"]["material"], json!("TPU 95A"));
    assert_eq!(out["bumper_mm"], json!({"length": 30.0, "depth": 20.0, "thickness": 6.0}));
    assert!(depth_in(&h, "Bumper 30 bar foot profile") >= omicore::kit::PRINT_FACE_MARGIN);
}

#[test]
fn a_tube_clamp_and_a_body_post_stand_on_their_bases() {
    let (h, out) = built("bracket", json!({"kind": "clamp"}));
    assert_eq!(out["components"], json!(["Tube clamp 8"]));
    let f = features(&h);
    for what in ["ring", "tab", "ears", "bore", "bore mouth", "split", "screw hole", "nut pocket"] {
        assert!(f.iter().any(|n| n == &format!("Tube clamp 8 {what}")), "{what}: {f:?}");
    }
    assert_eq!(out["hardware"], json!(["1 × M3 × 12 screw and nut across the split"]));
    assert!(depth_in(&h, "Tube clamp 8 tab foot profile") >= omicore::kit::PRINT_FACE_MARGIN);
    let (h, out) = built("bracket", json!({"kind": "post"}));
    assert_eq!(out["components"], json!(["Body post 6 x 60"]));
    assert_eq!(out["post_mm"]["clip_holes"], json!(5));
    assert!(depth_in(&h, "Body post 6 x 60 base foot profile") >= omicore::kit::PRINT_FACE_MARGIN);
}

#[test]
fn a_servo_mount_holds_its_servo_and_the_steering_post_is_the_steering_s() {
    let (h, out) = built("bracket", json!({"kind": "servo"}));
    assert_eq!(out["components"], json!(["Servo mount standard", "Standard servo (reference)"]));
    assert_eq!(out["print_faces"], json!(["Servo mount standard"]));
    assert_eq!(out["servo"]["posts_apart_mm"], json!(40.95));
    assert!(depth_in(&h, "Servo mount standard base foot profile") >= omicore::kit::PRINT_FACE_MARGIN);
    // The servo sits on the base, its case between the posts.
    let servo = h.comps.iter().find(|c| c.name.starts_with("Standard servo")).unwrap();
    assert_eq!(servo.placed.len(), 1);
    let (_, out) = built("bracket", json!({"kind": "servo", "servo": "micro", "reference": false}));
    assert_eq!(out["components"], json!(["Servo mount micro"]));
    // The steering post: the steering's own bellcrank post.
    let (h, out) = built("bracket", json!({"kind": "steering"}));
    assert_eq!(out["components"], json!(["Steering post 8"]));
    let (s, _) = built("steering", json!({}));
    let ours: Vec<String> = features(&h).iter().filter_map(|n| n.strip_prefix("Steering post 8 ").map(str::to_owned)).collect();
    let theirs: Vec<String> = features(&s).iter().filter_map(|n| n.strip_prefix("Bellcrank post ").map(str::to_owned)).collect();
    assert_eq!(ours, theirs);
}

#[test]
fn a_bellcrank_post_s_boss_stands_clear_of_its_grid_holes_at_every_scale() {
    use omicore::outline::Piece;
    // At 1/24 the Omi grid's holes one pitch out, 5 mm, would lie under the 4.5 mm boss: they go
    // a pitch further out wherever one would leave less than two lines of wall to the boss.
    let wall = settings::Printer::default().min_wall();
    let circles = |pieces: &[Piece]| -> Vec<(omicore::outline::P, f64)> { pieces.iter().filter_map(|p| if let Piece::Circle { c, r } = p { Some((*c, *r)) } else { None }).collect() };
    for n in [8, 10, 12, 14, 16, 18, 24, 28] {
        for grid in ["omi", "toy"] {
            let pitch = omicore::grid::Grid::of(grid, settings::Scale { n: f64::from(n) }).unwrap().pitch;
            for (entry, params, stem) in [("bracket", json!({"kind": "steering", "grid": grid}), "Steering post 8"), ("steering", json!({"grid": grid}), "Bellcrank post")] {
                let (h, out) = built_at(n, entry, params);
                let boss = circles(&h.sketch(&format!("{stem} boss profile")).unwrap());
                let holes = circles(&h.sketch(&format!("{stem} base profile")).unwrap());
                assert_eq!((boss.len(), holes.len()), (1, 2), "1/{n} {grid} {entry}");
                let (centre, radius) = boss[0];
                for (c, r) in &holes {
                    let clear = (c[0] - centre[0]).hypot(c[1] - centre[1]) - r - radius;
                    assert!(clear >= wall - 1e-9, "1/{n} {grid} {entry}: a hole {clear} mm from the boss");
                    // On the grid's points about the boss's axis, the nearest that are clear.
                    let k = (c[0] - centre[0]).abs() / pitch;
                    assert!((k - k.round()).abs() < 1e-6 && (k < 1.5 || clear - pitch < wall), "1/{n} {grid} {entry}: {k} pitches out");
                }
                if entry == "bracket" {
                    assert_eq!(num(&out["post_mm"]["holes_apart"]), (holes[1].0[0] - holes[0].0[0]).abs(), "1/{n} {grid}");
                    // Its print face lies deep in the base's foot and clear of the pivot's pilot.
                    assert!(depth_in(&h, &format!("{stem} base foot profile")) >= omicore::kit::PRINT_FACE_MARGIN, "1/{n} {grid}");
                    let pilot = circles(&h.sketch(&format!("{stem} pivot pilot profile")).unwrap())[0];
                    let at = &h.print_faces.last().unwrap().2;
                    assert!(num(&at[0]).hypot(num(&at[1])) - pilot.1 >= omicore::kit::PRINT_FACE_MARGIN, "1/{n} {grid}");
                }
            }
        }
    }
    // One pitch out down to 1/12 on the Omi grid, and on the toy grid; two from 1/14.
    let apart = |n: u32, grid: &str| num(&built_at(n, "bracket", json!({"kind": "steering", "grid": grid})).1["post_mm"]["holes_apart"]);
    assert_eq!([apart(10, "omi"), apart(12, "omi"), apart(24, "toy"), apart(14, "omi"), apart(24, "omi")], [20.0, 17.0, 16.0, 28.0, 20.0]);
}

#[test]
fn brackets_refuse_what_cannot_be_built_before_they_build() {
    assert_eq!(refused("bracket", json!({"kind": "gusset", "holes_b": 1})), "holes_b");
    assert_eq!(refused("bracket", json!({"kind": "tower", "height": 30, "holes_b": 4})), "holes_b");
    assert_eq!(refused("bracket", json!({"thickness": 1})), "thickness");
    assert_eq!(refused("bracket", json!({"kind": "post", "post_diameter": 3})), "post_diameter");
    assert_eq!(refused("bracket", json!({"fixing": "custom", "hole": 9})), "hole");
}

// ---- steering ------------------------------------------------------------------------------------

#[test]
fn the_steering_reply_gives_the_wheels_angles_over_the_range_and_the_ackermann_error() {
    let (_, out) = built("steering", json!({}));
    let a = &out["ackermann"];
    // L 260 and w 160 at 1/10: the textbook arm angle is atan(w / 2L).
    assert_eq!(a["textbook_angle_deg"], json!(((80f64 / 260.0).atan().to_degrees() * 10.0).round() / 10.0));
    let range = a["range"].as_array().unwrap();
    assert_eq!(range.len(), 6);
    // Each step: the inside wheel's angle, the outside one's and the ideal outside one for
    // Ackermann, cot δo − cot δi = w / L, and the error between them.
    for row in range {
        let inside = num(&row["inside_deg"]).to_radians();
        let ideal = (1.0 / (1.0 / inside.tan() + 160.0 / 260.0)).atan().to_degrees();
        assert!((num(&row["ideal_outside_deg"]) - ideal).abs() < 0.06, "{row}");
        assert!((num(&row["outside_deg"]) - num(&row["ideal_outside_deg"]) - num(&row["error_deg"])).abs() < 0.11, "{row}");
    }
    assert_eq!(range.last().unwrap()["inside_deg"], json!(30.0));
    // Solved for 100 %: the outside wheel within half a degree of Ackermann's over the range.
    assert!(num(&a["worst_error_deg"]) < 0.5, "{a}");
    assert!(num(&a["turning_radius_mm"]) > 400.0 && num(&a["turning_radius_mm"]) < 700.0, "{a}");
}

#[test]
fn parallel_steering_turns_both_wheels_alike_and_anti_ackermann_the_outside_one_more() {
    let (_, out) = built("steering", json!({"ackermann": 0}));
    for row in out["ackermann"]["range"].as_array().unwrap() {
        assert!((num(&row["inside_deg"]) - num(&row["outside_deg"])).abs() < 0.6, "{row}");
    }
    let (_, out) = built("steering", json!({"ackermann": -30}));
    let last = out["ackermann"]["range"].as_array().unwrap().last().unwrap().clone();
    assert!(num(&last["outside_deg"]) > num(&last["inside_deg"]), "{last}");
}

#[test]
fn a_bellcrank_linkage_closes_its_loops_through_the_saver_and_the_knuckles() {
    let (h, out) = built("steering", json!({}));
    let components: Vec<&str> = out["components"].as_array().unwrap().iter().map(|c| c.as_str().unwrap()).collect();
    for part in ["Servo saver 25T", "Bellcrank", "Bellcrank post", "Knuckle left", "Knuckle right", "Standard servo (reference)"] {
        assert!(components.contains(&part), "{part}: {components:?}");
    }
    // The tie rods and the drag link are the ball joint's printed links.
    assert!(components.iter().any(|c| c.starts_with("Tie rod 6 x")) && components.contains(&"Drag link 6 x 55"), "{components:?}");
    // The saver, the bellcrank and both knuckles turn; each link swings on a ball at each end.
    assert_eq!(kinds(&h, "revolute"), 4);
    assert_eq!(kinds(&h, "ball"), 6);
    // Every joint's name is its own.
    let names: std::collections::BTreeSet<&str> = joints(&h).iter().map(|j| j["name"].as_str().unwrap()).collect();
    assert_eq!(names.len(), joints(&h).len());
    // The knuckles' stub axle is one part placed twice.
    assert_eq!(h.comps.iter().find(|c| c.name.starts_with("Stub axle")).unwrap().placed.len(), 2);
    assert_eq!(out["servo"]["saver"]["spline"], json!("25T Ø6.0 (Futaba)"));
    // The saver's spline: Ø6 + 0.2 of compensation + 0.1 of calibration.
    assert_eq!(out["servo"]["saver"]["bore_mm"], json!(6.3));
}

#[test]
fn a_rack_slides_on_its_rail_coupled_to_the_pinion() {
    let (h, out) = built("steering", json!({"mechanism": "rack"}));
    assert_eq!(out["mechanism"], json!("rack"));
    assert_eq!(kinds(&h, "slider"), 1);
    assert_eq!(h.args("joint.rack_pinion").len(), 1);
    let rack = &out["linkage"]["rack_mm"];
    assert_eq!(rack["balls_apart"], json!(55.0));
    // The servo turns the pinion as far as the rack's travel over its pitch radius.
    let travel = num(&rack["travel_each_way"]);
    let pitch_r = num(&out["linkage"]["pinion"]["pitch_radius_mm"]);
    assert!((num(&out["servo"]["turn_each_way_deg"]) - (travel / pitch_r).to_degrees()).abs() < 0.06);
    assert!(out["linkage"]["rail"]["grid_holes"].as_u64().unwrap() >= 2);
}

#[test]
fn without_knuckles_the_reply_says_what_arms_to_give_them() {
    let (_, out) = built("steering", json!({"knuckles": false}));
    assert!(!out["components"].as_array().unwrap().iter().any(|c| c.as_str().unwrap().starts_with("Knuckle")));
    let notes = out["notes"].as_array().unwrap();
    assert!(notes.iter().any(|n| n.as_str().unwrap().starts_with("give your knuckles 15 mm steering arms")), "{notes:?}");
}

#[test]
fn the_wheel_sets_the_linkage_s_height_without_knuckles_too() {
    // Without knuckles the balls stand 8 mm over the hub, half the wheel up: a 120 mm wheel's 68.
    for mechanism in ["bellcrank", "rack"] {
        let (_, out) = built("steering", json!({"mechanism": mechanism, "knuckles": false, "wheel": 120}));
        assert_eq!(num(&out["linkage"]["balls_height_mm"]), 68.0, "{mechanism}");
        let (_, small) = built("steering", json!({"mechanism": mechanism, "knuckles": false}));
        assert_eq!(num(&small["linkage"]["balls_height_mm"]), 85.0 / 2.0 + 8.0, "{mechanism}");
        // With them, the knuckles stand on the same wheel.
        let (_, with) = built("steering", json!({"mechanism": mechanism, "wheel": 120}));
        assert!(num(&with["linkage"]["balls_height_mm"]) > 60.0, "{mechanism}: {}", with["linkage"]);
    }
}

#[test]
fn a_bought_horn_screws_to_the_saver_and_a_micro_servo_takes_its_spline() {
    let (h, out) = built("steering", json!({"horn": "bought", "horn_radius": 7.5, "arm": 18, "kingpins": 220}));
    assert_eq!(out["servo"]["saver"]["horn_screws_at_mm"], json!(7.5));
    assert!(out["components"].as_array().unwrap().iter().any(|c| c == "Servo saver horn"));
    assert!(!features(&h).iter().any(|f| f.ends_with("spline")));
    let (_, out) = built("steering", json!({"servo": "micro"}));
    assert_eq!(out["servo"]["saver"]["spline"], json!("21T Ø5.0"));
}

#[test]
fn steering_refuses_what_the_servo_or_the_car_cannot_take() {
    assert_eq!(refused("steering", json!({"kingpins": 90})), "kingpins");
    assert_eq!(refused("steering", json!({"arm": 40, "kingpins": 160})), "kingpins");
    assert_eq!(refused("steering", json!({"mechanism": "rack", "arm": 40, "kingpins": 400, "lock": 45})), "arm");
}

#[test]
fn the_knuckles_and_the_steering_from_the_scale_go_together_at_every_scale() {
    // A knuckle's arm from the scale is the scale's (15 mm at 1/10, 9.5 at 1/16, 8.5 at 1/18, 6.5 at
    // 1/24, 5.5 at 1/28), as main's, and so is a rack's: the rack steering and a knuckle on ball
    // studs from the scale go together at every scale, with main's kingpins (the scale's, or from
    // 1/22 as far apart as the rack's rail needs), and a kingpin knuckle down to 1/12. The
    // bellcranks' arms from the scale are the same down to 1/12; from 1/16 they are longer (12 mm,
    // for the servo saver's ball seats, between 120 mm of kingpins), and their reply's note gives
    // the arm, with which either knuckle goes with them. Issue 97: a kingpin knuckle keeps the arm it
    // is given or the scale's, its C-hub relieved clear of the arm's parts through the lock, the tie
    // rod behind or in front, down to 1/12; from 1/16 the scale's arm meets its C-hub even straight
    // on (the arm's ball, cup and tie rod do not scale), and it is lengthened as far as clears it,
    // which its reply gives for the steering: the rack given that arm goes with it. Either way the
    // linkage steers either wheel to the 30° lock as the inside one.
    use crate::entries::{knuckle, steering, Ctx};
    use crate::schema::Params;
    for n in SWEEP_SCALES {
        let mut h = Fake::default();
        h.set_param("omi_scale", &n.to_string(), "");
        let ctx = Ctx::read(&mut h).unwrap();
        let kp = |v: Value| knuckle::plan(&Params::check(&knuckle::entry(), &v).unwrap(), &ctx).unwrap();
        let plain = steering::scale_arm(&ctx);
        let main_arm = [(8, 19.0), (10, 15.0), (12, 12.5), (16, 9.5), (18, 8.5), (24, 6.5), (28, 5.5)].iter().find(|m| m.0 == n).unwrap().1;
        assert_eq!(plain, main_arm, "1/{n}");
        let scale_kingpins = crate::entries::sized(0.0, 160.0, 1.0, 1.0, ctx.scale);
        for mechanism in ["rack", "bellcrank"] {
            let values = json!({"mechanism": mechanism});
            let entry = steering::entry();
            let q = Params::check(&entry, &values).unwrap();
            let s = steering::plan(&q, &ctx).unwrap();
            let note = steering::lengthened_note(&q, &ctx, s.arm);
            // The arm the knuckles are to be given: the scale's, or the note's.
            let arm = if mechanism == "rack" || n <= 12 {
                assert!(s.arm == plain && note.is_none(), "1/{n} {mechanism}: {} {note:?}", s.arm);
                if mechanism == "rack" && n >= 22 {
                    assert!(s.kingpins > scale_kingpins, "1/{n}: {}", s.kingpins);
                } else {
                    assert_eq!(s.kingpins, scale_kingpins, "1/{n} {mechanism}");
                }
                None
            } else {
                assert!(s.arm == 12.0 && s.kingpins == 120.0, "1/{n}: {} {}", s.arm, s.kingpins);
                let note = note.unwrap_or_else(|| panic!("1/{n}: no note of the longer arm"));
                let given = note.split("(Steering arm ").nth(1).and_then(|t| t.split(" mm)").next()).and_then(|t| t.parse::<f64>().ok()).unwrap_or_else(|| panic!("{note}"));
                assert_eq!(given, s.arm, "{note}");
                Some(given)
            };
            let range = s.linkage.range(s.lock, 6).unwrap_or_else(|| panic!("1/{n} {mechanism}: the lock is out of the linkage's reach"));
            let last = range.last().unwrap();
            assert!((last.inner - 30.0).abs() < 1e-6 && last.outer > 0.0 && last.outer < last.inner, "1/{n} {mechanism}: {} {}", last.inner, last.outer);
            // Either knuckle from the scale, or given the note's arm, has the steering's arm, and
            // a kingpin knuckle keeps it clear of its C-hub, with the arm angle the steering solves;
            // from 1/16 a kingpin knuckle from the scale lengthens the rack's, and the rack given
            // that goes with it.
            for pivot in ["balls", "kingpin"] {
                for beta in [None, Some((s.linkage.beta * 10.0).round() / 10.0)] {
                    let mut v = json!({"pivot": pivot});
                    if let Some(a) = arm {
                        v["arm"] = json!(a);
                    }
                    if let Some(b) = beta {
                        v["beta"] = json!(b);
                    }
                    let k = kp(v.clone());
                    let (a, _, behind) = k.arm.unwrap();
                    assert!(behind == s.behind && k.lock == s.lock, "1/{n} {mechanism} {v}");
                    if pivot == "kingpin" && arm.is_none() && n >= 16 {
                        assert!(k.arm_from == Some(plain) && a > plain && k.arm_clears && k.clear_lock.is_none(), "1/{n} {mechanism} {v}: {a} from {:?}", k.arm_from);
                        // Not a silent mismatch: the knuckle's reply gives its arm and the rack's
                        // from the scale, and the rack's reply, for the arm angle it solves, the
                        // knuckle's arm.
                        let given_of = |note: &str| note.split("(Steering arm ").nth(1).and_then(|t| t.split(" mm)").next()).and_then(|t| t.parse::<f64>().ok());
                        let kn = knuckle::lengthened_note(&k).unwrap_or_else(|| panic!("1/{n} {v}: no note of the longer arm"));
                        assert!(given_of(&kn) == Some(a) && kn.contains(&format!("a rack's arm from the scale ({} mm)", crate::entries::mm(plain))), "1/{n} {v}: {kn}");
                        let rack_note = steering::kingpin_note(&q, &ctx, &s);
                        if mechanism == "rack" && beta.is_some() {
                            let rn = rack_note.unwrap_or_else(|| panic!("1/{n} {v}: the rack's reply does not give the kingpin knuckle's arm"));
                            assert!(given_of(&rn) == Some(a), "1/{n} {v}: {rn}");
                        } else if mechanism == "bellcrank" {
                            assert!(rack_note.is_none(), "1/{n}: {rack_note:?}");
                        }
                        let mut sv = values.clone();
                        sv["arm"] = json!(a);
                        let given = steering::plan(&Params::check(&entry, &sv).unwrap(), &ctx).unwrap_or_else(|e| panic!("1/{n} rack given {a}: {e:?}"));
                        let last = *given.linkage.range(given.lock, 6).unwrap().last().unwrap();
                        assert!(given.arm == a && (last.inner - 30.0).abs() < 1e-6 && given.kingpins >= scale_kingpins, "1/{n} rack given {a}: {} {}", given.arm, given.kingpins);
                        let mut kv = v.clone();
                        kv["arm"] = json!(a);
                        let kept = kp(kv);
                        assert!(kept.arm.unwrap().0 == a && kept.clear_lock.is_none(), "1/{n} {v} given {a}");
                    } else {
                        assert!(a == s.arm, "1/{n} {mechanism} {v}: {a} for {}", s.arm);
                        if pivot == "kingpin" {
                            assert!(k.arm_from.is_none() && (k.arm_clears || arm.is_some()) && k.clear_lock.is_none(), "1/{n} {mechanism} {v}: lengthened from {:?}, clear to {:?}", k.arm_from, k.clear_lock);
                            // The kingpin knuckle keeps the rack's arm: the rack's reply says nothing of it.
                            if mechanism == "rack" && beta.is_some() {
                                let rack_note = steering::kingpin_note(&q, &ctx, &s);
                                assert!(rack_note.is_none(), "1/{n} {v}: {rack_note:?}");
                            }
                        }
                    }
                }
            }
        }
        // Issue 97 with the tie rod in front too: the scale's arm kept and clear down to 1/12, and
        // from 1/16 lengthened as far as clears.
        let k = kp(json!({"pivot": "kingpin", "steer": "front"}));
        let a = k.arm.unwrap().0;
        assert!(k.arm_clears && k.clear_lock.is_none() && if n <= 12 { a == plain && k.arm_from.is_none() } else { a > plain && k.arm_from == Some(plain) }, "1/{n} in front: {a} from {:?}", k.arm_from);
    }
    // The reply carries the note.
    let (_, out) = built_at(16, "steering", json!({}));
    assert!(out["notes"].as_array().unwrap().iter().filter_map(Value::as_str).any(|t| t.contains("the scale's 9.5 lengthened") && t.contains("(Steering arm 12 mm)")), "{}", out["notes"]);
    // The rack's arm is the scale's, and its reply gives the kingpin knuckle's longer one; the
    // kingpin knuckle's gives its own and the rack's.
    let (_, out) = built_at(16, "steering", json!({"mechanism": "rack"}));
    let notes: Vec<&str> = out["notes"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(notes.iter().all(|t| !t.contains("bellcranks' balls")) && notes.iter().any(|t| t.contains("a kingpin knuckle from the scale has a 10.5 mm steering arm here, the scale's 9.5 lengthened") && t.contains("(Steering arm 10.5 mm)")), "{notes:?}");
    let (_, out) = built_at(16, "knuckle", json!({"pivot": "kingpin"}));
    assert!(out["notes"].as_array().unwrap().iter().filter_map(Value::as_str).any(|t| t.contains("the steering arm is 10.5 mm, the scale's 9.5 lengthened") && t.contains("a rack's arm from the scale (9.5 mm)") && t.contains("(Steering arm 10.5 mm)")), "{}", out["notes"]);
}

#[test]
fn a_link_too_long_for_a_ball_joint_is_refused_under_the_kingpins() {
    // 400 mm between the kingpins and 15 mm arms leave a drag link of 400 − 7 × 15 = 295 mm, past
    // the 250 a ball joint's link may be: refused under the steering's own field.
    assert_eq!(refused("steering", json!({"kingpins": 400})), "kingpins");
    let mut h = Fake::default();
    let Err(Failure::Input(_, why)) = build(&mut h, "steering", json!({"kingpins": 400})) else { panic!() };
    assert!(why.contains("drag link 295 mm long") && why.contains("250"), "{why}");
    // Longer arms shorten it enough.
    let (_, out) = built("steering", json!({"kingpins": 400, "arm": 22}));
    assert!(num(&out["linkage"]["drag_link_mm"]) <= 250.0, "{}", out["linkage"]);
}

/// A point or a direction the fake was given.
fn vec3(v: &Value) -> [f64; 3] {
    [num(&v[0]), num(&v[1]), num(&v[2])]
}

/// How far the reply's Ackermann table strays from the linkage as it is built, degrees: the
/// knuckles turning about the steering axes the fake was given, their arms' balls where its ball
/// joints are, the rack sliding along its joint's line. At each row the rack goes as far as turns
/// the left knuckle to the inside angle, its tie rod as long as it is built; the right knuckle
/// turns to what its own tie rod then makes it, against the table's outside angle.
fn ackermann_as_built(h: &Fake, out: &Value) -> f64 {
    use geometry::{add, dot, norm, rotate, scale, sub};
    let js = joints(h);
    let axis = |name: &str| {
        let j = js.iter().find(|j| j["name"] == json!(name)).unwrap();
        (vec3(&j["at"]["point"]), vec3(&j["at"]["z"]))
    };
    let sides = [axis("Knuckle left axis"), axis("Knuckle right axis")];
    let slide = vec3(&js.iter().find(|j| j["type"] == json!("slider")).unwrap()["at"]["z"]);
    let balls: Vec<[f64; 3]> = js.iter().filter(|j| j["type"] == json!("ball")).map(|j| vec3(&j["at"]["point"])).collect();
    // Each knuckle's arm's ball is the ball nearest its axis; the rack's, the other on its side.
    let off = |p: [f64; 3], side: usize| {
        let (q, n) = sides[side];
        let d = sub(p, q);
        norm(sub(d, scale(n, dot(d, n))))
    };
    let pick = |side: usize| {
        let mine: Vec<[f64; 3]> = balls.iter().copied().filter(|b| (b[1] > 0.0) == (side == 0)).collect();
        let arm = *mine.iter().min_by(|a, b| off(**a, side).total_cmp(&off(**b, side))).unwrap();
        let rack = *mine.iter().find(|b| **b != arm).unwrap();
        (arm, rack)
    };
    let [(arm_l, seat_l), (arm_r, seat_r)] = [pick(0), pick(1)];
    let (tie_l, tie_r) = (norm(sub(arm_l, seat_l)), norm(sub(arm_r, seat_r)));
    let turned = |side: usize, ball: [f64; 3], deg: f64| {
        let (q, n) = sides[side];
        add(q, rotate(sub(ball, q), n, deg.to_radians()))
    };
    let mut worst: f64 = 0.0;
    for row in out["ackermann"]["range"].as_array().unwrap() {
        let (inside, outside) = (num(&row["inside_deg"]), num(&row["outside_deg"]));
        // |w − s·slide| = the tie rod: the rack's travel s, the root nearer straight on.
        let w = sub(turned(0, arm_l, inside), seat_l);
        let b = dot(w, slide);
        let root = (b * b - dot(w, w) + tie_l * tie_l).sqrt();
        let s = if (b - root).abs() < (b + root).abs() { b - root } else { b + root };
        let seat = add(seat_r, scale(slide, s));
        let miss = |deg: f64| norm(sub(turned(1, arm_r, deg), seat)) - tie_r;
        // The right knuckle's angle near the table's: where its tie rod fits, by halves.
        let (mut lo, mut hi) = (outside - 10.0, outside + 10.0);
        assert!(miss(lo) * miss(hi) < 0.0, "{row}: no outside angle near the table's");
        for _ in 0..60 {
            let mid = (lo + hi) / 2.0;
            if miss(mid) * miss(lo) <= 0.0 {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        worst = worst.max(((lo + hi) / 2.0 - outside).abs());
    }
    worst
}

#[test]
fn the_ackermann_table_is_the_linkage_as_built() {
    // Caster leans the steering axes back and KPI in, and the arms' balls stand up the knuckles:
    // the table is what the knuckles do about those axes, to its tenth of a degree.
    for params in [
        json!({"mechanism": "rack"}),
        json!({"mechanism": "rack", "caster": 20, "kpi": 10}),
        json!({"mechanism": "rack", "kpi": 15}),
        json!({"mechanism": "rack", "caster": 25, "steer": "front", "ackermann": 60}),
    ] {
        let (h, out) = built("steering", params.clone());
        let worst = ackermann_as_built(&h, &out);
        assert!(worst < 0.1, "{params}: the table's outside angles stray {worst}° from the linkage as built");
        // The reply gives the arm's ball as the knuckle puts it, which the table is solved for.
        let ball = &out["steering_arm"]["ball"];
        assert!(num(&ball["length_mm"]) > 0.0 && num(&ball["angle_deg"]).abs() < 90.0, "{ball}");
    }
}

#[test]
fn the_saver_s_ball_seats_stand_on_its_arms_past_its_spokes() {
    // A bought horn's saver is larger than a spline's: a 15 mm arm's seats would fall in the
    // pockets between its spokes, and so would a 9.5 mm arm's on a spline.
    assert_eq!(refused("steering", json!({"horn": "bought", "arm": 15})), "arm");
    assert_eq!(refused("steering", json!({"knuckles": false, "horn": "bought", "horn_radius": 7.5, "arm": 15})), "arm");
    assert_eq!(refused("steering", json!({"arm": 9.5, "kingpins": 160})), "arm");
    // Arms from the scale reach past the spokes, a bought horn's and at 1/16 too, the kingpins
    // from the scale as far apart as they then need.
    let (_, horn) = built_at(10, "steering", json!({"horn": "bought"}));
    assert!(num(&horn["steering_arm"]["length_mm"]) >= 20.0 && num(&horn["ackermann"]["kingpins_mm"]) >= 9.0 * 20.0 + 12.0, "{}", horn["steering_arm"]);
    // At 1/16 the scale's arm is 9.5: raised to what puts the 4.8 mm balls' M2 seats past the spokes.
    let (_, small) = built_at(16, "steering", json!({}));
    assert!(num(&small["steering_arm"]["length_mm"]) > 9.5 && num(&small["steering_arm"]["length_mm"]) < 12.5, "{}", small["steering_arm"]);
    // Where they fit, each seat's pilot has its wall clear of the pockets.
    let cases = [(10, json!({})), (10, json!({"servo": "micro"})), (10, json!({"horn": "bought", "horn_radius": 3})), (10, json!({"knuckles": false, "horn": "bought", "horn_radius": 7.5, "arm": 18, "kingpins": 220})), (10, json!({"horn": "bought"})), (16, json!({})), (28, json!({}))];
    for (n, params) in cases {
        let (h, out) = built_at(n, "steering", params.clone());
        let saver = out["components"].as_array().unwrap().iter().filter_map(Value::as_str).find(|c| c.starts_with("Servo saver")).unwrap().to_string();
        let pockets = h.sketch(&format!("{saver} spokes profile")).unwrap();
        let seats = h.sketch(&format!("{saver} seats profile")).unwrap();
        assert_eq!(seats.len(), 2, "{params}");
        for seat in &seats {
            let outline::Piece::Circle { c, r } = seat else { panic!("{params}: {seat:?}") };
            let clear = -outline::clearance(&pockets, *c) - r;
            assert!(clear >= 1.6 - 1e-6, "{params}: a seat {clear} mm from the pockets");
        }
    }
}

#[test]
fn the_saver_s_spokes_are_two_lines_thick_square_to_their_length_from_hub_to_ring() {
    // Each pocket's sides end on its arcs, so the sketch is drawn as planned, and each spoke's
    // sides, one from each pocket beside it, are parallel and two lines apart: on a spline, a
    // micro's, a bought horn's small and large hub, and a pinion's.
    let cases = [(10, json!({})), (10, json!({"servo": "micro"})), (10, json!({"horn": "bought", "horn_radius": 3})), (10, json!({"knuckles": false, "horn": "bought", "horn_radius": 7.5, "arm": 18, "kingpins": 220})), (10, json!({"horn": "bought"})), (10, json!({"mechanism": "rack"})), (28, json!({}))];
    let wall = crate::settings::Printer::default().min_wall();
    for (n, params) in cases {
        let (h, out) = built_at(n, "steering", params.clone());
        let saver = out["components"].as_array().unwrap().iter().filter_map(Value::as_str).find(|c| c.starts_with("Servo saver")).unwrap().to_string();
        let pieces = h.sketch(&format!("{saver} spokes profile")).unwrap();
        let mut sides: Vec<([f64; 2], [f64; 2])> = Vec::new();
        for (k, piece) in pieces.iter().enumerate() {
            if let outline::Piece::Line(pts) = piece {
                let (a, b) = (pts[0], pts[pts.len() - 1]);
                for (end, next) in [(a, &pieces[(k + pieces.len() - 1) % pieces.len()]), (b, &pieces[(k + 1) % pieces.len()])] {
                    let outline::Piece::Arc { c, a: from, .. } = next else { panic!("{params}: {next:?}") };
                    let r = (from[0] - c[0]).hypot(from[1] - c[1]);
                    assert!(((end[0] - c[0]).hypot(end[1] - c[1]) - r).abs() < 1e-6, "{params}: a side's end {end:?} off its arc ({r} mm round)");
                }
                sides.push((a, b));
            }
        }
        assert_eq!(sides.len(), 6, "{params}");
        let along = |s: ([f64; 2], [f64; 2])| {
            let (dx, dy) = (s.1[0] - s.0[0], s.1[1] - s.0[1]);
            let l = dx.hypot(dy);
            [dx / l, dy / l]
        };
        for k in 0..3 {
            // Pocket k's second side and pocket k + 1's first are spoke k + 1's.
            let (back, round) = (sides[2 * k + 1], sides[(2 * k + 2) % 6]);
            let (u, v) = (along(back), along(round));
            assert!((u[0] * v[1] - u[1] * v[0]).abs() < 1e-6, "{params}: spoke {k}'s sides {u:?} and {v:?} not parallel");
            for p in [round.0, round.1] {
                let apart = ((p[0] - back.0[0]) * u[1] - (p[1] - back.0[1]) * u[0]).abs();
                assert!((apart - wall).abs() < 1e-5, "{params}: spoke {k} {apart} mm thick, not {wall}");
            }
        }
    }
}

#[test]
fn a_rack_s_kingpins_from_the_scale_leave_its_rail_room_past_the_travel() {
    // Down to 1/21 the scale's kingpins leave the rack's rail 5 mm each way past its travel; from
    // 1/22 they are as far apart as that needs, and no further.
    for n in [10, 16, 21, 22, 25, 28] {
        let (_, out) = built_at(n, "steering", json!({"mechanism": "rack"}));
        let kingpins = num(&out["ackermann"]["kingpins_mm"]);
        let scale = (1600.0 / f64::from(n)).round();
        let rail = num(&out["linkage"]["rail"]["length_mm"]);
        assert!(rail >= 10.0 - 1e-6, "1/{n}: a {rail} mm rail");
        if n <= 21 {
            assert_eq!(kingpins, scale, "1/{n}");
        } else {
            assert!(kingpins > scale && rail < 12.0, "1/{n}: {kingpins} mm kingpins, a {rail} mm rail");
        }
    }
}

#[test]
fn the_tie_rods_cups_take_the_arms_studs_as_kpi_and_caster_tilt_them() {
    // KPI tilts the arms' studs against the tie rods' cups, and caster turns them further as the
    // knuckles steer: the cups let them swing that far, or the steering is refused.
    for mechanism in ["bellcrank", "rack"] {
        let (_, out) = built("steering", json!({"mechanism": mechanism}));
        let cups = &out["linkage"]["tie_rod_cups_deg"];
        let (tilt, swing) = (num(&cups["tilt_to_lock"]), num(&cups["swing"]));
        assert!(tilt > 1.0 && tilt <= swing && swing >= 15.0, "{mechanism}: {cups}");
        let (_, kpi) = built("steering", json!({"mechanism": mechanism, "kpi": 8, "caster": 15}));
        let more = num(&kpi["linkage"]["tie_rod_cups_deg"]["tilt_to_lock"]);
        assert!(more > 8.0 && more > tilt && more <= swing, "{mechanism}: {more}");
        assert_eq!(refused("steering", json!({"mechanism": mechanism, "kpi": 15, "caster": 30})), "kpi");
        assert_eq!(refused("steering", json!({"mechanism": mechanism, "caster": 30, "lock": 45, "ackermann": 0})), "caster");
    }
    // The cups' swing the reply gives is the ball joint's, its stud's flange against the cup's top.
    let (_, link) = built("balljoint", json!({"kind": "link"}));
    let (_, steering) = built("steering", json!({}));
    assert_eq!(steering["linkage"]["tie_rod_cups_deg"]["swing"], link["cup"]["misalignment_deg"]);
}

// ---- every entry ---------------------------------------------------------------------------------

/// Every command as its form opens, and the steering's other mechanism.
fn defaults() -> Vec<(&'static str, Value)> {
    let mut all: Vec<(&'static str, Value)> = entries::all().iter().map(|e| (e.name, json!({}))).collect();
    all.push(("steering", json!({"mechanism": "rack"})));
    all
}

#[test]
fn every_command_builds_with_its_defaults_at_every_scale() {
    // A size left at 0 is the scale's, and a form's defaults build at every scale a model takes,
    // 1/8 to 1/28.
    let mut refused = Vec::new();
    for n in 8..=28 {
        for (entry, params) in defaults() {
            let mut h = Fake::default();
            h.set_param("omi_scale", &n.to_string(), "");
            if let Err(e) = build(&mut h, entry, params.clone()) {
                refused.push(format!("1/{n} {entry} {params}: {e:?}"));
            }
        }
    }
    assert!(refused.is_empty(), "{} refused:\n{}", refused.len(), refused.join("\n"));
}

#[test]
fn the_choices_that_take_sizes_from_the_scale_build_at_every_scale() {
    // The choices whose sizes the scale gives and the checks weigh: a bought horn's saver and a
    // micro's, bought balls and their rods, screwed cups and links, pins on bearings or screws,
    // studs and kingpins.
    let variants = [
        ("steering", json!({"horn": "bought"})),
        ("steering", json!({"horn": "bought", "mechanism": "rack"})),
        ("steering", json!({"servo": "micro"})),
        ("steering", json!({"servo": "micro", "mechanism": "rack"})),
        ("steering", json!({"spline": "15t"})),
        ("steering", json!({"ball": "bought", "bought_ball": "auto"})),
        ("steering", json!({"rod": "threaded"})),
        ("steering", json!({"knuckles": false})),
        ("steering", json!({"knuckles": false, "mechanism": "rack"})),
        ("balljoint", json!({"kind": "stud"})),
        ("balljoint", json!({"kind": "link"})),
        ("balljoint", json!({"kind": "link", "rod": "threaded"})),
        ("balljoint", json!({"kind": "link", "rod": "turnbuckle"})),
        ("balljoint", json!({"cup": "screwed"})),
        ("balljoint", json!({"kind": "link", "cup": "screwed"})),
        ("balljoint", json!({"seat": "sliding"})),
        ("balljoint", json!({"seat": "press"})),
        ("balljoint", json!({"ball": "bought", "bought_ball": "auto"})),
        ("balljoint", json!({"kind": "link", "rod": "turnbuckle", "ball": "bought", "bought_ball": "auto"})),
        ("arm", json!({"type": "upper"})),
        ("arm", json!({"type": "trailing"})),
        ("arm", json!({"type": "trailing", "axle_bearing": "ball"})),
        ("arm", json!({"outer": "pin"})),
        ("arm", json!({"seat": "sliding"})),
        ("arm", json!({"pin": "steel"})),
        ("arm", json!({"pin": "screw"})),
        ("arm", json!({"bushing": "bearing"})),
        ("arm", json!({"pin": "steel", "bushing": "bearing"})),
        ("arm", json!({"pin": "screw", "bushing": "bearing"})),
        ("arm", json!({"ball": "bought", "bought_ball": "auto"})),
        ("knuckle", json!({"pivot": "kingpin"})),
        ("knuckle", json!({"type": "rear", "pivot": "pin"})),
        ("knuckle", json!({"type": "rear"})),
        ("knuckle", json!({"axle": "steel"})),
        ("knuckle", json!({"axle": "bearings"})),
        ("knuckle", json!({"ball": "bought", "bought_ball": "auto"})),
        ("shock", json!({"upper_end": "cup"})),
        ("shock", json!({"lower_end": "eye"})),
        ("shock", json!({"ball": "bought", "bought_ball": "auto"})),
    ];
    let mut refused = Vec::new();
    for n in 8..=28 {
        for (entry, params) in &variants {
            let mut h = Fake::default();
            h.set_param("omi_scale", &n.to_string(), "");
            if let Err(e) = build(&mut h, entry, params.clone()) {
                refused.push(format!("1/{n} {entry} {params}: {e:?}"));
            }
        }
    }
    assert!(refused.is_empty(), "{} refused:\n{}", refused.len(), refused.join("\n"));
}

#[test]
fn a_preview_leaves_out_the_print_faces_the_joints_and_the_bought_parts() {
    for entry in entries::all() {
        let mut h = Fake { preview: true, ..Fake::default() };
        let out = build(&mut h, entry.name, json!({})).unwrap();
        assert!(h.print_faces.is_empty(), "{}", entry.name);
        assert!(joints(&h).is_empty(), "{}", entry.name);
        assert!(!out["components"].as_array().unwrap().iter().any(|c| c.as_str().unwrap().contains("(reference)")), "{}", entry.name);
    }
}

#[test]
fn parts_go_into_the_design_whatever_component_is_active() {
    for entry in entries::all() {
        let mut h = Fake::default();
        let (holder, _) = h.add_component("Chassis", None);
        h.active = holder;
        build(&mut h, entry.name, json!({})).unwrap();
        assert!(h.comps.iter().filter(|c| c.id != holder).all(|c| c.parent == 0), "{}", entry.name);
        assert_eq!(h.active, holder, "{}: the active component again after the run", entry.name);
        assert!(!h.print_faces.is_empty());
    }
}

#[test]
fn the_largest_linkage_stays_within_its_host_calls() {
    let (h, _) = built("steering", json!({"rod": "turnbuckle", "ball": "bought"}));
    assert!(h.calls.len() < 400, "{} calls", h.calls.len());
    let (h, _) = built("steering", json!({}));
    assert!(h.calls.len() < 300, "{} calls", h.calls.len());
}

#[test]
fn every_print_face_lies_on_its_part_s_bed() {
    for (entry, params) in [
        ("balljoint", json!({"kind": "link", "cup": "screwed"})),
        ("arm", json!({"type": "trailing"})),
        ("knuckle", json!({"pivot": "kingpin"})),
        ("steering", json!({"mechanism": "rack"})),
        ("steering", json!({})),
        ("shock", json!({})),
        ("shock", json!({"damper": "oil", "shaft": "steel", "upper_end": "cup", "lower_end": "eye"})),
        ("shock", json!({"damper": "oil", "shaft": "steel", "body": "pipe", "upper_end": "cup"})),
        ("block", json!({"kind": "bent"})),
        ("block", json!({"kind": "pin", "pin": "snap"})),
        ("block", json!({"kind": "cube", "grid": "toy"})),
        ("bracket", json!({})),
        ("bracket", json!({"kind": "tower", "grid": "toy"})),
        ("bracket", json!({"kind": "clamp"})),
        ("bracket", json!({"kind": "servo", "servo": "micro"})),
        ("bracket", json!({"kind": "steering"})),
    ] {
        let (h, out) = built(entry, params.clone());
        for (body, _, at) in &h.print_faces {
            if body.starts_with("Shock tower") {
                // A tower prints on its −X end.
                assert!((num(&at[0]) + num(&out["tower_mm"]["width"]) / 2.0).abs() < 1e-6, "{entry} {params}: {body}");
            } else {
                assert_eq!(num(&at[2]), 0.0, "{entry} {params}: {body}");
            }
        }
    }
}

// ---- Edit part --------------------------------------------------------------------------------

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

fn close(a: [f64; 3], b: [f64; 3]) {
    assert!((0..3).all(|i| (a[i] - b[i]).abs() < 1e-6), "{a:?} is not {b:?}");
}

fn v3(v: &Value) -> [f64; 3] {
    [num(&v[0]), num(&v[1]), num(&v[2])]
}

/// `into` with the keys of `from` laid over it.
fn merge(into: &mut Value, from: &Value) {
    for (k, v) in from.as_object().unwrap() {
        into[k] = v.clone();
    }
}

#[test]
fn every_entry_is_editable_and_edit_part_opens_the_form_that_made_a_part() {
    assert_eq!(EDITABLE.to_vec(), entries::all().iter().map(|e| e.name).collect::<Vec<_>>());
    let mut h = Fake::default();
    assert_eq!(edit(&mut h, "steering", json!({"ackermann": 80}))["record"], json!("1"));
    assert_eq!(edit(&mut h, "block", json!({"holes": 5}))["record"], json!("2"));
    // A knuckle the steering made opens the steering's form; a picked face of the beam its own.
    let opened = edit(&mut h, "edit", json!({"part": [{"type": "body", "name": "Knuckle right"}]}));
    assert_eq!((opened["entry"].clone(), opened["record"].clone()), (json!("steering"), json!("1")));
    assert_eq!(h.forms.last().unwrap(), &("steering".to_string(), json!({"ackermann": 80, "op": "1"})));
    let beam = h.bodies().into_iter().map(|(b, _)| b).find(|b| b.starts_with("Beam")).unwrap();
    let opened = edit(&mut h, "edit", json!({"part": [{"type": "face", "body": beam, "index": 2}]}));
    assert_eq!((opened["entry"].clone(), opened["record"].clone()), (json!("block"), json!("2")));
}

#[test]
fn an_arm_moved_and_swung_is_changed_where_it_is_and_swings_as_far_again() {
    use model::Place;
    let mut h = Fake::default();
    edit(&mut h, "arm", json!({}));
    let occurrences: Vec<u64> = h.comps.iter().map(|c| c.placed[0].0).collect();
    let built: Vec<Place> = occurrences.iter().map(|o| place(&h, *o)).collect();
    let axis = h.args("joint.as_built").into_iter().find(|j| j["type"] == json!("revolute")).unwrap()["at"].clone();
    // The user stands the corner on the chassis a quarter turn round and 40 up, and swings the arm
    // 12 degrees on its pin.
    let user = Place::about_z(std::f64::consts::FRAC_PI_2).then(&Place::shift([30.0, -20.0, 40.0]));
    for (o, at) in occurrences.iter().zip(&built) {
        h.put(*o, at.then(&user).matrix());
    }
    h.joints.iter_mut().find(|j| j.kind == "revolute").unwrap().value = 12.0;
    h.forget_calls();
    let out = edit(&mut h, "arm", json!({"length": 80, "op": "1"}));
    assert_eq!((out["edited"].clone(), out["record"].clone()), (json!("in place"), json!("1")));
    // Its parts' revolves and cylinders, given in the design's coordinates, change with each part
    // back at its origin, as a new run builds it.
    let names = h.names();
    let parked = names.iter().position(|n| *n == "occurrence.move").unwrap();
    assert!(names.iter().position(|n| *n == "timeline.redefine").is_some_and(|changed| parked < changed), "{names:?}");
    assert!(h.args("occurrence.move").iter().any(|m| m["to_matrix"] == json!(Place::HOME.matrix())));
    // The same components, the arm named for its new length.
    assert!(h.args("component.create").is_empty());
    assert_eq!(h.comps.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["Lower arm 80", "Arm mount 30", "Hinge pin 3 x 41.6", "Pin clip 3"]);
    // Its joints made again, as many as a new run makes, the arm swung as far as it was, about
    // its pin where the user put it.
    let mut fresh = Fake::default();
    build(&mut fresh, "arm", json!({"length": 80})).unwrap();
    assert_eq!(h.joints.len(), fresh.joints.len());
    assert_eq!(h.joints.iter().find(|j| j.kind == "revolute").unwrap().value, 12.0);
    let pivot = h.args("joint.as_built").into_iter().find(|j| j["type"] == json!("revolute")).unwrap()["at"].clone();
    close(v3(&pivot["z"]), user.direction(v3(&axis["z"])));
    close(v3(&pivot["point"]), user.point(v3(&axis["point"])));
    for (o, at) in occurrences.iter().zip(&built).skip(1) {
        close(place(&h, *o).at, at.then(&user).at);
    }
    assert_eq!(out["print_faces"].as_array().unwrap().len(), 4);
}

#[test]
fn a_shock_is_changed_with_its_coils_following_its_end_again() {
    let mut h = Fake::default();
    edit(&mut h, "shock", json!({}));
    // The user pushes the end 10 mm in: the coils follow it.
    h.joints.iter_mut().find(|j| j.name == "Shock end 95 slide").unwrap().value = 10.0;
    for (change, how) in [(json!({"stroke": 25}), "in place"), (json!({"length": 110}), "rebuilt")] {
        h.forget_calls();
        let mut given = change.clone();
        given["op"] = json!("1");
        let out = edit(&mut h, "shock", given);
        assert_eq!(out["edited"], json!(how), "{change}");
        // As many joints and couplings as a new run makes: each coil linked to the end again,
        // the end pushed in as far as it was, and the coils left to follow it.
        let mut whole = h.storage["records"]["1"]["params"].clone();
        merge(&mut whole, &change);
        let mut fresh = Fake::default();
        build(&mut fresh, "shock", whole.clone()).unwrap();
        assert_eq!((h.joints.len(), h.links.len()), (fresh.joints.len(), fresh.links.len()), "{whole}");
        let end = h.joints.iter().find(|j| j.name.starts_with("Shock end") && j.kind == "slider").unwrap();
        assert_eq!(end.value, 10.0, "{change}");
        assert!(h.links.iter().all(|(a, _)| *a == end.id), "{:?}", h.links);
        let driven: Vec<&Value> = h.args("joint.drive").into_iter().filter(|d| num(&d["value"]) != 0.0).collect();
        assert_eq!(driven, [&json!({"joint": end.id, "value": 10.0})], "{change}");
    }
}

#[test]
fn the_steering_is_changed_in_place_with_its_loop_of_joints_and_the_rack_with_its_coupling() {
    for (mechanism, links) in [("bellcrank", 0), ("rack", 1)] {
        let mut h = Fake::default();
        edit(&mut h, "steering", json!({"mechanism": mechanism}));
        let comps: Vec<u64> = h.comps.iter().map(|c| c.id).collect();
        let saver = h.joints.iter().position(|j| j.name.starts_with("Servo saver") && j.kind == "revolute").unwrap();
        h.joints[saver].value = 10.0;
        h.forget_calls();
        let out = edit(&mut h, "steering", json!({"ackermann": 80, "op": "1"}));
        assert_eq!(out["edited"], json!("in place"), "{mechanism}");
        assert_eq!(h.comps.iter().map(|c| c.id).collect::<Vec<_>>(), comps, "{mechanism}: the same components");
        let mut fresh = Fake::default();
        let made = build(&mut fresh, "steering", json!({"mechanism": mechanism, "ackermann": 80})).unwrap();
        assert_eq!((h.joints.len(), h.links.len()), (fresh.joints.len(), links), "{mechanism}");
        assert_eq!(out["ackermann"], made["ackermann"], "{mechanism}");
        assert_eq!(h.joints.iter().find(|j| j.name.starts_with("Servo saver") && j.kind == "revolute").unwrap().value, 10.0, "{mechanism}");
        // Its parts where a new run puts them, laid on their print faces again.
        for c in &fresh.comps {
            let now = h.comps.iter().find(|d| d.name == c.name).unwrap_or_else(|| panic!("{mechanism}: no {}", c.name));
            for (k, (o, _)) in c.placed.iter().enumerate() {
                close(place(&h, now.placed[k].0).at, place(&fresh, *o).at);
            }
        }
        assert_eq!(out["print_faces"].as_array().unwrap().len(), made["print_faces"].as_array().unwrap().len(), "{mechanism}");
    }
}

#[test]
fn a_beam_and_a_bracket_moved_are_changed_where_the_user_put_them() {
    use model::Place;
    for (entry, first, change) in [("block", json!({}), json!({"holes": 11})), ("bracket", json!({}), json!({"holes": 4})), ("balljoint", json!({"kind": "link"}), json!({"length": 60})), ("knuckle", json!({}), json!({"caster": 6}))] {
        let mut h = Fake::default();
        edit(&mut h, entry, first.clone());
        let occurrences: Vec<u64> = h.comps.iter().flat_map(|c| c.placed.iter().map(|p| p.0)).collect();
        let built: Vec<Place> = occurrences.iter().map(|o| place(&h, *o)).collect();
        let user = Place::about_z(-0.5).then(&Place::shift([12.0, 34.0, 56.0]));
        for (o, at) in occurrences.iter().zip(&built) {
            h.put(*o, at.then(&user).matrix());
        }
        let mut given = change.clone();
        given["op"] = json!("1");
        let out = edit(&mut h, entry, given);
        assert!(out["edited"] == json!("in place") || out["edited"] == json!("rebuilt"), "{entry} {change}: {out}");
        let mut whole = first.clone();
        merge(&mut whole, &change);
        let mut fresh = Fake::default();
        let made = build(&mut fresh, entry, whole.clone()).unwrap();
        assert_eq!(out["components"], made["components"], "{entry} {whole}");
        assert_eq!((h.joints.len(), h.bodies().len()), (fresh.joints.len(), fresh.bodies().len()), "{entry} {whole}");
        let first_part = h.comps[0].placed[0].0;
        close(place(&h, first_part).at, place(&fresh, fresh.comps[0].placed[0].0).then(&user).at);
    }
}

#[test]
fn the_parts_sized_across_their_layers_keep_their_host_calls() {
    // Their flares, wings and gussets, at the worst scale and material of the sweep (1/8 PLA): the
    // arm mount's flares and pads (49 on main, 57, 59 with the printed pin's clip and its groove), the C-hub's wing and its foot (68 on main, 74,
    // 76 with the knuckle's axle mouth cut again past its arm, 78 with the relief on the arm's side
    // and the jaw set over on the other, 82 with the top jaw's back and the spine's ridge, 90 with
    // the printed kingpin's clip and its groove, 92 with the collar kept round the camber stud's
    // seat; an edit at 1/10, its worst, 87 on main, 94, 99, 105, 112, 116 with the kingpin's clip,
    // 118 with the collar),
    // the servo mount's gussets (25, 27); the tower on its end one fewer (31, 29).
    // Far under the 256 a run has.
    for (entry, given, most) in [
        ("arm", json!({}), 59),
        ("knuckle", json!({"pivot": "kingpin"}), 92),
        ("bracket", json!({"kind": "servo"}), 27),
        ("bracket", json!({"kind": "tower"}), 29),
        ("bracket", json!({"kind": "post"}), 16),
        ("bracket", json!({"kind": "angle"}), 22),
    ] {
        let mut h = Fake::default();
        h.set_param("omi_scale", "8", "");
        h.set_param("print_material", "PLA", "");
        build(&mut h, entry, given.clone()).unwrap();
        assert!(h.calls.len() <= most, "{entry} {given}: {} host calls", h.calls.len());
    }
    let mut h = Fake::default();
    edit(&mut h, "knuckle", json!({"pivot": "kingpin"}));
    h.forget_calls();
    edit(&mut h, "knuckle", json!({"pivot": "kingpin", "caster": 15, "kpi": 10, "op": "1"}));
    assert!(h.calls.len() <= 118, "{} host calls", h.calls.len());
}

#[test]
fn an_edit_stays_within_the_host_calls_a_run_has() {
    // SolidCraft gives an ordinary entry 256 host calls, and counts a progress report as one. An
    // edit deletes the joints and makes them again, and changes only the sketches and features
    // that changed: the steering's usual edits, one size at a time, and the largest shock's.
    for (entry, first, changes) in [
        ("steering", json!({}), vec![json!({"ackermann": 80}), json!({"kingpins": 220}), json!({"servo": "micro"}), json!({"arm": 18}), json!({"caster": 15}), json!({"knuckles": false})]),
        ("steering", json!({"mechanism": "rack"}), vec![json!({"ackermann": 80}), json!({"kingpins": 220}), json!({"arm": 18}), json!({"caster": 15})]),
        ("steering", json!({"rod": "turnbuckle", "ball": "bought"}), vec![json!({"arm": 18}), json!({"wheelbase": 300})]),
        ("shock", json!({"coils": 15, "damper": "oil", "shaft": "steel"}), vec![json!({"length": 110}), json!({"coils": 6})]),
        // The largest pipe shock: 15 coils on the spring, cups at both ends.
        ("shock", json!({"damper": "oil", "shaft": "steel", "body": "c20", "coils": 15, "upper_end": "cup", "lower_end": "cup"}), vec![json!({"length": 110}), json!({"ring_id": 14}), json!({"body": "p20"}), json!({"coils": 6})]),
        ("knuckle", json!({"pivot": "kingpin"}), vec![json!({"caster": 15, "kpi": 10})]),
    ] {
        for change in changes {
            let mut h = Fake::default();
            edit(&mut h, entry, first.clone());
            let mut given = first.clone();
            merge(&mut given, &change);
            given["op"] = json!("1");
            h.forget_calls();
            edit(&mut h, entry, given.clone());
            assert!(h.calls.len() <= 230, "{entry} {given}: {} host calls", h.calls.len());
        }
    }
}

/// The weak loads OmiChassis knows of and keeps for now, each a body's name's start, the start of
/// its line and why: the fixes are scheduled from docs/audits/layer-lines.md (its ranked list,
/// OmiChassis 1 to 13), and each that lands takes its line off this list.
const ACCEPTED_WEAK: &[(&str, &str, &str)] = &[
    ("Ball stud", "the ball's neck:", "an M2 or M2.5 set screw, half in the stud, ends inside its neck; fix scheduled (OmiChassis 12): a longer set screw, or the neck as thick as an M3 stud's"),
    ("Angle bracket", "the standing leg: standing across the layers and bent, which pulls them apart: weak", "without gussets, the user's choice: the gussets reach as far up the standing leg as sizing it needs (OmiChassis 13)"),
    ("C-hub", "the bottom jaw, pushed at the kingpin along it and across it:", "the top jaw is winged (OmiChassis 4); a wing on the bottom one would come into the lower arm's clevis lugs and its plate swinging beside it, a screw down it has no room beside the kingpin's hole, and turned, the C-hub's pin boss would lean with the caster off the bed"),
    ("C-hub", "the jaws, pulled at the kingpin out towards the wheel:", "the jaws' sides beside the kingpin's hole carry the pull across their layers in every material but TPU; no wing reaches them, no screw has room beside the hole, and wider jaws would move the C-hub's spine back (OmiChassis 4)"),
    ("Rod end", "the cup's fingers:", "a snap cup's fingers flex as the ball goes in and hold it by their lip; fix scheduled (OmiChassis 5): the screwed ring, already an option, for loaded joints"),
    ("Link", "the cup's fingers:", "as the rod end's (OmiChassis 5)"),
    ("Tie rod", "the cup's fingers:", "as the rod end's (OmiChassis 5)"),
    ("Drag link", "the cup's fingers:", "as the rod end's (OmiChassis 5)"),
    ("Lower arm", "the cup's fingers:", "as the rod end's (OmiChassis 5)"),
    ("Upper arm", "the cup's fingers:", "as the rod end's (OmiChassis 5)"),
    ("Shock cap", "the cup's fingers:", "as the rod end's (OmiChassis 5)"),
    ("Shock end", "the cup's fingers:", "as the rod end's (OmiChassis 5)"),
    ("Knuckle", "the ball studs' pilots:", "the studs' set screws cut their thread in pilots lying along the kingpin; fix scheduled (OmiChassis 6): a nut or an insert"),
    ("Hub carrier", "the camber stud's pilot:", "as the knuckle's ball studs' pilots (OmiChassis 6)"),
    ("Rod end", "the rod's hole along the shank:", "the rod cuts its thread in a hole lying in the shank; fix scheduled (OmiChassis 7): a nut trap across the shank"),
    ("Tie rod end", "the rod's hole along the shank:", "as the rod end's (OmiChassis 7)"),
    ("Drag link end", "the rod's hole along the shank:", "as the rod end's (OmiChassis 7)"),
    ("Shock", "the eye, at full droop:", "the spring keeps the shock in compression; only full droop pulls the eye (OmiChassis 9)"),
    ("Trailing arm", "the shock holes' pilots:", "the shock pushes the stud in; only full droop pulls it (OmiChassis 10)"),
    ("U channel", "the walls:", "light duty: they hold a beam on edge (OmiChassis 11)"),
];

/// Why each shortfall stands (see the README's limits).
const WHY_ARM_SWUNG: &str = "a turned pin's arm swings behind the ear's root and past its outer face, where its flares would go (OmiChassis 1)";
const WHY_ARM_TOY: &str = "the toy grid's screw heads beside the ear at 1/12 and 1/18 leave no room behind it or on its outer face (OmiChassis 1)";
const WHY_ARM_UPPER: &str = "an upper arm's ear in ASA, and at 1/18 in PLA, needs more than its flares reach before the base's end, the ledge past it and the pin's hardware (OmiChassis 1)";
const WHY_POST: &str = "a post standing flares only as far as its base's holes let it; lying, the flat it needs opens the base's holes (OmiChassis 2)";
const WHY_ANGLE_TALL: &str = "a standing leg ten holes tall on a lying leg one hole long: the gussets reach as far as the lying leg lets them (OmiChassis 13)";
const WHY_CHUB_RELIEF: &str = "the relief on the steering arm's side, which lets the steering's own arm pass the top jaw through the lock (issue 97, without a longer arm), bites the jaw's leg low down, where the wing is already as far out as the wheel or its foot leaves room for; the leg is set over on the other side as far as stays clear";
const WHY_CHUB_SPINE: &str = "the relief takes the spine's side on the steering arm's side under the top jaw, and the ridge between the jaws rises only as far as the knuckle at its lock leaves room";
const WHY_CHUB_HIGH_LOCK: &str = "at a 45° lock the arm's parts swing through the top jaw's leg: the knuckle is planned at a whole lock under it, searched within a bound on its work, whose own relief leaves the jaw half what the plain jaw carries (or does not bite it) and the camber stud's seat two lines of wall, and the reply says the lock is limited";
const WHY_TOWER_FOOT: &str = "a tower without gussets at 1/16 is 19.5 mm wide: its foot's outer holes stand under three lines from its sides";
const WHY_SPRING: &str = "a printed spring sized for its corner takes the most coils that carry it in the room its solid length leaves; at that rate its wire's stress at full stroke falls only with more coils, which the stroke does not leave room for, or a wider coil, whose inside is set by the body it fits round";
const WHY_TOWER_SHORT_PRINTER: &str = "a tower prints on its end (OmiChassis 3), but on a printer too short for its width it prints lying, as before";

/// The loads that are sized in general but fall short in some runs: each by its run, its body,
/// its load and the number its line gives (-1 where it gives none), so that no other run's
/// shortfall passes with it.
const ACCEPTED_SHORT: &[(&str, &str, &str, f64, &str)] = &[
    ("1/10 ASA bracket {\"across\":4,\"holes\":1,\"holes_b\":10,\"kind\":\"angle\"}", "Angle bracket 1-10 x 10 (4 wide)", "the standing leg:", 0.59, WHY_ANGLE_TALL),
    ("1/10 ASA bracket {\"grid\":\"toy\",\"kind\":\"post\"}", "Body post 6 x 60", "the post:", 0.97, WHY_POST),
    ("1/10 PETG bracket {\"across\":4,\"holes\":1,\"holes_b\":10,\"kind\":\"angle\"}", "Angle bracket 1-10 x 10 (4 wide)", "the standing leg:", 0.94, WHY_ANGLE_TALL),
    ("1/12 ASA arm {\"grid\":\"toy\"}", "Arm mount 25", "the ears, pushed at the pin along it and across it:", 0.46, WHY_ARM_TOY),
    ("1/12 ASA arm {\"yaw\":10}", "Arm mount 25", "the ears, pushed at the pin along it and across it:", 0.49, WHY_ARM_SWUNG),
    ("1/12 ASA arm {\"yaw\":15}", "Arm mount 25", "the ears, pushed at the pin along it and across it:", 0.43, WHY_ARM_SWUNG),
    ("1/12 ASA arm {\"yaw\":5}", "Arm mount 25", "the ears, pushed at the pin along it and across it:", 0.45, WHY_ARM_SWUNG),
    ("1/12 ASA bracket {\"across\":4,\"holes\":1,\"holes_b\":10,\"kind\":\"angle\"}", "Angle bracket 1-10 x 8.5 (4 wide)", "the standing leg:", 0.59, WHY_ANGLE_TALL),
    ("1/12 PETG arm {\"grid\":\"toy\"}", "Arm mount 25", "the ears, pushed at the pin along it and across it:", 0.74, WHY_ARM_TOY),
    ("1/12 PETG arm {\"yaw\":10}", "Arm mount 25", "the ears, pushed at the pin along it and across it:", 0.78, WHY_ARM_SWUNG),
    ("1/12 PETG arm {\"yaw\":15}", "Arm mount 25", "the ears, pushed at the pin along it and across it:", 0.69, WHY_ARM_SWUNG),
    ("1/12 PETG arm {\"yaw\":5}", "Arm mount 25", "the ears, pushed at the pin along it and across it:", 0.71, WHY_ARM_SWUNG),
    ("1/12 PETG bracket {\"across\":4,\"holes\":1,\"holes_b\":10,\"kind\":\"angle\"}", "Angle bracket 1-10 x 8.5 (4 wide)", "the standing leg:", 0.94, WHY_ANGLE_TALL),
    ("1/12 PLA arm {\"grid\":\"toy\"}", "Arm mount 25", "the ears, pushed at the pin along it and across it:", 0.88, WHY_ARM_TOY),
    ("1/12 PLA arm {\"yaw\":10}", "Arm mount 25", "the ears, pushed at the pin along it and across it:", 0.93, WHY_ARM_SWUNG),
    ("1/12 PLA arm {\"yaw\":15}", "Arm mount 25", "the ears, pushed at the pin along it and across it:", 0.83, WHY_ARM_SWUNG),
    ("1/12 PLA arm {\"yaw\":5}", "Arm mount 25", "the ears, pushed at the pin along it and across it:", 0.85, WHY_ARM_SWUNG),
    ("1/16 ASA arm {\"type\":\"upper\"}", "Arm mount 19", "the ears, pushed at the pin along it and across it:", 0.87, WHY_ARM_UPPER),
    ("1/16 ASA arm {\"yaw\":10}", "Arm mount 19", "the ears, pushed at the pin along it and across it:", 0.47, WHY_ARM_SWUNG),
    ("1/16 ASA arm {\"yaw\":15}", "Arm mount 19", "the ears, pushed at the pin along it and across it:", 0.41, WHY_ARM_SWUNG),
    ("1/16 ASA arm {\"yaw\":5}", "Arm mount 19", "the ears, pushed at the pin along it and across it:", 0.44, WHY_ARM_SWUNG),
    ("1/16 ASA bracket {\"across\":4,\"holes\":1,\"holes_b\":10,\"kind\":\"angle\"}", "Angle bracket 1-10 x 6.5 (4 wide)", "the standing leg:", 0.59, WHY_ANGLE_TALL),
    ("1/16 ASA bracket {\"gussets\":false,\"kind\":\"tower\"}", "Shock tower 3 x 31", "the foot's holes, the chassis pushing their pins or screws:", -1.0, WHY_TOWER_FOOT),
    ("1/16 PETG arm {\"yaw\":10}", "Arm mount 19", "the ears, pushed at the pin along it and across it:", 0.75, WHY_ARM_SWUNG),
    ("1/16 PETG arm {\"yaw\":15}", "Arm mount 19", "the ears, pushed at the pin along it and across it:", 0.65, WHY_ARM_SWUNG),
    ("1/16 PETG arm {\"yaw\":5}", "Arm mount 19", "the ears, pushed at the pin along it and across it:", 0.7, WHY_ARM_SWUNG),
    ("1/16 PETG bracket {\"across\":4,\"holes\":1,\"holes_b\":10,\"kind\":\"angle\"}", "Angle bracket 1-10 x 6.5 (4 wide)", "the standing leg:", 0.93, WHY_ANGLE_TALL),
    ("1/16 PETG bracket {\"gussets\":false,\"kind\":\"tower\"}", "Shock tower 3 x 31", "the foot's holes, the chassis pushing their pins or screws:", -1.0, WHY_TOWER_FOOT),
    ("1/16 PLA arm {\"yaw\":10}", "Arm mount 19", "the ears, pushed at the pin along it and across it:", 0.9, WHY_ARM_SWUNG),
    ("1/16 PLA arm {\"yaw\":15}", "Arm mount 19", "the ears, pushed at the pin along it and across it:", 0.78, WHY_ARM_SWUNG),
    ("1/16 PLA arm {\"yaw\":5}", "Arm mount 19", "the ears, pushed at the pin along it and across it:", 0.84, WHY_ARM_SWUNG),
    ("1/16 PLA bracket {\"gussets\":false,\"kind\":\"tower\"}", "Shock tower 3 x 31", "the foot's holes, the chassis pushing their pins or screws:", -1.0, WHY_TOWER_FOOT),
    ("1/18 ASA arm {\"grid\":\"toy\"}", "Arm mount 17", "the ears, pushed at the pin along it and across it:", 0.46, WHY_ARM_TOY),
    ("1/18 ASA arm {\"type\":\"upper\"}", "Arm mount 17", "the ears, pushed at the pin along it and across it:", 0.77, WHY_ARM_UPPER),
    ("1/18 ASA bracket {\"across\":4,\"holes\":1,\"holes_b\":10,\"kind\":\"angle\"}", "Angle bracket 1-10 x 5.5 (4 wide)", "the standing leg:", 0.55, WHY_ANGLE_TALL),
    ("1/18 ASA bracket {\"kind\":\"post\"}", "Body post 4 x 33", "the post:", 0.63, WHY_POST),
    ("1/18 PETG arm {\"grid\":\"toy\"}", "Arm mount 17", "the ears, pushed at the pin along it and across it:", 0.74, WHY_ARM_TOY),
    ("1/18 PETG bracket {\"across\":4,\"holes\":1,\"holes_b\":10,\"kind\":\"angle\"}", "Angle bracket 1-10 x 5.5 (4 wide)", "the standing leg:", 0.88, WHY_ANGLE_TALL),
    ("1/18 PLA arm {\"grid\":\"toy\"}", "Arm mount 17", "the ears, pushed at the pin along it and across it:", 0.88, WHY_ARM_TOY),
    ("1/18 PLA arm {\"type\":\"upper\"}", "Arm mount 17", "the ears, pushed at the pin along it and across it:", 0.99, WHY_ARM_UPPER),
    ("1/24 ASA arm {\"type\":\"upper\"}", "Arm mount 13", "the ears, pushed at the pin along it and across it:", 0.77, WHY_ARM_UPPER),
    ("1/24 ASA arm {\"yaw\":15}", "Arm mount 13", "the ears, pushed at the pin along it and across it:", 0.99, WHY_ARM_SWUNG),
    ("1/24 ASA bracket {\"across\":4,\"holes\":1,\"holes_b\":10,\"kind\":\"angle\"}", "Angle bracket 1-10 x 5 (4 wide)", "the standing leg:", 0.56, WHY_ANGLE_TALL),
    ("1/24 ASA bracket {\"kind\":\"post\"}", "Body post 4 x 25", "the post:", 0.33, WHY_POST),
    ("1/24 PETG bracket {\"across\":4,\"holes\":1,\"holes_b\":10,\"kind\":\"angle\"}", "Angle bracket 1-10 x 5 (4 wide)", "the standing leg:", 0.9, WHY_ANGLE_TALL),
    ("1/24 PETG bracket {\"kind\":\"post\"}", "Body post 4 x 25", "the post:", 0.52, WHY_POST),
    ("1/24 PLA bracket {\"kind\":\"post\"}", "Body post 4 x 25", "the post:", 0.63, WHY_POST),
    ("1/28 ASA arm {\"type\":\"upper\"}", "Arm mount 11", "the ears, pushed at the pin along it and across it:", 0.77, WHY_ARM_UPPER),
    ("1/28 ASA arm {\"yaw\":15}", "Arm mount 11", "the ears, pushed at the pin along it and across it:", 0.92, WHY_ARM_SWUNG),
    ("1/28 ASA bracket {\"across\":4,\"holes\":1,\"holes_b\":10,\"kind\":\"angle\"}", "Angle bracket 1-10 x 5 (4 wide)", "the standing leg:", 0.56, WHY_ANGLE_TALL),
    ("1/28 ASA bracket {\"kind\":\"post\"}", "Body post 4 x 21", "the post:", 0.38, WHY_POST),
    ("1/28 PETG bracket {\"across\":4,\"holes\":1,\"holes_b\":10,\"kind\":\"angle\"}", "Angle bracket 1-10 x 5 (4 wide)", "the standing leg:", 0.9, WHY_ANGLE_TALL),
    ("1/28 PETG bracket {\"kind\":\"post\"}", "Body post 4 x 21", "the post:", 0.61, WHY_POST),
    ("1/28 PLA bracket {\"kind\":\"post\"}", "Body post 4 x 21", "the post:", 0.73, WHY_POST),
    ("1/8 ASA arm {\"yaw\":15}", "Arm mount 38", "the ears, pushed at the pin along it and across it:", 0.42, WHY_ARM_SWUNG),
    ("1/8 ASA bracket {\"across\":4,\"holes\":1,\"holes_b\":10,\"kind\":\"angle\"}", "Angle bracket 1-10 x 12.5 (4 wide)", "the standing leg:", 0.58, WHY_ANGLE_TALL),
    ("1/8 ASA bracket {\"grid\":\"toy\",\"kind\":\"post\"}", "Body post 7.5 x 75", "the post:", 0.5, WHY_POST),
    ("1/8 PETG arm {\"yaw\":15}", "Arm mount 38", "the ears, pushed at the pin along it and across it:", 0.66, WHY_ARM_SWUNG),
    ("1/8 PETG bracket {\"across\":4,\"holes\":1,\"holes_b\":10,\"kind\":\"angle\"}", "Angle bracket 1-10 x 12.5 (4 wide)", "the standing leg:", 0.92, WHY_ANGLE_TALL),
    ("1/8 PETG bracket {\"grid\":\"toy\",\"kind\":\"post\"}", "Body post 7.5 x 75", "the post:", 0.79, WHY_POST),
    ("1/8 PLA arm {\"yaw\":15}", "Arm mount 38", "the ears, pushed at the pin along it and across it:", 0.79, WHY_ARM_SWUNG),
    ("1/8 PLA bracket {\"grid\":\"toy\",\"kind\":\"post\"}", "Body post 7.5 x 75", "the post:", 0.95, WHY_POST),
    ("a tower on a short printer", "Shock tower 3 x 30", "the tower's plate:", -1.0, WHY_TOWER_SHORT_PRINTER),
    ("shock-in-place.json", "Spring 28 x 65.45", "the coils' wire, climbing round the spring:", 21.32, WHY_SPRING),
    ("shock-scale-8.json", "Spring 36.55 x 83.65", "the coils' wire, climbing round the spring:", 21.8, WHY_SPRING),
    ("shock-spring-only-small-bore.json", "Spring 22.4 x 70.15", "the coils' wire, climbing round the spring:", 22.37, WHY_SPRING),
    ("arm-heavy-steel-pin.json", "Arm mount 38", "the ears, pushed at the pin along it and across it:", 0.99, WHY_ARM_SWUNG),
    ("1/10 ASA knuckle {\"caster\":10,\"lock\":45,\"pivot\":\"kingpin\"}", "C-hub left", "the spine under the top jaw, bent by the jaw pushed along the kingpin:", 0.88, WHY_CHUB_SPINE),
    ("1/10 ASA knuckle {\"caster\":10,\"lock\":45,\"pivot\":\"kingpin\"}", "C-hub left", "the top jaw, pushed at the kingpin along it and across it:", 0.56, WHY_CHUB_HIGH_LOCK),
    ("1/10 ASA knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the top jaw, pushed at the kingpin along it and across it:", 0.78, WHY_CHUB_RELIEF),
    ("1/10 PETG knuckle {\"caster\":10,\"lock\":45,\"pivot\":\"kingpin\"}", "C-hub left", "the spine under the top jaw, bent by the jaw pushed along the kingpin:", 0.9, WHY_CHUB_SPINE),
    ("1/10 PETG knuckle {\"caster\":10,\"lock\":45,\"pivot\":\"kingpin\"}", "C-hub left", "the top jaw, pushed at the kingpin along it and across it:", 0.6, WHY_CHUB_HIGH_LOCK),
    ("1/10 PLA knuckle {\"caster\":10,\"lock\":45,\"pivot\":\"kingpin\"}", "C-hub left", "the spine under the top jaw, bent by the jaw pushed along the kingpin:", 0.9, WHY_CHUB_SPINE),
    ("1/10 PLA knuckle {\"caster\":10,\"lock\":45,\"pivot\":\"kingpin\"}", "C-hub left", "the top jaw, pushed at the kingpin along it and across it:", 0.74, WHY_CHUB_HIGH_LOCK),
    ("1/12 ASA knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the spine under the top jaw, bent by the jaw pushed along the kingpin:", 0.92, WHY_CHUB_SPINE),
    ("1/12 ASA knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the top jaw, pushed at the kingpin along it and across it:", 0.59, WHY_CHUB_RELIEF),
    ("1/12 PETG knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the spine under the top jaw, bent by the jaw pushed along the kingpin:", 0.92, WHY_CHUB_SPINE),
    ("1/12 PETG knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the top jaw, pushed at the kingpin along it and across it:", 0.94, WHY_CHUB_RELIEF),
    ("1/12 PLA knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the spine under the top jaw, bent by the jaw pushed along the kingpin:", 0.92, WHY_CHUB_SPINE),
    ("1/16 ASA knuckle {\"caster\":0,\"lock\":45,\"pivot\":\"kingpin\"}", "C-hub left", "the top jaw, pushed at the kingpin along it and across it:", 0.53, WHY_CHUB_HIGH_LOCK),
    ("1/16 ASA knuckle {\"caster\":10,\"lock\":45,\"pivot\":\"kingpin\"}", "C-hub left", "the top jaw, pushed at the kingpin along it and across it:", 0.56, WHY_CHUB_HIGH_LOCK),
    ("1/16 ASA knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the spine under the top jaw, bent by the jaw pushed along the kingpin:", 0.99, WHY_CHUB_SPINE),
    ("1/16 ASA knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the top jaw, pushed at the kingpin along it and across it:", 0.51, WHY_CHUB_RELIEF),
    ("1/16 PETG knuckle {\"caster\":0,\"lock\":45,\"pivot\":\"kingpin\"}", "C-hub left", "the top jaw, pushed at the kingpin along it and across it:", 0.52, WHY_CHUB_HIGH_LOCK),
    ("1/16 PETG knuckle {\"caster\":10,\"lock\":45,\"pivot\":\"kingpin\"}", "C-hub left", "the top jaw, pushed at the kingpin along it and across it:", 0.5, WHY_CHUB_HIGH_LOCK),
    ("1/16 PETG knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the spine under the top jaw, bent by the jaw pushed along the kingpin:", 0.81, WHY_CHUB_SPINE),
    ("1/16 PETG knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the top jaw, pushed at the kingpin along it and across it:", 0.63, WHY_CHUB_RELIEF),
    ("1/16 PLA knuckle {\"caster\":0,\"lock\":45,\"pivot\":\"kingpin\"}", "C-hub left", "the top jaw, pushed at the kingpin along it and across it:", 0.5, WHY_CHUB_HIGH_LOCK),
    ("1/16 PLA knuckle {\"caster\":10,\"lock\":45,\"pivot\":\"kingpin\"}", "C-hub left", "the top jaw, pushed at the kingpin along it and across it:", 0.51, WHY_CHUB_HIGH_LOCK),
    ("1/16 PLA knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the spine under the top jaw, bent by the jaw pushed along the kingpin:", 0.81, WHY_CHUB_SPINE),
    ("1/16 PLA knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the top jaw, pushed at the kingpin along it and across it:", 0.75, WHY_CHUB_RELIEF),
    ("1/18 ASA knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the top jaw, pushed at the kingpin along it and across it:", 0.51, WHY_CHUB_RELIEF),
    ("1/18 PETG knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the spine under the top jaw, bent by the jaw pushed along the kingpin:", 0.85, WHY_CHUB_SPINE),
    ("1/18 PETG knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the top jaw, pushed at the kingpin along it and across it:", 0.63, WHY_CHUB_RELIEF),
    ("1/18 PLA knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the spine under the top jaw, bent by the jaw pushed along the kingpin:", 0.85, WHY_CHUB_SPINE),
    ("1/18 PLA knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the top jaw, pushed at the kingpin along it and across it:", 0.73, WHY_CHUB_RELIEF),
    ("1/24 ASA knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the spine under the top jaw, bent by the jaw pushed along the kingpin:", 0.86, WHY_CHUB_SPINE),
    ("1/24 ASA knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the top jaw, pushed at the kingpin along it and across it:", 0.54, WHY_CHUB_RELIEF),
    ("1/24 PETG knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the spine under the top jaw, bent by the jaw pushed along the kingpin:", 0.86, WHY_CHUB_SPINE),
    ("1/24 PETG knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the top jaw, pushed at the kingpin along it and across it:", 0.86, WHY_CHUB_RELIEF),
    ("1/24 PLA knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the spine under the top jaw, bent by the jaw pushed along the kingpin:", 0.86, WHY_CHUB_SPINE),
    ("1/28 ASA knuckle {\"lock\":45,\"pivot\":\"kingpin\"}", "C-hub left", "the top jaw, pushed at the kingpin along it and across it:", 0.57, WHY_CHUB_HIGH_LOCK),
    ("1/28 ASA knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the spine under the top jaw, bent by the jaw pushed along the kingpin:", 0.86, WHY_CHUB_SPINE),
    ("1/28 PETG knuckle {\"lock\":45,\"pivot\":\"kingpin\"}", "C-hub left", "the top jaw, pushed at the kingpin along it and across it:", 0.64, WHY_CHUB_HIGH_LOCK),
    ("1/28 PETG knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the spine under the top jaw, bent by the jaw pushed along the kingpin:", 0.86, WHY_CHUB_SPINE),
    ("1/28 PLA knuckle {\"lock\":45,\"pivot\":\"kingpin\"}", "C-hub left", "the spine under the top jaw, bent by the jaw pushed along the kingpin:", 0.9, WHY_CHUB_SPINE),
    ("1/28 PLA knuckle {\"lock\":45,\"pivot\":\"kingpin\"}", "C-hub left", "the top jaw, pushed at the kingpin along it and across it:", 0.5, WHY_CHUB_HIGH_LOCK),
    ("1/28 PLA knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the spine under the top jaw, bent by the jaw pushed along the kingpin:", 0.86, WHY_CHUB_SPINE),
    ("1/8 ASA knuckle {\"pivot\":\"kingpin\"}", "C-hub left", "the top jaw, pushed at the kingpin along it and across it:", 0.9, WHY_CHUB_RELIEF),
];

/// Every printed body every entry makes, with its defaults and with each of its host cases' inputs
/// (at their scale and printer), and the entries the layer-lines work changed at every scale the
/// grids are drawn at in PLA, PETG and ASA, declares its loads against its layers, and none is weak
/// but those [`ACCEPTED_WEAK`] lists by body and load, or [`ACCEPTED_SHORT`] by run, body and line.
#[test]
fn every_printed_body_declares_its_loads_and_none_is_weak_unless_accepted() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("plugin-tests");
    let mut runs: Vec<(String, String, Value, Vec<(&str, String)>)> = entries::all().iter().map(|e| (format!("{} defaults", e.name), e.name.to_string(), json!({}), Vec::new())).collect();
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(Result::ok).map(|f| f.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    files.sort();
    for path in files {
        let case: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let design = case.get("design").and_then(Value::as_str).map(str::to_owned);
        let entry = case["entry"].as_str().unwrap_or_default().to_string();
        if entry == "edit" || case["expect"].get("error").is_some() || design.as_deref().is_some_and(|d| d.starts_with("recorded-") || d.starts_with("main-")) {
            continue;
        }
        let settings = match design.as_deref() {
            Some("printer-profile.sc") => vec![("print_hole_comp", "0.35 mm".to_string())],
            Some(d) => {
                // scale-<n>.sc, or scale-<n>-<material>.sc.
                let name = d.trim_start_matches("scale-").trim_end_matches(".sc");
                let mut parts = name.split('-');
                let mut settings = vec![("omi_scale", parts.next().unwrap_or_default().to_string())];
                settings.extend(parts.next().map(|m| ("print_material", m.to_uppercase())));
                settings
            }
            None => Vec::new(),
        };
        runs.push((path.file_name().unwrap().to_string_lossy().into_owned(), entry, case["params"].clone(), settings));
    }
    // What the host cases leave out: studs on M2 and M2.5, brackets without gussets or taller than
    // their gussets reach.
    for (entry, params) in [
        ("balljoint", json!({"kind": "stud", "diameter": 4.8})),
        ("balljoint", json!({"kind": "stud", "diameter": 5.4})),
        ("bracket", json!({"kind": "angle", "gussets": false})),
        ("bracket", json!({"kind": "angle", "holes": 1, "holes_b": 6})),
        ("bracket", json!({"kind": "tower", "gussets": false})),
    ] {
        runs.push((format!("{entry} {params}"), entry.to_string(), params, Vec::new()));
    }
    // A tower wider than a short printer is tall, which prints lying.
    runs.push(("a tower on a short printer".into(), "bracket".into(), json!({"kind": "tower", "height": 30, "holes_b": 1}), vec![("print_bed_z", "40 mm".to_string())]));
    // What the layer-lines work changed, at every scale the grids are drawn at, in PLA, PETG and ASA.
    let changed = [
        ("arm", json!({})),
        ("arm", json!({"type": "upper"})),
        ("arm", json!({"type": "trailing"})),
        ("arm", json!({"yaw": 1})),
        ("arm", json!({"yaw": 5})),
        ("arm", json!({"yaw": 10})),
        ("arm", json!({"yaw": 15})),
        ("arm", json!({"grid": "toy"})),
        ("knuckle", json!({"pivot": "kingpin"})),
        ("knuckle", json!({"pivot": "kingpin", "steer": "front"})),
        ("bracket", json!({"kind": "post"})),
        ("bracket", json!({"kind": "post", "grid": "toy"})),
        ("bracket", json!({"kind": "tower"})),
        ("bracket", json!({"kind": "tower", "gussets": false})),
        ("bracket", json!({"kind": "servo"})),
        ("bracket", json!({"kind": "angle"})),
        ("bracket", json!({"kind": "angle", "across": 4, "holes": 1, "holes_b": 10})),
    ];
    // The C-hubs at a 45° lock the review rated: where the relief would leave the top jaw under
    // half, it is cut no further and the joint limited.
    for (n, params) in [(10, json!({"pivot": "kingpin", "caster": 10, "lock": 45})), (16, json!({"pivot": "kingpin", "caster": 10, "lock": 45})), (16, json!({"pivot": "kingpin", "caster": 0, "lock": 45})), (28, json!({"pivot": "kingpin", "lock": 45}))] {
        for material in ["PLA", "PETG", "ASA"] {
            runs.push((format!("1/{n} {material} knuckle {params}"), "knuckle".to_string(), params.clone(), vec![("omi_scale", n.to_string()), ("print_material", material.to_string())]));
        }
    }
    for n in SWEEP_SCALES {
        for material in ["PLA", "PETG", "ASA"] {
            for (entry, params) in &changed {
                runs.push((format!("1/{n} {material} {entry} {params}"), entry.to_string(), params.clone(), vec![("omi_scale", n.to_string()), ("print_material", material.to_string())]));
            }
        }
    }
    let mut broken = Vec::new();
    let mut seen = vec![false; ACCEPTED_WEAK.len()];
    let mut seen_short = vec![false; ACCEPTED_SHORT.len()];
    for (label, entry, params, settings) in &runs {
        let mut h = Fake::default();
        for (name, value) in settings {
            h.set_param(name, value, if value.ends_with(" mm") { "mm" } else { "" });
        }
        let out = build(&mut h, entry, params.clone()).unwrap_or_else(|e| panic!("{label}: {e:?}"));
        broken.extend(omicore::grain::audit(&out, &[]).into_iter().filter(|b| b.ends_with("declares no loads")).map(|b| format!("{label}: {b}")));
        for l in out["layer_lines"].as_array().into_iter().flatten() {
            let body = l["body"].as_str().unwrap_or_default();
            for line in l.get("weak").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
                let general = ACCEPTED_WEAK.iter().position(|(b, start, _)| body.starts_with(b) && line.starts_with(start));
                let said = if line.contains("carries across its layers ") {
                    number_after(line, "carries across its layers ")
                } else if line.starts_with("the spine under the top jaw") {
                    number_after(line, ", carries ")
                } else if line.contains(" MPa of shear at full stroke") {
                    number_after(line, "short of its load: ")
                } else {
                    -1.0
                };
                let exact = ACCEPTED_SHORT.iter().position(|(run, b, load, number, _)| run == label && body == *b && line.starts_with(load) && (said - number).abs() < 1e-9);
                match (general, exact) {
                    (Some(k), _) => seen[k] = true,
                    (None, Some(k)) => seen_short[k] = true,
                    (None, None) => broken.push(format!("{label}: {body}: {line}")),
                }
            }
        }
    }
    broken.sort();
    broken.dedup();
    assert!(broken.is_empty(), "{} weak or undeclared:\n{}", broken.len(), broken.join("\n"));
    // An acceptance no run needs any more comes off the list.
    for (k, seen) in seen.iter().enumerate() {
        assert!(seen, "{:?} accepts a weak load no run has", ACCEPTED_WEAK[k]);
    }
    for (k, seen) in seen_short.iter().enumerate() {
        assert!(seen, "{:?} accepts a shortfall no run has", ACCEPTED_SHORT[k]);
    }
}

/// The scales the sweeps run at: every one the grids' tables and the scale's sizes are drawn at.
const SWEEP_SCALES: [u32; 7] = [8, 10, 12, 16, 18, 24, 28];

/// The layer-lines line of `body` (its name's start) that starts with `load`, and its verdict.
fn grain_line(out: &Value, body: &str, load: &str) -> (String, String) {
    let entry = out["layer_lines"].as_array().unwrap().iter().find(|l| l["body"].as_str().unwrap().starts_with(body)).unwrap_or_else(|| panic!("no {body} in {}", out["layer_lines"]));
    for verdict in ["strong", "mitigated", "weak"] {
        if let Some(line) = entry.get(verdict).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).find(|l| l.starts_with(load)) {
            return (verdict.to_string(), line.to_string());
        }
    }
    panic!("{body} has no line for {load}: {entry}")
}

/// The number written after `before` in `line`.
fn number_after(line: &str, before: &str) -> f64 {
    let rest = &line[line.find(before).unwrap_or_else(|| panic!("no {before:?} in {line}")) + before.len()..];
    rest.split(|c: char| !(c.is_ascii_digit() || c == '.')).next().unwrap().parse().unwrap()
}

#[test]
fn an_arm_mount_s_flares_and_pads_are_none_or_a_printed_line_at_the_least() {
    // Every flare's reach at the base, in front, behind and out, every pad's reach past the base's
    // ends and the front ledge past its edge: none, or a printed line at the least, at every scale
    // and material, for each arm, the pin square, turned and tilted.
    use crate::entries::{arm, Ctx};
    use crate::schema::Params;
    let mut seen = 0;
    for n in SWEEP_SCALES {
        for material in ["PLA", "PETG", "ASA"] {
            for params in [
                json!({}),
                json!({"type": "upper"}),
                json!({"type": "trailing"}),
                json!({"yaw": 8, "pitch": 4}),
                json!({"yaw": -15, "pitch": 15, "spacing": 40}),
                json!({"type": "upper", "yaw": 15, "pitch": -15}),
                json!({"grid": "toy"}),
            ] {
                let mut h = Fake::default();
                h.set_param("omi_scale", &n.to_string(), "");
                h.set_param("print_material", material, "");
                let ctx = Ctx::read(&mut h).unwrap();
                let Ok(plan) = arm::plan(&Params::check(&arm::entry(), &params).unwrap(), &ctx) else {
                    continue;
                };
                let m = plan.mount.unwrap();
                let line = ctx.printer.line;
                let label = format!("1/{n} {material} {params}");
                let none_or_line = |what: &str, v: f64| assert!(v <= 1e-9 || v >= line - 1e-9, "{label}: {what} is {v}, under a {line} mm line");
                for root in &m.roots {
                    none_or_line("the front flare", arm::Root::reach(&root.front, 0.0));
                    none_or_line("the back flare", arm::Root::reach(&root.back, 0.0));
                    none_or_line("the out flare", root.out);
                    none_or_line("the front ledge", root.ledge[0]);
                    seen += usize::from(root.flared());
                }
                for p in m.past_base() {
                    none_or_line("the pad past the base's end", p);
                }
            }
        }
    }
    assert!(seen > 100, "{seen}");
}

#[test]
fn an_arm_mount_s_ears_are_flared_at_their_roots_to_carry_across_their_layers_what_a_plain_ear_carries_along_them() {
    // Measured on the sketches drawn, every 0.1 mm: at each height over the base, the section the
    // ear, its flares beside it, its outer face's flare and the pin's slot leave, each where its
    // sketch and its extrusion put it, kept only where the base or a pad stands under it at the
    // root. Its moduli (second moment over the furthest fibre, both ways) over the plain ear's
    // root (the arch's width by the ear's thickness), s · that · lever / (lever − z), at the least;
    // the pin's push at the arch's centre. The root's cells all stand on the base or a pad where
    // the reply says sized; none of it is where a grid screw's head goes, nor on the outer face
    // where the pin's head, clip or nut sits.
    for (n, params, material, share, sized) in [
        (10, json!({}), "PETG", 0.46, true),
        (10, json!({}), "ASA", 0.29, true),
        (10, json!({}), "PLA", 0.55, true),
        (10, json!({"type": "upper"}), "PETG", 0.46, true),
        (10, json!({"type": "trailing"}), "PETG", 0.46, true),
        (16, json!({}), "PETG", 0.46, true),
        (28, json!({}), "PETG", 0.46, true),
        (24, json!({"type": "upper"}), "PETG", 0.46, true),
        (8, json!({"grid": "toy"}), "PETG", 0.46, true),
        (10, json!({"outer": "pin", "bushing": "bearing", "pin": "steel"}), "PETG", 0.46, true),
        (10, json!({"pin": "screw"}), "PETG", 0.46, true),
        (10, json!({"yaw": 5}), "PETG", 0.46, true),
        (10, json!({"yaw": -15, "pitch": 15, "spacing": 40}), "PETG", 0.46, true),
        (10, json!({"yaw": 15, "spacing": 60}), "PETG", 0.46, false),
    ] {
        let mut h = Fake::default();
        h.set_param("omi_scale", &n.to_string(), "");
        h.set_param("print_material", material, "");
        let out = build(&mut h, "arm", params.clone()).unwrap();
        let label = format!("1/{n} {params} {material}");
        let mount = out["components"][1].as_str().unwrap().to_string();
        let (_, base_top) = extruded(&h, &format!("{mount} base"));
        let line = crate::entries::Ctx::read(&mut h).unwrap().printer.line;
        let base = h.sketch(&format!("{mount} base profile")).unwrap();
        let grid: Vec<([f64; 2], f64)> = base.iter().filter_map(|p| if let outline::Piece::Circle { c, r } = p { Some((*c, *r)) } else { None }).collect();
        let mut least = f64::INFINITY;
        for (what, hole) in [("front ear", "front hole"), ("rear ear", "rear hole")] {
            // A sketch on a plane along X or along Y, and the band its extrusion covers across it.
            let piece = |name: &str| -> Option<(outline::Outline, f64, f64)> {
                let s = h.sketch(&format!("{mount} {name} profile"))?;
                let (o, x, _) = custom_plane(&h, &format!("{mount} {name} profile"));
                let d = num(&feature(&h, &format!("{mount} {name}")).args["distance"]);
                // Along +X from a plane facing X; along −Y from one facing Y.
                Some(if x[1].abs() > 0.5 { (s, o[0], o[0] + d) } else { (s, o[1] - d, o[1]) })
            };
            let (arch, a0, a1) = piece(what).unwrap();
            let flares = piece(&format!("{what} flares"));
            let pad = piece(&format!("{what} pad"));
            // The pad's slope over the ear stands on its own past the arch, in front of it or
            // behind: its top is two lines wide, not a knife edge.
            if let Some((p, _, _)) = &pad {
                let pts = along(p);
                let top = pts.iter().map(|q| q[1]).fold(f64::NEG_INFINITY, f64::max);
                if top > base_top + 0.01 {
                    let xs: Vec<f64> = pts.iter().filter(|q| q[1] > top - 1e-6).map(|q| q[0]).collect();
                    let wide = xs.iter().fold(f64::NEG_INFINITY, |a, b| a.max(*b)) - xs.iter().fold(f64::INFINITY, |a, b| a.min(*b));
                    assert!(wide >= 2.0 * line - 0.011, "{label}: {what} pad's top {wide} mm wide at {top}, under two {line} mm lines");
                }
            }
            let (slot, s0, s1) = piece(hole).unwrap();
            let (centre, r) = arch.iter().find_map(|p| match p {
                outline::Piece::Arc { c, a, .. } => Some((*c, (a[0] - c[0]).hypot(a[1] - c[1]))),
                _ => None,
            }).unwrap();
            let lever = centre[1] - base_top;
            let inside = |o: &outline::Outline, p: [f64; 2]| outline::clearance(o, p) > 0.0;
            let solid = |x: f64, y: f64, z: f64| {
                let zw = base_top + z;
                let ear = x > a0 && x < a1 && (inside(&arch, [y, zw]) || flares.as_ref().is_some_and(|(f, ..)| inside(f, [y, zw])));
                let padded = pad.as_ref().is_some_and(|(p, y0, y1)| y > *y0 && y < *y1 && inside(p, [x, zw]));
                (ear || padded) && !(x > s0 && x < s1 && inside(&slot, [y, zw]))
            };
            let held = |x: f64, y: f64| inside(&base, [x, y]) || pad.as_ref().is_some_and(|(p, y0, y1)| y > *y0 && y < *y1 && inside(p, [x, base_top - 0.5]));
            const C: f64 = 0.1;
            let xs: Vec<f64> = (-60..60).map(|i| (a0 + a1) / 2.0 + (f64::from(i) + 0.5) * C).collect();
            let ys: Vec<f64> = (-100..100).map(|i| centre[0] + (f64::from(i) + 0.5) * C).collect();
            // The root's cells, and those held under it.
            let root: Vec<[f64; 2]> = xs.iter().flat_map(|&x| ys.iter().map(move |&y| [x, y])).filter(|p| solid(p[0], p[1], 0.05)).collect();
            let unheld = root.iter().filter(|p| !held(p[0], p[1])).count();
            // Moduli of the cells kept at a height, those the base or a pad holds: [about Y, about X].
            let moduli = |z: f64| {
                let cells: Vec<[f64; 2]> = xs.iter().flat_map(|&x| ys.iter().map(move |&y| [x, y])).filter(|p| solid(p[0], p[1], z) && held(p[0], p[1])).collect();
                let a = cells.len() as f64;
                let (xc, yc) = (cells.iter().map(|c| c[0]).sum::<f64>() / a, cells.iter().map(|c| c[1]).sum::<f64>() / a);
                let iy = cells.iter().map(|c| (c[0] - xc).powi(2) + C * C / 12.0).sum::<f64>();
                let ix = cells.iter().map(|c| (c[1] - yc).powi(2) + C * C / 12.0).sum::<f64>();
                let fx = cells.iter().map(|c| (c[0] - xc).abs() + C / 2.0).fold(0.0, f64::max);
                let fy = cells.iter().map(|c| (c[1] - yc).abs() + C / 2.0).fold(0.0, f64::max);
                [iy / fx, ix / fy]
            };
            let t = a1 - a0;
            let plain = [2.0 * r * t * t / 6.0 / (C * C), t * (2.0 * r).powi(2) / 6.0 / (C * C)];
            // Every so often up the ear, and closely where the pin's slot starts.
            let low = along(&slot).iter().map(|p| p[1]).fold(f64::INFINITY, f64::min) - base_top;
            let heights: Vec<f64> = (0..40).map(|i| lever * f64::from(i) / 40.0 + 0.05).chain((0..20).map(|i| low + 0.013 + (lever - low) * f64::from(i) / 40.0)).filter(|z| *z < lever).collect();
            let times = heights.into_iter().map(|z| {
                let m = moduli(z);
                share * (m[0] / plain[0]).min(m[1] / plain[1]) * lever / (lever - z)
            }).fold(f64::INFINITY, f64::min);
            least = least.min(times);
            if sized {
                assert_eq!(unheld, 0, "{label} {what}: {unheld} of the root's cells stand on nothing");
            }
            // Nothing the root adds over a grid screw's head (1.5 times its hole across) and half a
            // millimetre.
            for (c, hr) in &grid {
                let head = 1.5 * hr + 0.2;
                let plain = |p: &[f64; 2]| p[0] > a0 && p[0] < a1 && (p[1] - centre[0]).abs() < r;
                assert!(root.iter().filter(|p| !plain(p)).all(|p| (p[0] - c[0]).hypot(p[1] - c[1]) > head), "{label} {what}: over the screw at {c:?}");
            }
            // Nothing on the outer face round the pin, as far as its head, clip or nut reaches.
            let outer = if a0 > 0.0 { a1 } else { a0 };
            let hw = 2.5f64.min(r - 0.5);
            assert!((0..40).all(|i| {
                let z = lever - hw + f64::from(i) * hw / 20.0;
                !solid(outer + if a0 > 0.0 { 0.2 } else { -0.2 }, centre[0], z)
            }), "{label} {what}: something on the outer face by the pin");
        }
        let (verdict, line) = grain_line(&out, "Arm mount", "the ears, pushed at the pin along it and across it:");
        let said = number_after(&line, "carries across its layers ");
        assert!((said - least).abs() < 0.03 + 0.02 * said, "{label}: {said} said, {least} measured: {line}");
        assert_eq!(verdict == "mitigated", sized, "{label}: {line}");
        assert!(!sized || least >= 0.97, "{label}: {least}");
    }
}

#[test]
fn an_angle_bracket_s_gussets_reach_as_far_up_its_standing_leg_as_sizing_it_needs() {
    // Measured on the sketches drawn: the standing leg's width and thickness, its holes (each
    // counted as wide as its centre from r under it to its tip, √2 r over it, which the drawn hole
    // is checked to keep within), each gusset's web (its thickness, how deep it reaches off the leg
    // at each height), the push at the top standing holes. At a height z the leg less its holes
    // and the webs' section modulus (the least, I over its furthest fibre, the fillet left out)
    // over the plain leg's, s · that · lever / (lever − z), at the least. Where 45° is enough the
    // gussets are 45° as before.
    for (n, params, material, share, steep) in [
        (10, json!({"kind": "angle"}), "PETG", 0.46, false),
        (10, json!({"kind": "angle"}), "ASA", 0.29, false),
        (10, json!({"kind": "angle", "holes_b": 4, "holes": 1}), "PETG", 0.46, true),
        (10, json!({"kind": "angle", "holes_b": 6, "holes": 2}), "ASA", 0.29, true),
        (10, json!({"kind": "angle", "holes_b": 10, "holes": 1}), "ASA", 0.29, true),
        (8, json!({"kind": "angle", "holes_b": 5, "across": 3}), "PLA", 0.55, true),
        (28, json!({"kind": "angle"}), "PETG", 0.46, false),
    ] {
        let mut h = Fake::default();
        h.set_param("omi_scale", &n.to_string(), "");
        h.set_param("print_material", material, "");
        let out = build(&mut h, "bracket", params.clone()).unwrap();
        let label = format!("1/{n} {params} {material}");
        let part = out["components"][0].as_str().unwrap().to_string();
        let leg = along(&h.sketch(&format!("{part} standing leg profile")).unwrap());
        let (x0, x1) = leg.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p[0]), hi.max(p[0])));
        let (y0, y1) = leg.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p[1]), hi.max(p[1])));
        let (width, t) = (x1 - x0, y1 - y0);
        let web = h.sketch(&format!("{part} gusset a profile")).unwrap();
        let gw = num(&feature(&h, &format!("{part} gusset a")).args["distance"]);
        // The web's depth off the leg's inside face (y = 0) at a height over the lying leg.
        let depth = |z: f64| (0..4000).map(|i| -f64::from(i) * 0.01).filter(|y| outline::clearance(&web, [*y, t + z]) > 0.0).fold(0.0, f64::min).abs();
        // Where the web ends up the leg, its tip just inside the leg face (x = 0.01).
        let (mut lo, mut hi) = (0.0, 200.0);
        for _ in 0..40 {
            let mid: f64 = (lo + hi) / 2.0;
            if outline::clearance(&web, [0.005, t + mid]) > 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let up = lo;
        let drawn = h.sketch(&format!("{part} standing holes profile")).unwrap();
        let mut centres: Vec<[f64; 2]> = Vec::new();
        for p in &drawn {
            if let outline::Piece::Circle { c, .. } | outline::Piece::Arc { c, .. } = p {
                if !centres.iter().any(|q| (q[0] - c[0]).abs() < 1e-6 && (q[1] - c[1]).abs() < 1e-6) {
                    centres.push(*c);
                }
            }
        }
        let points = along(&drawn);
        let nearest = |p: &[f64; 2]| centres.iter().copied().min_by(|a, b| ((a[0] - p[0]).hypot(a[1] - p[1])).total_cmp(&(b[0] - p[0]).hypot(b[1] - p[1]))).unwrap();
        // Each hole's radius (its half-width), and its outline within its band.
        let holes: Vec<([f64; 2], f64)> = centres.iter().map(|c| {
            let mine: Vec<&[f64; 2]> = points.iter().filter(|p| nearest(p) == *c).collect();
            let r = mine.iter().map(|p| (p[0] - c[0]).abs()).fold(0.0, f64::max);
            let (lo, hi) = mine.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p[1]), hi.max(p[1])));
            assert!(lo >= c[1] - r - 0.02 && hi <= c[1] + r * std::f64::consts::SQRT_2 + 0.02, "{label}: {c:?} {r} {lo} {hi}");
            (*c, r)
        }).collect();
        let lever = holes.iter().map(|h| h.0[1]).fold(f64::NEG_INFINITY, f64::max) - t;
        let taken = |z: f64| holes.iter().filter(|(c, r)| z >= c[1] - t - r && z <= c[1] - t + r * std::f64::consts::SQRT_2).map(|(_, r)| 2.0 * r).sum::<f64>();
        let modulus = |w: f64, d: f64| {
            let (a1, a2) = (w * t, 2.0 * gw * d);
            let y = (a1 * t / 2.0 - a2 * d / 2.0) / (a1 + a2);
            let i = w * t.powi(3) / 12.0 + a1 * (t / 2.0 - y).powi(2) + 2.0 * gw * d.powi(3) / 12.0 + a2 * (d / 2.0 + y).powi(2);
            i / (t - y).max(y + d)
        };
        let mut heights: Vec<f64> = (0..200).map(|i| lever * f64::from(i) / 200.0 + 0.005).collect();
        heights.extend(holes.iter().flat_map(|(c, r)| (0..=8).map(move |k| c[1] - t - r + 0.001 + (r * (1.0 + std::f64::consts::SQRT_2) - 0.002) * f64::from(k) / 8.0)).filter(|z| *z < lever));
        let least = heights.iter().map(|&z| share * modulus(width - taken(z), depth(z)) / modulus(width, 0.0) * lever / (lever - z)).fold(f64::INFINITY, f64::min);
        let (verdict, line) = grain_line(&out, "Angle bracket", "the standing leg:");
        let said = number_after(&line, "carries across its layers ");
        assert!((said - least).abs() < 0.01 + 0.01 * said, "{label}: {said} said, {least} measured: {line}");
        assert_eq!(verdict == "mitigated", least >= 0.995, "{label}: {least} {line}");
        // 45° where that is enough; steeper, to the leg's top at most, where it is not.
        let run = depth(0.0);
        assert_eq!(up > run + 0.05, steep, "{label}: {run} {up}");
        assert!(up <= num(&out["legs_mm"]["standing"]) - t + 0.02, "{label}: {up}");
        // Both ends' webs the same.
        let other = h.sketch(&format!("{part} gusset b profile")).unwrap();
        assert!(outline::clearance(&other, [-depth(up / 2.0) + 0.05, t + up / 2.0]) > 0.0 && outline::clearance(&other, [-0.05, t + up + 0.1]) < 0.0, "{label}");
    }
}

/// What the steering arm carries, swept to either lock, against points of a kingpin knuckle's C-hub
/// (in its frame): the least gap, the steer it comes at and what comes nearest. Measured on the
/// parts placed: the arm's ball stud, its ball, its stud as wide as its shoulder, the tie rod's cup
/// and its shank as the ball joint makes a steering link (snap, snug), the rod running level in
/// towards the car's middle, three and a half arms long, from the ball as it turns to an inner ball
/// that stays.
fn steered_nearest(h: &Fake, out: &Value, k: &crate::entries::knuckle::Knuckle, ctx: &crate::entries::Ctx, kn: &str, hub: &str, points: &[[f64; 3]]) -> (f64, f64, &'static str) {
    use crate::entries::balljoint;
    use crate::schema::Params;
    use geometry::{add, cross, dot, norm, rotate, scale, sub};
    let (axis, ax, ay) = custom_plane(h, &format!("{hub} kingpin holes profile"));
    let way = cross(ax, ay);
    // The C-hub's frame in the world, and the arm's ball stud in it.
    let chub = placed(h, hub);
    let world: Vec<[f64; 3]> = points.iter().map(|p| chub.point(*p)).collect();
    let (pin, kway) = (chub.point(axis), chub.direction(way));
    let stud = placed(h, out["components"].as_array().unwrap().iter().filter_map(Value::as_str).find(|c| c.starts_with("Ball stud")).unwrap());
    let link = balljoint::plan(&Params::check(&balljoint::entry(), &json!({"kind": "link", "cup": "snap", "seat": "snug", "length": 50, "rod": "printed"})).unwrap(), ctx).unwrap();
    let (cup, shank) = (link.cup.unwrap(), link.shank.unwrap());
    let (rise, r, shoulder) = (link.ball.rise(), link.ball.diameter() / 2.0, link.ball.shoulder().radius);
    let (seat, ball) = (stud.point([0.0, 0.0, 0.0]), stud.point([0.0, 0.0, rise]));
    // The tie rod runs level in towards the car's middle, three and a half arms long.
    let out_way = placed(h, kn).direction([0.0, 0.0, 1.0]);
    let inward = scale([-out_way[0], -out_way[1], 0.0], 1.0 / out_way[0].hypot(out_way[1]));
    let arm = k.arm.unwrap().0;
    let inner = add(ball, scale(inward, 3.5 * arm));
    let g = ctx.printer.gap;
    let mut nearest = (f64::INFINITY, 0.0, "");
    let steps = (k.lock.ceil() as i32) * 2;
    for s in -steps..=steps {
        let turn = (k.lock * f64::from(s) / f64::from(steps)).to_radians();
        let turned = |p: [f64; 3]| add(pin, rotate(sub(p, pin), kway, turn));
        let (b, base) = (turned(ball), turned(seat));
        let d = scale(sub(inner, b), 1.0 / norm(sub(inner, b)));
        let up = [0.0, 0.0, 1.0];
        let c = sub(up, scale(d, dot(up, d)));
        let c = scale(c, 1.0 / norm(c));
        let e = cross(c, d);
        let length = norm(sub(inner, b));
        for p in &world {
            let rel = sub(*p, b);
            let mut gaps = vec![(norm(rel) - r, "the ball")];
            let sd = sub(base, b);
            let t = (dot(rel, sd) / dot(sd, sd)).clamp(0.0, 1.0);
            gaps.push((norm(sub(rel, scale(sd, t))) - shoulder, "the stud"));
            let (a, s_, ax_) = (dot(rel, d), dot(rel, e), dot(rel, c));
            let radial = norm(sub(rel, scale(c, ax_)));
            let centre = cup.centre();
            let inside_axial = ax_ > centre - cup.height - g && ax_ < centre + g;
            if inside_axial && radial < cup.outer() + g {
                gaps.push((radial - cup.outer(), "the tie rod's cup"));
            }
            if a > -g && a < length + g && s_.abs() < shank.width / 2.0 + g && ax_ > centre - shank.top - g && ax_ < centre + g {
                gaps.push((s_.abs() - shank.width / 2.0, "the tie rod's shank"));
            }
            for (gap, what) in gaps {
                if gap < nearest.0 {
                    nearest = (gap, turn.to_degrees(), what);
                }
            }
        }
    }
    nearest
}
