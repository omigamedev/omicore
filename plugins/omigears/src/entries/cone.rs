//! Cone gears: straight bevel gears, with their mate in mesh, and the members of a hypoid pair.

use super::cylindrical::MATE_BORE_HELP;
use super::{bore_reach, deg, entry, hand_name, hand_tag, on_base, place_fields, readme, refuse, round, Context, PRESSURE_ANGLE, TEETH};
use crate::bore::{bore_fields, fit_fields, Bore, BoreKeys, Shape, BORE};
use crate::gear::{BevelGear, Blank, Hypoid, HypoidMember};
use crate::model::{Place, Run};
use crate::outline::{polygon, Piece};
use crate::schema::{choice, flag, int, num, opt, Entry, Field, Opt, Params, When, FAR};
use crate::sketch::{Plane, Sketch};
use crate::{Failure, Host};
use omicore::grain::{self, Grain};
use serde_json::{json, Value};
use std::f64::consts::{FRAC_PI_2, PI};

fn blank_fields() -> Vec<Field> {
    vec![
        num("face_width", "Face width (mm, 0 = auto)", 0.0, 0.0, FAR).help("The teeth's length along the cone, in mm. Automatic: a third of the cone distance, at most 10 × module"),
        num("back_thickness", "Back thickness (mm, 0 = auto)", 0.0, 0.0, FAR)
            .help("How far the gear reaches behind the tooth roots, along the back cone to its flat back face, in mm. Automatic: 1.5 × module"),
    ]
}

pub fn bevel() -> Entry {
    let mut f = vec![
        int("teeth", "Teeth", 20, 6, 150).help(TEETH),
        int("mate_teeth", "Mating gear's teeth", 20, 6, 150)
            .help("The other gear's teeth, which with this gear's set both cones. 20 with 20 makes a 45° miter pair; the gear with more teeth is the flatter")
            .link(readme::BEVEL),
        num("module", "Module at the large end (mm)", 2.0, 0.1, 50.0).help("The tooth size at the large end, the heel, in mm: the pitch diameter there is module × teeth. 1.5 to 3 prints well"),
        num("pressure_angle", "Pressure angle (°)", 20.0, 10.0, 35.0).help(PRESSURE_ANGLE),
    ];
    f.extend(blank_fields());
    f.extend(bore_fields(&BORE, "Bore (mm, 0 = none)"));
    f.push(flag("mate", "Build the mating gear too", true).help("Builds the other gear of the pair, in mesh, its axis at 90° through the cone apex").section("Mating gear"));
    f.push(num("mate_bore", "Mate's bore (mm, 0 = none)", 0.0, 0.0, FAR).help(MATE_BORE_HELP).when(When::NotOff("mate")));
    f.extend(fit_fields(Some("Backlash (mm)")));
    f.extend(place_fields(Some(Some(When::NotOff("mate")))));
    entry("bevel", "Bevel gear", "Bevel", false, f)
}

pub fn hypoid() -> Entry {
    const MEMBERS: [Opt; 2] = [opt("gear", "Ring gear").image("pictures/hypoid-gear.png"), opt("pinion", "Pinion").image("pictures/hypoid-pinion.png")];
    let mut f = vec![
        choice("member", "Member", "gear", &MEMBERS).help("Which gear of the pair this run builds: run it again for the other, the other inputs unchanged").link(readme::BEVEL),
        int("gear_teeth", "Gear teeth", 37, 6, 150).help("The ring gear's teeth. The ratio is gear / pinion teeth: 37 and 11 make 3.36, as in a car's axle"),
        int("pinion_teeth", "Pinion teeth", 11, 6, 150).help("The pinion's teeth: 8 to 15 is usual"),
        num("module", "Gear module at the heel (mm)", 2.0, 0.1, 50.0).help("The ring gear's tooth size at its large end, in mm. 2 to 3 prints well"),
        num("pressure_angle", "Normal pressure angle (°)", 20.0, 10.0, 35.0).help(PRESSURE_ANGLE),
        num("spiral_angle", "Gear spiral angle (°)", 30.0, 0.0, 45.0).help("How far the gear's teeth curve away from the cone's straight lines, in degrees. 25 to 35 is usual; the pinion's is larger"),
        num("offset", "Offset between the axes (mm)", 8.0, 0.0, FAR).help("How far apart the two shafts pass, in mm: up to a quarter of the gear's pitch diameter. 0 makes a spiral bevel pair"),
        super::hand_field("Pinion hand", "left", "Which way the pinion's teeth spiral; the gear's spiral the other way. Car axles have a left-hand pinion", &super::HANDS),
    ];
    f.extend(blank_fields());
    f.extend(bore_fields(&BORE, "Bore (mm, 0 = none)"));
    f.extend(fit_fields(Some("Normal backlash (mm)")));
    f.extend(place_fields(None));
    entry("hypoid", "Hypoid gear", "Hypoid", false, f)
}

