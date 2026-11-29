//! Where a hole goes: the frame of a picked face, which way the face looks when the part is
//! printed, and the placements that take the world into a component's own frame. Pure geometry,
//! in mm; no host calls.

use omicore::model::Place;
use omicore::outline::P;
use serde_json::{json, Value};

pub type V3 = [f64; 3];

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn scale(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}

/// `a` made a unit vector; `None` for one too short to have a direction.
pub fn unit(a: V3) -> Option<V3> {
    let n = norm(a);
    (n > 1e-9 && n.is_finite()).then(|| scale(a, 1.0 / n))
}

/// A face counts as level when its normal is within this of the print direction (degrees).
pub const LEVEL: f64 = 0.5;

/// Which way a picked face looks when the part is printed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    /// Upwards, within the overhang limit of level: the hole goes down into the part, its axis
    /// within the limit of vertical, and every floor in it faces up.
    Up,
    /// Downwards, within the overhang limit of level: the hole goes up into the part, so a
    /// pocket's top is a ceiling and a blind end hangs over air.
    Down,
    /// Neither: the hole's axis lies more than the overhang limit from vertical, so its top
    /// overhangs and it is drawn as a teardrop.
    Side,
}

impl Facing {
    pub fn name(self) -> &'static str {
        match self {
            Facing::Up => "up",
            Facing::Down => "down",
            Facing::Side => "side",
        }
    }
}

/// How the face with outward normal `n` lies for printing with `up` up and an overhang limit of
/// `limit` degrees from vertical: which way it faces, how far the hole's axis leans from vertical
/// (degrees), and whether the face is level (within [`LEVEL`]).
pub fn facing(n: V3, up: V3, limit: f64) -> (Facing, f64, bool) {
    let c = dot(n, up).clamp(-1.0, 1.0);
    let tilt = c.abs().acos().to_degrees();
    let level = tilt <= LEVEL;
    let way = if tilt > limit + 1e-9 {
        Facing::Side
    } else if c > 0.0 {
        Facing::Up
    } else {
        Facing::Down
    };
    (way, tilt, level)
}

/// The print frame on the bed: two level directions `u` and `v`, with u × v = `up`. With +Z up they
/// are +X and +Y; otherwise `u` is the world axis that lies flattest, made level.
pub fn print_axes(up: V3) -> (V3, V3) {
    let up = unit(up).unwrap_or([0.0, 0.0, 1.0]);
    let candidates = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let flattest = candidates.into_iter().min_by(|a, b| dot(*a, up).abs().total_cmp(&dot(*b, up).abs())).unwrap();
    let u = unit(sub(flattest, scale(up, dot(flattest, up)))).unwrap();
    (u, cross(up, u))
}

/// A frame on a picked face: its origin `at` on the face, `n` the face's outward normal, `x` and
/// `y` in the face, with x × y = n, so that a sketch on it has n for its normal and an extrude
/// "negative" goes into the part. A hole's depth is measured along −n.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub at: V3,
    pub x: V3,
    pub y: V3,
    pub n: V3,
}

impl Frame {
    /// The frame of a face with outward normal `n` at `at`, the part printed with `up` up.
    /// - On a face that is not level, `y` points up the face as steeply as it can: in a hole's
    ///   cross-section it is the print direction, as the kit's teardrops want.
    /// - On a level face, `x` and `y` are the print frame's [`print_axes`], with `y` reversed on a
    ///   face that looks down, so that x × y stays n.
    pub fn new(at: V3, n: V3, up: V3) -> Frame {
        let n = unit(n).unwrap_or([0.0, 0.0, 1.0]);
        let up = unit(up).unwrap_or([0.0, 0.0, 1.0]);
        let along = sub(up, scale(n, dot(up, n)));
        if dot(n, up).abs().acos().to_degrees() > LEVEL {
            if let Some(y) = unit(along) {
                return Frame { at, x: cross(y, n), y, n };
            }
        }
        let (u, v) = print_axes(up);
        let y = if dot(n, up) >= 0.0 { v } else { scale(v, -1.0) };
        Frame { at, x: u, y, n }
    }

