//! A fake SolidCraft host for the plugins' native tests. It records every command a plugin sends
//! and keeps a small model of the design they make: components and their placements, the
//! timeline's sketches and features with its history marker, the bodies the features make and the
//! faces they print on, joints and their couplings, and the plugin's own data in the design
//! (`storage@0.1`). It answers from that model wherever a plugin reads the answer (`plugin.preview`
//! from [`Fake::preview`], `parameters.list` from [`Fake::parameters`]), and answers any other
//! command with `null`.
//!
//! A command the plugin's manifest does not list fails the test, as SolidCraft would refuse it
//! ([`Plugin`]). When a plugin needs a command the fake does not model yet, extend the fake here in
//! omicore, so that every plugin's tests get the same answers.
//!
//! Compiled for omicore's tests and, with the `fake` feature, for a plugin's: its dev-dependency is
//! `omicore = { workspace = true, features = ["fake"] }`.

use crate::{Failure, Host};
use serde_json::{json, Value};
use std::marker::PhantomData;

/// The plugin under test, as the fake host sees it.
pub trait Plugin {
    /// The host commands the plugin may call: its manifest's `runtime.commands`.
    const COMMANDS: &'static [&'static str];
}

/// A sketch or feature of the model's timeline.
#[derive(Clone, Debug)]
pub struct Feat {
    /// Its id in the design.
    pub id: u64,
    /// Its name: no other feature has it, whatever the case.
    pub name: String,
    /// The component it belongs to (0: the design itself).
    pub component: u64,
    /// "sketch", or the command that made it.
    pub kind: String,
    /// The body it made.
    pub body: Option<String>,
    /// What it was made or last redefined with.
    pub args: Value,
    /// Why it fails to compute, as `document.inspect` reports it (none: it computes).
    pub error: Option<String>,
}

/// A component of the design, and where each of its placements is.
#[derive(Clone, Debug)]
pub struct Comp {
    /// Its id in the design.
    pub id: u64,
    /// Its name: no other component has it, whatever the case.
    pub name: String,
    /// The component it is in (0: the design itself).
    pub parent: u64,
    /// Each placement: its occurrence and its matrix (none: where it was made).
    pub placed: Vec<(u64, Option<Vec<f64>>)>,
}

/// A joint that holds a placement to the design.
#[derive(Clone, Debug)]
pub struct Joined {
    /// Its id in the design.
    pub id: u64,
    /// Its name, by which a coupling or a drive can name it.
    pub name: String,
    /// The occurrence it holds to the design.
    pub b: u64,
    /// How far it is driven (degrees).
    pub value: f64,
}

/// Records every command and keeps the design it would make: components and their placements,
/// the timeline with its history marker, bodies, joints and the plugin's stored data. Ids count
/// up from 1 through components, occurrences, features and joints alike, as SolidCraft's do.
///
/// `P` is the plugin under test: a command its manifest does not list fails the test.
pub struct Fake<P> {
    /// Every command sent, with its arguments, in order.
    pub calls: Vec<(String, Value)>,
    /// The sketches and features, in timeline order.
    pub timeline: Vec<Feat>,
    /// The components, in the order they were made.
    pub comps: Vec<Comp>,
    /// The joints, in the order they were made.
    pub joints: Vec<Joined>,
    /// Couplings: the driving joint and the one that follows it.
    pub links: Vec<(u64, u64)>,
    /// The plugin's data: the document `storage.get` returns and `storage.patch` changes.
    pub storage: Value,
    /// The data is a newer version's: the plugin may read it, and a test that writes it fails.
    pub read_only: bool,
    /// The number of features before the history marker (none: all of them).
    pub marker: Option<usize>,
    /// The last id given.
    pub next: u64,
    /// The active component (0: the design itself).
    pub active: u64,
    /// The forms the plugin opened.
    pub forms: Vec<(String, Value)>,
    /// The print faces marked: each body's name and the point that picked its face, the last one
    /// marked for a body replacing the one before, as `body.print_face` does.
    pub print_faces: Vec<(String, Value)>,
    /// The run is a form's live preview: `plugin.preview` answers this.
    pub preview: bool,
    /// The design's user parameters, as `parameters.list` lists them: `{"name", "value"}` (a text
    /// parameter's `text`). The scale and the printer profile are read from them.
    pub parameters: Vec<Value>,
    /// The plugin under test: its type, no data.
    pub plugin: PhantomData<P>,
}

