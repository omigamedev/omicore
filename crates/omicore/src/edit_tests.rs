//! The record and edit flow against the fake host's model design (`crate::fake`), with a plugin of
//! its own: plates made in a run (`plate`), brackets built in the design and placed off its origin,
//! their edges chamfered by points (`bracket`), holes cut into a body of the user's (`drill`), and
//! a body of the user's cut in two, each piece a component (`cut`, which an edit remakes), a
//! splined shaft with a collar held on it by a rigid group (`kit`), and a sheet round a body's
//! silhouette, read from a sketch made for it, recognised as sheet metal (`sheet`).

use super::*;
use crate::model::{Place, Run};
use crate::outline::{polygon, Piece};
use crate::schema::{choice, flag, int, num, opt, picks, Params, When};
use crate::sketch::{Plane, Sketch};
use std::f64::consts::FRAC_PI_2;

/// The test plugin, as the fake host sees it: its own commands, and Edit's.
struct Toys;

const TOY_COMMANDS: [&str; 28] = [
    "body.print_face",
    "body.print_faces",
    "browser.visibility",
    "component.activate",
    "component.create",
    "component.from_bodies",
    "component.list",
    "document.inspect",
    "inspect.measure",
    "joint.as_built",
    "joint.gear",
    "joint.motion_link",
    "joint.rigid_group",
    "occurrence.copy",
    "occurrence.move",
    "plugin.preview",
    "shaft_spline.insert",
    "sheet.recognize",
    "sketch.create",
    "sketch.finish",
    "sketch.inspect",
    "sketch.project",
    "solid.chamfer",
    "solid.extrude",
    "solid.hole",
    "solid.pattern.circular",
    "solid.split_body",
    "timeline.add",
];

impl crate::fake::Plugin for Toys {
    const COMMANDS: &'static [&'static str] = &TOY_COMMANDS;
    const EDIT: bool = true;
}

type Fake = crate::fake::Fake<Toys>;

const META: Meta = Meta { id: "toys", name: "Toys", version: "0.51.0", description: "Parts to test Edit with.", min_host_version: "0.51.0", updates: "omigamedev/toys", group_icon: |_| "icons/toys.svg" };

/// All the test plugin declares to make its parts editable.
const EDIT: Edit = Edit::new(&META, &["plate", "bracket", "drill", "cut", "kit", "sheet"], forms, run);

/// The test plugin with its joints deleted in one call ([`Edit::joints_at_once`]).
const AT_ONCE_EDIT: Edit = Edit::new(&META, &["plate", "bracket", "drill", "cut", "kit", "sheet"], forms, run).joints_at_once();

/// The test plugin as the fake host sees it when its Edit deletes joints in one call.
struct ToysAtOnce;

impl crate::fake::Plugin for ToysAtOnce {
    const COMMANDS: &'static [&'static str] = &TOY_COMMANDS;
    const EDIT: bool = true;
    const JOINTS_AT_ONCE: bool = true;
}

fn forms() -> Vec<Entry> {
    let entry = |name: &'static str, fields| Entry { name, title: name, ribbon: name, group: if name == "plate" { "Plates" } else { "Toys" }, icon: "icons/toy.svg", job: false, read: false, hook: false, fields };
    vec![
        entry(
            "plate",
            vec![
                num("width", "Width (mm)", 40.0, 1.0, 500.0).help("w"),
                num("thickness", "Thickness (mm)", 5.0, 0.5, 50.0).help("t"),
                int("holes", "Holes", 0, 0, 8).help("h"),
                int("copies", "More placements", 0, 0, 8).help("c"),
                int("row", "More placements in a row, each shifted from the first", 0, 0, 8).help("r"),
                flag("mate", "A mate beside it", false).help("m"),
                flag("joints", "Joints", true).help("j"),
                flag("linked", "The mate follows by a ratio, not geared", false).help("l"),
                flag("free", "The joints turn each on its own", false).help("f"),
                flag("swap", "The mate's joint made first", false).help("s"),
                choice("plane", "Plane", "XY", &[opt("XY", "XY"), opt("XZ", "XZ")]).help("p"),
                choice("edge", "Edge", "square", &[opt("square", "Square"), opt("round", "Round")]).help("e"),
                num("radius", "Corner radius (mm)", 2.0, 0.5, 10.0).help("r").when(When::Is("edge", "round")),
                flag("bought", "Bought, not printed: a reference body", false).help("b"),
            ],
        ),
        entry("bracket", vec![num("height", "Height (mm)", 10.0, 1.0, 100.0).help("h"), num("lift", "Lift (mm)", 20.0, 0.0, 100.0).help("l")]),
        entry("drill", vec![picks("faces", "Faces", &["face"], 4).optional().help("f"), num("diameter", "Diameter (mm)", 3.0, 0.5, 20.0).help("d"), int("count", "Holes round", 1, 1, 12).help("n")]),
        entry("cut", vec![pick("body", "Body", &["body"]).optional().help("b"), num("at", "Cut at", 0.5, 0.05, 0.95).help("a")]),
        entry(
            "kit",
            vec![
                int("teeth", "Spline teeth", 12, 6, 40).help("t"),
                num("lift", "Lift (mm)", 0.0, 0.0, 100.0).help("l"),
                num("collar", "Collar (mm)", 8.0, 2.0, 30.0).help("c"),
                int("sides", "Shaft's sides (0 = round)", 0, 0, 12).help("s"),
            ],
        ),
        entry(
            "sheet",
            vec![pick("body", "Body", &["body"]).optional().help("b"), num("margin", "Margin (mm)", 5.0, 0.0, 50.0).help("m"), num("lift", "Lift (mm)", 20.0, 0.0, 100.0).help("l")],
        ),
        entry("measure", vec![]),
    ]
}

fn run(host: &mut dyn Host, entry: &str, params: &Value) -> Result<Value, Failure> {
    let forms = forms();
    let declared = forms.iter().find(|e| e.name == entry).ok_or_else(|| Failure::Input("entry", "unknown".into()))?;
    let p = Params::check(declared, params)?;
    match entry {
        "plate" => plate(host, &p),
        "bracket" => bracket(host, &p),
        "drill" => drill(host, &p),
        "cut" => cut(host, &p),
        "kit" => kit(host, &p),
        "sheet" => sheet(host, &p),
        _ => Ok(json!({"measured": true})),
    }
}

fn rect(w: f64, d: f64) -> Piece {
    polygon(&[[0.0, 0.0], [w, 0.0], [w, d], [0.0, d]])
}

/// A plate `width` × 20, with holes cut through it, more placements 30 apart along Y, more in a
/// row 30 apart along -Y, each copied shifted from the first (`row`), and a mate
/// beside it, geared to it.
fn plate(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let (w, t) = (p.num("width"), p.num("thickness"));
    let stem = format!("Plate {w}");
    let mut stems = vec![stem.clone()];
    if p.flag("mate") {
        stems.push(format!("{stem} mate"));
    }
    let mut run = Run::start(host, &stems, p.choice("plane"))?;
    let (a, name) = run.part(&stem)?;
    let s = run.sketch(&Sketch::of(format!("{name} profile"), Plane::Across(0.0), &[rect(w, 20.0)]))?;
    let body_name = if p.flag("bought") { format!("{name} (reference)") } else { name.clone() };
    let made = run.feature("solid.extrude", json!({"sketch": s, "distance": t, "operation": "new", "name": name, "body_name": body_name}))?;
    for k in 0..p.int("holes") {
        let s = run.sketch(&Sketch::of(format!("{name} hole {k} profile"), Plane::Across(t), &[Piece::Circle { c: [5.0 + 5.0 * f64::from(k), 10.0], r: 1.0 }]))?;
        let body = run.body();
        run.feature("solid.extrude", json!({"sketch": s, "distance": t, "operation": "cut", "targets": [body], "name": format!("{name} hole {k}")}))?;
    }
    if !p.flag("bought") {
        run.print_face([w / 2.0, 10.0, 0.0])?;
    }
    for k in 0..p.int("copies") {
        run.again(a, Place::shift([0.0, 30.0 * f64::from(k + 1), 0.0]))?;
    }
    for k in 0..p.int("row") {
        run.again_by(a, [0.0, -30.0 * f64::from(k + 1), 0.0])?;
    }
    if p.flag("mate") {
        let (b, mate) = run.part(&format!("{stem} mate"))?;
        let s = run.sketch(&Sketch::of(format!("{mate} profile"), Plane::Across(0.0), &[rect(10.0, 20.0)]))?;
        run.feature("solid.extrude", json!({"sketch": s, "distance": t, "operation": "new", "name": mate, "body_name": mate}))?;
        run.print_face([5.0, 10.0, 0.0])?;
        run.place(b, Place::shift([w + 10.0, 0.0, 0.0]));
        if p.flag("joints") {
            if p.flag("swap") {
                run.turns(b);
                run.turns(a);
            } else {
                run.turns(a);
                run.turns(b);
            }
            match (p.flag("free"), p.flag("linked")) {
                (true, _) => {}
                (false, true) => run.linked(a, b, 0.5),
                (false, false) => run.geared(a, b, 1.0, 2.0, false, false),
            }
        }
    }
    let mut out = json!({"body": made});
    if p.choice("edge") == "round" {
        out["radius"] = json!(p.num("radius"));
    }
    run.finish(&mut out)?;
    Ok(out)
}

/// A bracket built in the design whatever is active, its edge chamfered by a point, placed `lift`
/// up.
fn bracket(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let (h, lift) = (p.num("height"), p.num("lift"));
    let stem = format!("Bracket {h}");
    let mut run = Run::start_in_design(host, std::slice::from_ref(&stem), "XY")?;
    let (i, name) = run.part(&stem)?;
    let s = run.sketch(&Sketch::of(format!("{name} profile"), Plane::Across(0.0), &[rect(30.0, 10.0)]))?;
    run.feature("solid.extrude", json!({"sketch": s, "distance": h, "operation": "new", "name": name, "body_name": name}))?;
    let body = run.body();
    run.feature("solid.chamfer", json!({"edges": [run.world([15.0, 0.0, 0.0])], "distance": h / 20.0, "body": body, "name": format!("{name} chamfer")}))?;
    run.print_face([15.0, 5.0, 0.0])?;
    run.place(i, Place::shift([0.0, 0.0, lift]));
    let mut out = json!({"body": name});
    run.finish(&mut out)?;
    Ok(out)
}

/// A shaft 40 long, round or of `sides` sides, a spline cut into it by a point on its round,
/// turning on the design, and a collar `collar` long held on it by a rigid group, both placed
/// `lift` up.
fn kit(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let (teeth, lift) = (p.int("teeth"), p.num("lift"));
    let stems = [format!("Kit {teeth}"), format!("Kit {teeth} collar")];
    let mut run = Run::start(host, &stems, "XY")?;
    let (a, name) = run.part(&stems[0])?;
    let section = match p.int("sides") {
        0 => Piece::Circle { c: [0.0, 0.0], r: 5.0 },
        n => polygon(&(0..n).map(|k| f64::from(k) * std::f64::consts::TAU / f64::from(n)).map(|t| [5.0 * t.cos(), 5.0 * t.sin()]).collect::<Vec<_>>()),
    };
    let s = run.sketch(&Sketch::of(format!("{name} profile"), Plane::Across(0.0), &[section]))?;
    run.feature("solid.extrude", json!({"sketch": s, "distance": 40.0, "operation": "new", "name": name, "body_name": name}))?;
    let body = run.body();
    let face = run.world([5.0, 0.0, 1.0]);
    run.modify("shaft_spline.insert", json!({"shaft_face": face, "type": "involute", "teeth": teeth, "module": 0.5, "length": 10.0, "name": format!("{name} spline"), "targets": [body]}))?;
    run.print_face([0.0, -5.0, 20.0])?;
    let (b, collar) = run.part(&stems[1])?;
    let s = run.sketch(&Sketch::of(format!("{collar} profile"), Plane::Across(0.0), &[Piece::Circle { c: [0.0, 0.0], r: 9.0 }, Piece::Circle { c: [0.0, 0.0], r: 5.0 }]))?;
    run.feature("solid.extrude", json!({"sketch": s, "distance": p.num("collar"), "operation": "new", "name": collar, "body_name": collar}))?;
    run.print_face([7.0, 0.0, 0.0])?;
    run.place(a, Place::shift([0.0, 0.0, lift]));
    run.place(b, Place::shift([0.0, 0.0, lift + 20.0]));
    run.turns(a);
    let held = [run.parts()[a].occurrence, run.parts()[b].occurrence];
    let mut out = json!({});
    run.finish(&mut out)?;
    host.run("joint.rigid_group", json!({"occurrences": held}))?;
    Ok(out)
}

