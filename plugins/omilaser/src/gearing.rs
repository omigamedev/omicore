//! Gears cut from sheet (plan R3.4, omicore#49): each layer of a laminated stack drawn as the laser
//! cuts it. The teeth are omicore's (`omicore::gear` and `omicore::tooth`): an involute spur gear,
//! an internal ring or a rack, grown for the kerf by omicore's own involute offset, so the flanks
//! stay exact curves. The bore and the alignment pins' holes shrink by the same half kerf
//! (`omicore::laser::kerf`). A stepped helical or herringbone stack turns each layer's teeth by
//! t · tan β / r about the pins, which stay put, so the layers line up on them. Pure geometry, no
//! host calls; lengths in mm, angles in radians unless named in degrees.

use omicore::bore::{Bore, BORE};
use omicore::gear::{InternalGear, Mods, Rack, SpurGear};
use omicore::laser::kerf::{self, Loop};
use omicore::outline::{polar, polygon, Move, Outline, Piece, P};
use std::f64::consts::{PI, TAU};

pub type Refusal = (&'static str, String);

/// The least material left between a hole and another hole, the teeth's roots or the edge, mm. A
/// laser-cut web thinner than this breaks or chars through in 3 mm plywood. It never scales.
pub const WALL: f64 = 2.0;

/// The most layers a stack has, all its gears together: each layer is a part of its own, and a
/// run makes at most 256 host calls.
pub const MAX_LAYERS: u32 = 16;

/// What the stack's teeth are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// An external spur gear, with a bore.
    Spur,
    /// An internal (ring) gear: teeth inside a rim.
    Ring,
    /// A straight rack on a bar.
    Rack,
}

/// How the layers' teeth turn from one to the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// Every layer the same: a thick spur gear.
    Straight,
    /// Each layer turned one step further: a stepped helical gear.
    Helical,
    /// Turned one step a layer up to the middle, then back: a stepped herringbone.
    Herringbone,
}

/// One gear of the stack: its teeth and how many layers of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gear {
    pub teeth: u32,
    pub layers: u32,
}

/// The alignment pins.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pins {
    pub count: u32,
    /// The pin's own diameter.
    pub diameter: f64,
    /// The hole's diameter as it should come out: the pin and its fit.
    pub hole: f64,
    /// The radius of the circle they stand on (spur and ring), 0: automatic.
    pub circle: f64,
}

/// A laminated gear: its teeth, its layers, its bore and pins.
#[derive(Clone, Debug)]
pub struct Stack {
    pub kind: Kind,
    pub module: f64,
    /// Degrees.
    pub pressure_angle: f64,
    /// Taken off each tooth's thickness at the pitch circle, mm.
    pub backlash: f64,
    /// The root fillet as a multiple of the module (spur gears).
    pub root_fillet: f64,
    /// The gear, and on top of it, for a compound gear, the second one, on the same pins.
    pub gears: Vec<Gear>,
    pub style: Style,
    /// The helix angle, degrees.
    pub helix: f64,
    /// A left-hand helix: the layers turn clockwise going up.
    pub left: bool,
    /// The sheet's thickness: each layer's.
    pub t: f64,
    /// The ring's rim outside its tooth roots, or the rack's bar below them, mm.
    pub rim: f64,
    pub pins: Pins,
    /// The bore as it should come out, its fit's clearance on it (spur gears).
    pub bore: Bore,
}

/// One layer of a stack: which gear, which of that gear's layers, and its number up the stack.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    pub gear: usize,
    /// Its place among its gear's layers, from 0 at the bottom.
    pub index: u32,
    /// Its place in the stack, from 0 at the bottom.
    pub number: u32,
}

/// Points a flank is drawn through: omicore's eight-point setting, which draws a smooth curve
/// through up to seven ([`omicore::tooth::fit_points`]).
const FLANK_POINTS: u32 = 8;

impl Stack {
    pub fn spur(&self, teeth: u32) -> SpurGear {
        SpurGear {
            teeth,
            module: self.module,
            pressure_angle: self.pressure_angle,
            helix_angle: 0.0,
            backlash: self.backlash,
            flank_points: FLANK_POINTS,
            mods: Mods { root_fillet: self.root_fillet, ..Mods::default() },
        }
    }