    /// The point `x` and `y` along the face from the origin and `depth` into the part.
    pub fn point(&self, x: f64, y: f64, depth: f64) -> V3 {
        add(self.at, add(add(scale(self.x, x), scale(self.y, y)), scale(self.n, -depth)))
    }

    /// The direction (`x`, `y`) of the face's own frame, in the world.
    pub fn dir(&self, d: P) -> V3 {
        add(scale(self.x, d[0]), scale(self.y, d[1]))
    }

    /// A world direction in the face's frame: its `x` and `y` parts.
    pub fn flat(&self, w: V3) -> P {
        [dot(w, self.x), dot(w, self.y)]
    }

    /// The same frame with its origin moved along the face.
    pub fn moved(&self, d: P) -> Frame {
        Frame { at: self.point(d[0], d[1], 0.0), ..*self }
    }

    /// Whether the frame's `y` is the face's print-up direction reversed: on a level face that
    /// looks down. The kit draws hanging holes in the print frame; on such a face they are
    /// mirrored into this one.
    pub fn mirrored(&self, up: V3) -> bool {
        dot(self.n, up) < 0.0 && dot(self.n, up).abs().acos().to_degrees() <= LEVEL
    }
}

/// A placement from component.list's column-major 4 × 4 (`m[column][row]`, the translation in the
/// last column); `None` for one that does not read.
pub fn place_of(transform: &Value) -> Option<Place> {
    let col = |i: usize| -> Option<V3> {
        let c = transform.get(i)?.as_array()?;
        Some([c.first()?.as_f64()?, c.get(1)?.as_f64()?, c.get(2)?.as_f64()?])
    };
    Some(Place { x: col(0)?, y: col(1)?, z: col(2)?, at: col(3)? })
}

/// A world point in the frame of a component placed by `world` (its placement in the world).
pub fn local_point(world: &Place, p: V3) -> V3 {
    world.inverse().point(p)
}

/// A world direction in the frame of a component placed by `world`.
pub fn local_dir(world: &Place, d: V3) -> V3 {
    let inv = world.inverse();
    sub(inv.point(d), inv.point([0.0; 3]))
}

/// Rounds to a micrometre, as the commands are given lengths.
pub fn round(x: f64) -> f64 {
    (x * 1e6).round() / 1e6 + 0.0
}

/// A point or a direction, rounded to a micrometre (a direction to 1e-9), as a command takes it.
pub fn v3(p: V3) -> Value {
    json!(p.map(round))
}

pub fn unit_v3(d: V3) -> Value {
    json!(d.map(|c| (c * 1e9).round() / 1e9 + 0.0))
}

