//! Internal (ring) gears, with an optional pinion in mesh, and planetary gear sets.

use super::cylindrical::{mods_of, Style, Wheel};
use super::{blame, diametral_pitch, entry, merge, module_fields, module_of, mods_fields, on_base, place_fields, print_notes, readme, refuse, size_tag, slab, warn, Context, FACE_WIDTH, MODULE, PRESSURE_ANGLE};
use crate::bore::{bore_fields, fit_fields, Bore, BoreKeys, Fit, BORE};
use crate::gear::{InternalGear, Mods, Planetary, SpurGear};
use crate::model::{Place, Run};
use crate::outline::Piece;
use crate::schema::{above, int, num, Entry, Params, When, FAR};
use crate::{Failure, Host};
use omicore::grain::{self, Grain, Load};
use serde_json::{json, Value};
use std::f64::consts::PI;

pub(crate) const RIM_HELP: &str = "The ring's wall outside the tooth roots, in mm. Automatic: 3 × module";
/// The helps of a planetary set's teeth and planets.
pub(crate) const SUN_TEETH: &str = "The middle gear's teeth. With the ring held, the carrier turns 1 + ring / sun teeth times slower: 5 with the defaults";
pub(crate) const PLANET_TEETH: &str = "Each planet's teeth. The ring has sun + 2 × planet teeth: 48 with the defaults";
pub(crate) const PLANETS: &str = "How many planets share the load; 3 is usual. They space evenly only when sun + ring teeth divide by their number";

pub fn internal() -> Entry {
    let mut f = vec![int("teeth", "Teeth", 60, 12, 300).help("The ring's tooth count; its pitch diameter is module × teeth. 40 to 100 is usual, well over the pinion's")];
    f.extend(module_fields(num("module", "Module (mm)", 2.0, 0.1, 50.0).help(MODULE)));
    f.extend([
        num("pressure_angle", "Pressure angle (°)", 20.0, 14.5, 30.0).help(PRESSURE_ANGLE),
        above("thickness", "Face width (mm)", 10.0, 0.0, FAR).help(FACE_WIDTH),
        num("rim", "Rim (mm, 0 = auto)", 0.0, 0.0, FAR).help(RIM_HELP),
        int("pinion_teeth", "Pinion's teeth (0 = none)", 0, 0, 150)
            .help("Builds the spur pinion that runs inside the ring, in mesh, with this many teeth. 0: the ring alone; well under the ring's teeth")
            .link(readme::RINGS)
            .section("Pinion"),
    ]);
    f.extend(bore_fields(&BORE, "Pinion's bore (mm, 0 = none)").into_iter().map(|x| x.when(When::NonZero("pinion_teeth"))));
    f.extend(fit_fields(Some("Backlash (mm)")));
    f.extend(place_fields(Some(Some(When::NonZero("pinion_teeth")))));
    entry("internal", "Internal gear", "Internal", false, f)
}

const SUN_BORE: BoreKeys = BoreKeys { size: "sun_bore", shape: "sun_bore_shape", flat: "sun_bore_flat" };

pub fn planetary() -> Entry {
    let mut f = vec![
        int("sun_teeth", "Sun teeth", 12, 6, 150).help(SUN_TEETH),
        int("planet_teeth", "Planet teeth", 18, 6, 150).help(PLANET_TEETH),
        int("planets", "Planets", 3, 2, 12).help(PLANETS).link(readme::RINGS),
    ];
    f.extend(module_fields(num("module", "Module (mm)", 2.0, 0.1, 50.0).help(MODULE)));
    f.extend([
        num("pressure_angle", "Pressure angle (°)", 20.0, 14.5, 30.0).help(PRESSURE_ANGLE),
        above("thickness", "Face width (mm)", 10.0, 0.0, FAR).help(FACE_WIDTH),
        num("rim", "Rim (mm, 0 = auto)", 0.0, 0.0, FAR).help(RIM_HELP),
    ]);
    f.extend(bore_fields(&SUN_BORE, "Sun's bore (mm, 0 = none)"));
    f.push(num("planet_bore", "Planets' bore (mm, 0 = none)", 0.0, 0.0, FAR).help("A round hole in each planet for its pin, in mm. 0: none; 3 takes an M3 screw"));
    f.extend(mods_fields(false, None));
    f.extend(fit_fields(Some("Backlash (mm)")));
    f.extend(place_fields(None));
    entry("planetary", "Planetary gear set", "Planetary", false, f)
}

