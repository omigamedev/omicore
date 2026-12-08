//! Motor mounts (plan, section 6.2, `motor-mount`): a face plate, an L-bracket or a clamp for the
//! motors of section 4.3, each sized from the maker's drawing. A plate and a bracket bolt the
//! motor's face through slots that let it slide towards its gear (m·Δz/2 covers a pinion range),
//! with the screws checked against how deep the drawing lets them go. A clamp holds a can whose
//! face has no holes: a cradle whose walls snap over it, and ties. The motor itself can be shown,
//! as a reference body that is not printed.
//!
//! Plates and brackets print on their base, a bracket's face plate standing: its holes lie flat, so
//! they are teardrops, their tops cut flat as low as the printer's longest bridge allows, and its
//! slots rise up the face, across its pair of screws as a plate's run across them.

use super::{end_flanges, extrude, finish_part, grid_field, material_notes, mm, note, readme, reference_field, round, settings, strap_slots, xz, yz, Base, Op};
use crate::grid::Grid;
use crate::layers::{self, GRAVITY, GUSSET_REACH, KNOCK};
use crate::model::{Place, Run};
use crate::motors::{self, Face, Kind, Motor, Thread};
use crate::outline::{Outline, Piece, P};
use crate::schema::{above, choice, flag, num, opt, Entry, Opt, Params, When};
use crate::settings::Printer;
use crate::shapes::{circle, cradle, rect, rounded, slot, teardrop, triangle, upright_slot, upright_top, Measured};
use crate::sketch::Plane;
use crate::{Failure, Host};
use omicore::grain;
use serde_json::{json, Value};
use std::f64::consts::FRAC_PI_2;

/// A motor's density, g/cm³, over its body's cylinder: a bound. An RS-540 is about 3.1 over
/// Ø36 × 50, an RS-775 about 3.6. // proposal: from the makers' weights
const MOTOR_DENSITY: f64 = 4.0;

/// A motor's mass, g, from its body's cylinder ([`MOTOR_DENSITY`]).
fn motor_mass(m: &Motor) -> f64 {
    std::f64::consts::PI / 4.0 * m.diameter * m.diameter * m.length / 1000.0 * MOTOR_DENSITY
}

const MOTORS: [Opt; 19] = [
    opt("n20", "N20 gearmotor").tip("Pololu's micro metal gearmotor: a 12 × 10 gearbox, 2 × M1.6 9.0 apart, a Ø3 D shaft").image("pictures/motor-n20.png"),
    opt("n20-clone", "N20 gearmotor, 7.7 mm clone").tip("An N20 clone whose two M1.6 holes are 7.7 apart").image("pictures/motor-n20-clone.png"),
    opt("130", "130 can").tip("Mabuchi FA-130: Ø20.1 with flats, no holes in its face, so a clamp holds it").image("pictures/motor-130.png"),
    opt("180", "180 can").tip("Mabuchi FK-180SH: 2 × M2 12.4 apart, 2.0 deep at most").image("pictures/motor-180.png"),
    opt("280", "280 can").tip("Mabuchi RE-280RA: Ø24.2, its face holes untapped, so a clamp holds it").image("pictures/motor-280.png"),
    opt("380", "380 can").tip("Mabuchi RS-380SH: Ø27.7, 2 × M2.6 16 apart, 4.0 deep at most").image("pictures/motor-380.png"),
    opt("445", "445 can").tip("Mabuchi RS-445PA: 2 × M3 21 apart, 4.0 deep at most").image("pictures/motor-445.png"),
    opt("540", "540 can").tip("Mabuchi RS-540: Ø35.8, 2 × M3 25 apart, 5.0 deep at most, a Ø13 boss and vents in its face").image("pictures/motor-540.png"),
    opt("550", "550 can").tip("Mabuchi RS-550: 2 × M3 25 apart, 4.0 deep at most").image("pictures/motor-550.png"),
    opt("775", "775 can").tip("Mabuchi RS-775: Ø42 (47 with its shield), 2 × M4 29 apart, 5.0 deep at most").image("pictures/motor-775.png"),
    opt("25d", "Pololu 25D gearmotor").tip("2 × M3 17 apart on its Ø25 gearbox, 6 deep at most, a Ø4 D shaft").image("pictures/motor-25d.png"),
    opt("37d", "Pololu 37D gearmotor").tip("6 × M3 on Ø31, only 3 deep, its Ø6 D shaft 7 off the gearbox's centre").image("pictures/motor-37d.png"),
    opt("tt", "TT gearmotor").tip("The yellow 70 × 22 × 18.6 gearmotor, bolted through its gearbox by two M3 screws: a cradle holds it").image("pictures/motor-tt.png"),
    opt("3650", "Brushless 540 (3650)").tip("A 1/10 inrunner, Ø36: 2 × M3 25 apart, as a 540 can").image("pictures/motor-3650.png"),
    opt("2845", "Brushless 2845").tip("A 1/12 to 1/14 inrunner, Ø28: M3 at 16 and 19").image("pictures/motor-2845.png"),
    opt("4274", "Brushless 42 mm (4274)").tip("A 1/8 inrunner, Ø42: M4 25.4 apart").image("pictures/motor-4274.png"),
    opt("2212", "Outrunner 22xx").tip("A 22 mm outrunner bolted by its back: M3 cross 16 × 19").image("pictures/motor-2212.png"),
    opt("2830", "Outrunner 28xx").tip("A 28 to 35 mm outrunner: M3 cross 19 × 25").image("pictures/motor-2830.png"),
    opt("custom", "Custom").tip("Your own motor: its diameter and length, two tapped holes, its boss and how deep its screws may go").image("pictures/motor-custom.png"),
];

const STYLES: [Opt; 3] = [
    opt("plate", "Face plate").tip("A flat plate the motor's face bolts to, its shaft through it, with grid holes round it").image("pictures/mount-plate.png"),
    opt("bracket", "L-bracket").tip("A face plate standing on a base with grid holes and two 45° gussets: the motor lies along X over the base and slides up the face towards its gear").image("pictures/mount-bracket.png"),
    opt("clamp", "Clamp").tip("A cradle whose walls snap over the motor's body, and slots for cable ties: for cans with no face holes, N20s and TTs").image("pictures/mount-clamp.png"),
];

const THREADS: [Opt; 6] = [opt("m1.6", "M1.6"), opt("m2", "M2"), opt("m2.5", "M2.5"), opt("m2.6", "M2.6"), opt("m3", "M3"), opt("m4", "M4")];

