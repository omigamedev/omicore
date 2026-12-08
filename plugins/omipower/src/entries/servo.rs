//! Servo mounts and horns (plan, section 6.2, `servo-mount`; the visual plan's `servo` card). An
//! ear mount stands the servo between two posts that carry its ears; an L-bracket holds it through
//! a cut-out in a plate, its ears on the plate, with a leg of grid holes. The ears are held by
//! printed pins, or by the servo's own screws in pilot holes. A horn can be printed with the
//! servo's spline (a calibration value opens it, since a printed spline under 6 mm is marginal on a
//! 0.4 mm nozzle), or made as a plate that a bought horn screws to.
//!
//! Every part prints flat: the posts and pins stand up from the base, the ear holes are upright,
//! the bracket's leg stands with pointed teardrop holes, and a horn prints arm down with its spline
//! opening upward.

use super::{extrude, finish_part, grid_field, mm, note, readme, reference_field, round, settings, xz, yz, Op};
use crate::grid::Grid;
use crate::hardware::{pt_hole, Material};
use crate::layers::{self, GRAVITY, GUSSET_REACH, HORN_ARM, KNOCK};
use crate::model::{Place, Run};
use crate::outline::{polygon, Piece, P};
use crate::schema::{choice, num, opt, Entry, Opt, Params, When};
use crate::servos::{self, Servo, Spline};
use crate::settings::{Printer, Scale};
use crate::shapes::{centred, circle, rect, slot, teardrop, triangle};
use crate::sketch::Plane;
use crate::{Failure, Host};
use omicore::grain;
use serde_json::{json, Value};
use std::f64::consts::PI;

/// What a servo's ears carry at stall: the horn's side load, the stall torque over [`HORN_ARM`],
/// pushing the output, and the torque itself, the ears' holes `xe` either side of the case's
/// middle taking it as a couple. Each of `n` holes takes its share of both: N.
fn ear_force(s: &Servo, n: usize) -> f64 {
    let torque = layers::servo_torque(s.key);
    let xe = s.holes[0] / 2.0;
    (torque / HORN_ARM + torque / xe) / n as f64
}

/// The stress across the layers at the roots of the printed pins under the ears, `pin` across:
/// each bends there, pushed by its share of [`ear_force`] half the ear's thickness up. MPa.
fn pins_stress(s: &Servo, pin: f64) -> f64 {
    layers::pin_stress(ear_force(s, s.ear_holes().len()), s.ear_thickness / 2.0, pin)
}

/// The printed pins under the ears, `pin` across, as [`pins_stress`] bends them.
fn pins_load(s: &Servo, pin: f64, material: &str) -> grain::Load {
    let sigma = pins_stress(s, pin);
    let what = grain::bend("the printed pins, the ears pushing on them", grain::Z);
    layers::sized(what, material, sigma, &format!("at their roots, Ø{} pins under the {} servo's stall torque, {} kg·cm, its horn {} mm out", mm(round(pin)), s.key, round(layers::servo_torque(s.key) / layers::GRAVITY / 10.0), mm(HORN_ARM)))
}

const SERVOS: [Opt; 2] = [
    opt("micro", "Micro (9 g, SG90 class)").tip("23.1 × 11.9, its ears 32.2 over with a hole each, 27.9 apart, their underside 15.8 up").image("pictures/servo-micro.png"),
    opt("standard", "Standard (40 × 20)").tip("40.2 × 20.2, four ear holes 49.5 × 10, the output 15 from the nearer pair").image("pictures/servo-standard.png"),
];

const STYLES: [Opt; 2] = [
    opt("posts", "Ear mount").tip("A base with two posts under the servo's ears, a notch in one for its wire").image("pictures/servo-posts.png"),
    opt("bracket", "L-bracket").tip("A plate the servo drops through, its ears on the plate, and a leg of grid holes square to it, with gussets").image("pictures/servo-bracket.png"),
];

const FIXINGS: [Opt; 2] = [
    opt("pins", "Printed pins").tip("Pins under the ears' holes locate the servo; a strap or a drop of glue holds it against pulling"),
    opt("screws", "The servo's screws").tip("Pilot holes for the self-tapping screws that come with the servo"),
];

const HORNS: [Opt; 3] = [
    opt("none", "None").tip("The servo's own horn"),
    opt("printed", "Printed horn").tip("An arm with the servo's spline, printed arm down: calibrate the spline with a test print"),
    opt("adaptor", "Plate for a bought horn").tip("A bar of grid holes that a bought horn screws to, so the servo drives grid parts"),
];