/// The rim to use: as given, else three modules.
pub(crate) fn rim_of(p: &Params, module: f64) -> f64 {
    let rim = p.num("rim");
    if rim > 0.0 {
        rim
    } else {
        3.0 * module
    }
}

/// A ring gear as a part of its own: the toothed bore, with a tooth centred at angle `rotation`,
/// inside a round rim. Returns the part's index.
pub(crate) fn ring_part(run: &mut Run, ctx: &Context, stem: &str, ring: &InternalGear, thickness: f64, rotation: f64, twist: Option<Load>) -> Result<usize, Failure> {
    let (part, name) = run.part(stem)?;
    let mut pieces = vec![Piece::Circle { c: [0.0, 0.0], r: ring.outer_radius() }];
    pieces.extend(ring.bore_outline(rotation).map_err(refuse)?);
    slab(run, &name, &pieces, thickness)?;
    // It lies on its bottom face: in the rim, outside the tooth spaces.
    run.print_face(on_base(ring.circles().root, ring.outer_radius()))?;
    // It lies on its face: its teeth are bent along its layers, and its rim round the ring in them.
    let g = ctx
        .grain("flat on its face")
        .load(grain::bend("the teeth, bent at their roots by the mesh", grain::X))
        .load(grain::bend("the rim, bent round the ring by the teeth's push", grain::Y));
    run.layers(twist.into_iter().fold(g, Grain::load));
    Ok(part)
}

pub fn build(host: &mut dyn Host, entry: &str, p: &Params, ctx: &Context) -> Result<Value, Failure> {
    if entry == "planetary" {
        return build_planetary(host, p, ctx);
    }
    let module = module_of(p);
    let tag = size_tag(p, module);
    let fit = ctx.fit(p, module);
    let pinion_teeth = p.int("pinion_teeth");
    let ring = InternalGear { teeth: p.int("teeth"), module, pressure_angle: p.num("pressure_angle"), backlash: fit.backlash, flank_points: 8, rim: rim_of(p, module), pinion_teeth };
    // A pinion tooth points along +X into the ring, so the ring has a space there.
    let rotation = PI / f64::from(ring.teeth);
    ring.bore_outline(rotation).map_err(refuse)?;
    let thickness = p.num("thickness");
    let pinion = if pinion_teeth > 0 {
        if pinion_teeth >= ring.teeth {
            return Err(Failure::Input("pinion_teeth", format!("must be fewer than the ring's {} teeth", ring.teeth)));
        }
        let gear = SpurGear { teeth: pinion_teeth, module, pressure_angle: ring.pressure_angle, helix_angle: 0.0, backlash: fit.backlash, flank_points: 8, mods: Mods { root_fillet: 0.3, ..Mods::default() } };
        let bore = Bore::of(p, &BORE, &fit);
        let wheel = Wheel { stem: format!("Pinion z{} {tag}", gear.teeth), gear, style: Style::Straight, right: true, thickness, crowning: 0.0, bore, hub: None };
        wheel.check(&BORE).map_err(blame("teeth", "pinion_teeth"))?;
        Some(wheel)
    } else {
        None
    };
    let stem = format!("Internal gear z{} {tag}", ring.teeth);
    let stems: Vec<String> = std::iter::once(stem.clone()).chain(pinion.iter().map(|w| w.stem.clone())).collect();
    let mut run = ctx.start(host, &stems, p)?;
    run.progress(0.1, "ring");
    let ring_index = ring_part(&mut run, ctx, &stem, &ring, thickness, rotation, None)?;
    let mut bodies = vec![run.body()];
    let c = ring.circles();
    let mut warnings = Vec::new();
    if c.tip < c.base {
        warnings.push("the ring's tooth tips lie inside the base circle, so their last part is straight, not involute".to_string());
    }
    let mut out = json!({
        "teeth": ring.teeth,
        "module_mm": module,
        "pressure_angle_deg": ring.pressure_angle,
        "pitch_diameter_mm": 2.0 * c.pitch,
        "inner_diameter_mm": 2.0 * c.tip,
        "root_diameter_mm": 2.0 * c.root,
        "outer_diameter_mm": 2.0 * ring.outer_radius(),
        "face_width_mm": thickness,
    });
    if let Some(dp) = diametral_pitch(p) {
        out["diametral_pitch"] = json!(dp);
    }
    if let Some(wheel) = &pinion {
        run.progress(0.6, "pinion");
        let index = wheel.build(&mut run, ctx, 0.0)?;
        bodies.push(run.body());
        let centre = (f64::from(ring.teeth) - f64::from(wheel.gear.teeth)) * module / 2.0;
        run.place(index, Place::shift([centre, 0.0, 0.0]));
        if p.flag("joints") {
            run.turns(index);
            run.turns(ring_index);
            run.geared(index, ring_index, f64::from(wheel.gear.teeth), f64::from(ring.teeth), true, false);
        }
        if ring.teeth < wheel.gear.teeth + ring.min_difference() {
            warnings.push(format!("a {}-tooth pinion is within {} teeth of this ring: expect its tips to foul the ring's", wheel.gear.teeth, ring.min_difference()));
        }
        out["pinion"] = wheel.describe();
        out["centre_distance_mm"] = json!(centre);
        out["ratio"] = json!(f64::from(ring.teeth) / f64::from(wheel.gear.teeth));
    } else {
        out["mating_note"] = json!("a spur pinion of the same module and pressure angle runs inside, its centre (ring teeth - pinion teeth) x module / 2 from the ring's; Pinion's teeth builds it in mesh");
    }
    out["warnings"] = json!(warnings);
    out["body"] = json!(bodies[0]);
    out["bodies"] = json!(bodies);
    out["fit"] = fit.describe();
    if fit.name == "print" {
        // What a nozzle makes of the teeth, as a spur's reply says: the ring and its pinion share a
        // module, and the narrower of their tips is the one that prints rounded first.
        let pinion_land = pinion.iter().map(|w| w.gear.tooth().map_or(0.0, |t| 2.0 * t.tip.0 * t.tip.1));
        let land = std::iter::once(ring.tip_land().unwrap_or(0.0)).chain(pinion_land).filter(|l| *l > 0.0).fold(f64::INFINITY, f64::min);
        warn(&mut out, print_notes(module, if land.is_finite() { land } else { 0.0 }));
    }
    run.finish(&mut out)?;
    Ok(out)
}