/// A sketch plane through `origin` with axes `x` and `y`, all given in the world, as a custom
/// plane in the frame of a component placed by `world`.
pub fn plane(world: &Place, origin: V3, x: V3, y: V3) -> Value {
    let (o, x, y) = (local_point(world, origin), local_dir(world, x), local_dir(world, y));
    json!({"type": "custom", "plane": {"origin": v3(o), "x_dir": unit_v3(x), "y_dir": unit_v3(y)}})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: V3, b: V3) -> bool {
        (0..3).all(|i| (a[i] - b[i]).abs() < 1e-9)
    }

    const UP: V3 = [0.0, 0.0, 1.0];

    #[test]
    fn faces_look_up_down_or_aside_by_the_overhang_limit() {
        assert_eq!(facing(UP, UP, 46.4), (Facing::Up, 0.0, true));
        let (way, tilt, level) = facing([0.0, 0.0, -1.0], UP, 46.4);
        assert_eq!((way, level), (Facing::Down, true));
        assert!(tilt.abs() < 1e-9);
        assert_eq!(facing([0.0, -1.0, 0.0], UP, 46.4).0, Facing::Side);
        // A face leaning 40° faces up: its hole leans 40° from vertical, within 46.4°.
        let leaning = [40f64.to_radians().sin(), 0.0, 40f64.to_radians().cos()];
        let (way, tilt, level) = facing(leaning, UP, 46.4);
        assert_eq!((way, level), (Facing::Up, false));
        assert!((tilt - 40.0).abs() < 1e-9);
        // Leaning 50°, the hole lies too flat: a teardrop.
        let steep = [50f64.to_radians().sin(), 0.0, 50f64.to_radians().cos()];
        assert_eq!(facing(steep, UP, 46.4).0, Facing::Side);
        // Printed on its side, +Y up: the top face is a wall.
        assert_eq!(facing(UP, [0.0, 1.0, 0.0], 46.4).0, Facing::Side);
    }

    #[test]
    fn a_frame_is_right_handed_with_y_up_the_face() {
        // A wall facing -Y: x along +X, y up.
        let f = Frame::new([1.0, 0.0, 2.0], [0.0, -1.0, 0.0], UP);
        assert!(near(f.y, UP) && near(f.x, [1.0, 0.0, 0.0]));
        assert!(near(cross(f.x, f.y), f.n));
        assert!(near(f.point(0.0, 0.0, 5.0), [1.0, 5.0, 2.0]), "depth goes into the part");
        // The top face: the print frame, X and Y.
        let top = Frame::new([0.0; 3], UP, UP);
        assert!(near(top.x, [1.0, 0.0, 0.0]) && near(top.y, [0.0, 1.0, 0.0]) && !top.mirrored(UP));
        // The bottom face: X and -Y, so that x × y is -Z; mirrored against the print frame.
        let bottom = Frame::new([0.0; 3], [0.0, 0.0, -1.0], UP);
        assert!(near(bottom.x, [1.0, 0.0, 0.0]) && near(bottom.y, [0.0, -1.0, 0.0]) && bottom.mirrored(UP));
        assert!(near(cross(bottom.x, bottom.y), bottom.n));
        // A leaning face: y up its slope.
        let s = 30f64.to_radians();
        let leaning = Frame::new([0.0; 3], [s.sin(), 0.0, s.cos()], UP);
        assert!(near(leaning.y, [-s.cos(), 0.0, s.sin()]) && near(leaning.x, [0.0, 1.0, 0.0]));
        assert!(near(cross(leaning.x, leaning.y), leaning.n));
        // Moved along the face, the axes stay.
        let m = f.moved([3.0, 4.0]);
        assert!(near(m.at, [4.0, 0.0, 6.0]) && m.x == f.x);
        assert_eq!(f.flat([0.0, 0.0, 2.0]), [0.0, 2.0]);
        assert!(near(f.dir([1.0, 1.0]), [1.0, 0.0, 1.0]));
    }

    #[test]
    fn the_print_frame_follows_a_marked_print_face() {
        // Laid on its -Y face: up is +Y, u the flattest world axis, X.
        let (u, v) = print_axes([0.0, 1.0, 0.0]);
        assert!(near(u, [1.0, 0.0, 0.0]) && near(cross(u, v), [0.0, 1.0, 0.0]));
        let (u, v) = print_axes(UP);
        assert!(near(u, [1.0, 0.0, 0.0]) && near(v, [0.0, 1.0, 0.0]));
    }

    #[test]
    fn world_points_and_directions_go_into_a_components_frame() {
        // component.list's transform of a placement turned a quarter about Z and moved (100, 50, 5).
        let t = json!([[0.0, 1.0, 0.0, 0.0], [-1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [100.0, 50.0, 5.0, 1.0]]);
        let world = place_of(&t).unwrap();
        // The local point (10, 20, 5) is at (100 - 20, 50 + 10, 10) in the world.
        assert!(near(world.point([10.0, 20.0, 5.0]), [80.0, 60.0, 10.0]));
        assert!(near(local_point(&world, [80.0, 60.0, 10.0]), [10.0, 20.0, 5.0]));
        assert!(near(local_dir(&world, [0.0, 1.0, 0.0]), [1.0, 0.0, 0.0]));
        let p = plane(&world, [80.0, 60.0, 10.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
        assert_eq!(p["plane"]["origin"], json!([10.0, 20.0, 5.0]));
        assert_eq!(p["plane"]["x_dir"], json!([1.0, 0.0, 0.0]));
        assert!(place_of(&json!([[1.0, 0.0]])).is_none());
    }
}
