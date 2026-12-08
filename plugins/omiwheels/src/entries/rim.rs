//! The rim: one revolved section (the barrel with its lips, bead seats and ridges, the face and the
//! hub), the face's windows, the drive (a hex pocket over the wheel nut's recess, or a slot for an
//! axle's pin), vents, and a beadlock ring with its screws' holes. It prints on its outer face,
//! its axis vertical: the face lies on the bed, the bead seats are round, and every slope that
//! looks down leans 45°.

use super::tire;
use super::{closed, entry, hex_field, insert_field, place_fields, readme, rim_fields, round, section_of, short, spokes_field, tidy, tread_field, warn, Ctx};
use crate::section::{hexagon, spoke_windows, Class, Hex, Section};
use crate::{Failure, Host};
use omicore::grain::{self, Grain};
use omicore::hardware::{self, Clearance, Head, Nut, NutEntry, Size, INSERTS};
use omicore::kit::{hanging_hole, Void};
use omicore::model::{Place, Run};
use omicore::outline::{Piece, P};
use omicore::schema::{choice, flag, int, num, opt, Entry, Opt, Params, When};
use omicore::sketch::{Plane, Sketch};
use serde_json::{json, Value};
use std::f64::consts::PI;

pub fn rim() -> Entry {
    const FACES: [Opt; 4] = [
        opt("spokes", "Spokes").tip("Straight spokes from the hub to the barrel, their windows' corners rounded").image("pictures/face-spokes.png"),
        opt("holes", "Holes").tip("A flat face with round holes in it").image("pictures/face-holes.png"),
        opt("solid", "Solid").tip("A flat face, closed").image("pictures/face-solid.png"),
        opt("dish", "Dish").tip("A cone from the outer lip in to the hub, set back as a deep dish; its slope leans 45°, so it needs the hub's face well inboard").image("pictures/face-dish.png"),
    ];
    const DRIVES: [Opt; 2] = [
        opt("hex", "Hex").tip("A pocket for a bought wheel hex on the inner side, and a recess for the wheel nut on the outer face").image("pictures/drive-hex.png"),
        opt("pin", "Pin").tip("A slot across the hub's inner side for a pin through the axle, as small cars and robots have").image("pictures/drive-pin.png"),
    ];
    const FIXINGS: [Opt; 3] = [
        opt("nut", "Nuts").tip("Hex nuts dropped into pockets on the rim's inner side"),
        opt("insert", "Heat-set inserts").tip("Brass inserts pressed in from the rim's inner side with a soldering iron"),
        opt("tapped", "Tapped in the print").tip("The screws cut their own thread in the rim: no nuts, but it wears if taken apart often"),
    ];
    let pin = || When::Is("drive", "pin");
    let ring = || When::Is("beadlock", "ring");
    let mut shared = rim_fields("Rim").into_iter();
    let (class, bead, width, beadlock) = (shared.next().unwrap(), shared.next().unwrap(), shared.next().unwrap(), shared.next().unwrap());
    let mut f = vec![
        class,
        bead,
        width,
        num("offset", "Offset (mm)", 0.0, -40.0, 40.0)
            .help("Where the hub's face sits from the rim's middle, in mm: positive moves it inboard, towards the car, as RC wheels are sold. 0: centred. A dished face needs it well inboard")
            .link(readme::RIMS),
        num("wall", "Barrel wall (mm, 0 = from the class)", 0.0, 0.0, 6.0).help("The barrel's thickness under the tire, in mm. 0: the class's, 1.4 for most; at least two printed lines"),
        choice("face", "Face", "spokes", &FACES).help("The wheel's face between the hub and the barrel. It lies on the bed when the rim prints").link(readme::FACES).section("Face"),
        // Shown for the default face and drive, so written as none of the others: SolidCraft keeps
        // them when a script leaves the face or the drive out.
        int("spokes", "Spokes", 6, 3, 12).help("How many spokes, or holes in the face. 5 or 6 is usual").when(When::NoneOf("face", &["solid", "dish"])),
        num("spoke_width", "Spoke width (mm, 0 = from the size)", 0.0, 0.0, 50.0)
            .help("Each spoke's width in mm. 0: a third of the room each spoke has, halfway out")
            .when(When::NoneOf("face", &["holes", "solid", "dish"])),
        choice("drive", "Drive", "hex", &DRIVES).help("How the axle turns the wheel: a bought wheel hex in a pocket, or a pin across the axle in a slot").link(readme::DRIVE).section("Drive"),
        hex_field("The wheel hex the rim's pocket takes, across its flats: the hub command makes one. Auto: the class's. The pocket is larger by the printer's snug fit and hole compensation, 0.35 mm on the P2S").when(When::NoneOf("drive", &["pin"])),
        num("axle", "Axle Ø (mm, 0 = from the scale)", 0.0, 0.0, 30.0).help("The axle the wheel turns with, in mm. 0: 5 at 1/10, at least 2").when(pin()),
        num("pin_diameter", "Pin Ø (mm, 0 = from the scale)", 0.0, 0.0, 8.0).help("The pin across the axle, in mm. 0: 2 at 1/10, at least 1").when(pin()),
        num("pin_length", "Pin length (mm, 0 = from the scale)", 0.0, 0.0, 60.0).help("The pin's length, in mm. 0: 10 at 1/10, at least 4").when(pin()),
        beadlock.section("Beadlock"),
        int("beadlock_screws", "Screws (0 = from the size)", 0, 0, 24).help("How many M2 screws (M3 on rims over 70 mm) hold the ring. 0: one every 14 mm or so, 5 to 24").when(ring()),
        choice("beadlock_fixing", "Screws hold in", "nut", &FIXINGS).help("What the ring's screws thread into on the rim's inner side").when(ring()),
        flag("tire", "Build its tire too", false)
            .help("Makes the TPU tire that fits this rim, with its tread and insert, on the rim and joined to it. The tire command makes one alone, with every size")
            .link(readme::TIRES)
            .section("Tire"),
        tread_field().when(When::On("tire")),
        insert_field().when(When::On("tire")),
        spokes_field().when(When::All(vec![When::On("tire"), When::NoneOf("insert", &["printed", "foam", "solid"])])),
        int("vents", "Vent holes", 4, 0, 8).help("Holes 2 mm across through the barrel, under the tire, so air comes and goes as the tire squashes. 4 is usual").link(readme::PRINTING).section("Printing"),
    ];
    f.extend(place_fields(Some((
        "Joints: the wheel turns on its axle",
        "A revolute joint for the rim and rigid ones holding its tire, insert and ring on it, so the wheel turns as one. Clear it to place the parts only",
        Some(When::Any(vec![When::On("tire"), When::Is("beadlock", "ring")])),
    ))));
    entry("rim", "Wheel rim", "Rim", f)
}