    pub fn ring(&self) -> InternalGear {
        InternalGear { teeth: self.gears[0].teeth, module: self.module, pressure_angle: self.pressure_angle, backlash: self.backlash, flank_points: FLANK_POINTS, rim: self.rim, pinion_teeth: 0 }
    }

    pub fn rack(&self) -> Rack {
        Rack { teeth: self.gears[0].teeth, module: self.module, pressure_angle: self.pressure_angle, backlash: self.backlash, back: self.rim }
    }

    /// The pitch radius of gear `g` (a rack's pitch line has none: its pitch, π m, is given).
    pub fn pitch_radius(&self, g: usize) -> f64 {
        self.module * f64::from(self.gears[g].teeth) / 2.0
    }

    /// Every layer, from the bottom up: the first gear's, then the second's.
    pub fn layers(&self) -> Vec<Layer> {
        let mut out = Vec::new();
        for (g, gear) in self.gears.iter().enumerate() {
            for index in 0..gear.layers {
                out.push(Layer { gear: g, index, number: out.len() as u32 });
            }
        }
        out
    }

    /// How far one layer turns the next, radians: t · tan β / r (a rack's: how far it moves its
    /// teeth along, t · tan β, mm).
    pub fn step(&self, g: usize) -> f64 {
        let lead = self.t * self.helix.to_radians().tan();
        let sign = if self.left { -1.0 } else { 1.0 };
        match self.kind {
            Kind::Rack => sign * lead,
            _ => sign * lead / self.pitch_radius(g),
        }
    }

    /// How far layer `l`'s teeth turn (or, on a rack, move) from the first's.
    pub fn turn(&self, l: &Layer) -> f64 {
        let n = self.gears[l.gear].layers;
        let steps = match self.style {
            Style::Straight => 0,
            Style::Helical => l.index,
            Style::Herringbone => l.index.min(n - 1 - l.index),
        };
        f64::from(steps) * self.step(l.gear)
    }

    /// The radius the teeth leave for the pins and the bore: the smallest root circle of the
    /// stack's spur gears; a ring's root circle, its teeth's outer ends.
    fn root(&self) -> f64 {
        match self.kind {
            Kind::Spur => self.gears.iter().map(|g| self.spur(g.teeth).circles().root).fold(f64::INFINITY, f64::min),
            Kind::Ring => self.ring().circles().root,
            Kind::Rack => -1.25 * self.module,
        }
    }

    /// The ring's outer radius, rim included.
    fn outer(&self) -> f64 {
        self.ring().outer_radius()
    }

    /// Checks every input against the others, before anything is drawn: the teeth, the bore, the
    /// layers and the pins.
    pub fn check(&self) -> Result<(), Refusal> {
        if !(self.t.is_finite() && self.t > 0.0) {
            return Err(("sheet", "must be more than 0 mm".into()));
        }
        let total: u32 = self.gears.iter().map(|g| g.layers).sum();
        if total == 0 || total > MAX_LAYERS {
            let field = if self.gears.len() > 1 { "layers2" } else { "layers" };
            return Err((field, format!("makes {total} layers: a stack takes 1 to {MAX_LAYERS}, each a part of its own")));
        }
        match self.kind {
            Kind::Spur => {
                for (g, gear) in self.gears.iter().enumerate() {
                    let field = if g == 0 { "teeth" } else { "teeth2" };
                    self.spur(gear.teeth).tooth().map_err(|(f, why)| (if f == "teeth" { field } else { f }, why))?;
                }
                self.bore.check(&BORE, self.root()).map_err(|e| match e {
                    omicore::Failure::Input(f, why) => (f, why),
                    other => ("bore", format!("{other:?}")),
                })?;
            }
            Kind::Ring => {
                let ring = self.ring();
                ring.validate().map_err(|(f, why)| (if f == "rim" { "rim" } else { f }, why))?;
                ring.bore_outline(0.0)?;
            }
            Kind::Rack => {
                self.rack().validate().map_err(|(f, why)| (if f == "back" { "rim" } else { f }, why))?;
                self.rack().profile()?;
            }
        }
        self.pin_positions()?;
        Ok(())
    }

