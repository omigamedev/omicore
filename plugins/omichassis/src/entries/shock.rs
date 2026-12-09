//! Coil-over shock absorbers (plan, section 6.2, `shock`; the visual plan's `shock` card): a
//! printed body, cap and collar (or, for oil, a bought pipe and its caps), a piston on a printed or
//! a steel shaft, damped by an O-ring's friction, by oil through the piston's holes (O-ring seals,
//! a bladder or an air gap), by sealed air, or not at all; a printed spring of diamond wire, sized
//! to carry the corner a third of the way into the stroke, or a bought one, the reply giving the
//! corner's sag; and ends that fit the arms' shock holes (a ball cup over a ball stud) and a
//! tower's holes (an eye on an M3 screw).
//!
//! Every part prints with the shock's axis upright. The body stands on its floor, its bore opening
//! upward, a 90° thread on its top for the cap and the collar; the cap stands on its skirt, its
//! roof inside a 45° cone; the collar, the piston and the lower end lie flat; the shaft lies on a
//! flat; the spring stands on its end, its diamond wire leaning 45° on both sides.
//!
//! The shock is built extended, its lower mount at the origin and its axis along +Z, the eyes'
//! holes along X, as the arms' hinge pins are. The body turns about its upper mount; the lower end,
//! the shaft and the piston slide on it through the stroke. A spring cannot bend in SolidCraft, so
//! the spring on the shock is a reference made of its coils, each sliding its share of the travel
//! on a motion link, and the spring to print stands beside the shock.
//!
//! # A pipe for the body
//!
//! An oil shock can take a bought pipe for its body: a cut length of PVC conduit or pressure pipe,
//! or a small acrylic or PVC tube. Its bore is extruded smooth, with no layer lines for the oil to
//! weep along, and the printed caps that close it seal on it with O-rings the user has. How it
//! seals, and why:
//!
//! - **Plugs in the bore, not caps over the outside or on the ends.** A face seal on the pipe's
//!   cut end needs the end to cover the groove: Parker's static face gland for a 1.78 cord is
//!   about 2.4 mm wide, more than a conduit's 1.2 to 1.8 mm wall, and a hand-cut end is neither
//!   flat nor square. A cap sealing on the outside leaves the whole pipe wet inside, so any screw
//!   through its wall leaks. So each cap is a plug whose O-ring seals radially on the smooth bore
//!   (static, squeezed about 22 %), the pipe's wall in a slot between the plug and a skirt outside.
//! - **No printed surface makes a leak path.** Oil weeps along a layer's weld, not across a stack
//!   of them. Every layer of a cap is wet on all its surfaces or dry on all of them: the O-rings'
//!   grooves have their layers running round the ring, and in the lower cap the shaft's ring and
//!   the pipe's lie in the same layers, so no layer reaches from a wet surface below one ring to a
//!   dry one past the other. The upper cap's hollow, open to the oil, ends under its ring's
//!   groove. The rings' flat flanks lie on the dry side in the lower cap, where the oil pushes
//!   them; the 45° roofs that print without support take the other side in the upper cap, where
//!   the shock's few bar cannot push a ring past them (Parker's extrusion limits are far higher).
//! - **Held by two M2 screws, each cap its own drill jig.** Screws radially through the skirt and
//!   the pipe's wall into the plug, on the dry side of its ring, carry the pipe in shear. Tie rods
//!   outside the pipe would push the spring out wider, a thread cannot be cut in a 1.2 mm wall,
//!   and glue would keep the shock from being filled or serviced. The skirt's holes guide the
//!   drill, so the holes line up without a jig. The upper cap's holes also bleed it: the air over
//!   the oil leaves through them as the cap goes in, until its ring passes them just before home.
//! - **The spring bypasses the pipe.** The collar screws onto a printed sleeve that slides on the
//!   pipe and stands against the upper cap's skirt, so the spring pushes on the cap through the
//!   sleeve; the screws carry only the damping and the droop.
//! - The air over the oil (twice the shaft's volume through the stroke, or what fitting the cap
//!   squeezes, whichever is more) lies in the upper cap's 45° cone and the pipe under it: the
//!   reply gives how far under the pipe's top to fill. A bladder fits only the bores it is made
//!   for, so a pipe takes the air gap.

use super::balljoint::{self, ball_of, check_cup, Ball};
use super::{declare, deg, extrude, joints_field, mm, note, readme, reference_field, revolve, sized, slab, Ctx, Hand, Op};
use crate::geometry::{milli, round};
use crate::grain;
use crate::hardware::Size;
use crate::kit::{teardrop, Tip};
use crate::model::{Place, Run};
use crate::outline::{moved, polygon, Move, Piece};
use crate::parts::{arch, circle, cut_circle, Cup, Retainer, PIN_FLAT};
use crate::schema::{choice, int, num, opt, Entry, Opt, Params, When};
use crate::sketch::{Plane, Sketch};
use crate::oring::{self, Gland, Motion, Ring};
use crate::spring::{self, Coil, Plastic};
use crate::{Failure, Host};
use serde_json::{json, Value};
use std::f64::consts::{PI, SQRT_2};

const DAMPERS: [Opt; 4] = [
    opt("friction", "Friction").tip("An O-ring on the piston drags on the bore: no oil to fill, on a printed or a steel shaft").image("pictures/damper-friction.png"),
    opt("oil", "Oil").tip("Silicone oil through holes in the piston, O-ring seals on a steel shaft, a bladder or an air gap under the cap: the RC shock").image("pictures/damper-oil.png"),
    opt("air", "Air").tip("A sealed cap: the air over an O-ring piston springs and damps through a bleed hole; a steel shaft sealed by an O-ring").image("pictures/damper-air.png"),
    opt("none", "Spring only").tip("No damping: the piston only guides the shaft and the spring does the work").image("pictures/damper-none.png"),
];

const SHAFTS: [Opt; 2] = [
    opt("printed", "Printed shaft").tip("Printed lying on a flat: the D it makes keys it into the piston and the end").image("pictures/shaft-printed.png"),
    opt("steel", "Steel rod").tip("A bought steel or piano-wire rod glued into the piston and the end: an O-ring seals on it").image("pictures/shaft-steel.png"),
];

const OIL_CAPS: [Opt; 2] = [
    opt("bladder", "Bladder").tip("A bought RC bladder under a vented cap takes up the shaft's volume"),
    opt("emulsion", "Air gap").tip("No bladder: a gap of air over the oil, bled through an M2 screw in the cap"),
];

/// The body: printed, or a bought pipe (one to suit the scale, or one of [`PIPES`]).
const BODIES: [Opt; 9] = [
    opt("printed", "Printed"),
    opt("pipe", "Pipe to suit the scale"),
    opt("c16", "Conduit 16, bore 13"),
    opt("c20", "Conduit 20, bore 16.9"),
    opt("c25", "Conduit 25, bore 21.4"),
    opt("p16", "Pressure pipe 16 × 1.2"),
    opt("p20", "Pressure pipe 20 × 1.5"),
    opt("s40", "1/2\" schedule 40"),
    opt("t12", "Tube 12 × 10"),
];

/// A pipe the body can be, as it is sold: its key, outside diameter and bore (mm), and what it is.
/// A pipe is made to its outside diameter; its bore follows its wall, which differs by maker, so
/// the reply asks for it to be measured with the gauge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PipeSize {
    pub key: &'static str,
    pub od: f64,
    pub bore: f64,
    pub what: &'static str,
}

/// The pipes the form offers. Conduit: EN 61386-21 rigid PVC, 750 N, its bores as Hager's GRI
/// gives them (13, 16.9, 21.4; Schneider's 16 mm is 12.8, Würth's 25 mm 21.7). Pressure pipe:
/// EN 1452 PN16 (SDR 13.6), 16 × 1.2 and 20 × 1.5. Schedule 40: ASTM D1785 1/2", 0.840" outside,
/// 0.602" average bore (US Plastic). Tube: extruded acrylic or PVC for models and aquariums, a
/// 1 mm wall; the 10 × 8 is not offered, as its 3.8 mm plug leaves no M2 screw 1.5 mm of thread
/// clear of a 2 mm shaft.
pub const PIPES: [PipeSize; 7] = [
    PipeSize { key: "c16", od: 16.0, bore: 13.0, what: "PVC conduit 16" },
    PipeSize { key: "c20", od: 20.0, bore: 16.9, what: "PVC conduit 20" },
    PipeSize { key: "c25", od: 25.0, bore: 21.4, what: "PVC conduit 25" },
    PipeSize { key: "p16", od: 16.0, bore: 13.6, what: "PVC pressure pipe 16 × 1.2" },
    PipeSize { key: "p20", od: 20.0, bore: 17.0, what: "PVC pressure pipe 20 × 1.5" },
    PipeSize { key: "s40", od: 21.3, bore: 15.3, what: "1/2 inch schedule 40 PVC pipe" },
    PipeSize { key: "t12", od: 12.0, bore: 10.0, what: "acrylic or PVC tube 12 × 10" },
];

/// The pipe a body "to suit the scale" takes: the metric one whose bore is nearest the printed
/// body's at this scale (12 mm at 1/10, 8 at least).
pub fn pipe_for_scale(scale: crate::settings::Scale) -> PipeSize {
    pipes_for_scale(scale)[0]
}

/// The metric pipes, the nearest to the printed body's bore at this scale first: a body "to suit
/// the scale" is the first of them that builds ([`plan`]).
pub fn pipes_for_scale(scale: crate::settings::Scale) -> Vec<PipeSize> {
    let want = scale.size(12.0, 8.0, 0.5);
    let mut pipes: Vec<PipeSize> = PIPES.iter().copied().filter(|p| p.key != "s40").collect();
    pipes.sort_by(|a, b| (a.bore - want).abs().total_cmp(&(b.bore - want).abs()));
    pipes
}

/// The body's options that are pipes.
const PIPE_KEYS: [&str; 8] = ["pipe", "c16", "c20", "c25", "p16", "p20", "s40", "t12"];

const CORD_OPTS: [Opt; 8] = [
    opt("auto", "To suit"),
    opt("1", "1"),
    opt("1.5", "1.5"),
    opt("1.78", "1.78"),
    opt("2", "2"),
    opt("2.5", "2.5"),
    opt("2.62", "2.62"),
    opt("3", "3"),
];

const ENDS: [Opt; 2] = [
    opt("eye", "Eye").tip("A ring across the shock for an M3 screw, on a tower's or a bracket's holes").image("pictures/end-eye.png"),
    opt("cup", "Ball cup").tip("A snap cup opening along the shock onto a ball stud, as in an arm's shock hole").image("pictures/end-cup.png"),
];

const SPRINGS: [Opt; 2] = [
    opt("printed", "Printed spring").tip("A coil of diamond wire, both its undersides at 45°: it prints standing on its end, without support").image("pictures/spring-printed.png"),
    opt("bought", "Bought spring").tip("A steel coil spring of the wire, outside diameter, free length and rate you give").image("pictures/spring-bought.png"),
];

const PRINTS: [Opt; 2] = [
    opt("own", "On its own").tip("The spring prints by itself and slides over the body").image("pictures/spring-own.png"),
    opt("in_place", "In place, round the body").tip("The spring prints round the body in the same print, the print-in-place gap between them").image("pictures/spring-in-place.png"),
];

const MATERIALS: [Opt; 6] = [
    opt("auto", "The printer's material"),
    opt("PETG", "PETG"),
    opt("PLA", "PLA"),
    opt("ASA", "ASA or ABS"),
    opt("PA", "Nylon (PA)"),
    opt("TPU", "TPU 95A"),
];

pub fn entry() -> Entry {
    let oil = || When::Is("damper", "oil");
    let piped = || oil().and(When::NoneOf("body", &["printed"]));
    let printed = || When::NoneOf("spring", &["bought"]);
    let bought = || When::Is("spring", "bought");
    let cups = || When::NoneOf("lower_end", &["eye"]).or(When::Is("upper_end", "cup"));
    let mut f = vec![
        choice("damper", "Damper", "friction", &DAMPERS).help("What damps the shock: an O-ring's friction, oil through the piston, sealed air, or nothing").link(readme::SHOCKS).section("Shock"),
        num("length", "Length, eye to eye (mm, 0 = from the scale)", 0.0, 0.0, 200.0).help("From mount to mount, extended, in mm. 0: 95 at 1/10; 1/10 buggies run 85 to 105, crawlers 90 to 120").link(readme::SHOCKS),
        num("stroke", "Stroke (mm, 0 = 0.31 × the length)", 0.0, 0.0, 80.0)
            .help("How far it compresses, in mm: 0.2 to 0.4 of its length, and RC shocks share 0.31. The ends and the body set the most it can be")
            .link(readme::SHOCKS),
        num("bore", "Bore (mm, 0 = from the scale or the pipe)", 0.0, 0.0, 30.0).help("The bore the piston runs in, in mm: 12 at 1/10, from 6 to 30; a pipe's, as its gauge reads it"),
        choice("shaft", "Shaft", "printed", &SHAFTS).help("What the piston and the lower end ride on: a printed shaft, or a bought steel rod, which oil and air need").link(readme::DAMPERS),
        num("shaft_diameter", "Shaft Ø (mm, 0 = from the scale)", 0.0, 0.0, 10.0).help("In mm. 0: 4 at 1/10 printed, 3 for a steel rod"),
        choice("oil_cap", "Over the oil", "bladder", &OIL_CAPS).help("What takes up the shaft's volume as it goes in: a bought bladder, or a gap of air").link(readme::DAMPERS).when(oil().and(When::NoneOf("body", &PIPE_KEYS))),
        int("piston_holes", "Piston holes", 3, 1, 8).help("Holes through the piston for the oil: more or larger holes damp less").when(oil()),
        num("piston_hole", "Piston hole Ø (mm, 0 = to suit the bore)", 0.0, 0.0, 3.0).help("Each hole, in mm, before hole compensation. 0: 1.4 in a 12 mm bore; Pro-Line's pistons have 1.4, 1.6 and 1.8").when(oil()),
        choice("body", "Body", "printed", &BODIES).help("Printed, or for oil a bought pipe your O-rings seal").link(readme::PIPE_BODIES).section("Pipe"),
        num("pipe_od", "Pipe outside Ø (mm, 0 = the pipe's)", 0.0, 0.0, 40.0).help("As measured; its bore in Bore").when(piped()),
        choice("ring", "Caps' O-rings, cord (mm)", "auto", &CORD_OPTS).help("Metric, or AS568 (1.78, 2.62)").when(piped()),
        num("ring_id", "Caps' O-rings, inside Ø (mm, 0 = to suit)", 0.0, 0.0, 40.0).help("As sold").when(piped()),
        choice("seal", "Shaft's O-ring, cord (mm)", "auto", &CORD_OPTS).help("In the lower cap").when(piped()),
        num("seal_id", "Shaft's O-ring, inside Ø (mm, 0 = to suit)", 0.0, 0.0, 12.0).help("Stretched 5 % at most").when(piped()),
        choice("upper_end", "Upper end", "eye", &ENDS).help("What the cap carries: an eye for a screw through a tower, or a ball cup").link(readme::SHOCK_ENDS).section("Ends"),
        choice("lower_end", "Lower end", "cup", &ENDS).help("What the shaft's end carries: a ball cup for the ball stud in an arm's shock hole, or an eye").link(readme::SHOCK_ENDS),
    ];
    // The cups' ball, as the ball joint's form has it.
    let joint = balljoint::entry();
    for key in ["ball", "diameter", "bought_ball", "seat", "lip"] {
        let field = joint.field(key).expect("the ball joint's field").clone();
        let when = match key {
            "diameter" => When::NoneOf("ball", &["bought"]).and(cups()),
            "bought_ball" => When::Is("ball", "bought").and(cups()),
            _ => cups(),
        };
        f.push(balljoint::with_when(field, when));
    }
    f.extend([
        choice("spring", "Spring", "printed", &SPRINGS).help("A printed spring of diamond wire, or a bought steel one").link(readme::SPRINGS).section("Spring"),
        int("coils", "Active coils (0 = to suit)", 0, 0, 15)
            .help("The coils that work, between the two ends: fewer, a stiffer spring. 0: printed, as many as carry the corner's mass a third of the way into the stroke (4 at 1/10, 6 at most); 8 bought"),
        num("wire", "Wire (mm, 0 = to suit)", 0.0, 0.0, 8.0)
            .help("The printed diamond's width, and its height. 0: the thinnest that carries the corner's mass a third of the way into the stroke (5.7 at 1/10), as thick as the room leaves; without a wheel, 4 at 1/10. The rate grows with its fourth power")
            .when(printed()),
        choice("spring_material", "Spring's plastic", "auto", &MATERIALS).help("What the spring prints in, for its rate: PETG, PLA, ASA, nylon or TPU").link(readme::SPRINGS).when(printed()),
        choice("spring_print", "Print it", "own", &PRINTS).help("On its own, or round the body in the same print").when(printed()),
        num("spring_wire", "Wire Ø (mm, 0 = from the scale)", 0.0, 0.0, 5.0).help("The bought spring's wire, in mm: 1.2 at 1/10").when(bought()),
        num("spring_od", "Outside Ø (mm, 0 = to clear the body)", 0.0, 0.0, 80.0).help("The bought spring's outside diameter, in mm: its inside must clear the body's thread").when(bought()),
        num("spring_length", "Free length (mm, 0 = to fit)", 0.0, 0.0, 200.0).help("The bought spring's length unloaded, in mm. 0: what fits with the preload").when(bought()),
        num("spring_rate", "Rate (N/mm)", 0.35, 0.01, 50.0).help("The bought spring's rate, from its maker, in N/mm: 1 lb/in is 0.175 N/mm").when(bought()),
        num("preload", "Preload (% of the stroke)", 10.0, 0.0, 50.0).help("How far the collar compresses the spring with the shock extended, as a share of the stroke"),
        num("ratio", "Installation ratio (0 = none)", 0.6, 0.0, 1.5)
            .help("The spring's travel over the wheel's, about the shock's distance from the arm's pivot over the wheel's: the wheel feels the rate times its square")
            .link(readme::SPRINGS)
            .section("Wheel"),
        num("mass", "Corner mass (g, 0 = from the scale)", 0.0, 0.0, 50_000.0)
            .help("What the corner carries, in grams: a printed spring is sized for it, and the reply gives its sag and the ride frequency. 0: 400 at 1/10, with the scale's cube")
            .when(When::NonZero("ratio")),
        reference_field("Adds the spring as fitted, in coils that close up as it compresses, and a steel rod, as bodies of their own: references, not printed").section("Options"),
        joints_field(
            "Joints: the shaft slides and the spring compresses",
            "The body turns about its upper mount, the lower end, the shaft and the piston slide through the stroke, and each coil of the spring slides its share. Clear it to place the parts only",
        ),
    ]);
    declare("shock", "Shock absorber", "Shock", f)
}

/// What damps the shock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Damper {
    Friction,
    Oil,
    Air,
    None,
}

impl Damper {
    fn key(self) -> &'static str {
        match self {
            Damper::Friction => "friction",
            Damper::Oil => "oil",
            Damper::Air => "air",
            Damper::None => "spring only",
        }
    }

    /// Whether the shaft goes through an O-ring seal in the body's floor.
    fn sealed(self) -> bool {
        matches!(self, Damper::Oil | Damper::Air)
    }

    /// Whether the piston carries an O-ring.
    fn ringed(self) -> bool {
        matches!(self, Damper::Friction | Damper::Air)
    }
}

/// What takes up the shaft's volume over the oil.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OilCap {
    Bladder,
    Emulsion,
}

/// The shaft: printed lying on its flat, or a bought steel rod.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shaft {
    pub printed: bool,
    pub diameter: f64,
}

impl Shaft {
    fn radius(&self) -> f64 {
        self.diameter / 2.0
    }

    /// The hole that takes it, about the axis, opened by `room` on the diameter: a D for a printed
    /// shaft, its flat towards −Y (+Y with `flip`, for a part placed upside down), else round.
    pub fn hole(&self, room: f64, flip: bool) -> Vec<Piece> {
        let r = self.radius() + room / 2.0;
        if !self.printed {
            return vec![circle([0.0, 0.0], r)];
        }
        let c = PIN_FLAT * self.radius() + room / 2.0;
        let d = moved(&cut_circle(r, c), Move::at(0.0, [0.0, -c]));
        if flip {
            d.iter().map(Piece::mirrored).collect()
        } else {
            d
        }
    }
}

/// A shock's end: an eye for an M3 screw, or a ball cup.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End {
    Eye,
    Cup(Cup),
}

/// An eye's hole as drawn, the ring round it and how wide it is along its hole.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub hole: f64,
    pub outer: f64,
    pub width: f64,
}