/// A sheet 3 thick round a picked box's silhouette seen from above, `margin` past it, placed `lift`
/// up: the silhouette read from a sketch the body is projected into and deleted again, as OmiLaser
/// traces a template, and the sheet recognised as sheet metal by a point on its top face.
fn sheet(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let body = p.raw("body").and_then(Value::as_array).and_then(|a| a.first()).and_then(|b| b.get("name")).and_then(Value::as_str).ok_or_else(|| Failure::Input("body", "pick the body to trace".into()))?.to_owned();
    let made = host.run("sketch.create", json!({"plane": "XY"}))?;
    let id = made["sketch"].clone();
    host.run("sketch.project", json!({"refs": [{"body": body}], "construction": false}))?;
    host.run("sketch.finish", json!({}))?;
    let read = host.run("sketch.inspect", json!({"sketch": id}))?;
    host.run("timeline.delete", json!({"feature": id}))?;
    let ends = read["curves"].as_array().into_iter().flatten().flat_map(|c| [&c["start_at"], &c["end_at"]]);
    let points: Vec<[f64; 2]> = ends.filter_map(|q| Some([q.get(0)?.as_f64()?, q.get(1)?.as_f64()?])).collect();
    if points.is_empty() {
        return Err(Failure::Input("body", "its silhouette is empty".into()));
    }
    let (lo, hi) = points.iter().fold(([f64::MAX; 2], [f64::MIN; 2]), |(lo, hi), q| ([lo[0].min(q[0]), lo[1].min(q[1])], [hi[0].max(q[0]), hi[1].max(q[1])]));
    let m = p.num("margin");
    let (w, d) = (hi[0] - lo[0] + 2.0 * m, hi[1] - lo[1] + 2.0 * m);
    let stem = format!("Sheet {w}");
    let mut run = Run::start_in_design(host, std::slice::from_ref(&stem), "XY")?;
    let (i, name) = run.part(&stem)?;
    let s = run.sketch(&Sketch::of(format!("{name} profile"), Plane::Across(0.0), &[rect(w, d)]))?;
    let made = run.feature("solid.extrude", json!({"sketch": s, "distance": 3.0, "operation": "new", "name": name, "body_name": name}))?;
    run.modify("sheet.recognize", json!({"body": made, "rule": "Toy 3 mm", "face": run.world([w / 2.0, d / 2.0, 3.0])}))?;
    run.print_face([w / 2.0, d / 2.0, 0.0])?;
    run.place(i, Place::shift([lo[0] - m, lo[1] - m, p.num("lift")]));
    let mut out = json!({"body": name});
    run.finish(&mut out)?;
    Ok(out)
}

/// The face picks of `p`'s `faces`: each body and point.
fn face_picks(p: &Params) -> Vec<(String, Value)> {
    p.raw("faces").and_then(Value::as_array).into_iter().flatten().filter_map(|f| Some((f.get("body")?.as_str()?.to_owned(), f.get("point")?.clone()))).collect()
}

/// A hole at each picked point, into the picked body in its own component, and a circle of them
/// round it: features of the user's body, made outside any part.
fn drill(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let picks = face_picks(p);
    if picks.is_empty() {
        return Err(Failure::Input("faces", "pick where the holes go".into()));
    }
    let stem = format!("Hole {}", p.num("diameter"));
    let (suffix, active) = crate::model::free_suffix(host, std::slice::from_ref(&stem))?;
    let comps = host.run("component.list", json!({"compact": true, "bodies": true}))?;
    let mut current = active;
    for (k, (body, point)) in picks.iter().enumerate() {
        host.run("inspect.measure", json!({"bodies": [body]}))?;
        let component = holder(&comps, body).unwrap_or(0);
        if component != current {
            let occurrence = comps["components"].as_array().unwrap().iter().find(|c| c["id"] == json!(component)).and_then(|c| c.pointer("/occurrences/0/id")).cloned();
            host.run("component.activate", json!({"component": component, "occurrence": occurrence}))?;
            current = component;
        }
        let name = if k == 0 { format!("{stem}{suffix}") } else { format!("{stem}{suffix} {k}") };
        host.run("solid.hole", json!({"position": point, "diameter": p.num("diameter"), "targets": [body], "name": name}))?;
        if p.int("count") > 1 {
            host.run("solid.pattern.circular", json!({"features": [name], "axis": {"origin": [0, 0, 0], "dir": [0, 0, 1]}, "count": p.int("count"), "name": format!("{name} round")}))?;
        }
    }
    if current != active {
        host.run("component.activate", json!({"component": if active == 0 { json!("root") } else { json!(active) }}))?;
    }
    Ok(json!({"holes": picks.len()}))
}

/// The picked box cut across X at `at` of its length, the two pieces renamed A and B, each made a
/// component, and the piece that keeps the box's own body marked to print on its cut face.
fn cut(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let body = p.raw("body").and_then(Value::as_array).and_then(|a| a.first()).and_then(|b| b.get("name")).and_then(Value::as_str).ok_or_else(|| Failure::Input("body", "pick the body to cut".into()))?.to_owned();
    host.run("body.print_faces", json!({"bodies": [body]}))?;
    let m = host.run("inspect.measure", json!({"bodies": [body]}))?;
    let (lo, hi) = (m["bodies"][0]["bbox"]["min"][0].as_f64().unwrap(), m["bodies"][0]["bbox"]["max"][0].as_f64().unwrap());
    let x = lo + p.num("at") * (hi - lo);
    let reply = host.run("solid.split_body", json!({"body": body, "plane": {"origin": [x, 0.0, 0.0], "normal": [1.0, 0.0, 0.0]}, "name": format!("{body} cut")}))?;
    let other = reply["created_bodies"][0].as_str().unwrap().to_owned();
    let (a, b) = (format!("{body} A"), format!("{body} B"));
    host.run("body.rename", json!({"body": body, "name": a}))?;
    host.run("body.rename", json!({"body": other, "name": b}))?;
    host.run("component.from_bodies", json!({"bodies": [a, b]}))?;
    host.run("body.print_face", json!({"body": a, "point": [x, 10.0, 5.0]}))?;
    Ok(json!({"pieces": [a, b]}))
}

fn go(h: &mut Fake, entry: &str, params: Value) -> Value {
    EDIT.execute(h, entry, &params).unwrap_or_else(|e| panic!("{entry} {params}: {e:?}"))
}

/// A part an edit makes a reference body (bought, or machined, not printed) loses the print face
/// it was marked with; one made printed again is marked again.
#[test]
fn a_part_made_a_reference_body_loses_its_print_face() {
    let mut h = Fake::default();
    let marks = |h: &mut Fake, body: &str| h.run("body.print_faces", json!({"bodies": [body]})).unwrap()["bodies"][0]["status"].clone();
    let out = go(&mut h, "plate", json!({}));
    assert_eq!((out["print_faces"].clone(), marks(&mut h, "Plate 40")), (json!(["Plate 40"]), json!("set")));
    let out = go(&mut h, "plate", json!({"op": "1", "bought": true}));
    assert_eq!((out["edited"].clone(), out["body"].clone(), out.get("print_faces").cloned()), (json!("in place"), json!("Plate 40 (reference)"), None), "{out}");
    assert_eq!(marks(&mut h, "Plate 40 (reference)"), json!("none"));
    let out = go(&mut h, "plate", json!({"op": "1", "bought": false}));
    assert_eq!((out["body"].clone(), out["print_faces"].clone(), marks(&mut h, "Plate 40")), (json!("Plate 40"), json!(["Plate 40"]), json!("set")), "{out}");
}

fn refused(h: &mut Fake, entry: &str, params: Value) -> &'static str {
    match EDIT.execute(h, entry, &params) {
        Err(Failure::Input(field, _)) => field,
        other => panic!("{entry} {params}: {other:?}"),
    }
}

fn near(a: [f64; 3], b: [f64; 3]) {
    assert!((0..3).all(|i| (a[i] - b[i]).abs() < 1e-9), "{a:?} is not {b:?}");
}

fn at(h: &Fake, occurrence: u64) -> Place {
    h.placement(occurrence).map_or(Place::HOME, |m| place_of(&m))
}

#[test]
fn a_plugin_gets_edit_by_declaring_its_editable_entries() {
    let text = EDIT.manifest(&TOY_COMMANDS, false);
    let m: Value = serde_json::from_str(&text).unwrap();
    let entries = m["runtime"]["entries"].as_array().unwrap();
    let edit = entries.last().unwrap();
    assert_eq!((edit["name"].clone(), edit["effect"].clone()), (json!("edit"), json!("read")));
    assert_eq!(edit["slots"], json!([{"kind": "menu", "name": "Edit part"}, {"kind": "ribbon", "name": "Edit part"}]));
    assert_eq!(edit["input_schema"]["x-solidcraft-icon"], json!("icons/edit.svg"));
    let part = &edit["input_schema"]["properties"]["part"];
    assert_eq!(part["x-solidcraft-selection"], json!({"version": 1, "accept": ["body", "face"]}));
    assert_eq!(part["x-solidcraft-help"], json!("https://github.com/omigamedev/toys#editing-a-part"));
    assert!(part["description"].as_str().unwrap().starts_with("The part to change"));
    // In the ribbon group of the first editable entry.
    let groups = m["runtime"]["ribbon_groups"].as_array().unwrap();
    assert!(groups.iter().any(|g| g["label"] == json!("Plates") && g["entries"].as_array().unwrap().contains(&json!("edit"))));
    // Its commands and Edit's, sorted, each once.
    let commands: Vec<&str> = m["runtime"]["commands"].as_array().unwrap().iter().map(|c| c.as_str().unwrap()).collect();
    assert!(commands.windows(2).all(|w| w[0] < w[1]), "{commands:?}");
    assert!(COMMANDS.iter().chain(&TOY_COMMANDS).all(|c| commands.contains(c)));
    // Every entry the plugin has is in it, and the data's format.
    assert_eq!(entries.len(), forms().len() + 1);
    assert_eq!(m["runtime"]["data_format"], json!(manifest::DATA_FORMAT));
    // Another plugin's words.
    let gear = Edit::new(&META, &["plate"], forms, run).naming("gear", "Edit gear", "gear", "Gear", "The gear to change", "editing-a-gear").entry();
    assert_eq!((gear.title, gear.fields[0].key, gear.fields[0].link), ("Edit gear", "gear", Some("https://github.com/omigamedev/toys#editing-a-gear")));
}

