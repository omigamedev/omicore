//! A fake SolidCraft host for the plugins' native tests. It records every command a plugin sends
//! and keeps a small model of the design they make: components and their placements, the
//! timeline's sketches and features with its history marker, the bodies the features make, joints
//! and their couplings, the plugin's own data in the design (`storage@0.1`), the design's user
//! parameters, bodies a test gives the shape of a box (so that face and mesh queries have answers), the
//! faces bodies are marked to print on, and whether the run is a dialog's preview
//! (`plugin.preview`). It answers from that model wherever a plugin reads the answer, and answers
//! any other command with `null`.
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

/// A user parameter of the design: its name, its expression (a text parameter's text), its unit
/// (`"text"` for a text) and its comment.
#[derive(Clone, Debug, PartialEq)]
pub struct Param {
    pub name: String,
    pub expression: String,
    pub unit: String,
    pub comment: String,
}

/// A body a test made in the shape of an axis-aligned box, in world coordinates, so that
/// `model.faces`, `model.mesh`, `inspect.classify_points` and `inspect.measure` can answer for it.
/// Holes cut in it do not change it.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    /// Its name, and the feature that made it.
    pub name: String,
    pub feature: u64,
    pub min: [f64; 3],
    pub max: [f64; 3],
}

/// A box's faces as SolidCraft lists a box's: their names' sides and outward normals, in order.
const BOX_FACES: [(&str, [f64; 3]); 6] =
    [("+z", [0.0, 0.0, 1.0]), ("+y", [0.0, 1.0, 0.0]), ("-x", [-1.0, 0.0, 0.0]), ("-y", [0.0, -1.0, 0.0]), ("+x", [1.0, 0.0, 0.0]), ("-z", [0.0, 0.0, -1.0])];

impl Block {
    /// Its faces: (name, outward normal, the coordinate across it, the plane's value).
    fn faces(&self) -> Vec<(String, [f64; 3], usize, f64)> {
        BOX_FACES
            .iter()
            .map(|(side, n)| {
                let axis = n.iter().position(|c| *c != 0.0).unwrap();
                let at = if n[axis] > 0.0 { self.max[axis] } else { self.min[axis] };
                (format!("F{}:{side}", self.feature), *n, axis, at)
            })
            .collect()
    }

    /// Where `p` lies: inside, outside, or on a face (its name and normal), to a micrometre. On an
    /// edge, the first face in SolidCraft's order, or `face` when `p` lies on that one.
    fn classify(&self, p: [f64; 3], face: Option<&str>) -> Value {
        const TOL: f64 = 1e-6;
        let within = (0..3).all(|i| p[i] >= self.min[i] - TOL && p[i] <= self.max[i] + TOL);
        if !within {
            return json!({"class": "outside"});
        }
        let on: Vec<(String, [f64; 3])> = self.faces().into_iter().filter(|(_, _, axis, at)| (p[*axis] - at).abs() <= TOL).map(|(name, n, _, _)| (name, n)).collect();
        match on.iter().find(|(name, _)| Some(name.as_str()) == face).or(on.first()) {
            Some((name, n)) => json!({"class": "on", "face": name, "normal": n}),
            None => json!({"class": "inside"}),
        }
    }

    /// The face a point names: the one it lies on.
    fn face_at(&self, p: [f64; 3]) -> Option<String> {
        self.classify(p, None).get("face").and_then(Value::as_str).map(str::to_owned)
    }

    /// Its mesh as `model.mesh` gives one: eight corners and twelve triangles facing out, in world
    /// coordinates, so in the design's own frame (component 0).
    fn mesh(&self) -> Value {
        let (lo, hi) = (self.min, self.max);
        let p = |x: bool, y: bool, z: bool| [if x { hi[0] } else { lo[0] }, if y { hi[1] } else { lo[1] }, if z { hi[2] } else { lo[2] }];
        let positions = [p(false, false, false), p(true, false, false), p(true, true, false), p(false, true, false), p(false, false, true), p(true, false, true), p(true, true, true), p(false, true, true)];
        let quads = [[0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4], [2, 3, 7, 6], [1, 2, 6, 5], [0, 4, 7, 3]];
        let triangles: Vec<[usize; 3]> = quads.iter().flat_map(|q| [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]).collect();
        json!({"body": self.name, "component": 0, "frame": "component-local-mm", "positions": positions, "triangles": triangles})
    }
}