    /// Where the alignment pins go, refused when they don't fit between the bore and the teeth (on
    /// a ring, in its rim; on a rack, along its bar), a wall clear of everything.
    pub fn pin_positions(&self) -> Result<Vec<P>, Refusal> {
        let n = self.pins.count;
        if n == 0 {
            return Ok(Vec::new());
        }
        let half = self.pins.hole / 2.0;
        match self.kind {
            Kind::Rack => {
                let rack = self.rack();
                let length = rack.length();
                let pitch = length / f64::from(n);
                if self.rim < self.pins.hole + 2.0 * WALL {
                    return Err(("rim", format!("leaves no room for {:.1} mm pin holes in the bar: make it at least {:.1} mm, or the pins smaller", self.pins.hole, self.pins.hole + 2.0 * WALL)));
                }
                if pitch < self.pins.hole + WALL {
                    return Err(("pins", format!("{n} pins don't fit along a {length:.1} mm rack: use fewer")));
                }
                let y = self.root() - self.rim / 2.0;
                Ok((0..n).map(|k| [(f64::from(k) + 0.5) * pitch, y]).collect())
            }
            _ => {
                let (inner, outer) = match self.kind {
                    Kind::Spur => (if self.bore.is_some() { self.bore.reach() } else { 0.0 } + WALL + half, self.root() - WALL - half),
                    _ => (self.root() + WALL + half, self.outer() - WALL - half),
                };
                let where_ = if self.kind == Kind::Spur { "between the bore and the teeth' roots" } else { "in the rim" };
                if outer < inner - 1e-9 {
                    let field = if self.kind == Kind::Ring { "rim" } else { "pin_d" };
                    return Err((field, format!("leaves no room for {:.1} mm pin holes {where_}: use smaller pins{}", self.pins.hole, if self.kind == Kind::Spur { ", a smaller bore or more teeth" } else { ", or a wider rim" })));
                }
                let r = if self.pins.circle > 0.0 {
                    if self.pins.circle < inner - 1e-9 || self.pins.circle > outer + 1e-9 {
                        return Err(("pin_circle", format!("must be 0 (automatic) or a radius from {inner:.2} to {outer:.2} mm, a {WALL} mm wall clear of {}", if self.kind == Kind::Spur { "the bore and the roots" } else { "the teeth and the rim's edge" })));
                    }
                    self.pins.circle
                } else if n == 1 && self.kind == Kind::Spur && !self.bore.is_some() {
                    0.0
                } else {
                    (inner + outer) / 2.0
                };
                if n > 1 && 2.0 * r * (PI / f64::from(n)).sin() < self.pins.hole + WALL {
                    return Err(("pins", format!("{n} pins of {:.1} mm don't fit round a {:.1} mm circle: use fewer", self.pins.hole, 2.0 * r)));
                }
                Ok((0..n).map(|k| polar(r, TAU * f64::from(k) / f64::from(n))).collect())
            }
        }
    }

    /// The holes every layer has, as they should come out: the bore and the pins.
    pub fn holes(&self) -> Result<Outline, Refusal> {
        let mut out = Vec::new();
        if self.kind == Kind::Spur && self.bore.is_some() {
            out.extend(self.bore.outline([0.0, 0.0], 0.0));
        }
        out.extend(self.pin_positions()?.into_iter().map(|c| Piece::Circle { c, r: self.pins.hole / 2.0 }));
        Ok(out)
    }

