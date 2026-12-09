//! Mechanisms that go with gears: a ratchet and its pawl, a Geneva drive, a chain sprocket.

use super::{add_hub, bore_reach, entry, merge, on_base, place_fields, readme, refuse, round, slab, warn, Context};
use crate::bore::{bore_fields, fit_fields, hub_fields, Bore, BoreKeys, Fit, Hub, BORE};
use crate::mech::{Belt, Geneva, Pawl, Pulley, Ratchet, Sprocket, BELTS, CHAINS};
use crate::model::{Place, Run};
use crate::outline::Piece;
use crate::schema::{above, choice, flag, int, num, opt, Entry, Opt, Params, When, FAR};
use crate::sketch::{Plane, Sketch};
use crate::{Failure, Host};
use omicore::grain;
use serde_json::{json, Value};
use std::f64::consts::PI;

pub fn ratchet() -> Entry {
    let pawl = || When::NotOff("pawl");
    const DIRECTIONS: [Opt; 2] = [opt("ccw", "Counter-clockwise").image("pictures/ratchet-ccw.png"), opt("cw", "Clockwise").image("pictures/ratchet-cw.png")];
    let mut f = vec![
        int("teeth", "Teeth", 16, 6, 200).help("How many teeth the wheel has: it steps 360° / teeth at a time. 12 to 30 is usual"),
        above("diameter", "Outside diameter (mm)", 50.0, 0.0, FAR).help("The wheel's diameter over its teeth, in mm. 30 to 80 is usual"),
        num("tooth_height", "Tooth height (mm, 0 = auto)", 0.0, 0.0, FAR).help("How tall each tooth is, in mm. Automatic: 0.3 of the distance between teeth"),
        choice("direction", "Turns freely", "ccw", &DIRECTIONS).help("The way the wheel turns freely, seen from above; the pawl stops it turning back").link(readme::RATCHET),
        above("thickness", "Thickness (mm)", 6.0, 0.0, FAR).help("The wheel's and the pawl's thickness, in mm. 5 to 10 is usual"),
    ];
    f.extend(bore_fields(&BORE, "Bore (mm, 0 = none)"));
    f.extend(hub_fields());
    f.push(
        flag("pawl", "Build the pawl too", true)
            .help("Builds the pawl in the teeth, on a pivot of its own. It needs a spring, or its weight, to stay there")
            .link(readme::RATCHET)
            .section("Pawl"),
    );
    f.push(above("pawl_pivot", "Pawl's pivot hole (mm)", 3.0, 0.0, FAR).help("The hole the pawl turns on, its diameter in mm. 3 takes an M3 screw").when(pawl()));
    f.extend(fit_fields(None));
    f.extend(place_fields(Some(Some(pawl()))));
    entry("ratchet", "Ratchet and pawl", "Ratchet", false, f)
}

/// A Geneva driver's pin: a steel dowel, or printed as OmiGears 0.51.0 printed it.
const GENEVA_PINS: [Opt; 3] = [
    opt("auto", "Automatic").tip("A steel dowel where its hold beats the printed pin, as on most drives; printed where it would not"),
    opt("steel", "Steel dowel").tip("Pressed through the base and a boss on it, 1.5 × its diameter deep: steel takes each knock into a slot"),
    opt("printed", "Printed").tip("Standing on the base, sheared across its layers at every slot: about half as strong"),
];

/// The dowel pins sold, mm: a steel Geneva pin is one of them.
const DOWELS: [f64; 12] = [1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 16.0, 20.0];

/// The dowel pins' lengths sold, mm.
const DOWEL_LENGTHS: [f64; 20] = [4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 14.0, 16.0, 18.0, 20.0, 22.0, 24.0, 26.0, 28.0, 30.0, 35.0, 40.0, 45.0, 50.0, 60.0];

pub fn geneva() -> Entry {
    let mut f = vec![
        int("slots", "Slots (steps a turn)", 6, 3, 24)
            .help("How many slots the wheel has; each turn of the driver moves it one slot, 360° / slots. 4 to 8 is usual")
            .link(readme::RATCHET),
        above("centre_distance", "Centre distance (mm)", 40.0, 0.0, FAR).help("Between the driver's and the wheel's axes, in mm; it sets the drive's size. 30 to 80 is usual"),
        choice("pin", "Driver's pin", "auto", &GENEVA_PINS)
            .help("A steel dowel pin pressed through a hole in the driver's base, or a pin printed standing on it, which knocks into every slot across its layers")
            .link(readme::RATCHET),
        num("pin_diameter", "Pin diameter (mm, 0 = auto)", 0.0, 0.0, FAR).help("The driver's pin, in mm. Automatic: a fifth of the pin's crank radius, as a dowel's size for a steel pin"),
        above("thickness", "Wheel thickness (mm)", 6.0, 0.0, FAR).help("The slotted wheel's thickness, in mm; the driver's pin and disc are as tall. 5 to 10 is usual"),
        above("base", "Driver's base thickness (mm)", 3.0, 0.0, FAR).help("The disc under the wheel that carries the pin and the locking disc, in mm. 3 is typical"),
    ];
    f.extend(bore_fields(&BORE, "Wheel's bore (mm, 0 = none)"));
    f.push(num("driver_bore", "Driver's bore (mm, 0 = none)", 0.0, 0.0, FAR).help("A round bore in the driver, in mm; 0: none. The locking disc leaves little room for it where it is cut away"));
    f.extend(fit_fields(None));
    f.extend(place_fields(Some(None)));
    entry("geneva", "Geneva drive", "Geneva", false, f)
}