/// The value of a parameter's expression as SolidCraft works it out, for the expressions the Omi
/// plugins write: numbers, optionally followed by `mm` or `deg`, parameter names (`name` gives their
/// values), `+`, `-`, `*`, `/`, parentheses, and `min`, `max`, `sqrt` and `atan` (in degrees).
/// Lengths are in mm and angles in degrees, as `parameters.list` gives them. An error names what
/// is wrong: an unknown parameter, function or word.
pub fn eval(expression: &str, name: &dyn Fn(&str) -> Option<f64>) -> Result<f64, String> {
    let mut tokens: Vec<String> = Vec::new();
    let mut chars = expression.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else if c.is_ascii_alphanumeric() || c == '.' || c == '_' {
            let mut word = String::new();
            while let Some(&c) = chars.peek().filter(|c| c.is_ascii_alphanumeric() || **c == '.' || **c == '_') {
                word.push(c);
                chars.next();
            }
            tokens.push(word);
        } else {
            tokens.push(c.to_string());
            chars.next();
        }
    }
    struct Parser<'a> {
        t: Vec<String>,
        at: usize,
        name: &'a dyn Fn(&str) -> Option<f64>,
    }
    impl Parser<'_> {
        fn peek(&self) -> Option<&str> {
            self.t.get(self.at).map(String::as_str)
        }
        fn expect(&mut self, what: &str) -> Result<(), String> {
            if self.peek() == Some(what) {
                self.at += 1;
                Ok(())
            } else {
                Err(format!("expected `{what}`"))
            }
        }
        fn sum(&mut self) -> Result<f64, String> {
            let mut v = self.product()?;
            while let Some(op @ ("+" | "-")) = self.peek() {
                let plus = op == "+";
                self.at += 1;
                let w = self.product()?;
                v = if plus { v + w } else { v - w };
            }
            Ok(v)
        }
        fn product(&mut self) -> Result<f64, String> {
            let mut v = self.atom()?;
            while let Some(op @ ("*" | "/")) = self.peek() {
                let times = op == "*";
                self.at += 1;
                let w = self.atom()?;
                v = if times { v * w } else { v / w };
            }
            Ok(v)
        }
        fn atom(&mut self) -> Result<f64, String> {
            let token = self.peek().ok_or("the expression ends too soon")?.to_owned();
            self.at += 1;
            if let Ok(v) = token.parse::<f64>() {
                if matches!(self.peek(), Some("mm" | "deg")) {
                    self.at += 1;
                }
                return Ok(v);
            }
            match token.as_str() {
                "-" => return Ok(-self.atom()?),
                "(" => {
                    let v = self.sum()?;
                    self.expect(")")?;
                    return Ok(v);
                }
                _ => {}
            }
            if !token.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') {
                return Err(format!("unexpected `{token}`"));
            }
            if self.peek() != Some("(") {
                return (self.name)(&token).ok_or_else(|| format!("unknown parameter `{token}`"));
            }
            self.at += 1;
            let mut args = vec![self.sum()?];
            while self.peek() == Some(",") {
                self.at += 1;
                args.push(self.sum()?);
            }
            self.expect(")")?;
            match token.as_str() {
                "min" => Ok(args.into_iter().fold(f64::INFINITY, f64::min)),
                "max" => Ok(args.into_iter().fold(f64::NEG_INFINITY, f64::max)),
                "atan" => Ok(args[0].atan().to_degrees()),
                "sqrt" => Ok(args[0].sqrt()),
                f => Err(format!("unknown function `{f}`")),
            }
        }
    }
    let mut p = Parser { t: tokens, at: 0, name };
    let v = p.sum()?;
    match p.peek() {
        None => Ok(v),
        Some(rest) => Err(format!("unexpected `{rest}`")),
    }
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
    /// The design's user parameters, in the order they were added.
    pub params: Vec<Param>,
    /// The bodies a test gave the shape of a box.
    pub blocks: Vec<Block>,
    /// The face each body is marked to print on: the body, the face's name and the point given.
    pub print_faces: Vec<(String, String, Value)>,
    /// The placement the active component's features are authored through, when one was named.
    pub active_occurrence: Option<u64>,
    /// The run is a dialog's preview: `plugin.preview` answers `{"preview": true}`.
    pub preview: bool,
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
            params: Vec::new(),
            blocks: Vec::new(),
            print_faces: Vec::new(),
            active_occurrence: None,
            preview: false,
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

    /// What the sketch named `name` draws, as [`sketch_pieces`] reads it: none when there is no
    /// such sketch.
    pub fn sketch(&self, name: &str) -> Option<crate::outline::Outline> {
        self.timeline.iter().find(|f| f.kind == "sketch" && f.name == name).map(|f| sketch_pieces(&f.args))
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

    /// A box of the user's own, named `name` (its feature and its body), from `min` to `max` in the
    /// world, in `component` (0: the design itself), after everything there is. Face queries
    /// answer for it.
    pub fn add_block(&mut self, name: &str, component: u64, min: [f64; 3], max: [f64; 3]) -> u64 {
        let id = self.id();
        self.timeline.push(Feat { id, name: name.into(), component, kind: "solid.box".into(), body: Some(name.into()), args: Value::Null, error: None });
        self.blocks.push(Block { name: name.into(), feature: id, min, max });
        id
    }

    /// A component of the user's own in the design, placed once at `matrix` (row by row, as
    /// `occurrence.move` takes one; none: where it was made). Returns the component and its
    /// placement.
    pub fn add_component(&mut self, name: &str, matrix: Option<Vec<f64>>) -> (u64, u64) {
        let (component, occurrence) = (self.id(), self.id());
        self.comps.push(Comp { id: component, name: name.into(), parent: 0, placed: vec![(occurrence, matrix)] });
        (component, occurrence)
    }

    /// A user parameter as the user would add it: an expression and its unit (`"text"`: a text).
    pub fn set_param(&mut self, name: &str, expression: &str, unit: &str) {
        self.params.retain(|p| p.name != name);
        self.params.push(Param { name: name.into(), expression: expression.into(), unit: unit.into(), comment: String::new() });
    }

    /// The value of parameter `name`, or why it has none.
    pub fn param_value(&self, name: &str) -> Result<f64, String> {
        self.param_depth(name, 0)
    }

    fn param_depth(&self, name: &str, depth: u32) -> Result<f64, String> {
        let p = self.params.iter().find(|p| p.name == name).ok_or_else(|| format!("unknown parameter `{name}`"))?;
        if p.unit == "text" {
            return Err(format!("`{name}` is a text"));
        }
        if depth > 32 {
            return Err(format!("`{name}` refers to itself"));
        }
        eval(&p.expression, &|n| self.param_depth(n, depth + 1).ok())
    }

    /// The parameter `name`'s expression.
    pub fn param(&self, name: &str) -> Option<&str> {
        self.params.iter().find(|p| p.name == name).map(|p| p.expression.as_str())
    }

    /// The bodies a world body name stands for: the definition's name, and for a later placement
    /// of its component, the name SolidCraft gives that placement's body, `Body (Comp:2)`.
    fn world_bodies(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for (body, _) in self.bodies() {
            let feat = self.timeline.iter().find(|f| f.body.as_deref() == Some(body.as_str()));
            out.push((body.clone(), body.clone()));
            if let Some(comp) = feat.and_then(|f| self.comps.iter().find(|c| c.id == f.component)) {
                for k in 2..=comp.placed.len() {
                    out.push((format!("{body} ({}:{k})", comp.name), body.clone()));
                }
            }
        }
        out
    }

    fn block(&self, body: &str) -> Option<&Block> {
        self.blocks.iter().find(|b| b.name == body)
    }
}

