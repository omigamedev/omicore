//! Edit gear, against the fake host's model design (`omicore::fake`): omicore's flow, as OmiGears'
//! gears take it.

use super::*;
use crate::model::Place;
use crate::tests::Fake;
use crate::{entries, Failure, Host, EDIT, EDITABLE};
use omicore::fake::Feat;
use std::f64::consts::FRAC_PI_2;

fn run(h: &mut Fake, entry: &str, params: Value) -> Value {
    EDIT.execute(h, entry, &params).unwrap_or_else(|e| panic!("{entry} {params}: {e:?}"))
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

/// A row-major 3 x 4 matrix, as the fake keeps a placement, as a placement.
fn place_of(m: &[f64]) -> Place {
    let column = |c: usize| [m[c], m[4 + c], m[8 + c]];
    Place { x: column(0), y: column(1), z: column(2), at: column(3) }
}

#[test]
fn every_gear_entry_is_editable_and_edit_gear_keeps_its_name() {
    assert_eq!(EDITABLE.to_vec(), entries::all().iter().map(|e| e.name).collect::<Vec<_>>());
    let edit = EDIT.entry();
    assert_eq!((edit.name, edit.title, edit.group, edit.icon, edit.read), ("edit", "Edit gear", "Gears", "icons/edit.svg", true));
    assert_eq!((edit.fields[0].key, edit.fields[0].title, edit.fields[0].link), ("gear", "Gear", Some("https://github.com/omigamedev/omigears#editing-a-gear")));
}

#[test]
fn a_gear_is_recorded_and_edit_gear_reopens_its_form() {
    let mut h = Fake::default();
    let out = run(&mut h, "spur", json!({"teeth": 24, "bore": 5}));
    assert_eq!(out["record"], json!("1"));
    let record = &h.storage["records"]["1"];
    assert_eq!((record["entry"].clone(), record["v"].clone()), (json!("spur"), json!(5)));
    assert_eq!(record["params"], json!({"teeth": 24, "bore": 5}));
    // Each step as the plugin made it, the sketch and the extrude with their fingerprints.
    let mut steps = record["steps"].clone();
    for step in steps.as_array_mut().unwrap().iter_mut().skip(1) {
        assert!(step.as_object_mut().unwrap().remove("sum").is_some_and(|s| s.is_string()), "{step}");
    }
    assert_eq!(
        steps,
        json!([
            {"part": 1, "occurrence": 2, "name": "Spur gear z24 m2"},
            {"sketch": 3, "name": "Spur gear z24 m2 profile"},
            {"feature": 4, "command": "solid.extrude", "body": "Spur gear z24 m2", "name": "Spur gear z24 m2"},
        ])
    );
    // A second gear gets the next key.
    assert_eq!(run(&mut h, "spur", json!({}))["record"], json!("2"));
    // Edit gear, on the first one's body or one of its faces.
    for pick in [json!({"type": "body", "name": "Spur gear z24 m2"}), json!({"type": "face", "body": "Spur gear z24 m2", "index": 3})] {
        h.forms.clear();
        let out = run(&mut h, "edit", json!({"gear": [pick]}));
        assert_eq!(out, json!({"gear": "Spur gear z24 m2", "entry": "spur", "record": "1"}));
        assert_eq!(h.forms, vec![("spur".to_string(), json!({"teeth": 24, "bore": 5, "op": "1"}))]);
    }
    // A body OmiGears did not make has nothing to edit, and Edit gear needs a pick.
    h.add_later("Bracket");
    assert_eq!(refused(&mut h, "edit", json!({"gear": [{"type": "body", "name": "Bracket"}]})), "gear");
    assert_eq!(refused(&mut h, "edit", json!({})), "gear");
}

#[test]
fn an_edit_changes_the_gear_in_place() {
    let mut h = Fake::default();
    run(&mut h, "spur", json!({"teeth": 20, "bore": 5, "fit": "exact"}));
    let later = h.add_later("Bracket");
    h.forget_calls();
    // A script gives only what changes: the rest is as recorded.
    let out = run(&mut h, "spur", json!({"teeth": 24, "op": "1"}));
    assert_eq!((out["edited"].clone(), out["record"].clone()), (json!("in place"), json!("1")));
    assert_eq!(out["body"], json!("Spur gear z24 m2"));
    assert_eq!(out["bore"]["size_mm"], json!(5.0));
    assert!(out.get("failing").is_none());
    // Nothing new: the component, the sketch and the extrude are the ones there were.
    assert!(h.args("component.create").is_empty() && h.args("component.activate").is_empty());
    assert_eq!(h.features(), ["Spur gear z24 m2 profile", "Spur gear z24 m2", "Bracket"]);
    assert_eq!(h.timeline.iter().map(|f| f.id).collect::<Vec<_>>(), [3, 4, later]);
    assert_eq!(h.comps[0].name, "Spur gear z24 m2");
    assert_eq!(h.bodies()[0], ("Spur gear z24 m2".to_string(), 4));
    // The sketch took a fresh one's contents, which then went, and stays on its plane. The
    // extrude, on other curves now (24 teeth for 20), is redefined with its inputs as they were,
    // so that SolidCraft finds its profile again, and renamed.
    let replace = h.args("sketch.replace")[0];
    assert_eq!((replace["sketch"].clone(), replace["keep_ids"].clone()), (json!(3), json!(true)));
    assert_eq!(h.args("timeline.delete")[0], &json!({"features": [replace["from"]]}));
    assert!(h.args("sketch.redefine").is_empty());
    let reshaped = h.args("timeline.redefine");
    assert_eq!(reshaped.len(), 1);
    assert_eq!((reshaped[0]["feature"].clone(), reshaped[0]["command"].clone()), (json!(4), json!("solid.extrude")));
    let splines = h.timeline[0].args["sketch"]["curves"].as_array().unwrap().iter().filter(|c| c["type"] == json!("spline")).count();
    assert_eq!(splines, 48, "two flanks for each of 24 teeth");
    // All of it with the history rolled back to before the gear, and forward again once; names
    // change when every body is back.
    let names = h.names();
    let at = |c: &str| names.iter().position(|n| *n == c).unwrap_or_else(|| panic!("no {c}"));
    assert_eq!(h.args("timeline.roll_to"), [&json!({"position": 0})]);
    assert!(at("timeline.roll_to") < at("timeline.add") && at("sketch.replace") < at("timeline.roll_to_end") && at("timeline.roll_to_end") < at("body.rename"));
    assert_eq!(h.marker, None);
    // The record has the new inputs laid over the old ones, and the same steps under their new
    // names: one write.
    let record = &h.storage["records"]["1"];
    assert_eq!(record["params"], json!({"teeth": 24, "bore": 5, "fit": "exact"}));
    let step = &record["steps"][2];
    assert_eq!((step["feature"].clone(), step["body"].clone(), step["name"].clone()), (json!(4), json!("Spur gear z24 m2"), json!("Spur gear z24 m2")));
    assert_eq!(h.args("storage.patch").len(), 1);
    // Thicker: the extrude takes its new inputs under the old name, and keeps its sketch.
    h.forget_calls();
    run(&mut h, "spur", json!({"thickness": 12, "op": "1"}));
    let redefine = h.args("timeline.redefine")[0];
    assert_eq!((redefine["feature"].clone(), redefine["command"].clone(), redefine["params"]["body_name"].clone()), (json!(4), json!("solid.extrude"), json!("Spur gear z24 m2")));
    assert_eq!(redefine["params"]["sketch"], json!(3));
    assert!(h.args("sketch.replace").is_empty());
}

#[test]
fn an_edit_keeps_the_gear_where_the_user_put_it() {
    let mut h = Fake::default();
    run(&mut h, "spur", json!({"mate_teeth": 30, "joints": false, "fit": "exact"}));
    // The mate (placement 6) was put 50 out. The user moves the pair: a quarter turn about Z,
    // then 100 up.
    let user = Place::about_z(FRAC_PI_2).then(&Place::shift([0.0, 0.0, 100.0]));
    let mate = place_of(&h.placement(6).unwrap());
    near(mate.at, [50.0, 0.0, 0.0]);
    h.put(2, user.matrix());
    h.put(6, mate.then(&user).matrix());
    h.forget_calls();
    run(&mut h, "spur", json!({"mate_teeth": 40, "op": "1"}));
    // The first gear stays; the mate goes to its new place in mesh, moved as the user moved the pair.
    let moves = h.args("occurrence.move");
    assert_eq!(moves.len(), 1);
    assert_eq!(moves[0]["occurrence"], json!(6));
    assert_eq!(h.placement(2), Some(user.matrix()));
    // 60 from the first gear's axis, along what the user's turn made of X.
    near(place_of(&h.placement(6).unwrap()).at, [0.0, 60.0, 100.0]);
    // The record keeps the run's own placement, so the next edit finds the user's again.
    let at = &h.storage["records"]["1"]["steps"][3]["at"];
    assert_eq!((at[3].clone(), at[7].clone(), at[11].clone()), (json!(60.0), json!(0.0), json!(0.0)));
    // Each gear is marked again where it ends, renamed: midway between its axis and its root
    // circle (17.5 and 37.5), on its bottom face, as the user's placement puts it (to the
    // micrometre the command is given in).
    let face = |body: &str| crate::tests::print_points(&h).into_iter().find(|(b, _)| b == body).unwrap_or_else(|| panic!("{body}: {:?}", h.print_faces)).1;
    let close = |a: [f64; 3], b: [f64; 3]| assert!((0..3).all(|i| (a[i] - b[i]).abs() < 1e-6), "{a:?} is not {b:?}");
    close(face("Spur gear z20 m2"), user.point([8.75, 0.0, 0.0]));
    close(face("Spur gear z40 m2"), place_of(&h.placement(6).unwrap()).point([18.75, 0.0, 0.0]));
    assert!(h.print_faces.iter().all(|(b, _, _)| b != "Spur gear z30 m2"), "the mate's mark went with its old name");
    // The plan's reads are the run's: the design is asked once.
    assert_eq!((h.args("plugin.preview").len(), h.args("parameters.list").len()), (1, 0), "machined: no profile");
    h.forget_calls();
    run(&mut h, "spur", json!({"mate_teeth": 30, "op": "1"}));
    near(place_of(&h.placement(6).unwrap()).at, [0.0, 50.0, 100.0]);
    // On another plane the gear is laid on it, where the user put it.
    run(&mut h, "spur", json!({"plane": "YZ", "op": "1"}));
    let first = place_of(&h.placement(2).unwrap());
    near(first.at, [0.0, 0.0, 100.0]);
    near(first.z, [0.0, 1.0, 0.0]);
}

#[test]
fn joints_are_made_again_and_turned_as_far_as_they_were() {
    let mut h = Fake::default();
    run(&mut h, "spur", json!({"mate_teeth": 30}));
    assert_eq!(h.joints.iter().map(|j| j.id).collect::<Vec<_>>(), [9, 10]);
    assert_eq!(h.storage["records"]["1"]["steps"].as_array().unwrap()[6..], [json!({"joint": 9, "name": "Spur gear z20 m2 axis"}), json!({"joint": 10, "name": "Spur gear z30 m2 axis"})]);
    // The user turned the gears: the first by 30 degrees, the second following.
    h.joints[0].value = 30.0;
    h.joints[1].value = -20.0;
    h.forget_calls();
    let out = run(&mut h, "spur", json!({"mate_teeth": 40, "op": "1"}));
    // The parts are read at rest and freed (the model refuses a move a joint holds), then joined
    // and turned again.
    let new: Vec<u64> = h.joints.iter().map(|j| j.id).collect();
    assert_eq!(new.len(), 2);
    assert!(!new.contains(&9) && !new.contains(&10));
    assert_eq!(h.args("joint.drive"), [&json!({"joint": 9, "value": 0}), &json!({"joint": new[0], "value": 30.0})]);
    // The old joints go in one call, as a gearbox's hundred must.
    assert_eq!((h.args("selection.delete"), h.args("joint.delete").len()), (vec![&json!({"joints": [9, 10]})], 0));
    assert_eq!(h.links, vec![(new[0], new[1])]);
    let gear = h.args("joint.gear")[0];
    assert_eq!((gear["ra"].clone(), gear["rb"].clone()), (json!(20.0), json!(40.0)));
    assert_eq!(out["joints"], json!(["Spur gear z20 m2 axis", "Spur gear z40 m2 axis"]));
    let names = h.names();
    let at = |c: &str| names.iter().position(|n| *n == c).unwrap();
    assert!(at("selection.delete") < at("occurrence.move") && at("occurrence.move") < at("joint.as_built"));
    let steps = h.storage["records"]["1"]["steps"].as_array().unwrap().clone();
    assert_eq!(steps[6..].iter().map(|s| s["joint"].clone()).collect::<Vec<_>>(), [json!(new[0]), json!(new[1])]);
}

#[test]
fn a_part_that_takes_other_steps_is_rebuilt_in_its_component() {
    let mut h = Fake::default();
    run(&mut h, "spur", json!({"bore": 6}));
    h.add_later("Bracket");
    h.forget_calls();
    // A hub adds a sketch and an extrude.
    let out = run(&mut h, "spur", json!({"hub": 5, "op": "1"}));
    assert_eq!(out["edited"], json!("rebuilt"));
    assert!(h.args("component.create").is_empty(), "the component is kept");
    assert_eq!(h.args("timeline.delete"), [&json!({"features": [3, 4]})]);
    assert_eq!(h.args("component.activate"), [&json!({"component": 1}), &json!({"component": "root"})]);
    assert_eq!(h.features(), ["Spur gear z20 m2 profile", "Spur gear z20 m2", "Spur gear z20 m2 hub profile", "Spur gear z20 m2 hub", "Bracket"]);
    assert!(h.timeline[..4].iter().all(|f| f.component == 1));
    assert_eq!((h.marker, h.active), (None, 0));
    let steps = h.storage["records"]["1"]["steps"].as_array().unwrap().clone();
    assert_eq!(steps.len(), 5);
    assert_eq!(steps[0], json!({"part": 1, "occurrence": 2, "name": "Spur gear z20 m2"}));
    assert!(steps[1..].iter().all(|s| s.get("sketch").or_else(|| s.get("feature")).and_then(Value::as_u64).is_some_and(|id| id > 5)), "{steps:?}");
}

#[test]
fn a_mate_left_out_is_deleted_and_one_asked_for_is_made() {
    let mut h = Fake::default();
    run(&mut h, "spur", json!({"mate_teeth": 30}));
    h.forget_calls();
    let out = run(&mut h, "spur", json!({"mate_teeth": 0, "op": "1"}));
    assert_eq!(h.args("component.delete"), [&json!({"component": 5})]);
    assert_eq!((h.comps.len(), h.joints.len(), h.timeline.len()), (1, 0, 2));
    assert_eq!(out["edited"], json!("rebuilt"));
    assert_eq!(out["components"], json!(["Spur gear z20 m2"]));
    // And back: a new component, in mesh and joined.
    h.forget_calls();
    let out = run(&mut h, "spur", json!({"mate_teeth": 30, "op": "1"}));
    assert_eq!(h.args("component.create").len(), 1);
    assert_eq!((h.comps.len(), h.joints.len(), h.timeline.len()), (2, 2, 4));
    assert_eq!(out["components"], json!(["Spur gear z20 m2", "Spur gear z30 m2"]));
    near(place_of(&h.placement(h.comps[1].placed[0].0).unwrap()).at, [50.0, 0.0, 0.0]);
}

#[test]
fn a_new_mate_named_as_the_gear_was_is_renamed_once_the_gear_has_its_new_name() {
    // The gear goes from 20 teeth to 30 and gains a mate of 20: the mate's names are the gear's
    // until the gear takes its new ones.
    let mut h = Fake::default();
    run(&mut h, "spur", json!({}));
    let out = run(&mut h, "spur", json!({"teeth": 30, "mate_teeth": 20, "op": "1"}));
    assert_eq!(out["components"], json!(["Spur gear z30 m2", "Spur gear z20 m2"]));
    assert_eq!(h.comps.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["Spur gear z30 m2", "Spur gear z20 m2"]);
    // The mate's steps are made where the gear's begin in the timeline, the history marker being
    // back there, and take their names once the gear's are free.
    assert_eq!(h.features(), ["Spur gear z20 m2 profile", "Spur gear z20 m2", "Spur gear z30 m2 profile", "Spur gear z30 m2"]);
    assert_eq!(h.timeline.iter().map(|f| f.component).collect::<Vec<_>>(), [h.comps[1].id, h.comps[1].id, 1, 1]);
    assert_eq!(h.bodies().iter().map(|(b, _)| b.as_str()).collect::<Vec<_>>(), ["Spur gear z20 m2", "Spur gear z30 m2"]);
    let steps = &h.storage["records"]["1"]["steps"];
    assert_eq!((steps[3]["name"].clone(), steps[5]["body"].clone()), (json!("Spur gear z20 m2"), json!("Spur gear z20 m2")));
}

#[test]
fn the_history_marker_ends_where_it_was() {
    let mut h = Fake::default();
    run(&mut h, "spur", json!({}));
    h.add_later("Bracket");
    h.add_later("Cover");
    // After the gear and the bracket, before the cover.
    h.marker = Some(3);
    run(&mut h, "spur", json!({"teeth": 30, "op": "1"}));
    assert_eq!(h.marker, Some(3));
    // Rebuilt with two more steps: the marker is past them too.
    run(&mut h, "spur", json!({"hub": 4, "op": "1"}));
    assert_eq!(h.marker, Some(5));
    assert_eq!(h.features()[4..], ["Bracket", "Cover"]);
    // Before the gear: it stays before it. The gear's body is not there to rename, so it keeps
    // its name, by which the hub's join still finds it, until an edit finds it there.
    h.marker = Some(0);
    h.forget_calls();
    let out = run(&mut h, "spur", json!({"teeth": 36, "op": "1"}));
    assert_eq!((h.marker, out["edited"].clone()), (Some(0), json!("in place")));
    assert!(h.args("timeline.roll_to_end").is_empty() && h.args("body.rename").is_empty());
    // Nor is it there to mark: it keeps the print face it had.
    assert!(h.args("body.print_face").is_empty() && out.get("warnings").is_none_or(|w| w == &json!([])), "{out}");
    assert_eq!(h.features()[..4], ["Spur gear z36 m2 profile", "Spur gear z36 m2", "Spur gear z36 m2 hub profile", "Spur gear z36 m2 hub"]);
    assert_eq!(h.timeline[1].body.as_deref(), Some("Spur gear z30 m2"));
    assert_eq!(h.timeline[3].args["targets"], json!(["Spur gear z30 m2"]));
    assert_eq!(h.storage["records"]["1"]["steps"][2]["body"], json!("Spur gear z30 m2"));
    h.marker = None;
    let out = run(&mut h, "spur", json!({"thickness": 12, "op": "1"}));
    assert_eq!(out["body"], json!("Spur gear z36 m2"));
    assert_eq!(h.timeline[1].body.as_deref(), Some("Spur gear z36 m2"));
    // Rebuilt with the marker before it: its new steps are after the marker too.
    h.marker = Some(0);
    run(&mut h, "spur", json!({"hub": 0, "op": "1"}));
    assert_eq!(h.marker, Some(0));
    assert_eq!(h.features(), ["Spur gear z36 m2 profile", "Spur gear z36 m2", "Bracket", "Cover"]);
}

#[test]
fn a_gear_from_before_parts_is_rebuilt_as_a_part() {
    // As 0.50.2 left it: a sketch and an extrude in the design itself, and a record of them.
    let feat = |id: u64, name: &str, kind: &str, body: Option<&str>| Feat { id, name: name.into(), component: 0, kind: kind.into(), body: body.map(str::to_owned), args: Value::Null, error: None };
    let mut h = Fake { next: 2, ..Fake::default() };
    h.timeline.push(feat(1, "Spur gear z20 m2 profile", "sketch", None));
    h.timeline.push(feat(2, "Spur gear z20 m2", "solid.extrude", Some("Spur gear z20 m2")));
    h.storage = json!({"records": {"1": {"entry": "spur", "params": {"teeth": 20, "module": 2, "flank_points": 12, "bore": 6}, "steps": [{"sketch": 1}, {"feature": 2, "command": "solid.extrude"}]}}});
    // The form opens with what the old inputs meant: drawn as given, sharp roots, no joints.
    run(&mut h, "edit", json!({"gear": [{"type": "body", "name": "Spur gear z20 m2"}]}));
    assert_eq!(h.forms[0].1, json!({"teeth": 20, "module": 2, "bore": 6, "fit": "custom", "backlash": 0.0, "clearance": 0.0, "root_fillet": 0.0, "joints": false, "op": "1"}));
    let out = run(&mut h, "spur", json!({"teeth": 22, "op": "1"}));
    assert_eq!(out["edited"], json!("rebuilt"));
    assert_eq!(h.args("timeline.delete"), [&json!({"features": [1, 2]})]);
    assert_eq!(h.comps.len(), 1);
    assert_eq!(h.features(), ["Spur gear z22 m2 profile", "Spur gear z22 m2"]);
    assert_eq!(out["fit"], json!({"made_by": "custom", "backlash_mm": 0.0, "bore_clearance_mm": 0.0, "running_clearance_mm": 0.1}));
    let record = &h.storage["records"]["1"];
    assert_eq!(record["v"], json!(5));
    assert!(record["params"].get("flank_points").is_none());
    assert_eq!(record["steps"][0], json!({"part": 3, "occurrence": 4, "name": "Spur gear z22 m2"}));
    // Its fits were its own: nothing to say of 0.50.3's printed holes.
    assert!(out.get("warnings").is_none_or(|w| !w.to_string().contains("OmiGears 0.50")), "{out}");
    // What other entries' old inputs meant.
    let old = |entry: &str, params: Value| {
        let mut map = params.as_object().cloned().unwrap();
        assert_eq!(older(entry, 1, &mut map, &entries::find(entry).unwrap()), None);
        Value::Object(map)
    };
    assert_eq!(old("bevel", json!({}))["mate"], json!(false));
    assert_eq!(old("cycloidal", json!({"build": "gear"}))["mate"], json!(false));
    assert_eq!(old("cycloidal", json!({}))["mate"], json!(true));
    assert_eq!(old("rack", json!({"pinion_bore": 5}))["bore"], json!(5));
    assert_eq!(old("internal", json!({"pinion_teeth": 20}))["pinion_teeth"], json!(0));
}

#[test]
fn an_op_that_names_no_gear_is_refused_and_newer_data_is_left_alone() {
    let mut h = Fake::default();
    run(&mut h, "spur", json!({}));
    assert_eq!(refused(&mut h, "spur", json!({"op": "7"})), "op");
    assert_eq!(refused(&mut h, "helical", json!({"op": "1"})), "op");
    // A refused input changes nothing: the edit only read the plugin's data, and a new gear
    // not even that.
    h.forget_calls();
    assert_eq!(refused(&mut h, "spur", json!({"teeth": 3, "op": "1"})), "teeth");
    assert_eq!(h.names(), ["storage.get-document"]);
    h.forget_calls();
    assert_eq!(refused(&mut h, "spur", json!({"teeth": 3})), "teeth");
    assert!(h.calls.is_empty());
    // A newer OmiGears' data: gears are made, nothing is recorded, and none is edited.
    let mut h = Fake { read_only: true, storage: json!({"data_format": 2, "records": {"1": {"entry": "spur", "params": {}, "steps": [], "v": 9}}}), ..Fake::default() };
    let out = run(&mut h, "spur", json!({}));
    assert!(out.get("record").is_none());
    assert_eq!(refused(&mut h, "spur", json!({"op": "1"})), "op");
}

#[test]
fn names_that_swap_go_through_a_temporary_one() {
    let mut h = Fake::default();
    run(&mut h, "spur", json!({"teeth": 20, "mate_teeth": 30}));
    h.forget_calls();
    let out = run(&mut h, "spur", json!({"teeth": 30, "mate_teeth": 20, "op": "1"}));
    assert_eq!(out["edited"], json!("in place"));
    assert_eq!(h.comps.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["Spur gear z30 m2", "Spur gear z20 m2"]);
    assert_eq!(h.features(), ["Spur gear z30 m2 profile", "Spur gear z30 m2", "Spur gear z20 m2 profile", "Spur gear z20 m2"]);
    assert_eq!(h.bodies().iter().map(|(b, _)| b.as_str()).collect::<Vec<_>>(), ["Spur gear z30 m2", "Spur gear z20 m2"]);
    // The reply and the record name the bodies as they are now.
    assert_eq!(out["bodies"], json!(["Spur gear z30 m2", "Spur gear z20 m2"]));
    assert_eq!(out["components"], json!(["Spur gear z30 m2", "Spur gear z20 m2"]));
    let steps = &h.storage["records"]["1"]["steps"];
    assert_eq!((steps[2]["body"].clone(), steps[5]["body"].clone()), (json!("Spur gear z30 m2"), json!("Spur gear z20 m2")));
}

#[test]
fn the_first_of_two_equal_gears_keeps_its_names() {
    let mut h = Fake::default();
    run(&mut h, "spur", json!({}));
    run(&mut h, "spur", json!({}));
    h.forget_calls();
    let out = run(&mut h, "spur", json!({"thickness": 14, "op": "1"}));
    assert_eq!(out["body"], json!("Spur gear z20 m2"));
    assert!(h.names().iter().all(|c| !c.ends_with(".rename")), "{:?}", h.names());
    let out = run(&mut h, "spur", json!({"thickness": 14, "op": "2"}));
    assert_eq!(out["body"], json!("Spur gear z20 m2 (2)"));
    assert!(h.names().iter().all(|c| !c.ends_with(".rename")));
}

#[test]
fn a_deleted_gear_is_made_anew_under_its_key() {
    let mut h = Fake::default();
    run(&mut h, "spur", json!({"teeth": 30}));
    // The user deletes the gear's component.
    h.run("component.delete", json!({"component": 1})).unwrap();
    h.forget_calls();
    let out = run(&mut h, "spur", json!({"module": 3, "op": "1"}));
    assert_eq!(out["record"], json!("1"));
    assert_eq!(h.features(), ["Spur gear z30 m3 profile", "Spur gear z30 m3"]);
    assert_eq!(h.storage["records"]["1"]["params"], json!({"teeth": 30, "module": 3}));
    assert_eq!(h.storage["records"].as_object().unwrap().len(), 1);
}

#[test]
fn planets_are_placements_of_one_part() {
    let mut h = Fake::default();
    run(&mut h, "planetary", json!({}));
    let planet = h.comps.iter().find(|c| c.placed.len() == 3).expect("three planets share a component").clone();
    let parts = h.comps.len();
    h.forget_calls();
    // Another module: every part changes in place, and the planets' placements are moved, not made.
    let out = run(&mut h, "planetary", json!({"module": 1.5, "op": "1"}));
    assert_eq!(out["edited"], json!("in place"));
    assert!(h.args("occurrence.copy").is_empty() && h.args("component.create").is_empty() && h.args("component.delete").is_empty());
    assert_eq!(h.comps.iter().find(|c| c.id == planet.id).unwrap().placed.len(), 3);
    // Another number of planets: a placement cannot be taken away alone, so that part is made anew.
    h.forget_calls();
    let out = run(&mut h, "planetary", json!({"planets": 2, "op": "1"}));
    assert_eq!(out["edited"], json!("rebuilt"));
    assert_eq!(h.args("component.delete"), [&json!({"component": planet.id})]);
    assert_eq!(h.args("component.create").len(), 1);
    assert_eq!(h.comps.len(), parts);
    assert!(h.comps.iter().any(|c| c.placed.len() == 2));
}

#[test]
fn an_edit_in_another_component_keeps_the_parts_where_they_are() {
    let mut h = Fake::default();
    run(&mut h, "spur", json!({}));
    // The user works in a component of their own when the mate is asked for.
    h.run("component.create", json!({"name": "Fixture", "parent": 0})).unwrap();
    let fixture = h.active;
    h.forget_calls();
    run(&mut h, "spur", json!({"mate_teeth": 30, "op": "1"}));
    // The mate goes beside the gear, in the design, and the user's component is active again.
    assert_eq!(h.args("component.create")[0]["parent"], json!(0));
    assert_eq!(h.active, fixture);
    assert_eq!(h.joints.len(), 2, "parts in the design are joined");
}

#[test]
fn a_step_of_the_gear_that_fails_undoes_the_edit() {
    let mut h = Fake::default();
    run(&mut h, "spur", json!({}));
    let later = h.add_later("Bracket");
    // A later feature that fails after the edit is reported.
    h.timeline.iter_mut().find(|f| f.id == later).unwrap().error = Some("lost its face".into());
    let out = run(&mut h, "spur", json!({"teeth": 22, "op": "1"}));
    assert_eq!(out["failing"], json!([{"feature": "Bracket", "error": "lost its face"}]));
    // One of the gear's own fails the run, which SolidCraft then undoes.
    h.timeline[1].error = Some("the profile is open".into());
    match EDIT.execute(&mut h, "spur", &json!({"teeth": 24, "op": "1"})) {
        Err(Failure::Command(name, why)) => assert!(name.starts_with("Spur gear") && why.contains("the profile is open"), "{name}: {why}"),
        other => panic!("{other:?}"),
    }
}

/// What SolidCraft hands `entry` for a script's call, as it reads OmiGears' `plugin.json`.
fn passed(entry: &str, script: &Value) -> Value {
    omicore::fake::passed(&crate::plugin_json(), entry, script)
}

#[test]
fn a_scripts_edit_keeps_the_inputs_whose_controllers_the_record_holds() {
    // A custom fit and a D bore: the backlash, the bore clearance and the flat, given alone, reach
    // the edit, which finds the fit and the shape in the record.
    let mut h = Fake::default();
    run(&mut h, "spur", json!({"fit": "custom", "backlash": 0.05, "clearance": 0.1, "bore": 5, "bore_shape": "d"}));
    for script in [json!({"backlash": 0.3, "op": "1"}), json!({"clearance": 0.25, "op": "1"}), json!({"bore_flat": 4.2, "op": "1"})] {
        assert_eq!(passed("spur", &script), script, "SolidCraft keeps it");
        run(&mut h, "spur", script);
    }
    let out = run(&mut h, "spur", json!({"teeth": 22, "op": "1"}));
    assert_eq!(out["fit"], json!({"made_by": "custom", "backlash_mm": 0.3, "bore_clearance_mm": 0.25, "running_clearance_mm": 0.35}));
    assert_eq!(out["bore"]["across_flat_mm"], json!(4.2));
    // Written as declared, their conditions lose them: the fit is missing from the call.
    let mut declared = entries::all();
    declared.push(EDIT.entry());
    let as_declared = omicore::manifest::manifest(&crate::META, &declared, &EDIT.commands(&crate::COMMANDS), false);
    assert_eq!(omicore::fake::passed(&as_declared, "spur", &json!({"backlash": 0.3, "op": "1"})), json!({"op": "1"}));
    // A custom chain's pitch, rollers and width.
    let mut h = Fake::default();
    run(&mut h, "sprocket", json!({"chain": "custom"}));
    for script in [json!({"roller_diameter": 6.35, "op": "1"}), json!({"pitch": 9.525, "op": "1"}), json!({"inner_width": 5.72, "op": "1"})] {
        assert_eq!(passed("sprocket", &script), script, "SolidCraft keeps it");
        run(&mut h, "sprocket", script);
    }
    let out = run(&mut h, "sprocket", json!({"teeth": 20, "op": "1"}));
    assert_eq!((out["chain"].clone(), out["pitch_mm"].clone(), out["roller_diameter_mm"].clone()), (json!("custom"), json!(9.525), json!(6.35)));
    assert_eq!(h.storage["records"]["1"]["params"]["inner_width"], json!(5.72));
}

#[test]
fn an_edit_refuses_an_input_the_recorded_inputs_leave_unread() {
    // A 48P gear given a module alone: the tooth size in the record leaves the module unread.
    let mut h = Fake::default();
    run(&mut h, "spur", json!({"tooth_size": "48p"}));
    h.forget_calls();
    match EDIT.execute(&mut h, "spur", &json!({"module": 1, "op": "1"})) {
        Err(Failure::Input("module", why)) => assert_eq!(why, "does not apply to this gear as it was made: it applies when tooth_size is module, and its tooth_size is 48p. Give tooth_size with it"),
        other => panic!("{other:?}"),
    }
    assert_eq!(h.names(), ["storage.get-document"], "refused before anything is asked of the design");
    // Given with the tooth size it asks for, the module applies.
    let out = run(&mut h, "spur", json!({"tooth_size": "module", "module": 1, "op": "1"}));
    assert_eq!((out["edited"].clone(), out["body"].clone()), (json!("in place"), json!("Spur gear z20 m1")));
    // A printed gear's backlash, without the custom fit that would read it.
    assert_eq!(refused(&mut h, "spur", json!({"backlash": 0.3, "op": "1"})), "backlash");
    assert_eq!(run(&mut h, "spur", json!({"fit": "custom", "backlash": 0.3, "op": "1"}))["fit"]["backlash_mm"], json!(0.3));
}

#[test]
fn a_printed_gear_recorded_by_0_50_3_keeps_its_holes_as_they_were_made() {
    let said = |out: &Value| out.get("warnings").and_then(Value::as_array).is_some_and(|w| w.iter().any(|w| w.as_str().is_some_and(|w| w.starts_with("made by OmiGears 0.50"))));
    let mut h = Fake::default();
    run(&mut h, "spur", json!({"bore": 5}));
    // As OmiGears 0.50.3 recorded it: format 2.
    h.storage["records"]["1"]["v"] = json!(2);
    // The form opens with the fits it was made with, as a custom fit, and Edit gear says why.
    let opened = run(&mut h, "edit", json!({"gear": [{"type": "body", "name": "Spur gear z20 m2"}]}));
    assert_eq!(h.forms[0].1, json!({"bore": 5, "fit": "custom", "clearance": 0.2, "backlash": 0.1, "op": "1"}));
    assert!(said(&opened), "{opened}");
    // A script's edit keeps them too, says so, and records them as this version reads them.
    let out = run(&mut h, "spur", json!({"teeth": 24, "op": "1"}));
    assert_eq!(out["edited"], json!("in place"));
    assert_eq!(out["fit"], json!({"made_by": "custom", "backlash_mm": 0.1, "bore_clearance_mm": 0.2, "running_clearance_mm": 0.3}));
    assert_eq!(out["bore"]["drawn_mm"], json!(5.2));
    assert!(said(&out), "{out}");
    let record = &h.storage["records"]["1"];
    assert_eq!((record["v"].clone(), record["params"]["fit"].clone(), record["params"]["clearance"].clone()), (json!(5), json!("custom"), json!(0.2)));
    assert!(!said(&run(&mut h, "spur", json!({"teeth": 26, "op": "1"}))), "the record is this version's now");
    // Made by 3D printing, chosen in the edit: the printer profile's fits, and nothing said.
    h.storage["records"]["1"]["v"] = json!(2);
    h.storage["records"]["1"]["params"] = json!({"bore": 5});
    let out = run(&mut h, "spur", json!({"fit": "print", "op": "1"}));
    assert_eq!((out["fit"]["bore_clearance_mm"].clone(), said(&out)), (json!(0.35), false));
    // Other entries: the module 0.50.3's printed backlash followed, and parts with no teeth in
    // mesh; a gear it machined, or fitted by hand, was made as this version makes it.
    let old = |entry: &str, params: Value| {
        let mut map = params.as_object().cloned().unwrap();
        let note = older(entry, 2, &mut map, &entries::find(entry).unwrap());
        (Value::Object(map), note.is_some())
    };
    assert_eq!(old("helical", json!({"module": 3})), (json!({"module": 3, "fit": "custom", "clearance": 0.2, "backlash": 0.12}), true));
    assert_eq!(old("cycloidal-drive", json!({})).0["backlash"], json!(0.1));
    assert_eq!(old("pulley", json!({})), (json!({"fit": "custom", "clearance": 0.2}), true));
    assert_eq!(old("spur", json!({"fit": "exact", "bore": 5})), (json!({"fit": "exact", "bore": 5}), false));
    assert_eq!(old("spur", json!({"fit": "custom", "clearance": 0.1})), (json!({"fit": "custom", "clearance": 0.1}), false));
    // A record of this version's format is read as it is, whatever format comes after it.
    let mut map = json!({"bore": 5}).as_object().cloned().unwrap();
    assert_eq!(older("spur", 3, &mut map, &entries::find("spur").unwrap()), None);
    assert_eq!(Value::Object(map), json!({"bore": 5}));
}

#[test]
fn a_gearbox_reducer_or_geneva_recorded_by_0_51_keeps_its_printed_shaft_or_pin() {
    let said = |out: &Value| out.get("warnings").and_then(Value::as_array).is_some_and(|w| w.iter().any(|w| w.as_str().is_some_and(|w| w.starts_with("made by OmiGears 0.51 or older"))));
    for (entry, change, printed) in [
        ("planetary-gearbox", json!({"carrier": 5}), " shaft"),
        ("cycloidal-reducer", json!({"carrier": 5}), " shaft"),
        ("geneva", json!({"base": 4}), " pin and disc"),
    ] {
        let mut h = Fake::default();
        let made = run(&mut h, entry, json!({}));
        // Made now: steel, nothing printed in its place.
        assert!(!h.features().iter().any(|f| f.ends_with(printed)), "{entry}: {:?}", h.features());
        assert!(made["hardware"].is_array(), "{entry}: {made}");
        // As OmiGears 0.51 recorded it: format 4, the inputs as given, none of them.
        h.storage["records"]["1"]["v"] = json!(4);
        let mut edit = change.clone();
        edit["op"] = json!("1");
        let out = run(&mut h, entry, edit);
        assert!(h.features().iter().any(|f| f.ends_with(printed)), "{entry}: {:?}", h.features());
        assert!(!h.features().iter().any(|f| f.ends_with(" hub") || f.ends_with(" locking disc")), "{entry}: {:?}", h.features());
        assert!(said(&out) && out.get("hardware").is_none(), "{entry}: {out}");
        if entry == "cycloidal-reducer" {
            assert!(out.get("bore").is_none(), "no input bore, as 0.51 made it: {out}");
        }
        // Recorded as this version reads it: printed, and an edit after that says nothing.
        let record = &h.storage["records"]["1"];
        let key = if entry == "geneva" { "pin" } else { "output" };
        assert_eq!((record["v"].clone(), record["params"][key].clone()), (json!(5), json!("printed")), "{entry}");
        if entry != "geneva" {
            // Its shaft round, as 0.51's default was: D is now.
            assert_eq!(record["params"]["output_shape"], json!("round"), "{entry}");
            let shaft = h.timeline.iter().rev().find(|f| f.name.ends_with("shaft profile")).unwrap();
            assert!(shaft.args["sketch"]["curves"].as_array().unwrap().iter().all(|c| c["type"] == json!("circle")), "{entry}: a round shaft");
        }
        assert!(!said(&run(&mut h, entry, json!({"op": "1"}))), "{entry}");
        // Steel, chosen in an edit, is made.
        let mut steel = json!({"op": "1"});
        steel[key] = json!("steel");
        assert!(run(&mut h, entry, steel)["hardware"].is_array(), "{entry}");
    }
    // A reducer recorded by 0.51 with an input bore and no shape keeps it round, D being the
    // default now.
    let mut h = Fake::default();
    let made = run(&mut h, "cycloidal-reducer", json!({"bore": 6}));
    assert_eq!(made["bore"]["shape"], json!("d"));
    h.storage["records"]["1"]["v"] = json!(4);
    let out = run(&mut h, "cycloidal-reducer", json!({"op": "1", "carrier": 5}));
    assert_eq!((out["bore"]["shape"].clone(), out["bore"]["size_mm"].clone()), (json!("round"), json!(6.0)), "{out}");
    assert_eq!(h.storage["records"]["1"]["params"]["bore_shape"], json!("round"));
}