pub fn entry() -> Entry {
    let custom = || When::Is("motor", "custom");
    let faced = || When::NoneOf("style", &["clamp"]);
    let fields = vec![
        choice("motor", "Motor", "540", &MOTORS).help("The motor, as its maker draws it: its face holes, its boss, and how deep its screws may go").link(readme::MOTORS).section("Motor"),
        above("motor_diameter", "Body Ø (mm)", 36.0, 0.0, 200.0).help("Your motor's largest diameter, in mm").when(custom()),
        above("motor_length", "Body length (mm)", 50.0, 0.0, 300.0).help("Your motor's length behind its face, in mm").when(custom()),
        num("hole_spacing", "Face holes apart (mm, 0 = none)", 25.0, 0.0, 200.0).help("How far apart its two tapped face holes are, centre to centre, in mm. 0: none, so a clamp holds it").when(custom()),
        choice("thread", "Thread", "m3", &THREADS).help("The thread of its face holes").when(custom()),
        num("boss", "Boss Ø (mm, 0 = none)", 13.0, 0.0, 100.0).help("The diameter of the bearing boss round its shaft, in mm: the mount's relief is 0.6 larger. 0: a flat face, no boss, and the relief 0.6 larger than the shaft").when(custom()),
        above("shaft", "Shaft Ø (mm)", 3.175, 0.0, 30.0).help("Its shaft's diameter, in mm").when(custom()),
        num("screw_depth", "Screw depth (mm, 0 = unknown)", 5.0, 0.0, 50.0).help("How deep a screw may go into its face, as its drawing says (\"usable screw length\"), in mm. 0 if the drawing does not say").when(custom()),
        choice("style", "Mount", "plate", &STYLES).help("How the motor is held: by its face, on a plate or a bracket, or round its body in a clamp").link(readme::MOTORS).section("Mount"),
        num("thickness", "Plate thickness (mm)", 4.0, 2.0, 10.0)
            .help("The face plate's thickness, in mm: the screws pass through it, so a thicker plate takes longer screws. 3 to 5 is usual")
            .link(readme::SCREWS)
            .when(faced()),
        num("slot", "Mesh slot (mm, 0 = the longest that fits, up to 4 mm)", 0.0, 0.0, 20.0)
            .help("How far the motor slides towards its gear, in mm: m·Δz/2 covers a pinion range, 3 for module 0.6 and 15 to 25 teeth. 0 = the longest that fits, up to 4 mm: as far as each screw's slot keeps a wall round it. A longer slot you give is refused, naming the longest")
            .link(readme::SCREWS)
            .when(faced()),
        num("screw_length", "Screw length (mm, 0 = longest that fits)", 0.0, 0.0, 60.0)
            .help("The screws you have, under the head, in mm: checked against how deep the motor's drawing lets them go. 0 picks the longest sold that fits")
            .link(readme::SCREWS)
            .when(faced()),
        flag("vents", "Keep the vents clear", true).help("Widens the boss relief to the screws so the vents in a 540, 550 or 775's face stay open").when(faced()),
        num("lips", "Snap lips (°, -1 = auto)", -1.0, -1.0, 45.0)
            .help("How far the cradle's walls wrap over the motor, in degrees above its middle. -1: the steepest up to 20 whose walls, 1.6 mm or more, take the motor snapping in and its knock: 20 in PETG and nylon, less in PLA, ABS, ASA and PC. 0: no lips, the cable tie alone. It is their overhang, so it stays within the printer's limit")
            .when(When::Is("style", "clamp")),
        grid_field("Mounting"),
        reference_field("Show the motor", "Adds the motor as a body of its own, where it goes: a reference, not printed. Clear it to make the mount alone"),
    ];
    super::entry("motor-mount", "Motor mount", "Motor", fields)
}

fn thread_of(key: &str) -> Thread {
    match key {
        "m1.6" => motors::M1_6,
        "m2" => motors::M2,
        "m2.5" => motors::M2_5,
        "m2.6" => motors::M2_6,
        "m4" => motors::M4,
        _ => motors::M3,
    }
}

/// What a face plate cuts for a motor's face, about the face's centre: the holes' centres and
/// radius, and the boss relief's centre and radius (as drawn).
#[derive(Clone, Debug, PartialEq)]
struct FaceCut {
    holes: Vec<P>,
    hole_r: f64,
    relief: P,
    relief_r: f64,
}

/// The relief clears the boss, or the shaft on a face with none (a custom motor's boss of 0), by
/// 0.6 across.
fn face_cut(m: &Motor, printer: &Printer, vents: bool) -> FaceCut {
    let hole_r = (m.thread.clearance + printer.hole_comp) / 2.0;
    let mut relief_r = (m.boss.0.max(m.shaft.0) + 0.6 + printer.hole_comp) / 2.0;
    if vents && m.vents {
        relief_r = relief_r.max(m.hole_reach() - hole_r - 1.5);
    }
    FaceCut { holes: m.holes(), hole_r, relief: [0.0, m.offset], relief_r }
}

/// What a face plate cuts through itself for the motor's face, as drawn: each screw's hole and the
/// boss relief, about the face's centre, slotted `slot_len` along +X.
fn plate_openings(cut: &FaceCut, slot_len: f64) -> Vec<Outline> {
    let mut out: Vec<Outline> = cut.holes.iter().map(|&h| slot(h, cut.hole_r, slot_len)).collect();
    out.push(slot(cut.relief, cut.relief_r, slot_len));
    out
}

/// The height of a bracket's motor axis above its base, `t` thick: the motor clears the base by 1.
fn bracket_axis(m: &Motor, t: f64) -> f64 {
    t + 1.0 + m.diameter / 2.0
}

/// What a bracket's standing face cuts through itself for the motor's face, as drawn on the face
/// (u along Y, v up from the base, the motor's axis `axis` up): each screw's hole and the boss
/// relief, teardrops slotted `slot_len` up, their tops cut flat as low as the printer's longest
/// bridge allows. The motor's face is turned as it lies (its x down), so its pair of screws lies
/// along Y and the slots rise across it, as a plate's run across it.
fn bracket_openings(cut: &FaceCut, axis: f64, slot_len: f64, printer: &Printer) -> Vec<Outline> {
    let on_face = |p: P| [p[1], axis - p[0]];
    let mut out: Vec<Outline> = cut.holes.iter().map(|&h| upright_slot(on_face(h), cut.hole_r, slot_len, printer.bridge)).collect();
    out.push(upright_slot(on_face(cut.relief), cut.relief_r, slot_len, printer.bridge));
    out
}

/// The thinnest wall a face leaves between the openings it cuts: between each screw's slot and the
/// boss relief, and between the screws' slots.
fn thinnest_web(openings: &[Outline]) -> f64 {
    let measured: Vec<Measured> = openings.iter().map(|o| Measured::of(o)).collect();
    let mut thinnest = f64::INFINITY;
    for (i, a) in measured.iter().enumerate() {
        for b in &measured[i + 1..] {
            // Two openings whose boxes lie further apart than the thinnest wall found leave more.
            if a.apart(b) < thinnest {
                thinnest = thinnest.min(a.gap(b));
            }
        }
    }
    thinnest
}

/// The thinnest wall a face may leave round a screw's slot: one printed line, so the slot stays
/// closed and narrower than the screw's head, which bears on the face all round it.
fn least_web(printer: &Printer) -> f64 {
    printer.min_feature()
}

/// The longest mesh slot, up to `asked`, whose openings (`openings` of the slot's length) keep the
/// least web between them: `asked` when it does, a shorter one to a tenth of a millimetre below it,
/// none when even round holes would not.
fn longest_slot(openings: impl Fn(f64) -> Vec<Outline>, web: f64, asked: f64) -> Option<f64> {
    let fits = |l: f64| thinnest_web(&openings(l)) + 1e-9 >= web;
    if fits(asked) {
        return Some(asked);
    }
    if !fits(0.0) {
        return None;
    }
    let (mut short, mut long) = (0.0, asked);
    for _ in 0..16 {
        let mid = (short + long) / 2.0;
        if fits(mid) {
            short = mid;
        } else {
            long = mid;
        }
    }
    Some((short * 10.0 + 1e-9).floor() / 10.0)
}