pub fn sprocket() -> Entry {
    let custom = || When::Is("chain", "custom");
    let chains: Vec<Opt> = CHAINS.iter().map(|c| opt(c.key, c.title)).chain([opt("custom", "Custom").tip("Your own pitch, roller diameter and width between the inner plates")]).collect();
    let mut f = vec![
        choice("chain", "Chain", "08b", &chains).help("The roller chain the sprocket takes: ISO 606 (B series), ANSI or a bicycle's, by its pitch").link(readme::PULLEYS),
        above("pitch", "Pitch (mm)", 12.7, 0.0, 200.0).help("The distance between the chain's roller centres, in mm: 12.7 for a 1/2 in chain").when(custom()),
        above("roller_diameter", "Roller diameter (mm)", 8.51, 0.0, 200.0).help("The diameter of the chain's rollers, in mm").when(custom()),
        above("inner_width", "Width between inner plates (mm)", 7.75, 0.0, 200.0).help("The width between the chain's inner plates, in mm; the sprocket is a little thinner").when(custom()),
        int("teeth", "Teeth", 18, 6, 200).help("How many teeth the sprocket has. 15 to 25 is usual; more teeth run smoother"),
        num("thickness", "Thickness (mm, 0 = auto)", 0.0, 0.0, FAR).help("The sprocket's thickness in mm. Automatic: 0.93 of the chain's inner width, less the fit's clearance"),
    ];
    f.extend(bore_fields(&BORE, "Bore (mm, 0 = none)"));
    f.extend(hub_fields());
    f.extend(fit_fields(None));
    f.extend(place_fields(None));
    entry("sprocket", "Chain sprocket", "Sprocket", false, f)
}

/// A belt as an option: its picture, a section of its teeth on a pulley's, and what it is.
fn belt_option(belt: &Belt) -> Opt {
    let (image, tip) = match belt.key {
        "gt2_2" => ("pictures/belt-gt2-2.png", "GT2 (2GT), 2 mm pitch: the belt of most 3D printers"),
        "gt2_3" => ("pictures/belt-gt2-3.png", "GT2 (3GT), 3 mm pitch"),
        "gt2_5" => ("pictures/belt-gt2-5.png", "GT2 (5GT), 5 mm pitch"),
        "htd_3m" => ("pictures/belt-htd-3m.png", "HTD, 3 mm pitch: deep round teeth"),
        "htd_5m" => ("pictures/belt-htd-5m.png", "HTD, 5 mm pitch: deep round teeth"),
        "htd_8m" => ("pictures/belt-htd-8m.png", "HTD, 8 mm pitch: deep round teeth"),
        "t2_5" => ("pictures/belt-t2-5.png", "T2.5: trapezoidal teeth, 2.5 mm pitch (DIN 7721)"),
        "t5" => ("pictures/belt-t5.png", "T5: trapezoidal teeth, 5 mm pitch (DIN 7721)"),
        "t10" => ("pictures/belt-t10.png", "T10: trapezoidal teeth, 10 mm pitch (DIN 7721)"),
        "mxl" => ("pictures/belt-mxl.png", "MXL: trapezoidal teeth, 0.08 in pitch (ISO 5294)"),
        _ => ("pictures/belt-xl.png", "XL: trapezoidal teeth, 0.2 in pitch (ISO 5294)"),
    };
    opt(belt.key, belt.title).image(image).tip(tip)
}

pub fn pulley() -> Entry {
    const FLANGES: [Opt; 3] = [
        opt("both", "Both sides").image("pictures/flanges-both.png"),
        opt("bottom", "Bottom only").image("pictures/flanges-bottom.png"),
        opt("none", "None").tip("No flanges: the face is wider instead").image("pictures/flanges-none.png"),
    ];
    let belts: Vec<Opt> = BELTS.iter().map(belt_option).collect();
    let mut f = vec![
        choice("belt", "Belt", "gt2_2", &belts).help("The timing belt the pulley takes; the pictures show each belt's teeth in the pulley").link(readme::PULLEYS),
        int("teeth", "Teeth", 20, 8, 150).help("How many teeth the pulley has; its pitch diameter is pitch × teeth / π (GT2, 20 teeth: 12.7 mm). 16 to 40 is usual"),
        above("belt_width", "Belt width (mm)", 6.0, 0.0, 200.0).help("The belt's width in mm; the pulley's face is a little wider. GT2 belts are 6 or 10 mm wide"),
        choice("flanges", "Flanges", "both", &FLANGES)
            .help("Rims that keep the belt on the pulley. The upper flange slopes underneath, so it prints without support")
            .link(readme::PULLEYS),
    ];
    f.extend(bore_fields(&BORE, "Bore (mm, 0 = none)"));
    f.extend(hub_fields());
    f.extend(fit_fields(None));
    f.extend(place_fields(None));
    entry("pulley", "Timing pulley", "Pulley", false, f)
}

pub fn build(host: &mut dyn Host, entry: &str, p: &Params, ctx: &Context) -> Result<Value, Failure> {
    match entry {
        "ratchet" => build_ratchet(host, p, ctx),
        "geneva" => build_geneva(host, p, ctx),
        "pulley" => build_pulley(host, p, ctx),
        _ => build_sprocket(host, p, ctx),
    }
}

