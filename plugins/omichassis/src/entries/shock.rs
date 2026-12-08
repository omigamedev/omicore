//! Coil-over shock absorbers (plan, section 6.2, `shock`; the visual plan's `shock` card): a
//! printed body, cap and collar, a piston on a printed or a steel shaft, damped by an O-ring's
//! friction, by oil through the piston's holes (O-ring seals, a bladder or an air gap), by sealed
//! air, or not at all; a printed spring of diamond wire, sized to carry the corner a third of the
//! way into the stroke, or a bought one, the reply giving the corner's sag; and ends that fit the
//! arms' shock holes (a ball cup over a ball stud) and a tower's holes (an eye on an M3 screw).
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
    let printed = || When::NoneOf("spring", &["bought"]);
    let bought = || When::Is("spring", "bought");
    let cups = || When::NoneOf("lower_end", &["eye"]).or(When::Is("upper_end", "cup"));
    let mut f = vec![
        choice("damper", "Damper", "friction", &DAMPERS).help("What damps the shock: an O-ring's friction, oil through the piston, sealed air, or nothing").link(readme::SHOCKS).section("Shock"),
        num("length", "Length, eye to eye (mm, 0 = from the scale)", 0.0, 0.0, 200.0).help("From mount to mount, extended, in mm. 0: 95 at 1/10; 1/10 buggies run 85 to 105, crawlers 90 to 120").link(readme::SHOCKS),
        num("stroke", "Stroke (mm, 0 = 0.31 × the length)", 0.0, 0.0, 80.0)
            .help("How far it compresses, in mm: 0.2 to 0.4 of its length, and RC shocks share 0.31. The ends and the body set the most it can be")
            .link(readme::SHOCKS),
        num("bore", "Body bore (mm, 0 = from the scale)", 0.0, 0.0, 30.0).help("The bore the piston runs in, in mm: 12 at 1/10, from 6 to 30"),
        choice("shaft", "Shaft", "printed", &SHAFTS).help("What the piston and the lower end ride on: a printed shaft, or a bought steel rod, which oil and air need").link(readme::DAMPERS),
        num("shaft_diameter", "Shaft Ø (mm, 0 = from the scale)", 0.0, 0.0, 10.0).help("In mm. 0: 4 at 1/10 printed, 3 for a steel rod"),
        choice("oil_cap", "Over the oil", "bladder", &OIL_CAPS).help("What takes up the shaft's volume as it goes in: a bought bladder, or a gap of air").link(readme::DAMPERS).when(oil()),
        int("piston_holes", "Piston holes", 3, 1, 8).help("Holes through the piston for the oil: more or larger holes damp less").when(oil()),
        num("piston_hole", "Piston hole Ø (mm, 0 = to suit the bore)", 0.0, 0.0, 3.0).help("Each hole, in mm, before hole compensation. 0: 1.4 in a 12 mm bore; Pro-Line's pistons have 1.4, 1.6 and 1.8").when(oil()),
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
    let bore = sized(p.num("bore"), 12.0, 8.0, 0.5, ctx.scale);
    if bore < 6.0 {
        return Err(Failure::Input("bore", format!("is {} mm: a printed bore under 6 mm leaves no room for a piston", mm(bore))));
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
    let body_r = bore_drawn / 2.0 + wall;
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
    let seal = if damper.sealed() {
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
    let fixed = z_end + bump + (cap_top - skirt) + upper_reach;
    let inside = floor + bump + piston_t + 1.0;
    let most = (((length - fixed - inside) / 2.0).max(0.0) * 2.0).floor() / 2.0;
    let stroke = if p.num("stroke") > 0.0 { p.num("stroke") } else { (((0.31 * length) * 2.0).round() / 2.0).min(most) };
    if p.num("stroke") <= 0.0 && stroke < 0.2 * length - 1e-9 {
        let least = (fixed + inside) / 0.6;
        return Err(Failure::Input("length", format!("is {} mm: with these ends and this bore a shock strokes a fifth of its length from {} mm", mm(length), mm(least.ceil()))));
    }
    let ratio = stroke / length;
    if !(0.2 - 1e-9..=0.4 + 1e-9).contains(&ratio) {
        return Err(Failure::Input("stroke", format!("is {} mm, {:.2} of the length: a shock's stroke is 0.2 to 0.4 of it, {} to {} mm", mm(stroke), ratio, mm(0.2 * length), mm(0.4 * length))));
    }
    if stroke > most + 1e-9 {
        return Err(Failure::Input("stroke", format!("is {} mm: a {} mm shock with these ends and this bore strokes {} mm at most", mm(stroke), mm(length), mm(most))));
    }
    let body_len = length - fixed - stroke;
    let collar_t = ctx.layers((2.0 * pitch).max(4.0));
    let adjust = ctx.scale.size(8.0, 3.0, 0.5).min(body_len - skirt - collar_t - 1.5);
    if adjust < 1.0 {
        return Err(Failure::Input("length", format!("is {} mm: the body is too short for the cap's and the collar's thread", mm(length))));
    }
    let thread_len = skirt + collar_t + adjust + 1.0;
    let thread_from = body_len - thread_len;
    let thread_turns = (thread_len - 0.5 - thread.base) / pitch;
    let z_body = z_end + stroke + bump;
    let z_top = z_body + body_len;
    let collar_z = z_top - skirt - 0.5 - collar_t;
    let shaft_len = (z_body + floor + bump + piston_t) - (z_end - hole_depth);

    let corner = corner_of(p, ctx);
    let spring = spring_of(p, ctx, &thread, body_r, z_end, collar_z, adjust, stroke, corner)?;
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
fn spring_of(p: &Params, ctx: &Ctx, thread: &Thread, body_r: f64, z_end: f64, top: f64, adjust: f64, stroke: f64, corner: Option<Corner>) -> Result<Spring, Failure> {
    let pr = &ctx.printer;
    let wanted = stroke * p.num("preload") / 100.0;
    let crest = body_r + thread.height;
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
        let inner = crest + 0.5;
        let od = if p.num("spring_od") > 0.0 { p.num("spring_od") } else { (2.0 * (inner + wire)).ceil() };
        if od / 2.0 - wire < crest + 0.2 {
            return Err(Failure::Input("spring_od", format!("is {} mm: its inside, {} mm, must clear the body's thread, {} mm across", mm(od), mm(od - 2.0 * wire), mm(2.0 * crest))));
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
        let inner = crest + if in_place { pr.gap } else { 1.0 };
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
}

fn stems(plan: &Plan) -> Stems {
    let l = mm(plan.length);
    let s = &plan.spring;
    let spring = format!("Spring {} x {}", mm(2.0 * s.outer), mm(s.coil.free));
    Stems {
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

/// Builds the collar lying flat: a ring with the thread's groove right through. Returns its index.
fn build_collar(run: &mut Run, ctx: &Ctx, plan: &Plan, stem: &str) -> Result<usize, Failure> {
    let (index, name) = run.part(stem)?;
    let (ro, ri, t) = (plan.collar_r, plan.cap_in, plan.collar_t);
    slab(run, &name, "ring", Hand::DRAWN, &|i: f64| vec![circle([0.0, 0.0], ro - i), circle([0.0, 0.0], ri + i)], t, ctx.bed_chamfer(), Op::New)?;
    let from = -plan.thread.pitch;
    groove(run, &name, plan, ri, from, (t + 2.0 * plan.thread.pitch) / plan.thread.pitch, plan.phase(plan.collar_z + from))?;
    let rg = plan.thread.apex(plan.body_r);
    run.print_face([round((rg + ro - ctx.bed_chamfer()) / 2.0), 0.0, 0.0])?;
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
    revolve(run, &name, "disk", hand, [0.0, 0.0], &[polygon(&[[0.0, 0.0], [r - c, 0.0], [r, c], [r, t], [0.0, t]])], Op::New)?;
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
    // Its wire runs round in the layers and is twisted about its own axis as the coils close.
    run.layers(ctx.grain("standing on its end").load(grain::twist("the coils' wire", grain::X)).load(grain::press("the spring", grain::Z)));
    Ok(index)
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
    let mut run = ctx.start(host, &names)?;
    let body = build_body(&mut run, ctx, &plan, &st.body)?;
    run.place(body, Place::shift([0.0, 0.0, round(plan.z_body)]));
    let cap = build_cap(&mut run, ctx, &plan, &st.cap)?;
    run.place(cap, Place::shift([0.0, 0.0, round(plan.z_cap())]));
    let collar = build_collar(&mut run, ctx, &plan, &st.collar)?;
    run.place(collar, Place::shift([0.0, 0.0, round(plan.collar_z)]));
    let piston = build_piston(&mut run, ctx, &plan, &st.piston)?;
    let z_piston = plan.z_body + plan.floor + 1.0;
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
        run.fixed_on(cap, body);
        run.fixed_on(collar, body);
        // The lower end is turned over: up the shock is down its own Z, from its perch face.
        let travel = run.slides_along(end, Some(body), [0.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
        run.limit(travel, 0.0, round(plan.stroke));
        run.fixed_on(piston, end);
        if let Some(s) = shaft {
            run.fixed_on(s, end);
        }
        if let Some(s) = spring {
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
    run.finish(&mut out)?;
    if joints {
        let slide = out["joints"].as_array().and_then(|j| j.iter().find(|n| n.as_str().is_some_and(|s| s.starts_with(&st.end)))).and_then(Value::as_str).unwrap_or("the lower end's slide").to_string();
        out["motion_note"] = json!(format!("drive {slide} from 0 to {} mm to compress the shock: the spring's coils close up with it", mm(plan.stroke)));
    }
    Ok(out)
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
    out["body"] = json!({"bore_mm": round(plan.bore), "bore_drawn_mm": round(plan.bore_drawn), "outside_mm": round(2.0 * plan.body_r), "length_mm": round(plan.body_len)});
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
    match plan.damper {
        Damper::Oil => {
            hardware.push("silicone shock oil: 30 to 40 wt (350 to 500 cSt) to start".into());
            if plan.oil_cap_emulsion() {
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
    if plan.damper == Damper::Oil {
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
}