/// The points a preview draws each flank of a cone gear through: straight flanks, one face each,
/// which SolidCraft cuts to the blank several times faster than the involute's (Automatic picks
/// 3 to 40 points, each a face). The run that is kept draws them all.
const PREVIEW_FLANK_POINTS: u32 = 2;

/// The most a printed cone gear's back cone leans from vertical, degrees: it stands on its back
/// face, and a gear with fewer teeth than its mate has a back cone that would lean past it.
pub(crate) const BACK_CONE_LEAN: f64 = 45.0;

/// The flattest pitch cone, its angle from the axis in degrees, whose straight teeth a preview
/// lofts to a section beyond the toe rather than to the apex point: the same faces, which
/// SolidCraft cuts to the blank two to four times faster without hundreds of them meeting at one
/// point. From about 75° SolidCraft's check refuses that cut, so a flatter cone's preview is
/// lofted to the apex, as every run that is kept is.
const PREVIEW_STOPPED_LOFT: f64 = 60.0;

/// One cone gear, ready to build.
struct Cone {
    stem: String,
    bevel: BevelGear,
    blank: Blank,
    section: Vec<Piece>,
    /// A preview's straight teeth are lofted to this section, beyond the toe, not to the apex.
    toe: Option<Vec<Piece>>,
    bore: Bore,
    /// How far spiral teeth turn per mm towards the apex, radians: 0 for straight teeth.
    rate: f64,
}

impl Cone {
    /// Checks the gear and draws its teeth's section, before any command. A round bore is part
    /// of the turned blank; any other shape is cut through it afterwards. A preview draws the
    /// flanks straight. A printed gear's back cone leans no more than [`BACK_CONE_LEAN`] from
    /// vertical, so its heel prints standing on its back face.
    fn of(stem: String, mut bevel: BevelGear, bore: Bore, keys: &BoreKeys, rate: f64, preview: bool, printed: bool) -> Result<Cone, Failure> {
        let points = bevel.auto_points();
        bevel.flank_points = if preview { points.min(PREVIEW_FLANK_POINTS) } else { points };
        // No bore leaves no hole: a bore's reach counts its clearance even when it has no size.
        let in_blank = if bore.is_some() && bore.shape == Shape::Round { 2.0 * bore.reach() } else { 0.0 };
        let blank = bevel.blank(in_blank).map_err(refuse)?;
        let blank = if printed { blank.printable(BACK_CONE_LEAN) } else { blank };
        bore.check(keys, blank.face_radius)?;
        let section = bevel.section_pieces(blank.apex_height - blank.sweep.0, rate).map_err(refuse)?;
        let stopped = preview && rate == 0.0 && bevel.pitch_angle().to_degrees() <= PREVIEW_STOPPED_LOFT;
        let toe = if stopped { Some(bevel.section_pieces(blank.apex_height - blank.sweep.1, rate).map_err(refuse)?) } else { None };
        Ok(Cone { stem, bevel, blank, section, toe, bore, rate })
    }