fn build_pulley(host: &mut dyn Host, p: &Params, ctx: &Context) -> Result<Value, Failure> {
    let fit = ctx.fit(p, 1.0);
    let belt = *BELTS.iter().find(|b| b.key == p.choice("belt")).unwrap_or(&BELTS[0]);
    // Half the bore's clearance all round the groove: a printed groove comes out narrow.
    let pulley = Pulley { teeth: p.int("teeth"), belt, clear: fit.clearance / 2.0 };
    let mut pieces = pulley.outline().map_err(refuse)?;
    let (ro, root) = (pulley.outer_radius(), pulley.root_radius());
    let flanges = p.choice("flanges");
    let belt_width = p.num("belt_width");
    // The face is wider than the belt: by more without flanges to keep the belt on.
    let small = if belt.pitch <= 2.6 { 0 } else if belt.pitch <= 3.1 { 1 } else { 2 };
    let face = belt_width + if flanges == "none" { [3.0, 4.0, 5.0][small] } else { [1.0, 1.25, 1.5][small] };
    let (rise, rim) = (belt.flange, if belt.pitch <= 3.1 { 1.0 } else { 1.5 });
    // Between two flanges the pulley has a plain core, which the teeth join as a ring.
    let core = root - (0.1 * root).min(0.5);
    let bore = Bore::of(p, &BORE, &fit);
    bore.check(&BORE, core - 0.1)?;
    let hub = Hub::of(p, &bore, core - 0.1)?;
    let (below, above_) = (if flanges == "none" { 0.0 } else { rim }, if flanges == "both" { rise + rim } else { 0.0 });
    let height = below + face + above_;
    let stem = format!("Pulley {} z{}", belt.title, pulley.teeth);
    let mut run = ctx.start(host, &[stem.clone()], p)?;
    run.progress(0.2, "pulley");
    let (_, name) = run.part(&stem)?;
    let hole = bore.outline([0.0, 0.0], 0.0);
    let disc = |r: f64| -> Vec<Piece> { std::iter::once(Piece::Circle { c: [0.0, 0.0], r }).chain(hole.iter().cloned()).collect() };
    // The pulley is a stack of solids that meet on flat faces. The first makes the body and the
    // others join it.
    let mut body: Option<String> = None;
    let layer = |run: &mut Run, body: &mut Option<String>, label: &str, pieces: &[Piece], from: f64, height: f64| -> Result<(), Failure> {
        let feature = if label.is_empty() { name.clone() } else { format!("{name} {label}") };
        let sketch = run.sketch(&Sketch::of(format!("{feature} profile"), Plane::Across(from), pieces))?;
        let mut args = json!({"sketch": sketch, "distance": round(height), "name": feature});
        match body.as_ref() {
            None => merge(&mut args, json!({"operation": "new", "body_name": name})),
            Some(b) => merge(&mut args, json!({"operation": "join", "targets": [b]})),
        }
        let made = run.feature("solid.extrude", args)?;
        body.get_or_insert(made);
        Ok(())
    };
    let solid: Vec<Piece> = pieces.iter().cloned().chain(hole.iter().cloned()).collect();
    match flanges {
        "both" => {
            // The lower flange, the core, the upper flange's slope and its rim are plain solids,
            // quick to join; the teeth, a ring round the core, join them last, so SolidCraft
            // joins the many-faced part once. The upper flange rises at 45 degrees from the
            // pulley's outside, which prints without support: a loft from the pulley's circle to
            // the flange's.
            layer(&mut run, &mut body, "lower flange", &disc(ro + rise), 0.0, rim)?;
            layer(&mut run, &mut body, "core", &disc(core), rim, face)?;
            let joined = body.clone().unwrap_or_default();
            run.progress(0.4, "upper flange");
            let z = below + face;
            let foot = run.sketch(&Sketch::of(format!("{name} upper flange foot"), Plane::Across(z), &disc(ro)))?;
            let top = run.sketch(&Sketch::of(format!("{name} upper flange top"), Plane::Across(z + rise), &disc(ro + rise)))?;
            run.feature("solid.loft", json!({"sections": [{"sketch": foot}, {"sketch": top}], "operation": "join", "targets": [joined], "name": format!("{name} upper flange slope")}))?;
            layer(&mut run, &mut body, "upper flange", &disc(ro + rise), z + rise, rim)?;
            run.progress(0.6, "teeth");
            pieces.push(Piece::Circle { c: [0.0, 0.0], r: core - 0.1 });
            layer(&mut run, &mut body, "teeth", &pieces, rim, face)?;
        }
        "bottom" => {
            layer(&mut run, &mut body, "lower flange", &disc(ro + rise), 0.0, rim)?;
            run.progress(0.4, "teeth");
            layer(&mut run, &mut body, "teeth", &solid, rim, face)?;
        }
        _ => layer(&mut run, &mut body, "", &solid, 0.0, face)?,
    }
    let body = body.unwrap_or_default();
    add_hub(&mut run, &name, hub.as_ref(), &bore, height)?;
    // It lies on its bottom, the lower flange's or the teeth's: the upper flange slopes to print.
    run.print_face(on_base(bore_reach(&bore), core))?;
    // A flange is a ring lying in the layers, pushed off by a belt that walks: bent along them.
    let mut g = super::flat_wheel(ctx, "the teeth, bent at their roots by the belt", &bore, hub.as_ref());
    if flanges != "none" {
        g = g.load(grain::bend("the flanges, pushed off by the belt", grain::X));
    }
    run.layers(g);
    let mut out = json!({
        "body": body,
        "bodies": [body],
        "belt": belt.title,
        "teeth": pulley.teeth,
        "pitch_mm": belt.pitch,
        "pitch_diameter_mm": round(2.0 * pulley.pitch_radius()),
        "outside_diameter_mm": round(2.0 * ro),
        "flange_diameter_mm": if flanges == "none" { Value::Null } else { json!(round(2.0 * (ro + rise))) },
        "belt_width_mm": belt_width,
        "face_width_mm": face,
        "height_mm": round(height),
        "groove_clearance_mm": pulley.clear,
        "centre_distance_note": "two pulleys of z1 and z2 teeth with a belt of zb teeth sit about pitch x (zb - (z1 + z2) / 2) / 2 apart when their sizes are close",
        "fit": fit.describe(),
    });
    if bore.is_some() {
        out["bore"] = bore.describe();
    }
    if fit.name == "print" {
        warn(&mut out, pulley_notes(&pulley, ctx.printer.line));
    }
    run.finish(&mut out)?;
    Ok(out)
}

/// What a printer whose lines are `line` mm wide makes of a pulley's teeth: a note when they are
/// thinner than two lines, as a fine belt's are (GT2 2 mm, MXL), which print weak, and under one
/// line, which print rounded or not at all (OmiPrint's check finds them a wall too thin).
pub(crate) fn pulley_notes(pulley: &Pulley, line: f64) -> Vec<String> {
    match pulley.tooth_width() {
        Some(w) if w < line - 1e-9 => vec![format!(
            "the pulley's teeth are {w:.2} mm wide near their tips, less than one printed line of the printer profile ({line:.2} mm): they print rounded or not at all; a printer profile with a finer nozzle, or a belt of a coarser pitch, prints them"
        )],
        Some(w) if w < 2.0 * line => vec![format!(
            "the pulley's teeth are {w:.2} mm wide near their tips, thinner than two printed lines ({:.2} mm): they print weak, as single lines; a printer profile with a finer nozzle, or a belt of a coarser pitch, prints them solid",
            2.0 * line
        )],
        _ => Vec::new(),
    }
}

