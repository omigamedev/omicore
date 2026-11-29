//! One run's commands: parts as components, their sketches and features, where they go, and the
//! joints that make them turn together.
//!
//! Every part is a component of its own, drawn about the component's origin with the part's axis
//! along +Z. Where the part goes in the design is the placement of its component, made once the
//! parts are built, so the drawing never has to work in a turned or shifted frame, and the user
//! can move, pattern or join a gear as any other component.

use crate::sketch::Sketch;
use crate::{Failure, Host};
use serde_json::{json, Value};

pub type V3 = [f64; 3];

/// Where a part's own axes and origin go: a rigid placement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: V3,
    pub y: V3,
    pub z: V3,
    pub at: V3,
}

impl Place {
    pub const HOME: Place = Place { x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0], z: [0.0, 0.0, 1.0], at: [0.0, 0.0, 0.0] };

    pub fn shift(at: V3) -> Place {
        Place { at, ..Place::HOME }
    }

    /// A turn about the Z axis, radians.
    pub fn about_z(a: f64) -> Place {
        let (s, c) = a.sin_cos();
        Place { x: [c, s, 0.0], y: [-s, c, 0.0], ..Place::HOME }
    }

    pub fn about_x(a: f64) -> Place {
        let (s, c) = a.sin_cos();
        Place { y: [0.0, c, s], z: [0.0, -s, c], ..Place::HOME }
    }

    pub fn about_y(a: f64) -> Place {
        let (s, c) = a.sin_cos();
        Place { x: [c, 0.0, -s], z: [s, 0.0, c], ..Place::HOME }
    }

    /// The placement that lays a part drawn on XY onto the origin plane `plane`, its axis along
    /// that plane's normal: XY as it is, XZ with its axis along +Y, YZ with its axis along +X.
    /// The part's X and Y follow the plane's sketch axes (XZ: +X and -Z; YZ: +Y and +Z).
    pub fn on_plane(plane: &str) -> Place {
        match plane {
            "XZ" => Place { x: [1.0, 0.0, 0.0], y: [0.0, 0.0, -1.0], z: [0.0, 1.0, 0.0], at: [0.0; 3] },
            "YZ" => Place { x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0], z: [1.0, 0.0, 0.0], at: [0.0; 3] },
            _ => Place::HOME,
        }
    }

    /// Where this placement takes the point `p` of the part.
    pub fn point(&self, p: V3) -> V3 {
        [0, 1, 2].map(|i| self.at[i] + p[0] * self.x[i] + p[1] * self.y[i] + p[2] * self.z[i])
    }

    fn dir(&self, d: V3) -> V3 {
        [0, 1, 2].map(|i| d[0] * self.x[i] + d[1] * self.y[i] + d[2] * self.z[i])
    }

    /// Where this placement turns the direction `d` of the part: its axes, without the shift.
    pub fn direction(&self, d: V3) -> V3 {
        self.dir(d)
    }

    /// A placement as `component.list` gives an occurrence's `transform`: four rows, the images of
    /// the part's X, Y and Z and then of its origin, each with a fourth number. `None` for one that
    /// is not that.
    pub fn from_transform(t: &Value) -> Option<Place> {
        let row = |i: usize| -> Option<V3> {
            let r = t.get(i)?.as_array()?;
            Some([r.first()?.as_f64()?, r.get(1)?.as_f64()?, r.get(2)?.as_f64()?])
        };
        Some(Place { x: row(0)?, y: row(1)?, z: row(2)?, at: row(3)? })
    }

    /// This placement, then `outer`: the part is placed by `self` in a frame that `outer` places.
    pub fn then(&self, outer: &Place) -> Place {
        Place { x: outer.dir(self.x), y: outer.dir(self.y), z: outer.dir(self.z), at: outer.point(self.at) }
    }

    /// The placement that undoes this one.
    pub fn inverse(&self) -> Place {
        let dot = |a: V3, b: V3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        Place {
            x: [self.x[0], self.y[0], self.z[0]],
            y: [self.x[1], self.y[1], self.z[1]],
            z: [self.x[2], self.y[2], self.z[2]],
            at: [-dot(self.x, self.at), -dot(self.y, self.at), -dot(self.z, self.at)],
        }
    }

    pub fn is_home(&self) -> bool {
        let near = |a: V3, b: V3| (0..3).all(|i| (a[i] - b[i]).abs() < 1e-12);
        near(self.x, Place::HOME.x) && near(self.y, Place::HOME.y) && near(self.z, Place::HOME.z) && near(self.at, Place::HOME.at)
    }

    /// The placement as `occurrence.move` takes one: a row-major 3 x 4 matrix, whose columns are
    /// the images of the part's X, Y and Z and its origin.
    pub fn matrix(&self) -> Vec<f64> {
        let tidy = |v: f64| if v.abs() < 1e-15 { 0.0 } else { (v * 1e12).round() / 1e12 };
        (0..3).flat_map(|i| [self.x[i], self.y[i], self.z[i], self.at[i]]).map(tidy).collect()
    }
}