/// The mesh slot the form's 0 asks for: the longest that fits, up to this. // proposal: the form's
/// default before it asked for the longest
const AUTO_SLOT: f64 = 4.0;

/// The mesh slot a face is cut with, on a plate or on a bracket `t` thick (`bracket`), whose
/// teardrops rise higher: for `asked` 0, the longest up to [`AUTO_SLOT`] that keeps each screw's
/// seat; else `asked`, refused when it is so long that a screw's slot runs into the boss relief or
/// another screw's, leaving its head no wall to bear on, naming the longest that keeps them apart.
/// A face whose holes lie that close to the relief even as round holes is refused by its style
/// when a plate would take them, else by its motor (or a custom motor's boss).
fn mesh_slot(m: &Motor, printer: &Printer, cut: &FaceCut, asked: f64, bracket: Option<f64>) -> Result<f64, Failure> {
    let web = least_web(printer);
    let up_to = if asked > 0.0 { asked } else { AUTO_SLOT };
    let found = match bracket {
        Some(t) => longest_slot(|l| bracket_openings(cut, bracket_axis(m, t), l, printer), web, up_to),
        None => longest_slot(|l| plate_openings(cut, l), web, up_to),
    };
    match found {
        Some(l) if asked <= 0.0 => Ok(l),
        Some(l) if l + 1e-9 >= asked => Ok(asked),
        Some(l) => Err(Failure::Input(
            "slot",
            format!("is {} mm: slotted that far, the screw holes of the {} would run into its boss relief or one another, leaving the screws' heads no seat; {} mm at most", mm(asked), m.name, mm(l)),
        )),
        None if bracket.is_some() && longest_slot(|l| plate_openings(cut, l), web, 0.0).is_some() => Err(Failure::Input(
            "style",
            format!("the screw holes of the {} lie so close to its boss relief that a bracket's teardrops would leave them less than one printed line ({} mm) of wall: choose the plate", m.name, mm(round(web))),
        )),
        None if m.key == "custom" => Err(Failure::Input("boss", format!("is {} mm: its relief would leave the face's screw holes less than one printed line ({} mm) of wall", mm(m.boss.0), mm(round(web))))),
        None => Err(Failure::Input(
            "motor",
            format!("the screw holes of the {} lie so close to its boss that the relief would leave them less than one printed line ({} mm) of wall with this printer's hole compensation", m.name, mm(round(web))),
        )),
    }
}

pub fn build(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let s = settings(host)?;
    let printer = &s.printer;
    let m = match p.choice("motor") {
        "custom" => {
            let (d, spacing, boss) = (p.num("motor_diameter"), p.num("hole_spacing"), p.num("boss"));
            if spacing > 0.0 && spacing / 2.0 + 2.0 > d / 2.0 + 10.0 {
                return Err(Failure::Input("hole_spacing", format!("is {} mm, far outside the motor's {} mm body", mm(spacing), mm(d))));
            }
            if boss >= spacing && spacing > 0.0 {
                return Err(Failure::Input("boss", format!("is {} mm across, as wide as the holes are apart", mm(boss))));
            }
            let mut m = motors::custom(d, p.num("motor_length"), spacing, thread_of(p.choice("thread")), boss, p.num("shaft"), p.num("screw_depth"));
            // A boss of 0 is a flat face: no boss, so none stands on the reference body either.
            if boss <= 0.0 {
                m.boss = (0.0, 0.0);
            }
            m
        }
        key => motors::motor(key).ok_or_else(|| Failure::Input("motor", "is not a motor this mount knows".into()))?,
    };
    let style = p.choice("style");
    match style {
        "plate" | "bracket" if !m.bolts() => {
            let why = if m.kind == Kind::Tt { "is bolted through its gearbox, so the clamp holds it" } else { "has no tapped holes in its face to bolt to: choose the clamp" };
            return Err(Failure::Input("style", format!("the {} {why}", m.name)));
        }
        "clamp" if m.kind == Kind::Outrunner => return Err(Failure::Input("style", format!("an outrunner's bell turns: the {} is bolted by its back, on a plate or a bracket", m.name))),
        _ => {}
    }
    let grid = Grid::of(p.choice("grid"), s.scale);
    let grid_name = p.choice("grid");
    let show = p.flag("reference");
    let mut out = json!({"motor": m.name, "style": style});
    let made = match style {
        "clamp" if m.kind == Kind::Tt => tt_cradle(host, &m, printer, grid, show, &mut out)?,
        "clamp" => {
            let lips = p.num("lips");
            let r = (m.diameter + cradle_room(printer)) / 2.0;
            let lips = if lips < 0.0 { ClampLips::automatic(&m, r, clamp_length(&m), printer) } else { lips };
            if lips > printer.overhang + 1e-9 {
                return Err(Failure::Input("lips", format!("is {}°, steeper than the printer's overhang limit ({}°): the lips would need support", mm(lips), mm(round(printer.overhang)))));
            }
            clamp(host, &m, printer, grid, show, lips, &mut out)?
        }
        _ => {
            let t = p.num("thickness");
            let length = p.num("screw_length");
            let screws = motors::screws(&m, t, length).map_err(|why| Failure::Input(if length > 0.0 { "screw_length" } else { "thickness" }, why))?;
            let cut = face_cut(&m, printer, p.flag("vents"));
            let asked = p.num("slot");
            let slot_len = mesh_slot(&m, printer, &cut, asked, (style == "bracket").then_some(t))?;
            let hardware = vec![format!("{} × {} socket or pan head screw", m.holes().len(), screws.name())];
            let mut faced = json!({
                "plate_mm": t,
                "screws": {"screw": screws.name(), "reaches_in_mm": round(screws.engagement), "drawing_allows_mm": screws.limit.map(round), "least_mm": round(motors::least_engagement(m.thread))},
                // The slot used: the one given, or the longest that fits up to 4 mm.
                "slot": {"mm": round(slot_len), "longest_that_fits": asked <= 0.0, "pinions_covered": {"module 0.6": round(motors::pinion_range(slot_len, 0.6)), "32P (m 0.794)": round(motors::pinion_range(slot_len, 0.794)), "48P (m 0.529)": round(motors::pinion_range(slot_len, 0.529)), "module 1": round(motors::pinion_range(slot_len, 1.0))}},
                "relief_mm": round(2.0 * cut.relief_r),
                "hardware": hardware,
            });
            if screws.limit.is_none() {
                note(&mut faced, "notes", vec![format!("the {}'s drawing gives no screw depth: the screws reach {} mm in; keep them short", m.name, mm(round(screws.engagement)))]);
            }
            if let Value::Object(extra) = faced {
                out.as_object_mut().unwrap().extend(extra);
            }
            if style == "plate" {
                plate(host, &m, printer, &cut, t, slot_len, grid, show, &mut out)?
            } else {
                bracket(host, &m, printer, &cut, t, slot_len, grid, show, &mut out)?
            }
        }
    };
    if let Some(g) = grid {
        out["grid"] = g.describe(grid_name, printer.hole_comp);
    }
    note(&mut out, "notes", material_notes(printer, true));
    out["print"] = json!({"face": made, "material": printer.material});
    Ok(out)
}