impl<P> Default for Fake<P> {
    /// An empty design, with nothing sent yet.
    fn default() -> Self {
        Fake {
            calls: Vec::new(),
            timeline: Vec::new(),
            comps: Vec::new(),
            joints: Vec::new(),
            links: Vec::new(),
            storage: Value::Null,
            read_only: false,
            marker: None,
            next: 0,
            active: 0,
            forms: Vec::new(),
            print_faces: Vec::new(),
            preview: false,
            parameters: Vec::new(),
            plugin: PhantomData,
        }
    }
}

impl<P> Fake<P> {
    /// The commands sent, in order.
    pub fn names(&self) -> Vec<&str> {
        self.calls.iter().map(|(c, _)| c.as_str()).collect()
    }

    /// What `command` was sent with, each time, in order.
    pub fn args(&self, command: &str) -> Vec<&Value> {
        self.calls.iter().filter(|(c, _)| c == command).map(|(_, a)| a).collect()
    }

    /// The sketches added, as features.
    pub fn sketches(&self) -> Vec<&Value> {
        self.args("timeline.add").into_iter().map(|a| &a["feature"]).collect()
    }

    /// The timeline's names, in order.
    pub fn features(&self) -> Vec<&str> {
        self.timeline.iter().map(|f| f.name.as_str()).collect()
    }

    /// The bodies there are (those whose feature is before the marker), with their features.
    pub fn bodies(&self) -> Vec<(String, u64)> {
        let shown = self.marker.unwrap_or(self.timeline.len());
        self.timeline.iter().take(shown).filter_map(|f| f.body.clone().map(|b| (b, f.id))).collect()
    }

    /// Where `occurrence` is: its matrix (none: where it was made, or no such occurrence).
    pub fn placement(&self, occurrence: u64) -> Option<Vec<f64>> {
        self.comps.iter().flat_map(|c| c.placed.iter()).find(|(id, _)| *id == occurrence).and_then(|(_, m)| m.clone())
    }

    /// Puts `occurrence` at `matrix`, as the user would by dragging it.
    pub fn put(&mut self, occurrence: u64, matrix: Vec<f64>) {
        for (id, at) in self.comps.iter_mut().flat_map(|c| c.placed.iter_mut()) {
            if *id == occurrence {
                *at = Some(matrix.clone());
            }
        }
    }

    /// A feature of the user's own, after everything there is.
    pub fn add_later(&mut self, name: &str) -> u64 {
        let id = self.id();
        self.timeline.push(Feat { id, name: name.into(), component: 0, kind: "solid.box".into(), body: Some(name.into()), args: Value::Null, error: None });
        id
    }

    /// Forgets the commands sent so far; the design stays as they left it.
    pub fn forget_calls(&mut self) {
        self.calls.clear();
    }

    fn id(&mut self) -> u64 {
        self.next += 1;
        self.next
    }

    fn feat(&mut self, key: &Value) -> Option<&mut Feat> {
        self.timeline.iter_mut().find(|f| key.as_u64() == Some(f.id) || key.as_str() == Some(f.name.as_str()))
    }

    fn insert(&mut self, feat: Feat) {
        match self.marker {
            Some(m) => {
                self.timeline.insert(m, feat);
                self.marker = Some(m + 1);
            }
            None => self.timeline.push(feat),
        }
    }

    fn delete(&mut self, id: u64) {
        if let Some(i) = self.timeline.iter().position(|f| f.id == id) {
            self.timeline.remove(i);
            if let Some(m) = self.marker {
                if i < m {
                    self.marker = Some(m - 1);
                }
            }
        }
    }

    fn joint(&self, key: &Value) -> Option<usize> {
        self.joints.iter().position(|j| key.as_u64() == Some(j.id) || key.as_str() == Some(j.name.as_str()))
    }
}

