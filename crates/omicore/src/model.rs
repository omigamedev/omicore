//! One run's commands: parts as components, their sketches and features, the face each part is
//! printed on, where they go, and the joints that make them turn together.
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

    /// An occurrence's placement in its parent, from its entry in `component.list`'s reply: a
    /// column-major 4 x 4 `transform`, which the compact list leaves out where it is the identity.
    pub fn of_occurrence(occurrence: &Value) -> Place {
        let Some(m) = occurrence.get("transform").and_then(Value::as_array) else { return Place::HOME };
        let column = |c: usize| -> V3 { [0, 1, 2].map(|r| m.get(c).and_then(|col| col.get(r)).and_then(Value::as_f64).unwrap_or(if c == r { 1.0 } else { 0.0 })) };
        Place { x: column(0), y: column(1), z: column(2), at: column(3) }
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
    /// Where that component's first placement puts what it holds, in the design: a part's own
    /// frame is there until the part is placed.
    home_at: Place,
    /// That placement's path from the design (none: the design itself).
    home_path: Vec<u64>,
    /// The placement every part gets on top of its own: the run's plane.
    frame: Place,
    parts: Vec<Part>,
    open: Option<usize>,
    joints: Vec<Joint>,
    links: Vec<Link>,
    /// A form's preview (`plugin.preview`): it marks no print faces, which change nothing it shows.
    preview: bool,
    /// The bodies the run laid on a print face.
    print_faces: Vec<String>,
    /// What the run could not do, for the reply's warnings.
    warnings: Vec<String>,
}

/// The suffix that keeps every name a run gives free (see [`Run`]), from the names of the design's
/// features, sketches, bodies and components, and the component active when the run starts (0: the
/// design itself). Two host calls: `document.inspect` and `component.list`.
pub fn free_suffix(host: &mut dyn Host, stems: &[String]) -> Result<(String, u64), Failure> {
    let (suffix, components) = suffix_and_components(host, stems)?;
    Ok((suffix, active_in(&components)))
}

/// [`free_suffix`]'s suffix, and the `component.list` reply it read.
fn suffix_and_components(host: &mut dyn Host, stems: &[String]) -> Result<(String, Value), Failure> {
    let design = host.run("document.inspect", json!({"measure": false, "timeline": "summary", "bodies": "names"}))?;
    let components = host.run("component.list", json!({"compact": true}))?;
    let mut taken = names_in(&design);
    taken.extend(components.get("components").and_then(Value::as_array).into_iter().flatten().filter_map(|c| c.get("name")?.as_str()).map(str::to_lowercase));
    Ok((unique_suffix(&taken, stems), components))
}

/// The active component, from `component.list`'s reply (0: the design itself).
fn active_in(components: &Value) -> u64 {
    components.get("active").and_then(Value::as_u64).unwrap_or(0)
}

impl<'h> Run<'h> {
    pub fn start(host: &'h mut dyn Host, stems: &[String], plane: &str) -> Result<Self, Failure> {
        let (suffix, components) = suffix_and_components(host, stems)?;
        let home = active_in(&components);
        let home_at = component_at(&components, home);
        let home_path = if home == 0 { Vec::new() } else { first_placement(&components, home).map(|o| path_of(&components, o)).unwrap_or_default() };
        Ok(Run {
            host,
            suffix,
            home,
            home_at,
            home_path,
            frame: Place::on_plane(plane),
            parts: Vec::new(),
            open: None,
            joints: Vec::new(),
            links: Vec::new(),
            preview: false,
            print_faces: Vec::new(),
            warnings: Vec::new(),
        })
    }

    /// The run as a form's preview, or not: a preview marks no print faces. An entry asks
    /// `plugin.preview` once and builds lighter detail where it is slow.
    pub fn previewing(mut self, preview: bool) -> Self {
        self.preview = preview;
        self
    }

