//! Whole reducers, every part a component in its place and joined so that they turn together:
//! a planetary gearbox of one stage or several, a compound gear train between two plates, and a
//! cycloidal reducer.
//!
//! They are drawn to be printed: every part lies flat, and the pins that planets and output discs
//! turn on are holes for steel pins or screws, not printed studs.

use super::cycloid::{between_holes, drive_fields, OUTPUT_PIN};
use super::mech::short;
use super::cylindrical::{Style, Wheel};
use super::ring::{ring_part, rim_of, Set, PLANETS, PLANET_TEETH, RIM_HELP, SUN_TEETH};
use super::{blame, bore_reach, diametral_pitch, disc_fit_fields, entry, module_fields, module_of, on_base, place_fields, print_notes, readme, refuse, round, size_tag, slab, tooth_fields, warn, Context, FACE_WIDTH, MODULE, PRESSURE_ANGLE};
use crate::bore::{bore_fields, fit_fields, Bore, BoreKeys, Fit, Shape, BORE};
use crate::gear::{CycloidalDrive, Mods, Planetary, SpurGear};
use crate::model::{Place, Run};
use crate::outline::{polar, polygon, Piece};
use crate::schema::{above, choice, flag, int, num, opt, Entry, Field, Opt, Params, When, FAR};
use crate::sketch::{Plane, Sketch};
use crate::{Failure, Host};
use omicore::grain;
use serde_json::{json, Value};
use std::f64::consts::{FRAC_PI_2, PI};
use omicore::hardware::{self, Clearance, Nut, NutEntry, Size};
use omicore::kit::{teardrop, teardrop_top, Tip};

/// The output shaft's fields: its section, size and length.
fn output_fields() -> Vec<Field> {
    const SHAFTS: [Opt; 4] = [
        opt("round", "Round").image("pictures/shaft-round.png"),
        opt("d", "D (one flat)").tip("Round with a flat 0.5 mm deep, for a set screw").image("pictures/shaft-d.png"),
        opt("hex", "Hexagon").image("pictures/shaft-hex.png"),
        opt("square", "Square").image("pictures/shaft-square.png"),
    ];
    const OUTPUTS: [Opt; 2] = [
        opt("steel", "Steel shaft in a hub").tip("A hub on the output plate takes a bought steel shaft"),
        opt("printed", "Printed shaft").tip("The shaft printed standing on the plate: its layers part under torque"),
    ];
    vec![
        choice("output", "Output", "steel", &OUTPUTS).help("A steel shaft held in a hub, or a shaft printed on the output plate").link(readme::GEARBOX).section("Output"),
        choice("output_shape", "Output shaft", "d", &SHAFTS).help("The section of the shaft the gearbox drives its load with; a steel one other than round keys itself in its hub, a set screw on a flat holding it"),
        above("output_diameter", "Output shaft size (mm)", 8.0, 0.0, FAR).help("The output shaft's diameter, or its width across flats, in mm. 8 is typical"),
        above("output_length", "Output shaft length (mm)", 15.0, 0.0, FAR).help("How far the output shaft stands out, past a steel shaft's hub, in mm. 10 to 20 is typical"),
        above("carrier", "Carrier plate thickness (mm)", 4.0, 0.0, FAR).help("The thickness of each plate that holds pins (the carriers, the output plate), in mm. 3 to 5 is typical"),
    ]
}

/// The output shaft's section as an outline: a bore's shape, solid.
fn output_shaft(p: &Params) -> Bore {
    let shape = match p.choice("output_shape") {
        "d" => Shape::D,
        "hex" => Shape::Hex,
        "square" => Shape::Square,
        _ => Shape::Round,
    };
    Bore { shape, size: p.num("output_diameter"), flat: 0.0, clearance: 0.0 }
}

pub fn planetary_gearbox() -> Entry {
    let mut f = vec![
        int("sun_teeth", "Sun teeth", 12, 6, 150).help(SUN_TEETH),
        int("planet_teeth", "Planet teeth", 18, 6, 150).help(PLANET_TEETH),
        int("planets", "Planets", 3, 2, 12).help(PLANETS).link(readme::RINGS),
        int("stages", "Stages", 1, 1, 4)
            .help("How many stages stand one over the other in the ring, each reducing again by 1 + ring / sun teeth: 2 stages of 5:1 make 25:1")
            .link(readme::GEARBOX),
    ];
    f.extend(module_fields(num("module", "Module (mm)", 1.5, 0.1, 50.0).help(MODULE)));
    f.extend([
        num("pressure_angle", "Pressure angle (°)", 20.0, 14.5, 30.0).help(PRESSURE_ANGLE),
        above("thickness", "Face width of a stage (mm)", 8.0, 0.0, FAR).help("The width of each stage's gears, in mm; the ring is as tall as the stages. 6 to 12 × module is usual"),
        num("rim", "Rim (mm, 0 = auto)", 0.0, 0.0, FAR).help(RIM_HELP),
        above("planet_pin", "Planet pins (mm)", 3.0, 0.0, FAR)
            .help("Each planet turns on a steel pin or screw of this diameter, in mm, held in its carrier's holes. 3 takes M3 screws")
            .link(readme::GEARBOX),
    ]);
    f.extend(bore_fields(&BORE, "Sun's bore (mm, 0 = none)").into_iter().enumerate().map(|(i, x)| if i == 0 { x.section("Input") } else { x }));
    f.extend(output_fields());
    f.extend(fit_fields(Some("Backlash (mm)")));
    f.extend(place_fields(Some(None)));
    entry("planetary-gearbox", "Planetary gearbox", "Gearbox", false, f)
}

pub fn gear_train() -> Entry {
    let mut f = vec![
        int("pinion_teeth", "Pinion teeth", 12, 6, 150).help("The small gear of each stage. Each stage reduces by gear / pinion teeth: 36 and 12 make 3:1"),
        int("gear_teeth", "Gear teeth", 36, 6, 150).help("The large gear of each stage. Each stage reduces by gear / pinion teeth: 36 and 12 make 3:1"),
        int("stages", "Stages", 2, 1, 6)
            .help("How many stages: compound gears, each a gear with the next pinion on it, alternate between two shafts. The ratio is (gear / pinion)^stages: 9:1 with the defaults")
            .link(readme::TRAIN),
    ];
    f.extend(tooth_fields(20, false).into_iter().skip(1));
    f.push(above("thickness", "Face width (mm)", 10.0, 0.0, FAR).help(FACE_WIDTH));
    f.push(above("shaft", "Shafts (mm)", 5.0, 0.0, FAR).help("The diameter of the two shafts the compound gears turn on, in mm; their holes are a little larger. 3 to 8 is typical"));
    f.extend(bore_fields(&BORE, "Input pinion's bore (mm, 0 = none)").into_iter().enumerate().map(|(i, x)| if i == 0 { x.section("Input and output") } else { x }));
    f.push(
        num("output_bore", "Output gear's bore (mm, 0 = as the shafts)", 0.0, 0.0, FAR)
            .help("The output gear's bore in mm, in the same shape as the input pinion's. 0: it turns on its shaft as the compound gears do"),
    );
    f.push(
        flag("frame", "Build the two plates", true)
            .help("One plate under and one over the gears, with holes for the shafts and for a spacer at each corner")
            .link(readme::TRAIN)
            .section("Frame"),
    );
    f.push(above("plate", "Plate thickness (mm)", 4.0, 0.0, FAR).help("Each plate's thickness, in mm. 3 to 5 is typical").when(When::NotOff("frame")));
    f.extend(fit_fields(Some("Backlash (mm)")));
    f.extend(place_fields(Some(None)));
    entry("gear-train", "Gear train", "Gear train", false, f)
}

/// The cycloidal reducer's input bore unless one is given, mm: OmiGears 0.51.0's was none.
const INPUT_BORE: f64 = 5.0;