/// The face between the hub and the barrel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Spokes,
    Holes,
    Solid,
    Dish,
}

/// How the axle turns the rim, as drawn (with the printer's fits and hole compensation).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Drive {
    Hex {
        hex: Hex,
        /// The pocket across flats, and its depth.
        pocket: f64,
        depth: f64,
        /// The hole through the hub for the axle's thread.
        hole: f64,
        /// The wheel nut's recess on the outer face, its diameter and depth: none when the hub is
        /// too thin for it.
        recess: Option<(f64, f64)>,
    },
    Pin {
        axle: f64,
        pin: f64,
        length: f64,
        /// The hole the axle goes through, the slot's width and depth.
        hole: f64,
        slot: f64,
        depth: f64,
    },
}

impl Drive {
    fn hole(&self) -> f64 {
        match self {
            Drive::Hex { hole, .. } | Drive::Pin { hole, .. } => *hole,
        }
    }
}

/// A beadlock: the ring screwed to the rim's face, and the screws' holes in both.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beadlock {
    pub size: Size,
    pub screws: u32,
    /// The screws' circle's radius.
    pub circle: f64,
    pub fixing: &'static str,
    /// The ring's radii and thickness.
    pub ring_in: f64,
    pub ring_out: f64,
    pub ring_t: f64,
    /// The ring of the rim's face the screws go into: its width (in from the barrel) and thickness.
    pub seat_w: f64,
    pub seat_t: f64,
    /// The holes as drawn: in the ring, in the rim, the nut's pocket (across flats, depth) and the
    /// insert's hole (diameter, depth).
    pub ring_hole: f64,
    pub rim_hole: f64,
    pub pocket: Option<(f64, f64)>,
    pub insert: Option<(f64, f64)>,
    /// The screws' length.
    pub length: f64,
}

/// Everything a rim is built from, worked out and checked.
#[derive(Clone, Debug)]
pub struct RimPlan {
    pub class: Class,
    pub sec: Section,
    pub wall: f64,
    pub offset: f64,
    /// The hub's face, from the outer face.
    pub mount: f64,
    /// The face's thickness.
    pub web: f64,
    pub face: Face,
    pub spokes: u32,
    pub spoke_width: f64,
    pub hub: f64,
    pub drive: Drive,
    /// The vents' count and diameter as drawn.
    pub vents: (u32, f64),
    /// The 45° chamfer ring round the barrel's root, inside it, on the face or the beadlock's seat
    /// ([`root_chamfer`]): 0 on a dish, which meets the barrel at 45° already.
    pub root: f64,
    pub beadlock: Option<Beadlock>,
    pub warnings: Vec<String>,
}

impl RimPlan {
    /// The barrel's inside radius.
    pub fn inside(&self) -> f64 {
        self.sec.seat() - self.wall
    }

    /// How thick the hub is under a hex, where a wheel adaptor's screw goes through it: from the
    /// pocket's floor to the wheel nut's recess, or to the outer face when there is none. None on a
    /// pin drive.
    pub fn under_pocket(&self) -> Option<f64> {
        match self.drive {
            Drive::Hex { depth, recess, .. } => Some(self.mount - depth - recess.map_or(0.0, |r| r.1)),
            Drive::Pin { .. } => None,
        }
    }

    /// The dish's cone: how far it rises from the bed to the hub, and its thickness up the axis.
    fn dish(&self, lean: f64) -> (f64, f64) {
        ((self.inside() - self.hub) / lean.tan(), self.web / lean.sin())
    }
}

/// The screw lengths sold, mm.
const LENGTHS: [f64; 12] = [3.0, 4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 14.0, 16.0, 20.0, 25.0, 30.0];