/// JSON merge patch: objects merge, `null` deletes, anything else replaces.
fn merge_patch(into: &mut Value, patch: &Value) {
    match patch {
        Value::Object(p) => {
            if !into.is_object() {
                *into = json!({});
            }
            let map = into.as_object_mut().unwrap();
            for (k, v) in p {
                if v.is_null() {
                    map.remove(k);
                } else {
                    merge_patch(map.entry(k.clone()).or_insert(Value::Null), v);
                }
            }
        }
        other => *into = other.clone(),
    }
}

impl<P: Plugin> Host for Fake<P> {
    fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
        assert!(P::COMMANDS.contains(&command), "{command} is not in the manifest's commands");
        self.calls.push((command.into(), args.clone()));
        let name = args.get("name").and_then(Value::as_str).map(str::to_owned);
        let fail = |why: String| Err(Failure::Command(command.to_owned(), why));
        Ok(match command {
            "document.inspect" => {
                let mut out = json!({
                    "timeline": self.timeline.iter().map(|f| json!({"id": f.id, "name": f.name, "error": f.error})).collect::<Vec<_>>(),
                    "marker": self.marker.unwrap_or(self.timeline.len()),
                });
                if args["bodies"] == json!("names") {
                    out["bodies"] = json!(self.bodies().into_iter().map(|(b, _)| b).collect::<Vec<_>>());
                } else if args["bodies"] == json!(true) {
                    out["bodies"] = json!(self.bodies().into_iter().map(|(b, f)| json!({"name": b, "feature": f})).collect::<Vec<_>>());
                }
                out
            }
            "component.list" => {
                let mut components = vec![json!({"id": 0, "name": "Untitled", "parent": null, "occurrences": []})];
                for c in &self.comps {
                    let placed: Vec<Value> = c
                        .placed
                        .iter()
                        .map(|(id, at)| {
                            let mut o = json!({"id": id, "name": format!("{}:1", c.name), "parent": c.parent, "grounded": false});
                            if let Some(m) = at {
                                // Rows: the images of X, Y and Z, then the origin's.
                                o["transform"] = json!([[m[0], m[4], m[8], 0.0], [m[1], m[5], m[9], 0.0], [m[2], m[6], m[10], 0.0], [m[3], m[7], m[11], 1.0]]);
                            }
                            o
                        })
                        .collect();
                    components.push(json!({"id": c.id, "name": c.name, "parent": c.parent, "occurrences": placed}));
                }
                json!({"active": self.active, "components": components})
            }
            "component.create" => {
                let name = name.unwrap_or_default();
                assert!(!self.comps.iter().any(|c| c.name.eq_ignore_ascii_case(&name)), "another component is called `{name}`");
                let component = self.id();
                let occurrence = self.id();
                let parent = args["parent"].as_u64().expect("a part names the component it goes into");
                self.comps.push(Comp { id: component, name: name.clone(), parent, placed: vec![(occurrence, None)] });
                self.active = component;
                json!({"component": component, "occurrence": occurrence, "name": name, "grounded": false})
            }
            "component.activate" => {
                self.active = args["component"].as_u64().unwrap_or(0);
                Value::Null
            }
            "component.rename" => {
                let (id, name) = (args["component"].as_u64().unwrap(), name.unwrap());
                if self.comps.iter().any(|c| c.id != id && c.name.eq_ignore_ascii_case(&name)) {
                    return fail(format!("another component is called `{name}`"));
                }
                self.comps.iter_mut().filter(|c| c.id == id).for_each(|c| c.name = name.clone());
                Value::Null
            }
            "component.delete" => {
                let id = args["component"].as_u64().unwrap();
                let Some(i) = self.comps.iter().position(|c| c.id == id) else { return fail("no such component".into()) };
                let gone = self.comps.remove(i);
                let features: Vec<u64> = self.timeline.iter().filter(|f| f.component == id).map(|f| f.id).collect();
                features.iter().for_each(|f| self.delete(*f));
                let held: Vec<u64> = self.joints.iter().filter(|j| gone.placed.iter().any(|(o, _)| *o == j.b)).map(|j| j.id).collect();
                self.joints.retain(|j| !held.contains(&j.id));
                self.links.retain(|(a, b)| !held.contains(a) && !held.contains(b));
                json!({"deleted": [id], "features": features})
            }
            "occurrence.copy" => {
                let (component, occurrence) = (args["component"].as_u64().unwrap(), self.id());
                self.comps.iter_mut().find(|c| c.id == component).expect("a copy of a component there is").placed.push((occurrence, None));
                json!({"component": component, "occurrence": occurrence})
            }
            "occurrence.move" => {
                let occurrence = args["occurrence"].as_u64().unwrap();
                assert!(!self.joints.iter().any(|j| j.b == occurrence), "occurrence {occurrence} was moved while a joint holds it: SolidCraft puts it back");
                let matrix: Vec<f64> = args["to_matrix"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
                assert_eq!(matrix.len(), 12);
                assert!(self.placement_slot(occurrence), "occurrence {occurrence} is gone");
                self.put(occurrence, matrix);
                Value::Null
            }
            "timeline.add" => {
                let name = args["feature"]["name"].as_str().unwrap_or_default().to_owned();
                assert!(!self.timeline.iter().any(|f| f.name.eq_ignore_ascii_case(&name)), "another feature is called `{name}`");
                let component = args["feature"]["component"].as_u64().expect("a sketch names its component");
                assert!(component == 0 || self.comps.iter().any(|c| c.id == component), "the sketch `{name}` belongs to an unknown component");
                let id = self.id();
                self.insert(Feat { id, name: name.clone(), component, kind: "sketch".into(), body: None, args: args["feature"].clone(), error: None });
                json!({"feature": id, "name": name, "error": null, "warning": null})
            }
            c if c.starts_with("solid.") => {
                if let Some(n) = &name {
                    if self.timeline.iter().any(|f| f.name.eq_ignore_ascii_case(n)) {
                        return fail(format!("another feature is called `{n}`"));
                    }
                }
                if let Some(unknown) = self.unknown_target(&args) {
                    return fail(format!("unknown body `{unknown}`"));
                }
                let id = self.id();
                let body = match args.get("body_name").and_then(Value::as_str) {
                    Some(wanted) if args["operation"] == json!("new") => Some(if self.timeline.iter().any(|f| f.body.as_deref() == Some(wanted)) { format!("Body{id}") } else { wanted.to_owned() }),
                    _ => None,
                };
                self.insert(Feat { id, name: name.unwrap_or_else(|| format!("Feature{id}")), component: self.active, kind: c.to_owned(), body: body.clone(), args: args.clone(), error: None });
                json!({"feature": id, "created_bodies": body.into_iter().collect::<Vec<_>>()})
            }
            "timeline.redefine" => {
                let shown = self.marker.unwrap_or(self.timeline.len());
                let Some(i) = self.timeline.iter().position(|f| args["feature"].as_u64() == Some(f.id)) else { return fail("no such feature".into()) };
                let feat = &mut self.timeline[i];
                assert_eq!(json!(feat.kind), args["command"], "a feature keeps its kind when it is redefined");
                // A redefined feature's body keeps its name, whatever `body_name` says.
                let _ = shown;
                feat.args = args["params"].clone();
                if let Some(unknown) = self.unknown_target(&args["params"]) {
                    return fail(format!("unknown body `{unknown}`"));
                }
                Value::Null
            }
            "timeline.delete" => {
                let ids: Vec<u64> = args.get("features").and_then(Value::as_array).map_or_else(|| vec![args["feature"].as_u64().unwrap()], |a| a.iter().map(|v| v.as_u64().unwrap()).collect());
                for id in ids {
                    assert!(self.timeline.iter().any(|f| f.id == id), "feature {id} is not there to delete");
                    self.delete(id);
                }
                Value::Null
            }
            "timeline.rename" => {
                let name = name.unwrap();
                let id = args["feature"].as_u64().unwrap();
                if self.timeline.iter().any(|f| f.id != id && f.name.eq_ignore_ascii_case(&name)) {
                    return fail(format!("another feature is called `{name}`"));
                }
                self.timeline.iter_mut().filter(|f| f.id == id).for_each(|f| f.name = name.clone());
                Value::Null
            }
            "timeline.roll_to" => {
                let position = args["position"].as_u64().unwrap() as usize;
                assert!(position <= self.timeline.len());
                self.marker = Some(position).filter(|p| *p < self.timeline.len());
                Value::Null
            }
            "timeline.roll_to_end" => {
                self.marker = None;
                Value::Null
            }
            "body.rename" => {
                let (from, to) = (args["body"].as_str().unwrap().to_owned(), name.unwrap());
                if !self.bodies().iter().any(|(b, _)| *b == from) {
                    return fail(format!("there is no body called `{from}`"));
                }
                if self.bodies().iter().any(|(b, _)| *b != from && b.eq_ignore_ascii_case(&to)) {
                    return fail(format!("another body is called `{to}`"));
                }
                self.timeline.iter_mut().filter(|f| f.body.as_deref() == Some(from.as_str())).for_each(|f| f.body = Some(to.clone()));
                Value::Null
            }
            "sketch.replace" => {
                assert_eq!(args["keep_ids"], json!(true));
                let from = self.feat(&args["from"]).expect("the sketch to copy from").args["sketch"].clone();
                self.feat(&args["sketch"]).expect("the sketch to replace").args["sketch"] = from;
                Value::Null
            }
            "sketch.redefine" => {
                let plane = json!({"plane": args["plane"], "offset": args["offset"], "frame": args["frame"]});
                self.feat(&args["sketch"]).expect("the sketch to move").args["moved_to"] = plane;
                json!({"sketch": args["sketch"], "attachment": "fixed"})
            }
            "joint.as_built" => {
                let id = self.id();
                self.joints.push(Joined { id, name: name.clone().unwrap_or_default(), b: args["b"].as_u64().unwrap(), value: 0.0 });
                json!({"joint": id, "name": name})
            }
            "joint.gear" | "joint.rack_pinion" => {
                let (a, b) = (self.joint(&args["a"]).expect("the driving joint"), self.joint(&args["b"]).expect("the driven joint"));
                self.links.push((self.joints[a].id, self.joints[b].id));
                json!({"link": self.links.len() - 1})
            }
            "joint.list" => json!({
                "joints": self.joints.iter().map(|j| json!({"id": j.id, "name": j.name, "a": 0, "b": j.b, "type": "revolute", "values": [{"name": "angle", "value": j.value, "unit": "deg"}]})).collect::<Vec<_>>(),
                "links": self.links.iter().map(|(a, b)| json!({"a": a, "b": b})).collect::<Vec<_>>(),
            }),
            "joint.drive" => {
                let Some(i) = self.joint(&args["joint"]) else { return fail("no such joint".into()) };
                self.joints[i].value = args["value"].as_f64().unwrap();
                json!({"joint": self.joints[i].id, "moved": true})
            }
            "joint.delete" => {
                let Some(i) = self.joint(&args["joint"]) else { return fail("no such joint".into()) };
                let id = self.joints.remove(i).id;
                self.links.retain(|(a, b)| *a != id && *b != id);
                json!({"deleted": id})
            }
            "body.print_face" => {
                let body = args["body"].as_str().unwrap_or_default().to_owned();
                if !self.bodies().iter().any(|(b, _)| *b == body) {
                    return fail(format!("there is no body called `{body}`"));
                }
                let point = &args["point"];
                assert!(point.as_array().is_some_and(|p| p.len() == 3 && p.iter().all(Value::is_number)), "a print face is picked by a point [x, y, z]: {point}");
                self.print_faces.retain(|(b, _)| *b != body);
                self.print_faces.push((body.clone(), point.clone()));
                json!({"body": body, "face": "F1:-z"})
            }
            "plugin.preview" => json!({"preview": self.preview}),
            "parameters.list" => json!({"parameters": self.parameters}),
            "storage.get" => json!({"document": self.storage, "read_only": self.read_only}),
            "storage.patch" => {
                assert!(!self.read_only, "a newer version's data is not written");
                merge_patch(&mut self.storage, &args["patch"]);
                Value::Null
            }
            _ => Value::Null,
        })
    }
    fn progress(&mut self, _: f32, _: &str) {}
    fn cancelled(&mut self) -> bool {
        false
    }
    fn open_form(&mut self, entry: &str, params: &Value) -> Result<(), Failure> {
        self.forms.push((entry.into(), params.clone()));
        Ok(())
    }
}