const SPLINES: [Opt; 7] = [
    opt("auto", "The servo's usual"),
    opt("15t", "15T Ø4.0 (feather)"),
    opt("21t", "21T Ø5.0"),
    opt("25t-micro", "25T Ø5.0 (micro)"),
    opt("23t", "23T (JR, KO, Airtronics)"),
    opt("24t", "24T Ø5.76 (Hitec)"),
    opt("25t", "25T Ø6.0 (Futaba)"),
];

pub fn entry() -> Entry {
    let horn = |kind: &'static str| When::Is("horn", kind);
    let fields = vec![
        choice("servo", "Servo", "standard", &SERVOS).help("The servo's class, from its makers' drawings: its case, its ears and its output").link(readme::SERVOS).section("Servo"),
        choice("style", "Mount", "posts", &STYLES).help("How the servo is held: standing between posts under its ears, or through a plate").link(readme::SERVOS).section("Mount"),
        choice("fixing", "Ears held by", "pins", &FIXINGS).help("What goes through the ears' holes: printed pins, or the servo's own screws in pilot holes"),
        num("thickness", "Base thickness (mm)", 3.0, 2.0, 10.0).help("The base's or the bracket plate's thickness, in mm. 3 is usual"),
        choice("horn", "Horn", "none", &HORNS).help("A horn to make with the mount, on the servo's output").link(readme::SERVOS).section("Horn"),
        choice("spline", "Spline", "auto", &SPLINES).help("The output spline the printed horn fits: Futaba 25T, Hitec 24T, JR 23T. The servo's usual: 21T on a micro, 25T on a standard").when(horn("printed")),
        num("spline_fit", "Spline calibration (mm)", 0.1, -0.2, 0.6)
            .help("Added to the spline's diameter, in mm, on top of the printer's hole compensation: print a horn, try it, and raise this if it is too tight. A printed spline under 6 mm is marginal on a 0.4 mm nozzle")
            .when(horn("printed")),
        num("arm", "Arm length (mm, 0 = from the scale)", 0.0, 0.0, 60.0).help("From the output's axis to the last hole, in mm. 0: 15 at 1/10, scaled").when(horn("printed")),
        num("horn_radius", "Bought horn's holes (mm from its axis)", 10.5, 3.0, 30.0)
            .help("How far from the output's axis the two holes of your bought horn are, in mm: the plate's screws go there. Hitec's arms have holes at 7.5, 10.5 and 13.5")
            .when(horn("adaptor")),
        grid_field("Mounting"),
        reference_field("Show the servo", "Adds the servo as a body of its own, where it goes: a reference, not printed"),
    ];
    super::entry("servo-mount", "Servo mount", "Servo", fields)
}