/// The rim's plan from its form.
pub fn plan(p: &Params, ctx: &Ctx) -> Result<RimPlan, Failure> {
    let (class, sec) = section_of(p, ctx)?;
    let pr = &ctx.printer;
    let mut warnings: Vec<String> = super::widened(p, &class, &sec).into_iter().collect();
    let wall = if p.num("wall") > 0.0 { p.num("wall") } else { class.wall_on(pr) };
    if wall < pr.min_wall() - 1e-9 {
        return Err(Failure::Input("wall", format!("is {wall} mm, thinner than two printed lines ({:.2} mm)", pr.min_wall())));
    }
    let inside = sec.seat() - wall;
    let offset = p.num("offset");
    let mount = sec.width / 2.0 + offset;
    if mount > sec.width + 1e-9 {
        return Err(Failure::Input("offset", format!("puts the hub's face {:.1} mm past the rim's inner face: at most {:.1}", mount - sec.width, sec.width / 2.0)));
    }
    let web = ctx.layers((0.054 * sec.bead).clamp(1.2, 6.0));
    let floor = 1.0;
    let given = |key: &str, scaled: f64| if p.num(key) > 0.0 { p.num(key) } else { scaled };
    let need_offset = |height: f64| format!("puts the hub's face {mount:.1} mm from the outer face, and its hub needs {height:.1}: an offset of at least {:.1}", height - sec.width / 2.0);
    let (drive, hub) = match p.choice("drive") {
        "pin" => {
            let axle = given("axle", ctx.scale.size(5.0, 2.0, 0.5));
            let pin = given("pin_diameter", ctx.scale.size(2.0, 1.0, 0.1));
            let length = given("pin_length", ctx.scale.size(10.0, 4.0, 0.5));
            if pin >= axle {
                return Err(Failure::Input("pin_diameter", format!("is {pin} mm; a pin through a {axle} mm axle must be thinner than it")));
            }
            if length < axle + 1.0 {
                return Err(Failure::Input("pin_length", format!("is {length} mm; it must stand out of the {axle} mm axle each side: at least {}", axle + 1.0)));
            }
            let depth = ctx.layers(pin + 0.2);
            if mount < depth + floor - 1e-9 {
                return Err(Failure::Input("offset", need_offset(depth + floor)));
            }
            let hole = axle + pr.fit_snug + pr.hole_comp;
            let drive = Drive::Pin { axle, pin, length, hole, slot: pin + pr.fit_snug + pr.hole_comp, depth };
            (drive, (length / 2.0 + 1.2).max(hole / 2.0 + 1.6))
        }
        _ => {
            let af = match p.choice("hex") {
                "auto" => class.hex,
                s => s.parse().unwrap_or(class.hex),
            };
            let hex = Hex::find(af).unwrap_or(crate::section::HEXES[1]);
            let pocket = af + pr.fit_snug + pr.hole_comp;
            let (rec_d, rec_depth) = (hex.recess.0 + pr.hole_comp, ctx.layers(hex.recess.1));
            if mount < hex.pocket + floor - 1e-9 {
                return Err(Failure::Input("offset", need_offset(hex.pocket + floor)));
            }
            // The recess, the four layers that bridge it and a floor under the pocket.
            let recess = if mount >= rec_depth + 4.0 * pr.layer + floor + hex.pocket - 1e-9 {
                Some((rec_d, rec_depth))
            } else {
                warnings.push(format!("the hub is {mount:.1} mm thick, too thin for the wheel nut's {:.0} mm recess: the nut sits on the outer face", hex.recess.0));
                None
            };
            let hub = (pocket / 3f64.sqrt() + 1.5).max(if recess.is_some() { rec_d / 2.0 + 1.5 } else { 0.0 });
            (Drive::Hex { hex, pocket, depth: hex.pocket, hole: hex.axle_hole + pr.hole_comp, recess }, hub)
        }
    };
    if hub > inside - 1.0 {
        let field = if matches!(drive, Drive::Hex { .. }) { "hex" } else { "pin_length" };
        return Err(Failure::Input(field, format!("needs a hub {:.1} mm across, and this rim's barrel is {:.1} inside", 2.0 * hub, 2.0 * inside)));
    }
    if mount < web + 0.4 {
        return Err(Failure::Input("offset", need_offset(web + 0.4)));
    }
    let face = match p.choice("face") {
        "holes" => Face::Holes,
        "solid" => Face::Solid,
        "dish" => Face::Dish,
        _ => Face::Spokes,
    };
    let mut plan = RimPlan { class, sec, wall, offset, mount, web, face, spokes: p.int("spokes"), spoke_width: p.num("spoke_width"), hub, drive, vents: (0, 0.0), root: 0.0, beadlock: None, warnings };
    if face == Face::Dish {
        let (rise, thick) = plan.dish(ctx.lean());
        if mount < rise + thick - 1e-9 {
            return Err(Failure::Input("offset", format!("puts the hub's face {mount:.1} mm from the outer face, and a dish whose slope prints leans 45°, rising {:.1}: an offset of at least {:.1}", rise + thick, rise + thick - sec.width / 2.0)));
        }
        if sec.beadlock {
            return Err(Failure::Input("beadlock", "needs a flat face to screw the ring to: choose spokes, holes or a solid face".into()));
        }
    }
    if sec.beadlock {
        plan.beadlock = Some(beadlock(p, ctx, &plan)?);
    }
    // Vents through the barrel between the ridges, under the tire.
    let vent = 2.0 + pr.hole_comp;
    let vents = p.int("vents");
    if vents > 0 && sec.middle() < vent + 0.6 {
        plan.warnings.push(format!("no room between the ridges for {vents} vents {vent:.1} mm across: none made"));
    } else {
        plan.vents = (vents, vent);
    }
    plan.root = root_chamfer(&plan);
    // The spokes' width, from the room they have.
    if face == Face::Spokes && plan.spoke_width <= 0.0 {
        let (inner, outer) = window_radii(&plan, ctx);
        let mid = (inner + outer) / 2.0;
        plan.spoke_width = round((2.0 * PI * mid / f64::from(plan.spokes) / 3.0).max(2.0 * pr.min_wall()));
    }
    Ok(plan)
}

/// The chamfer ring round the barrel's root, inside it, where it stands on the face (or on the
/// beadlock's seat): the barrel stands across the layers, and a knock on the tire bends it off the
/// face at that corner, so the corner is filled at 45° (it faces up, and prints as it is). 1.5
/// times the wall, 1.2 to 3 mm (the layer-lines audit's 1.5 to 2 mm at the common walls), but no
/// more than a quarter of the face between the hub and the barrel (the windows keep their room)
/// unless that is under the wall (a small rim's face, its windows a little shorter, 0.2 mm of it
/// left flat), 0.4 mm clear of the beadlock's nut pockets, inserts or pilots, and its top 0.3 mm
/// under the vents. None on a dish, whose cone meets the barrel at 45° already, or where under
/// 0.4 mm is left. Under the wall's thickness it leaves the corner about as sharp ([`rim_grain`]).
pub fn root_chamfer(plan: &RimPlan) -> f64 {
    if plan.face == Face::Dish {
        return 0.0;
    }
    let inside = plan.inside();
    let room = inside - plan.hub;
    let mut c = (1.5 * plan.wall).clamp(1.2, 3.0).min((0.25 * room).max(plan.wall.min(room - 0.2)));
    let mut floor = plan.web;
    if let Some(b) = &plan.beadlock {
        let reach = [b.rim_hole / 2.0, b.pocket.map_or(0.0, |(af, _)| af / 3f64.sqrt()), b.insert.map_or(0.0, |(d, _)| d / 2.0)].into_iter().fold(0.0, f64::max);
        c = c.min(inside - b.circle - reach - 0.4);
        floor = b.seat_t;
    }
    if plan.vents.0 > 0 {
        c = c.min(plan.sec.width / 2.0 - plan.vents.1 / 2.0 - 0.3 - floor);
    }
    let c = (c * 10.0).floor() / 10.0;
    if c >= 0.4 {
        c
    } else {
        0.0
    }
}

