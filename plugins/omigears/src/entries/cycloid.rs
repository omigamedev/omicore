//! Cycloidal (clock) gears, and the cycloidal drive: a lobed disc in a ring of pins.

use super::cylindrical::MATE_BORE_HELP;
use super::{bore_reach, disc_fit_fields, entry, on_base, place_fields, readme, refuse, round, slab, Context, FACE_WIDTH, MODULE};
use crate::bore::{bore_fields, fit_fields, Bore, BoreKeys, BORE};
use crate::gear::{CycloidalDrive, CycloidalGear};
use crate::model::Place;
use crate::outline::{reach, Piece};
use crate::schema::{above, flag, int, num, Entry, Field, Params, When, FAR};
use crate::{Failure, Host};
use omicore::grain;
use serde_json::{json, Value};
use std::f64::consts::PI;

pub fn cycloidal() -> Entry {
    let mut f = vec![
        int("teeth", "Teeth", 60, 6, 300).help("This gear's tooth count; its pitch diameter is module × teeth. A clock's wheels have 30 to 100"),
        int("mate_teeth", "Mating gear's teeth", 10, 6, 300)
            .help("The other gear's teeth: cycloidal teeth are drawn for one mate and run only with it. A clock's pinions have 6 to 12")
            .link(readme::CYCLOIDAL),
        num("module", "Module (mm)", 1.0, 0.1, 50.0).help(MODULE),
        above("thickness", "Face width (mm)", 6.0, 0.0, FAR).help(FACE_WIDTH),
    ];
    f.extend(bore_fields(&BORE, "Bore (mm, 0 = none)"));
    f.push(flag("mate", "Build the mating gear too", true).help("Builds the mating gear too, in mesh at the one centre distance cycloidal teeth run at").section("Mating gear"));
    f.push(num("mate_bore", "Mate's bore (mm, 0 = none)", 0.0, 0.0, FAR).help(MATE_BORE_HELP).when(When::NotOff("mate")));
    f.extend(fit_fields(Some("Backlash (mm)")));
    f.extend(place_fields(Some(Some(When::NotOff("mate")))));
    entry("cycloidal", "Cycloidal gear", "Cycloidal", false, f)
}

/// The fields that size a cycloidal drive: its pins, its disc and its housing.
pub(crate) fn drive_fields() -> Vec<Field> {
    vec![
        int("pins", "Pins (ratio = pins − 1)", 12, 4, 60)
            .help("How many pins stand round the disc, which has one lobe fewer; the ratio is pins − 1: 12 pins make 11:1. 8 to 30 is usual")
            .link(readme::REDUCER),
        num("pin_circle_diameter", "Pin circle diameter (mm)", 60.0, 10.0, FAR).help("The circle through the pins' centres, in mm; it sets the drive's size. 40 to 100 is usual"),
        above("pin_diameter", "Pin diameter (mm)", 6.0, 0.0, FAR).help("Each pin's diameter, in mm: about a tenth of the pin circle"),
        above("eccentricity", "Eccentricity (mm)", 1.5, 0.0, FAR)
            .help("How far the disc's centre is from the drive's axis, in mm: less than the pin circle's radius over the pins. 1 to 2 is usual")
            .link(readme::REDUCER),
        above("thickness", "Disc and housing thickness (mm)", 8.0, 0.0, FAR).help("The disc's and the pin housing's thickness, in mm. 5 to 10 is usual"),
        above("housing_wall", "Housing wall (mm)", 5.0, 0.0, FAR).help("The housing's wall outside the pins, in mm. 4 to 6 is usual"),
    ]
}

/// The help of the output pins' diameter.
pub(crate) const OUTPUT_PIN: &str = "The output pins' diameter, in mm; each hole in the disc is the pin plus twice the eccentricity. 3 to 5 is usual";

/// A point of a disc's base between two of its `count` output holes, which lie on a circle of
/// radius `circle` from +X: on that circle, half a step round. The holes are checked to leave
/// more than a millimetre between them and to the disc's other edges. None without holes.
pub(crate) fn between_holes(count: u32, circle: f64) -> Option<[f64; 3]> {
    (count > 0).then(|| {
        let a = PI / f64::from(count);
        [circle * a.cos(), circle * a.sin(), 0.0]
    })
}