pub fn build(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let s = settings(host)?;
    let printer = &s.printer;
    let servo = servos::servo(p.choice("servo")).ok_or_else(|| Failure::Input("servo", "is not a servo this mount knows".into()))?;
    let t = p.num("thickness");
    let pins = p.choice("fixing") == "pins";
    let pin = servo.hole - printer.fit_sliding;
    if pins && pin < 2.0 * printer.line - 1e-9 {
        return Err(Failure::Input("fixing", format!("a pin for the {}'s Ø{} ear holes would be {} mm across, thinner than two printed lines: use its screws", servo.name, mm(servo.hole), mm(round(pin)))));
    }
    let material = printer.material_kind().unwrap_or(Material::Petg);
    let pilot = pt_hole(servo.screw, material, printer.hole_comp).ok_or_else(|| Failure::Input("fixing", "has no pilot for this screw".into()))?;
    let grid = Grid::of(p.choice("grid"), s.scale);
    let horn = p.choice("horn");
    let spline = match p.choice("spline") {
        "auto" => servos::spline(servo.spline),
        key => servos::spline(key),
    }
    .ok_or_else(|| Failure::Input("spline", "is not a spline this horn knows".into()))?;
    let hub = spline.diameter + 2.0 * 2.4;
    // From the scale, but never inside the hub: the spline is the servo's, whatever the scale.
    let arm = match p.num("arm") {
        x if x > 0.0 => x,
        _ => s.scale.size(15.0, 5.0, 0.5).max(round(hub / 2.0 + 3.0)),
    };
    if horn == "printed" && arm < hub / 2.0 + 2.5 {
        return Err(Failure::Input("arm", format!("is {} mm, inside the horn's hub ({} mm across)", mm(arm), mm(round(hub)))));
    }
    // A printed horn's hub twists across its layers: as thick as the stall torque asks
    // ([`layers::sized_twist`]), by tenths, as far as its arm leaves it room and short of the
    // arm's innermost linkage hole, which keeps its 1.5 mm from the hub: every hole the plain
    // hub leaves stays. Where that is too thin, the twist is short and the reply says so.
    let bore = spline.diameter + printer.hole_comp + p.num("spline_fit");
    let torque = layers::servo_torque(servo.key);
    let holds = layers::twist_holds(&printer.material);
    let room = horn_holes(arm, hub).last().map_or(2.0 * (arm - 2.5), |&inner| 2.0 * (inner - 1.5) - 0.05).min(2.0 * (arm - 2.5));
    let hub = (0..200)
        .map(|k| round(hub + 0.1 * f64::from(k)))
        .take_while(|&d| d <= room + 1e-9)
        .find(|&d| holds.is_none_or(|h| layers::tube_shear(torque, d, bore) <= h))
        .unwrap_or_else(|| hub.max(round((room * 10.0 + 1e-9).floor() / 10.0)));
    let style = p.choice("style");
    let show = p.flag("reference");
    let stem = format!("Servo {} {}", if style == "bracket" { "bracket" } else { "mount" }, servo.key);
    let horn_stem = match horn {
        "printed" => Some(format!("Servo horn {}", spline.key.to_uppercase())),
        "adaptor" => Some("Servo horn plate".to_string()),
        _ => None,
    };
    let mut stems = vec![stem.clone()];
    stems.extend(horn_stem.clone());
    if show {
        stems.push(reference_name(&servo));
    }
    let plate = if horn == "adaptor" { Some(horn_plate(p.num("horn_radius"), grid, s.scale, printer)?) } else { None };
    let (mut run, preview) = super::start(host, &stems)?;
    let (mount, name) = run.part(&stem)?;
    let mut out = json!({"servo": servo.name, "style": style, "fixing": if pins { "printed pins" } else { "the servo's screws" }});
    // Where the servo's case stands: its base's height in the mount's frame.
    let base_z = if style == "bracket" {
        bracket(&mut run, &name, &servo, t, pins, pin, pilot.pilot, grid, printer, preview, &mut out)?
    } else {
        posts(&mut run, &name, &servo, t, pins, pin, (pilot.pilot, pilot.engagement + pilot.extra_depth), grid, printer, preview, &mut out)?
    };
    let body = run.body();
    let output = [servo.output[0], 0.0, base_z + servo.output[1]];
    let horn_index = match (horn, &plate) {
        ("printed", _) => Some(printed_horn(&mut run, horn_stem.as_deref().unwrap_or("Servo horn"), servo.key, &spline, p.num("spline_fit"), arm, hub, printer, preview, output, &mut out)?),
        ("adaptor", Some(plate)) => Some(adaptor(&mut run, horn_stem.as_deref().unwrap_or("Servo horn plate"), plate, printer, preview, output, &mut out)?),
        _ => None,
    };
    let shown = if show { Some(reference(&mut run, &servo, base_z)?) } else { None };
    // The horn, or the plate on a bought horn, turns on the mount, and the servo is held on it, so
    // they go wherever the mount is moved. The horn's joint is the first, as it always was.
    if let Some(i) = horn_index {
        run.turns_on(i, mount);
    }
    if let Some(i) = shown {
        run.fixed_on(i, mount);
    }
    // Printed pins locate the ears; where they cannot carry the servo's stall, the reply says
    // what can.
    if pins && layers::across(&printer.material).is_some_and(|holds| pins_stress(&servo, pin) > holds) {
        note(
            &mut out,
            "notes",
            vec![format!(
                "the printed pins locate the ears but bend off at the {} servo's stall torque, its horn {} mm out ({} MPa across their layers, more than {} holds): where it works hard, hold it with its screws",
                servo.key,
                mm(HORN_ARM),
                (pins_stress(&servo, pin) * 10.0).round() / 10.0,
                printer.material
            )],
        );
    }
    let mut hardware = Vec::new();
    if !pins {
        hardware.push(format!("{} × the servo's own self-tapping screw (Ø{})", servo.ear_holes().len(), mm(servo.screw)));
    }
    if horn == "adaptor" {
        hardware.push("2 × M2 × 6 self-tapping screw into the bought horn".to_string());
    }
    out["hardware"] = json!(hardware);
    out["body"] = json!(body);
    if let Some(g) = grid {
        out["grid"] = g.describe(p.choice("grid"), printer.hole_comp);
    }
    out["print"] = json!({"face": "the base, everything standing up from it", "material": printer.material});
    run.finish(&mut out)?;
    match horn {
        "printed" => out["motion_note"] = json!("the horn turns on a revolute joint about the servo's output: drive it to sweep the arm"),
        "adaptor" => out["motion_note"] = json!("the horn plate turns on a revolute joint about the servo's output, as the bought horn under it does: drive it to sweep the plate"),
        _ => {}
    }
    Ok(out)
}