    /// The section of the teeth below the back face is carried to the apex, then cut to the
    /// turned blank. Straight teeth are lofted to the apex point, so that each side is a plane
    /// through it: the cut to the blank's back and front cones is then one SolidCraft's check
    /// accepts, where a sweep's sides of a nearly flat gear make it refuse the result. Spiral teeth
    /// turn as they go, so they are swept with a twist and a scale.
    fn build(&self, run: &mut Run, ctx: &Context) -> Result<usize, Failure> {
        let (part, name) = run.part(&self.stem)?;
        let blank = &self.blank;
        let (from, to) = blank.sweep;
        run.progress(0.1, "sketching the teeth");
        let section = run.sketch(&Sketch::of(format!("{name} section"), Plane::Across(from), &self.section))?;
        if self.rate == 0.0 {
            let end = match &self.toe {
                // The same planes through the apex, stopped beyond the toe: without the faces all
                // meeting at the apex, SolidCraft cuts them to the blank faster.
                Some(toe) => json!({"sketch": run.sketch(&Sketch::of(format!("{name} apex"), Plane::Across(to), toe))?}),
                None => json!({"sketch": run.sketch(&Sketch::new(format!("{name} apex"), Plane::Across(blank.apex_height)))?, "point": "origin"}),
            };
            run.progress(0.3, "lofting the teeth to the apex");
            run.feature("solid.loft", json!({"sections": [{"sketch": section}, end], "operation": "new", "name": format!("{name} teeth"), "body_name": name}))?;
        } else {
            let scale = (blank.apex_height - to) / (blank.apex_height - from);
            let mut path = Sketch::new(format!("{name} axis"), Plane::Axial);
            path.named_line("axis", [0.0, from], [0.0, to]);
            let path = run.sketch(&path)?;
            run.progress(0.3, "sweeping the teeth towards the apex");
            let twist = deg((self.rate * (to - from)).to_degrees());
            run.feature("solid.sweep", json!({"sketch": section, "path_sketch": path, "path": ["axis"], "scale": round(scale).to_string(), "twist": twist, "operation": "new", "name": format!("{name} teeth"), "body_name": name}))?;
        }
        run.progress(0.6, "cutting to the blank");
        // The blank's half section, through the axis: sketch x is the radius, sketch y the height.
        let outline = run.sketch(&Sketch::of(format!("{name} blank"), Plane::Axial, &[polygon(&blank.corners)]))?;
        let body = run.body();
        run.feature("solid.revolve", json!({"sketch": outline, "axis": "y", "operation": "intersect", "targets": [body], "name": name}))?;
        if self.bore.is_some() && self.bore.shape != Shape::Round {
            run.progress(0.9, "boring");
            let bore = run.sketch(&Sketch::of(format!("{name} bore"), Plane::Across(0.0), &self.bore.outline([0.0, 0.0], 0.0)))?;
            let through = blank.corners.iter().map(|c| c[1]).fold(0.0, f64::max) + 1.0;
            run.feature("solid.extrude", json!({"sketch": bore, "distance": round(through), "operation": "cut", "targets": [body], "name": format!("{name} bore cut")}))?;
        }
        // It stands on its back face, the flat ring behind the teeth: out to the back cone.
        let back = blank.corners.iter().filter(|c| c[1].abs() < 1e-9).map(|c| c[0]).fold(0.0, f64::max);
        run.print_face(on_base(bore_reach(&self.bore), back))?;
        run.layers(self.grain(ctx));
        Ok(part)
    }

    /// Its loads against its layers. It stands on its back, the only way a cone gear prints without
    /// supports: each tooth's height runs square to the pitch cone, which rises as far out of the
    /// layers as the cone's angle from the axis, so a flat pinion's teeth lie in them and a mitre
    /// gear's slant at 45°.
    fn grain(&self, ctx: &Context) -> Grain {
        let delta = self.bevel.pitch_angle();
        let tooth = [delta.cos(), 0.0, delta.sin()];
        let what = format!("the teeth, bent at their roots by the mesh, rising {:.0}° out of the layers with the pitch cone", delta.to_degrees());
        let mut g = ctx.grain("standing on its back").load(grain::bend(what, tooth));
        if self.bore.is_some() {
            g = g.load(grain::hoop("the bore, pushed open by its shaft", grain::Z));
        }
        g
    }