/// The beadlock's screws, their holes and the ring.
fn beadlock(p: &Params, ctx: &Ctx, plan: &RimPlan) -> Result<Beadlock, Failure> {
    let pr = &ctx.printer;
    let sec = &plan.sec;
    let size = if sec.bead > 70.0 { Size::M3 } else { Size::M2 };
    let d = size.diameter();
    let fixing = match p.choice("beadlock_fixing") {
        "insert" => "insert",
        "tapped" => "tapped",
        _ => "nut",
    };
    let clear = hardware::compensated(size.clearance(Clearance::Medium), pr.hole_comp);
    let (seat_t, seat_w, rim_hole, pocket, insert) = match fixing {
        "insert" => {
            let ins = INSERTS.iter().find(|i| i.thread == size).copied().unwrap_or(INSERTS[0]);
            (ins.length + 1.5, ins.boss(), clear, None, Some((ins.cad_hole(pr.hole_comp), ins.length + 0.5)))
        }
        "tapped" => {
            let pilot = hardware::machine_screw_cad_hole(size, hardware::ENGAGEMENT, pr.hole_comp).unwrap_or(d);
            ((2.0 * d).max(4.0), 2.0 * d + 2.4, pilot, None, None)
        }
        _ => {
            let pk = hardware::nut_pocket(size, Nut::Iso4032, NutEntry::Face, pr.layer).unwrap_or(hardware::NutPocket { across_flats: 4.2, across_corners: 4.85, depth: 2.0 });
            (pk.depth + 1.2, pk.across_corners + pr.hole_comp + 2.0, clear, Some((pk.across_flats + pr.hole_comp, pk.depth)), None)
        }
    };
    let seat_t = ctx.layers(seat_t.max(plan.web));
    let circle = plan.inside() - seat_w / 2.0;
    if circle - seat_w / 2.0 < plan.hub - 1e-9 {
        return Err(Failure::Input("beadlock", format!("needs {:.1} mm of face inside the barrel for its screws, and the hub leaves {:.1}: a larger rim, or no beadlock", seat_w, plan.inside() - plan.hub)));
    }
    let most = ((2.0 * PI * circle / seat_w).floor() as u32).min(24);
    if most < 5 {
        return Err(Failure::Input("beadlock", format!("leaves room for {most} screws round the rim, and a ring needs 5")));
    }
    let screws = match p.int("beadlock_screws") {
        0 => ((2.0 * PI * circle / 14.0).round() as u32).clamp(5, most),
        n if n < 5 => return Err(Failure::Input("beadlock_screws", format!("is {n}; a ring needs at least 5 screws to clamp evenly"))),
        n if n > most => return Err(Failure::Input("beadlock_screws", format!("is {n}; their {} holes fit {most} times round this rim", if fixing == "nut" { "nuts'" } else { "bosses'" }))),
        n => n,
    };
    let ring_t = ctx.layers((0.036 * sec.bead).max(1.2));
    let head = Head::Iso7380.dims(size).diameter;
    let need = ring_t + seat_t - if fixing == "nut" { 0.0 } else { 0.5 };
    let length = LENGTHS.into_iter().find(|l| *l >= need - 1e-9).unwrap_or(30.0);
    Ok(Beadlock {
        size,
        screws,
        circle,
        fixing,
        ring_in: circle - head / 2.0 - 1.0,
        ring_out: sec.tip() + 1.0,
        ring_t,
        seat_w,
        seat_t,
        ring_hole: clear,
        rim_hole,
        pocket,
        insert,
        length,
    })
}

/// Where the face's windows run, between the hub and the barrel (or the beadlock's screws): a
/// margin clear of each, and outside no nearer the barrel than its root's chamfer ring's foot, so
/// the ring stands on the face all round.
fn window_radii(plan: &RimPlan, ctx: &Ctx) -> (f64, f64) {
    let margin = (2.0 * ctx.printer.line).max(1.0);
    let outer = plan.inside() - plan.beadlock.map_or(plan.root.max(margin), |b| b.seat_w + margin);
    (plan.hub + margin, outer)
}

/// The rim's half-section, (r, z), to revolve: round from the axle's hole along the bed, up the
/// barrel's outside (the rim's contour), back down its inside, over the face and up the hub.
pub fn profile(plan: &RimPlan, ctx: &Ctx, hole_top: f64) -> Vec<P> {
    let ce = ctx.bed_chamfer();
    let sec = &plan.sec;
    let (inside, hub, w) = (plan.inside(), plan.hub, sec.width);
    let hole = plan.drive.hole() / 2.0;
    let recess = match plan.drive {
        Drive::Hex { recess, .. } => recess,
        Drive::Pin { .. } => None,
    };
    let mut pts: Vec<P> = Vec::new();
    // On the bed, from the axle's hole (or the nut's recess), its mouth chamfered.
    let mouth = recess.map_or(hole, |(d, _)| d / 2.0);
    pts.push([mouth + ce, 0.0]);
    let lean = ctx.lean();
    let (rise, thick) = plan.dish(lean);
    if plan.face == Face::Dish {
        // The hub stands on the bed; the dish's cone leans out and down from it to the barrel.
        pts.extend([[hub, 0.0], [hub, rise], [inside, 0.0]]);
    }
    // The barrel's outer edge on the bed, chamfered, and up its contour.
    let contour = sec.contour();
    let edge = contour[0][0];
    pts.extend([[edge - ce, 0.0], [edge, ce]]);
    pts.extend(contour.iter().skip(1).copied());
    // Across the inner lip's top, down the barrel's inside.
    pts.push([inside, w]);
    // The barrel's root on the face (or the seat) chamfered at 45° inside it.
    let c = plan.root;
    match (plan.face, plan.beadlock) {
        (Face::Dish, _) => pts.extend([[inside, thick], [hub, rise + thick]]),
        (_, Some(b)) if inside - b.seat_w > hub + 0.01 => pts.extend([[inside, b.seat_t + c], [inside - c, b.seat_t], [inside - b.seat_w, b.seat_t], [inside - b.seat_w, plan.web], [hub, plan.web]]),
        (_, Some(b)) => pts.extend([[inside, b.seat_t + c], [inside - c, b.seat_t], [hub, b.seat_t]]),
        _ => pts.extend([[inside, plan.web + c], [inside - c, plan.web], [hub, plan.web]]),
    }
    // Up the hub to its face, in to the axle's hole and down it.
    pts.extend([[hub, plan.mount], [hole, plan.mount]]);
    match recess {
        Some((d, depth)) => pts.extend([[hole, hole_top], [0.0, hole_top], [0.0, depth], [d / 2.0, depth], [d / 2.0, ce]]),
        None => pts.push([hole, ce]),
    }
    let mut out: Vec<P> = Vec::with_capacity(pts.len());
    for p in pts {
        if out.last().is_none_or(|q: &P| (q[0] - p[0]).abs() > 1e-9 || (q[1] - p[1]).abs() > 1e-9) {
            out.push(p);
        }
    }
    out
}