/// What a sketch added with `timeline.add` draws, from its feature as [`crate::sketch::Sketch`]
/// writes one: each line, arc and circle, and each spline as a smooth curve through its points, in
/// the sketch's own x and y. For a test that checks a plugin's geometry by what it drew, such as
/// how deep in a face a print face's point lies ([`crate::outline::clearance`]).
pub fn sketch_pieces(feature: &Value) -> crate::outline::Outline {
    use crate::outline::Piece;
    let sketch = &feature["sketch"];
    let points: Vec<[f64; 2]> = sketch["points"].as_array().into_iter().flatten().map(|p| [p["pos"][0].as_f64().unwrap_or(f64::NAN), p["pos"][1].as_f64().unwrap_or(f64::NAN)]).collect();
    let at = |v: &Value| v.as_u64().and_then(|i| points.get(i as usize)).copied();
    let mut out = Vec::new();
    for c in sketch["curves"].as_array().into_iter().flatten() {
        let piece = match c["type"].as_str() {
            Some("line") => at(&c["a"]).zip(at(&c["b"])).map(|(a, b)| Piece::Line(vec![a, b])),
            Some("arc") => match (at(&c["c"]), at(&c["a"]), at(&c["b"])) {
                (Some(centre), Some(a), Some(b)) => Some(Piece::Arc { c: centre, a, b }),
                _ => None,
            },
            Some("circle") => at(&c["c"]).zip(c["r"].as_f64()).map(|(centre, r)| Piece::Circle { c: centre, r }),
            Some("spline") => {
                let mut pts: Vec<[f64; 2]> = c["pts"].as_array().into_iter().flatten().filter_map(at).collect();
                if c["periodic"] == json!(true) {
                    pts.pop();
                    Some(Piece::Closed(pts))
                } else {
                    Some(Piece::Fit(pts))
                }
            }
            _ => None,
        };
        out.extend(piece);
    }
    out
}