/// What a printer whose lines are `line` mm wide makes of a pawl: a note when its tip's heel is
/// thinner than two lines, as many small teeth leave it, which prints weak or not at all there.
pub(crate) fn pawl_notes(pawl: &Pawl, line: f64) -> Vec<String> {
    if pawl.neck >= 2.0 * line {
        return Vec::new();
    }
    vec![format!(
        "the pawl's tip is {:.2} mm thick at its heel, along the tooth behind, thinner than two printed lines ({:.2} mm): it prints {} there; fewer teeth, higher teeth or a larger diameter make it thicker",
        pawl.neck,
        2.0 * line,
        if pawl.neck < line { "rough or not at all" } else { "as single lines" }
    )]
}

/// A length in a name: `50`, `12.7`.
pub(crate) fn short(x: f64) -> String {
    format!("{}", round(x))
}

fn build_ratchet(host: &mut dyn Host, p: &Params, ctx: &Context) -> Result<Value, Failure> {
    let fit = ctx.fit(p, 1.0);
    let r = Ratchet { teeth: p.int("teeth"), diameter: p.num("diameter"), tooth_height: p.num("tooth_height"), ccw: p.choice("direction") == "ccw" };
    let mut pieces = r.outline().map_err(refuse)?;
    let thickness = p.num("thickness");
    let bore = Bore::of(p, &BORE, &fit);
    bore.check(&BORE, r.root_radius())?;
    let hub = Hub::of(p, &bore, r.root_radius())?;
    // The pawl turns on its pivot: its hole takes the fit's running clearance, and it stands as
    // far off the teeth it does not bear on. That is the sliding fit when printed, and a machined
    // or custom pawl's bore clearance, as before 0.51; at least 0.05 mm either way.
    let turning = if fit.name == "print" { fit.running } else { fit.clearance };
    let fit = Fit { running: turning.max(0.05), ..fit };
    let pawl = if p.flag("pawl") { Some(r.pawl(p.num("pawl_pivot"), fit.running).map_err(refuse)?) } else { None };
    let tag = format!("z{} d{}", r.teeth, short(r.diameter));
    let (stem, pawl_stem) = (format!("Ratchet {tag}"), format!("Pawl {tag}"));
    let stems: Vec<String> = std::iter::once(stem.clone()).chain(pawl.iter().map(|_| pawl_stem.clone())).collect();
    let mut run = ctx.start(host, &stems, p)?;
    run.progress(0.1, "ratchet");
    let (wheel, name) = run.part(&stem)?;
    pieces.extend(bore.outline([0.0, 0.0], 0.0));
    slab(&mut run, &name, &pieces, thickness)?;
    add_hub(&mut run, &name, hub.as_ref(), &bore, thickness)?;
    run.print_face(on_base(bore_reach(&bore), r.root_radius()))?;
    run.layers(super::flat_wheel(ctx, "the teeth, bent at their roots by the pawl", &bore, hub.as_ref()));
    let mut bodies = vec![run.body()];
    let mut out = json!({
        "teeth": r.teeth,
        "outside_diameter_mm": r.diameter,
        "root_diameter_mm": 2.0 * r.root_radius(),
        "tooth_height_mm": round(r.height()),
        "pitch_mm": round(r.pitch()),
        "step_deg": 360.0 / f64::from(r.teeth),
        "turns_freely": if r.ccw { "counter-clockwise" } else { "clockwise" },
        "thickness_mm": thickness,
        "fit": fit.describe(),
    });
    if bore.is_some() {
        out["bore"] = bore.describe();
    }
    if let Some(pawl) = &pawl {
        run.progress(0.6, "pawl");
        let (index, name) = run.part(&pawl_stem)?;
        slab(&mut run, &name, &pawl.outline, thickness)?;
        // The pawl is drawn about its pivot: the boss round the pivot hole is whole.
        let pivot_hole = (p.num("pawl_pivot") + fit.running) / 2.0;
        run.print_face(on_base(pivot_hole, p.num("pawl_pivot") / 2.0 + 2.5))?;
        // It lies flat, as the wheel does: the tooth it holds bends it along its layers, and the
        // screw it turns on bears on a ring of whole lines.
        run.layers(
            ctx.grain("flat on its face")
                .load(grain::bend("the pawl, bent between its pivot and its tip by the tooth it holds", grain::X))
                .load(grain::hoop("the pivot's hole, pushed by the screw it turns on", grain::Z)),
        );
        bodies.push(run.body());
        run.place(index, Place::shift([pawl.pivot[0], pawl.pivot[1], 0.0]));
        if p.flag("joints") {
            run.turns(wheel);
            run.turns(index);
        }
        out["pawl"] = json!({
            "pivot_mm": [round(pawl.pivot[0]), round(pawl.pivot[1])],
            "pivot_hole_mm": round(p.num("pawl_pivot") + fit.running),
            "length_mm": round(pawl.length),
            "tip_mm": round(pawl.neck),
            "note": "the pawl turns on its pivot and holds the tooth on the ratchet's +X; a spring, or its own weight, keeps it in the teeth",
        });
        if fit.name == "print" {
            warn(&mut out, pawl_notes(pawl, ctx.printer.line));
        }
    }
    out["body"] = json!(bodies[0]);
    out["bodies"] = json!(bodies);
    run.finish(&mut out)?;
    Ok(out)
}