pub fn cycloidal_reducer() -> Entry {
    let mut f = drive_fields();
    f.extend([
        above("journal", "Eccentric's journal (mm)", 15.0, 0.0, FAR)
            .help("The eccentric's journal, its diameter in mm: the disc turns on it, or on a ball bearing fitted over it, whose bore it is (a 608's is 8). 15 is typical")
            .link(readme::REDUCER),
        num("bearing", "Bearing in the disc (mm, 0 = none)", 0.0, 0.0, FAR).help(
            "A ball bearing on the journal, pressed into the disc: its outside diameter in mm (a 608's is 22). The disc's hole takes the press fit, where on the journal alone it takes the sliding fit. 0: none",
        ),
        int("output_pins", "Output pins", 6, 3, 24).help("Steel pins held in the output plate, each running round a hole of the disc. 4 to 8 is usual"),
        above("output_pin_diameter", "Output pin diameter (mm)", 5.0, 0.0, FAR).help(OUTPUT_PIN),
    ]);
    // A 5 mm D input shaft, a NEMA 17 motor's, runs through the journal and keys it: steel carries
    // the disc's push past the journal's root.
    f.extend(bore_fields(&BORE, "Input bore (mm, 0 = none)").into_iter().enumerate().map(|(i, x)| match i {
        0 => x.section("Input").starting(INPUT_BORE),
        1 => x.choosing("d"),
        // D is the default: a script that leaves the shape out keeps the flat it sends.
        _ => {
            let mut x = x;
            x.when = Some(When::NonZero("bore").and(When::NoneOf("bore_shape", &["round", "hex", "square", "keyway"])));
            x
        }
    }));
    f.extend(output_fields());
    f.extend(disc_fit_fields());
    f.extend(place_fields(Some(None)));
    entry("cycloidal-reducer", "Cycloidal reducer", "Cyclo reducer", false, f)
}

pub fn build(host: &mut dyn Host, entry: &str, p: &Params, ctx: &Context) -> Result<Value, Failure> {
    match entry {
        "planetary-gearbox" => build_planetary(host, p, ctx),
        "gear-train" => build_train(host, p, ctx),
        _ => build_cycloidal(host, p, ctx),
    }
}

/// The room between parts that turn against each other along the axis.
fn axial_gap(fit: &Fit) -> f64 {
    fit.clearance.max(0.1) + 0.1
}

/// What the hole of a steel pin pressed into a plate takes: the press fit, when printed. A
/// machined or custom plate's holes are the pin's size, as they always were.
pub(crate) fn pressed(fit: &Fit) -> f64 {
    if fit.name == "print" {
        fit.seat
    } else {
        0.0
    }
}

/// A plate with something on it, as the part being built: `plate` extruded `thickness` up from
/// the part's base makes the body, and `top` extruded `height` up from the plate joins it.
fn plate_with(run: &mut Run, name: &str, plate: &[Piece], thickness: f64, top: &[Piece], height: f64, top_name: &str) -> Result<String, Failure> {
    let sketch = run.sketch(&Sketch::of(format!("{name} plate profile"), Plane::Across(0.0), plate))?;
    let body = run.feature("solid.extrude", json!({"sketch": sketch, "distance": round(thickness), "operation": "new", "name": format!("{name} plate"), "body_name": name}))?;
    let sketch = run.sketch(&Sketch::of(format!("{name} {top_name} profile"), Plane::Across(thickness), top))?;
    run.feature("solid.extrude", json!({"sketch": sketch, "distance": round(height), "operation": "join", "targets": [body], "name": format!("{name} {top_name}")}))?;
    Ok(body)
}

/// The steel pins a carrier or an output plate holds, pressed into its holes from its underside,
/// and what turns on them below it.
pub(crate) struct Pins<'a> {
    /// Their centres.
    pub centres: &'a [[f64; 2]],
    /// Their holes' radius, as drawn.
    pub hole: f64,
    /// The pin's diameter.
    pub pin: f64,
    /// How far under the plate what turns on a pin pushes it: the gap and half its face.
    pub over: f64,
    /// How many of them share the torque at once.
    pub sharing: f64,
    /// The most what turns on a pin can push it with, in the plastic's strength (mm²): a planet's
    /// teeth, bent along their layers, at both its meshes. None where only the output limits it.
    pub teeth: Option<f64>,
}

impl Pins<'_> {
    /// The pins' holds in a plate `thickness` thick, as a load. Each pin tilts in its hole under
    /// the push of what turns on it, and the hole's mouth bears it along the layers
    /// ([`super::hold_bears`]), the plate its press depth; the tilt shears the plate's layers over
    /// each other round the hole. A pin is pushed at most as hard as the teeth that push it carry,
    /// or as the pins sharing the torque at their circle are pushed by what a printed output shaft
    /// `shaft` mm across carries along its layers (shear taken as half the strength), `ratio`
    /// times less on a carrier ahead of the last stage: whichever is less. Sized when the mouth
    /// bears that; where it does not, the line says how much it bears.
    fn hold(&self, ctx: &Context, thickness: f64, shaft: f64, ratio: f64) -> grain::Load {
        let circle = self.centres.iter().map(|c| c[0].hypot(c[1])).fold(f64::MAX, f64::min);
        let output = PI * shaft.powi(3) / 32.0 / (circle * self.sharing * ratio);
        let push = self.teeth.map_or(output, |t| t.min(output));
        let times = super::hold_bears(self.pin, thickness, self.over) / push;
        let by = match self.teeth {
            Some(t) if t < output => "the planets' teeth push them with".to_string(),
            _ => format!("a printed {} mm output shaft{} pushes them with, {} at a time", short(round(shaft)), if ratio > 1.0 { " past the stages after it" } else { "" }, short(self.sharing)),
        };
        let sized = times >= 1.0 && grain::across(&ctx.printer.material).is_some();
        let what = if sized {
            format!("the pins' holds, {} mm deep, tilted by what turns on them, which shears the plate's layers over each other round each hole", short(round(thickness)))
        } else {
            format!("the pins' holds, {} mm deep, tilted by what turns on them: their mouths bear {} of what {by}", short(round(thickness)), (times * 100.0).floor() / 100.0)
        };
        let load = grain::bend(what, grain::Z);
        if sized {
            load.sized(format!(
                "their holes' mouths bear along the layers {} times what {by} (edge pressure F / (d L) · (4 + 6 a / L), a = {} mm; the shaft's shear taken as half the strength)",
                super::floor1(times),
                short(round(self.over))
            ))
        } else {
            load
        }
    }
}

/// How a keyed steel output shaft is held along its axis: a set screw onto its flat, through a nut
/// dropped into a slot from the hub's top, or tapping its own thread where the nut has no room, or
/// nothing where neither has.
#[derive(Clone, Copy, PartialEq)]
enum Held {
    Nut,
    Tapped,
    Loose,
}

/// The set screw's size for a shaft `size` mm across, as OmiDrive's couplings take it.
fn set_screw_size(size: f64) -> Size {
    if size < 4.0 {
        Size::M2
    } else if size <= 10.0 {
        Size::M3
    } else {
        Size::M4
    }
}

/// The set screws' lengths sold, mm (ISO 4029).
const SET_SCREWS: [f64; 10] = [2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 16.0, 20.0];