#[test]
fn a_run_is_recorded_and_edit_reopens_its_form() {
    let mut h = Fake::default();
    let out = go(&mut h, "plate", json!({"width": 40, "holes": 1}));
    assert_eq!(out["record"], json!("1"));
    let record = &h.storage["records"]["1"];
    assert_eq!((record["entry"].clone(), record["v"].clone(), record["params"].clone()), (json!("plate"), json!(FORMAT), json!({"width": 40, "holes": 1})));
    // Each sketch and feature with the fingerprint of what the run asked for: a sketch's, of all
    // it draws, of its plane and of its curves.
    let mut steps = record["steps"].clone();
    for (i, step) in steps.as_array_mut().unwrap().iter_mut().enumerate() {
        let sum = step.as_object_mut().unwrap().remove("sum");
        let sketch = step.get("sketch").is_some();
        let len = sum.as_ref().and_then(Value::as_str).map(str::len);
        assert_eq!(len, [None, Some(34), Some(16), Some(34), Some(16)][i], "{step}: {sum:?} (sketch: {sketch})");
    }
    assert_eq!(
        steps,
        json!([
            {"part": 1, "occurrence": 2, "name": "Plate 40"},
            {"sketch": 3, "name": "Plate 40 profile"},
            {"feature": 4, "command": "solid.extrude", "body": "Plate 40", "name": "Plate 40"},
            {"sketch": 5, "name": "Plate 40 hole 0 profile"},
            {"feature": 6, "command": "solid.extrude", "name": "Plate 40 hole 0"},
        ])
    );
    assert_eq!(h.storage["data_format"], json!(1));
    // A second run gets the next key; one that is not editable is not recorded.
    assert_eq!(go(&mut h, "plate", json!({}))["record"], json!("2"));
    assert!(go(&mut h, "measure", json!({})).get("record").is_none());
    // Edit, on the part's body or one of its faces: its form, with its inputs and its record.
    for pick in [json!({"type": "body", "name": "Plate 40"}), json!({"type": "face", "body": "Plate 40", "index": 3, "point": [1, 2, 0]})] {
        h.forms.clear();
        let out = go(&mut h, "edit", json!({"part": [pick]}));
        assert_eq!(out, json!({"part": "Plate 40", "entry": "plate", "record": "1"}));
        assert_eq!(h.forms, vec![("plate".to_string(), json!({"width": 40, "holes": 1, "op": "1"}))]);
    }
    // A body no run made has nothing to edit, and Edit needs a pick. The toys keep records for
    // some of their entries, and say which.
    h.add_later("Bracket");
    match EDIT.execute(&mut h, "edit", &json!({"part": [{"type": "body", "name": "Bracket"}]})) {
        Err(Failure::Input("part", why)) => assert_eq!(why, "Bracket has no Toys inputs to edit: Toys keeps them for what plate, bracket, drill, cut, kit or sheet makes, and did not make it so, or made it before it kept records. To change what Toys cut into it, pick one of the faces it cut"),
        other => panic!("{other:?}"),
    }
    assert_eq!(refused(&mut h, "edit", json!({"part": [{"type": "body", "name": "Nothing"}]})), "part");
    assert_eq!(refused(&mut h, "edit", json!({})), "part");
}

#[test]
fn an_edit_changes_the_part_in_place() {
    let mut h = Fake::default();
    go(&mut h, "plate", json!({"width": 40, "holes": 1}));
    let later = h.add_later("Cover");
    h.forget_calls();
    let out = go(&mut h, "plate", json!({"width": 50, "thickness": 6, "op": "1"}));
    assert_eq!((out["edited"].clone(), out["record"].clone(), out["body"].clone()), (json!("in place"), json!("1"), json!("Plate 50")));
    // Nothing new: the component, the sketches and the extrudes are the ones there were.
    assert!(h.args("component.create").is_empty() && h.args("component.activate").is_empty());
    assert_eq!(h.features(), ["Plate 50 profile", "Plate 50", "Plate 50 hole 0 profile", "Plate 50 hole 0", "Cover"]);
    assert_eq!(h.timeline.iter().map(|f| f.id).collect::<Vec<_>>(), [3, 4, 5, 6, later]);
    assert_eq!((h.comps[0].name.as_str(), h.bodies()[0].clone()), ("Plate 50", ("Plate 50".to_string(), 4)));
    // The sketches took fresh ones' contents, which go together at the end; the hole's moved to
    // the plate's new top, the profile's stays on its plane. The extrudes took their new inputs
    // under the old names.
    let replace = h.args("sketch.replace");
    assert_eq!((replace.len(), replace[0]["sketch"].clone(), replace[0]["keep_ids"].clone()), (2, json!(3), json!(true)));
    let drawn: Vec<Value> = replace.iter().map(|r| r["from"].clone()).collect();
    assert_eq!(h.args("timeline.delete"), [&json!({"features": drawn})]);
    assert_eq!(h.args("sketch.redefine"), [&json!({"sketch": 5, "flip": false, "author_path": [2], "plane": "XY", "offset": "6"})]);
    let redefine = h.args("timeline.redefine");
    assert_eq!((redefine[0]["feature"].clone(), redefine[0]["params"]["body_name"].clone(), redefine[0]["params"]["distance"].clone()), (json!(4), json!("Plate 40"), json!(6.0)));
    assert_eq!(redefine[1]["params"]["targets"], json!(["Plate 40"]), "the cut finds the body by the name it has");
    assert_eq!(h.timeline[0].args["sketch"]["points"][1]["pos"], json!([50.0, 0.0]), "the origin is the outline's first corner");
    // Rolled back before the part, forward once; names change when every body is back.
    let names = h.names();
    let at = |c: &str| names.iter().position(|n| *n == c).unwrap_or_else(|| panic!("no {c}"));
    assert_eq!(h.args("timeline.roll_to"), [&json!({"position": 0})]);
    assert!(at("timeline.roll_to") < at("plugin.preview") && at("timeline.redefine") < at("timeline.roll_to_end") && at("timeline.roll_to_end") < at("body.rename"));
    assert_eq!(h.marker, None);
    // The record's new inputs, its steps, and their names as the plugin gave them; one write.
    let record = &h.storage["records"]["1"];
    assert_eq!(record["params"], json!({"width": 50, "thickness": 6, "holes": 1}));
    assert_eq!((record["steps"][2]["feature"].clone(), record["steps"][2]["body"].clone(), record["steps"][2]["name"].clone()), (json!(4), json!("Plate 50"), json!("Plate 50")));
    assert_eq!(h.args("storage.patch").len(), 1);
    // Its print face, marked again once it is where it ends.
    assert_eq!(h.print_faces.last().map(|(b, _, p)| (b.clone(), p.clone())), Some(("Plate 50".to_string(), json!([25.0, 10.0, 0.0]))));
    // The data was read once, in one piece.
    assert_eq!(h.names().iter().filter(|c| **c == "storage.get-document").count(), 1);
    assert!(h.args("storage.get").is_empty());
}

#[test]
fn an_edit_leaves_what_the_run_asks_for_as_before_alone() {
    let mut h = Fake::default();
    go(&mut h, "plate", json!({"width": 40, "holes": 2}));
    // The same inputs: nothing is drawn, replaced or redefined.
    h.forget_calls();
    assert_eq!(go(&mut h, "plate", json!({"op": "1"}))["edited"], json!("in place"));
    for command in ["timeline.add", "sketch.replace", "sketch.redefine", "timeline.redefine", "timeline.delete"] {
        assert!(h.args(command).is_empty(), "{command}: {:?}", h.args(command));
    }
    // A wider plate: its outline drawn anew on its plane; its extrude, and the holes, the same as
    // they were but for their names, are left as they are and renamed.
    h.forget_calls();
    go(&mut h, "plate", json!({"width": 50, "op": "1"}));
    assert_eq!((h.args("sketch.replace").len(), h.args("sketch.redefine").len()), (1, 0));
    assert_eq!(h.args("sketch.replace")[0]["sketch"], json!(3));
    assert!(h.args("timeline.redefine").is_empty());
    assert_eq!(h.features(), ["Plate 50 profile", "Plate 50", "Plate 50 hole 0 profile", "Plate 50 hole 0", "Plate 50 hole 1 profile", "Plate 50 hole 1"]);
    assert_eq!(h.bodies()[0].0, "Plate 50");
    // Thicker: the extrudes take their new depth.
    h.forget_calls();
    go(&mut h, "plate", json!({"thickness": 6, "op": "1"}));
    let redefined: Vec<Value> = h.args("timeline.redefine").iter().map(|r| r["feature"].clone()).collect();
    assert_eq!(redefined, [json!(4), json!(6), json!(8)]);
    // A record from before fingerprints changes every step, and keeps their fingerprints from then.
    let mut old = h.storage["records"]["1"].clone();
    for step in old["steps"].as_array_mut().unwrap() {
        step.as_object_mut().unwrap().remove("sum");
    }
    h.storage["records"]["1"] = old;
    h.forget_calls();
    go(&mut h, "plate", json!({"op": "1"}));
    assert_eq!((h.args("sketch.replace").len(), h.args("timeline.redefine").len(), h.args("timeline.delete").len()), (3, 3, 1));
    assert!(h.storage["records"]["1"]["steps"].as_array().unwrap().iter().skip(1).all(|s| s["sum"].is_string()));
}

#[test]
fn a_part_that_takes_other_steps_is_rebuilt_in_its_component_and_parts_come_and_go() {
    let mut h = Fake::default();
    go(&mut h, "plate", json!({}));
    h.add_later("Cover");
    h.forget_calls();
    // Two holes: other steps, made again in the same component.
    let out = go(&mut h, "plate", json!({"holes": 2, "op": "1"}));
    assert_eq!(out["edited"], json!("rebuilt"));
    assert!(h.args("component.create").is_empty(), "the component is kept");
    assert_eq!(h.args("timeline.delete"), [&json!({"features": [3, 4]})]);
    assert_eq!(h.features(), ["Plate 40 profile", "Plate 40", "Plate 40 hole 0 profile", "Plate 40 hole 0", "Plate 40 hole 1 profile", "Plate 40 hole 1", "Cover"]);
    assert!(h.timeline[..6].iter().all(|f| f.component == 1));
    assert_eq!((h.marker, h.active), (None, 0));
    // A mate asked for is made, beside it and geared; left out again, it goes with its component.
    let out = go(&mut h, "plate", json!({"mate": true, "op": "1"}));
    assert_eq!(out["components"], json!(["Plate 40", "Plate 40 mate"]));
    assert_eq!((h.comps.len(), h.joints.len(), h.links.len()), (2, 2, 1));
    near(at(&h, h.comps[1].placed[0].0).at, [50.0, 0.0, 0.0]);
    let mate = h.comps[1].id;
    h.forget_calls();
    go(&mut h, "plate", json!({"mate": false, "op": "1"}));
    assert_eq!(h.args("component.delete"), [&json!({"component": mate})]);
    assert_eq!((h.comps.len(), h.joints.len()), (1, 0));
    // Deleted by the user, the plate is made anew under its key.
    h.run("component.delete", json!({"component": 1})).unwrap();
    let out = go(&mut h, "plate", json!({"width": 30, "op": "1"}));
    assert_eq!((out["record"].clone(), h.comps.len()), (json!("1"), 1));
    assert_eq!(h.storage["records"].as_object().unwrap().len(), 1);
}