impl Eye {
    /// A shock's eye: an M3 screw's hole with the profile's sliding fit, a ring three lines (and
    /// 1.6 mm at least) round it, as wide as the ring across. A tower's or a bracket's holes take
    /// its screw.
    pub fn for_m3(ctx: &Ctx) -> Eye {
        let hole = ctx.hole(Size::M3.diameter() + ctx.printer.fit_sliding);
        let outer = hole / 2.0 + (3.0 * ctx.printer.line).max(1.6);
        Eye { hole, outer, width: 2.0 * outer }
    }
}

/// The coil thread on the body's top, which the cap and the collar screw onto: a 90° ridge `base`
/// wide along the axis and `height` deep, every `pitch`; the cap's and the collar's grooves clear it
/// by `clearance` all round.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thread {
    pub pitch: f64,
    pub base: f64,
    pub height: f64,
    pub clearance: f64,
}

impl Thread {
    /// The ridge's section on the body, (r, z) about its centre's height `z`: sunk 0.3 into the body
    /// at `root`, a point `height` out.
    fn ridge(&self, root: f64, z: f64) -> Piece {
        let b = self.base / 2.0;
        polygon(&[[root - 0.3, z - b], [root, z - b], [root + self.height, z], [root, z + b], [root - 0.3, z + b]])
    }

    /// The groove's section in a nut whose bore is `bore` (its ridges' crests) on a body of root
    /// `root`: the ridge's flanks moved out by the clearance, from just inside the bore.
    fn groove(&self, root: f64, bore: f64, z: f64) -> Piece {
        let apex = self.apex(root);
        let inner = bore - 0.05;
        let half = apex - inner;
        polygon(&[[inner, z - half], [apex, z], [inner, z + half]])
    }

    /// How far out the groove reaches: the ridge's point, its flanks moved out by the clearance.
    fn apex(&self, root: f64) -> f64 {
        root + self.height + self.clearance * SQRT_2
    }

    /// How far along the axis the groove reaches at the bore.
    fn groove_width(&self, root: f64, bore: f64) -> f64 {
        2.0 * (self.apex(root) - bore + 0.05)
    }
}

/// The spring, worked out: what it is, its coil, where its wire runs and its rate.
#[derive(Clone, Debug, PartialEq)]
pub struct Spring {
    pub printed: bool,
    pub in_place: bool,
    pub plastic: Option<Plastic>,
    /// The wire's height along the axis: the diamond's width, or the round wire's diameter.
    pub wire: f64,
    pub coil: Coil,
    /// The wire's centre's radius, and the spring's inside and outside radii.
    pub mean: f64,
    pub inner: f64,
    pub outer: f64,
    pub rate: f64,
    /// Its length fitted, the shock extended, and the preload that leaves.
    pub installed: f64,
    pub preload: f64,
}

/// The share of the stroke a printed spring sized for its corner sags under the corner's mass.
pub const SAG: f64 = 1.0 / 3.0;

/// The share of the stroke past which the reply warns that the spring is too soft for its corner.
pub const SOFT: f64 = 2.0 / 3.0;

/// The corner a shock carries on its wheel: its mass, the installation ratio (spring travel over
/// wheel travel) and what the mass weighs at the shock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Corner {
    pub grams: f64,
    pub ratio: f64,
    pub load: f64,
}

/// The corner the form gives: the mass typed, or 400 g at 1/10 with the scale's cube, through the
/// installation ratio. None without a ratio.
fn corner_of(p: &Params, ctx: &Ctx) -> Option<Corner> {
    let ratio = p.num("ratio");
    if ratio <= 0.0 {
        return None;
    }
    let grams = if p.num("mass") > 0.0 { p.num("mass") } else { (400.0 * ctx.scale.factor().powi(3)).round().max(10.0) };
    Some(Corner { grams, ratio, load: spring::load_at_shock(grams, ratio) })
}

/// What the form asks for, worked out and checked: sizes, and where every part goes along the
/// shock's axis, extended, its lower mount at z = 0.
#[derive(Clone, Debug)]
pub struct Plan {
    pub damper: Damper,
    pub oil_cap: OilCap,
    pub length: f64,
    pub stroke: f64,
    pub bore: f64,
    pub bore_drawn: f64,
    pub shaft: Shaft,
    /// The body: its outside (the thread's root), its floor and its length.
    pub body_r: f64,
    pub floor: f64,
    pub body_len: f64,
    pub thread: Thread,
    /// Where the thread's ridge starts on the body, from its foot, and how many turns it makes.
    pub thread_from: f64,
    pub thread_turns: f64,
    /// The O-ring seal round the shaft in the body's floor (oil and air): its cross-section, and
    /// the groove's outside radius, width and height above the bed.
    pub seal: Option<(f64, f64, f64, f64)>,
    /// The piston: its radius, thickness, and its O-ring groove (cross-section, groove's bottom
    /// radius, width, height) or its holes (count, Ø as drawn, radius they lie on).
    pub piston_r: f64,
    pub piston_t: f64,
    pub piston_ring: Option<(f64, f64, f64, f64)>,
    pub piston_holes: Option<(u32, f64, f64)>,
    /// The cap: its bore (the internal thread's crests), outside, skirt, the flat top of its cone,
    /// its roof and its top above the skirt's foot.
    pub cap_in: f64,
    pub cap_out: f64,
    pub skirt: f64,
    pub cone_top: f64,
    pub cap_top: f64,
    /// The collar: outside radius, thickness, and its underside's height on the shock.
    pub collar_r: f64,
    pub collar_t: f64,
    pub collar_z: f64,
    /// How far the collar screws down from where it is.
    pub collar_down: f64,
    /// The ends: the cap's (upper) and the shaft's (lower); their eye, and the ball of any cup.
    pub upper: End,
    pub lower: End,
    pub eye: Eye,
    pub ball: Option<Ball>,
    /// The lower end: its perch's radius and thickness, the shaft's hole's depth, the hole's
    /// widest radius as drawn, and its stem's radius.
    pub perch_r: f64,
    pub perch_t: f64,
    pub hole_depth: f64,
    pub hole_r: f64,
    pub stem_r: f64,
    /// Heights on the shock: the lower end's perch face, the body's foot and top.
    pub z_end: f64,
    pub z_body: f64,
    pub z_top: f64,
    /// The shaft's length, from the bottom of its hole in the lower end to the piston's top.
    pub shaft_len: f64,
    pub spring: Spring,
    /// The corner on the wheel, with an installation ratio.
    pub corner: Option<Corner>,
    /// A bought pipe for the body, and its caps, rings and sleeve.
    pub pipe: Option<PipeBody>,
}

/// A pipe body, worked out: the pipe, its O-rings' glands, the two caps (each in its own frame, as
/// it prints: the upper on its wet end, the lower on its outer face), the sleeve the collar screws
/// onto, the screws, the oil and the gauge. Radii as drawn.
#[derive(Clone, Debug)]
pub struct PipeBody {
    pub key: &'static str,
    pub what: String,
    pub od: f64,
    pub bore: f64,
    /// The pipe's cut length.
    pub length: f64,
    /// The caps' O-ring on the bore (static) and the shaft's in the lower cap (dynamic).
    pub ring: Gland,
    pub seal: Gland,
    /// The plugs' lands in the bore, the skirts' bore over the pipe and their outside (the sleeve's
    /// thread's root too), and the sleeve's bore.
    pub plug_r: f64,
    pub skirt_in: f64,
    pub skirt_r: f64,
    pub sleeve_in: f64,
    /// The rings' grooves as drawn: the pipe ring's bottom radius and width, the shaft ring's
    /// outside radius and width.
    pub seat_r: f64,
    pub width: f64,
    pub seal_r: f64,
    pub seal_width: f64,
    /// The screws' pilot as drawn, how far it goes into the plug, the screws' length and how deep
    /// to drill from the skirt's outside.
    pub pilot: f64,
    pub engage: f64,
    pub screw_len: f64,
    /// How much of the screw's thread is in the plug.
    pub thread_in: f64,
    /// How far below and above the screws' centres a cap's profile has its corners ([`BAND`]).
    pub band: [f64; 2],
    pub drill: f64,
    /// The upper cap: its hollow's radius at its mouth and at its flat top, the hollow's top, its
    /// groove's floor, its screws' height, the pipe's end (its slot's roof) and its top.
    pub hollow_r: f64,
    pub hollow_top: f64,
    pub up_hollow: f64,
    pub up_groove: f64,
    pub up_screws: f64,
    pub up_roof: f64,
    pub up_top: f64,
    /// The lower cap: the pipe's end (its slot's floor), its screws' height, its skirt's top, its
    /// grooves' floor and its wet face.
    pub low_floor: f64,
    pub low_screws: f64,
    pub low_skirt: f64,
    pub low_groove: f64,
    pub low_wet: f64,
    /// The upper cap's hollow's volume, the air the shock keeps over the oil, the pipe's length of
    /// it under the upper cap, how far under the pipe's top to fill, and the pressure over the
    /// air outside once the cap is home, and at full stroke (bar).
    pub hollow_mm3: f64,
    pub air_mm3: f64,
    pub air_len: f64,
    pub fill_depth: f64,
    pub pressure: (f64, f64),
    /// The sleeve's length, and the gauge's steps from the top.
    pub sleeve_len: f64,
    pub gauge: [f64; 5],
    /// On the shock: the lower cap's outer face and the upper cap's wet end.
    pub z_low: f64,
    pub z_up: f64,
}

/// The longest standard M2 screw that a hole `depth` deep takes, from under its head to its tip:
/// none under 3 mm.
fn m2_length(depth: f64) -> Option<f64> {
    [3.0, 4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 16.0, 20.0].into_iter().rev().find(|&l| l <= depth + 1e-9)
}

/// The height of an M2 pan head (ISO 7045, and ISO 7049's ST2.2: 1.6 mm), which stands proud of a
/// pipe cap's skirt: the skirt's wall is thinner, so no counterbore can sink it.
pub const M2_HEAD: f64 = 1.6;

/// The hole drilled through a cap's skirt and the pipe's wall for an M2 screw to pass (mm).
pub const M2_DRILL: f64 = 2.2;

/// Volume of the solid an (r, z) polygon makes revolved about the axis.
fn revolved(pts: &[[f64; 2]]) -> f64 {
    let mut v = 0.0;
    for (i, a) in pts.iter().enumerate() {
        let b = pts[(i + 1) % pts.len()];
        v += (a[0] * a[0] + a[0] * b[0] + b[0] * b[0]) * (b[1] - a[1]);
    }
    (PI / 3.0 * v).abs()
}

/// The ring the form gives for a seal, or the one to suit: its cord ("auto" from `cord`) and its
/// inside diameter (0: `suit` of the cord).
fn ring_given(p: &Params, cord_key: &str, id_key: &str, cord: f64, suit: impl Fn(f64) -> Ring) -> Ring {
    let cord = match p.choice(cord_key) {
        "auto" => cord,
        c => c.parse().unwrap_or(cord),
    };
    match p.num(id_key) {
        id if id > 0.0 => Ring { id, cord },
        _ => suit(cord),
    }
}

/// The pipe body the form asks for, across: the pipe, the glands and the caps in their own frames.
/// Its place on the shock, its length and its air come with the stroke ([`place_pipe`]).
fn pipe_of(p: &Params, ctx: &Ctx, size: PipeSize, shaft: &Shaft) -> Result<PipeBody, Failure> {
    let pr = &ctx.printer;
    let od = if p.num("pipe_od") > 0.0 { p.num("pipe_od") } else { size.od };
    let bore = if p.num("bore") > 0.0 { p.num("bore") } else { size.bore };
    if od < bore + 1.0 {
        return Err(Failure::Input("pipe_od", format!("is {} mm over a {} mm bore: a pipe's wall is half a millimetre or more", mm(od), mm(bore))));
    }
    let what = if p.num("pipe_od") > 0.0 || p.num("bore") > 0.0 { format!("pipe {} × {} (outside × bore)", mm(od), mm(bore)) } else { size.what.to_string() };
    let d = shaft.diameter;
    // The rings: the user's, or those to suit.
    let ring = ring_given(p, "ring", "ring_id", oring::cord_for_bore(bore), |c| oring::ring_for_bore(bore, c, Motion::Static));
    let ring = oring::piston(ring, bore, Motion::Static).map_err(|e| Failure::Input(if p.num("ring_id") > 0.0 { "ring_id" } else { "ring" }, format!("{} seal the bore", e.suggest(ring.cord))))?;
    let cs = if d >= 4.0 { 1.5 } else { 1.0 };
    let seal = ring_given(p, "seal", "seal_id", cs, |c| oring::ring_for_shaft(d, c));
    let seal = oring::rod(seal, d, Motion::Dynamic).map_err(|e| Failure::Input(if p.num("seal_id") > 0.0 { "seal_id" } else { "seal" }, format!("{} seal the shaft", e.suggest(seal.cord))))?;
    let c = ctx.bed_chamfer();
    let line = pr.line;
    // The plugs slide into the bore; the skirts and the sleeve over the pipe, snug and sliding.
    let plug_r = (bore - pr.fit_sliding) / 2.0;
    let skirt_in = ctx.hole(od + pr.fit_snug) / 2.0;
    let sleeve_in = ctx.hole(od + pr.fit_sliding) / 2.0;
    // Three lines, 1.5 at least, and room for a print point between the bed's chamfers.
    let wall = (3.0 * line).max(1.5).max(2.0 * c + 2.0 * crate::kit::PRINT_FACE_MARGIN + 0.2);
    let skirt_r = sleeve_in.max(skirt_in) + wall;
    // The grooves, the pipe ring's round the plug, the shaft ring's in its hole, the hole's
    // compensation on their widths and on the hole's.
    let seat_r = ring.seat / 2.0;
    let width = ring.width + pr.hole_comp;
    let seal_r = (seal.seat + pr.hole_comp) / 2.0;
    let seal_width = seal.width + pr.hole_comp;
    let slide = shaft_slide(shaft, ctx) / 2.0;
    if seat_r - seal_r < pr.min_wall() - 1e-9 {
        return Err(Failure::Input("ring", format!("leaves {} mm between the caps' ring's groove and the shaft's, in the same layers: a thinner cord, or a thinner shaft", mm(seat_r - seal_r))));
    }
    // The screws: M2, self-tapping into a pilot in the plug, at most 4 mm in, keeping two lines
    // round the shaft's hole (the lower cap) and off the axis.
    let pilot = crate::parts::pilot(Size::M2, pr.hole_comp);
    let engage = 4.0f64.min(plug_r - slide - pr.min_wall()).min(plug_r - 0.5);
    if engage < 1.5 {
        return Err(Failure::Input("body", format!("leaves the screws {} mm in the plug: a larger bore, or a thinner shaft", mm(engage.max(0.0)))));
    }
    // The drill goes through the skirt and the pipe's wall, the screw on into the plug: the longest
    // standard screw the hole takes from the skirt's outside, so its tip stops short of the
    // pilot's end, two lines clear of the shaft's hole, with 1.5 mm of thread in the plug.
    let depth = skirt_r - (plug_r - engage);
    let screw_len = m2_length(depth).unwrap_or(0.0);
    let thread_in = screw_len - (skirt_r - plug_r);
    if thread_in < 1.5 - 1e-9 {
        return Err(Failure::Input("body", format!("leaves an M2 screw {} mm of thread in the cap's plug, under 1.5: a larger bore, or a thinner shaft", mm(thread_in.max(0.0)))));
    }
    let drill = skirt_r - bore / 2.0 + 0.3;
    // The screws' holes stand 3.5 mm in from the pipe's end; a hole's teardrop reaches `top` over
    // its centre as it prints.
    let top = crate::kit::teardrop_top(pilot / 2.0, Tip::Pointed, pr.layer / 2.0);
    // Below its centre a hole reaches the pilot's radius in the plug, or the drilled hole's in the
    // pipe, whichever is larger: the ring must not be pushed into either. Above, the teardrop's
    // tip, or the drilled hole.
    let below = (pilot / 2.0).max(M2_DRILL / 2.0);
    let above = top.max(M2_DRILL / 2.0);
    let edge = 3.5;
    // The upper cap, its wet end on the bed: a 45° hollow up from it, the ring's groove over the
    // hollow's top, the screws over the groove's roof, the pipe's end and the head. The slot the
    // pipe's wall goes into is roofed by a 45° cone rising from the bore outward (a flat ring
    // round the plug would print as a bridge as long as the ring's chord, 10 mm on conduit 16),
    // the pipe's end against its foot, and the head 1.6 mm over its top.
    let hollow_r = plug_r - 3.0 * line;
    let hollow_top = (pr.bridge / 2.0).min(hollow_r - 0.5).max(0.5);
    let up_hollow = c + hollow_r - hollow_top;
    let up_groove = ctx.layers(up_hollow);
    let roof = up_groove + width + (plug_r - seat_r);
    let up_screws = ctx.layers(roof + 0.8 + below);
    let up_roof = up_screws + edge;
    let up_top = ctx.layers(up_roof + (skirt_in - bore / 2.0) + 1.6);
    // The lower cap, its outer face on the bed: a floor under the pipe's end, the screws, the two
    // grooves in the same layers over them, and the wet face.
    let low_floor = ctx.layers(1.6);
    let low_screws = ctx.layers(low_floor + edge);
    let low_skirt = low_screws + above + 1.2;
    let low_groove = ctx.layers(low_screws + above + 0.8);
    let seal_roof = low_groove + seal_width + (seal_r - slide);
    let low_wet = ctx.layers((low_groove + width + (plug_r - seat_r)).max(seal_roof) + 0.8);
    let hollow = [[0.0, 0.0], [hollow_r, 0.0], [hollow_r, c], [hollow_top, up_hollow], [0.0, up_hollow]];
    // The gauge: five steps 0.2 apart about the bore, the largest at the foot.
    let gauge = [bore - 0.4, bore - 0.2, bore, bore + 0.2, bore + 0.4];
    Ok(PipeBody {
        key: size.key,
        what,
        od,
        bore,
        length: 0.0,
        ring,
        seal,
        plug_r,
        skirt_in,
        skirt_r,
        sleeve_in,
        seat_r,
        width,
        seal_r,
        seal_width,
        pilot,
        engage,
        screw_len,
        thread_in,
        band: [BAND, BAND],
        drill,
        hollow_r,
        hollow_top,
        up_hollow,
        up_groove,
        up_screws,
        up_roof,
        up_top,
        low_floor,
        low_screws,
        low_skirt,
        low_groove,
        low_wet,
        hollow_mm3: revolved(&hollow),
        air_mm3: 0.0,
        air_len: 0.0,
        fill_depth: 0.0,
        pressure: (0.0, 0.0),
        sleeve_len: 0.0,
        gauge,
        z_low: 0.0,
        z_up: 0.0,
    })
}

impl PipeBody {
    /// The air the shock keeps over the oil for a `stroke` on a shaft `d` across: twice the shaft's
    /// volume through the stroke, or what the upper cap squeezes as it goes home past its screws'
    /// holes, whichever is more; the pipe's length of it under the cap, past the cap's hollow.
    fn air(&self, d: f64, stroke: f64) -> (f64, f64) {
        let area = PI * self.bore * self.bore / 4.0;
        let air = (2.0 * PI * d * d / 4.0 * stroke).max(area * self.squeezed());
        (air, ((air - self.hollow_mm3) / area).max(0.0))
    }

    /// How far the upper cap goes once its ring has passed its screws' holes in the pipe: from the
    /// ring's middle to the hole's foot.
    fn squeezed(&self) -> f64 {
        let ring = self.up_groove + self.ring.cord() / 2.0;
        (self.up_screws - 1.1 - ring).max(0.0)
    }
}

/// How far an end reaches past its mount: from the lower end's ball centre or eye axis to its
/// perch face, or from the cap's top to the upper ball centre or eye axis.
fn reach(end: &End, eye: &Eye, base: f64) -> f64 {
    match end {
        End::Eye => base + eye.outer + 0.5,
        End::Cup(cup) => base + cup.centre(),
    }
}

/// A ball cup for `ball` with `floor` under its seat, as the form asks.
fn cup_for(p: &Params, ctx: &Ctx, ball: &Ball, floor: f64) -> Result<Cup, Failure> {
    let fit = balljoint::seat_fit(p.choice("seat"), ctx);
    let cup = Cup::new(ball.diameter(), fit, balljoint::lip_of(p, ctx), Retainer::Snap { fingers: 4 }, floor, ctx.printer.hole_comp);
    check_cup(&cup, ball, ctx)?;
    Ok(cup)
}