/// A cycloidal disc lying on its face: its lobes pressed and bent by the pins along its layers,
/// its bore (on the eccentric or its bearing) and its output pins' holes rings of whole lines.
pub(crate) fn disc_grain(ctx: &Context, bore: bool, holes: bool) -> omicore::grain::Grain {
    let mut g = ctx.grain("flat on its face").load(grain::bend("the lobes, pressed and bent by the pins", grain::X));
    if bore {
        g = g.load(grain::hoop("the bore, pushed by the eccentric it turns on", grain::Z));
    }
    if holes {
        g = g.load(grain::hoop("the output pins' holes, pushed round by the pins", grain::Z));
    }
    g
}

/// A cycloidal drive's pin housing lying on its face: the pins standing in from its wall pressed
/// and bent by the lobes along its layers, and the ring round them pushed open, a ring of whole
/// lines.
pub(crate) fn housing_grain(ctx: &Context) -> omicore::grain::Grain {
    ctx.grain("flat on its face")
        .load(grain::bend("the pins in its wall, pressed and bent by the lobes", grain::X))
        .load(grain::hoop("the ring, pushed open by the disc", grain::Z))
}

pub fn drive() -> Entry {
    let holes = || When::NonZero("output_holes");
    let mut f = drive_fields();
    f.extend([
        num("disc_bore", "Disc bore (mm, 0 = none)", 0.0, 0.0, FAR).help("A round hole in the disc for the bearing on the eccentric, in mm. 0: none; a 608 bearing takes 22"),
        int("output_holes", "Output holes in the disc (0 = none)", 0, 0, 24).help("Holes in the disc for output pins, each pin running round its hole. 0: none; 4 to 8 is usual").section("Output"),
        above("output_pin_diameter", "Output pin diameter (mm)", 5.0, 0.0, FAR).help(OUTPUT_PIN).when(holes()),
        num("output_circle_diameter", "Output hole circle diameter (mm, 0 = auto)", 0.0, 0.0, FAR)
            .help("The circle through the output holes' centres, in mm. Automatic: midway between the disc's bore and its lobes")
            .when(holes()),
    ]);
    f.extend(disc_fit_fields());
    f.extend(place_fields(None));
    entry("cycloidal-drive", "Cycloidal drive", "Cyclo drive", false, f)
}