/// A point given as `[x, y, z]` or `{"point": [x, y, z]}`.
fn point(v: &Value) -> Option<[f64; 3]> {
    let a = v.get("point").unwrap_or(v).as_array()?;
    (a.len() == 3).then(|| [0, 1, 2].map(|i| a[i].as_f64().unwrap_or(f64::NAN)))
}

impl<P> Fake<P> {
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
                // Each component's bodies, by the features that made them.
                let shown = self.bodies();
                let bodies_of = |id: u64| -> Vec<String> {
                    let made_in = |b: &String| self.timeline.iter().any(|f| f.component == id && f.body.as_ref() == Some(b));
                    shown.iter().map(|(b, _)| b.clone()).filter(made_in).collect()
                };
                let mut components = vec![json!({"id": 0, "name": "Untitled", "parent": null, "occurrences": [], "bodies": bodies_of(0)})];
                for c in &self.comps {
                    let placed: Vec<Value> = c
                        .placed
                        .iter()
                        .enumerate()
                        .map(|(k, (id, at))| {
                            let mut o = json!({"id": id, "name": format!("{}:{}", c.name, k + 1), "parent": c.parent, "grounded": false});
                            if let Some(m) = at {
                                // Rows: the images of X, Y and Z, then the origin's.
                                o["transform"] = json!([[m[0], m[4], m[8], 0.0], [m[1], m[5], m[9], 0.0], [m[2], m[6], m[10], 0.0], [m[3], m[7], m[11], 1.0]]);
                            }
                            o
                        })
                        .collect();
                    components.push(json!({"id": c.id, "name": c.name, "parent": c.parent, "occurrences": placed, "bodies": bodies_of(c.id)}));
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
                self.active_occurrence = args.get("occurrence").and_then(Value::as_u64);
                if let Some(o) = self.active_occurrence {
                    assert!(self.comps.iter().any(|c| c.id == self.active && c.placed.iter().any(|(id, _)| *id == o)), "occurrence {o} is not a placement of component {}", self.active);
                }
                Value::Null
            }
            "parameters.list" => {
                let rows: Vec<Value> = self
                    .params
                    .iter()
                    .map(|p| {
                        let (value, error) = match self.param_value(&p.name) {
                            _ if p.unit == "text" => (Value::Null, Value::Null),
                            Ok(v) => (json!(v), Value::Null),
                            Err(e) => (Value::Null, json!(e)),
                        };
                        let mut row = json!({"name": p.name, "expression": p.expression, "unit": p.unit, "value": value, "error": error, "comment": p.comment, "source": "user"});
                        if p.unit == "text" {
                            row["text"] = json!(p.expression);
                        }
                        row
                    })
                    .collect();
                json!({"count": rows.len(), "parameters": rows, "cycles": []})
            }
            "parameters.add" => {
                let name = name.ok_or_else(|| Failure::Command(command.into(), "a parameter needs a name".into()))?;
                if self.params.iter().any(|p| p.name == name) {
                    return fail(format!("there is already a parameter `{name}`"));
                }
                let expression = match &args["expression"] {
                    Value::String(s) => s.clone(),
                    Value::Number(n) => n.to_string(),
                    _ => return fail("a parameter needs an expression".into()),
                };
                let unit = args["unit"].as_str().unwrap_or("mm").to_owned();
                let comment = args["comment"].as_str().unwrap_or_default().to_owned();
                self.params.push(Param { name: name.clone(), expression, unit: unit.clone(), comment });
                if unit != "text" {
                    if let Err(e) = self.param_value(&name) {
                        self.params.pop();
                        return fail(e);
                    }
                }
                json!({"name": name, "unit": unit})
            }
            "parameters.change" => {
                let Some(changes) = args["changes"].as_object() else { return fail("changes must be an object".into()) };
                let before = self.params.clone();
                for (n, e) in changes {
                    let Some(p) = self.params.iter_mut().find(|p| p.name == *n) else {
                        self.params = before;
                        return fail(format!("there is no parameter `{n}`"));
                    };
                    p.expression = e.as_str().map(str::to_owned).unwrap_or_else(|| e.to_string());
                }
                for p in self.params.iter().filter(|p| p.unit != "text") {
                    if let Err(e) = self.param_value(&p.name) {
                        let why = format!("{}: {e}", p.name);
                        self.params = before;
                        return fail(why);
                    }
                }
                json!({"changed": changes, "errors": []})
            }
            "inspect.measure" => {
                let names = self.world_bodies();
                if args["names_only"] == json!(true) {
                    let bodies: Vec<Value> = names.iter().map(|(n, d)| json!({"name": n, "definition": d})).collect();
                    return Ok(json!({"body_count": bodies.len(), "bodies": bodies}));
                }
                let wanted: Option<Vec<&str>> = args.get("bodies").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect());
                let mut bodies = Vec::new();
                for (n, d) in &names {
                    if wanted.as_ref().is_some_and(|w| !w.contains(&n.as_str())) {
                        continue;
                    }
                    let mut b = json!({"name": n, "closed": true});
                    if let Some(block) = self.block(d) {
                        let volume: f64 = (0..3).map(|i| block.max[i] - block.min[i]).product();
                        b["bbox"] = json!({"min": block.min, "max": block.max});
                        b["volume_mm3"] = json!(volume);
                    }
                    bodies.push(b);
                }
                if let Some(missing) = wanted.into_iter().flatten().find(|w| !names.iter().any(|(n, _)| n == w)) {
                    return fail(format!("no body `{missing}`"));
                }
                json!({"body_count": bodies.len(), "bodies": bodies})
            }
            "model.faces" => {
                let body = args["body"].as_str().unwrap_or_default();
                let Some(block) = self.block(body) else { return fail(format!("no body `{body}` the fake knows the faces of")) };
                let faces: Vec<Value> = block
                    .faces()
                    .into_iter()
                    .enumerate()
                    .map(|(index, (name, n, axis, at))| {
                        let mut centre = [0, 1, 2].map(|i| (block.min[i] + block.max[i]) / 2.0);
                        centre[axis] = at;
                        json!({"index": index, "name": name, "exact": true, "centroid": centre, "point": centre, "plane_normal": n})
                    })
                    .collect();
                json!({"body": body, "faces": faces})
            }
            "model.mesh" => {
                let body = args["body"].as_str().unwrap_or_default();
                match self.block(body) {
                    Some(block) => block.mesh(),
                    None => return fail(format!("no body `{body}` the fake knows the mesh of")),
                }
            }
            "inspect.classify_points" => {
                let body = args["body"].as_str().unwrap_or_default();
                let Some(block) = self.block(body) else { return fail(format!("no body `{body}`")) };
                let points: Vec<[f64; 3]> = args["points"].as_array().into_iter().flatten().filter_map(point).collect();
                assert!((1..=256).contains(&points.len()), "classify_points takes 1 to 256 points, not {}", points.len());
                let face = match &args["face"] {
                    Value::String(s) => Some(s.clone()),
                    v => point(v).and_then(|p| block.face_at(p)),
                };
                let results: Vec<Value> = points.iter().map(|p| block.classify(*p, face.as_deref())).collect();
                json!({"body": body, "results": results})
            }
            "body.print_faces" => {
                let wanted: Vec<String> = match &args["bodies"] {
                    Value::String(s) => vec![s.clone()],
                    Value::Array(a) => a.iter().filter_map(Value::as_str).map(str::to_owned).collect(),
                    _ => self.bodies().into_iter().map(|(b, _)| b).collect(),
                };
                let bodies: Vec<Value> = wanted
                    .iter()
                    .map(|b| match self.print_faces.iter().find(|(body, _, _)| body == b) {
                        Some((_, face, _)) => json!({"body": b, "status": "set", "face": face}),
                        None => json!({"body": b, "status": "none"}),
                    })
                    .collect();
                let all_set = !bodies.is_empty() && bodies.iter().all(|b| b["status"] == "set");
                json!({"bodies": bodies, "all_set": all_set})
            }
            "body.print_face" => {
                let body = args["body"].as_str().unwrap_or_default().to_owned();
                if !self.bodies().iter().any(|(b, _)| *b == body) {
                    return fail(format!("there is no body called `{body}`"));
                }
                self.print_faces.retain(|(b, _, _)| *b != body);
                let Some(p) = point(&args["point"]) else { return Ok(json!({"body": body})) };
                let face = match self.block(&body) {
                    Some(block) => match block.face_at(p) {
                        Some(face) => face,
                        None => return fail(format!("{p:?} is on no face of `{body}`")),
                    },
                    None => "print face".to_owned(),
                };
                self.print_faces.push((body.clone(), face.clone(), args["point"].clone()));
                json!({"body": body, "face": face})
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
                // A sketch of the design itself names no component; one in a component names it.
                let component = args["feature"]["component"].as_u64().unwrap_or_else(|| {
                    assert_eq!(self.active, 0, "the sketch `{name}` names no component while component {} is active", self.active);
                    0
                });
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
                // A body keeps its print face under its new name.
                self.print_faces.iter_mut().filter(|(b, _, _)| *b == from).for_each(|(b, _, _)| *b = to.clone());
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
            "plugin.preview" => json!({"preview": self.preview}),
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

    #[test]
    fn a_sketch_reads_back_as_the_pieces_it_was_drawn_from() {
        use crate::outline::{clearance, polygon, Piece};
        use crate::sketch::{Plane, Sketch};
        let quarter = Piece::Arc { c: [0.0, 0.0], a: [2.0, 0.0], b: [0.0, 2.0] };
        let drawn = vec![polygon(&[[0.0, 0.0], [10.0, 0.0], [10.0, 6.0], [0.0, 6.0]]), Piece::Circle { c: [3.0, 3.0], r: 1.0 }, quarter, Piece::Fit(vec![[0.0, 8.0], [1.0, 9.0], [2.0, 8.5]])];
        let mut h = Fake::<Plates>::default();
        h.run("timeline.add", json!({"feature": Sketch::of("Plate profile", Plane::Across(0.0), &drawn).feature(0)})).unwrap();
        let read = h.sketch("Plate profile").unwrap();
        // Four lines for the polygon, the circle, the arc and the curve.
        assert_eq!(read.len(), 7);
        assert_eq!(read[4], drawn[1]);
        assert_eq!(read[5], drawn[2]);
        assert_eq!(read[6], drawn[3]);
        assert!((clearance(&read[..5], [5.0, 3.0]) - 1.0).abs() < 1e-3);
        assert!(h.sketch("Lid profile").is_none());
    }

    /// A plugin that reads the settings and asks whether it previews.
    struct Reader;

    impl Plugin for Reader {
        const COMMANDS: &'static [&'static str] = &["parameters.list", "plugin.preview"];
    }

    #[test]
    fn the_settings_and_the_preview_are_what_the_test_sets() {
        let mut h = Fake::<Reader>::default();
        // No parameters: the defaults, 1/10 and a P2S.
        assert_eq!(crate::settings::read(&mut h).unwrap(), crate::settings::Settings::default());
        assert_eq!(h.run("plugin.preview", json!({})).unwrap(), json!({"preview": false}));
        h.set_param("omi_scale", "24", "");
        h.set_param("print_hole_comp", "0.1 mm", "mm");
        h.set_param("print_material", "PLA", "text");
        h.set_param("omi_scale", "16", "");
        let s = crate::settings::read(&mut h).unwrap();
        assert_eq!((s.scale.n, s.printer.hole_comp, s.printer.material.as_str()), (16.0, 0.1, "PLA"));
        assert_eq!(s.found, ["omi_scale", "print_hole_comp", "print_material"]);
        h.preview = true;
        assert_eq!(h.run("plugin.preview", json!({})).unwrap(), json!({"preview": true}));
    }

    #[test]
    #[should_panic(expected = "joint.drive is not in the manifest's commands")]
    fn a_command_the_manifest_does_not_list_fails_the_test() {
        let _ = Fake::<Plates>::default().run("joint.drive", json!({"joint": 1, "value": 10}));
    }

    /// A plugin that reads and writes the design's parameters and asks about its bodies.
    struct Holes;

    impl Plugin for Holes {
        const COMMANDS: &'static [&'static str] = &[
            "body.print_face",
            "body.print_faces",
            "component.list",
            "inspect.classify_points",
            "inspect.measure",
            "model.faces",
            "occurrence.copy",
            "parameters.add",
            "parameters.change",
            "parameters.list",
        ];
    }

    #[test]
    fn expressions_work_out_as_solidcraft_works_them_out() {
        let names = |n: &str| match n {
            "print_line" => Some(0.42),
            "print_layer" => Some(0.2),
            _ => None,
        };
        assert_eq!(eval("0.4 mm", &names), Ok(0.4));
        assert_eq!(eval("2 * print_layer", &names), Ok(0.4));
        let overhang = eval("max(35 deg, min(75 deg, atan(0.5 * print_line / print_layer)))", &names).unwrap();
        assert!((overhang - 1.05f64.atan().to_degrees()).abs() < 1e-12);
        assert_eq!(eval("-(1 + 2) * 3 - 4 / 2", &names), Ok(-11.0));
        assert!(eval("2 * nozzle", &names).unwrap_err().contains("unknown parameter `nozzle`"));
        assert!(eval("2 *", &names).is_err() && eval("2 3", &names).is_err() && eval("cos(2)", &names).is_err());
    }

    #[test]
    fn parameters_are_added_changed_and_listed_with_their_values() {
        let mut h = Fake::<Holes>::default();
        h.run("parameters.add", json!({"name": "print_layer", "expression": "0.2 mm", "unit": "mm"})).unwrap();
        h.run("parameters.add", json!({"name": "print_gap_z", "expression": "2 * print_layer", "unit": "mm"})).unwrap();
        h.run("parameters.add", json!({"name": "print_material", "expression": "PETG", "unit": "text"})).unwrap();
        // A rule that reads a parameter the design lacks is refused, as is a name taken.
        assert!(h.run("parameters.add", json!({"name": "print_line", "expression": "1.05 * print_nozzle", "unit": "mm"})).is_err());
        assert!(h.run("parameters.add", json!({"name": "print_layer", "expression": "0.3 mm", "unit": "mm"})).is_err());
        h.run("parameters.change", json!({"changes": {"print_layer": "0.3 mm", "print_material": "PLA"}})).unwrap();
        assert!(h.run("parameters.change", json!({"changes": {"print_nozzle": "0.4 mm"}})).is_err());
        let list = h.run("parameters.list", json!({"filter": "user"})).unwrap();
        let rows = list["parameters"].as_array().unwrap();
        assert_eq!(rows.len(), 3);
        assert!((rows[1]["value"].as_f64().unwrap() - 0.6).abs() < 1e-12, "the rule follows the layer");
        assert_eq!((rows[2]["text"].clone(), rows[2]["value"].clone()), (json!("PLA"), Value::Null));
        // A change that breaks a rule is refused and changes nothing.
        h.set_param("print_bad", "2 * print_layer", "mm");
        h.params.retain(|p| p.name != "print_layer");
        assert!(h.param_value("print_bad").is_err());
        let list = h.run("parameters.list", json!({})).unwrap();
        assert!(list["parameters"].as_array().unwrap().iter().any(|r| r["name"] == "print_bad" && r["value"].is_null() && r["error"].is_string()));
    }

    #[test]
    fn a_box_answers_for_its_faces_its_points_and_its_size() {
        let mut h = Fake::<Holes>::default();
        let id = h.add_block("Plate", 0, [0.0, 0.0, 0.0], [60.0, 40.0, 12.0]);
        let faces = h.run("model.faces", json!({"body": "Plate"})).unwrap();
        let names: Vec<&str> = faces["faces"].as_array().unwrap().iter().map(|f| f["name"].as_str().unwrap()).collect();
        assert_eq!(names, [format!("F{id}:+z"), format!("F{id}:+y"), format!("F{id}:-x"), format!("F{id}:-y"), format!("F{id}:+x"), format!("F{id}:-z")]);
        assert_eq!(faces["faces"][5]["plane_normal"], json!([0.0, 0.0, -1.0]));
        let c = h.run("inspect.classify_points", json!({"body": "Plate", "points": [[10, 10, 12], [10, 10, 0], [0, 10, 6], [10, 10, 6], [10, 10, 20]]})).unwrap();
        let classes: Vec<&str> = c["results"].as_array().unwrap().iter().map(|r| r["class"].as_str().unwrap()).collect();
        assert_eq!(classes, ["on", "on", "on", "inside", "outside"]);
        assert_eq!(c["results"][0]["normal"], json!([0.0, 0.0, 1.0]));
        assert_eq!(c["results"][2]["normal"], json!([-1.0, 0.0, 0.0]));
        // On an edge, the face asked for gives the normal.
        let edge = h.run("inspect.classify_points", json!({"body": "Plate", "points": [[0, 10, 12]], "face": [0, 10, 6]})).unwrap();
        assert_eq!(edge["results"][0]["normal"], json!([-1.0, 0.0, 0.0]));
        let m = h.run("inspect.measure", json!({"bodies": ["Plate"]})).unwrap();
        assert_eq!((m["bodies"][0]["bbox"]["max"].clone(), m["bodies"][0]["volume_mm3"].clone()), (json!([60.0, 40.0, 12.0]), json!(28800.0)));
        assert!(h.run("inspect.measure", json!({"bodies": ["Lid"]})).is_err());
    }

    #[test]
    fn print_faces_are_marked_and_reported() {
        let mut h = Fake::<Holes>::default();
        let id = h.add_block("Plate", 0, [0.0, 0.0, 0.0], [60.0, 40.0, 12.0]);
        assert_eq!(h.run("body.print_faces", json!({"bodies": "Plate"})).unwrap()["bodies"][0]["status"], json!("none"));
        let marked = h.run("body.print_face", json!({"body": "Plate", "point": [30, 20, 12]})).unwrap();
        assert_eq!(marked["face"], json!(format!("F{id}:+z")));
        let report = h.run("body.print_faces", json!({"bodies": ["Plate"]})).unwrap();
        assert_eq!((report["bodies"][0]["status"].clone(), report["all_set"].clone()), (json!("set"), json!(true)));
        // Cleared without a point.
        h.run("body.print_face", json!({"body": "Plate"})).unwrap();
        assert!(h.print_faces.is_empty());
        assert!(h.run("body.print_face", json!({"body": "Plate", "point": [30, 20, 6]})).is_err(), "inside, on no face");
    }

    #[test]
    fn a_component_placed_twice_names_its_second_body_after_the_placement() {
        let mut h = Fake::<Holes>::default();
        let (bracket, _) = h.add_component("Bracket", None);
        h.add_block("Bracket", bracket, [0.0, 0.0, 0.0], [40.0, 20.0, 10.0]);
        h.run("occurrence.copy", json!({"component": bracket})).unwrap();
        let names = h.run("inspect.measure", json!({"names_only": true})).unwrap();
        assert_eq!(names["bodies"], json!([{"name": "Bracket", "definition": "Bracket"}, {"name": "Bracket (Bracket:2)", "definition": "Bracket"}]));
        let list = h.run("component.list", json!({"compact": true, "bodies": true})).unwrap();
        assert_eq!(list["components"][1]["bodies"], json!(["Bracket"]));
        assert_eq!(list["components"][1]["occurrences"][1]["name"], json!("Bracket:2"));
        assert_eq!(list["components"][0]["bodies"], json!([]));
    }

    /// A plugin that marks print faces and renames bodies.
    struct Renamer;

    impl Plugin for Renamer {
        const COMMANDS: &'static [&'static str] = &["body.print_face", "body.rename", "solid.extrude"];
    }

    #[test]
    fn a_body_has_one_print_face_and_keeps_it_when_renamed() {
        let mut h = Fake::<Renamer>::default();
        // Only a body there is takes one: the last marked.
        assert!(h.run("body.print_face", json!({"body": "Plate", "point": [1, 2, 0]})).is_err());
        h.run("solid.extrude", json!({"operation": "new", "name": "Plate", "body_name": "Plate"})).unwrap();
        h.run("body.print_face", json!({"body": "Plate", "point": [1, 2, 0]})).unwrap();
        h.run("body.print_face", json!({"body": "Plate", "point": [1, 3, 0]})).unwrap();
        h.run("body.rename", json!({"body": "Plate", "name": "Lid"})).unwrap();
        assert_eq!(h.print_faces, [("Lid".to_string(), "print face".to_string(), json!([1, 3, 0]))]);
    }
}