pub fn plan(p: &Params, ctx: &Ctx) -> Result<Plan, Failure> {
    if p.choice("body") != "pipe" || p.choice("damper") != "oil" {
        return plan_with(p, ctx, None);
    }
    // A pipe to suit the scale: the nearest that builds. One refused for another input the user
    // gave is refused as it is. When none builds, the first refused for its length, which names a
    // length it builds in, or else the nearest's refusal.
    let mut refusals = Vec::new();
    for size in pipes_for_scale(ctx.scale) {
        match plan_with(p, ctx, Some(size)) {
            Ok(plan) => return Ok(plan),
            Err(Failure::Input(field, why)) if field == "body" || !p.given(field) => refusals.push((field, why)),
            Err(e) => return Err(e),
        }
    }
    let at = refusals.iter().position(|(field, _)| *field == "length").unwrap_or(0);
    let (field, why) = refusals.swap_remove(at);
    Err(Failure::Input(field, why))
}

/// The plan, a body "to suit the scale" being the pipe `suit`.
fn plan_with(p: &Params, ctx: &Ctx, suit: Option<PipeSize>) -> Result<Plan, Failure> {
    let pr = &ctx.printer;
    let damper = match p.choice("damper") {
        "oil" => Damper::Oil,
        "air" => Damper::Air,
        "none" => Damper::None,
        _ => Damper::Friction,
    };
    // From the scale, at least the 48 mm of a 1/24 crawler's shock, which a printed one's ends
    // and bore leave stroke in.
    let length = sized(p.num("length"), 95.0, 48.0, 1.0, ctx.scale);
    // A pipe for the body, with oil only: the one picked, or the one to suit the scale; its bore
    // as given, or the pipe's.
    let pipe_size = match p.choice("body") {
        "printed" => None,
        _ if damper != Damper::Oil => return Err(Failure::Input("body", format!("is a pipe, which only an oil shock takes: the oil damper, or a printed body for {}", damper.key()))),
        "pipe" => Some(suit.unwrap_or_else(|| pipe_for_scale(ctx.scale))),
        key => Some(PIPES.iter().copied().find(|s| s.key == key).unwrap_or_else(|| pipe_for_scale(ctx.scale))),
    };
    let bore = match pipe_size {
        Some(s) if p.num("bore") <= 0.0 => s.bore,
        _ => sized(p.num("bore"), 12.0, 8.0, 0.5, ctx.scale),
    };
    if bore < 6.0 {
        let what = if pipe_size.is_some() { "a pipe's bore" } else { "a printed bore" };
        return Err(Failure::Input("bore", format!("is {} mm: {what} under 6 mm leaves no room for a piston", mm(bore))));
    }
    if pipe_size.is_some() && p.choice("spring_print") == "in_place" && p.choice("spring") != "bought" {
        return Err(Failure::Input("spring_print", "is in place, round a printed body: with a pipe, print the spring on its own".into()));
    }
    let printed = p.choice("shaft") != "steel";
    let d = if printed { sized(p.num("shaft_diameter"), 4.0, 3.0, 0.5, ctx.scale) } else { sized(p.num("shaft_diameter"), 3.0, 2.0, 0.5, ctx.scale) };
    if printed && d < 3.0 {
        return Err(Failure::Input("shaft_diameter", format!("is {} mm: a printed shaft under 3 mm is weak across its layers; use a steel rod", mm(d))));
    }
    if damper.sealed() && printed {
        return Err(Failure::Input("shaft", format!("is printed, and {} needs an O-ring to seal on a round steel rod: a steel rod, or friction", damper.key())));
    }
    if d > 0.5 * bore {
        return Err(Failure::Input("shaft_diameter", format!("is {} mm, over half the {} mm bore: the piston needs room round it", mm(d), mm(bore))));
    }
    let shaft = Shaft { printed, diameter: d };
    let line = pr.line;
    let wall = (3.0 * line).max(1.5);
    let bore_drawn = ctx.hole(bore);
    // A pipe's thread is on the sleeve over it, as wide as the caps' skirts.
    let mut pipe = match pipe_size {
        Some(size) => Some(pipe_of(p, ctx, size, &shaft)?),
        None => None,
    };
    let body_r = pipe.as_ref().map_or(bore_drawn / 2.0 + wall, |b| b.skirt_r);
    let pitch = ctx.scale.size(2.0, 1.5, 0.25);
    let thread = Thread { pitch, base: 0.7 * pitch, height: 0.35 * pitch, clearance: (pr.hole_comp + pr.fit_sliding) / 2.0 };
    let cap_in = body_r + thread.clearance;
    if thread.groove_width(body_r, cap_in) >= 0.98 * pitch {
        return Err(Failure::Input("bore", "leaves the cap's thread no room between its turns at this scale: a larger scale".into()));
    }
    let cap_out = thread.apex(body_r) + wall.max(1.6);
    let skirt = ctx.layers(3.0 * pitch);
    let cone_top = (pr.bridge / 2.0).min(cap_in - 1.0).max(0.5);
    let roof = ctx.layers(1.6);
    let cap_top = skirt + (cap_in - cone_top) + roof;

    // The ends.
    let ball = if p.choice("upper_end") == "cup" || p.choice("lower_end") == "cup" { Some(ball_of(p, ctx)?) } else { None };
    let eye = Eye::for_m3(ctx);
    // The lower end: the shaft's hole from its perch face, held snug (a printed D) or pressed (a
    // steel rod), ending in a 90° cone, then a floor under its cup or its eye.
    let hold = if printed { pr.hole_comp + pr.fit_snug } else { pr.hole_comp + pr.fit_press };
    let hole_r = d / 2.0 + hold / 2.0;
    let hole_depth = ctx.layers((1.2 * d).max(3.0));
    let over_hole = hole_depth + hole_r + 1.0;
    let lower = if p.choice("lower_end") == "cup" {
        End::Cup(cup_for(p, ctx, ball.as_ref().expect("a ball for a cup"), over_hole)?)
    } else {
        End::Eye
    };
    let upper = if p.choice("upper_end") == "cup" { End::Cup(cup_for(p, ctx, ball.as_ref().expect("a ball for a cup"), ctx.layers(1.2))?) } else { End::Eye };
    let z_end = match lower {
        End::Eye => over_hole + eye.hole / 2.0,
        End::Cup(cup) => cup.centre(),
    };
    let stem_r = match lower {
        End::Cup(cup) => cup.outer(),
        End::Eye => hole_r + 1.6,
    };
    let upper_reach = reach(&upper, &eye, 0.0);

    // The floor: a guide for the shaft, and for oil and air an O-ring's groove with a 45° roof.
    let slide = shaft_slide(&shaft, ctx) / 2.0;
    let mut floor = ctx.layers((1.2 * d).max(3.6));
    // A pipe's lower cap is its floor, and seals the shaft itself.
    let seal = if let Some(b) = &pipe {
        floor = b.low_wet;
        None
    } else if damper.sealed() {
        let cs = if d >= 4.0 { 1.5 } else { 1.0 };
        let outer = d / 2.0 + 0.8 * cs + pr.hole_comp / 2.0;
        let width = 1.4 * cs + pr.hole_comp;
        let from = ctx.layers(1.2);
        floor = floor.max(ctx.layers(from + width + (outer - slide) + 1.2));
        Some((cs, outer, width, from))
    } else {
        None
    };
    // The piston: an O-ring in a groove whose roof leans 45° (friction and air), holes for the
    // oil, or vents.
    let ring_cs = if bore >= 16.0 {
        2.0
    } else if bore >= 9.0 {
        1.5
    } else {
        1.0
    };
    let (piston_r, piston_ring) = if damper.ringed() {
        // The O-ring stands 20 % proud of the groove's bottom, so the bore squeezes it.
        let bottom = bore / 2.0 - 0.8 * ring_cs;
        ((bore - pr.fit_loose) / 2.0, Some((ring_cs, bottom, 1.4 * ring_cs, ctx.layers(0.6))))
    } else {
        let fit = if damper == Damper::Oil { pr.fit_sliding } else { pr.fit_loose };
        ((bore - fit) / 2.0, None)
    };
    let mut piston_t = ctx.layers((0.3 * bore).max(2.4));
    if let Some((_, bottom, width, from)) = piston_ring {
        piston_t = piston_t.max(ctx.layers(from + width + (piston_r - bottom) + 0.6));
        if bottom - hole_r < pr.min_wall() - 1e-9 {
            return Err(Failure::Input("bore", format!("is {} mm: the piston's O-ring groove leaves too thin a wall round the {} mm shaft; a larger bore, a thinner shaft, or oil", mm(bore), mm(d))));
        }
    }
    let piston_holes = match damper {
        Damper::Oil => {
            let n = p.int("piston_holes");
            // Between the shaft's hole and the rim, two lines of wall either side.
            let room = piston_r - hole_r - 2.0 * pr.min_wall();
            let nominal = match p.num("piston_hole") {
                given if given > 0.0 => given,
                _ => ((1.4 * bore / 12.0).min(room - pr.hole_comp) * 10.0).floor() / 10.0,
            };
            let hole = ctx.hole(nominal);
            let at = (hole_r + piston_r) / 2.0;
            if nominal < 0.6 || hole > room + 1e-9 {
                return Err(Failure::Input("piston_hole", format!("is {} mm: the piston has {} mm for a hole between its bore and its rim", mm(nominal), mm(room - pr.hole_comp))));
            }
            if f64::from(n) * (hole + 0.8) > 2.0 * PI * at {
                return Err(Failure::Input("piston_holes", format!("puts {n} holes of {} mm too close round the piston: fewer, or smaller", mm(hole))));
            }
            Some((n, hole, at))
        }
        Damper::None => {
            // Two vents between the shaft's hole and the rim, two lines of wall either side as the
            // oil's holes keep: 0.6 of the room there, in tenths, a millimetre at least. A piston
            // too small for that has none, and the air passes round its loose fit.
            let room = piston_r - hole_r - 2.0 * pr.min_wall();
            let hole = ((0.6 * (piston_r - hole_r)).min(room) * 10.0 + 1e-9).floor() / 10.0;
            (hole >= 1.0 - 1e-9).then_some((2, hole, (hole_r + piston_r) / 2.0))
        }
        _ => None,
    };

    // Along the axis: the lower end, the shaft showing the stroke and a millimetre more, the body,
    // the cap and the upper end. The stroke is what the length leaves the body, which holds the
    // floor, the piston and the stroke.
    let bump = 1.0;
    // A pipe: the lower cap, the piston's travel and its air, the upper cap; its caps' skirts and
    // the pipe's ends overlap, so only what the length leaves past them strokes. The air grows
    // with the stroke ([`PipeBody::air`]), past what the upper cap's hollow holds.
    let (skirt, cap_top) = match &pipe {
        Some(b) => (0.0, b.up_top),
        None => (skirt, cap_top),
    };
    let fixed = z_end + bump + (cap_top - skirt) + upper_reach;
    let inside = floor + bump + piston_t + 1.0;
    let air_len = |s: f64| pipe.as_ref().map_or(0.0, |b| b.air(d, s).1);
    let fits = |s: f64| fixed + inside + 2.0 * s + air_len(s) <= length + 1e-9;
    let mut most = (((length - fixed - inside) / 2.0).max(0.0) * 2.0).floor() / 2.0;
    while most > 0.0 && !fits(most) {
        most -= 0.5;
    }
    let stroke = if p.num("stroke") > 0.0 { p.num("stroke") } else { (((0.31 * length) * 2.0).round() / 2.0).min(most) };
    if p.num("stroke") <= 0.0 && stroke < 0.2 * length - 1e-9 {
        let mut least = ((fixed + inside) / 0.6).ceil();
        while fixed + inside + 0.4 * least + air_len(0.2 * least) > least + 1e-9 {
            least += 1.0;
        }
        let what = pipe.as_ref().map_or("this bore".to_string(), |b| format!("a {} mm pipe's caps", mm(b.od)));
        return Err(Failure::Input("length", format!("is {} mm: with these ends and {what} a shock strokes a fifth of its length from {} mm", mm(length), mm(least))));
    }
    let ratio = stroke / length;
    if !(0.2 - 1e-9..=0.4 + 1e-9).contains(&ratio) {
        return Err(Failure::Input("stroke", format!("is {} mm, {:.2} of the length: a shock's stroke is 0.2 to 0.4 of it, {} to {} mm", mm(stroke), ratio, mm(0.2 * length), mm(0.4 * length))));
    }
    if stroke > most + 1e-9 {
        return Err(Failure::Input("stroke", format!("is {} mm: a {} mm shock with these ends and this bore strokes {} mm at most", mm(stroke), mm(length), mm(most))));
    }
    let collar_t = ctx.layers((2.0 * pitch).max(4.0));
    let wanted = ctx.scale.size(8.0, 3.0, 0.5);
    let (body_len, adjust, thread_from, z_body, z_top, shaft_len) = match pipe.as_mut() {
        None => {
            let body_len = length - fixed - stroke;
            let adjust = wanted.min(body_len - skirt - collar_t - 1.5);
            if adjust < 1.0 {
                return Err(Failure::Input("length", format!("is {} mm: the body is too short for the cap's and the collar's thread", mm(length))));
            }
            let z_body = z_end + stroke + bump;
            (body_len, adjust, body_len - (skirt + collar_t + adjust + 1.0), z_body, z_body + body_len, (z_body + floor + bump + piston_t) - (z_end - hole_depth))
        }
        Some(b) => {
            // The lower cap's outer face where the printed body's foot would be; the upper cap's
            // wet end over the piston's travel and the air, and over what a shorter stroke than
            // the length allows leaves, which the oil fills. The sleeve hangs from the upper cap's
            // skirt down the bare pipe, clear of the lower cap's skirt.
            b.z_low = z_end + stroke + bump;
            let (air, air_len) = b.air(d, stroke);
            b.z_up = length - upper_reach - cap_top;
            b.length = (b.z_up + b.up_roof) - (b.z_low + b.low_floor);
            let area = PI * bore * bore / 4.0;
            b.air_mm3 = air;
            b.air_len = air_len;
            b.fill_depth = b.up_roof + (air - b.hollow_mm3).max(0.0) / area;
            // Squeezed as the cap goes home, then by the shaft through the stroke.
            let home = 1.0 + area * b.squeezed() / air;
            let shaft_in = PI * d * d / 4.0 * stroke;
            b.pressure = (home - 1.0, home * air / (air - shaft_in) - 1.0);
            let room = b.z_up - (b.z_low + b.low_skirt) - 1.0;
            let adjust = wanted.min(room - collar_t - 1.5);
            if adjust < 1.0 {
                return Err(Failure::Input("length", format!("is {} mm: the pipe between its caps is too short for the collar's sleeve", mm(length))));
            }
            b.sleeve_len = collar_t + adjust + 1.5;
            let z_body = b.z_up - b.sleeve_len;
            (b.length, adjust, ctx.bed_chamfer() + 0.1, z_body, b.z_up, (b.z_low + floor + bump + piston_t) - (z_end - hole_depth))
        }
    };
    let thread_len = (z_top - z_body) - thread_from;
    let thread_turns = (thread_len - 0.5 - thread.base) / pitch;
    let collar_z = z_top - skirt - 0.5 - collar_t;

    let corner = corner_of(p, ctx);
    let heads = pipe.as_ref().map(|b| b.skirt_r + M2_HEAD);
    let spring = spring_of(p, ctx, &thread, body_r, heads, z_end, collar_z, adjust, stroke, corner)?;
    let perch_r = (spring.outer + 1.0).max(stem_r + 1.0);
    let collar_r = (spring.outer + 1.0).max(cap_out);
    let collar_z = z_end + spring.installed;
    Ok(Plan {
        damper,
        oil_cap: if p.choice("oil_cap") == "emulsion" { OilCap::Emulsion } else { OilCap::Bladder },
        length,
        stroke,
        bore,
        bore_drawn,
        shaft,
        body_r,
        floor,
        body_len,
        thread,
        thread_from,
        thread_turns,
        seal,
        piston_r,
        piston_t,
        piston_ring,
        piston_holes,
        cap_in,
        cap_out,
        skirt,
        cone_top,
        cap_top,
        collar_r,
        collar_t,
        collar_z,
        collar_down: collar_z - (z_top - skirt - 0.5 - collar_t - adjust),
        upper,
        lower,
        eye,
        ball,
        perch_r,
        perch_t: ctx.layers(2.0),
        hole_depth,
        hole_r,
        stem_r,
        z_end,
        z_body,
        z_top,
        shaft_len,
        spring,
        corner,
        pipe,
    })
}

/// The hole a shaft slides through, as drawn: its diameter with the sliding fit.
fn shaft_slide(shaft: &Shaft, ctx: &Ctx) -> f64 {
    ctx.hole(shaft.diameter + ctx.printer.fit_sliding)
}

/// The spring the form asks for, between the lower end's perch at `z_end` and the collar, which
/// sits at `top` at most and screws `adjust` lower. A printed spring's coils and wire, unless they
/// are given, carry the `corner` a third of the way into the stroke ([`SAG`]).
#[allow(clippy::too_many_arguments)]
fn spring_of(p: &Params, ctx: &Ctx, thread: &Thread, body_r: f64, heads: Option<f64>, z_end: f64, top: f64, adjust: f64, stroke: f64, corner: Option<Corner>) -> Result<Spring, Failure> {
    let pr = &ctx.printer;
    let wanted = stroke * p.num("preload") / 100.0;
    // What the spring's inside clears: the thread's crest, and on a pipe the lower cap's screw
    // heads (`heads`: how far out they reach), which it slides past through the stroke.
    let crest = body_r + thread.height;
    let clear = heads.map_or(crest, |h| crest.max(h));
    // At most the collar at its highest; screwed down, the spring is shorter.
    let longest = top - z_end;
    let shortest = longest - adjust;
    let bought = p.choice("spring") == "bought";
    // The thickest wire that leaves each of n coils half a millimetre (or a tenth of the wire) at
    // full stroke: (n + 1) w + n · gap ≤ the fitted length less the stroke.
    let fits = |n: f64| {
        let w = (longest - stroke - 0.5 * n) / (n + 1.0);
        let w = if w > 5.0 { (longest - stroke) / (1.1 * n + 1.0) } else { w };
        (w * 10.0).floor() / 10.0
    };
    let given = match p.int("coils") {
        0 => None,
        n if n < 3 => return Err(Failure::Input("coils", format!("is {n}: a spring needs 3 coils or more"))),
        n => Some(f64::from(n)),
    };
    let lines = 3.0 * pr.line;
    // Each coil keeps a gap at full stroke: half a millimetre, or a tenth of the wire.
    let spring = if bought {
        let n = given.unwrap_or(8.0);
        let wire = sized(p.num("spring_wire"), 1.2, 0.5, 0.1, ctx.scale);
        let inner = clear + 0.5;
        let od = if p.num("spring_od") > 0.0 { p.num("spring_od") } else { (2.0 * (inner + wire)).ceil() };
        if od / 2.0 - wire < crest + 0.2 {
            return Err(Failure::Input("spring_od", format!("is {} mm: its inside, {} mm, must clear the body's thread, {} mm across", mm(od), mm(od - 2.0 * wire), mm(2.0 * crest))));
        }
        if let Some(h) = heads.filter(|h| od / 2.0 - wire < h + 0.5 - 1e-9) {
            return Err(Failure::Input("spring_od", format!("is {} mm: its inside, {} mm, must clear the lower cap's screw heads, {} mm across, by half a millimetre", mm(od), mm(od - 2.0 * wire), mm(2.0 * h))));
        }
        let free = if p.num("spring_length") > 0.0 { p.num("spring_length") } else { longest + wanted };
        // The collar goes where it gives the preload asked, within its thread.
        let installed = (free - wanted).clamp(shortest, longest);
        let preload = free - installed;
        if preload < 0.0 {
            return Err(Failure::Input("spring_length", format!("is {} mm: the spring would be loose with the collar screwed down; {} mm or more", mm(free), mm(shortest))));
        }
        let coil = Coil::bought(wire, n, free);
        let mean = od / 2.0 - wire / 2.0;
        Spring { printed: false, in_place: false, plastic: None, wire, coil, mean, inner: od / 2.0 - wire, outer: od / 2.0, rate: p.num("spring_rate"), installed, preload }
    } else {
        let in_place = p.choice("spring_print") == "in_place";
        let inner = clear + if in_place { pr.gap } else { 1.0 };
        let plastic = match p.choice("spring_material") {
            "auto" => spring::plastic(&pr.material),
            key => spring::plastic(key),
        };
        // The rate of n coils of a diamond wire w across, round the body.
        let rate = |w: f64, n: f64| spring::diamond_rate(plastic.shear, w, 2.0 * inner + w, n);
        // The coils it may have: those given, or six down to three.
        let counts = given.map_or(vec![6.0, 5.0, 4.0, 3.0], |n| vec![n]);
        let typed = p.num("wire") > 0.0;
        // The thinnest wire in tenths, from three printed lines up to `most`, that makes n coils
        // as stiff as `k`; `most` when none does.
        let thinnest = |n: f64, most: f64, k: f64| {
            let mut w = (lines * 10.0 - 1e-9).ceil() / 10.0;
            while w < most - 1e-9 && rate(w, n) < k {
                w = ((w * 10.0).round() + 1.0) / 10.0;
            }
            w.min(most)
        };
        // The corner's load at the shock, carried a third of the way into the stroke past the
        // preload: the rate it asks for.
        let (n, wire) = match (corner.map(|c| c.load / (wanted + SAG * stroke)), typed) {
            (Some(k), false) => {
                // The most coils whose thickest wire carries the corner, and the thinnest wire that
                // does it; when none can, the stiffest spring there is room for.
                let options: Vec<(f64, f64)> = counts.iter().map(|&n| (n, fits(n))).filter(|o| o.1 >= lines).collect();
                match options.iter().find(|o| rate(o.1, o.0) >= k) {
                    Some(&(n, most)) => (n, thinnest(n, most, k)),
                    None => options.iter().copied().max_by(|a, b| rate(a.1, a.0).total_cmp(&rate(b.1, b.0))).unwrap_or_else(|| (counts[counts.len() - 1], fits(counts[counts.len() - 1]))),
                }
            }
            (Some(k), true) => {
                // The wire given: the most coils it carries the corner with and leaves room for,
                // else the fewest it leaves room for.
                let w = p.num("wire");
                let roomy: Vec<f64> = counts.iter().copied().filter(|&n| fits(n) >= w - 1e-9).collect();
                (roomy.iter().copied().find(|&n| rate(w, n) >= k).or(roomy.last().copied()).unwrap_or(counts[0]), w)
            }
            (None, _) => {
                // No corner to carry: six coils, or fewer where six leave the wire under three
                // printed lines, of the wire given or the scale's (4 at 1/10), no thicker than fits.
                let n = given.unwrap_or_else(|| [6.0, 5.0, 4.0, 3.0].into_iter().find(|&n| fits(n) >= lines).unwrap_or(3.0));
                (n, if typed { p.num("wire") } else { sized(0.0, 4.0, 1.2, 0.1, ctx.scale).min(fits(n)) })
            }
        };
        if !typed && wire < lines {
            return Err(Failure::Input("coils", format!("leaves room for a wire of {} mm at most, under three printed lines: fewer coils, or a longer shock", mm(wire.max(0.0)))));
        }
        if wire < lines {
            return Err(Failure::Input("wire", format!("is {} mm: the diamond needs three printed lines across, {} mm", mm(wire), mm(lines))));
        }
        let free = longest + wanted;
        let coil = Coil::printed(wire, n, free);
        let mean = inner + wire / 2.0;
        Spring { printed: true, in_place, plastic: Some(plastic), wire, coil, mean, inner, outer: inner + wire, rate: rate(wire, n), installed: longest, preload: wanted }
    };
    let n = spring.coil.coils;
    let margin = n * (0.5f64).max(0.1 * spring.wire);
    let needs = spring.preload + stroke + margin;
    if spring.coil.to_solid() < needs - 1e-9 {
        let field = if spring.printed { "coils" } else { "spring_length" };
        return Err(Failure::Input(field, format!("leaves the spring solid {} mm before the shock's stroke ends: fewer coils, a thinner wire, or less preload", mm(needs - spring.coil.to_solid()))));
    }
    Ok(spring)
}