pub fn build(host: &mut dyn Host, entry: &str, p: &Params, ctx: &Context) -> Result<Value, Failure> {
    if entry == "cycloidal-drive" {
        return build_drive(host, p, ctx);
    }
    let module = p.num("module");
    let fit = ctx.fit(p, module);
    let g = CycloidalGear { teeth: p.int("teeth"), mate_teeth: p.int("mate_teeth"), module, backlash: fit.backlash, flank_points: 8 };
    let outline = g.outline(0.0).map_err(refuse)?;
    let thickness = p.num("thickness");
    let bore = Bore::of(p, &BORE, &fit);
    bore.check(&BORE, g.root_radius())?;
    let both = p.flag("mate");
    let m = g.mate();
    const MATE: BoreKeys = BoreKeys { size: "mate_bore", shape: "bore_shape", flat: "bore_flat" };
    let mate_bore = Bore { size: p.num("mate_bore"), flat: 0.0, ..bore };
    let mate_outline = if both {
        let o = m.outline(0.0).map_err(|(field, why)| Failure::Input(if field == "teeth" { "mate_teeth" } else { field }, why))?;
        mate_bore.check(&MATE, m.root_radius())?;
        Some(o)
    } else {
        None
    };
    let stem = format!("Cycloidal gear z{} m{}", g.teeth, module);
    let mate_stem = format!("Cycloidal gear z{} m{}", m.teeth, module);
    let mate_stem = if mate_stem == stem { format!("{mate_stem} mate") } else { mate_stem };
    let stems = if both { vec![stem.clone(), mate_stem.clone()] } else { vec![stem.clone()] };
    let mut run = ctx.start(host, &stems, p)?;
    run.progress(0.1, "gear");
    let (first, name) = run.part(&stem)?;
    let mut pieces = outline;
    pieces.extend(bore.outline([0.0, 0.0], 0.0));
    slab(&mut run, &name, &pieces, thickness)?;
    run.print_face(on_base(bore_reach(&bore), g.root_radius()))?;
    run.layers(super::flat_wheel(ctx, "the teeth, bent at their roots by the mesh", &bore, None));
    let mut bodies = vec![run.body()];
    let centre = g.pitch_radius() + m.pitch_radius();
    if let Some(mut pieces) = mate_outline {
        run.progress(0.5, "mating gear");
        let (second, name) = run.part(&mate_stem)?;
        pieces.extend(mate_bore.outline([0.0, 0.0], 0.0));
        slab(&mut run, &name, &pieces, thickness)?;
        run.print_face(on_base(bore_reach(&mate_bore), m.root_radius()))?;
        run.layers(super::flat_wheel(ctx, "the teeth, bent at their roots by the mesh", &mate_bore, None));
        bodies.push(run.body());
        run.place(second, Place::about_z(PI - PI / f64::from(m.teeth)).then(&Place::shift([centre, 0.0, 0.0])));
        if p.flag("joints") {
            run.turns(first);
            run.turns(second);
            run.geared(first, second, f64::from(g.teeth), f64::from(m.teeth), false, false);
        }
    }
    let mut out = json!({
        "body": bodies[0],
        "bodies": bodies,
        "teeth": g.teeth,
        "mate_teeth": g.mate_teeth,
        "module_mm": module,
        "face_width_mm": thickness,
        "pitch_diameter_mm": 2.0 * g.pitch_radius(),
        "tip_diameter_mm": 2.0 * g.tip_radius(),
        "root_diameter_mm": 2.0 * g.root_radius(),
        "mate_pitch_diameter_mm": 2.0 * m.pitch_radius(),
        "mate_tip_diameter_mm": 2.0 * m.tip_radius(),
        "centre_distance_mm": centre,
        "ratio": f64::from(g.teeth) / f64::from(g.mate_teeth),
        "mating_note": "cycloidal teeth are drawn for one mate: they run correctly only with that tooth count and exactly at centre_distance_mm",
        "fit": fit.describe(),
    });
    if bore.is_some() {
        out["bore"] = bore.describe();
    }
    run.finish(&mut out)?;
    Ok(out)
}