/// The rim's loads against its layers ([`omicore::grain`]): it prints on its outer face, the axis
/// vertical, so the face, its spokes and the lips lie in the layers and the barrel and the hub
/// stand across them. `hole_top` is the top of the bridges over the wheel nut's recess.
fn rim_grain(plan: &RimPlan, ctx: &Ctx, hole_top: f64) -> Grain {
    let share = grain::across(&ctx.printer.material).map(|a| a.0);
    let mut g = ctx.grain("on its outer face, the axis vertical");
    g = g.load(match plan.face {
        Face::Spokes => grain::bend("the spokes, bent by the drive torque and the wheel's side loads", grain::X),
        Face::Holes | Face::Solid => grain::bend("the face, bent by the drive torque and the wheel's side loads", grain::X),
        // The cone rises from the barrel on the bed to the hub, leaning as the slopes do: it
        // carries the side loads in its wall's plane, along its slant, which crosses the layers.
        // As a membrane it carries a moment M at the hub (radius h) as M / (π h² t cos β) along its
        // slant (β its lean from the axis); a flat face as thick, bent, as 6 M / (π h t²).
        Face::Dish => {
            let lean = ctx.lean();
            let load = grain::bend("the dish, its wall slanting up to the hub, bent by the wheel's side loads", [-lean.sin(), 0.0, lean.cos()]);
            match share.map(|s| 6.0 * s * plan.hub * lean.cos() / plan.web) {
                Some(k) if k >= 1.0 => load.sized(format!("a cone carries them in its wall's plane: across the layers it holds {:.1} times what a flat face as thick holds along them", (k * 10.0).floor() / 10.0)),
                _ => load,
            }
        }
    });
    // The barrel stands on the face, and a knock on the tire bends it off the face across the
    // layers. As a tube (radius a, wall t) it holds π a² t σ across them; a solid face as thick as
    // this one, at the hub (radius h), π h w² σ / 6 along them.
    // On a beadlock's seat, the nuts' pockets or the inserts stand beside the barrel's root, and its
    // chamfer ring stops 0.4 mm short of them: said so where that leaves it under the wall.
    let barrel = match plan.beadlock.as_ref().filter(|_| plan.root < plan.wall - 1e-9) {
        Some(b) if b.pocket.is_some() => grain::bend("the barrel, bent off the beadlock's seat by knocks on the tire, its root's chamfer cut short by the seat's nut pockets", grain::Z),
        Some(b) if b.insert.is_some() => grain::bend("the barrel, bent off the beadlock's seat by knocks on the tire, its root's chamfer cut short by the seat's inserts", grain::Z),
        _ => grain::bend("the barrel, bent off the face by knocks on the tire", grain::Z),
    };
    let a = plan.inside() + plan.wall / 2.0;
    let root = match plan.face {
        Face::Dish => Some("it meets the dish at 45°".to_string()),
        // A chamfer ring under the wall's own thickness leaves the corner about as sharp.
        _ if plan.root >= plan.wall - 1e-9 => Some(format!("a {} mm 45° chamfer ring round its root takes the sharp corner out", short(plan.root))),
        _ => None,
    };
    g = g.load(match (share.map(|s| 6.0 * s * a * a * plan.wall / (plan.hub * plan.web * plan.web)), root) {
        (Some(k), Some(root)) if k >= 1.0 => barrel.sized(format!("a closed tube, and {root}: bent across the layers it holds {:.1} times what a solid face holds along them", (k * 10.0).floor() / 10.0)),
        _ => barrel,
    });
    g = g.load(grain::hoop("the bead seats and lips, pushed out by the tire's beads", grain::Z));
    // The torque comes into the hub at its top (the hex's pocket, the pin's slot) and goes out into
    // the face at its foot: across the layers between, through the hub round the axle's hole, or
    // round the wheel nut's recess where the face stops below the recess's bridges.
    let face_top = if plan.face == Face::Dish { plan.dish(ctx.lean()).0 } else { plan.web };
    let (inner, axle, drive) = match plan.drive {
        Drive::Hex { hex, hole, recess, .. } => {
            let inner = match recess {
                Some((d, _)) if face_top < hole_top => d / 2.0,
                _ => hole / 2.0,
            };
            (inner, hex.axle, grain::hoop("the hex's pocket, wedged open by the hex", grain::Z))
        }
        Drive::Pin { axle, hole, .. } => (hole / 2.0, axle, grain::press("the pin slot's walls, pressed by the axle's pin", grain::X)),
    };
    g = g.load(ctx.hub_twist(grain::twist("the hub, carrying the drive torque from its top down to the face", grain::Z), inner, plan.hub, axle));
    g = g.load(drive);
    if let Some(b) = &plan.beadlock {
        g = g.load(match b.fixing {
            "insert" => grain::thread("the inserts in the beadlock seat, pulled by the ring's screws", grain::Z),
            "tapped" => grain::thread("the ring's screws' threads in the beadlock seat", grain::Z),
            _ => grain::press("the beadlock seat's nut pockets, pulled by the ring's screws", grain::Z),
        });
    }
    g
}