/// How far from its axis the shock the form makes by default reaches, at the design's scale and
/// with its printer: what a tower's standoffs hold its shocks clear of the plate by.
pub fn default_widest(ctx: &Ctx) -> Result<f64, Failure> {
    let (e, values) = (entry(), json!({}));
    Ok(plan(&Params::check(&e, &values)?, ctx)?.widest())
}

impl Plan {
    /// The installed length of the spring and of the shock, extended and compressed.
    pub fn lengths(&self) -> ([f64; 2], [f64; 2]) {
        ([self.length, self.length - self.stroke], [self.spring.installed, self.spring.installed - self.stroke])
    }

    /// How far the shock reaches from its axis at most: its collar, its spring, the lower end's
    /// perch, the cap, the body or an end.
    pub fn widest(&self) -> f64 {
        let end = |e: &End| match e {
            End::Cup(cup) => cup.outer(),
            End::Eye => self.eye.outer,
        };
        [self.cap_out, self.collar_r, self.perch_r, self.spring.outer, self.body_r, end(&self.upper), end(&self.lower)].into_iter().fold(0.0, f64::max)
    }

    /// The cap's foot on the shock.
    fn z_cap(&self) -> f64 {
        self.z_top - self.skirt
    }

    /// The upper mount on the shock: the eye's axis or the cup's ball centre.
    fn z_upper(&self) -> f64 {
        self.z_cap() + self.cap_top + reach(&self.upper, &self.eye, 0.0)
    }

    /// The piston's foot on the shock, extended: a millimetre over the floor, or the lower cap.
    fn z_piston(&self) -> f64 {
        self.pipe.as_ref().map_or(self.z_body, |b| b.z_low) + self.floor + 1.0
    }

    /// The angle a nut's groove starts at, so that it runs in the body's ridge where the nut sits:
    /// the groove's helix through `z` (on the shock) where the ridge's is.
    fn phase(&self, z: f64) -> f64 {
        let ridge = self.z_body + self.thread_from + self.thread.base / 2.0;
        2.0 * PI * ((z - ridge) / self.thread.pitch).rem_euclid(1.0)
    }
}

/// The stems of the run's parts.
struct Stems {
    body: String,
    cap: String,
    collar: String,
    piston: String,
    shaft: String,
    end: String,
    spring: String,
    coils: String,
    /// A pipe body's: the lower cap, the sleeve, the pipe, its rings, the shaft's ring, the gauge.
    pipe: Option<[String; 6]>,
}

fn stems(plan: &Plan) -> Stems {
    let l = mm(plan.length);
    let s = &plan.spring;
    let spring = format!("Spring {} x {}", mm(2.0 * s.outer), mm(s.coil.free));
    let ring = |g: &Gland| format!("O-ring {} x {}", mm(g.ring.id), mm(g.ring.cord));
    let pipe = plan.pipe.as_ref().map(|b| {
        let (caps, mut shaft) = (ring(&b.ring), ring(&b.seal));
        if shaft == caps {
            shaft.push_str(" shaft");
        }
        [
            format!("Shock lower cap {l}"),
            format!("Shock sleeve {l}"),
            format!("Pipe {} x {} x {} (reference)", mm(b.od), mm(b.bore), mm(b.length)),
            format!("{caps} (reference)"),
            format!("{shaft} (reference)"),
            format!("Pipe gauge {}", mm(b.bore)),
        ]
    });
    Stems {
        pipe,
        body: format!("Shock body {l}"),
        cap: format!("Shock cap {l}"),
        collar: format!("Shock collar {l}"),
        piston: format!("Shock piston {l}"),
        shaft: if plan.shaft.printed { format!("Shock shaft {} x {}", mm(plan.shaft.diameter), mm(plan.shaft_len)) } else { format!("Steel rod {} x {} (reference)", mm(plan.shaft.diameter), mm(plan.shaft_len)) },
        end: format!("Shock end {l}"),
        coils: format!("{spring} (reference)"),
        spring,
    }
}

/// Builds the body standing on its floor: the tube, its bore, the shaft's hole and seal in the
/// floor, and the thread's ridge on its top. Returns its index.
fn build_body(run: &mut Run, ctx: &Ctx, plan: &Plan, stem: &str) -> Result<usize, Failure> {
    let (index, name) = run.part(stem)?;
    let hand = Hand::DRAWN;
    let c = ctx.bed_chamfer();
    let (ro, len) = (plan.body_r, plan.body_len);
    revolve(run, &name, "tube", hand, [0.0, 0.0], &[polygon(&[[0.0, 0.0], [ro - c, 0.0], [ro, c], [ro, len], [0.0, len]])], Op::New)?;
    extrude(run, &name, "bore", hand, Plane::Across(plan.floor), &[circle([0.0, 0.0], plan.bore_drawn / 2.0)], 0.0, len - plan.floor + 0.5, Op::Cut, json!({}))?;
    let slide = shaft_slide(&plan.shaft, ctx);
    extrude(run, &name, "shaft hole", hand, Plane::Across(-0.5), &plan.shaft.hole(slide - plan.shaft.diameter, false), 0.0, plan.floor + 1.0, Op::Cut, json!({}))?;
    // The hole's mouth on the bed, chamfered; and the seal's groove, its floor flat and its roof
    // leaning 45° back to the hole.
    let r = slide / 2.0;
    let mut mouth = vec![[0.0, -0.5], [r + c + 0.5, -0.5], [r, c], [0.0, c]];
    if let Some((_, outer, width, from)) = plan.seal {
        let roof = from + width + (outer - r);
        mouth = vec![[0.0, -0.5], [r + c + 0.5, -0.5], [r, c], [r, from], [outer, from], [outer, from + width], [r, roof], [0.0, roof]];
    }
    revolve(run, &name, "mouth", hand, [0.0, 0.0], &[polygon(&mouth)], Op::Cut)?;
    // The thread's ridge, from its start up to half a millimetre under the top.
    let z = plan.thread_from + plan.thread.base / 2.0;
    let sketch = run.sketch(&Sketch::of(format!("{name} thread section"), Plane::Axial, &[plan.thread.ridge(ro, z)]))?;
    let body = run.body();
    run.feature("solid.coil", json!({"sketch": sketch, "pitch": round(plan.thread.pitch), "revolutions": milli(plan.thread_turns), "operation": "join", "targets": [body], "name": format!("{name} thread")}))?;
    // On the floor's underside, between the hole's mouth and the foot's chamfer.
    run.print_face([round((slide / 2.0 + c + ro - c) / 2.0), 0.0, 0.0])?;
    run.layers(ctx.grain("standing on its floor").load(grain::hoop("the bore", grain::Z)).load(grain::thread("the thread on its top", grain::Z)).load(grain::press("the tube", grain::Z)));
    Ok(index)
}

/// Cuts a nut's groove: the thread's groove through a part whose bore is `bore`, from `from` up
/// `turns` turns, starting at `phase` round its axis.
fn groove(run: &mut Run, name: &str, plan: &Plan, bore: f64, from: f64, turns: f64, phase: f64) -> Result<(), Failure> {
    let section = plan.thread.groove(plan.body_r, bore, from);
    let sketch = run.sketch(&Sketch::of(format!("{name} groove section"), Plane::AxialAt(phase), &[section]))?;
    let body = run.body();
    run.feature("solid.coil", json!({"sketch": sketch, "pitch": round(plan.thread.pitch), "revolutions": milli(turns), "operation": "cut", "targets": [body], "name": format!("{name} groove")}))?;
    Ok(())
}

/// Builds the cap standing on its skirt: the skirt with its thread's groove, a 45° cone under its
/// roof, a vent or a bleed screw's pilot, and the upper end on top. Returns its index.
fn build_cap(run: &mut Run, ctx: &Ctx, plan: &Plan, stem: &str) -> Result<usize, Failure> {
    let pr = &ctx.printer;
    let (index, name) = run.part(stem)?;
    let hand = Hand::DRAWN;
    let c = ctx.bed_chamfer();
    let (ro, ri, skirt, top) = (plan.cap_out, plan.cap_in, plan.skirt, plan.cap_top);
    revolve(run, &name, "shell", hand, [0.0, 0.0], &[polygon(&[[0.0, 0.0], [ro - c, 0.0], [ro, c], [ro, top], [0.0, top]])], Op::New)?;
    let apex = skirt + ri - plan.cone_top;
    revolve(run, &name, "inside", hand, [0.0, 0.0], &[polygon(&[[0.0, -0.5], [ri, -0.5], [ri, skirt], [plan.cone_top, apex], [0.0, apex]])], Op::Cut)?;
    // The groove runs out of the skirt's foot and up past the ridge's end, into the cone's foot.
    let half = plan.thread.groove_width(plan.body_r, ri) / 2.0;
    let from = -plan.thread.pitch;
    let turns = (skirt + 0.3 - half - from) / plan.thread.pitch;
    groove(run, &name, plan, ri, from, turns, plan.phase(plan.z_cap() + from))?;
    // A vent, or a bleed screw's pilot, through the cone and the roof, clear of the upper end.
    let vent = match plan.damper {
        Damper::Air => None,
        Damper::Oil if plan.oil_cap_emulsion() => Some(crate::parts::pilot(Size::M2, pr.hole_comp)),
        _ => Some(ctx.hole(1.2)),
    };
    if let Some(v) = vent {
        let r = ((plan.bore_drawn / 2.0 + ri) / 2.0).min(ri - v / 2.0 - 0.3);
        extrude(run, &name, "vent", hand, Plane::Across(skirt), &[circle([0.0, round(r)], v / 2.0)], 0.0, top - skirt + 0.5, Op::Cut, json!({}))?;
    }
    upper_end(run, &name, ctx, plan, top)?;
    let rg = plan.thread.apex(plan.body_r);
    run.print_face([round((rg + ro - c) / 2.0), 0.0, 0.0])?;
    run.layers(end_loads(ctx.grain("standing on its skirt").load(grain::thread("the skirt's thread", grain::Z)), &plan.upper));
    Ok(index)
}

/// The upper end on the cap's top at `top`: an eye across X, or a cup opening up.
fn upper_end(run: &mut Run, name: &str, ctx: &Ctx, plan: &Plan, top: f64) -> Result<(), Failure> {
    let hand = Hand::DRAWN;
    match plan.upper {
        End::Eye => eye(run, name, ctx, &plan.eye, top - 0.01, top + plan.eye.outer + 0.5),
        End::Cup(cup) => {
            let base = top - 0.01;
            revolve(run, name, "cup", hand, [0.0, 0.0], &[polygon(&[[0.0, base], [cup.outer(), base], [cup.outer(), top + cup.height], [0.0, top + cup.height]])], Op::Join)?;
            cup_cavity(run, name, ctx, &cup, top)
        }
    }
}

/// An eye standing on `base`, its hole's axis along X at `axis`: an arch over straight sides, and
/// the hole a teardrop pointing up as it prints.
fn eye(run: &mut Run, name: &str, ctx: &Ctx, eye: &Eye, base: f64, axis: f64) -> Result<(), Failure> {
    let hand = Hand::DRAWN;
    let w = eye.width / 2.0;
    let plane = |x: f64| Plane::Custom { origin: [round(x), 0.0, 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] };
    let ring = moved(&arch(0.0, eye.outer, axis - base), Move::at(0.0, [0.0, round(base)]));
    extrude(run, name, "eye", hand, plane(-w), &ring, 0.0, eye.width, Op::Join, json!({}))?;
    let r = eye.hole / 2.0;
    let drop = moved(&teardrop(r, if r < 2.5 { Tip::Pointed } else { Tip::Truncated }, ctx.printer.layer / 2.0), Move::at(0.0, [0.0, round(axis)]));
    extrude(run, name, "eye hole", hand, plane(-w - 0.5), &drop, 0.0, eye.width + 1.0, Op::Cut, json!({}))
}

/// A cup's seat, lip and mouth, and its fingers' slots, in a cup whose own foot is at `base`.
fn cup_cavity(run: &mut Run, name: &str, ctx: &Ctx, cup: &Cup, base: f64) -> Result<(), Failure> {
    let hand = Hand::DRAWN;
    revolve(run, name, "seat", hand, [0.0, 0.0], &moved(&cup.cavity(ctx.printer.line), Move::at(0.0, [0.0, base])), Op::Cut)?;
    let slots = cup.slots(PI / 4.0, crate::parts::finger_slot(ctx.printer.line));
    let from = base + cup.centre();
    extrude(run, name, "fingers", hand, Plane::Across(from), &slots, 0.0, base + cup.height - from + 0.5, Op::Cut, json!({}))
}

/// How far the collar's countersink leans from upright (degrees): well inside the overhang limit,
/// so that its facets, cut from a cone and the thread's groove, lean within it too (at 45° they
/// lean up to 51°).
const COUNTERSINK: f64 = 35.0;

/// Builds the collar lying flat: a ring with the thread's groove right through, its bore
/// countersunk on the bed out to the groove's reach, leaning [`COUNTERSINK`] from upright. Returns
/// its index.
///
/// The countersink is the thread's lead-in, and the bed chamfer of its bore: where the groove runs
/// out of the bed face, the turn under it would otherwise end in a wedge 0.3 mm thick, cut off by
/// a 0.4 mm chamfer, too thin to print (the print check's wall of 0.41 mm on the collar).
fn build_collar(run: &mut Run, ctx: &Ctx, plan: &Plan, stem: &str) -> Result<usize, Failure> {
    let (index, name) = run.part(stem)?;
    let c = ctx.bed_chamfer();
    let (ro, ri, t) = (plan.collar_r, plan.cap_in, plan.collar_t);
    let rg = plan.thread.apex(plan.body_r);
    let sink = (rg - ri) / COUNTERSINK.to_radians().tan();
    revolve(run, &name, "ring", Hand::DRAWN, [0.0, 0.0], &[polygon(&[[rg, 0.0], [ro - c, 0.0], [ro, c], [ro, t], [ri, t], [ri, sink]])], Op::New)?;
    let from = -plan.thread.pitch;
    groove(run, &name, plan, ri, from, (t + 2.0 * plan.thread.pitch) / plan.thread.pitch, plan.phase(plan.collar_z + from))?;
    run.print_face([round((rg + ro - c) / 2.0), 0.0, 0.0])?;
    run.layers(ctx.grain("flat").load(grain::thread("the collar's thread", grain::Z)).load(grain::press("the collar under the spring", grain::Z)));
    Ok(index)
}

/// Builds the piston lying flat: a disk with the shaft's hole, and its O-ring's groove, its oil
/// holes or its vents. Returns its index.
fn build_piston(run: &mut Run, ctx: &Ctx, plan: &Plan, stem: &str) -> Result<usize, Failure> {
    let pr = &ctx.printer;
    let (index, name) = run.part(stem)?;
    let hand = Hand::DRAWN;
    let c = ctx.bed_chamfer();
    let (r, t) = (plan.piston_r, plan.piston_t);
    // Under an O-ring's groove the lip stands in from the rim by the bed chamfer, square, all its
    // height: a chamfer there would leave the lip's edge, between the chamfer and the groove,
    // only (groove's start - chamfer) × √2 thick, 0.28 mm at the defaults, under a line.
    let disk = match plan.piston_ring {
        Some((.., from)) => vec![[0.0, 0.0], [r - c, 0.0], [r - c, from], [r, from], [r, t], [0.0, t]],
        None => vec![[0.0, 0.0], [r - c, 0.0], [r, c], [r, t], [0.0, t]],
    };
    revolve(run, &name, "disk", hand, [0.0, 0.0], &[polygon(&disk)], Op::New)?;
    let hold = if plan.shaft.printed { pr.hole_comp + pr.fit_snug } else { pr.hole_comp + pr.fit_press };
    extrude(run, &name, "shaft hole", hand, Plane::Across(-0.5), &plan.shaft.hole(hold, false), 0.0, t + 1.0, Op::Cut, json!({}))?;
    if let Some((_, bottom, width, from)) = plan.piston_ring {
        let roof = from + width;
        revolve(run, &name, "ring groove", hand, [0.0, 0.0], &[polygon(&[[bottom, from], [r + 0.5, from], [r + 0.5, roof + (r - bottom) + 0.5], [bottom, roof]])], Op::Cut)?;
    }
    let mut face_angle = 0.0;
    if let Some((n, hole, at)) = plan.piston_holes {
        let holes: Vec<Piece> = (0..n).map(|k| circle(crate::outline::polar(at, 2.0 * PI * f64::from(k) / f64::from(n)), hole / 2.0)).collect();
        extrude(run, &name, "holes", hand, Plane::Across(-0.5), &holes, 0.0, t + 1.0, Op::Cut, json!({}))?;
        face_angle = PI / f64::from(n);
    }
    let (inner, outer) = (plan.hole_r + 0.3, r - c);
    let at = crate::outline::polar((inner + outer) / 2.0, face_angle);
    run.print_face([round(at[0]), round(at[1]), 0.0])?;
    run.layers(ctx.grain("flat").load(grain::hoop("the shaft's hole", grain::Z)).load(grain::press("the piston", grain::Z)));
    Ok(index)
}

/// Builds the printed shaft lying on its flat along +X. Returns its index.
fn build_shaft(run: &mut Run, ctx: &Ctx, plan: &Plan, stem: &str) -> Result<usize, Failure> {
    let (index, name) = run.part(stem)?;
    let r = plan.shaft.radius();
    let plane = Plane::Custom { origin: [0.0, 0.0, 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] };
    extrude(run, &name, "shaft", Hand::DRAWN, plane, &crate::parts::pin_section(r), 0.0, plan.shaft_len, Op::New, json!({}))?;
    run.print_face([round(plan.shaft_len / 2.0), 0.0, 0.0])?;
    run.layers(ctx.grain("lying on its flat").load(grain::bend("the shaft", grain::X)).load(grain::pull("the shaft", grain::X)));
    Ok(index)
}