#[test]
fn joints_are_made_again_turned_as_far_as_they_were_and_recorded_by_their_names() {
    let mut h = Fake::default();
    go(&mut h, "plate", json!({"mate": true}));
    let steps = h.storage["records"]["1"]["steps"].as_array().unwrap().clone();
    let recorded: Vec<Value> = steps.iter().filter(|s| s.get("joint").is_some()).cloned().collect();
    assert_eq!(recorded, [json!({"joint": h.joints[0].id, "name": "Plate 40 axis"}), json!({"joint": h.joints[1].id, "name": "Plate 40 mate axis"})]);
    // The user turned the plate 30 degrees; the mate follows through the coupling.
    h.joints[0].value = 30.0;
    h.joints[1].value = -15.0;
    let old: Vec<u64> = h.joints.iter().map(|j| j.id).collect();
    h.forget_calls();
    go(&mut h, "plate", json!({"width": 60, "op": "1"}));
    let new: Vec<u64> = h.joints.iter().map(|j| j.id).collect();
    assert!(new.iter().all(|id| !old.contains(id)) && new.len() == 2);
    assert_eq!(h.args("joint.drive"), [&json!({"joint": old[0], "value": 0}), &json!({"joint": new[0], "value": 30.0})]);
    assert_eq!(h.args("joint.delete"), [&json!({"joint": old[0]}), &json!({"joint": old[1]})]);
    let names = h.names();
    let at = |c: &str| names.iter().position(|n| *n == c).unwrap();
    assert!(at("joint.delete") < at("occurrence.move") && at("occurrence.move") < at("joint.as_built"));
    // A joint whose id the design no longer has is found by the name SolidCraft gave it.
    let mut record = h.storage["records"]["1"].clone();
    for step in record["steps"].as_array_mut().unwrap().iter_mut().filter(|s| s.get("joint").is_some()) {
        step["joint"] = json!(999);
    }
    h.storage["records"]["1"] = record;
    h.forget_calls();
    go(&mut h, "plate", json!({"width": 70, "op": "1"}));
    assert_eq!(h.args("joint.delete"), [&json!({"joint": new[0]}), &json!({"joint": new[1]})]);
}

#[test]
fn a_motion_link_is_made_again_between_the_joints_made_again() {
    let mut h = Fake::default();
    go(&mut h, "plate", json!({"mate": true, "linked": true}));
    assert_eq!(h.links.len(), 1);
    // The user turned the plate; the mate follows it, half as far.
    h.joints[0].value = 20.0;
    h.joints[1].value = 10.0;
    let driver = h.joints[0].id;
    h.forget_calls();
    go(&mut h, "plate", json!({"width": 60, "op": "1"}));
    let ids: Vec<u64> = h.joints.iter().map(|j| j.id).collect();
    let link = h.args("joint.motion_link");
    assert_eq!(link.len(), 1);
    assert_eq!((link[0]["a"].clone(), link[0]["b"].clone(), link[0]["ratio"].clone()), (json!(h.joints[0].name), json!(h.joints[1].name), json!(0.5)));
    assert_eq!(h.links, [(ids[0], ids[1])]);
    // The joints are made before the link, and only the driving one is turned again.
    let names = h.names();
    let at = |c: &str| names.iter().position(|n| *n == c).unwrap();
    assert!(at("joint.as_built") < at("joint.motion_link"));
    assert_eq!(h.args("joint.drive"), [&json!({"joint": driver, "value": 0}), &json!({"joint": ids[0], "value": 20.0})]);
}

#[test]
fn each_joint_is_turned_again_as_far_as_the_one_that_joined_the_same_parts() {
    let mut h = Fake::default();
    go(&mut h, "plate", json!({"mate": true, "free": true}));
    // The user turned the plate 30 degrees and the mate -15, each on its own.
    let turn = |h: &mut Fake, name: &str, v: f64| h.joints.iter_mut().find(|j| j.name == name).unwrap().value = v;
    turn(&mut h, "Plate 40 axis", 30.0);
    turn(&mut h, "Plate 40 mate axis", -15.0);
    let value = |h: &Fake, b: u64| h.joints.iter().find(|j| j.b == b).unwrap().value;
    let (plate, mate) = (h.comps[0].placed[0].0, h.comps[1].placed[0].0);
    // Made again the other way round, and renamed with the width: each turned as far as it was.
    go(&mut h, "plate", json!({"width": 60, "swap": true, "op": "1"}));
    assert_eq!(h.joints.iter().map(|j| j.name.as_str()).collect::<Vec<_>>(), ["Plate 60 mate axis", "Plate 60 axis"]);
    assert_eq!((value(&h, plate), value(&h, mate)), (30.0, -15.0));
    // The plate made anew (another number of placements), its joint on its new placement: turned
    // as its old one was.
    go(&mut h, "plate", json!({"width": 50, "copies": 1, "op": "1"}));
    let plate = h.comps.iter().find(|c| c.name == "Plate 50").unwrap().placed[0].0;
    assert_eq!((value(&h, plate), value(&h, mate)), (30.0, -15.0));
    // Only the mate turned, made again in the first order: the mate's joint alone is driven.
    turn(&mut h, "Plate 50 axis", 0.0);
    h.forget_calls();
    go(&mut h, "plate", json!({"swap": false, "op": "1"}));
    assert_eq!((value(&h, plate), value(&h, mate)), (0.0, -15.0));
    let mine = h.joints.iter().find(|j| j.b == mate).unwrap().id;
    assert_eq!(h.args("joint.drive").last(), Some(&&json!({"joint": mine, "value": -15.0})));
    assert_eq!(h.args("joint.drive").len(), 2);
}

#[test]
fn a_joint_recorded_on_the_design_and_named_for_old_inputs_is_turned_again_on_the_part_it_moves() {
    let old = |joint: u64, name: &str, kind: &str, a: u64, b: u64, value: f64| Turned { joint, name: Some(name.into()), kind: kind.into(), a, b, value };
    // An older version joined the lid to the design; the run now joins it to the holder, and
    // names it for three cells.
    let turned = [old(28, "Battery lid 2xAA slide", "slider", 0, 23, 5.0)];
    let new = [(51, Some("Battery holder 3xAA mount".to_owned())), (52, Some("Battery lid 3xAA slide".to_owned()))];
    let ends = [(51, "rigid".to_owned(), 0, 2), (52, "slider".to_owned(), 2, 23)];
    assert_eq!(turned_again(&turned, &new, &ends, &[]), [(52, json!(5.0))]);
    // Of two of a type, the one that moves the same part, though a looser match comes first in
    // the record: each takes its own.
    let turned = [old(1, "Arm swing", "revolute", 0, 9, 10.0), old(2, "Horn axis", "revolute", 0, 5, 45.0)];
    let new = [(60, Some("Horn 21T axis".to_owned())), (61, Some("Arm swing".to_owned()))];
    let ends = [(60, "revolute".to_owned(), 2, 5), (61, "revolute".to_owned(), 2, 7)];
    assert_eq!(turned_again(&turned, &new, &ends, &[(9, 7)]), [(61, json!(10.0)), (60, json!(45.0))]);
    // Nothing alike: the first of its type, else none.
    let turned = [old(3, "Lid", "slider", 0, 4, 2.0), old(4, "Ball", "ball", 0, 4, 1.0)];
    let ends = [(70, "revolute".to_owned(), 0, 8), (71, "slider".to_owned(), 0, 8)];
    assert_eq!(turned_again(&turned, &[(70, None), (71, None)], &ends, &[]), [(71, json!(2.0))]);
}

#[test]
fn an_edit_keeps_the_parts_where_the_user_put_them() {
    let mut h = Fake::default();
    go(&mut h, "plate", json!({"mate": true, "joints": false}));
    // The user moves the pair: a quarter turn about Z, then 100 up.
    let user = Place::about_z(FRAC_PI_2).then(&Place::shift([0.0, 0.0, 100.0]));
    let mate = at(&h, 6);
    near(mate.at, [50.0, 0.0, 0.0]);
    h.put(2, user.matrix());
    h.put(6, mate.then(&user).matrix());
    h.forget_calls();
    go(&mut h, "plate", json!({"width": 60, "op": "1"}));
    // The plate stays; the mate goes to its new place beside it, moved as the user moved the pair.
    assert_eq!(h.args("occurrence.move").len(), 1);
    assert_eq!(h.placement(2), Some(user.matrix()));
    near(at(&h, 6).at, [0.0, 70.0, 100.0]);
    // The record keeps the run's own placement, so the next edit finds the user's again.
    let placed = &h.storage["records"]["1"]["steps"][3]["at"];
    assert_eq!((placed[3].clone(), placed[7].clone()), (json!(70.0), json!(0.0)));
    // Each part's print face, where the user's placement puts it.
    let mark = |body: &str| h.print_faces.iter().rev().find(|(b, _, _)| b == body).map(|(_, _, p)| [0, 1, 2].map(|i| p[i].as_f64().unwrap())).unwrap();
    near(mark("Plate 60"), user.point([30.0, 10.0, 0.0]));
    near(mark("Plate 60 mate"), at(&h, 6).point([5.0, 10.0, 0.0]));
    // On another plane the pair is laid on it, where the user put it.
    go(&mut h, "plate", json!({"width": 60, "plane": "XZ", "op": "1"}));
    near(at(&h, 2).at, [0.0, 0.0, 100.0]);
    near(at(&h, 2).z, [-1.0, 0.0, 0.0]);
}

#[test]
fn parts_in_a_component_placed_away_from_the_origin_are_edited_there() {
    let mut h = Fake::default();
    // The user works in a car body placed a quarter turn about X and 100 along Y.
    let car = Place::about_x(FRAC_PI_2).then(&Place::shift([0.0, 100.0, 0.0]));
    let (body, _) = h.add_component("Car", Some(car.matrix()));
    h.run("component.activate", json!({"component": body})).unwrap();
    go(&mut h, "plate", json!({"mate": true, "joints": false}));
    assert!(h.comps[1..].iter().all(|c| c.parent == body), "made in the car");
    assert_eq!(h.storage["records"]["1"]["home"], json!(body));
    // Later the user works in the design itself, and edits the plate.
    h.run("component.activate", json!({"component": "root"})).unwrap();
    h.forget_calls();
    let out = go(&mut h, "plate", json!({"width": 60, "holes": 1, "op": "1"}));
    assert_eq!(out["edited"], json!("rebuilt"));
    // The new steps go into the plate's own component, in the car; the design is active again.
    assert!(h.timeline.iter().filter(|f| f.name.starts_with("Plate 60 hole")).all(|f| f.component == h.comps[1].id));
    assert_eq!(h.active, 0);
    // The print faces are given where the car puts the parts.
    let mark = |b: &str| h.print_faces.iter().rev().find(|(n, _, _)| n == b).map(|(_, _, p)| [0, 1, 2].map(|i| p[i].as_f64().unwrap())).unwrap();
    near(mark("Plate 60"), car.point([30.0, 10.0, 0.0]));
    near(mark("Plate 60 mate"), at(&h, h.comps[2].placed[0].0).then(&car).point([5.0, 10.0, 0.0]));
    // The sketches are hidden with their folders, through the car's placement.
    let folders = h.args("browser.visibility").last().unwrap()["tree_folders"].clone();
    assert_eq!(folders, json!([format!("o:{}/{}/sketches", h.comps[0].placed[0].0, h.comps[1].placed[0].0), format!("o:{}/{}/sketches", h.comps[0].placed[0].0, h.comps[2].placed[0].0)]));
}