/// The grid's holes round a keep-out rectangle `keep` (its centre and half-size): a lattice one
/// pitch apart about the rectangle's centre, its outermost ring just clear of it, and the plate it
/// sits in (half-size). Holes inside the keep-out are left out.
fn ring(g: &Grid, hole: f64, centre: P, keep: [f64; 2]) -> (Vec<P>, [f64; 2]) {
    let edge = hole / 2.0 + 2.0;
    // Enough points that the outermost lie past the keep-out on both sides.
    let count = |half: f64| (2.0 * half / g.pitch + 1e-9).floor() as usize + 2;
    let (nx, ny) = (count(keep[0]), count(keep[1]));
    let (xs, ys) = (g.row(nx), g.row(ny));
    let mut holes = Vec::new();
    for &y in &ys {
        for &x in &xs {
            if x.abs() > keep[0] + 1e-9 || y.abs() > keep[1] + 1e-9 {
                holes.push([round(centre[0] + x), round(y + centre[1])]);
            }
        }
    }
    let half = [xs[nx - 1] + edge, ys[ny - 1] + edge];
    (holes, half)
}

/// A face plate on XY: the motor's face against its underside, its shaft up through it, the holes
/// and the relief slotted along +X, and the grid's holes round the motor. Returns the print face.
#[allow(clippy::too_many_arguments)]
fn plate(host: &mut dyn Host, m: &Motor, printer: &Printer, cut: &FaceCut, t: f64, slot_len: f64, grid: Option<Grid>, show: bool, out: &mut Value) -> Result<String, Failure> {
    let d = m.diameter;
    let centre = [slot_len / 2.0, 0.0];
    let (holes, hole, half) = match grid {
        Some(g) => {
            let hole = g.drawn(printer.hole_comp);
            let keep = [(d + slot_len) / 2.0 + hole / 2.0 + 1.0, d / 2.0 + hole / 2.0 + 1.0];
            let (holes, half) = ring(&g, hole, centre, keep);
            (holes, hole, half)
        }
        None => (Vec::new(), 0.0, [(d + slot_len) / 2.0 + 4.0, d / 2.0 + 4.0]),
    };
    let mut pieces = rounded([centre[0] - half[0], -half[1]], [centre[0] + half[0], half[1]], 3.0);
    pieces.extend(plate_openings(cut, slot_len).into_iter().flatten());
    pieces.extend(holes.iter().map(|&c| circle(c, hole / 2.0)));
    let stem = format!("Motor plate {}", short_name(m));
    let mut stems = vec![stem.clone()];
    if show {
        stems.push(reference_name(m));
    }
    let (mut run, preview) = super::start(host, &stems)?;
    let (mount, name) = run.part(&stem)?;
    extrude(&mut run, &name, "plate", Plane::Across(0.0), &pieces, 0.0, t, Op::New)?;
    finish_part(&mut run, &name, &[[centre[0], -half[1], 0.0]], [centre[0], -half[1] + 1.2, 0.0], printer, preview)?;
    // Flat: the motor hangs off it, and its torque and its pinion's pull all lie in its layers.
    run.layers(
        layers::grain(printer, "flat, on the face the motor bolts to")
            .load(grain::press("the plate, between the motor's face and the screws' heads", grain::Z))
            .load(grain::bend("the plate, the motor knocked and its torque carried to the grid's screws", grain::X))
            .load(grain::pull("the webs round the screws' slots, the pinion pulling the motor along them", grain::X)),
    );
    let body = run.body();
    if show {
        reference(&mut run, m, Place::HOME, mount)?;
    }
    out["body"] = json!(body);
    out["size_mm"] = json!([round(2.0 * half[0]), round(2.0 * half[1]), t]);
    out["grid_holes"] = json!(holes.len());
    run.finish(out)?;
    Ok("the plate's underside, against the motor".into())
}