/// A part of the run: a component holding one body.
#[derive(Clone, Debug)]
pub struct Part {
    pub name: String,
    pub component: u64,
    pub occurrence: u64,
    pub body: String,
    /// Where it goes, in the set's own frame (the run's plane is applied on top).
    pub place: Place,
}

/// How a part moves, for its joint.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Motion {
    /// Turns about its own Z axis.
    Turn,
    /// Slides along its own X axis.
    Slide,
    /// Held where it is.
    Fixed,
}

#[derive(Clone, Debug)]
struct Joint {
    part: usize,
    motion: Motion,
    /// The part it is joined to; none: the design itself.
    on: Option<usize>,
}

/// A coupling of two joints.
#[derive(Clone, Debug)]
enum Link {
    /// `b` turns `ra / rb` as far as `a`, the other way (the same way with `internal`).
    Gear { a: usize, b: usize, ra: f64, rb: f64, internal: bool, reverse: bool },
    /// The rack `b` travels `radius` times the turn of the pinion `a`.
    Rack { a: usize, b: usize, radius: f64, reverse: bool },
}

/// Every name a run gives (components, sketches, features, bodies) is one of the stems it was
/// started with plus a common suffix: `""`, else `" (2)"`, `" (3)"`… the first that no name in the
/// design already is or starts with (and a space). SolidCraft refuses a second feature of the same
/// name, and a body named as another gets a default name instead.
pub struct Run<'h> {
    host: &'h mut dyn Host,
    suffix: String,
    /// The component that was active when the run started, where the parts go (0: the design).
    home: u64,
    /// Where that component lies in the design. A part is built where its new component is made,
    /// at home's origin, so this takes a point of the part being built to the design's own
    /// coordinates, which picks, print faces and pattern axes are given in.
    home_place: Place,
    /// The component made active again when the run finishes: `home`, unless
    /// [`Run::start_in_design`] put the parts in the design instead of the component that was active.
    back: u64,
    /// The placement every part gets on top of its own: the run's plane.
    frame: Place,
    parts: Vec<Part>,
    open: Option<usize>,
    sketches: Vec<Value>,
    joints: Vec<Joint>,
    links: Vec<Link>,
}

/// The suffix that keeps every name a run gives free (see [`Run`]), from the names of the design's
/// features, sketches, bodies and components, and the component active when the run starts (0: the
/// design itself). Two host calls: `document.inspect` and `component.list`.
pub fn free_suffix(host: &mut dyn Host, stems: &[String]) -> Result<(String, u64), Failure> {
    let (suffix, components) = suffix_and_components(host, stems)?;
    Ok((suffix, components.get("active").and_then(Value::as_u64).unwrap_or(0)))
}

/// The free suffix, and `component.list`'s reply it was found with.
fn suffix_and_components(host: &mut dyn Host, stems: &[String]) -> Result<(String, Value), Failure> {
    let design = host.run("document.inspect", json!({"measure": false, "timeline": "summary", "bodies": "names"}))?;
    let components = host.run("component.list", json!({"compact": true}))?;
    let mut taken = names_in(&design);
    taken.extend(components.get("components").and_then(Value::as_array).into_iter().flatten().filter_map(|c| c.get("name")?.as_str()).map(str::to_lowercase));
    Ok((unique_suffix(&taken, stems), components))
}

impl<'h> Run<'h> {
    pub fn start(host: &'h mut dyn Host, stems: &[String], plane: &str) -> Result<Self, Failure> {
        let (suffix, components) = suffix_and_components(host, stems)?;
        let home = components.get("active").and_then(Value::as_u64).unwrap_or(0);
        let home_place = placement_of(&components, home);
        Ok(Run { host, suffix, home, home_place, back: home, frame: Place::on_plane(plane), parts: Vec::new(), open: None, sketches: Vec::new(), joints: Vec::new(), links: Vec::new() })
    }