/// The ear mount: a base with the grid's holes, two posts under the ears (a notch for the wire at
/// the end away from the output), and pins or pilot holes under the ears' holes. Returns where the
/// servo's case stands.
#[allow(clippy::too_many_arguments)]
fn posts(run: &mut Run, name: &str, s: &Servo, t: f64, pins: bool, pin: f64, pilot: (f64, f64), grid: Option<Grid>, printer: &Printer, preview: bool, out: &mut Value) -> Result<f64, Failure> {
    let [l, w] = s.body;
    let room = 0.5;
    let (inner, outer) = (l / 2.0 + room, s.ear_span / 2.0 + 1.0);
    let half = [outer + 3.0, w / 2.0 + 4.0];
    let (holes, hole, half) = match grid {
        Some(g) => {
            let hole = g.drawn(printer.hole_comp);
            let size = [g.whole(2.0 * half[0]), g.whole(2.0 * half[1])];
            // Not under the posts: their footprint and a little round it.
            let clear = |h: &P| !(h[0].abs() > inner - hole / 2.0 - 1.0 && h[0].abs() < outer + hole / 2.0 + 1.0 && h[1].abs() < w / 2.0 + hole / 2.0 + 1.0);
            let holes: Vec<P> = g.holes(size, hole / 2.0 + 2.0).into_iter().filter(clear).collect();
            (holes, hole, [size[0] / 2.0, size[1] / 2.0])
        }
        None => (Vec::new(), 0.0, half),
    };
    // The wire leaves the case's end away from the output, low down: a tunnel through that post,
    // its roof a bridge no wider than the printer's longest.
    let wire_end = if s.output[0] > 0.0 { -1.0 } else { 1.0 };
    let notch_w = printer.bridge.min(5.0);
    let notch_h = (0.25 * s.ear_height).clamp(3.0, 5.0);
    // The posts stand: the ears push their tops, the horn's side load along X and Y and the
    // torque's couple along Y, and they bend at their roots across the layers. A post is the
    // case's width along Y and `inner` to its outer face along X; the wire's post has its tunnel
    // through its middle at its root, `notch_w` of its width gone. Where the material does not
    // carry that, the posts grow outward along X, up to 2 mm, short of the base's edge: no grid
    // hole is beside them there, the base and its holes are as they were.
    let material = printer.material.as_str();
    let torque = layers::servo_torque(s.key);
    let (push, couple) = (torque / HORN_ARM / 2.0, torque / s.holes[0]);
    let stress = |b: f64| (6.0 * push * s.ear_height / ((w - notch_w) * b * b)).max(6.0 * (push + couple) * s.ear_height * w / (b * (w.powi(3) - notch_w.powi(3))));
    let grown = match layers::across(material) {
        Some(holds) => (0..=20).map(|k| 0.1 * f64::from(k)).find(|&e| stress(outer - inner + e) <= holds + 1e-9).unwrap_or(0.0),
        None => 0.0,
    };
    let outer_post = round(outer + grown);
    let post = |sign: f64| rect([sign * inner, -w / 2.0], [sign * outer_post, w / 2.0]);
    let mut base = crate::shapes::rounded([-half[0], -half[1]], [half[0], half[1]], 3.0);
    base.extend(holes.iter().map(|&c| circle(c, hole / 2.0)));
    extrude(run, name, "base", Plane::Across(0.0), &base, 0.0, t, Op::New)?;
    extrude(run, name, "posts", Plane::Across(t), &[post(-1.0), post(1.0)], 0.0, s.ear_height, Op::Join)?;
    let (x0, x1) = if wire_end < 0.0 { (-outer_post - 0.5, -inner + 0.5) } else { (inner - 0.5, outer_post + 0.5) };
    extrude(run, name, "wire notch", yz(), &[rect([-notch_w / 2.0, t - 0.01], [notch_w / 2.0, t + notch_h])], x0, x1 - x0, Op::Cut)?;
    let top = t + s.ear_height;
    let ears = s.ear_holes();
    if pins {
        extrude(run, name, "pins", Plane::Across(top - 0.01), &ears.iter().map(|&c| circle(c, pin / 2.0)).collect::<Vec<_>>(), 0.0, s.ear_thickness + 1.01, Op::Join)?;
    } else {
        let depth = pilot.1.min(s.ear_height - 1.0);
        extrude(run, name, "pilot holes", Plane::Across(top - depth), &ears.iter().map(|&c| circle(c, pilot.0 / 2.0)).collect::<Vec<_>>(), 0.0, depth + 1.0, Op::Cut)?;
    }
    finish_part(run, name, &[[0.0, -half[1], 0.0]], [0.0, -half[1] + 1.2, 0.0], printer, preview)?;
    let b = outer_post - inner;
    let posts = layers::sized(
        grain::bend("the posts, the ears pushing their tops", grain::Z),
        material,
        stress(b),
        &format!("at their roots, {} mm thick along X, under the {} servo's stall torque, its horn {} mm out", mm(round(b)), s.key, mm(HORN_ARM)),
    );
    let mut g = layers::grain(printer, "on its base, the posts standing").load(posts);
    g = if pins { g.load(pins_load(s, pin, material)) } else { g.load(grain::thread("the pilots, the servo's screws cut in them", grain::Z)) };
    g = g.load(grain::bend("the base, bolted to the grid", grain::X));
    run.layers(g);
    out["size_mm"] = json!([round(2.0 * half[0]), round(2.0 * half[1]), round(top + if pins { s.ear_thickness + 1.0 } else { 0.0 })]);
    out["posts_mm"] = json!({"height": round(s.ear_height), "apart": round(2.0 * inner), "thick": round(outer_post - inner)});
    out["grid_holes"] = json!(holes.len());
    Ok(t)
}