/// A planetary set's parts and where they go.
pub(crate) struct Set {
    pub p: Planetary,
    /// The turn of each planet about its own axis, where planet i sits at angle 2 pi i / n.
    pub planet_turns: Vec<f64>,
    /// The angle of one of the ring's teeth.
    pub ring_turn: f64,
}

impl Set {
    /// The sun has a tooth on +X and planet 0 sits on +X. Each planet is turned so that a gap of
    /// its own meets the sun's tooth there, and the ring so that a gap of its own meets the
    /// planet's tooth on the far side; even spacing makes that hold for every planet.
    pub fn of(p: Planetary) -> Result<Set, super::Refusal> {
        p.validate()?;
        let (zs, zp, zr) = (f64::from(p.sun_teeth), f64::from(p.planet_teeth), f64::from(p.ring_teeth()));
        let planet_turns = (0..p.planets)
            .map(|i| {
                let th = 2.0 * PI * f64::from(i) / f64::from(p.planets);
                // The sun's tooth phase where it meets this planet (whole numbers: a tooth centred).
                let f = th * zs / (2.0 * PI);
                th + PI - PI * (1.0 - 2.0 * f) / zp
            })
            .collect::<Vec<_>>();
        let g = -planet_turns[0] * zp / (2.0 * PI);
        let ring_turn = -(g + 0.5) * 2.0 * PI / zr;
        Ok(Set { p, planet_turns, ring_turn })
    }

