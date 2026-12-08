//! The gearbox: an RC transmission. A motor's pinion drives a spur on the top shaft, through a
//! slipper clutch or straight; the top gear drives the differential's ring (a spur ring round its
//! case, the differential command's centre layout) through 0 to 3 idlers; a 3-gear box (one idler)
//! keeps the top shaft's direction, a 4-gear box reverses it. The plan, section 6.2, `gearbox`; the
//! visual plan's `p-gearbox` card.
//!
//! The housing is two halves split square to the shafts, each a floor with walls round the gears
//! (or two plates on four posts, an open frame on the Omi grid), printed on its outer face: its
//! bearing pockets open upwards, as the plan has them. Half A carries the motor's plate: the
//! motor's face in a recess, its screws and boss in slots as long as the pinion's range of teeth
//! needs, m·Δz/2. The shafts are D shafts lying on their flat as they print, or bought steel; the
//! gears are spur gears from omicore's teeth, printed flat.
//!
//! The slipper (one or two TPU pads) clamps the spur between the slipper hub and a pressure
//! plate keyed to the shaft, a spring on the shaft's end pressing them: T_slip = n μ F r. The
//! spring is printed, a diamond-section coil whose rate is k = G a⁴ / (5.586 D³ n), or bought.

use super::differential::{self, bearing_bore, bearing_for, Diff, Layout, Outdrive, OUTDRIVES};
use super::gears::Spur;
use super::{Held, circle, extrude, place_fields, readme, revolve, round, screw_between, short, warn, Ctx, Op, SCREW_LENGTHS};
use crate::drive;
use crate::{Failure, Host};
use omicore::bore::{print_backlash, Bore};
use omicore::grain::{self, Grain};
use omicore::grid::Grid;
use omicore::hardware::{self, Bearing, Clearance, Head, Size};
use omicore::kit::{self, print_point};
use omicore::model::{Place, Run};
use omicore::motor::{self, Motor, MOTORS};
use omicore::outline::{polygon, Piece, P};
use omicore::schema::{choice, flag, int, num, opt, Entry, Opt, Params, When};
use omicore::shaft::{Profile, Section};
use omicore::sketch::{Plane, Sketch};
use serde_json::{json, Value};
use std::f64::consts::{FRAC_1_SQRT_2, PI, SQRT_2};

const SLIPPERS: [Opt; 3] = [
    opt("none", "None").tip("The spur keyed to the top shaft: nothing slips").image("pictures/slipper-none.png"),
    opt("single", "Single pad").tip("A TPU pad on the spur's outer face, a thrust washer inside").image("pictures/slipper-single.png"),
    opt("dual", "Dual pads").tip("A TPU pad each side of the spur: twice the slip torque").image("pictures/slipper-dual.png"),
];

const HOUSINGS: [Opt; 2] = [
    opt("halves", "Split halves").tip("Two halves walled round the gears, pinned or screwed at the corners").image("pictures/gearbox-halves.png"),
    opt("frame", "Open frame").tip("Two plates on four posts, on the Omi grid: the gears in the open").image("pictures/gearbox-frame.png"),
];

const TOOTH_SIZES: [Opt; 4] = [
    opt("module", "Module").tip("The module below, in mm"),
    opt("32p", "32P (module 0.794)").tip("Coarse RC gears"),
    opt("48p", "48P (module 0.529)").tip("Most 1/10 cars"),
    opt("64p", "64P (module 0.397)").tip("Fine touring car gears"),
];

/// The motors the form offers: omicore's table, which OmiPower's mounts share.
fn motor_opts() -> Vec<Opt> {
    MOTORS.iter().map(|m| opt(m.key, m.name)).collect()
}

