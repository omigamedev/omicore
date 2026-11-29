//! What a fastener hole cuts, kind by kind and in each print orientation, so that it prints
//! without support (docs/vehicle-parts-plan.md, R3.1 and section 5). Sizes come from omicore's
//! hardware tables with the printer's hole compensation; the support-free shapes from its kit.
//!
//! Pure geometry. Every cut is in the frame of the picked face ([`crate::geom::Frame`]): outlines
//! in its x and y, depths along the hole's axis into the part, from the face. SolidCraft's own
//! `solid.hole` makes what it can (clearance holes, counterbores with their bridge layers,
//! countersinks, tapped holes); the rest are turned profiles and prisms cut from sketches.

use crate::geom::Facing;
use omicore::hardware::{self, Clearance, Head, Insert, Material, Nut, NutEntry, Size};
use omicore::kit::{self, Tip, Void};
use omicore::outline::{polygon, Move, Outline, Piece, P};
use omicore::settings::Printer;
use serde_json::{json, Value};
use std::f64::consts::{FRAC_1_SQRT_2, PI};

/// A refusal: the input to change, and why.
pub type Refusal = (&'static str, String);

/// A thread printed in the part, M6 and up (the fastener notes, section 5): its nominal diameter,
/// coarse pitch and the tap drill ISO 2306 gives, which `solid.hole` tabulates too.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thread {
    pub name: &'static str,
    pub d: f64,
    pub pitch: f64,
    pub drill: f64,
}

pub const THREADS: [Thread; 4] = [
    Thread { name: "M6", d: 6.0, pitch: 1.0, drill: 5.0 },
    Thread { name: "M8", d: 8.0, pitch: 1.25, drill: 6.8 },
    Thread { name: "M10", d: 10.0, pitch: 1.5, drill: 8.5 },
    Thread { name: "M12", d: 12.0, pitch: 1.75, drill: 10.2 },
];

/// The screw a pilot hole is for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pilot {
    /// A thread-forming screw for plastics (EJOT PT, DELTA PT) of this nominal diameter.
    Pt(f64),
    /// A metric machine screw of the hole's size, driven straight in, cutting this share of its
    /// thread's depth.
    Machine { engagement: f64 },
}

/// What the hole is for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// A plain hole the screw passes through (ISO 273).
    Clearance,
    /// A recess a cap or pan head sits in.
    Counterbore(Head),
    /// A 90° cone a countersunk head sits in.
    Countersink(Head),
    /// A pocket a heat-set insert is melted into.
    Insert(Insert),
    /// A pocket that holds a nut, pressed in from the face or slid in from the side.
    Nut(Nut, NutEntry),
    /// A hole a screw cuts its own thread in.
    Pilot(Pilot),
    /// A thread printed in the part.
    Tapped(Thread),
    /// A long hole for a screw to slide in: its length between the end centres, and the way it
    /// runs in the face's frame.
    Slot { length: f64, along: P },
}

/// What carries a round hole on over a pocket that opens downwards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bridges {
    /// The hanging-hole layers: bridges that close the pocket to a slot, a square, then polygons.
    Layers,
    /// One solid layer, to drill through after printing.
    Sacrificial,
    /// Nothing: the hole hangs over the pocket and needs support.
    None,
}

/// The hole asked for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spec {
    pub kind: Kind,
    /// The screw's size; an insert's thread is its own.
    pub size: Size,
    pub fit: Clearance,
    /// How deep the hole goes (mm); 0: through, or as deep as an insert or a pilot needs.
    pub depth: f64,
    /// The 45° bevel at the hole's mouth (mm).
    pub bevel: f64,
    /// The 45° chamfer where a hole meets the bed, against elephant's foot (mm).
    pub bed_chamfer: f64,
    pub bridges: Bridges,
    /// How far a counterbored head sits below the face (mm).
    pub sink: f64,
    /// How far below the face a nut slid in from the side sits (mm).
    pub nut_depth: f64,
}

/// Which way a side slot runs, in the face's frame, and how far from the hole's axis the part
/// ends that way, at the nut.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlotWay {
    pub dir: P,
    pub out: f64,
}

/// Where the hole goes, as the plan needs it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub facing: Facing,
    /// The face is level, within [`crate::geom::LEVEL`].
    pub level: bool,
    /// How far the hole's axis leans from vertical (degrees).
    pub tilt: f64,
    /// The face's height above the bed at the hole (mm).
    pub height: f64,
    /// How much part the hole's axis passes through before it comes out (mm).
    pub thickness: f64,
    /// Where it comes out is the bed.
    pub exit_on_bed: bool,
    /// For a nut slid in from the side: the slot's way out.
    pub slot: Option<SlotWay>,
    /// SolidCraft's `solid.hole` can drill here. From a plugin, SolidCraft 0.51.2's `solid.hole`
    /// checks its position against a body as its component defines it but keeps it moved from the
    /// world into that frame, so in a component placed away from the design's origin it refuses the
    /// point picked or drills beside the body. There the holes are turned from sketches instead,
    /// which land where they should.
    pub drill: bool,
}

impl Site {
    /// The face lies on the bed.
    pub fn on_bed(&self) -> bool {
        self.facing == Facing::Down && self.level && self.height.abs() < 0.01
    }
}

/// A hole made by SolidCraft's `solid.hole` at the face's origin, square to the face.
#[derive(Clone, Debug, PartialEq)]
pub struct Drill {
    pub diameter: f64,
    /// Blind depth from the face; none: through the part.
    pub depth: Option<f64>,
    pub recess: Recess,
    /// The included angle of the cone that ends a blind hole.
    pub tip: Option<f64>,
    /// A thread modelled in the hole's wall.
    pub thread: Option<&'static str>,
}

/// What `solid.hole` makes at a hole's mouth.
#[derive(Clone, Debug, PartialEq)]
pub enum Recess {
    Plain,
    /// With `bridge`, two bridge layers that thick above its floor: a slot, then a square.
    Counterbore { diameter: f64, depth: f64, bridge: Option<f64> },
    Countersink { diameter: f64, angle: f64 },
}

/// One cut of a hole.
#[derive(Clone, Debug, PartialEq)]
pub enum Cut {
    Hole(Drill),
    /// A profile in (radius, depth), radius 0 or more, turned about the hole's axis.
    Turn(Vec<P>),
    /// An outline in the face's frame, cut from depth `from` to `to` (none: through the part).
    Prism { outline: Outline, from: f64, to: Option<f64> },
}

/// What a hole cuts, each cut with a short label for its feature's name, and what the reply says.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub cuts: Vec<(String, Cut)>,
    /// The sizes as drawn, for the reply.
    pub sizes: Value,
    pub notes: Vec<String>,
    pub warnings: Vec<String>,
}

impl Plan {
    fn cut(&mut self, label: &str, cut: Cut) {
        self.cuts.push((label.to_owned(), cut));
    }
}

/// A micrometre is close enough.
fn r6(x: f64) -> f64 {
    (x * 1e6).round() / 1e6 + 0.0
}

/// A teardrop's tip: truncated for holes of 5 mm and more, pointed for smaller ones (R3.1).
fn tip_for(diameter: f64) -> Tip {
    if diameter >= 5.0 - 1e-9 {
        Tip::Truncated
    } else {
        Tip::Pointed
    }
}

/// A round hole of radius `r` whose axis lies flat: a teardrop, its top half a layer higher so
/// the slicer's steps stay out of the circle.
fn tear(r: f64, lh: f64) -> Outline {
    kit::teardrop(r, tip_for(2.0 * r), lh / 2.0)
}

/// A 45° chamfer `w` wide round a hole of radius `r` at its mouth, as a turned profile.
fn mouth_ring(r: f64, w: f64) -> Vec<P> {
    vec![[r, 0.0], [r + w, 0.0], [r, w]]
}

/// A 45° chamfer `w` wide round a hole of radius `r` where it comes out, `t` deep.
fn exit_ring(r: f64, w: f64, t: f64) -> Vec<P> {
    vec![[r, t - w], [r + w, t], [r, t]]
}

/// A round hole of radius `r` from depth `a` to `b`, closed past `b` by a 90° cone when `cone`.
fn turned(r: f64, a: f64, b: f64, cone: bool) -> Vec<P> {
    vec![[0.0, a], [r, a], [r, b], [0.0, if cone { b + kit::end_cone_height(r) } else { b }]]
}

/// A hexagon `af` across flats about the origin, its flats parallel to x.
fn hex(af: f64) -> Vec<P> {
    let (c, h) = (kit::hex_bridge(af), af / 2.0);
    vec![[c, 0.0], [c / 2.0, h], [-c / 2.0, h], [-c, 0.0], [-c / 2.0, -h], [c / 2.0, -h]]
}

fn square(af: f64) -> Vec<P> {
    let h = af / 2.0;
    vec![[h, -h], [h, h], [-h, h], [-h, -h]]
}

/// A square `af` across flats turned 45°: a square nut's pocket lying down prints with 45° sides.
fn diamond(af: f64) -> Vec<P> {
    let c = af * FRAC_1_SQRT_2;
    vec![[c, 0.0], [0.0, c], [-c, 0.0], [0.0, -c]]
}

/// Points turned from +x to the direction `along`.
fn turn_to(points: &[P], along: P) -> Vec<P> {
    let m = Move::turn(along[1].atan2(along[0]));
    points.iter().map(|&p| m.point(p)).collect()
}

/// Mirrored in the x axis: between a face that looks down and the print frame.
fn mirror(points: &[P]) -> Vec<P> {
    points.iter().map(|p| [p[0], -p[1]]).collect()
}

/// A stadium: a slot of radius `r` whose end centres are `length` apart along `along`.
pub fn stadium(r: f64, length: f64, along: P) -> Outline {
    let h = length / 2.0;
    let m = Move::turn(along[1].atan2(along[0]));
    vec![
        Piece::Arc { c: [-h, 0.0], a: [-h, r], b: [-h, -r] },
        Piece::Line(vec![[-h, -r], [h, -r]]),
        Piece::Arc { c: [h, 0.0], a: [h, -r], b: [h, r] },
        Piece::Line(vec![[h, r], [-h, r]]),
    ]
    .iter()
    .map(|p| p.moved(m))
    .collect()
}

