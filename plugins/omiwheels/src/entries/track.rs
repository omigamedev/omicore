//! The track: a loop of printed links round a drive sprocket on the car's wheel hex and an idler on
//! a slotted tensioner, with road wheels under the bottom run, every part a component of its own.
//! One link is built and placed round the loop as many times as the track has links; the
//! sprocket, the idler and the road wheels turn on joints, geared to turn at the track's speed.
//! Each part prints without supports: the links on their outer face with teardrop pin holes, the
//! sprocket, the wheels and the tensioner flat. The geometry is [`crate::track`]'s.

use super::{closed, hex_field, hub::pin_section_at, readme, round, short, tidy, warn, Ctx};
use crate::section::{hexagon, Hex};
use crate::track::{grown, plate, slot, wheel_profile, Hinge, Link, Loop, Run as Leg, Sprocket};
use crate::{Failure, Host};
use omicore::grain::{self, Grain};
use omicore::hardware::{self, Bearing, Clearance, Size, BEARINGS};
use omicore::kit::{hanging_hole, Layer, Void};
use omicore::model::{Place, Run};
use omicore::outline::{polar, Piece, P};
use omicore::schema::{choice, flag, int, num, opt, Entry, Opt, Params, When};
use omicore::sketch::{Plane, Sketch};
use serde_json::{json, Value};
use std::f64::consts::{FRAC_PI_2, PI};

/// The host calls an entry may make: SolidCraft gives a run 256.
pub const HOST_CALLS: usize = 256;

/// The host calls a track's plan lets its run make: two of the run's kept spare, so a count a
/// call or two off never ends a long track half built.
pub const TRACK_CALLS: usize = HOST_CALLS - 2;

/// A snap link's stud across, as a share of its barrel's diameter.
const STUD: f64 = 0.3;

/// A printed pin's flats, as a share of its radius from its axis: the round under it then leans
/// 44° from vertical where it meets the flat it prints on.
const PIN_FLAT: f64 = 0.7;

pub fn track() -> Entry {
    const LINKS: [Opt; 2] = [
        opt("pinned", "Pinned links").tip("Links hinged on pins through their knuckles: the strongest, and a worn pin is easy to change").image("pictures/link-pinned.png"),
        opt("snap", "Snap links").tip("Studs on each link's outer knuckles snap into the next link's centre knuckle: no pins to fit. Print them in nylon or TPU, which flex as they snap").image("pictures/link-snap.png"),
    ];
    const PINS: [Opt; 4] = [
        opt("filament", "1.75 mm filament").tip("A length of 1.75 mm filament through each hinge, its ends melted over: nothing to buy, for tracks up to about 32 mm wide").image("pictures/pin-filament.png"),
        opt("filament3", "2.85 mm filament").tip("Thicker filament, stiffer pins: for wider or heavier tracks").image("pictures/pin-filament3.png"),
        opt("printed", "Printed pins").tip("Pins printed lying on a flat, one for each link, made with the track: 3 mm at 1/10").image("pictures/pin-printed.png"),
        opt("steel", "Steel pins").tip("Bought steel rod or pins, 2 mm at 1/10: the strongest. The reply gives how many and how long").image("pictures/pin-steel.png"),
    ];
    const GROUSERS: [Opt; 2] = [
        opt("bar", "Bars").tip("A groove across the middle of each link, so a bar of rubbing face stands across the track over every pin").image("pictures/grousers-bar.png"),
        opt("flat", "Flat").tip("A flat outer face: for smooth floors, or to glue TPU pads to").image("pictures/grousers-flat.png"),
    ];
    const SPROCKETS: [Opt; 2] = [
        opt("hex", "Hex drive").tip("A pocket for the car's wheel hex on the inner side and a recess for the wheel nut on the outer face: it goes on the axle like a wheel").image("pictures/sprocket-hex.png"),
        opt("pin", "Pin drive").tip("A slot across the hub for a pin through the axle, as small cars and robots have").image("pictures/sprocket-pin.png"),
    ];
    const BEARINGS_OPTS: [Opt; 2] = [
        opt("printed", "Printed bushing").tip("The idler and the road wheels turn on their axles themselves, a sliding fit"),
        opt("ball", "Ball bearings").tip("Two bought bearings stacked in a seat in each wheel, from the inner side: 624 on a 4 mm axle at 1/10"),
    ];
    const PARTS: [Opt; 2] = [
        opt("set", "The track system").tip("Every part, placed as on the car: the links round the loop, the sprocket, the idler on its tensioner and the road wheels"),
        opt("link", "One link").tip("One link and its printed pin, as they print: print one first to check the fit"),
    ];
    const PLANES: [Opt; 3] = [
        opt("XZ", "XZ (axles along Y)").tip("The track runs along X with Z up, its axles along Y, as on a car whose axles run along Y"),
        opt("XY", "XY (laid flat)").tip("The track lies on XY, its axles along Z"),
        opt("YZ", "YZ (axles along X)").tip("The track runs along Y with Z up, its axles along X"),
    ];
    let pinned = || When::NoneOf("link", &["snap"]);
    let set = || When::NoneOf("parts", &["link"]);
    let hex = || When::NoneOf("sprocket", &["pin"]);
    let pin_drive = || When::Is("sprocket", "pin");
    let fields = vec![
        choice("link", "Links", "pinned", &LINKS).help("How each link hinges on the next: on a pin through their knuckles, or on studs that snap into the next link").link(readme::TRACK_LINKS).section("Track"),
        choice("pin", "Pins", "filament", &PINS)
            .help("What the hinges' pins are. Each pin is held tight in one link's centre knuckle and turns in the next link's outer knuckles; the holes take the printer's press and sliding fits")
            .link(readme::TRACK_LINKS)
            .when(pinned()),
        num("pitch", "Pitch (mm, 0 = from the scale)", 0.0, 0.0, 30.0).help("From one pin to the next, in mm: 11 at 1/10, as printed robot tracks have; 5 at least").link(readme::TRACKS),
        num("width", "Track width (mm, 0 = from the scale)", 0.0, 0.0, 150.0).help("The track's width across, in mm: 40 at 1/10, at least 10. 0 is wider than the scale's where a wide nozzle's sprocket teeth need the room"),
        num("barrel", "Barrel Ø (mm, 0 = from the pitch)", 0.0, 0.0, 24.0)
            .help("The round knuckle round each pin, which the sprocket's pockets seat on, in mm; the link is as thick. 0: 0.6 of the pitch, 6.6 on an 11 mm pitch; thicker for a thick pin, thinner where a wide nozzle's sprocket teeth need the room")
            .link(readme::TRACK_LINKS),
        choice("grousers", "Grousers", "bar", &GROUSERS).help("The pattern across the links' outer face, which grips the ground: a groove across each link, its sides leaning 30° from vertical, so the links print on that face").link(readme::GROUSERS),
        flag("horns", "Guide horns", true).help("Teeth on the inner face at both edges that keep the track on its wheels: the sprocket, idler and road wheels run between them").link(readme::GROUSERS),
        int("teeth", "Sprocket teeth", 12, 8, 30).help("How many pockets the drive sprocket has, an even number: the track wraps half of it, and the idler is its size. 12 at 1/10 is 42.5 mm across the pins").link(readme::SPROCKETS).section("Wheels"),
        choice("sprocket", "Sprocket drive", "hex", &SPROCKETS).help("How the car's axle turns the sprocket: a bought wheel hex in a pocket, as a wheel goes on, or a pin across the axle").link(readme::SPROCKETS),
        hex_field("The car's wheel hex the sprocket's pocket takes, across flats. Auto: the bought hex for the design's scale, 12 at 1/10").when(hex()),
        num("drive_axle", "Axle Ø (mm, 0 = from the scale)", 0.0, 0.0, 20.0).help("The axle the sprocket turns with, in mm. 0: 5 at 1/10, at least 2").when(pin_drive()),
        num("drive_pin", "Pin Ø (mm, 0 = from the scale)", 0.0, 0.0, 6.0).help("The pin across the axle, in mm. 0: 2 at 1/10, at least 1").when(pin_drive()),
        num("drive_pin_length", "Pin length (mm, 0 = from the scale)", 0.0, 0.0, 40.0).help("The axle pin's length, in mm. 0: 10 at 1/10, at least 4").when(pin_drive()),
        num("pocket", "Pocket clearance (mm)", 0.5, 0.15, 1.0)
            .help("How much larger in radius the sprocket's pockets are than the barrels, in mm, and the room at the teeth's sides: 0.5, because 0.15 packed with dirt in the research")
            .link(readme::SPROCKETS),
        int("wheels", "Road wheels (0 = as many as fit)", 0, 0, 10).help("How many road wheels carry the bottom run between the sprocket and the idler, evenly spaced. 0: as many as fit, 5 on a 1/10 track 200 mm long").link(readme::SPROCKETS),
        num("wheel", "Road wheel Ø (mm, 0 = from the scale)", 0.0, 0.0, 100.0).help("The road wheels' diameter, in mm: 30 at 1/10. They must fit inside the loop"),
        choice("bearing", "Wheels turn on", "printed", &BEARINGS_OPTS).help("What the idler and the road wheels turn on: their own bore on the axle, or bought ball bearings in seats").link(readme::SPROCKETS),
        num("axle", "Wheel axle Ø (mm, 0 = from the scale)", 0.0, 0.0, 12.0).help("The bolts or rods the idler and the road wheels turn on, in mm: 4 at 1/10, an M4 bolt"),
        num("centre", "Centre distance (mm, 0 = from the scale)", 0.0, 0.0, 1000.0)
            .help("From the sprocket's axle to the idler's, in mm: 200 at 1/10. It sets the link count: it is rounded to whole pitches, so the track is taut at the tensioner's middle")
            .link(readme::LOOP)
            .section("Loop"),
        flag("tensioner", "Tensioner", true).help("Puts the idler on a printed plate with two slots: screwed to the hull, it slides a pitch either way to tension the track or take a link out").link(readme::LOOP).when(set()),
        choice("parts", "Build", "set", &PARTS).help("The whole track system, assembled, or one link to print first").section("Placement"),
        choice("plane", "Plane", "XZ", &PLANES).help("The plane the track runs in; its axles are square to it. XZ stands it as on a car whose axles run along Y"),
        flag("joints", "Joints: the sprocket drives the wheels", true)
            .help("Revolute joints for the sprocket, the idler and the road wheels, geared to turn at the track's speed, and a slider for the tensioner. The links are placed only. Clear it to place every part only")
            .when(set()),
    ];
    super::entry("track", "Track system", "Track", fields)
}