pub fn entry() -> Entry {
    let slipper = || When::NoneOf("slipper", &["none"]);
    let mut f = vec![
        int("idlers", "Idlers", 1, 0, 3).help("Gears between the top gear and the differential: each reverses the output, none changes the ratio. 1 makes a 3-gear box").link(readme::GEARBOXES).section("Gearbox"),
        choice("housing", "Housing", "halves", &HOUSINGS).help("Two split halves round the gears, or an open frame of two plates on posts").link(readme::GEARBOXES),
        choice("tooth_size", "Spur and pinion teeth", "module", &TOOTH_SIZES).help("A module in mm, or RC cars' diametral pitch: teeth per inch of pitch diameter").link(readme::GEARBOXES).section("Spur and pinion"),
        num("module", "Module (mm)", 1.0, 0.3, 3.0).help("The spur's and pinion's module in mm: pitch diameter = module × teeth. 1 prints well").when(When::NoneOf("tooth_size", &["32p", "48p", "64p"])),
        int("pinion_teeth", "Pinion teeth", 15, 8, 40).help("The motor pinion's teeth: fewer for more torque, more for speed"),
        int("spur_teeth", "Spur teeth", 60, 30, 120).help("The spur's teeth, on the top shaft: spur / pinion is the first reduction"),
        int("top_teeth", "Top gear teeth", 20, 10, 60).help("The gear on the top shaft inside the box, driving the idlers").section("Gears inside"),
        int("idler_teeth", "Idler teeth", 26, 10, 80).help("Each idler's teeth: they set the centre distance, not the ratio").when(When::NonZero("idlers")),
        int("output_teeth", "Differential gear teeth", 52, 20, 120).help("The spur ring round the differential: the internal ratio is these over the top gear's, 52 / 20 = 2.6"),
        num("gear_module", "Gear module (mm, 0 = from the scale)", 0.0, 0.0, 3.0).help("The gears inside the box, in mm. 0: 1 at 1/10, scaled, at least 0.8"),
        choice("slipper", "Slipper clutch", "none", &SLIPPERS).help("A friction clutch in the spur that slips past a torque, saving the gears from shocks").link(readme::SLIPPERS).section("Slipper"),
        flag("bought_spring", "Bought spring", false).help("A bought compression spring of the rate below, instead of the printed diamond-section coil").when(slipper()),
        num("spring_rate", "Spring rate (N/mm)", 10.0, 0.5, 200.0).help("The bought spring's rate, in N/mm: on its maker's sheet").when(When::On("bought_spring").and(slipper())),
        num("preload", "Spring squeeze (mm, 0 = a third of its travel)", 0.0, 0.0, 20.0).help("How far the end screw squeezes the spring, in mm: the spring's force, and the slip torque, follow it").when(slipper()),
        choice("motor", "Motor", "540", &motor_opts()).help("The motor, as its maker draws it: its face holes, boss and shaft, which half A's plate takes").link(readme::GEARBOXES).section("Motor"),
        num("kv", "Motor kV (rpm per volt)", 3000.0, 0.0, 100_000.0).help("The motor's speed per volt, for the output speed and the top speed. A 540 can is about 3000"),
        num("voltage", "Battery (V)", 7.4, 0.0, 60.0).help("The battery's voltage: 7.4 for a 2S LiPo"),
        num("tire", "Tire Ø (mm, 0 = from the scale)", 0.0, 0.0, 400.0).help("The driven tires' outside diameter, for the top speed. 0: 85 at 1/10, scaled"),
    ];
    f.extend(differential::inside_fields(None).into_iter().enumerate().map(|(i, x)| if i == 0 { x.help("The differential the output gear drives: open, or locked as a spool, which is a 4WD box's centre output").section("Differential") } else { x }));
    f.push(choice("outdrive", "Outdrives", "cup", &OUTDRIVES).help("What the differential's outdrive shafts end in, outside the housing").link(readme::OUTDRIVES));
    f.extend([
        flag("bushings", "Printed bushings", false).help("Printed bushings in the housing for the shafts, in place of bought ball bearings: for slow boxes").link(readme::GEARBOXES).section("Build"),
        flag("steel_shafts", "Steel shafts", false).help("Bought steel D shafts for the top shaft and the idlers, in place of printed ones"),
        flag("screws", "Screws", false).help("M3 screws join the halves, cutting their thread in half A, in place of printed pins"),
    ]);
    f.extend(place_fields(Some((
        "Joints: the gears turn",
        "Drive the pinion and the whole train turns, a coupling at every mesh",
    ))));
    super::entry("gearbox", "Gearbox", "Gearbox", f)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slipper {
    None,
    Single,
    Dual,
}

/// A printed or bought spring: its wire's side (a diamond, printed), its mean diameter, active
/// turns and pitch, its rate, its free length, and how far it is squeezed.
#[derive(Clone, Debug)]
pub struct Spring {
    pub printed: bool,
    pub side: f64,
    pub mean: f64,
    pub turns: f64,
    pub pitch: f64,
    pub ring: f64,
    pub rate: f64,
    pub free: f64,
    pub preload: f64,
}

impl Spring {
    pub fn force(&self) -> f64 {
        drive::spring_force(self.rate, self.preload)
    }

    /// The coil's half width across its wire, a diamond standing on a corner.
    fn half(&self) -> f64 {
        self.side * FRAC_1_SQRT_2
    }
}

/// The slipper's parts: the hub (a disc and a boss the spur turns on), the pads, the pressure
/// plate and the spring, and what they come to.
#[derive(Clone, Debug)]
pub struct SlipperPlan {
    pub kind: Slipper,
    pub disc: f64,
    pub disc_t: f64,
    pub boss: f64,
    pub boss_l: f64,
    pub pad: (f64, f64),
    pub pad_t: f64,
    pub plate_t: f64,
    pub spring: Spring,
    pub faces: u32,
    pub torque: f64,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub module_s: f64,
    pub dp: Option<u32>,
    pub pinion: Spur,
    pub spur: Spur,
    pub module: f64,
    pub top: Spur,
    pub idler: Option<Spur>,
    pub idlers: u32,
    pub diff: Diff,
    /// The shafts: their D section, the bearing each runs in, whether they are steel.
    pub shaft: Section,
    pub bearing: Bearing,
    pub bushings: bool,
    pub steel: bool,
    /// Where each gear's axis is along X, the top shaft's at 0, and how each is turned to mesh.
    pub xs: Vec<f64>,
    pub turns: Vec<f64>,
    /// The space between the floors, each floor's thickness, the walls' and the box's extent.
    pub width: f64,
    pub floor: f64,
    pub wall: f64,
    pub box_x: (f64, f64),
    pub box_y: f64,
    pub corner: f64,
    pub frame: bool,
    pub posts: Vec<P>,
    pub post_r: f64,
    pub post_hole: f64,
    /// How deep each half's post holes go, from the face the halves meet on (half A's, half B's).
    pub post_depth: [f64; 2],
    /// Where along the axis the halves meet, at the posts.
    pub meet: f64,
    /// The printed pins that join the halves, without screws: their length.
    pub pin: Option<f64>,
    pub screws: bool,
    /// The M3 screws that join the halves, with screws: their length, and where each ends in half
    /// A, up from its outer face. Its thread holds in the pilot under that end, cleared above.
    pub screw: f64,
    pub screw_end: f64,
    /// The counterbores the screws' heads sink in, in half B's outer face: their depth and, a
    /// layer up, where the screws' holes go on from (0 for none).
    pub sink: (f64, f64),
    /// The screw through each idler's journal, from half B's outer face into half A, and its length:
    /// none where the journal is too thin round the screw ([`journal_hole`]).
    pub idler_screw: Option<(Size, f64)>,
    pub motor: Motor,
    pub motor_x: f64,
    /// The motor's face's centre across the slot: off the pinion's axis as far as the motor's shaft
    /// is off its face's (a 37D's 7 mm), the other way.
    pub face_y: f64,
    /// The face's holes the plate takes, about its centre: those whose slots keep a wall to the
    /// boss's.
    pub holes: Vec<P>,
    /// The recess the motor's body sits in: its radius, its can's and a clearance.
    pub recess_r: f64,
    pub plate_t: f64,
    /// The mesh slot: for pinions of five teeth more out from the top shaft, of up to five fewer
    /// as far in as the recess clears the box (`slot_in` of the `slot / 2` it would go).
    pub slot: f64,
    pub slot_in: f64,
    pub plate: (f64, f64, f64),
    /// From half A's outer face to the first part outside it: clear of the motor's boss and its
    /// screws' heads where they stand out of the plate.
    pub gap: f64,
    /// The largest pinion the slot takes whose teeth clear the motor's screws' heads.
    pub pinion_most: u32,
    /// The spur's face nearest the housing, along the axis (negative: outside half A).
    pub spur_z: f64,
    pub slipper: Option<SlipperPlan>,
    pub spacer: f64,
    pub shaft_end: f64,
    pub ratio: f64,
    pub internal: f64,
    pub same_direction: bool,
    pub kv: f64,
    pub volts: f64,
    pub tire: f64,
    pub warnings: Vec<String>,
}

/// The module the tooth size gives: typed, or the diametral pitch's.
fn spur_module(p: &Params) -> (f64, Option<u32>) {
    match p.choice("tooth_size") {
        "32p" => (25.4 / 32.0, Some(32)),
        "48p" => (25.4 / 48.0, Some(48)),
        "64p" => (25.4 / 64.0, Some(64)),
        _ => (p.num("module"), None),
    }
}

/// How each gear of a train along +X turns so that it meshes with the one before: a tooth of each
/// facing the next gear's gap, θ_next = π − π/z_next − θ·z/z_next.
pub fn train_turns(teeth: &[u32]) -> Vec<f64> {
    let mut turns = vec![0.0];
    for w in teeth.windows(2) {
        let (z, zn) = (f64::from(w[0]), f64::from(w[1]));
        let t = *turns.last().unwrap();
        turns.push((PI - PI / zn - t * z / zn).rem_euclid(2.0 * PI / zn));
    }
    turns
}

/// The printed pins that join the halves without screws: their diameter.
const PIN: f64 = 2.5;

/// How far across the motor's body is, behind its face: the bounding circle of a gearmotor's
/// rectangular gearbox (an N20's 12 × 10), a can's diameter.
fn body_across(m: &Motor) -> f64 {
    if m.kind == motor::Kind::Gearmotor && m.flats > 0.0 {
        m.diameter.hypot(m.flats)
    } else {
        m.diameter
    }
}

/// The nearest two slots along X come, `length` between their ends' centres, about `a` and `b`:
/// between their centre lines.
fn slots_apart(a: P, b: P, length: f64) -> f64 {
    let (dx, dy) = ((a[0] - b[0]).abs(), (a[1] - b[1]).abs());
    (dx - length).max(0.0).hypot(dy)
}

/// A socket head's diameter and height for a motor's thread (ISO 4762); a size the table lacks
/// (M1.6, M2.6) about twice its thread across and as tall as it.
fn socket_head(t: motor::Thread) -> (f64, f64) {
    match Size::from_name(t.name) {
        Some(s) => {
            let h = Head::Iso4762.dims(s);
            (h.diameter, h.height)
        }
        None => (2.0 * t.d, t.d),
    }
}

pub fn plan(p: &Params, ctx: &Ctx) -> Result<Plan, Failure> {
    let pr = &ctx.printer;
    let wall_min = pr.min_wall().max(0.9);
    let snug = pr.fit_snug + pr.hole_comp;
    let sliding = pr.fit_sliding + pr.hole_comp;
    let mut warnings = Vec::new();
    let (module_s, dp) = spur_module(p);
    let module = differential::module_of(p.num("gear_module"), ctx, 1.0);
    let (zp, zs, zt, zi, zo) = (p.int("pinion_teeth"), p.int("spur_teeth"), p.int("top_teeth"), p.int("idler_teeth"), p.int("output_teeth"));
    let idlers = p.int("idlers");
    let pa = p.num("pressure_angle");
    // The shafts: a D on a bearing's bore, from the scale.
    let s = bearing_bore(ctx, 5.0);
    let shaft = Section::new(Profile::D, s, 0.0);
    let bearing = bearing_for(s).ok_or_else(|| Failure::Input("gear_module", format!("finds no bearing for a {s} mm shaft")))?;
    let bushings = p.flag("bushings");
    let steel = p.flag("steel_shafts");
    let key = shaft.bore(snug);
    // The gears inside, six modules wide.
    let face = ctx.layers(6.0 * module);
    let top = Spur::new(format!("Gearbox top gear z{zt} m{}", short(module)), zt, module, pa, print_backlash(module), face, key);
    top.check("top_teeth", "top_teeth", wall_min)?;
    let idler = (idlers > 0).then(|| Spur::new(format!("Gearbox idler z{zi} m{}", short(module)), zi, module, pa, print_backlash(module), face, Bore::round(s, sliding)));
    if let Some(i) = &idler {
        i.check("idler_teeth", "idler_teeth", wall_min)?;
    }
    // The differential, its ring the output gear: the centre layout, driven by the train.
    let mut spec = differential::inside_spec(p, ctx);
    spec.layout = Layout::Centre;
    spec.ring_teeth = zo;
    spec.ring_module = module;
    spec.pinion_teeth = None;
    spec.outdrive = match p.choice("outdrive") {
        "hex" => Outdrive::Hex,
        "d" => Outdrive::D,
        _ => Outdrive::Cup,
    };
    spec.shaft = s;
    spec.ring_face = face;
    spec.tag = "Gearbox diff";
    let floor = ctx.layers(if bushings { (1.5 * s).max(3.0) } else { bearing.width_shielded + 1.2 });
    spec.outboard = round(0.5 + floor + 0.5);
    let diff = differential::plan(&spec, ctx).map_err(|e| match e {
        Failure::Input("ring_teeth", why) => Failure::Input("output_teeth", why),
        Failure::Input("ring_module", why) => Failure::Input("gear_module", why),
        other => other,
    })?;
    let differential::Ring::Spur(ring) = &diff.ring else { unreachable!() };
    let ring = ring.clone();
    // The train along +X: the top gear at 0, the idlers, the ring.
    let mut teeth = vec![zt];
    teeth.extend(std::iter::repeat_n(zi, idlers as usize));
    teeth.push(zo);
    let mut xs = vec![0.0];
    for w in teeth.windows(2) {
        xs.push(round(xs.last().unwrap() + module * f64::from(w[0] + w[1]) / 2.0));
    }
    let turns = train_turns(&teeth);
    // The space between the floors: the differential's case, half a millimetre clear of each.
    let width = round(diff.case.h[0] + diff.case.h[1] + 1.0);
    // The box round the gears: a clearance round every tip, and a wall.
    let c = 1.0;
    let wall = round(2.0f64.max(5.0 * pr.line));
    let tips: Vec<f64> = teeth.iter().enumerate().map(|(k, _)| if k == 0 { top.tip() } else if k + 1 == teeth.len() { ring.tip().max(diff.case.flange.0) } else { idler.as_ref().map_or(0.0, Spur::tip) }).collect();
    let mut box_x = (round(-(tips[0] + c + wall)), round(xs.last().unwrap() + tips.last().unwrap() + c + wall));
    let mut box_y = round(tips.iter().fold(0.0, |a: f64, b| a.max(*b)) + c + wall);
    // The walls' outer face beside the top gear, which the motor stays clear of (an open frame's
    // plates may reach further, round its posts, beside the motor).
    let wall_x = box_x.0;
    let corner = wall + 1.0;
    // The joining posts in the box's corners, outside every gear.
    let screws = p.flag("screws");
    let post_hole = if screws { hardware::compensated(Size::M3.clearance(Clearance::Medium), pr.hole_comp) } else { ctx.press(PIN) };
    let post_r = round(post_hole / 2.0 + 2.0);
    let frame = p.choice("housing") == "frame";
    let grid = Grid::omi(ctx.scale);
    let posts: Vec<P> = {
        let inset = post_r + 0.5;
        let (mut x0, mut x1, mut y) = (box_x.0 + inset, box_x.1 - inset, box_y - inset);
        if frame {
            // On the grid: the posts' spacing a whole number of pitches, about the box's middle.
            // That moves them out, by up to half a pitch: the plates grow round them.
            let mid = (x0 + x1) / 2.0;
            let span = grid.whole(x1 - x0);
            x0 = mid - span / 2.0;
            x1 = mid + span / 2.0;
            y = grid.whole(2.0 * y) / 2.0;
            box_x = (box_x.0.min(round(x0 - inset)), box_x.1.max(round(x1 + inset)));
            box_y = box_y.max(round(y + inset));
        }
        vec![[round(x0), round(-y)], [round(x1), round(-y)], [round(x1), round(y)], [round(x0), round(y)]]
    };
    for post in &posts {
        for (k, x) in xs.iter().enumerate() {
            if (post[0] - x).hypot(post[1]) < tips[k] + c + post_r - 1e-9 {
                return Err(Failure::Input("output_teeth", "leaves no room in the box's corners for the posts that join the halves: use fewer teeth on the differential gear or more on the top gear".into()));
            }
        }
    }
    // The spur and the motor's pinion, outside half A.
    if !(0.3..=3.0).contains(&module_s) {
        return Err(Failure::Input("module", format!("is {module_s} mm: the spur and pinion take 0.3 to 3")));
    }
    let motor = motor::motor(p.choice("motor")).ok_or_else(|| Failure::Input("motor", "is not a motor of the table".into()))?;
    if !motor.bolts() {
        return Err(Failure::Input("motor", format!("is the {}, whose face has no holes to bolt to the gearbox's plate: a clamp holds it (OmiPower's motor mount)", motor.name)));
    }
    let face_s = ctx.layers((6.0 * module_s).max(4.0));
    let slipper_kind = match p.choice("slipper") {
        "single" => Slipper::Single,
        "dual" => Slipper::Dual,
        _ => Slipper::None,
    };
    let boss = round((s + 2.0 * 1.6).max(s + 2.0 * wall_min));
    let spur_bore = if slipper_kind == Slipper::None { key } else { Bore::round(boss, sliding) };
    let spur = Spur::new(format!("Gearbox spur z{zs} {}", dp.map_or(format!("m{}", short(module_s)), |d| format!("{d}P"))), zs, module_s, 20.0, print_backlash(module_s), face_s, spur_bore);
    spur.check("spur_teeth", "spur_teeth", wall_min)?;
    // The differential's outdrive comes out of half A beside the spur: its cup, hex or shaft must
    // clear the spur's teeth.
    let x_out = *xs.last().unwrap();
    let outdrive_r = diff.cup.as_ref().map(|(_, b)| b.cup_out).or_else(|| diff.stubs.first().and_then(|st| st.hex.as_ref().map(|(h, _)| h.radius()))).unwrap_or(s / 2.0);
    if x_out < spur.tip() + 1.0 + outdrive_r {
        return Err(Failure::Input("spur_teeth", format!("gives a spur {} mm across, which reaches the differential's outdrive {} mm from the top shaft: an idler, fewer spur teeth or a finer pitch", short(round(2.0 * spur.tip())), short(x_out))));
    }
    let pinion_bore = Bore::round(motor.shaft.0, snug);
    let pinion = Spur::new(format!("Gearbox pinion z{zp} {}", dp.map_or(format!("m{}", short(module_s)), |d| format!("{d}P"))), zp, module_s, 20.0, print_backlash(module_s), face_s, pinion_bore);
    pinion.check("pinion_teeth", "pinion_teeth", wall_min.min(0.8))?;
    let motor_x = round(-module_s * f64::from(zs + zp) / 2.0);
    // The motor's plate: half A's floor, recessed under the motor's face so its shaft reaches the
    // spur; its holes slotted for pinions of five teeth more or fewer. The recess takes the motor's
    // body and a clearance, wherever along the slot it sits, clear of the box.
    let slot = round(module_s * 10.0 / 2.0);
    let face_y = -motor.offset;
    let recess_r = round((body_across(&motor) + 1.0 + pr.hole_comp) / 2.0);
    // Towards the top shaft the slot stops where the recess would come within a millimetre of the
    // box: a smaller pinion's motor would not fit there.
    let room = motor_x.abs() - recess_r - (-wall_x + 1.0);
    if room < 0.0 {
        return Err(Failure::Input("spur_teeth", format!("puts the {}'s can ({} across) {} mm from the top shaft, into the gearbox: use more spur or pinion teeth, or a coarser pitch", motor.name, short(motor.diameter), short(motor_x.abs()))));
    }
    let slot_in = round(room.min(slot / 2.0));
    let plate_t = ctx.layers(2.4f64.max(floor - motor.boss.1.max(2.0)));
    // The face's screws, each in a slot along the mesh, and the boss in its own: a screw whose
    // slot comes within a printable wall of the boss's would have nothing to bear on there, and is
    // left out.
    let clear = hardware::compensated(motor.thread.clearance, pr.hole_comp);
    let boss_slot = motor.boss.0 + 1.0 + pr.hole_comp;
    let along = slot / 2.0 + slot_in;
    let holes: Vec<P> = motor.holes().into_iter().filter(|h| slots_apart(*h, [0.0, motor.offset], along) - clear / 2.0 - boss_slot / 2.0 >= pr.min_wall() - 1e-9).collect();
    if holes.is_empty() {
        return Err(Failure::Input("motor", format!("is the {}, whose screws' slots along the mesh all run into its boss's: a finer pitch for the spur and pinion shortens them", motor.name)));
    }
    let reach = holes.iter().map(|h| h[0].hypot(h[1])).fold(0.0, f64::max).max(motor.boss.0 / 2.0 + 1.0);
    let plate = (round(motor_x - slot / 2.0 - (reach + 4.0).max(recess_r + 2.0)), round(box_x.0 + wall), round(motor.offset + (reach + 4.0).max(recess_r + 2.0)));
    // What stands out of the plate's outer face: the boss, past the plate, and the screws' heads.
    // The pinion and spur keep 0.5 clear of them where their teeth reach over them.
    let (head_d, head_h) = socket_head(motor.thread);
    let heads: Vec<P> = holes.iter().map(|h| [motor_x + h[0], face_y + h[1]]).collect();
    let clears_heads = |tip: f64| heads.iter().all(|h| (h[0] - motor_x).hypot(h[1]) >= tip + 0.5 + head_d / 2.0 && h[0].hypot(h[1]) >= spur.tip() + 0.5 + head_d / 2.0);
    let over_boss = motor.boss.1 - plate_t;
    let over_heads = !clears_heads(pinion.tip());
    let lift = [0.5, if over_boss > 0.0 { over_boss + 0.5 } else { 0.0 }, if over_heads { head_h + 0.5 } else { 0.0 }].into_iter().fold(0.0, f64::max);
    let pinion_most = if lift >= head_h + 0.5 { zp + 5 } else { (zp..=zp + 5).take_while(|z| clears_heads(module_s * (f64::from(*z) / 2.0 + 1.0))).last().unwrap_or(zp) };
    // The slipper's stack outside half A, from the floor out: the hub's disc, the pads, the spur,
    // the plate and the spring.
    let pad_t = ctx.layers(1.2);
    let disc_t = ctx.layers(2.0);
    let washer = 0.5;
    let (inner, slipper) = match slipper_kind {
        Slipper::None => (0.0, None),
        kind => {
            let pad_out = round((spur.root() - 1.0).min(spur.root() * 0.8));
            let pad_in = round(boss / 2.0 + 0.5);
            if pad_out < pad_in + 2.0 {
                return Err(Failure::Input("spur_teeth", "leaves the slipper's pads no room between the spur's boss and its roots: use more spur teeth or a coarser pitch".into()));
            }
            let faces = if kind == Slipper::Dual { 2 } else { 1 };
            let bought = p.flag("bought_spring");
            let side = ctx.scale.size(3.0, 1.6, 0.1);
            let mean = round(s + 1.0 + side * SQRT_2);
            let turns = 3.0;
            let (rate, travel) = if bought {
                (p.num("spring_rate"), ctx.scale.size(6.0, 3.0, 0.5))
            } else {
                let g = drive::printed_shear_modulus(&pr.material);
                (drive::square_coil_rate(g, side, mean, turns), ctx.scale.size(6.0, 3.0, 0.5))
            };
            let preload = if p.num("preload") > 0.0 { p.num("preload") } else { round(travel / 3.0) };
            if preload > travel + 1e-9 {
                return Err(Failure::Input("preload", format!("is {} mm, more than the spring's {} mm of travel", short(preload), short(travel))));
            }
            let pitch = round(side * SQRT_2 + travel / turns + 0.6);
            let ring = ctx.layers(1.2);
            // The base ring, the coil from its first diamond's foot (sunk 0.4 into the ring) to its
            // last one's peak, and the cap 0.4 over that.
            let free = round(ring + turns * pitch + side * SQRT_2);
            let spring = Spring { printed: !bought, side, mean, turns, pitch, ring, rate: round(rate), free, preload };
            let torque = drive::slip_torque(faces, drive::PAD_FRICTION, spring.force(), drive::pad_radius(pad_in, pad_out));
            let plate_t = ctx.layers(2.0);
            let boss_l = round(if kind == Slipper::Dual { pad_t + washer + face_s + washer + pad_t } else { washer + face_s + washer + pad_t } - 0.3);
            let inner = disc_t + if kind == Slipper::Dual { pad_t + washer } else { washer };
            (inner, Some(SlipperPlan { kind, disc: round(pad_out + 0.8), disc_t, boss, boss_l, pad: (pad_in, pad_out), pad_t, plate_t, spring, faces, torque }))
        }
    };
    // The slipper's hub (or the spur) clear of what stands out of half A, the pinion beside the spur.
    let gap = round((lift - inner).max(0.5));
    let spur_z = round(-floor - gap - inner);
    // The motor's shaft reaches its pinion: it stands out of the face, recessed into the floor.
    let shaft_tip = -(floor - plate_t) - motor.shaft.1;
    let far = spur_z - face_s;
    if far < shaft_tip - face_s / 3.0 {
        if over_heads && slipper.is_none() {
            return Err(Failure::Input("pinion_teeth", format!("is {zp}: its teeth reach over the {}'s screws' heads, and standing off them the pinion is past what its {} mm shaft reaches; fewer teeth, or a finer pitch", motor.name, short(motor.shaft.1))));
        }
        let why = if slipper.is_some() { "no slipper, or a single pad" } else { "a motor with a longer shaft" };
        return Err(Failure::Input("slipper", format!("puts the spur {} mm out from the housing, past what the {}'s {} mm shaft reaches: {why}", short(-far), motor.name, short(motor.shaft.1))));
    }
    // The top shaft runs from half B's floor out to the spring squeezed as far as it should be, so
    // that the screw in its end, tightened home, squeezes it that far; without a slipper, a
    // millimetre past the spur.
    let outer = match &slipper {
        Some(sl) => washer + sl.pad_t + sl.plate_t + sl.spring.free - sl.spring.preload,
        None => 1.0,
    };
    let shaft_end = round(far - outer);
    // The halves meet at their posts' ends; a printed pin in each post's holes joins them, or an M3
    // screw through half B into a pilot in half A.
    let half = round(width / 2.0);
    let tops = if frame { [floor + width, floor] } else { [floor + half, floor + half] };
    let meet = if frame { width } else { half };
    let post_depth = tops.map(|top| ctx.layers(4.0).min(top - 1.0));
    let pin = (!screws).then(|| round(post_depth[0] + post_depth[1] - 0.4));
    // The screws from half B's outer face into half A (the posts' and the idlers'), their heads
    // sunk in half B where a length sold needs it to end in half A's floor.
    let (screw, sink) = through_screw(tops[0] + tops[1], floor, pr.layer);
    let screw_end = round(tops[0] + tops[1] - sink.0 - screw);
    // The spacers that keep the gears inside in the middle of the box.
    let spacer = round((width - face) / 2.0 - 0.5);
    let tire = if p.num("tire") > 0.0 { p.num("tire") } else { ctx.scale.size(85.0, 20.0, 1.0) };
    let internal = drive::train_ratio(&[(zt, zo)]);
    let ratio = drive::train_ratio(&[(zp, zs), (zt, zo)]);
    if pr.material.as_str() == "PLA" {
        warnings.push("gears near a motor heat up: print them in PETG, nylon or PC; PLA softens at about 57 °C".into());
    }
    if module_s < 0.8 {
        warnings.push(format!("the spur and pinion's module {:.3} is small for a 0.4 mm nozzle: buy them, or print with a 0.25 mm nozzle", module_s));
    }
    Ok(Plan {
        module_s,
        dp,
        pinion,
        spur,
        module,
        top,
        idler,
        idlers,
        diff,
        shaft,
        bearing,
        bushings,
        steel,
        xs,
        turns,
        width,
        floor,
        wall,
        box_x,
        box_y,
        corner,
        frame,
        posts,
        post_r,
        post_hole,
        post_depth,
        meet,
        pin,
        screws,
        screw,
        screw_end,
        sink,
        idler_screw: if idlers > 0 { idler_screw(ctx, s, screw) } else { None },
        motor,
        motor_x,
        face_y,
        holes,
        recess_r,
        plate_t,
        slot,
        slot_in,
        plate,
        gap,
        pinion_most,
        spur_z,
        slipper,
        spacer,
        shaft_end,
        ratio,
        internal,
        same_direction: drive::same_direction(idlers as usize + 1),
        kv: p.num("kv"),
        volts: p.num("voltage"),
        tire,
        warnings,
    })
}

/// A rectangle with rounded corners, radius `r`, from `a` to `b`.
fn rounded(a: P, b: P, r: f64) -> Vec<Piece> {
    let (x0, y0, x1, y1) = (a[0], a[1], b[0], b[1]);
    let r = r.min((x1 - x0) / 2.0).min((y1 - y0) / 2.0);
    let arc = |c: P, from: f64| Piece::Arc { c, a: [round(c[0] + r * from.cos()), round(c[1] + r * from.sin())], b: [round(c[0] + r * (from + PI / 2.0).cos()), round(c[1] + r * (from + PI / 2.0).sin())] };
    vec![
        Piece::Line(vec![[round(x0 + r), y0], [round(x1 - r), y0]]),
        arc([x1 - r, y0 + r], -PI / 2.0),
        Piece::Line(vec![[x1, round(y0 + r)], [x1, round(y1 - r)]]),
        arc([x1 - r, y1 - r], 0.0),
        Piece::Line(vec![[round(x1 - r), y1], [round(x0 + r), y1]]),
        arc([x0 + r, y1 - r], PI / 2.0),
        Piece::Line(vec![[x0, round(y1 - r)], [x0, round(y0 + r)]]),
        arc([x0 + r, y0 + r], PI),
    ]
}

/// A slot along X: a stadium `length` long between its ends' centres, `d` wide, about `c`.
fn slot(c: P, length: f64, d: f64) -> Vec<Piece> {
    let (r, h) = (d / 2.0, length / 2.0);
    if h < 1e-6 {
        return vec![circle(c, r)];
    }
    let (x0, x1, y) = (round(c[0] - h), round(c[0] + h), c[1]);
    vec![
        Piece::Line(vec![[x0, round(y - r)], [x1, round(y - r)]]),
        Piece::Arc { c: [x1, y], a: [x1, round(y - r)], b: [x1, round(y + r)] },
        Piece::Line(vec![[x1, round(y + r)], [x0, round(y + r)]]),
        Piece::Arc { c: [x0, y], a: [x0, round(y + r)], b: [x0, round(y - r)] },
    ]
}

pub fn stems(g: &Plan) -> Vec<String> {
    let mut out = vec!["Gearbox half A".to_string(), "Gearbox half B".to_string()];
    if let Some(l) = g.pin {
        out.push(format!("Gearbox pin {} x {}", short(PIN), short(l)));
    }
    out.push(shaft_stem(g, "top shaft", top_shaft_length(g)));
    out.push(g.top.stem.clone());
    if let Some(i) = &g.idler {
        out.push(i.stem.clone());
    }
    if g.spacer >= 1.0 {
        out.push(format!("Gearbox spacer {} x {}", short(g.shaft.size), short(g.spacer)));
    }
    out.extend(differential::stems(&g.diff));
    out.push(g.pinion.stem.clone());
    out.push(g.spur.stem.clone());
    if let Some(sl) = &g.slipper {
        out.push(format!("Gearbox slipper hub {}", short(2.0 * sl.disc)));
        out.push(format!("Gearbox slipper pad {}", short(2.0 * sl.pad.1)));
        out.push(format!("Gearbox slipper plate {}", short(2.0 * sl.disc)));
        if sl.spring.printed {
            out.push(format!("Gearbox slipper spring {} x {}", short(sl.spring.mean), short(sl.spring.free)));
        }
    }
    out
}

/// Where the motor's slots run along X, their middle and their length between end centres: half
/// the mesh slot out from the motor, `slot_in` in.
fn slot_along(g: &Plan) -> (f64, f64) {
    (round(g.motor_x + (g.slot_in - g.slot / 2.0) / 2.0), round(g.slot / 2.0 + g.slot_in))
}

/// The pinions the mesh slot takes: five teeth more, fewer as far as it reaches in, those whose
/// teeth clear the motor's screws' heads.
fn pinions_covered(g: &Plan) -> String {
    let z = g.pinion.gear.teeth;
    let fewer = ((2.0 * g.slot_in / g.module_s + 1e-9).floor() as u32).min(5);
    let most = g.pinion_most.min(z + 5);
    let heads = if most < z + 5 { " (a larger pinion's teeth reach the motor's screws' heads)" } else { "" };
    let box_side = if fewer < 5 { " (a smaller one's motor would meet the box)" } else { "" };
    format!("{} to {} teeth{box_side}{heads}", z.saturating_sub(fewer), most)
}

fn shaft_stem(g: &Plan, what: &str, length: f64) -> String {
    format!("Gearbox {what} d {} x {}{}", short(g.shaft.size), short(length), if g.steel { " (steel)" } else { "" })
}

/// The top shaft: from inside half B's bearing out past the spur's stack.
fn top_shaft_length(g: &Plan) -> f64 {
    round(g.width + g.floor - 0.5 - g.shaft_end)
}

/// An idler post's shoulder: round its journal, the idler's face resting on it.
fn post_shoulder(g: &Plan) -> f64 {
    round(g.shaft.size / 2.0 + 1.6)
}

pub fn build(host: &mut dyn Host, p: &Params, ctx: &Ctx) -> Result<Value, Failure> {
    let g = plan(p, ctx)?;
    let joints = p.flag("joints") && !ctx.preview;
    let stems = stems(&g);
    let mut run = ctx.start(host, &stems, p.choice("plane"))?;
    let mut names = stems.iter();
    let mut next = || names.next().cloned().unwrap_or_default();
    // The housing: half A with the motor's plate, half B turned over at the far side.
    let (ha, _) = run.part(&next())?;
    build_half(&mut run, ctx, &g, 0)?;
    run.layers(half_grain(ctx, &g, 0));
    run.place(ha, Place::shift([0.0, 0.0, -g.floor]));
    let (hb, _) = run.part(&next())?;
    build_half(&mut run, ctx, &g, 1)?;
    run.layers(half_grain(ctx, &g, 1));
    run.place(hb, Place::about_x(PI).then(&Place::shift([0.0, 0.0, g.width + g.floor])));
    // The printed pins joining them, one in each post, half in either half.
    let mut pins = Vec::new();
    if let Some(length) = g.pin {
        let (pin, name) = run.part(&next())?;
        let s = Section::new(Profile::Round, PIN, 0.0);
        let bed = s.bed(ctx.lean());
        extrude(&mut run, &name, "pin", Plane::Across(0.0), &s.outline(bed), length, Op::New, json!({}))?;
        run.print_face([0.0, round(bed), round(length / 2.0)])?;
        run.layers(ctx.grain("lying on a flat").up(grain::Y).load(grain::pull("the pin", grain::Z)).load(grain::shear("the pin", grain::Z)));
        // The others copied from the first, shifted: one host call each.
        let first = g.posts[0];
        run.place(pin, Place::shift([first[0], first[1], round(g.meet - g.post_depth[0] + 0.2)]));
        pins.push(pin);
        for post in &g.posts[1..] {
            pins.push(run.again_by(pin, [post[0] - first[0], post[1] - first[1], 0.0])?);
        }
    }
    // The top shaft, its gear in the middle of the box, and the spacers either side of it.
    let mid = g.width / 2.0;
    let (top_shaft, _) = run.part(&next())?;
    build_shaft(&mut run, ctx, &g, top_shaft_length(&g))?;
    // Drawn from its inner end in half B along its own Z, laid along −Z from there, turned about Y
    // so that its flat stays on +Y, where the gears' keys have theirs.
    run.place(top_shaft, Place::about_y(PI).then(&Place::shift([0.0, 0.0, g.width + g.floor - 0.5])));
    let (top, _) = g.top.build(&mut run, g.turns[0])?;
    next();
    run.print_face(g.top.print_point(PI / 2.0))?;
    run.layers(spur_grain(ctx, &g.top));
    run.place(top, Place::shift([0.0, 0.0, mid - g.top.face / 2.0]));
    // The idlers, on their posts.
    let mut idler_gears = Vec::new();
    if let Some(i) = &g.idler {
        let (gear, _) = i.build(&mut run, 0.0)?;
        next();
        run.print_face(i.print_point(PI / 2.0))?;
        run.layers(spur_grain(ctx, i));
        for k in 0..g.idlers as usize {
            let place = Place::about_z(g.turns[k + 1]).then(&Place::shift([g.xs[k + 1], 0.0, mid - i.face / 2.0]));
            if k == 0 {
                run.place(gear, place);
                idler_gears.push(gear);
            } else {
                idler_gears.push(run.again(gear, place)?);
            }
        }
    }
    // The spacers that hold the top gear in the middle of the box, on its shaft.
    let mut spacers = Vec::new();
    if g.spacer >= 1.0 {
        let (sp, name) = run.part(&next())?;
        let ring = [circle([0.0, 0.0], g.shaft.size / 2.0 + 1.6), circle([0.0, 0.0], (g.shaft.size + ctx.printer.fit_sliding + ctx.printer.hole_comp) / 2.0)];
        extrude(&mut run, &name, "body", Plane::Across(0.0), &ring, g.spacer, Op::New, json!({}))?;
        run.print_face([round(g.shaft.size / 2.0 + 0.8 + 0.1), 0.0, 0.0])?;
        run.layers(ctx.grain("flat").load(grain::press("the spacer between the gear and the bearing", grain::Z)));
        run.place(sp, Place::shift([0.0, 0.0, 0.25]));
        spacers.push(sp);
        spacers.push(run.again_by(sp, [0.0, 0.0, g.width - 0.5 - g.spacer])?);
    }
    // The differential, its ring meshing with the last idler (or the top gear).
    let x_out = *g.xs.last().unwrap();
    let t_out = *g.turns.last().unwrap();
    let mut out = json!({"settings": ctx.describe()});
    let at = Place::about_z(t_out).then(&Place::shift([x_out, 0.0, mid]));
    let parts = differential::build(&mut run, ctx, &g.diff, at, Some(ha), joints, &mut out)?;
    for _ in differential::stems(&g.diff) {
        next();
    }
    // The motor's pinion and the spur, outside half A.
    let band = g.spur_z - g.spur.face;
    let (pinion, _) = g.pinion.build(&mut run, PI * (f64::from(g.spur.gear.teeth) - 1.0) / f64::from(g.pinion.gear.teeth))?;
    next();
    run.print_face(g.pinion.print_point(PI / 2.0))?;
    run.layers(spur_grain(ctx, &g.pinion));
    run.place(pinion, Place::shift([g.motor_x, 0.0, band]));
    let (spur, spur_name) = g.spur.build(&mut run, 0.0)?;
    next();
    run.print_face(g.spur.print_point(PI / 2.0))?;
    run.layers(spur_grain(ctx, &g.spur));
    let _ = spur_name;
    run.place(spur, Place::shift([0.0, 0.0, band]));
    let mut slipper_parts = Vec::new();
    if let Some(sl) = &g.slipper {
        slipper_parts = build_slipper(&mut run, ctx, &g, sl, &mut next)?;
    }
    let mut held = Held::default();
    if joints {
        run.fixed(ha);
        let mut on_housing = vec![hb];
        on_housing.extend(&pins);
        held.hold(&run, ha, &on_housing);
        run.turns_on(pinion, ha);
        run.turns_on(top_shaft, ha);
        // The pinion drives the spur, the top gear the idlers in turn, the last the differential.
        // Each mesh turns its gears opposite ways; the top shaft's joint counts about −Z, the
        // others' about +Z, so a coupling to or from it turns their values the same way.
        run.geared(pinion, top_shaft, f64::from(g.pinion.gear.teeth), f64::from(g.spur.gear.teeth), true, false);
        let mut driver = top_shaft;
        let mut driver_teeth = f64::from(g.top.gear.teeth);
        for gear in &idler_gears {
            run.turns_on(*gear, ha);
            let zi = f64::from(g.idler.as_ref().map_or(1, |i| i.gear.teeth));
            run.geared(driver, *gear, driver_teeth, zi, driver == top_shaft, false);
            driver = *gear;
            driver_teeth = zi;
        }
        run.geared(driver, parts.case, driver_teeth, f64::from(g.diff.spec.ring_teeth), driver == top_shaft, false);
        // The top gear, the spur, the spacers and the slipper's parts turn with the top shaft, the
        // differential's case parts and pins with its case.
        let mut on_shaft = vec![top, spur];
        on_shaft.extend(&spacers);
        on_shaft.extend(slipper_parts);
        held.hold(&run, top_shaft, &on_shaft);
        held.hold(&run, parts.case, &parts.held);
    }
    describe(&g, &mut out);
    run.finish(&mut out)?;
    held.make(host, &mut out)?;
    if out.get("joints").is_some() {
        out["motion_note"] = json!("drive the pinion's joint: the spur, the top shaft, the idlers and the differential's case follow; drive the differential's side gear A on its case to turn its outdrives against each other");
    }
    Ok(out)
}

/// A housing half, printed on its outer face: its floor (half A's with the motor's plate), its
/// walls or posts, the shafts' bearing pockets and the holes through them, the posts' holes, and
/// half A's motor recess, screw slots and boss slot.
fn build_half(run: &mut Run, ctx: &Ctx, g: &Plan, k: usize) -> Result<(), Failure> {
    let pr = &ctx.printer;
    let name = run.body();
    let t = g.floor;
    let outline = rounded([g.box_x.0, -g.box_y], [g.box_x.1, g.box_y], g.corner);
    extrude(run, &name, "floor", Plane::Across(0.0), &outline, t, Op::New, json!({}))?;
    if k == 0 {
        let (x0, x1, y) = g.plate;
        extrude(run, &name, "motor plate", Plane::Across(0.0), &rounded([x0, -y], [x1 + g.wall, y], 2.0), t, Op::Join, json!({}))?;
    }
    let half = round(g.width / 2.0);
    if g.frame {
        // Posts the full width on half A; half B is a plate.
        if k == 0 {
            let posts: Vec<Piece> = g.posts.iter().map(|p| circle(*p, g.post_r)).collect();
            extrude(run, &name, "posts", Plane::Across(t), &posts, g.width, Op::Join, json!({}))?;
        }
    } else {
        let mut ring = outline.clone();
        ring.extend(rounded([g.box_x.0 + g.wall, -g.box_y + g.wall], [g.box_x.1 - g.wall, g.box_y - g.wall], (g.corner - g.wall).max(0.5)));
        extrude(run, &name, "walls", Plane::Across(t), &ring, half, Op::Join, json!({}))?;
        let posts: Vec<Piece> = g.posts.iter().map(|p| circle(*p, g.post_r)).collect();
        extrude(run, &name, "posts", Plane::Across(t), &posts, half, Op::Join, json!({}))?;
    }
    // The posts' holes: blind for printed pins in both halves; for screws, through half B and a
    // pilot in half A.
    let top = if g.frame && k == 0 { t + g.width } else if g.frame { t } else { t + half };
    let pilot = hardware::machine_screw_cad_hole(Size::M3, hardware::ENGAGEMENT, pr.hole_comp).unwrap_or(2.8);
    let (hole, depth) = match (g.screws, k) {
        // Through, or down to the sacrificial layer over the head's counterbore.
        (true, 1) if g.sink.1 > 0.0 => (g.post_hole, top - g.sink.1),
        (true, 1) => (g.post_hole, top + 1.0),
        (true, _) => (pilot, top - 1.2),
        (false, _) => (g.post_hole, g.post_depth[k]),
    };
    let holes: Vec<Piece> = g.posts.iter().map(|p| circle(*p, hole / 2.0)).collect();
    extrude(run, &name, "post holes", Plane::Across(top + 0.01), &holes, depth + 0.01, Op::Cut, json!({"direction": "negative"}))?;
    if g.screws && k == 0 && g.screw_end + SCREW_THREAD < top {
        // Above the thread, the screw passes clear: it holds in the floor and the post's foot.
        let clear: Vec<Piece> = g.posts.iter().map(|p| circle(*p, g.post_hole / 2.0)).collect();
        extrude(run, &name, "post clearances", Plane::Across(top + 0.01), &clear, top - g.screw_end - SCREW_THREAD + 0.01, Op::Cut, json!({"direction": "negative"}))?;
    }
    // A shaft's seat at each axis: a bought bearing pressed into a pocket from the inside, on a lip
    // with a hole the shaft passes; or a printed bushing's sliding hole.
    let seats = [0.0, *g.xs.last().unwrap()];
    let (pocket, lip_hole) = if g.bushings { (0.0, g.shaft.size + pr.fit_sliding + pr.hole_comp) } else { (ctx.press(g.bearing.outer), g.bearing.outer - if g.bearing.outer <= 12.0 { 1.25 } else { 2.5 }) };
    let mut through: Vec<Piece> = seats.iter().map(|x| circle([*x, 0.0], lip_hole / 2.0)).collect();
    if k == 0 {
        // The motor's screws' and boss's slots along X, for the pinions the slot covers: the boss on
        // the pinion's axis, the screws about the face's centre.
        let m = &g.motor;
        let (x, length) = slot_along(g);
        let clear = hardware::compensated(m.thread.clearance, pr.hole_comp);
        through.extend(g.holes.iter().flat_map(|h| slot([x + h[0], g.face_y + h[1]], length, clear)));
        through.extend(slot([x, 0.0], length, m.boss.0 + 1.0 + pr.hole_comp));
    }
    let idler_xs = &g.xs[1..=g.idlers as usize];
    // The idlers' screws: clear through half B's floor, their pilots through half A's floor and
    // shoulder; half A's journals pass them free ([`journal_hole`]).
    let idler_hole = g.idler_screw.map(|(s, _)| idler_hole(ctx, s, k));
    let sunk = k == 1 && g.sink.0 > 0.0;
    if let Some(d) = idler_hole.filter(|_| !sunk) {
        through.extend(idler_xs.iter().map(|x| circle([*x, 0.0], d / 2.0)));
    }
    extrude(run, &name, "holes", Plane::Across(-0.5), &through, t + 1.0, Op::Cut, json!({}))?;
    if sunk && (g.screws || g.idler_screw.is_some()) {
        // The screws' heads in counterbores, the holes going on a layer above them, which the
        // screws break through.
        let r = hardware::compensated(hardware::counterbore(Size::M3, hardware::Head::Iso4762).map_or(6.5, |c| c.diameter), pr.hole_comp) / 2.0;
        let mut heads: Vec<Piece> = if g.screws { g.posts.iter().map(|p| circle(*p, r)).collect() } else { Vec::new() };
        if g.idler_screw.is_some() {
            heads.extend(idler_xs.iter().map(|x| circle([*x, 0.0], r)));
        }
        extrude(run, &name, "screw heads", Plane::Across(-0.5), &heads, g.sink.0 + 0.5, Op::Cut, json!({}))?;
        if let Some(d) = idler_hole {
            let holes: Vec<Piece> = idler_xs.iter().map(|x| circle([*x, 0.0], d / 2.0)).collect();
            extrude(run, &name, "idler screw holes", Plane::Across(g.sink.1), &holes, t - g.sink.1 + 0.01, Op::Cut, json!({}))?;
        }
    }
    if pocket > 0.0 {
        let pockets: Vec<Piece> = seats.iter().map(|x| circle([*x, 0.0], pocket / 2.0)).collect();
        extrude(run, &name, "bearing seats", Plane::Across(t + 0.01), &pockets, g.bearing.width_shielded + 0.01, Op::Cut, json!({"direction": "negative"}))?;
    }
    if k == 0 && g.plate_t < t - 1e-9 {
        // The motor's face in a recess down to the plate's thickness, so its shaft reaches the spur:
        // the whole of its body, wherever along the slot it sits.
        let (x, length) = slot_along(g);
        extrude(run, &name, "motor recess", Plane::Across(t + 0.01), &slot([x, g.face_y], length, 2.0 * g.recess_r), t - g.plate_t + 0.01, Op::Cut, json!({"direction": "negative"}))?;
    }
    // The idlers' posts: half A's a shoulder up to the idler and the journal through it into half
    // B's stub, whose shoulder comes down to the idler's other face, a socket for the journal.
    if g.idlers > 0 {
        let xs = &g.xs[1..=g.idlers as usize];
        let shoulder = idler_shoulder(g);
        let rs = post_shoulder(g);
        let hollow = |r: f64, d: Option<f64>| -> Vec<Piece> { xs.iter().flat_map(|x| std::iter::once(circle([*x, 0.0], r)).chain(d.map(|d| circle([*x, 0.0], d / 2.0)))).collect() };
        // Half A's shoulder holds the screw's thread (with the floor); its journal passes it free.
        extrude(run, &name, "idler posts", Plane::Across(t), &hollow(rs, idler_hole), shoulder, Op::Join, json!({}))?;
        let (journal, socket) = idler_journal(g);
        if k == 0 {
            let free = g.idler_screw.map(|_| journal_hole(ctx));
            extrude(run, &name, "idler journals", Plane::Across(t + shoulder), &hollow(g.shaft.size / 2.0, free), journal, Op::Join, json!({}))?;
        } else {
            let sockets: Vec<Piece> = xs.iter().map(|x| circle([*x, 0.0], (g.shaft.size + pr.fit_snug + pr.hole_comp) / 2.0)).collect();
            extrude(run, &name, "idler sockets", Plane::Across(t + shoulder + 0.01), &sockets, socket, Op::Cut, json!({"direction": "negative"}))?;
        }
    }
    // Between the top shaft and the first idler (or the output), off the axis line.
    let a = [g.xs[1] / 2.0, -g.box_y + g.wall + 1.0];
    let b = [g.xs[1] / 2.0, g.box_y - g.wall - 1.0];
    let face: Vec<Piece> = outline.iter().cloned().chain(seats.iter().map(|x| circle([*x, 0.0], lip_hole / 2.0))).collect();
    match print_point(&face, a, b) {
        Some((p, _)) => run.print_face([round(p[0]), round(p[1]), 0.0])?,
        None => return Err(Failure::Input("gear_module", "leaves the housing's floor no flat to print on".into())),
    }
    Ok(())
}

/// How much of a post's screw holds in half A's pilot, at its end: the rest passes clear.
const SCREW_THREAD: f64 = 6.0;

/// The thread an ISO 4762 M3 socket head screw is sold with: the whole of it up to 20 mm long,
/// 18 mm on a longer one, its plain shank above.
#[cfg(test)]
fn m3_thread(length: f64) -> f64 {
    if length <= 20.0 + 1e-9 { length } else { 18.0 }
}

/// An idler's shoulder: from the floor to half a millimetre short of the idler's face, which
/// leaves the idler `float` between its two shoulders.
fn idler_shoulder(g: &Plan) -> f64 {
    let face = g.idler.as_ref().map_or(0.0, |i| i.face);
    round(g.width / 2.0 - face / 2.0 - 0.25)
}

/// Half A's journal for an idler, above its shoulder, through the idler into half B's socket, and
/// the socket's depth: 0.05 more than the journal goes in, so that a screw drawing the halves
/// together bottoms the journal in it long before it takes up the idler's float.
fn idler_journal(g: &Plan) -> (f64, f64) {
    let face = g.idler.as_ref().map_or(0.0, |i| i.face);
    let journal = face + 0.5 + 3.0;
    let shoulder = idler_shoulder(g);
    let enters = shoulder + journal - (g.width - shoulder);
    (journal, round(enters + 0.05))
}

/// The hole through an idler's journal for its screw: the screw's own size, so that it passes
/// without cutting a thread in a journal's thin wall, nor twisting it as it is driven.
fn journal_hole(ctx: &Ctx) -> f64 {
    Size::M3.diameter() + ctx.printer.hole_comp
}

/// The hole for an idler's screw in half `k`: its pilot in half A, its clearance in half B.
fn idler_hole(ctx: &Ctx, s: Size, k: usize) -> f64 {
    let pr = &ctx.printer;
    if k == 0 {
        hardware::machine_screw_cad_hole(s, hardware::ENGAGEMENT, pr.hole_comp).unwrap_or(0.85 * s.diameter() + pr.hole_comp)
    } else {
        hardware::compensated(s.clearance(Clearance::Medium), pr.hole_comp)
    }
}

/// How far a screw from half B reaches into half A's floor, past the posts' and the journals'
/// roots, for steel to carry them there.
const SCREW_IN_FLOOR: f64 = 1.5;

/// A screw from half B's outer face into half A, `span` between the two outer faces: the longest
/// sold that ends half a millimetre or more short of its pilot's end 1.2 over the bed. Where it
/// ends less than [`SCREW_IN_FLOOR`] into half A's `floor`, its head sinks in a counterbore in
/// half B's outer face until it does, the hole going on a sacrificial layer above
/// ([`kit::sacrificial`]), no higher than a millimetre short of half B's floor's top. Its length,
/// and the counterbore's depth and that layer's top (none: 0).
fn through_screw(span: f64, floor: f64, layer: f64) -> (f64, (f64, f64)) {
    let length = SCREW_LENGTHS.into_iter().filter(|l| *l <= span - 1.7 + 1e-9).fold(SCREW_LENGTHS[0], f64::max);
    let short_by = span - length - (floor - SCREW_IN_FLOOR);
    if short_by <= 1e-9 {
        return (length, (0.0, 0.0));
    }
    let (bottom, top) = kit::sacrificial(short_by, layer);
    if top <= floor - 1.0 + 1e-9 && span - length - bottom >= 1.7 - 1e-9 {
        (length, (round(bottom), round(top)))
    } else {
        (length, (0.0, 0.0))
    }
}

/// The M3 screw through each idler's journal, as long as the posts' (`length`): none where the
/// journal leaves less than two lines round the hole it passes through ([`journal_hole`]).
fn idler_screw(ctx: &Ctx, shaft: f64, length: f64) -> Option<(Size, f64)> {
    let s = Size::M3;
    ((shaft - journal_hole(ctx)) / 2.0 >= ctx.printer.min_wall() - 1e-9 && idler_hole(ctx, s, 1) < shaft).then_some((s, length))
}

/// A housing half's grain, flat on its outer face: the floor carries the bearings in its layers;
/// its posts stand, pulled and bent where the halves join, which a screw through them clamps, or
/// steel spans where its thread reaches past a post's root into the floor; half A's idler journals
/// stand, bent by the idlers, which a screw through each spans.
fn half_grain(ctx: &Ctx, g: &Plan, k: usize) -> Grain {
    let mut g2 = ctx.grain("flat on its outer face").load(grain::bend("the floor round the bearings", grain::X));
    let into_floor = g.screw_end <= g.floor - SCREW_IN_FLOOR + 1e-9;
    let steel = |what: &str| format!("the M3 screw through each reaches {} mm into the floor, past {what}", short(round(g.floor - g.screw_end)));
    let has_posts = !(g.frame && k == 1);
    if has_posts {
        g2 = g2.load(match (g.screws, k) {
            (true, 1) => grain::pull("the posts", grain::Z).clamped("the M3 screw through each, into half A"),
            (true, _) if into_floor => grain::pull("the posts", grain::Z).steel(steel("their roots")),
            (true, _) => grain::pull("the posts, their screws ending above the floor", grain::Z),
            (false, _) => grain::pull("the posts, joined by printed pins", grain::Z),
        });
    }
    if g.idlers > 0 {
        let journals = |what: &str| grain::bend(if k == 0 { format!("the idlers' journals and shoulders{what}") } else { format!("the idlers' shoulders{what}") }, grain::Z);
        g2 = g2.load(match (g.idler_screw.is_some(), k) {
            (true, 0) if into_floor => journals("").steel(steel("the shoulders' and journals' roots")),
            (true, 0) => journals(", their screws ending above the floor"),
            (true, _) => journals("").steel("the M3 screw through each passes through the shoulder's root into half A"),
            (false, _) => journals(", too thin round an M3 for a screw"),
        });
    }
    g2
}

/// A shaft lying on its flat as it prints (or bought steel, a reference), drawn along its own Z.
/// Under a slipper, the pilot of the screw that squeezes the spring in its outer end.
fn build_shaft(run: &mut Run, ctx: &Ctx, g: &Plan, length: f64) -> Result<(), Failure> {
    let name = run.body();
    let bed = g.shaft.bed(ctx.lean());
    if g.steel {
        extrude(run, &name, "shaft", Plane::Across(0.0), &g.shaft.bore(0.0).outline([0.0, 0.0], 0.0), length, Op::New, json!({}))?;
    } else {
        extrude(run, &name, "shaft", Plane::Across(0.0), &g.shaft.outline(bed), length, Op::New, json!({}))?;
    }
    if g.slipper.is_some() {
        let depth = end_pilot_depth(length);
        extrude(run, &name, "end pilot", Plane::Across(round(length + 0.5)), &[circle([0.0, 0.0], round(end_pilot(ctx) / 2.0))], depth + 0.5, Op::Cut, json!({"direction": "negative"}))?;
    }
    if !g.steel {
        run.print_face([0.0, round(bed), round(length / 2.0)])?;
        let mut grain_ = ctx.grain("lying on its flat").up(grain::Y).load(grain::twist("the shaft", grain::Z));
        if let Some(sl) = &g.slipper {
            grain_ = grain_.load(slipper_pilot(ctx, sl, length));
        }
        run.layers(grain_);
    }
    Ok(())
}

/// A spur gear's grain, flat: its teeth lie in the layers, its keyed bore stands.
fn spur_grain(ctx: &Ctx, s: &Spur) -> Grain {
    ctx.grain("flat").load(s.teeth()).load(grain::hoop("the bore", grain::Z))
}

/// The slipper's screw in the top shaft's end, lying in the layers: the spring pulls on it. Sized
/// when the thread's shear across the layers, half the pilot's round over its depth at the
/// profile's share of the printed shaft's allowable shear, holds the spring's force.
fn slipper_pilot(ctx: &Ctx, sl: &SlipperPlan, length: f64) -> grain::Load {
    let load = grain::thread("the slipper screw's thread in the shaft's end", grain::Z);
    let Some((share, _)) = grain::across(&ctx.printer.material) else { return load };
    let holds = PI * end_pilot(ctx) * end_pilot_depth(length) / 2.0 * share * omicore::shaft::PRINTED_SHEAR;
    let force = sl.spring.force();
    if holds >= force {
        load.sized(format!("it holds {} N across the layers, the spring pushes {} N", holds.floor(), force.ceil()))
    } else {
        load
    }
}

/// The M3 pilot in the top shaft's outer end, for the slipper's screw.
fn end_pilot(ctx: &Ctx) -> f64 {
    hardware::machine_screw_cad_hole(Size::M3, hardware::ENGAGEMENT, ctx.printer.hole_comp).unwrap_or(2.5)
}

/// How deep that pilot goes, in a shaft `length` long.
fn end_pilot_depth(length: f64) -> f64 {
    round(8.0f64.min(length / 2.0))
}

/// The slipper's parts on the top shaft outside half A: the hub, the pads, the pressure plate and
/// a printed spring, each placed with its own Z pointing out (−Z), turned about Y as the shaft is,
/// their keys' flats on its flat. Returns their parts.
fn build_slipper(run: &mut Run, ctx: &Ctx, g: &Plan, sl: &SlipperPlan, next: &mut dyn FnMut() -> String) -> Result<Vec<usize>, Failure> {
    let pr = &ctx.printer;
    let key = g.shaft.bore(pr.fit_snug + pr.hole_comp);
    let slide = g.shaft.bore(pr.fit_sliding + pr.hole_comp);
    let out_z = |z: f64| Place::about_y(PI).then(&Place::shift([0.0, 0.0, round(z)]));
    let start = -g.floor - g.gap;
    let mut parts = Vec::new();
    // The hub: its disc on the housing's side, its boss through the spur and the pads.
    let (hub, name) = run.part(&next())?;
    let mut disc = vec![circle([0.0, 0.0], sl.disc)];
    disc.extend(key.outline([0.0, 0.0], 0.0));
    extrude(run, &name, "disc", Plane::Across(0.0), &disc, sl.disc_t, Op::New, json!({}))?;
    let mut boss = vec![circle([0.0, 0.0], sl.boss / 2.0)];
    boss.extend(key.outline([0.0, 0.0], 0.0));
    extrude(run, &name, "boss", Plane::Across(sl.disc_t), &boss, sl.boss_l, Op::Join, json!({}))?;
    run.print_face([round((sl.boss / 2.0 + sl.disc) / 2.0), 0.0, 0.0])?;
    run.layers(ctx.grain("flat on its disc").load(ctx.hub_twist(grain::twist("the boss", grain::Z), key.reach(), sl.boss / 2.0, g.shaft.size / 2.0)).load(grain::press("the disc on the pad", grain::Z)));
    run.place(hub, out_z(start));
    parts.push(hub);
    // The pads: TPU rings, one at the spur's outer face, and with two its inner too.
    let (pad, name) = run.part(&next())?;
    extrude(run, &name, "ring", Plane::Across(0.0), &[circle([0.0, 0.0], sl.pad.1), circle([0.0, 0.0], sl.pad.0)], sl.pad_t, Op::New, json!({}))?;
    run.print_face([round((sl.pad.0 + sl.pad.1) / 2.0), 0.0, 0.0])?;
    run.layers(ctx.grain("flat, in TPU").load(grain::press("the pad between the spur and its disc", grain::Z)));
    let washer = 0.5;
    let spur_out = g.spur_z - g.spur.face;
    let outer_pad = spur_out - washer;
    run.place(pad, out_z(outer_pad));
    parts.push(pad);
    if sl.kind == Slipper::Dual {
        parts.push(run.again(pad, out_z(start - sl.disc_t))?);
    }
    // The pressure plate, keyed to the shaft's flat but free to slide along it.
    let (plate, name) = run.part(&next())?;
    let mut ring = vec![circle([0.0, 0.0], sl.disc)];
    ring.extend(slide.outline([0.0, 0.0], 0.0));
    extrude(run, &name, "plate", Plane::Across(0.0), &ring, sl.plate_t, Op::New, json!({}))?;
    run.print_face([round((g.shaft.size / 2.0 + sl.disc) / 2.0 + 0.3), 0.0, 0.0])?;
    run.layers(ctx.grain("flat").load(grain::press("the plate between the spring and the pad", grain::Z)));
    let plate_z = outer_pad - sl.pad_t;
    run.place(plate, out_z(plate_z));
    parts.push(plate);
    // A printed spring: a diamond-section coil standing on a flat ring, a ring with a 45° underside
    // on its top.
    if sl.spring.printed {
        let sp = &sl.spring;
        let (spring, name) = run.part(&next())?;
        let (r, h) = (sp.mean / 2.0, sp.half());
        revolve(run, &name, "base", &[[r - h, 0.0], [r + h, 0.0], [r + h, sp.ring], [r - h, sp.ring]], Op::New)?;
        // The first diamond sunk 0.4 into the base ring, so the coil grows out of it.
        let zc = sp.ring + h - 0.4;
        let diamond = [polygon(&[[round(r - h), round(zc)], [round(r), round(zc - h)], [round(r + h), round(zc)], [round(r), round(zc + h)]])];
        let section = run.sketch(&Sketch::of(format!("{name} wire profile"), Plane::Axial, &diamond))?;
        let body = run.body();
        run.feature("solid.coil", json!({"sketch": section, "revolutions": sp.turns, "pitch": sp.pitch, "operation": "join", "targets": [body], "name": format!("{name} coil")}))?;
        let top = zc + sp.turns * sp.pitch;
        // The cap: a flat ring 0.4 over the last diamond's peak, its underside the diamond's 45° V.
        revolve(run, &name, "cap", &[[r - h, top], [r, top - h], [r + h, top], [r + h, top + h + 0.4], [r - h, top + h + 0.4]], Op::Join)?;
        run.print_face([round(r), 0.0, 0.0])?;
        run.layers(ctx.grain("standing on its base ring").load(grain::twist("the coil's wire, which a squeeze twists about its own length", grain::X)));
        run.place(spring, out_z(plate_z - sl.plate_t));
        parts.push(spring);
    }
    Ok(parts)
}

/// The gearbox's numbers, for the reply.
fn describe(g: &Plan, out: &mut Value) {
    let motor_rpm = g.kv * g.volts;
    let mut v = json!({
        "ratio": round(g.ratio),
        "ratio_chain": format!("spur / pinion × output / top = {} / {} × {} / {} = {}", g.spur.gear.teeth, g.pinion.gear.teeth, g.diff.spec.ring_teeth, g.top.gear.teeth, short(g.ratio)),
        "internal_ratio": round(g.internal),
        "idlers": g.idlers,
        "output_turns": if g.same_direction { "the same way as the top shaft" } else { "against the top shaft" },
        "spur_and_pinion": {"pinion": g.pinion.gear.teeth, "spur": g.spur.gear.teeth, "module_mm": round(g.module_s), "diametral_pitch": g.dp, "centre_distance_mm": round(-g.motor_x)},
        "gears_inside": {"module_mm": g.module, "top": g.top.gear.teeth, "idler": g.idler.as_ref().map(|i| i.gear.teeth), "output": g.diff.spec.ring_teeth, "shafts_mm": g.xs},
        "motor": {"name": g.motor.name, "mesh_slot_mm": slot_along(g).1, "pinions_covered": pinions_covered(g), "plate_mm": g.plate_t},
        "housing": {"kind": if g.frame { "open frame" } else { "split halves" }, "length_mm": round(g.box_x.1 - g.box_x.0), "width_mm": round(2.0 * g.box_y), "inside_mm": g.width, "floor_mm": g.floor},
    });
    if g.kv > 0.0 && g.volts > 0.0 {
        let output = motor_rpm / g.ratio;
        v["output_speed_rpm"] = json!(round(output));
        v["top_speed_kmh"] = json!(round(drive::top_speed_kmh(g.kv, g.volts, g.ratio, g.tire)));
        v["top_speed_note"] = json!(format!("unloaded: {} kV × {} V = {} rpm at the motor, on {} mm tires", short(g.kv), short(g.volts), short(motor_rpm), short(g.tire)));
    }
    v["torque"] = json!({
        "multiplier": round(g.ratio * drive::MESH_EFFICIENCY.powi(2 + g.idlers as i32)),
        "note": format!("the output turns {} times the motor's torque, less {:.0} % lost at {} meshes", short(g.ratio), 100.0 * (1.0 - drive::MESH_EFFICIENCY.powi(2 + g.idlers as i32)), 2 + g.idlers),
    });
    if let Some(sl) = &g.slipper {
        let force = sl.spring.force();
        v["slipper"] = json!({
            "faces": sl.faces, "pad_mm": {"inner": round(2.0 * sl.pad.0), "outer": round(2.0 * sl.pad.1)},
            "pad_mean_radius_mm": round(drive::pad_radius(sl.pad.0, sl.pad.1)), "friction": drive::PAD_FRICTION,
            "spring": {"printed": sl.spring.printed, "rate_n_per_mm": sl.spring.rate, "squeeze_mm": sl.spring.preload, "force_n": round(force), "free_length_mm": sl.spring.free, "wire_mm": if sl.spring.printed { json!(round(sl.spring.side)) } else { Value::Null }},
            "slip_torque_nm": round(sl.torque),
            "at_motor_nm": round(sl.torque / drive::train_ratio(&[(g.pinion.gear.teeth, g.spur.gear.teeth)])),
            "at_output_nm": round(sl.torque * g.internal),
            "formula": "T = n μ F r",
        });
    }
    let mut hw = Vec::new();
    if !g.bushings {
        hw.push(format!("4 × bearing {}ZZ ({} × {} × {}): the top shaft's two and the differential's two", g.bearing.name, g.bearing.bore, g.bearing.outer, g.bearing.width_shielded));
    }
    if g.steel {
        hw.push(format!("1 × Ø{} steel D shaft, {} mm (the top shaft)", short(g.shaft.size), short(top_shaft_length(g))));
    }
    if g.screws {
        hw.push(format!("4 × M3 × {} socket head screws joining the halves, through half B into half A's floor", short(g.screw)));
    }
    if let Some((s, l)) = g.idler_screw {
        let (screws, journals) = if g.idlers == 1 { ("screw", "idler's journal") } else { ("screws", "idlers' journals") };
        hw.push(format!("{} × {} × {} socket head {screws} through the {journals}, from half B into half A's floor", g.idlers, s.name(), short(l)));
    }
    let screws = motor::screws(&g.motor, g.plate_t, 0.0).map(|s| s.name()).unwrap_or_else(|_| format!("{} × {}", g.motor.thread.name, short(g.plate_t + 3.0)));
    let left_out = g.motor.holes().len() - g.holes.len();
    let others = if left_out > 0 { format!("; its other {left_out} holes lie by the boss, whose slot leaves their screws no seat") } else { String::new() };
    hw.push(format!("{} × {} socket head screws for the motor ({} deep into its face at most){others}", g.holes.len(), screws, g.motor.depth.map_or("unknown".into(), short)));
    if let Some(sl) = &g.slipper {
        hw.push(format!("{} × steel washers Ø{} × 0.5 on the spur's faces, where the pads rub: a slipping printed spur melts", sl.faces, short(2.0 * sl.pad.1)));
        if sl.faces == 1 {
            hw.push(format!("1 × PTFE washer Ø{} × 0.5 behind the spur", short(2.0 * sl.pad.1)));
        }
        if !sl.spring.printed {
            hw.push(format!("1 × compression spring, {} N/mm, inside Ø{} or more, about {} long", short(sl.spring.rate), short(g.shaft.size + 1.0), short(sl.spring.free)));
        }
        let length = screw_between(1.0 + 6.0, 1.0 + end_pilot_depth(top_shaft_length(g)) - 0.5);
        let tap = if g.steel { " (tap the steel shaft's end M3)" } else { "" };
        hw.push(format!("1 × M3 × {} screw and a washer Ø{} or more into the top shaft's end{tap}: tightened home, the washer on the shaft's end squeezes the spring {} mm", short(length), short(sl.spring.mean.ceil()), short(sl.spring.preload)));
    }
    v["hardware"] = json!(hw);
    v["print"] = json!({
        "housing": "each half on its outer face, the bearing pockets and the walls up",
        "gears": "flat, teeth upright",
        "shafts": if g.pin.is_some() { "lying on their flats, as the housing's pins do" } else { "lying on their flats" },
        "slipper": "the hub on its disc, the pads flat in TPU, the spring standing on its flat base ring: its diamond wire leans 45°",
    });
    if let Some(o) = out.as_object_mut() {
        o.insert("gearbox".into(), v);
    }
    warn(out, &g.warnings);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan_of(v: Value) -> Result<Plan, Failure> {
        let e = entry();
        let p = Params::check(&e, &v).unwrap();
        plan(&p, &Ctx::defaults())
    }

    /// The gearboxes the form makes at each scale with these inputs, those it does not refuse.
    fn boxes(values: &[Value]) -> Vec<(f64, Value, Plan)> {
        let e = entry();
        let mut out = Vec::new();
        for n in [5.0, 6.0, 8.0, 10.0, 12.0, 14.0, 16.0, 18.0, 20.0, 24.0, 28.0, 32.0] {
            let ctx = Ctx { scale: omicore::settings::Scale { n }, ..Ctx::defaults() };
            for v in values {
                match plan(&Params::check(&e, v).unwrap(), &ctx) {
                    Ok(g) => out.push((n, v.clone(), g)),
                    Err(Failure::Input(..)) => {}
                    Err(err) => panic!("1/{n} {v}: {err:?}"),
                }
            }
        }
        out
    }

    #[test]
    fn an_idlers_screw_bottoms_its_journal_before_it_pinches_the_idler_and_threads_only_where_its_thread_is() {
        let values: Vec<Value> = [1, 2, 3].iter().flat_map(|i| [json!({"idlers": i}), json!({"idlers": i, "screws": true}), json!({"idlers": i, "housing": "frame"}), json!({"idlers": i, "bushings": true})]).collect();
        let built = boxes(&values);
        assert!(built.iter().any(|(n, _, g)| *n == 10.0 && g.idler_screw.is_some()));
        for (n, v, g) in built {
            let ctx = Ctx { scale: omicore::settings::Scale { n }, ..Ctx::defaults() };
            let face = g.idler.as_ref().unwrap().face;
            let shoulder = idler_shoulder(&g);
            let float = g.width - 2.0 * shoulder - face;
            let (journal, socket) = idler_journal(&g);
            let enters = 2.0 * shoulder + journal - g.width;
            // What the screw can draw the halves together by is less than the idler's float.
            assert!(socket - enters < float - 1e-9 && socket > enters, "1/{n} {v}: socket {socket}, journal in {enters}, float {float}");
            let free = (g.shaft.size - journal_hole(&ctx)) / 2.0;
            if let Some((_, length)) = g.idler_screw {
                // The screw cuts its thread only in half A's floor and shoulder, within the thread a
                // stock M3 has; it passes the journal free, two lines of wall round it.
                let thread = g.floor + shoulder - g.screw_end;
                assert!(thread <= m3_thread(length) + 1e-9 && thread >= 6.0, "1/{n} {v}: M3 × {length} threads {thread} mm");
                assert!(free >= ctx.printer.min_wall() - 1e-9, "1/{n} {v}");
                assert!(g.screw_end <= g.floor - SCREW_IN_FLOOR + 1e-9 && g.screw_end >= 1.7 - 1e-9, "1/{n} {v}: ends {}", g.screw_end);
            } else {
                // None only where the journal is too thin round the screw: a 4 mm shaft or less.
                assert!(free < ctx.printer.min_wall() && g.shaft.size <= 4.0, "1/{n} {v}: shaft {}", g.shaft.size);
            }
        }
    }

    #[test]
    fn a_train_turns_each_gear_to_mesh_with_the_one_before() {
        // Each contact has a tooth of one gear on the gap of the other: the driver's phase at 0
        // and the next gear's at π add to half a tooth.
        let teeth = [20u32, 26, 26, 52];
        let turns = train_turns(&teeth);
        for k in 0..3 {
            let (z, zn) = (f64::from(teeth[k]), f64::from(teeth[k + 1]));
            let at = |angle: f64, turn: f64, n: f64| ((angle - turn) * n / (2.0 * PI)).rem_euclid(1.0);
            let sum = (at(0.0, turns[k], z) + at(PI, turns[k + 1], zn)).rem_euclid(1.0);
            assert!((sum - 0.5).abs() < 1e-9, "{k}: {sum}");
        }
    }

    #[test]
    fn the_defaults_make_a_three_gear_box_of_ten_point_four() {
        let g = plan_of(json!({})).unwrap();
        // 60 / 15 × 52 / 20 = 10.4, the 3-gear box keeping the top shaft's direction.
        assert!((g.ratio - 10.4).abs() < 1e-12 && (g.internal - 2.6).abs() < 1e-12);
        assert!(g.same_direction);
        assert_eq!(g.xs.len(), 3);
        // The shafts 23 and 39 mm apart: m (20 + 26) / 2 and m (26 + 52) / 2 at module 1.
        assert_eq!((g.xs[1], g.xs[2]), (23.0, 62.0));
        // A 4-gear box reverses it.
        assert!(!plan_of(json!({"idlers": 2})).unwrap().same_direction);
        // The motor sits m (60 + 15) / 2 = 37.5 from the top shaft, clear of the box.
        assert_eq!(g.motor_x, -37.5);
        assert!(g.motor_x.abs() - g.motor.diameter / 2.0 > -g.box_x.0);
    }

    #[test]
    fn the_slippers_force_and_torque_follow_its_spring() {
        let g = plan_of(json!({"slipper": "dual", "bought_spring": true, "spring_rate": 8, "preload": 3})).unwrap();
        let sl = g.slipper.unwrap();
        // 8 N/mm squeezed 3 mm: 24 N; two pads at their mean radius, μ 0.35.
        assert_eq!(sl.spring.force(), 24.0);
        let r = (sl.pad.0 + sl.pad.1) / 2.0;
        assert!((sl.torque - 2.0 * 0.35 * 24.0 * r / 1000.0).abs() < 1e-12);
        // A printed spring's rate is the diamond coil's: G a⁴ / (5.586 D³ n), in PETG's 480 MPa.
        let g = plan_of(json!({"slipper": "single"})).unwrap();
        let sp = g.slipper.unwrap().spring;
        assert!(sp.printed);
        assert!((sp.rate - round(drive::square_coil_rate(480.0, sp.side, sp.mean, sp.turns))).abs() < 1e-9);
    }

    #[test]
    fn every_motor_seats_in_its_recess_on_the_pinions_axis() {
        // Every motor of the table that bolts: its body in the recess with a clearance, the recess
        // inside the plate and clear of the box along the whole slot, the pinion on its shaft, the
        // boss short of the pinion and the spur, and each screw it keeps with a seat beside the
        // boss's slot.
        let pr = Ctx::defaults().printer;
        let mut built = 0;
        for m in MOTORS.iter().filter(|m| m.bolts()) {
            for v in [json!({"motor": m.key}), json!({"motor": m.key, "slipper": "dual"}), json!({"motor": m.key, "pinion_teeth": 20}), json!({"motor": m.key, "module": 0.8, "pinion_teeth": 12, "spur_teeth": 87}), json!({"motor": m.key, "tooth_size": "32p", "pinion_teeth": 12, "spur_teeth": 70})] {
                let g = match plan_of(v.clone()) {
                    Ok(g) => g,
                    Err(Failure::Input(..)) => continue,
                    Err(e) => panic!("{v}: {e:?}"),
                };
                built += 1;
                assert!(2.0 * g.recess_r >= body_across(m) + 1.0 - 1e-9, "{v}: a {} body in a {} recess", body_across(m), 2.0 * g.recess_r);
                let (x0, _, half_width) = g.plate;
                assert!(x0 <= g.motor_x - g.slot / 2.0 - g.recess_r - 1.0 && half_width >= g.face_y.abs() + g.recess_r + 1.0, "{v}: plate {:?}", g.plate);
                assert!(g.motor_x + g.slot_in + g.recess_r <= g.box_x.0 - 1.0 + 1e-9 && g.slot_in >= 0.0, "{v}: the recess reaches the box");
                // The pinion on the motor's shaft: the face's centre is the shaft's offset away.
                assert!((g.face_y + m.offset).abs() < 1e-12);
                // The boss's tip, past the plate, stays half a millimetre short of the band the
                // pinion and the spur turn in.
                let boss_tip = (-g.floor + g.plate_t - m.boss.1).min(-g.floor);
                assert!(boss_tip >= g.spur_z + 0.5 - 1e-9, "{v}: boss at {boss_tip}, the band from {}", g.spur_z);
                // A slipper's hub, nearer the plate, is clear of the boss beside it.
                if let Some(sl) = &g.slipper {
                    assert!(sl.disc + 0.5 <= g.motor_x.abs() - m.boss.0 / 2.0 || -g.floor - g.gap <= boss_tip - 0.5 + 1e-9, "{v}: the hub over the boss");
                }
                // The screws kept, each slot a seat's width from the boss's.
                assert!(!g.holes.is_empty());
                let clear = hardware::compensated(m.thread.clearance, pr.hole_comp);
                for h in &g.holes {
                    let apart = slots_apart(*h, [0.0, m.offset], slot_along(&g).1) - clear / 2.0 - (m.boss.0 + 1.0 + pr.hole_comp) / 2.0;
                    assert!(apart >= pr.min_wall() - 1e-9, "{v}: screw {h:?} {apart} from the boss's slot");
                }
                // The heads under the pinion are stood off, or clear of its teeth.
                let (head_d, head_h) = socket_head(m.thread);
                let reach = g.holes.iter().map(|h| h[0].hypot(h[1] + g.face_y)).fold(f64::MAX, f64::min) - head_d / 2.0;
                assert!(reach >= g.pinion.tip() + 0.5 - 1e-9 || g.spur_z <= -g.floor - head_h - 0.5 + 1e-9, "{v}: heads at {reach}");
            }
        }
        assert!(built >= 40, "{built}");
        // The defaults' 540: Ø35.8 in a Ø37 recess on a plate 41 wide; its 4.5 boss past a 2.4
        // plate, so the spur and pinion stand 2.6 off half A.
        let g = plan_of(json!({})).unwrap();
        assert_eq!((2.0 * g.recess_r, 2.0 * g.plate.2, g.plate_t, g.gap, g.spur_z), (37.0, 41.0, 2.4, 2.6, -7.8));
        assert_eq!((g.slot, g.slot_in), (5.0, 2.5));
        // Its M3 heads stand 12.5 from the shaft: a 17-tooth pinion's tips would sweep them.
        assert_eq!(pinions_covered(&g), "10 to 16 teeth (a larger pinion's teeth reach the motor's screws' heads)");
        // A 4274 by default: its slot stops 1.7 short on the box's side, and its M4 heads 12.7 from
        // the shaft: pinions of 14 and 15 teeth.
        let g = plan_of(json!({"motor": "4274"})).unwrap();
        assert!(g.slot_in == 0.8 && pinions_covered(&g).starts_with("14 to 15 teeth"), "{} {}", g.slot_in, pinions_covered(&g));
        // A 180's 15-tooth pinion reaches over its screws' heads, and its short shaft cannot reach
        // a pinion stood off them: refused, naming the pinion.
        assert!(matches!(plan_of(json!({"motor": "180"})), Err(Failure::Input("pinion_teeth", _))));
        // A 37D's shaft is 7 off its face's centre, the pinion's axis; four of its six screws keep
        // their seats. A cross face keeps the pair across the slot.
        let g = plan_of(json!({"motor": "37d"})).unwrap();
        assert_eq!((g.face_y, g.holes.len()), (-7.0, 4));
        for key in ["2845", "4274", "2212", "2830"] {
            let g = plan_of(json!({"motor": key})).unwrap();
            assert!(g.holes.len() == 2 && g.holes.iter().all(|h| h[0] == 0.0), "{key}: {:?}", g.holes);
        }
    }

    #[test]
    fn the_slippers_shaft_and_screw_reach_its_spring() {
        // The top shaft ends where the spring, squeezed as far as the reply says, ends: the screw
        // and washer in its end, tightened home, squeeze it that far. The pilot takes the screw.
        for v in [json!({"slipper": "single"}), json!({"slipper": "dual"}), json!({"slipper": "dual", "preload": 4}), json!({"slipper": "single", "bought_spring": true, "spring_rate": 8, "preload": 1})] {
            let g = plan_of(v.clone()).unwrap();
            let sl = g.slipper.as_ref().unwrap();
            let far = g.spur_z - g.spur.face;
            let plate_out = far - 0.5 - sl.pad_t - sl.plate_t;
            let spring_free_end = plate_out - sl.spring.free;
            assert!((g.shaft_end - (spring_free_end + sl.spring.preload)).abs() < 0.01, "{v}: shaft to {}, spring to {}", g.shaft_end, spring_free_end + sl.spring.preload);
            // Through the pressure plate with room to spare, so it slides on the flat.
            assert!(g.shaft_end < plate_out - 3.0, "{v}");
            let depth = end_pilot_depth(top_shaft_length(&g));
            let screw = screw_between(7.0, 1.0 + depth - 0.5);
            assert!(screw - 1.0 <= depth && screw - 1.0 >= 3.0, "{v}: M3 × {screw} into a {depth} pilot");
        }
    }

    #[test]
    fn a_frames_plates_reach_round_its_posts_and_the_halves_join() {
        // The grid moves an open frame's posts out: its plates follow them.
        for v in [json!({"housing": "frame"}), json!({"housing": "frame", "idlers": 2}), json!({"housing": "frame", "idlers": 3, "output_teeth": 60}), json!({"housing": "frame", "top_teeth": 24, "idlers": 0, "spur_teeth": 40, "pinion_teeth": 12})] {
            let g = match plan_of(v.clone()) {
                Ok(g) => g,
                Err(Failure::Input(..)) => continue,
                Err(e) => panic!("{v}: {e:?}"),
            };
            for p in &g.posts {
                assert!(p[0] - g.post_r >= g.box_x.0 + 0.5 - 1e-9 && p[0] + g.post_r <= g.box_x.1 - 0.5 + 1e-9 && p[1].abs() + g.post_r <= g.box_y - 0.5 + 1e-9, "{v}: post {p:?} off a plate {:?} {}", g.box_x, g.box_y);
            }
        }
        // Printed pins fill both halves' holes but for a gap; screws reach no further than half
        // A's pilot.
        for frame in [false, true] {
            let housing = if frame { "frame" } else { "halves" };
            let g = plan_of(json!({"housing": housing})).unwrap();
            assert_eq!(g.pin, Some(round(g.post_depth[0] + g.post_depth[1] - 0.4)));
            assert!(stems(&g).iter().any(|s| s.starts_with("Gearbox pin 2.5 x")));
            let g = plan_of(json!({"housing": housing, "screws": true})).unwrap();
            let tops = if frame { [g.floor + g.width, g.floor] } else { [g.floor + g.width / 2.0, g.floor + g.width / 2.0] };
            // The screw ends in half A's floor, short of its pilot's end, its head sunk no deeper
            // than half B's floor less a millimetre.
            assert!(g.pin.is_none() && g.screw_end >= 1.7 - 1e-9 && g.screw_end <= g.floor - SCREW_IN_FLOOR + 1e-9, "{housing}: M3 × {} ends {} up", g.screw, g.screw_end);
            assert!((g.screw + g.sink.0 + g.screw_end - tops[0] - tops[1]).abs() < 1e-6 && g.sink.1 <= g.floor - 1.0 + 1e-9, "{housing}: {:?}", g.sink);
        }
    }

    #[test]
    fn refusals_name_the_field() {
        let field = |v: Value| match plan_of(v) {
            Err(Failure::Input(f, _)) => f,
            other => panic!("{:?}", other.map(|_| ())),
        };
        assert_eq!(field(json!({"motor": "130"})), "motor");
        assert_eq!(field(json!({"spur_teeth": 30, "pinion_teeth": 8})), "spur_teeth");
        assert_eq!(field(json!({"slipper": "dual", "preload": 20})), "preload");
    }
}