/// A slot of radius `r` running straight up a wall, its end centres `length` apart about the
/// origin: round at the bottom, its sides straight, a teardrop's top (`tip`, raised `extra`) at the
/// top, so it prints without support: the upright counterpart of the kit's tearslot.
pub fn upright_slot(r: f64, length: f64, tip: Tip, extra: f64) -> Outline {
    let h = length / 2.0;
    let s = r * FRAC_1_SQRT_2;
    let e = extra.max(0.0);
    let top = h + kit::teardrop_top(r, tip, e);
    let mut roof = vec![[s, h + s]];
    if e > 0.0 {
        roof.push([s, h + s + e]);
    }
    match tip {
        Tip::Pointed => roof.push([0.0, top]),
        Tip::Truncated => {
            let w = kit::teardrop_flat(r) / 2.0;
            roof.extend([[w, top], [-w, top]]);
        }
    }
    if e > 0.0 {
        roof.push([-s, h + s + e]);
    }
    roof.push([-s, h + s]);
    vec![
        Piece::Arc { c: [0.0, -h], a: [-r, -h], b: [r, -h] },
        Piece::Line(vec![[r, -h], [r, h]]),
        Piece::Arc { c: [0.0, h], a: [r, h], b: [s, h + s] },
        Piece::Line(roof),
        Piece::Arc { c: [0.0, h], a: [-s, h + s], b: [-r, h] },
        Piece::Line(vec![[-r, h], [-r, -h]]),
    ]
}

/// The void of a nut slid in from the side, in the face's frame: the nut's pocket, `af` across
/// flats, and the slot it slides in by, running `way.dir` to a millimetre past the part's side.
/// The nut's flats lie along the slot. On an upright axis any way will do. On a wall the slot runs
/// up (the pocket's bottom a V), level, or down, when the pocket gets a 45° roof over its flats
/// instead of the hexagon's 60° corner.
pub fn slot_void(af: f64, square_nut: bool, way: SlotWay, wall: bool) -> Vec<P> {
    let (h, end) = (af / 2.0, way.out + 1.0);
    let c = kit::hex_bridge(af);
    if wall && way.dir[1] < -0.5 {
        let top = if square_nut { h } else { c / 2.0 };
        let mut v = vec![[-h, -end], [h, -end], [h, top]];
        if !square_nut {
            v.push([0.0, top + h]);
        }
        v.push([-h, top]);
        return v;
    }
    let along = if square_nut { vec![[end, -h], [end, h], [-h, h], [-h, -h]] } else { vec![[end, -h], [end, h], [-c / 2.0, h], [-c, 0.0], [-c / 2.0, -h]] };
    turn_to(&along, way.dir)
}

/// The layers that carry a round hole of radius `r` on over a void (in the face's frame) whose top
/// is `top` above the bed: the kit's hanging hole, as prisms. The face is `height` above the bed and
/// looks up (the void and the layers below it) or down (above it); `mirrored` when the face's frame
/// is the print frame mirrored, as on a level face that looks down.
fn hanging(void: &Void, r: f64, top: f64, height: f64, up_face: bool, mirrored: bool, lh: f64) -> Vec<(String, Cut)> {
    let void = match void {
        Void::Polygon(v) if mirrored => Void::Polygon(mirror(v)),
        other => other.clone(),
    };
    kit::hanging_hole([0.0, 0.0], r, &void, top, lh)
        .into_iter()
        .enumerate()
        .filter(|(_, layer)| !layer.outline.is_empty())
        .map(|(k, layer)| {
            let outline = if mirrored { layer.outline.iter().map(Piece::mirrored).collect() } else { layer.outline };
            let (z0, z1) = layer.z;
            let (from, to) = if up_face { (height - z1, height - z0) } else { (z0 - height, z1 - height) };
            (format!("bridge {}", k + 1), Cut::Prism { outline, from: r6(from), to: Some(r6(to)) })
        })
        .collect()
}

/// The depth a blind hole was asked for, when it stops inside the part; none: through.
fn blind(spec: &Spec, site: &Site) -> Option<f64> {
    (spec.depth > 0.0 && spec.depth < site.thickness - 1e-6).then_some(spec.depth)
}

/// Whether a blind hole of radius `r`, `depth` deep from a face that looks down, leaves a layer of
/// part over the tip of the 90° cone that ends it: a tip on the far side, or within a layer of it,
/// opens there.
fn cone_fits(depth: f64, r: f64, site: &Site, p: &Printer) -> bool {
    depth + kit::end_cone_height(r) <= site.thickness - p.layer + 1e-9
}

/// The deepest a blind hole of radius `r` from a face that looks down may go, its cone and a layer
/// over it in the part (mm, to the hundredth below).
fn deepest_coned(r: f64, site: &Site, p: &Printer) -> f64 {
    ((site.thickness - p.layer - kit::end_cone_height(r)) * 100.0 + 1e-6).floor() / 100.0
}

/// The refusal of a blind depth asked for from a face that looks down whose cone would come out on
/// the far side.
fn refuse_coned(r: f64, site: &Site, p: &Printer) -> Refusal {
    let most = deepest_coned(r, site, p);
    let room = if most > 0.0 { format!("at most {most} mm, or 0 to go through") } else { "0, to go through".to_string() };
    ("depth", format!("leaves less than a layer of part over the 90° cone that ends the hole from below, {} mm long: the part is {:.2} mm thick here; make it {room}", r6(kit::end_cone_height(r)), site.thickness))
}

/// Where a through hole's turned profile ends: a millimetre past the far side.
fn far(site: &Site) -> f64 {
    r6(site.thickness + 1.0)
}

/// The bevel at the mouth of a hole in a face that looks down: the larger of the entry bevel and
/// the bed chamfer when the face is on the bed.
fn mouth(spec: &Spec, site: &Site) -> f64 {
    if site.on_bed() {
        spec.bevel.max(spec.bed_chamfer)
    } else {
        spec.bevel
    }
}

/// The 45° chamfer where a through hole of radius `r` comes out on the bed.
fn exit_chamfer(plan: &mut Plan, spec: &Spec, site: &Site, r: f64, through: bool) {
    if through && site.exit_on_bed && spec.bed_chamfer > 0.0 && site.facing == Facing::Up {
        plan.cut("exit chamfer", Cut::Turn(exit_ring(r, spec.bed_chamfer, r6(site.thickness))));
    }
}

/// A 45° bevel round a hole lying in a wall, a cone the overhang limit allows from 45°.
fn wall_bevel(plan: &mut Plan, p: &Printer, r: f64, w: f64) {
    if w <= 0.0 {
        return;
    }
    if p.overhang < 45.0 - 1e-9 {
        plan.notes.push(format!("no entry bevel: its top would overhang 45°, past the profile's {:.0}° limit", p.overhang));
        return;
    }
    plan.cut("bevel", Cut::Turn(mouth_ring(r, w)));
}

fn refuse_leaning(site: &Site) -> Refusal {
    ("faces", format!("this face leans {:.1}° and looks down when printed, so the hole's top would hang over air: pick a level face, one that looks up, or a wall", site.tilt))
}

/// What the hole `spec` cuts at `site`, printed on the printer `p`. Refuses what would not print
/// or not fit: the input to change, and why.
pub fn plan(spec: &Spec, site: &Site, p: &Printer) -> Result<Plan, Refusal> {
    let mut plan = Plan::default();
    if spec.depth > 0.0 && spec.depth >= site.thickness - 1e-6 && !matches!(spec.kind, Kind::Insert(_)) {
        plan.notes.push(format!("the part is {:.2} mm thick here, so the hole goes through", site.thickness));
    }
    match spec.kind {
        Kind::Tapped(_) if !site.drill => {
            return Err(("faces", "SolidCraft 0.51.2 can't cut a printed thread from a plugin in a body whose component is placed away from the design's origin: open the component's own design, or use an insert or a nut".into()));
        }
        Kind::Clearance => clearance(&mut plan, spec, site, p)?,
        Kind::Counterbore(head) => counterbore(&mut plan, spec, site, p, head)?,
        Kind::Countersink(head) => countersink(&mut plan, spec, site, p, head)?,
        Kind::Insert(insert) => insert_pocket(&mut plan, spec, site, p, insert)?,
        Kind::Nut(nut, NutEntry::Face) => nut_face(&mut plan, spec, site, p, nut)?,
        Kind::Nut(nut, NutEntry::Slot) => nut_slot(&mut plan, spec, site, p, nut)?,
        Kind::Pilot(pilot) => pilot_hole(&mut plan, spec, site, p, pilot)?,
        Kind::Tapped(thread) => tapped(&mut plan, spec, site, p, thread)?,
        Kind::Slot { length, along } => slot(&mut plan, spec, site, p, length, along)?,
    }
    if !site.drill {
        turn_drilled(&mut plan, site, p);
    }
    Ok(plan)
}

/// A drilled hole as a profile to turn about its axis, (radius, depth): its recess at the mouth,
/// the hole down to `end`, and the cone that ends it.
fn drilled_profile(d: &Drill, end: f64) -> Vec<P> {
    let r = d.diameter / 2.0;
    let mut pts = vec![[0.0, 0.0]];
    match d.recess {
        Recess::Plain => pts.push([r, 0.0]),
        Recess::Countersink { diameter, angle } => {
            let cr = diameter / 2.0;
            pts.extend([[cr, 0.0], [r, r6((cr - r) / (angle / 2.0).to_radians().tan())]]);
        }
        Recess::Counterbore { diameter, depth, .. } => pts.extend([[diameter / 2.0, 0.0], [diameter / 2.0, depth], [r, depth]]),
    }
    pts.push([r, end]);
    let tip = d.tip.map_or(0.0, |a| r / (a / 2.0).to_radians().tan());
    pts.push([0.0, r6(end + tip)]);
    pts
}