    /// Layer `l` as the laser cuts it: its teeth, its outer edge and its holes, the material grown
    /// by `grow` all round (half the kerf; 0 when LightBurn makes the kerf up).
    pub fn cut(&self, l: &Layer, grow: f64) -> Result<Outline, Refusal> {
        let turn = self.turn(l);
        let holes = self.holes()?;
        let kerf_refusal = |why: String| ("module", format!("the teeth can't be cut with this kerf: {why}"));
        match self.kind {
            Kind::Spur => {
                let mut out = self.spur(self.gears[l.gear].teeth).grown_outline(turn, grow).map_err(|(f, why)| if f == "kerf" { kerf_refusal(why) } else { (f, why) })?;
                out.extend(grow_holes(&holes, grow).map_err(|why| ("bore", format!("can't be cut with this kerf: {why}")))?);
                Ok(out)
            }
            Kind::Ring => {
                let ring = self.ring();
                let mut out = vec![Piece::Circle { c: [0.0, 0.0], r: ring.outer_radius() + grow }];
                out.extend(ring.grown_bore_outline(turn, grow).map_err(|(f, why)| if f == "kerf" { kerf_refusal(why) } else { (f, why) })?);
                out.extend(grow_holes(&holes, grow).map_err(|why| ("pin_d", format!("can't be cut with this kerf: {why}")))?);
                Ok(out)
            }
            Kind::Rack => {
                // The teeth move along the bar; its ends and the pins stay. A rack's outline is
                // straight lines: omicore's kerf offset grows it exactly.
                let rack = self.rack();
                let mut bar = rack.profile()?;
                let (x0, x1) = (0.0, rack.length());
                // Teeth repeat every pitch: a move of more than half of one is the same teeth moved
                // less, the other way.
                let shift = turn - rack.pitch() * (turn / rack.pitch()).round();
                for p in bar.iter_mut() {
                    if p[0] > x0 + 1e-9 && p[0] < x1 - 1e-9 {
                        p[0] += shift;
                    }
                }
                // A tooth moved past an end of the bar is cut off there.
                let bar: Vec<P> = bar.into_iter().map(|p| [p[0].clamp(x0, x1), p[1]]).collect();
                let mut all = vec![polygon(&dedup(&bar))];
                all.extend(holes);
                if grow == 0.0 {
                    return Ok(all);
                }
                kerf::grow(&all, grow).map_err(kerf_refusal)
            }
        }
    }

    /// The layer's face as plain shapes the teeth lie outside of (spur and ring: the root circle; a
    /// rack: its bar below the roots) less its holes, for finding where a label and a point well
    /// inside its top face go. Drawn as it should come out.
    pub fn face(&self) -> Result<Outline, Refusal> {
        let mut out = match self.kind {
            Kind::Spur => vec![Piece::Circle { c: [0.0, 0.0], r: self.root() }],
            Kind::Ring => vec![Piece::Circle { c: [0.0, 0.0], r: self.outer() }, Piece::Circle { c: [0.0, 0.0], r: self.root() }],
            Kind::Rack => {
                let l = self.rack().length();
                let (top, bottom) = (self.root(), self.root() - self.rim);
                vec![polygon(&[[0.0, bottom], [l, bottom], [l, top], [0.0, top]])]
            }
        };
        out.extend(self.holes()?);
        Ok(out)
    }

    /// The width of gear `g`'s teeth at their tips, mm, and the narrowest of the stack's.
    pub fn tip_land(&self) -> f64 {
        match self.kind {
            Kind::Spur => self
                .gears
                .iter()
                .filter_map(|g| self.spur(g.teeth).tooth().ok())
                .map(|t| 2.0 * t.tip.0 * t.tip.1.sin())
                .fold(f64::INFINITY, f64::min),
            Kind::Rack => (PI * self.module / 2.0 - self.backlash) - 2.0 * self.module * self.pressure_angle.to_radians().tan(),
            // A ring's teeth are an external gear's spaces: wider at their tips than a gear's.
            Kind::Ring => {
                let c = self.ring().circles();
                let space = (PI * self.module / 2.0 + self.backlash) / (2.0 * c.pitch) + inv(self.pressure_angle.to_radians()) - inv((c.base / c.tip).min(1.0).acos());
                c.tip * (TAU / f64::from(self.gears[0].teeth) - 2.0 * space)
            }
        }
    }
}

/// The involute function, tan α − α.
fn inv(a: f64) -> f64 {
    a.tan() - a
}

/// `pts` without points that repeat the one before (a tooth cut off at an end of the bar).
fn dedup(pts: &[P]) -> Vec<P> {
    let mut out: Vec<P> = Vec::with_capacity(pts.len());
    for &p in pts {
        if out.last().is_none_or(|q: &P| (q[0] - p[0]).hypot(q[1] - p[1]) > 1e-9) {
            out.push(p);
        }
    }
    while out.len() > 1 && (out[0][0] - out[out.len() - 1][0]).hypot(out[0][1] - out[out.len() - 1][1]) <= 1e-9 {
        out.pop();
    }
    out
}