/// An L-bracket: a base on XY with the grid's holes, a face plate standing at x = 0 to `t` across
/// it, the motor lying along X over the base with its face against the plate and its shaft through
/// it, and two 45° gussets. The face's holes lie flat: teardrops slotted up the face, across its
/// pair of screws, so the motor slides up towards its gear ([`bracket_openings`]).
#[allow(clippy::too_many_arguments)]
fn bracket(host: &mut dyn Host, m: &Motor, printer: &Printer, cut: &FaceCut, t: f64, slot_len: f64, grid: Option<Grid>, show: bool, out: &mut Value) -> Result<String, Failure> {
    let d = m.diameter;
    let gusset_t = 3.0;
    let axis = bracket_axis(m, t);
    let face_half = (d / 2.0 + gusset_t + 1.0).max(m.hole_reach() + cut.hole_r + 2.0) + 2.0;
    let (y0, y1) = (-face_half, face_half);
    // How high an opening about the motor's face point `c` reaches, at the top of its slot.
    let top_of = |c: P, r: f64| axis - c[0] + slot_len + upright_top(r, printer.bridge);
    let face_top = cut.holes.iter().map(|&h| top_of(h, cut.hole_r) + 2.0).fold(axis + d / 2.0 + 1.0, f64::max).max(top_of(cut.relief, cut.relief_r) + 2.0);
    // The face's holes and relief, seen along X: u along Y, v up; the motor's X turned to −Z.
    let mut face = vec![rect([y0, 0.0], [y1, face_top])];
    face.extend(bracket_openings(cut, axis, slot_len, printer).into_iter().flatten());
    let length = (0.6 * m.length).max(20.0);
    let gusset = (0.7 * length).min(0.7 * (face_top - t)).clamp(4.0, 15.0);
    // The face stands: the motor knocked bends it off the base across its layers, along X at its
    // axis's height, or up or down, hanging half its length off the face. The gussets brace its
    // root; above them the face alone carries what reaches it. Its torque and its pinion's pull lie
    // in its plane. Its width is taken less every opening across it at each height.
    let material = printer.material.as_str();
    let weight = motor_mass(m) / 1000.0 * KNOCK * GRAVITY;
    let screws: Vec<f64> = cut.holes.iter().map(|h| axis - h[0]).collect();
    let net = |z: f64| -> f64 {
        let relief = {
            let dz = z - (axis - cut.relief[0]);
            2.0 * (cut.relief_r * cut.relief_r - dz * dz).max(0.0).sqrt()
        };
        let slots = screws.iter().filter(|&&s| z > s - cut.hole_r && z < s + slot_len + 1.5 * cut.hole_r).count() as f64 * 2.0 * cut.hole_r;
        (y1 - y0) - relief - slots
    };
    let hanging = weight * m.length / 2.0;
    let standing = face_top - t;
    // The face alone over gussets `rise` up it; a screw over them brings the hanging motor's moment
    // above them.
    let above = |rise: f64| -> f64 {
        if rise >= standing - 1e-9 {
            return 0.0;
        }
        let reaches = if screws.iter().any(|&s| s + slot_len > t + rise) { hanging } else { 0.0 };
        6.0 * (weight * (axis - t - rise).max(0.0)).max(reaches) / (net(t + rise) * t * t)
    };
    // The gussets rise up the face to within GUSSET_REACH of its thickness of its top
    // (OmiChassis' brackets' rule), or higher, by half millimetres, until the face over them
    // carries what reaches it, up to its top; along the base they reach as far as before, clear of
    // the grid's holes.
    let rule = gusset.max(standing - GUSSET_REACH * t).min(standing);
    let holds = layers::across(material).unwrap_or(f64::INFINITY);
    let rise = (0..).map(|k| (rule + 0.5 * f64::from(k)).min(standing)).find(|&r| r >= standing - 1e-9 || above(r) <= holds).unwrap_or(standing);
    let root = layers::braced_stress(weight * (axis - t).max(0.0).max(m.length / 2.0), net(t), t, gusset_t, gusset);
    let above = above(rise);
    let (holes, hole) = match grid {
        Some(g) => {
            let hole = g.drawn(printer.hole_comp);
            let size = [length, y1 - y0];
            let centre = [-length / 2.0, (y0 + y1) / 2.0];
            let holes: Vec<P> = g.holes(size, hole / 2.0 + 2.0).into_iter().map(|h| [round(h[0] + centre[0]), round(h[1] + centre[1])]).filter(|h| h[0] < -gusset - hole / 2.0 - 1.0).collect();
            (holes, hole)
        }
        None => (Vec::new(), 0.0),
    };
    let mut base = vec![rect([-length, y0], [t, y1])];
    base.extend(holes.iter().map(|&c| circle(c, hole / 2.0)));
    let stem = format!("Motor bracket {}", short_name(m));
    let mut stems = vec![stem.clone()];
    if show {
        stems.push(reference_name(m));
    }
    let (mut run, preview) = super::start(host, &stems)?;
    let (mount, name) = run.part(&stem)?;
    extrude(&mut run, &name, "base", Plane::Across(0.0), &base, 0.0, t, Op::New)?;
    extrude(&mut run, &name, "face", yz(), &face, 0.0, t, Op::Join)?;
    let web = |run: &mut Run, what: &str, y: f64| -> Result<(), Failure> {
        extrude(run, &name, what, xz(y), &[triangle([0.2, t - 0.2], -gusset - 0.2, rise + 0.2)], 0.0, gusset_t, Op::Join)
    };
    web(&mut run, "gusset -Y", y0 + gusset_t)?;
    web(&mut run, "gusset +Y", y1)?;
    let mid = (y0 + y1) / 2.0;
    let edges = [[-length / 2.0, y0, 0.0], [-length / 2.0, y1, 0.0], [-length, mid, 0.0], [t, mid, 0.0]];
    finish_part(&mut run, &name, &edges, [-length + 1.2, mid, 0.0], printer, preview)?;
    let face_load = layers::sized(
        grain::bend("the face, the motor knocked bending it off the base", grain::Z),
        material,
        root.max(above),
        &format!("at its root, braced by two {} mm gussets {} mm up it, and over them, a {} g motor knocked at {KNOCK} g", mm(gusset_t), mm(round(rise)), motor_mass(m).round()),
    );
    // Knocked up, the motor pulls the face up by its screws: the face between the slots and the
    // relief, at the narrowest of the screws' heights, carries it across its layers.
    let between = screws.iter().map(|&s| net(s)).fold(y1 - y0, f64::min);
    let pull = layers::sized(grain::pull("the face between the screws' slots, the motor knocked up", grain::Z), material, weight / (between * t), &format!("on its {} mm between the openings, a {} g motor knocked at {KNOCK} g", mm(round(between)), motor_mass(m).round()));
    run.layers(
        layers::grain(printer, "on its base, the face standing")
            .load(face_load)
            .load(grain::press("the face, between the motor's face and the screws' heads", grain::X))
            .load(pull)
            .load(grain::bend("the base, bolted to the grid", grain::X)),
    );
    let body = run.body();
    if show {
        reference(&mut run, m, Place::about_y(FRAC_PI_2).then(&Place::shift([0.0, 0.0, axis])), mount)?;
    }
    out["body"] = json!(body);
    out["axis_height_mm"] = json!(round(axis));
    out["gussets_mm"] = json!({"along_base": round(gusset), "up_face": round(rise)});
    out["size_mm"] = json!([round(length + t), round(y1 - y0), round(face_top)]);
    out["grid_holes"] = json!(holes.len());
    out["mesh_direction"] = json!("+Z: the motor slides up the face's slots, across its screws, towards its gear");
    run.finish(out)?;
    Ok("the base, the face plate standing".into())
}

/// The room a cradle leaves round a body, on its diameter: a sliding fit and the hole compensation.
fn cradle_room(printer: &Printer) -> f64 {
    printer.fit_sliding + printer.hole_comp
}

/// A gearmotor's box gearbox, when it has one: its width, height and length from the face (the
/// N20's, 12 × 10 × 9 in Pololu's drawing, as long for every ratio but 1000:1). The can behind it
/// is as wide as it is, but round, with flats 10 apart.
fn box_gearbox(m: &Motor) -> Option<[f64; 3]> {
    m.key.starts_with("n20").then_some([12.0, 10.0, 9.0])
}

/// The room left between a clamp's cradle and a gearbox standing past it. // proposal
const GEARBOX_ROOM: f64 = 0.5;

