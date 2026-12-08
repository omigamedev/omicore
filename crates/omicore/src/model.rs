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
    /// Turns about its own Z axis, or about the joint's axis.
    Turn,
    /// Slides along its own X axis, or along the joint's axis.
    Slide,
    /// Held where it is.
    Fixed,
    /// Turns every way about the joint's point: a ball joint.
    Ball,
}

/// Where a joint's point and axis are given: the frame they are in.
#[derive(Clone, Copy, Debug, PartialEq)]
enum At {
    /// In the set's frame, where the parts are placed ([`Run::place`]), before the run's plane.
    Set(V3, V3),
    /// In the part's own frame, as it is drawn: wherever the part is placed, the joint goes with it.
    Part(V3, V3),
}

#[derive(Clone, Debug)]
struct Joint {
    part: usize,
    motion: Motion,
    /// The part it is joined to; none: the design itself.
    on: Option<usize>,
    /// The joint's point and the axis it turns about or slides along, and the frame they are in (a
    /// ball's axis is not used); none: the part's own origin and axes, its Z for a turn and its X
    /// for a slide.
    at: Option<At>,
    /// The least and the most a turning or sliding joint goes from where it is built, in degrees
    /// or mm.
    limits: Option<(f64, f64)>,
    /// A name of its own, instead of the part's and the motion's.
    name: Option<String>,
}

/// One of a run's joints, for its limits or its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JointId(usize);

