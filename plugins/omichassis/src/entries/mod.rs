//! The plugin's commands: each entry's form, and how it builds what the form asks for. Every part
//! is a component of its own, drawn about its own origin as it prints, on its bed face at z = 0
//! growing up +Z, and placed where it goes when the run finishes. Edges on the bed are chamfered by
//! a 45° foot (each outline drawn smaller and tapered out to full size), so no edge is picked.

pub mod arm;
pub mod balljoint;
pub mod block;
pub mod bracket;
pub mod knuckle;
pub mod shock;
pub mod steering;
pub mod steering_rack;

use crate::geometry::{round, V3};
use crate::model::Run;
use crate::outline::{Outline, Piece};
use crate::parts::mirror_x;
use crate::schema::{flag, Entry, Field, Params};
use crate::settings::{self, Printer, Scale};
use crate::sketch::{Plane, Sketch};
use crate::{Failure, Host};
use serde_json::{json, Value};

/// Every entry, in the menus' order.
pub fn all() -> Vec<Entry> {
    vec![balljoint::entry(), arm::entry(), knuckle::entry(), shock::entry(), steering::entry(), block::entry(), bracket::entry()]
}

pub fn find(name: &str) -> Option<Entry> {
    all().into_iter().find(|e| e.name == name)
}

/// Runs `entry`: its inputs are checked against its form, the design's scale and printer are
/// read, and every size and combination is checked before the first command that changes the
/// design, so a refused input leaves it as it was.
pub fn execute(host: &mut dyn Host, entry: &str, params: &Value) -> Result<Value, Failure> {
    let declared = find(entry).ok_or_else(|| Failure::Input("entry", "unknown entry".into()))?;
    let p = Params::check(&declared, params)?;
    let ctx = Ctx::read(host)?;
    match entry {
        "balljoint" => balljoint::build(host, &p, &ctx),
        "arm" => arm::build(host, &p, &ctx),
        "knuckle" => knuckle::build(host, &p, &ctx),
        "shock" => shock::build(host, &p, &ctx),
        "block" => block::build(host, &p, &ctx),
        "bracket" => bracket::build(host, &p, &ctx),
        "steering" => steering::build(host, &p, &ctx),
        _ => Err(Failure::Input("entry", "unknown entry".into())),
    }
}

/// The sections of OmiChassis' README on GitHub that the forms' "More about this field" links open.
pub(crate) mod readme {
    macro_rules! section {
        ($anchor:literal) => {
            concat!("https://github.com/omigamedev/omichassis#", $anchor)
        };
    }
    pub const BALL_JOINTS: &str = section!("ball-joints-rod-ends-and-links");
    pub const CUPS: &str = section!("cups-and-the-fit-of-the-ball");
    pub const LINKS: &str = section!("links-and-turnbuckles");
    pub const ARMS: &str = section!("suspension-arms");
    pub const PIVOTS: &str = section!("pivots-pins-and-bushings");
    pub const SEATS: &str = section!("shock-holes-and-ball-seats");
    pub const MOUNTS: &str = section!("pivot-mounts-and-the-grid");
    pub const KNUCKLES: &str = section!("knuckles-and-hub-carriers");
    pub const GEOMETRY: &str = section!("caster-kpi-scrub-and-trail");
    pub const AXLES: &str = section!("axles-and-wheel-hubs");
    pub const STEERING: &str = section!("steering-linkages");
    pub const ACKERMANN: &str = section!("ackermann");
    pub const SAVER: &str = section!("the-servo-saver");
    pub const SHOCKS: &str = section!("shock-absorbers");
    pub const DAMPERS: &str = section!("dampers-shafts-and-seals");
    pub const PIPE_BODIES: &str = section!("a-pipe-for-the-body");
    pub const SHOCK_ENDS: &str = section!("shock-ends");
    pub const SPRINGS: &str = section!("springs-and-their-rate");
    pub const BLOCKS: &str = section!("blocks-on-the-grid");
    pub const GRID: &str = section!("the-omi-grid-and-the-toy-grid");
    pub const PINS: &str = section!("pins-and-axles");
    pub const BRACKETS: &str = section!("brackets-and-mounts");
    pub const PRINTING: &str = section!("fits-and-printing");
}

/// An entry of the plugin, its icon from its name: the corners' parts in the Corners group, the
/// grid's blocks and brackets in the Frame group.
pub(crate) fn declare(name: &'static str, title: &'static str, ribbon: &'static str, fields: Vec<Field>) -> Entry {
    let icon = match name {
        "balljoint" => "icons/balljoint.svg",
        "arm" => "icons/arm.svg",
        "knuckle" => "icons/knuckle.svg",
        "shock" => "icons/shock.svg",
        "block" => "icons/block.svg",
        "bracket" => "icons/bracket.svg",
        _ => "icons/steering.svg",
    };
    let group = if matches!(name, "block" | "bracket") { "Frame" } else { "Corners" };
    Entry { name, title, ribbon, group, icon, job: false, read: false, hook: false, fields }
}

