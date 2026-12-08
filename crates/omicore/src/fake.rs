//! A fake SolidCraft host for the plugins' native tests. It records every command a plugin sends
//! and keeps a small model of the design they make: components and their placements, the
//! timeline's sketches and features with its history marker, the bodies the features make, joints
//! and their couplings, the plugin's own data in the design (`storage@0.1`), the design's user
//! parameters, bodies a test gives the shape of a box, a triangle mesh or a ball (so that face and
//! mesh queries have answers, and `model.mesh` refuses a mesh past SolidCraft's budget), the
//! faces bodies are marked to print on, the box round each body the plugin builds where it can
//! follow the features (so that a print face given off its part fails), sketches read back
//! (`sketch.inspect`) and boxes projected into a sketch (`sketch.project`), and whether the run is
//! a dialog's preview (`plugin.preview`). It answers from that model wherever a plugin reads the
//! answer, and answers any other command with `null`.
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
    /// Whether the plugin declares Edit ([`crate::edit::Edit`]): its manifest then lists Edit's
    /// commands too ([`crate::edit::COMMANDS`]).
    const EDIT: bool = false;
    /// Whether its Edit deletes joints in one call ([`crate::edit::Edit::joints_at_once`]): its
    /// manifest then lists [`crate::edit::AT_ONCE`] too.
    const JOINTS_AT_ONCE: bool = false;
}

/// The most bytes SolidCraft takes as a command's arguments or gives as its result: a run that
/// asks for more fails, even when the plugin goes on.
pub const MOST_JSON: usize = 1 << 20;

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

/// A joint that holds a placement to the design, or to another placement.
#[derive(Clone, Debug)]
pub struct Joined {
    /// Its id in the design.
    pub id: u64,
    /// Its name, by which a coupling or a drive can name it.
    pub name: String,
    /// The occurrence it holds.
    pub b: u64,
    /// How far it is driven (degrees, or mm for a slider).
    pub value: f64,
    /// The occurrence it holds `b` to (0: the design itself).
    pub a: u64,
    /// What it lets `b` do: `revolute`, `slider`, `rigid`, `ball`…
    pub kind: String,
    /// Its frame as given (`{occurrence, point, z}`), none for the occurrence's own.
    pub at: Value,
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
    /// Its sides a split made, and the split: SolidCraft names such a face `F<split>:section`.
    pub sections: Vec<(&'static str, u64)>,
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
                let name = match self.sections.iter().find(|(s, _)| s == side) {
                    Some((_, split)) => format!("F{split}:section"),
                    None => format!("F{}:{side}", self.feature),
                };
                (name, *n, axis, at)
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

}

impl Block {
    /// Its eight corners and twelve triangles, wound outward, as `model.mesh` gives a box's.
    fn mesh(&self) -> (Vec<[f64; 3]>, Vec<[u32; 3]>) {
        let (a, b) = (self.min, self.max);
        let p = vec![[a[0], a[1], a[2]], [b[0], a[1], a[2]], [b[0], b[1], a[2]], [a[0], b[1], a[2]], [a[0], a[1], b[2]], [b[0], a[1], b[2]], [b[0], b[1], b[2]], [a[0], b[1], b[2]]];
        let t = vec![[0, 2, 1], [0, 3, 2], [4, 5, 6], [4, 6, 7], [0, 1, 5], [0, 5, 4], [1, 2, 6], [1, 6, 5], [2, 3, 7], [2, 7, 6], [3, 0, 4], [3, 4, 7]];
        (p, t)
    }

    /// Its twelve edges as `model.edges` lists them: each named by the faces it joins.
    fn edges(&self) -> Vec<Value> {
        let faces = self.faces();
        let mut out = Vec::new();
        for (i, (na, a, axa, at_a)) in faces.iter().enumerate() {
            for (nb, b, axb, at_b) in faces.iter().skip(i + 1) {
                if axa == axb || a.iter().zip(b).all(|(x, y)| x == y) {
                    continue;
                }
                // The edge runs along the third axis, at the two faces' planes.
                let along = 3 - axa - axb;
                let (mut start, mut end) = ([0.0; 3], [0.0; 3]);
                start[*axa] = *at_a;
                end[*axa] = *at_a;
                start[*axb] = *at_b;
                end[*axb] = *at_b;
                start[along] = self.min[along];
                end[along] = self.max[along];
                let mid = [0, 1, 2].map(|k| (start[k] + end[k]) / 2.0);
                let mut names = [na.clone(), nb.clone()];
                names.sort();
                out.push(json!({"index": out.len(), "name": format!("{}|{}", names[0], names[1]), "start": start, "end": end, "mid": mid, "length": end[along] - start[along]}));
            }
        }
        out
    }
}

/// The box round a body the plugin built, as far as the fake follows the features that add to
/// it: an extrude or a revolve of a sketch the fake holds makes or joins it; a cut, an
/// intersection, a chamfer, a fillet or a hole never grows it. In the frame of the body's
/// component. `body.print_face` refuses a point well off it: one given in the wrong frame, or
/// for another part. A body that a feature the fake can't follow made or changed has none.
#[derive(Clone, Debug, PartialEq)]
pub struct Extent {
    pub body: String,
    pub min: [f64; 3],
    pub max: [f64; 3],
}

/// A length or an angle as a feature takes one: a number, or a number's text, maybe with its
/// unit (`2.5 mm`, `45 deg`); none for an expression the fake does not work out.
fn amount(v: &Value) -> Option<f64> {
    let text = || {
        let s = v.as_str()?.trim();
        s.strip_suffix("mm").or_else(|| s.strip_suffix("deg")).unwrap_or(s).trim().parse::<f64>().ok()
    };
    v.as_f64().or_else(text).filter(|x| x.is_finite())
}

/// The box round `points`.
fn bounds(points: &[[f64; 3]]) -> ([f64; 3], [f64; 3]) {
    points.iter().fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(lo, hi), p| ([0, 1, 2].map(|i| lo[i].min(p[i])), [0, 1, 2].map(|i| hi[i].max(p[i]))))
}

/// The placement a row-major 3 × 4 matrix (`occurrence.move`'s) stands for.
fn matrix_place(m: &[f64]) -> crate::model::Place {
    crate::model::Place { x: [m[0], m[4], m[8]], y: [m[1], m[5], m[9]], z: [m[2], m[6], m[10]], at: [m[3], m[7], m[11]] }
}

/// Every text in `v`, where a feature names the bodies it works on.
fn texts(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::String(s) => out.push(s.clone()),
        Value::Array(a) => a.iter().for_each(|x| texts(x, out)),
        Value::Object(o) => o.values().for_each(|x| texts(x, out)),
        _ => {}
    }
}

/// A body a test gave as a closed triangle mesh, wound outward, in world coordinates: `model.mesh`,
/// `inspect.measure`, `model.faces` and `inspect.classify_points` answer for it as they do for a
/// box. `faces` are the entries `model.faces` lists, as the test writes them (`name`,
/// `plane_normal`, `point`, `cylinder`…); with none, each set of triangles in one plane is a face of
/// its own. A point on the surface is on the first of them it lies on.
#[derive(Clone, Debug, PartialEq)]
pub struct MeshBody {
    /// Its name, and the feature that made it.
    pub name: String,
    pub feature: u64,
    pub positions: Vec<[f64; 3]>,
    pub triangles: Vec<[u32; 3]>,
    pub faces: Vec<Value>,
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// A ball a test made, in world coordinates: one round face, so that its mesh, unlike a box's,
/// grows as the chord asked for shrinks. `inspect.measure` counts it as SolidCraft counts a
/// sphere, and `model.mesh` gives it in bands whose chords sag at most the tolerance asked, or
/// refuses it past SolidCraft's budget.
#[derive(Clone, Debug, PartialEq)]
pub struct Ball {
    /// Its name, and the feature that made it.
    pub name: String,
    pub feature: u64,
    pub centre: [f64; 3],
    pub radius: f64,
}

impl Ball {
    /// Its mesh at `chord`: bands of latitude, each turn cut into twice as many chords, as many
    /// as keep each chord within `chord` of the sphere; a triangle fan at each pole.
    fn mesh(&self, chord: f64) -> (Vec<[f64; 3]>, Vec<[u32; 3]>) {
        let step = 2.0 * (1.0 - (chord / self.radius).min(1.0)).acos();
        let n = ((std::f64::consts::PI / step.max(1e-9)).ceil() as usize).clamp(2, 1 << 12);
        let (c, r) = (self.centre, self.radius);
        let mut p = vec![[c[0], c[1], c[2] - r]];
        for i in 1..n {
            let lat = -std::f64::consts::FRAC_PI_2 + std::f64::consts::PI * i as f64 / n as f64;
            for j in 0..2 * n {
                let lon = std::f64::consts::PI * j as f64 / n as f64;
                p.push([c[0] + r * lat.cos() * lon.cos(), c[1] + r * lat.cos() * lon.sin(), c[2] + r * lat.sin()]);
            }
        }
        p.push([c[0], c[1], c[2] + r]);
        let top = (p.len() - 1) as u32;
        let ring = |i: usize, j: usize| (1 + (i - 1) * 2 * n + j % (2 * n)) as u32;
        let mut t = Vec::new();
        for j in 0..2 * n {
            t.push([0, ring(1, j + 1), ring(1, j)]);
            t.push([top, ring(n - 1, j), ring(n - 1, j + 1)]);
        }
        for i in 1..n - 1 {
            for j in 0..2 * n {
                t.push([ring(i, j), ring(i, j + 1), ring(i + 1, j + 1)]);
                t.push([ring(i, j), ring(i + 1, j + 1), ring(i + 1, j)]);
            }
        }
        (p, t)
    }

    /// The triangles and corners of its mesh at `chord`, without making it.
    fn counts(&self, chord: f64) -> (usize, usize) {
        let step = 2.0 * (1.0 - (chord / self.radius).min(1.0)).acos();
        let n = ((std::f64::consts::PI / step.max(1e-9)).ceil() as usize).clamp(2, 1 << 12);
        (4 * n * (n - 1), 2 + 2 * n * (n - 1))
    }
}

/// The most triangles and distinct corners `model.mesh` hands a plugin: SolidCraft refuses a
/// request for more, and SolidCraft 0.51.2 ends the run that made it.
const MESH_TRIANGLES: usize = 16384;
const MESH_CORNERS: usize = 8192;

impl MeshBody {
    fn corners(&self, t: [u32; 3]) -> [[f64; 3]; 3] {
        t.map(|i| self.positions[i as usize])
    }

    /// A triangle's outward unit normal and its area.
    fn normal(&self, t: [u32; 3]) -> ([f64; 3], f64) {
        let [a, b, c] = self.corners(t);
        let n = cross3(sub3(b, a), sub3(c, a));
        let len = dot3(n, n).sqrt();
        if len < 1e-300 {
            return ([0.0; 3], 0.0);
        }
        (n.map(|v| v / len), len / 2.0)
    }