/// Where `solid.hole` can't drill ([`Site::drill`]): each drilled hole turned from its profile
/// instead, and a counterbore's two bridge layers made the kit's four.
fn turn_drilled(plan: &mut Plan, site: &Site, p: &Printer) {
    let mut cuts = Vec::new();
    for (label, cut) in std::mem::take(&mut plan.cuts) {
        let Cut::Hole(d) = cut else {
            cuts.push((label, cut));
            continue;
        };
        cuts.push((label, Cut::Turn(drilled_profile(&d, d.depth.unwrap_or_else(|| far(site))))));
        if let Recess::Counterbore { diameter, depth, bridge: Some(_) } = d.recess {
            let void = Void::Circle { c: [0.0, 0.0], r: diameter / 2.0 };
            cuts.extend(hanging(&void, d.diameter / 2.0, site.height + depth, site.height, false, true, p.layer));
        }
    }
    plan.cuts = cuts;
    plan.notes.push("the holes are turned from sketches: from a plugin, SolidCraft 0.51.2's solid.hole can't drill a body whose component is placed away from the design's origin".into());
}

/// The screw's clearance hole as drawn: ISO 273 and the hole compensation.
pub fn clearance_diameter(spec: &Spec, p: &Printer) -> f64 {
    r6(hardware::compensated(spec.size.clearance(spec.fit), p.hole_comp))
}

fn depth_json(depth: Option<f64>) -> Value {
    depth.map_or(json!("through"), |d| json!(r6(d)))
}

fn clearance(plan: &mut Plan, spec: &Spec, site: &Site, p: &Printer) -> Result<(), Refusal> {
    let d = clearance_diameter(spec, p);
    let depth = blind(spec, site);
    plan.sizes = json!({"diameter_mm": d, "depth_mm": depth_json(depth)});
    round_hole(plan, spec, site, p, d, depth)
}

/// A round hole of diameter `d`: drilled upright, a teardrop in a wall; with its bevels.
fn round_hole(plan: &mut Plan, spec: &Spec, site: &Site, p: &Printer, d: f64, depth: Option<f64>) -> Result<(), Refusal> {
    let r = d / 2.0;
    match site.facing {
        Facing::Up => {
            let recess = if spec.bevel > 0.0 { Recess::Countersink { diameter: r6(d + 2.0 * spec.bevel), angle: 90.0 } } else { Recess::Plain };
            plan.cut("hole", Cut::Hole(Drill { diameter: d, depth, recess, tip: None, thread: None }));
            exit_chamfer(plan, spec, site, r, depth.is_none());
        }
        Facing::Down => {
            if depth.is_some() && !site.level {
                return Err(refuse_leaning(site));
            }
            if depth.is_some_and(|t| !cone_fits(t, r, site, p)) {
                return Err(refuse_coned(r, site, p));
            }
            let m = mouth(spec, site);
            let recess = if m > 0.0 { Recess::Countersink { diameter: r6(d + 2.0 * m), angle: 90.0 } } else { Recess::Plain };
            plan.cut("hole", Cut::Hole(Drill { diameter: d, depth, recess, tip: depth.map(|_| 90.0), thread: None }));
            if depth.is_some() {
                plan.notes.push("the blind end looks down, so it ends in a 90° cone, not a flat roof".into());
            }
        }
        Facing::Side => {
            plan.cut("hole", Cut::Prism { outline: tear(r, p.layer), from: 0.0, to: depth });
            wall_bevel(plan, p, r, spec.bevel);
            plan.notes.push(format!("the hole lies in a wall, so it is a {} teardrop: its top rises at 45°", if tip_for(d) == Tip::Truncated { "truncated" } else { "pointed" }));
        }
    }
    Ok(())
}

fn counterbore(plan: &mut Plan, spec: &Spec, site: &Site, p: &Printer, head: Head) -> Result<(), Refusal> {
    let cb = hardware::counterbore(spec.size, head).ok_or(("head", "a countersunk head takes a countersink".to_string()))?;
    let (d, lh) = (clearance_diameter(spec, p), p.layer);
    let (r, cb_d) = (d / 2.0, r6(hardware::compensated(cb.diameter, p.hole_comp)));
    let cb_depth = r6(cb.depth - hardware::HEAD_SINK + spec.sink);
    let depth = blind(spec, site);
    if cb_depth >= site.thickness - lh {
        return Err(("faces", format!("the part is {:.2} mm thick here, and the head's counterbore alone is {cb_depth} mm deep: pick a thicker spot or a button head", site.thickness)));
    }
    if depth.is_some_and(|t| t <= cb_depth + lh) {
        return Err(("depth", format!("must be more than the counterbore's {cb_depth} mm, or 0 to go through")));
    }
    let cb_r = cb_d / 2.0;
    let mut sizes = json!({"diameter_mm": d, "counterbore_mm": {"diameter": cb_d, "depth": cb_depth}, "depth_mm": depth_json(depth)});
    match site.facing {
        Facing::Up => {
            plan.cut("hole", Cut::Hole(Drill { diameter: d, depth, recess: Recess::Counterbore { diameter: cb_d, depth: cb_depth, bridge: None }, tip: None, thread: None }));
            if spec.bevel > 0.0 {
                plan.cut("bevel", Cut::Turn(mouth_ring(cb_r, spec.bevel)));
            }
            exit_chamfer(plan, spec, site, r, depth.is_none());
        }
        Facing::Down => {
            if !site.level {
                return Err(refuse_leaning(site));
            }
            if depth.is_some_and(|t| !cone_fits(t, r, site, p)) {
                return Err(refuse_coned(r, site, p));
            }
            // The counterbore's top is a ceiling: on the layer grid, then bridged.
            let top = p.snap_up(site.height + cb_depth);
            let cbd = r6(top - site.height);
            sizes["counterbore_mm"]["depth"] = json!(cbd);
            let tip = depth.map(|_| 90.0);
            match spec.bridges {
                Bridges::Layers => {
                    plan.cut("hole", Cut::Hole(Drill { diameter: d, depth, recess: Recess::Counterbore { diameter: cb_d, depth: cbd, bridge: Some(lh) }, tip, thread: None }));
                    plan.notes.push(format!("the counterbore opens downwards: two bridge layers {lh} mm thick over it, a slot then a square, carry the screw hole"));
                }
                Bridges::Sacrificial => {
                    let end = depth.unwrap_or_else(|| far(site));
                    plan.cut("hole", Cut::Hole(Drill { diameter: cb_d, depth: Some(cbd), recess: Recess::Plain, tip: None, thread: None }));
                    plan.cut("shank", Cut::Turn(turned(r, r6(cbd + lh), end, depth.is_some())));
                    plan.notes.push(format!("one solid layer {lh} mm thick closes the counterbore: drill it through after printing"));
                }
                Bridges::None => {
                    plan.cut("hole", Cut::Hole(Drill { diameter: d, depth, recess: Recess::Counterbore { diameter: cb_d, depth: cbd, bridge: None }, tip, thread: None }));
                    plan.warnings.push("the screw hole hangs over the counterbore with no bridge layers: it needs support".into());
                }
            }
            let m = mouth(spec, site);
            if m > 0.0 {
                plan.cut("bevel", Cut::Turn(mouth_ring(cb_r, m)));
            }
        }
        Facing::Side => {
            plan.cut("counterbore", Cut::Prism { outline: tear(cb_r, lh), from: 0.0, to: Some(cb_depth) });
            plan.cut("hole", Cut::Prism { outline: tear(r, lh), from: 0.0, to: depth });
            wall_bevel(plan, p, cb_r, spec.bevel);
            plan.notes.push("the hole lies in a wall: the counterbore and the screw hole are teardrops".into());
        }
    }
    plan.sizes = sizes;
    Ok(())
}

fn countersink(plan: &mut Plan, spec: &Spec, site: &Site, p: &Printer, head: Head) -> Result<(), Refusal> {
    let cs = hardware::countersink(spec.size, head).ok_or(("csk", "a cap head takes a counterbore".to_string()))?;
    let d = clearance_diameter(spec, p);
    let (r, cs_d) = (d / 2.0, r6(hardware::compensated(cs, p.hole_comp)));
    let cs_r = cs_d / 2.0;
    let depth = blind(spec, site);
    // One that opens downwards is cut as wide as prints, and the narrower it is, the deeper its cone.
    let falls_back = site.facing == Facing::Down && !kit::countersink_prints(hardware::COUNTERSINK_ANGLE, p.overhang);
    let angle = if falls_back { kit::countersink_fallback(p.overhang) } else { hardware::COUNTERSINK_ANGLE };
    let cone = r6((cs_r - r) / (angle / 2.0).to_radians().tan());
    if cone >= site.thickness {
        return Err(("faces", format!("the part is {:.2} mm thick here, less than the countersink's {:.2} mm", site.thickness, cone)));
    }
    if depth.is_some_and(|t| t <= cone + p.layer) {
        return Err(("depth", format!("must be more than the countersink's {cone} mm, or 0 to go through")));
    }
    match site.facing {
        Facing::Up => {
            plan.cut("hole", Cut::Hole(Drill { diameter: d, depth, recess: Recess::Countersink { diameter: cs_d, angle }, tip: None, thread: None }));
            exit_chamfer(plan, spec, site, r, depth.is_none());
        }
        Facing::Down => {
            if !site.level {
                return Err(refuse_leaning(site));
            }
            if depth.is_some_and(|t| !cone_fits(t, r, site, p)) {
                return Err(refuse_coned(r, site, p));
            }
            if falls_back {
                plan.warnings.push(format!("a 90° countersink opening downwards overhangs 45°, past the profile's {:.1}° limit: it is cut at {angle:.1}°, {cone} mm deep, so the head bears on its rim", p.overhang));
            }
            plan.cut("hole", Cut::Hole(Drill { diameter: d, depth, recess: Recess::Countersink { diameter: cs_d, angle }, tip: depth.map(|_| 90.0), thread: None }));
            plan.notes.push(format!("the countersink opens downwards: its flanks overhang {:.1}°", angle / 2.0));
        }
        Facing::Side => {
            plan.cut("hole", Cut::Prism { outline: tear(r, p.layer), from: 0.0, to: depth });
            plan.cut("countersink", Cut::Turn(vec![[0.0, 0.0], [cs_r, 0.0], [r, cone], [0.0, cone]]));
            if p.overhang < 45.0 - 1e-9 {
                plan.warnings.push(format!("the countersink's top overhangs 45°, past the profile's {:.1}° limit", p.overhang));
            }
        }
    }
    plan.sizes = json!({"diameter_mm": d, "countersink_mm": cs_d, "angle_deg": angle, "depth_mm": depth_json(depth)});
    Ok(())
}