/// A coupling of two joints.
#[derive(Clone, Debug)]
enum Link {
    /// `b` turns `ra / rb` as far as `a`, the other way (the same way with `internal`).
    Gear { a: usize, b: usize, ra: f64, rb: f64, internal: bool, reverse: bool },
    /// The rack `b` travels `radius` times the turn of the pinion `a`.
    Rack { a: usize, b: usize, radius: f64, reverse: bool },
    /// `b`'s joint goes `ratio` times as far as `a`'s, in their own units (mm or degrees).
    Motion { a: usize, b: usize, ratio: f64 },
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
    /// Where that component lies in the design: the placement the user activated it through
    /// (`component.list`'s `active_path`), else its first. A part is built where its new component
    /// is made, at home's origin, so this takes a point of the part being built to the design's own
    /// coordinates, which picks, print faces and pattern axes are given in.
    home_place: Place,
    /// The path from the design to that placement of home (none: the design itself): the parts'
    /// Sketches folders are named by it.
    home_path: Vec<u64>,
    /// The component made active again when the run finishes: `home`, unless
    /// [`Run::start_in_design`] put the parts in the design instead of the component that was active.
    back: u64,
    /// The path the user activated `back` through, when it is not its first placement's: the parts
    /// are made in that placement and it is made active again, so that SolidCraft authors their
    /// features where [`Run::world`] says they are. None: the first placement, which activating
    /// the component alone takes.
    activated: Option<Vec<u64>>,
    /// The placement every part gets on top of its own: the run's plane.
    frame: Place,
    parts: Vec<Part>,
    open: Option<usize>,
    joints: Vec<Joint>,
    links: Vec<Link>,
    /// Whether the run is a form's preview (`plugin.preview`), once asked or handed in.
    preview: Option<bool>,
    /// The bodies the run laid on a print face, for the reply.
    print_faces: Vec<String>,
    /// Each printed body's declared loads ([`Run::layers`]), for the reply's `layer_lines`.
    grains: Vec<(String, crate::grain::Grain)>,
    /// What the run could not do, for the reply's warnings.
    warnings: Vec<String>,
    /// The parts already in their places ([`Run::again_by`]), which [`Run::finish`] leaves there.
    in_place: Vec<usize>,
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
        let first = if home == 0 { Vec::new() } else { first_placement(&components, home).map(|o| path_of(&components, o)).unwrap_or_default() };
        // The placement of home the user activated, when it is not the first (issue #61).
        let activated = active_path(&components, home).filter(|path| *path != first);
        let home_place = activated.as_deref().map_or_else(|| placement_of(&components, home), |path| place_along(&components, path));
        let home_path = activated.clone().unwrap_or(first);
        Ok(Run {
            host,
            suffix,
            home,
            home_place,
            home_path,
            back: home,
            activated,
            frame: Place::on_plane(plane),
            parts: Vec::new(),
            open: None,
            joints: Vec::new(),
            links: Vec::new(),
            preview: None,
            print_faces: Vec::new(),
            grains: Vec::new(),
            warnings: Vec::new(),
            in_place: Vec::new(),
        })
    }

    /// Starts a run whose parts go into the design itself, whatever component is active; that
    /// component is active again when the run finishes, in the placement the user activated. For
    /// parts whose features pick their own edges and faces by points, such as chamfers and print
    /// faces: SolidCraft 0.51.2 authors features in a component placed away from the origin
    /// inconsistently, and a chamfer picked there fails the run. One more host call when a
    /// component is active.
    pub fn start_in_design(host: &'h mut dyn Host, stems: &[String], plane: &str) -> Result<Self, Failure> {
        let mut run = Run::start(host, stems, plane)?;
        if run.home != 0 {
            run.host.run("component.activate", json!({"component": "root"}))?;
            run.home = 0;
            // Parts are now built at the design's own origin.
            run.home_place = Place::HOME;
            run.home_path = Vec::new();
        }
        Ok(run)
    }

    /// Hands the run the answer to `plugin.preview` that the plugin read before it started (to
    /// check its inputs), so that [`Run::preview`] and [`Run::print_face`] do not ask again.
    pub fn previewing(mut self, preview: bool) -> Self {
        self.preview = Some(preview);
        self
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
    /// on their print faces, or a slicer, then lays the part on it, face down. Call it once the
    /// part's body is complete, with `p` well inside a flat face, away from its edges, its
    /// chamfers and its holes ([`crate::kit::print_point`] finds one).
    ///
    /// SolidCraft takes the face nearest the point. It refuses a curved one (a revolved chamfer, a
    /// hole's wall), and replies with the name of the face it took: one named for a blend (a
    /// chamfer's flat bevel) would lay the part tilted, so its mark is cleared again. Either way the
    /// part keeps no print face, and its `warnings` say why.
    ///
    /// A preview marks nothing ([`Run::preview`]). [`Run::finish`] lists the bodies marked in the
    /// reply's `print_faces`, and a face SolidCraft refuses in its `warnings`: the part is made all
    /// the same. The plugin lists `body.print_face` in its manifest, and `plugin.preview` unless
    /// it hands the run the answer ([`Run::previewing`]).
    pub fn print_face(&mut self, p: V3) -> Result<(), Failure> {
        if self.open.is_none() || self.preview()? {
            return Ok(());
        }
        let body = self.body();
        let at = self.world(p).map(|v| (v * 1e6).round() / 1e6 + 0.0);
        match self.host.run("body.print_face", json!({"body": body, "point": at})) {
            Ok(reply) => match reply.get("face").and_then(Value::as_str).filter(|face| is_blend(face)) {
                Some(face) => match self.host.run("body.print_face", json!({"body": body})) {
                    Ok(_) => self.warnings.push(format!("{body} has no print face: the point {at:?} lies on a chamfer ({face}), which would lay the part tilted")),
                    Err(Failure::Command(_, why)) => self.warnings.push(format!("{body}'s print face is a chamfer ({face}), which lays the part tilted, and clearing it failed: {why}")),
                    Err(other) => return Err(other),
                },
                None => self.print_faces.push(body),
            },
            Err(Failure::Command(_, why)) => self.warnings.push(format!("{body} has no print face: {why}")),
            Err(other) => return Err(other),
        }
        Ok(())
    }

    /// Declares the main service loads of the part being built's body and the way its layers run
    /// ([`crate::grain`]), once its print face is marked: [`Run::finish`] gives each such body's
    /// lines in the reply's `layer_lines`, and a weak load that nothing mitigates in its `warnings`.
    /// Declared again for the same body, the last declaration holds. No host call. A preview's
    /// reply is thrown away: it declares nothing, if it was told it is one.
    pub fn layers(&mut self, grain: crate::grain::Grain) {
        if self.open.is_none() || self.preview == Some(true) {
            return;
        }
        let body = self.body();
        self.grains.retain(|(b, _)| *b != body);
        self.grains.push((body, grain));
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
        // which is the active one by now; through the placement of it the user activated.
        let mut args = json!({"name": name, "parent": self.home, "grounded": false});
        if let Some(path) = self.home_activation() {
            args["parent_path"] = json!(path);
        }
        let made = self.host.run("component.create", args)?;
        let id = |key: &str| made.get(key).and_then(Value::as_u64).ok_or_else(|| Failure::Command("component.create".into(), format!("its reply has no {key}")));
        self.parts.push(Part { name: name.clone(), component: id("component")?, occurrence: id("occurrence")?, body: name.clone(), place: Place::HOME });
        self.open = Some(self.parts.len() - 1);
        Ok((self.parts.len() - 1, name))
    }

    /// The placement of home the parts are made in, when the user activated one that is not its
    /// first: none for the design, or after [`Run::start_in_design`].
    fn home_activation(&self) -> Option<&[u64]> {
        self.activated.as_deref().filter(|_| self.home == self.back)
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
    /// one asked for. Any other feature leaves the part's body as it was, whatever its reply lists
    /// as made: a cut that splits the body, or a join whose pieces touch only along an edge, makes
    /// a piece a body of its own, which is not the part's. Returns the part's body.
    pub fn feature(&mut self, command: &str, args: Value) -> Result<String, Failure> {
        let new = args.get("operation").and_then(Value::as_str) == Some("new");
        let wanted = args.get("body_name").and_then(Value::as_str).filter(|_| new).map(str::to_owned);
        let reply = self.host.run(command, args)?;
        if let Some(wanted) = wanted {
            let made = reply.get("created_bodies").and_then(Value::as_array).and_then(|b| b.first()).and_then(Value::as_str).map_or(wanted, str::to_owned);
            if let Some(i) = self.open {
                self.parts[i].body = made.clone();
            }
            self.check_cancel()?;
            return Ok(made);
        }
        self.check_cancel()?;
        Ok(self.body())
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

    /// Runs a command that changes the body of the part being built without making one (a spline
    /// cut into it, a thread) and returns its whole reply, which [`Run::feature`] keeps to itself:
    /// the diameters a spline came to, say.
    pub fn modify(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
        let reply = self.host.run(command, args)?;
        self.check_cancel()?;
        Ok(reply)
    }

    /// The body of the part being built.
    pub fn body(&self) -> String {
        self.open.map(|i| self.parts[i].body.clone()).unwrap_or_default()
    }

    /// Whether this run is a form's live preview (`plugin.preview`), whose result is thrown away:
    /// a part can leave out detail the preview does not show, such as small chamfers. Asked once
    /// a run, the first time it is wanted, unless the plugin handed the answer in
    /// ([`Run::previewing`]). The plugin lists `plugin.preview` in its manifest.
    pub fn preview(&mut self) -> Result<bool, Failure> {
        if let Some(preview) = self.preview {
            return Ok(preview);
        }
        let reply = self.host.run("plugin.preview", json!({}))?;
        let preview = reply.get("preview").and_then(Value::as_bool).unwrap_or(false);
        self.preview = Some(preview);
        Ok(preview)
    }

    /// Where part `part` goes, in the set's frame. A part [`Run::again_by`] put in its place
    /// already goes to this one when the run finishes; its copies stay where they were made.
    pub fn place(&mut self, part: usize, place: Place) {
        self.parts[part].place = place;
        self.in_place.retain(|&p| p != part);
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

    /// Another placement of part `from`'s component, `by` (in the set's frame) from where `from`
    /// goes and turned as it is: a copy of `from`'s placement, shifted. One host call, where
    /// [`Run::again`] and the move [`Run::finish`] then makes take two, so a long row of copies
    /// (a track's links along a straight run) costs half as much. `from` goes to its place
    /// ([`Run::place`]) first, if it is not there yet: one call more, once. Call it once `from`'s
    /// part is built, its print face marked, and its place set. Returns the copy's index.
    pub fn again_by(&mut self, from: usize, by: V3) -> Result<usize, Failure> {
        self.put_in_place(from)?;
        let source = self.parts[from].clone();
        let shift = self.frame.direction(by).map(|v| if v.abs() < 1e-12 { 0.0 } else { (v * 1e9).round() / 1e9 + 0.0 });
        let made = self.host.run("occurrence.copy", json!({"occurrence": source.occurrence, "translate": shift}))?;
        let occurrence = made.get("occurrence").and_then(Value::as_u64).ok_or_else(|| Failure::Command("occurrence.copy".into(), "its reply has no occurrence".into()))?;
        let place = source.place.then(&Place::shift(by));
        self.parts.push(Part { occurrence, place, ..source });
        self.in_place.push(self.parts.len() - 1);
        Ok(self.parts.len() - 1)
    }

    /// Moves part `part` to its place now, not when the run finishes.
    fn put_in_place(&mut self, part: usize) -> Result<(), Failure> {
        if self.in_place.contains(&part) {
            return Ok(());
        }
        let place = self.parts[part].place.then(&self.frame);
        if !place.is_home() {
            self.host.run("occurrence.move", json!({"occurrence": self.parts[part].occurrence, "to_matrix": place.matrix()}))?;
        }
        self.in_place.push(part);
        Ok(())
    }

    /// A joint of `part`, on part `on` (the design itself when none), at `at` (none: the part's own
    /// origin and axes), returned for its limits and its name.
    fn join(&mut self, part: usize, motion: Motion, on: Option<usize>, at: Option<At>, limits: Option<(f64, f64)>) -> JointId {
        self.joints.push(Joint { part, motion, on, at, limits, name: None });
        JointId(self.joints.len() - 1)
    }

    /// Part `part` turns about its axis.
    pub fn turns(&mut self, part: usize) {
        self.join(part, Motion::Turn, None, None, None);
    }

    /// Part `part` turns about its axis on part `on`, which carries it: a planet on its carrier.
    pub fn turns_on(&mut self, part: usize, on: usize) {
        self.join(part, Motion::Turn, Some(on), None, None);
    }

    /// Part `part` turns about the axis through `point` along `axis`, given in the set's frame
    /// where the parts are placed (an arm on its hinge pin, a knuckle on its kingpin), on part
    /// `on`, or on the design itself. `limits` keeps its turn between the two angles (degrees),
    /// from where it is built.
    pub fn turns_about(&mut self, part: usize, on: Option<usize>, point: V3, axis: V3, limits: Option<(f64, f64)>) {
        self.join(part, Motion::Turn, on, Some(At::Set(point, axis)), limits);
    }

    /// Part `part` turns every way about `point`, given in the set's frame: a ball in its cup, on
    /// part `on` or on the design itself.
    pub fn ball(&mut self, part: usize, on: Option<usize>, point: V3) {
        self.join(part, Motion::Ball, on, Some(At::Set(point, [0.0, 0.0, 1.0])), None);
    }

    /// Part `part` slides along its own X.
    pub fn slides(&mut self, part: usize) {
        self.join(part, Motion::Slide, None, None, None);
    }

    /// Part `part` slides along its own X on part `on`, or on the design itself, between `limits`
    /// (mm from where it is built).
    pub fn slides_on(&mut self, part: usize, on: Option<usize>, limits: Option<(f64, f64)>) {
        self.join(part, Motion::Slide, on, None, limits);
    }

    /// Part `part` stays where it is: a housing.
    pub fn fixed(&mut self, part: usize) {
        self.join(part, Motion::Fixed, None, None, None);
    }

    /// Part `part` is held where it is on part `on`, and goes where `on` goes: a tire on its rim.
    pub fn fixed_on(&mut self, part: usize, on: usize) {
        self.join(part, Motion::Fixed, Some(on), None, None);
    }

    /// Part `part` turns about the line through `point` along `dir`, both in its own frame as it
    /// is drawn, on part `on` (the design itself when none): a cross on its yoke's pins, or a part
    /// whose axis is not its own Z. The joint goes wherever the part is placed. A part may have
    /// several such joints; joints that come back to where they started close a loop, as a
    /// universal joint's four revolutes do, and SolidCraft moves every joint of the loop when one
    /// is driven. [`Run::turns_about`] takes the line in the set's frame instead.
    pub fn turns_about_own(&mut self, part: usize, on: Option<usize>, point: V3, dir: V3) -> JointId {
        self.join(part, Motion::Turn, on, Some(At::Part(point, dir)), None)
    }

    /// Part `part` slides along the line through `point` along `dir`, both in its own frame, on
    /// part `on` (the design itself when none): a telescoping shaft in its tube.
    pub fn slides_along(&mut self, part: usize, on: Option<usize>, point: V3, dir: V3) -> JointId {
        self.join(part, Motion::Slide, on, Some(At::Part(point, dir)), None)
    }

    /// The joint's value stays from `min` to `max`, degrees or mm from where it is built: a slip
    /// shaft's travel.
    pub fn limit(&mut self, joint: JointId, min: f64, max: f64) {
        self.joints[joint.0].limits = Some((min, max));
    }

    /// The joint's name, instead of the part's name and its motion's (`Shaft axis`): give it the
    /// part's name ([`Part::name`]) and a word, so that it is the run's own. A name another joint
    /// of the run has already is numbered as any other ([`Run::finish`]).
    pub fn name_joint(&mut self, joint: JointId, name: &str) {
        self.joints[joint.0].name = Some(name.to_owned());
    }

    /// Parts `a` and `b`, both turning, are geared: `b` turns `ra / rb` as far as `a`. The
    /// coupling is between their turning joints (each part's last, when it has several), whatever
    /// other joints they have; [`Run::finish`] refuses a part that has none.
    pub fn geared(&mut self, a: usize, b: usize, ra: f64, rb: f64, internal: bool, reverse: bool) {
        self.links.push(Link::Gear { a, b, ra, rb, internal, reverse });
    }

    /// The pinion `a` (turning) drives the rack `b` (sliding) at pitch radius `radius`: the
    /// pinion's turning joint and the rack's sliding joint (each part's last, when it has several);
    /// [`Run::finish`] refuses a part that has none.
    pub fn racked(&mut self, a: usize, b: usize, radius: f64, reverse: bool) {
        self.links.push(Link::Rack { a, b, radius, reverse });
    }

    /// Part `b`'s joint follows part `a`'s, `ratio` times as far, in their own units
    /// (`joint.motion_link`): a coil of a spring sliding a share of the rod's travel, so the
    /// spring shortens as the rod goes in. Each part's last turning or sliding joint is the one
    /// linked; driving `a`'s moves `b`. [`Run::finish`] refuses a part that has none. The plugin
    /// lists `joint.motion_link` in its manifest.
    pub fn linked(&mut self, a: usize, b: usize, ratio: f64) {
        self.links.push(Link::Motion { a, b, ratio });
    }

    pub fn parts(&self) -> &[Part] {
        &self.parts
    }

    /// Ends the run: the design's active component is the one it was, every part goes to its
    /// place, the joints and their couplings are made, and the parts' sketches are hidden. Adds
    /// the parts' names to `out` as `components`, `joints` when it made any, `print_faces` (the
    /// bodies laid on one) and, to its `warnings`, what it could not do.
    pub fn finish(mut self, out: &mut Value) -> Result<(), Failure> {
        if self.open.take().is_some() {
            self.host.run("component.activate", activation(self.home, self.home_activation()))?;
        }
        for (i, part) in self.parts.iter().enumerate() {
            let place = part.place.then(&self.frame);
            if !place.is_home() && !self.in_place.contains(&i) {
                self.host.run("occurrence.move", json!({"occurrence": part.occurrence, "to_matrix": place.matrix()}))?;
            }
        }
        // Each part's turning joint and its sliding joint (the last made, when it has more than
        // one): what a gear's coupling and a rack's drive; and the last of either, which a motion
        // link drives.
        let mut turning: Vec<Option<String>> = vec![None; self.parts.len()];
        let mut sliding: Vec<Option<String>> = vec![None; self.parts.len()];
        let mut moving: Vec<Option<String>> = vec![None; self.parts.len()];
        // Every joint made, with the part it moves.
        let mut made: Vec<(usize, String)> = Vec::new();
        // Joints hold a part to the design itself, so they are made only for parts placed in it.
        if self.home == 0 {
            for joint in &self.joints {
                let part = &self.parts[joint.part];
                let (kind, word) = match joint.motion {
                    Motion::Turn => ("revolute", "axis"),
                    Motion::Slide => ("slider", "slide"),
                    Motion::Fixed => ("rigid", "mount"),
                    Motion::Ball => ("ball", "ball"),
                };
                // A joint's name is its own (Run::name_joint) or its part's and its motion's. One
                // another joint has takes the part's number, and a count after that when the part
                // has more joints of the name (a link's two balls): every name stays the run's own.
                let first = joint.name.clone().unwrap_or_else(|| format!("{} {word}", part.name));
                let taken = |n: &str| made.iter().any(|(_, m)| m == n);
                let name = if !taken(&first) {
                    first
                } else {
                    let numbered = format!("{first} {}", joint.part + 1);
                    if taken(&numbered) {
                        (2..).map(|k| format!("{numbered}.{k}")).find(|n| !taken(n)).expect("a free name")
                    } else {
                        numbered
                    }
                };
                let held_to = joint.on.map_or(0, |i| self.parts[i].occurrence);
                let mut args = json!({"type": kind, "a": held_to, "b": part.occurrence, "name": name, "quiet": true});
                let tidy = |v: V3| v.map(|x| if x.abs() < 1e-12 { 0.0 } else { (x * 1e9).round() / 1e9 + 0.0 });
                // The joint's frame in the design: a point and the z it turns about or slides
                // along, from the set's frame (the run's plane on top) or from the part's own,
                // where the part is placed.
                let place = part.place.then(&self.frame);
                let at = match joint.at {
                    Some(At::Set(point, axis)) => Some((self.frame.point(point), self.frame.direction(axis))),
                    Some(At::Part(point, dir)) => Some((place.point(point), place.direction(dir))),
                    None => None,
                };
                match (joint.motion, at) {
                    (Motion::Ball, Some((point, _))) => args["at"] = json!({"occurrence": part.occurrence, "point": tidy(point)}),
                    (_, Some((point, z))) => args["at"] = json!({"occurrence": part.occurrence, "point": tidy(point), "z": tidy(z)}),
                    // A slider runs along its frame's z: the rack's own X.
                    (Motion::Slide, None) => args["at"] = json!({"occurrence": part.occurrence, "point": place.at, "z": place.x}),
                    _ => {}
                }
                if let Some((least, most)) = joint.limits {
                    args["limits"] = json!([[least, most]]);
                }
                self.host.run("joint.as_built", args)?;
                match joint.motion {
                    Motion::Turn => turning[joint.part] = Some(name.clone()),
                    Motion::Slide => sliding[joint.part] = Some(name.clone()),
                    Motion::Fixed | Motion::Ball => {}
                }
                if matches!(joint.motion, Motion::Turn | Motion::Slide) {
                    moving[joint.part] = Some(name.clone());
                }
                made.push((joint.part, name));
            }
            let parts = &self.parts;
            // A coupling drives a joint of the motion it couples, or there is none to make.
            let joint = |of: &[Option<String>], i: usize, command: &str, motion: &str| {
                of[i].clone().ok_or_else(|| Failure::Command(command.into(), format!("{} has no {motion} joint to couple", parts[i].name)))
            };
            for link in &self.links {
                match *link {
                    Link::Gear { a, b, ra, rb, internal, reverse } => {
                        let (a, b) = (joint(&turning, a, "joint.gear", "turning")?, joint(&turning, b, "joint.gear", "turning")?);
                        self.host.run("joint.gear", json!({"a": a, "b": b, "ra": ra, "rb": rb, "internal": internal, "reverse": reverse}))?;
                    }
                    Link::Rack { a, b, radius, reverse } => {
                        let (a, b) = (joint(&turning, a, "joint.rack_pinion", "turning")?, joint(&sliding, b, "joint.rack_pinion", "sliding")?);
                        self.host.run("joint.rack_pinion", json!({"a": a, "b": b, "radius": radius, "reverse": reverse}))?;
                    }
                    Link::Motion { a, b, ratio } => {
                        let ratio = (ratio * 1e9).round() / 1e9 + 0.0;
                        let (a, b) = (joint(&moving, a, "joint.motion_link", "turning or sliding")?, joint(&moving, b, "joint.motion_link", "turning or sliding")?);
                        self.host.run("joint.motion_link", json!({"a": a, "b": b, "ratio": ratio}))?;
                    }
                }
            }
        }
        // The parts' sketches are hidden by hiding each placement's Sketches folder. SolidCraft
        // 0.51.2 hides a sketch an extrude or a revolve is made from by itself, but one a sweep, a
        // loft or a coil is made from shows until it is hidden, and SolidCraft 0.51 keeps the
        // folders a plugin run hides, not the sketches it hides one by one. A folder with no sketch
        // in it is hidden all the same.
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
        if self.back != self.home {
            self.host.run("component.activate", activation(self.back, self.activated.as_deref()))?;
        }
        let mut components: Vec<&str> = Vec::new();
        for part in &self.parts {
            if !components.contains(&part.name.as_str()) {
                components.push(&part.name);
            }
        }
        out["components"] = json!(components);
        // In the parts' order, a part's joints in the order they were made.
        made.sort_by_key(|(part, _)| *part);
        let joints: Vec<&String> = made.iter().map(|(_, name)| name).collect();
        if !joints.is_empty() {
            out["joints"] = json!(joints);
            // Any plugin's parts: gears, but also racks, housings, arms and balls. A plugin says
            // more of its own mechanism over this.
            out["motion_note"] = json!(if self.links.is_empty() {
                "the joints listed hold each part to the design or to the part it sits on: drive one (Assemble > Drive Joints) to move its part"
            } else {
                "the joints listed hold each part to the design or to the part it sits on: drive one (Assemble > Drive Joints) and the joints coupled to it follow"
            });
        } else if !self.joints.is_empty() {
            out["motion_note"] = json!("no joints were made: the parts went into the active component, and joints hold a part to the design itself");
        }
        if !self.print_faces.is_empty() {
            out["print_faces"] = json!(self.print_faces);
        }
        if !self.grains.is_empty() {
            out["layer_lines"] = json!(self.grains.iter().map(|(body, g)| g.report(body)).collect::<Vec<_>>());
            for (body, g) in &self.grains {
                self.warnings.extend(g.warnings(body));
            }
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

/// Where component `id` lies in the design, from `component.list`'s reply: its first placement,
/// inside its parent's first placement, and so on up to the design itself (0). A placement without
/// a transform is where it was made; a component the reply lacks ends the chain.
pub fn placement_of(list: &Value, id: u64) -> Place {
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

/// Whether SolidCraft's persistent name `face` names a chamfer's or a fillet's face:
/// `F<feature>:blend(<edge>)`, maybe a piece of one (`#…`) or a copy (`@…`). A face whose piece
/// qualifier only names a blend beside it, `F1:-z#[F2:blend(…)]`, is not one.
fn is_blend(face: &str) -> bool {
    face.split_once(':').is_some_and(|(feature, role)| feature.starts_with('F') && role.starts_with("blend("))
}

/// How `component.activate` names component `id`: the design itself is `"root"`.
fn component_arg(id: u64) -> Value {
    if id == 0 {
        json!("root")
    } else {
        json!(id)
    }
}

/// `component.activate`'s arguments for component `id`: through the placement `path` ends at
/// (the occurrence and its path, as `component.list`'s `active_path` gives one), or the component
/// alone, which SolidCraft takes at its first placement, with none.
fn activation(id: u64, path: Option<&[u64]>) -> Value {
    let mut args = json!({"component": component_arg(id)});
    if let Some((&last, path)) = path.and_then(|p| p.last().map(|l| (l, p))) {
        args["occurrence"] = json!(last);
        args["path"] = json!(path);
    }
    args
}

/// The placement of component `home` the user activated, from `component.list`'s reply: its
/// `active_path`, the occurrences from the design's down to one of `home`'s. None when the reply
/// has none (the component was activated alone) or it does not end at a placement of `home`.
fn active_path(list: &Value, home: u64) -> Option<Vec<u64>> {
    let path: Vec<u64> = list.get("active_path")?.as_array()?.iter().map(Value::as_u64).collect::<Option<_>>()?;
    let (_, component) = occurrence_in(list, *path.last()?)?;
    (home != 0 && component.get("id").and_then(Value::as_u64) == Some(home) && path.iter().all(|o| occurrence_in(list, *o).is_some())).then_some(path)
}

/// Where the placement at the end of `path` puts what it holds, in the design: each occurrence's
/// own placement, inside the one before it in the path.
fn place_along(list: &Value, path: &[u64]) -> Place {
    path.iter().rev().fold(Place::HOME, |place, &o| {
        let own = occurrence_in(list, o).and_then(|(o, _)| o.get("transform")).and_then(Place::from_transform).unwrap_or(Place::HOME);
        place.then(&own)
    })
}

/// Component `id`'s entry in `component.list`'s reply.
fn component_in(list: &Value, id: u64) -> Option<&Value> {
    list.get("components")?.as_array()?.iter().find(|c| c.get("id").and_then(Value::as_u64) == Some(id))
}

/// The first placement of `component`, from `component.list`'s reply: the one whose bodies keep
/// their own names, which commands such as `body.print_face` take.
fn first_placement(list: &Value, component: u64) -> Option<u64> {
    component_in(list, component)?.pointer("/occurrences/0/id")?.as_u64()
}

/// The entry of placement `occurrence` in `component.list`'s reply, and the component it places.
fn occurrence_in(list: &Value, occurrence: u64) -> Option<(&Value, &Value)> {
    list.get("components")?.as_array()?.iter().find_map(|c| {
        let o = c.get("occurrences")?.as_array()?.iter().find(|o| o.get("id").and_then(Value::as_u64) == Some(occurrence))?;
        Some((o, c))
    })
}

/// Where the placement `occurrence` puts what it holds, in the design, from `component.list`'s
/// reply: its own placement in the component that holds it, then where that component lies
/// ([`placement_of`]). Any placement of a component, where [`placement_of`] takes its first.
pub fn world_of(list: &Value, occurrence: u64) -> Place {
    let Some((o, c)) = occurrence_in(list, occurrence) else { return Place::HOME };
    let own = o.get("transform").and_then(Place::from_transform).unwrap_or(Place::HOME);
    own.then(&placement_of(list, c.get("parent").and_then(Value::as_u64).unwrap_or(0)))
}

/// The placement `occurrence` as its path from the design, outermost first: the first placements
/// of the components that hold it, then it. Browser keys name a placement by its path.
pub fn path_of(list: &Value, occurrence: u64) -> Vec<u64> {
    let mut path = vec![occurrence];
    let mut at = occurrence_in(list, occurrence).and_then(|(_, c)| c.get("parent")?.as_u64()).unwrap_or(0);
    // Components nest a few deep; the bound only stops a reply that loops.
    for _ in 0..64 {
        let Some(outer) = (at != 0).then(|| first_placement(list, at)).flatten().filter(|o| !path.contains(o)) else { break };
        path.push(outer);
        at = component_in(list, at).and_then(|c| c.get("parent")?.as_u64()).unwrap_or(0);
    }
    path.reverse();
    path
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
        const COMMANDS: &'static [&'static str] = &[
            "body.print_face",
            "browser.visibility",
            "component.activate",
            "component.create",
            "component.list",
            "document.inspect",
            "joint.as_built",
            "occurrence.copy",
            "occurrence.move",
            "plugin.preview",
            "solid.extrude",
            "timeline.add",
        ];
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
    fn joints_turn_about_a_given_axis_or_a_ball_and_keep_their_limits() {
        use crate::fake::Fake;
        let mut h = Fake::<Builder>::default();
        let stems: Vec<String> = ["Mount", "Arm", "Upright"].iter().map(|s| s.to_string()).collect();
        // On the XZ plane: the set's Y lies along the design's -Z, its Z along +Y.
        let mut run = Run::start(&mut h, &stems, "XZ").unwrap();
        let (mount, _) = run.part("Mount").unwrap();
        let (arm, _) = run.part("Arm").unwrap();
        let (upright, _) = run.part("Upright").unwrap();
        run.fixed(mount);
        // The arm swings about its hinge pin along the set's X, 10 up, between -20 and 30 degrees.
        run.turns_about(arm, Some(mount), [0.0, 0.0, 10.0], [1.0, 0.0, 0.0], Some((-20.0, 30.0)));
        // The upright turns every way about a ball 60 out along the set's Y.
        run.ball(upright, Some(arm), [0.0, 60.0, 10.0]);
        let mut out = json!({});
        run.finish(&mut out).unwrap();
        let joints = h.args("joint.as_built");
        assert_eq!(joints.len(), 3);
        assert_eq!(joints[1]["type"], json!("revolute"));
        assert_eq!((joints[1]["a"].clone(), joints[1]["b"].clone()), (json!(2), json!(4)));
        assert_eq!(joints[1]["at"], json!({"occurrence": 4, "point": [0.0, 10.0, 0.0], "z": [1.0, 0.0, 0.0]}));
        assert_eq!(joints[1]["limits"], json!([[-20.0, 30.0]]));
        assert_eq!(joints[2]["type"], json!("ball"));
        assert_eq!(joints[2]["at"], json!({"occurrence": 6, "point": [0.0, 10.0, -60.0]}));
        assert!(joints[2].get("limits").is_none() && joints[0].get("at").is_none());
        assert_eq!(out["joints"], json!(["Mount mount", "Arm axis", "Upright ball"]));
        // A mount, an arm and a ball are no gears, and nothing is coupled.
        let note = out["motion_note"].as_str().unwrap();
        assert!(!note.contains("gear") && note.contains("drive one (Assemble > Drive Joints) to move its part"), "{note}");
    }

    /// A plugin that slides parts along lines and links their joints.
    struct Sliders;

    impl crate::fake::Plugin for Sliders {
        const COMMANDS: &'static [&'static str] = &[
            "browser.visibility",
            "component.activate",
            "component.create",
            "component.list",
            "document.inspect",
            "joint.as_built",
            "joint.motion_link",
            "occurrence.copy",
            "occurrence.move",
        ];
    }

    #[test]
    fn a_joint_follows_another_by_a_ratio() {
        use crate::fake::Fake;
        let mut h = Fake::<Sliders>::default();
        let stems: Vec<String> = ["Body", "Rod", "Coil"].iter().map(|s| s.to_string()).collect();
        // On the XZ plane: the parts' Z lies along the design's +Y.
        let mut run = Run::start(&mut h, &stems, "XZ").unwrap();
        let (body, _) = run.part("Body").unwrap();
        let (rod, _) = run.part("Rod").unwrap();
        let (coil, _) = run.part("Coil").unwrap();
        let other = run.again(coil, Place::shift([0.0, 0.0, 10.0])).unwrap();
        run.fixed(body);
        // The rod slides up its Z on the body, 30 mm at most; the coils follow it, a share each.
        let travel = run.slides_along(rod, Some(body), [0.0, 0.0, 5.0], [0.0, 0.0, 1.0]);
        run.limit(travel, 0.0, 30.0);
        run.slides_along(coil, Some(body), [0.0; 3], [0.0, 0.0, 1.0]);
        run.slides_along(other, Some(body), [0.0; 3], [0.0, 0.0, 1.0]);
        run.linked(rod, coil, 0.75);
        run.linked(rod, other, 0.25);
        let mut out = json!({});
        run.finish(&mut out).unwrap();
        let joints = h.args("joint.as_built");
        assert_eq!(joints.len(), 4);
        assert_eq!(joints[1]["at"], json!({"occurrence": 4, "point": [0.0, 5.0, 0.0], "z": [0.0, 1.0, 0.0]}));
        assert_eq!(joints[3]["at"], json!({"occurrence": 7, "point": [0.0, 10.0, 0.0], "z": [0.0, 1.0, 0.0]}));
        // The second placement of the coil has a joint's name of its own, which its link names.
        let links = h.args("joint.motion_link");
        assert_eq!(links, [&json!({"a": "Rod slide", "b": "Coil slide", "ratio": 0.75}), &json!({"a": "Rod slide", "b": "Coil slide 4", "ratio": 0.25})]);
        assert_eq!(h.links.len(), 2);
        // A part with no joint that turns or slides has none to link: refused.
        let mut h = Fake::<Sliders>::default();
        let mut run = Run::start(&mut h, &stems, "XY").unwrap();
        let (body, _) = run.part("Body").unwrap();
        let (rod, _) = run.part("Rod").unwrap();
        run.fixed(body);
        run.slides_along(rod, Some(body), [0.0; 3], [0.0, 0.0, 1.0]);
        run.linked(rod, body, 1.0);
        assert!(matches!(run.finish(&mut json!({})), Err(Failure::Command(c, why)) if c == "joint.motion_link" && why.contains("Body has no turning or sliding joint")));
    }

    #[test]
    fn a_part_joined_twice_names_each_joint_and_lists_them_in_the_parts_order() {
        use crate::fake::Fake;
        let mut h = Fake::<Builder>::default();
        let stems: Vec<String> = ["Link", "Stud"].iter().map(|s| s.to_string()).collect();
        let mut run = Run::start(&mut h, &stems, "XY").unwrap();
        let (stud, _) = run.part("Stud").unwrap();
        let (link, _) = run.part("Link").unwrap();
        let other = run.again(stud, Place::shift([50.0, 0.0, 0.0])).unwrap();
        // The second stud's ball is made first, then the link on the first stud.
        run.ball(other, Some(link), [50.0, 0.0, 0.0]);
        run.fixed(stud);
        run.ball(link, Some(stud), [0.0, 0.0, 0.0]);
        let mut out = json!({});
        run.finish(&mut out).unwrap();
        let names: Vec<Value> = h.args("joint.as_built").iter().map(|a| a["name"].clone()).collect();
        assert_eq!(names, [json!("Stud ball"), json!("Stud mount"), json!("Link ball")]);
        assert_eq!(out["joints"], json!(["Stud mount", "Link ball", "Stud ball"]));
        // Two joints of one name: the second takes its part's number.
        let mut h = Fake::<Builder>::default();
        let mut run = Run::start(&mut h, &stems, "XY").unwrap();
        let (stud, _) = run.part("Stud").unwrap();
        let other = run.again(stud, Place::shift([50.0, 0.0, 0.0])).unwrap();
        run.ball(stud, None, [0.0; 3]);
        run.ball(other, None, [50.0, 0.0, 0.0]);
        run.finish(&mut json!({})).unwrap();
        let names: Vec<Value> = h.args("joint.as_built").iter().map(|a| a["name"].clone()).collect();
        assert_eq!(names, [json!("Stud ball"), json!("Stud ball 2")]);
        // A link's end on two balls, and a third: each joint's name its own.
        let mut h = Fake::<Builder>::default();
        let mut run = Run::start(&mut h, &stems, "XY").unwrap();
        let (link, _) = run.part("Link").unwrap();
        run.ball(link, None, [0.0; 3]);
        run.ball(link, None, [50.0, 0.0, 0.0]);
        run.ball(link, None, [90.0, 0.0, 0.0]);
        let mut out = json!({});
        run.finish(&mut out).unwrap();
        assert_eq!(out["joints"], json!(["Link ball", "Link ball 1", "Link ball 1.2"]));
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
    fn joints_turn_about_and_slide_along_any_line_of_their_own_part_where_it_is_placed() {
        use crate::fake::Fake;
        let mut h = Fake::<Builder>::default();
        // A universal joint's loop on plane YZ (axes along +X): the input yoke turns about its own
        // Z; the cross turns on it about its own X, and the output yoke on the cross about its own
        // Y and to the design about its axis, its Z turned 30° about Y.
        let stems = ["Yoke A", "Cross", "Yoke B", "Slip"].map(String::from);
        let mut run = Run::start(&mut h, &stems, "YZ").unwrap();
        let (a, _) = run.part("Yoke A").unwrap();
        let (cross, _) = run.part("Cross").unwrap();
        let (b, name_b) = run.part("Yoke B").unwrap();
        let (slip, _) = run.part("Slip").unwrap();
        run.place(b, Place::about_y(std::f64::consts::FRAC_PI_6));
        run.place(slip, Place::shift([0.0, 0.0, 20.0]));
        run.turns(a);
        run.turns_about_own(cross, Some(a), [0.0; 3], [1.0, 0.0, 0.0]);
        let pin = run.turns_about_own(b, Some(cross), [0.0; 3], [0.0, 1.0, 0.0]);
        run.name_joint(pin, &format!("{name_b} pin"));
        run.turns_about_own(b, None, [0.0; 3], [0.0, 0.0, 1.0]);
        let travel = run.slides_along(slip, Some(b), [0.0; 3], [0.0, 0.0, 1.0]);
        run.limit(travel, -2.0, 18.0);
        let mut out = json!({});
        run.finish(&mut out).unwrap();
        let joints = h.args("joint.as_built");
        let occ = |i: usize| h.comps[i].placed[0].0;
        let row = |j: &Value| (j["type"].as_str().unwrap().to_owned(), j["a"].as_u64().unwrap(), j["b"].as_u64().unwrap(), j["name"].as_str().unwrap().to_owned());
        let rows: Vec<_> = joints.iter().map(|j| row(j)).collect();
        assert_eq!(
            rows,
            [
                ("revolute".into(), 0, occ(0), "Yoke A axis".into()),
                ("revolute".into(), occ(0), occ(1), "Cross axis".into()),
                ("revolute".into(), occ(1), occ(2), "Yoke B pin".into()),
                ("revolute".into(), 0, occ(2), "Yoke B axis".into()),
                ("slider".into(), occ(2), occ(3), "Slip slide".into()),
            ]
        );
        // The input turns about its own Z, given no frame; the others' frames are in the design,
        // through the plane YZ: the part's X along +Y, its Y along +Z, its Z along +X.
        assert!(joints[0].get("at").is_none());
        assert_eq!(joints[1]["at"], json!({"occurrence": occ(1), "point": [0.0, 0.0, 0.0], "z": [0.0, 1.0, 0.0]}));
        assert_eq!(joints[2]["at"]["z"], json!([0.0, 0.0, 1.0]));
        // Yoke B's Z, turned 30° about its Y (along +Z), lies in the design's XY plane.
        assert_eq!(joints[3]["at"]["z"], json!([(3f64.sqrt() / 2.0 * 1e9).round() / 1e9, 0.5, 0.0]));
        // The slip slides along its own Z, 20 out along the design's X, within its travel.
        assert_eq!(joints[4]["at"], json!({"occurrence": occ(3), "point": [20.0, 0.0, 0.0], "z": [1.0, 0.0, 0.0]}));
        assert_eq!(joints[4]["limits"], json!([[-2.0, 18.0]]));
        assert!(joints[..4].iter().all(|j| j.get("limits").is_none()));
        // The reply names every joint, in the parts' order.
        let named: Vec<&str> = out["joints"].as_array().unwrap().iter().map(|j| j.as_str().unwrap()).collect();
        assert_eq!(named, ["Yoke A axis", "Cross axis", "Yoke B pin", "Yoke B axis", "Slip slide"]);
    }

    #[test]
    fn a_joint_in_the_sets_frame_stays_put_and_one_in_the_parts_frame_goes_with_the_part() {
        use crate::fake::Fake;
        let mut h = Fake::<Builder>::default();
        let stems = ["Yoke", "Pin"].map(String::from);
        let mut run = Run::start(&mut h, &stems, "XY").unwrap();
        let (yoke, _) = run.part("Yoke").unwrap();
        let (pin, _) = run.part("Pin").unwrap();
        // Both parts are placed 10 along X and turned a quarter turn about Z.
        let place = Place::about_z(std::f64::consts::FRAC_PI_2).then(&Place::shift([10.0, 0.0, 0.0]));
        run.place(yoke, place);
        run.place(pin, place);
        // The same numbers: about the set's X through its origin, and about the part's own X.
        run.turns_about(yoke, None, [0.0; 3], [1.0, 0.0, 0.0], None);
        let own = run.turns_about_own(pin, Some(yoke), [0.0; 3], [1.0, 0.0, 0.0]);
        run.limit(own, -5.0, 5.0);
        let mut out = json!({});
        run.finish(&mut out).unwrap();
        let joints = h.args("joint.as_built");
        assert_eq!((joints[0]["at"]["point"].clone(), joints[0]["at"]["z"].clone()), (json!([0.0, 0.0, 0.0]), json!([1.0, 0.0, 0.0])));
        assert_eq!((joints[1]["at"]["point"].clone(), joints[1]["at"]["z"].clone()), (json!([10.0, 0.0, 0.0]), json!([0.0, 1.0, 0.0])));
        assert_eq!(joints[1]["limits"], json!([[-5.0, 5.0]]));
    }

    /// A plugin that couples its parts' joints.
    struct Coupler;

    impl crate::fake::Plugin for Coupler {
        const COMMANDS: &'static [&'static str] =
            &["browser.visibility", "component.activate", "component.create", "component.list", "document.inspect", "joint.as_built", "joint.gear", "joint.rack_pinion"];
    }

    #[test]
    fn a_gear_couples_turning_joints_and_a_rack_its_sliding_one() {
        use crate::fake::Fake;
        let mut h = Fake::<Coupler>::default();
        let stems = ["Pinion", "Rack", "Gear"].map(String::from);
        let mut run = Run::start(&mut h, &stems, "XY").unwrap();
        let (pinion, _) = run.part("Pinion").unwrap();
        let (rack, _) = run.part("Rack").unwrap();
        let (gear, _) = run.part("Gear").unwrap();
        run.turns(pinion);
        // The rack slides, and swings on its last joint; the gear turns, and slides on its last.
        run.slides(rack);
        run.turns_about(rack, None, [0.0; 3], [1.0, 0.0, 0.0], Some((-5.0, 5.0)));
        run.turns(gear);
        run.slides_on(gear, None, Some((0.0, 2.0)));
        run.geared(pinion, gear, 10.0, 20.0, false, false);
        run.racked(pinion, rack, 5.0, false);
        let mut out = json!({});
        run.finish(&mut out).unwrap();
        assert!(out["motion_note"].as_str().unwrap().ends_with("and the joints coupled to it follow"), "{out}");
        assert_eq!((h.args("joint.gear")[0]["a"].clone(), h.args("joint.gear")[0]["b"].clone()), (json!("Pinion axis"), json!("Gear axis")));
        assert_eq!((h.args("joint.rack_pinion")[0]["a"].clone(), h.args("joint.rack_pinion")[0]["b"].clone()), (json!("Pinion axis"), json!("Rack slide")));
        // A part with no joint of the motion its coupling drives is refused.
        for (rack_slides, gear_turns, command) in [(false, true, "joint.rack_pinion"), (true, false, "joint.gear")] {
            let mut h = Fake::<Coupler>::default();
            let mut run = Run::start(&mut h, &stems, "XY").unwrap();
            let (pinion, _) = run.part("Pinion").unwrap();
            let (rack, _) = run.part("Rack").unwrap();
            let (gear, _) = run.part("Gear").unwrap();
            run.turns(pinion);
            if rack_slides {
                run.slides(rack);
            } else {
                run.fixed(rack);
            }
            if gear_turns {
                run.turns(gear);
            } else {
                run.ball(gear, None, [0.0; 3]);
            }
            run.geared(pinion, gear, 10.0, 20.0, false, false);
            run.racked(pinion, rack, 5.0, false);
            match run.finish(&mut json!({})) {
                Err(Failure::Command(c, why)) => assert!(c == command && why.contains(if rack_slides { "Gear has no turning joint" } else { "Rack has no sliding joint" }), "{c}: {why}"),
                other => panic!("{command}: {other:?}"),
            }
        }
    }

    #[test]
    fn names_given_to_joints_stay_the_runs_own() {
        use crate::fake::Fake;
        // Three joints given one name, and a part's default name next to them: each is numbered
        // as the part-and-motion names are.
        let mut h = Fake::<Builder>::default();
        let stems = ["Ring", "Roller"].map(String::from);
        let mut run = Run::start(&mut h, &stems, "XY").unwrap();
        let (ring, _) = run.part("Ring").unwrap();
        let (roller, _) = run.part("Roller").unwrap();
        run.fixed(ring);
        for _ in 0..3 {
            let j = run.turns_about_own(roller, Some(ring), [5.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
            run.name_joint(j, "Ring axis");
        }
        let mut out = json!({});
        run.finish(&mut out).unwrap();
        assert_eq!(out["joints"], json!(["Ring mount", "Ring axis", "Ring axis 2", "Ring axis 2.2"]));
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
        const COMMANDS: &'static [&'static str] = &[
            "body.print_face",
            "browser.visibility",
            "component.activate",
            "component.create",
            "component.list",
            "document.inspect",
            "occurrence.copy",
            "occurrence.move",
            "plugin.preview",
            "solid.extrude",
            "timeline.add",
        ];
    }
    type Fake = crate::fake::Fake<Parts>;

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

    #[test]
    fn a_run_builds_in_the_placement_of_its_component_the_user_activated() {
        // A frame placed twice, where it was made and 50 along Y; the user works in the second
        // (issue #61).
        let mut h = Fake::default();
        let (frame, first) = h.add_component("Frame", None);
        let second = h.run("occurrence.copy", json!({"component": frame})).unwrap()["occurrence"].as_u64().unwrap();
        h.put(second, Place::shift([0.0, 50.0, 0.0]).matrix());
        h.run("component.activate", json!({"component": frame, "occurrence": second})).unwrap();
        let mut run = Run::start(&mut h, &["Plate".to_string()], "XY").unwrap();
        run.part("Plate").unwrap();
        assert_eq!(run.world([1.0, 2.0, 3.0]), [1.0, 52.0, 3.0]);
        run.feature("solid.extrude", json!({"operation": "new", "name": "Plate", "body_name": "Plate"})).unwrap();
        run.print_face([1.0, 2.0, 0.0]).unwrap();
        let plate = run.parts()[0].occurrence;
        run.finish(&mut json!({})).unwrap();
        // Made in that placement, its print face where it lies there, its sketches hidden there,
        // and the placement active again.
        assert_eq!(h.args("component.create").last().unwrap()["parent_path"], json!([second]));
        assert_eq!(h.args("body.print_face")[0]["point"], json!([1.0, 52.0, 0.0]));
        assert_eq!(h.args("browser.visibility")[0]["tree_folders"], json!([format!("o:{second}/{plate}/sketches")]));
        let back = json!({"component": frame, "occurrence": second, "path": [second]});
        assert_eq!(h.args("component.activate").last().unwrap(), &&back);
        assert_eq!(h.active_path, [second]);
        // Built in the design instead, the same placement is active again afterwards.
        let mut run = Run::start_in_design(&mut h, &["Bracket".to_string()], "XY").unwrap();
        run.part("Bracket").unwrap();
        assert_eq!(run.world([1.0, 2.0, 3.0]), [1.0, 2.0, 3.0]);
        run.finish(&mut json!({})).unwrap();
        assert!(h.args("component.create").last().unwrap().get("parent_path").is_none());
        assert_eq!(h.args("component.activate").last().unwrap(), &&back);
        // In its first placement, which activating the component alone takes: no path.
        h.run("component.activate", json!({"component": frame, "occurrence": first})).unwrap();
        let mut run = Run::start(&mut h, &["Strap".to_string()], "XY").unwrap();
        run.part("Strap").unwrap();
        assert_eq!(run.world([1.0, 2.0, 3.0]), [1.0, 2.0, 3.0]);
        run.finish(&mut json!({})).unwrap();
        assert!(h.args("component.create").last().unwrap().get("parent_path").is_none());
        assert_eq!(h.args("component.activate").last().unwrap(), &&json!({"component": frame}));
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
        assert!(near(world_of(&list, 9).point([0.0, 0.0, 0.0]), [0.0, 50.0, 0.0]), "any placement, not only the first");
        assert!(near(placement_of(&list, 7).point([0.0, 2.0, 3.0]), [8.0, 0.0, 3.0]));
        assert_eq!((path_of(&list, 8), path_of(&list, 9), path_of(&list, 99)), (vec![6, 8], vec![9], vec![99]));
        assert!(world_of(&list, 99).is_home());
    }

    /// A run of one plate, its print face marked at `point` before and once it is made, and its
    /// reply. `preview`: the answer the plugin hands the run, if any.
    fn plate(h: &mut Fake, preview: Option<bool>, point: V3) -> Value {
        let mut run = Run::start(h, &["Plate".to_string()], "XZ").unwrap();
        if let Some(preview) = preview {
            run = run.previewing(preview);
        }
        run.part("Plate").unwrap();
        run.print_face(point).unwrap();
        run.feature("solid.extrude", json!({"operation": "new", "name": "Plate", "body_name": "Plate"})).unwrap();
        run.print_face(point).unwrap();
        let mut out = json!({});
        run.finish(&mut out).unwrap();
        out
    }

    #[test]
    fn a_part_s_loads_are_judged_in_the_reply_and_a_weak_one_is_a_warning() {
        use crate::grain::{bend, hoop, Grain, X, Z};
        let mut h = Fake::default();
        let mut run = Run::start(&mut h, &["Post".to_string()], "XY").unwrap();
        run.part("Post").unwrap();
        run.feature("solid.extrude", json!({"operation": "new", "name": "Post", "body_name": "Post"})).unwrap();
        run.print_face([1.0, 2.0, 0.0]).unwrap();
        run.layers(Grain::new("PETG", "standing on its base").load(bend("the post", Z)).load(hoop("the clip hole", X).sized("a thick wall")));
        // Declared again: the last holds.
        run.layers(Grain::new("PETG", "standing on its base").load(bend("the post", Z)));
        let mut out = json!({});
        run.finish(&mut out).unwrap();
        assert_eq!(out["layer_lines"].as_array().map(Vec::len), Some(1));
        assert_eq!(out["layer_lines"][0]["body"], json!("Post"));
        assert!(out["layer_lines"][0].get("mitigated").is_none());
        let warnings = out["warnings"].as_array().unwrap();
        assert!(warnings.iter().any(|w| w.as_str().unwrap().starts_with("Post: the post: standing across the layers")), "{warnings:?}");
        assert_eq!(crate::grain::audit(&out, &[]).len(), 1);
        // A preview declares nothing.
        let mut h = Fake { preview: true, ..Fake::default() };
        let mut run = Run::start(&mut h, &["Post".to_string()], "XY").unwrap().previewing(true);
        run.part("Post").unwrap();
        run.layers(Grain::new("PETG", "flat").load(bend("the post", Z)));
        let mut out = json!({});
        run.finish(&mut out).unwrap();
        assert!(out.get("layer_lines").is_none() && out.get("warnings").is_none());
    }

    #[test]
    fn a_part_is_laid_on_its_print_face_where_it_was_made_and_a_refused_face_is_a_warning() {
        // Marked before the part is laid on XZ: in its own frame, which the mark follows.
        let mut h = Fake::default();
        let out = plate(&mut h, None, [3.0, 4.0, 0.0]);
        assert_eq!((h.print_faces.len(), &h.print_faces[0].0, &h.print_faces[0].2), (1, &"Plate".to_string(), &json!([3.0, 4.0, 0.0])));
        assert_eq!(out["print_faces"], json!(["Plate"]));
        // Asked before the body is there, SolidCraft refuses: the reply says so, and the part is made.
        assert!(out["warnings"][0].as_str().unwrap().starts_with("Plate has no print face: there is no body"), "{out}");
        assert!(h.names().iter().position(|c| *c == "body.print_face") < h.names().iter().position(|c| *c == "occurrence.move"));
        // Made in a component the user placed elsewhere: the point is where that puts it.
        let mut h = Fake::default();
        let fixture = h.run("component.create", json!({"name": "Fixture", "parent": 0})).unwrap();
        h.run("occurrence.move", json!({"occurrence": fixture["occurrence"], "to_matrix": Place::shift([0.0, 0.0, 100.0]).matrix()})).unwrap();
        plate(&mut h, None, [3.0, 4.0, 0.0]);
        assert_eq!(h.print_faces[0].2, json!([3.0, 4.0, 100.0]));
    }

    /// SolidCraft 0.51.2 as it answers a point over a bed chamfer that `solid.chamfer` cut: it takes
    /// the chamfer's flat bevel, named for the blend of the edge it replaced.
    struct Chamfered(Fake);

    impl Host for Chamfered {
        fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
            let marks = command == "body.print_face" && args.get("point").is_some();
            let mut reply = self.0.run(command, args)?;
            if marks {
                reply["face"] = json!("F2:blend(F1:-y|F1:-z)");
            }
            Ok(reply)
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
    fn a_print_face_on_a_chamfer_is_cleared_and_warned_of() {
        let mut h = Chamfered(Fake::default());
        let mut run = Run::start(&mut h, &["Tray".to_string()], "XY").unwrap();
        run.part("Tray").unwrap();
        run.feature("solid.extrude", json!({"operation": "new", "name": "Tray", "body_name": "Tray"})).unwrap();
        run.print_face([0.3, 0.0, 0.0]).unwrap();
        let mut out = json!({});
        run.finish(&mut out).unwrap();
        // Marked, then cleared: the part lies as drawn, and the reply says why.
        assert_eq!(h.0.args("body.print_face"), [&json!({"body": "Tray", "point": [0.3, 0.0, 0.0]}), &json!({"body": "Tray"})]);
        assert!(h.0.print_faces.is_empty() && out.get("print_faces").is_none());
        let warning = out["warnings"][0].as_str().unwrap();
        assert!(warning.starts_with("Tray has no print face") && warning.contains("F2:blend(F1:-y|F1:-z)"), "{warning}");
        // A chamfer's face, a piece of one or a copy of one; not a face beside one.
        assert!(is_blend("F2:blend(F1:-y|F1:-z)") && is_blend("F12:blend(F3:side:l1|F3:start)#2") && is_blend("F2:blend(F1:-y|F1:-z)@F5.1"));
        assert!(!is_blend("F1:-z") && !is_blend("F1:-z#[F2:blend(F1:-y|F1:-z),F1:-x]") && !is_blend("F3:start") && !is_blend("print face"));
    }

    /// SolidCraft as it answers a cut that splits the body in two: its far piece is a body of its
    /// own, which the reply lists as made.
    struct Splits(Fake);

    impl Host for Splits {
        fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
            let cut = args["operation"] == json!("cut");
            let mut reply = self.0.run(command, args)?;
            if cut {
                reply["created_bodies"] = json!(["Plate (1)"]);
            }
            Ok(reply)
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
    fn only_a_feature_that_makes_the_body_names_it() {
        let mut h = Splits(Fake::default());
        // A body of the user's takes the name the part asks for: SolidCraft names the part's
        // body otherwise, and the part takes the name it gave.
        h.0.add_block("Lid", 0, [0.0; 3], [1.0; 3]);
        let mut run = Run::start(&mut h, &["Plate".to_string(), "Lid".to_string()], "XY").unwrap();
        run.part("Plate").unwrap();
        assert_eq!(run.feature("solid.extrude", json!({"operation": "new", "name": "Plate", "body_name": "Plate"})).unwrap(), "Plate");
        // A slot cut through it parts off a piece: the part's body is the plate still, and the
        // print face goes on it.
        assert_eq!(run.feature("solid.extrude", json!({"operation": "cut", "targets": ["Plate"], "name": "Plate slot"})).unwrap(), "Plate");
        assert_eq!(run.body(), "Plate");
        run.print_face([1.0, 2.0, 0.0]).unwrap();
        run.part("Lid").unwrap();
        let lid = run.feature("solid.extrude", json!({"operation": "new", "name": "Lid (2)", "body_name": "Lid"})).unwrap();
        assert!(lid.starts_with("Body") && run.body() == lid, "{lid}");
        run.finish(&mut json!({})).unwrap();
        assert_eq!(h.0.args("body.print_face")[0]["body"], json!("Plate"));
    }

    #[test]
    fn a_preview_is_asked_once_and_marks_no_print_face() {
        // Asked the first time it is wanted, then kept: two marks, one question.
        let mut h = Fake::default();
        plate(&mut h, None, [3.0, 4.0, 0.0]);
        assert_eq!(h.args("plugin.preview").len(), 1);
        // A preview marks none, and its reply names none.
        let mut h = Fake { preview: true, ..Fake::default() };
        let out = plate(&mut h, None, [3.0, 4.0, 0.0]);
        assert!(h.args("body.print_face").is_empty() && out.get("print_faces").is_none() && out.get("warnings").is_none());
        assert_eq!(h.args("plugin.preview").len(), 1);
        // An answer the plugin read before the run is not asked again.
        let mut h = Fake { preview: true, ..Fake::default() };
        plate(&mut h, Some(true), [3.0, 4.0, 0.0]);
        assert!(h.args("plugin.preview").is_empty() && h.args("body.print_face").is_empty());
        let mut h = Fake::default();
        let mut run = Run::start(&mut h, &["Plate".to_string()], "XY").unwrap().previewing(false);
        assert!(!run.preview().unwrap());
        run.finish(&mut json!({})).unwrap();
        assert!(h.args("plugin.preview").is_empty());
    }

    #[test]
    fn copies_shifted_from_a_placed_part_take_a_call_each_and_stay_where_they_were_made() {
        let mut h = Fake::default();
        // On plane XZ: the set's X lies along the design's X, its Y along -Z.
        let mut run = Run::start(&mut h, &["Link".to_string()], "XZ").unwrap();
        let (link, _) = run.part("Link").unwrap();
        run.feature("solid.extrude", json!({"operation": "new", "name": "Link", "body_name": "Link"})).unwrap();
        // The first link turned a half turn about its X, 5 along the set's X and 2 along its Y.
        let first = Place::about_x(std::f64::consts::PI).then(&Place::shift([5.0, 2.0, 0.0]));
        run.place(link, first);
        let copies: Vec<usize> = (1..=3).map(|k| run.again_by(link, [11.0 * f64::from(k), 0.0, 0.0]).unwrap()).collect();
        // A copy's place is its source's, shifted; one made with again and placed is moved at the end.
        assert_eq!(run.parts()[copies[2]].place, first.then(&Place::shift([33.0, 0.0, 0.0])));
        let other = run.again(link, Place::shift([0.0, 0.0, 9.0])).unwrap();
        assert_eq!(other, 4);
        run.finish(&mut json!({})).unwrap();
        // The first link moved once, before its copies; each copy one call, never moved after.
        let names = h.names();
        let calls: Vec<&str> = names.iter().copied().filter(|c| c.starts_with("occurrence.")).collect();
        assert_eq!(calls, ["occurrence.move", "occurrence.copy", "occurrence.copy", "occurrence.copy", "occurrence.copy", "occurrence.move"]);
        assert_eq!(h.args("occurrence.copy")[0], &json!({"occurrence": h.comps[0].placed[0].0, "translate": [11.0, 0.0, 0.0]}));
        let at = |part: usize| h.placement(h.comps[0].placed[part].0).unwrap();
        let laid = first.then(&Place::on_plane("XZ"));
        assert_eq!(at(0), laid.matrix());
        // Turned as the first link is, 11, 22 and 33 further along X; the set's Y is the design's -Z.
        for k in 1..=3 {
            let mut want = laid.matrix();
            want[3] += 11.0 * k as f64;
            assert_eq!(at(k), want, "copy {k}");
        }
        assert_eq!(at(4), Place::shift([0.0, 0.0, 9.0]).then(&Place::on_plane("XZ")).matrix());
        // A part placed anew after its copies were made goes to its new place at the end.
        let mut h = Fake::default();
        let mut run = Run::start(&mut h, &["Link".to_string()], "XY").unwrap();
        let (link, _) = run.part("Link").unwrap();
        run.place(link, Place::shift([1.0, 0.0, 0.0]));
        run.again_by(link, [10.0, 0.0, 0.0]).unwrap();
        run.place(link, Place::shift([2.0, 0.0, 0.0]));
        run.finish(&mut json!({})).unwrap();
        assert_eq!(h.args("occurrence.move").len(), 2);
        assert_eq!((h.placement(h.comps[0].placed[0].0).unwrap()[3], h.placement(h.comps[0].placed[1].0).unwrap()[3]), (2.0, 11.0));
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
        plate(&mut h, None, [3.0, 4.0, 0.0]);
        assert_eq!(h.args("browser.visibility"), [&json!({"visible": false, "tree_folders": ["o:2/4/sketches"]})]);
        // Built in the design instead, the parts' folders are the design's own.
        let mut run = Run::start_in_design(&mut h, &["Bracket".to_string()], "XY").unwrap();
        run.part("Bracket").unwrap();
        let bracket = run.parts()[0].occurrence;
        run.finish(&mut json!({})).unwrap();
        assert_eq!(h.args("browser.visibility")[1], &json!({"visible": false, "tree_folders": [format!("o:{bracket}/sketches")]}));
    }
}
