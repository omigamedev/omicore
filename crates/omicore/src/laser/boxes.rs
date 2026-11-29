//! The panels of a box cut from sheet: finger-jointed, tab-and-slot or T-slot, open, closed, or
//! with a lift-off, sliding or living-hinge lid. Pure geometry; lengths in mm, before kerf.
//!
//! Each panel is first a slab, where it stands in the assembled box. Where two slabs overlap they
//! meet at a joint, a bar a sheet thick along their edge; where three overlap, at a corner of the
//! box. Each joint is cut into segments along its length, odd in number so that both ends belong
//! to one panel, alternately one panel's and the other's (the fingers); a corner goes to the
//! panel that ranks highest (front and back, then the sides, then the floor and the top). Every
//! piece of a joint belongs to one panel only, so the panels fit together; each panel is then its
//! slab, seen from inside the box, less every piece that belongs to another, and the notches are
//! widened so that each finger is the play narrower than its notch. A floor raised one sheet off
//! the bottom (tab and slot) turns its fingers into tabs through closed slots in the walls; a floor
//! and a top standing out of the walls by a lip (T-slot) take the walls' tabs in slots, and screws
//! through them into T-slots in the walls' edges, each holding a captive nut.

use super::panel::{region, segments, Rect};
use crate::hardware::{Clearance, Nut, Size};
use crate::model::{Place, V3};
use crate::outline::{Outline, Piece, P};

/// How the panels are joined.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// Fingers at every joint, the floor flush with the walls' bottom edges.
    Finger,
    /// The floor raised one sheet, its tabs through slots in the walls; fingers at the corners.
    Tab,
    /// The floor (and a closed top) a lip wider than the walls, the walls' tabs in its slots and
    /// screws into T-slots in their edges with captive nuts; fingers at the corners.
    TSlot,
}

/// What closes the box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lid {
    /// No lid.
    Open,
    /// A top joined like the floor.
    Closed,
    /// A plate resting on the walls, a smaller one under it to locate it.
    Lift,
    /// A plate sliding in slots near the top of the side walls, over a lowered front.
    Slide,
    /// The back wall carried on over a living hinge into the lid.
    Hinge,
}

/// The screws of a T-slot box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screws {
    pub size: Size,
    /// Under the head, mm.
    pub length: f64,
    /// At most this far apart along an edge, mm.
    pub spacing: f64,
}

/// A box, as its form asks for it.
#[derive(Clone, Debug, PartialEq)]
pub struct Spec {
    /// Inside length (x), width (y) and height (z).
    pub inside: [f64; 3],
    /// The sheet's thickness.
    pub t: f64,
    /// How wide a finger is.
    pub finger: f64,
    /// The clearance between each finger or tab and its notch or slot, in all, so the panels go
    /// together: what the fit ladder's tab that goes in by hand reads.
    pub play: f64,
    pub style: Style,
    pub lid: Lid,
    pub screws: Screws,
    /// Holes through the floor: each centre, from the middle of the inside, and its diameter.
    pub mount: Vec<(P, f64)>,
}

/// One panel, drawn flat about its own origin, seen from inside the box.
#[derive(Clone, Debug, PartialEq)]
pub struct Panel {
    /// `floor`, `front`, `back`, `left`, `right`, `top`, `lid`, `lip`.
    pub key: &'static str,
    /// Its name as it is scored on it: `FLOOR`.
    pub title: &'static str,
    /// Its outline and holes.
    pub cut: Outline,
    /// Single cut lines: a living hinge's slits.
    pub lines: Vec<Piece>,
    /// How far it reaches along its x and y.
    pub size: [f64; 2],
    /// Where it goes in the assembled box: its x and y as drawn, its z through its thickness; the
    /// box's inside centred on the origin, its floor's underside on z = 0.
    pub place: Place,
    /// Where its name is scored, the middle of its baseline, and how tall; none where it won't fit.
    pub label: Option<(P, f64)>,
}

/// The box worked out.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub panels: Vec<Panel>,
    /// Its outside: length, width and height, the lid closed.
    pub outside: [f64; 3],
    /// The T-slot screws and nuts it takes.
    pub screws: usize,
    /// How the box goes together.
    pub notes: Vec<String>,
}

/// An axis-aligned box in the box's own frame.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Aabb {
    lo: V3,
    hi: V3,
}

impl Aabb {
    fn new(lo: V3, hi: V3) -> Aabb {
        Aabb { lo, hi }
    }

    fn overlap(&self, o: &Aabb) -> Option<Aabb> {
        let lo = [0, 1, 2].map(|k| self.lo[k].max(o.lo[k]));
        let hi = [0, 1, 2].map(|k| self.hi[k].min(o.hi[k]));
        (0..3).all(|k| hi[k] - lo[k] > 1e-9).then_some(Aabb { lo, hi })
    }
}

/// A panel's frame: where its drawing's origin lies in the box, and which axis of the box, and
/// which way, its x, its y and its thickness run along.
#[derive(Clone, Copy, Debug)]
struct Frame {
    o: V3,
    u: (usize, f64),
    v: (usize, f64),
    w: (usize, f64),
}

impl Frame {
    /// A box's region as the panel draws it.
    fn rect(&self, c: &Aabb) -> Rect {
        let along = |(k, s): (usize, f64)| {
            let (a, b) = (s * (c.lo[k] - self.o[k]), s * (c.hi[k] - self.o[k]));
            (a.min(b), a.max(b))
        };
        let ((u0, u1), (v0, v1)) = (along(self.u), along(self.v));
        Rect::new(u0, v0, u1, v1)
    }

    /// A point of the box as the panel draws it.
    fn point(&self, p: V3) -> P {
        [self.u.1 * (p[self.u.0] - self.o[self.u.0]), self.v.1 * (p[self.v.0] - self.o[self.v.0])]
    }

    fn place(&self, shift: V3) -> Place {
        let e = |(k, s): (usize, f64)| {
            let mut d = [0.0; 3];
            d[k] = s;
            d
        };
        Place { x: e(self.u), y: e(self.v), z: e(self.w), at: [0, 1, 2].map(|k| self.o[k] + shift[k]) }
    }
}

struct Slab {
    key: &'static str,
    title: &'static str,
    b: Aabb,
    rank: u8,
    frame: Frame,
}

/// The frame of a slab of kind `key`, seen from inside the box.
fn frame(key: &str, b: &Aabb) -> Frame {
    let (lo, hi) = (b.lo, b.hi);
    match key {
        "top" => Frame { o: [lo[0], hi[1], hi[2]], u: (0, 1.0), v: (1, -1.0), w: (2, -1.0) },
        "front" => Frame { o: [hi[0], lo[1], lo[2]], u: (0, -1.0), v: (2, 1.0), w: (1, 1.0) },
        "back" => Frame { o: [lo[0], hi[1], lo[2]], u: (0, 1.0), v: (2, 1.0), w: (1, -1.0) },
        "left" => Frame { o: [lo[0], lo[1], lo[2]], u: (1, 1.0), v: (2, 1.0), w: (0, 1.0) },
        "right" => Frame { o: [hi[0], hi[1], lo[2]], u: (1, -1.0), v: (2, 1.0), w: (0, -1.0) },
        // The floor, and lids lying flat.
        _ => Frame { o: lo, u: (0, 1.0), v: (1, 1.0), w: (2, 1.0) },
    }
}