/// A clamp: a cradle block whose walls snap over the motor's body (it lies along X), on a base with
/// slots either side for a cable tie round it, and the grid's holes in its ends. A gearmotor with
/// a box gearbox (an N20) lies with its can in the cradle, no longer than the can, and its gearbox
/// past the block's +X end: the box's corners would not go in a round cradle.
fn clamp(host: &mut dyn Host, m: &Motor, printer: &Printer, grid: Option<Grid>, show: bool, lips: f64, out: &mut Value) -> Result<String, Failure> {
    let r = (m.diameter + cradle_room(printer)) / 2.0;
    let foot = 3.0;
    let gearbox = box_gearbox(m);
    let long = clamp_length(m);
    let lip = ClampLips::plan(m, r, long, lips, printer);
    let wall = lip.wall;
    let axis = foot + r;
    let top = axis + r * lips.to_radians().sin() + 1.2;
    let half_w = r + wall;
    // The base, its tie's slots and the grid's holes are laid out from the block's full width,
    // [`CLAMP_WALL`] round the cradle, whatever its walls come to: a thinner wall leaves them where
    // they were.
    let (slots, reach_y) = strap_slots(&[0.0], r + CLAMP_WALL, 4.0);
    let mut base = Base { half: [long / 2.0 + 4.0, reach_y], corner: 3.0, slots, ..Base::default() };
    if let Some(g) = grid {
        let hole = g.drawn(printer.hole_comp);
        let (holes, reach) = end_flanges(&g, [long, 2.0 * (r + CLAMP_WALL)], hole);
        base.holes = holes;
        base.hole = hole;
        base.half[0] = reach;
    }
    let stem = format!("Motor clamp {}", short_name(m));
    let mut stems = vec![stem.clone()];
    if show {
        stems.push(reference_name(m));
    }
    let (mut run, preview) = super::start(host, &stems)?;
    let (mount, name) = run.part(&stem)?;
    extrude(&mut run, &name, "cradle block", Plane::Across(0.0), &[rect([-long / 2.0, -half_w], [long / 2.0, half_w])], 0.0, top, Op::New)?;
    extrude(&mut run, &name, "base", Plane::Across(0.0), &base.outline(), 0.0, foot, Op::Join)?;
    extrude(&mut run, &name, "cradle", yz(), &cradle([0.0, axis], r, lips, top + 1.0), -long / 2.0 - 0.5, long + 1.0, Op::Cut)?;
    finish_part(&mut run, &name, &[[0.0, -base.half[1], 0.0]], [0.0, -half_w + 1.0, 0.0], printer, preview)?;
    run.layers(lip.grain(m, printer));
    let body = run.body();
    if show {
        let place = match gearbox {
            // Turned about its axis so its can's flats lie top and bottom, its round sides under
            // the lips, and its face past the block, the gearbox clear of it.
            Some([_, _, deep]) => Place::about_z(FRAC_PI_2).then(&Place::about_y(FRAC_PI_2)).then(&Place::shift([long / 2.0 + GEARBOX_ROOM + deep, 0.0, axis])),
            None => Place::about_y(FRAC_PI_2).then(&Place::shift([m.length / 2.0, 0.0, axis])),
        };
        reference(&mut run, m, place, mount)?;
    }
    out["body"] = json!(body);
    out["cradle_mm"] = json!({"diameter": round(2.0 * r), "axis_height": round(axis), "lips_deg": lips, "length": round(long), "walls": round(wall)});
    if lip.reach > 0.0 {
        out["lips"] = json!({"reach_mm": round(lip.reach), "walls_mm": round(wall), "strain_pct": shown_pct(lip.strain), "material_takes_pct": lip.takes.map(|t| (100.0 * t * 100.0).floor() / 100.0)});
    }
    if lip.over() {
        let most = ClampLips::steepest(m, r, long, lips, printer);
        note(
            out,
            "notes",
            vec![format!(
                "its lips at {}° strain its walls {}% as the {} snaps in, more than the {}% {} takes across its layers: {}° at most for this motor, or lips of 0° and the cable tie alone",
                mm(lips),
                shown_pct(lip.strain),
                m.name,
                lip.takes.map_or(0.0, |t| (100.0 * t * 100.0).floor() / 100.0),
                printer.material,
                mm(most)
            )],
        );
    }
    out["size_mm"] = json!([round(2.0 * base.half[0]), round(2.0 * base.half[1]), round(top)]);
    out["grid_holes"] = json!(base.holes.len());
    out["hardware"] = json!(["1 × cable tie 4 mm wide round the motor and the base"]);
    if gearbox.is_some() {
        note(out, "notes", vec![format!("the {}'s can goes in the cradle, its flats top and bottom so the lips hold its round sides, and its gearbox past the clamp's +X end", m.name)]);
    }
    run.finish(out)?;
    Ok("the base, the cradle open side up".into())
}

/// How long a clamp is along its motor: half the motor, 10 to 30 mm, and a gearmotor with a box
/// gearbox (an N20) no longer than its can.
fn clamp_length(m: &Motor) -> f64 {
    let long = (0.5 * m.length).clamp(10.0, 30.0);
    match box_gearbox(m) {
        Some([_, _, deep]) => long.min(m.length - deep - 2.0 * GEARBOX_ROOM),
        None => long,
    }
}

/// The steepest a clamp's lips are when left to it, degrees: 20, which PETG's walls take round
/// every motor. Steeper lips hold the motor no better against the tie and strain the walls more.
const CLAMP_LIPS: f64 = 20.0;

/// The thinnest wall that automatic lips leave beside a clamp's motor, mm: four lines of a 0.4 mm
/// nozzle. Shallower lips are the cheaper way to a stiffer clamp; PETG's thinnest at 20° is 1.6.
const CLAMP_WALL_LEAST: f64 = 1.6;

/// The thickest wall a clamp's cradle has beside the motor's middle. // proposal: the clamp's
/// wall before its lips' strain was worked out
const CLAMP_WALL: f64 = 2.4;

/// A clamp's walls, worked out for its lips: they stand across the layers and flex as the motor
/// snaps in, once, at assembly ([`layers::snap_once`], times what the material keeps across its
/// layers), and the motor knocked sideways bends them at their roots across the layers. The wall
/// beside the motor's middle is the thickest, from [`CLAMP_WALL`] down by tenths to two printed
/// lines: the thickest whose lips' strain ([`layers::standing_lip_strain`]) the material takes and
/// which carries the knock too; a thinner wall bends further for the same strain, but carries less.
/// [`CLAMP_WALL`] when none does both, or in TPU.
struct ClampLips {
    wall: f64,
    /// How far the motor pushes each lip out going in, and the strain that puts at their roots.
    reach: f64,
    strain: f64,
    /// The strain the material takes across its layers, once; none in TPU.
    takes: Option<f64>,
    /// The stress the knock puts across the layers where the walls bend most, MPa.
    knock: f64,
}

impl ClampLips {
    /// The lips of a clamp `long` along the motor, its cradle `r` in radius.
    fn plan(m: &Motor, r: f64, long: f64, lips: f64, printer: &Printer) -> ClampLips {
        let reach = layers::lip_reach(m.diameter, (m.diameter + printer.fit_sliding) / 2.0, lips);
        let takes = grain::across(&printer.material).map(|(share, _)| layers::snap_once(&printer.material) * share);
        let holds = layers::across(&printer.material);
        let strain = |wall: f64| layers::standing_lip_strain(r, wall, lips, reach);
        let carries = |wall: f64| holds.is_none_or(|h| knock_stress(m, r, wall, long) <= h + 1e-9);
        let least = printer.min_wall();
        let wall = match takes {
            Some(takes) => (0..)
                .map(|k| round(CLAMP_WALL - 0.1 * f64::from(k)))
                .take_while(|&w| w + 1e-9 >= least)
                .find(|&w| strain(w) <= takes + 1e-12 && carries(w))
                .unwrap_or(CLAMP_WALL),
            None => CLAMP_WALL,
        };
        ClampLips { wall, reach, strain: strain(wall), takes, knock: knock_stress(m, r, wall, long) }
    }

    /// Lips left to the clamp: the steepest, in whole degrees up to [`CLAMP_LIPS`] and the
    /// printer's overhang, whose walls take the motor snapping in and carry its knock while
    /// [`CLAMP_WALL_LEAST`] thick or more; else the steepest that takes the snap and the knock at
    /// all; else [`CLAMP_LIPS`], whose walls the reply says are weak.
    fn automatic(m: &Motor, r: f64, long: f64, printer: &Printer) -> f64 {
        let top = CLAMP_LIPS.min(printer.overhang).floor();
        let holds = layers::across(&printer.material);
        let good = |lips: f64, least: f64| {
            let lip = ClampLips::plan(m, r, long, lips, printer);
            !lip.over() && holds.is_none_or(|h| lip.knock <= h + 1e-9) && lip.wall + 1e-9 >= least
        };
        let angles: Vec<f64> = (0..=top as u32).rev().map(f64::from).collect();
        [CLAMP_WALL_LEAST, 0.0].iter().find_map(|&least| angles.iter().copied().find(|&a| good(a, least))).unwrap_or(top)
    }

    /// The steepest lips, in whole degrees up to `lips`, that a wall takes snapping over the
    /// motor while carrying the knock: what the reply says when these do not.
    fn steepest(m: &Motor, r: f64, long: f64, lips: f64, printer: &Printer) -> f64 {
        let mut at = lips.floor();
        while at > 0.0 && ClampLips::plan(m, r, long, at, printer).over() {
            at -= 1.0;
        }
        at
    }