/// The L-bracket: a plate with a cut-out the servo drops through, its ears resting on the plate's
/// top (pins or pilot holes under them), a leg standing along the plate's −Y edge with the grid's
/// holes (pointed teardrops, since they lie flat), and two 45° gussets. Returns where the servo's
/// case stands.
#[allow(clippy::too_many_arguments)]
fn bracket(run: &mut Run, name: &str, s: &Servo, t: f64, pins: bool, pin: f64, pilot: f64, grid: Option<Grid>, printer: &Printer, preview: bool, out: &mut Value) -> Result<f64, Failure> {
    let [l, w] = s.body;
    let room = 0.4;
    let gusset_t = 3.0;
    let half_x = s.ear_span / 2.0 + gusset_t + 1.0;
    let (y0, y1) = (-(w / 2.0 + 4.0) - t, w / 2.0 + 4.0);
    let mut plate = vec![rect([-half_x, y0], [half_x, y1]), centred([0.0, 0.0], [l + 2.0 * room, w + 2.0 * room])];
    if !pins {
        plate.extend(s.ear_holes().iter().map(|&c| circle(c, pilot / 2.0)));
    }
    extrude(run, name, "plate", Plane::Across(0.0), &plate, 0.0, t, Op::New)?;
    let pitch = grid.map_or(10.0, |g| g.pitch);
    let leg = t + 2.0 * pitch;
    let gusset = (leg - t).min(y1 - y0 - t - 2.0).min(12.0) * 0.8;
    // The plate lies, the servo hanging through it; the leg stands, bolted to the grid, and the
    // plate's loads bend it at its root across its layers: the servo knocked up or down, out at its
    // output's axis, and its horn pulling the output's top sideways, its stall torque over
    // HORN_ARM. The gussets brace its root; above them the leg alone carries the moment up to the
    // grid's screws, its width less a row of their holes.
    let material = printer.material.as_str();
    let moment = |lt: f64| layers::servo_mass(s.key) / 1000.0 * KNOCK * GRAVITY * (-y0 - lt / 2.0) + layers::servo_torque(s.key) / HORN_ARM * (s.output[1] - s.ear_height).max(0.0);
    let width = 2.0 * half_x;
    let holes_row = grid.map_or(0.0, |g| {
        let hole = g.drawn(printer.hole_comp);
        g.row(g.fits(2.0 * half_x - 2.0 * gusset_t, hole / 2.0 + 2.0).max(1)).len() as f64 * hole
    });
    // Up the leg to within GUSSET_REACH of its thickness of its top (OmiChassis' brackets' rule),
    // or to its top where the leg over them would not carry the moment; along the plate as before.
    // The leg is the plate's thickness, or thicker inward, toward the servo, by up to 3 mm of the
    // 4 mm beside its case, where the material does not carry the moment at its root: its outer
    // face, bolted to the grid, and its holes stay where they were.
    let standing = leg - t;
    let above = |lt: f64| 6.0 * moment(lt) / ((width - holes_row) * lt * lt);
    let holds = layers::across(material);
    let rise_for = |lt: f64| match holds {
        Some(h) if above(lt) > h => standing,
        _ => gusset.max(standing - GUSSET_REACH * lt).min(standing),
    };
    let stress = |lt: f64| {
        let above = if rise_for(lt) >= standing - 1e-9 { 0.0 } else { above(lt) };
        layers::braced_stress(moment(lt), width, lt, gusset_t, gusset).max(above)
    };
    let lt = match holds {
        Some(h) => (0..=30).map(|k| round(t + 0.1 * f64::from(k))).find(|&lt| stress(lt) <= h + 1e-9).unwrap_or(t),
        None => t,
    };
    let rise = rise_for(lt);
    extrude(run, name, "leg", Plane::Across(0.0), &[rect([-half_x, y0], [half_x, y0 + lt])], 0.0, leg, Op::Join)?;
    let web = triangle([y0 + lt - 0.2, t - 0.2], gusset + 0.2, rise + 0.2);
    extrude(run, name, "gusset -X", yz(), std::slice::from_ref(&web), -half_x, gusset_t, Op::Join)?;
    extrude(run, name, "gusset +X", yz(), &[web], half_x - gusset_t, gusset_t, Op::Join)?;
    if pins {
        extrude(run, name, "pins", Plane::Across(t - 0.01), &s.ear_holes().iter().map(|&c| circle(c, pin / 2.0)).collect::<Vec<_>>(), 0.0, s.ear_thickness + 1.01, Op::Join)?;
    }
    let mut holes = 0;
    if let Some(g) = grid {
        let hole = g.drawn(printer.hole_comp);
        let r = hole / 2.0;
        let xs = g.row(g.fits(2.0 * half_x - 2.0 * gusset_t, r + 2.0).max(1));
        let zs: Vec<f64> = (0..).map(|k| t + r + 2.0 + f64::from(k) * g.pitch).take_while(|&z| z + crate::shapes::teardrop_top(r) <= leg - 1.0).collect();
        let drops: Vec<Piece> = zs.iter().flat_map(|&z| xs.iter().flat_map(move |&x| teardrop([x, z], r, 0.0))).collect();
        holes = xs.len() * zs.len();
        extrude(run, name, "leg holes", xz(y0 + lt + 0.5), &drops, 0.0, lt + 1.0, Op::Cut)?;
    }
    let edges = [[0.0, y0, 0.0], [0.0, y1, 0.0], [-half_x, (y0 + y1) / 2.0, 0.0], [half_x, (y0 + y1) / 2.0, 0.0]];
    finish_part(run, name, &edges, [-half_x + 1.2, y1 - 1.2, 0.0], printer, preview)?;
    let leg_load = layers::sized(
        grain::bend("the leg, the servo's loads bending it off the plate", grain::Z),
        material,
        stress(lt),
        &format!("at its root, {} mm thick, braced by two {} mm gussets {} mm up it, and over them, the {} servo knocked at {KNOCK} g and its horn pulled", mm(lt), mm(gusset_t), mm(round(rise)), s.key),
    );
    let mut g = layers::grain(printer, "on its plate, the leg standing").load(grain::bend("the plate, the servo's torque and its horn's pull carried to the leg", grain::X)).load(leg_load);
    g = if pins { g.load(pins_load(s, pin, material)) } else { g.load(grain::thread("the pilots, the servo's screws cut in them", grain::Z)) };
    if grid.is_some() {
        g = g.load(grain::press("the leg, bolted to the grid", grain::Y));
    }
    run.layers(g);
    out["gussets_mm"] = json!({"along_plate": round(gusset), "up_leg": round(rise)});
    out["size_mm"] = json!([round(2.0 * half_x), round(y1 - y0), round(leg)]);
    out["cut_out_mm"] = json!([round(l + 2.0 * room), round(w + 2.0 * room)]);
    out["grid_holes"] = json!(holes);
    // The servo hangs through the plate, its ears' underside on the plate's top.
    Ok(t - s.ear_height)
}