/// Why a box can't be made: the field to change, and why.
pub type Refusal = (&'static str, String);

/// A T-slot's sizes for `screws` in sheet `t`: the slot's stem width and its length past the
/// panel's edge, the nut's crossbar width and depth and how far in it starts, and the clearance
/// hole the screw passes through.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TSlot {
    pub stem: f64,
    pub stem_length: f64,
    pub bar: f64,
    pub bar_depth: f64,
    pub bar_at: f64,
    pub hole: f64,
}

/// The screw lengths sold, mm: ISO 4762's, to 40.
const SCREW_LENGTHS: [f64; 11] = [6.0, 8.0, 10.0, 12.0, 14.0, 16.0, 20.0, 25.0, 30.0, 35.0, 40.0];

/// The T-slot for `screws` through a panel `t` thick into another's edge, or why there is none:
/// the stem as wide as ISO 273's close clearance, the nut's crossbar s + 0.2 across and m + 0.3
/// deep (R3.1's nut trap), starting where 1 mm of thread is left past the nut; the hole through the
/// panel ISO 273's normal clearance.
pub fn tslot(screws: &Screws, t: f64) -> Result<TSlot, Refusal> {
    let nut = Nut::Iso4032.dims(screws.size).expect("every size has an ISO 4032 nut");
    let into = screws.length - t;
    let bar_depth = nut.height + 0.3;
    let bar_at = into - bar_depth - 1.0;
    let least = t.max(2.0);
    if bar_at < least - 1e-9 {
        let need = t + least + bar_depth + 1.0;
        let fit = SCREW_LENGTHS.iter().copied().find(|l| *l >= need - 1e-9).unwrap_or(need.ceil());
        return Err(("screw_length", format!("is too short for its nut: an {} screw must reach {:.1} mm past the {} mm sheet, so use at least {} × {}", screws.size.name(), need - t, t, screws.size.name(), fit)));
    }
    Ok(TSlot { stem: screws.size.clearance(Clearance::Fine), stem_length: into + 0.5, bar: nut.across_flats + 0.2, bar_depth, bar_at, hole: screws.size.clearance(Clearance::Medium) })
}

/// Whether the T-slots `slot` cut up into the walls from the floor of the box `spec` leave every
/// wall whole: each must stop a sheet (2 mm at least) short of what lies above it, the walls' top
/// edges, a sliding lid's slots, a living hinge's bend, or in a closed box the top's T-slots, which
/// come down into the walls at the same places along them. When they don't, the screw length to
/// change and the longest sold that fits, or the height, and the least that the shortest screw
/// holding its nut takes.
fn tslots_fit(spec: &Spec, slot: &TSlot) -> Result<(), Refusal> {
    let (t, z) = (spec.t, spec.inside[2]);
    let least = t.max(2.0);
    // The inside height that T-slots reaching `stem` into the walls take.
    let height = |stem: f64| match spec.lid {
        Lid::Closed => 2.0 * stem + least,
        Lid::Hinge => stem + HINGE_RADIUS * t + least,
        _ => stem + least,
    };
    if height(slot.stem_length) <= z + 1e-9 {
        return Ok(());
    }
    let what = match spec.lid {
        Lid::Closed => format!("the floor's and the top's would come within {least} mm of each other"),
        Lid::Hinge => format!("they would come within {least} mm of the living hinge's bend"),
        Lid::Slide => format!("they would come within {least} mm of the sliding lid's slots"),
        _ => format!("they would come within {least} mm of the walls' top edges"),
    };
    let name = spec.screws.size.name();
    let holding = |l: f64| tslot(&Screws { length: l, ..spec.screws }, t).ok().map(|s| (l, s.stem_length));
    let longest = SCREW_LENGTHS.iter().rev().filter_map(|l| holding(*l)).find(|(_, stem)| height(*stem) <= z + 1e-9);
    let shortest = SCREW_LENGTHS.iter().find_map(|l| holding(*l));
    Err(match (longest, shortest) {
        (Some((l, _)), _) => ("screw_length", format!("is too long for a box {z} mm high inside: its T-slots reach {:.1} mm into the walls, and {what}; use at most {name} × {l}", slot.stem_length)),
        (None, Some((l, stem))) => ("height", format!("is {z} mm, too low for T-slots: even for {name} × {l}, the shortest screw that holds its nut, they reach {stem:.1} mm into the walls, and {what}; make it at least {} mm", (height(stem) * 10.0 - 1e-6).ceil() / 10.0)),
        (None, None) => ("height", format!("is {z} mm, too low for T-slots: they reach {:.1} mm into the walls, and {what}", slot.stem_length)),
    })
}

/// The segments of a floor's or a top's joint `length` long in a T-slot box: tabs of the wall's
/// with a screw between each two, one screw at most `spacing` apart, every gap wide enough for its
/// nut's crossbar with a sheet each side. Each segment: start, end, and whether it is a screw's
/// (the floor's, the wall resting on it) rather than a tab (the wall's).
fn tslot_segments(length: f64, finger: f64, t: f64, slot: &TSlot, spacing: f64) -> Result<Vec<(f64, f64, bool)>, String> {
    let gap = finger.max(slot.bar + 2.0 * t.max(1.5));
    let mut n = ((length / spacing).ceil() as usize).max(1);
    loop {
        let tab = (length - n as f64 * gap) / (n + 1) as f64;
        if tab >= t - 1e-9 {
            let mut out = Vec::new();
            let mut at = 0.0;
            for k in 0..(2 * n + 1) {
                let w = if k % 2 == 0 { tab } else { gap };
                out.push((at, at + w, k % 2 == 1));
                at += w;
            }
            return Ok(out);
        }
        if n == 1 {
            return Err(format!("an edge {length:.1} mm long has no room for a screw's nut and two tabs: it needs {:.1}", gap + 2.0 * t));
        }
        n -= 1;
    }
}

/// The inner radius of a living hinge's bend, × the sheet.
pub const HINGE_RADIUS: f64 = 2.0;
/// The thickest sheet a living hinge bends in, mm (R3.4: stock of 3 mm or less).
pub const HINGE_MAX_SHEET: f64 = 3.0;