    /// Whether its lips strain more than the material takes across its layers.
    fn over(&self) -> bool {
        self.takes.is_some_and(|t| self.strain > t + 1e-12)
    }

    /// The clamp's grain: its lips snapping over the motor; its walls, the motor knocked against
    /// them, at the cradle's section where they bend most; the tie pressing the motor in and
    /// pulling its slots' bars.
    fn grain(&self, m: &Motor, printer: &Printer) -> grain::Grain {
        let material = printer.material.as_str();
        let mut g = layers::grain(printer, "on its base, the cradle open side up");
        if self.reach > 0.0 {
            let lips = grain::snap("the walls' lips, flexed out as the motor snaps in", grain::Z);
            g = g.load(match self.takes {
                Some(takes) if self.strain <= takes + 1e-12 => lips.sized(format!(
                    "{:.2}% strain at their roots, {} mm walls pushed {} mm out once, under the {:.2}% {material} takes across its layers",
                    100.0 * self.strain,
                    mm(self.wall),
                    mm(round(self.reach)),
                    100.0 * takes
                )),
                _ => lips,
            });
        }
        g.load(layers::sized(grain::bend("the walls, the motor knocked against them", grain::Z), material, self.knock, &format!("where they bend most, a {} g motor knocked at {KNOCK} g", motor_mass(m).round())))
            .load(grain::press("the cradle, the motor pressed into it by the tie", grain::Z))
            .load(grain::bend("the tie's slots' outer bars, pulled by the tie", grain::X))
    }
}

/// A strain as the reply gives it, in %: rounded up to a hundredth, so that it is shown above what
/// a material takes exactly when it is.
fn shown_pct(strain: f64) -> f64 {
    (strain * 10000.0 - 1e-9).ceil() / 100.0
}

/// The stress across the layers in a clamp's walls `wall` thick beside a cradle `r` in radius,
/// `long` along the motor, the motor knocked sideways at [`KNOCK`] pushing a wall at its middle's
/// height: the wall below bends most where it is thinnest for its arm, up the cradle's side.
fn knock_stress(m: &Motor, r: f64, wall: f64, long: f64) -> f64 {
    let per_mm = motor_mass(m) / 1000.0 * KNOCK * GRAVITY / long;
    (1..100).map(|i| -r * f64::from(i) / 100.0).map(|z| layers::wall_stress(per_mm, -z, r + wall - (r * r - z * z).sqrt())).fold(0.0, f64::max)
}

/// The car a TT gearmotor drives, kg: a bound, not a measure. A small two- or four-wheel TT car
/// with its pack and board; a heavier car asks thicker walls than the reply gives.
const TT_CAR: f64 = 0.4;

/// A TT cradle's wall: 3 mm, as it was, unless the knock asks for more: the car, [`TT_CAR`], knocked
/// sideways at [`KNOCK`] on this gearmotor's wheel (a kerb, or a landing on its side), pushes the
/// output along its axis at the gearbox's middle `arm` above the base, and bends the two walls the
/// screws tie together off the base across their layers, each `long` along it; to a tenth, up.
/// The gearmotor's own knock is within the car's. Its stress at the walls' root, MPa, with it.
fn tt_wall(arm: f64, long: f64, material: &str) -> (f64, f64) {
    let moment = TT_CAR * KNOCK * GRAVITY * arm / 2.0;
    let stress = |t: f64| 6.0 * moment / (long * t * t);
    let wall = match layers::across(material) {
        Some(holds) if stress(3.0) > holds => ((6.0 * moment / (long * holds)).sqrt() * 10.0 - 1e-9).ceil() / 10.0,
        _ => 3.0,
    };
    (wall, stress(wall))
}

/// A TT gearmotor's cradle: two walls either side of its gearbox, each with the two Ø3 holes 17.6
/// apart its screws go through (pointed teardrops), on a base with the grid's holes.
fn tt_cradle(host: &mut dyn Host, m: &Motor, printer: &Printer, grid: Option<Grid>, show: bool, out: &mut Value) -> Result<String, Failure> {
    let (body_w, body_h) = (m.diameter, m.flats);
    let Face::Pair(apart) = m.face else { return Err(Failure::Input("motor", "has no holes to bolt through".into())) };
    let gap = body_w + cradle_room(printer);
    let (foot, long) = (3.0, 14.0);
    let (wall, stress) = tt_wall(body_h / 2.0, long, &printer.material);
    let low = foot + (body_h - apart) / 2.0;
    let high = low + apart;
    let r = (m.thread.clearance + printer.hole_comp) / 2.0;
    let top = high + r + 3.0;
    let half_w = gap / 2.0 + wall;
    // The base and the grid's holes are laid out from 3 mm walls, wider only for walls that
    // would stand past it.
    let laid = gap / 2.0 + 3.0;
    let mut base = Base { half: [long / 2.0 + 4.0, laid.max(half_w) + 2.0], corner: 3.0, ..Base::default() };
    if let Some(g) = grid {
        let hole = g.drawn(printer.hole_comp);
        let (holes, reach) = end_flanges(&g, [long, 2.0 * laid], hole);
        base.holes = holes;
        base.hole = hole;
        base.half[0] = reach;
    }
    let grip = gap + 2.0 * wall + 2.4 + 1.0;
    let screw = motors::LENGTHS.iter().copied().find(|&l| l >= grip).unwrap_or(40.0);
    let stem = format!("Motor cradle {}", short_name(m));
    let mut stems = vec![stem.clone()];
    if show {
        stems.push(reference_name(m));
    }
    let (mut run, preview) = super::start(host, &stems)?;
    let (mount, name) = run.part(&stem)?;
    let walls = [rect([-long / 2.0, gap / 2.0], [long / 2.0, half_w]), rect([-long / 2.0, -half_w], [long / 2.0, -gap / 2.0])];
    extrude(&mut run, &name, "base", Plane::Across(0.0), &base.outline(), 0.0, foot, Op::New)?;
    extrude(&mut run, &name, "walls", Plane::Across(0.0), &walls, 0.0, top, Op::Join)?;
    let mut holes: Vec<Piece> = teardrop([0.0, low], r, 0.0);
    holes.extend(teardrop([0.0, high], r, 0.0));
    extrude(&mut run, &name, "screw holes", xz(half_w + 0.5), &holes, 0.0, 2.0 * half_w + 1.0, Op::Cut)?;
    finish_part(&mut run, &name, &[[0.0, -base.half[1], 0.0]], [0.0, -half_w + 1.0, 0.0], printer, preview)?;
    let walls = grain::bend("the walls, the wheel knocked and the gearbox's torque bending them off the base", grain::Z);
    let walls = layers::sized(walls, &printer.material, stress, &format!("at their root, {} mm thick, a {} kg car knocked sideways at {KNOCK} g on this gearmotor's wheel", mm(wall), TT_CAR));
    run.layers(
        layers::grain(printer, "on its base, the walls standing")
            .load(walls)
            .load(grain::press("the walls, squeezed on the gearbox by the screws and nuts", grain::Y))
            .load(grain::shear("the walls' holes, the screws carrying the gearbox", grain::Y).steel("2 × M3 screw through the walls and the gearbox"))
            .load(grain::press("the base, on the grid", grain::Z)),
    );
    let body = run.body();
    if show {
        reference(&mut run, m, Place::shift([0.0, 0.0, foot]), mount)?;
    }
    out["body"] = json!(body);
    out["holes_mm"] = json!({"apart": apart, "heights": [round(low), round(high)]});
    out["walls_mm"] = json!(wall);
    out["size_mm"] = json!([round(2.0 * base.half[0]), round(2.0 * base.half[1]), round(top)]);
    out["grid_holes"] = json!(base.holes.len());
    out["hardware"] = json!([format!("2 × M3 × {} screw through the gearbox, with 2 × M3 nut", mm(screw))]);
    out["notes"] = json!(["line the TT's two holes up with the cradle's: their place along its gearbox is not in its drawing"]);
    run.finish(out)?;
    Ok("the base, the walls standing".into())
}