/// The output plate, the part being built: `plate` (its disc and the pins' holes) `thickness`
/// thick, and on it the output, as the inputs choose.
///
/// A printed shaft stands on the plate, twisted and bent across its layers at its root: OmiGears
/// 0.51.0's output, kept for the designs recorded with it. A steel shaft goes into a hub: a bore
/// from a floor near the plate's underside (whole layers, two at least) up through the plate and
/// the hub, so the shaft bears on the bore's floor and at the hub's top. A D, hex or square shaft
/// keys itself in the bore, and a set screw onto its flat (+Y), through a nut in a slot from the
/// hub's top, holds it along its axis; a round one is pressed and glued, and only the glue turns
/// it. The hub starts as large as a hub on a bore is (twice the shaft, or the shaft and 6 mm), or
/// as the set screw's nut needs, and grows until it carries across its layers what a printed shaft
/// of the output's size carries along them, twisted and bent: a load at the shaft's end bends the
/// hub's root (L + d) h / (d L) times as hard as a printed shaft's, the shaft L out, d deep, the
/// hub h high. Short of the pins' holes by a wall. Where not even a hub three lines thick round
/// the bore fits inside the holes, the shaft is printed, with a warning.
///
/// Gives the body, what the reply says of the output, and the warnings.
#[allow(clippy::too_many_arguments)]
fn output_part(run: &mut Run, ctx: &Context, p: &Params, fit: &Fit, name: &str, plate: &[Piece], thickness: f64, pins: &Pins) -> Result<(String, Value, Vec<String>), Failure> {
    let shaft = output_shaft(p);
    let length = p.num("output_length");
    let pr = &ctx.printer;
    let line = pr.line;
    let held = pins.hold(ctx, thickness, shaft.size, 1.0);
    let keyed = shaft.shape != Shape::Round;
    let bore = Bore { clearance: if keyed { fit.clearance } else { pressed(fit) }, ..shaft };
    let room = pins.centres.iter().map(|c| c[0].hypot(c[1]) - pins.hole).fold(f64::MAX, f64::min) - pr.min_wall();
    let least = bore.reach() + 3.0 * line;
    let mut warnings = Vec::new();
    if p.choice("output") != "printed" {
        if room >= least {
            // The bore's floor: a millimetre, or half the plate, in whole layers and two at least.
            let layer = pr.layer;
            let whole = |z: f64| if layer > 0.0 { (z / layer + 1e-9).floor() * layer } else { z };
            let floor = if thickness >= 3.0 * layer { pr.snap_up(1.0).min(whole(thickness / 2.0)).max(2.0 * layer) } else { thickness / 2.0 };
            if floor < 2.0 * layer - 1e-9 {
                warnings.push(format!("the {} mm output plate leaves the shaft's bore a floor under two layers: a thicker carrier gives the shaft a floor to stand on", short(round(thickness))));
            }
            // The set screw, its nut in a slot from the hub's top, centred on the screw at the
            // hub's middle; the slot's corners keep two lines inside the hub.
            let screw = set_screw_size(shaft.size);
            let nut = Nut::Iso4032.dims(screw).unwrap_or(hardware::NutDims { across_flats: 2.0 * screw.diameter(), height: 0.8 * screw.diameter() });
            let (w, th) = (hardware::pocket_width(nut.across_flats, NutEntry::Slot) + pr.hole_comp, nut.height + 0.3 + pr.hole_comp);
            // The slot is a flat wider than the nut and narrower than its corners: the nut stands
            // on a corner, its corners its height.
            let corners = hardware::hex_corners(nut.across_flats);
            let clear = hardware::compensated(screw.clearance(Clearance::Medium), pr.hole_comp) / 2.0;
            let tip = if clear < 2.5 { Tip::Pointed } else { Tip::Truncated };
            let pilot = hardware::machine_screw_cad_hole(screw, hardware::ENGAGEMENT, pr.hole_comp).unwrap_or(0.85 * screw.diameter() + pr.hole_comp) / 2.0;
            let slot = bore.reach() + 0.8 + th / 2.0;
            let nut_needs = (w / 2.0).hypot(slot + th / 2.0) + 2.0 * line;
            let thread_needs = bore.reach() + 1.2 * screw.diameter();
            let how = if !keyed {
                None
            } else if room >= nut_needs {
                Some(Held::Nut)
            } else if room >= thread_needs {
                Some(Held::Tapped)
            } else {
                Some(Held::Loose)
            };
            let needs = match how {
                Some(Held::Nut) => nut_needs,
                Some(Held::Tapped) => thread_needs,
                _ => 0.0,
            };
            // As high as the shaft is thick, and as the set screw needs, at the hub's middle: its
            // nut inside the hub's height a layer clear of its top and of the plate (so the slot's
            // floor is above the hub's root, which the twist and the bend are rated at), the
            // screw's hole roofed by two layers. Then the bore's depth and the lever, on the hub
            // that is built.
            let two = 2.0 * layer;
            let hub = match how {
                Some(Held::Nut) => shaft.size.max(3.0).max(corners + two).max(2.0 * (teardrop_top(clear, tip, layer / 2.0) + two)),
                Some(Held::Tapped) => shaft.size.max(3.0).max(2.0 * (pilot + two)),
                _ => shaft.size.max(3.0),
            };
            let hub = (hub * 20.0 - 1e-9).ceil() / 20.0;
            let depth = thickness - floor + hub;
            let lever = (length + depth) * hub / (depth * length);
            let times = |r: f64| ctx.shaft_times(bore.reach(), r, shaft.size).unwrap_or(f64::MAX);
            // To a tenth of a millimetre across, up.
            let mut r = ((shaft.size.max(shaft.size / 2.0 + 3.0)).max(least).max(needs) * 20.0 - 1e-9).ceil() / 20.0;
            r = r.min(room);
            while (times(r) < 1.0 || times(r) / lever < 1.0) && r + 0.25 <= room {
                r += 0.25;
            }
            let hole = bore.outline([0.0, 0.0], 0.0);
            let sketch = run.sketch(&Sketch::of(format!("{name} plate profile"), Plane::Across(0.0), plate))?;
            let body = run.feature("solid.extrude", json!({"sketch": sketch, "distance": round(floor), "operation": "new", "name": format!("{name} floor"), "body_name": name}))?;
            let mut pieces = plate.to_vec();
            pieces.extend(hole.iter().cloned());
            let sketch = run.sketch(&Sketch::of(format!("{name} plate bore profile"), Plane::Across(floor), &pieces))?;
            run.feature("solid.extrude", json!({"sketch": sketch, "distance": round(thickness - floor), "operation": "join", "targets": [body], "name": format!("{name} plate")}))?;
            let mut pieces = vec![Piece::Circle { c: [0.0, 0.0], r }];
            pieces.extend(hole);
            let sketch = run.sketch(&Sketch::of(format!("{name} hub profile"), Plane::Across(thickness), &pieces))?;
            run.feature("solid.extrude", json!({"sketch": sketch, "distance": round(hub), "operation": "join", "targets": [body], "name": format!("{name} hub")}))?;
            let cut = |run: &mut Run, label: &str, plane: Plane, pieces: &[Piece], distance: f64, extra: Value| -> Result<(), Failure> {
                let feature = format!("{name} {label}");
                let sketch = run.sketch(&Sketch::of(format!("{feature} profile"), plane, pieces))?;
                let mut args = json!({"sketch": sketch, "distance": round(distance), "operation": "cut", "targets": [body], "name": feature});
                if let (Some(a), Value::Object(e)) = (args.as_object_mut(), extra) {
                    a.extend(e);
                }
                run.feature("solid.extrude", args)?;
                Ok(())
            };
            // The set screw comes in from +Y, where the shaft's flat faces, at the hub's middle.
            let (z, from, wall) = (thickness + hub / 2.0, r + 0.5, bore.wall(FRAC_PI_2, 0.0));
            let mut hardware_lines = Vec::new();
            let mut screw_length = 0.0;
            match how {
                Some(Held::Nut) => {
                    let tear = omicore::outline::moved(&teardrop(clear, tip, layer / 2.0), omicore::outline::Move::at(0.0, [0.0, z]));
                    cut(run, "set screw hole", Plane::Facing(FRAC_PI_2, from), &tear, from - wall + 0.3, json!({"direction": "negative"}))?;
                    // The nut, on a corner at the slot's floor, centred on the screw.
                    let bottom = z - corners / 2.0;
                    let rect = [[-w / 2.0, slot - th / 2.0], [w / 2.0, slot - th / 2.0], [w / 2.0, slot + th / 2.0], [-w / 2.0, slot + th / 2.0]];
                    cut(run, "nut slot", Plane::Across(bottom), &[omicore::outline::polygon(&rect)], thickness + hub - bottom + 0.5, json!({}))?;
                    // Through the nut, and no further out than the hub.
                    let reach = slot + th / 2.0 - wall;
                    screw_length = SET_SCREWS.iter().rev().copied().find(|l| *l <= r - wall - 0.2 && *l >= reach).or_else(|| SET_SCREWS.iter().copied().find(|l| *l >= reach)).unwrap_or(reach.ceil());
                    hardware_lines.push(format!("1 × {} × {} set screw, cup point (ISO 4029), onto the shaft's flat", screw.name(), short(screw_length)));
                    hardware_lines.push(format!("1 × {} hex nut (ISO 4032), dropped into the hub's slot", screw.name()));
                }
                Some(Held::Tapped) => {
                    // Round: a teardrop would leave the screw nothing to cut at its top.
                    cut(run, "set screw thread", Plane::Facing(FRAC_PI_2, from), &[Piece::Circle { c: [0.0, z], r: round(pilot) }], from - wall + 0.3, json!({"direction": "negative"}))?;
                    screw_length = SET_SCREWS.iter().rev().copied().find(|l| *l <= r - wall - 0.2).unwrap_or(SET_SCREWS[0]);
                    hardware_lines.push(format!("1 × {} × {} set screw, cup point (ISO 4029), onto the shaft's flat, tapping its own thread in the hub", screw.name(), short(screw_length)));
                    warnings.push(format!("the hub has no room for the set screw's nut inside the pins' holes: the {} set screw taps its own thread in the hub", screw.name()));
                }
                Some(Held::Loose) => warnings.push(format!(
                    "the hub has no room for a set screw inside the pins' holes: nothing holds the {} mm steel output shaft along its axis; glue it, or put a collar on it against the hub",
                    round(shaft.size)
                )),
                None => {}
            }
            // It lies on its plate, the hub on top: the floor under the bore is whole.
            run.print_face([0.0, 0.0, 0.0])?;
            // The twist and the bend are rated at the hub's root, on the plate's top, the whole
            // ring from the bore to the hub's edge: all the torque the flat passes higher up, and
            // the most moment, go through it. The nut's slot and the screw's hole stand above it
            // (the slot's floor a layer above the plate, the hub as high as the nut needs), where
            // the ring they open carries only what the flat above them passes.
            let twist_short = if times(r) < 1.0 { format!(", {} mm across, as large as the pins' holes leave room for", round(2.0 * r)) } else { String::new() };
            let bend_short = if times(r) / lever < 1.0 { format!(", {} mm across, as large as the pins' holes leave room for", round(2.0 * r)) } else { String::new() };
            let twist = grain::twist(format!("the hub, twisted between the plate and the shaft{twist_short}"), grain::Z);
            let twist = if times(r) >= 1.0 {
                twist.sized(format!("{} mm across, it carries across its layers {} times what a printed {} mm shaft carries along them", round(2.0 * r), super::floor1(times(r)), round(shaft.size)))
            } else {
                twist
            };
            let bend = grain::bend(format!("the hub, bent at its root by what the shaft carries{bend_short}"), grain::Z);
            let bend = if times(r) / lever >= 1.0 {
                bend.sized(format!(
                    "{} mm across, its root carries across its layers {} times what a printed {} mm shaft's carries along them: a load at the shaft's end tilts it about the bore's floor against the hub's top, which bends the hub's root (L + d) h / (d L) = {} times as hard as a printed shaft's, the shaft {} mm out, {} mm deep, the hub {} mm high",
                    round(2.0 * r),
                    super::floor1(times(r) / lever),
                    round(shaft.size),
                    (lever * 100.0).ceil() / 100.0,
                    short(round(length)),
                    short(round(depth)),
                    short(round(hub))
                ))
            } else {
                bend
            };
            let mut g = ctx.grain("flat on its plate").load(held).load(twist).load(bend);
            g = match how {
                None => {
                    // Only the glue turns a round shaft: what it must hold to carry what the hub does.
                    let glue = (if times(r) > 1e9 { 1.0 } else { times(r) }) * shaft.size / (8.0 * depth);
                    warnings.push(format!(
                        "a round steel output shaft is held by its press fit and glue alone: to carry what its hub does the glue must hold {} of the plastic's own shear strength over the {} × {} mm bore. Output shaft: D keys it, a set screw on its flat",
                        (glue * 100.0).ceil() / 100.0,
                        round(shaft.size),
                        round(depth)
                    ));
                    g.load(grain::hoop("the bore, pushed by the steel shaft", grain::Z))
                        .load(grain::twist("the round shaft's grip, pressed and glued: only the glue turns it in the hub", grain::Z))
                }
                Some(how) => {
                    // What the bore's flats bear turning the shaft, the set screw's hole through
                    // the middle of the flat it faces taken out, against the printed shaft the hub
                    // is sized against.
                    let hole = match how {
                        Held::Nut => Some((clear, clear + teardrop_top(clear, tip, layer / 2.0))),
                        Held::Tapped => Some((pilot, 2.0 * pilot)),
                        Held::Loose => None,
                    };
                    let flats = super::keyed_bears(&shaft, depth, hole).unwrap_or(0.0) / super::printed_shaft_takes(shaft.size);
                    let what = match shaft.shape {
                        Shape::D => "the bore's flat",
                        _ => "the bore's flats",
                    };
                    let bears = format!(
                        "{} mm deep, {} bear{} {} times what a printed {} mm shaft carries along its layers (pressed from nothing at a flat's middle to the strength at its edge, σ h² L / 3 a flat{}; the shaft's shear taken as half the strength)",
                        short(round(depth)),
                        if shaft.shape == Shape::D { "it" } else { "they" },
                        if shaft.shape == Shape::D { "s" } else { "" },
                        (flats * 100.0).floor() / 100.0,
                        round(shaft.size),
                        if hole.is_some() { ", the set screw's hole taken out" } else { "" }
                    );
                    // The numbers in the line itself: a press the right way to its layers is judged
                    // strong without them.
                    let flat = grain::press(format!("{what}, which the shaft's bears on to turn the hub, {bears}"), grain::Z);
                    let flat = if flats >= 1.0 {
                        flat
                    } else {
                        let hex = super::keyed_bears(&Bore { shape: Shape::Hex, ..shaft }, depth, hole).unwrap_or(0.0) / super::printed_shaft_takes(shaft.size);
                        warnings.push(format!(
                            "the {} mm {} shaft's flat{} turn{} the hub with {} of the torque its hub is sized for: past that the flat{} yield{} and the set screw's grip is all that holds. Where torque matters, Output shape: Hexagon bears {} times",
                            round(shaft.size),
                            if shaft.shape == Shape::D { "D" } else { "keyed" },
                            if shaft.shape == Shape::D { "" } else { "s" },
                            if shaft.shape == Shape::D { "s" } else { "" },
                            (flats * 100.0).floor() / 100.0,
                            if shaft.shape == Shape::D { "" } else { "s" },
                            if shaft.shape == Shape::D { "s" } else { "" },
                            super::floor1(hex)
                        ));
                        flat.short(format!("the flat is the limit, the set screw's grip aside; a hexagon bears {} times", super::floor1(hex)))
                    };
                    let g = g.load(grain::hoop("the bore, its flat turned by the shaft's", grain::Z)).load(flat);
                    match how {
                        Held::Nut => g.load(grain::press("the set screw's nut in its slot, pulled as the screw bears on the shaft", grain::Y)),
                        Held::Tapped => g.load(grain::thread("the set screw's thread, cut in the hub", grain::Y)),
                        Held::Loose => g,
                    }
                }
            };
            run.layers(g);
            let buy = round(depth + length);
            let mut hardware_list = vec![format!(
                "1 × {} mm {} steel shaft, {} mm long: {} into the output's hub, {} mm deep, it stands out {} mm",
                round(shaft.size),
                match shaft.shape {
                    Shape::D => "D",
                    Shape::Hex => "hex",
                    Shape::Square => "square",
                    _ => "round",
                },
                short(buy),
                match how {
                    None => "pressed and glued",
                    Some(Held::Loose) => "slid",
                    Some(_) => "slid, its flat to the set screw,",
                },
                round(depth),
                short(length)
            )];
            hardware_list.extend(hardware_lines);
            let mut info = json!({
                "made": "steel",
                "hub_diameter_mm": round(2.0 * r),
                "hub_height_mm": round(hub),
                "bore": bore.describe(),
                "bore_depth_mm": round(depth),
                "floor_mm": round(floor),
                "shaft_length_mm": buy,
                "held_by": match how { None => "press fit and glue", Some(Held::Nut) => "set screw and nut", Some(Held::Tapped) => "set screw", Some(Held::Loose) => "nothing" },
                "hardware": hardware_list,
            });
            if screw_length > 0.0 {
                info["set_screw"] = json!({"size": screw.name(), "length_mm": screw_length, "height_mm": round(z)});
            }
            return Ok((body, info, warnings));
        }
        warnings.push(format!(
            "a hub for the {} mm steel output shaft does not fit inside the pins' holes, three lines round its bore: the shaft is printed, and its layers part under less torque",
            round(shaft.size)
        ));
    }
    let body = plate_with(run, name, plate, thickness, &shaft.outline([0.0, 0.0], 0.0), length, "shaft")?;
    // A carrier lies on its plate, the shaft on top: its middle has no hole.
    run.print_face([0.0, 0.0, 0.0])?;
    run.layers(
        ctx.grain("flat on its plate")
            .load(held)
            .load(grain::twist("the printed shaft, twisted between the plate and its load", grain::Z))
            .load(grain::bend("the printed shaft, bent at its root by its load", grain::Z)),
    );
    Ok((body, json!({"made": "printed", "shaft_mm": round(shaft.size), "length_mm": round(length)}), warnings))
}