/// What turns the sprocket, as drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Drive {
    /// The car's wheel hex: its pocket across flats and depth from the hub's top, the axle's hole,
    /// and the wheel nut's recess (diameter, depth) on the outer face.
    Hex { hex: Hex, pocket: f64, depth: f64, hole: f64, recess: (f64, f64) },
    /// A pin across the axle: the axle's hole, and the pin's slot (width, depth) across the top.
    Pin { axle: f64, pin: f64, length: f64, hole: f64, slot: f64, depth: f64 },
}

/// A wheel that turns on an axle: the idler or a road wheel.
#[derive(Clone, Debug, PartialEq)]
pub struct Wheel {
    pub radius: f64,
    pub width: f64,
    /// The bore's radius at the bed, as drawn.
    pub bore: f64,
    /// Two bearings stacked from the top: the bearing, its seat's radius as drawn and its depth.
    pub bearing: Option<(Bearing, f64, f64)>,
    /// Its rim's edges chamfered (in from the rim, along the axis): as the horns' flares are, so
    /// the wheel runs between the horns as close as it did, or the bed chamfer without flares.
    pub rim: (f64, f64),
}

/// The slotted plate the idler turns on: it stands up from the idler's axle beside the track, so
/// it slides along the track (its own X) clear of the road wheels' axles, and its slots run along
/// the track over that axle, one above the other.
#[derive(Clone, Debug, PartialEq)]
pub struct Tensioner {
    /// Along the track, below the idler's axle and above it (to its top), and thick.
    pub wide: f64,
    pub below: f64,
    pub top: f64,
    pub thickness: f64,
    /// The idler axle's hole, as drawn.
    pub hole: f64,
    /// The slots' centres over the axle, their travel (between their ends' centres) and radius.
    pub slots: [f64; 2],
    pub travel: f64,
    pub slot_r: f64,
}

impl Tensioner {
    /// How far along the track from the idler's axle the plate reaches as it slides.
    pub fn reach(&self) -> f64 {
        self.wide / 2.0 + self.travel / 2.0
    }
}

/// The pins a pinned track takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PinKind {
    Filament,
    Filament3,
    Printed,
    Steel,
}

/// Everything a track is built from, worked out and checked.
#[derive(Clone, Debug)]
pub struct TrackPlan {
    pub link: Link,
    pub pin: Option<(PinKind, f64)>,
    pub sprocket: Sprocket,
    /// The toothed disc's thickness, and the sprocket's with its hub boss (the boss's radius).
    pub tooth_width: f64,
    pub height: f64,
    pub boss: Option<f64>,
    pub drive: Drive,
    pub looped: Loop,
    pub asked_centre: f64,
    pub idler: Wheel,
    pub road: Wheel,
    /// The axles the idler and the road wheels turn on.
    pub axle: f64,
    /// The road wheels' centres along the track, and their height.
    pub wheels: Vec<f64>,
    pub wheel_z: f64,
    pub tensioner: Option<Tensioner>,
    /// Only one link (and its pin), as they print.
    pub one_link: bool,
    /// The plane turns the set from the track's own frame (it is not XZ).
    pub turned: bool,
    /// The wheels are joined to turn.
    pub joints: bool,
    /// Why links asked for with grousers have none.
    pub flat_note: Option<String>,
    /// The plain horns' bending ([`Link::horn_bending`]) and width before their roots were
    /// flared or thickened: what the flared horns take across the layers is measured against it.
    pub plain_horn: (f64, f64),
    /// The barrel left to the plan is thinner than three lines round its pin's hole, as thin as a
    /// typed pitch leaves room for.
    pub thin: bool,
    pub warnings: Vec<String>,
}

impl TrackPlan {
    /// The printed pin: its diameter and length.
    pub fn printed_pin(&self) -> Option<(f64, f64)> {
        match self.pin {
            Some((PinKind::Printed, d)) => Some((d, self.link.width - 1.0)),
            _ => None,
        }
    }

    /// The hanging hole's layers over the wheel nut's recess, when the sprocket has one.
    pub fn bridges(&self, layer: f64) -> Vec<Layer> {
        match self.drive {
            Drive::Hex { hole, recess: (d, depth), .. } => hanging_hole([0.0, 0.0], hole / 2.0, &Void::Circle { c: [0.0, 0.0], r: d / 2.0 }, depth, layer).into_iter().filter(|l| !l.outline.is_empty()).collect(),
            Drive::Pin { .. } => Vec::new(),
        }
    }

    /// How many host calls SolidCraft counts for the run: its commands ([`TrackPlan::commands`])
    /// and its progress reports, which count as host calls too (a request whether the run was
    /// cancelled does not).
    pub fn host_calls(&self, preview: bool, ce: f64, layer: f64) -> usize {
        self.commands(preview, ce, layer) + self.progress_reports()
    }

    /// The progress reports [`build`] makes: the run's last only, as a track's longest runs
    /// need every call they have.
    pub fn progress_reports(&self) -> usize {
        1
    }

    /// How many commands the run sends, as [`build`] sends them: so a track too long for one run
    /// is refused before anything is built. A preview leaves out the print faces, the bevels, the
    /// bridges and the joints.
    pub fn commands(&self, preview: bool, ce: f64, layer: f64) -> usize {
        let full = usize::from(!preview);
        let link = &self.link;
        // The settings, the preview, and the run's start: the names taken, the active component.
        let mut n = 2 + 2;
        // The link: its component, its side (with the horns' across it), the knuckles' room, their
        // bevels, the window, the horns' side cut away between them and a snap link's studs, then
        // its print face.
        n += 1 + 2 + 2 + if full == 1 && ce > 0.0 { 2 } else { 0 } + 2 + if link.horn.is_some() { 2 } else { 0 } + if matches!(link.hinge, Hinge::Snap { .. }) { 3 } else { 0 } + full;
        if self.printed_pin().is_some() {
            n += 1 + 2 + full;
        }
        // Ending the run: the component made active again and the sketches hidden.
        n += 2;
        if self.one_link {
            // The link stays where it was made unless the plane turns it; the pin lies beside it.
            return n + usize::from(self.printed_pin().is_some()) + usize::from(self.turned);
        }
        // The sprocket: teeth, boss, the drive's cuts (the recess, its bridges, the axle's hole and
        // the hex's pocket, or the pin's slot), its print face.
        n += 1 + 2 + if self.boss.is_some() { 2 } else { 0 } + full;
        n += match self.drive {
            Drive::Hex { .. } => 2 + 2 + 2 + full * 2 * self.bridges(layer).len(),
            Drive::Pin { .. } => 2,
        };
        // The idler, a road wheel and the tensioner.
        n += 1 + 2 + full;
        if !self.wheels.is_empty() {
            n += 1 + 2 + full;
        }
        if self.tensioner.is_some() {
            n += 1 + 2 + 2 + 2 + full;
        }
        // The links round the loop: the first along the bottom run moved once and copied along it,
        // the first along the top run copied and moved once and copied along it, each on a wheel
        // copied and moved. The printed pins the same.
        let (k, teeth) = (self.looped.k as usize, self.looped.teeth as usize);
        let placed = 1 + (k - 1) + 2 + (k - 1) + 2 * teeth;
        n += placed * if self.printed_pin().is_some() { 2 } else { 1 };
        // The road wheels: the first moved, the others copied along the run.
        n += self.wheels.len();
        // The sprocket, idler and tensioner moved to their places.
        n += 2 + usize::from(self.tensioner.is_some());
        // Joints: the sprocket, the idler (and the tensioner it is on) and each road wheel turn,
        // and every wheel is geared to the sprocket.
        if self.joints {
            n += full * (1 + 1 + usize::from(self.tensioner.is_some()) + self.wheels.len() + 1 + self.wheels.len());
        }
        n
    }
}

/// The bearing two of which fit stacked in a wheel `radius` across and `width` wide on an `axle`,
/// its rim's edges chamfered `chamfer` in from the rim: the largest whose seat leaves a wall of
/// 1.2 mm inside the chamfer and a floor of 1 mm.
fn bearing_for(axle: f64, radius: f64, width: f64, chamfer: f64, ctx: &Ctx) -> Option<(Bearing, f64, f64)> {
    let pr = &ctx.printer;
    BEARINGS
        .iter()
        .filter(|b| (b.bore - axle).abs() < 1e-9)
        .map(|b| (*b, (b.outer + pr.fit_press + pr.hole_comp) / 2.0, 2.0 * b.width_shielded))
        .filter(|&(_, seat, depth)| seat + 1.2 <= radius - chamfer && depth + 1.0 <= width)
        .max_by(|a, b| a.0.outer.total_cmp(&b.0.outer))
}

/// The barrel a track takes when its form leaves it at 0, to a tenth of a mm: 0.6 of the `pitch`,
/// or the `sized` one with three lines round the pin's loose hole if that is thicker; thinner
/// where the sprocket's teeth between the barrels and their `pocket`s would be under two lines
/// (`min_wall`) thick, and never under the `least` round the pin's hole. A pitch of at least the
/// sized barrel, its pockets and two lines leaves room for it.
pub fn default_barrel(pitch: f64, least: f64, sized: f64, pocket: f64, min_wall: f64) -> f64 {
    let wanted = ((0.6 * pitch).max(sized) * 10.0).ceil() / 10.0;
    let roomy = ((pitch - 2.0 * pocket - 2.0 * min_wall) * 10.0 + 1e-9).floor() / 10.0;
    wanted.min(roomy).max(least)
}

