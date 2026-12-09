//! A finished sketch, as SolidCraft stores one in a design, handed over whole with one
//! `timeline.add` call. Every point is fixed, so the sketch has no freedom left and nothing to
//! solve, however many teeth it holds. Drawing the same outline with one sketch command per curve
//! takes a host call each (a plugin run has 256) and solves the sketch after every one.
//!
//! The format is the design file's (`solidcraft/69`, SolidCraft 0.50): points by position, curves
//! by the indices of their points. Curves that meet share a point, which is what joins them.

use crate::outline::{Piece, P};
use serde_json::{json, Value};
use std::collections::HashMap;

/// Positions are kept to 0.1 nm: equal points come out equal, and the JSON stays short.
const GRID: f64 = 1e7;

/// Where a sketch lies in its part. Each part is drawn about its own origin with its axis along
/// +Z; where the part goes in the design is its component's placement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Plane {
    /// Square to the axis, this far along it: sketch x and y are the part's X and Y.
    Across(f64),
    /// Through the axis: sketch x is the distance from the axis (along the part's X), sketch y is
    /// the height along it.
    Axial,
    /// Through the axis and turned about it by this angle from the part's X, radians.
    AxialAt(f64),
    /// Parallel to the axis, this far in front of it: sketch x is the part's X and sketch y the
    /// height along the axis. A rack's side face.
    Front(f64),
    /// Parallel to the axis, `distance` from it, facing out at `angle` radians from the part's X:
    /// a plane touching a cylinder about the axis, for a feature drawn on its side (a tire's lug, a
    /// hole across a wall). Sketch x runs round the axis (counter-clockwise seen from +Z) and sketch
    /// y up it; extruding in the negative direction goes towards the axis. At −90° it is
    /// `Front(distance)`.
    Facing(f64, f64),
    /// Any plane of the part: through `origin`, sketch x along `x` and sketch y along `y`, two
    /// directions square to each other (made unit here), all in the part's own frame. The sketch's
    /// normal is x × y, so extruding in the positive direction goes along it. For a feature square
    /// to a tilted axis, such as a knuckle's axle leaning by its kingpin's inclination, or a mold's
    /// wall.
    Custom { origin: [f64; 3], x: [f64; 3], y: [f64; 3] },
}

impl Plane {
    fn json(&self) -> Value {
        let short = |v: f64| if v.abs() < 1e-12 { 0.0 } else { (v * 1e9).round() / 1e9 };
        match *self {
            Plane::Across(z) if z.abs() < 1e-9 => json!({"type": "origin", "name": "XY"}),
            Plane::Across(z) => json!({"type": "offset", "base": {"type": "origin", "name": "XY"}, "distance": format!("{}", (z * 1e6).round() / 1e6)}),
            Plane::Axial => json!({"type": "custom", "plane": {"origin": [0.0, 0.0, 0.0], "x_dir": [1.0, 0.0, 0.0], "y_dir": [0.0, 0.0, 1.0]}}),
            Plane::AxialAt(a) => json!({"type": "custom", "plane": {"origin": [0.0, 0.0, 0.0], "x_dir": [short(a.cos()), short(a.sin()), 0.0], "y_dir": [0.0, 0.0, 1.0]}}),
            Plane::Front(d) => json!({"type": "custom", "plane": {"origin": [0.0, short(-d), 0.0], "x_dir": [1.0, 0.0, 0.0], "y_dir": [0.0, 0.0, 1.0]}}),
            Plane::Facing(a, d) => {
                let (s, c) = a.sin_cos();
                json!({"type": "custom", "plane": {"origin": [short(d * c), short(d * s), 0.0], "x_dir": [short(-s), short(c), 0.0], "y_dir": [0.0, 0.0, 1.0]}})
            }
            Plane::Custom { origin, x, y } => {
                // A point to the micrometre, as lengths are given; a direction made unit, to 1e-9.
                let at = |v: f64| (v * 1e6).round() / 1e6 + 0.0;
                let unit = |v: [f64; 3]| {
                    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                    v.map(|c| short(c / n))
                };
                json!({"type": "custom", "plane": {"origin": origin.map(at), "x_dir": unit(x), "y_dir": unit(y)}})
            }
        }
    }