    fn describe(&self) -> Value {
        let b = &self.bevel;
        let mut out = json!({
            "teeth": b.teeth,
            "mate_teeth": b.mate_teeth,
            "module_mm": b.module,
            "pressure_angle_deg": b.pressure_angle,
            "pitch_angle_deg": b.pitch_angle().to_degrees(),
            "pitch_diameter_mm": 2.0 * b.pitch_radius(),
            "outside_diameter_mm": 2.0 * self.blank.heel_tip[0],
            "cone_distance_mm": b.cone_distance(),
            "face_width_mm": b.face(),
            "back_thickness_mm": self.blank.back_thickness,
            "height_mm": self.blank.toe_tip[1].max(self.blank.heel_tip[1]),
            "apex_distance_mm": self.blank.apex_height,
        });
        if self.bore.is_some() {
            out["bore"] = self.bore.describe();
        }
        out
    }
}

pub fn build(host: &mut dyn Host, entry: &str, p: &Params, ctx: &Context) -> Result<Value, Failure> {
    if entry == "hypoid" {
        return build_hypoid(host, p, ctx);
    }
    let module = p.num("module");
    let fit = ctx.fit(p, module);
    let b = BevelGear {
        teeth: p.int("teeth"),
        mate_teeth: p.int("mate_teeth"),
        module,
        pressure_angle: p.num("pressure_angle"),
        backlash: fit.backlash,
        flank_points: 8,
        face_width: p.num("face_width"),
        back_thickness: p.num("back_thickness"),
    };
    let bore = Bore::of(p, &BORE, &fit);
    let stem = format!("Bevel gear z{}:{} m{}", b.teeth, b.mate_teeth, module);
    let printed = fit.made_by_printing();
    let gear = Cone::of(stem.clone(), b.clone(), bore, &BORE, 0.0, ctx.preview, printed)?;
    let mate = if p.flag("mate") {
        const MATE: BoreKeys = BoreKeys { size: "mate_bore", shape: "bore_shape", flat: "bore_flat" };
        let m = BevelGear { teeth: b.mate_teeth, mate_teeth: b.teeth, ..b.clone() };
        let mate_stem = format!("Bevel gear z{}:{} m{}", m.teeth, m.mate_teeth, module);
        let mate_stem = if mate_stem == stem { format!("{mate_stem} mate") } else { mate_stem };
        Some(Cone::of(mate_stem, m, Bore { size: p.num("mate_bore"), flat: 0.0, ..bore }, &MATE, 0.0, ctx.preview, printed).map_err(|e| match e {
            Failure::Input("teeth", why) => Failure::Input("mate_teeth", why),
            Failure::Input("mate_teeth", why) => Failure::Input("teeth", why),
            other => other,
        })?)
    } else {
        None
    };
    let stems: Vec<String> = std::iter::once(gear.stem.clone()).chain(mate.iter().map(|m| m.stem.clone())).collect();
    let mut run = ctx.start(host, &stems, p)?;
    let first = gear.build(&mut run, ctx)?;
    let mut bodies = vec![run.body()];
    let mut out = gear.describe();
    if let Some(m) = &mate {
        let second = m.build(&mut run, ctx)?;
        bodies.push(run.body());
        // The gear stands on its back face with a tooth on +X. The mate's axis lies along -X
        // through the gear's apex, its back face towards +X; the two pitch cones touch along the
        // line from the gear's heel on +X to the apex, below the mate's axis, where the mate is
        // turned to have a gap.
        let turn = PI - PI / f64::from(m.bevel.teeth);
        run.place(second, Place::about_z(turn).then(&Place::about_y(-FRAC_PI_2)).then(&Place::shift([m.blank.apex_height, 0.0, gear.blank.apex_height])));
        if p.flag("joints") {
            run.turns(first);
            run.turns(second);
            run.geared(first, second, f64::from(gear.bevel.teeth), f64::from(m.bevel.teeth), false, false);
        }
        out["mate"] = m.describe();
        out["ratio"] = json!(f64::from(m.bevel.teeth) / f64::from(gear.bevel.teeth));
        out["mating_note"] = json!("the two axes meet at 90 degrees at the cone apex, apex_distance_mm along each gear's axis from its back face");
    } else {
        out["mating_note"] = json!("the mate has teeth and mate_teeth swapped; the two axes meet at 90 degrees at the cone apex, apex_distance_mm along each gear's axis from its back face");
    }
    out["tooth_form"] = json!("spherical involute, 1 module addendum and 1.25 modules dedendum at the heel, tapering to the apex");
    out["body"] = json!(bodies[0]);
    out["bodies"] = json!(bodies);
    out["fit"] = fit.describe();
    run.finish(&mut out)?;
    Ok(out)
}