fn build_geneva(host: &mut dyn Host, p: &Params, ctx: &Context) -> Result<Value, Failure> {
    let fit = ctx.fit(p, 1.0);
    // Parts that slide past each other need some room even when drawn exact.
    let clear = fit.clearance.max(0.02);
    let (slots, centre) = (p.int("slots"), p.num("centre_distance"));
    let auto = Geneva { slots, centre, pin: 1.0, clear };
    let given = p.num("pin_diameter");
    // Printed, a fifth of the crank radius to a tenth of a millimetre; steel, the largest dowel
    // sold no thicker, when the drive takes it and holds it at least as well as the printed pin.
    let printed_pin = (2.0 * auto.crank()).round() / 10.0;
    const DRIVER: BoreKeys = BoreKeys { size: "driver_bore", shape: "driver_bore", flat: "driver_bore" };
    let driver_bore = Bore::round(p.num("driver_bore"), fit.clearance);
    let bore = Bore::of(p, &BORE, &fit);
    let takes = |pin: f64| -> Result<(Geneva, Vec<Piece>, Vec<Piece>), Failure> {
        let g = Geneva { pin, ..auto.clone() };
        let wheel = g.wheel_outline().map_err(refuse)?;
        let disc = g.disc_outline().map_err(refuse)?;
        bore.check(&BORE, g.slot_floor())?;
        driver_bore.check(&DRIVER, g.disc_waist())?;
        Ok((g, wheel, disc))
    };
    let (thickness, base) = (p.num("thickness"), p.num("base"));
    let gap = clear.max(0.1);
    // The slot pushes the pin at the wheel's middle: the gap and half the wheel past the hold.
    let over = gap + thickness / 2.0;
    let share = grain::across(&ctx.printer.material).map_or(1.0, |(s, _)| s);
    let mut notes = Vec::new();
    // A steel pin: the dowel given, or the largest sold no thicker than the printed pin.
    let mut steel = p.choice("pin") != "printed";
    let dowel = if given > 0.0 { Some(given) } else { DOWELS.iter().rev().copied().find(|d| *d <= printed_pin + 1e-9) };
    let made = match dowel.filter(|_| steel).map(takes) {
        Some(Ok(made)) => made,
        _ => {
            if steel && given <= 0.0 {
                steel = false;
                notes.push(format!(
                    "no steel dowel sold (1.5 mm and up) fits this drive's {} mm pin: the pin is printed, standing on the base across its layers. A larger centre distance takes one",
                    short(printed_pin)
                ));
            }
            takes(if given > 0.0 { given } else { printed_pin })?
        }
    };
    let (mut g, mut wheel, mut disc) = made;
    // What the steel pin replaces: a printed pin of the size given, or of the automatic size.
    let against = if given > 0.0 { given } else { printed_pin };
    let mut hold = steel.then(|| Hold::of(ctx, &fit, g.pin, base, over, against, share));
    // Held less firmly than a printed pin stands: the printed pin, unless steel was chosen (the
    // form sends every field, so it is the choice, not whether it was sent, that says so).
    if let Some(h) = hold.filter(|h| h.times() < 1.0 && p.choice("pin") == "steel") {
        notes.push(format!(
            "a {} mm steel dowel held {} mm deep takes {} of what a printed {} mm pin takes at its root: it is weaker than the printed pin. Driver's pin: Automatic prints it",
            short(g.pin),
            short(round(h.depth)),
            super::floor1(h.times()),
            short(against)
        ));
    }
    if let Some(h) = hold.filter(|h| h.times() < 1.0 && p.choice("pin") != "steel") {
        notes.push(format!(
            "a {} mm steel dowel held {} mm deep takes {} of what a printed {} mm pin takes at its root: the pin is printed. Driver's pin: Steel dowel has it anyway",
            short(g.pin),
            short(round(h.depth)),
            super::floor1(h.times()),
            short(against)
        ));
        steel = false;
        hold = None;
        (g, wheel, disc) = takes(against)?;
    }
    if steel && !DOWELS.iter().any(|d| (d - g.pin).abs() < 1e-9) {
        notes.push(format!("{} mm is not a dowel pin's size sold (1.5, 2, 2.5, 3, 4, 5, 6, 8 mm and up): the steel pin is cut from rod", short(g.pin)));
    }
    if steel && base < g.pin / 2.0 {
        notes.push(format!(
            "the driver's base is {} mm thick, under half the dowel: the dowel's boss stands on it and it flexes as the slots push the pin. 3 mm is typical",
            short(base)
        ));
    }
    // A steel pin's boss raises the wheel and the locking disc with it.
    let boss = hold.map_or(0.0, |h| h.boss);
    let tag = format!("{} slots c{}", g.slots, short(centre));
    let (wheel_stem, driver_stem) = (format!("Geneva wheel {tag}"), format!("Geneva driver {tag}"));
    let mut run = ctx.start(host, &[driver_stem.clone(), wheel_stem.clone()], p)?;
    run.progress(0.1, "driver");
    // The driver: a base disc, and on it the pin and the locking disc, as high as the wheel and
    // the gap under it.
    let (driver, name) = run.part(&driver_stem)?;
    let hole = driver_bore.outline([0.0, 0.0], 0.0);
    let base_radius = g.crank() + g.pin / 2.0 + (g.pin / 2.0).max(2.0);
    let mut pieces = vec![Piece::Circle { c: [0.0, 0.0], r: base_radius }];
    pieces.extend(hole.iter().cloned());
    // A steel pin is pressed up through the base, flush with its underside, and through a boss on
    // it that holds it 1.5 times its diameter deep.
    let pin_hole = (g.pin + super::gearbox::pressed(&fit)) / 2.0;
    let pin_at = [g.crank(), 0.0];
    if steel {
        pieces.push(Piece::Circle { c: pin_at, r: pin_hole });
    }
    let sketch = run.sketch(&Sketch::of(format!("{name} base profile"), Plane::Across(0.0), &pieces))?;
    let driver_body = run.feature("solid.extrude", json!({"sketch": sketch, "distance": round(base), "operation": "new", "name": format!("{name} base"), "body_name": name}))?;
    if let Some(h) = hold.filter(|h| h.boss > 0.0) {
        let ring = [Piece::Circle { c: pin_at, r: h.radius }, Piece::Circle { c: pin_at, r: pin_hole }];
        let sketch = run.sketch(&Sketch::of(format!("{name} boss profile"), Plane::Across(base), &ring))?;
        run.feature("solid.extrude", json!({"sketch": sketch, "distance": round(h.boss), "operation": "join", "targets": [driver_body], "name": format!("{name} boss")}))?;
    }
    let (waist, disc_radius) = (g.disc_waist(), g.disc());
    let mut pieces = disc;
    if !steel {
        pieces.push(Piece::Circle { c: pin_at, r: g.pin / 2.0 });
    }
    pieces.extend(hole.iter().cloned());
    let sketch = run.sketch(&Sketch::of(format!("{name} {} profile", if steel { "disc" } else { "pin" }), Plane::Across(base), &pieces))?;
    let feature = if steel { format!("{name} locking disc") } else { format!("{name} pin and disc") };
    run.feature("solid.extrude", json!({"sketch": sketch, "distance": round(boss + thickness + gap), "operation": "join", "targets": [driver_body], "name": feature}))?;
    // It lies on its base disc, the pin and the locking disc on top; a steel pin's hole is on +X,
    // so the point is across the axis from it.
    let [x, y, z] = on_base(bore_reach(&driver_bore), base_radius);
    run.print_face([if steel { -x } else { x }, y, z])?;
    run.layers(driver_grain(ctx, hold.as_ref(), g.pin, against, over, disc_radius, waist, driver_bore.is_some()));
    // It rests with its pin pointing away from the wheel, so its disc holds the wheel.
    run.place(driver, Place::about_z(PI));
    run.progress(0.6, "wheel");
    let (wheel_part, name) = run.part(&wheel_stem)?;
    wheel.extend(bore.outline([0.0, 0.0], 0.0));
    slab(&mut run, &name, &wheel, thickness)?;
    // Round the bore, inside the slots' floors.
    run.print_face(on_base(bore_reach(&bore), g.slot_floor()))?;
    // It lies flat: the pin pushes its slots' walls, and the driver's disc its rim's hollows,
    // along its layers.
    run.layers(super::flat_wheel(ctx, "the slots' walls, pushed by the pin, and the rim's hollows, held by the disc", &bore, None));
    let wheel_body = run.body();
    // A hollow of its rim faces the driver: half a step round from a slot.
    let rest = base + boss + gap;
    run.place(wheel_part, Place::about_z(PI - PI / f64::from(slots)).then(&Place::shift([centre, 0.0, rest])));
    if p.flag("joints") {
        run.turns(driver);
        run.turns(wheel_part);
    }
    let n = f64::from(slots);
    let mut out = json!({
        "bodies": [driver_body, wheel_body],
        "slots": slots,
        "centre_distance_mm": centre,
        "crank_radius_mm": round(g.crank()),
        "wheel_diameter_mm": round(2.0 * g.wheel_radius()),
        "pin_diameter_mm": g.pin,
        "slot_width_mm": round(g.slot_width()),
        "locking_disc_diameter_mm": round(2.0 * g.disc()),
        "step_deg": 360.0 / n,
        "moving_fraction": round((n - 2.0) / (2.0 * n)),
        "motion_note": "each turn of the driver moves the wheel one step, during moving_fraction of the turn; its disc holds the wheel still for the rest. The step is not a constant ratio, so the two joints are not coupled",
        "wheel_centre_mm": [centre, 0.0, round(rest)],
        "fit": fit.describe(),
    });
    if bore.is_some() {
        out["bore"] = bore.describe();
    }
    if let Some(h) = hold {
        // Long enough to reach the wheel's top face: the shortest sold, else cut to the mm.
        let need = h.depth + gap + thickness;
        let length = DOWEL_LENGTHS.iter().copied().find(|l| *l >= need - 1e-9).unwrap_or(need.ceil());
        let sold = DOWELS.iter().any(|d| (d - g.pin).abs() < 1e-9);
        out["pin"] = json!("steel");
        out["pin_hole_diameter_mm"] = json!(round(2.0 * pin_hole));
        out["pin_hold"] = json!({"depth_mm": round(h.depth), "boss_diameter_mm": round(2.0 * h.radius), "boss_height_mm": round(h.boss), "times_printed_pin": super::floor1(h.times())});
        out["hardware"] = json!([format!(
            "1 × {} mm steel {}, {} mm long: pressed up through the driver's base{}, flush with its underside and held {} mm deep, it stands {} mm past the wheel's top face",
            short(g.pin),
            if sold { "dowel pin" } else { "pin cut from rod" },
            short(length),
            if h.boss > 0.0 { " and its boss" } else { "" },
            short(round(h.depth)),
            short(round(length - need))
        )]);
    } else {
        out["pin"] = json!("printed");
    }
    warn(&mut out, notes);
    run.finish(&mut out)?;
    Ok(out)
}