/// Whether the printer's material is TPU, which holds no insert.
fn flexible(p: &Printer) -> bool {
    p.material.to_ascii_uppercase().contains("TPU")
}

fn insert_pocket(plan: &mut Plan, spec: &Spec, site: &Site, p: &Printer, insert: Insert) -> Result<(), Refusal> {
    if flexible(p) {
        return Err(("type", format!("the printer profile's material is {}, which holds no insert: use a nut trap and a through bolt", p.material)));
    }
    let d = r6(insert.cad_hole(p.hole_comp));
    let r = d / 2.0;
    let depth = if spec.depth > 0.0 {
        if spec.depth < insert.length {
            return Err(("depth", format!("must be at least the insert's length, {} mm, or 0 for {} mm", insert.length, insert.blind_depth(0.0))));
        }
        spec.depth
    } else {
        r6(insert.blind_depth(0.0))
    };
    if depth > site.thickness + 1e-6 {
        return Err(("faces", format!("the part is {:.2} mm thick here, and the {} insert needs {depth} mm: pick a thicker spot, a short insert or a nut trap", site.thickness, insert.name)));
    }
    match site.facing {
        Facing::Up => plan.cut("pocket", Cut::Hole(Drill { diameter: d, depth: Some(depth), recess: Recess::Plain, tip: None, thread: None })),
        Facing::Down => {
            if !site.level {
                return Err(refuse_leaning(site));
            }
            if !cone_fits(depth, r, site, p) {
                let cone = r6(kit::end_cone_height(r));
                return Err(("faces", format!("the part is {:.2} mm thick here, and the {} insert's pocket from below needs {depth} mm, the {cone} mm cone that ends it and a layer over that: pick a thicker spot, a short insert or a nut trap", site.thickness, insert.name)));
            }
            plan.cut("pocket", Cut::Hole(Drill { diameter: d, depth: Some(depth), recess: Recess::Plain, tip: Some(90.0), thread: None }));
            if site.on_bed() && spec.bed_chamfer > 0.0 {
                plan.cut("bed chamfer", Cut::Turn(mouth_ring(r, spec.bed_chamfer)));
            }
            plan.notes.push("the pocket opens downwards: a 90° cone ends it, and a chamfer keeps elephant's foot out of its mouth".into());
        }
        Facing::Side => {
            plan.cut("pocket", Cut::Prism { outline: kit::teardrop(r, tip_for(d), p.layer / 2.0), from: 0.0, to: Some(depth) });
            plan.notes.push("the insert lies in a wall: its pocket is a teardrop, and it grips less at the top; upright, opening upwards, is best".into());
        }
    }
    plan.notes.push(format!("leave {:.1} mm of part round the insert ({:.1} mm across)", insert.wall, insert.boss()));
    plan.sizes = json!({"insert": insert.name, "pocket_mm": {"diameter": d, "depth": depth}, "boss_mm": r6(insert.boss())});
    Ok(())
}

fn nut_face(plan: &mut Plan, spec: &Spec, site: &Site, p: &Printer, nut: Nut) -> Result<(), Refusal> {
    let pocket = hardware::nut_pocket(spec.size, nut, NutEntry::Face, p.layer).ok_or(("nut", format!("{} nuts start at M5", nut.name())))?;
    let (d, lh) = (clearance_diameter(spec, p), p.layer);
    let r = d / 2.0;
    let af = r6(hardware::compensated(pocket.across_flats, p.hole_comp));
    let pd = pocket.depth;
    let depth = blind(spec, site);
    if pd >= site.thickness - lh {
        return Err(("faces", format!("the part is {:.2} mm thick here, and the nut's pocket is {pd} mm deep", site.thickness)));
    }
    if depth.is_some_and(|t| t <= pd + lh) {
        return Err(("depth", format!("must be more than the nut's pocket, {pd} mm, or 0 to go through")));
    }
    let shape = if nut.is_square() { square(af) } else { hex(af) };
    let mut pocket_depth = pd;
    match site.facing {
        Facing::Up => {
            plan.cut("hole", Cut::Hole(Drill { diameter: d, depth, recess: Recess::Plain, tip: None, thread: None }));
            plan.cut("pocket", Cut::Prism { outline: vec![polygon(&shape)], from: 0.0, to: Some(pd) });
            exit_chamfer(plan, spec, site, r, depth.is_none());
        }
        Facing::Down => {
            if !site.level {
                return Err(refuse_leaning(site));
            }
            if depth.is_some_and(|t| !cone_fits(t, r, site, p)) {
                return Err(refuse_coned(r, site, p));
            }
            let top = p.snap_up(site.height + pd);
            pocket_depth = r6(top - site.height);
            plan.cut("pocket", Cut::Prism { outline: vec![polygon(&shape)], from: 0.0, to: Some(pocket_depth) });
            carried(plan, spec, site, p, (r, d, depth), &Void::Polygon(shape.clone()), top, (0.0, pocket_depth), false);
            if site.on_bed() && spec.bed_chamfer > 0.0 {
                let grown = if nut.is_square() { square(af + 2.0 * spec.bed_chamfer) } else { hex(af + 2.0 * spec.bed_chamfer) };
                plan.cut("bed relief", Cut::Prism { outline: vec![polygon(&grown)], from: 0.0, to: Some(p.snap_up(spec.bed_chamfer).max(lh)) });
            }
        }
        Facing::Side => {
            plan.cut("hole", Cut::Prism { outline: tear(r, lh), from: 0.0, to: depth });
            let lying = if nut.is_square() { diamond(af) } else { hex(af) };
            plan.cut("pocket", Cut::Prism { outline: vec![polygon(&lying)], from: 0.0, to: Some(pd) });
            if nut.is_square() {
                plan.notes.push("the square nut's pocket lies in a wall turned 45°, so its sides rise at 45°: turn the nut to fit".into());
            } else {
                let bridge = kit::hex_bridge(af);
                plan.notes.push(format!("the nut's pocket lies in a wall with a flat on top, a bridge {bridge:.2} mm long"));
                if bridge > p.bridge {
                    plan.warnings.push(format!("the pocket's top is a bridge {bridge:.2} mm long, over the profile's {} mm: print it with full cooling", p.bridge));
                }
            }
        }
    }
    plan.sizes = json!({"diameter_mm": d, "nut": nut.name(), "pocket_mm": {"across_flats": af, "across_corners": r6(if nut.is_square() { af * 2f64.sqrt() } else { hardware::hex_corners(af) }), "depth": pocket_depth}, "depth_mm": depth_json(depth)});
    Ok(())
}

/// The screw hole (radius `r`, diameter `d`, blind `depth` or through) on over a void that its top
/// in print, `top` above the bed, leaves hanging, as `spec.bridges` asks: drilled through bridge
/// layers, through one solid layer, or hanging. `span` is how deep the void lies from the face: its
/// near side and its far side. `up_face` when the face looks up and the void lies below it, so the
/// layers lie between the void and the face; else the face looks down and they lie past the void.
#[allow(clippy::too_many_arguments)]
fn carried(plan: &mut Plan, spec: &Spec, site: &Site, p: &Printer, (r, d, depth): (f64, f64, Option<f64>), void: &Void, top: f64, (near, far_side): (f64, f64), up_face: bool) {
    let lh = p.layer;
    // A void that opens on the face it is drilled from leaves the hole no mouth to bevel: drilled
    // after the void, SolidCraft would put the bevel where the hole meets the part, at the void's
    // ceiling, into the bridge layers.
    let opens_on_face = !up_face && near <= 1e-9;
    let m = if up_face { spec.bevel } else if opens_on_face { 0.0 } else { mouth(spec, site) };
    let recess = if m > 0.0 { Recess::Countersink { diameter: r6(d + 2.0 * m), angle: 90.0 } } else { Recess::Plain };
    let tip = (!up_face).then_some(()).and(depth).map(|_| 90.0);
    match spec.bridges {
        Bridges::Layers => {
            plan.cut("hole", Cut::Hole(Drill { diameter: d, depth, recess, tip, thread: None }));
            plan.cuts.extend(hanging(void, r, top, site.height, up_face, !up_face, lh));
            plan.notes.push(format!("the screw hole goes on over the pocket through four layers {lh} mm thick: bridges that close it to a slot, a square, an octagon and a 16-gon"));
        }
        Bridges::Sacrificial => {
            // The solid layer lies over the void in print: between it and a face that looks up,
            // past it from a face that looks down.
            let end = depth.unwrap_or_else(|| far(site));
            let (to_void, from_void) = if up_face { (r6(near - lh), far_side) } else { (near, r6(far_side + lh)) };
            if to_void > 0.0 {
                plan.cut("hole", Cut::Turn(turned(r, 0.0, to_void, false)));
                if m > 0.0 {
                    plan.cut("bevel", Cut::Turn(mouth_ring(r, m)));
                }
            }
            plan.cut("shank", Cut::Turn(turned(r, from_void, end, tip.is_some())));
            plan.notes.push(format!("one solid layer {lh} mm thick closes the pocket: drill it through after printing"));
        }
        Bridges::None => {
            plan.cut("hole", Cut::Hole(Drill { diameter: d, depth, recess, tip, thread: None }));
            plan.warnings.push("the screw hole hangs over the pocket with no bridge layers: it needs support".into());
        }
    }
}