#[test]
fn parts_built_in_the_design_stay_there_and_go_back_to_their_origin_while_their_chamfers_change() {
    let mut h = Fake::default();
    // The user's own component is active when the bracket is made, and when it is edited.
    let (mine, _) = h.add_component("Mine", Some(Place::shift([500.0, 0.0, 0.0]).matrix()));
    h.run("component.activate", json!({"component": mine})).unwrap();
    go(&mut h, "bracket", json!({}));
    let bracket = h.comps.iter().find(|c| c.name == "Bracket 10").unwrap().clone();
    assert_eq!((bracket.parent, h.active), (0, mine));
    assert!(h.storage["records"]["1"].get("home").is_none(), "made in the design");
    let occurrence = bracket.placed[0].0;
    near(at(&h, occurrence).at, [0.0, 0.0, 20.0]);
    h.forget_calls();
    let out = go(&mut h, "bracket", json!({"height": 12, "lift": 30, "op": "1"}));
    assert_eq!(out["edited"], json!("in place"));
    // Back at its origin while its chamfer changes, in its component, then where the run puts it.
    let moves = h.args("occurrence.move");
    assert_eq!(moves[0], &json!({"occurrence": occurrence, "to_matrix": Place::HOME.matrix()}));
    let names = h.names();
    let first = |c: &str| names.iter().position(|n| *n == c).unwrap();
    let redefines: Vec<usize> = names.iter().enumerate().filter(|(_, n)| **n == "timeline.redefine").map(|(i, _)| i).collect();
    assert!(first("occurrence.move") < redefines[1], "parked before the chamfer changes");
    assert!(h.args("component.activate").contains(&&json!({"component": bracket.id})), "the chamfer changes in its component");
    near(at(&h, occurrence).at, [0.0, 0.0, 30.0]);
    // Still in the design, and the user's component is active again.
    assert_eq!((h.comps.iter().find(|c| c.id == bracket.id).unwrap().parent, h.active), (0, mine));
    // A bracket the user moved stays where the user put it, lifted as the run lifts it.
    h.put(occurrence, Place::shift([7.0, 8.0, 30.0]).matrix());
    go(&mut h, "bracket", json!({"height": 14, "op": "1"}));
    near(at(&h, occurrence).at, [7.0, 8.0, 30.0]);
    go(&mut h, "bracket", json!({"lift": 5, "op": "1"}));
    near(at(&h, occurrence).at, [7.0, 8.0, 5.0]);
}

#[test]
fn a_sheet_traced_from_a_body_is_recognised_again_at_its_origin_and_its_tracing_sketches_go() {
    let mut h = Fake::default();
    h.add_block("Hull", 0, [10.0, 20.0, 0.0], [50.0, 40.0, 15.0]);
    go(&mut h, "sheet", json!({"body": [{"type": "body", "name": "Hull"}]}));
    // The recognition is a step of the part; the sketch the silhouette was read from is not.
    let commands: Vec<&str> = h.storage["records"]["1"]["steps"].as_array().unwrap().iter().filter_map(|s| s.get("command")?.as_str()).collect();
    assert_eq!(commands, ["solid.extrude", "sheet.recognize"]);
    let occurrence = h.comps[0].placed[0].0;
    near(at(&h, occurrence).at, [5.0, 15.0, 20.0]);
    let features = h.timeline.len();
    h.put(occurrence, Place::shift([100.0, 0.0, 20.0]).matrix());
    h.forget_calls();
    let out = go(&mut h, "sheet", json!({"margin": 8, "op": "1"}));
    assert_eq!(out["edited"], json!("in place"));
    // The plan read the silhouette as the run did, each from a sketch it deleted again.
    assert_eq!(h.args("sketch.create").len(), 2);
    assert_eq!(h.args("timeline.delete").iter().filter(|a| a.get("feature").is_some()).count(), 2);
    assert_eq!(h.timeline.len(), features);
    // No new recognition: its own, redefined with the part back at its origin and in its component,
    // its face where a new run picks it.
    assert!(h.args("sheet.recognize").is_empty());
    let names = h.names();
    let recognised = names.iter().enumerate().position(|(i, n)| *n == "timeline.redefine" && h.calls[i].1["command"] == json!("sheet.recognize")).unwrap();
    let home = names.iter().position(|n| *n == "occurrence.move").unwrap();
    assert_eq!(h.calls[home].1, json!({"occurrence": occurrence, "to_matrix": Place::HOME.matrix()}));
    assert!(home < recognised, "{names:?}");
    assert!(h.args("component.activate").contains(&&json!({"component": h.comps[0].id})));
    assert_eq!(h.calls[recognised].1["params"]["face"], json!([28.0, 18.0, 3.0]));
    // Where the user put it, 3 mm larger each way.
    near(at(&h, occurrence).at, [97.0, -3.0, 20.0]);
}

#[test]
fn a_part_whose_features_stay_as_they_were_stays_where_it_is() {
    let mut h = Fake::default();
    go(&mut h, "bracket", json!({}));
    let occurrence = h.comps[0].placed[0].0;
    h.put(occurrence, Place::shift([7.0, 8.0, 20.0]).matrix());
    h.forget_calls();
    // Lifted higher, its chamfer as it was: moved once, where the user's placement puts it, and
    // never back to its origin.
    go(&mut h, "bracket", json!({"lift": 30, "op": "1"}));
    assert_eq!(h.args("occurrence.move"), [&json!({"occurrence": occurrence, "to_matrix": Place::shift([7.0, 8.0, 30.0]).matrix()})]);
    assert!(h.args("timeline.redefine").is_empty());
    // The same inputs again: nothing moves.
    h.forget_calls();
    go(&mut h, "bracket", json!({"lift": 30, "op": "1"}));
    assert!(h.args("occurrence.move").is_empty());
}

#[test]
fn a_rigid_group_and_a_spline_are_recorded_and_changed_again_where_the_parts_were_moved() {
    let mut h = Fake::default();
    go(&mut h, "kit", json!({}));
    let (shaft, collar) = (h.comps[0].placed[0].0, h.comps[1].placed[0].0);
    let steps = h.storage["records"]["1"]["steps"].as_array().unwrap().clone();
    // The revolute, then the rigid group's joint, by the name SolidCraft gives it; the spline is a
    // feature of the shaft.
    let joints: Vec<&Value> = steps.iter().filter(|s| s.get("joint").is_some()).collect();
    assert_eq!(joints.len(), 2);
    assert_eq!(joints[1]["name"], json!(format!("Rigid Group {shaft}:{collar}")));
    assert!(steps.iter().any(|s| s["command"] == json!("shaft_spline.insert")));
    // The user moves the set 50 along X.
    for o in [shaft, collar] {
        let now = at(&h, o).then(&Place::shift([50.0, 0.0, 0.0]));
        h.put(o, now.matrix());
    }
    let old: Vec<u64> = h.joints.iter().map(|j| j.id).collect();
    h.forget_calls();
    let out = go(&mut h, "kit", json!({"teeth": 14, "op": "1"}));
    assert_eq!(out["edited"], json!("in place"));
    // Both joints go, one call each, and are made again: the collar held by a group again.
    assert_eq!(h.args("joint.delete"), [&json!({"joint": old[0]}), &json!({"joint": old[1]})]);
    assert_eq!(h.args("joint.rigid_group"), [&json!({"occurrences": [shaft, collar]})]);
    assert_eq!(h.joints.len(), 2);
    assert!(h.joints.iter().all(|j| !old.contains(&j.id)));
    // The spline is redefined with the shaft back at its origin; the collar, whose features stay
    // as they were, does not move.
    let spline = h.args("timeline.redefine").into_iter().find(|r| r["command"] == json!("shaft_spline.insert")).unwrap().clone();
    assert_eq!(spline["params"]["teeth"], json!(14));
    let moves = h.args("occurrence.move");
    assert_eq!(moves[0], &json!({"occurrence": shaft, "to_matrix": Place::HOME.matrix()}));
    assert!(moves.iter().all(|m| m["occurrence"] == json!(shaft)), "{moves:?}");
    let names = h.names();
    let first = |c: &str| names.iter().position(|n| *n == c).unwrap();
    assert!(first("occurrence.move") < first("timeline.redefine"));
    near(at(&h, shaft).at, [50.0, 0.0, 0.0]);
    near(at(&h, collar).at, [50.0, 0.0, 20.0]);
}

#[test]
fn a_feature_on_a_sketch_whose_curves_changed_is_redefined_to_find_its_profile_again() {
    let extrudes = |h: &Fake| h.args("timeline.redefine").into_iter().filter(|r| r["command"] == json!("solid.extrude")).count();
    let mut h = Fake::default();
    EDIT.execute(&mut h, "kit", &json!({"sides": 6})).unwrap();
    // Eight sides for six: other curves, and the extrude on them is redefined, its own inputs as
    // they were.
    h.forget_calls();
    EDIT.execute(&mut h, "kit", &json!({"sides": 8, "op": "1"})).unwrap();
    assert_eq!(h.args("sketch.replace").len(), 1);
    assert_eq!(extrudes(&h), 1);
    // A longer collar: the shaft's sketch and extrude are left alone, the collar's extrude
    // redefined for its own new length.
    h.forget_calls();
    EDIT.execute(&mut h, "kit", &json!({"collar": 10, "op": "1"})).unwrap();
    assert!(h.args("sketch.replace").is_empty());
    assert_eq!(extrudes(&h), 1);
    // A sketch drawn at another size with the same curves leaves the feature on it its profile.
    assert_eq!(sketch_changes(Some("a/p/s"), "b/p/s"), (true, false, false));
    assert_eq!(sketch_changes(Some("a/p/s"), "b/q/t"), (true, true, true));
    assert_eq!(sketch_changes(Some("a/p"), "b/p/s"), (true, false, true), "a record from before the curves were fingerprinted");
    assert_eq!(sketch_changes(Some("a/p/s"), "a/p/s"), (false, false, false));
    assert!(on_sketches(&json!({"sections": [{"sketch": 7}, {"point": [0, 0, 1]}]}), &[7]) && !on_sketches(&json!({"sketch": 8}), &[7]));
}

#[test]
fn a_plugin_may_have_its_joints_deleted_in_one_call() {
    let mut h = crate::fake::Fake::<ToysAtOnce>::default();
    AT_ONCE_EDIT.execute(&mut h, "kit", &json!({})).unwrap();
    let old: Vec<u64> = h.joints.iter().map(|j| j.id).collect();
    h.forget_calls();
    AT_ONCE_EDIT.execute(&mut h, "kit", &json!({"collar": 10, "op": "1"})).unwrap();
    assert_eq!(h.args("selection.delete"), [&json!({"joints": old})]);
    assert!(h.args("joint.delete").is_empty());
    assert_eq!(h.joints.len(), 2);
    // Its manifest lists the command; another plugin's does not.
    assert!(AT_ONCE_EDIT.commands(&TOY_COMMANDS).contains(&AT_ONCE) && !EDIT.commands(&TOY_COMMANDS).contains(&AT_ONCE));
}