/// How a Geneva driver holds its steel pin: pressed through the base and through a boss on it, 1.5
/// times the pin's diameter deep where the base is thinner, which raises the wheel as far.
#[derive(Clone, Copy)]
struct Hold {
    /// The boss's height on the base, mm; 0 where the base is deep enough.
    boss: f64,
    /// The boss's radius: as far round the pin as the base reaches past it.
    radius: f64,
    /// The hold's depth: the base and the boss.
    depth: f64,
    /// What the hole's mouth bears, and what the boss's root carries bent across its layers, each
    /// a share of what the printed pin it replaces carries bent across its own.
    bears: f64,
    root: f64,
}

impl Hold {
    /// The hold of a steel pin `pin` across on a base `base` thick, pushed `over` past the hold's
    /// top, against a printed pin `against` across at `share` across the layers.
    fn of(ctx: &Context, fit: &Fit, pin: f64, base: f64, over: f64, against: f64, share: f64) -> Hold {
        let boss = (ctx.printer.snap_up(1.5 * pin) - base).max(0.0);
        let depth = base + boss;
        let radius = pin / 2.0 + (pin / 2.0).max(2.0);
        let hole = (pin + super::gearbox::pressed(fit)) / 2.0;
        let printed = super::printed_pin_takes(against, over, share);
        let bears = super::hold_bears(pin, depth, over) / printed;
        let root = if boss > 0.0 { share * PI * (radius.powi(4) - hole.powi(4)) / (4.0 * radius) / super::boss_moment(depth, boss, over) / printed } else { f64::INFINITY };
        Hold { boss, radius, depth, bears, root }
    }