/// The beadlock ring's half-section: a flat ring, its bed edges chamfered.
fn ring_profile(b: &Beadlock, ce: f64) -> Vec<P> {
    vec![[b.ring_in + ce, 0.0], [b.ring_out - ce, 0.0], [b.ring_out, ce], [b.ring_out, b.ring_t], [b.ring_in, b.ring_t], [b.ring_in, ce]]
}

/// The beadlock's screws, round their circle: half a step off the part's X, so a print face's
/// point on X misses them.
fn screw_centres(b: &Beadlock) -> Vec<P> {
    (0..b.screws).map(|k| omicore::outline::polar(b.circle, 2.0 * PI * (f64::from(k) + 0.5) / f64::from(b.screws))).collect()
}

/// Holes `d` across at `centres`, as the sketches draw them.
fn circles(centres: &[P], d: f64) -> Vec<Piece> {
    centres.iter().map(|&c| Piece::Circle { c: [round(c[0]), round(c[1])], r: round(d / 2.0) }).collect()
}

/// The face's windows, through it from the bed: between the spokes, or round holes; none for a
/// solid face or a dish, or when the spokes leave no room. A window under 1 mm from its inside to
/// its outside is a slit that fuses shut as it prints: none.
fn face_windows(plan: &RimPlan, ctx: &Ctx) -> Vec<Piece> {
    let (inner, outer) = window_radii(plan, ctx);
    match plan.face {
        Face::Spokes if outer - inner < 1.0 => Vec::new(),
        Face::Spokes => {
            let round_r = (0.2 * (outer - inner)).min(1.5);
            spoke_windows(plan.spokes, plan.spoke_width, inner, outer, round_r).into_iter().flatten().collect()
        }
        Face::Holes => {
            let mid = (inner + outer) / 2.0;
            let d = (0.8 * (outer - inner)).min(0.6 * 2.0 * PI * mid / f64::from(plan.spokes));
            if d > 1.0 {
                (0..plan.spokes).map(|k| Piece::Circle { c: omicore::outline::polar(mid, 2.0 * PI * (f64::from(k) + 0.5) / f64::from(plan.spokes)), r: round(d / 2.0) }).collect()
            } else {
                Vec::new()
            }
        }
        _ => Vec::new(),
    }
}

/// The rim's face on the bed, which it prints on, as [`omicore::kit::print_point`] takes it:
/// inside the barrel's outer edge less its chamfer, round the axle's hole (or the wheel nut's
/// recess) and its chamfer, less the face's windows and the beadlock's screw holes. A dish's
/// cone leaves the bed between the hub and the barrel.
fn bed(plan: &RimPlan, ctx: &Ctx, windows: &[Piece], screw_holes: &[Piece]) -> Vec<Piece> {
    let ce = ctx.bed_chamfer();
    let edge = plan.sec.contour()[0][0];
    let mouth = match plan.drive {
        Drive::Hex { recess: Some((d, _)), .. } => d / 2.0,
        _ => plan.drive.hole() / 2.0,
    };
    let circle = |r: f64| Piece::Circle { c: [0.0, 0.0], r };
    let mut out = vec![circle(edge - ce), circle(mouth + ce)];
    if plan.face == Face::Dish {
        out.extend([circle(plan.inside()), circle(plan.hub)]);
    }
    out.extend(windows.iter().cloned());
    out.extend(screw_holes.iter().cloned());
    out
}

/// Where the rim's print face is marked: the deepest point of its bed face along +X, where a
/// spoke runs and the windows, holes and screws are half a step away.
fn print_point(plan: &RimPlan, ctx: &Ctx, windows: &[Piece], screw_holes: &[Piece]) -> Option<(P, f64)> {
    omicore::kit::print_point(&bed(plan, ctx, windows, screw_holes), [0.0, 0.0], [plan.sec.contour()[0][0], 0.0])
}

/// The beadlock ring's face on the bed: the ring less its chamfers and its screws' holes.
fn ring_bed(b: &Beadlock, ce: f64, centres: &[P]) -> Vec<Piece> {
    let mut out = vec![Piece::Circle { c: [0.0, 0.0], r: b.ring_out - ce }, Piece::Circle { c: [0.0, 0.0], r: b.ring_in + ce }];
    out.extend(circles(centres, b.ring_hole));
    out
}

/// Where the ring's print face is marked: the deepest point of its bed face along +X, half a
/// step from the screws.
fn ring_point(b: &Beadlock, ce: f64, centres: &[P]) -> Option<(P, f64)> {
    omicore::kit::print_point(&ring_bed(b, ce, centres), [b.ring_in, 0.0], [b.ring_out, 0.0])
}