/// Whether the parts that move are joined.
pub(crate) fn joints_field(title: &'static str, help: &'static str) -> Field {
    flag("joints", title, true).help(help).section("Options")
}

/// Whether the bought parts are shown, where they go, as bodies of their own.
pub(crate) fn reference_field(help: &'static str) -> Field {
    flag("reference", "Show the bought parts", true).help(help)
}

/// What every entry reads from the design before it plans: the scale, the printer profile, and
/// whether it runs as a form's preview.
#[derive(Clone, Debug)]
pub struct Ctx {
    pub scale: Scale,
    pub printer: Printer,
    /// A preview leaves out what it need not show: print faces, joints, the bought parts.
    pub preview: bool,
}

impl Ctx {
    /// Reads the design's settings (`parameters.list`) and the preview flag (`plugin.preview`).
    pub fn read(host: &mut dyn Host) -> Result<Ctx, Failure> {
        let s = settings::read(host)?;
        let preview = host.run("plugin.preview", json!({}))?.get("preview").and_then(Value::as_bool).unwrap_or(false);
        Ok(Ctx { scale: s.scale, printer: s.printer, preview })
    }

    /// A design without settings: 1/10, a P2S, a kept run.
    pub fn defaults() -> Ctx {
        Ctx { scale: Scale::DEFAULT, printer: Printer::default(), preview: false }
    }

    /// The chamfer on edges that lie on the bed: twice the first layers' spread, 0.3 to 0.6.
    pub fn bed_chamfer(&self) -> f64 {
        if self.printer.elephant_foot <= 0.0 {
            0.0
        } else {
            (2.0 * self.printer.elephant_foot).clamp(0.3, 0.6)
        }
    }

    /// `z` raised to whole layers.
    pub fn layers(&self, z: f64) -> f64 {
        self.printer.snap_up(z)
    }

    /// A hole as drawn: `d` and the printer's hole compensation.
    pub fn hole(&self, d: f64) -> f64 {
        d + self.printer.hole_comp
    }

    /// Whether the parts print in TPU, which takes a snap cup's lip with more interference.
    pub fn flexible(&self) -> bool {
        self.printer.material.to_ascii_uppercase().contains("TPU")
    }

    /// What every reply says about the settings it was made with.
    pub fn describe(&self) -> Value {
        json!({"scale": format!("1/{}", round(self.scale.n)), "material": self.printer.material, "hole_compensation_mm": self.printer.hole_comp, "overhang_limit_deg": (self.printer.overhang * 10.0).round() / 10.0})
    }

    /// A printed body's grain ([`crate::grain`]), in the profile's material, standing `on` the
    /// way the words say, +Z up as every part is drawn.
    pub fn grain(&self, on: &str) -> crate::grain::Grain {
        crate::grain::Grain::new(&self.printer.material, on)
    }

    /// Starts a run of parts named after `stems`, in the design itself whatever component is
    /// active (which is active again afterwards), with the preview's answer handed in.
    pub fn start<'h>(&self, host: &'h mut dyn Host, stems: &[String]) -> Result<Run<'h>, Failure> {
        Ok(Run::start_in_design(host, stems, "XY")?.previewing(self.preview))
    }
}

/// What an extrusion or a revolve does to the part being built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    /// Makes the part's body.
    New,
    Join,
    Cut,
}

/// Which hand a part is built in: as drawn, or mirrored in its own YZ plane (x → −x), the other
/// side of the car's. Every plane, outline and point of a part goes through it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hand {
    pub mirror: bool,
}

impl Hand {
    pub const DRAWN: Hand = Hand { mirror: false };

    /// A point of the part.
    pub fn point(&self, p: V3) -> V3 {
        if self.mirror {
            [-p[0], p[1], p[2]]
        } else {
            p
        }
    }

    /// A plane of the part, and its sketch's pieces, in this hand. A mirrored custom plane turns
    /// its sketch x back, so that extruding along its normal still goes the mirrored way, and its
    /// pieces are mirrored in sketch x; across and front planes keep their axes, their pieces
    /// mirrored in x.
    pub fn sketch(&self, plane: Plane, pieces: &[Piece]) -> (Plane, Outline) {
        if !self.mirror {
            return (plane, pieces.to_vec());
        }
        let flip = |v: [f64; 3]| [-v[0], v[1], v[2]];
        let plane = match plane {
            Plane::Across(_) | Plane::Front(_) => plane,
            // Any other plane as its origin and axes, which the mirror takes.
            other => {
                let o = other.point([0.0, 0.0]);
                let along = |p: [f64; 2]| {
                    let q = other.point(p);
                    [q[0] - o[0], q[1] - o[1], q[2] - o[2]]
                };
                let (x, y) = (along([1.0, 0.0]), along([0.0, 1.0]));
                Plane::Custom { origin: flip(o), x: [x[0], -x[1], -x[2]], y: flip(y) }
            }
        };
        (plane, mirror_x(pieces, 0.0))
    }
}