fn nut_slot(plan: &mut Plan, spec: &Spec, site: &Site, p: &Printer, nut: Nut) -> Result<(), Refusal> {
    let pocket = hardware::nut_pocket(spec.size, nut, NutEntry::Slot, p.layer).ok_or(("nut", format!("{} nuts start at M5", nut.name())))?;
    let way = site.slot.ok_or(("slot_to", "no side of the part is near enough for the slot: pick another way".to_string()))?;
    let (d, lh) = (clearance_diameter(spec, p), p.layer);
    let r = d / 2.0;
    let af = r6(hardware::compensated(pocket.across_flats, p.hole_comp));
    let pd = pocket.depth;
    let depth = blind(spec, site);
    let void = slot_void(af, nut.is_square(), way, site.facing == Facing::Side);
    let hole = (r, d, depth);
    let from = match site.facing {
        Facing::Up => {
            if !site.level {
                return Err(("faces", "a nut slid in from the side needs a level face, or a wall".into()));
            }
            // The slot's ceiling, its top in print, on the layer grid; the four bridge layers over
            // it must fit under the face.
            let ceiling = p.snap_up(site.height - spec.nut_depth);
            if ceiling + 4.0 * lh > site.height + 1e-9 {
                return Err(("nut_depth", format!("must leave room for the four {lh} mm bridge layers over the slot: at least {} mm", r6(4.0 * lh))));
            }
            let from = r6(site.height - ceiling);
            if from + pd >= site.thickness {
                return Err(("nut_depth", format!("puts the nut past the far side: the part is {:.2} mm thick here", site.thickness)));
            }
            if depth.is_some_and(|t| t <= from + pd) {
                return Err(("depth", format!("must reach past the nut, {} mm, or 0 to go through", r6(from + pd))));
            }
            plan.cut("slot", Cut::Prism { outline: vec![polygon(&void)], from, to: Some(r6(from + pd)) });
            carried(plan, spec, site, p, hole, &Void::Polygon(void.clone()), ceiling, (from, r6(from + pd)), true);
            exit_chamfer(plan, spec, site, r, depth.is_none());
            from
        }
        Facing::Down => {
            if !site.level {
                return Err(refuse_leaning(site));
            }
            let ceiling = p.snap_up(site.height + spec.nut_depth + pd);
            let (from, above) = (r6(ceiling - pd - site.height), r6(ceiling - site.height));
            if above + 4.0 * lh > site.thickness - 1e-9 {
                return Err(("nut_depth", format!("leaves no room for the bridge layers over the slot: the part is {:.2} mm thick here", site.thickness)));
            }
            if depth.is_some_and(|t| t <= above + 4.0 * lh) {
                return Err(("depth", format!("must reach past the bridge layers over the nut, {} mm, or 0 to go through", r6(above + 4.0 * lh))));
            }
            if depth.is_some_and(|t| !cone_fits(t, r, site, p)) {
                return Err(refuse_coned(r, site, p));
            }
            plan.cut("slot", Cut::Prism { outline: vec![polygon(&void)], from, to: Some(above) });
            carried(plan, spec, site, p, hole, &Void::Polygon(void.clone()), ceiling, (from, above), false);
            from
        }
        Facing::Side => {
            let from = spec.nut_depth;
            if from + pd >= site.thickness {
                return Err(("nut_depth", format!("puts the nut past the far side: the part is {:.2} mm thick here", site.thickness)));
            }
            plan.cut("hole", Cut::Prism { outline: tear(r, lh), from: 0.0, to: depth });
            plan.cut("slot", Cut::Prism { outline: vec![polygon(&void)], from, to: Some(r6(from + pd)) });
            from
        }
    };
    if site.facing != Facing::Side && af > p.bridge {
        plan.warnings.push(format!("the slot's ceiling is a bridge {af} mm wide, over the profile's longest bridge, {} mm: it prints with full cooling", p.bridge));
    }
    plan.notes.push(format!("the nut slides in from the side, {:.2} mm below the face, through a slot {af} mm wide", from));
    plan.sizes = json!({"diameter_mm": d, "nut": nut.name(), "slot_mm": {"width": af, "height": pd, "from": from, "length": r6(way.out + 1.0)}, "depth_mm": depth_json(depth)});
    Ok(())
}

fn pilot_hole(plan: &mut Plan, spec: &Spec, site: &Site, p: &Printer, pilot: Pilot) -> Result<(), Refusal> {
    let lh = p.layer;
    // The pilot, the relief at its mouth (radius, depth) and how deep the screw goes.
    let (pilot_d, relief, auto_depth, screw) = match pilot {
        Pilot::Pt(d) => {
            let material = p.material_kind().ok_or(("screw", format!("EJOT's pilot table has no row for {}: set the printer profile's material to PLA, PETG, ABS, ASA or nylon, or use a nut or an insert", p.material)))?;
            let h = hardware::pt_hole(d, material, p.hole_comp).ok_or(("screw", "no such screw".to_string()))?;
            let relief = (r6(hardware::compensated(h.entry_relief, p.hole_comp)) / 2.0, p.snap_up(0.3 * d).max(lh));
            (r6(h.pilot), Some(relief), r6(h.engagement + h.extra_depth), json!({"screw": format!("PT {d}"), "factor": material_factor(material)}))
        }
        Pilot::Machine { engagement } => {
            let d = spec.size.diameter();
            let hole = hardware::machine_screw_cad_hole(spec.size, engagement, p.hole_comp).ok_or(("engage", format!("must be from {} to {}", hardware::ENGAGEMENT_RANGE.0, hardware::ENGAGEMENT_RANGE.1)))?;
            plan.warnings.push(format!("an {} machine screw driven straight into a print holds about 1 N·m at M3 in PLA: a joint taken apart often wants a nut or an insert", spec.size.name()));
            (r6(hole), None, r6(2.0 * d + (0.5 * d).max(1.0)), json!({"screw": spec.size.name(), "engagement": engagement}))
        }
    };
    let r = pilot_d / 2.0;
    let asked = if spec.depth > 0.0 { spec.depth } else { auto_depth };
    let mut depth = (asked < site.thickness - 1e-6).then_some(asked);
    if site.facing == Facing::Down && depth.is_some_and(|t| !cone_fits(t, r, site, p)) {
        // The cone that ends a pilot from below would come out on the far side: a depth asked for
        // is refused; the screw's own depth goes through instead.
        if spec.depth > 0.0 {
            return Err(refuse_coned(r, site, p));
        }
        depth = None;
        plan.notes.push(format!("the part is {:.2} mm thick here: the cone that would end the pilot from below would come out on the far side, so the pilot goes through", site.thickness));
    }
    match site.facing {
        Facing::Up => {
            let recess = match relief {
                Some((rr, rd)) => Recess::Counterbore { diameter: r6(2.0 * rr), depth: rd, bridge: None },
                None if spec.bevel > 0.0 => Recess::Countersink { diameter: r6(pilot_d + 2.0 * spec.bevel), angle: 90.0 },
                None => Recess::Plain,
            };
            plan.cut("hole", Cut::Hole(Drill { diameter: pilot_d, depth, recess, tip: None, thread: None }));
            exit_chamfer(plan, spec, site, r, depth.is_none());
        }
        Facing::Down => {
            if depth.is_some() && !site.level {
                return Err(refuse_leaning(site));
            }
            // From below the relief is a 45° cone, not a step: no ledge hangs over the bed.
            let bed = if site.on_bed() { spec.bed_chamfer } else { 0.0 };
            let open = relief.map_or(r + spec.bevel, |(rr, _)| rr).max(r + bed);
            let end = depth.unwrap_or_else(|| far(site));
            let mut profile = vec![[0.0, 0.0], [r6(open), 0.0], [r, r6(open - r)], [r, end]];
            profile.push([0.0, if depth.is_some() { r6(end + r) } else { end }]);
            plan.cut("hole", Cut::Turn(profile));
        }
        Facing::Side => {
            plan.cut("hole", Cut::Prism { outline: kit::teardrop(r, Tip::Pointed, lh / 2.0), from: 0.0, to: depth });
            match relief {
                Some((rr, rd)) => plan.cut("relief", Cut::Prism { outline: kit::teardrop(rr, Tip::Pointed, lh / 2.0), from: 0.0, to: Some(rd) }),
                None => wall_bevel(plan, p, r, spec.bevel),
            }
        }
    }
    let mut sizes = json!({"pilot_mm": pilot_d, "depth_mm": depth_json(depth)});
    if let Some((rr, rd)) = relief {
        sizes["relief_mm"] = json!({"diameter": r6(2.0 * rr), "depth": rd});
    }
    if let Value::Object(s) = screw {
        sizes.as_object_mut().unwrap().extend(s);
    }
    plan.sizes = sizes;
    Ok(())
}

/// A material's pilot factor, as EJOT's table gives it (the hardware tables).
fn material_factor(m: Material) -> f64 {
    m.pilot_factor()
}