/// A link `width` across's outer knuckles, the window between its centre knuckle's sides, and how
/// wide that leaves the sprocket's teeth, `pocket` clear of the window each side: the outer
/// knuckles a quarter of the track each (a snap link's slender arms), `gap` clear of the centre
/// knuckle, whose sides are two lines (`min_wall`) thick or 0.3 of it.
pub fn knuckles(width: f64, snap: bool, min_wall: f64, gap: f64, pocket: f64) -> (f64, f64, f64) {
    let outer = if snap { (2.0 * min_wall + 0.4).max(0.08 * width) } else { width / 4.0 };
    let outer = (outer * 10.0).round() / 10.0;
    let centre = width / 2.0 - outer - gap;
    let side = (2.0 * min_wall).max(0.3 * centre);
    let window = 2.0 * (centre - side);
    (outer, window, window - 2.0 * pocket)
}

/// The track's plan from its form. A pitch typed with the barrel left to the plan takes the barrel
/// with three lines round its pin's hole; where that does not fit (its sprocket's hub has no room
/// between the thicker barrels' pockets), the thinner barrel a track had before, its knuckles
/// warned of ([`TrackPlan::thin`]), rather than refuse what built then.
pub fn plan(p: &Params, ctx: &Ctx) -> Result<TrackPlan, Failure> {
    match plan_with(p, ctx, true) {
        Err(e) if p.num("pitch") > 0.0 && p.num("barrel") <= 0.0 && p.choice("link") != "snap" => plan_with(p, ctx, false).map_err(|_| e),
        planned => planned,
    }
}