/// A bought steel rod, standing along +Z: a reference.
fn build_rod(run: &mut Run, plan: &Plan, stem: &str) -> Result<usize, Failure> {
    let (index, name) = run.part(stem)?;
    run.feature("solid.cylinder", json!({"diameter": round(plan.shaft.diameter), "height": round(plan.shaft_len), "base": [0.0, 0.0, 0.0], "axis": "Z", "operation": "new", "name": name, "body_name": name}))?;
    Ok(index)
}

/// How far below and above the screws' centres a cap's profile has a corner on each cylinder the
/// holes cross (mm; [`PipeBody::band`]): two seams across every hole, well inside it. The corners
/// are collinear points of the revolved profile: the solid is the same, and `inspect.measure`
/// counts the same faces and edges with them as without. What they change is the mesh, measured,
/// not explained (SolidCraft's mesher is not ours): at the chord OmiPrint's print check asks for,
/// the default pipe shock's caps mesh at 7,896 and 7,430 triangles with them; with no corners at
/// 19,150 and 26,856, and with corners 0.3 mm outside each hole at 16,420, past the 16,384
/// SolidCraft hands a plugin, so the check could not read them. The holed cylinder seems to mesh
/// finely only when a face holds a whole hole. At 0.5 the seams stay 0.35 mm at least inside the
/// pilot's circle, its smallest at no hole compensation, so they never touch it where it would
/// leave a sliver (the unit tests check compensations of 0 to 1 mm), and the host cases check the
/// meshes on conduit 16 and 25.
const BAND: f64 = 0.5;

/// The two screws' holes of a pipe's cap at `z`, along X from each side: through the skirt, which
/// guides the drill through the pipe's wall, and the pilot on into the plug. Teardrops, their
/// points up as they print.
fn screw_holes(run: &mut Run, name: &str, ctx: &Ctx, b: &PipeBody, z: f64) -> Result<(), Failure> {
    let out = b.skirt_r + 0.5;
    let drop = moved(&teardrop(b.pilot / 2.0, Tip::Pointed, ctx.printer.layer / 2.0), Move::at(0.0, [0.0, round(z)]));
    let depth = out - (b.plug_r - b.engage);
    // From −X looking along +X, then from +X along −X.
    for (what, x, along) in [("screw hole", -out, 1.0), ("screw hole 2", out, -1.0)] {
        let plane = Plane::Custom { origin: [round(x), 0.0, 0.0], x: [0.0, along, 0.0], y: [0.0, 0.0, 1.0] };
        extrude(run, name, what, Hand::DRAWN, plane, &drop, 0.0, depth, Op::Cut, json!({}))?;
    }
    Ok(())
}

/// Builds a pipe's upper cap standing on its wet end: the plug in the bore, hollow under a 45°
/// cone, the ring's groove over the hollow's top, the skirt over the pipe with the screws' holes
/// through it into the plug over the groove, the head over the pipe's end, and the upper end.
/// Returns its index.
fn build_upper_cap(run: &mut Run, ctx: &Ctx, plan: &Plan, b: &PipeBody, stem: &str) -> Result<usize, Failure> {
    let (index, name) = run.part(stem)?;
    let c = ctx.bed_chamfer();
    let (rp, rs, ri, ro, g) = (b.plug_r, b.seat_r, b.skirt_in, b.skirt_r, b.up_groove);
    let roof = g + b.width + (rp - rs);
    let section = polygon(&[
        [0.0, b.up_hollow],
        [b.hollow_top, b.up_hollow],
        [b.hollow_r, c],
        [b.hollow_r + c, 0.0],
        [rp - c, 0.0],
        [rp, c],
        [rp, g],
        [rs, g],
        [rs, g + b.width],
        [rp, roof],
        [rp, b.up_screws - b.band[0]],
        [rp, b.up_screws + b.band[1]],
        [rp, b.up_roof],
        [b.bore / 2.0, b.up_roof],
        [ri, b.up_roof + (ri - b.bore / 2.0)],
        [ri, b.up_screws + b.band[1]],
        [ri, b.up_screws - b.band[0]],
        [ri, c],
        [ri + c, 0.0],
        [ro - c, 0.0],
        [ro, c],
        [ro, b.up_screws - b.band[0]],
        [ro, b.up_screws + b.band[1]],
        [ro, b.up_top],
        [0.0, b.up_top],
    ]);
    revolve(run, &name, "body", Hand::DRAWN, [0.0, 0.0], &[section], Op::New)?;
    screw_holes(run, &name, ctx, b, b.up_screws)?;
    upper_end(run, &name, ctx, plan, b.up_top)?;
    // On the skirt's foot, between its chamfers.
    run.print_face([round((ri + ro) / 2.0), 0.0, 0.0])?;
    let g = ctx.grain("standing on its wet end").load(grain::press("the head on the sleeve, under the spring", grain::Z)).load(grain::press("the screws' pilots, pushed along the shock", grain::Z));
    run.layers(end_loads(g, &plan.upper));
    Ok(index)
}

/// Builds a pipe's lower cap standing on its outer face: the floor under the pipe's end, the skirt
/// with the screws' holes, the plug with the pipe's ring's groove round it and the shaft's ring's
/// groove in its hole in the same layers, and the shaft's guide through it, its mouth chamfered
/// for the ring. Returns its index.
fn build_lower_cap(run: &mut Run, ctx: &Ctx, plan: &Plan, b: &PipeBody, stem: &str) -> Result<usize, Failure> {
    let (index, name) = run.part(stem)?;
    let c = ctx.bed_chamfer();
    let slide = shaft_slide(&plan.shaft, ctx) / 2.0;
    let (rp, rs, ri, ro, g, w) = (b.plug_r, b.seat_r, b.skirt_in, b.skirt_r, b.low_groove, b.low_wet);
    let (sr, sw) = (b.seal_r, b.seal_width);
    let section = polygon(&[
        [slide + c, 0.0],
        [ro - c, 0.0],
        [ro, c],
        [ro, b.low_screws - b.band[0]],
        [ro, b.low_screws + b.band[1]],
        [ro, b.low_skirt],
        [ri, b.low_skirt],
        [ri, b.low_screws + b.band[1]],
        [ri, b.low_screws - b.band[0]],
        [ri, b.low_floor],
        [rp, b.low_floor],
        [rp, b.low_screws - b.band[0]],
        [rp, b.low_screws + b.band[1]],
        [rp, g],
        [rs, g],
        [rs, g + b.width],
        [rp, g + b.width + (rp - rs)],
        [rp, w - 0.5],
        [rp - 0.5, w],
        [slide + 0.5, w],
        [slide, w - 0.5],
        [slide, g + sw + (sr - slide)],
        [sr, g + sw],
        [sr, g],
        [slide, g],
        [slide, c],
    ]);
    revolve(run, &name, "body", Hand::DRAWN, [0.0, 0.0], &[section], Op::New)?;
    screw_holes(run, &name, ctx, b, b.low_screws)?;
    run.print_face([round((slide + ro) / 2.0), 0.0, 0.0])?;
    run.layers(
        ctx.grain("standing on its outer face")
            .load(grain::press("the cap, the piston on it at full droop", grain::Z))
            .load(grain::press("the screws' pilots, pushed along the shock", grain::Z))
            .load(grain::hoop("the shaft's guide", grain::Z)),
    );
    Ok(index)
}

/// Builds the sleeve that carries a pipe body's collar, standing on its foot: a tube that slides on
/// the pipe, the thread's ridge round it. Returns its index.
fn build_sleeve(run: &mut Run, ctx: &Ctx, plan: &Plan, b: &PipeBody, stem: &str) -> Result<usize, Failure> {
    let (index, name) = run.part(stem)?;
    let c = ctx.bed_chamfer();
    let (ri, ro, len) = (b.sleeve_in, b.skirt_r, b.sleeve_len);
    revolve(run, &name, "tube", Hand::DRAWN, [0.0, 0.0], &[polygon(&[[ri + c, 0.0], [ro - c, 0.0], [ro, c], [ro, len], [ri, len], [ri, c]])], Op::New)?;
    let z = plan.thread_from + plan.thread.base / 2.0;
    let sketch = run.sketch(&Sketch::of(format!("{name} thread section"), Plane::Axial, &[plan.thread.ridge(ro, z)]))?;
    let body = run.body();
    run.feature("solid.coil", json!({"sketch": sketch, "pitch": round(plan.thread.pitch), "revolutions": milli(plan.thread_turns), "operation": "join", "targets": [body], "name": format!("{name} thread")}))?;
    run.print_face([round((ri + ro) / 2.0), 0.0, 0.0])?;
    run.layers(ctx.grain("standing on its foot").load(grain::thread("the collar's thread", grain::Z)).load(grain::press("the sleeve, under the spring", grain::Z)));
    Ok(index)
}

/// Builds the gauge for a pipe's bore, standing on its widest step: five steps 0.2 mm apart about
/// the bore, the smallest on top, each 3 mm tall. Returns its index.
fn build_gauge(run: &mut Run, ctx: &Ctx, b: &PipeBody, stem: &str) -> Result<usize, Failure> {
    let (index, name) = run.part(stem)?;
    let c = ctx.bed_chamfer();
    let h = 3.0;
    let r: Vec<f64> = b.gauge.iter().rev().map(|d| d / 2.0).collect();
    let mut pts = vec![[0.0, 0.0], [r[0] - c, 0.0], [r[0], c]];
    for (k, &rk) in r.iter().enumerate() {
        let z = h * (k as f64 + 1.0);
        pts.push([rk, z]);
        if let Some(&next) = r.get(k + 1) {
            pts.push([next, z]);
        }
    }
    pts.push([0.0, h * r.len() as f64]);
    revolve(run, &name, "steps", Hand::DRAWN, [0.0, 0.0], &[polygon(&pts)], Op::New)?;
    run.print_face([round(r[0] / 2.0), 0.0, 0.0])?;
    run.layers(ctx.grain("standing on its widest step").load(grain::press("the gauge, pushed into the pipe", grain::Z)));
    Ok(index)
}

/// A bought part drawn as a revolved `section`: the pipe, an O-ring. A reference.
fn build_bought(run: &mut Run, stem: &str, section: Piece) -> Result<usize, Failure> {
    let (index, name) = run.part(stem)?;
    revolve(run, &name, "body", Hand::DRAWN, [0.0, 0.0], &[section], Op::New)?;
    Ok(index)
}

/// Builds the lower end as it prints, its perch face on the bed: the perch the spring stands on,
/// the stem with the shaft's hole up into it, and the cup opening up or the eye on top. Placed
/// upside down on the shock. Returns its index.
fn build_end(run: &mut Run, ctx: &Ctx, plan: &Plan, stem: &str) -> Result<usize, Failure> {
    let (index, name) = run.part(stem)?;
    let hand = Hand::DRAWN;
    let c = ctx.bed_chamfer();
    slab(run, &name, "perch", hand, &|i: f64| vec![circle([0.0, 0.0], plan.perch_r - i)], plan.perch_t, c, Op::New)?;
    // The stem up to the cup's top, or out at 45° to carry the eye's square foot, the eye's ring
    // standing on it.
    let base = plan.perch_t - 0.01;
    match plan.lower {
        End::Cup(cup) => {
            revolve(run, &name, "stem", hand, [0.0, 0.0], &[polygon(&[[0.0, base], [plan.stem_r, base], [plan.stem_r, cup.height], [0.0, cup.height]])], Op::Join)?;
            cup_cavity(run, &name, ctx, &cup, 0.0)?;
        }
        End::Eye => {
            let foot = plan.z_end - plan.eye.outer;
            revolve(run, &name, "stem", hand, [0.0, 0.0], &[polygon(&eye_stem(plan, base, foot))], Op::Join)?;
            eye(run, &name, ctx, &plan.eye, foot - 0.01, plan.z_end)?;
        }
    }
    // The shaft's hole from the perch face, its flat towards +Y (−Y once the end is turned over),
    // its mouth chamfered and its end a 90° cone.
    let r = plan.hole_r;
    let hold = 2.0 * r - plan.shaft.diameter;
    extrude(run, &name, "shaft hole", hand, Plane::Across(-0.5), &plan.shaft.hole(hold, true), 0.0, plan.hole_depth + 0.5, Op::Cut, json!({}))?;
    let d = plan.hole_depth;
    revolve(run, &name, "hole ends", hand, [0.0, 0.0], &[polygon(&[[0.0, -0.5], [r + c + 0.5, -0.5], [r, c], [r, d], [0.0, d + r]])], Op::Cut)?;
    run.print_face([round((r + c + plan.perch_r - c) / 2.0), 0.0, 0.0])?;
    run.layers(end_loads(ctx.grain("standing on its perch").load(grain::hoop("the shaft's hole", grain::Z)).load(grain::press("the stem under the spring", grain::Z)), &plan.lower));
    Ok(index)
}

/// The lower end's stem under an eye, as (r, z) from `base` (the perch's top) up to the eye's
/// square foot at `foot`: the stem, then a 45° cone out round the foot's corners, so that none of
/// the foot overhangs it. Where the stem is too short for the whole cone it starts wider, on the
/// perch; a stem as wide as the corners needs none.
fn eye_stem(plan: &Plan, base: f64, foot: f64) -> Vec<[f64; 2]> {
    // A tenth beyond the corners, so that the eye's foot, drawn a hundredth lower, lies inside.
    let corner = plan.eye.outer * SQRT_2 + 0.1;
    if plan.stem_r >= corner {
        return vec![[0.0, base], [plan.stem_r, base], [plan.stem_r, foot], [0.0, foot]];
    }
    let low = plan.stem_r.max(corner - (foot - base));
    let rise = foot - (corner - low);
    let mut pts = vec![[0.0, base], [low, base]];
    if rise > base + 1e-6 {
        pts.push([low, rise]);
    }
    pts.extend([[corner, foot], [0.0, foot]]);
    pts
}

/// Builds the spring to print standing on its end: a diamond coil cut flat at both ends. Returns
/// its index.
fn build_spring(run: &mut Run, ctx: &Ctx, plan: &Plan, stem: &str) -> Result<usize, Failure> {
    let (index, name) = run.part(stem)?;
    let s = &plan.spring;
    let (w, rm, free) = (s.wire, s.mean, s.coil.free);
    let pitch = s.coil.pitch();
    let section = diamond(rm, -w / 2.0, w);
    let sketch = run.sketch(&Sketch::of(format!("{name} section"), Plane::Axial, &[section]))?;
    run.feature("solid.coil", json!({"sketch": sketch, "pitch": round(pitch), "revolutions": milli((free + w) / pitch), "operation": "new", "name": format!("{name} coil"), "body_name": name}))?;
    let body = run.body();
    run.feature("solid.cylinder", json!({"diameter": round(2.0 * (rm + w)), "height": round(free), "base": [0.0, 0.0, 0.0], "axis": "Z", "operation": "intersect", "targets": [body], "name": format!("{name} ends")}))?;
    // In the middle of the flat the bed cuts, where the wire's centre crosses it.
    let at = crate::outline::polar(rm, PI * w / pitch);
    run.print_face([round(at[0]), round(at[1]), 0.0])?;
    // Its wire climbs round through the layers, twisted about its own length as the coils close,
    // and the stress of that twist runs along the layers.
    run.layers(ctx.grain("standing on its end").load(spring_twist(plan)).load(grain::press("the spring", grain::Z)));
    Ok(index)
}

/// What the printed spring's wire carries, as its layers see it: twisted about its own length,
/// which climbs the helix's angle out of the layers (at its start, +Y round the spring), by the
/// force of the spring compressed by its preload and the whole stroke; sized while that stress
/// ([`spring::diamond_stress`]) is within the 20 MPa allowed a printed part twisted lying in its
/// layers ([`omicore::shaft::PRINTED_SHEAR`]), short past it.
fn spring_twist(plan: &Plan) -> grain::Load {
    let s = &plan.spring;
    let climb = spring::helix_angle(s.coil.pitch(), s.mean);
    let force = s.rate * (s.preload + plan.stroke);
    let tau = spring::diamond_stress(s.wire, s.mean, force);
    let allowed = omicore::shaft::PRINTED_SHEAR;
    let how = format!(
        "{} MPa of shear at full stroke ({} N, the preload and the stroke), running along the layers as the coils close, against the {} MPa allowed a printed part twisted lying in its layers",
        mm(tau),
        mm(force),
        mm(allowed)
    );
    let load = grain::twist("the coils' wire, climbing round the spring", [0.0, climb.cos(), climb.sin()]);
    if tau <= allowed {
        load.sized(how)
    } else {
        load.short(how)
    }
}

/// The loads an end of the shock carries, added to its grain: an eye's ring pressed by the shock's
/// load and pulled across the layers only at full droop, or a cup's.
fn end_loads(g: grain::Grain, end: &End) -> grain::Grain {
    match end {
        End::Eye => g.load(grain::press("the eye", grain::Z)).load(grain::pull("the eye, at full droop", grain::Z)),
        End::Cup(cup) => balljoint::cup_loads(g, cup),
    }
}

/// A diamond `w` across about (`r`, `z`), its corners along r and z.
fn diamond(r: f64, z: f64, w: f64) -> Piece {
    let h = w / 2.0;
    polygon(&[[r - h, z], [r, z - h], [r + h, z], [r, z + h]])
}

/// The gap left between a coil's ends where they would meet the next: wide enough round the coil
/// for the wire and a millimetre, so the coils never touch as they close up.
fn seam(s: &Spring) -> f64 {
    ((s.wire + 1.0) / s.mean).max(15f64.to_radians())
}

/// The rise of each of the reference's coils: the spring's pitch at full stroke, so that there
/// its n coils, each short of a whole turn by its seam, make one helix from the perch to the
/// collar.
fn coil_pitch(plan: &Plan) -> f64 {
    let s = &plan.spring;
    (s.installed - plan.stroke - s.wire) / (s.coil.coils - seam(s) / (2.0 * PI))
}

/// How far apart the reference's coils start, the shock extended: their pitch and a coil's share
/// of the stroke. Coil k slides (1 − k/n) of the travel: the lowest with the perch, the top one an
/// n-th of it, so it stands that much under the collar and reaches it at full stroke. The steps at
/// their seams face away, and close up at full stroke.
fn coil_rise(plan: &Plan) -> f64 {
    coil_pitch(plan) + plan.stroke / plan.spring.coil.coils
}

/// The share of the travel the reference's coil `k` (from the perch) slides.
fn coil_share(plan: &Plan, k: usize) -> f64 {
    1.0 - k as f64 / plan.spring.coil.coils
}

/// Builds one coil of the fitted spring, a reference: a turn of the wire short of its seam, its
/// seam towards +Y. Returns its index.
fn build_coil(run: &mut Run, plan: &Plan, stem: &str) -> Result<usize, Failure> {
    let (index, name) = run.part(stem)?;
    let s = &plan.spring;
    let gap = seam(s);
    let section = if s.printed { diamond(s.mean, 0.0, s.wire) } else { circle([s.mean, 0.0], s.wire / 2.0) };
    // The seam, between the coil's end and its start, faces +Y: away from a camera in front.
    let start = PI / 2.0 + gap / 2.0;
    let sketch = run.sketch(&Sketch::of(format!("{name} section"), Plane::AxialAt(start), &[section]))?;
    run.feature("solid.coil", json!({"sketch": sketch, "pitch": round(coil_pitch(plan)), "revolutions": milli(1.0 - gap / (2.0 * PI)), "operation": "new", "name": format!("{name} coil"), "body_name": name}))?;
    Ok(index)
}

impl Plan {
    /// An oil shock with an air gap over its oil, bled through a screw in the cap.
    fn oil_cap_emulsion(&self) -> bool {
        self.damper == Damper::Oil && self.oil_cap == OilCap::Emulsion
    }
}