    /// Whether the run is a form's preview.
    pub fn is_preview(&self) -> bool {
        self.preview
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
        Ok(reply.get("feature").filter(|f| f.is_u64()).cloned().unwrap_or_else(|| json!(sketch.name)))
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

    /// Runs a feature command that makes a body beside the part's own, which stays the part's
    /// body: a piece a preview leaves unjoined, where joining it is slow. Returns the new body.
    pub fn beside(&mut self, command: &str, args: Value) -> Result<String, Failure> {
        let wanted = args.get("body_name").and_then(Value::as_str).map(str::to_owned);
        let reply = self.host.run(command, args)?;
        let made = reply.get("created_bodies").and_then(Value::as_array).and_then(|b| b.first()).and_then(Value::as_str).map(str::to_owned);
        self.check_cancel()?;
        Ok(made.or(wanted).unwrap_or_default())
    }

    /// The body of the part being built.
    pub fn body(&self) -> String {
        self.open.map(|i| self.parts[i].body.clone()).unwrap_or_default()
    }

    /// Marks the face of the part being built that `point` lies on, in the part's own frame, as
    /// its body's print face (`body.print_face`): an STL or 3MF export laid on print faces, or a
    /// slicer, puts the part down on that face. Call it once the part's body is complete: the
    /// part is still where it was made, and the mark then follows the face wherever the part is
    /// placed. `point` must lie well inside a flat face, away from its edges. A preview marks
    /// nothing. A face SolidCraft will not mark is reported in the reply's warnings; the part is
    /// made all the same.
    pub fn print_face(&mut self, point: V3) {
        if self.preview || self.open.is_none() {
            return;
        }
        let body = self.body();
        let at = self.home_at.point(point).map(|v| (v * 1e6).round() / 1e6 + 0.0);
        match self.host.run("body.print_face", json!({"body": body, "point": at})) {
            Ok(_) => self.print_faces.push(body),
            Err(Failure::Command(_, why)) => self.warnings.push(format!("{body} has no print face: {why}")),
            Err(other) => self.warnings.push(format!("{body} has no print face: {other:?}")),
        }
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
    /// parts' names to `out` as `components`, `joints` when it made any, `print_faces` (the bodies
    /// laid on one) and, to its `warnings`, what it could not do.
    pub fn finish(mut self, out: &mut Value) -> Result<(), Failure> {
        if self.open.take().is_some() {
            self.host.run("component.activate", json!({"component": if self.home == 0 { json!("root") } else { json!(self.home) }}))?;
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
        // The parts' sketches are hidden by hiding each placement's Sketches folder. A sketch an
        // extrude uses is hidden anyway, but one a sweep, a loft or a coil is made from shows
        // until it is hidden, and SolidCraft 0.51 keeps the folders a plugin run hides, not the
        // sketches it hides one by one.
        if !self.parts.is_empty() {
            let folders: Vec<String> = self
                .parts
                .iter()
                .map(|part| {
                    let path: Vec<String> = self.home_path.iter().chain([&part.occurrence]).map(u64::to_string).collect();
                    format!("o:{}/sketches", path.join("/"))
                })
                .collect();
            self.host.run("browser.visibility", json!({"visible": false, "tree_folders": folders}))?;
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
        if !self.print_faces.is_empty() {
            out["print_faces"] = json!(self.print_faces);
        }
        if !self.warnings.is_empty() {
            let mut all = out.get("warnings").and_then(Value::as_array).cloned().unwrap_or_default();
            all.extend(self.warnings.iter().map(|w| json!(w)));
            out["warnings"] = json!(all);
        }
        self.host.progress(1.0, "done");
        Ok(())
    }
}

/// The first placement of `component`, from `component.list`'s reply: the one whose bodies keep
/// their own names.
fn first_placement(list: &Value, component: u64) -> Option<u64> {
    let found = list.get("components")?.as_array()?.iter().find(|c| c.get("id").and_then(Value::as_u64) == Some(component))?;
    found.pointer("/occurrences/0/id")?.as_u64()
}

/// The placement `occurrence` and those that hold it, from `component.list`'s reply, innermost
/// first: it, the first placement of the component that holds it, and so on out to the design.
/// The first placements are those whose bodies keep their names, which commands such as
/// `body.print_face` take.
fn placements_out<'a>(list: &'a Value, occurrence: u64) -> Vec<&'a Value> {
    let all: Vec<&Value> = list.get("components").and_then(Value::as_array).into_iter().flatten().flat_map(|c| c.get("occurrences").and_then(Value::as_array).into_iter().flatten()).collect();
    let mut out: Vec<&Value> = Vec::new();
    let mut at = occurrence;
    // Components nest a few deep; the bound only stops a reply that loops.
    for _ in 0..64 {
        let Some(o) = all.iter().find(|o| o.get("id").and_then(Value::as_u64) == Some(at)) else { break };
        out.push(o);
        match o.get("parent").and_then(Value::as_u64).filter(|p| *p != 0).and_then(|p| first_placement(list, p)) {
            Some(outer) if !out.iter().any(|seen| seen.get("id").and_then(Value::as_u64) == Some(outer)) => at = outer,
            _ => break,
        }
    }
    out
}

/// Where the placement `occurrence` puts what it holds, in the design, from `component.list`'s
/// reply: its own placement in the component that holds it, then that component's first
/// placement's, and so on out to the design.
pub fn world_of(list: &Value, occurrence: u64) -> Place {
    placements_out(list, occurrence).iter().fold(Place::HOME, |place, o| place.then(&Place::of_occurrence(o)))
}

/// The placement `occurrence` as its path from the design, outermost first: the first placements
/// of the components that hold it, then it. Browser keys name a placement by its path.
pub fn path_of(list: &Value, occurrence: u64) -> Vec<u64> {
    let mut path: Vec<u64> = placements_out(list, occurrence).iter().filter_map(|o| o.get("id").and_then(Value::as_u64)).collect();
    if path.is_empty() {
        path.push(occurrence);
    }
    path.reverse();
    path
}

/// Where what `component` holds is in the design: through its first placement (0, the design
/// itself, is where it is).
pub fn component_at(list: &Value, component: u64) -> Place {
    if component == 0 {
        return Place::HOME;
    }
    first_placement(list, component).map_or(Place::HOME, |o| world_of(list, o))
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
    fn a_placement_is_found_through_the_components_that_hold_it() {
        // Component 5 is placed 10 along X in the design; component 7, inside it, a quarter turn
        // about Z. A second placement of 5 (9) does not count: bodies are named after the first.
        let list = json!({"active": 0, "components": [
            {"id": 0, "name": "Design", "occurrences": []},
            {"id": 5, "name": "Frame", "parent": 0, "occurrences": [
                {"id": 6, "parent": 0, "transform": [[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0], [10, 0, 0, 1]]},
                {"id": 9, "parent": 0, "transform": [[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0], [0, 50, 0, 1]]}]},
            {"id": 7, "name": "Arm", "parent": 5, "occurrences": [{"id": 8, "parent": 5, "transform": [[0, 1, 0, 0], [-1, 0, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1]]}]},
        ]});
        assert!(near(world_of(&list, 8).point([1.0, 0.0, 0.0]), [10.0, 1.0, 0.0]));
        assert!(near(component_at(&list, 7).point([0.0, 2.0, 3.0]), [8.0, 0.0, 3.0]));
        assert_eq!((path_of(&list, 8), path_of(&list, 9), path_of(&list, 99)), (vec![6, 8], vec![9], vec![99]));
        assert!(near(component_at(&list, 5).at, [10.0, 0.0, 0.0]));
        assert!(component_at(&list, 0).is_home() && world_of(&list, 99).is_home());
        // An identity placement is left out of the compact list.
        assert!(Place::of_occurrence(&json!({"id": 3})).is_home());
    }

    struct Parts;
    impl crate::fake::Plugin for Parts {
        const COMMANDS: &'static [&'static str] = &["body.print_face", "browser.visibility", "component.activate", "component.create", "component.list", "document.inspect", "occurrence.copy", "occurrence.move", "solid.extrude", "timeline.add"];
    }
    type Fake = crate::fake::Fake<Parts>;

    /// A run of one plate, its print face marked at `point` once it is made, and its reply.
    fn plate(h: &mut Fake, preview: bool, point: V3) -> Value {
        let mut run = Run::start(h, &["Plate".to_string()], "XZ").unwrap().previewing(preview);
        assert_eq!(run.is_preview(), preview);
        run.part("Plate").unwrap();
        run.print_face(point);
        run.feature("solid.extrude", json!({"operation": "new", "name": "Plate", "body_name": "Plate"})).unwrap();
        run.print_face(point);
        let mut out = json!({});
        run.finish(&mut out).unwrap();
        out
    }

    #[test]
    fn a_part_is_laid_on_its_print_face_where_it_was_made() {
        // Marked before the part is laid on XZ: in its own frame, which the mark follows.
        let mut h = Fake::default();
        let out = plate(&mut h, false, [3.0, 4.0, 0.0]);
        assert_eq!(h.print_points(), [("Plate".to_string(), [3.0, 4.0, 0.0])]);
        assert_eq!(out["print_faces"], json!(["Plate"]));
        // Asked before the body is there, SolidCraft refuses: the reply says so, and the part is made.
        assert!(out["warnings"][0].as_str().unwrap().starts_with("Plate has no print face: there is no body"), "{out}");
        assert!(h.names().iter().position(|c| *c == "body.print_face") < h.names().iter().position(|c| *c == "occurrence.move"));
        // A preview marks none.
        let mut h = Fake { preview: true, ..Fake::default() };
        let out = plate(&mut h, true, [3.0, 4.0, 0.0]);
        assert!(h.args("body.print_face").is_empty() && out.get("print_faces").is_none() && out.get("warnings").is_none());
        // Made in a component the user placed elsewhere: the point is where that puts it.
        let mut h = Fake::default();
        let fixture = h.run("component.create", json!({"name": "Fixture", "parent": 0})).unwrap();
        h.put(fixture["occurrence"].as_u64().unwrap(), Place::shift([0.0, 0.0, 100.0]).matrix());
        plate(&mut h, false, [3.0, 4.0, 0.0]);
        assert_eq!(h.print_points(), [("Plate".to_string(), [3.0, 4.0, 100.0])]);
    }

    #[test]
    fn the_parts_sketches_are_hidden_with_their_folders() {
        // Each placement of each part has a Sketches folder of its own, by its path from the
        // design: the plate (component 1, placement 2), and its copy.
        let mut h = Fake::default();
        let mut run = Run::start(&mut h, &["Plate".to_string()], "XY").unwrap();
        let (first, _) = run.part("Plate").unwrap();
        run.sketch(&Sketch::new("Plate profile", crate::sketch::Plane::Across(0.0))).unwrap();
        run.again(first, Place::shift([20.0, 0.0, 0.0])).unwrap();
        run.finish(&mut json!({})).unwrap();
        assert_eq!(h.args("browser.visibility"), [&json!({"visible": false, "tree_folders": ["o:2/sketches", "o:4/sketches"]})]);
        // In a component of the user's, the path runs through its first placement.
        let mut h = Fake::default();
        let fixture = h.run("component.create", json!({"name": "Fixture", "parent": 0})).unwrap();
        assert_eq!(fixture["occurrence"], json!(2));
        plate(&mut h, false, [3.0, 4.0, 0.0]);
        assert_eq!(h.args("browser.visibility"), [&json!({"visible": false, "tree_folders": ["o:2/4/sketches"]})]);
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
}