/// The track's plan, its default barrel with three lines round the pin's hole (`three_lines`) or
/// only the least two.
fn plan_with(p: &Params, ctx: &Ctx, three_lines: bool) -> Result<TrackPlan, Failure> {
    let pr = &ctx.printer;
    let scale = ctx.scale;
    let given = |key: &str, scaled: f64| if p.num(key) > 0.0 { p.num(key) } else { scaled };
    let snap = p.choice("link") == "snap";
    let pin = if snap {
        None
    } else {
        Some(match p.choice("pin") {
            "filament3" => (PinKind::Filament3, 2.85),
            "printed" => (PinKind::Printed, scale.size(3.0, 2.0, 0.5)),
            "steel" => (PinKind::Steel, scale.size(2.0, 1.0, 0.5)),
            _ => (PinKind::Filament, 1.75),
        })
    };
    let min_wall = pr.min_wall();
    let pocket = p.num("pocket");
    let (tight, loose) = pin.map_or((0.0, 0.0), |(_, d)| (d + pr.fit_press + pr.hole_comp, d + pr.fit_sliding + pr.hole_comp));
    // The barrel holds the loose hole with two walls round it; a snap link's barrel the hole its
    // stud (a share STUD of it) turns in, whose points lie √2 its radius from the pin.
    let turn_room = (pr.fit_sliding + pr.hole_comp) / 2.0;
    let least = if snap { (std::f64::consts::SQRT_2 * turn_room + min_wall) / (0.5 - STUD / std::f64::consts::SQRT_2) + 0.1 } else { loose + 2.0 * min_wall };
    let least = (least * 10.0).ceil() / 10.0;
    // The barrel a pinned link is drawn with when it is left to the plan: three lines round the
    // loose hole, which lies in the layers and is pulled open across them by the track
    // ([`omicore::grain::WALL_LINES`]). A barrel the form gives need only hold the least.
    let sized = if snap { least } else { ((loose + 2.0 * omicore::grain::WALL_LINES * pr.line) * 10.0 - 1e-9).ceil() / 10.0 };
    let sized = sized.max(least);
    let three = sized;
    let sized = if three_lines { sized } else { least };
    // 11 mm at 1/10; at the smallest scales, long enough that that barrel leaves the sprocket's
    // teeth two lines between the barrels.
    let shortest = ((sized + 2.0 * pocket + 2.0 * min_wall) * 2.0).ceil() / 2.0;
    let pitch = given("pitch", scale.size(11.0, 7.0, 0.5).max(shortest));
    if pitch < 5.0 {
        return Err(Failure::Input("pitch", format!("is {pitch} mm; a printed link needs a pitch of at least 5")));
    }
    let gap = pr.fit_loose;
    // 40 mm at 1/10; wider, a mm at a time, where a wide nozzle's lines leave the sprocket's
    // teeth less than two lines across in the links' window.
    let width = given("width", {
        let mut w = scale.size(40.0, 16.0, 1.0);
        while knuckles(w, snap, min_wall, gap, pocket).2 < 2.0 * min_wall - 1e-9 && w < 150.0 {
            w += 1.0;
        }
        w
    });
    if width < 10.0 {
        return Err(Failure::Input("width", format!("is {width} mm; a track needs at least 10")));
    }
    // 0.6 of the pitch, thinner where that leaves the sprocket's teeth less than two lines
    // between the barrels (a wide nozzle's lines on a short pitch), never under the least.
    let barrel = if p.num("barrel") > 0.0 { p.num("barrel") } else { default_barrel(pitch, least, sized, pocket, min_wall) };
    if barrel < least - 1e-9 {
        return Err(Failure::Input("barrel", format!("is {barrel} mm, too thin round its {:.2} mm hole: at least {least:.2}, two printed lines each side", if snap { 2.0 * min_wall } else { loose })));
    }
    let r = barrel / 2.0;
    let seat = r + pocket;
    // The teeth go between the barrels: each must be two lines thick at the pitch circle.
    if pitch - 2.0 * seat < 2.0 * min_wall - 1e-9 {
        let field = if p.num("barrel") > 0.0 { "barrel" } else { "pitch" };
        return Err(Failure::Input(field, format!("leaves the sprocket's teeth {:.2} mm thick between {barrel} mm barrels on a {pitch} mm pitch with {pocket} mm pockets: at least {:.2}; a longer pitch or a thinner barrel", pitch - 2.0 * seat, 2.0 * min_wall)));
    }
    let teeth = p.int("teeth");
    if teeth % 2 == 1 {
        return Err(Failure::Input("teeth", format!("is {teeth}; the track wraps half the sprocket and half the idler, so it needs an even number of teeth")));
    }
    let end = pr.fit_loose;
    let lean = ctx.lean();
    let step = 2.0 * PI / f64::from(teeth);
    let (outer, window, tooth_width) = knuckles(width, snap, min_wall, gap, pocket);
    if tooth_width < 2.0 * min_wall - 1e-9 {
        return Err(Failure::Input("width", format!("is {width} mm, which leaves the sprocket's teeth {tooth_width:.2} mm wide in the links' window: a wider track")));
    }
    // A snap link's studs: a share of the barrel across, standing a quarter of that into the next
    // link, their hole's points (√2 its radius out, up for printing and down for the stud's own)
    // inside the barrel with a wall to spare.
    let hinge = match pin {
        Some((_, d)) => Hinge::Pin { pin: d, tight, loose },
        None => {
            let stud = (STUD * barrel * 10.0).floor() / 10.0;
            let reach = (0.25 * stud).clamp(0.4, 1.0);
            let hole = stud / 2.0 + turn_room;
            if std::f64::consts::SQRT_2 * hole + min_wall > r + 1e-9 {
                return Err(Failure::Input("barrel", format!("is {barrel} mm, too thin for a snap link's stud and the room it turns in: a thicker barrel, or pinned links")));
            }
            Hinge::Snap { stud, reach, hole, attach: (0.15 * pitch).max(1.5), turn: (-(10f64.to_radians()), step + 5f64.to_radians()) }
        }
    };
    // The grouser groove: across the middle of the link, where all its bands lie on the bed, clear
    // of the knuckles' bevelled ends by 0.3 mm, so no edge of a band hangs over it; its sides
    // lean 30° from vertical (or the overhang limit), as deep as that room allows, at most 0.3 of
    // the barrel and leaving 1.5 mm of plate over it.
    let probe = Link { pitch, width, r, outer, gap, end, window, lean, grooves: Vec::new(), horn: None, flare: 0.0, hinge: hinge.clone() };
    let ce = ctx.bed_chamfer();
    let side_lean = lean.min(30f64.to_radians());
    let room = (pitch - 2.0 * (r + end + ce + 0.3)) / 2.0;
    let grooves = match p.choice("grousers") {
        "flat" => Vec::new(),
        _ => {
            let d = ((room / side_lean.tan()).min(0.3 * barrel).min(barrel - 1.5) * 10.0).floor() / 10.0;
            if d >= 0.4 {
                vec![(round(pitch / 2.0), d, round(d * side_lean.tan()))]
            } else {
                Vec::new()
            }
        }
    };
    let warnings = Vec::new();
    // A short pitch has no room for the groove between its barrels' bevelled knuckles: said in the
    // reply, not warned of, as the scale's own pitch gives it from 1/16 down.
    let flat_note = (p.choice("grousers") != "flat" && grooves.is_empty()).then(|| format!("a {pitch} mm pitch with {barrel} mm barrels leaves no room for a groove between them: the links' outer face is flat"));
    // Horns: their faces lean half a tooth's turn and 5° more, so two neighbours miss each other
    // round the sprocket; as tall as 0.45 of the pitch, less until their top is 1 mm long.
    let horn = if p.flag("horns") {
        let lean_h = step / 2.0 + 5f64.to_radians();
        let wide = (2.0 * min_wall).max(0.1 * width).min(outer);
        let wide = (wide * 10.0).round() / 10.0;
        let mut height = (0.45 * pitch * 10.0).round() / 10.0;
        loop {
            let l = Link { horn: Some((wide, height, lean_h)), ..probe.clone() };
            if l.horn_top() >= 1.0 || height < 1.0 {
                break;
            }
            height = ((height - 0.1) * 10.0).round() / 10.0;
        }
        if height < 1.0 {
            return Err(Failure::Input("horns", format!("leave no room on a {pitch} mm pitch with {teeth} teeth: a horn would be under 1 mm tall. Clear them, or a longer pitch")));
        }
        Some((wide, height, lean_h))
    } else {
        None
    };
    let link = Link { grooves, horn, ..probe };
    if link.print_point(ce).is_none() {
        return Err(Failure::Input("width", format!("leaves the link no flat pad on the bed to print on, {} mm clear of its edges", omicore::kit::PRINT_FACE_MARGIN + ce)));
    }
    // The sprocket: its pockets the barrels and their clearance, its tips inside the links'
    // outer face, each tip land at least two lines.
    let mut sprocket = Sprocket { teeth, pitch, seat, tip: 0.0 };
    sprocket.tip = sprocket.tip_for(2.0 * pr.min_feature(), sprocket.radius() + 0.75 * r);
    let radius = sprocket.radius();
    let root = sprocket.root();
    // What turns it, and the hub that holds that: inside the root circle and clear of the links'
    // inner faces as they wrap it.
    let (drive, hub, needed) = match p.choice("sprocket") {
        "pin" => {
            let axle = given("drive_axle", scale.size(5.0, 2.0, 0.5));
            let pin_d = given("drive_pin", scale.size(2.0, 1.0, 0.1));
            let length = given("drive_pin_length", scale.size(10.0, 4.0, 0.5));
            if pin_d >= axle {
                return Err(Failure::Input("drive_pin", format!("is {pin_d} mm; a pin through a {axle} mm axle must be thinner than it")));
            }
            if length < axle + 1.0 {
                return Err(Failure::Input("drive_pin_length", format!("is {length} mm; it must stand out of the {axle} mm axle each side: at least {}", axle + 1.0)));
            }
            let hole = axle + pr.fit_snug + pr.hole_comp;
            let depth = ctx.layers(pin_d + 0.2);
            (Drive::Pin { axle, pin: pin_d, length, hole, slot: pin_d + pr.fit_snug + pr.hole_comp, depth }, (length / 2.0 + 1.2).max(hole / 2.0 + 1.6), depth + 1.0)
        }
        _ => {
            let hex = match p.choice("hex") {
                "auto" => Hex::for_scale(scale),
                s => Hex::find(s.parse().unwrap_or(12.0)).unwrap_or(crate::section::HEXES[1]),
            };
            let pocket_af = hex.af + pr.fit_snug + pr.hole_comp;
            let recess = (hex.recess.0 + pr.hole_comp, ctx.layers(hex.recess.1));
            let hub = (pocket_af / 3f64.sqrt() + 1.5).max(recess.0 / 2.0 + 1.5);
            let needed = recess.1 + 4.0 * pr.layer + 1.0 + hex.pocket;
            (Drive::Hex { hex, pocket: pocket_af, depth: hex.pocket, hole: hex.axle_hole + pr.hole_comp, recess }, hub, needed)
        }
    };
    let field = if matches!(drive, Drive::Pin { .. }) { "drive_pin_length" } else { "hex" };
    let inner_face = radius * (step / 2.0).cos() - r;
    let room = (root - 1.0).min(inner_face - 0.5);
    if hub > room + 1e-9 {
        return Err(Failure::Input(field, format!("needs a hub {:.1} mm across, and a {teeth}-tooth sprocket on a {pitch} mm pitch has room for {:.1}: more teeth, or a longer pitch", 2.0 * hub, 2.0 * room)));
    }
    let height = needed.max(tooth_width);
    // The idler: the sprocket's size, its rim under the links' middles as they wrap it.
    let rim = radius * (step / 2.0).cos() - r;
    let between_for = |wide: f64| width - 2.0 * wide - 2.0 * pr.fit_loose;
    let between = between_for(link.horn.map_or(0.0, |h| h.0));
    // A bolt's size, the nearest to 4 mm at 1/10: and on bearings one they are made for.
    let ball = p.choice("bearing") == "ball";
    let sizes: &[f64] = if ball { &[3.0, 4.0, 5.0, 6.0, 8.0] } else { &[2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0] };
    let want = 4.0 * scale.factor();
    let axle = given("axle", sizes.iter().copied().min_by(|a, b| (a - want).abs().total_cmp(&(b - want).abs())).unwrap_or(4.0));
    // Road wheels: 30 mm at 1/10, smaller when the loop is less inside between its runs.
    let inside = radius - r - 1.0;
    let road_d = given("wheel", scale.size(30.0, 8.0, 1.0).min((2.0 * inside).floor()));
    let road_r = road_d / 2.0;
    if road_r > inside + 1e-9 {
        return Err(Failure::Input("wheel", format!("is {road_d} mm, and the loop is {:.1} inside between its runs: at most {:.1}", 2.0 * (radius - r), 2.0 * inside)));
    }
    let wheel = |radius: f64, between: f64, rim_chamfer: (f64, f64)| -> Result<Wheel, Failure> {
        if ball {
            let Some((b, seat, depth)) = bearing_for(axle, radius, between, rim_chamfer.0, ctx) else {
                let sizes: Vec<&str> = BEARINGS.iter().filter(|b| (b.bore - axle).abs() < 1e-9).map(|b| b.name).collect();
                return Err(Failure::Input("bearing", format!("finds no bearing for a {axle} mm axle that fits two stacked in a wheel {:.1} mm across and {between:.1} wide{}: a printed bushing", 2.0 * radius, if sizes.is_empty() { String::new() } else { format!(" ({} need more room)", sizes.join(", ")) })));
            };
            Ok(Wheel { radius, width: round(between), bore: (axle + pr.fit_loose + pr.hole_comp) / 2.0, bearing: Some((b, seat, depth)), rim: rim_chamfer })
        } else {
            Ok(Wheel { radius, width: round(between), bore: (axle + pr.fit_sliding + pr.hole_comp) / 2.0, bearing: None, rim: rim_chamfer })
        }
    };
    let idler = wheel(round(rim), between, (ce, ce))?;
    let road = wheel(road_r, between, (ce, ce))?;
    // How far in from its rim a wheel's chamfer may reach: to its print face's room round the bore,
    // and on bearings to their seat's wall.
    let hub_room = |w: &Wheel| w.radius - (w.bore + ce + omicore::kit::PRINT_FACE_MARGIN * 2.0).max(w.bearing.map_or(0.0, |(_, seat, _)| seat + 1.2));
    if hub_room(&idler) < ce - 1e-9 || hub_room(&road) < ce - 1e-9 {
        return Err(Failure::Input("axle", format!("is {axle} mm, too thick for the wheels' hubs")));
    }
    // A hub thicker than the teeth stands out on the car's side; past the horns' inner edge it
    // must clear their tips 0.5 mm, which come nearest the axle at the links' middles, the horns'
    // height in from their inner faces. Horns that would reach it are made shorter, to 1 mm.
    let boss = (height > tooth_width + 1e-9).then_some(round(hub));
    let reach = height - tooth_width / 2.0;
    let hits_boss = |wide: f64, tall: f64| boss.is_some_and(|b| reach > width / 2.0 - wide - gap && b > inner_face - tall - 0.5 + 1e-9);
    // The tallest horn that clears the hub, to a tenth of a mm: under 1 mm, none.
    let clear_of_boss = |wide: f64, tall: f64| -> Option<f64> {
        match boss {
            Some(b) if hits_boss(wide, tall) => Some(((inner_face - 0.5 - b) * 10.0 + 1e-9).floor() / 10.0).filter(|s| *s >= 1.0),
            _ => Some(tall),
        }
    };
    let mut link = link;
    if let Some((wide, tall, lean_h)) = link.horn {
        let Some(tall) = clear_of_boss(wide, tall) else {
            return Err(Failure::Input(field, format!("needs a hub {:.1} mm across and {height:.1} thick, which reaches the guide horns as they wrap the sprocket: more teeth, or no horns", 2.0 * boss.unwrap_or_default())));
        };
        link.horn = Some((wide, tall, lean_h));
    }
    // The horns stand across the layers, and every skid-steer turn pushes them sideways: each
    // one's root flares in at the slopes' lean, as little as lets it break no sooner across the
    // layers than the plain horn would along them ([`Link::flare_for`]): on the outer band 0.3 mm
    // clear of its edge, rising at most 0.7 of the horn so a guiding face stands over it, clear of
    // a sprocket's hub that stands past the horns, and no deeper into the wheels' rims than their
    // hubs or bearings leave room for. Where the band or the wheels leave too little room, the horn
    // is made thicker a tenth of a mm at a time, the wheels between them narrower, until a flare
    // that fits is enough; the plain horn's flare where none is. None in TPU, whose layers hold as
    // its lines do.
    let plain_horn = (link.horn_bending(0.0).unwrap_or_default(), link.horn.map_or(0.0, |h| h.0));
    let mut horned = (link.clone(), idler, road);
    if let (Some((wide0, tall0, lean_h)), Some((share, _))) = (link.horn, omicore::grain::across(&pr.material)) {
        let plain = plain_horn.0;
        let mut wide = wide0;
        let mut found = None;
        // A thicker horn's inner edge comes nearer a hub that stands past the horns: shorter there.
        while wide <= outer - 0.3 + 1e-9 {
            let Some(tall) = clear_of_boss(wide, tall0) else { break };
            let between = between_for(wide);
            let (Ok(idler), Ok(road)) = (wheel(round(rim), between, (ce, ce)), wheel(road_r, between, (ce, ce))) else { break };
            let mut most = (outer - wide - 0.3).min(0.7 * tall / lean.tan()).min(hub_room(&idler).min(hub_room(&road)) / lean.tan());
            // The flare leans down from the horn's side to the band: past the hub's side (the
            // horn's inner edge `a` clear of it) it must stand 0.5 mm off the hub (`c` from it).
            if let Some(b) = boss {
                let (a, c) = (width / 2.0 - wide - gap - reach, inner_face - 0.5 - b);
                most = most.min(if c < 0.0 { a } else { a.max(0.0) + c / lean.tan() });
            }
            let most = (((most + 1e-9) * 10.0).floor() / 10.0).max(0.0);
            let thick = Link { horn: Some((wide, tall, lean_h)), ..link.clone() };
            let (flare, times) = thick.flare_for(share, most, plain, pr.line);
            let flared = (Link { flare, ..thick }, idler, road);
            if times >= 1.0 {
                found = Some(flared);
                break;
            }
            found.get_or_insert(flared);
            wide = ((wide + 0.1) * 10.0).round() / 10.0;
        }
        if let Some(f) = found {
            horned = f;
        }
    }
    let (link, idler, road) = horned;
    // The wheels' rims chamfered as the horns' roots flare, so the wheels run as close to the horns
    // as they did: as far in along the axis as the flare is across, and in from the rim as far as
    // it rises, so the chamfer on the bed leans as the slopes do.
    let (idler, road) = if link.flare > 0.0 {
        let along = link.flare.max(ce);
        let rim_chamfer = (round(along * lean.tan()), round(along));
        (wheel(round(rim), idler.width, rim_chamfer)?, wheel(road_r, road.width, rim_chamfer)?)
    } else {
        (idler, road)
    };
    // The loop: whole pitches between the axles, the idler clear of the sprocket.
    let asked = given("centre", scale.size(200.0, 50.0, 1.0));
    let k_min = ((sprocket.tip + rim + 2.0) / pitch).ceil().max(1.0) as u32;
    let k = ((asked / pitch).round() as u32).max(1);
    // The scale's centre, where the sprocket and the idler need more (many teeth on a long pitch),
    // is as long as they need.
    let k = if p.num("centre") > 0.0 { k } else { k.max(k_min) };
    if k < k_min {
        return Err(Failure::Input("centre", format!("is {asked} mm; the sprocket and the idler need {:.0} mm between their axles", f64::from(k_min) * pitch)));
    }
    let looped = Loop { pitch, teeth, k };
    let c = looped.centre();
    // The tensioner: a plate standing up from the idler's axle, a pitch of travel either way of
    // the middle, M3 screws in two slots along the track over the axle; 3 mm round the axle's
    // hole, 4.5 between it and the first slot, 3 between the slots and 2.5 past their ends.
    let tensioner = p.flag("tensioner").then(|| {
        let hole = axle + pr.fit_snug + pr.hole_comp;
        let slot_r = hardware::compensated(Size::M3.clearance(Clearance::Medium), pr.hole_comp) / 2.0;
        let travel = pitch;
        let wide = (travel + 2.0 * slot_r + 5.0).max(hole + 6.0);
        let below = hole / 2.0 + 3.0;
        let s1 = hole / 2.0 + 4.5 + slot_r;
        let s2 = s1 + 2.0 * slot_r + 3.0;
        Tensioner { wide: round(wide), below: round(below), top: round(s2 + slot_r + 2.5), thickness: scale.size(4.0, 3.0, 0.5), hole, slots: [round(s1), round(s2)], travel, slot_r }
    });
    // Road wheels under the bottom run, clear of the sprocket's tips and the idler's rim, and
    // their axles, with a washer twice their size, clear of the tensioner as it slides.
    let wheel_z = -radius + r + road_r;
    let clear = |reach: f64| ((reach + road_r + 1.0).powi(2) - wheel_z * wheel_z).max(0.0).sqrt();
    let washer = axle + pr.fit_loose;
    let (first, mut last) = (clear(sprocket.tip), c - clear(rim));
    if let Some(tn) = &tensioner {
        if wheel_z + washer > -tn.below && wheel_z - washer < tn.top {
            last = last.min(c - tn.reach() - washer);
        }
    }
    let spacing = 2.0 * road_r + 1.0;
    let most = if last >= first { (((last - first) / spacing).floor() as u32 + 1).min(10) } else { 0 };
    let count = match p.int("wheels") {
        0 => most,
        n if n > most => {
            return Err(Failure::Input("wheels", format!("is {n}; {most} road wheels {road_d} mm across fit between the sprocket and the idler {c} mm apart{}", if tensioner.is_some() { ", clear of the tensioner" } else { "" })))
        }
        n => n,
    };
    let wheels: Vec<f64> = match count {
        0 => Vec::new(),
        1 => vec![round((first + last) / 2.0)],
        n => (0..n).map(|i| round(first + f64::from(i) * (last - first) / f64::from(n - 1))).collect(),
    };
    let plan = TrackPlan {
        link,
        pin,
        sprocket,
        tooth_width: round(tooth_width),
        height: round(height),
        boss,
        drive,
        looped,
        asked_centre: asked,
        idler,
        road,
        axle,
        wheels,
        wheel_z: round(wheel_z),
        tensioner,
        one_link: p.choice("parts") == "link",
        turned: !frame(p.choice("plane")).is_home(),
        joints: p.flag("joints"),
        flat_note,
        plain_horn,
        thin: !snap && p.num("barrel") <= 0.0 && barrel < three - 1e-9,
        warnings,
    };
    if !plan.one_link && sprocket_point(&plan).is_none() {
        return Err(Failure::Input(field, format!("leaves the sprocket's outer face no room to print on between the drive's mouth and the teeth, {} mm clear of both", omicore::kit::PRINT_FACE_MARGIN)));
    }
    if !plan.one_link {
        let need = plan.host_calls(false, ce, pr.layer);
        if need > TRACK_CALLS {
            let per = if plan.printed_pin().is_some() { 2 } else { 1 };
            let fewer = (need - TRACK_CALLS).div_ceil(2 * per);
            return Err(Failure::Input(
                "centre",
                format!("gives {} links, which take {need} host calls to build, and a run has {HOST_CALLS}, {TRACK_CALLS} of them for a track: a centre distance {} pitches ({:.0} mm) shorter, a longer pitch{}", plan.looped.links(), fewer, f64::from(fewer as u32) * pitch, if per == 2 { ", or pins that are not printed parts" } else { "" }),
            ));
        }
    }
    Ok(plan)
}