    fn bbox(&self) -> ([f64; 3], [f64; 3]) {
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for p in &self.positions {
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        (lo, hi)
    }

    fn volume(&self) -> f64 {
        self.triangles.iter().map(|t| {
            let [a, b, c] = self.corners(*t);
            dot3(a, cross3(b, c)) / 6.0
        }).sum()
    }

    /// The faces `model.faces` lists: the test's, or one for each plane its triangles lie in.
    fn listed_faces(&self) -> Vec<Value> {
        if !self.faces.is_empty() {
            return self.faces.iter().enumerate().map(|(i, f)| {
                let mut f = f.clone();
                f["index"] = json!(i);
                if f.get("exact").is_none() {
                    f["exact"] = json!(true);
                }
                f
            }).collect();
        }
        let mut planes: Vec<([f64; 3], f64, f64, [f64; 3], [f64; 3])> = Vec::new();
        for t in &self.triangles {
            let (n, area) = self.normal(*t);
            if area <= 0.0 {
                continue;
            }
            let [a, b, c] = self.corners(*t);
            let centre = [0, 1, 2].map(|k| (a[k] + b[k] + c[k]) / 3.0);
            let offset = dot3(n, a);
            match planes.iter_mut().find(|(m, o, ..)| dot3(*m, n) > 1.0 - 1e-9 && (o - offset).abs() < 1e-6) {
                Some((_, _, sum, weighted, _)) => {
                    *sum += area;
                    for k in 0..3 {
                        weighted[k] += centre[k] * area;
                    }
                }
                None => planes.push((n, offset, area, centre.map(|v| v * area), centre)),
            }
        }
        planes
            .iter()
            .enumerate()
            .map(|(i, (n, _, area, weighted, point))| {
                json!({"index": i, "name": format!("F{}:{i}", self.feature), "exact": true, "area": area, "centroid": weighted.map(|v| v / area), "plane_normal": n, "point": point})
            })
            .collect()
    }

    /// The point of triangle `t` nearest `p`, and its distance.
    fn nearest_on(&self, t: [u32; 3], p: [f64; 3]) -> f64 {
        let [a, b, c] = self.corners(t);
        let (n, area) = self.normal(t);
        if area <= 0.0 {
            return f64::INFINITY;
        }
        let d = dot3(sub3(p, a), n);
        let q = sub3(p, n.map(|v| v * d));
        // Inside the triangle: the plane's distance; else the nearest edge's.
        let inside = [(a, b), (b, c), (c, a)].iter().all(|(u, v)| dot3(cross3(sub3(*v, *u), sub3(q, *u)), n) >= -1e-12);
        if inside {
            return d.abs();
        }
        [(a, b), (b, c), (c, a)]
            .iter()
            .map(|(u, v)| {
                let e = sub3(*v, *u);
                let s = (dot3(sub3(p, *u), e) / dot3(e, e).max(1e-300)).clamp(0.0, 1.0);
                let w = sub3(p, [u[0] + e[0] * s, u[1] + e[1] * s, u[2] + e[2] * s]);
                dot3(w, w).sqrt()
            })
            .fold(f64::INFINITY, f64::min)
    }

    /// Where `p` lies, as `inspect.classify_points` says: on the surface (the face it is on, and
    /// the outward normal there), inside or outside, to a micrometre.
    fn classify(&self, p: [f64; 3]) -> Value {
        const TOL: f64 = 1e-6;
        let mut best: Option<(f64, [u32; 3])> = None;
        for t in &self.triangles {
            let d = self.nearest_on(*t, p);
            if best.is_none_or(|(b, _)| d < b) {
                best = Some((d, *t));
            }
        }
        if let Some((d, t)) = best.filter(|(d, _)| *d <= TOL) {
            let _ = d;
            let (n, _) = self.normal(t);
            let faces = self.listed_faces();
            let face = faces.iter().find(|f| {
                if let Some(c) = f.get("cylinder").filter(|c| c.is_object()) {
                    let (Some(o), Some(axis), Some(r)) = (point(&c["origin"]), point(&c["axis"]), c["radius"].as_f64()) else { return false };
                    let w = sub3(p, o);
                    let along = dot3(w, axis);
                    let radial = sub3(w, axis.map(|v| v * along));
                    return (dot3(radial, radial).sqrt() - r).abs() <= 1e-4;
                }
                match (point(&f["plane_normal"]), point(&f["point"])) {
                    (Some(m), Some(q)) => dot3(m, n) > 0.999 && dot3(sub3(p, q), m).abs() <= TOL,
                    _ => false,
                }
            });
            let name = face.and_then(|f| f["name"].as_str()).map_or_else(|| format!("F{}:mesh", self.feature), str::to_owned);
            return json!({"class": "on", "face": name, "normal": n});
        }
        // Inside when a ray from it crosses the surface an odd number of times; the ray's way is
        // one no box face or round number lies along.
        let dir = [0.5773502691896258, 0.5773502691896257 + 1e-7, 0.5773502691896259 - 2e-7];
        let mut crossings = 0;
        for t in &self.triangles {
            let [a, b, c] = self.corners(*t);
            let (e1, e2) = (sub3(b, a), sub3(c, a));
            let h = cross3(dir, e2);
            let det = dot3(e1, h);
            if det.abs() < 1e-15 {
                continue;
            }
            let s = sub3(p, a);
            let u = dot3(s, h) / det;
            let q = cross3(s, e1);
            let v = dot3(dir, q) / det;
            let along = dot3(e2, q) / det;
            if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && along > 0.0 {
                crossings += 1;
            }
        }
        json!({"class": if crossings % 2 == 1 { "inside" } else { "outside" }})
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
    /// The path to the placement the active component was activated through, from the design's
    /// occurrence down, as `component.list`'s `active_path` gives it: empty for a component
    /// activated alone. Making a component activates it through its new placement.
    pub active_path: Vec<u64>,
    /// The progress reports the plugin sent, which SolidCraft counts as host calls.
    pub progress: usize,
    /// The lines the plugin logged for the Messages panel, in order.
    pub messages: Vec<(crate::Level, String)>,
    /// The bodies the plugin or the test hid (`browser.visibility`).
    pub hidden: Vec<String>,
    /// The bodies a test gave as triangle meshes, so that the queries a box answers have answers
    /// for other shapes too.
    pub meshes: Vec<MeshBody>,
    /// The balls a test made, whose mesh grows as the chord shrinks ([`Ball`]).
    pub balls: Vec<Ball>,
    /// The placements that are grounded: SolidCraft moves none of them.
    pub grounded: Vec<u64>,
    /// The run is a dialog's preview: `plugin.preview` answers `{"preview": true}`.
    pub preview: bool,
    /// The boxes round the bodies the plugin built, where the fake follows every feature that
    /// added to them ([`Extent`]).
    pub extents: Vec<Extent>,
    /// The sketch `sketch.create` opened and `sketch.finish` closes, which `sketch.project` draws in.
    pub editing: Option<u64>,
    /// The component each copy `occurrence.copy` placed under a `parent` of its own lies in, by its
    /// occurrence: `component.list` gives it as that placement's parent, as SolidCraft does.
    pub copied_into: Vec<(u64, u64)>,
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
            active_path: Vec::new(),
            progress: 0,
            messages: Vec::new(),
            hidden: Vec::new(),
            meshes: Vec::new(),
            balls: Vec::new(),
            grounded: Vec::new(),
            preview: false,
            extents: Vec::new(),
            editing: None,
            copied_into: Vec::new(),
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
        self.blocks.push(Block { name: name.into(), feature: id, min, max, sections: Vec::new() });
        id
    }

    /// A body of the user's own given as a closed triangle mesh (see [`MeshBody`]), named `name`
    /// (its feature and its body), in world coordinates, in `component` (0: the design itself),
    /// after everything there is. `faces` are what `model.faces` lists for it; none: one face for
    /// each plane its triangles lie in.
    pub fn add_mesh(&mut self, name: &str, component: u64, positions: Vec<[f64; 3]>, triangles: Vec<[u32; 3]>, faces: Vec<Value>) -> u64 {
        let id = self.id();
        self.timeline.push(Feat { id, name: name.into(), component, kind: "mesh".into(), body: Some(name.into()), args: Value::Null, error: None });
        self.meshes.push(MeshBody { name: name.into(), feature: id, positions, triangles, faces });
        id
    }

    fn mesh_body(&self, body: &str) -> Option<&MeshBody> {
        self.meshes.iter().find(|m| m.name == body)
    }

    /// A ball of the user's own (see [`Ball`]), named `name` (its feature and its body), about
    /// `centre` in the world, in `component` (0: the design itself), after everything there is.
    pub fn add_ball(&mut self, name: &str, component: u64, centre: [f64; 3], radius: f64) -> u64 {
        let id = self.id();
        self.timeline.push(Feat { id, name: name.into(), component, kind: "solid.sphere".into(), body: Some(name.into()), args: Value::Null, error: None });
        self.balls.push(Ball { name: name.into(), feature: id, centre, radius });
        id
    }

    fn ball(&self, body: &str) -> Option<&Ball> {
        self.balls.iter().find(|b| b.name == body)
    }

    /// The placement a body's component was made at (none: where it was made, or the design).
    fn placement_of_body(&self, body: &str) -> Option<crate::model::Place> {
        let feat = self.timeline.iter().find(|f| f.body.as_deref() == Some(body))?;
        let comp = self.comps.iter().find(|c| c.id == feat.component)?;
        let m = comp.placed.first()?.1.as_ref()?;
        Some(crate::model::Place { x: [m[0], m[4], m[8]], y: [m[1], m[5], m[9]], z: [m[2], m[6], m[10]], at: [m[3], m[7], m[11]] })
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

/// The plane a sketch feature lies on, as [`crate::sketch::Sketch`] writes one: its origin and its
/// sketch x and y, in its component's frame. An origin plane takes SolidCraft's axes (XY: +X, +Y;
/// XZ: +X, −Z; YZ: +Y, +Z); an offset one moves along its base's normal.
fn sketch_frame(plane: &Value) -> ([f64; 3], [f64; 3], [f64; 3]) {
    let origin_plane = |name: &str| match name {
        "XZ" => ([0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
        "YZ" => ([0.0; 3], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        _ => ([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    };
    match plane["type"].as_str() {
        Some("custom") => {
            let p = &plane["plane"];
            (point(&p["origin"]).unwrap_or([0.0; 3]), point(&p["x_dir"]).unwrap_or([1.0, 0.0, 0.0]), point(&p["y_dir"]).unwrap_or([0.0, 1.0, 0.0]))
        }
        Some("offset") => {
            let (o, x, y) = origin_plane(plane["base"]["name"].as_str().unwrap_or("XY"));
            let d = plane["distance"].as_str().and_then(|d| d.trim().parse::<f64>().ok()).or_else(|| plane["distance"].as_f64()).unwrap_or(0.0);
            let n = cross3(x, y);
            ([0, 1, 2].map(|k| o[k] + d * n[k]), x, y)
        }
        _ => origin_plane(plane["name"].as_str().unwrap_or("XY")),
    }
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
            let gone = self.timeline.remove(i);
            if let Some(m) = self.marker {
                if i < m {
                    self.marker = Some(m - 1);
                }
            }
            match gone.kind.as_str() {
                // The box a split cut is whole again: the piece the split made goes back into it.
                "solid.split_body" => {
                    if let Some(k) = self.blocks.iter().position(|b| b.feature == id) {
                        let piece = self.blocks.remove(k);
                        if let Some(kept) = self.blocks.iter_mut().find(|b| b.sections.iter().any(|(_, s)| *s == id)) {
                            kept.min = [0, 1, 2].map(|i| kept.min[i].min(piece.min[i]));
                            kept.max = [0, 1, 2].map(|i| kept.max[i].max(piece.max[i]));
                            kept.sections.retain(|(_, s)| *s != id);
                        }
                    }
                }
                // A body moved into a component is back where it came from.
                "body.transfer" => {
                    let from = gone.args["from"].as_u64().unwrap_or(0);
                    if let Some(f) = self.timeline.iter_mut().find(|f| f.body.as_deref() == gone.args["body"].as_str()) {
                        f.component = from;
                    }
                }
                _ => {}
            }
        }
    }

    fn joint(&self, key: &Value) -> Option<usize> {
        self.joints.iter().position(|j| key.as_u64() == Some(j.id) || key.as_str() == Some(j.name.as_str()))
    }
}

/// The inputs SolidCraft hands `entry` of the plugin whose `plugin.json` is `manifest` when a
/// script calls it with `params`, for an entry without a dialog hook: those whose conditions
/// (`x-solidcraft-visible-when`) hold as SolidCraft reads the call. A field the call leaves out,
/// or one hidden by its own condition, is missing, and matches neither `eq` nor `in`. Inputs the
/// entry does not declare (`op`) pass as they are.
pub fn passed(manifest: &str, entry: &str, params: &Value) -> Value {
    let m: Value = serde_json::from_str(manifest).expect("the manifest is JSON");
    let schema = m["runtime"]["entries"].as_array().and_then(|all| all.iter().find(|e| e["name"] == json!(entry))).unwrap_or_else(|| panic!("the manifest has no entry {entry}"));
    // Each property with its definition inlined, as SolidCraft inlines a `$ref`.
    let mut properties = serde_json::Map::new();
    for (key, property) in schema["input_schema"]["properties"].as_object().into_iter().flatten() {
        let mut full = property.get("$ref").and_then(Value::as_str).and_then(|r| m["$defs"].get(r.trim_start_matches("#/$defs/"))).and_then(Value::as_object).cloned().unwrap_or_default();
        full.extend(property.as_object().into_iter().flatten().filter(|(k, _)| *k != "$ref").map(|(k, v)| (k.clone(), v.clone())));
        properties.insert(key.clone(), Value::Object(full));
    }
    fn equal(a: &Value, b: &Value) -> bool {
        match (a.as_f64(), b.as_f64()) {
            (Some(x), Some(y)) => x == y,
            _ => a == b,
        }
    }
    fn holds(condition: &Value, properties: &serde_json::Map<String, Value>, values: &Value, depth: u8) -> bool {
        if let Some(all) = condition.get("all").and_then(Value::as_array) {
            return all.iter().all(|c| holds(c, properties, values, depth));
        }
        if let Some(any) = condition.get("any").and_then(Value::as_array) {
            return any.iter().any(|c| holds(c, properties, values, depth));
        }
        if let Some(not) = condition.get("not") {
            return !holds(not, properties, values, depth);
        }
        let key = condition["field"].as_str().unwrap_or_default();
        let value = values.get(key).filter(|v| !v.is_null()).filter(|_| shows(key, properties, values, depth + 1));
        match (condition.get("eq"), condition.get("in").and_then(Value::as_array)) {
            (Some(eq), _) => value.is_some_and(|v| equal(v, eq)),
            (_, Some(among)) => value.is_some_and(|v| among.iter().any(|x| equal(v, x))),
            _ => false,
        }
    }
    fn shows(key: &str, properties: &serde_json::Map<String, Value>, values: &Value, depth: u8) -> bool {
        depth > 16 || properties.get(key).and_then(|p| p.get("x-solidcraft-visible-when")).is_none_or(|c| holds(c, properties, values, depth))
    }
    let mut out = serde_json::Map::new();
    for (key, value) in params.as_object().into_iter().flatten() {
        if !properties.contains_key(key) || shows(key, &properties, params, 0) {
            out.insert(key.clone(), value.clone());
        }
    }
    Value::Object(out)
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
        let listed = P::COMMANDS.contains(&command) || P::EDIT && (crate::edit::COMMANDS.contains(&command) || P::JOINTS_AT_ONCE && command == crate::edit::AT_ONCE);
        assert!(listed, "{command} is not in the manifest's commands");
        let size = args.to_string().len();
        assert!(size <= MOST_JSON, "{command}'s arguments are {size} bytes: SolidCraft takes at most 1 MiB and fails the run");
        self.calls.push((command.into(), args.clone()));
        let reply = self.answer(command, args)?;
        let size = reply.to_string().len();
        assert!(size <= MOST_JSON, "{command}'s reply is {size} bytes: SolidCraft gives at most 1 MiB and fails the run");
        Ok(reply)
    }
    fn progress(&mut self, _: f32, _: &str) {
        self.progress += 1;
    }
    fn cancelled(&mut self) -> bool {
        false
    }
    fn open_form(&mut self, entry: &str, params: &Value) -> Result<(), Failure> {
        self.forms.push((entry.into(), params.clone()));
        Ok(())
    }
    fn log(&mut self, level: crate::Level, message: &str) {
        self.messages.push((level, message.to_owned()));
    }
    fn read_data(&mut self, offset: u64, len: u32) -> Result<Vec<u8>, Failure> {
        assert!((1..=MOST_JSON as u32).contains(&len), "storage.get-document reads 1 byte to 1 MiB, not {len}");
        self.calls.push(("storage.get-document".into(), json!({"offset": offset, "len": len})));
        let bytes = if self.storage.is_null() { Vec::new() } else { serde_json::to_vec(&self.storage).unwrap_or_default() };
        let start = usize::try_from(offset).unwrap_or(usize::MAX).min(bytes.len());
        let end = start.saturating_add(len as usize).min(bytes.len());
        Ok(bytes[start..end].to_vec())
    }
}

impl<P: Plugin> Fake<P> {
    /// The answer to `command`, from the model.
    fn answer(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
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
                    out["bodies"] = json!(self.bodies().into_iter().map(|(b, f)| json!({"name": b, "feature": f, "visible": !self.hidden.contains(&b)})).collect::<Vec<_>>());
                }
                out
            }
            "browser.visibility" => {
                let visible = args["visible"].as_bool().unwrap_or(true);
                let shown = self.bodies();
                for item in args["items"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                    if shown.iter().any(|(b, _)| b == item) {
                        self.hidden.retain(|h| h != item);
                        if !visible {
                            self.hidden.push(item.to_owned());
                        }
                    }
                }
                Value::Null
            }
            "component.list" => {
                // Each component's bodies, by the features that made them: their names when asked
                // for (`"bodies": true`), else how many, as SolidCraft lists them.
                let shown = self.bodies();
                let names = args["bodies"] == json!(true);
                let bodies_of = |id: u64| -> Value {
                    let made_in = |b: &String| self.timeline.iter().any(|f| f.component == id && f.body.as_ref() == Some(b));
                    let mine: Vec<String> = shown.iter().map(|(b, _)| b.clone()).filter(made_in).collect();
                    if names { json!(mine) } else { json!(mine.len()) }
                };
                let mut components = vec![json!({"id": 0, "name": "Untitled", "parent": null, "occurrences": [], "bodies": bodies_of(0)})];
                for c in &self.comps {
                    let placed: Vec<Value> = c
                        .placed
                        .iter()
                        .enumerate()
                        .map(|(k, (id, at))| {
                            let parent = self.copied_into.iter().find(|(o, _)| o == id).map_or(c.parent, |(_, p)| *p);
                            let mut o = json!({"id": id, "name": format!("{}:{}", c.name, k + 1), "parent": parent, "grounded": self.grounded.contains(id)});
                            if let Some(m) = at {
                                // Rows: the images of X, Y and Z, then the origin's.
                                o["transform"] = json!([[m[0], m[4], m[8], 0.0], [m[1], m[5], m[9], 0.0], [m[2], m[6], m[10], 0.0], [m[3], m[7], m[11], 1.0]]);
                            }
                            o
                        })
                        .collect();
                    components.push(json!({"id": c.id, "name": c.name, "parent": c.parent, "occurrences": placed, "bodies": bodies_of(c.id)}));
                }
                json!({"active": self.active, "active_path": self.active_path, "components": components})
            }
            "component.create" => {
                let name = name.unwrap_or_default();
                assert!(!self.comps.iter().any(|c| c.name.eq_ignore_ascii_case(&name)), "another component is called `{name}`");
                let component = self.id();
                let occurrence = self.id();
                let parent = args["parent"].as_u64().expect("a part names the component it goes into");
                // Grounded when the call asks. (SolidCraft grounds the design's first part unless
                // told otherwise; the fake leaves that to the tests that need it.)
                let grounded = args["grounded"].as_bool().unwrap_or(false);
                // Made active through its placement in the parent's placement the call names, else
                // the one the parent is active through, else the parent's first.
                let mut path: Vec<u64> = match args.get("parent_path").and_then(Value::as_array) {
                    Some(given) => {
                        let given: Vec<u64> = given.iter().map(|o| o.as_u64().expect("a parent_path of occurrence ids")).collect();
                        let holds = given.last().map_or(0, |o| self.placed_component(*o).map_or(u64::MAX, |c| c.id));
                        assert_eq!(holds, parent, "parent_path {given:?} belongs to another component than {parent}");
                        given
                    }
                    None if parent == self.active && !self.active_path.is_empty() => self.active_path.clone(),
                    None => self.first_path(parent),
                };
                self.comps.push(Comp { id: component, name: name.clone(), parent, placed: vec![(occurrence, None)] });
                if grounded {
                    self.grounded.push(occurrence);
                }
                path.push(occurrence);
                self.active_path = path;
                self.active = component;
                json!({"component": component, "occurrence": occurrence, "name": name, "grounded": grounded})
            }
            "component.from_bodies" => {
                // A component of its own for each body, named after it, in the design, its body moved
                // into it where it is; the design's first part is grounded. (The fake no longer
                // knows the bodies' boxes, kept in their components' frames.)
                self.extents.clear();
                let mut made = Vec::new();
                for body in args["bodies"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                    let Some(i) = self.timeline.iter().position(|f| f.body.as_deref() == Some(body)) else { return fail(format!("there is no body called `{body}`")) };
                    let mut name = body.to_owned();
                    let mut k = 2;
                    while self.comps.iter().any(|c| c.name.eq_ignore_ascii_case(&name)) {
                        name = format!("{body} ({k})");
                        k += 1;
                    }
                    let (component, occurrence) = (self.id(), self.id());
                    if self.comps.is_empty() {
                        self.grounded.push(occurrence);
                    }
                    self.comps.push(Comp { id: component, name, parent: 0, placed: vec![(occurrence, None)] });
                    let from = self.timeline[i].component;
                    self.timeline[i].component = component;
                    let feature = self.id();
                    self.insert(Feat { id: feature, name: format!("BodyTransfer{}", made.len() + 1), component, kind: "body.transfer".into(), body: None, args: json!({"body": body, "from": from}), error: None });
                    made.push(json!({"body": body, "component": component, "feature": feature}));
                }
                json!({"components": made})
            }
            "occurrence.ground" => {
                let occurrence = args["occurrence"].as_u64().unwrap();
                assert!(self.placement_slot(occurrence), "occurrence {occurrence} is gone");
                let grounded = args["grounded"].as_bool().unwrap_or(!self.grounded.contains(&occurrence));
                self.grounded.retain(|o| *o != occurrence);
                if grounded {
                    self.grounded.push(occurrence);
                }
                json!({"occurrence": occurrence, "grounded": grounded, "moved": [], "errors": [], "conflicts": []})
            }
            "solid.split_body" => {
                // A box cut by a plane square to one of its axes, inside it: the box keeps the side the
                // plane's normal points to, and the other side is a box of its own, named as
                // SolidCraft names it, `<body> (1)`.
                let body = args["body"].as_str().unwrap_or_default().to_owned();
                let Some(k) = self.blocks.iter().position(|b| b.name == body) else { return fail(format!("the fake splits only boxes; `{body}` is none")) };
                let (Some(origin), Some(normal)) = (point(&args["plane"]["origin"]), point(&args["plane"]["normal"])) else { return fail("the fake splits by a plane {origin, normal}".into()) };
                let Some(axis) = (0..3).find(|i| normal[*i].abs() > 1.0 - 1e-9) else { return fail("the fake splits by planes square to an axis".into()) };
                let at = origin[axis];
                let block = self.blocks[k].clone();
                if at <= block.min[axis] + 1e-9 || at >= block.max[axis] - 1e-9 {
                    return fail(format!("the plane misses `{body}`"));
                }
                if let Some(n) = &name {
                    if self.timeline.iter().any(|f| f.name.eq_ignore_ascii_case(n)) {
                        return fail(format!("another feature is called `{n}`"));
                    }
                }
                let mut other = 1;
                let mut made = format!("{body} ({other})");
                while self.timeline.iter().any(|f| f.body.as_deref() == Some(made.as_str())) {
                    other += 1;
                    made = format!("{body} ({other})");
                }
                let id = self.id();
                let (mut kept, mut cut) = (block.clone(), Block { name: made.clone(), feature: id, ..block.clone() });
                // The new faces on the cut are the split's: `F<split>:section`.
                const SIDES: [(&str, &str); 3] = [("-x", "+x"), ("-y", "+y"), ("-z", "+z")];
                let (low_side, high_side) = SIDES[axis];
                if normal[axis] > 0.0 {
                    kept.min[axis] = at;
                    cut.max[axis] = at;
                    kept.sections.push((low_side, id));
                    cut.sections.push((high_side, id));
                } else {
                    kept.max[axis] = at;
                    cut.min[axis] = at;
                    kept.sections.push((high_side, id));
                    cut.sections.push((low_side, id));
                }
                self.blocks[k] = kept;
                self.blocks.push(cut);
                let component = self.timeline.iter().find(|f| f.body.as_deref() == Some(body.as_str())).map_or(self.active, |f| f.component);
                self.insert(Feat { id, name: name.unwrap_or_else(|| format!("Split{id}")), component, kind: command.into(), body: Some(made.clone()), args: args.clone(), error: None });
                let all: Vec<String> = self.bodies().into_iter().map(|(b, _)| b).collect();
                json!({"feature": id, "bodies": all, "created_bodies": [made], "changed_bodies": [body], "removed_bodies": []})
            }
            "component.activate" => {
                // As SolidCraft does, a component there is not is refused (the design is "root").
                let id = args["component"].as_u64().unwrap_or(0);
                if id != 0 && !self.comps.iter().any(|c| c.id == id) {
                    return fail(format!("no component `{id}`"));
                }
                self.active = id;
                self.active_occurrence = args.get("occurrence").and_then(Value::as_u64);
                if let Some(o) = self.active_occurrence {
                    assert!(self.comps.iter().any(|c| c.id == self.active && c.placed.iter().any(|(id, _)| *id == o)), "occurrence {o} is not a placement of component {}", self.active);
                }
                // Through the path given, which ends at the occurrence; else the occurrence in the
                // first placements of what holds it; the component alone without one.
                self.active_path = match (args.get("path").and_then(Value::as_array), self.active_occurrence) {
                    (Some(path), Some(o)) => {
                        let path: Vec<u64> = path.iter().map(|p| p.as_u64().expect("a path of occurrence ids")).collect();
                        assert_eq!(path.last(), Some(&o), "the path {path:?} and the occurrence {o} disagree");
                        path
                    }
                    (Some(_), None) => return fail("`occurrence` must be an id or name".into()),
                    (None, Some(o)) => {
                        let mut path = self.placed_component(o).map(|c| self.first_path(c.parent)).unwrap_or_default();
                        path.push(o);
                        path
                    }
                    (None, None) => Vec::new(),
                };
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
                    // Its counts, as SolidCraft's are: a box's, a sphere's, and those of a body a
                    // test gave as a mesh, which stands for a solid of that shape: the faces
                    // `model.faces` lists, with no more corners than its mesh's and an edge for
                    // each side its triangles share.
                    if let Some(block) = self.block(d) {
                        let s = [0, 1, 2].map(|i| block.max[i] - block.min[i]);
                        b["bbox"] = json!({"min": block.min, "max": block.max});
                        b["volume_mm3"] = json!(s[0] * s[1] * s[2]);
                        b["area_mm2"] = json!(2.0 * (s[0] * s[1] + s[1] * s[2] + s[2] * s[0]));
                        b["center_of_mass"] = json!([0, 1, 2].map(|i| (block.min[i] + block.max[i]) / 2.0));
                        b["vertices"] = json!(8);
                        b["edges"] = json!(12);
                        b["faces"] = json!(6);
                        b["face_types"] = json!({"plane": 6});
                        b["measured_by"] = json!("smlib");
                    } else if let Some(m) = self.mesh_body(d) {
                        let (lo, hi) = m.bbox();
                        let area: f64 = m.triangles.iter().map(|t| m.normal(*t).1).sum();
                        b["bbox"] = json!({"min": lo, "max": hi});
                        b["volume_mm3"] = json!(m.volume());
                        b["area_mm2"] = json!(area);
                        let faces = m.listed_faces();
                        let mut types = serde_json::Map::new();
                        for f in &faces {
                            let kind = if f.get("plane_normal").is_some_and(|n| !n.is_null()) {
                                "plane"
                            } else if f.get("cylinder").is_some_and(|c| !c.is_null()) {
                                "cylinder"
                            } else {
                                "other"
                            };
                            let n = types.get(kind).and_then(Value::as_u64).unwrap_or(0);
                            types.insert(kind.into(), json!(n + 1));
                        }
                        b["vertices"] = json!(m.positions.len());
                        b["edges"] = json!(m.triangles.len() * 3 / 2);
                        b["faces"] = json!(faces.len());
                        b["face_types"] = Value::Object(types);
                        b["measured_by"] = json!("smlib");
                    } else if let Some(ball) = self.ball(d) {
                        let (c, r) = (ball.centre, ball.radius);
                        b["bbox"] = json!({"min": c.map(|x| x - r), "max": c.map(|x| x + r)});
                        b["volume_mm3"] = json!(4.0 / 3.0 * std::f64::consts::PI * r.powi(3));
                        b["area_mm2"] = json!(4.0 * std::f64::consts::PI * r * r);
                        b["center_of_mass"] = json!(c);
                        b["vertices"] = json!(2);
                        b["edges"] = json!(1);
                        b["faces"] = json!(1);
                        b["face_types"] = json!({"sphere": 1});
                        b["measured_by"] = json!("smlib");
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
                if let Some(m) = self.mesh_body(body) {
                    return Ok(json!({"body": body, "faces": m.listed_faces()}));
                }
                let Some(block) = self.block(body) else {
                    // A body the fake knows no shape of has faces it cannot list; one there is not
                    // is refused, as SolidCraft refuses it.
                    if self.bodies().iter().any(|(b, _)| b == body) {
                        return Ok(json!({"body": body, "faces": []}));
                    }
                    return fail(format!("no body `{body}` the fake knows the faces of"));
                };
                let faces: Vec<Value> = block
                    .faces()
                    .into_iter()
                    .enumerate()
                    .map(|(index, (name, n, axis, at))| {
                        let mut centre = [0, 1, 2].map(|i| (block.min[i] + block.max[i]) / 2.0);
                        centre[axis] = at;
                        let size: Vec<f64> = (0..3).filter(|i| *i != axis).map(|i| block.max[i] - block.min[i]).collect();
                        json!({"index": index, "name": name, "exact": true, "area": size[0] * size[1], "centroid": centre, "point": centre, "plane_normal": n})
                    })
                    .collect();
                json!({"body": body, "faces": faces})
            }
            "model.edges" => {
                let body = args["body"].as_str().unwrap_or_default();
                let Some(block) = self.block(body) else { return fail(format!("no body `{body}` the fake knows the edges of")) };
                json!({"body": body, "edges": block.edges()})
            }
            "model.mesh" => {
                let body = args["body"].as_str().unwrap_or_default();
                let chord = args.get("tolerance").and_then(Value::as_f64).unwrap_or(0.05);
                if !(chord.is_finite() && chord > 0.0) {
                    return fail("invalid parameters for `model.mesh`: tolerance must be finite and positive".into());
                }
                // SolidCraft refuses a mesh past its transfer budget, before it builds it.
                let (triangles, corners) = match (self.mesh_body(body), self.ball(body)) {
                    (Some(m), _) => {
                        let mut seen: Vec<[u64; 3]> = m.positions.iter().map(|p| p.map(|c| (c + 0.0).to_bits())).collect();
                        seen.sort_unstable();
                        seen.dedup();
                        (m.triangles.len(), seen.len())
                    }
                    (_, Some(b)) => b.counts(chord),
                    _ => (0, 0),
                };
                if triangles > MESH_TRIANGLES {
                    return fail(format!("invalid parameters for `model.mesh`: mesh exceeds the plugin transfer budget: {triangles} triangles, at most {MESH_TRIANGLES}"));
                }
                if corners > MESH_CORNERS {
                    return fail(format!("invalid parameters for `model.mesh`: mesh exceeds the plugin transfer budget: more than {MESH_CORNERS} distinct vertices"));
                }
                let (positions, triangles) = match (self.block(body), self.mesh_body(body), self.ball(body)) {
                    (Some(block), _, _) => block.mesh(),
                    (_, Some(m), _) => (m.positions.clone(), m.triangles.clone()),
                    (_, _, Some(b)) => b.mesh(chord),
                    _ => return fail(format!("no body `{body}` the fake knows the shape of")),
                };
                // Positions in the frame of the body's component, as SolidCraft gives them.
                let place = self.placement_of_body(body).map(|p| p.inverse());
                let local: Vec<[f64; 3]> = positions.iter().map(|p| place.map_or(*p, |q| q.point(*p))).collect();
                let component = self.timeline.iter().find(|f| f.body.as_deref() == Some(body)).map_or(0, |f| f.component);
                json!({"body": body, "component": component, "frame": "component-local-mm", "positions": local, "triangles": triangles})
            }
            "inspect.classify_points" => {
                let body = args["body"].as_str().unwrap_or_default();
                let points: Vec<[f64; 3]> = args["points"].as_array().into_iter().flatten().filter_map(point).collect();
                assert!((1..=256).contains(&points.len()), "classify_points takes 1 to 256 points, not {}", points.len());
                if let Some(m) = self.mesh_body(body) {
                    let results: Vec<Value> = points.iter().map(|p| m.classify(*p)).collect();
                    return Ok(json!({"body": body, "results": results}));
                }
                let Some(block) = self.block(body) else { return fail(format!("no body `{body}`")) };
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
                let face = match (self.block(&body), self.mesh_body(&body)) {
                    (Some(block), _) => match block.face_at(p) {
                        Some(face) => face,
                        None => return fail(format!("{p:?} is on no face of `{body}`")),
                    },
                    (_, Some(m)) => match m.classify(p).get("face").and_then(Value::as_str) {
                        Some(face) => face.to_owned(),
                        None => return fail(format!("{p:?} is on no face of `{body}`")),
                    },
                    // A body the plugin built: its faces are not known, but a point well off the box
                    // round it is on none of them (given in its part's own frame, say).
                    _ => {
                        if let Some((lo, hi)) = self.world_extent(&body) {
                            const OFF: f64 = 0.01;
                            if (0..3).any(|i| p[i] < lo[i] - OFF || p[i] > hi[i] + OFF) {
                                return fail(format!("{p:?} is on no face of `{body}`: its features keep it within {lo:?} to {hi:?}"));
                            }
                        }
                        "print face".to_owned()
                    }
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
                self.extents.clear();
                let id = args["component"].as_u64().unwrap();
                let Some(i) = self.comps.iter().position(|c| c.id == id) else { return fail("no such component".into()) };
                let gone = self.comps.remove(i);
                let features: Vec<u64> = self.timeline.iter().filter(|f| f.component == id).map(|f| f.id).collect();
                features.iter().for_each(|f| self.delete(*f));
                let held: Vec<u64> = self.joints.iter().filter(|j| gone.placed.iter().any(|(o, _)| *o == j.b)).map(|j| j.id).collect();
                self.joints.retain(|j| !held.contains(&j.id));
                self.links.retain(|(a, b)| !held.contains(a) && !held.contains(b));
                // Deleting the active component makes the design itself active, as SolidCraft does.
                if self.active == id {
                    self.active = 0;
                    self.active_occurrence = None;
                    self.active_path = Vec::new();
                }
                json!({"deleted": [id], "features": features})
            }
            "occurrence.copy" => {
                // As SolidCraft copies: the placement named, or the component's first, where it is
                // now, shifted by `translate` along its parent's axes.
                let source = match args.get("occurrence").and_then(Value::as_u64) {
                    Some(occurrence) => occurrence,
                    None => {
                        let component = args["component"].as_u64().unwrap();
                        self.comps.iter().find(|c| c.id == component).expect("a copy of a component there is").placed[0].0
                    }
                };
                let component = self.comps.iter().find(|c| c.placed.iter().any(|(o, _)| *o == source)).expect("a copy of a placement there is").id;
                let mut at = self.placement(source);
                if let Some(shift) = args.get("translate").and_then(Value::as_array) {
                    let mut m = at.unwrap_or_else(|| vec![1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0]);
                    for (i, v) in shift.iter().enumerate().take(3) {
                        m[4 * i + 3] += v.as_f64().unwrap_or(0.0);
                    }
                    at = Some(m);
                }
                let occurrence = self.id();
                self.comps.iter_mut().find(|c| c.id == component).unwrap().placed.push((occurrence, at));
                if let Some(parent) = args.get("parent").and_then(Value::as_u64) {
                    self.copied_into.push((occurrence, parent));
                }
                json!({"component": component, "occurrence": occurrence})
            }
            "occurrence.move" => {
                let occurrence = args["occurrence"].as_u64().unwrap();
                assert!(!self.joints.iter().any(|j| j.b == occurrence), "occurrence {occurrence} was moved while a joint holds it: SolidCraft puts it back");
                if self.grounded.contains(&occurrence) {
                    return fail(format!("occurrence {occurrence} is grounded: unground it first"));
                }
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
            // A Shaft Spline is one feature too, cut into the body it targets, and so is a body
            // recognised as sheet metal, which keeps its shape.
            c if c.starts_with("solid.") || c == "shaft_spline.insert" || c == "sheet.recognize" => {
                if let Some(n) = &name {
                    if self.timeline.iter().any(|f| f.name.eq_ignore_ascii_case(n)) {
                        return fail(format!("another feature is called `{n}`"));
                    }
                }
                if let Some(unknown) = self.unknown_target(&args) {
                    return fail(format!("unknown body `{unknown}`"));
                }
                // The body recognised as sheet metal is there where the marker is.
                if let Some(body) = args.get("body").and_then(Value::as_str).filter(|_| c == "sheet.recognize") {
                    if !self.bodies().iter().any(|(b, _)| b == body) {
                        return fail(format!("no body `{body}`"));
                    }
                }
                let id = self.id();
                let body = match args.get("body_name").and_then(Value::as_str) {
                    Some(wanted) if args["operation"] == json!("new") => Some(if self.timeline.iter().any(|f| f.body.as_deref() == Some(wanted)) { format!("Body{id}") } else { wanted.to_owned() }),
                    _ => None,
                };
                self.insert(Feat { id, name: name.unwrap_or_else(|| format!("Feature{id}")), component: self.active, kind: c.to_owned(), body: body.clone(), args: args.clone(), error: None });
                let frame = self.active;
                if c != "sheet.recognize" {
                    self.follow_extents(c, &args, body.as_deref(), frame);
                }
                json!({"feature": id, "created_bodies": body.into_iter().collect::<Vec<_>>()})
            }
            "timeline.redefine" => {
                // What a feature adds may change: the fake no longer knows any body's box. So for
                // the other commands that change features or sketches already made.
                self.extents.clear();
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
                self.extents.clear();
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
                self.extents.clear();
                let position = args["position"].as_u64().unwrap() as usize;
                assert!(position <= self.timeline.len());
                self.marker = Some(position).filter(|p| *p < self.timeline.len());
                Value::Null
            }
            "timeline.roll_to_end" => {
                self.extents.clear();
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
                // A body keeps its print face, and its shape, under its new name.
                self.print_faces.iter_mut().filter(|(b, _, _)| *b == from).for_each(|(b, _, _)| *b = to.clone());
                self.blocks.iter_mut().filter(|b| b.name == from).for_each(|b| b.name = to.clone());
                self.meshes.iter_mut().filter(|m| m.name == from).for_each(|m| m.name = to.clone());
                self.extents.iter_mut().filter(|e| e.body == from).for_each(|e| e.body = to.clone());
                Value::Null
            }
            "sketch.replace" => {
                self.extents.clear();
                assert_eq!(args["keep_ids"], json!(true));
                let from = self.feat(&args["from"]).expect("the sketch to copy from").args["sketch"].clone();
                self.feat(&args["sketch"]).expect("the sketch to replace").args["sketch"] = from;
                Value::Null
            }
            "sketch.redefine" => {
                self.extents.clear();
                let plane = json!({"plane": args["plane"], "offset": args["offset"], "frame": args["frame"]});
                self.feat(&args["sketch"]).expect("the sketch to move").args["moved_to"] = plane;
                json!({"sketch": args["sketch"], "attachment": "fixed"})
            }
            "joint.as_built" => {
                let (a, b) = (args["a"].as_u64().unwrap_or(0), args["b"].as_u64().unwrap());
                // SolidCraft holds only placements there are, and puts a frame on one of the two.
                for o in [a, b].into_iter().filter(|o| *o != 0) {
                    if !self.placement_slot(o) {
                        return fail(format!("there is no occurrence {o}"));
                    }
                }
                if let Some(o) = args["at"].get("occurrence").and_then(Value::as_u64).filter(|o| *o != a && *o != b) {
                    return fail(format!("the joint's frame is on occurrence {o}, which it does not join"));
                }
                let id = self.id();
                let kind = args["type"].as_str().unwrap_or("revolute").to_owned();
                self.joints.push(Joined { id, name: name.clone().unwrap_or_default(), b, value: 0.0, a, kind, at: args.get("at").cloned().unwrap_or(Value::Null) });
                json!({"joint": id, "name": name})
            }
            "joint.rigid_group" => {
                // As SolidCraft makes one: a rigid joint from the first occurrence to each other,
                // named by their ids.
                let occurrences: Vec<u64> = args["occurrences"].as_array().into_iter().flatten().map(|o| o.as_u64().expect("occurrences by id")).collect();
                if occurrences.len() < 2 {
                    return fail("`occurrences` must list 2…1000 occurrences".into());
                }
                if let Some(o) = occurrences.iter().find(|o| **o != 0 && !self.placement_slot(**o)) {
                    return fail(format!("there is no occurrence {o}"));
                }
                let first = occurrences[0];
                let mut made = Vec::new();
                for other in &occurrences[1..] {
                    let id = self.id();
                    self.joints.push(Joined { id, name: format!("Rigid Group {first}:{other}"), b: *other, value: 0.0, a: first, kind: "rigid".into(), at: Value::Null });
                    made.push(id);
                }
                json!({"joints": made})
            }
            "joint.gear" | "joint.rack_pinion" | "joint.motion_link" => {
                let (a, b) = (self.joint(&args["a"]).expect("the driving joint"), self.joint(&args["b"]).expect("the driven joint"));
                self.links.push((self.joints[a].id, self.joints[b].id));
                json!({"link": self.links.len() - 1})
            }
            "joint.list" => json!({
                // Each joint's values as SolidCraft names them for its type: a rigid one has none.
                "joints": self.joints.iter().map(|j| {
                    let values = match j.kind.as_str() {
                        "rigid" => json!([]),
                        "slider" => json!([{"name": "distance", "value": j.value, "unit": "mm"}]),
                        "ball" => json!([{"name": "yaw", "value": j.value, "unit": "deg"}, {"name": "pitch", "value": 0.0, "unit": "deg"}, {"name": "roll", "value": 0.0, "unit": "deg"}]),
                        _ => json!([{"name": "angle", "value": j.value, "unit": "deg"}]),
                    };
                    json!({"id": j.id, "name": j.name, "a": j.a, "b": j.b, "type": j.kind, "values": values})
                }).collect::<Vec<_>>(),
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
            // The fake deletes joints only, as Edit asks it to: all of them, or none when one is
            // not there.
            "selection.delete" => {
                assert!(args.get("items").is_none(), "the fake's selection.delete deletes joints only");
                let mut found = Vec::new();
                for joint in args["joints"].as_array().into_iter().flatten() {
                    let Some(i) = self.joint(joint) else { return fail(format!("no joint {joint}")) };
                    found.push(self.joints[i].id);
                }
                self.joints.retain(|j| !found.contains(&j.id));
                self.links.retain(|(a, b)| !found.contains(a) && !found.contains(b));
                json!({"bodies": [], "deleted": [], "deleted_joints": found, "skipped": [], "would_fail": []})
            }
            "sketch.create" => {
                // An empty sketch on an origin plane, open for the commands that draw in it.
                let id = self.id();
                let plane = args["plane"].as_str().unwrap_or("XY").to_owned();
                let name = format!("Sketch{id}");
                let feature = json!({"type": "sketch", "name": name, "plane": {"type": "origin", "name": plane}, "sketch": {"points": [{"id": "origin", "pos": [0.0, 0.0], "fixed": true}], "curves": [], "constraints": []}});
                self.insert(Feat { id, name: name.clone(), component: self.active, kind: "sketch".into(), body: None, args: feature, error: None });
                self.editing = Some(id);
                json!({"sketch": id, "name": name, "frame": "world"})
            }
            "sketch.project" => {
                // A box's silhouette, as the open sketch's plane sees it: four lines.
                let Some(id) = self.editing else { return fail("no sketch is open".into()) };
                let mut drawn = Vec::new();
                for r in args["refs"].as_array().into_iter().flatten() {
                    let Some(body) = r.get("body").and_then(Value::as_str) else { continue };
                    let Some(b) = self.block(body).cloned() else { return fail(format!("the fake projects only boxes; `{body}` is none")) };
                    drawn.push(b);
                }
                let feat = self.timeline.iter_mut().find(|f| f.id == id).expect("the open sketch");
                let plane = feat.args["plane"]["name"].as_str().unwrap_or("XY").to_owned();
                let flat = |p: [f64; 3]| -> [f64; 2] {
                    match plane.as_str() {
                        "XZ" => [p[0], -p[2]],
                        "YZ" => [p[1], p[2]],
                        _ => [p[0], p[1]],
                    }
                };
                let sketch = &mut feat.args["sketch"];
                for b in drawn {
                    let (a, c) = (flat(b.min), flat(b.max));
                    let (x0, x1, y0, y1) = (a[0].min(c[0]), a[0].max(c[0]), a[1].min(c[1]), a[1].max(c[1]));
                    let base = sketch["points"].as_array().map_or(0, Vec::len);
                    for (k, p) in [[x0, y0], [x1, y0], [x1, y1], [x0, y1]].iter().enumerate() {
                        sketch["points"].as_array_mut().unwrap().push(json!({"id": format!("p{}", base + k), "pos": p, "fixed": true}));
                    }
                    let lines = sketch["curves"].as_array().map_or(0, Vec::len);
                    for k in 0..4 {
                        sketch["curves"].as_array_mut().unwrap().push(json!({"id": format!("l{}", lines + k + 1), "type": "line", "a": base + k, "b": base + (k + 1) % 4, "construction": false}));
                    }
                }
                json!({"created": {"curves": [], "points": []}})
            }
            "sketch.finish" => {
                self.editing = None;
                Value::Null
            }
            "timeline.inspect" => {
                // A feature's definition, as the command that made it was given (an extrude's
                // `sketch`), where SolidCraft gives its own form of it.
                let Some(f) = self.timeline.iter().find(|f| args["feature"].as_u64() == Some(f.id) || args["feature"].as_str() == Some(f.name.as_str())) else { return fail("no such feature".into()) };
                json!({"id": f.id, "name": f.name, "type": f.kind, "definition": f.args})
            }
            "sketch.inspect" => {
                // A sketch added whole with timeline.add, or made with sketch.create and drawn by
                // sketch.project, as SolidCraft describes one: its plane in its component's frame
                // and in the world (its component's first placement), its points by id with where
                // each is in the world, its curves by their ends' ids and where those lie in the
                // sketch, a circle's radius, and one profile holding every drawn curve when they
                // close (the fake tells no holes from outlines).
                let Some(f) = self.timeline.iter().find(|f| f.kind == "sketch" && (args["sketch"].as_u64() == Some(f.id) || args["sketch"].as_str() == Some(f.name.as_str()))) else { return fail("no such sketch".into()) };
                let (o, x, y) = sketch_frame(&f.args["plane"]);
                let place = self.comps.iter().find(|c| c.id == f.component).and_then(|c| c.placed.first()).and_then(|(_, m)| m.as_ref()).map(|m| crate::model::Place { x: [m[0], m[4], m[8]], y: [m[1], m[5], m[9]], z: [m[2], m[6], m[10]], at: [m[3], m[7], m[11]] }).unwrap_or(crate::model::Place::HOME);
                let sketch = &f.args["sketch"];
                let ids: Vec<String> = sketch["points"].as_array().into_iter().flatten().map(|p| p["id"].as_str().unwrap_or_default().to_owned()).collect();
                let pos: Vec<[f64; 2]> = sketch["points"].as_array().into_iter().flatten().map(|p| [p["pos"][0].as_f64().unwrap_or(0.0), p["pos"][1].as_f64().unwrap_or(0.0)]).collect();
                let points: Vec<Value> = ids
                    .iter()
                    .zip(&pos)
                    .map(|(id, at)| {
                        let local = [0, 1, 2].map(|k| o[k] + at[0] * x[k] + at[1] * y[k]);
                        json!({"id": id, "at": at, "world": place.point(local)})
                    })
                    .collect();
                let end = |i: &Value| i.as_u64().and_then(|i| ids.get(i as usize)).cloned();
                let at = |i: &Value| i.as_u64().and_then(|i| pos.get(i as usize)).copied().map_or(Value::Null, |p| json!(p));
                let mut curves = Vec::new();
                let mut drawn = Vec::new();
                for c in sketch["curves"].as_array().into_iter().flatten() {
                    if c["construction"] != json!(true) {
                        drawn.push(c["id"].clone());
                    }
                    curves.push(match c["type"].as_str() {
                        Some("line") => json!({"id": c["id"], "type": "line", "start": end(&c["a"]), "end": end(&c["b"]), "start_at": at(&c["a"]), "end_at": at(&c["b"]), "construction": c["construction"]}),
                        Some("arc") => json!({"id": c["id"], "type": "arc", "center": end(&c["c"]), "start": end(&c["a"]), "end": end(&c["b"]), "center_at": at(&c["c"]), "start_at": at(&c["a"]), "end_at": at(&c["b"]), "construction": c["construction"]}),
                        Some("circle") => json!({"id": c["id"], "type": "circle", "center": end(&c["c"]), "center_at": at(&c["c"]), "radius": c["r"], "construction": c["construction"]}),
                        Some("spline") => json!({"id": c["id"], "type": "spline", "points_at": c["pts"].as_array().into_iter().flatten().map(at).collect::<Vec<_>>(), "periodic": c["periodic"] == json!(true), "construction": c["construction"]}),
                        other => json!({"id": c["id"], "type": other}),
                    });
                }
                let pieces = sketch_pieces(&f.args);
                let closes = !pieces.is_empty() && crate::laser::kerf::loops(&pieces).is_ok();
                let profiles = if closes { vec![json!({"index": 0, "curves": drawn, "holes": [], "area_mm2": crate::outline::enclosed_area(&pieces, 0.01)})] } else { Vec::new() };
                let frame = |o: [f64; 3], x: [f64; 3], y: [f64; 3]| json!({"origin": o, "x_dir": x, "y_dir": y});
                json!({"id": f.id, "name": f.name, "plane": frame(o, x, y), "world_plane": frame(place.point(o), place.direction(x), place.direction(y)), "curves": curves, "points": points, "profiles": profiles})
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

    /// Where component `id`'s first placement puts what it holds, in the design, through the
    /// first placements of the components that hold it (the design itself: where it is).
    fn component_world(&self, id: u64) -> crate::model::Place {
        let mut place = crate::model::Place::HOME;
        let mut at = id;
        // Components nest a few deep; the bound only stops a loop.
        for _ in 0..64 {
            let Some(c) = self.comps.iter().find(|c| c.id == at && at != 0) else { break };
            if let Some(m) = c.placed.first().and_then(|(_, m)| m.as_ref()) {
                place = place.then(&matrix_place(m));
            }
            at = c.parent;
        }
        place
    }

    /// The component the body `body` is in, by the feature that made it.
    fn body_component(&self, body: &str) -> Option<u64> {
        self.timeline.iter().find(|f| f.body.as_deref() == Some(body)).map(|f| f.component)
    }

    /// The plane of the sketch `key` names, as its origin and its unit x and y in the frame of
    /// component `frame`, and the box round what it draws in its own x and y: an arc's whole
    /// circle, a curve's points and a quarter of its longest span about them, which it does not
    /// stray past. None for a sketch the fake can't place (on a face, or moved since) or one that
    /// draws nothing.
    #[allow(clippy::type_complexity)]
    fn sketch_box(&self, key: &Value, frame: u64) -> Option<(([f64; 3], [f64; 3], [f64; 3]), ([f64; 2], [f64; 2]))> {
        use crate::outline::Piece;
        let f = self.timeline.iter().find(|f| f.kind == "sketch" && (key.as_u64() == Some(f.id) || key.as_str() == Some(f.name.as_str())))?;
        if f.args.get("moved_to").is_some() {
            return None;
        }
        let plane = &f.args["plane"];
        let xy = json!({"type": "origin", "name": "XY"});
        let (o, x, y) = match plane["type"].as_str()? {
            "origin" if *plane == xy => ([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            "offset" if plane["base"] == xy => ([0.0, 0.0, amount(&plane["distance"])?], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            "custom" => (point(&plane["plane"]["origin"])?, point(&plane["plane"]["x_dir"])?, point(&plane["plane"]["y_dir"])?),
            _ => return None,
        };
        // From the sketch's component to `frame`.
        let to = self.component_world(f.component).then(&self.component_world(frame).inverse());
        let (o, x, y) = (to.point(o), to.direction(x), to.direction(y));
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        let mut take = |p: [f64; 2], grow: f64| {
            for k in 0..2 {
                lo[k] = lo[k].min(p[k] - grow);
                hi[k] = hi[k].max(p[k] + grow);
            }
        };
        for piece in sketch_pieces(&f.args) {
            match piece {
                Piece::Line(pts) => pts.iter().for_each(|p| take(*p, 0.0)),
                Piece::Fit(pts) | Piece::Closed(pts) => {
                    let span = pts.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).fold(0.0, f64::max);
                    pts.iter().for_each(|p| take(*p, 0.25 * span));
                }
                Piece::Arc { c, a, .. } => take(c, (a[0] - c[0]).hypot(a[1] - c[1])),
                Piece::Circle { c, r } => take(c, r),
            }
        }
        lo.iter().chain(&hi).chain(&o).chain(&x).chain(&y).all(|v| v.is_finite()).then_some(((o, x, y), (lo, hi)))
    }

    /// The box round what an extrude adds, in the frame of component `frame`: its sketch's box
    /// pushed along the sketch's normal as far as it goes either way, widened by its taper. None
    /// for one the fake can't follow: up to or from an object, through all, of a face, a thin wall.
    fn extrude_box(&self, args: &Value, frame: u64) -> Option<([f64; 3], [f64; 3])> {
        let unfollowed = ["to", "to2", "through_all", "through_all2", "from", "face", "faces", "thin"];
        if unfollowed.iter().any(|k| args.get(*k).is_some_and(|v| !v.is_null() && *v != json!(false))) {
            return None;
        }
        let ((o, x, y), (lo, hi)) = self.sketch_box(&args["sketch"], frame)?;
        let d = amount(&args["distance"])?;
        let s = args.get("start_offset").filter(|v| !v.is_null()).map_or(Some(0.0), amount)?;
        // Along the normal: each way a start offset and a distance may be read.
        let mut along = match args["direction"].as_str() {
            None | Some("positive") => vec![s, s + d],
            Some("negative") => vec![s, s - d, -s, -s - d],
            Some("symmetric") => vec![-(d.abs() + s.abs()), d.abs() + s.abs()],
            Some(_) => return None,
        };
        if let Some(d2) = args.get("distance2").filter(|v| !v.is_null()) {
            let reach = s.abs() + amount(d2)?.abs();
            along.extend([reach, -reach]);
        }
        let (t0, t1) = along.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), t| (a.min(*t), b.max(*t)));
        let grow = match args.get("taper").filter(|v| !v.is_null()) {
            Some(taper) => {
                let angle = amount(taper)?.abs();
                if angle >= 89.0 {
                    return None;
                }
                t0.abs().max(t1.abs()) * angle.to_radians().tan()
            }
            None => 0.0,
        };
        let n = cross3(x, y);
        let mut corners = Vec::with_capacity(8);
        for u in [lo[0] - grow, hi[0] + grow] {
            for v in [lo[1] - grow, hi[1] + grow] {
                for t in [t0, t1] {
                    corners.push([0, 1, 2].map(|i| o[i] + u * x[i] + v * y[i] + t * n[i]));
                }
            }
        }
        Some(bounds(&corners))
    }

    /// The box round what a revolve adds, in the frame of component `frame`: its sketch's box
    /// turned a whole turn about its axis, the sketch's x or y or an axis in the design's
    /// coordinates. None for an axis the fake can't place.
    fn revolve_box(&self, args: &Value, frame: u64) -> Option<([f64; 3], [f64; 3])> {
        let ((o, x, y), (lo, hi)) = self.sketch_box(&args["sketch"], frame)?;
        let (p, u) = match &args["axis"] {
            Value::String(s) if s == "x" => (o, x),
            Value::String(s) if s == "y" => (o, y),
            Value::Object(axis) => {
                let to = self.component_world(frame).inverse();
                let u = to.direction(point(axis.get("dir")?)?);
                let n = dot3(u, u).sqrt();
                if n.is_nan() || n <= 1e-12 {
                    return None;
                }
                (to.point(point(axis.get("origin")?)?), u.map(|c| c / n))
            }
            _ => return None,
        };
        // The farthest and the nearest along the axis, and the farthest from it, are at corners.
        let (mut t0, mut t1, mut r) = (f64::INFINITY, f64::NEG_INFINITY, 0.0f64);
        for a in [lo[0], hi[0]] {
            for b in [lo[1], hi[1]] {
                let w = sub3([0, 1, 2].map(|i| o[i] + a * x[i] + b * y[i]), p);
                let t = dot3(w, u);
                (t0, t1) = (t0.min(t), t1.max(t));
                r = r.max((dot3(w, w) - t * t).max(0.0).sqrt());
            }
        }
        let ends = [[0, 1, 2].map(|i| p[i] + t0 * u[i]), [0, 1, 2].map(|i| p[i] + t1 * u[i])];
        let (lo, hi) = bounds(&ends);
        let reach = |i: usize| r * (1.0 - u[i] * u[i]).max(0.0).sqrt();
        Some(([0, 1, 2].map(|i| lo[i] - reach(i)), [0, 1, 2].map(|i| hi[i] + reach(i))))
    }

    /// What the feature `command` made in component `frame`, making the body `made`, does to the
    /// boxes round the bodies the plugin built ([`Extent`]).
    fn follow_extents(&mut self, command: &str, args: &Value, made: Option<&str>, frame: u64) {
        let operation = args.get("operation").and_then(Value::as_str);
        // These never grow a body: a fillet that fills an inner corner stays within its box.
        if matches!(operation, Some("cut" | "intersect")) || matches!(command, "solid.chamfer" | "solid.fillet" | "solid.hole") {
            return;
        }
        let added = match command {
            "solid.extrude" => self.extrude_box(args, frame),
            "solid.revolve" => self.revolve_box(args, frame),
            _ => None,
        };
        match operation {
            Some("new") => {
                if let Some(body) = made {
                    self.extents.retain(|e| e.body != body);
                    if let Some((min, max)) = added {
                        self.extents.push(Extent { body: body.to_owned(), min, max });
                    }
                }
            }
            Some("join") if args["targets"].as_array().is_some_and(|t| !t.is_empty()) => {
                for target in args["targets"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                    let here = self.body_component(target) == Some(frame);
                    match (self.extents.iter_mut().find(|e| e.body == target), added) {
                        (Some(e), Some((min, max))) if here => {
                            e.min = [0, 1, 2].map(|i| e.min[i].min(min[i]));
                            e.max = [0, 1, 2].map(|i| e.max[i].max(max[i]));
                        }
                        _ => self.extents.retain(|e| e.body != target),
                    }
                }
            }
            // Anything else may change the bodies it names, what it makes, and what it joins in
            // its component: none of them is known any more.
            _ => {
                let mut named = Vec::new();
                texts(args, &mut named);
                named.extend(made.map(str::to_owned));
                let in_frame: Vec<String> = self.extents.iter().filter(|e| self.body_component(&e.body) == Some(frame)).map(|e| e.body.clone()).collect();
                self.extents.retain(|e| !named.contains(&e.body) && !in_frame.contains(&e.body));
            }
        }
    }

    /// The box round the body `body`'s extent where its component is now, in the design.
    fn world_extent(&self, body: &str) -> Option<([f64; 3], [f64; 3])> {
        let e = self.extents.iter().find(|e| e.body == body)?;
        let place = self.component_world(self.body_component(body)?);
        let mut corners = Vec::with_capacity(8);
        for x in [e.min[0], e.max[0]] {
            for y in [e.min[1], e.max[1]] {
                for z in [e.min[2], e.max[2]] {
                    corners.push(place.point([x, y, z]));
                }
            }
        }
        Some(bounds(&corners))
    }

    /// The component `occurrence` places.
    fn placed_component(&self, occurrence: u64) -> Option<&Comp> {
        self.comps.iter().find(|c| c.placed.iter().any(|(id, _)| *id == occurrence))
    }

    /// The path to component `id`'s first placement through the first placements of the
    /// components that hold it, as SolidCraft takes one where none is named (none: the design).
    fn first_path(&self, id: u64) -> Vec<u64> {
        let mut path = Vec::new();
        let mut at = id;
        // Components nest a few deep; the bound only stops a loop.
        for _ in 0..64 {
            let Some(c) = self.comps.iter().find(|c| c.id == at && at != 0) else { break };
            path.extend(c.placed.first().map(|(o, _)| *o));
            at = c.parent;
        }
        path.reverse();
        path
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

    /// A plugin that reads shapes, splits them and makes components of their pieces.
    struct Pieces;

    impl Plugin for Pieces {
        const COMMANDS: &'static [&'static str] = &[
            "body.print_face",
            "browser.visibility",
            "component.create",
            "component.from_bodies",
            "document.inspect",
            "inspect.classify_points",
            "inspect.measure",
            "model.edges",
            "model.faces",
            "model.mesh",
            "occurrence.ground",
            "occurrence.move",
            "solid.split_body",
        ];
    }

    /// A wedge 20 long, 10 deep and 10 high: a right triangle in XZ, pushed along Y.
    fn wedge() -> (Vec<[f64; 3]>, Vec<[u32; 3]>) {
        let p = vec![[0.0, 0.0, 0.0], [20.0, 0.0, 0.0], [0.0, 0.0, 10.0], [0.0, 10.0, 0.0], [20.0, 10.0, 0.0], [0.0, 10.0, 10.0]];
        let t = vec![[0, 1, 2], [3, 5, 4], [0, 3, 4], [0, 4, 1], [0, 2, 5], [0, 5, 3], [1, 4, 5], [1, 5, 2]];
        (p, t)
    }

    #[test]
    fn a_mesh_answers_for_its_shape() {
        let mut h = Fake::<Pieces>::default();
        let (p, t) = wedge();
        let id = h.add_mesh("Wedge", 0, p, t, vec![]);
        let m = h.run("inspect.measure", json!({"bodies": ["Wedge"]})).unwrap();
        assert!((m["bodies"][0]["volume_mm3"].as_f64().unwrap() - 1000.0).abs() < 1e-9);
        assert_eq!(m["bodies"][0]["bbox"]["max"], json!([20.0, 10.0, 10.0]));
        // One face for each plane: the two ends, the bottom, the back and the slope.
        let faces = h.run("model.faces", json!({"body": "Wedge"})).unwrap();
        assert_eq!(faces["faces"].as_array().unwrap().len(), 5);
        let c = h.run("inspect.classify_points", json!({"body": "Wedge", "points": [[5, 5, 2], [15, 5, 8], [10, 5, 5], [5, 0, 2]]})).unwrap();
        let classes: Vec<&str> = c["results"].as_array().unwrap().iter().map(|r| r["class"].as_str().unwrap()).collect();
        assert_eq!(classes, ["inside", "outside", "on", "on"]);
        let slope = c["results"][2]["normal"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>();
        assert!((slope[0] - 0.4472135955).abs() < 1e-9 && (slope[2] - 0.894427191).abs() < 1e-9, "{slope:?}");
        assert!(c["results"][2]["face"].as_str().unwrap().starts_with(&format!("F{id}:")));
        let mesh = h.run("model.mesh", json!({"body": "Wedge"})).unwrap();
        assert_eq!((mesh["positions"].as_array().unwrap().len(), mesh["triangles"].as_array().unwrap().len()), (6, 8));
        // Marked to print on its slope's face, it can be.
        assert!(h.run("body.print_face", json!({"body": "Wedge", "point": [10, 5, 5]})).is_ok());
    }

    /// A plugin that builds parts of sketches and marks their print faces.
    struct Builds;

    impl Plugin for Builds {
        const COMMANDS: &'static [&'static str] = &["body.print_face", "component.create", "solid.extrude", "solid.revolve", "solid.sweep", "timeline.add", "timeline.redefine"];
    }

    #[test]
    fn a_print_face_well_off_a_body_the_plugin_built_is_refused() {
        use crate::outline::polygon;
        use crate::sketch::{Plane, Sketch};
        let mut h = Fake::<Builds>::default();
        // A part placed 100 along X: a 20 × 10 plate 5 thick, and a boss 6 across turned on it.
        let made = h.run("component.create", json!({"name": "Plate", "parent": 0})).unwrap();
        let (component, occurrence) = (made["component"].as_u64().unwrap(), made["occurrence"].as_u64().unwrap());
        h.put(occurrence, crate::model::Place::shift([100.0, 0.0, 0.0]).matrix());
        let plate = Sketch::of("Plate profile", Plane::Across(0.0), &[polygon(&[[0.0, 0.0], [20.0, 0.0], [20.0, 10.0], [0.0, 10.0]])]).feature(component);
        let plate = h.run("timeline.add", json!({"feature": plate})).unwrap()["feature"].clone();
        h.run("solid.extrude", json!({"sketch": plate, "distance": 5, "operation": "new", "name": "Plate", "body_name": "Plate"})).unwrap();
        let boss = Sketch::of("Boss profile", Plane::Axial, &[polygon(&[[0.0, 5.0], [3.0, 5.0], [3.0, 9.0], [0.0, 9.0]])]).feature(component);
        let boss = h.run("timeline.add", json!({"feature": boss})).unwrap()["feature"].clone();
        h.run("solid.revolve", json!({"sketch": boss, "axis": "y", "operation": "join", "targets": ["Plate"], "name": "Boss"})).unwrap();
        assert_eq!(h.extents, [Extent { body: "Plate".into(), min: [-3.0, -3.0, 0.0], max: [20.0, 10.0, 9.0] }]);
        // On it where it is, the plate's bottom or the boss's top: marked.
        assert!(h.run("body.print_face", json!({"body": "Plate", "point": [110.0, 5.0, 0.0]})).is_ok());
        assert!(h.run("body.print_face", json!({"body": "Plate", "point": [100.0, 0.0, 9.0]})).is_ok());
        // In the part's own frame (100 short along X), over the boss or past the plate's side: off it.
        for off in [[10.0, 5.0, 0.0], [110.0, 5.0, 9.5], [110.0, 20.0, 2.0]] {
            let refused = h.run("body.print_face", json!({"body": "Plate", "point": off}));
            assert!(matches!(&refused, Err(Failure::Command(_, why)) if why.contains("is on no face of `Plate`")), "{off:?}: {refused:?}");
        }
        // A cut leaves the box as it was; a feature the fake can't follow takes it away, and with
        // it the check.
        h.run("solid.extrude", json!({"sketch": plate, "distance": 50, "operation": "cut", "targets": ["Plate"], "name": "Plate cut"})).unwrap();
        assert_eq!(h.extents.len(), 1);
        h.run("solid.sweep", json!({"sketch": boss, "path_sketch": plate, "operation": "join", "targets": ["Plate"], "name": "Rib"})).unwrap();
        assert!(h.extents.is_empty());
        assert!(h.run("body.print_face", json!({"body": "Plate", "point": [10.0, 5.0, 0.0]})).is_ok());
    }

    #[test]
    fn a_box_splits_and_its_pieces_become_components() {
        let mut h = Fake::<Pieces>::default();
        h.add_block("Block", 0, [0.0, 0.0, 0.0], [60.0, 20.0, 10.0]);
        let split = h.run("solid.split_body", json!({"body": "Block", "plane": {"origin": [25, 0, 0], "normal": [1, 0, 0]}, "name": "Cut A"})).unwrap();
        assert_eq!((split["created_bodies"].clone(), split["changed_bodies"].clone()), (json!(["Block (1)"]), json!(["Block"])));
        // The body keeps the side its normal points to.
        let m = h.run("inspect.measure", json!({})).unwrap();
        assert_eq!(m["bodies"][0]["bbox"]["min"], json!([25.0, 0.0, 0.0]));
        assert_eq!(m["bodies"][1]["bbox"]["max"], json!([25.0, 20.0, 10.0]));
        assert!(h.run("solid.split_body", json!({"body": "Block", "plane": {"origin": [90, 0, 0], "normal": [1, 0, 0]}})).is_err(), "it misses");
        // Both pieces' faces on the cut are the split's.
        let section = format!("F{}:section", split["feature"]);
        for body in ["Block", "Block (1)"] {
            let faces = h.run("model.faces", json!({"body": body})).unwrap();
            assert_eq!(faces["faces"].as_array().unwrap().iter().filter(|f| f["name"] == json!(section)).count(), 1, "{body}");
        }
        // Each piece a component of its own; the first grounded, as the design's first part is.
        let made = h.run("component.from_bodies", json!({"bodies": ["Block", "Block (1)"]})).unwrap();
        let comps: Vec<u64> = made["components"].as_array().unwrap().iter().map(|c| c["component"].as_u64().unwrap()).collect();
        let first = h.comps.iter().find(|c| c.id == comps[0]).unwrap().placed[0].0;
        assert!(h.run("occurrence.move", json!({"occurrence": first, "to_matrix": [1, 0, 0, 5, 0, 1, 0, 0, 0, 0, 1, 0]})).is_err(), "grounded");
        h.run("occurrence.ground", json!({"occurrence": first, "grounded": false})).unwrap();
        assert!(h.run("occurrence.move", json!({"occurrence": first, "to_matrix": [1, 0, 0, 5, 0, 1, 0, 0, 0, 0, 1, 0]})).is_ok());
        // The mesh of a body in a placed component is in the component's own frame.
        h.put(first, vec![1.0, 0.0, 0.0, 100.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0]);
        let mesh = h.run("model.mesh", json!({"body": "Block"})).unwrap();
        assert_eq!(mesh["component"], json!(comps[0]));
        assert!(mesh["positions"].as_array().unwrap().iter().any(|p| p[0] == json!(-75.0)), "the world's 25 is -75 in a component placed at 100");
        let edges = h.run("model.edges", json!({"body": "Block (1)"})).unwrap();
        assert_eq!(edges["edges"].as_array().unwrap().len(), 12);
    }

    #[test]
    fn hidden_bodies_and_logged_messages_are_kept() {
        let mut h = Fake::<Pieces>::default();
        h.add_block("A", 0, [0.0; 3], [1.0; 3]);
        h.add_block("B", 0, [2.0, 0.0, 0.0], [3.0, 1.0, 1.0]);
        h.run("browser.visibility", json!({"visible": false, "items": ["B"]})).unwrap();
        let d = h.run("document.inspect", json!({"bodies": true})).unwrap();
        assert_eq!(d["bodies"], json!([{"name": "A", "feature": 1, "visible": true}, {"name": "B", "feature": 2, "visible": false}]));
        h.log(crate::Level::Warn, "a warning");
        assert_eq!(h.messages, [(crate::Level::Warn, "a warning".to_string())]);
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
        let counted = h.run("component.list", json!({"compact": true})).unwrap();
        assert_eq!(counted["components"][1]["bodies"], json!(1), "without `bodies: true` SolidCraft counts them");
    }

    /// A plugin that joins its parts.
    struct Joiner;

    impl Plugin for Joiner {
        const COMMANDS: &'static [&'static str] = &["component.create", "joint.as_built", "joint.drive", "joint.list"];
    }

    #[test]
    fn a_joint_keeps_what_it_holds_its_part_to_its_type_and_its_frame() {
        let mut h = Fake::<Joiner>::default();
        let base = h.run("component.create", json!({"name": "Base", "parent": 0})).unwrap()["occurrence"].as_u64().unwrap();
        let arm = h.run("component.create", json!({"name": "Arm", "parent": 0})).unwrap()["occurrence"].as_u64().unwrap();
        let frame = json!({"occurrence": arm, "point": [0.0, 5.0, 0.0], "z": [1.0, 0.0, 0.0]});
        h.run("joint.as_built", json!({"type": "rigid", "a": 0, "b": base, "name": "Base mount"})).unwrap();
        h.run("joint.as_built", json!({"type": "slider", "a": base, "b": arm, "name": "Arm slide", "at": frame})).unwrap();
        let j = &h.joints[1];
        assert_eq!((j.a, j.b, j.kind.as_str(), &j.at), (base, arm, "slider", &frame));
        assert!(h.joints[0].at.is_null());
        h.run("joint.drive", json!({"joint": "Arm slide", "value": 12.5})).unwrap();
        // Listed as SolidCraft lists them: on what holds them, by type, a slider's travel in mm.
        let list = h.run("joint.list", json!({})).unwrap();
        let listed = list["joints"].as_array().unwrap();
        assert_eq!((listed[0]["a"].clone(), listed[0]["type"].clone(), listed[0]["values"].clone()), (json!(0), json!("rigid"), json!([])));
        assert_eq!((listed[1]["a"].clone(), listed[1]["type"].clone()), (json!(base), json!("slider")));
        assert_eq!(listed[1]["values"], json!([{"name": "distance", "value": 12.5, "unit": "mm"}]));
        // A placement that is not there, or a frame on one the joint does not join, is refused.
        assert!(h.run("joint.as_built", json!({"type": "revolute", "a": 0, "b": 99, "name": "Gone axis"})).is_err());
        assert!(h.run("joint.as_built", json!({"type": "revolute", "a": 0, "b": arm, "name": "Arm axis", "at": {"occurrence": 42, "point": [0, 0, 0], "z": [0, 0, 1]}})).is_err());
        assert_eq!(h.joints.len(), 2);
    }

    /// A plugin that reads sketches and projects bodies into them.
    struct Sketcher;

    impl Plugin for Sketcher {
        const COMMANDS: &'static [&'static str] = &["sketch.create", "sketch.finish", "sketch.inspect", "sketch.project", "timeline.add", "timeline.delete"];
    }

    #[test]
    fn a_sketch_reads_back_and_a_box_projects_its_silhouette() {
        use crate::outline::{polygon, Piece};
        use crate::sketch::{Plane, Sketch};
        let mut h = Fake::<Sketcher>::default();
        let drawn = vec![polygon(&[[0.0, 0.0], [10.0, 0.0], [10.0, 6.0], [0.0, 6.0]]), Piece::Circle { c: [3.0, 3.0], r: 1.0 }];
        h.run("timeline.add", json!({"feature": Sketch::of("Plate", Plane::Across(2.0), &drawn).feature(0)})).unwrap();
        let s = h.run("sketch.inspect", json!({"sketch": "Plate"})).unwrap();
        assert_eq!(s["curves"].as_array().unwrap().len(), 5);
        assert_eq!(s["curves"][0]["start_at"], json!([0.0, 0.0]));
        assert_eq!(s["curves"][4]["radius"], json!(1.0));
        assert_eq!(s["world_plane"]["origin"], json!([0.0, 0.0, 2.0]));
        assert_eq!(s["profiles"][0]["curves"].as_array().unwrap().len(), 5);
        // A box seen from the front, on XZ: its x and its z turned down.
        h.add_block("Body", 0, [0.0, -5.0, 2.0], [40.0, 5.0, 12.0]);
        let made = h.run("sketch.create", json!({"plane": "XZ"})).unwrap();
        h.run("sketch.project", json!({"refs": [{"body": "Body"}]})).unwrap();
        h.run("sketch.finish", json!({})).unwrap();
        let s = h.run("sketch.inspect", json!({"sketch": made["sketch"]})).unwrap();
        let ends: Vec<Value> = s["curves"].as_array().unwrap().iter().map(|c| c["start_at"].clone()).collect();
        assert_eq!(ends, [json!([0.0, -12.0]), json!([40.0, -12.0]), json!([40.0, -2.0]), json!([0.0, -2.0])]);
        assert!((s["profiles"][0]["area_mm2"].as_f64().unwrap() - 400.0).abs() < 1e-9);
        assert_eq!(s["world_plane"]["y_dir"], json!([0.0, 0.0, -1.0]));
        h.run("timeline.delete", json!({"feature": made["sketch"]})).unwrap();
        assert!(h.run("sketch.inspect", json!({"sketch": made["sketch"]})).is_err());
    }

    #[test]
    fn a_copy_lies_where_its_placement_lies_shifted_along_its_parents_axes() {
        let mut h = Fake::<Holes>::default();
        // A link turned a quarter turn about Y, 10 along X and 5 up.
        let turned = vec![0.0, 0.0, 1.0, 10.0, 0.0, 1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 5.0];
        let (link, first) = h.add_component("Link", Some(turned.clone()));
        // A copy of the component is a copy of its first placement, as it lies.
        let same = h.run("occurrence.copy", json!({"component": link})).unwrap()["occurrence"].as_u64().unwrap();
        assert_eq!(h.placement(same), Some(turned.clone()));
        // One of a placement, shifted: turned as it is, 7 further along X.
        let next = h.run("occurrence.copy", json!({"occurrence": first, "translate": [7.0, 0.0, 0.0]})).unwrap();
        assert_eq!(next["component"], json!(link));
        let at = h.placement(next["occurrence"].as_u64().unwrap()).unwrap();
        assert_eq!((&at[..3], at[3], at[11]), (&turned[..3], 17.0, 5.0));
        // A placement where it was made, shifted: the shift alone.
        let (plain, _) = h.add_component("Plain", None);
        let moved = h.run("occurrence.copy", json!({"component": plain, "translate": [0.0, 3.0, 0.0]})).unwrap()["occurrence"].as_u64().unwrap();
        assert_eq!(h.placement(moved), Some(vec![1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 3.0, 0.0, 0.0, 1.0, 0.0]));
    }

    /// A plugin that marks print faces and renames bodies.
    struct Renamer;

    impl Plugin for Renamer {
        const COMMANDS: &'static [&'static str] = &["body.print_face", "body.rename", "solid.extrude"];
    }

    #[test]
    fn a_sketch_and_the_extrude_made_from_it_are_described_as_solidcraft_describes_them() {
        struct Reads;
        impl Plugin for Reads {
            const COMMANDS: &'static [&'static str] = &["sketch.inspect", "solid.extrude", "timeline.add", "timeline.inspect"];
        }
        let mut h = Fake::<Reads>::default();
        let plane = crate::sketch::Plane::Custom { origin: [0.0, 0.0, 5.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] };
        let sketch = crate::sketch::Sketch::of("Profile", plane, &[crate::outline::Piece::Line(vec![[0.0, 0.0], [10.0, 0.0]])]);
        let id = h.run("timeline.add", json!({"feature": sketch.feature(0)})).unwrap()["feature"].clone();
        let made = h.run("solid.extrude", json!({"sketch": id, "distance": 4, "name": "Bar"})).unwrap();
        // The extrude's definition names its sketch.
        assert_eq!(h.run("timeline.inspect", json!({"feature": made["feature"]})).unwrap()["definition"]["sketch"], id);
        assert!(h.run("timeline.inspect", json!({"feature": 99})).is_err());
        // The sketch's plane, and its line by the ids of its ends, each where it is in the world.
        let s = h.run("sketch.inspect", json!({"sketch": id})).unwrap();
        assert_eq!(s["plane"], json!({"origin": [0.0, 0.0, 5.0], "x_dir": [0.0, 1.0, 0.0], "y_dir": [0.0, 0.0, 1.0]}));
        let line = &s["curves"][0];
        assert_eq!(line["type"], json!("line"));
        let world = |end: &Value| s["points"].as_array().unwrap().iter().find(|p| p["id"] == *end).unwrap()["world"].clone();
        assert_eq!((world(&line["start"]), world(&line["end"])), (json!([0.0, 0.0, 5.0]), json!([0.0, 10.0, 5.0])));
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