fn build_hypoid(host: &mut dyn Host, p: &Params, ctx: &Context) -> Result<Value, Failure> {
    let fit = ctx.fit(p, p.num("module"));
    let h = Hypoid {
        gear_teeth: p.int("gear_teeth"),
        pinion_teeth: p.int("pinion_teeth"),
        module: p.num("module"),
        pressure_angle: p.num("pressure_angle"),
        spiral_angle: p.num("spiral_angle"),
        offset: p.num("offset"),
        backlash: fit.backlash,
        flank_points: 8,
        face_width: p.num("face_width"),
        back_thickness: p.num("back_thickness"),
    };
    let build_pinion = p.choice("member") == "pinion";
    // `hand` is the pinion's; the gear takes the other hand.
    let pinion_right = p.choice("hand") == "right";
    let (gear, pinion) = h.members().map_err(refuse)?;
    let (member, right) = if build_pinion { (&pinion, pinion_right) } else { (&gear, !pinion_right) };
    let hand = if right { 1.0 } else { -1.0 };
    let stem = format!("Hypoid {} z{}:{} m{} E{} {}", if build_pinion { "pinion" } else { "gear" }, h.gear_teeth, h.pinion_teeth, h.module, h.offset, hand_tag(right));
    let cone = Cone::of(stem.clone(), member.bevel.clone(), Bore::of(p, &BORE, &fit), &BORE, member.twist_rate() * hand, ctx.preview, fit.made_by_printing())?;
    let mut run = ctx.start(host, std::slice::from_ref(&stem), p)?;
    cone.build(&mut run, ctx)?;
    let body = run.body();
    // The other member's blank is only checked when it is built, with its own inputs.
    let facts = |m: &HypoidMember| {
        let blank = m.bevel.blank(0.0).ok();
        json!({
            "teeth": m.bevel.teeth,
            "heel_module_mm": m.bevel.module,
            "spiral_angle_deg": m.spiral.to_degrees(),
            "pitch_angle_deg": m.bevel.pitch_angle().to_degrees(),
            "pitch_diameter_mm": 2.0 * m.bevel.pitch_radius(),
            "cone_distance_mm": m.bevel.cone_distance(),
            "apex_distance_mm": blank.as_ref().map(|b| b.apex_height),
            "back_thickness_mm": blank.as_ref().map(|b| b.back_thickness),
        })
    };
    let mut out = json!({
        "body": body,
        "member": if build_pinion { "pinion" } else { "gear" },
        "hand": hand_name(right),
        "twist_deg": member.twist.to_degrees() * hand,
        "offset_mm": h.offset,
        "offset_angle_deg": h.offset_angle().to_degrees(),
        "face_width_mm": member.bevel.face(),
        "ratio": f64::from(h.gear_teeth) / f64::from(h.pinion_teeth),
        "gear": facts(&gear),
        "pinion": facts(&pinion),
        "mating_note": "run the entry again with the other member and the same inputs; the axes cross at 90 degrees, offset_mm apart, each apex about apex_distance_mm from its member's back face",
        "approximation": "spiral bevel members sized by first-order hypoid rules (offset angle, pinion spiral angle, enlarged pinion); pitch cones are those of a bevel pair and the flanks are not machine-generated, so expect to tune backlash and placement",
        "fit": fit.describe(),
    });
    run.finish(&mut out)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use crate::outline::Piece;
    use crate::tests::Fake;
    use serde_json::{json, Value};

    /// How far from vertical the back cone of a cone gear's blank leans, as its sketch draws it:
    /// the side that rises from the back face's outer corner, degrees.
    fn back_cone_lean(h: &Fake, part: &str) -> f64 {
        let pieces = h.sketch(&format!("{part} blank")).unwrap_or_else(|| panic!("no blank for {part}"));
        let sides: Vec<([f64; 2], [f64; 2])> = pieces.iter().filter_map(|p| if let Piece::Line(v) = p { Some((v[0], v[v.len() - 1])) } else { None }).collect();
        let foot = sides.iter().flat_map(|(a, b)| [*a, *b]).filter(|p| p[1].abs() < 1e-9).fold([0.0, 0.0], |far, p| if p[0] > far[0] { p } else { far });
        let up = sides.iter().find_map(|&(a, b)| if a == foot && b[1] > 1e-9 { Some(b) } else if b == foot && a[1] > 1e-9 { Some(a) } else { None }).unwrap();
        (up[0] - foot[0]).atan2(up[1] - foot[1]).to_degrees()
    }

    fn build(entry: &str, params: Value) -> Fake {
        let mut h = Fake::default();
        crate::entries::build(&mut h, entry, &params).unwrap_or_else(|e| panic!("{entry} {params}: {e:?}"));
        h
    }

    #[test]
    fn a_printed_pinion_stands_on_a_back_cone_that_prints() {
        // A 30:15 pair: the gear's back cone leans 90 - 63.4 degrees, within 45 printed or not; the
        // pinion's would lean 63.4, past the overhang limit, so a printed one is turned to 45.
        for fit in ["print", "custom"] {
            let h = build("bevel", json!({"teeth": 30, "mate_teeth": 15, "fit": fit}));
            assert!((back_cone_lean(&h, "Bevel gear z30:15 m2") - 26.565).abs() < 0.01, "{fit}");
            assert!((back_cone_lean(&h, "Bevel gear z15:30 m2") - 45.0).abs() < 1e-4, "{fit}");
        }
        let h = build("bevel", json!({"teeth": 30, "mate_teeth": 15, "fit": "exact"}));
        assert!((back_cone_lean(&h, "Bevel gear z15:30 m2") - 63.435).abs() < 0.01, "a machined pinion keeps its back cone square to the pitch cone");
        // A mitre pair leans 45 degrees either way.
        let h = build("bevel", json!({}));
        assert!((back_cone_lean(&h, "Bevel gear z20:20 m2") - 45.0).abs() < 1e-4 && (back_cone_lean(&h, "Bevel gear z20:20 m2 mate") - 45.0).abs() < 1e-4);
        // The hypoid pinion, 11 teeth against 37, and its gear.
        let h = build("hypoid", json!({"member": "pinion"}));
        assert!((back_cone_lean(&h, "Hypoid pinion z37:11 m2 E8 LH") - 45.0).abs() < 1e-4);
        let h = build("hypoid", json!({"member": "pinion", "fit": "exact"}));
        assert!(back_cone_lean(&h, "Hypoid pinion z37:11 m2 E8 LH") > 70.0);
        let h = build("hypoid", json!({}));
        assert!(back_cone_lean(&h, "Hypoid gear z37:11 m2 E8 RH") < 20.0);
    }

    #[test]
    fn a_cone_gear_without_a_bore_has_no_hole() {
        // A printed gear's fit gives a bore 0.35 mm of clearance; with no bore there is none, and
        // the blank turns from the axis. A bore is the blank's inner side, at its drawn size.
        let inner = |params: Value| {
            let h = build("bevel", params);
            let blank = h.sketch("Bevel gear z20:20 m2 blank").unwrap();
            blank.iter().filter_map(|p| if let Piece::Line(v) = p { Some(v[0][0].min(v[v.len() - 1][0])) } else { None }).fold(f64::MAX, f64::min)
        };
        assert_eq!(inner(json!({"mate": false})), 0.0);
        assert!((inner(json!({"mate": false, "bore": 6})) - 3.175).abs() < 1e-6);
    }

    #[test]
    fn a_printed_pinion_lies_on_its_larger_back_face() {
        // Its print face's point is midway between the bore and the back face's edge, which the
        // turned back cone moves out.
        let x = |fit: &str| {
            let h = build("bevel", json!({"teeth": 15, "mate_teeth": 30, "bore": 5, "mate": false, "fit": fit}));
            crate::tests::print_points(&h)[0].1[0]
        };
        assert!(x("print") > x("exact") + 0.5, "{} {}", x("print"), x("exact"));
    }
}