#[test]
fn names_the_user_gave_are_kept_and_the_part_is_found_by_them() {
    let mut h = Fake::default();
    go(&mut h, "plate", json!({"holes": 1}));
    // The user renames the component, the body and the cut.
    h.run("component.rename", json!({"component": 1, "name": "Base plate"})).unwrap();
    h.run("body.rename", json!({"body": "Plate 40", "name": "Base"})).unwrap();
    h.timeline.iter_mut().find(|f| f.name == "Plate 40 hole 0").unwrap().name = "Drain".into();
    // Edit finds it by its new name.
    let out = go(&mut h, "edit", json!({"part": [{"type": "body", "name": "Base"}]}));
    assert_eq!(out["record"], json!("1"));
    h.forget_calls();
    let out = go(&mut h, "plate", json!({"width": 50, "op": "1"}));
    assert_eq!(out["edited"], json!("in place"));
    // The names the user gave stay; the others follow the new inputs.
    assert_eq!(h.comps[0].name, "Base plate");
    assert_eq!(h.bodies()[0].0, "Base");
    assert_eq!(h.features(), ["Plate 50 profile", "Plate 50", "Plate 50 hole 0 profile", "Drain"]);
    assert_eq!(out["body"], json!("Base"), "the reply names the body as it is");
    assert_eq!(out["components"], json!(["Base plate"]), "and the component");
    // The record keeps the names the plugin gave, so the next edit keeps the user's again.
    let steps = h.storage["records"]["1"]["steps"].clone();
    assert_eq!((steps[0]["name"].clone(), steps[2]["body"].clone(), steps[4]["name"].clone()), (json!("Plate 40"), json!("Plate 40"), json!("Plate 40 hole 0")));
    go(&mut h, "plate", json!({"width": 60, "op": "1"}));
    assert_eq!((h.comps[0].name.as_str(), h.features()[1]), ("Base plate", "Plate 60"));
}

#[test]
fn several_placements_of_one_part_are_kept_or_the_part_made_anew() {
    let mut h = Fake::default();
    go(&mut h, "plate", json!({"copies": 2}));
    let placed: Vec<u64> = h.comps[0].placed.iter().map(|(o, _)| *o).collect();
    assert_eq!(placed.len(), 3);
    h.forget_calls();
    // Another width: the placements are moved, not made.
    let out = go(&mut h, "plate", json!({"width": 50, "copies": 2, "op": "1"}));
    assert_eq!(out["edited"], json!("in place"));
    assert!(h.args("occurrence.copy").is_empty() && h.args("component.create").is_empty());
    assert_eq!(h.comps[0].placed.iter().map(|(o, _)| *o).collect::<Vec<_>>(), placed);
    near(at(&h, placed[2]).at, [0.0, 60.0, 0.0]);
    // A second placement's body is the part's too.
    let out = go(&mut h, "edit", json!({"part": [{"type": "body", "name": "Plate 50 (Plate 50:2)"}]}));
    assert_eq!(out["record"], json!("1"));
    // Another number of placements: one cannot go alone, so the part is made anew.
    h.forget_calls();
    let out = go(&mut h, "plate", json!({"copies": 1, "op": "1"}));
    assert_eq!(out["edited"], json!("rebuilt"));
    assert_eq!(h.args("component.delete"), [&json!({"component": 1})]);
    assert_eq!((h.comps.len(), h.comps[0].placed.len()), (1, 2));
}

#[test]
fn placements_copied_shifted_from_the_first_are_recorded_and_kept_where_they_go() {
    let mut h = Fake::default();
    go(&mut h, "plate", json!({"row": 2}));
    let placed: Vec<u64> = h.comps[0].placed.iter().map(|(o, _)| *o).collect();
    assert_eq!(placed.len(), 3);
    // Recorded as the part's placements, where the run put them.
    let steps = h.storage["records"]["1"]["steps"].as_array().unwrap().clone();
    let copies: Vec<&Value> = steps.iter().filter(|s| s.get("copy").is_some()).collect();
    assert_eq!(copies.iter().map(|c| (c["copy"].clone(), c["of"].clone(), c["at"][7].clone())).collect::<Vec<_>>(), [(json!(placed[1]), json!(1), json!(-30.0)), (json!(placed[2]), json!(1), json!(-60.0))]);
    // Another width: the same placements, none made, none moved.
    h.forget_calls();
    assert_eq!(go(&mut h, "plate", json!({"width": 50, "op": "1"}))["edited"], json!("in place"));
    assert!(h.args("occurrence.copy").is_empty() && h.args("occurrence.move").is_empty());
    assert_eq!(h.comps[0].placed.iter().map(|(o, _)| *o).collect::<Vec<_>>(), placed);
    near(at(&h, placed[2]).at, [0.0, -60.0, 0.0]);
    // The user moves the row 100 up: an edit keeps each where the user put it.
    let up = Place::shift([0.0, 0.0, 100.0]);
    for (k, o) in placed.iter().enumerate() {
        h.put(*o, Place::shift([0.0, -30.0 * k as f64, 0.0]).then(&up).matrix());
    }
    h.forget_calls();
    go(&mut h, "plate", json!({"width": 60, "op": "1"}));
    assert!(h.args("occurrence.move").is_empty());
    near(at(&h, placed[2]).at, [0.0, -60.0, 100.0]);
    // One more in the row: the part is made anew, each placement where the user's puts it.
    go(&mut h, "plate", json!({"row": 3, "op": "1"}));
    let now: Vec<u64> = h.comps[0].placed.iter().map(|(o, _)| *o).collect();
    assert_eq!(now.len(), 4);
    for (k, o) in now.iter().enumerate() {
        near(at(&h, *o).at, [0.0, -30.0 * k as f64, 100.0]);
    }
    // And edited again in place.
    h.forget_calls();
    assert_eq!(go(&mut h, "plate", json!({"width": 40, "op": "1"}))["edited"], json!("in place"));
    assert!(h.args("occurrence.copy").is_empty() && h.args("occurrence.move").is_empty());
}

#[test]
fn a_part_made_anew_while_the_user_works_in_it_is_active_again() {
    let mut h = Fake::default();
    go(&mut h, "plate", json!({"mate": true, "joints": false}));
    // The user works in the plate's own component, and the edit makes it anew: the component
    // active goes with it, and the one made in its place is active after the edit.
    h.run("component.activate", json!({"component": 1})).unwrap();
    go(&mut h, "plate", json!({"copies": 1, "op": "1"}));
    let plate = h.comps.iter().find(|c| c.name == "Plate 40").unwrap().id;
    assert_ne!(plate, 1);
    assert_eq!(h.active, plate);
    // That part made anew again, while active: the edit made it, and edits it the same.
    go(&mut h, "plate", json!({"copies": 2, "op": "1"}));
    let again = h.comps.iter().find(|c| c.name == "Plate 40").unwrap().id;
    assert!(again != plate && h.active == again);
    // Working in the mate, which the next edit no longer makes: the design is active after it.
    let mate = h.comps.iter().find(|c| c.name == "Plate 40 mate").unwrap().id;
    h.run("component.activate", json!({"component": mate})).unwrap();
    go(&mut h, "plate", json!({"mate": false, "op": "1"}));
    assert!(h.comps.iter().all(|c| c.id != mate) && h.active == 0);
    // A part kept, active, stays active.
    h.run("component.activate", json!({"component": again})).unwrap();
    assert_eq!(go(&mut h, "plate", json!({"width": 50, "copies": 2, "op": "1"}))["edited"], json!("in place"));
    assert_eq!(h.active, again);
}

#[test]
fn a_record_survives_the_design_being_saved_and_opened_again() {
    let mut h = Fake::default();
    go(&mut h, "plate", json!({"mate": true}));
    h.joints[0].value = 45.0;
    // Saved and opened again: what a design file keeps, the plugin's data as its saved bytes.
    let saved = serde_json::to_vec(&h.storage).unwrap();
    let mut opened = Fake { timeline: h.timeline.clone(), comps: h.comps.clone(), joints: h.joints.clone(), links: h.links.clone(), next: h.next, storage: serde_json::from_slice(&saved).unwrap(), ..Fake::default() };
    let out = go(&mut opened, "edit", json!({"part": [{"type": "body", "name": "Plate 40 mate"}]}));
    assert_eq!(out["record"], json!("1"));
    let out = go(&mut opened, "plate", json!({"mate": true, "width": 45, "op": "1"}));
    assert_eq!((out["edited"].clone(), opened.joints.len()), (json!("in place"), 2));
    assert_eq!(opened.joints[0].value, 45.0);
}

#[test]
fn records_are_read_in_pieces_however_large_the_data_has_grown() {
    let mut h = Fake::default();
    go(&mut h, "plate", json!({}));
    // Some 2.5 MiB of other parts' records: more than one command may hand over.
    let filler = json!({"entry": "plate", "v": 2, "params": {"note": "x".repeat(1000)}, "steps": [{"part": 900_000, "occurrence": 900_001}]});
    for k in 2..2500 {
        h.storage["records"][k.to_string()] = filler.clone();
    }
    let size = serde_json::to_vec(&h.storage).unwrap().len();
    assert!(size > 2 * crate::fake::MOST_JSON, "{size} bytes");
    // A new part gets the next key, Edit finds the first, and the first changes in place. The fake
    // fails a test whose command hands over more than 1 MiB, as SolidCraft fails the run.
    h.forget_calls();
    assert_eq!(go(&mut h, "plate", json!({"width": 30}))["record"], json!("2500"));
    let pieces = h.args("storage.get-document");
    assert_eq!(pieces.len(), 3);
    assert_eq!((pieces[1]["offset"].clone(), pieces[1]["len"].clone()), (json!(1 << 20), json!(1 << 20)));
    assert_eq!(go(&mut h, "edit", json!({"part": [{"type": "body", "name": "Plate 40"}]}))["record"], json!("1"));
    assert_eq!(go(&mut h, "plate", json!({"width": 50, "op": "1"}))["edited"], json!("in place"));
    assert!(h.args("storage.get").is_empty());
    // Each run writes only its own record.
    assert!(h.args("storage.patch").iter().all(|p| p["patch"]["records"].as_object().unwrap().len() == 1));
}

#[test]
fn a_replaced_record_loses_the_inputs_it_no_longer_has() {
    let mut h = Fake::default();
    go(&mut h, "plate", json!({"holes": 2, "copies": 1}));
    // The form sends what shows: the copies left at their default.
    h.storage["records"]["1"]["params"]["stale"] = json!(true);
    go(&mut h, "plate", json!({"holes": 1, "op": "1"}));
    let patch = &h.args("storage.patch").last().unwrap()["patch"]["records"]["1"];
    assert_eq!(patch["params"], json!({"holes": 1, "stale": null}));
    assert_eq!(h.storage["records"]["1"]["params"], json!({"holes": 1, "copies": 1}));
}