fn tapped(plan: &mut Plan, spec: &Spec, site: &Site, p: &Printer, t: Thread) -> Result<(), Refusal> {
    if site.facing == Facing::Side {
        return Err(("faces", format!("a printed thread must stand upright: its axis here lies {:.0}° from vertical. Pick a face that looks up or down when printed, or use an insert or a nut", site.tilt)));
    }
    let depth = blind(spec, site);
    if depth.is_some() && site.facing == Facing::Down && !site.level {
        return Err(refuse_leaning(site));
    }
    // The drill as drawn: the tap drill and the hole compensation, but no more than 5 % over the
    // tap drill, the most `solid.hole` takes.
    let most = t.drill * 1.05;
    let drill = r6(hardware::compensated(t.drill, p.hole_comp).min(most));
    if site.facing == Facing::Down && depth.is_some_and(|d| !cone_fits(d, drill / 2.0, site, p)) {
        return Err(refuse_coned(drill / 2.0, site, p));
    }
    if hardware::compensated(t.drill, p.hole_comp) > most + 1e-9 {
        plan.notes.push(format!("the thread's core is drawn {drill} mm: the hole compensation would take it past 5 % over the {} mm tap drill", t.drill));
    }
    // A 45° start chamfer, out to the thread's diameter and a pitch more.
    let mut start = r6(t.d + t.pitch.max(2.0 * spec.bevel));
    if site.on_bed() {
        start = start.max(r6(drill + 2.0 * spec.bed_chamfer));
    }
    let tip = (site.facing == Facing::Down).then_some(()).and(depth).map(|_| 90.0);
    plan.cut("hole", Cut::Hole(Drill { diameter: drill, depth, recess: Recess::Countersink { diameter: start, angle: 90.0 }, tip, thread: Some(t.name) }));
    exit_chamfer(plan, spec, site, drill / 2.0, depth.is_none());
    plan.notes.push(format!("{}'s 60° flanks overhang 60° from vertical; they print because they are small. Print it at 0.12–0.16 mm layers with 3–4 walls; for a pair printed both sides, a buttress or 90° thread prints better", t.name));
    plan.sizes = json!({"thread": t.name, "pitch_mm": t.pitch, "core_mm": drill, "start_chamfer_mm": start, "depth_mm": depth_json(depth)});
    Ok(())
}

fn slot(plan: &mut Plan, spec: &Spec, site: &Site, p: &Printer, length: f64, along: P) -> Result<(), Refusal> {
    let d = clearance_diameter(spec, p);
    let r = d / 2.0;
    let depth = blind(spec, site);
    let outline = match site.facing {
        Facing::Up | Facing::Down => {
            if site.facing == Facing::Down && depth.is_some() {
                if !site.level {
                    return Err(refuse_leaning(site));
                }
                if d > p.bridge {
                    return Err(("depth", format!("a blind slot from below has a flat top {d} mm wide, over the profile's {} mm bridge: make it go through (0)", p.bridge)));
                }
                plan.notes.push(format!("the slot's blind top looks down: a bridge {d} mm wide"));
            }
            stadium(r, length, along)
        }
        Facing::Side => {
            let tip = tip_for(d);
            if along[1].abs() < 1e-6 {
                kit::tearslot(r, length, tip, p.layer / 2.0)
            } else if along[0].abs() < 1e-6 {
                upright_slot(r, length, tip, p.layer / 2.0)
            } else {
                return Err(("slot_axis", "a slot in a wall runs level or straight up: pick the axis that does".into()));
            }
        }
    };
    plan.cut("slot", Cut::Prism { outline, from: 0.0, to: depth });
    plan.sizes = json!({"width_mm": d, "length_mm": length, "depth_mm": depth_json(depth)});
    Ok(())
}

/// The angle of the direction `along`, degrees, for the reply.
pub fn angle_of(along: P) -> f64 {
    r6(along[1].atan2(along[0]) * 180.0 / PI)
}

#[cfg(test)]
mod tests {
    use super::*;
    use omicore::outline::{enclosed_area, loops};

    fn printer() -> Printer {
        Printer::default()
    }

    fn spec(kind: Kind) -> Spec {
        Spec { kind, size: Size::M3, fit: Clearance::Medium, depth: 0.0, bevel: 0.4, bed_chamfer: 0.3, bridges: Bridges::Layers, sink: 0.5, nut_depth: 2.0 }
    }

    fn site(facing: Facing, height: f64, thickness: f64) -> Site {
        Site { facing, level: facing != Facing::Side, tilt: if facing == Facing::Side { 90.0 } else { 0.0 }, height, thickness, exit_on_bed: false, slot: None, drill: true }
    }

    fn drill(plan: &Plan) -> &Drill {
        plan.cuts.iter().find_map(|(_, c)| if let Cut::Hole(d) = c { Some(d) } else { None }).expect("a drilled hole")
    }

    fn labels(plan: &Plan) -> Vec<&str> {
        plan.cuts.iter().map(|(l, _)| l.as_str()).collect()
    }

    #[test]
    fn a_clearance_hole_is_iso_273_with_the_hole_compensation_and_a_bevel() {
        // M3 normal: 3.4 + 0.2. From the top, through, a 0.4 bevel as a countersink.
        let p = plan(&spec(Kind::Clearance), &site(Facing::Up, 12.0, 12.0), &printer()).unwrap();
        assert_eq!(drill(&p), &Drill { diameter: 3.6, depth: None, recess: Recess::Countersink { diameter: 4.4, angle: 90.0 }, tip: None, thread: None });
        // Coming out on the bed, its far edge is chamfered against elephant's foot.
        let mut on_bed = site(Facing::Up, 12.0, 12.0);
        on_bed.exit_on_bed = true;
        let p = plan(&spec(Kind::Clearance), &on_bed, &printer()).unwrap();
        assert_eq!(p.cuts[1], ("exit chamfer".to_string(), Cut::Turn(vec![[1.8, 11.7], [2.1, 12.0], [1.8, 12.0]])));
        // Loose M5 and close M2.
        let mut s = spec(Kind::Clearance);
        (s.size, s.fit) = (Size::M5, Clearance::Coarse);
        assert_eq!(clearance_diameter(&s, &printer()), 6.0);
        (s.size, s.fit) = (Size::M2, Clearance::Fine);
        assert_eq!(clearance_diameter(&s, &printer()), 2.4);
    }

    #[test]
    fn a_blind_hole_from_below_ends_in_a_cone_and_its_mouth_on_the_bed_is_chamfered() {
        let mut s = spec(Kind::Clearance);
        (s.depth, s.bevel) = (6.0, 0.2);
        let p = plan(&s, &site(Facing::Down, 0.0, 12.0), &printer()).unwrap();
        // The bed chamfer (0.3) beats the entry bevel (0.2) on the bed.
        assert_eq!(drill(&p), &Drill { diameter: 3.6, depth: Some(6.0), recess: Recess::Countersink { diameter: 4.2, angle: 90.0 }, tip: Some(90.0), thread: None });
        // A blind depth past the far side goes through.
        s.depth = 20.0;
        let p = plan(&s, &site(Facing::Down, 0.0, 12.0), &printer()).unwrap();
        assert_eq!((drill(&p).depth, drill(&p).tip), (None, None));
        assert!(p.notes[0].contains("goes through"));
        // From a leaning face that looks down, a blind hole is refused; a through one is drilled.
        let mut leaning = site(Facing::Down, 5.0, 12.0);
        (leaning.level, leaning.tilt) = (false, 20.0);
        s.depth = 6.0;
        assert_eq!(plan(&s, &leaning, &printer()).unwrap_err().0, "faces");
        s.depth = 0.0;
        assert!(plan(&s, &leaning, &printer()).is_ok());
    }

    #[test]
    fn a_blind_end_from_below_keeps_its_cone_and_a_layer_inside_the_part() {
        // An M3 × 5.7 insert from the bed face: its pocket is 6.7 deep and its 90° cone 2.1 more,
        // so it needs 8.8 mm and a layer over the tip. A 7 mm plate is refused, a 9 mm one takes it.
        let insert = spec(Kind::Insert(hardware::INSERTS[2]));
        assert_eq!(plan(&insert, &site(Facing::Down, 0.0, 7.0), &printer()).unwrap_err().0, "faces");
        assert!(plan(&insert, &site(Facing::Down, 0.0, 9.0), &printer()).is_ok());
        // From the top the pocket ends flat: the 7 mm plate takes it.
        assert!(plan(&insert, &site(Facing::Up, 7.0, 7.0), &printer()).is_ok());
        // A blind clearance hole 6 deep from below: its cone (1.8) and a layer need 8 mm.
        let mut blind = spec(Kind::Clearance);
        blind.depth = 6.0;
        let e = plan(&blind, &site(Facing::Down, 0.0, 7.5), &printer()).unwrap_err();
        assert_eq!(e.0, "depth");
        assert!(e.1.contains("at most 5.5 mm"), "{}", e.1);
        assert!(plan(&blind, &site(Facing::Down, 0.0, 8.0), &printer()).is_ok());
        // A pilot at the screw's own depth goes through instead; a depth asked for is refused.
        let pilot = spec(Kind::Pilot(Pilot::Pt(3.0)));
        let p = plan(&pilot, &site(Facing::Down, 0.0, 8.0), &printer()).unwrap();
        assert_eq!(p.sizes["depth_mm"], json!("through"));
        assert_eq!(plan(&Spec { depth: 7.5, ..pilot }, &site(Facing::Down, 0.0, 8.0), &printer()).unwrap_err().0, "depth");
        // The other blind ends from below: a counterbore's, a countersink's, a nut trap's, a thread's.
        for kind in [Kind::Counterbore(Head::Iso4762), Kind::Countersink(Head::Iso7046), Kind::Nut(Nut::Iso4032, NutEntry::Face), Kind::Tapped(THREADS[0])] {
            let s = Spec { depth: 6.5, ..spec(kind) };
            assert_eq!(plan(&s, &site(Facing::Down, 0.0, 7.5), &printer()).unwrap_err().0, "depth", "{kind:?}");
            assert!(plan(&s, &site(Facing::Down, 0.0, 12.0), &printer()).is_ok(), "{kind:?}");
        }
    }