impl<P> Fake<P> {
    /// A body among a feature's `targets` that no feature of the timeline makes.
    fn unknown_target(&self, params: &Value) -> Option<String> {
        let targets = params.get("targets").and_then(Value::as_array)?;
        targets.iter().filter_map(Value::as_str).find(|t| !self.timeline.iter().any(|f| f.body.as_deref() == Some(*t))).map(str::to_owned)
    }

    fn placement_slot(&self, occurrence: u64) -> bool {
        self.comps.iter().flat_map(|c| c.placed.iter()).any(|(id, _)| *id == occurrence)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A plugin that makes a part of a sketch and an extrude, and keeps data.
    struct Plates;

    impl Plugin for Plates {
        const COMMANDS: &'static [&'static str] = &["component.create", "timeline.add", "solid.extrude", "storage.patch"];
    }

    #[test]
    fn the_model_follows_the_commands() {
        let mut h = Fake::<Plates>::default();
        let part = h.run("component.create", json!({"name": "Plate", "parent": 0})).unwrap();
        assert_eq!((part["component"].clone(), part["occurrence"].clone()), (json!(1), json!(2)));
        h.run("timeline.add", json!({"feature": {"name": "Plate profile", "component": 1}})).unwrap();
        h.run("solid.extrude", json!({"sketch": 3, "distance": 2, "operation": "new", "name": "Plate", "body_name": "Plate"})).unwrap();
        assert_eq!(h.features(), ["Plate profile", "Plate"]);
        assert_eq!(h.bodies(), [("Plate".to_string(), 4)]);
        assert_eq!(h.timeline[1].component, 1, "made in the part, which is active");
        // The data takes merge patches: null deletes.
        h.run("storage.patch", json!({"patch": {"a": {"b": 1}, "c": 2}})).unwrap();
        h.run("storage.patch", json!({"patch": {"a": {"b": null}}})).unwrap();
        assert_eq!(h.storage, json!({"a": {}, "c": 2}));
        assert_eq!(h.names(), ["component.create", "timeline.add", "solid.extrude", "storage.patch", "storage.patch"]);
    }