#[test]
fn holes_cut_into_a_body_of_the_users_change_in_place() {
    let mut h = Fake::default();
    let (box_component, box_occurrence) = h.add_component("Box", Some(Place::shift([0.0, 0.0, 40.0]).matrix()));
    h.add_block("Block", box_component, [0.0, 0.0, 40.0], [60.0, 20.0, 50.0]);
    let pick = json!({"type": "face", "body": "Block", "index": 0, "point": [10.0, 10.0, 50.0]});
    go(&mut h, "drill", json!({"faces": [pick], "count": 4}));
    let record = h.storage["records"]["1"].clone();
    assert_eq!(record["steps"].as_array().unwrap().iter().map(|s| s["command"].clone()).collect::<Vec<_>>(), [json!("solid.hole"), json!("solid.pattern.circular")]);
    assert_eq!(record["picked"], json!([["Block", h.timeline[0].id]]));
    let hole = record["steps"][0]["feature"].as_u64().unwrap();
    // Edit: a picked face the hole made names the drill's record, though the body is the user's.
    h.meshes.push(crate::fake::MeshBody { name: "Block".into(), feature: h.timeline[0].id, positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], triangles: vec![[0, 1, 2]], faces: vec![json!({"name": format!("F{hole}:wall")})] });
    let out = go(&mut h, "edit", json!({"part": [{"type": "face", "body": "Block", "index": 0, "point": [10.0, 10.5, 45.0]}]}));
    h.meshes.clear();
    assert_eq!((out["entry"].clone(), out["record"].clone()), (json!("drill"), json!("1")));
    // The form opens without the picks: the edit keeps the holes where they are.
    assert_eq!(h.forms[0].1, json!({"count": 4, "op": "1"}));
    h.add_later("Cover");
    h.forget_calls();
    let out = go(&mut h, "drill", json!({"diameter": 5, "count": 4, "op": "1"}));
    assert_eq!(out["edited"], json!("in place"));
    // The marker went back before the holes before the plan read the body: the run's reads are
    // the plan's.
    let names = h.names();
    let first = |c: &str| names.iter().position(|n| *n == c).unwrap();
    assert!(first("timeline.roll_to") < first("inspect.measure"));
    assert_eq!(h.args("inspect.measure").len(), 1);
    // The hole and its pattern, redefined: the pattern names the hole as it is called until the end.
    let redefine = h.args("timeline.redefine");
    assert_eq!((redefine[0]["params"]["diameter"].clone(), redefine[0]["params"]["targets"].clone()), (json!(5.0), json!(["Block"])));
    assert_eq!(redefine[1]["params"]["features"], json!(["Hole 3"]));
    assert_eq!(h.features(), ["Block", "Hole 5", "Hole 5 round", "Cover"]);
    // In the box's component, through its placement, and the design active again.
    assert!(h.args("component.activate").contains(&&json!({"component": box_component, "occurrence": box_occurrence})));
    assert_eq!(h.active, 0);
    // Renamed since, the body is picked by its new name.
    h.run("body.rename", json!({"body": "Block", "name": "Lid"})).unwrap();
    h.forget_calls();
    go(&mut h, "drill", json!({"diameter": 6, "count": 4, "op": "1"}));
    assert_eq!(h.args("timeline.redefine")[0]["params"]["targets"], json!(["Lid"]));
    assert_eq!(h.args("inspect.measure")[0]["bodies"], json!(["Lid"]));
    // More holes round: other steps, made again where the old ones were in the timeline.
    go(&mut h, "drill", json!({"diameter": 6, "count": 1, "op": "1"}));
    assert_eq!(h.features(), ["Block", "Hole 6", "Cover"], "the box's feature keeps its name; its body is the Lid");
}

#[test]
fn the_bodies_an_edit_picks_are_recorded_by_the_names_they_have_then() {
    let mut h = Fake::default();
    let block = h.add_block("Block", 0, [0.0, 0.0, 0.0], [60.0, 20.0, 10.0]);
    let plank = h.add_block("Plank", 0, [0.0, 50.0, 0.0], [60.0, 70.0, 10.0]);
    let on = |body: &str, y: f64| json!([{"type": "face", "body": body, "index": 0, "point": [10.0, y, 10.0]}]);
    go(&mut h, "drill", json!({"faces": on("Block", 10.0)}));
    // Renamed, the block is found by the feature that made it, and recorded by its name now.
    h.run("body.rename", json!({"body": "Block", "name": "Lid"})).unwrap();
    go(&mut h, "drill", json!({"diameter": 4, "op": "1"}));
    assert_eq!(h.storage["records"]["1"]["picked"], json!([["Lid", block]]));
    // Renamed again, found again.
    h.run("body.rename", json!({"body": "Lid", "name": "Tray"})).unwrap();
    h.forget_calls();
    go(&mut h, "drill", json!({"diameter": 5, "op": "1"}));
    assert_eq!(h.args("inspect.measure")[0]["bodies"], json!(["Tray"]));
    // The holes picked on another body: that one is recorded, and found once it is renamed.
    go(&mut h, "drill", json!({"faces": on("Plank", 60.0), "op": "1"}));
    assert_eq!(h.storage["records"]["1"]["picked"], json!([["Plank", plank]]));
    h.run("body.rename", json!({"body": "Plank", "name": "Board"})).unwrap();
    h.forget_calls();
    go(&mut h, "drill", json!({"diameter": 6, "op": "1"}));
    assert_eq!(h.args("inspect.measure")[0]["bodies"], json!(["Board"]));
}

#[test]
fn a_run_that_changed_the_users_bodies_is_remade_from_them_as_they_were() {
    let mut h = Fake::default();
    let block = h.add_block("Block", 0, [0.0, 0.0, 0.0], [100.0, 20.0, 10.0]);
    h.run("body.print_face", json!({"body": "Block", "point": [50.0, 10.0, 0.0]})).unwrap();
    go(&mut h, "cut", json!({"body": [{"type": "body", "name": "Block"}]}));
    let later = h.add_later("Cover");
    let record = h.storage["records"]["1"].clone();
    let undo = &record["undo"];
    assert_eq!(undo["renamed"], json!([["Block", "Block A"]]));
    assert_eq!(undo["faces"], json!([["Block", format!("F{block}:-z")]]));
    assert_eq!(undo["components"].as_array().unwrap().len(), 2);
    let pieces: Vec<u64> = undo["components"].as_array().unwrap().iter().map(|c| c.as_u64().unwrap()).collect();
    assert_eq!(h.features(), ["Block", "Block cut", "BodyTransfer1", "BodyTransfer2", "Cover"]);
    // Edit: a piece is found by the component it is in, though its body is the user's.
    let out = go(&mut h, "edit", json!({"part": [{"type": "body", "name": "Block A"}]}));
    assert_eq!(out["record"], json!("1"));
    assert_eq!(h.forms[0].1, json!({"op": "1"}), "the pick is left out");
    // Edited: the cut and the pieces go, the box is whole again under its own name with its own
    // print face, and it is cut again where it was in the timeline.
    h.forget_calls();
    let out = go(&mut h, "cut", json!({"at": 0.25, "op": "1"}));
    assert_eq!((out["edited"].clone(), out["record"].clone()), (json!("rebuilt"), json!("1")));
    let names = h.names();
    let first = |c: &str| names.iter().position(|n| *n == c).unwrap();
    assert!(first("timeline.delete") < first("component.delete") && first("component.delete") < first("solid.split_body"));
    assert!(pieces.iter().all(|p| h.args("component.delete").contains(&&json!({"component": p}))));
    assert_eq!(h.args("body.rename")[0], &json!({"body": "Block A", "name": "Block"}));
    let split = h.args("solid.split_body")[0];
    assert_eq!((split["body"].clone(), split["plane"]["origin"][0].clone()), (json!("Block"), json!(25.0)));
    assert!(h.args("body.print_face")[0]["point"].is_array(), "the box's own print face again first");
    // The new cut is before the cover, where the old one was; the marker is back at the end.
    let order: Vec<&str> = h.features();
    assert!(order.iter().position(|f| *f == "Block cut") < order.iter().position(|f| *f == "Cover"), "{order:?}");
    assert_eq!(h.marker, None);
    assert!(h.timeline.iter().any(|f| f.id == later));
    assert_eq!(h.comps.len(), 2);
    // Its pieces are a quarter and three quarters of it.
    let m = h.run("inspect.measure", json!({"bodies": ["Block A", "Block B"]})).unwrap();
    assert_eq!((m["bodies"][0]["bbox"]["min"][0].clone(), m["bodies"][1]["bbox"]["max"][0].clone()), (json!(25.0), json!(25.0)));
}

#[test]
fn an_op_that_names_no_part_is_refused_and_newer_data_is_left_alone() {
    let mut h = Fake::default();
    go(&mut h, "plate", json!({}));
    assert_eq!(refused(&mut h, "plate", json!({"op": "7"})), OP);
    assert_eq!(refused(&mut h, "bracket", json!({"op": "1"})), OP);
    // A refused input changes nothing: the edit only read the data, and a new part not even that.
    h.forget_calls();
    assert_eq!(refused(&mut h, "plate", json!({"width": 0, "op": "1"})), "width");
    assert_eq!(h.names(), ["storage.get-document"]);
    h.forget_calls();
    assert_eq!(refused(&mut h, "plate", json!({"width": 0})), "width");
    assert!(h.calls.is_empty());
    // Data a newer version wrote: parts are made, nothing is recorded, and none is edited.
    let mut h = Fake { read_only: true, storage: json!({"data_format": 9, "records": {"1": {"entry": "plate", "params": {}, "steps": [], "v": 9}}}), ..Fake::default() };
    assert!(go(&mut h, "plate", json!({})).get("record").is_none());
    assert_eq!(refused(&mut h, "plate", json!({"op": "1"})), OP);
}

#[test]
fn a_scripts_edit_keeps_an_input_whose_controller_it_leaves_to_the_record() {
    let mut h = Fake::default();
    go(&mut h, "plate", json!({"edge": "round", "radius": 3}));
    // A script gives the radius alone: SolidCraft, reading the manifest's conditions, hands it to
    // the edit, which finds the edge round in the record.
    let script = json!({"radius": 5, "op": "1"});
    let passed = crate::fake::passed(&EDIT.manifest(&TOY_COMMANDS, false), "plate", &script);
    assert_eq!(passed, script);
    let out = go(&mut h, "plate", passed);
    assert_eq!((out["edited"].clone(), out["radius"].clone()), (json!("in place"), json!(5.0)));
    // Written as declared, the condition loses it: the edge is missing from the call.
    let declared = manifest::manifest(&META, &forms(), &TOY_COMMANDS, false);
    assert_eq!(crate::fake::passed(&declared, "plate", &script), json!({"op": "1"}));
    // The form is drawn as declared: the radius shows for a round edge only.
    let written = |values: Value| crate::fake::passed(&EDIT.manifest(&TOY_COMMANDS, false), "plate", &values);
    assert_eq!(written(json!({"edge": "square", "radius": 4})), json!({"edge": "square"}));
    assert_eq!(written(json!({"edge": "round", "radius": 4})), json!({"edge": "round", "radius": 4}));
}

#[test]
fn an_input_the_recorded_inputs_leave_unread_is_refused() {
    let mut h = Fake::default();
    go(&mut h, "plate", json!({"width": 50}));
    h.forget_calls();
    // A square plate's corner radius would go unread: refused before anything is asked of the
    // design, with what to give with it.
    match EDIT.execute(&mut h, "plate", &json!({"radius": 5, "op": "1"})) {
        Err(Failure::Input("radius", why)) => assert_eq!(why, "does not apply to this part as it was made: it applies when edge is round, and its edge is square. Give edge with it"),
        other => panic!("{other:?}"),
    }
    assert_eq!(h.names(), ["storage.get-document"]);
    // Given with the edge it applies; an edge the call makes square itself leaves it unread, as a
    // new run would.
    assert_eq!(go(&mut h, "plate", json!({"edge": "round", "radius": 5, "op": "1"}))["radius"], json!(5.0));
    assert!(go(&mut h, "plate", json!({"edge": "square", "radius": 4, "op": "1"})).get("radius").is_none());
    // The form Edit opens gives every field that shows: nothing in it is refused.
    h.forms.clear();
    go(&mut h, "edit", json!({"part": [{"type": "body", "name": "Plate 50"}]}));
    let form = h.forms[0].1.clone();
    assert_eq!(form["radius"], json!(4), "kept from before the edge was made square");
    assert_eq!(go(&mut h, "plate", form)["edited"], json!("in place"));
    // A new run reads what shows and leaves the rest, as before.
    assert!(go(&mut h, "plate", json!({"radius": 5})).get("radius").is_none());
}

/// The toy plugin's records of an older format: a plate made before format 3 was 30 wide unless
/// its record said otherwise.
fn older(entry: &str, format: u64, map: &mut Map<String, Value>, _: &Entry) -> Option<String> {
    (entry == "plate" && format < 3 && !map.contains_key("width")).then(|| {
        map.insert("width".into(), json!(30));
        "made 30 wide".to_string()
    })
}