/// A printed horn's linkage holes, from its arm's end inward every 3 mm, each 1.5 mm at least
/// clear of a hub `hub` across.
fn horn_holes(arm: f64, hub: f64) -> Vec<f64> {
    let mut at = arm;
    let mut holes = Vec::new();
    while at > hub / 2.0 + 1.5 {
        holes.push(at);
        at -= 3.0;
    }
    holes
}

/// A printed horn: a hub with the servo's spline, its opening up as printed, an arm along +X with
/// holes every 3 mm out to `arm`, and the horn's screw through the hub. Placed on the servo's
/// output, turned over, turning about it. Returns its index.
#[allow(clippy::too_many_arguments)]
fn printed_horn(run: &mut Run, stem: &str, servo_key: &str, spline: &Spline, fit: f64, arm: f64, hub: f64, printer: &Printer, preview: bool, output: [f64; 3], out: &mut Value) -> Result<usize, Failure> {
    let (hub_h, arm_t, depth) = (5.0, 2.4, 3.5);
    let (index, name) = run.part(stem)?;
    extrude(run, &name, "hub", Plane::Across(0.0), &[circle([0.0, 0.0], hub / 2.0)], 0.0, hub_h, Op::New)?;
    extrude(run, &name, "arm", Plane::Across(0.0), &slot([0.0, 0.0], 3.0, arm), 0.0, arm_t, Op::Join)?;
    let room = printer.hole_comp + fit;
    extrude(run, &name, "spline", Plane::Across(hub_h - depth), &[polygon(&spline.bore(room))], 0.0, depth + 1.0, Op::Cut)?;
    let screw = (2.4 + printer.hole_comp) / 2.0;
    let mut holes = vec![circle([0.0, 0.0], screw)];
    let radii: Vec<f64> = horn_holes(arm, hub).iter().map(|&at| round(at)).collect();
    holes.extend(radii.iter().map(|&at| circle([at, 0.0], (1.6 + printer.hole_comp) / 2.0)));
    extrude(run, &name, "holes", Plane::Across(-0.5), &holes, 0.0, hub_h + 1.0, Op::Cut)?;
    finish_part(run, &name, &[], [0.0, (hub / 2.0 + screw) / 2.0, 0.0], printer, preview)?;
    // The spline's layers take the torque in and the arm's give it out lower down: the hub
    // between them twists across its layers. The arm and the teeth lie in them.
    let material = printer.material.as_str();
    let torque = layers::servo_torque(servo_key);
    let tau = layers::tube_shear(torque, hub, spline.diameter + room);
    let twist = layers::sized_twist(grain::twist("the hub, from the spline down to the arm", grain::Z), material, tau, &format!("round the spline, under the {servo_key} servo's stall torque, {} kg·cm", round(torque / layers::GRAVITY / 10.0)));
    run.layers(
        layers::grain(printer, "arm down, the spline opening up")
            .load(twist)
            .load(grain::bend("the spline's teeth, driven round by the output", grain::X))
            .load(grain::bend("the arm, pulling its linkage", grain::X))
            .load(grain::press("the hub, held down on the output by the horn's screw", grain::Z)),
    );
    // Turned over onto the output: its spline's mouth down on the output's top.
    run.place(index, Place::about_x(PI).then(&Place::shift([output[0], output[1], output[2] + hub_h])));
    out["horn"] = json!({"spline": spline.name, "bore_mm": round(spline.diameter + room), "arm_mm": round(arm), "holes_at_mm": radii, "hub_mm": round(hub)});
    Ok(index)
}