    /// Where the sketch point `p` lies in the part.
    pub fn point(&self, p: [f64; 2]) -> [f64; 3] {
        let (o, x, y) = self.frame();
        [0, 1, 2].map(|i| o[i] + p[0] * x[i] + p[1] * y[i])
    }

    /// The plane's origin and its sketch x and y directions in the part, as unit vectors.
    fn frame(&self) -> ([f64; 3], [f64; 3], [f64; 3]) {
        let unit = |v: [f64; 3]| {
            let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            v.map(|c| c / n)
        };
        match *self {
            Plane::Across(z) => ([0.0, 0.0, z], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            Plane::Axial => ([0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            Plane::AxialAt(a) => ([0.0; 3], [a.cos(), a.sin(), 0.0], [0.0, 0.0, 1.0]),
            Plane::Front(d) => ([0.0, -d, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            Plane::Facing(a, d) => {
                let (s, c) = a.sin_cos();
                ([d * c, d * s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0])
            }
            Plane::Custom { origin, x, y } => (origin, unit(x), unit(y)),
        }
    }
}

/// The kinds of curve, in the order of their id letters.
const KINDS: [&str; 5] = ["p", "l", "a", "c", "s"];

pub struct Sketch {
    pub name: String,
    pub plane: Plane,
    points: Vec<Value>,
    /// Each point's position, as `points` gives it.
    at: Vec<P>,
    /// The points that end an arc: [`Sketch::add`] moves an arc's end onto its circle only when no
    /// other arc ends there.
    arc_ends: Vec<bool>,
    /// The arc ends [`Sketch::true_arc`] moved onto their circles: the point, the arc's centre,
    /// the radius, and where the grid put it.
    moved: Vec<(usize, usize, f64, P)>,
    index: HashMap<(i64, i64), usize>,
    curves: Vec<Value>,
    counters: [u32; 5],
}

impl Sketch {
    pub fn new(name: impl Into<String>, plane: Plane) -> Sketch {
        Sketch {
            name: name.into(),
            plane,
            points: vec![json!({"id": "origin", "pos": [0.0, 0.0], "fixed": true})],
            at: vec![[0.0, 0.0]],
            arc_ends: vec![false],
            moved: Vec::new(),
            index: HashMap::from([((0, 0), 0)]),
            curves: Vec::new(),
            counters: [0; 5],
        }
    }

    /// A sketch holding `pieces`.
    pub fn of(name: impl Into<String>, plane: Plane, pieces: &[Piece]) -> Sketch {
        let mut s = Sketch::new(name, plane);
        s.draw(pieces);
        s
    }

    /// The index of the point at `p`, made when none is there yet. Panics on a coordinate that is
    /// not a finite number: it would cast to the origin, or to the grid's end, and draw there.
    fn point(&mut self, p: P) -> usize {
        assert!(p[0].is_finite() && p[1].is_finite(), "the sketch `{}` has a point that is not a number: {p:?}", self.name);
        let key = ((p[0] * GRID).round() as i64, (p[1] * GRID).round() as i64);
        if let Some(&i) = self.index.get(&key) {
            return i;
        }
        self.counters[0] += 1;
        let at = [key.0 as f64 / GRID, key.1 as f64 / GRID];
        self.points.push(json!({"id": format!("p{}", self.counters[0]), "pos": at, "fixed": true}));
        self.at.push(at);
        self.arc_ends.push(false);
        self.index.insert(key, self.points.len() - 1);
        self.points.len() - 1
    }

    /// Puts the ends of an arc round `c` at one distance from it. Kept to the grid, an arc's ends
    /// lie up to 0.1 nm off its circle, more than SolidCraft's solver leaves (1e-9 mm): the arc
    /// then ends short of the line it meets, and the faces an extrude makes from that line lose
    /// their history names, so a print face or a sketch can't be put on them. The end no other arc
    /// holds moves along its radius, by under 0.1 nm.
    fn true_arc(&mut self, c: usize, a: usize, b: usize) {
        let radius = |s: &Sketch, i: usize| (s.at[i][0] - s.at[c][0]).hypot(s.at[i][1] - s.at[c][1]);
        let (ra, rb) = (radius(self, a), radius(self, b));
        if (ra - rb).abs() > 1e-12 && ra > 0.0 && rb > 0.0 {
            let (moved, to) = if self.arc_ends[b] && !self.arc_ends[a] { (a, rb) } else { (b, ra) };
            if !self.arc_ends[moved] {
                let grid = self.at[moved];
                let k = to / radius(self, moved);
                let p = [self.at[c][0] + (grid[0] - self.at[c][0]) * k, self.at[c][1] + (grid[1] - self.at[c][1]) * k];
                self.at[moved] = p;
                self.points[moved]["pos"] = json!(p);
                self.moved.push((moved, c, to, grid));
            }
        }
        self.arc_ends[a] = true;
        self.arc_ends[b] = true;
    }

    fn id(&mut self, kind: usize) -> String {
        self.counters[kind] += 1;
        format!("{}{}", KINDS[kind], self.counters[kind])
    }

    fn segment(&mut self, a: usize, b: usize, id: Option<&str>, construction: bool) {
        if a == b {
            return;
        }
        let id = id.map_or_else(|| self.id(1), str::to_owned);
        self.curves.push(json!({"id": id, "type": "line", "a": a, "b": b, "construction": construction, "fixed": true}));
    }

    pub fn draw(&mut self, pieces: &[Piece]) {
        for piece in pieces {
            self.add(piece);
        }
    }

    pub fn add(&mut self, piece: &Piece) {
        match piece {
            Piece::Line(pts) => {
                let idx: Vec<usize> = pts.iter().map(|&p| self.point(p)).collect();
                for w in idx.windows(2) {
                    self.segment(w[0], w[1], None, false);
                }
            }
            Piece::Fit(pts) => {
                let mut idx: Vec<usize> = Vec::with_capacity(pts.len());
                for &p in pts {
                    let i = self.point(p);
                    if idx.last() != Some(&i) {
                        idx.push(i);
                    }
                }
                match idx.len() {
                    0 | 1 => {}
                    2 => self.segment(idx[0], idx[1], None, false),
                    _ => {
                        let id = self.id(4);
                        self.curves.push(json!({"id": id, "type": "spline", "pts": idx, "degree": 3, "construction": false, "fixed": true}));
                    }
                }
            }
            Piece::Arc { c: centre, a: from, b: to } => {
                let (c, a, b) = (self.point(*centre), self.point(*from), self.point(*to));
                // Ends on one point of the grid: `outline` reads such an arc as a whole circle, and
                // a sketch has no arc that is one, so neither is drawn without a word.
                assert!(a != b, "the sketch `{}` has an arc about {centre:?} that ends where it starts, at {from:?}: a whole circle is a Circle, and an arc of no length is left out of the outline", self.name);
                self.true_arc(c, a, b);
                let id = self.id(2);
                self.curves.push(json!({"id": id, "type": "arc", "c": c, "a": a, "b": b, "construction": false, "fixed": true}));
            }
            Piece::Circle { c, r } => {
                assert!(r.is_finite(), "the sketch `{}` has a circle about {c:?} whose radius is not a number: {r}", self.name);
                let c = self.point(*c);
                let id = self.id(3);
                self.curves.push(json!({"id": id, "type": "circle", "c": c, "r": (r * GRID).round() / GRID, "construction": false, "fixed": true}));
            }
            Piece::Closed(pts) => {
                let mut idx: Vec<usize> = pts.iter().map(|&p| self.point(p)).collect();
                if idx.len() > 2 {
                    idx.push(idx[0]);
                    let id = self.id(4);
                    self.curves.push(json!({"id": id, "type": "spline", "pts": idx, "degree": 3, "periodic": true, "construction": false, "fixed": true}));
                }
            }
        }
    }

    /// A straight line with an id of its own, for a later feature to name: a sweep's path.
    pub fn named_line(&mut self, id: &str, a: P, b: P) {
        let (a, b) = (self.point(a), self.point(b));
        self.segment(a, b, Some(id), false);
    }

    /// How many curves the sketch holds.
    pub fn curves(&self) -> usize {
        self.curves.len()
    }

    /// The points as the feature gives them. An arc's end that [`Sketch::true_arc`] moved onto its
    /// circle, and that one straight line meets (and no other curve), slides along that line
    /// onto the circle instead of along the radius: moved along the radius it turns the line by up
    /// to a few 1e-7 rad, and a line meant square to an axis (a teardrop's plumb side, a slot's
    /// wall) then makes a face that is not quite square, whose edges against a cut's face SMLib's
    /// boolean cannot sort ("the radial sector search at a common edge found no face use").
    /// Where the line runs nearly along the circle the slide would be long, 1e-6 mm (1 nm) or
    /// more: the end stays where the radius put it. So does an end that more curves meet.
    fn placed(&self) -> Vec<Value> {
        let mut points = self.points.clone();
        if self.moved.is_empty() {
            return points;
        }
        // Once over the curves: how many hold each point (an arc its centre and ends, a circle its
        // centre, a spline its points), how many of those are lines, and a line's other end.
        let mut curves = vec![0u32; self.points.len()];
        let mut lines = vec![0u32; self.points.len()];
        let mut other_end = vec![usize::MAX; self.points.len()];
        for v in &self.curves {
            let mut ends: Vec<usize> = match v["type"].as_str() {
                Some("spline") => v["pts"].as_array().map_or_else(Vec::new, |a| a.iter().filter_map(Value::as_u64).map(|i| i as usize).collect()),
                Some("circle") => vec![v["c"].as_u64().unwrap_or(0) as usize],
                _ => ["a", "b", "c"].iter().filter_map(|k| v[*k].as_u64()).map(|i| i as usize).collect(),
            };
            ends.sort_unstable();
            ends.dedup();
            for &i in ends.iter().filter(|&&i| i < self.points.len()) {
                curves[i] += 1;
            }
            if v["type"] == json!("line") {
                if let (Some(a), Some(b)) = (v["a"].as_u64().map(|i| i as usize), v["b"].as_u64().map(|i| i as usize)) {
                    if a < lines.len() && b < lines.len() {
                        lines[a] += 1;
                        lines[b] += 1;
                        other_end[a] = b;
                        other_end[b] = a;
                    }
                }
            }
        }
        for &(p, c, r, grid) in &self.moved {
            if lines[p] != 1 || curves[p] != 2 {
                continue;
            }
            let o = self.at[other_end[p]];
            // O + t (grid − O) on the circle about `c` of radius `r`: the root nearest t = 1.
            let d = [grid[0] - o[0], grid[1] - o[1]];
            let f = [o[0] - self.at[c][0], o[1] - self.at[c][1]];
            let (qa, qb, qc) = (d[0] * d[0] + d[1] * d[1], 2.0 * (f[0] * d[0] + f[1] * d[1]), f[0] * f[0] + f[1] * f[1] - r * r);
            let disc = qb * qb - 4.0 * qa * qc;
            if qa <= 0.0 || disc < 0.0 {
                continue;
            }
            let t = [(-qb + disc.sqrt()) / (2.0 * qa), (-qb - disc.sqrt()) / (2.0 * qa)].into_iter().min_by(|x, y| (x - 1.0).abs().total_cmp(&(y - 1.0).abs())).unwrap();
            let at = [o[0] + t * d[0], o[1] + t * d[1]];
            if (at[0] - grid[0]).hypot(at[1] - grid[1]) < 1e-6 {
                points[p]["pos"] = json!(at);
            }
        }
        points
    }

    /// The sketch as a timeline feature of `component` (0 is the design itself).
    pub fn feature(&self, component: u64) -> Value {
        let mut counters = serde_json::Map::new();
        for (kind, count) in KINDS.iter().zip(self.counters) {
            if count > 0 {
                counters.insert((*kind).into(), json!(count));
            }
        }
        let mut feature = json!({
            "type": "sketch",
            "name": self.name,
            "plane": self.plane.json(),
            "sketch": {"points": self.placed(), "curves": self.curves, "constraints": [], "counters": counters},
        });
        if component != 0 {
            feature["component"] = json!(component);
        }
        feature
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outline::{arc, polygon};

    #[test]
    fn curves_that_meet_share_a_point() {
        let mut s = Sketch::new("Outline", Plane::Across(0.0));
        s.draw(&[
            Piece::Fit(vec![[10.0, 0.0], [11.0, 0.5], [12.0, 1.5]]),
            Piece::Arc { c: [0.0, 0.0], a: [12.0, 1.5], b: [0.0, 12.093_386_622_447_824] },
            Piece::Line(vec![[0.0, 12.093_386_622_447_824], [0.0, 10.0], [10.0, 0.0]]),
            Piece::Circle { c: [0.0, 0.0], r: 3.0 },
        ]);
        let f = s.feature(7);
        assert_eq!(f["component"], json!(7));
        assert_eq!(f["plane"], json!({"type": "origin", "name": "XY"}));
        let sk = &f["sketch"];
        // The origin, three points on the curve, the arc's end and the corner: the shared ends
        // are one point each.
        assert_eq!(sk["points"].as_array().unwrap().len(), 6);
        assert!(sk["points"].as_array().unwrap().iter().all(|p| p["fixed"] == json!(true)));
        let kinds: Vec<&str> = sk["curves"].as_array().unwrap().iter().map(|c| c["type"].as_str().unwrap()).collect();
        assert_eq!(kinds, ["spline", "arc", "line", "line", "circle"]);
        assert_eq!(sk["curves"][0]["pts"], json!([1, 2, 3]));
        assert_eq!((sk["curves"][1]["c"].clone(), sk["curves"][1]["a"].clone()), (json!(0), json!(3)));
        assert_eq!(sk["curves"][3]["b"], json!(1), "the outline closes on its first point");
        assert_eq!(sk["counters"], json!({"p": 5, "l": 2, "a": 1, "c": 1, "s": 1}));
        assert_eq!(sk["constraints"], json!([]));
    }

    /// A D's outline: the arcs' ends come off the grid onto their circles, so the lines they meet
    /// start where the arcs end, and an end two arcs share stays where the first put it.
    #[test]
    fn an_arcs_ends_lie_on_its_circle() {
        let r = 4.0f64;
        let (bed, top) = (-r * std::f64::consts::FRAC_1_SQRT_2, 3.5);
        let (x, xt) = ((r * r - bed * bed).sqrt(), (r * r - top * top).sqrt());
        let mut s = Sketch::new("D", Plane::Across(0.0));
        s.draw(&[
            Piece::Arc { c: [0.0, 0.0], a: [x, bed], b: [xt, top] },
            Piece::Line(vec![[xt, top], [-xt, top]]),
            Piece::Arc { c: [0.0, 0.0], a: [-xt, top], b: [-x, bed] },
            Piece::Line(vec![[-x, bed], [x, bed]]),
        ]);
        let f = s.feature(0);
        let pos = |i: usize| -> P {
            let p = &f["sketch"]["points"][i]["pos"];
            [p[0].as_f64().unwrap(), p[1].as_f64().unwrap()]
        };
        let curves = f["sketch"]["curves"].as_array().unwrap();
        for arc in curves.iter().filter(|c| c["type"] == json!("arc")) {
            let [a, b] = ["a", "b"].map(|k| pos(arc[k].as_u64().unwrap() as usize));
            assert!((a[0].hypot(a[1]) - b[0].hypot(b[1])).abs() < 1e-12, "{a:?} and {b:?} lie at one distance from the centre");
        }
        for (i, want) in [(1, [x, bed]), (2, [xt, top]), (3, [-xt, top]), (4, [-x, bed])] {
            assert!((pos(i)[0] - want[0]).hypot(pos(i)[1] - want[1]) < 1e-7, "point {i} moved by under 0.1 nm");
        }
        // Two arcs round different centres meet at a point: the second moves its other end.
        let mut s = Sketch::new("S", Plane::Across(0.0));
        s.add(&Piece::Arc { c: [0.0, 0.0], a: [1.000_000_04, 0.0], b: [0.0, 1.0] });
        let held = s.at[2];
        s.add(&Piece::Arc { c: [0.0, 2.0], a: [0.0, 1.0], b: [0.866_025_4, 2.5] });
        assert_eq!(s.at[2], held, "the shared end stays on the first arc's circle");
        let r2 = |p: P| p[0].hypot(p[1] - 2.0);
        assert!((r2(s.at[2]) - r2(*s.at.last().unwrap())).abs() < 1e-12);
    }

    /// The screw hole of a clamping hub with a square bore on 0.28 mm layers, as main drew it: its
    /// arc's right end, moved along the radius onto the circle, turned the plumb side above it 5e-7
    /// rad, and SolidCraft failed the cut ("the radial sector search at a common edge found no
    /// face use"). Slid along that side instead, the end lies on the circle and the side is plumb.
    #[test]
    fn an_arcs_end_slides_along_the_one_line_it_meets() {
        // The centre and the arc's ends on the grid, as the hub put them: 1.8 mm, leaning 36.6°.
        let (c, left, right) = ([-6.583_021_3, 17.195_347_3], [-8.027_719_9, 18.269_053_9], [-5.138_322_6, 18.269_053_9]);
        let s = Sketch::of(
            "hole",
            Plane::Axial,
            &[
                Piece::Arc { c, a: left, b: right },
                Piece::Line(vec![right, [right[0], right[1] + 0.14], [c[0], c[1] + 3.157_584], [left[0], left[1] + 0.14], left]),
            ],
        );
        let f = s.feature(0);
        let pos = |i: usize| -> P {
            let p = &f["sketch"]["points"][i]["pos"];
            [p[0].as_f64().unwrap(), p[1].as_f64().unwrap()]
        };
        let (a, b, above) = (pos(2), pos(3), pos(4));
        assert_eq!(b[0], above[0], "the side above the arc's end is plumb: {b:?} {above:?}");
        let rc = |p: P| (p[0] - pos(1)[0]).hypot(p[1] - pos(1)[1]);
        assert!((rc(a) - rc(b)).abs() < 1e-12, "both ends on the circle: {} {}", rc(a), rc(b));
        assert!((b[1] - right[1]).abs() < 1e-6, "moved under 1e-6 mm (1 nm): {b:?} {right:?}");
    }

    /// An arc's end that moves onto its circle keeps the radius's move where sliding along a line
    /// would not do: a line all but tangent to the circle there, two lines, a second arc, or a
    /// circle centred on it. Each time the end really moves (it is recorded as moved), and the
    /// feature gives it where the radius put it.
    #[test]
    fn an_arcs_end_keeps_the_radial_move_unless_one_line_alone_meets_it() {
        // The arc about the origin from (-1, 0), radius 1, to a grid point 1.4e-7 mm outside it.
        let (c, a, b) = ([0.0, 0.0], [-1.0, 0.0], [0.000_000_1, 1.000_000_1]);
        let cases: [(&str, Vec<Piece>); 4] = [
            ("a line all but tangent", vec![Piece::Line(vec![b, [5.0, 1.000_000_1]])]),
            ("two lines", vec![Piece::Line(vec![b, [0.0, 3.0]]), Piece::Line(vec![b, [3.0, 3.0]])]),
            ("a second arc and a line", vec![Piece::Arc { c: [0.000_000_1, 2.000_000_1], a: b, b: [1.000_000_1, 2.000_000_1] }, Piece::Line(vec![b, [0.0, 3.0]])]),
            ("a circle centred on it and a line", vec![Piece::Circle { c: b, r: 0.5 }, Piece::Line(vec![b, [0.0, 3.0]])]),
        ];
        for (what, more) in cases {
            let mut s = Sketch::new(what, Plane::Across(0.0));
            s.add(&Piece::Arc { c, a, b });
            s.draw(&more);
            assert!(s.moved.iter().any(|m| m.0 == 2), "{what}: the end moved onto the circle: {:?}", s.moved);
            let f = s.feature(0);
            let p = &f["sketch"]["points"][2]["pos"];
            let p = [p[0].as_f64().unwrap(), p[1].as_f64().unwrap()];
            assert_eq!(p, s.at[2], "{what}: the end stays where the radius put it");
            assert!((p[0].hypot(p[1]) - 1.0).abs() < 1e-12, "{what}: {p:?} on the circle");
            assert!((p[0] - b[0]).hypot(p[1] - b[1]) > 1e-8, "{what}: {p:?} moved off the grid point");
        }
        // One line alone, not tangent: the end slides along it, off the radius.
        let mut s = Sketch::new("slides", Plane::Across(0.0));
        s.add(&Piece::Arc { c, a, b });
        s.add(&Piece::Line(vec![b, [b[0], 3.0]]));
        let f = s.feature(0);
        let p = &f["sketch"]["points"][2]["pos"];
        assert_eq!(p[0].as_f64().unwrap(), b[0], "plumb: {p}");
        assert_ne!([p[0].as_f64().unwrap(), p[1].as_f64().unwrap()], s.at[2]);
    }

    #[test]
    fn planes_are_the_parts_own() {
        assert_eq!(Sketch::new("a", Plane::Across(2.5)).feature(0)["plane"], json!({"type": "offset", "base": {"type": "origin", "name": "XY"}, "distance": "2.5"}));
        assert_eq!(Sketch::new("a", Plane::Across(-1.0)).feature(0)["plane"]["distance"], json!("-1"));
        let axial = Sketch::new("a", Plane::Axial).feature(0);
        assert_eq!(axial["plane"]["plane"], json!({"origin": [0.0, 0.0, 0.0], "x_dir": [1.0, 0.0, 0.0], "y_dir": [0.0, 0.0, 1.0]}));
        assert!(axial.get("component").is_none(), "the design's own sketch names no component");
        let turned = Sketch::new("a", Plane::AxialAt(std::f64::consts::FRAC_PI_2)).feature(0);
        assert_eq!(turned["plane"]["plane"]["x_dir"], json!([0.0, 1.0, 0.0]));
        // Facing −Y it is the front plane; facing +X, its x runs along +Y, round the axis.
        let front = |p: Plane| Sketch::new("a", p).feature(0)["plane"].clone();
        assert_eq!(front(Plane::Facing(-std::f64::consts::FRAC_PI_2, 40.0)), front(Plane::Front(40.0)));
        assert_eq!(front(Plane::Facing(0.0, 40.0))["plane"], json!({"origin": [40.0, 0.0, 0.0], "x_dir": [0.0, 1.0, 0.0], "y_dir": [0.0, 0.0, 1.0]}));
        // Any plane: a wall facing +X at x = 12.5, its x along Y and its y up; its origin to the
        // micrometre.
        let custom = front(Plane::Custom { origin: [12.5, -3.0000004, 7.25], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] });
        assert_eq!(custom, json!({"type": "custom", "plane": {"origin": [12.5, -3.0, 7.25], "x_dir": [0.0, 1.0, 0.0], "y_dir": [0.0, 0.0, 1.0]}}));
        // Any plane, its directions made unit: square to an axle leaning 10° from Z towards -Y.
        let (s, c) = 10f64.to_radians().sin_cos();
        let tilted = Plane::Custom { origin: [1.0, 2.0, 3.0], x: [2.0, 0.0, 0.0], y: [0.0, c, s] };
        let plane = front(tilted)["plane"].clone();
        assert_eq!((plane["origin"].clone(), plane["x_dir"].clone()), (json!([1.0, 2.0, 3.0]), json!([1.0, 0.0, 0.0])));
        assert!((plane["y_dir"][1].as_f64().unwrap() - c).abs() < 1e-9);
    }

    #[test]
    fn a_planes_points_lie_where_its_feature_puts_them() {
        let near = |a: [f64; 3], b: [f64; 3]| (0..3).all(|i| (a[i] - b[i]).abs() < 1e-12);
        assert!(near(Plane::Across(2.5).point([1.0, 2.0]), [1.0, 2.0, 2.5]));
        assert!(near(Plane::Axial.point([3.0, 4.0]), [3.0, 0.0, 4.0]));
        assert!(near(Plane::Front(5.0).point([1.0, 2.0]), [1.0, -5.0, 2.0]));
        assert!(near(Plane::AxialAt(std::f64::consts::FRAC_PI_2).point([3.0, 1.0]), [0.0, 3.0, 1.0]));
        assert!(near(Plane::Facing(0.0, 40.0).point([2.0, 3.0]), [40.0, 2.0, 3.0]));
        assert!(near(Plane::Custom { origin: [1.0, 1.0, 1.0], x: [0.0, 2.0, 0.0], y: [0.0, 0.0, 3.0] }.point([1.0, 1.0]), [1.0, 2.0, 2.0]));
    }

    #[test]
    fn a_path_keeps_its_id_and_short_curves_fall_back_to_lines() {
        let mut s = Sketch::new("Path", Plane::Axial);
        s.named_line("axis", [0.0, 0.0], [0.0, 10.0]);
        s.add(&Piece::Fit(vec![[1.0, 1.0], [2.0, 2.0]]));
        s.add(&polygon(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]]));
        let f = s.feature(0);
        let curves = f["sketch"]["curves"].as_array().unwrap();
        assert_eq!(curves[0]["id"], json!("axis"));
        assert_eq!(curves[1]["type"], json!("line"), "a curve through two points is a line");
        assert_eq!(curves.len(), 5);
        assert_eq!(s.curves(), 5);
    }

    /// An arc that ends on the grid point it starts at: `outline` reads it as a whole circle,
    /// which a sketch's arc is not, so it is refused rather than drawn as nothing.
    #[test]
    #[should_panic(expected = "the sketch `Path` has an arc about [0.0, 0.0] that ends where it starts")]
    fn an_arc_that_ends_where_it_starts_is_refused() {
        Sketch::new("Path", Plane::Axial).add(&arc(5.0, 0.3, 0.3));
    }

    /// A point worked out as not a number would cast to the origin and be drawn there.
    #[test]
    #[should_panic(expected = "the sketch `Plate profile` has a point that is not a number: [NaN, 2.0]")]
    fn a_point_that_is_not_a_number_is_refused() {
        Sketch::new("Plate profile", Plane::Across(0.0)).add(&Piece::Line(vec![[1.0, 2.0], [(-1.0f64).sqrt(), 2.0]]));
    }
}