    /// Starts a run whose parts go into the design itself, whatever component is active; that
    /// component is active again when the run finishes. For parts whose features pick their own
    /// edges and faces by points, such as chamfers and print faces: SolidCraft 0.51.2 authors
    /// features in a component placed away from the origin inconsistently, and a chamfer picked
    /// there fails the run. One more host call when a component is active.
    pub fn start_in_design(host: &'h mut dyn Host, stems: &[String], plane: &str) -> Result<Self, Failure> {
        let mut run = Run::start(host, stems, plane)?;
        if run.home != 0 {
            run.host.run("component.activate", json!({"component": "root"}))?;
            run.home = 0;
            // Parts are now built at the design's own origin.
            run.home_place = Place::HOME;
        }
        Ok(run)
    }

    /// Where the point `p` of the part being built lies in the design: what a pick (an edge or a
    /// face at a point), a print face or a pattern's axis is given as. Parts are built at the
    /// origin of the component the run started in, until [`Run::finish`] places them.
    pub fn world(&self, p: V3) -> V3 {
        self.home_place.point(p)
    }

    /// The direction `d` of the part being built, in the design.
    pub fn world_direction(&self, d: V3) -> V3 {
        self.home_place.direction(d)
    }

    /// The axis of the part being built (its own Z, through its origin) as a pattern takes an axis:
    /// `{origin, dir}` in the design's coordinates.
    pub fn axis(&self) -> Value {
        json!({"origin": self.world([0.0; 3]), "dir": self.world_direction([0.0, 0.0, 1.0])})
    }

    /// Marks the face the part being built prints on (`body.print_face`): the flat face of its body
    /// through `p`, a point of the part's own frame as it is drawn before [`Run::finish`] places
    /// it, sent in the design's coordinates ([`Run::world`]). An STL or 3MF export that lays bodies
    /// on their print faces then lays the part on it, face down. The plugin lists
    /// `body.print_face` in its manifest.
    pub fn print_face(&mut self, p: V3) -> Result<(), Failure> {
        let body = self.body();
        let at = self.world(p).map(|v| (v * 1e6).round() / 1e6 + 0.0);
        self.host.run("body.print_face", json!({"body": body, "point": at}))?;
        Ok(())
    }

    /// `stem` with this run's suffix.
    pub fn name(&self, stem: &str) -> String {
        format!("{stem}{}", self.suffix)
    }

    pub fn progress(&mut self, fraction: f32, message: &str) {
        self.host.progress(fraction, message);
    }

    pub fn check_cancel(&mut self) -> Result<(), Failure> {
        if self.host.cancelled() {
            Err(Failure::Cancelled)
        } else {
            Ok(())
        }
    }

    /// Starts a part named `stem` (with the run's suffix): a new component, made active, so the
    /// features that follow are its own. Returns the part's index and its name.
    pub fn part(&mut self, stem: &str) -> Result<(usize, String), Failure> {
        self.check_cancel()?;
        let name = self.name(stem);
        // Every part goes into the component the run started in, not into the part made before it,
        // which is the active one by now.
        let made = self.host.run("component.create", json!({"name": name, "parent": self.home, "grounded": false}))?;
        let id = |key: &str| made.get(key).and_then(Value::as_u64).ok_or_else(|| Failure::Command("component.create".into(), format!("its reply has no {key}")));
        self.parts.push(Part { name: name.clone(), component: id("component")?, occurrence: id("occurrence")?, body: name.clone(), place: Place::HOME });
        self.open = Some(self.parts.len() - 1);
        Ok((self.parts.len() - 1, name))
    }

    /// Adds `sketch` to the part being built. Returns its reference for later commands.
    pub fn sketch(&mut self, sketch: &Sketch) -> Result<Value, Failure> {
        let component = self.open.map_or(self.home, |i| self.parts[i].component);
        let reply = self.host.run("timeline.add", json!({"feature": sketch.feature(component)}))?;
        if let Some(e) = reply.get("error").filter(|e| !e.is_null()) {
            return Err(Failure::Command("timeline.add".into(), format!("the sketch {} could not be added: {e}", sketch.name)));
        }
        let id = reply.get("feature").filter(|f| f.is_u64()).cloned().unwrap_or_else(|| json!(sketch.name));
        self.sketches.push(id.clone());
        Ok(id)
    }