/// The part being built gets `pieces`, drawn on `plane`, extruded `distance` along the plane's
/// normal from `from` along it: its body, or joined to it, or cut from it. `extra` adds to the
/// command (a taper). The sketch is named `<part> <what> profile` and the feature `<part> <what>`.
/// Nothing for no pieces.
#[allow(clippy::too_many_arguments)]
pub(crate) fn extrude(run: &mut Run, part: &str, what: &str, hand: Hand, plane: Plane, pieces: &[Piece], from: f64, distance: f64, op: Op, extra: Value) -> Result<(), Failure> {
    if pieces.is_empty() {
        return Ok(());
    }
    let (plane, pieces) = hand.sketch(plane, pieces);
    let sketch = run.sketch(&Sketch::of(format!("{part} {what} profile"), plane, &pieces))?;
    let mut args = json!({"sketch": sketch, "distance": round(distance), "name": format!("{part} {what}")});
    if from.abs() > 1e-9 {
        args["start_offset"] = json!(round(from));
    }
    operate(run, part, &mut args, op);
    if let (Some(a), Value::Object(e)) = (args.as_object_mut(), extra) {
        a.extend(e);
    }
    run.feature("solid.extrude", args)?;
    Ok(())
}

/// The operation's fields of a feature command.
fn operate(run: &Run, part: &str, args: &mut Value, op: Op) {
    match op {
        Op::New => {
            args["operation"] = json!("new");
            args["body_name"] = json!(part);
        }
        Op::Join | Op::Cut => {
            args["operation"] = json!(if op == Op::Join { "join" } else { "cut" });
            args["targets"] = json!([run.body()]);
        }
    }
}

/// A slab standing on the bed from z = 0 to `height`, its bed edges chamfered: `outline(inset)`
/// drawn `chamfer` smaller and tapered out at 45° to full size over the chamfer's height, then the
/// rest straight up. Its holes, drawn the chamfer larger in the foot, close to size as it rises,
/// which chamfers their mouths on the bed too.
#[allow(clippy::too_many_arguments)]
pub(crate) fn slab(run: &mut Run, part: &str, what: &str, hand: Hand, outline: &dyn Fn(f64) -> Outline, height: f64, chamfer: f64, op: Op) -> Result<(), Failure> {
    if chamfer <= 0.0 || height <= chamfer + 1e-6 {
        return extrude(run, part, what, hand, Plane::Across(0.0), &outline(0.0), 0.0, height, op, json!({}));
    }
    extrude(run, part, &format!("{what} foot"), hand, Plane::Across(0.0), &outline(chamfer), 0.0, chamfer, op, json!({"taper": "45 deg"}))?;
    let op = if op == Op::New { Op::Join } else { op };
    extrude(run, part, what, hand, Plane::Across(chamfer), &outline(0.0), 0.0, height - chamfer, op, json!({}))
}

/// The part being built gets the half-section `profile`, drawn as (r, z) about the vertical axis
/// through (x, y), revolved all the way round it: its body, or joined to it, or cut from it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn revolve(run: &mut Run, part: &str, what: &str, hand: Hand, centre: [f64; 2], profile: &[Piece], op: Op) -> Result<(), Failure> {
    if profile.is_empty() {
        return Ok(());
    }
    // On the plane square to Y through the axis: sketch x the part's X, sketch y its Z.
    let pieces = crate::outline::moved(profile, crate::outline::Move::at(0.0, [centre[0], 0.0]));
    let (plane, pieces) = hand.sketch(Plane::Front(-centre[1]), &pieces);
    let sketch = run.sketch(&Sketch::of(format!("{part} {what} section"), plane, &pieces))?;
    let origin = run.world(hand.point([centre[0], centre[1], 0.0]));
    let mut args = json!({"sketch": sketch, "axis": {"origin": origin.map(round), "dir": [0.0, 0.0, 1.0]}, "name": format!("{part} {what}")});
    operate(run, part, &mut args, op);
    run.feature("solid.revolve", args)?;
    Ok(())
}

/// Adds `notes` to a reply's `key` (`warnings` or `notes`), once each.
pub(crate) fn note(out: &mut Value, key: &str, notes: &[String]) {
    let mut all: Vec<Value> = out.get(key).and_then(Value::as_array).cloned().unwrap_or_default();
    for n in notes {
        if !all.iter().any(|w| w.as_str() == Some(n.as_str())) {
            all.push(json!(n));
        }
    }
    if !all.is_empty() {
        out[key] = json!(all);
    }
}

/// A length for a name or a reply: 6, 4.8.
pub(crate) fn mm(x: f64) -> String {
    format!("{}", (x * 100.0).round() / 100.0)
}

/// An angle for a reply, to a tenth of a degree.
pub(crate) fn deg(x: f64) -> f64 {
    (x * 10.0).round() / 10.0 + 0.0
}

/// A size from the form: the one typed, or the 1/10 reference at the design's scale, rounded to
/// `step` and at least `least`.
pub(crate) fn sized(given: f64, at_tenth: f64, least: f64, step: f64, scale: Scale) -> f64 {
    if given > 0.0 {
        given
    } else {
        scale.size(at_tenth, least, step)
    }
}