    #[test]
    fn a_hole_in_a_wall_is_a_teardrop_pointed_under_5_mm_and_truncated_from_5() {
        let p = plan(&spec(Kind::Clearance), &site(Facing::Side, 6.0, 40.0), &printer()).unwrap();
        let Cut::Prism { outline, from, to } = &p.cuts[0].1 else { panic!("{:?}", p.cuts) };
        assert_eq!((*from, *to), (0.0, None));
        assert_eq!(outline, &kit::teardrop(1.8, Tip::Pointed, 0.1));
        assert_eq!(labels(&p), ["hole", "bevel"]);
        let mut s = spec(Kind::Clearance);
        s.size = Size::M5;
        let p = plan(&s, &site(Facing::Side, 6.0, 40.0), &printer()).unwrap();
        let Cut::Prism { outline, .. } = &p.cuts[0].1 else { panic!() };
        assert_eq!(outline, &kit::teardrop(2.85, Tip::Truncated, 0.1));
        // Below a 45° overhang limit the bevel would overhang: left out.
        let steep = Printer { overhang: 40.0, ..printer() };
        let p = plan(&spec(Kind::Clearance), &site(Facing::Side, 6.0, 40.0), &steep).unwrap();
        assert_eq!(labels(&p), ["hole"]);
    }

    #[test]
    fn a_counterbore_from_below_lands_on_the_layer_grid_and_is_bridged() {
        // An M3 socket head: 5.5 + 1.0 + 0.2 across, 3.0 + 0.5 deep.
        let s = spec(Kind::Counterbore(Head::Iso4762));
        let p = plan(&s, &site(Facing::Up, 12.0, 12.0), &printer()).unwrap();
        assert_eq!(drill(&p).recess, Recess::Counterbore { diameter: 6.7, depth: 3.5, bridge: None });
        assert_eq!(p.cuts[1], ("bevel".to_string(), Cut::Turn(vec![[3.35, 0.0], [3.75, 0.0], [3.35, 0.4]])));
        // On the bed: 3.5 rounds up to 3.6, 18 layers, and two bridge layers carry the hole.
        let p = plan(&s, &site(Facing::Down, 0.0, 12.0), &printer()).unwrap();
        assert_eq!(drill(&p).recess, Recess::Counterbore { diameter: 6.7, depth: 3.6, bridge: Some(0.2) });
        assert_eq!(p.sizes["counterbore_mm"]["depth"], json!(3.6));
        // Its mouth on the bed takes the larger of the bevel and the bed chamfer.
        assert_eq!(p.cuts[1], ("bevel".to_string(), Cut::Turn(vec![[3.35, 0.0], [3.75, 0.0], [3.35, 0.4]])));
        // A face 1.15 mm up: the counterbore's top at 4.65 rounds up to 4.8, so it is 3.65 deep.
        let p = plan(&s, &site(Facing::Down, 1.15, 12.0), &printer()).unwrap();
        assert_eq!(drill(&p).recess, Recess::Counterbore { diameter: 6.7, depth: 3.65, bridge: Some(0.2) });
        // A sacrificial layer instead: a pocket, one solid layer, then the screw hole.
        let sacrificial = Spec { bridges: Bridges::Sacrificial, ..s };
        let p = plan(&sacrificial, &site(Facing::Down, 0.0, 12.0), &printer()).unwrap();
        assert_eq!(drill(&p), &Drill { diameter: 6.7, depth: Some(3.6), recess: Recess::Plain, tip: None, thread: None });
        assert_eq!(p.cuts[1].1, Cut::Turn(vec![[0.0, 3.8], [1.8, 3.8], [1.8, 13.0], [0.0, 13.0]]));
        // A pan head's counterbore: the larger of ISO 7045 and DIN 7985, 7.0 + 0.2 across.
        let pan = spec(Kind::Counterbore(Head::Iso7045));
        assert_eq!(plan(&pan, &site(Facing::Up, 12.0, 12.0), &printer()).unwrap().sizes["counterbore_mm"]["diameter"], json!(7.2));
        // Too thin a part for the head.
        assert_eq!(plan(&s, &site(Facing::Up, 3.0, 3.0), &printer()).unwrap_err().0, "faces");
        // A blind hole shallower than the counterbore.
        assert_eq!(plan(&Spec { depth: 3.0, ..s }, &site(Facing::Up, 12.0, 12.0), &printer()).unwrap_err().0, "depth");
    }

    #[test]
    fn a_countersink_is_the_heads_diameter_and_0_3_at_90_degrees() {
        let s = spec(Kind::Countersink(Head::Iso7046));
        let p = plan(&s, &site(Facing::Up, 10.0, 10.0), &printer()).unwrap();
        // ISO 7046-1 M3: 6.3 + 0.3 + 0.2.
        assert_eq!(drill(&p).recess, Recess::Countersink { diameter: 6.8, angle: 90.0 });
        // Facing the bed at a 40° limit, it falls back to 80° and warns.
        let steep = Printer { overhang: 40.0, ..printer() };
        let p = plan(&s, &site(Facing::Down, 0.0, 10.0), &steep).unwrap();
        assert_eq!(drill(&p).recess, Recess::Countersink { diameter: 6.8, angle: 80.0 });
        assert_eq!(p.warnings.len(), 1);
        // In a wall: a teardrop and a turned cone.
        let p = plan(&s, &site(Facing::Side, 10.0, 30.0), &printer()).unwrap();
        assert_eq!(labels(&p), ["hole", "countersink"]);
    }

    #[test]
    fn a_countersinks_cone_is_measured_at_the_angle_it_is_cut() {
        // ISO 7046-1 M3: Ø6.8 over a Ø3.6 hole, 1.6 deep at 90°, which a 1.8 mm plate holds from
        // below. At a 40° limit it is cut at 80° there: 1.6 / tan 40° = 1.91 deep, more than 1.8.
        let s = spec(Kind::Countersink(Head::Iso7046));
        let steep = Printer { overhang: 40.0, ..printer() };
        assert!(plan(&s, &site(Facing::Down, 0.0, 1.8), &printer()).is_ok());
        let e = plan(&s, &site(Facing::Down, 0.0, 1.8), &steep).unwrap_err();
        assert_eq!(e.0, "faces");
        assert!(e.1.contains("1.91"), "{}", e.1);
        // A blind depth no deeper than the cone and a layer leaves no hole under the head.
        assert_eq!(plan(&Spec { depth: 1.7, ..s }, &site(Facing::Up, 10.0, 10.0), &printer()).unwrap_err().0, "depth");
        assert!(plan(&Spec { depth: 3.0, ..s }, &site(Facing::Up, 10.0, 10.0), &printer()).is_ok());
        // In a wall, where the cone is turned on its own past a shallower hole.
        assert_eq!(plan(&Spec { depth: 1.5, ..s }, &site(Facing::Side, 10.0, 30.0), &printer()).unwrap_err().0, "depth");
        // From below at 80°, deep enough: the cone is cut at the angle it was measured at.
        let p = plan(&Spec { depth: 4.0, ..s }, &site(Facing::Down, 0.0, 10.0), &steep).unwrap();
        assert_eq!(drill(&p).recess, Recess::Countersink { diameter: 6.8, angle: 80.0 });
    }

    #[test]
    fn an_insert_pocket_is_its_makers_hole_and_a_millimetre_deeper_than_the_insert() {
        let m3 = hardware::INSERTS[2];
        let s = spec(Kind::Insert(m3));
        let p = plan(&s, &site(Facing::Up, 10.0, 10.0), &printer()).unwrap();
        assert_eq!(drill(&p), &Drill { diameter: 4.2, depth: Some(6.7), recess: Recess::Plain, tip: None, thread: None });
        // From the bed: a 90° cone at the blind end and a 0.3 chamfer at the mouth.
        let p = plan(&s, &site(Facing::Down, 0.0, 10.0), &printer()).unwrap();
        assert_eq!(drill(&p).tip, Some(90.0));
        assert_eq!(p.cuts[1].1, Cut::Turn(vec![[2.1, 0.0], [2.4, 0.0], [2.1, 0.3]]));
        // Too thin, too shallow, and TPU are refused.
        assert_eq!(plan(&s, &site(Facing::Up, 5.0, 5.0), &printer()).unwrap_err().0, "faces");
        assert_eq!(plan(&Spec { depth: 4.0, ..s }, &site(Facing::Up, 10.0, 10.0), &printer()).unwrap_err().0, "depth");
        let tpu = Printer { material: "TPU 95A".into(), ..printer() };
        assert_eq!(plan(&s, &site(Facing::Up, 10.0, 10.0), &tpu).unwrap_err().0, "type");
    }

    #[test]
    fn a_nut_pocket_from_the_bed_hangs_the_screw_hole_on_four_layers() {
        let s = spec(Kind::Nut(Nut::Iso4032, NutEntry::Face));
        // From the top: a hexagon 5.7 + 0.2 across, 2.8 deep, and the screw hole through.
        let p = plan(&s, &site(Facing::Up, 10.0, 10.0), &printer()).unwrap();
        assert_eq!(labels(&p), ["hole", "pocket"]);
        let Cut::Prism { outline, to, .. } = &p.cuts[1].1 else { panic!() };
        assert_eq!(*to, Some(2.8));
        assert!((enclosed_area(outline, 0.01) - 3f64.sqrt() / 2.0 * 5.9 * 5.9).abs() < 1e-9);
        // From the bed: the pocket, the hole, four bridge layers from 2.8 to 3.6, and a relief of
        // the first layer against elephant's foot.
        let p = plan(&s, &site(Facing::Down, 0.0, 10.0), &printer()).unwrap();
        assert_eq!(labels(&p), ["pocket", "hole", "bridge 1", "bridge 2", "bridge 3", "bridge 4", "bed relief"]);
        // The hole's mouth is in the pocket: no bevel there, which would land on the bridge layers.
        let Cut::Hole(drill) = &p.cuts[1].1 else { panic!() };
        assert_eq!(drill.recess, Recess::Plain);
        let depths: Vec<(f64, Option<f64>)> = p.cuts[2..6].iter().map(|(_, c)| if let Cut::Prism { from, to, .. } = c { (*from, *to) } else { panic!() }).collect();
        assert_eq!(depths, [(2.8, Some(3.0)), (3.0, Some(3.2)), (3.2, Some(3.4)), (3.4, Some(3.6))]);
        // Each layer is one closed loop, and no layer reaches past the pocket.
        for (_, cut) in &p.cuts[2..6] {
            let Cut::Prism { outline, .. } = cut else { panic!() };
            assert_eq!(loops(outline, 0.01).len(), 1);
            assert!(enclosed_area(outline, 0.01) <= 3f64.sqrt() / 2.0 * 5.9 * 5.9 + 1e-9);
        }
        // In a wall: a teardrop and a hexagon with a flat on top; a square nut's pocket is a diamond.
        let p = plan(&s, &site(Facing::Side, 10.0, 20.0), &printer()).unwrap();
        let Cut::Prism { outline, .. } = &p.cuts[1].1 else { panic!() };
        assert_eq!(outline, &kit::flat_top_hex(5.9));
        let square_nut = spec(Kind::Nut(Nut::Din562, NutEntry::Face));
        let p = plan(&square_nut, &site(Facing::Side, 10.0, 20.0), &printer()).unwrap();
        let Cut::Prism { outline, .. } = &p.cuts[1].1 else { panic!() };
        assert_eq!(outline, &vec![polygon(&diamond(5.7 + 0.2))]);
        // DIN 557 starts at M5.
        assert_eq!(plan(&spec(Kind::Nut(Nut::Din557, NutEntry::Face)), &site(Facing::Up, 10.0, 10.0), &printer()).unwrap_err().0, "nut");
    }