pub fn build(host: &mut dyn Host, p: &Params, ctx: &Ctx) -> Result<Value, Failure> {
    let plan = plan(p, ctx)?;
    let pr = &ctx.printer;
    let show = p.flag("reference") && !ctx.preview;
    let joints = p.flag("joints") && !ctx.preview;
    let st = stems(&plan);
    let mut names = vec![st.body.clone(), st.cap.clone(), st.collar.clone(), st.piston.clone(), st.end.clone(), st.spring.clone(), st.coils.clone()];
    names.push(st.shaft.clone());
    if let Some(more) = &st.pipe {
        names.extend(more.iter().cloned());
    }
    let mut run = ctx.start(host, &names)?;
    // A pipe body: the upper cap is what the shock hangs from; the lower cap, the sleeve, the pipe
    // and its rings are fixed on it.
    let mut fixed_on_body = Vec::new();
    let mut gauge_part = None;
    let body = match (&plan.pipe, &st.pipe) {
        (Some(b), Some([lower, sleeve, pipe, ring, seal, gauge])) => {
            let cap = build_upper_cap(&mut run, ctx, &plan, b, &st.cap)?;
            run.place(cap, Place::shift([0.0, 0.0, round(b.z_up)]));
            let low = build_lower_cap(&mut run, ctx, &plan, b, lower)?;
            run.place(low, Place::shift([0.0, 0.0, round(b.z_low)]));
            let s = build_sleeve(&mut run, ctx, &plan, b, sleeve)?;
            run.place(s, Place::shift([0.0, 0.0, round(plan.z_body)]));
            fixed_on_body.extend([low, s]);
            // The gauge stands beside the shock, fixed where it is, as the spring to print is.
            let g = build_gauge(&mut run, ctx, b, gauge)?;
            run.place(g, Place::shift([round(-(plan.collar_r + b.bore / 2.0 + 10.0)), 0.0, 0.0]));
            gauge_part = Some(g);
            if show {
                let z0 = b.z_low + b.low_floor;
                let tube = build_bought(&mut run, pipe, polygon(&[[b.bore / 2.0, 0.0], [b.od / 2.0, 0.0], [b.od / 2.0, b.length], [b.bore / 2.0, b.length]]))?;
                run.place(tube, Place::shift([0.0, 0.0, round(z0)]));
                // The rings as they sit in their grooves, round across their cords.
                let torus = |g: &Gland, inner: f64| circle([inner + g.cord() / 2.0, 0.0], g.cord() / 2.0);
                let r = build_bought(&mut run, ring, torus(&b.ring, b.seat_r))?;
                let mid = b.width / 2.0;
                run.place(r, Place::shift([0.0, 0.0, round(b.z_up + b.up_groove + mid)]));
                let r2 = run.again(r, Place::shift([0.0, 0.0, round(b.z_low + b.low_groove + mid)]))?;
                let o = build_bought(&mut run, seal, torus(&b.seal, plan.shaft.radius()))?;
                run.place(o, Place::shift([0.0, 0.0, round(b.z_low + b.low_groove + b.seal_width / 2.0)]));
                fixed_on_body.extend([tube, r, r2, o]);
            }
            cap
        }
        _ => {
            let body = build_body(&mut run, ctx, &plan, &st.body)?;
            run.place(body, Place::shift([0.0, 0.0, round(plan.z_body)]));
            let cap = build_cap(&mut run, ctx, &plan, &st.cap)?;
            run.place(cap, Place::shift([0.0, 0.0, round(plan.z_cap())]));
            fixed_on_body.push(cap);
            body
        }
    };
    let collar = build_collar(&mut run, ctx, &plan, &st.collar)?;
    run.place(collar, Place::shift([0.0, 0.0, round(plan.collar_z)]));
    fixed_on_body.push(collar);
    let piston = build_piston(&mut run, ctx, &plan, &st.piston)?;
    let z_piston = plan.z_piston();
    run.place(piston, Place::shift([0.0, 0.0, round(z_piston)]));
    let end = build_end(&mut run, ctx, &plan, &st.end)?;
    run.place(end, Place::about_x(PI).then(&Place::shift([0.0, 0.0, round(plan.z_end)])));
    let z_shaft = plan.z_end - plan.hole_depth;
    let shaft = if plan.shaft.printed {
        let s = build_shaft(&mut run, ctx, &plan, &st.shaft)?;
        // Along the shock's axis, its flat towards −Y.
        let r = plan.shaft.radius();
        run.place(s, Place { x: [0.0, 0.0, 1.0], y: [1.0, 0.0, 0.0], z: [0.0, 1.0, 0.0], at: [0.0, round(-PIN_FLAT * r), round(z_shaft)] });
        Some(s)
    } else if show {
        let s = build_rod(&mut run, &plan, &st.shaft)?;
        run.place(s, Place::shift([0.0, 0.0, round(z_shaft)]));
        Some(s)
    } else {
        None
    };
    // The spring to print stands beside the shock; the one fitted on it is its coils.
    let spring = if plan.spring.printed {
        let s = build_spring(&mut run, ctx, &plan, &st.spring)?;
        run.place(s, Place::shift([round(plan.collar_r + plan.spring.outer + 10.0), 0.0, 0.0]));
        Some(s)
    } else {
        None
    };
    let mut coils = Vec::new();
    if show {
        let first = build_coil(&mut run, &plan, &st.coils)?;
        let rise = coil_rise(&plan);
        let z0 = plan.z_end + plan.spring.wire / 2.0;
        run.place(first, Place::shift([0.0, 0.0, round(z0)]));
        coils.push(first);
        for k in 1..plan.spring.coil.coils as u32 {
            coils.push(run.again(first, Place::shift([0.0, 0.0, round(z0 + f64::from(k) * rise)]))?);
        }
    }
    if joints {
        let up = [0.0, 0.0, plan.z_upper()];
        match plan.upper {
            End::Eye => run.turns_about(body, None, up, [1.0, 0.0, 0.0], None),
            End::Cup(_) => run.ball(body, None, up),
        }
        for part in fixed_on_body {
            run.fixed_on(part, body);
        }
        // The lower end is turned over: up the shock is down its own Z, from its perch face.
        let travel = run.slides_along(end, Some(body), [0.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
        run.limit(travel, 0.0, round(plan.stroke));
        run.fixed_on(piston, end);
        if let Some(s) = shaft {
            run.fixed_on(s, end);
        }
        for s in spring.into_iter().chain(gauge_part) {
            run.fixed(s);
        }
        // Each coil slides its share of the travel: the lowest all of it, with the perch; the top
        // one a coil's share.
        for (k, &c) in coils.iter().enumerate() {
            run.slides_along(c, Some(body), [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
            run.linked(end, c, coil_share(&plan, k));
        }
    }
    let mut out = json!({"damper": plan.damper.key(), "settings": ctx.describe()});
    describe(&mut out, &plan, ctx);
    out["print"] = json!({
        "orientation": "every part with the shock's axis upright: the body on its floor, the cap on its skirt, the collar, the piston and the lower end flat, the spring on its end; the shaft lying on its flat",
        "material": pr.material,
        "settings": "PETG or nylon, 4 walls; the spring solid (100 % infill), its rate as the reply gives it only then",
    });
    if plan.pipe.is_some() {
        out["print"]["orientation"] = json!("every part with the shock's axis upright: the upper cap on its plug's end, the lower cap on its outer face, the sleeve and the gauge on their feet, the collar, the piston and the lower end flat, the spring on its end");
        out["print"]["settings"] = json!("PETG or nylon; the caps, the piston and the lower end solid (100 % infill) with 4 walls or more, so no oil seeps through them; the spring solid too");
    }
    run.finish(&mut out)?;
    if joints {
        let slide = out["joints"].as_array().and_then(|j| j.iter().find(|n| n.as_str().is_some_and(|s| s.starts_with(&st.end)))).and_then(Value::as_str).unwrap_or("the lower end's slide").to_string();
        out["motion_note"] = json!(format!("drive {slide} from 0 to {} mm to compress the shock: the spring's coils close up with it", mm(plan.stroke)));
    }
    Ok(out)
}

/// What a pipe body's reply says: the pipe and its cut, the gauge, each O-ring's gland (its squeeze,
/// stretch and fill, and the rules they keep), the screws, the air and the fill, and the steps.
fn describe_pipe(out: &mut Value, b: &PipeBody) {
    let pct = |x: f64| (x * 1000.0).round() / 10.0;
    // Each groove as drawn: its diameter (the plug's groove's bottom; the shaft hole's groove's
    // outside, widened by the hole's compensation) and its width with the compensation.
    let gland = |g: &Gland, at: &str, diameter: f64, width: f64| {
        let (least, most, _) = g.motion.squeeze();
        json!({
            "ring": g.ring.name(),
            "where": at,
            "seal": if g.motion == Motion::Static { "static, radial" } else { "dynamic, on the shaft" },
            "squeeze_pct": pct(g.squeeze),
            "squeeze_range_pct": [pct(least), pct(most)],
            "stretch_pct": pct(g.stretch),
            "groove_fill_pct": pct(g.fill),
            "groove_diameter_mm": round(diameter),
            "groove_width_mm": round(width),
        })
    };
    out["body"] = json!({
        "kind": "pipe",
        "pipe": b.what,
        "outside_mm": round(b.od),
        "bore_mm": round(b.bore),
        "cut_length_mm": round(b.length),
        "cut": "square, with a pipe cutter or a mitre box, both ends deburred inside and out with a chamfer so the O-rings go in without a nick",
        "caps_outside_mm": round(2.0 * b.skirt_r),
        "sleeve_length_mm": round(b.sleeve_len),
    });
    out["gauge"] = json!({
        "steps_mm": b.gauge.map(round),
        "use": "before printing the rest, push the gauge's steps into the pipe from the smallest: the largest that goes in with a light push is the bore; if it is not the one given, give it in Bore and build again",
    });
    out["o_rings"] = json!({
        "glands": [gland(&b.ring, "round each cap's plug, sealing on the pipe's bore (2)", 2.0 * b.seat_r, b.width), gland(&b.seal, "in the lower cap, sealing on the shaft (1)", 2.0 * b.seal_r, b.seal_width)],
        "rules": "squeeze 15 to 30 % static, 10 to 20 % on the moving shaft; stretched 5 % at most; the groove 85 % full at most; grooves widened by the hole's compensation, their 45° roofs printing without support; lead-in chamfers on the plugs and the shaft's hole (Parker ORD 5700)",
        "material": "NBR (nitrile) or EPDM; not silicone (VMQ), which swells in silicone oil",
    });
    out["screws"] = json!({
        "size": format!("M2 × {}", mm(b.screw_len)),
        "count": 4,
        "drill_mm": M2_DRILL,
        "thread_in_plug_mm": round(b.thread_in),
        "head_mm": M2_HEAD,
        "drill_depth_mm": round(b.drill),
        "how": format!("with the cap on the pipe, drill Ø2.2 through each of the skirt's two holes and the pipe's wall only, {} mm deep from the skirt's outside (a tape flag on the drill), then take the cap off and deburr the holes inside the pipe", mm(b.drill)),
    });
    out["oil"] = json!({
        "air_ml": milli(b.air_mm3 / 1000.0),
        "fill_to_mm_under_the_pipes_top": round(b.fill_depth),
        "pressure_bar": {"extended": (b.pressure.0 * 100.0).round() / 100.0, "compressed": (b.pressure.1 * 100.0).round() / 100.0},
    });
    let steps = vec![
        "print the gauge and check the bore, then the caps, the sleeve, the piston and the lower end, 100 % infill".to_string(),
        "cut the pipe square, deburr both ends inside and out".to_string(),
        "lightly oil the O-rings; fit the shaft's ring in the lower cap's hole and the pipe's rings round both plugs".to_string(),
        "push the lower cap into the pipe, drill its two holes through the skirt and the pipe, deburr inside, screw it".to_string(),
        "glue the shaft into the piston, pass it through the lower cap from inside, and glue the lower end on it".to_string(),
        "slide the sleeve, the collar and the spring onto the pipe from the top".to_string(),
        "push the upper cap on, drill its two holes, take it off and deburr them inside".to_string(),
        format!("stand the shock upright, the shaft fully out, and fill with oil to {} mm under the pipe's top", mm(b.fill_depth)),
        "work the shaft slowly a few times, let the bubbles rise and top it up to the mark again".to_string(),
        format!(
            "push the upper cap home: the air over the oil leaves through the screws' holes until its O-ring passes them, the last {} mm. Screw it, wipe it and check the shock does not weep at full stroke",
            mm(b.squeezed())
        ),
    ];
    out["assembly"] = json!(steps);
}

/// What the shock's reply says: its lengths and travel, the spring and its rate, the wheel's
/// rate, the ride frequency and the corner's sag (warning when the spring is too soft for it),
/// the parts' sizes, the hardware and the notes.
fn describe(out: &mut Value, plan: &Plan, ctx: &Ctx) {
    let (shock, fitted) = plan.lengths();
    out["length_mm"] = json!({"extended": round(shock[0]), "compressed": round(shock[1])});
    out["travel_mm"] = json!(round(plan.stroke));
    out["stroke_ratio"] = json!(milli(plan.stroke / plan.length));
    let s = &plan.spring;
    let mut spring = json!({
        "kind": if s.printed { "printed" } else { "bought" },
        "rate_n_per_mm": milli(s.rate),
        "rate_lb_per_in": milli(s.rate / 0.175_127),
        "free_length_mm": round(s.coil.free),
        "installed_mm": [round(fitted[0]), round(fitted[1])],
        "preload_mm": round(s.preload),
        "solid_mm": round(s.coil.solid()),
        "to_solid_at_full_stroke_mm": round(s.coil.to_solid() - s.preload - plan.stroke),
        "coils": s.coil.coils,
        "wire_mm": round(s.wire),
        "outside_mm": round(2.0 * s.outer),
        "inside_mm": round(2.0 * s.inner),
        "force_extended_n": milli(s.rate * s.preload),
        "force_compressed_n": milli(s.rate * (s.preload + plan.stroke)),
    });
    if let Some(plastic) = s.plastic {
        spring["material"] = json!(plastic.name);
        spring["shear_modulus_n_per_mm2"] = json!(plastic.shear);
        spring["rate_from"] = json!("k = 4·G·J / (π·D³·n), J = 0.1406·(w/√2)⁴ for the diamond wire");
    } else {
        spring["rate_from"] = json!("given");
    }
    out["spring"] = spring;
    let mut warnings: Vec<String> = Vec::new();
    if let Some(c) = plan.corner {
        let wheel = spring::wheel_rate(s.rate, c.ratio);
        // The corner's sag on the spring: past the stroke it sits on its bump stop.
        let sag = spring::static_sag(s.rate, s.preload, c.load);
        let held = sag.min(plan.stroke);
        // The sag and the travel at the wheel, estimates as the rate is, to a hundredth.
        let hundredths = |x: f64| (x * 100.0).round() / 100.0;
        out["wheel"] = json!({
            "installation_ratio": c.ratio,
            "wheel_rate_n_per_mm": milli(wheel),
            "corner_mass_g": round(c.grams.round()),
            "ride_frequency_hz": hundredths(spring::ride_frequency(wheel, c.grams)),
            "load_at_shock_n": milli(c.load),
            "static_sag_mm": {"shock": hundredths(held), "wheel": hundredths(held / c.ratio)},
            "sag_of_stroke": milli(held / plan.stroke),
            "wheel_travel_mm": hundredths(plan.stroke / c.ratio),
        });
        let stiffer = if s.printed { "a stiffer spring: a thicker wire, fewer coils or a stiffer plastic, or a bought one" } else { "a stiffer spring" };
        if sag >= plan.stroke - 1e-9 {
            warnings.push(format!(
                "the spring cannot carry the corner: {} g through a ratio of {} needs {} N at the shock, and the spring gives {} N at full stroke, so the corner sits on its bump stop; {stiffer}",
                mm(c.grams),
                c.ratio,
                mm(c.load),
                mm(s.rate * (s.preload + plan.stroke))
            ));
        } else if sag > SOFT * plan.stroke + 1e-9 {
            warnings.push(format!(
                "the corner sags {} mm of the shock's {} mm stroke ({:.0} %), more than two thirds, which leaves it little bump travel: {stiffer}, or more preload",
                mm(sag),
                mm(plan.stroke),
                100.0 * sag / plan.stroke
            ));
        }
    }
    note(out, "warnings", &warnings);
    match &plan.pipe {
        None => out["body"] = json!({"bore_mm": round(plan.bore), "bore_drawn_mm": round(plan.bore_drawn), "outside_mm": round(2.0 * plan.body_r), "length_mm": round(plan.body_len)}),
        Some(b) => describe_pipe(out, b),
    }
    out["thread"] = json!({"pitch_mm": round(plan.thread.pitch), "depth_mm": round(plan.thread.height), "clearance_mm": round(plan.thread.clearance), "profile": "90°, its flanks at 45°"});
    out["collar"] = json!({"screws_down_mm": round(plan.collar_down), "outside_mm": round(2.0 * plan.collar_r)});
    out["shaft"] = json!({"kind": if plan.shaft.printed { "printed" } else { "steel rod" }, "diameter_mm": round(plan.shaft.diameter), "length_mm": round(plan.shaft_len), "slides_in_mm": round(shaft_slide(&plan.shaft, ctx))});
    out["piston"] = json!({"diameter_mm": round(2.0 * plan.piston_r), "thickness_mm": round(plan.piston_t)});
    match (plan.damper, plan.piston_holes) {
        (Damper::Oil, Some((n, hole, _))) => out["piston"]["holes"] = json!({"count": n, "diameter_drawn_mm": round(hole)}),
        (Damper::None, Some((n, hole, _))) => out["piston"]["vents"] = json!({"count": n, "diameter_drawn_mm": round(hole)}),
        (Damper::None, None) => out["piston"]["vents"] = json!({"count": 0}),
        _ => {}
    }
    let end = |e: &End| match e {
        End::Eye => json!({"kind": "eye", "hole_mm": round(plan.eye.hole), "screw": "M3", "width_mm": round(plan.eye.width)}),
        End::Cup(cup) => json!({
            "kind": "ball cup",
            "ball_mm": plan.ball.map(|b| round(b.diameter())),
            "seat_mm": round(2.0 * cup.seat),
            "opening_mm": round(2.0 * cup.lip),
            "misalignment_deg": plan.ball.map(|b| deg(balljoint::swing(cup, &b, ctx))),
        }),
    };
    out["ends"] = json!({"upper": end(&plan.upper), "lower": end(&plan.lower), "mounts_apart_mm": round(plan.length)});
    // Its widest, the collar or the perch: what a tower's standoffs must hold clear of the plate.
    out["widest_mm"] = json!(round(2.0 * plan.widest()));
    let mut hardware: Vec<String> = Vec::new();
    if !plan.shaft.printed {
        hardware.push(format!("1 × steel rod Ø{} × {} (or piano wire), glued into the piston and the lower end", mm(plan.shaft.diameter), mm(plan.shaft_len)));
    }
    if let Some((cs, ..)) = plan.seal {
        hardware.push(format!("1 × O-ring {} × {} on the shaft, in the body's floor", mm(plan.shaft.diameter), mm(cs)));
    }
    if let Some((cs, ..)) = plan.piston_ring {
        hardware.push(format!("1 × O-ring {} × {} on the piston", mm(plan.bore - 2.0 * cs), mm(cs)));
    }
    if let Some(b) = &plan.pipe {
        hardware.push(format!("1 × {}, cut {} mm long, its ends square and deburred inside and out", b.what, mm(b.length)));
        let same = b.ring.ring == b.seal.ring;
        hardware.push(format!("{} × O-ring {} (NBR or EPDM), one round each cap's plug", if same { 3 } else { 2 }, b.ring.ring.name()));
        if !same {
            hardware.push(format!("1 × O-ring {} (NBR or EPDM) on the shaft, in the lower cap", b.seal.ring.name()));
        } else {
            hardware.push("the third of them on the shaft, in the lower cap".into());
        }
        hardware.push(format!("4 × M2 × {} self-tapping screws (pan head), two through each cap's skirt and the pipe into its plug", mm(b.screw_len)));
    }
    match plan.damper {
        Damper::Oil => {
            hardware.push("silicone shock oil: 30 to 40 wt (350 to 500 cSt) to start".into());
            if plan.pipe.is_some() {
                hardware.push("silicone oil is safe on PVC, acrylic, NBR and EPDM: do not use silicone (VMQ) O-rings, which swell in it".into());
            } else if plan.oil_cap_emulsion() {
                hardware.push("1 × M2 × 4 screw to bleed the cap".into());
            } else {
                hardware.push(format!("1 × RC shock bladder for a {} mm bore", mm(plan.bore)));
            }
        }
        Damper::Air => hardware.push("a drop of silicone grease on the piston's O-ring".into()),
        _ => {}
    }
    if !s.printed {
        hardware.push(format!("1 × compression spring {} mm outside, wire {}, {} mm free, {} N/mm", mm(2.0 * s.outer), mm(s.wire), mm(s.coil.free), milli(s.rate)));
    }
    let mut mounts = Vec::new();
    for e in [&plan.upper, &plan.lower] {
        match e {
            End::Eye => mounts.push("an M3 screw through the eye, into a tower's or a bracket's M3 hole"),
            End::Cup(_) => mounts.push("a ball stud in the mount (an arm's shock hole takes one), the cup snapped over it"),
        }
    }
    mounts.dedup();
    hardware.extend(mounts.iter().map(|m| (*m).to_string()));
    if let Some(Ball::Bought { diameter, thread }) = plan.ball {
        hardware.push(format!("pivot balls Ø{} on {} for the cups", mm(diameter), thread.name()));
    }
    out["hardware"] = json!(hardware);
    let mut notes = vec![
        "a printed spring's rate is a guide: print one, load it and correct the material if it differs".to_string(),
        format!("screw the collar down to add preload: it goes {} mm lower", mm(plan.collar_down)),
    ];
    if s.printed && s.in_place {
        notes.push("print the spring round the body in the same print, both standing on the bed: the print-in-place gap keeps them apart".into());
    }
    if plan.pipe.is_some() {
        notes.push("the pipe is not printed: its bore, its O-rings and the steel shaft are references; print the gauge first and check the bore with it".into());
    } else if plan.damper == Damper::Oil {
        notes.push("fill with the shaft fully out, bleed the air, then fit the bladder or leave the gap and screw the cap on".into());
    }
    if plan.damper == Damper::None && plan.piston_holes.is_none() {
        notes.push("the piston is too small for vents with two lines of wall round them: it has none, and the air passes round its loose fit".into());
    }
    note(out, "notes", &notes);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Scale;

    fn plan_at(values: Value, n: f64) -> Result<Plan, Failure> {
        let e = entry();
        let p = Params::check(&e, &values)?;
        plan(&p, &Ctx { scale: Scale { n }, ..Ctx::defaults() })
    }

    fn near(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance
    }

    #[test]
    fn the_default_shock_strokes_its_length_s_share_and_its_parts_add_up_to_it() {
        let plan = plan_at(json!({}), 10.0).unwrap();
        // 95 eye to eye at 1/10, stroking 0.31 of it, to the half millimetre: 29.5.
        assert_eq!((plan.length, plan.stroke), (95.0, 29.5));
        // The parts along the axis add up to the length: the lower end, the shaft showing the
        // stroke and a millimetre, the body, the cap above it and the eye on top.
        assert!(near(plan.z_upper(), plan.length, 1e-9), "{}", plan.z_upper());
        assert!(near(plan.z_body - plan.z_end, plan.stroke + 1.0, 1e-9));
        // The body holds the floor, a millimetre, the piston, the stroke and a millimetre more.
        assert!(plan.body_len >= plan.floor + 1.0 + plan.piston_t + plan.stroke + 1.0 - 1e-9);
        // The installed lengths: the shock 95 to 65.5, the spring its fitted length less the stroke.
        let (shock, spring) = plan.lengths();
        assert_eq!(shock, [95.0, 65.5]);
        assert!(near(spring[0] - spring[1], 29.5, 1e-9));
        assert!(near(spring[0], plan.collar_z - plan.z_end, 1e-9));
        // The shaft reaches from the bottom of its hole in the lower end to the piston's top.
        assert!(near(plan.shaft_len, plan.z_body + plan.floor + 1.0 + plan.piston_t - (plan.z_end - plan.hole_depth), 1e-9));
    }

    #[test]
    fn the_printed_spring_is_cut_to_its_preload_and_keeps_its_coils_apart_at_full_stroke() {
        let plan = plan_at(json!({}), 10.0).unwrap();
        let s = &plan.spring;
        assert!(s.printed && s.plastic.unwrap().key == "PETG");
        // 10 % of the stroke of preload: free = fitted + 2.95.
        assert!(near(s.preload, 2.95, 1e-9) && near(s.coil.free, s.installed + 2.95, 1e-9));
        // Its inside clears the body's thread by a millimetre; sized for the 400 g corner at
        // 1/10, it is 4 coils of a 5.7 mm wire.
        assert!(near(s.inner, plan.body_r + plan.thread.height + 1.0, 1e-9) && s.wire == 5.7 && s.coil.coils == 4.0, "{s:?}");
        // The rate is the diamond wire's: 4 G J / (π D³ n), J = 0.140625 (5.7/√2)⁴ = 37.11.
        let d = 2.0 * s.mean;
        let j = 0.140_625 * (5.7 / SQRT_2).powi(4);
        assert!(near(j, 37.11, 0.005) && near(s.rate, 4.0 * 650.0 * j / (PI * d.powi(3) * 4.0), 1e-12), "{}", s.rate);
        // At full stroke every active coil keeps a tenth of its wire: 4 × 0.57 to spare at least.
        assert!(s.coil.to_solid() - s.preload - plan.stroke >= 4.0 * 0.57 - 1e-9);
        // The reference's coils close up and still clear one another and the collar.
        let rise = coil_rise(&plan);
        assert!(near(rise - plan.stroke / 4.0, coil_pitch(&plan), 1e-12) && coil_pitch(&plan) >= s.wire + 0.4, "{rise}");
        let top = plan.z_end + s.wire / 2.0 + 3.0 * rise + coil_pitch(&plan) * (1.0 - seam(s) / (2.0 * PI)) + s.wire / 2.0;
        assert!(near(top + plan.stroke / 4.0, plan.collar_z, 1e-9), "the top coil reaches the collar at full stroke");
        // The lowest coil slides with the perch, the top one a quarter of the way.
        assert!(near(coil_share(&plan, 0), 1.0, 1e-12) && near(coil_share(&plan, 3), 1.0 / 4.0, 1e-12));
    }

    #[test]
    fn a_printed_spring_is_sized_to_carry_its_corner_a_third_of_the_way_into_the_stroke() {
        // The default corner, 400 g at 1/10 with the scale's cube, through a ratio of 0.6: the
        // most coils whose thickest wire carries it (6 and 5 cannot: 0.13 and 0.28 N/mm for the
        // 0.51 asked), and the thinnest wire that does. It sags at most a third of the stroke
        // where a spring that fits can carry it so, at every scale, and in PETG never as far as two
        // thirds (nylon, softer, sags 0.73 of a 1/18 shock's stroke on the stiffest that fits).
        for n in [8.0, 10.0, 12.0, 16.0, 18.0, 24.0, 28.0] {
            for values in [json!({}), json!({"damper": "oil", "shaft": "steel"}), json!({"lower_end": "eye", "shaft": "steel"}), json!({"spring_print": "in_place"}), json!({"spring_material": "PA"})] {
                let plan = plan_at(values.clone(), n).unwrap();
                let (s, c) = (&plan.spring, plan.corner.unwrap());
                let sag = spring::static_sag(s.rate, s.preload, c.load);
                assert!(sag < SOFT * plan.stroke || (values.get("spring_material").is_some() && n >= 18.0), "1/{n} {values}: {sag} of {}", plan.stroke);
                // A tenth thinner, or a coil more, would sag past a third, unless it is three
                // printed lines thin already.
                let thinner = spring::diamond_rate(s.plastic.unwrap().shear, s.wire - 0.1, 2.0 * s.inner + s.wire - 0.1, s.coil.coils);
                if sag <= SAG * plan.stroke + 1e-9 && s.wire - 0.1 >= 3.0 * 0.42 {
                    assert!(spring::static_sag(thinner, s.preload, c.load) > SAG * plan.stroke - 1e-9, "1/{n} {values}: {} would do", s.wire - 0.1);
                }
            }
        }
        // At 1/10 it sags 9.27 mm, 0.31 of its stroke; at 1/8 4 coils of 7.3, at 1/16 3 of 3.5.
        let plan = plan_at(json!({}), 10.0).unwrap();
        assert!(near(spring::static_sag(plan.spring.rate, plan.spring.preload, plan.corner.unwrap().load), 9.27, 0.01));
        let at = |n: f64| plan_at(json!({}), n).map(|p| (p.spring.coil.coils, p.spring.wire)).unwrap();
        assert_eq!((at(8.0), at(16.0)), ((4.0, 7.3), (3.0, 3.5)));
        // The corner's mass matters: twice as heavy, a stiffer spring; a light one, more coils.
        let heavy = plan_at(json!({"mass": 800}), 10.0).unwrap().spring;
        let light = plan_at(json!({"mass": 100}), 10.0).unwrap().spring;
        assert!(heavy.rate > 1.9 * plan.spring.rate && light.rate < plan.spring.rate && light.coil.coils > 4.0, "{heavy:?} {light:?}");
        // Coils given, the wire carries the corner with them; a wire given, the coils do.
        let three = plan_at(json!({"coils": 3}), 10.0).unwrap().spring;
        let five_mm = plan_at(json!({"wire": 5}), 10.0).unwrap().spring;
        assert!(three.coil.coils == 3.0 && three.wire < 5.7 && five_mm.wire == 5.0 && five_mm.coil.coils == 3.0, "{three:?} {five_mm:?}");
        // Without a wheel there is no corner to carry: 6 coils of the scale's 4 mm wire.
        let free = plan_at(json!({"ratio": 0}), 10.0).unwrap();
        assert!(free.corner.is_none() && free.spring.coil.coils == 6.0 && free.spring.wire == 4.0);
    }

    #[test]
    fn the_cap_and_the_collar_run_in_the_body_s_thread() {
        let plan = plan_at(json!({}), 10.0).unwrap();
        let t = plan.thread;
        // A 2 mm pitch at 1/10, its 90° ridge 1.4 wide and 0.7 deep; the nuts clear it by half the
        // hole compensation and the sliding fit.
        assert_eq!((t.pitch, t.base, t.height), (2.0, 1.4, 0.7));
        assert!(near(t.clearance, 0.275, 1e-12));
        // The groove is narrower than the pitch, so its coil never meets itself, and wider than the
        // ridge by the clearance on each flank.
        let w = t.groove_width(plan.body_r, plan.cap_in);
        assert!(w < 0.98 * t.pitch && w > t.base - 2.0 * t.clearance, "{w}");
        // Where a nut's groove starts, the ridge passes through it: the phase is the ridge's turn at
        // that height.
        let ridge = plan.z_body + plan.thread_from + t.base / 2.0;
        assert!(near(plan.phase(ridge), 0.0, 1e-9) && near(plan.phase(ridge + 0.5), PI / 2.0, 1e-9));
        assert!(near(plan.phase(ridge - 0.5), 1.5 * PI, 1e-9));
        // The collar sits under the cap's skirt and can screw down by the thread left below it.
        assert!(plan.collar_z + plan.collar_t <= plan.z_cap() - 0.5 + 1e-9 && plan.collar_down >= 1.0);
    }

    #[test]
    fn shocks_build_from_the_scale_from_1_8_to_1_28() {
        for n in [8.0, 10.0, 12.0, 16.0, 18.0, 24.0, 28.0] {
            for damper in ["friction", "oil", "air", "none"] {
                let shaft = if matches!(damper, "oil" | "air") { "steel" } else { "printed" };
                for ends in [("eye", "cup"), ("cup", "eye"), ("eye", "eye")] {
                    let values = json!({"damper": damper, "shaft": shaft, "upper_end": ends.0, "lower_end": ends.1});
                    let plan = plan_at(values.clone(), n).unwrap_or_else(|e| panic!("1/{n} {values}: {e:?}"));
                    assert!(near(plan.z_upper(), plan.length, 1e-9), "1/{n} {values}");
                    let ratio = plan.stroke / plan.length;
                    assert!((0.2 - 1e-9..=0.31 + 0.25 / plan.length).contains(&ratio), "1/{n} {values}: {ratio}");
                }
            }
            // A bought spring too.
            plan_at(json!({"spring": "bought"}), n).unwrap_or_else(|e| panic!("1/{n} bought: {e:?}"));
        }
        // At 1/8 it is 119 long, at 1/16 59, and never under 48.
        assert_eq!(plan_at(json!({}), 8.0).unwrap().length, 119.0);
        assert_eq!(plan_at(json!({}), 16.0).unwrap().length, 59.0);
        assert_eq!(plan_at(json!({}), 28.0).unwrap().length, 48.0);
    }

    #[test]
    fn print_points_lie_deep_in_their_bed_faces() {
        use crate::kit::PRINT_FACE_MARGIN;
        // At the smallest scale and with the widest bed chamfer, every part keeps a flat face round
        // the point it is marked at.
        for n in [8.0, 10.0, 28.0] {
            for foot in [0.15, 0.2, 0.3] {
                let mut ctx = Ctx { scale: Scale { n }, ..Ctx::defaults() };
                ctx.printer.elephant_foot = foot;
                let c = ctx.bed_chamfer();
                for values in [json!({}), json!({"damper": "oil", "shaft": "steel"}), json!({"damper": "none"})] {
                    let e = entry();
                    let p = Params::check(&e, &values).unwrap();
                    let plan = plan(&p, &ctx).unwrap();
                    let ring = |inner: f64, outer: f64| (outer - inner) / 2.0;
                    let slide = shaft_slide(&plan.shaft, &ctx) / 2.0;
                    // The body's floor, the cap's skirt, the collar and the lower end's perch: rings
                    // between a mouth (or the groove's reach) and the foot's chamfer.
                    let rg = plan.thread.apex(plan.body_r);
                    for (what, depth) in [
                        ("body", ring(slide + c, plan.body_r - c)),
                        ("cap", ring(rg, plan.cap_out - c)),
                        ("collar", ring(rg, plan.collar_r - c)),
                        ("end", ring(plan.hole_r + c, plan.perch_r - c)),
                        ("piston", ring(plan.hole_r + 0.3, plan.piston_r - c) - 0.15),
                        ("spring", plan.spring.wire / 2.0),
                    ] {
                        assert!(depth >= PRINT_FACE_MARGIN, "1/{n} foot {foot} {values} {what}: {depth}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_reply_gives_the_corner_s_sag_and_warns_when_the_spring_is_too_soft() {
        let run = |values: Value, scale: &str| {
            let mut h = crate::tests::Fake::default();
            h.set_param("omi_scale", scale, "");
            super::super::execute(&mut h, "shock", &values).unwrap()
        };
        // The spring's warnings, not the layers' (a weak load's line goes on "weak, about ...").
        let warnings = |out: &Value| out.get("warnings").and_then(Value::as_array).map_or(0, |w| w.iter().filter(|w| !w.as_str().unwrap_or_default().contains(": weak, ")).count());
        // The default 1/10 shock: 400 g through 0.6 is 6.54 N at the shock, which sags the
        // 0.535 N/mm spring 9.27 mm past its preload, 0.31 of the stroke, 15.45 at the wheel.
        let out = run(json!({}), "10");
        let wheel = &out["wheel"];
        assert_eq!((wheel["load_at_shock_n"].clone(), wheel["static_sag_mm"].clone()), (json!(6.538), json!({"shock": 9.27, "wheel": 15.45})), "{wheel}");
        assert_eq!((wheel["sag_of_stroke"].clone(), wheel["wheel_travel_mm"].clone()), (json!(0.314), json!(49.17)), "{wheel}");
        assert_eq!(warnings(&out), 0, "{out}");
        // Six coils of 4 mm, the spring the shock had: 3.4 N at full stroke for the 6.54 it
        // needs, so the corner sits on its bump stop, and the reply says so.
        let out = run(json!({"coils": 6, "wire": 4}), "10");
        assert_eq!(out["wheel"]["static_sag_mm"]["shock"], json!(29.5));
        assert!(out["warnings"][0].as_str().unwrap().starts_with("the spring cannot carry the corner: 400 g through a ratio of 0.6 needs 6.54 N"), "{}", out["warnings"]);
        // The default bought spring, 0.35 N/mm, on a 1/8 corner of 781 g: 0.89 of the stroke.
        let out = run(json!({"spring": "bought"}), "8");
        assert!(out["warnings"][0].as_str().unwrap().starts_with("the corner sags 32.77 mm of the shock's 37 mm stroke (89 %), more than two thirds"), "{}", out["warnings"]);
        // Without a wheel there is no corner, no sag and no warning.
        let out = run(json!({"ratio": 0}), "10");
        assert!(out.get("wheel").is_none() && warnings(&out) == 0, "{out}");
    }

    #[test]
    fn a_lower_eye_stands_on_a_45_degree_cone_that_carries_its_square_foot() {
        // The eye's foot is a square 6.75 across, its corners 4.77 from the axis; the stem under
        // it is the shaft's hole and 1.6 (3.175 on a 3 mm steel rod, 2.675 on a 2 mm one at 1/28,
        // 3.775 on the printed 4 mm shaft). The stem widens at 45° to round the corners.
        let mut checked = 0;
        for n in [8.0, 10.0, 16.0, 28.0] {
            for values in [json!({"lower_end": "eye"}), json!({"lower_end": "eye", "shaft": "steel"}), json!({"lower_end": "eye", "shaft": "steel", "damper": "oil"}), json!({"lower_end": "eye", "shaft_diameter": 6})] {
                // A 6 mm shaft is refused in the small scales' 8 mm bore.
                let Ok(plan) = plan_at(values.clone(), n) else { continue };
                checked += 1;
                let (base, foot) = (plan.perch_t - 0.01, plan.z_end - plan.eye.outer);
                let pts = eye_stem(&plan, base, foot);
                // From the perch to the eye's foot, round its corners there, at least the stem's
                // radius all the way up, and no side leaning out more than 45°.
                assert!(pts.iter().all(|p| p[1] >= base - 1e-9 && p[1] <= foot + 1e-9), "1/{n} {values}: {pts:?}");
                let top = pts.iter().filter(|p| (p[1] - foot).abs() < 1e-9).map(|p| p[0]).fold(0.0, f64::max);
                assert!(top >= plan.eye.outer * SQRT_2 + 0.05, "1/{n} {values}: {top}");
                assert!(pts[1][0] >= plan.stem_r - 1e-9, "1/{n} {values}: {pts:?}");
                for w in pts[1..pts.len() - 1].windows(2) {
                    let (dr, dz) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
                    assert!(dz >= -1e-9 && dr <= dz + 1e-9, "1/{n} {values}: {w:?} leans past 45°");
                }
            }
        }
        assert!(checked >= 13, "{checked}");
        // As the run draws it: on a 3 mm steel rod the stem's section reaches 4.87 at the foot.
        let mut h = crate::tests::Fake::default();
        super::super::execute(&mut h, "shock", &json!({"lower_end": "eye", "shaft": "steel"})).unwrap();
        let section = h.sketch("Shock end 95 stem section").unwrap();
        let reach = section.iter().flat_map(|p| p.sample(0.1)).map(|p| p[0].abs()).fold(0.0, f64::max);
        let eye = Eye::for_m3(&Ctx::defaults());
        assert!((reach - (eye.outer * SQRT_2 + 0.1)).abs() < 1e-6, "{reach}");
    }

    #[test]
    fn a_spring_only_piston_keeps_two_lines_of_wall_round_its_vents() {
        // Between the shaft's hole and the rim, as the oil piston's holes: two lines (0.84 mm) of
        // wall either side of each vent, or no vents. A 6 mm bore round a 3 mm printed shaft has
        // a ring 1.05 mm wide: no vents (a 1 mm vent left 0.025 mm either side).
        let wall = Ctx::defaults().printer.min_wall();
        for n in [8.0, 10.0, 12.0, 16.0, 28.0] {
            for values in [json!({"damper": "none"}), json!({"damper": "none", "shaft": "steel"}), json!({"damper": "none", "bore": 6, "shaft_diameter": 3}), json!({"damper": "none", "bore": 10, "shaft_diameter": 4, "length": 80})] {
                let plan = plan_at(values.clone(), n).unwrap_or_else(|e| panic!("1/{n} {values}: {e:?}"));
                if let Some((count, hole, at)) = plan.piston_holes {
                    assert!(count == 2 && hole >= 1.0 - 1e-9, "1/{n} {values}: {hole}");
                    assert!(at - hole / 2.0 - plan.hole_r >= wall - 1e-9 && plan.piston_r - at - hole / 2.0 >= wall - 1e-9, "1/{n} {values}: {hole} at {at}");
                }
            }
        }
        assert_eq!(plan_at(json!({"damper": "none", "bore": 6, "shaft_diameter": 3}), 10.0).unwrap().piston_holes, None);
        // At 1/10 the ring is 3.55 wide: two vents of 1.8, as wide as the walls leave.
        let vents = plan_at(json!({"damper": "none"}), 10.0).unwrap().piston_holes.unwrap();
        assert!((vents.1 - 1.8).abs() < 1e-9, "{vents:?}");
        // Built without vents, the reply says so.
        let mut h = crate::tests::Fake::default();
        let out = super::super::execute(&mut h, "shock", &json!({"damper": "none", "bore": 6, "shaft_diameter": 3})).unwrap();
        assert_eq!(out["piston"]["vents"], json!({"count": 0}));
        assert!(!h.features().iter().any(|f| f.ends_with("piston 95 holes")), "{:?}", h.features());
        assert!(out["notes"].as_array().unwrap().iter().any(|n| n.as_str().unwrap().contains("too small for vents")), "{}", out["notes"]);
    }

    #[test]
    fn a_bought_spring_s_collar_goes_where_its_free_length_gives_the_preload() {
        let plan = plan_at(json!({"spring": "bought", "spring_length": 60, "spring_od": 22, "spring_wire": 1.2, "spring_rate": 0.5}), 10.0).unwrap();
        let s = &plan.spring;
        assert!(!s.printed && s.rate == 0.5 && s.outer == 11.0);
        // 60 free, 2.95 of preload: fitted 57.05, so the collar sits 57.05 over the perch.
        assert!(near(s.installed, 57.05, 1e-9) && near(plan.collar_z - plan.z_end, 57.05, 1e-9));
        // Eight coils when none are given, closed and ground: solid at ten of 1.2.
        assert!(s.coil.coils == 8.0 && near(s.coil.solid(), 12.0, 1e-9));
    }

    #[test]
    fn shocks_refuse_what_cannot_be_built() {
        let refused = |values: Value| match plan_at(values.clone(), 10.0) {
            Err(Failure::Input(field, why)) => {
                assert!(!why.is_empty());
                field
            }
            other => panic!("{values}: {other:?}"),
        };
        assert_eq!(refused(json!({"stroke": 15})), "stroke");
        assert_eq!(refused(json!({"stroke": 37})), "stroke");
        assert_eq!(refused(json!({"damper": "oil"})), "shaft");
        assert_eq!(refused(json!({"shaft_diameter": 2.5})), "shaft_diameter");
        assert_eq!(refused(json!({"shaft": "steel", "shaft_diameter": 7})), "shaft_diameter");
        assert_eq!(refused(json!({"length": 40})), "length");
        assert_eq!(refused(json!({"coils": 15, "wire": 4})), "coils");
        assert_eq!(refused(json!({"coils": 15, "length": 60})), "coils");
        assert_eq!(refused(json!({"wire": 1})), "wire");
        assert_eq!(refused(json!({"spring": "bought", "spring_od": 16})), "spring_od");
        assert_eq!(refused(json!({"spring": "bought", "spring_length": 30})), "spring_length");
        assert_eq!(refused(json!({"damper": "oil", "shaft": "steel", "piston_hole": 3})), "piston_hole");
    }

    fn pipe(more: Value) -> Value {
        let mut values = json!({"damper": "oil", "shaft": "steel", "body": "pipe"});
        for (k, v) in more.as_object().unwrap() {
            values[k] = v.clone();
        }
        values
    }

    #[test]
    fn a_pipe_to_suit_the_scale_is_the_metric_one_nearest_the_printed_bore() {
        let key = |n: f64| pipe_for_scale(Scale { n }).key;
        assert_eq!([key(8.0), key(10.0), key(12.0), key(16.0), key(28.0)], ["p16", "c16", "t12", "t12", "t12"]);
        // Given a bore, the pipe's is overridden; given its outside, the pipe is named by its sizes.
        let plan = plan_at(pipe(json!({"body": "c16", "bore": 12.8})), 10.0).unwrap();
        assert_eq!((plan.bore, plan.pipe.as_ref().unwrap().od), (12.8, 16.0));
        let plan = plan_at(pipe(json!({"body": "c16", "pipe_od": 16.2})), 10.0).unwrap();
        assert_eq!(plan.pipe.as_ref().unwrap().what, "pipe 16.2 × 13 (outside × bore)");
        // Only oil takes a pipe: a pipe asked of another damper is refused, naming the body.
        for damper in ["friction", "air", "none"] {
            let shaft = if damper == "air" { "steel" } else { "printed" };
            match plan_at(json!({"damper": damper, "shaft": shaft, "body": "c16"}), 10.0) {
                Err(Failure::Input("body", why)) => assert!(why.contains("only an oil shock"), "{why}"),
                other => panic!("{damper}: {other:?}"),
            }
        }
        // To suit the scale: the nearest pipe that builds. At 1/8 and 1/10 the nearest; at 1/12
        // tube 12; under it none in the scale's length, refused naming the length tube 10 needs;
        // and at 1/16 in a 75 mm shock tube 10 builds.
        let key = |values: Value, n: f64| plan_at(values, n).map(|p| p.pipe.unwrap().key);
        assert_eq!([key(pipe(json!({})), 8.0).unwrap(), key(pipe(json!({})), 10.0).unwrap(), key(pipe(json!({})), 12.0).unwrap()], ["p16", "c16", "t12"]);
        assert_eq!(key(pipe(json!({"length": 80})), 16.0).unwrap(), "t12");
    }

    #[test]
    fn pipe_shocks_add_up_seal_by_the_rules_and_keep_every_layer_wet_or_dry() {
        // Every pipe at every scale, with each end at the top, its spring printed or bought: each
        // builds or is refused for a named input, and those that build are checked.
        let mut built = std::collections::BTreeSet::new();
        for n in [8.0, 10.0, 12.0, 16.0, 18.0, 24.0, 28.0] {
            for body in ["pipe", "c16", "c20", "c25", "p16", "p20", "s40", "t12"] {
                for (ends, spring) in [(("eye", "cup"), "printed"), (("cup", "eye"), "printed"), (("eye", "cup"), "bought")] {
                    let values = pipe(json!({"body": body, "upper_end": ends.0, "lower_end": ends.1, "spring": spring}));
                    let plan = match plan_at(values.clone(), n) {
                        Ok(plan) => plan,
                        Err(Failure::Input(..)) => continue,
                        Err(e) => panic!("1/{n} {values}: {e:?}"),
                    };
                    built.insert(format!("1/{n} {body}"));
                    let b = plan.pipe.as_ref().unwrap();
                    let ctx = Ctx { scale: Scale { n }, ..Ctx::defaults() };
                    let pr = &ctx.printer;
                    // Mount to mount, and the pipe from the lower cap's slot to the upper's.
                    assert!(near(plan.z_upper(), plan.length, 1e-9), "1/{n} {values}");
                    assert!(near(b.length, b.z_up + b.up_roof - (b.z_low + b.low_floor), 1e-9));
                    // The piston strokes between the lower cap and the air under the upper.
                    assert!(plan.z_piston() + plan.piston_t + plan.stroke + 1.0 + b.air_len <= b.z_up + 1e-9, "1/{n} {values}");
                    // The glands, by the rules.
                    for (g, motion) in [(&b.ring, Motion::Static), (&b.seal, Motion::Dynamic)] {
                        let (least, most, _) = motion.squeeze();
                        assert_eq!(g.motion, motion);
                        assert!((least - 1e-9..=most + 1e-9).contains(&g.squeeze), "1/{n} {body}: {g:?}");
                        assert!((-oring::MAX_PRESSED - 1e-9..=oring::MAX_STRETCH + 1e-9).contains(&g.stretch), "1/{n} {body}: {g:?}");
                        assert!(g.fill <= oring::MAX_FILL + 1e-9, "1/{n} {body}: {g:?}");
                    }
                    // The groove is widened by the hole's compensation.
                    assert!(near(b.width, b.ring.width + pr.hole_comp, 1e-9));
                    // Upper cap: its hollow ends under the groove, its screws' holes over the
                    // groove's roof (the dry side), 0.8 clear of it from the pilot or the hole
                    // drilled through the pipe, whichever is larger.
                    let roof = b.up_groove + b.width + (b.plug_r - b.seat_r);
                    let top = crate::kit::teardrop_top(b.pilot / 2.0, Tip::Pointed, pr.layer / 2.0);
                    assert!(b.up_hollow <= b.up_groove + 1e-9);
                    assert!(b.up_screws - (b.pilot / 2.0).max(M2_DRILL / 2.0) >= roof + 0.8 - 1e-9);
                    assert!(b.up_roof - b.up_screws >= 3.5 - 1e-9);
                    assert!(b.up_top >= b.up_roof + (b.skirt_in - b.bore / 2.0) + 1.6 - 1e-9);
                    // Lower cap: both grooves' floors in one layer, over the screws' holes, and two
                    // lines between them.
                    assert!(b.low_screws + top.max(M2_DRILL / 2.0) <= b.low_groove - 0.8 + 1e-9);
                    assert!(b.seat_r - b.seal_r >= pr.min_wall() - 1e-9);
                    assert!(b.low_wet >= b.low_groove + b.width + (b.plug_r - b.seat_r) + 0.8 - 1e-9);
                    band_clears_the_holes(b, roof, top, &format!("1/{n} {body}"));
                    // The screws: each the longest that its hole takes, 1.5 mm of its thread in
                    // the plug, its tip two lines clear of the shaft's hole.
                    let slide = shaft_slide(&plan.shaft, &ctx) / 2.0;
                    let depth = b.skirt_r - (b.plug_r - b.engage);
                    assert!(b.screw_len <= depth + 1e-9 && m2_length(depth) == Some(b.screw_len), "1/{n} {body}: M2 × {} in {depth}", b.screw_len);
                    assert!(b.thread_in >= 1.5 - 1e-9 && near(b.thread_in, b.screw_len - (b.skirt_r - b.plug_r), 1e-9));
                    assert!(b.skirt_r - b.screw_len >= slide + pr.min_wall() - 1e-9, "1/{n} {body}: the tip at {}", b.skirt_r - b.screw_len);
                    // The spring, printed or bought, slides past the lower cap's screw heads half
                    // a millimetre clear.
                    assert!(plan.spring.inner >= b.skirt_r + M2_HEAD + 0.5 - 1e-9, "1/{n} {values}: {} inside", plan.spring.inner);
                    // The sleeve hangs from the upper cap clear of the lower cap's skirt, and the
                    // collar stays on it through its adjustment.
                    assert!(near(plan.z_body + b.sleeve_len, b.z_up, 1e-9));
                    assert!(plan.z_body >= b.z_low + b.low_skirt + 1.0 - 1e-9, "1/{n} {values}");
                    assert!(plan.collar_z >= plan.z_body - 1e-9 && plan.collar_z + plan.collar_t <= b.z_up - 0.5 + 1e-9, "1/{n} {values}");
                    // The air: at least twice the shaft's volume through the stroke.
                    let shaft = PI * plan.shaft.diameter.powi(2) / 4.0 * plan.stroke;
                    assert!(b.air_mm3 >= 2.0 * shaft - 1e-6);
                    assert!(b.pressure.1 > b.pressure.0 && b.pressure.1 < 3.5, "1/{n} {body}: {:?}", b.pressure);
                }
            }
        }
        // What builds in the scale's length: every pipe at 1/8 but tube 12 (its two grooves too
        // close round the shaft), every one at 1/10, the small ones at 1/12, none under.
        let expected: std::collections::BTreeSet<String> = PINNED.iter().map(|s| s.to_string()).collect();
        assert_eq!(built, expected);
    }

    /// The pipe shocks that build in the scale's length, from [`pipe_shocks_add_up_seal_by_the_rules_and_keep_every_layer_wet_or_dry`].
    const PINNED: &[&str] = &[
        "1/8 pipe", "1/8 c16", "1/8 c20", "1/8 c25", "1/8 p16", "1/8 p20", "1/8 s40",
        "1/10 pipe", "1/10 c16", "1/10 c20", "1/10 c25", "1/10 p16", "1/10 p20", "1/10 s40", "1/10 t12",
        "1/12 pipe", "1/12 c16", "1/12 t12",
    ];

    /// A cap's profile corners round the screws ([`BAND`]) cross each hole well inside it, 0.3 mm
    /// at least from where a seam would touch the pilot's circle, and between the profile's other corners.
    fn band_clears_the_holes(b: &PipeBody, roof: f64, top: f64, what: &str) {
        assert!(b.band.iter().all(|&d| d <= b.pilot / 2.0 - 0.3 && d <= top - 0.3), "{what}: {:?} in a {} mm pilot", b.band, b.pilot);
        assert!(b.up_screws - b.band[0] > roof + 1e-6 && b.up_screws + b.band[1] < b.up_roof - 1e-6, "{what}: upper cap");
        assert!(b.low_screws - b.band[0] > b.low_floor + 1e-6 && b.low_screws + b.band[1] < b.low_skirt.min(b.low_groove) - 1e-6, "{what}: lower cap");
    }

    #[test]
    fn the_corners_round_the_screws_clear_the_holes_at_every_hole_compensation() {
        let mut checked = 0;
        for n in [8.0, 10.0, 12.0] {
            for body in ["pipe", "c16", "c20", "c25", "p16", "p20", "s40", "t12"] {
                for k in 0..=10 {
                    let mut ctx = Ctx { scale: Scale { n }, ..Ctx::defaults() };
                    ctx.printer.hole_comp = f64::from(k) / 10.0;
                    let e = entry();
                    let values = pipe(json!({"body": body}));
                    let p = Params::check(&e, &values).unwrap();
                    let Ok(plan) = plan(&p, &ctx) else { continue };
                    let b = plan.pipe.as_ref().unwrap();
                    let roof = b.up_groove + b.width + (b.plug_r - b.seat_r);
                    let top = crate::kit::teardrop_top(b.pilot / 2.0, Tip::Pointed, ctx.printer.layer / 2.0);
                    band_clears_the_holes(b, roof, top, &format!("1/{n} {body} hole_comp {}", ctx.printer.hole_comp));
                    checked += 1;
                }
            }
        }
        // 3 scales of 8 bodies, 11 compensations each: those that build in the scale's length.
        assert_eq!(checked, 143);
    }

    #[test]
    fn the_default_pipe_shock_takes_conduit_16_and_rings_to_suit() {
        let plan = plan_at(pipe(json!({})), 10.0).unwrap();
        let b = plan.pipe.as_ref().unwrap();
        assert_eq!((b.key, b.od, b.bore), ("c16", 16.0, 13.0));
        assert_eq!((b.ring.ring.name(), b.seal.ring.name()), ("10.5 × 1.5".to_string(), "3 × 1".to_string()));
        assert!(near(b.ring.squeeze, 0.22, 0.005) && near(b.seal.squeeze, 0.15, 1e-9) && b.seal.stretch == 0.0);
        // The air the cap squeezes going home past its screws: about 1 bar over the air outside at
        // rest, 2.1 at full stroke, as the README says.
        assert!(near(b.pressure.0, 1.0, 0.05) && near(b.pressure.1, 2.1, 0.05), "{:?}", b.pressure);
        // The rest of the shock as a printed one: the same length, a stroke the caps leave.
        assert_eq!((plan.length, plan.stroke), (95.0, 22.5));
        // With the user's 11 × 1.5 on the caps and 3 × 1.5 on the shaft.
        let plan = plan_at(pipe(json!({"ring": "1.5", "ring_id": 11, "seal": "1.5", "seal_id": 3})), 10.0).unwrap();
        let b = plan.pipe.as_ref().unwrap();
        assert_eq!((b.ring.ring.name(), b.seal.ring.name()), ("11 × 1.5".to_string(), "3 × 1.5".to_string()));
        assert!(near(b.ring.stretch, -0.03, 1e-9) && (0.15..=0.3).contains(&b.ring.squeeze), "{:?}", b.ring);
    }

    #[test]
    fn a_shock_without_a_body_builds_as_it_did() {
        // Records and scripts from before the pipe: a printed body, the same host calls.
        let run = |values: Value| {
            let mut h = crate::tests::Fake::default();
            super::super::execute(&mut h, "shock", &values).unwrap();
            h.calls
        };
        for values in [json!({"damper": "oil", "shaft": "steel"}), json!({"damper": "oil", "shaft": "steel", "oil_cap": "emulsion"}), json!({})] {
            let mut printed = values.clone();
            printed["body"] = json!("printed");
            assert_eq!(run(values.clone()), run(printed), "{values}");
        }
        // A printed body given to a damper without oil changes nothing either.
        assert_eq!(run(json!({"body": "printed"})), run(json!({})));
    }

    #[test]
    fn a_pipe_shock_builds_its_caps_sleeve_gauge_and_bought_parts() {
        let mut h = crate::tests::Fake::default();
        let out = super::super::execute(&mut h, "shock", &pipe(json!({}))).unwrap();
        let bodies: Vec<String> = h.bodies().into_iter().map(|(b, _)| b).collect();
        for name in ["Shock cap 95", "Shock lower cap 95", "Shock sleeve 95", "Pipe gauge 13", "Shock collar 95", "Shock piston 95", "Shock end 95", "O-ring 10.5 x 1.5 (reference)", "O-ring 3 x 1 (reference)"] {
            assert!(bodies.iter().any(|b| b.starts_with(name)), "{name}: {bodies:?}");
        }
        assert!(bodies.iter().any(|b| b.starts_with("Pipe 16 x 13 x ")), "{bodies:?}");
        assert!(!bodies.iter().any(|b| b.starts_with("Shock body")), "{bodies:?}");
        // The reply: the cut, the gauge, the glands, the screws, the oil and the steps.
        assert_eq!(out["body"]["kind"], json!("pipe"));
        assert_eq!(out["body"]["cut_length_mm"], json!(round(plan_at(pipe(json!({})), 10.0).unwrap().pipe.unwrap().length)));
        assert_eq!(out["gauge"]["steps_mm"], json!([12.6, 12.8, 13.0, 13.2, 13.4]));
        assert_eq!(out["o_rings"]["glands"][0]["ring"], json!("10.5 × 1.5"));
        assert_eq!(out["o_rings"]["glands"][1]["squeeze_pct"], json!(15.0));
        let hardware = out["hardware"].to_string();
        for want in ["PVC conduit 16, cut", "2 × O-ring 10.5 × 1.5", "1 × O-ring 3 × 1", "4 × M2 × 6 ", "VMQ", "silicone shock oil"] {
            assert!(hardware.contains(want), "{want}: {hardware}");
        }
        assert!(out["assembly"].as_array().unwrap().len() >= 8);
        assert!(out["print"]["settings"].as_str().unwrap().contains("100 % infill"));
        // Print faces on the bed for the printed parts; none for the bought ones.
        for (body, _, at) in &h.print_faces {
            assert!(!body.contains("(reference)"), "{body}");
            assert_eq!(at[2], json!(0.0), "{body}");
        }
        // The upper cap is what turns about the mount; the rest of the pipe is fixed on it.
        assert_eq!(h.joints.iter().filter(|j| j.kind == "slider").count(), 1 + plan_at(pipe(json!({})), 10.0).unwrap().spring.coil.coils as usize);
    }

    #[test]
    fn the_largest_pipe_shock_stays_within_its_host_calls() {
        // SolidCraft gives a run 256 host calls. Each coil of the spring on the shock is a call or
        // two, so the worst is the most coils the form takes, 15, at 1/8 on the widest pipe, with
        // cups at both ends (the most features): it must build, and within the calls.
        let calls = |values: Value| {
            let mut h = crate::tests::Fake::default();
            h.set_param("omi_scale", "8", "");
            super::super::execute(&mut h, "shock", &values).unwrap_or_else(|e| panic!("{values}: {e:?}"));
            h.calls.len()
        };
        let worst = calls(pipe(json!({"body": "c25", "coils": 15, "upper_end": "cup", "lower_end": "cup"})));
        // No other pipe, end or coil count takes more.
        for body in ["c16", "c20", "c25", "p16", "p20", "s40"] {
            for coils in [6, 10, 15] {
                for ends in [("cup", "cup"), ("eye", "eye")] {
                    let n = calls(pipe(json!({"body": body, "coils": coils, "upper_end": ends.0, "lower_end": ends.1})));
                    assert!(n <= worst, "{body} {coils} coils {ends:?}: {n} over {worst}");
                }
            }
        }
        assert!(worst <= 256, "{worst} host calls");
        eprintln!("the largest pipe shock: {worst} host calls");
    }

    #[test]
    fn pipe_shocks_refuse_what_cannot_seal_or_fit() {
        let refused = |values: Value, n: f64| match plan_at(values.clone(), n) {
            Err(Failure::Input(field, why)) => (field, why),
            other => panic!("{values}: {other:?}"),
        };
        // A ring that cannot seal the bore names the ones that would.
        let (field, why) = refused(pipe(json!({"ring": "1.5", "ring_id": 9})), 10.0);
        assert_eq!(field, "ring_id");
        assert!(why.contains("9 × 1.5") && why.contains("seal the bore"), "{why}");
        let (field, why) = refused(pipe(json!({"seal_id": 2.5})), 10.0);
        assert_eq!(field, "seal_id");
        assert!(why.contains("seal the shaft"), "{why}");
        assert_eq!(refused(pipe(json!({"pipe_od": 13.5})), 10.0).0, "pipe_od");
        // A bought spring that clears the sleeve's thread but not the lower cap's screw heads.
        let (field, why) = refused(pipe(json!({"spring": "bought", "spring_od": 25})), 10.0);
        assert!(field == "spring_od" && why.contains("screw heads"), "{why}");
        assert_eq!(refused(pipe(json!({"spring_print": "in_place"})), 10.0).0, "spring_print");
        assert_eq!(refused(pipe(json!({"bore": 5.5})), 10.0).0, "bore");
        // Too big a pipe for the scale's length.
        let (field, why) = refused(pipe(json!({"body": "c25"})), 12.0);
        assert!(field == "length" && why.contains("a 25 mm pipe's caps"), "{why}");
        // Under 1/12 no pipe to suit the scale builds in the scale's length: the refusal names the
        // length the nearest, tube 12, needs, as the README says.
        let (field, why) = refused(pipe(json!({})), 16.0);
        assert!(field == "length" && why.contains("a 12 mm pipe's caps") && why.ends_with("from 76 mm"), "{why}");
    }
}