    pub fn planet_centre(&self, i: usize) -> [f64; 2] {
        let th = 2.0 * PI * i as f64 / f64::from(self.p.planets);
        let a = self.p.carrier_radius();
        [a * th.cos(), a * th.sin()]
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
        mods: mods_of(p, false),
    })
    .map_err(refuse)?;
    let g = &set.p;
    let thickness = p.num("thickness");
    let tag = format!("z{}/{}/{} {}", g.sun_teeth, g.planet_teeth, g.ring_teeth(), size_tag(p, module));
    let sun = Wheel { stem: format!("Sun {tag}"), gear: g.spur(g.sun_teeth), style: Style::Straight, right: true, thickness, crowning: 0.0, bore: Bore::of(p, &SUN_BORE, &fit), hub: None };
    sun.check(&SUN_BORE).map_err(blame("teeth", "sun_teeth"))?;
    const PLANET_BORE: BoreKeys = BoreKeys { size: "planet_bore", shape: "planet_bore", flat: "planet_bore" };
    // A planet turns on its pin: the sliding fit when printed. A machined or custom planet's bore
    // takes the bore clearance alone, as it did before 0.51, and the reply's fit says so.
    let fit = if fit.name == "print" { fit } else { Fit { running: fit.clearance, ..fit } };
    let planet = Wheel { stem: format!("Planet {tag}"), gear: g.spur(g.planet_teeth), style: Style::Straight, right: true, thickness, crowning: 0.0, bore: Bore::round(p.num("planet_bore"), fit.running), hub: None };
    planet.check(&PLANET_BORE).map_err(blame("teeth", "planet_teeth"))?;
    let ring = g.ring();
    ring.bore_outline(set.ring_turn).map_err(refuse)?;
    let ring_stem = format!("Ring {tag}");

    let mut run = ctx.start(host, &[sun.stem.clone(), planet.stem.clone(), ring_stem.clone()], p)?;
    run.progress(0.05, "sun");
    sun.build(&mut run, ctx, 0.0)?;
    let mut bodies = vec![run.body()];
    run.progress(0.3, "planets");
    // One planet is drawn; the others are placements of the same part.
    let first = planet.build(&mut run, ctx, 0.0)?;
    let planet_body = run.body();
    run.progress(0.6, "ring");
    ring_part(&mut run, ctx, &ring_stem, &ring, thickness, set.ring_turn, None)?;
    let ring_body = run.body();
    let mut centres = Vec::new();
    for i in 0..g.planets as usize {
        let centre = set.planet_centre(i);
        let place = Place::about_z(set.planet_turns[i]).then(&Place::shift([centre[0], centre[1], 0.0]));
        if i == 0 {
            run.place(first, place);
            bodies.push(planet_body.clone());
        } else {
            run.again(first, place)?;
        }
        centres.push(json!([super::round(centre[0]), super::round(centre[1])]));
    }
    bodies.push(ring_body);
    let limit = 2.0 / g.pressure_angle.to_radians().sin().powi(2);
    let mut warnings: Vec<String> = [g.sun_teeth, g.planet_teeth]
        .iter()
        .filter(|&&t| f64::from(t) < limit)
        .map(|t| format!("{t} teeth is below the undercut limit ({limit:.1}): real cut gears would be undercut; these profiles are not"))
        .collect();
    warnings.dedup();
    let mut out = json!({
        "bodies": bodies,
        "sun_teeth": g.sun_teeth,
        "planet_teeth": g.planet_teeth,
        "ring_teeth": g.ring_teeth(),
        "planets": g.planets,
        "module_mm": module,
        "face_width_mm": thickness,
        "carrier_radius_mm": g.carrier_radius(),
        "planet_centres_mm": centres,
        "ratio_ring_fixed": g.ratio(),
        "ratio_note": "ring held: sun to carrier is ratio_ring_fixed : 1; carrier held: sun to ring is ring/sun teeth, reversed; sun held: ring to carrier is 1 + sun/ring teeth",
        "ring_outer_diameter_mm": 2.0 * ring.outer_radius(),
        "warnings": warnings,
        "fit": fit.describe(),
    });
    if let Some(dp) = diametral_pitch(p) {
        out["diametral_pitch"] = json!(dp);
    }
    merge(&mut out, json!({"planets_note": "the planets are placements of one component, so they share its body: change one and all change"}));
    if fit.name == "print" {
        let land = |teeth: u32| g.spur(teeth).tooth().map_or(0.0, |t| 2.0 * t.tip.0 * t.tip.1);
        warn(&mut out, print_notes(module, land(g.sun_teeth).min(land(g.planet_teeth))));
    }
    run.finish(&mut out)?;
    Ok(out)
}