    /// The hold against the printed pin: the weaker of its mouth and its boss's root.
    fn times(&self) -> f64 {
        self.bears.min(self.root)
    }
}

/// The Geneva driver's grain. It lies on its base. A printed pin stands on it and every slot it
/// enters bends it at its root across the layers; a steel one is pressed through the base and its
/// boss, and tilts in its hole at each slot: the hole's mouth bears the push along the layers, and
/// the boss's root is bent across them, each sized against the printed pin `against` across it
/// replaces, pushed `over` above its root. The locking disc stands too, pushed sideways by the
/// wheel's rim when something turns the wheel, as far above its root as the pin is above the hold
/// and the boss's height more: its root is sized against the printed pin along its layers, the
/// disc's section taken as the circle that fits it from its far edge to its waist.
#[allow(clippy::too_many_arguments)]
fn driver_grain(ctx: &Context, hold: Option<&Hold>, pin: f64, against: f64, over: f64, disc: f64, waist: f64, bore: bool) -> omicore::grain::Grain {
    let mut g = ctx.grain("flat on its base");
    let boss = hold.map_or(0.0, |h| h.boss);
    g = match hold {
        Some(h) => {
            let what = if h.boss > 0.0 {
                format!("the dowel's hold, {} mm deep in the base and a boss {} mm across, tilted by every slot it enters", short(round(h.depth)), short(round(2.0 * h.radius)))
            } else {
                format!("the dowel's hold, {} mm deep in the base, tilted by every slot it enters", short(round(h.depth)))
            };
            let sized = h.times() >= 1.0 && grain::across(&ctx.printer.material).is_some();
            let what = if sized {
                what
            } else {
                format!(
                    "{what}: its mouth bears {} and its boss's root {} of what a printed {} mm pin carries at its root",
                    (h.bears * 100.0).floor() / 100.0,
                    if h.root.is_finite() { format!("{}", (h.root * 100.0).floor() / 100.0) } else { "all".to_string() },
                    short(against)
                )
            };
            let tilt = grain::bend(what, grain::Z);
            let tilt = if sized {
                let root = if h.boss > 0.0 { format!(", and the boss's root across its layers {} times", super::floor1(h.root)) } else { String::new() };
                // Measured against the pin OmiGears 0.51 printed, itself weak across its layers:
                // the line says so, and what that comes to against a pin's strength along them.
                let share = grain::across(&ctx.printer.material).map_or(1.0, |(s, _)| s);
                tilt.sized(format!(
                    "the hole's mouth bears along the layers {} times{root} what a printed {} mm pin carries at its root across them, the pin it replaces, itself weak there (edge pressure F / (d L) · (4 + 6 a / L), a = {} mm); against that pin's strength along its layers, {} times",
                    super::floor1(h.bears),
                    short(against),
                    short(round(over)),
                    (h.times() * share * 100.0).floor() / 100.0
                ))
            } else {
                tilt
            };
            g.load(tilt).load(grain::hoop("the dowel's hole, its dowel pressed in", grain::Z))
        }
        None => g.load(grain::bend("the pin, pushed by every slot it enters, at its root on the base", grain::Z)),
    };
    let lock = grain::bend("the locking disc, pushed sideways by the wheel's rim, at its root on the base", grain::Z);
    let fitted = (disc + waist) / 2.0;
    let reference = if hold.is_some() { against } else { pin };
    g = g.load(match grain::across(&ctx.printer.material) {
        Some((share, _)) if share * (fitted / (reference / 2.0)).powi(3) * over / (over + boss) >= 1.0 => lock.sized(format!(
            "its root, at least {} mm across, carries across its layers {} times what a printed {} mm pin carries along them",
            super::floor1(2.0 * fitted),
            super::floor1(share * (fitted / (reference / 2.0)).powi(3) * over / (over + boss)),
            short(reference)
        )),
        _ => lock,
    });
    if bore {
        g = g.load(grain::hoop("the bore, pushed open by its shaft", grain::Z));
    }
    g
}