/// Works out every panel of the box `spec` asks for.
pub fn plan(spec: &Spec) -> Result<Plan, Refusal> {
    let [x, y, z] = spec.inside;
    let t = spec.t;
    if !(t > 0.0) {
        return Err(("sheet", "must be thicker than 0".into()));
    }
    for (field, v, name) in [("length", x, "length"), ("width", y, "width"), ("height", z, "height")] {
        if v < 3.0 * t {
            return Err((field, format!("is {v} mm: a box's inside {name} must be at least three sheets, {} mm", 3.0 * t)));
        }
    }
    if spec.finger < t - 1e-9 {
        return Err(("finger", format!("is {:.2} mm, narrower than the {t} mm sheet", spec.finger)));
    }
    if spec.play < 0.0 || spec.play >= spec.finger / 2.0 {
        return Err(("play", format!("must be from 0 to less than half a finger, {:.2} mm", spec.finger / 2.0)));
    }
    if spec.lid == Lid::Hinge && t > HINGE_MAX_SHEET + 1e-9 {
        return Err(("lid", format!("a living hinge bends in sheet of {HINGE_MAX_SHEET} mm or less; this sheet is {t} mm")));
    }
    let slot = if spec.style == Style::TSlot { Some(tslot(&spec.screws, t)?) } else { None };
    if let Some(s) = &slot {
        tslots_fit(spec, s)?;
    }
    let (xo, yo) = (x + 2.0 * t, y + 2.0 * t);
    // The floor's lip past the walls (T-slot), and how far it stands off the bottom (tab and slot).
    let lip = if spec.style == Style::TSlot { t.max(slot.map_or(0.0, |s| s.hole / 2.0 + 1.5 - t / 2.0)) } else { 0.0 };
    let foot = if spec.style == Style::Tab { t } else { 0.0 };
    let floor_z = (foot, foot + t);
    let inside_top = floor_z.1 + z;
    let play = spec.play;
    let strip = (2.0 * t).max(4.0);
    // The walls' height, the top's slab, and where a sliding lid runs.
    let (walls, top_z, slide_at) = match spec.lid {
        Lid::Closed => {
            let top = (inside_top, inside_top + t);
            (top.1 + foot, Some(top), None)
        }
        Lid::Slide => (inside_top + t + play + strip, None, Some(inside_top)),
        _ => (inside_top, None, None),
    };
    // The living hinge: its bend's centre, where the back wall stops being straight, and the
    // length the hinge takes flat.
    let r_i = HINGE_RADIUS * t;
    let (bend_z, bend_y) = (walls - r_i, yo - t - r_i);
    let hinge_length = std::f64::consts::FRAC_PI_2 * (r_i + t / 2.0);
    let back_top = match spec.lid {
        Lid::Slide | Lid::Closed | Lid::Open | Lid::Lift => walls,
        Lid::Hinge => bend_z + hinge_length + bend_y,
    };
    let front_top = slide_at.unwrap_or(walls);
    let mut slabs = vec![Slab { key: "floor", title: "FLOOR", b: Aabb::new([-lip, -lip, floor_z.0], [xo + lip, yo + lip, floor_z.1]), rank: 1, frame: frame("floor", &Aabb::new([-lip, -lip, floor_z.0], [xo + lip, yo + lip, floor_z.1])) }];
    let mut wall = |key: &'static str, title: &'static str, b: Aabb, rank: u8| slabs.push(Slab { key, title, b, rank, frame: frame(key, &b) });
    wall("front", "FRONT", Aabb::new([0.0, 0.0, 0.0], [xo, t, front_top]), 3);
    wall("back", "BACK", Aabb::new([0.0, yo - t, 0.0], [xo, yo, back_top]), 3);
    wall("left", "LEFT", Aabb::new([0.0, 0.0, 0.0], [t, yo, walls]), 2);
    wall("right", "RIGHT", Aabb::new([xo - t, 0.0, 0.0], [xo, yo, walls]), 2);
    if let Some((z0, z1)) = top_z {
        wall("top", "TOP", Aabb::new([-lip, -lip, z0], [xo + lip, yo + lip, z1]), 1);
    }
    let n = slabs.len();
    // What each panel loses: rectangles in its own drawing, and round holes.
    let mut cuts: Vec<Vec<Rect>> = vec![Vec::new(); n];
    let mut holes: Vec<Vec<(P, f64)>> = vec![Vec::new(); n];
    let mut screws = 0;
    let panel_rect = |s: &Slab| s.frame.rect(&s.b);
    // Loses `cell` from panel `k`: widened by a quarter of the play each way along `axis`, the
    // joint's, so that a finger, which loses a quarter to each notch beside it, is half the play
    // narrower and its notch in the other panel half the play wider: the play between them in all,
    // half of it each side. Where the cell is a closed slot, widened across too, by half the play
    // each way, round a tab that is a sheet thick.
    let lose = |cuts: &mut Vec<Vec<Rect>>, k: usize, cell: &Aabb, axis: usize| {
        let s = &slabs[k];
        let r = s.frame.rect(cell);
        let along_u = s.frame.u.0 == axis;
        let outer = panel_rect(s);
        let closed = r.x0 > outer.x0 + 1e-9 && r.x1 < outer.x1 - 1e-9 && r.y0 > outer.y0 + 1e-9 && r.y1 < outer.y1 - 1e-9;
        let (mut dx, mut dy) = if along_u { (play / 4.0, 0.0) } else { (0.0, play / 4.0) };
        if closed {
            if along_u {
                dy = play / 2.0;
            } else {
                dx = play / 2.0;
            }
        }
        cuts[k].push(r.grown(dx, dy));
    };
    for i in 0..n {
        for j in (i + 1)..n {
            let Some(mut e) = slabs[i].b.overlap(&slabs[j].b) else { continue };
            let pair = |a: &str, b: &str| (slabs[i].key == a && slabs[j].key == b) || (slabs[i].key == b && slabs[j].key == a);
            // A living hinge's back wall bends away from the sides above its bend.
            if spec.lid == Lid::Hinge && (pair("back", "left") || pair("back", "right")) {
                e.hi[2] = e.hi[2].min(bend_z);
                if e.hi[2] - e.lo[2] <= 1e-9 {
                    continue;
                }
            }
            let axis = (0..3).max_by(|a, b| (e.hi[*a] - e.lo[*a]).total_cmp(&(e.hi[*b] - e.lo[*b]))).unwrap_or(0);
            let (lower, higher) = if slabs[i].rank <= slabs[j].rank { (i, j) } else { (j, i) };
            let cell = |a: f64, b: f64| {
                let mut c = e;
                c.lo[axis] = a;
                c.hi[axis] = b;
                c
            };
            // The corners: where a third slab meets this joint, the highest ranked of the three.
            let mut corners: Vec<(f64, f64, usize)> = Vec::new();
            for k in 0..n {
                if k == i || k == j {
                    continue;
                }
                if let Some(o) = e.overlap(&slabs[k].b) {
                    let owner = [i, j, k].into_iter().max_by_key(|m| slabs[*m].rank).unwrap_or(higher);
                    corners.push((o.lo[axis], o.hi[axis], owner));
                }
            }
            corners.sort_by(|a, b| a.0.total_cmp(&b.0));
            for &(a, b, owner) in &corners {
                for k in [i, j] {
                    if k != owner {
                        lose(&mut cuts, k, &cell(a, b), axis);
                    }
                }
            }
            // The stretches between the corners: fingers, or a T-slot box's tabs and screws.
            let mut stretches = Vec::new();
            let mut at = e.lo[axis];
            for &(a, b, _) in &corners {
                if a > at + 1e-9 {
                    stretches.push((at, a));
                }
                at = at.max(b);
            }
            if e.hi[axis] > at + 1e-9 {
                stretches.push((at, e.hi[axis]));
            }
            let screwed = spec.style == Style::TSlot && (slabs[lower].key == "floor" || slabs[lower].key == "top");
            for (a, b) in stretches {
                let length = b - a;
                // A corner of the pair's starts the stretch beside it, so that the corner is held
                // by its panel along an edge, not by a point.
                let held = |end: f64, starts: bool| corners.iter().find(|c| ((if starts { c.0 } else { c.1 }) - end).abs() < 1e-9).map(|c| c.2).filter(|o| *o == i || *o == j);
                let first = held(a, false).or(held(b, true)).unwrap_or(lower);
                if let (true, Some(slot)) = (screwed, slot) {
                    let segs = tslot_segments(length, spec.finger, t, &slot, spec.screws.spacing).map_err(|why| ("screw", why))?;
                    for (s0, s1, screw) in segs {
                        let c = cell(a + s0, a + s1);
                        if screw {
                            // The wall rests on the floor here: a T-slot into its edge, a hole
                            // through the floor.
                            lose(&mut cuts, higher, &c, axis);
                            let centre = [0, 1, 2].map(|k| (c.lo[k] + c.hi[k]) / 2.0);
                            holes[lower].push((slabs[lower].frame.point(centre), slot.hole));
                            let wall = &slabs[higher];
                            let band = wall.frame.rect(&c);
                            let outer = panel_rect(wall);
                            let (uc, inward) = ((band.x0 + band.x1) / 2.0, if (band.y0 + band.y1) / 2.0 < (outer.y0 + outer.y1) / 2.0 { 1.0 } else { -1.0 });
                            let edge = if inward > 0.0 { band.y1 } else { band.y0 };
                            let span = |d0: f64, d1: f64| (edge + inward * d0, edge + inward * d1);
                            let (s0, s1) = span(-0.01, slot.stem_length);
                            cuts[higher].push(Rect::new(uc - slot.stem / 2.0, s0, uc + slot.stem / 2.0, s1));
                            let (b0, b1) = span(slot.bar_at, slot.bar_at + slot.bar_depth);
                            cuts[higher].push(Rect::new(uc - slot.bar / 2.0, b0, uc + slot.bar / 2.0, b1));
                            screws += 1;
                        } else {
                            lose(&mut cuts, lower, &c, axis);
                        }
                    }
                } else {
                    let count = segments(length, spec.finger, t);
                    let w = length / count as f64;
                    let second = if first == lower { higher } else { lower };
                    for k in 0..count {
                        let owner = if count == 1 { held(a, false).or(held(b, true)).unwrap_or(higher) } else if k % 2 == 0 { first } else { second };
                        let other = if owner == lower { higher } else { lower };
                        lose(&mut cuts, other, &cell(a + k as f64 * w, a + (k + 1) as f64 * w), axis);
                    }
                }
            }
        }
    }
    let index = |key: &str| slabs.iter().position(|s| s.key == key);
    // A sliding lid's slots in the side walls, open at the front and stopping a sheet short of the
    // back wall, so the strip over each holds on there; a living hinge's notches at the side walls'
    // top back corners, clear of its bend.
    if let Some(sz) = slide_at {
        for key in ["left", "right"] {
            let k = index(key).expect("a side wall");
            let b = slabs[k].b;
            let slot = Aabb::new([b.lo[0], -1.0, sz], [b.hi[0], yo - 2.0 * t, sz + t + play]);
            cuts[k].push(slabs[k].frame.rect(&slot));
        }
    }
    let mut lines: Vec<Vec<Piece>> = vec![Vec::new(); n];
    if spec.lid == Lid::Hinge {
        for key in ["left", "right"] {
            let k = index(key).expect("a side wall");
            let b = slabs[k].b;
            let notch = Aabb::new([b.lo[0], bend_y, bend_z], [b.hi[0], yo + 1.0, walls + 1.0]);
            cuts[k].push(slabs[k].frame.rect(&notch));
        }
        // Rows of slits across the back panel's hinge, each row's slits halfway along the last's:
        // the even rows a bridge in from each edge at least, the odd ones running out through both.
        let k = index("back").expect("the back");
        let width = panel_rect(&slabs[k]).width();
        let pitch = (0.5 * t).max(1.2);
        let rows = ((hinge_length / pitch).floor() as usize).max(2);
        let slit = (width / 3.0).clamp(8.0, 25.0);
        let bridge = t.max(2.0);
        for r in 0..rows {
            let v = bend_z + (r as f64 + 0.5) * hinge_length / rows as f64;
            let shift = if r % 2 == 0 { bridge } else { bridge - (slit + bridge) / 2.0 };
            let mut a = shift;
            while a < width - bridge {
                // An odd row's last slit carries on out through the edge, as its first does, where
                // stopping short it would leave a sliver of any width up to two bridges.
                let last = a + slit + bridge >= width - bridge;
                let end = if r % 2 == 0 { (a + slit).min(width - bridge) } else if last { width } else { a + slit };
                let (s0, s1) = (a.max(0.0), end);
                if s1 - s0 > 1.0 {
                    lines[k].push(Piece::Line(vec![[s0, v], [s1, v]]));
                }
                a += slit + bridge;
            }
        }
    }
    // The floor's mounting holes.
    let fl = index("floor").expect("a floor");
    for &(p, d) in &spec.mount {
        let at = slabs[fl].frame.point([xo / 2.0 + p[0], yo / 2.0 + p[1], floor_z.0]);
        holes[fl].push((at, d));
    }
    // The box's inside centred on the origin.
    let shift = [-xo / 2.0, -yo / 2.0, 0.0];
    let mut panels = Vec::new();
    for (k, s) in slabs.iter().enumerate() {
        let outer = panel_rect(s);
        // A living hinge's back is labelled on its wall, below the bend: clear of the hinge's slits.
        let labelled = if spec.lid == Lid::Hinge && s.key == "back" { Rect::new(outer.x0, outer.y0, outer.x1, bend_z) } else { outer };
        let loops = region(outer, &cuts[k]);
        let mut cut: Outline = loops.iter().map(|l| crate::outline::polygon(l)).collect();
        for (c, d) in &holes[k] {
            cut.push(Piece::Circle { c: *c, r: d / 2.0 });
        }
        panels.push(Panel {
            key: s.key,
            title: s.title,
            cut,
            lines: std::mem::take(&mut lines[k]),
            size: [outer.width(), outer.height()],
            place: s.frame.place(shift),
            label: label_spot(labelled, &holes[k], t),
        });
    }
    // The lids that aren't joined: a lift-off plate and the one under it, or the sliding one.
    match spec.lid {
        Lid::Lift => {
            let lid = Aabb::new([-lip, -lip, walls], [xo + lip, yo + lip, walls + t]);
            let c = 0.25 + play / 2.0;
            let under = Aabb::new([t + c, t + c, walls - t], [xo - t - c, yo - t - c, walls]);
            panels.push(flat("lid", "LID", &lid, shift, Vec::new()));
            panels.push(flat("lip", "LID LIP", &under, shift, Vec::new()));
        }
        Lid::Slide => {
            // As wide as the box, running in the slots to their ends, with a tongue between the
            // sides on to the back wall.
            let sz = slide_at.unwrap_or(walls);
            let lid = Aabb::new([0.0, 0.0, sz + play / 2.0], [xo, yo - t, sz + play / 2.0 + t]);
            let hole = if yo - t >= 30.0 && xo >= 30.0 { vec![([xo / 2.0, 12.0], 16.0)] } else { Vec::new() };
            let mut p = flat("lid", "LID", &lid, shift, hole);
            let corners = [Rect::new(-1.0, yo - 2.0 * t, t + play / 2.0, yo), Rect::new(xo - t - play / 2.0, yo - 2.0 * t, xo + 1.0, yo)];
            let mut cut: Outline = region(Rect::new(0.0, 0.0, xo, yo - t), &corners).iter().map(|l| crate::outline::polygon(l)).collect();
            cut.extend(p.cut.iter().filter(|q| matches!(q, Piece::Circle { .. })).cloned());
            p.cut = cut;
            panels.push(p);
        }
        _ => {}
    }
    let outside_height = match spec.lid {
        Lid::Lift => walls + t,
        _ => walls,
    };
    let mut notes = Vec::new();
    match spec.style {
        Style::Finger => notes.push("press the fingers together, then glue: wood glue for plywood and MDF, acrylic cement for acrylic".to_string()),
        Style::Tab => notes.push("the floor's tabs go through the walls' slots, so the box stands on its walls' feet; glue the corners".to_string()),
        Style::TSlot => notes.push(format!("drop a nut into each T-slot and screw the floor to the walls from below: {screws} × {} × {} screws and {screws} × {} nuts (ISO 4032)", spec.screws.size.name(), spec.screws.length, spec.screws.size.name())),
    }
    match spec.lid {
        Lid::Lift => notes.push("glue the lid's lip centred under the lid: it locates the lid inside the walls".into()),
        Lid::Slide => notes.push("the lid slides in from the front, over the lowered front wall, in the slots of the side walls".into()),
        Lid::Hinge => notes.push(format!("the back wall bends over its living hinge into the lid: bend it slowly, by hand, the first time; the hinge's radius is {:.1} mm", r_i)),
        _ => {}
    }
    Ok(Plan { panels, outside: [xo + 2.0 * lip, yo + 2.0 * lip, outside_height], screws, notes })
}