/// Where the set's frame goes in the design: the track runs in the plane the form names.
fn frame(plane: &str) -> Place {
    match plane {
        "XY" => Place::about_x(-FRAC_PI_2),
        "YZ" => Place::about_z(FRAC_PI_2),
        _ => Place::HOME,
    }
}

/// A link (or a pin, from its axis `rise` over its bed) laid in the set from the pin at `at`
/// heading `heading` in the XZ plane: turned about Y, its pin on the pin's place.
fn laid(at: P, heading: f64, rise: f64, pin: bool) -> Place {
    let turn = Place::about_y(-heading);
    let turn = if pin { Place::about_z(FRAC_PI_2).then(&turn) } else { turn };
    let (s, c) = heading.sin_cos();
    turn.then(&Place::shift([round(at[0] + rise * s), 0.0, round(at[1] - rise * c)]))
}

/// A wheel's placement: its own Z (its axis) along the set's +Y, its bed face at `y`, its axis at
/// (x, z).
fn wheel_at(x: f64, y: f64, z: f64) -> Place {
    Place::about_x(-FRAC_PI_2).then(&Place::shift([round(x), round(y), round(z)]))
}

/// The link's loads against its layers ([`omicore::grain`]): it prints on its outer face, so the
/// pull from pin to pin lies in the layers; the knuckles' holes lie in them too, pushed open
/// across them, and the guide horns stand across them, bent by the wheels' push from the side.
fn link_grain(plan: &TrackPlan, ctx: &Ctx) -> Grain {
    let link = &plan.link;
    let mut g = ctx.grain("on its outer face").load(grain::pull("the link, pulled from pin to pin by the track's tension", grain::X));
    match link.hinge {
        Hinge::Pin { tight, loose, .. } => {
            // A barrel as thin as a typed pitch leaves room for says so.
            let thin = if plan.thin { ", its barrel as thin as the typed pitch leaves room for" } else { "" };
            g = g.load(ctx.walled(grain::hoop(format!("the centre knuckle round its pin's press fit{thin}"), grain::Y), link.r - tight / 2.0));
            g = g.load(ctx.walled(grain::hoop(format!("the outer knuckles round the turning pin, pulled by the track{thin}"), grain::Y), link.r - loose / 2.0));
        }
        Hinge::Snap { hole, .. } => {
            g = g.load(grain::snap("the outer knuckles, spread to let the next link in", grain::X));
            g = g.load(grain::shear("the studs, sheared by the track's pull", grain::Y));
            g = g.load(ctx.walled(grain::hoop("the centre knuckle round the studs, pulled by the track", grain::Y), link.r - hole));
        }
    }
    if let Some((wide, height, _)) = link.horn {
        // A snap link's horns stand on its arms, which spread to let the next link in: no room for
        // a flare that would bridge the gap beside them.
        let what = if matches!(link.hinge, Hinge::Snap { .. }) { "the guide horns on the snap arms, pushed from the side by the wheels in a turn" } else { "the guide horns, pushed from the side by the wheels in a turn" };
        let horn = grain::bend(what, grain::Z);
        let times = grain::across(&ctx.printer.material).map(|(share, _)| match link.horn_bending(link.flare) {
            Some(flared) if flared > 0.0 => share * plan.plain_horn.0 / flared,
            _ => 0.0,
        });
        g = g.load(match times {
            Some(t) if t >= 1.0 => {
                let thick = (wide > plan.plain_horn.1 + 1e-9).then(|| format!("{} mm thick", short(wide)));
                let flared = (link.flare > 0.0).then(|| format!("each one's root flares {} mm in across the track and {} up it", short(link.flare), short(round(link.flare_rise()))));
                let how = [thick, flared].into_iter().flatten().collect::<Vec<_>>().join(", and ");
                horn.sized(format!("{how}, so across the layers it takes {:.1} times the push a plain horn {} mm wide and {} tall takes along them", (t * 10.0).floor() / 10.0, short(plan.plain_horn.1), short(height)))
            }
            _ => horn,
        });
    }
    g
}