#[test]
fn an_older_records_inputs_are_spelled_out_and_an_edit_that_keeps_them_says_so() {
    let old = Edit::new(&META, &["plate", "bracket", "drill", "cut"], forms, run).older(older);
    let mut h = Fake::default();
    old.execute(&mut h, "plate", &json!({})).unwrap();
    h.storage["records"]["1"]["v"] = json!(2);
    // The form opens with them, and Edit says what they are.
    let opened = old.execute(&mut h, "edit", &json!({"part": [{"type": "body", "name": "Plate 40"}]})).unwrap();
    assert_eq!((h.forms[0].1.clone(), opened["warnings"].clone()), (json!({"width": 30, "op": "1"}), json!(["made 30 wide"])));
    // An edit that keeps them says so too, and records them in this format.
    let out = old.execute(&mut h, "plate", &json!({"thickness": 6, "op": "1"})).unwrap();
    assert_eq!((out["body"].clone(), out["edited"].clone(), out["warnings"].clone()), (json!("Plate 30"), json!("in place"), json!(["made 30 wide"])));
    let record = &h.storage["records"]["1"];
    assert_eq!((record["v"].clone(), record["params"].clone()), (json!(FORMAT), json!({"width": 30, "thickness": 6})));
    // Read again, the record has nothing older to say.
    assert!(old.execute(&mut h, "plate", &json!({"thickness": 7, "op": "1"})).unwrap().get("warnings").is_none());
    // An input given over what was spelled out has the last word, and nothing is said.
    h.storage["records"]["1"]["v"] = json!(2);
    h.storage["records"]["1"]["params"] = json!({});
    let out = old.execute(&mut h, "plate", &json!({"width": 45, "op": "1"})).unwrap();
    assert_eq!((out["body"].clone(), out.get("warnings")), (json!("Plate 45"), None));
}

#[test]
fn an_edits_hook_defaults_every_field_to_its_recorded_value() {
    // A plugin's own hook: a hint on the width, and a default the record overrides.
    fn own(_: &mut dyn Host, _: &str, _: &Value) -> Result<Value, Failure> {
        Ok(json!({"width": {"hint": "as wide as it is", "default": 40}, "thickness": {"default": 7}}))
    }
    let mut h = Fake::default();
    go(&mut h, "plate", json!({"width": 55, "holes": 2}));
    let patches = EDIT.hook(&mut h, "plate", &json!({"op": "1"}), own).unwrap();
    assert_eq!(patches["width"], json!({"hint": "as wide as it is", "default": 55}));
    assert_eq!((patches["holes"]["default"].clone(), patches["thickness"]["default"].clone()), (json!(2), json!(7)));
    // Without `op`, for another record's entry or for no record, the plugin's own.
    for values in [json!({}), json!({"op": "9"})] {
        assert_eq!(EDIT.hook(&mut h, "plate", &values, own).unwrap()["width"]["default"], json!(40));
    }
    assert_eq!(EDIT.hook(&mut h, "bracket", &json!({"op": "1"}), own).unwrap()["width"]["default"], json!(40));
}

#[test]
fn parts_go_in_order_unless_some_go_and_then_a_part_keeps_its_namesake() {
    let plan = |name: &str| Plan { name: Some(name.into()), ..Plan::default() };
    let old = |component: u64, name: &str| OldPart { component, name: Some(name.into()), ..OldPart::default() };
    let pieces = [old(1, "Hole ladder"), old(2, "Press ladder"), old(3, "Fan")];
    // As many parts: in order, whatever they are called (a gear and its mate swapping sizes).
    assert_eq!(matching(&[plan("Fan"), plan("Hole ladder"), plan("Press ladder")], &pieces, &[]), [Some(0), Some(1), Some(2)]);
    // One left out: the others keep their components, and the one left out goes.
    assert_eq!(matching(&[plan("Press ladder"), plan("Fan")], &pieces, &[]), [Some(1), Some(2)]);
    // Renamed since, a part is known by its name now; new names fall back to the order.
    let now = [(2, "My ladder".to_string())];
    assert_eq!(matching(&[plan("My ladder"), plan("Fan 2")], &pieces, &now), [Some(1), Some(0)]);
    // One more: in order, and the new part is made; a gear's new mate does not take the gear's
    // component for sharing its old name.
    assert_eq!(matching(&[plan("Hole ladder"), plan("Press ladder"), plan("Fan"), plan("Bridges")], &pieces, &[]), [Some(0), Some(1), Some(2), None]);
    assert_eq!(matching(&[plan("Spur gear z30 m2"), plan("Spur gear z20 m2")], &[old(1, "Spur gear z20 m2")], &[]), [Some(0), None]);
    // A part made new in the middle, two or more after it keeping their names: they keep their
    // old selves, and the new one is made (a differential's ring pins, once they differ from its
    // case pins). A part between two kept names takes the old one between theirs.
    let set = [old(1, "Case"), old(2, "Ring m1"), old(3, "Pin"), old(4, "Shaft"), old(5, "Cover")];
    let plans = [plan("Case"), plan("Ring m1.2"), plan("Pin"), plan("Ring pin"), plan("Shaft"), plan("Cover")];
    assert_eq!(matching(&plans, &set, &[]), [Some(0), Some(1), Some(2), None, Some(3), Some(4)]);
}

#[test]
fn renames_wait_for_each_other_and_leave_what_is_taken() {
    let item = |key: u64, now: &str, to: &str| (key, now.to_string(), to.to_string());
    let mut log = Vec::new();
    let done = settle(
        vec![item(1, "A", "B"), item(2, "B", "A"), item(3, "C", "Taken"), item(4, "D", "E"), item(5, "Same", "Same"), item(6, "case", "Case")],
        ["A", "B", "C", "D", "Same", "Taken", "case"].map(String::from).to_vec(),
        "Toys",
        &mut |key, from, to| {
            log.push(format!("{key}: {from} -> {to}"));
            true
        },
    );
    assert_eq!(log, ["4: D -> E", "6: case -> Case", "1: A -> Toys edit 1", "2: B -> A", "1: Toys edit 1 -> B"]);
    let done: Vec<(u64, &str, &str)> = done.iter().map(|(k, a, b)| (*k, a.as_str(), b.as_str())).collect();
    assert_eq!(done, [(4, "D", "E"), (6, "case", "Case"), (2, "B", "A"), (1, "A", "B")]);
    // A rename SolidCraft refuses leaves the name as it is.
    assert!(settle(vec![item(1, "A", "B")], vec!["A".to_string()], "Toys", &mut |_, _, _| false).is_empty());
}

/// Joints 1 and 2 close a loop, as SolidCraft solves one: driving either moves the other with
/// it. Joint 3 is on its own.
struct Loop {
    values: [f64; 3],
    drives: Vec<(u64, f64)>,
}

impl Host for Loop {
    fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
        match command {
            "joint.drive" => {
                let (id, value) = (args["joint"].as_u64().unwrap(), args["value"].as_f64().unwrap());
                self.drives.push((id, value));
                match id {
                    1 => self.values[..2].copy_from_slice(&[value, -0.5 * value]),
                    2 => self.values[..2].copy_from_slice(&[-2.0 * value, value]),
                    _ => self.values[2] = value,
                }
                Ok(json!({}))
            }
            "joint.list" => Ok(json!({"joints": (1..=3).map(|id| json!({"id": id, "values": [{"value": self.values[id as usize - 1]}]})).collect::<Vec<_>>()})),
            other => panic!("{other}"),
        }
    }
    fn progress(&mut self, _: f32, _: &str) {}
    fn cancelled(&mut self) -> bool {
        false
    }
    fn open_form(&mut self, _: &str, _: &Value) -> Result<(), Failure> {
        Ok(())
    }
}

#[test]
fn of_a_closed_loop_the_first_joint_turned_is_driven_and_the_rest_follow_it() {
    // Back to zero: joint 2 went back with joint 1; joint 3 is driven on its own.
    let mut h = Loop { values: [10.0, -5.0, 3.0], drives: Vec::new() };
    drive_one_by_one(&mut h, vec![(1, json!(0)), (2, json!(0)), (3, json!(0))], |v| v.abs() > 1e-9).unwrap();
    assert_eq!((h.drives.clone(), h.values), (vec![(1, 0.0), (3, 0.0)], [0.0, 0.0, 0.0]));
    // Turned again: joint 2's old value would put joint 1 elsewhere, so it follows joint 1.
    h.drives.clear();
    drive_one_by_one(&mut h, vec![(1, json!(10.0)), (2, json!(-6.0)), (3, json!(3.0))], |v| v.abs() <= 1e-9).unwrap();
    assert_eq!((h.drives.clone(), h.values), (vec![(1, 10.0), (3, 3.0)], [10.0, -5.0, 3.0]));
}

#[test]
fn records_read_back_as_written() {
    let steps = vec![
        Step::Part { component: 1, occurrence: 2, at: None, name: Some("Gear".into()) },
        Step::Sketch { id: 3, name: None, sum: Some("0123456789abcdef/01234567".into()) },
        Step::Feature { id: 4, command: "solid.extrude".into(), body: Some("Gear".into()), name: Some("Gear".into()), sum: Some("fedcba9876543210".into()) },
        Step::Feature { id: 5, command: "solid.extrude".into(), body: None, name: None, sum: None },
        Step::Part { component: 6, occurrence: 7, at: Some(Place::shift([50.0, 0.0, 0.0]).matrix()), name: None },
        Step::Copy { of: 6, occurrence: 8, at: Some(Place::about_z(1.0).matrix()) },
        Step::Joint { id: 9, name: Some("Gear axis".into()) },
    ];
    let undo = Undo { components: vec![10], features: vec![11], copies: vec!["Copy".into()], renamed: vec![("A".into(), "B".into())], hidden: vec!["H".into()], faces: vec![("A".into(), "F1:-z".into())] };
    let record = Record { entry: "spur".into(), params: json!({"teeth": 20}), steps: steps.clone(), home: 12, format: FORMAT, picked: vec![("Plate".into(), 3)], undo: Some(undo.clone()) };
    let back = Record::from_json(&record.to_json()).unwrap();
    assert_eq!((back.steps, back.home, back.format, back.entry.as_str(), back.picked, back.undo), (steps, 12, FORMAT, "spur", vec![("Plate".to_string(), 3)], Some(undo)));
    // OmiGears 0.50.3's records, of format 2 and without names; and 0.50.2's, without a format or a
    // home.
    let older = Record::from_json(&json!({"v": 2, "entry": "spur", "params": {}, "steps": [{"part": 1, "occurrence": 2}, {"joint": 9}]})).unwrap();
    assert_eq!(older.steps, [Step::Part { component: 1, occurrence: 2, at: None, name: None }, Step::Joint { id: 9, name: None }]);
    let old = Record::from_json(&json!({"entry": "spur", "params": {}, "steps": [{"sketch": 1}, {"feature": 2, "command": "solid.extrude"}]})).unwrap();
    assert_eq!((old.format, old.home, old.steps.len(), old.undo.is_none()), (1, 0, 2, true));
    // A merge patch from one record to another.
    assert_eq!(diff(&json!({"a": 1, "b": {"c": 2, "d": 3}, "e": [1]}), &json!({"a": 1, "b": {"c": 4}, "e": [2]})), json!({"b": {"c": 4, "d": null}, "e": [2]}));
    assert_eq!(face_feature("F12:blend(F3:side|F3:start)#2"), Some(12));
    assert_eq!(face_feature("print face"), None);
}