    /// Runs a feature command in the part being built. A feature that makes a body (`operation:
    /// new` with a `body_name`) names the part's body: the name SolidCraft's reply gives, else the
    /// one asked for.
    pub fn feature(&mut self, command: &str, args: Value) -> Result<String, Failure> {
        let wanted = args.get("body_name").and_then(Value::as_str).map(str::to_owned);
        let reply = self.host.run(command, args)?;
        let made = reply.get("created_bodies").and_then(Value::as_array).and_then(|b| b.first()).and_then(Value::as_str).map(str::to_owned);
        let body = made.or(wanted);
        if let (Some(i), Some(body)) = (self.open, &body) {
            self.parts[i].body = body.clone();
        }
        self.check_cancel()?;
        Ok(body.unwrap_or_else(|| self.open.map(|i| self.parts[i].body.clone()).unwrap_or_default()))
    }

    /// The body of the part being built.
    pub fn body(&self) -> String {
        self.open.map(|i| self.parts[i].body.clone()).unwrap_or_default()
    }

    /// Whether this run is a form's live preview (`plugin.preview`), whose result is thrown away:
    /// a part can leave out detail the preview does not show, such as small chamfers. The plugin
    /// lists `plugin.preview` in its manifest.
    pub fn preview(&mut self) -> Result<bool, Failure> {
        let reply = self.host.run("plugin.preview", json!({}))?;
        Ok(reply.get("preview").and_then(Value::as_bool).unwrap_or(false))
    }

    /// Where part `part` goes, in the set's frame.
    pub fn place(&mut self, part: usize, place: Place) {
        self.parts[part].place = place;
    }

    /// Another placement of part `part`'s component: the same part again, such as one more planet.
    /// Returns the copy's index.
    pub fn again(&mut self, part: usize, place: Place) -> Result<usize, Failure> {
        let source = self.parts[part].clone();
        let made = self.host.run("occurrence.copy", json!({"component": source.component}))?;
        let occurrence = made.get("occurrence").and_then(Value::as_u64).ok_or_else(|| Failure::Command("occurrence.copy".into(), "its reply has no occurrence".into()))?;
        self.parts.push(Part { occurrence, place, ..source });
        Ok(self.parts.len() - 1)
    }

    /// Part `part` turns about its axis.
    pub fn turns(&mut self, part: usize) {
        self.joints.push(Joint { part, motion: Motion::Turn, on: None });
    }

    /// Part `part` turns about its axis on part `on`, which carries it: a planet on its carrier.
    pub fn turns_on(&mut self, part: usize, on: usize) {
        self.joints.push(Joint { part, motion: Motion::Turn, on: Some(on) });
    }

    /// Part `part` slides along its own X.
    pub fn slides(&mut self, part: usize) {
        self.joints.push(Joint { part, motion: Motion::Slide, on: None });
    }

    /// Part `part` stays where it is: a housing.
    pub fn fixed(&mut self, part: usize) {
        self.joints.push(Joint { part, motion: Motion::Fixed, on: None });
    }

    /// Part `part` is held where it is on part `on`, and goes where `on` goes: a tire on its rim.
    pub fn fixed_on(&mut self, part: usize, on: usize) {
        self.joints.push(Joint { part, motion: Motion::Fixed, on: Some(on) });
    }

    /// Parts `a` and `b`, both turning, are geared: `b` turns `ra / rb` as far as `a`.
    pub fn geared(&mut self, a: usize, b: usize, ra: f64, rb: f64, internal: bool, reverse: bool) {
        self.links.push(Link::Gear { a, b, ra, rb, internal, reverse });
    }

    /// The pinion `a` (turning) drives the rack `b` (sliding) at pitch radius `radius`.
    pub fn racked(&mut self, a: usize, b: usize, radius: f64, reverse: bool) {
        self.links.push(Link::Rack { a, b, radius, reverse });
    }

    pub fn parts(&self) -> &[Part] {
        &self.parts
    }