fn build_sprocket(host: &mut dyn Host, p: &Params, ctx: &Context) -> Result<Value, Failure> {
    let fit = ctx.fit(p, 1.0);
    let key = p.choice("chain");
    let (title, pitch, roller, width) = match CHAINS.iter().find(|c| c.key == key) {
        Some(c) => (c.title, c.pitch, c.roller, c.width),
        None => ("custom", p.num("pitch"), p.num("roller_diameter"), p.num("inner_width")),
    };
    let s = Sprocket { teeth: p.int("teeth"), pitch, roller, clear: fit.clearance };
    let mut pieces = s.outline().map_err(refuse)?;
    // The standard's tooth width: 0.93 of the chain's inner width up to a 12.7 mm pitch, 0.95 past it.
    let given = p.num("thickness");
    let thickness = if given > 0.0 { given } else { round(((if pitch <= 12.7 { 0.93 } else { 0.95 }) * width - fit.clearance).max(0.5)) };
    if thickness >= width {
        return Err(Failure::Input("thickness", format!("must be 0 (automatic) or less than {width} mm, the width between the chain's inner plates")));
    }
    let bore = Bore::of(p, &BORE, &fit);
    bore.check(&BORE, s.root_radius())?;
    let hub = Hub::of(p, &bore, s.root_radius())?;
    let stem = format!("Sprocket z{} p{}", s.teeth, short(pitch));
    let mut run = ctx.start(host, &[stem.clone()], p)?;
    run.progress(0.2, "sprocket");
    let (_, name) = run.part(&stem)?;
    pieces.extend(bore.outline([0.0, 0.0], 0.0));
    slab(&mut run, &name, &pieces, thickness)?;
    add_hub(&mut run, &name, hub.as_ref(), &bore, thickness)?;
    run.print_face(on_base(bore_reach(&bore), s.root_radius()))?;
    run.layers(super::flat_wheel(ctx, "the teeth, bent at their roots by the chain's rollers", &bore, hub.as_ref()));
    let body = run.body();
    let mut out = json!({
        "body": body,
        "bodies": [body],
        "teeth": s.teeth,
        "chain": title,
        "pitch_mm": pitch,
        "roller_diameter_mm": roller,
        "pitch_diameter_mm": round(2.0 * s.pitch_radius()),
        "tip_diameter_mm": round(2.0 * s.tip_radius()),
        "root_diameter_mm": round(2.0 * s.root_radius()),
        "thickness_mm": thickness,
        "tooth_form": "ISO 606: a seat for the roller and flanks it rolls out on, midway in the standard's ranges",
        "fit": fit.describe(),
    });
    if bore.is_some() {
        out["bore"] = bore.describe();
    }
    run.finish(&mut out)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use crate::tests::Fake;
    use serde_json::{json, Value};

    fn warnings(params: Value) -> Vec<String> {
        let mut h = Fake::default();
        let out = crate::entries::build(&mut h, "pulley", &params).unwrap();
        out.get("warnings").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()
    }

    #[test]
    fn a_printed_pulley_says_when_its_teeth_are_thinner_than_two_lines() {
        // GT2 2 mm at 20 teeth, its grooves 0.175 mm larger all round for printing: lands 0.35 mm
        // wide a quarter of the grooves' depth under the outside, under one 0.42 mm line.
        let belt = *omicore::mech::BELTS.iter().find(|b| b.key == "gt2_2").unwrap();
        let pulley = omicore::mech::Pulley { teeth: 20, belt, clear: 0.175 };
        let w = pulley.tooth_width().unwrap();
        assert!((w - 0.355).abs() < 0.005, "{w}");
        let notes = warnings(json!({}));
        assert!(notes.len() == 1 && notes == super::pulley_notes(&pulley, 0.42), "{notes:?}");
        // The note, on numbers: under one line of the profile it says so with the width and the
        // line; under two, that they print as single lines; at two or more, nothing.
        let width = format!("{w:.2} mm wide");
        for line in [w + 0.01, 0.42, 0.6] {
            let notes = super::pulley_notes(&pulley, line);
            assert!(notes.len() == 1 && notes[0].contains(&width), "{line}: {notes:?}");
            assert!(notes[0].contains(&format!("one printed line of the printer profile ({line:.2} mm)")), "{line}: {notes:?}");
        }
        for line in [w - 0.01, 0.3, 0.2, w / 2.0 + 0.01] {
            let notes = super::pulley_notes(&pulley, line);
            assert!(notes.len() == 1 && notes[0].contains(&width) && notes[0].contains(&format!("two printed lines ({:.2} mm)", 2.0 * line)), "{line}: {notes:?}");
        }
        for line in [w / 2.0 - 0.01, 0.1] {
            assert!(super::pulley_notes(&pulley, line).is_empty(), "{line}");
        }
        // HTD 5M's are wide; a machined pulley says nothing about printing.
        assert!(warnings(json!({"belt": "htd_5m", "teeth": 30})).is_empty());
        assert!(warnings(json!({"fit": "exact"})).is_empty());
    }

    #[test]
    fn a_pawl_with_no_room_in_the_teeth_is_refused_before_anything_is_built() {
        // 60 teeth round 50 mm are 0.79 mm high: a printed pawl, standing 0.55 mm off them, has
        // no room for its tip. SolidCraft made its outline, which crossed itself, into a body it
        // could not lay on a print face, and the run failed.
        let mut h = Fake::default();
        let refused = crate::entries::build(&mut h, "ratchet", &json!({"teeth": 60}));
        assert!(matches!(refused, Err(crate::Failure::Input("teeth", _))), "{refused:?}");
        assert!(crate::tests::untouched(&h));
        // Without the pawl, or machined, 0.1 mm off the teeth, it is made.
        for params in [json!({"teeth": 60, "pawl": false}), json!({"teeth": 60, "fit": "exact"})] {
            let mut h = Fake::default();
            assert!(crate::entries::build(&mut h, "ratchet", &params).is_ok(), "{params}");
        }
    }

    #[test]
    fn a_printed_ratchet_says_when_its_pawls_tip_is_thinner_than_two_lines() {
        let notes = |params: Value| {
            let mut h = Fake::default();
            let out = crate::entries::build(&mut h, "ratchet", &params).unwrap();
            let notes: Vec<String> = out.get("warnings").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect();
            (out["pawl"]["tip_mm"].as_f64().unwrap(), notes)
        };
        // The default, 16 teeth round 50 mm: a tip 1.7 mm thick.
        let (tip, quiet) = notes(json!({}));
        assert!((tip - 1.7185).abs() < 1e-3 && quiet.is_empty(), "{tip} {quiet:?}");
        // 25 teeth leave its heel a finger under two lines, 35 one under one.
        let (tip, two) = notes(json!({"teeth": 25}));
        assert!(tip < 0.84 && tip >= 0.42 && two.len() == 1 && two[0].contains("as single lines"), "{tip} {two:?}");
        let (tip, one) = notes(json!({"teeth": 35}));
        assert!(tip < 0.42 && one.len() == 1 && one[0].contains("rough or not at all"), "{tip} {one:?}");
        // Machined, nothing is said of printing.
        assert!(notes(json!({"teeth": 35, "fit": "exact"})).1.is_empty());
    }
}