/// The sprocket's loads against its layers: it prints on its outer face, its teeth lying in the
/// layers; where its hub stands over the teeth, the drive's torque crosses the layers from the
/// pocket or the slot at the top down to the teeth.
fn sprocket_grain(plan: &TrackPlan, ctx: &Ctx) -> Grain {
    let mut g = ctx.grain("on its outer face, the axis vertical").load(grain::bend("the teeth, pushed by the links' barrels", grain::X));
    let (inner, axle, top, drive) = match plan.drive {
        Drive::Hex { hex, depth, hole, .. } => (hole / 2.0, hex.axle, depth, grain::hoop("the hex's pocket, wedged open by the hex", grain::Z)),
        Drive::Pin { axle, hole, depth, .. } => (hole / 2.0, axle, depth, grain::press("the pin slot's walls, pressed by the axle's pin", grain::X)),
    };
    if let Some(b) = plan.boss {
        if plan.height - top > plan.tooth_width + 1e-9 {
            g = g.load(ctx.hub_twist(grain::twist("the hub, carrying the drive torque from its top down to the teeth", grain::Z), inner, b, axle));
        }
    }
    g.load(drive)
}

/// A wheel's loads against its layers: it prints on its face, its bore and seats standing in
/// whole lines and its rim lying in them.
fn wheel_grain(w: &Wheel, ctx: &Ctx) -> Grain {
    let bore = if w.bearing.is_some() { "the bearings' seats, loaded through the bearings by the track" } else { "the bore, turning on its axle under the track's load" };
    ctx.grain("on its face, the axis vertical")
        .load(grain::hoop(bore, grain::Z))
        .load(grain::press("the rim, pressed by the links' inner faces", grain::X))
        .load(grain::press("the rim's sides, pushed by the guide horns in a turn", grain::Z))
}