fn short_name(m: &Motor) -> String {
    match m.kind {
        Kind::Can => m.key.to_string(),
        _ => m.name.split(" (").next().unwrap_or(m.name).replace("Pololu ", "").replace(" gearmotor", ""),
    }
}

fn reference_name(m: &Motor) -> String {
    format!("{} motor (reference)", short_name(m))
}

/// The motor as a body of its own: not printed, there to show the fit. Drawn with its face on XY at
/// z = 0, its body below and its shaft up (an outrunner's bell below its back), then placed, and
/// held on part `on`, its mount, so that it goes wherever the mount is moved.
fn reference(run: &mut Run, m: &Motor, place: Place, on: usize) -> Result<(), Failure> {
    let (index, name) = run.part(&reference_name(m))?;
    let cylinder = |run: &mut Run, what: &str, d: f64, z0: f64, z1: f64, at: P, new: bool| -> Result<(), Failure> {
        let mut args = json!({"diameter": round(d), "height": round(z1 - z0), "base": [round(at[0]), round(at[1]), round(z0)], "axis": "Z", "name": format!("{name} {what}")});
        if new {
            args["operation"] = json!("new");
            args["body_name"] = json!(name);
        } else {
            args["operation"] = json!("join");
            args["targets"] = json!([run.body()]);
        }
        run.feature("solid.cylinder", args)?;
        Ok(())
    };
    let shaft_at = [0.0, m.offset];
    match m.kind {
        Kind::Tt => {
            // The gearbox, its holes' line at x = 0 near its motor end, its shaft along Y. // unverified: where the holes lie
            let (w, h, l) = (m.diameter, m.flats, m.length);
            run.feature("solid.box", json!({"length": l, "width": w, "height": h, "corner": [-6.0, -w / 2.0, 0.0], "operation": "new", "name": format!("{name} gearbox"), "body_name": name}))?;
            let shaft = json!({"diameter": m.shaft.0, "height": round(w + 2.0 * m.shaft.1), "base": [round(l - 6.0 - 11.25), round(-w / 2.0 - m.shaft.1), round(h / 2.0)], "axis": "Y", "operation": "join", "targets": [run.body()], "name": format!("{name} shaft")});
            run.feature("solid.cylinder", shaft)?;
        }
        Kind::Outrunner => {
            cylinder(run, "bell", m.diameter, -m.length, -0.5, [0.0, 0.0], true)?;
            cylinder(run, "shaft", m.shaft.0, -m.length - m.shaft.1, -m.length + 0.1, shaft_at, false)?;
        }
        _ => {
            if let Some([w, h, deep]) = box_gearbox(m) {
                // The 12 × 10 gearbox, then its can.
                run.feature("solid.box", json!({"length": w, "width": h, "height": deep, "corner": [-w / 2.0, -h / 2.0, -deep], "operation": "new", "name": format!("{name} gearbox"), "body_name": name}))?;
                cylinder(run, "can", m.diameter, -m.length, -deep + 0.1, [0.0, 0.0], false)?;
            } else {
                cylinder(run, "body", m.diameter, -m.length, 0.0, [0.0, 0.0], true)?;
            }
            if m.boss.1 > 0.0 {
                cylinder(run, "boss", m.boss.0, -0.1, m.boss.1, shaft_at, false)?;
            }
            cylinder(run, "shaft", m.shaft.0, 0.0, m.boss.1 + m.shaft.1, shaft_at, false)?;
        }
    }
    run.place(index, place);
    run.fixed_on(index, on);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pair_of_screws_slides_across_its_line_and_a_cross_only_a_little() {
        let p = Printer::default();
        let web = least_web(&p);
        for m in motors::MOTORS.iter().filter(|m| m.bolts()) {
            let cut = face_cut(m, &p, true);
            let plate = longest_slot(|l| plate_openings(&cut, l), web, 20.0);
            let bracket = longest_slot(|l| bracket_openings(&cut, bracket_axis(m, 4.0), l, &p), web, 20.0);
            // A pair lies across the slots, on a plate and on a bracket's face alike, and takes any
            // length; holes on the slot's line close in on the relief as it grows.
            let want = match m.key {
                "37d" | "4274" => (2.0, if m.key == "4274" { 1.2 } else { 2.0 }),
                "2845" => (0.3, 0.3),
                "2212" => (1.3, 1.3),
                "2830" => (1.8, 1.8),
                _ => (20.0, 20.0),
            };
            assert_eq!((plate, bracket), (Some(want.0), Some(want.1)), "{}", m.key);
        }
        // The RS-540's bracket: its screws 12.5 either side of its relief, 1.5 mm of wall between
        // them however far it slides. They lay on the slot's line, and a 4 mm slot ran the relief
        // into both.
        let rs540 = motors::motor("540").unwrap();
        let cut = face_cut(&rs540, &p, true);
        assert!((thinnest_web(&bracket_openings(&cut, bracket_axis(&rs540, 4.0), 4.0, &p)) - 1.5).abs() < 0.01);
    }

    #[test]
    fn a_ring_of_holes_clears_the_motor() {
        let g = Grid::omi(crate::settings::Scale::DEFAULT);
        let (holes, half) = ring(&g, 5.0, [2.0, 0.0], [22.0, 20.0]);
        // Six columns and six rows (±5, ±15, ±25) about the centre: the outer ring only.
        assert_eq!(holes.len(), 36 - 16);
        assert!(holes.iter().all(|h| (h[0] - 2.0).abs() > 22.0 || h[1].abs() > 20.0));
        assert!((half[0] - (25.0 + 4.5)).abs() < 1e-9 && (half[1] - (25.0 + 4.5)).abs() < 1e-9);
    }

    #[test]
    fn the_face_relief_clears_the_vents_but_not_the_screws() {
        let p = Printer::default();
        let rs540 = motors::motor("540").unwrap();
        let open = face_cut(&rs540, &p, true);
        let shut = face_cut(&rs540, &p, false);
        // Ø13 + 0.6 + 0.2 without vents; with them, out to 1.5 short of the screws' holes.
        assert!((2.0 * shut.relief_r - 13.8).abs() < 1e-9);
        assert!((open.relief_r - (12.5 - 1.8 - 1.5)).abs() < 1e-9);
        // The 37D's relief sits on its offset shaft.
        assert_eq!(face_cut(&motors::motor("37d").unwrap(), &p, true).relief, [0.0, 7.0]);
    }
}