/// Lifts the output shaft's hardware to the reply's list.
fn hardware_up(out: &mut Value) {
    if let Some(hardware) = out["output_shaft"].as_object_mut().and_then(|o| o.remove("hardware")) {
        out["hardware"] = hardware;
    }
}

fn build_planetary(host: &mut dyn Host, p: &Params, ctx: &Context) -> Result<Value, Failure> {
    let module = module_of(p);
    let fit = ctx.fit(p, module);
    let set = Set::of(Planetary {
        sun_teeth: p.int("sun_teeth"),
        planet_teeth: p.int("planet_teeth"),
        planets: p.int("planets"),
        module,
        pressure_angle: p.num("pressure_angle"),
        backlash: fit.backlash,
        flank_points: 8,
        rim: rim_of(p, module),
        mods: Mods { root_fillet: 0.3, ..Mods::default() },
    })
    .map_err(refuse)?;
    let g = &set.p;
    let (stages, face, plate, gap) = (p.int("stages") as usize, p.num("thickness"), p.num("carrier"), axial_gap(&fit));
    let wheel = |stem: String, teeth: u32, bore: Bore| Wheel { stem, gear: g.spur(teeth), style: Style::Straight, right: true, thickness: face, crowning: 0.0, bore, hub: None };
    let tag = format!("z{}/{}/{} {}", g.sun_teeth, g.planet_teeth, g.ring_teeth(), size_tag(p, module));
    let sun = wheel(format!("Gearbox sun {tag}"), g.sun_teeth, Bore::of(p, &BORE, &fit));
    sun.check(&BORE).map_err(blame("teeth", "sun_teeth"))?;
    // A planet turns on its pin: the fit's running clearance, a sliding fit when printed.
    const PIN: BoreKeys = BoreKeys { size: "planet_pin", shape: "planet_pin", flat: "planet_pin" };
    let pin = p.num("planet_pin");
    let planet = wheel(format!("Gearbox planet {tag}"), g.planet_teeth, Bore::round(pin, fit.running));
    planet.check(&PIN).map_err(blame("teeth", "planet_teeth"))?;
    let ring = g.ring();
    ring.bore_outline(set.ring_turn).map_err(refuse)?;
    // A carrier turns inside the ring's teeth and holds the planets' pins.
    let orbit = g.carrier_radius();
    let most = ring.circles().tip - 0.5;
    let plate_radius = most.min(orbit + pin / 2.0 + 3.0);
    if plate_radius < orbit + pin / 2.0 + 1.2 {
        return Err(Failure::Input("planet_pin", format!("must be at most {:.3} mm: the carrier turns inside the ring's teeth and must reach round the pins", 2.0 * (most - 1.2 - orbit))));
    }
    let shaft = output_shaft(p);
    if shaft.reach() > plate_radius {
        return Err(Failure::Input("output_diameter", format!("must be at most {:.3} mm, the carrier's diameter", 2.0 * plate_radius)));
    }
    let mut carrier_plate = vec![Piece::Circle { c: [0.0, 0.0], r: plate_radius }];
    // The pins are pressed into the carrier's holes.
    carrier_plate.extend((0..g.planets as usize).map(|i| Piece::Circle { c: set.planet_centre(i), r: (pin + pressed(&fit)) / 2.0 }));
    // The sun of the next stage stands on a carrier: through the gap, then a stage's face.
    let next_sun = g.spur(g.sun_teeth).outline(0.0).map_err(refuse)?;

    let ring_stem = format!("Gearbox ring {tag}");
    let (carrier_stem, output_stem) = (format!("Gearbox carrier {tag}"), format!("Gearbox output {tag}"));
    let mut stems = vec![ring_stem.clone(), sun.stem.clone(), planet.stem.clone(), output_stem.clone()];
    if stages > 1 {
        stems.push(carrier_stem.clone());
    }
    let mut run = ctx.start(host, &stems, p)?;
    // Stage k's gears start `rise` above the one before: a face, a gap, a carrier, a gap.
    let rise = face + gap + plate + gap;
    let height = stages as f64 * (face + gap + plate) + (stages - 1) as f64 * gap;
    run.progress(0.05, "ring");
    let ring_index = ring_part(&mut run, ctx, &ring_stem, &ring, height, set.ring_turn)?;
    let ring_body = run.body();
    run.progress(0.25, "sun");
    let sun_index = sun.build(&mut run, ctx, 0.0)?;
    let sun_body = run.body();
    run.progress(0.4, "planets");
    // One planet is drawn; the others, in every stage, are placements of the same part.
    let first_planet = planet.build(&mut run, ctx, 0.0)?;
    let planet_body = run.body();
    // The first stage's planets are placed one by one; each later stage's are theirs moved up, one
    // host call each.
    let mut planets: Vec<Vec<usize>> = Vec::new();
    for stage in 0..stages {
        let mut row = Vec::new();
        for i in 0..g.planets as usize {
            let centre = set.planet_centre(i);
            if stage > 0 {
                row.push(run.again_by(planets[0][i], [0.0, 0.0, stage as f64 * rise])?);
                continue;
            }
            let place = Place::about_z(set.planet_turns[i]).then(&Place::shift([centre[0], centre[1], 0.0]));
            if i == 0 {
                run.place(first_planet, place);
                row.push(first_planet);
            } else {
                row.push(run.again(first_planet, place)?);
            }
        }
        planets.push(row);
    }
    // The carriers: the last carries the output shaft, and each one before it the next stage's
    // sun. The output is made first, so that it stays the same part whatever the stages.
    let mut bodies = vec![ring_body, sun_body, planet_body];
    run.progress(0.6, "output");
    let (output, name) = run.part(&output_stem)?;
    let pin_centres: Vec<[f64; 2]> = (0..g.planets as usize).map(|i| set.planet_centre(i)).collect();
    // A planet's teeth carry σ b m Y at each mesh (Lewis), the weaker of the sun's and its own; the
    // sun's and the ring's pushes add on its pin.
    let teeth_push = 2.0 * face * module * super::lewis(g.sun_teeth.min(g.planet_teeth), g.pressure_angle);
    // Each planet pushes its pin at its face's middle, under the carrier above it; all of them share
    // the torque.
    let pins = Pins { centres: &pin_centres, hole: (pin + pressed(&fit)) / 2.0, pin, over: gap + face / 2.0, sharing: f64::from(g.planets), teeth: Some(teeth_push) };
    let (body, output_info, output_warning) = output_part(&mut run, ctx, p, &fit, &name, &carrier_plate, plate, &pins)?;
    bodies.push(body);
    run.place(output, Place::shift([0.0, 0.0, (stages - 1) as f64 * rise + face + gap]));
    let mut carriers = Vec::new();
    if stages > 1 {
        run.progress(0.8, "carriers");
        let (index, name) = run.part(&carrier_stem)?;
        bodies.push(plate_with(&mut run, &name, &carrier_plate, plate, &next_sun, gap + face, "sun")?);
        // A carrier lies on its plate, the next sun on top: its middle has no hole. The sun's teeth
        // lie in its layers; the torque its planets push it with goes down through its core into
        // the plate, across them.
        run.print_face([0.0, 0.0, 0.0])?;
        let sun_gear = g.spur(g.sun_teeth);
        let teeth = super::Teeth::of(&sun_gear, face, g.planets);
        run.layers(
            ctx.grain("flat on its plate")
                .load(pins.hold(ctx, plate, output_shaft(p).size, g.ratio()))
                .load(grain::hoop("the pins' holes, their pins pressed in", grain::Z))
                .load(grain::bend("the next sun's teeth, bent at their roots by its planets", grain::X))
                .load(ctx.teeth_twist(grain::twist("the next sun, twisted between its teeth and the plate", grain::Z), 0.0, sun_gear.circles().root, &teeth)),
        );
        for stage in 0..stages - 1 {
            let place = Place::shift([0.0, 0.0, stage as f64 * rise + face + gap]);
            if stage == 0 {
                run.place(index, place);
                carriers.push(index);
            } else {
                carriers.push(run.again_by(index, [0.0, 0.0, stage as f64 * rise])?);
            }
        }
    }
    carriers.push(output);

    let (zs, zp, zr) = (f64::from(g.sun_teeth), f64::from(g.planet_teeth), f64::from(g.ring_teeth()));
    if p.flag("joints") {
        run.fixed(ring_index);
        run.turns(sun_index);
        for (stage, carrier) in carriers.iter().enumerate() {
            // A stage is driven by the sun before it: the input sun, or the one on the carrier below.
            let driver = if stage == 0 { sun_index } else { carriers[stage - 1] };
            run.turns(*carrier);
            // The carrier follows the sun the same way round, sun / (sun + ring) as far.
            run.geared(driver, *carrier, zs, zs + zr, true, false);
            for planet in &planets[stage] {
                // A planet turns on its carrier, backwards: sun x ring / (planet x (sun + ring)) as far.
                run.turns_on(*planet, *carrier);
                run.geared(driver, *planet, zs * zr, zp * (zs + zr), false, false);
            }
        }
    }
    let limit = 2.0 / g.pressure_angle.to_radians().sin().powi(2);
    let mut warnings: Vec<String> = [g.sun_teeth, g.planet_teeth]
        .iter()
        .filter(|&&t| f64::from(t) < limit)
        .map(|t| format!("{t} teeth is below the undercut limit ({limit:.1}): real cut gears would be undercut; these profiles are not"))
        .collect();
    warnings.dedup();
    warnings.extend(output_warning);
    let mut out = json!({
        "bodies": bodies,
        "output_shaft": output_info,
        "sun_teeth": g.sun_teeth,
        "planet_teeth": g.planet_teeth,
        "ring_teeth": g.ring_teeth(),
        "planets": g.planets,
        "stages": stages,
        "module_mm": module,
        "ratio_per_stage": g.ratio(),
        "ratio": g.ratio().powi(stages as i32),
        "ratio_note": "the ring is the housing and stays still; the output shaft turns the same way as the input sun, ratio times slower",
        "housing_outer_diameter_mm": 2.0 * ring.outer_radius(),
        "housing_height_mm": round(height),
        "carrier_diameter_mm": round(2.0 * plate_radius),
        "planet_pin_circle_diameter_mm": 2.0 * orbit,
        "axial_gap_mm": round(gap),
        "assembly_note": format!("every part prints flat. Each planet turns on a {pin} mm pin or screw held in the holes of the carrier above it; the planets of every stage are placements of one part"),
        "warnings": warnings,
        "fit": fit.describe(),
    });
    hardware_up(&mut out);
    if sun.bore.is_some() {
        out["bore"] = sun.bore.describe();
    }
    if let Some(dp) = diametral_pitch(p) {
        out["diametral_pitch"] = json!(dp);
    }
    if fit.name == "print" {
        let land = |teeth: u32| g.spur(teeth).tooth().map_or(0.0, |t| 2.0 * t.tip.0 * t.tip.1);
        warn(&mut out, print_notes(module, land(g.sun_teeth).min(land(g.planet_teeth)), &ctx.printer));
    }
    run.finish(&mut out)?;
    Ok(out)
}