pub fn build(host: &mut dyn Host, p: &Params, ctx: &Ctx) -> Result<Value, Failure> {
    let plan = plan(p, ctx)?;
    let pr = &ctx.printer;
    let ce = ctx.bed_chamfer();
    let link = &plan.link;
    let (pitch, width, r) = (link.pitch, link.width, link.r);
    let sprocket = plan.sprocket;
    let teeth = sprocket.teeth;
    let set_frame = frame(p.choice("plane"));
    let link_stem = format!("Track link {} x {}", short(pitch), short(width));
    let pin_stem = plan.printed_pin().map(|(d, l)| format!("Track pin {} x {}", short(d), short(l)));
    let sprocket_stem = format!("Track sprocket {teeth}T {}", short(pitch));
    let idler_stem = format!("Track idler {}", short(2.0 * plan.idler.radius));
    let road_stem = format!("Road wheel {}", short(2.0 * plan.road.radius));
    let tensioner_stem = format!("Track tensioner {}", short(pitch));
    let mut stems = vec![link_stem.clone()];
    stems.extend(pin_stem.clone());
    if !plan.one_link {
        stems.extend([sprocket_stem.clone(), idler_stem.clone()]);
        if !plan.wheels.is_empty() {
            stems.push(road_stem.clone());
        }
        if plan.tensioner.is_some() {
            stems.push(tensioner_stem.clone());
        }
    }
    let mut run = Run::start(host, &stems, "XY")?.previewing(ctx.preview);
    // Progress reports count as host calls: the run's last is its only one.
    // The link: its side across the whole width, the room for its neighbours' knuckles, their
    // bevels on the bed, the window, the horns and a snap link's studs.
    let (link_part, link_name) = run.part(&link_stem)?;
    let s = run.sketch(&Sketch::of(format!("{link_name} side"), Plane::Front(-width / 2.0), &link.profile(pr.layer)))?;
    let link_body = run.feature("solid.extrude", json!({"sketch": s, "distance": round(width), "operation": "new", "name": link_name, "body_name": link_name}))?;
    let cut = |run: &mut Run, label: &str, plane: Plane, pieces: &[Piece], distance: f64, extra: Value| -> Result<(), Failure> {
        let feature = format!("{link_name} {label}");
        let sketch = run.sketch(&Sketch::of(format!("{feature} profile"), plane, pieces))?;
        let mut args = json!({"sketch": sketch, "distance": round(distance), "operation": "cut", "targets": [link_body], "name": feature});
        if let (Some(a), Value::Object(e)) = (args.as_object_mut(), extra) {
            a.extend(e);
        }
        run.feature("solid.extrude", args)?;
        Ok(())
    };
    let cuts: Vec<Piece> = link.cuts().iter().map(|c| closed(c)).collect();
    cut(&mut run, "knuckles", Plane::Across(0.0), &cuts, 2.0 * r + 1.0, json!({}))?;
    if !ctx.preview && ce > 0.0 {
        let bevels: Vec<Piece> = link.bevels(ce).iter().map(|c| closed(c)).collect();
        cut(&mut run, "bevels", Plane::Across(0.0), &bevels, ce, json!({"taper": "-45 deg"}))?;
    }
    cut(&mut run, "window", Plane::Front(-link.window / 2.0), &link.window_cut(), link.window, json!({}))?;
    // The horns: the side stands up as them across the whole width, and is cut back between them
    // to the inner face, leaving each horn its flared root.
    if let Some((x, long, pts)) = link.horn_cut() {
        cut(&mut run, "horns", Plane::Facing(0.0, x), &[closed(&pts)], long, json!({}))?;
    }
    if let (Some(stud), Hinge::Snap { reach, .. }) = (link.stud(), &link.hinge) {
        let stand = link.gap + reach;
        let inner = width / 2.0 - link.outer;
        let feature = format!("{link_name} stud");
        let s = run.sketch(&Sketch::of(format!("{feature} profile"), Plane::Front(inner - stand), &stud))?;
        run.feature("solid.extrude", json!({"sketch": s, "distance": round(stand + 0.2), "operation": "join", "targets": [link_body], "name": feature}))?;
        let dir = run.world_direction([0.0, 1.0, 0.0]);
        run.feature("solid.pattern.rectangular", json!({"features": [feature], "dir1": dir, "count1": 2, "spacing1": round(2.0 * inner - stand + 0.2), "name": format!("{link_name} studs")}))?;
    }
    // On its outer face, in the middle of its largest pad: the plan made sure there is one.
    if let Some((at, _)) = link.print_point(ce) {
        run.print_face([round(at[0]), round(at[1]), 0.0])?;
    }
    run.layers(link_grain(&plan, ctx));
    let mut bodies = vec![run.body()];
    // The printed pin, lying on its flat.
    let mut pin_part = None;
    if let (Some((d, l)), Some(stem)) = (plan.printed_pin(), &pin_stem) {
        let (part, name) = run.part(stem)?;
        let s = run.sketch(&Sketch::of(format!("{name} section"), Plane::Facing(0.0, -l / 2.0), &pin_section_at(d, PIN_FLAT)))?;
        run.feature("solid.extrude", json!({"sketch": s, "distance": round(l), "operation": "new", "name": name, "body_name": name}))?;
        run.print_face([0.0, 0.0, 0.0])?;
        run.layers(ctx.grain("lying on its flat").load(grain::shear("the pin, sheared between the knuckles by the track's pull", grain::X)));
        bodies.push(run.body());
        pin_part = Some(part);
    }
    let mut out = json!({
        "links": plan.looped.links(),
        "link": describe_link(&plan, ctx),
        "settings": ctx.describe(),
    });
    let mut hardware: Vec<String> = Vec::new();
    if let Some((kind, d)) = plan.pin {
        let n = plan.looped.links();
        let l = round(width - 1.0);
        match kind {
            PinKind::Filament | PinKind::Filament3 => hardware.push(format!("{n} pins of {d} mm filament, {l} mm long (about {:.1} m), their ends melted over", f64::from(n) * l / 1000.0)),
            PinKind::Steel => hardware.push(format!("{n} × steel pin or rod Ø{d} × {l}")),
            PinKind::Printed => {}
        }
    }
    if plan.one_link {
        // One link as it prints, its pin lying beside it.
        if let (Some(pin), Some((d, _))) = (pin_part, plan.printed_pin()) {
            run.place(pin, Place::about_z(FRAC_PI_2).then(&Place::shift([round(-r - 3.0 - 0.8 * d), 0.0, 0.0])).then(&set_frame));
        }
        run.place(link_part, set_frame);
        out["print"] = print_notes(&plan);
        out["body"] = json!(bodies[0]);
        out["bodies"] = json!(bodies);
        if !hardware.is_empty() {
            out["hardware"] = json!(hardware);
        }
        run.finish(&mut out)?;
        warn(&mut out, &plan.warnings);
        return Ok(out);
    }
    // The sprocket: its teeth, its hub, and what drives it.
    let (sprocket_part, sprocket_name) = run.part(&sprocket_stem)?;
    let (t, height) = (plan.tooth_width, plan.height);
    let through = match plan.drive {
        Drive::Pin { hole, .. } => vec![Piece::Circle { c: [0.0, 0.0], r: round(hole / 2.0) }],
        Drive::Hex { .. } => Vec::new(),
    };
    // The teeth, straight up from the bed: SolidCraft 0.51.2 fails a 45° foot tapered round their
    // arcs (SMLib's "invalid argument"), so their bed edges are left square, as OmiGears' gears'
    // are; the pockets' clearance takes the first layers' spread.
    let mut teeth_pieces = sprocket.outline();
    teeth_pieces.extend(through.iter().cloned());
    let s = run.sketch(&Sketch::of(format!("{sprocket_name} teeth"), Plane::Across(0.0), &teeth_pieces))?;
    let sprocket_body = run.feature("solid.extrude", json!({"sketch": s, "distance": round(t), "operation": "new", "name": sprocket_name, "body_name": sprocket_name}))?;
    let scut = |run: &mut Run, label: &str, plane: Plane, pieces: &[Piece], distance: f64| -> Result<(), Failure> {
        let feature = format!("{sprocket_name} {label}");
        let sketch = run.sketch(&Sketch::of(format!("{feature} profile"), plane, pieces))?;
        run.feature("solid.extrude", json!({"sketch": sketch, "distance": round(distance), "operation": "cut", "targets": [sprocket_body], "name": feature}))?;
        Ok(())
    };
    if let Some(b) = plan.boss {
        let mut pieces = vec![Piece::Circle { c: [0.0, 0.0], r: b }];
        pieces.extend(through.iter().cloned());
        let s = run.sketch(&Sketch::of(format!("{sprocket_name} hub profile"), Plane::Across(t), &pieces))?;
        run.feature("solid.extrude", json!({"sketch": s, "distance": round(height - t), "operation": "join", "targets": [sprocket_body], "name": format!("{sprocket_name} hub")}))?;
    }
    match plan.drive {
        Drive::Hex { pocket, depth, hole, recess: (rd, rdepth), .. } => {
            let bridges = plan.bridges(pr.layer);
            let hole_top = bridges.last().map_or(rdepth, |l| l.z.1);
            scut(&mut run, "nut recess", Plane::Across(0.0), &[Piece::Circle { c: [0.0, 0.0], r: round(rd / 2.0) }], rdepth)?;
            scut(&mut run, "axle hole", Plane::Across(hole_top), &[Piece::Circle { c: [0.0, 0.0], r: round(hole / 2.0) }], height - hole_top + 0.5)?;
            if !ctx.preview {
                for (k, layer) in bridges.iter().enumerate() {
                    scut(&mut run, &format!("nut bridge {}", k + 1), Plane::Across(layer.z.0), &layer.outline, layer.z.1 - layer.z.0)?;
                }
            }
            scut(&mut run, "hex pocket", Plane::Across(height - depth), &[closed(&tidy(&hexagon(pocket, [0.0, 0.0])))], depth + 0.5)?;
        }
        Drive::Pin { slot, depth, .. } => {
            let long = plan.boss.unwrap_or(sprocket.root()) + 1.0;
            let rect = [[-slot / 2.0, -long], [slot / 2.0, -long], [slot / 2.0, long], [-slot / 2.0, long]];
            scut(&mut run, "pin slot", Plane::Across(height - depth), &[closed(&tidy(&rect))], depth + 0.5)?;
        }
    }
    // On its outer face, along a tooth's middle between the drive's mouth and its tip: the plan
    // made sure there is room.
    if let Some((at, _)) = sprocket_point(&plan) {
        run.print_face([round(at[0]), round(at[1]), 0.0])?;
    }
    run.layers(sprocket_grain(&plan, ctx));
    bodies.push(run.body());
    // The idler and a road wheel: revolved, their bores or bearing seats through them.
    let wheel_part = |run: &mut Run, stem: &str, w: &Wheel| -> Result<(usize, String), Failure> {
        let (part, name) = run.part(stem)?;
        let seat = w.bearing.map(|(_, sr, depth)| (sr, depth));
        let s = run.sketch(&Sketch::of(format!("{name} section"), Plane::Axial, &[closed(&wheel_profile(w.radius, w.width, w.bore, seat, ce, w.rim))]))?;
        run.feature("solid.revolve", json!({"sketch": s, "axis": "y", "operation": "new", "name": name, "body_name": name}))?;
        let face = [Piece::Circle { c: [0.0, 0.0], r: w.radius - w.rim.0 }, Piece::Circle { c: [0.0, 0.0], r: w.bore + ce }];
        if let Some((at, _)) = omicore::kit::print_point(&face, [w.bore + ce, 0.0], [w.radius - w.rim.0, 0.0]) {
            run.print_face([round(at[0]), round(at[1]), 0.0])?;
        }
        run.layers(wheel_grain(w, ctx));
        Ok((part, name))
    };
    let (idler_part, idler_name) = wheel_part(&mut run, &idler_stem, &plan.idler)?;
    bodies.push(run.body());
    let road_part = if plan.wheels.is_empty() {
        None
    } else {
        let (part, name) = wheel_part(&mut run, &road_stem, &plan.road)?;
        bodies.push(run.body());
        Some((part, name))
    };
    // The tensioner: a plate on its chamfered foot, the idler's axle hole and two slots through it.
    let tensioner_part = match &plan.tensioner {
        Some(tn) => {
            let (part, name) = run.part(&tensioner_stem)?;
            let outline = plate(tn.wide, tn.below, tn.top);
            let s = run.sketch(&Sketch::of(format!("{name} foot profile"), Plane::Across(0.0), &[closed(&tidy(&grown(&outline, -ce)))]))?;
            let body = run.feature("solid.extrude", json!({"sketch": s, "distance": round(ce), "taper": "45 deg", "operation": "new", "name": format!("{name} foot"), "body_name": name}))?;
            let s = run.sketch(&Sketch::of(format!("{name} profile"), Plane::Across(ce), &[closed(&outline)]))?;
            run.feature("solid.extrude", json!({"sketch": s, "distance": round(tn.thickness - ce), "operation": "join", "targets": [body], "name": name}))?;
            let holes = tensioner_holes(tn);
            let s = run.sketch(&Sketch::of(format!("{name} holes profile"), Plane::Across(0.0), &holes))?;
            run.feature("solid.extrude", json!({"sketch": s, "distance": round(tn.thickness + 0.5), "operation": "cut", "targets": [body], "name": format!("{name} holes")}))?;
            let mut face = vec![closed(&tidy(&grown(&outline, -ce)))];
            face.extend(holes);
            // Across the plate between the axle's hole and the first slot.
            let y = (tn.hole / 2.0 + tn.slots[0] - tn.slot_r) / 2.0;
            if let Some((at, _)) = omicore::kit::print_point(&face, [-tn.wide / 2.0 + ce, y], [tn.wide / 2.0 - ce, y]) {
                run.print_face([round(at[0]), round(at[1]), 0.0])?;
            }
            run.layers(
                ctx.grain("flat on its foot")
                    .load(grain::pull("the plate, pulled by the track's tension from the idler's axle to its slots", grain::X))
                    .load(grain::hoop("the idler axle's hole", grain::Z))
                    .load(grain::press("the slots, squeezed under their screws", grain::Z)),
            );
            bodies.push(run.body());
            Some(part)
        }
        None => None,
    };
    // Placed: the links round the loop, a run's links copies of its first, each wheel's links
    // copies placed one by one; the printed pins with them.
    let looped = plan.looped;
    let (k, half) = (looped.k, teeth / 2);
    let place_set = |run: &mut Run, part: usize, rise: f64, is_pin: bool| -> Result<(), Failure> {
        let (first, heading, _) = looped.link(0);
        run.place(part, laid(first, heading, rise, is_pin).then(&set_frame));
        for i in 1..k {
            run.again_by(part, set_frame.direction([f64::from(i) * pitch, 0.0, 0.0]))?;
        }
        let (top, heading, _) = looped.link(k + half);
        let top_part = run.again(part, laid(top, heading, rise, is_pin).then(&set_frame))?;
        for i in 1..k {
            run.again_by(top_part, set_frame.direction([-f64::from(i) * pitch, 0.0, 0.0]))?;
        }
        for i in 0..looped.links() {
            let (at, heading, leg) = looped.link(i);
            if matches!(leg, Leg::Idler | Leg::Sprocket) {
                run.again(part, laid(at, heading, rise, is_pin).then(&set_frame))?;
            }
        }
        Ok(())
    };
    place_set(&mut run, link_part, r, false)?;
    if let (Some(pin), Some((d, _))) = (pin_part, plan.printed_pin()) {
        place_set(&mut run, pin, PIN_FLAT * d / 2.0, true)?;
    }
    // The sprocket on its hex, the idler on its tensioner, the road wheels under the bottom run.
    let radius = sprocket.radius();
    run.place(sprocket_part, Place::about_z(FRAC_PI_2).then(&wheel_at(0.0, -t / 2.0, 0.0)).then(&set_frame));
    let c = looped.centre();
    run.place(idler_part, wheel_at(c, -plan.idler.width / 2.0, 0.0).then(&set_frame));
    let mut road_parts = Vec::new();
    if let Some((road, _)) = &road_part {
        run.place(*road, wheel_at(plan.wheels[0], -plan.road.width / 2.0, plan.wheel_z).then(&set_frame));
        road_parts.push(*road);
        for &x in &plan.wheels[1..] {
            road_parts.push(run.again_by(*road, set_frame.direction([x - plan.wheels[0], 0.0, 0.0]))?);
        }
    }
    if let Some(tp) = tensioner_part {
        // Beside the track on the car's side, its face to it: its own X back along the track, the
        // way it slides, and its own Y up, so it stands over the idler's axle clear of the road
        // wheels' axles, which the plan kept a reach and a washer back from it.
        let place = Place { x: [-1.0, 0.0, 0.0], y: [0.0, 0.0, 1.0], z: [0.0, 1.0, 0.0], at: [c, round(width / 2.0 + pr.fit_loose + 0.5), 0.0] };
        run.place(tp, place.then(&set_frame));
    }
    if p.flag("joints") && !ctx.preview {
        run.turns(sprocket_part);
        match (tensioner_part, &plan.tensioner) {
            (Some(tp), Some(tn)) => {
                run.slides_on(tp, None, Some((-tn.travel / 2.0, tn.travel / 2.0)));
                run.turns_on(idler_part, tp);
            }
            _ => run.turns(idler_part),
        }
        for &w in &road_parts {
            run.turns(w);
        }
        run.geared(sprocket_part, idler_part, round(radius), round(radius), true, false);
        for &w in &road_parts {
            run.geared(sprocket_part, w, round(radius), round(plan.road.radius), true, false);
        }
    }
    // The reply.
    out["centre_distance_mm"] = json!({"asked": plan.asked_centre, "built": round(c)});
    out["track_length_mm"] = json!(round(looped.length()));
    out["sprocket"] = json!({
        "part": sprocket_name,
        "teeth": teeth,
        "pitch_diameter_mm": round(2.0 * radius),
        "root_diameter_mm": round(2.0 * sprocket.root()),
        "tip_diameter_mm": round(2.0 * sprocket.tip),
        "pocket_clearance_mm": round(sprocket.seat - r),
        "tooth_thickness_mm": round(sprocket.thickness()),
        "width_mm": t,
        "hub_mm": plan.boss.map(|b| json!({"diameter": round(2.0 * b), "height": height})),
        "drive": match plan.drive {
            Drive::Hex { hex, pocket, depth, hole, recess } => json!({"type": "hex", "hex_mm": hex.af, "pocket_across_flats_mm": round(pocket), "pocket_depth_mm": depth, "axle_hole_mm": round(hole), "wheel_nut": hex.nut, "nut_recess_mm": {"diameter": round(recess.0), "depth": recess.1}}),
            Drive::Pin { axle, pin, length, hole, slot, depth } => json!({"type": "pin", "axle_mm": axle, "axle_hole_mm": round(hole), "pin_mm": {"diameter": pin, "length": length}, "slot_mm": {"width": round(slot), "depth": depth}}),
        },
    });
    let wheel_json = |w: &Wheel, name: &str| {
        json!({
            "part": name,
            "diameter_mm": round(2.0 * w.radius),
            "width_mm": w.width,
            "bore_mm": round(2.0 * w.bore),
            "bearings": w.bearing.map(|(b, seat, _)| json!({"bearing": b.name, "count": 2, "seat_mm": round(2.0 * seat), "note": "press both in from the inner side, stacked"})),
        })
    };
    out["idler"] = wheel_json(&plan.idler, &idler_name);
    if let Some((_, name)) = &road_part {
        let mut w = wheel_json(&plan.road, name);
        w["count"] = json!(plan.wheels.len());
        w["centres_mm"] = json!(plan.wheels);
        out["road_wheels"] = w;
    } else {
        out["road_wheels"] = json!({"count": 0});
    }
    let axle_d = plan.axle;
    let bolt = |reach: f64| [10.0, 12.0, 16.0, 20.0, 25.0, 30.0, 35.0, 40.0, 45.0, 50.0, 60.0, 70.0, 80.0].into_iter().find(|l| *l >= reach).unwrap_or(80.0);
    if let Some(tn) = &plan.tensioner {
        out["tensioner"] = json!({
            "travel_mm": round(tn.travel),
            "slots": 2,
            "note": "screw it to the hull with two M3 screws through its slots; slide it out to tension the track, a pitch either way of the middle",
        });
        hardware.push(format!("2 × M3 × {} screw with a washer, through the tensioner's slots into the hull", bolt(tn.thickness + 6.0)));
        hardware.push(format!("1 × M{} × {} bolt through the tensioner and the idler, with a nut, and a spacer {:.1} mm long between them", axle_d.round(), bolt(width / 2.0 + pr.fit_loose + 0.5 + tn.thickness + plan.idler.width / 2.0 + axle_d), width / 2.0 + pr.fit_loose + 0.5 - plan.idler.width / 2.0));
    } else {
        hardware.push(format!("1 × axle Ø{axle_d} for the idler, fixed to the hull"));
    }
    if !plan.wheels.is_empty() {
        hardware.push(format!("{} × axle Ø{axle_d} (an M{} bolt) for the road wheels, fixed to the hull", plan.wheels.len(), axle_d.round()));
    }
    let ball_wheels = 1 + plan.wheels.len();
    if let Some((b, ..)) = plan.idler.bearing {
        hardware.push(format!("{} × bearing {} ({} × {} × {}, shielded), two in each wheel", 2 * ball_wheels, b.name, b.bore, b.outer, b.width_shielded));
    }
    if let Drive::Pin { pin, length, .. } = plan.drive {
        hardware.push(format!("1 × steel pin Ø{pin} × {length} across the axle"));
    }
    out["hardware"] = json!(hardware);
    out["print"] = print_notes(&plan);
    out["body"] = json!(bodies[0]);
    out["bodies"] = json!(bodies);
    run.finish(&mut out)?;
    if out.get("joints").is_some() {
        out["motion_note"] = json!("the sprocket turns on a revolute joint, and the idler and the road wheels on theirs, geared to it at the track's speed: drive the sprocket's joint (Assemble > Drive Joints) and the wheels turn with it. The tensioner slides a pitch either way. The links are placed round the loop without joints of their own");
    }
    warn(&mut out, &plan.warnings);
    Ok(out)
}