    /// A plugin that reads the design's settings.
    struct Reader;

    impl Plugin for Reader {
        const COMMANDS: &'static [&'static str] = &["parameters.list"];
    }

    #[test]
    fn the_settings_are_read_from_the_designs_parameters() {
        let mut h = Fake::<Reader>::default();
        assert_eq!(crate::settings::read(&mut h).unwrap(), crate::settings::Settings::default());
        h.parameters = vec![json!({"name": "omi_scale", "value": 16}), json!({"name": "print_material", "text": "ASA"})];
        let s = crate::settings::read(&mut h).unwrap();
        assert_eq!((s.scale.n, s.printer.material.as_str()), (16.0, "ASA"));
    }

    /// A plugin that marks the face its part prints on, and leaves it out of a preview.
    struct Printed;

    impl Plugin for Printed {
        const COMMANDS: &'static [&'static str] = &["body.print_face", "component.create", "plugin.preview", "solid.extrude", "timeline.add"];
    }

    #[test]
    fn print_faces_are_kept_one_a_body_and_a_preview_says_so() {
        let mut h = Fake::<Printed>::default();
        h.run("component.create", json!({"name": "Plate", "parent": 0})).unwrap();
        h.run("solid.extrude", json!({"sketch": 3, "distance": 2, "operation": "new", "name": "Plate", "body_name": "Plate"})).unwrap();
        h.run("body.print_face", json!({"body": "Plate", "point": [0, 0, 0]})).unwrap();
        h.run("body.print_face", json!({"body": "Plate", "point": [1, 2, 0]})).unwrap();
        assert_eq!(h.print_faces, [("Plate".to_string(), json!([1, 2, 0]))]);
        assert!(h.run("body.print_face", json!({"body": "Lid", "point": [0, 0, 0]})).is_err(), "no such body");
        assert_eq!(h.run("plugin.preview", json!({})).unwrap(), json!({"preview": false}));
        h.preview = true;
        assert_eq!(h.run("plugin.preview", json!({})).unwrap(), json!({"preview": true}));
    }

    #[test]
    #[should_panic(expected = "joint.drive is not in the manifest's commands")]
    fn a_command_the_manifest_does_not_list_fails_the_test() {
        let _ = Fake::<Plates>::default().run("joint.drive", json!({"joint": 1, "value": 10}));
    }
}