/// A plate for a bought horn, worked out: a bar of the grid's holes along X, two holes for screws
/// into the horn's arm, and a hole over the horn's screw.
struct HornPlate {
    pieces: Vec<Piece>,
    length: f64,
    width: f64,
    radius: f64,
    grid_holes: usize,
    /// Where it prints from: deep in its flat bottom, clear of its holes and its chamfer.
    face: [f64; 3],
}

/// The plate for a bought horn whose holes are `radius` from its axis, or why it cannot print.
fn horn_plate(radius: f64, grid: Option<Grid>, scale: Scale, printer: &Printer) -> Result<HornPlate, Failure> {
    let g = grid.unwrap_or_else(|| Grid::omi(scale));
    let hole = g.drawn(printer.hole_comp);
    let length = g.whole(2.0 * radius + 2.0 * g.pitch);
    let width = hole + 4.0;
    let mut pieces = crate::shapes::rounded([-length / 2.0, -width / 2.0], [length / 2.0, width / 2.0], width / 2.0);
    let screw = (2.4 + printer.hole_comp) / 2.0;
    let mut holes = vec![circle([-radius, 0.0], screw), circle([radius, 0.0], screw), circle([0.0, 0.0], 3.0)];
    let grid_holes: Vec<f64> = g.row(g.fits(length, hole / 2.0 + 1.5)).into_iter().filter(|x| (x.abs() - radius).abs() > hole / 2.0 + screw + 0.8 && x.abs() > 3.0 + hole / 2.0 + 0.8).collect();
    holes.extend(grid_holes.iter().map(|&x| circle([x, 0.0], hole / 2.0)));
    let bed = super::bed_face([length / 2.0, width / 2.0], width / 2.0, printer, &holes);
    let face = super::face_point(&bed, length / 2.0).ok_or_else(|| Failure::Input("horn_radius", format!("leaves the horn plate no flat face to print on between its {} holes", holes.len())))?;
    pieces.extend(holes);
    Ok(HornPlate { pieces, length, width, radius, grid_holes: grid_holes.len(), face })
}