/// Holes shrunk by `d` (grown for `d` < 0), each as omicore's kerf offset moves a hole: a circle
/// keeps its centre, lines move square to themselves, corners are cut back or mitred.
pub fn grow_holes(holes: &[Piece], d: f64) -> Result<Outline, String> {
    if d == 0.0 || holes.is_empty() {
        return Ok(holes.to_vec());
    }
    // A frame round them makes them holes: the kerf offset tells holes from outlines by nesting.
    let pts: Vec<P> = holes.iter().flat_map(|p| p.sample(0.1)).collect();
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    for p in &pts {
        for k in 0..2 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    let m = 10.0 + d.abs();
    let mut all = vec![polygon(&[[lo[0] - m, lo[1] - m], [hi[0] + m, lo[1] - m], [hi[0] + m, hi[1] + m], [lo[0] - m, hi[1] + m]])];
    all.extend(holes.iter().cloned());
    let mut moved = Vec::new();
    for (l, hole) in kerf::oriented(&all)? {
        if !hole {
            continue;
        }
        moved.push(match l {
            Loop::Circle { .. } => kerf::offset(&l, -d)?,
            _ => kerf::offset(&l, d)?,
        });
    }
    Ok(kerf::pieces(&moved))
}

/// An outline turned and moved: a pin's circle, a label's strokes.
pub fn place(pieces: &[Piece], m: Move) -> Outline {
    omicore::outline::moved(pieces, m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use omicore::bore::Shape;
    use omicore::outline::{clearance, enclosed_area, loops};

    fn stack(kind: Kind) -> Stack {
        Stack {
            kind,
            module: 2.0,
            pressure_angle: 20.0,
            backlash: 0.1,
            root_fillet: 0.25,
            gears: vec![Gear { teeth: if kind == Kind::Ring { 60 } else { 24 }, layers: 3 }],
            style: Style::Straight,
            helix: 0.0,
            left: false,
            t: 3.0,
            rim: 8.0,
            pins: Pins { count: 2, diameter: 3.0, hole: 3.0, circle: 0.0 },
            bore: Bore { shape: Shape::D, size: 5.0, flat: 0.0, clearance: 0.0 },
        }
    }

    #[test]
    fn a_helical_stack_turns_each_layer_by_its_lead_over_the_pitch_radius() {
        let mut s = stack(Kind::Spur);
        s.gears[0].layers = 4;
        s.style = Style::Helical;
        s.helix = 15.0;
        let step = 3.0 * 15f64.to_radians().tan() / 24.0;
        let turns: Vec<f64> = s.layers().iter().map(|l| s.turn(l)).collect();
        for (i, t) in turns.iter().enumerate() {
            assert!((t - i as f64 * step).abs() < 1e-12, "{turns:?}");
        }
        // Left-handed, the other way; a herringbone up to its middle and back.
        s.left = true;
        assert!((s.turn(&s.layers()[3]) + 3.0 * step).abs() < 1e-12);
        s.left = false;
        s.style = Style::Herringbone;
        let back: Vec<f64> = s.layers().iter().map(|l| s.turn(l) / step).collect();
        assert!(back.iter().zip([0.0, 1.0, 1.0, 0.0]).all(|(a, b)| (a - b).abs() < 1e-12), "{back:?}");
        s.gears[0].layers = 5;
        let back: Vec<f64> = s.layers().iter().map(|l| (s.turn(l) / step).round()).collect();
        assert_eq!(back, [0.0, 1.0, 2.0, 1.0, 0.0]);
        // Straight: every layer the same.
        s.style = Style::Straight;
        assert!(s.layers().iter().all(|l| s.turn(l) == 0.0));
        // A compound stack numbers its layers up the stack, each gear turning from its own first.
        s.style = Style::Helical;
        s.gears = vec![Gear { teeth: 40, layers: 2 }, Gear { teeth: 12, layers: 3 }];
        let l = s.layers();
        assert_eq!(l.iter().map(|l| (l.gear, l.index, l.number)).collect::<Vec<_>>(), [(0, 0, 0), (0, 1, 1), (1, 0, 2), (1, 1, 3), (1, 2, 4)]);
        assert!((s.turn(&l[4]) - 2.0 * 3.0 * 15f64.to_radians().tan() / 12.0).abs() < 1e-12);
    }

    #[test]
    fn pins_stand_between_the_bore_and_the_roots_a_wall_clear_of_both() {
        let s = stack(Kind::Spur);
        let pins = s.pin_positions().unwrap();
        assert_eq!(pins.len(), 2);
        let root = s.spur(24).circles().root;
        let r = pins[0][0].hypot(pins[0][1]);
        // Midway: from the bore's reach plus a wall and a pin's radius to the root less the same.
        assert!((r - (s.bore.reach() + root) / 2.0).abs() < 1e-9, "{r}");
        assert!(r - 1.5 >= s.bore.reach() + WALL - 1e-9 && r + 1.5 <= root - WALL + 1e-9);
        assert!((pins[1][0] + r).abs() < 1e-9, "opposite each other");
        // Too big for a small gear: refused, naming the pins.
        let mut small = stack(Kind::Spur);
        small.gears[0].teeth = 10;
        small.pins.hole = 5.0;
        assert_eq!(small.pin_positions().unwrap_err().0, "pin_d");
        // A circle of the user's must leave the walls.
        let mut given = stack(Kind::Spur);
        given.pins.circle = 21.0;
        assert_eq!(given.pin_positions().unwrap_err().0, "pin_circle");
        given.pins.circle = 12.0;
        assert!((given.pin_positions().unwrap()[0][0] - 12.0).abs() < 1e-12);
        // Six pins on a small circle crowd each other.
        let mut crowd = stack(Kind::Spur);
        crowd.gears[0].teeth = 14;
        crowd.bore.size = 0.0;
        crowd.pins.count = 6;
        crowd.pins.hole = 4.0;
        assert_eq!(crowd.pin_positions().unwrap_err().0, "pins");
        // On a ring, in its rim; on a rack, along its bar.
        let ring = stack(Kind::Ring);
        let c = ring.ring().circles();
        let rp = ring.pin_positions().unwrap()[0][0];
        assert!(rp - 1.5 >= c.root + WALL - 1e-9 && rp + 1.5 <= ring.ring().outer_radius() - WALL + 1e-9, "{rp}");
        let rack = stack(Kind::Rack);
        let pr = rack.pin_positions().unwrap();
        assert!((pr[0][1] - (-2.5 - 4.0)).abs() < 1e-12 && (pr[1][0] - 0.75 * rack.rack().length()).abs() < 1e-9);
        let mut thin = stack(Kind::Rack);
        thin.rim = 5.0;
        assert_eq!(thin.pin_positions().unwrap_err().0, "rim");
    }

    #[test]
    fn a_layer_is_cut_half_a_kerf_outside_the_gear_and_inside_its_holes() {
        for kind in [Kind::Spur, Kind::Ring, Kind::Rack] {
            let s = stack(kind);
            let l = s.layers()[0];
            let drawn = s.cut(&l, 0.0).unwrap();
            let cut = s.cut(&l, 0.05).unwrap();
            // The teeth, the edge and each hole are loops of their own.
            let expected = match kind {
                Kind::Spur => 1 + 1 + 2,
                Kind::Ring => 2 + 2,
                Kind::Rack => 1 + 2,
            };
            assert_eq!(loops(&drawn, 0.01).len(), expected, "{kind:?}");
            assert_eq!(loops(&cut, 0.01).len(), expected, "{kind:?}");
            // Every point of the cut is half a kerf outside the part's material: 0.05 from it,
            // a little more where it is carried on round a corner, a little less on a straight run
            // below the base circle.
            let pts: Vec<P> = cut.iter().flat_map(|p| p.sample(0.02)).collect();
            let out: Vec<f64> = pts.iter().map(|&p| -clearance(&drawn, p)).collect();
            let (lo, hi) = out.iter().fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(*x), b.max(*x)));
            assert!(lo > 0.04 && hi < 0.08, "{kind:?}: {lo} to {hi}");
            // The material grows: by its edge's length times half a kerf, near enough.
            assert!(enclosed_area(&cut, 0.002) > enclosed_area(&drawn, 0.002), "{kind:?}");
        }
    }

    #[test]
    fn a_helical_layer_turns_its_teeth_but_not_its_holes() {
        let mut s = stack(Kind::Spur);
        s.style = Style::Helical;
        s.helix = 20.0;
        let [a, b, ..] = s.layers()[..] else { panic!() };
        let (ca, cb) = (s.cut(&a, 0.0).unwrap(), s.cut(&b, 0.0).unwrap());
        let circles = |o: &Outline| o.iter().filter_map(|p| if let Piece::Circle { c, r } = p { Some((*c, *r)) } else { None }).collect::<Vec<_>>();
        assert_eq!(circles(&ca), circles(&cb), "the pins stay");
        assert_ne!(ca, cb, "the teeth turn");
        // The second layer's teeth are the first's turned by one step about the axis.
        let turned = s.spur(24).outline(s.step(0)).unwrap();
        assert_eq!(cb[..turned.len()], turned[..]);
        // On a rack the teeth move along the bar by t · tan β, its ends stay.
        let mut r = stack(Kind::Rack);
        r.style = Style::Helical;
        r.helix = 10.0;
        let l = r.layers();
        let xs = |o: &Outline| o.iter().flat_map(|p| p.sample(0.1)).map(|p| p[0]).fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
        assert_eq!(xs(&r.cut(&l[0], 0.0).unwrap()), xs(&r.cut(&l[2], 0.0).unwrap()));
        assert!(r.cut(&l[2], 0.0).unwrap() != r.cut(&l[0], 0.0).unwrap());
    }

    #[test]
    fn a_stack_is_checked_before_it_is_drawn() {
        assert!(stack(Kind::Spur).check().is_ok() && stack(Kind::Ring).check().is_ok() && stack(Kind::Rack).check().is_ok());
        let mut s = stack(Kind::Spur);
        s.bore.size = 40.0;
        assert_eq!(s.check().unwrap_err().0, "bore");
        let mut s = stack(Kind::Spur);
        s.gears = vec![Gear { teeth: 24, layers: 9 }, Gear { teeth: 12, layers: 8 }];
        assert_eq!(s.check().unwrap_err().0, "layers2");
        // A compound gear's pins and bore fit its smaller gear.
        let mut s = stack(Kind::Spur);
        s.gears = vec![Gear { teeth: 40, layers: 2 }, Gear { teeth: 9, layers: 2 }];
        assert_eq!(s.check().unwrap_err().0, "pin_d");
        s.pins.count = 0;
        assert!(s.check().is_ok());
        let mut ring = stack(Kind::Ring);
        ring.gears[0].teeth = 10;
        assert_eq!(ring.check().unwrap_err().0, "teeth");
        // A kerf too wide for the teeth is refused for the module.
        let s = stack(Kind::Spur);
        assert_eq!(s.cut(&s.layers()[0], 0.6).unwrap_err().0, "module");
    }

    #[test]
    fn the_tips_are_measured_for_the_thin_teeth_warning() {
        // Module 2, 20°: a spur gear's tips about 1.4 mm across, a rack's 1.5.
        let spur = stack(Kind::Spur).tip_land();
        assert!(spur > 1.0 && spur < 2.0, "{spur}");
        let rack = stack(Kind::Rack).tip_land();
        assert!((rack - (PI - 0.1 - 4.0 * 20f64.to_radians().tan())).abs() < 1e-12, "{rack}");
        let ring = stack(Kind::Ring).tip_land();
        assert!(ring > spur, "{ring}");
    }

    #[test]
    fn holes_shrink_by_the_move_whatever_their_shape() {
        let d = Bore { shape: Shape::D, size: 5.0, flat: 0.0, clearance: 0.0 };
        let hex = Bore { shape: Shape::Hex, size: 5.0, flat: 0.0, clearance: 0.0 };
        for b in [d, hex] {
            let o = b.outline([0.0, 0.0], 0.0);
            let g = grow_holes(&o, 0.05).unwrap();
            // A hole shrunk by 0.05 all round: its points lie 0.05 inside it.
            for p in g.iter().flat_map(|p| p.sample(0.02)) {
                let depth = clearance(&o, p);
                assert!(depth > 0.049 && depth < 0.08, "{:?}: {depth}", b.shape);
            }
        }
        let c = grow_holes(&[Piece::Circle { c: [3.0, 4.0], r: 1.5 }], 0.05).unwrap();
        assert_eq!(c, vec![Piece::Circle { c: [3.0, 4.0], r: 1.45 }]);
        assert!(grow_holes(&[Piece::Circle { c: [0.0, 0.0], r: 0.04 }], 0.05).is_err());
    }
}