/// A lid lying flat over `b`, with round holes at points of its drawing.
fn flat(key: &'static str, title: &'static str, b: &Aabb, shift: V3, holes: Vec<(P, f64)>) -> Panel {
    let f = frame("floor", b);
    let r = f.rect(b);
    let mut cut: Outline = vec![r.piece()];
    for (c, d) in &holes {
        cut.push(Piece::Circle { c: *c, r: d / 2.0 });
    }
    Panel { key, title, cut, lines: Vec::new(), size: [r.width(), r.height()], place: f.place(shift), label: label_spot(r, &holes, 0.0) }
}

/// Where a panel's name fits in `outer`: in its middle, clear of its holes and a sheet and 2 mm in
/// from its edges, as tall as a fifth of its smaller side, 3 to 8 mm; or the next place up or down
/// that is clear; or, where none is, the same a size smaller, down to 3 mm. None where nothing is.
fn label_spot(outer: Rect, holes: &[(P, f64)], t: f64) -> Option<(P, f64)> {
    let mut h = (outer.width().min(outer.height()) / 5.0).clamp(3.0, 8.0);
    if outer.width().min(outer.height()) < 2.0 * (t + 2.0) + 3.0 {
        return None;
    }
    let room = Rect::new(outer.x0 + t + 2.0, outer.y0 + t + 2.0, outer.x1 - t - 2.0, outer.y1 - t - 2.0);
    let c = room.centre();
    while h >= 3.0 - 1e-9 {
        for dy in [0.0, 0.25, -0.25, 0.4, -0.4] {
            let base = [c[0], c[1] + dy * room.height() - h / 2.0];
            // Six letters wide at most: FLOOR, LID LIP.
            let w = super::font::width("LID LIP", h);
            let spot = Rect::new(base[0] - w / 2.0 - 1.0, base[1] - 1.0, base[0] + w / 2.0 + 1.0, base[1] + h + 1.0);
            let inside = spot.x0 >= room.x0 && spot.x1 <= room.x1 && spot.y0 >= room.y0 && spot.y1 <= room.y1;
            let clear = holes.iter().all(|(p, d)| !spot.grown(d / 2.0, d / 2.0).holds(*p));
            if inside && clear {
                return Some((base, h));
            }
        }
        h -= 0.5;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outline::enclosed_area;

    fn spec(style: Style, lid: Lid) -> Spec {
        Spec { inside: [80.0, 50.0, 30.0], t: 3.0, finger: 6.0, play: 0.0, style, lid, screws: Screws { size: Size::M3, length: 12.0, spacing: 60.0 }, mount: Vec::new() }
    }

    fn area(p: &Panel) -> f64 {
        enclosed_area(&p.cut, 0.0005)
    }

    #[test]
    fn a_finger_box_is_its_slabs_shared_out_with_nothing_twice_and_nothing_lost() {
        let p = plan(&spec(Style::Finger, Lid::Open)).unwrap();
        assert_eq!(p.panels.iter().map(|p| p.key).collect::<Vec<_>>(), ["floor", "front", "back", "left", "right"]);
        // The slabs' union: the floor, and the ring of walls above it.
        let (xo, yo, zw) = (86.0, 56.0, 33.0);
        let union = xo * yo * 3.0 + (xo * yo - 80.0 * 50.0) * (zw - 3.0);
        let total: f64 = p.panels.iter().map(|q| area(q) * 3.0).sum();
        assert!((total - union).abs() < 1e-6, "{total} against {union}");
        assert_eq!(p.outside, [86.0, 56.0, 33.0]);
        // Every panel is one outline, its fingers on its joined edges.
        for q in &p.panels {
            assert_eq!(crate::outline::loops(&q.cut, 0.1).len(), 1, "{}", q.key);
        }
        // The front: 86 × 33, its bottom edge 13 segments of 6.15 between the corners, the floor's
        // six notched out of it, and its sides' fingers at the corners.
        let front = &p.panels[1];
        assert_eq!(front.size, [86.0, 33.0]);
    }

    #[test]
    fn finger_boxes_share_their_slabs_whatever_the_lid_and_the_play_widens_only_the_notches() {
        for lid in [Lid::Closed, Lid::Lift, Lid::Slide, Lid::Hinge] {
            assert!(plan(&spec(Style::Finger, lid)).is_ok(), "{lid:?}");
        }
        // A closed box: the walls 36 high, the top a sixth panel; all of it six slabs' union.
        let p = plan(&spec(Style::Finger, Lid::Closed)).unwrap();
        let (xo, yo) = (86.0, 56.0);
        let union = 2.0 * xo * yo * 3.0 + (xo * yo - 4000.0) * 30.0;
        let total: f64 = p.panels.iter().map(|q| area(q) * 3.0).sum();
        assert!((total - union).abs() < 1e-6, "{total} against {union}");
        // Play takes material from every panel's notches: less in all.
        let mut s = spec(Style::Finger, Lid::Closed);
        s.play = 0.1;
        let loose: f64 = plan(&s).unwrap().panels.iter().map(|q| area(q) * 3.0).sum();
        assert!(loose < total && total - loose < 400.0, "{loose}");
    }

    /// Who holds material at `w`, a point of the assembled box: of `panels`, a bit each.
    fn holders(p: &Plan, panels: [&str; 2], t: f64, w: V3) -> u8 {
        let mut who = 0;
        for (bit, key) in panels.iter().enumerate() {
            let q = p.panels.iter().find(|q| q.key == *key).unwrap();
            let d = [0, 1, 2].map(|i| w[i] - q.place.at[i]);
            let along = |a: V3| a[0] * d[0] + a[1] * d[1] + a[2] * d[2];
            let (u, v, depth) = (along(q.place.x), along(q.place.y), along(q.place.z));
            if depth > 0.0 && depth < t && crate::outline::clearance(&q.cut, [u, v]) > 0.0 {
                who |= 1 << bit;
            }
        }
        who
    }

    /// The runs along the line from `a` to `b` of who holds material there (`holders`): each run's
    /// holders and length, every change found to a nanometre.
    fn runs(p: &Plan, panels: [&str; 2], t: f64, a: V3, b: V3) -> Vec<(u8, f64)> {
        let length = (0..3).map(|i| (b[i] - a[i]).powi(2)).sum::<f64>().sqrt();
        let at = |s: f64| holders(p, panels, t, [0, 1, 2].map(|i| a[i] + s * (b[i] - a[i])));
        let step = 0.02 / length;
        let (mut out, mut was, mut from, mut s) = (Vec::new(), at(0.0), 0.0, 0.0);
        while s < 1.0 {
            let next = (s + step).min(1.0);
            let now = at(next);
            if now != was {
                let (mut lo, mut hi) = (s, next);
                for _ in 0..60 {
                    let m = (lo + hi) / 2.0;
                    if at(m) == was {
                        lo = m;
                    } else {
                        hi = m;
                    }
                }
                out.push((was, (hi - from) * length));
                (was, from) = (now, hi);
            }
            s = next;
        }
        out.push((was, (1.0 - from) * length));
        out
    }

    /// The gaps between the material of two panels along a line: the runs neither holds, between
    /// runs one does. Panics where both hold material.
    fn gaps(runs: &[(u8, f64)]) -> Vec<f64> {
        assert!(runs.iter().all(|(who, _)| *who != 3), "two panels in one place: {runs:?}");
        let first = runs.iter().position(|(who, _)| *who != 0).unwrap();
        let last = runs.iter().rposition(|(who, _)| *who != 0).unwrap();
        runs[first..=last].iter().filter(|(who, _)| *who == 0).map(|(_, l)| *l).collect()
    }

    #[test]
    fn the_play_is_the_clearance_between_each_finger_and_its_notch_half_of_it_each_side() {
        let (play, t, xo, yo) = (0.2, 3.0, 86.0, 56.0);
        // A finger box: along the floor's joint with the front, 13 segments, every finger half the
        // play from the material either side of it, as the fit ladder's tab of 0.2 in its notch.
        let mut s = spec(Style::Finger, Lid::Open);
        s.play = play;
        let p = plan(&s).unwrap();
        let line = gaps(&runs(&p, ["floor", "front"], t, [-xo / 2.0 - 1.0, t / 2.0 - yo / 2.0, t / 2.0], [xo / 2.0 + 1.0, t / 2.0 - yo / 2.0, t / 2.0]));
        assert_eq!(line.len(), 12, "{line:?}");
        assert!(line.iter().all(|g| (g - play / 2.0).abs() < 1e-6), "{line:?}");
        // Tab and slot: the floor's tabs through the front's closed slots, half the play from the
        // slot all round, along the joint and across it.
        let mut s = spec(Style::Tab, Lid::Open);
        s.play = play;
        let p = plan(&s).unwrap();
        let along = runs(&p, ["floor", "front"], t, [-xo / 2.0 - 1.0, t / 2.0 - yo / 2.0, 1.5 * t], [xo / 2.0 + 1.0, t / 2.0 - yo / 2.0, 1.5 * t]);
        let line = gaps(&along);
        assert_eq!(line.len(), 12, "{line:?}");
        assert!(line.iter().all(|g| (g - play / 2.0).abs() < 1e-6), "{line:?}");
        // The middle of the floor's first tab, and up through its slot.
        let mut x = -xo / 2.0 - 1.0;
        let tab = along.iter().find_map(|(who, l)| {
            x += l;
            (*who == 1).then_some(x - l / 2.0)
        });
        let across = gaps(&runs(&p, ["floor", "front"], t, [tab.unwrap(), t / 2.0 - yo / 2.0, -1.0], [tab.unwrap(), t / 2.0 - yo / 2.0, 3.0 * t + 1.0]));
        assert_eq!(across.len(), 2, "{across:?}");
        assert!(across.iter().all(|g| (g - play / 2.0).abs() < 1e-6), "{across:?}");
    }

    #[test]
    fn a_tab_and_slot_box_has_its_floor_through_closed_slots_in_its_walls() {
        let p = plan(&spec(Style::Tab, Lid::Open)).unwrap();
        // Each wall: its outline and the slots the floor's tabs go through.
        for q in &p.panels[1..] {
            let loops = crate::outline::loops(&q.cut, 0.1);
            assert!(loops.len() > 1, "{}: {} loops", q.key, loops.len());
        }
        assert_eq!(p.outside[2], 36.0, "the floor stands a sheet off the bottom");
    }

    #[test]
    fn a_t_slot_box_screws_its_floor_to_its_walls() {
        let p = plan(&spec(Style::TSlot, Lid::Open)).unwrap();
        // Two screws along each long edge, one along each short: 6, each with its hole in the floor.
        assert_eq!(p.screws, 6);
        let floor = &p.panels[0];
        assert_eq!(floor.cut.iter().filter(|q| matches!(q, Piece::Circle { .. })).count(), 6);
        assert_eq!(floor.size, [92.0, 62.0], "a lip of a sheet round the walls");
        // An M3 × 8 is too short for a 3 mm sheet and a nut.
        let mut s = spec(Style::TSlot, Lid::Open);
        s.screws.length = 8.0;
        let (field, why) = plan(&s).unwrap_err();
        assert_eq!(field, "screw_length", "{why}");
        assert!(why.contains("M3 × 10"), "{why}");
        // The slot's sizes: R3.1's nut trap, M3: 5.7 × 2.7.
        let ts = tslot(&s.screws.clone(), 3.0);
        assert!(ts.is_err());
        let ok = tslot(&Screws { size: Size::M3, length: 12.0, spacing: 60.0 }, 3.0).unwrap();
        assert!((ok.bar - 5.7).abs() < 1e-9 && (ok.bar_depth - 2.7).abs() < 1e-9 && (ok.stem - 3.2).abs() < 1e-9 && (ok.hole - 3.4).abs() < 1e-9, "{ok:?}");
    }

    /// How many pieces a panel's cut makes: its outlines, a circle being a hole.
    fn outlines(p: &Panel) -> usize {
        let polygons: Vec<Piece> = p.cut.iter().filter(|c| matches!(c, Piece::Line(_))).cloned().collect();
        crate::outline::loops(&polygons, 0.1).iter().filter(|l| crate::outline::area(l) > 0.0).count()
    }

    /// The number after `before` in `text`: `M3 × 16` gives 16.
    fn number_after(text: &str, before: &str) -> f64 {
        let rest = &text[text.find(before).unwrap_or_else(|| panic!("no `{before}` in {text}")) + before.len()..];
        rest.split(|c: char| !(c.is_ascii_digit() || c == '.')).next().unwrap().trim_end_matches('.').parse().unwrap()
    }

    #[test]
    fn a_t_slot_box_keeps_its_walls_whole_or_names_the_screw_or_the_height_that_does() {
        // Closed, 15 high inside: M3 × 12's T-slots, 9.5 into the walls from the floor and from the
        // top, would cut every wall through; M3 × 10, the shortest that holds its nut, wants 18.
        let mut s = spec(Style::TSlot, Lid::Closed);
        s.inside[2] = 15.0;
        let (field, why) = plan(&s).unwrap_err();
        assert_eq!(field, "height", "{why}");
        assert_eq!(number_after(&why, "at least "), 18.0, "{why}");
        // The default height with M3 × 20: M3 × 16 is the longest that leaves a sheet between them.
        let mut s = spec(Style::TSlot, Lid::Closed);
        s.screws.length = 20.0;
        let (field, why) = plan(&s).unwrap_err();
        assert_eq!(field, "screw_length", "{why}");
        assert_eq!(number_after(&why, "M3 × "), 16.0, "{why}");
        // Every lid, low boxes and tall, every screw: each wall whole, or refused naming a screw or
        // a height that is.
        for lid in [Lid::Open, Lid::Closed, Lid::Lift, Lid::Slide, Lid::Hinge] {
            for t in [2.0, 3.0] {
                for z in [9.0f64, 12.0, 15.0, 18.0, 21.0, 25.0, 30.0, 40.0] {
                    for length in [10.0, 12.0, 16.0, 20.0, 25.0, 30.0] {
                        let mut s = spec(Style::TSlot, lid);
                        (s.t, s.finger, s.screws.length) = (t, 2.0 * t, length);
                        s.inside[2] = z.max(3.0 * t);
                        let p = match plan(&s) {
                            Ok(p) => p,
                            Err(("screw_length", why)) if why.contains("at most") => {
                                s.screws.length = number_after(&why, "M3 × ");
                                plan(&s).unwrap_or_else(|e| panic!("{lid:?} {t} {z}: {why}, and then {e:?}"))
                            }
                            Err(("height", why)) => {
                                (s.screws.length, s.inside[2]) = (number_after(&why, "M3 × "), number_after(&why, "at least "));
                                plan(&s).unwrap_or_else(|e| panic!("{lid:?} {t} {z}: {why}, and then {e:?}"))
                            }
                            Err(("screw_length", why)) if why.contains("at least") => continue,
                            Err(e) => panic!("{lid:?} {t} {z} {length}: {e:?}"),
                        };
                        for q in &p.panels {
                            assert_eq!(outlines(q), 1, "{lid:?} {t} mm, {} high, M3 × {}: the {} is in pieces", s.inside[2], s.screws.length, q.key);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn lids_add_their_panels_and_a_living_hinge_wants_thin_sheet() {
        let lift = plan(&spec(Style::Finger, Lid::Lift)).unwrap();
        assert_eq!(lift.panels.iter().filter(|p| p.key == "lid" || p.key == "lip").count(), 2);
        let slide = plan(&spec(Style::Finger, Lid::Slide)).unwrap();
        let lid = slide.panels.iter().find(|p| p.key == "lid").unwrap();
        assert_eq!(lid.size, [86.0, 53.0]);
        // The sides' slots open at the front: still one outline each.
        for q in slide.panels.iter().filter(|p| p.key == "left" || p.key == "right") {
            assert_eq!(crate::outline::loops(&q.cut, 0.1).len(), 1, "{}", q.key);
        }
        let hinge = plan(&spec(Style::Finger, Lid::Hinge)).unwrap();
        let back = hinge.panels.iter().find(|p| p.key == "back").unwrap();
        assert!(back.lines.len() >= 8, "{}", back.lines.len());
        assert!(back.size[1] > 33.0 + 40.0, "the lid carries on from the back: {:?}", back.size);
        let mut thick = spec(Style::Finger, Lid::Hinge);
        thick.t = 4.0;
        assert_eq!(plan(&thick).unwrap_err().0, "lid");
    }

    #[test]
    fn a_living_hinges_back_is_labelled_on_its_wall_clear_of_the_slits() {
        for (t, z) in [(3.0, 9.0), (3.0, 15.0), (3.0, 30.0), (3.0, 60.0), (2.0, 100.0), (1.5, 40.0)] {
            let mut s = spec(Style::Finger, Lid::Hinge);
            (s.t, s.finger, s.inside[2]) = (t, 2.0 * t, z);
            let p = plan(&s).unwrap();
            let back = p.panels.iter().find(|q| q.key == "back").unwrap();
            let slits = back.lines.iter().flat_map(|l| l.sample(0.1)).map(|q| q[1]).fold(f64::MAX, f64::min);
            // The label's box, a millimetre round its capitals, below the bend and its first row.
            match back.label {
                Some((at, h)) => assert!(at[1] + h + 1.0 < slits - t, "{t} mm, {z} high: the label from {} to {} meets the slits from {slits}", at[1], at[1] + h),
                None => assert!(z < 20.0, "{t} mm, {z} high: no label"),
            }
        }
    }

    #[test]
    fn a_living_hinges_slits_leave_no_sliver_at_the_edges() {
        // Every width a back can be: each row's slits a bridge apart; an even row's a bridge in from
        // each edge at least, an odd row's out through both (a box 40.2 long in 3 mm left 0.2).
        let mut widths: Vec<f64> = (0..560).map(|i| 9.0 + 0.2 * f64::from(i)).collect();
        widths.push(40.2);
        for t in [1.5, 2.0, 3.0] {
            for &x in &widths {
                let mut s = spec(Style::Finger, Lid::Hinge);
                (s.t, s.finger, s.inside[0]) = (t, 2.0 * t, x.max(3.0 * t));
                let p = plan(&s).unwrap();
                let back = p.panels.iter().find(|q| q.key == "back").unwrap();
                let (width, bridge) = (back.size[0], t.max(2.0));
                let mut rows: Vec<(f64, Vec<(f64, f64)>)> = Vec::new();
                for l in &back.lines {
                    let Piece::Line(pts) = l else { panic!("{l:?}") };
                    let (a, b) = (pts[0][0].min(pts[1][0]), pts[0][0].max(pts[1][0]));
                    match rows.iter_mut().find(|(v, _)| (*v - pts[0][1]).abs() < 1e-9) {
                        Some((_, slits)) => slits.push((a, b)),
                        None => rows.push((pts[0][1], vec![(a, b)])),
                    }
                }
                rows.sort_by(|a, b| a.0.total_cmp(&b.0));
                for (r, (_, slits)) in rows.iter_mut().enumerate() {
                    slits.sort_by(|a, b| a.0.total_cmp(&b.0));
                    let at = format!("{t} mm, {width} wide, row {r}: {slits:?}");
                    assert!(slits.windows(2).all(|w| w[1].0 - w[0].1 >= bridge - 1e-9), "{at}");
                    let (left, right) = (slits[0].0, width - slits[slits.len() - 1].1);
                    if r % 2 == 1 {
                        assert!(left.abs() < 1e-9 && right.abs() < 1e-9, "{at}");
                    } else {
                        assert!(left >= bridge - 1e-9 && right >= bridge - 1e-9, "{at}");
                    }
                }
            }
        }
    }

    #[test]
    fn every_panel_of_every_box_is_one_piece() {
        // Each style with each lid, tight and with play, thin sheet and thick: no corner held by a
        // point, no strip cut off.
        for style in [Style::Finger, Style::Tab, Style::TSlot] {
            for lid in [Lid::Open, Lid::Closed, Lid::Lift, Lid::Slide, Lid::Hinge] {
                for (t, play) in [(3.0, 0.0), (3.0, 0.1), (2.0, 0.05), (6.0, 0.2)] {
                    let mut s = spec(style, lid);
                    (s.t, s.play, s.finger) = (t, play, 2.0 * t);
                    s.screws.length = 20.0;
                    s.inside = [120.0, 70.0, 45.0];
                    let p = match plan(&s) {
                        Ok(p) => p,
                        Err((field, why)) => {
                            assert!(lid == Lid::Hinge && t > 3.0 && field == "lid", "{style:?} {lid:?} {t} {play}: {field}: {why}");
                            continue;
                        }
                    };
                    for q in &p.panels {
                        let outlines = crate::outline::loops(&q.cut, 0.1).iter().filter(|l| crate::outline::area(l) > 0.0).count();
                        // A circle is a loop too: count the polygons' outlines only.
                        let polygons: usize = q.cut.iter().filter(|c| matches!(c, Piece::Line(_))).count();
                        assert!(polygons >= 1, "{style:?} {lid:?} {t} {play}: {}", q.key);
                        let outer = crate::outline::loops(&q.cut.iter().filter(|c| matches!(c, Piece::Line(_))).cloned().collect::<Vec<_>>(), 0.1).iter().filter(|l| crate::outline::area(l) > 0.0).count();
                        assert_eq!(outer, 1, "{style:?} {lid:?} {t} {play}: {} has {outer} outlines ({outlines} loops)", q.key);
                    }
                }
            }
        }
    }

    #[test]
    fn a_box_too_small_for_its_sheet_is_refused() {
        let mut s = spec(Style::Finger, Lid::Open);
        s.inside[2] = 8.0;
        assert_eq!(plan(&s).unwrap_err().0, "height");
        let mut s = spec(Style::Finger, Lid::Open);
        s.finger = 2.0;
        assert_eq!(plan(&s).unwrap_err().0, "finger");
        let mut s = spec(Style::Finger, Lid::Open);
        s.play = 3.0;
        assert_eq!(plan(&s).unwrap_err().0, "play");
    }

    #[test]
    fn mounting_holes_go_through_the_floor_where_asked() {
        let mut s = spec(Style::Finger, Lid::Open);
        s.mount = vec![([-10.0, 0.0], 3.4), ([10.0, 0.0], 3.4)];
        let p = plan(&s).unwrap();
        let circles: Vec<P> = p.panels[0].cut.iter().filter_map(|q| if let Piece::Circle { c, .. } = q { Some(*c) } else { None }).collect();
        assert_eq!(circles, [[33.0, 28.0], [53.0, 28.0]]);
    }

    #[test]
    fn panels_go_where_the_box_puts_them() {
        let p = plan(&spec(Style::Finger, Lid::Open)).unwrap();
        // The front, seen from inside: its drawing's origin at the box's right front bottom, its x
        // running along -X and its thickness along +Y.
        let front = &p.panels[1];
        assert_eq!(front.place.point([0.0, 0.0, 0.0]), [43.0, -28.0, 0.0]);
        assert_eq!(front.place.point([86.0, 33.0, 3.0]), [-43.0, -25.0, 33.0]);
        let floor = &p.panels[0];
        assert_eq!(floor.place.point([0.0, 0.0, 0.0]), [-43.0, -28.0, 0.0]);
        // Every placement is a turn: its axes square, right-handed.
        for q in &p.panels {
            let (a, b, c) = (q.place.x, q.place.y, q.place.z);
            let cross = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
            assert_eq!(cross, c, "{}", q.key);
        }
    }
}