    #[test]
    fn a_side_slot_runs_out_of_the_part_and_its_ceiling_carries_the_hole() {
        let way = SlotWay { dir: [1.0, 0.0], out: 8.0 };
        let s = spec(Kind::Nut(Nut::Iso4032, NutEntry::Slot));
        let mut at = site(Facing::Up, 12.0, 12.0);
        at.slot = Some(way);
        let p = plan(&s, &at, &printer()).unwrap();
        assert_eq!(labels(&p), ["slot", "hole", "bridge 1", "bridge 2", "bridge 3", "bridge 4"]);
        // 2 mm down: the ceiling at 10.0 is on the grid; the slot is 2.8 tall (2.4 + 0.3, in layers).
        assert_eq!(p.cuts[0].1, Cut::Prism { outline: vec![polygon(&slot_void(6.0, false, way, false))], from: 2.0, to: Some(4.8) });
        // The layers over it lie between it and the face.
        let Cut::Prism { from, to, .. } = &p.cuts[5].1 else { panic!() };
        assert_eq!((*from, *to), (1.2, Some(1.4)));
        assert_eq!(p.warnings.len(), 1, "a 6 mm ceiling is over the 5 mm bridge");
        // Too near the face for the layers.
        assert_eq!(plan(&Spec { nut_depth: 0.6, ..s }, &at, &printer()).unwrap_err().0, "nut_depth");
        // The slot runs a millimetre past the side, the nut's corner seated in the hexagon's point.
        let void = slot_void(6.0, false, way, false);
        assert!((void[0][0] - 9.0).abs() < 1e-12 && (void[3][0] + kit::hex_bridge(6.0)).abs() < 1e-12);
        // In a wall, a slot running down gets a 45° roof over the nut instead of a 60° corner.
        let down = slot_void(6.0, false, SlotWay { dir: [0.0, -1.0], out: 5.0 }, true);
        assert_eq!(down.len(), 5);
        let (side, roof) = (down[2], down[3]);
        assert!(((roof[1] - side[1]) - (side[0] - roof[0])).abs() < 1e-12, "45°");
    }

    #[test]
    fn a_pilot_follows_ejots_table_and_the_machine_screw_rule() {
        // PT 3.0 in PETG (the profile's default): 0.75 × 3 + 0.2, 2 d + 1.5 deep, relief 3.15 + 0.2.
        let s = spec(Kind::Pilot(Pilot::Pt(3.0)));
        let p = plan(&s, &site(Facing::Up, 20.0, 20.0), &printer()).unwrap();
        assert_eq!(drill(&p), &Drill { diameter: 2.45, depth: Some(7.5), recess: Recess::Counterbore { diameter: 3.35, depth: 1.0, bridge: None }, tip: None, thread: None });
        // From below, the relief is a cone and the end a 90° cone.
        let p = plan(&s, &site(Facing::Down, 0.0, 20.0), &printer()).unwrap();
        let Cut::Turn(profile) = &p.cuts[0].1 else { panic!() };
        assert_eq!(profile, &vec![[0.0, 0.0], [1.675, 0.0], [1.225, 0.45], [1.225, 7.5], [0.0, 8.725]]);
        // An M3 machine screw at 0.7: 2.82.
        let machine = spec(Kind::Pilot(Pilot::Machine { engagement: 0.7 }));
        let p = plan(&machine, &site(Facing::Up, 20.0, 20.0), &printer()).unwrap();
        assert!((drill(&p).diameter - 2.82).abs() < 0.005);
        assert_eq!(p.warnings.len(), 1);
        // No rule for TPU or PC.
        let pc = Printer { material: "PC".into(), ..printer() };
        assert_eq!(plan(&s, &site(Facing::Up, 20.0, 20.0), &pc).unwrap_err().0, "screw");
    }

    #[test]
    fn a_printed_thread_stands_upright_with_a_start_chamfer() {
        let s = spec(Kind::Tapped(THREADS[1]));
        let p = plan(&s, &site(Facing::Up, 20.0, 20.0), &printer()).unwrap();
        // M8: the 6.8 drill + 0.2, a chamfer out to 8 + 1.25.
        assert_eq!(drill(&p), &Drill { diameter: 7.0, depth: None, recess: Recess::Countersink { diameter: 9.25, angle: 90.0 }, tip: None, thread: Some("M8") });
        assert_eq!(plan(&s, &site(Facing::Side, 20.0, 20.0), &printer()).unwrap_err().0, "faces");
        // M6 with 0.3 of compensation stops at 5 % over the tap drill.
        let loose = Printer { hole_comp: 0.3, ..printer() };
        let p = plan(&spec(Kind::Tapped(THREADS[0])), &site(Facing::Up, 20.0, 20.0), &loose).unwrap();
        assert_eq!(drill(&p).diameter, 5.25);
    }

    #[test]
    fn where_solid_hole_cant_drill_the_hole_is_turned_from_its_profile() {
        // A counterbore on the bed of a body in a placed component: turned, with four bridge
        // layers over it in place of solid.hole's two.
        let mut moved = site(Facing::Down, 0.0, 12.0);
        moved.drill = false;
        let p = plan(&spec(Kind::Counterbore(Head::Iso4762)), &moved, &printer()).unwrap();
        assert_eq!(labels(&p), ["hole", "bridge 1", "bridge 2", "bridge 3", "bridge 4", "bevel"]);
        assert_eq!(p.cuts[0].1, Cut::Turn(vec![[0.0, 0.0], [3.35, 0.0], [3.35, 3.6], [1.8, 3.6], [1.8, 13.0], [0.0, 13.0]]));
        // A blind countersunk hole ends in its 90° cone, its countersink a 45° cone.
        let blind = Drill { diameter: 3.6, depth: Some(6.0), recess: Recess::Countersink { diameter: 4.4, angle: 90.0 }, tip: Some(90.0), thread: None };
        assert_eq!(drilled_profile(&blind, 6.0), vec![[0.0, 0.0], [2.2, 0.0], [1.8, 0.4], [1.8, 6.0], [0.0, 7.8]]);
        // A printed thread can't be turned: refused.
        assert_eq!(plan(&spec(Kind::Tapped(THREADS[0])), &moved, &printer()).unwrap_err().0, "faces");
        // Where solid.hole drills, nothing changes.
        let p = plan(&spec(Kind::Counterbore(Head::Iso4762)), &site(Facing::Down, 0.0, 12.0), &printer()).unwrap();
        assert!(matches!(p.cuts[0].1, Cut::Hole(_)));
    }

    #[test]
    fn slots_are_stadiums_upright_and_teardrop_slots_in_walls() {
        let s = spec(Kind::Slot { length: 6.0, along: [1.0, 0.0] });
        let p = plan(&s, &site(Facing::Up, 10.0, 10.0), &printer()).unwrap();
        let Cut::Prism { outline, .. } = &p.cuts[0].1 else { panic!() };
        // A 3.6 wide slot, 6 between its ends' centres.
        assert!((enclosed_area(outline, 0.001) - (PI * 1.8 * 1.8 + 6.0 * 3.6)).abs() < 1e-3);
        let p = plan(&s, &site(Facing::Side, 10.0, 10.0), &printer()).unwrap();
        let Cut::Prism { outline, .. } = &p.cuts[0].1 else { panic!() };
        assert_eq!(outline, &kit::tearslot(1.8, 6.0, Tip::Pointed, 0.1));
        let up = Spec { kind: Kind::Slot { length: 6.0, along: [0.0, 1.0] }, ..s };
        assert!(plan(&up, &site(Facing::Side, 10.0, 10.0), &printer()).is_ok());
        let slanted = Spec { kind: Kind::Slot { length: 6.0, along: [FRAC_1_SQRT_2, FRAC_1_SQRT_2] }, ..s };
        assert_eq!(plan(&slanted, &site(Facing::Side, 10.0, 10.0), &printer()).unwrap_err().0, "slot_axis");
    }

    #[test]
    fn an_upright_slot_is_round_below_and_a_teardrop_above() {
        let (r, length) = (1.8, 6.0);
        for tip in [Tip::Pointed, Tip::Truncated] {
            let o = upright_slot(r, length, tip, 0.1);
            assert_eq!(loops(&o, 0.01).len(), 1);
            // Its area: a teardrop and the band between the ends' centres, 2r wide.
            let want = kit::teardrop(r, tip, 0.1);
            assert!((enclosed_area(&o, 0.0005) - (enclosed_area(&want, 0.0005) + length * 2.0 * r)).abs() < 1e-4, "{tip:?}");
            let top = o.iter().flat_map(|p| p.sample(0.01)).map(|p| p[1]).fold(f64::MIN, f64::max);
            assert!((top - (length / 2.0 + kit::teardrop_top(r, tip, 0.1))).abs() < 1e-12);
        }
    }
}