fn build_drive(host: &mut dyn Host, p: &Params, ctx: &Context) -> Result<Value, Failure> {
    let fit = ctx.fit(p, 1.0);
    let d = CycloidalDrive { pins: p.int("pins"), pin_circle: p.num("pin_circle_diameter") / 2.0, pin_radius: p.num("pin_diameter") / 2.0, eccentricity: p.num("eccentricity"), lobe_points: 60 };
    d.validate().map_err(refuse)?;
    let e = d.eccentricity;
    // The disc is drawn against pins larger by the gap: it stands clear of the real pins by it.
    let clear = CycloidalDrive { pin_radius: d.pin_radius + fit.backlash, ..d.clone() };
    let disc = clear.disc_outline().map_err(|(field, why)| (field, if fit.backlash > 0.0 { format!("{why} (with the {} mm gap)", fit.backlash) } else { why })).map_err(refuse)?;
    let housing = d.housing_outline(fit.backlash).map_err(refuse)?;
    let thickness = p.num("thickness");
    let wall = p.num("housing_wall");
    // The disc's smallest radius about its own centre bounds what can be cut from it; a bore
    // keeps a 2 mm wall to it.
    let inner = disc.iter().flat_map(|piece| piece.sample(0.1)).map(|q| q[0].hypot(q[1])).fold(f64::MAX, f64::min);
    let max_bore = 2.0 * inner - 4.0;
    let disc_bore = p.num("disc_bore");
    // The disc's bore is the seat of the bearing on the eccentric: the fit's press seat.
    if disc_bore > 0.0 && disc_bore + fit.seat >= max_bore {
        let why = if max_bore > 0.0 { format!("must be 0 (none) or less than {:.3} mm", max_bore - fit.seat) } else { "must be 0: this disc leaves no room for a bore".to_string() };
        return Err(Failure::Input("disc_bore", why));
    }
    let bore = Bore::round(disc_bore, fit.seat);
    let holes = p.int("output_holes");
    let out_pin = p.num("output_pin_diameter");
    // Automatic: the holes' circle lies midway between the bore and the lobes.
    let asked = p.num("output_circle_diameter");
    let out_circle = if asked > 0.0 { asked / 2.0 } else { (disc_bore / 2.0 + inner) / 2.0 };
    let hole_d = out_pin + 2.0 * e + fit.clearance;
    if holes > 0 {
        let fits = out_circle - hole_d / 2.0 > disc_bore / 2.0 + 1.0 && out_circle + hole_d / 2.0 < inner - 1.0 && (holes == 1 || 2.0 * out_circle * (PI / f64::from(holes)).sin() > hole_d + 1.0);
        if !fits {
            return Err(Failure::Input("output_holes", format!("{holes} holes of {hole_d:.3} mm (output pin + 2 x eccentricity) do not fit on a {:.3} mm circle in this disc", 2.0 * out_circle)));
        }
    }
    let tag = format!("{} pins", d.pins);
    let (disc_stem, housing_stem) = (format!("Cycloid disc {tag}"), format!("Pin housing {tag}"));
    let mut run = ctx.start(host, &[disc_stem.clone(), housing_stem.clone()], p)?;
    run.progress(0.1, "disc");
    // The disc is drawn about its own centre, and sits where it does with the eccentric pointing
    // along +X.
    let (disc_index, name) = run.part(&disc_stem)?;
    let mut pieces = disc;
    pieces.extend(bore.outline([0.0, 0.0], 0.0));
    pieces.extend((0..holes).map(|k| {
        let a = 2.0 * PI * f64::from(k) / f64::from(holes);
        Piece::Circle { c: [out_circle * a.cos(), out_circle * a.sin()], r: hole_d / 2.0 }
    }));
    let disc_reach = reach(&pieces);
    slab(&mut run, &name, &pieces, thickness)?;
    run.print_face(between_holes(holes, out_circle).unwrap_or_else(|| on_base(bore_reach(&bore), inner)))?;
    run.layers(disc_grain(ctx, bore.is_some(), holes > 0));
    let disc_body = run.body();
    run.place(disc_index, Place::shift([e, 0.0, 0.0]));
    run.progress(0.6, "housing");
    let (_, name) = run.part(&housing_stem)?;
    let outer = d.wall_radius(fit.backlash) + wall;
    let mut pieces = vec![Piece::Circle { c: [0.0, 0.0], r: outer }];
    pieces.extend(housing);
    slab(&mut run, &name, &pieces, thickness)?;
    run.print_face(on_base(d.wall_radius(fit.backlash), outer))?;
    run.layers(housing_grain(ctx));
    let housing_body = run.body();
    let output = if holes > 0 {
        json!({"holes": holes, "hole_diameter_mm": hole_d, "pin_diameter_mm": out_pin, "circle_diameter_mm": 2.0 * out_circle,
               "note": "output pins sit on a carrier centred on the drive's axis, on this circle; each orbits inside its hole"})
    } else {
        Value::Null
    };
    let mut out = json!({
        "bodies": [disc_body, housing_body],
        "pins": d.pins,
        "lobes": d.pins - 1,
        "ratio": d.ratio(),
        "ratio_note": "one input (eccentric) turn moves the disc back by one lobe: ratio : 1, disc turning opposite to the input",
        "eccentricity_mm": e,
        "disc_centre_mm": [e, 0.0],
        "disc_min_radius_mm": round(inner),
        "disc_max_radius_mm": round(disc_reach),
        "pin_circle_diameter_mm": 2.0 * d.pin_circle,
        "housing_outer_diameter_mm": 2.0 * outer,
        "housing_wall_diameter_mm": 2.0 * d.wall_radius(fit.backlash),
        "thickness_mm": thickness,
        "output": output,
        "assembly_note": "the disc is placed as it sits with the eccentric pointing along +X; the input shaft is on the housing's axis",
        "fit": fit.describe(),
    });
    if bore.is_some() {
        // A bearing's seat: the press fit, when printed.
        out["disc_bore"] = bore.describe();
    }
    run.finish(&mut out)?;
    Ok(out)
}