fn build_train(host: &mut dyn Host, p: &Params, ctx: &Context) -> Result<Value, Failure> {
    let module = module_of(p);
    let tag = size_tag(p, module);
    let fit = ctx.fit(p, module);
    let (zp, zg, stages) = (p.int("pinion_teeth"), p.int("gear_teeth"), p.int("stages") as usize);
    let (face, gap) = (p.num("thickness"), axial_gap(&fit));
    let gear = |teeth: u32| SpurGear { teeth, module, pressure_angle: p.num("pressure_angle"), helix_angle: 0.0, backlash: fit.backlash, flank_points: 8, mods: Mods { root_fillet: 0.3, ..Mods::default() } };
    let wheel = |stem: String, teeth: u32, bore: Bore| Wheel { stem, gear: gear(teeth), style: Style::Straight, right: true, thickness: face, crowning: 0.0, bore, hub: None };
    // The compound gears turn on the shafts; the input pinion and the output gear take a bore of
    // their own shape.
    const SHAFT: BoreKeys = BoreKeys { size: "shaft", shape: "shaft", flat: "shaft" };
    const OUTPUT: BoreKeys = BoreKeys { size: "output_bore", shape: "bore_shape", flat: "bore_flat" };
    let shaft = p.num("shaft");
    let running = Bore::round(shaft, fit.running);
    let input = Bore::of(p, &BORE, &fit);
    let pinion = wheel(format!("Train pinion z{zp} {tag}"), zp, input);
    pinion.check(&BORE).map_err(blame("teeth", "pinion_teeth"))?;
    let given = p.num("output_bore");
    let output_bore = if given > 0.0 { Bore { size: given, flat: 0.0, ..input } } else { running };
    let output = wheel(format!("Train output gear z{zg} {tag}"), zg, output_bore);
    output.check(if given > 0.0 { &OUTPUT } else { &SHAFT }).map_err(blame("teeth", "gear_teeth"))?;
    // A compound gear: the gear below, the next stage's pinion on it through the gap.
    let compound = stages > 1;
    let cluster_stem = format!("Train compound gear z{zg}/{zp} {tag}");
    let mut big = gear(zg).outline(0.0).map_err(blame("teeth", "gear_teeth"))?;
    let mut small = gear(zp).outline(0.0).map_err(blame("teeth", "pinion_teeth"))?;
    if compound {
        running.check(&SHAFT, gear(zp).circles().root)?;
    }
    big.extend(running.outline([0.0, 0.0], 0.0));
    small.extend(running.outline([0.0, 0.0], 0.0));
    let centre = module * f64::from(zp + zg) / 2.0;
    let frame = p.flag("frame");
    let plate = if frame { p.num("plate") } else { 0.0 };
    let plate_stem = format!("Train plate z{zp}/{zg} {tag}");
    let mut stems = vec![pinion.stem.clone(), output.stem.clone()];
    if compound {
        stems.push(cluster_stem.clone());
    }
    if frame {
        stems.push(plate_stem.clone());
    }
    let mut run = ctx.start(host, &stems, p)?;
    // Element 0 is the input pinion on the first shaft, at the origin; each one after is on the
    // other shaft from the one that drives it. Its turn puts a tooth space on the driver's tooth.
    let level = face + gap;
    let (ratio_p, ratio_g) = (f64::from(zp), f64::from(zg));
    let mut turn = 0.0;
    let mut places = Vec::new();
    for j in 1..=stages {
        // The driver sits on the first shaft when j is odd, and this element then on the second.
        let (towards, x) = if j % 2 == 1 { (0.0, centre) } else { (PI, 0.0) };
        turn = towards + PI - PI / ratio_g - (turn - towards) * ratio_p / ratio_g;
        places.push(Place::about_z(turn).then(&Place::shift([x, 0.0, (j - 1) as f64 * level])));
    }
    run.progress(0.1, "pinion");
    let mut elements = vec![pinion.build(&mut run, ctx, 0.0)?];
    let mut bodies = vec![run.body()];
    // The output gear is made before the compound gears, so that it stays the same part whatever
    // the stages.
    run.progress(0.3, "output gear");
    let last = output.build(&mut run, ctx, 0.0)?;
    bodies.push(run.body());
    run.place(last, places[stages - 1]);
    if compound {
        run.progress(0.5, "compound gears");
        let (index, name) = run.part(&cluster_stem)?;
        let sketch = run.sketch(&Sketch::of(format!("{name} gear profile"), Plane::Across(0.0), &big))?;
        let body = run.feature("solid.extrude", json!({"sketch": sketch, "distance": round(face), "operation": "new", "name": format!("{name} gear"), "body_name": name}))?;
        let sketch = run.sketch(&Sketch::of(format!("{name} pinion profile"), Plane::Across(face), &small))?;
        run.feature("solid.extrude", json!({"sketch": sketch, "distance": round(gap + face), "operation": "join", "targets": [body], "name": format!("{name} pinion")}))?;
        // It lies on its gear, the pinion on top.
        run.print_face(on_base(running.reach(), gear(zg).circles().root))?;
        // Both sets of teeth lie in the layers; the torque goes from the gear up into the pinion
        // across them, through the pinion's core.
        let pinion_gear = gear(zp);
        let teeth = super::Teeth::of(&pinion_gear, face, 1);
        run.layers(
            ctx.grain("flat on its gear")
                .load(grain::bend("the teeth, bent at their roots by the mesh", grain::X))
                .load(grain::hoop("the bore, turning on its shaft", grain::Z))
                .load(ctx.teeth_twist(grain::twist("the pinion, twisted between its teeth and the gear", grain::Z), running.reach(), pinion_gear.circles().root, &teeth)),
        );
        bodies.push(body);
        run.place(index, places[0]);
        elements.push(index);
        for place in &places[1..stages - 1] {
            elements.push(run.again(index, *place)?);
        }
    }
    elements.push(last);
    let height = stages as f64 * face + (stages - 1) as f64 * gap;
    let mut plates = Vec::new();
    if frame {
        run.progress(0.85, "plates");
        // A rectangle round both shafts' gears, with the shafts' holes and a hole for a spacer or
        // screw at each corner, outside the gears.
        let reach = gear(zg).circles().tip + 4.0;
        let (x0, x1) = (-reach, centre + reach);
        let mut pieces = vec![polygon(&[[x0, -reach], [x1, -reach], [x1, reach], [x0, reach]])];
        pieces.extend([0.0, centre].map(|x| Piece::Circle { c: [x, 0.0], r: (shaft + fit.clearance) / 2.0 }));
        pieces.extend([[x0 + 4.0, -reach + 4.0], [x1 - 4.0, -reach + 4.0], [x1 - 4.0, reach - 4.0], [x0 + 4.0, reach - 4.0]].map(|c| Piece::Circle { c, r: 1.7 }));
        let (index, name) = run.part(&plate_stem)?;
        slab(&mut run, &name, &pieces, plate)?;
        // Midway between the shafts, 2 mm in from the long edge: clear of the corner holes.
        run.print_face([centre / 2.0, 2.0 - reach, 0.0])?;
        run.layers(
            ctx.grain("flat")
                .load(grain::hoop("the shafts' holes, pushed by the shafts", grain::Z))
                .load(grain::bend("the plate, bent between the shafts and the spacers", grain::X)),
        );
        bodies.push(run.body());
        run.place(index, Place::shift([0.0, 0.0, -gap - plate]));
        plates.push(index);
        plates.push(run.again(index, Place::shift([0.0, 0.0, height + gap]))?);
    }
    if p.flag("joints") {
        for plate in &plates {
            run.fixed(*plate);
        }
        for (j, element) in elements.iter().enumerate() {
            run.turns(*element);
            if j > 0 {
                run.geared(elements[j - 1], *element, ratio_p, ratio_g, false, false);
            }
        }
    }
    let ratio = (ratio_g / ratio_p).powi(stages as i32);
    let mut out = json!({
        "bodies": bodies,
        "pinion_teeth": zp,
        "gear_teeth": zg,
        "stages": stages,
        "module_mm": module,
        "ratio": ratio,
        "ratio_note": format!("the output gear turns {} the input pinion, ratio times slower", if stages % 2 == 1 { "against" } else { "the same way as" }),
        "centre_distance_mm": centre,
        "shafts_mm": [[0.0, 0.0], [centre, 0.0]],
        "stack_height_mm": round(height),
        "axial_gap_mm": round(gap),
        "assembly_note": format!("the compound gears turn freely on two {shaft} mm shafts, alternating between them; the input pinion is on the first shaft's axis and the output gear on the {} one's", if stages % 2 == 1 { "second" } else { "first" }),
        "pinion": pinion.describe(),
        "fit": fit.describe(),
    });
    if let Some(dp) = diametral_pitch(p) {
        out["diametral_pitch"] = json!(dp);
    }
    if fit.name == "print" {
        warn(&mut out, print_notes(module, gear(zp).tooth().map_or(0.0, |t| 2.0 * t.tip.0 * t.tip.1), &ctx.printer));
    }
    if frame {
        out["plates"] = json!({"thickness_mm": plate, "apart_mm": round(height + 2.0 * gap), "spacer_holes_mm": 3.4, "note": "the two plates are placements of one part; join them with four spacers of apart_mm"});
    }
    run.finish(&mut out)?;
    Ok(out)
}