pub fn build(host: &mut dyn Host, p: &Params, ctx: &Ctx) -> Result<Value, Failure> {
    let plan = plan(p, ctx)?;
    let tire_plan = if p.flag("tire") { Some(tire::plan(p, ctx, &plan.class, &plan.sec)?) } else { None };
    let sec = plan.sec;
    let stem = format!("Rim {} x {}", short(sec.bead), short(sec.width));
    let ring_stem = format!("Beadlock ring {}", short(sec.bead));
    let (tire_stem, insert_stem) = tire_plan.as_ref().map_or((String::new(), String::new()), tire::stems);
    let mut stems = vec![stem.clone()];
    if plan.beadlock.is_some() {
        stems.push(ring_stem.clone());
    }
    if tire_plan.is_some() {
        stems.extend([tire_stem.clone(), insert_stem.clone()]);
    }
    // What is cut through the face from the bed, and where the rim and its ring print: worked out
    // before anything is built, so a face left with nothing flat to print on is refused.
    let windows = face_windows(&plan, ctx);
    let centres = plan.beadlock.as_ref().map(screw_centres).unwrap_or_default();
    let screw_holes = plan.beadlock.map_or_else(Vec::new, |b| circles(&centres, b.rim_hole));
    let ce = ctx.bed_chamfer();
    let face_at = print_point(&plan, ctx, &windows, &screw_holes).ok_or_else(|| Failure::Input("wall", format!("leaves the rim's face no flat ring on the bed to print on, inside its {ce} mm bed chamfer")))?;
    let ring_at = match &plan.beadlock {
        Some(b) => Some(ring_point(b, ce, &centres).ok_or_else(|| Failure::Input("beadlock", format!("leaves the ring no flat face to print on between its {ce} mm chamfers and its screws' holes")))?),
        None => None,
    };
    let mut run = Run::start(host, &stems, p.choice("plane"))?.previewing(ctx.preview);
    run.progress(0.05, "rim");
    let (rim, name) = run.part(&stem)?;
    // The hanging hole over the wheel nut's recess: four layers, cut after the revolve.
    let bridges = match plan.drive {
        Drive::Hex { hole, recess: Some((d, depth)), .. } => hanging_hole([0.0, 0.0], hole / 2.0, &Void::Circle { c: [0.0, 0.0], r: d / 2.0 }, depth, ctx.printer.layer),
        _ => Vec::new(),
    };
    let hole_top = bridges.last().map_or(0.0, |l| l.z.1);
    let section = run.sketch(&Sketch::of(format!("{name} section"), Plane::Axial, &[closed(&tidy(&profile(&plan, ctx, hole_top)))]))?;
    let body = run.feature("solid.revolve", json!({"sketch": section, "axis": "y", "operation": "new", "name": name, "body_name": name}))?;
    let cut = |run: &mut Run, label: &str, plane: Plane, pieces: &[Piece], distance: f64| -> Result<(), Failure> {
        let feature = format!("{name} {label}");
        let sketch = run.sketch(&Sketch::of(format!("{feature} profile"), plane, pieces))?;
        run.feature("solid.extrude", json!({"sketch": sketch, "distance": round(distance), "operation": "cut", "targets": [body], "name": feature}))?;
        Ok(())
    };
    // The face's windows, through the face from the bed.
    run.progress(0.2, "face");
    let mut out_warnings = plan.warnings.clone();
    if windows.is_empty() && matches!(plan.face, Face::Spokes | Face::Holes) {
        out_warnings.push("no room between the hub and the barrel for the face's windows: the face is solid".into());
    }
    if !windows.is_empty() {
        cut(&mut run, "windows", Plane::Across(0.0), &windows, plan.web + 0.4)?;
    }
    // The drive: the hex's pocket, or the pin's slot, from the hub's face down.
    run.progress(0.35, "drive");
    match plan.drive {
        Drive::Hex { pocket, depth, .. } => cut(&mut run, "hex pocket", Plane::Across(plan.mount - depth), &[closed(&tidy(&hexagon(pocket, [0.0, 0.0])))], depth + 0.5)?,
        Drive::Pin { slot, depth, .. } => {
            let long = plan.hub + 1.0;
            let rect = [[-slot / 2.0, -long], [slot / 2.0, -long], [slot / 2.0, long], [-slot / 2.0, long]];
            cut(&mut run, "pin slot", Plane::Across(plan.mount - depth), &[closed(&tidy(&rect))], depth + 0.5)?;
        }
    }
    if !ctx.preview {
        for (k, layer) in bridges.iter().enumerate() {
            if !layer.outline.is_empty() {
                cut(&mut run, &format!("nut bridge {}", k + 1), Plane::Across(layer.z.0), &layer.outline, layer.z.1 - layer.z.0)?;
            }
        }
    }
    // The beadlock's screws' holes, their nuts' pockets or their inserts' holes.
    if let Some(b) = &plan.beadlock {
        run.progress(0.45, "beadlock");
        cut(&mut run, "screw holes", Plane::Across(0.0), &screw_holes, b.seat_t + 0.4)?;
        if let Some((af, depth)) = b.pocket {
            let pockets: Vec<Piece> = centres.iter().map(|&c| closed(&tidy(&hexagon(af, c)))).collect();
            cut(&mut run, "nut pockets", Plane::Across(b.seat_t - depth), &pockets, depth + 0.4)?;
        }
        if let Some((d, depth)) = b.insert {
            cut(&mut run, "insert holes", Plane::Across(b.seat_t - depth), &circles(&centres, d), depth + 0.4)?;
        }
    }
    // Vents: one hole across the barrel, between the ridges, repeated round it.
    if plan.vents.0 > 0 && !ctx.preview {
        let (n, d) = plan.vents;
        let from = sec.tip() + 1.0;
        let feature = format!("{name} vent");
        let sketch = run.sketch(&Sketch::of(format!("{feature} profile"), Plane::Facing(-PI / 2.0, from), &[Piece::Circle { c: [0.0, round(sec.width / 2.0)], r: round(d / 2.0) }]))?;
        run.feature("solid.extrude", json!({"sketch": sketch, "distance": round(from - plan.inside() + 0.6), "direction": "negative", "operation": "cut", "targets": [body], "name": feature}))?;
        if n > 1 {
            let axis = run.axis();
            run.feature("solid.pattern.circular", json!({"features": [feature], "axis": axis, "count": n, "name": format!("{name} vents")}))?;
        }
    }
    // Its outer face, where its face on the bed is deepest.
    run.print_face([round(face_at.0[0]), round(face_at.0[1]), 0.0])?;
    run.layers(rim_grain(&plan, ctx, hole_top));
    let mut bodies = vec![run.body()];
    let mut out = json!({
        "class": plan.class.title,
        "bead_seat_mm": sec.bead,
        "width_mm": sec.width,
        "offset_mm": plan.offset,
        "hub_face_from_outer_face_mm": round(plan.mount),
        "barrel_wall_mm": plan.wall,
        "lip_mm": {"height": sec.lip, "thickness": sec.lip_t},
        "bead_channel_mm": sec.channel,
        "ridge_mm": sec.ridge,
        "outside_diameter_mm": round(2.0 * sec.tip()),
        "face": match plan.face { Face::Spokes => "spokes", Face::Holes => "holes", Face::Solid => "solid", Face::Dish => "dish" },
        "settings": ctx.describe(),
    });
    if matches!(plan.face, Face::Spokes | Face::Holes) && !windows.is_empty() {
        out["spokes"] = json!(plan.spokes);
        if plan.face == Face::Spokes {
            out["spoke_width_mm"] = json!(plan.spoke_width);
        }
    }
    out["drive"] = match plan.drive {
        Drive::Hex { hex, pocket, depth, hole, recess } => json!({
            "type": "hex", "hex_mm": hex.af, "pocket_across_flats_mm": round(pocket), "pocket_depth_mm": depth,
            "axle_hole_mm": round(hole), "wheel_nut": hex.nut,
            "nut_recess_mm": recess.map(|(d, h)| json!({"diameter": round(d), "depth": h})),
        }),
        Drive::Pin { axle, pin, length, hole, slot, depth } => json!({
            "type": "pin", "axle_mm": axle, "axle_hole_mm": round(hole), "pin_mm": {"diameter": pin, "length": length},
            "slot_mm": {"width": round(slot), "depth": depth},
        }),
    };
    if plan.vents.0 > 0 {
        out["vents"] = json!({"count": plan.vents.0, "diameter_mm": round(plan.vents.1)});
    }
    let mut hardware: Vec<String> = Vec::new();
    let mut ring_part = None;
    if let Some(b) = plan.beadlock {
        run.progress(0.55, "beadlock ring");
        let (ring, ring_name) = run.part(&ring_stem)?;
        let s = run.sketch(&Sketch::of(format!("{ring_name} section"), Plane::Axial, &[closed(&tidy(&ring_profile(&b, ctx.bed_chamfer())))]))?;
        let ring_body = run.feature("solid.revolve", json!({"sketch": s, "axis": "y", "operation": "new", "name": ring_name, "body_name": ring_name}))?;
        let s = run.sketch(&Sketch::of(format!("{ring_name} holes profile"), Plane::Across(0.0), &circles(&centres, b.ring_hole)))?;
        run.feature("solid.extrude", json!({"sketch": s, "distance": round(b.ring_t + 0.4), "operation": "cut", "targets": [ring_body], "name": format!("{ring_name} holes")}))?;
        // On its flat face between the chamfers, half a step from the screws.
        if let Some((at, _)) = ring_at {
            run.print_face([round(at[0]), round(at[1]), 0.0])?;
        }
        run.layers(
            ctx.grain("flat on its outer face")
                .load(grain::bend("the ring, bent over the tire's bead between its screws", grain::X))
                .load(grain::press("the ring under its screws' heads", grain::Z)),
        );
        bodies.push(run.body());
        // Against the rim's outer face.
        run.place(ring, Place::shift([0.0, 0.0, -b.ring_t]));
        ring_part = Some(ring);
        let name = b.size.name();
        hardware.push(format!("{} × {name} × {} button head screw (ISO 7380)", b.screws, b.length));
        hardware.push(match b.fixing {
            "insert" => format!("{} × {name} heat-set insert ({})", b.screws, INSERTS.iter().find(|i| i.thread == b.size).map_or("", |i| i.name)),
            "tapped" => format!("none: the {} screws cut their thread in the rim", b.screws),
            _ => format!("{} × {name} hex nut (ISO 4032)", b.screws),
        });
        out["beadlock"] = json!({
            "ring": ring_name, "screws": b.screws, "screw": format!("{name} × {}", b.length), "fixing": b.fixing,
            "screw_circle_mm": round(2.0 * b.circle), "ring_mm": {"inside": round(2.0 * b.ring_in), "outside": round(2.0 * b.ring_out), "thickness": b.ring_t},
            "note": "slide the tire on from the outer side, seat its beads, then screw the ring on evenly, in a star pattern: it squeezes the outer bead 0.3 mm",
        });
    }
    let mut tire_parts = None;
    if let Some(tp) = &tire_plan {
        run.progress(0.65, "tire");
        let (tire, insert, tire_bodies, tire_out) = tire::build_parts(&mut run, tp, &tire_stem, &insert_stem, -tp.shape.below)?;
        bodies.extend(tire_bodies);
        out["tire"] = tire_out;
        tire_parts = Some((tire, insert));
    }
    if p.flag("joints") && !ctx.preview && (ring_part.is_some() || tire_parts.is_some()) {
        run.turns(rim);
        if let Some(ring) = ring_part {
            run.fixed_on(ring, rim);
        }
        if let Some((tire, insert)) = tire_parts {
            run.fixed_on(tire, rim);
            if let Some(insert) = insert {
                run.fixed_on(insert, tire);
            }
        }
    }
    if !hardware.is_empty() {
        out["hardware"] = json!(hardware);
    }
    out["body"] = json!(bodies[0]);
    out["bodies"] = json!(bodies);
    out["print"] = json!({
        "orientation": "on its outer face, the axis vertical: the face lies on the bed, the bead seats come out round, and the lips' and ridges' slopes lean 45°",
        "material": "PETG, ASA or nylon: rims take knocks and heat",
        "settings": "4 walls, 30 to 40 % infill; no supports",
    });
    let mut warnings = out_warnings;
    if let Some(tp) = &tire_plan {
        warnings.extend(tp.warnings.iter().cloned());
    }
    run.finish(&mut out)?;
    if out.get("joints").is_some() {
        // Only the parts there are: a chambered or solid tire has no insert, a plain rim no ring.
        let held: Vec<&str> = [
            ("tire", tire_parts.is_some()),
            ("insert", tire_parts.is_some_and(|(_, insert)| insert.is_some())),
            ("ring", ring_part.is_some()),
        ]
        .into_iter()
        .filter_map(|(name, there)| there.then_some(name))
        .collect();
        let held = match held.as_slice() {
            [one] => format!("its {one} is"),
            [a, b] => format!("its {a} and {b} are"),
            [a, b, c] => format!("its {a}, {b} and {c} are"),
            _ => "its parts are".to_string(),
        };
        out["motion_note"] = json!(format!("the rim turns on a revolute joint about its axle, and {held} held on it: drive the rim's joint (Assemble > Drive Joints) and the wheel turns"));
    }
    warn(&mut out, &warnings);
    Ok(out)
}