    /// Ends the run: the design's active component is the one it was, every part goes to its
    /// place, the joints and their couplings are made, and the sketches are hidden. Adds the
    /// parts' names to `out` as `components`, and `joints` when it made any.
    pub fn finish(mut self, out: &mut Value) -> Result<(), Failure> {
        if self.open.take().is_some() {
            self.host.run("component.activate", json!({"component": component_arg(self.home)}))?;
        }
        for part in &self.parts {
            let place = part.place.then(&self.frame);
            if !place.is_home() {
                self.host.run("occurrence.move", json!({"occurrence": part.occurrence, "to_matrix": place.matrix()}))?;
            }
        }
        let mut names: Vec<Option<String>> = vec![None; self.parts.len()];
        // Joints hold a part to the design itself, so they are made only for parts placed in it.
        if self.home == 0 {
            for joint in &self.joints {
                let part = &self.parts[joint.part];
                let (kind, word) = match joint.motion {
                    Motion::Turn => ("revolute", "axis"),
                    Motion::Slide => ("slider", "slide"),
                    Motion::Fixed => ("rigid", "mount"),
                };
                let name = format!("{} {word}", part.name);
                let name = if names.iter().flatten().any(|n| *n == name) { format!("{name} {}", joint.part + 1) } else { name };
                let held_to = joint.on.map_or(0, |i| self.parts[i].occurrence);
                let mut args = json!({"type": kind, "a": held_to, "b": part.occurrence, "name": name, "quiet": true});
                if joint.motion == Motion::Slide {
                    // A slider runs along its frame's z: the rack's own X.
                    let place = part.place.then(&self.frame);
                    args["at"] = json!({"occurrence": part.occurrence, "point": place.at, "z": place.x});
                }
                self.host.run("joint.as_built", args)?;
                names[joint.part] = Some(name);
            }
            for link in &self.links {
                let joint = |i: usize| names[i].clone().ok_or_else(|| Failure::Command("joint.gear".into(), "a coupled part has no joint".into()));
                match *link {
                    Link::Gear { a, b, ra, rb, internal, reverse } => {
                        self.host.run("joint.gear", json!({"a": joint(a)?, "b": joint(b)?, "ra": ra, "rb": rb, "internal": internal, "reverse": reverse}))?;
                    }
                    Link::Rack { a, b, radius, reverse } => {
                        self.host.run("joint.rack_pinion", json!({"a": joint(a)?, "b": joint(b)?, "radius": radius, "reverse": reverse}))?;
                    }
                }
            }
        }
        if !self.sketches.is_empty() {
            self.host.run("browser.visibility", json!({"visible": false, "items": self.sketches}))?;
        }
        if self.back != self.home {
            self.host.run("component.activate", json!({"component": component_arg(self.back)}))?;
        }
        let mut components: Vec<&str> = Vec::new();
        for part in &self.parts {
            if !components.contains(&part.name.as_str()) {
                components.push(&part.name);
            }
        }
        out["components"] = json!(components);
        let joints: Vec<&String> = names.iter().flatten().collect();
        if !joints.is_empty() {
            out["joints"] = json!(joints);
            out["motion_note"] = json!("each gear turns on a revolute joint to the design; drive the first joint (Assemble > Drive Joints) and the others follow");
        } else if !self.joints.is_empty() {
            out["motion_note"] = json!("no joints were made: the parts went into the active component, and joints hold a part to the design itself");
        }
        self.host.progress(1.0, "done");
        Ok(())
    }
}

/// Where component `id` lies in the design, from `component.list`'s reply: its first placement,
/// inside its parent's first placement, and so on up to the design itself (0). A placement without
/// a transform is where it was made; a component the reply lacks ends the chain.
fn placement_of(list: &Value, id: u64) -> Place {
    let components = list.get("components").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    let mut place = Place::HOME;
    let mut at = id;
    // A component's parents end at the design; the bound only stops a reply that loops.
    for _ in 0..64 {
        if at == 0 {
            break;
        }
        let Some(c) = components.iter().find(|c| c.get("id").and_then(Value::as_u64) == Some(at)) else { break };
        let occurrence = c.get("occurrences").and_then(|o| o.get(0));
        if let Some(t) = occurrence.and_then(|o| o.get("transform")).and_then(Place::from_transform) {
            place = place.then(&t);
        }
        at = c.get("parent").and_then(Value::as_u64).unwrap_or(0);
    }
    place
}