fn build_cycloidal(host: &mut dyn Host, p: &Params, ctx: &Context) -> Result<Value, Failure> {
    let fit = ctx.fit(p, 1.0);
    let d = CycloidalDrive { pins: p.int("pins"), pin_circle: p.num("pin_circle_diameter") / 2.0, pin_radius: p.num("pin_diameter") / 2.0, eccentricity: p.num("eccentricity"), lobe_points: 60 };
    d.validate().map_err(refuse)?;
    let e = d.eccentricity;
    // The disc is drawn against pins larger by the gap: it stands clear of the real pins by it.
    let clear = CycloidalDrive { pin_radius: d.pin_radius + fit.backlash, ..d.clone() };
    let lobes = clear.disc_outline().map_err(refuse)?;
    let housing = d.housing_outline(fit.backlash).map_err(refuse)?;
    let (thickness, wall, plate, gap) = (p.num("thickness"), p.num("housing_wall"), p.num("carrier"), axial_gap(&fit));
    let inner = lobes.iter().flat_map(|piece| piece.sample(0.1)).map(|q| q[0].hypot(q[1])).fold(f64::MAX, f64::min);
    // The disc runs on the eccentric's journal, and the journal holds the input bore, which is on
    // the drive's axis: off the journal's centre by the eccentricity.
    let journal = p.num("journal");
    let bore = Bore::of(p, &BORE, &fit);
    // The default bore gives way to none where the journal has no room for it.
    let bore = if !p.given("bore") && (bore.reach() + e + 1.2 > journal / 2.0 || bore.check(&BORE, journal).is_err()) { Bore::NONE } else { bore };
    if bore.is_some() && bore.reach() + e + 1.2 > journal / 2.0 {
        return Err(Failure::Input("bore", format!("is too large for the journal: {:.3} mm from the axis is the most that leaves a wall where the journal is thinnest", journal / 2.0 - e - 1.2)));
    }
    bore.check(&BORE, journal)?;
    // The hole the disc runs on: the journal with the fit's running clearance; or, when the disc is
    // pressed onto a ball bearing on the journal, the bearing's seat, as the cycloidal drive's disc
    // bore is.
    let bearing = p.num("bearing");
    if bearing > 0.0 && bearing <= journal {
        return Err(Failure::Input("bearing", format!("must be 0 (none) or more than the journal's {journal} mm, which is the bearing's bore")));
    }
    let running = if bearing > 0.0 { Bore::round(bearing, fit.seat) } else { Bore::round(journal, fit.running) };
    // The output pins' holes: the pin and twice the eccentricity, midway between the disc's bore
    // and the lobes' valleys.
    let (count, out_pin) = (p.int("output_pins"), p.num("output_pin_diameter"));
    let hole = out_pin + 2.0 * e + fit.clearance;
    let circle = (running.reach() + inner) / 2.0;
    let fits = circle - hole / 2.0 > running.reach() + 1.0 && circle + hole / 2.0 < inner - 1.0 && 2.0 * circle * (PI / f64::from(count)).sin() > hole + 1.0;
    if !fits {
        let why = format!("{count} holes of {hole:.3} mm (output pin + 2 x eccentricity) do not fit between the disc's bore and the lobes: use fewer or thinner pins, a smaller journal or bearing, or a larger pin circle");
        return Err(Failure::Input("output_pins", why));
    }
    let centres: Vec<[f64; 2]> = (0..count).map(|k| polar(circle, 2.0 * PI * f64::from(k) / f64::from(count))).collect();
    let shaft = output_shaft(p);
    let plate_radius = circle + out_pin / 2.0 + 3.0;
    if shaft.reach() > plate_radius {
        return Err(Failure::Input("output_diameter", format!("must be at most {:.3} mm, the output plate's diameter", 2.0 * plate_radius)));
    }
    let tag = format!("{} pins", d.pins);
    let stems = [format!("Reducer housing {tag}"), format!("Reducer disc {tag}"), format!("Reducer eccentric {tag}"), format!("Reducer output {tag}")];
    let mut run = ctx.start(host, &stems, p)?;
    run.progress(0.1, "housing");
    let (housing_index, name) = run.part(&stems[0])?;
    let outer = d.wall_radius(fit.backlash) + wall;
    let mut pieces = vec![Piece::Circle { c: [0.0, 0.0], r: outer }];
    pieces.extend(housing);
    slab(&mut run, &name, &pieces, thickness)?;
    run.print_face(on_base(d.wall_radius(fit.backlash), outer))?;
    run.layers(super::cycloid::housing_grain(ctx));
    let mut bodies = vec![run.body()];
    run.progress(0.35, "disc");
    // The disc is drawn about its own centre, and sits with the eccentric pointing along +X.
    let (disc, name) = run.part(&stems[1])?;
    let mut pieces = lobes;
    pieces.extend(running.outline([0.0, 0.0], 0.0));
    pieces.extend(centres.iter().map(|c| Piece::Circle { c: *c, r: hole / 2.0 }));
    slab(&mut run, &name, &pieces, thickness)?;
    run.print_face(between_holes(count, circle).unwrap_or_else(|| on_base(running.reach(), inner)))?;
    run.layers(super::cycloid::disc_grain(ctx, true, true));
    bodies.push(run.body());
    run.place(disc, Place::shift([e, 0.0, 0.0]));
    run.progress(0.6, "eccentric");
    // The eccentric: a round base under the disc, on the drive's axis, and on it the journal, off
    // the axis by the eccentricity, through the gap and the disc.
    let (eccentric, name) = run.part(&stems[2])?;
    let base_radius = journal / 2.0 + e + 2.0;
    let hole_outline = bore.outline([0.0, 0.0], 0.0);
    let mut base = vec![Piece::Circle { c: [0.0, 0.0], r: base_radius }];
    base.extend(hole_outline.iter().cloned());
    let mut pin = vec![Piece::Circle { c: [e, 0.0], r: journal / 2.0 }];
    pin.extend(hole_outline.iter().cloned());
    bodies.push(plate_with(&mut run, &name, &base, plate, &pin, gap + thickness, "journal")?);
    // It lies on its base, round the input bore (`hole` is the disc's holes' size here).
    run.print_face(on_base(bore_reach(&bore), base_radius))?;
    // The journal stands on the base and the disc pushes it sideways, bending its root across the
    // layers; the input shaft, in a bore through base and journal, carries that push at every
    // height, and the torque with it.
    let push = grain::bend("the journal, pushed sideways by the disc, at its root on the base", grain::Z);
    let mut eccentric_grain = ctx.grain("flat on its base");
    eccentric_grain = if bore.is_some() {
        let g = eccentric_grain
            .load(push.steel(format!("the input shaft in its {} mm bore runs through the base and the journal's full height", round(bore.size))))
            .load(grain::hoop("the bore, pushed by the input shaft", grain::Z));
        // A keyed bore's flats turn the eccentric: against the torque that turns the output, at
        // what a printed shaft of the output's size carries, the ratio times less.
        let depth = plate + gap + thickness;
        match super::keyed_bears(&bore, depth, None) {
            Some(bears) => {
                let times = bears / (super::printed_shaft_takes(output_shaft(p).size) / d.ratio());
                let what = if bore.shape == Shape::D { "the input bore's flat, which the shaft's bears on to turn the eccentric" } else { "the input bore's flats, which the shaft's bear on to turn the eccentric" };
                let how = format!(
                    "{} mm deep, {} times the torque that turns the output with what a printed {} mm output shaft carries along its layers, {} times less (pressed from nothing at a flat's middle to the strength at its edge, σ h² L / 3 a flat; the shaft's shear taken as half the strength)",
                    short(round(depth)),
                    (times * 100.0).floor() / 100.0,
                    round(output_shaft(p).size),
                    round(d.ratio())
                );
                // The numbers in the line itself: a press the right way to its layers is judged
                // strong without them.
                let flat = grain::press(format!("{what}: {how}"), grain::Z);
                // Short, the line says what bears more (#93: it once said the motor's shaft was
                // the limit, which the weak verdict beside it denied).
                let more = match bore.shape {
                    Shape::D | Shape::DoubleD => "a hexagon input bore, or a deeper flat, bears more",
                    _ => "a larger input bore bears more",
                };
                g.load(if times >= 1.0 { flat } else { flat.short(format!("it turns the eccentric with less than the output's torque needs: {more}")) })
            }
            None => g,
        }
    } else {
        eccentric_grain.load(push)
    };
    run.layers(eccentric_grain);
    run.place(eccentric, Place::shift([0.0, 0.0, -gap - plate]));
    run.progress(0.8, "output");
    // The output: a plate over the disc with a hole for each pin, pressed in, and the shaft on it.
    let (output, name) = run.part(&stems[3])?;
    let mut holes = vec![Piece::Circle { c: [0.0, 0.0], r: plate_radius }];
    holes.extend(centres.iter().map(|c| Piece::Circle { c: *c, r: (out_pin + pressed(&fit)) / 2.0 }));
    // The disc pushes each pin at its middle, under the plate; half the pins drive at a time.
    let pins = Pins { centres: &centres, hole: (out_pin + pressed(&fit)) / 2.0, pin: out_pin, over: gap + thickness / 2.0, sharing: f64::from(count) / 2.0, teeth: None };
    let (body, output_info, output_warning) = output_part(&mut run, ctx, p, &fit, &name, &holes, plate, &pins)?;
    bodies.push(body);
    run.place(output, Place::shift([0.0, 0.0, thickness + gap]));
    let n = f64::from(d.pins);
    if p.flag("joints") {
        run.fixed(housing_index);
        run.turns(eccentric);
        // The disc turns on the journal, backwards: pins / (pins - 1) of the eccentric's turn, which
        // leaves it 1 / (pins - 1) of a turn back in the housing. The output turns with the disc.
        run.turns_on(disc, eccentric);
        run.geared(eccentric, disc, n, n - 1.0, false, false);
        run.turns(output);
        run.geared(eccentric, output, 1.0, n - 1.0, false, false);
    }
    let disc_on = if bearing > 0.0 {
        format!("The disc is pressed onto a ball bearing of {bearing} mm outside, on the eccentric's {journal} mm journal")
    } else {
        "The disc runs on the eccentric's journal (a ball bearing between them, Bearing in the disc, lasts longer)".to_string()
    };
    let mut out = json!({
        "bodies": bodies,
        "pins": d.pins,
        "lobes": d.pins - 1,
        "ratio": d.ratio(),
        "ratio_note": "one turn of the eccentric moves the disc back by one lobe: the output turns against the input, ratio times slower",
        "eccentricity_mm": e,
        "pin_circle_diameter_mm": 2.0 * d.pin_circle,
        "housing_outer_diameter_mm": 2.0 * outer,
        "journal_mm": journal,
        "disc_bore_mm": running.size + running.clearance,
        "output": {"pins": count, "pin_diameter_mm": out_pin, "hole_diameter_mm": round(hole), "circle_diameter_mm": round(2.0 * circle), "plate_diameter_mm": round(2.0 * plate_radius)},
        "thickness_mm": thickness,
        "axial_gap_mm": round(gap),
        "assembly_note": format!("every part prints flat. {disc_on}; {count} steel pins of {out_pin} mm, held in the output plate's holes, each run round a hole of the disc. One disc is not balanced: keep the speed low or add a counterweight"),
        "fit": fit.describe(),
    });
    out["output_shaft"] = output_info;
    hardware_up(&mut out);
    warn(&mut out, output_warning);
    if bore.is_some() && bore.shape == Shape::Round {
        warn(&mut out, vec![format!(
            "a round input bore keys nothing: only a set screw or glue turns the eccentric with its {} mm shaft. Most motor shafts have a flat: Bore shape D keys it",
            round(bore.size)
        )]);
    }
    if bearing > 0.0 {
        out["bearing_mm"] = json!(bearing);
    }
    if bore.is_some() {
        out["bore"] = bore.describe();
    }
    run.finish(&mut out)?;
    Ok(out)
}