/// Where the sprocket's print face is marked: on its outer face, along the middle of a tooth from
/// the drive's mouth (the nut's recess, or the axle's hole) to the tip.
pub fn sprocket_point(plan: &TrackPlan) -> Option<(P, f64)> {
    let s = plan.sprocket;
    let mouth = match plan.drive {
        Drive::Hex { recess: (rd, _), .. } => rd / 2.0,
        Drive::Pin { hole, .. } => hole / 2.0,
    };
    let mut face = s.outline();
    face.push(Piece::Circle { c: [0.0, 0.0], r: mouth });
    let half = s.step() / 2.0;
    omicore::kit::print_point(&face, polar(mouth, half), polar(s.tip, half))
}

/// The tensioner's axle hole and slots, as cut through it.
fn tensioner_holes(tn: &Tensioner) -> Vec<Piece> {
    let mut holes = vec![Piece::Circle { c: [0.0, 0.0], r: round(tn.hole / 2.0) }];
    for y in tn.slots {
        holes.extend(slot([0.0, y], tn.travel, tn.slot_r));
    }
    holes
}

/// What the reply says about the links.
fn describe_link(plan: &TrackPlan, ctx: &Ctx) -> Value {
    let l = &plan.link;
    let mut out = json!({
        "pitch_mm": l.pitch,
        "width_mm": l.width,
        "barrel_mm": round(2.0 * l.r),
        "thickness_mm": round(2.0 * l.r),
        "outer_knuckles_mm": l.outer,
        "knuckle_gap_mm": round(l.gap),
        "window_mm": round(l.window),
        "grooves": l.grooves.iter().map(|(x, d, w)| json!({"at_mm": round(*x), "depth_mm": d, "width_mm": round(2.0 * w)})).collect::<Vec<_>>(),
        "horns_mm": l.horn.map(|(w, h, _)| json!({"width": w, "height": h, "top": round(l.horn_top()), "flare": l.flare})),
    });
    match &l.hinge {
        Hinge::Pin { pin, tight, loose } => {
            let kind = match plan.pin.map(|p| p.0) {
                Some(PinKind::Filament3) => "2.85 mm filament",
                Some(PinKind::Printed) => "printed",
                Some(PinKind::Steel) => "steel",
                _ => "1.75 mm filament",
            };
            out["hinge"] = json!({"type": "pin", "pin": kind, "pin_mm": pin, "tight_hole_mm": round(*tight), "loose_hole_mm": round(*loose), "note": "the pin is a press fit in the centre knuckle and turns in the outer knuckles"});
            if plan.pin.is_some_and(|p| matches!(p.0, PinKind::Filament)) && l.width > 32.0 {
                out["hinge"]["advice"] = json!("1.75 mm filament pins suit tracks up to about 32 mm wide; on a wider track 2.85 mm filament or steel pins bend less");
            }
            if let Some((d, len)) = plan.printed_pin() {
                out["pin"] = json!({"diameter_mm": d, "length_mm": round(len), "count": plan.looped.links(), "print": "lying on its flat; PETG or nylon"});
            }
        }
        Hinge::Snap { stud, reach, hole, attach, .. } => {
            // How far an arm stretches as the next link snaps in: a cantilever from its root, where
            // the slot beside it ends, to the stud, bent by the stud's reach.
            let arm = l.pitch - (l.r + l.end + attach);
            let strain = 1.5 * l.outer * reach / (arm * arm);
            out["hinge"] = json!({"type": "snap", "stud_mm": stud, "reach_mm": reach, "hole_mm": round(2.0 * hole), "arm_strain": round(strain), "note": "spread the next link's arms over the centre knuckle until the studs drop into its hole"});
            if strain > 0.04 {
                out["hinge"]["advice"] = json!(format!("the arms stretch {:.0} % as they snap: print the links in nylon or TPU, which take it; PETG and PLA crack past about 4 %", 100.0 * strain));
            }
        }
    }
    out["fits"] = json!({"press_mm": ctx.printer.fit_press, "sliding_mm": ctx.printer.fit_sliding, "loose_mm": ctx.printer.fit_loose, "hole_compensation_mm": ctx.printer.hole_comp});
    if let Some(note) = &plan.flat_note {
        out["grousers_note"] = json!(note);
    }
    out
}

/// How the parts print.
fn print_notes(plan: &TrackPlan) -> Value {
    let links = match plan.link.hinge {
        Hinge::Snap { .. } => "nylon or TPU 95A, which flex as they snap",
        Hinge::Pin { .. } => "PETG, nylon or PLA; TPU links grip better and wear faster",
    };
    json!({
        "orientation": "the links on their outer face, the pin holes teardrops along the bed; the sprocket on its outer face, the wheels and the tensioner flat",
        "material": format!("links: {links}; sprocket and wheels: PETG or nylon"),
        "settings": "4 walls, 40 % infill or more for the links and the sprocket; no supports",
        "count": format!("print {} links", plan.looped.links()),
    })
}