/// How `component.activate` names component `id`: the design itself is `"root"`.
fn component_arg(id: u64) -> Value {
    if id == 0 {
        json!("root")
    } else {
        json!(id)
    }
}

/// Every feature, sketch and body name in `document.inspect`'s reply, in lower case.
fn names_in(design: &Value) -> Vec<String> {
    let mut names = Vec::new();
    for key in ["timeline", "sketches", "bodies"] {
        for item in design.get(key).and_then(Value::as_array).into_iter().flatten() {
            if let Some(name) = item.as_str().or_else(|| item.get("name").and_then(Value::as_str)) {
                names.push(name.to_lowercase());
            }
        }
    }
    names
}

/// The first of `""`, `" (2)"`, `" (3)"`… for which no name in `taken` is a stem plus the suffix,
/// or starts with one and a space. A name with a number of its own, `stem (2) profile`, belongs to
/// that number and leaves the plain stem free.
fn unique_suffix(taken: &[String], stems: &[String]) -> String {
    let numbered = |rest: &str| rest.strip_prefix(" (").and_then(|r| r.split_once(')')).is_some_and(|(n, after)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) && (after.is_empty() || after.starts_with(' ')));
    let clashes = |suffix: &str| {
        stems.iter().any(|stem| {
            let name = format!("{stem}{suffix}").to_lowercase();
            taken.iter().any(|t| t.strip_prefix(name.as_str()).is_some_and(|rest| rest.is_empty() || rest.starts_with(' ') && !(suffix.is_empty() && numbered(rest))))
        })
    };
    // A name taken clashes with `""` and with at most one numbered suffix per stem, so only
    // finitely many suffixes clash and the search ends.
    (1u64..).map(|n| if n == 1 { String::new() } else { format!(" ({n})") }).find(|s| !clashes(s)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::FRAC_PI_2;

    fn near(a: V3, b: V3) -> bool {
        (0..3).all(|i| (a[i] - b[i]).abs() < 1e-12)
    }

    #[test]
    fn placements_compose_inside_out() {
        // A quarter turn about Z, then 10 along X: the part's X ends up along Y, at (10, 0, 0).
        let p = Place::about_z(FRAC_PI_2).then(&Place::shift([10.0, 0.0, 0.0]));
        assert!(near(p.x, [0.0, 1.0, 0.0]) && near(p.at, [10.0, 0.0, 0.0]));
        assert!(near(p.point([1.0, 0.0, 0.0]), [10.0, 1.0, 0.0]));
        // The other way round: shifted first, the shift is turned too.
        let q = Place::shift([10.0, 0.0, 0.0]).then(&Place::about_z(FRAC_PI_2));
        assert!(near(q.at, [0.0, 10.0, 0.0]));
        assert!(Place::HOME.is_home() && !p.is_home());
        assert!(Place::about_x(0.3).then(&Place::about_x(-0.3)).is_home());
        // A placement and its inverse, either way round, leave a part where it is.
        let r = Place::about_x(0.7).then(&Place::about_z(-1.1)).then(&Place::shift([3.0, -4.0, 5.0]));
        assert!(r.then(&r.inverse()).is_home() && r.inverse().then(&r).is_home());
    }

    #[test]
    fn planes_put_the_axis_along_their_normal() {
        for (plane, axis, x, y) in [("XY", [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]), ("XZ", [0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]), ("YZ", [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0])] {
            let p = Place::on_plane(plane);
            assert!(near(p.z, axis) && near(p.x, x) && near(p.y, y), "{plane}");
            // Right-handed: X cross Y is Z.
            let cross = [p.x[1] * p.y[2] - p.x[2] * p.y[1], p.x[2] * p.y[0] - p.x[0] * p.y[2], p.x[0] * p.y[1] - p.x[1] * p.y[0]];
            assert!(near(cross, p.z), "{plane}");
        }
    }

    #[test]
    fn the_matrix_has_the_axes_as_columns() {
        let p = Place::about_z(FRAC_PI_2).then(&Place::shift([1.0, 2.0, 3.0]));
        assert_eq!(p.matrix(), vec![0.0, -1.0, 0.0, 1.0, 1.0, 0.0, 0.0, 2.0, 0.0, 0.0, 1.0, 3.0]);
    }

    #[test]
    fn a_component_inside_moved_ones_is_where_both_moves_put_it() {
        // As SolidCraft 0.51.2's component.list gives them: rows are the images of X, Y and Z, then
        // the origin. Home is a quarter turn about Z and 100 along X; Inner sits in it 10 along X.
        let quarter = json!([[0.0, 1.0, 0.0, 0.0], [-1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [100.0, 0.0, 50.0, 1.0]]);
        let shift = json!([[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [10.0, 0.0, 0.0, 1.0]]);
        let list = json!({"active": 3, "components": [
            {"id": 0, "name": "Untitled", "parent": null, "occurrences": []},
            {"id": 1, "name": "Home", "parent": 0, "occurrences": [{"id": 2, "transform": quarter}]},
            {"id": 3, "name": "Inner", "parent": 1, "occurrences": [{"id": 4, "transform": shift}]},
            {"id": 5, "name": "Unmoved", "parent": 0, "occurrences": [{"id": 6}]},
        ]});
        // Inner's point (1, 0, 0) is 11 along Home's X, which the quarter turn lays along Y.
        assert!(near(placement_of(&list, 3).point([1.0, 0.0, 0.0]), [100.0, 11.0, 50.0]));
        assert!(near(placement_of(&list, 3).direction([1.0, 0.0, 0.0]), [0.0, 1.0, 0.0]));
        assert!(placement_of(&list, 5).is_home() && placement_of(&list, 0).is_home() && placement_of(&list, 9).is_home());
        assert!(Place::from_transform(&json!([[1.0, 0.0], [0.0, 1.0, 0.0]])).is_none());
    }

    /// A plugin that builds parts with print faces and joins them.
    struct Builder;

    impl crate::fake::Plugin for Builder {
        const COMMANDS: &'static [&'static str] =
            &["body.print_face", "component.activate", "component.create", "component.list", "document.inspect", "joint.as_built", "occurrence.move", "solid.extrude", "timeline.add"];
    }

    #[test]
    fn print_faces_and_axes_are_given_where_the_part_is_in_the_design() {
        use crate::fake::Fake;
        let mut h = Fake::<Builder>::default();
        // The user's component, a quarter turn about X and 100 up, is active.
        let made = h.run("component.create", json!({"name": "Chassis", "parent": 0})).unwrap();
        let place = Place::about_x(std::f64::consts::FRAC_PI_2).then(&Place::shift([0.0, 0.0, 100.0]));
        h.run("occurrence.move", json!({"occurrence": made["occurrence"], "to_matrix": place.matrix()})).unwrap();
        let mut run = Run::start(&mut h, &["Wheel".to_string(), "Tire".to_string()], "XY").unwrap();
        let (wheel, _) = run.part("Wheel").unwrap();
        run.feature("solid.extrude", json!({"sketch": 1, "distance": 5, "operation": "new", "name": "Wheel", "body_name": "Wheel"})).unwrap();
        // Its point (10, 0, 0) is 10 along X; (0, 0, 5) is 5 along the chassis's Z, which lies along -Y.
        assert!(near(run.world([10.0, 0.0, 5.0]), [10.0, -5.0, 100.0]));
        assert_eq!(run.axis(), json!({"origin": [0.0, 0.0, 100.0], "dir": run.world_direction([0.0, 0.0, 1.0])}));
        run.print_face([10.0, 0.0, 5.0]).unwrap();
        let (tire, _) = run.part("Tire").unwrap();
        run.fixed_on(tire, wheel);
        let mut out = json!({});
        run.finish(&mut out).unwrap();
        assert_eq!(h.args("body.print_face")[0], &json!({"body": "Wheel", "point": [10.0, -5.0, 100.0]}));
        // Joints hold parts placed in the design itself, so these, in the chassis, get none.
        assert!(h.args("joint.as_built").is_empty());

        // In the design: the tire is held on the wheel, a rigid joint between their placements.
        let mut h = Fake::<Builder>::default();
        let mut run = Run::start(&mut h, &["Wheel".to_string(), "Tire".to_string()], "XY").unwrap();
        let (wheel, _) = run.part("Wheel").unwrap();
        let (tire, _) = run.part("Tire").unwrap();
        run.fixed_on(tire, wheel);
        assert!(run.world([1.0, 2.0, 3.0]) == [1.0, 2.0, 3.0]);
        run.finish(&mut out).unwrap();
        let joint = h.args("joint.as_built")[0];
        assert_eq!((joint["type"].clone(), joint["a"].clone(), joint["b"].clone(), joint["name"].clone()), (json!("rigid"), json!(2), json!(4), json!("Tire mount")));
    }

    #[test]
    fn a_run_in_the_design_gives_its_print_faces_as_drawn_whatever_component_was_active() {
        use crate::fake::Fake;
        let mut h = Fake::<Builder>::default();
        // The user's component, 100 up, is active; the run builds its parts in the design instead.
        let made = h.run("component.create", json!({"name": "Chassis", "parent": 0})).unwrap();
        h.run("occurrence.move", json!({"occurrence": made["occurrence"], "to_matrix": Place::shift([0.0, 0.0, 100.0]).matrix()})).unwrap();
        let mut run = Run::start_in_design(&mut h, &["Plate".to_string()], "XY").unwrap();
        run.part("Plate").unwrap();
        run.feature("solid.extrude", json!({"sketch": 1, "distance": 5, "operation": "new", "name": "Plate", "body_name": "Plate"})).unwrap();
        assert_eq!(run.world([1.0, 2.0, 3.0]), [1.0, 2.0, 3.0]);
        run.print_face([1.0, 2.0, 0.0]).unwrap();
        run.finish(&mut json!({})).unwrap();
        assert_eq!(h.args("body.print_face")[0], &json!({"body": "Plate", "point": [1.0, 2.0, 0.0]}));
    }

    #[test]
    fn a_suffix_keeps_names_apart() {
        let taken = vec!["spur gear z20 m2".to_string(), "spur gear z20 m2 profile".to_string(), "spur gear z20 m2 (2)".to_string()];
        assert_eq!(unique_suffix(&taken, &["Spur gear z20 m2".to_string()]), " (3)");
        assert_eq!(unique_suffix(&taken, &["Spur gear z24 m2".to_string()]), "");
        // A longer name is another gear.
        assert_eq!(unique_suffix(&["spur gear z20 m25".to_string()], &["Spur gear z20 m2".to_string()]), "");
        // The second gear's names leave the first one's free: an edit of the first keeps its names.
        let second = vec!["spur gear z20 m2 (2)".to_string(), "spur gear z20 m2 (2) profile".to_string()];
        assert_eq!(unique_suffix(&second, &["Spur gear z20 m2".to_string()]), "");
        assert_eq!(unique_suffix(&["spur gear z20 m2 (x)".to_string()], &["Spur gear z20 m2".to_string()]), " (2)");
    }

    /// A plugin that makes parts.
    struct Parts;

    impl crate::fake::Plugin for Parts {
        const COMMANDS: &'static [&'static str] = &["component.activate", "component.create", "component.list", "document.inspect"];
    }

    #[test]
    fn a_run_puts_its_parts_in_the_active_component_or_in_the_design_and_leaves_that_active() {
        let mut h = crate::fake::Fake::<Parts>::default();
        let chassis = h.run("component.create", json!({"name": "Chassis", "parent": 0})).unwrap()["component"].as_u64().unwrap();
        // In the component that is active.
        let mut run = Run::start(&mut h, &["Plate".to_string()], "XY").unwrap();
        run.part("Plate").unwrap();
        run.finish(&mut json!({})).unwrap();
        assert_eq!((&h.args("component.create")[1]["parent"], h.active), (&json!(chassis), chassis));
        assert_eq!(h.args("component.activate"), [&json!({"component": chassis})]);
        // In the design itself, the component active again afterwards.
        let mut run = Run::start_in_design(&mut h, &["Bracket".to_string()], "XY").unwrap();
        run.part("Bracket").unwrap();
        run.finish(&mut json!({})).unwrap();
        assert_eq!((&h.args("component.create")[2]["parent"], h.active), (&json!(0), chassis));
        assert_eq!(h.args("component.activate")[1..], [&json!({"component": "root"}), &json!({"component": "root"}), &json!({"component": chassis})]);
        // With the design active, nothing more is asked.
        h.run("component.activate", json!({"component": "root"})).unwrap();
        let mut run = Run::start_in_design(&mut h, &["Strap".to_string()], "XY").unwrap();
        run.part("Strap").unwrap();
        run.finish(&mut json!({})).unwrap();
        assert_eq!((h.args("component.activate").len(), h.active), (6, 0));
    }
}