/// Builds the plate for a bought horn, placed over the output, its own Z the output's axis. Returns
/// its index.
fn adaptor(run: &mut Run, stem: &str, plate: &HornPlate, printer: &Printer, preview: bool, output: [f64; 3], out: &mut Value) -> Result<usize, Failure> {
    let thick = 3.0;
    let (index, name) = run.part(stem)?;
    extrude(run, &name, "bar", Plane::Across(0.0), &plate.pieces, 0.0, thick, Op::New)?;
    finish_part(run, &name, &[[0.0, -plate.width / 2.0, 0.0]], plate.face, printer, preview)?;
    run.layers(
        layers::grain(printer, "flat")
            .load(grain::bend("the bar, the horn driving its linkage", grain::X))
            .load(grain::press("the bar, held on the bought horn by its screws", grain::Z)),
    );
    // Over the bought horn, about 2.5 thick on the output.
    run.place(index, Place::shift([output[0], output[1], output[2] + 2.5]));
    out["horn_plate"] = json!({"length_mm": round(plate.length), "screws_at_mm": plate.radius, "grid_holes": plate.grid_holes});
    Ok(index)
}

fn reference_name(s: &Servo) -> String {
    format!("{} servo (reference)", if s.key == "micro" { "Micro" } else { "Standard" })
}

/// The servo as a body of its own, its case's base at `z`: not printed, there to show the fit.
/// Returns its index.
fn reference(run: &mut Run, s: &Servo, z: f64) -> Result<usize, Failure> {
    let (index, name) = run.part(&reference_name(s))?;
    let [l, w] = s.body;
    run.feature("solid.box", json!({"length": l, "width": w, "height": s.height, "corner": [-l / 2.0, -w / 2.0, 0.0], "operation": "new", "name": format!("{name} case"), "body_name": name}))?;
    let ears = json!({"length": s.ear_span, "width": w, "height": s.ear_thickness, "corner": [-s.ear_span / 2.0, -w / 2.0, s.ear_height], "operation": "join", "targets": [run.body()], "name": format!("{name} ears")});
    run.feature("solid.box", ears)?;
    let output = json!({"diameter": round(0.45 * w), "height": round(s.output[1] - s.height + 0.1), "base": [s.output[0], 0.0, round(s.height - 0.1)], "axis": "Z", "operation": "join", "targets": [run.body()], "name": format!("{name} output")});
    run.feature("solid.cylinder", output)?;
    run.place(index, Place::shift([0.0, 0.0, z]));
    Ok(index)
}
