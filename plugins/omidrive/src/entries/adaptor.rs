//! The adaptor: joins one printed interface to one bought part (the visual plan's p-adaptor).
//!
//! - A shaft sleeve: a bought shaft inside (a motor's D shaft, a steel pin), a printed profile
//!   outside (a hex for a hex-bored gear, a larger round): motor shaft to hex, shaft to shaft, gear
//!   bore to shaft, steel pin sleeve.
//! - A bearing sleeve: puts a bought bearing on a shaft of another size or profile, on a collar
//!   that bears on its inner race.
//! - A ball-stud boss: a thread for a bought ball stud on a base with grid holes.
//! - A spring perch: a seat that centres a bought spring on a shaft or a shock body.
//!
//! Wheel hexes, set-screw hubs, servo-spline hubs and flange hubs are OmiWheels' `hub`; servo horn
//! plates are OmiPower's `servo-mount`.
//!
//! Everything prints standing on its end, the axis vertical: sleeves' walls are perimeters and
//! their bores round; holes across them are teardrops.

use super::{bore_fields, bore_of, check_flat, circle, extrude, place_fields, readme, rect, revolve, round, scaled, shape_key, shape_of, short, warn, BoreKeys, Ctx, Op};
use crate::{Failure, Host};
use omicore::bore::{Bore, Shape};
use omicore::grain;
use omicore::grid::{grid_field, Grid};
use omicore::hardware::{self, Clearance, Size, BEARINGS};
use omicore::kit::{teardrop, Tip};
use omicore::outline::{moved, Move, Piece};
use omicore::schema::{choice, num, opt, Entry, Opt, Params, When};
use omicore::sketch::Plane;
use serde_json::{json, Value};
use std::f64::consts::FRAC_PI_2;

const KINDS: [Opt; 4] = [
    opt("sleeve", "Shaft sleeve").tip("A bought shaft inside, a printed profile outside: a motor's D shaft to a hex, a small shaft in a larger bore, a steel pin in a grid hole").image("pictures/adaptor-sleeve.png"),
    opt("bearing", "Bearing sleeve").tip("A bought bearing on a shaft of another size or profile, on a collar against its inner race").image("pictures/adaptor-bearing.png"),
    opt("ball_stud", "Ball-stud boss").tip("A threaded boss for a bought ball stud, on a base with grid holes: a link's end on a plate").image("pictures/adaptor-ball-stud.png"),
    opt("spring_perch", "Spring perch").tip("A seat that centres a bought spring on a shaft or a shock body").image("pictures/adaptor-spring-perch.png"),
];

const OUTSIDES: [Opt; 5] = [
    opt("hex", "Hexagon").tip("Sized across its flats: for a hex-bored gear, pulley or wheel").image("pictures/bore-hex.png"),
    opt("round", "Round").tip("A plain round: a larger shaft or a bearing's bore").image("pictures/bore-round.png"),
    opt("d", "D (one flat)").tip("Round with a flat, for a part bored for a motor's D shaft").image("pictures/bore-d.png"),
    opt("double_d", "Double D").tip("Round with two flats").image("pictures/bore-double-d.png"),
    opt("square", "Square").tip("Sized across its flats").image("pictures/bore-square.png"),
];

const HOLDS: [Opt; 4] = [
    opt("press", "Press fit").tip("The bought part pressed in with the printer's press fit: no screw").image("pictures/hold-press.png"),
    opt("set_screw", "Set screw through it").tip("A hole across the sleeve where the outer part's set screw reaches through to the shaft").image("pictures/hold-set-screw.png"),
    opt("clamp", "Clamp slit").tip("A slit along one side, so the outer part's set screw or clamp squeezes it onto the shaft").image("pictures/hold-clamp.png"),
    opt("glue", "Glue").tip("A sliding fit with room for glue").image("pictures/hold-glue.png"),
];

const THREADS: [Opt; 3] = [opt("M2", "M2"), opt("M3", "M3"), opt("M4", "M4")];

pub(crate) const BORE: BoreKeys = BoreKeys { size: "bore", shape: "bore_shape", flat: "bore_flat" };

pub fn entry() -> Entry {
    let sleeve = || When::NoneOf("kind", &["bearing", "ball_stud", "spring_perch"]);
    let mut f = vec![choice("kind", "Kind", "sleeve", &KINDS).help("What the bought part is and how it joins the printed one").link(readme::ADAPTORS).section("Adaptor")];
    f.extend(bore_fields(BORE, "Shaft inside (mm, 0 = from the scale)", "The shaft that goes inside, in mm: its diameter, or across its flats; a steel pin's diameter. 0: 5 at 1/10, scaled", "d"));
    f.extend([
        choice("outside", "Outside", "hex", &OUTSIDES).help("The printed profile outside, which the outer part's bore takes as it would its own shaft").when(sleeve()).section("Outside"),
        num("outside_size", "Outside size (mm, 0 = from the scale)", 0.0, 0.0, 60.0)
            .help("Across the outside's flats, or its diameter, in mm: as drawn, with no hole compensation (the outer part's bore has it). 0: 8 at 1/10, scaled")
            .when(sleeve()),
        // The bearings a sleeve goes into, with their sizes, as the bearing entry offers them.
        choice("bearing", "Bearing", "608", &super::bearing::BEARING_OPTS).help("The bought bearing the sleeve goes into: its bore is the sleeve's outside").when(When::Is("kind", "bearing")),
        choice("thread", "Stud thread", "M3", &THREADS).help("The ball stud's thread, tapped straight into the boss").when(When::Is("kind", "ball_stud")),
        num("spring_od", "Spring outside Ø (mm, 0 = from the scale)", 0.0, 0.0, 60.0).help("The bought spring's outside diameter, in mm. 0: 12 at 1/10, scaled").when(When::Is("kind", "spring_perch")),
        num("spring_id", "Spring inside Ø (mm, 0 = 0.7 of the outside)", 0.0, 0.0, 60.0).help("The spring's inside diameter, in mm: the perch's spigot centres it").when(When::Is("kind", "spring_perch")),
        num("length", "Length (mm, 0 = from the parts)", 0.0, 0.0, 100.0)
            .help("A sleeve's length, in mm. 0: 1.5 × its outside, or a bearing's width and its collar")
            .when(When::NoneOf("kind", &["ball_stud", "spring_perch"])),
        choice("hold", "Held by", "press", &HOLDS).help("How the bought shaft stays in the adaptor").link(readme::BORES).when(When::NoneOf("kind", &["ball_stud"])).section("Fit"),
        grid_field().when(When::Is("kind", "ball_stud")),
    ]);
    f.extend(place_fields(None));
    super::entry("adaptor", "Adaptor", "Adaptor", f)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Sleeve,
    Bearing,
    BallStud,
    SpringPerch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    Press,
    SetScrew,
    Clamp,
    Glue,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub kind: Kind,
    pub hold: Hold,
    /// The inside: the bought shaft's bore, as drawn with the hold's fit.
    pub bore: Bore,
    /// The outside, as drawn: a profile (sleeve), a bearing's bore (bearing sleeve).
    pub outside: Bore,
    pub length: f64,
    /// A bearing sleeve's collar: its radius and height.
    pub collar: (f64, f64),
    pub bearing: Option<hardware::Bearing>,
    /// A ball-stud boss: the thread, its tapped hole, the boss's radius and height, the base.
    pub thread: Size,
    pub tap: f64,
    pub boss: (f64, f64),
    pub base: [f64; 3],
    pub grid: Option<(String, Grid)>,
    pub holes: Vec<[f64; 2]>,
    pub hole: f64,
    /// A spring perch: its flange's radius and thickness, the spigot's radius and height.
    pub flange: (f64, f64),
    pub spigot: (f64, f64),
    pub spring: (f64, f64),
    pub comp: f64,
    pub layer: f64,
    pub warnings: Vec<String>,
}

pub fn plan(p: &Params, ctx: &Ctx) -> Result<Plan, Failure> {
    let pr = &ctx.printer;
    let kind = match p.choice("kind") {
        "bearing" => Kind::Bearing,
        "ball_stud" => Kind::BallStud,
        "spring_perch" => Kind::SpringPerch,
        _ => Kind::Sleeve,
    };
    let hold = match p.choice("hold") {
        "set_screw" => Hold::SetScrew,
        "clamp" => Hold::Clamp,
        "glue" => Hold::Glue,
        _ => Hold::Press,
    };
    let fit = match hold {
        Hold::Press => pr.fit_press,
        Hold::Glue => pr.fit_sliding,
        _ => pr.fit_snug,
    };
    let bore = bore_of(p, BORE, ctx.scale.size(5.0, 1.5, 0.5), fit + pr.hole_comp);
    check_flat(&bore, BORE.flat)?;
    let wall = (2.0 * pr.line).max(0.8);
    let mut plan = Plan {
        kind,
        hold,
        bore,
        outside: Bore::NONE,
        length: 0.0,
        collar: (0.0, 0.0),
        bearing: None,
        thread: Size::M3,
        tap: 0.0,
        boss: (0.0, 0.0),
        base: [0.0; 3],
        grid: None,
        holes: Vec::new(),
        hole: 0.0,
        flange: (0.0, 0.0),
        spigot: (0.0, 0.0),
        spring: (0.0, 0.0),
        comp: pr.hole_comp,
        layer: pr.layer,
        warnings: Vec::new(),
    };
    let reach = bore.reach();
    match kind {
        Kind::Sleeve => {
            let shape = shape_of(p.choice("outside"));
            let mut size = scaled(p, "outside_size", ctx, 8.0, 3.0, 0.5);
            if p.num("outside_size") <= 0.0 {
                // Left at 0: half millimetres more until a wall is left round the bore.
                while inscribed(&Bore { shape, size, flat: 0.0, clearance: 0.0 }) - reach < wall - 1e-9 {
                    size += 0.5;
                }
            }
            let outside = Bore { shape, size, flat: 0.0, clearance: 0.0 };
            // What is left round the bore: the outside's inscribed radius.
            let left = inscribed(&outside) - reach;
            if left < wall - 1e-9 {
                return Err(Failure::Input("outside_size", format!("is {size} mm; round the {:.2} mm the shaft's bore reaches, the sleeve needs {:.2} of wall: at least {:.1}", reach, wall, size + 2.0 * (wall - left))));
            }
            plan.outside = outside;
            plan.length = if p.num("length") > 0.0 { p.num("length") } else { ((1.5 * size).max(6.0) * 2.0).round() / 2.0 };
        }
        Kind::Bearing => {
            let b = *BEARINGS.iter().find(|b| b.name == p.choice("bearing")).unwrap_or(&BEARINGS[12]);
            // The sleeve's outside, the printer's press fit in the bearing's bore: printed outsides need no
            // compensation.
            let outside = Bore { shape: Shape::Round, size: b.bore - pr.fit_press, flat: 0.0, clearance: 0.0 };
            if b.bore / 2.0 - reach < wall - 1e-9 {
                return Err(Failure::Input("bearing", format!("is {}, its bore {} mm: a sleeve round the {:.2} mm the shaft reaches needs a bearing with a larger bore", b.name, b.bore, 2.0 * reach)));
            }
            let collar = ((b.bore + 0.3 * (b.outer - b.bore)) / 2.0, ctx.layers(1.2));
            plan.collar = collar;
            plan.outside = outside;
            plan.length = if p.num("length") > 0.0 { p.num("length") } else { round(collar.1 + b.width_shielded) };
            if plan.length < collar.1 + b.width - 1e-9 {
                return Err(Failure::Input("length", format!("is {} mm; the collar and the {} mm bearing need {:.1}", plan.length, b.width, collar.1 + b.width)));
            }
            plan.bearing = Some(b);
        }
        Kind::BallStud => {
            let thread = Size::from_name(p.choice("thread")).unwrap_or(Size::M3);
            let d = thread.diameter();
            plan.thread = thread;
            plan.tap = hardware::machine_screw_cad_hole(thread, hardware::ENGAGEMENT, pr.hole_comp).unwrap_or(0.85 * d + pr.hole_comp);
            plan.boss = (round(1.25 * d + 1.0), round(1.5 * d + 2.0));
            let name = p.choice("grid").to_string();
            plan.grid = Grid::of(&name, ctx.scale).map(|g| (name, g));
            plan.hole = plan.grid.as_ref().map_or(hardware::compensated(Size::M3.clearance(Clearance::Medium), pr.hole_comp), |(_, g)| g.drawn(pr.hole_comp));
            let span = 2.0 * plan.boss.0 + plan.hole + 2.0;
            let spacing = plan.grid.as_ref().map_or(round(span), |(_, g)| g.whole(span));
            plan.holes = vec![[-spacing / 2.0, 0.0], [spacing / 2.0, 0.0]];
            plan.base = [spacing + plan.hole + 3.0, (2.0 * plan.boss.0).max(plan.hole + 3.0), 3.0];
        }
        Kind::SpringPerch => {
            let od = scaled(p, "spring_od", ctx, 12.0, 4.0, 0.5);
            let id = if p.num("spring_id") > 0.0 { p.num("spring_id") } else { round(0.7 * od) };
            if id >= od {
                return Err(Failure::Input("spring_id", format!("is {id} mm; the spring's inside is smaller than its {od} mm outside")));
            }
            let spigot = (id - 0.3) / 2.0;
            if spigot - reach < wall - 1e-9 {
                return Err(Failure::Input("spring_id", format!("is {id} mm; round the {:.2} mm the shaft's bore reaches the spigot needs {:.1} at least", reach, 2.0 * (reach + wall) + 0.3)));
            }
            let height = (0.25 * od).max(2.0);
            if hold == Hold::SetScrew && height < 5.0 {
                plan.warnings.push("the spigot is short for a set screw's hole: the outer part's screw must reach the shaft above it".into());
            }
            plan.spring = (od, id);
            plan.flange = (round(od / 2.0 + 1.0), ctx.layers(1.6));
            plan.spigot = (round(spigot), round(height));
            plan.length = plan.flange.1 + plan.spigot.1;
        }
    }
    Ok(plan)
}

pub fn build(host: &mut dyn Host, p: &Params, ctx: &Ctx) -> Result<Value, Failure> {
    let plan = plan(p, ctx)?;
    let inside = format!("{} {}", shape_key(plan.bore.shape).replace('_', "-"), short(plan.bore.size));
    let stem = match plan.kind {
        Kind::Sleeve => format!("Adaptor {inside} to {} {}", shape_key(plan.outside.shape).replace('_', "-"), short(plan.outside.size)),
        Kind::Bearing => format!("Adaptor {inside} to {}", plan.bearing.map_or("bearing", |b| b.name)),
        Kind::BallStud => format!("Ball-stud boss {}", plan.thread.name()),
        Kind::SpringPerch => format!("Spring perch {} on {inside}", short(plan.spring.0)),
    };
    let mut run = ctx.start(host, std::slice::from_ref(&stem), p.choice("plane"))?;
    let (_, name) = run.part(&stem)?;
    let mut out = json!({"kind": p.choice("kind"), "settings": ctx.describe()});
    let r_in = plan.bore.reach();
    let mut hardware_list = Vec::new();
    match plan.kind {
        Kind::Sleeve | Kind::Bearing => {
            let body = if plan.kind == Kind::Bearing {
                extrude(&mut run, &name, "collar", Plane::Across(0.0), &[circle([0.0, 0.0], plan.collar.0)], plan.collar.1, Op::New, json!({}))?;
                Op::Join
            } else {
                Op::New
            };
            extrude(&mut run, &name, "body", Plane::Across(0.0), &plan.outside.outline([0.0, 0.0], 0.0), plan.length, body, json!({}))?;
            extrude(&mut run, &name, "bore", Plane::Across(-0.5), &plan.bore.outline([0.0, 0.0], 0.0), plan.length + 1.0, Op::Cut, json!({}))?;
            let outer = plan.outside.reach().max(plan.collar.0);
            hold_features(&mut run, &plan, &name, outer)?;
            let at = (r_in + inscribed(&plan.outside).max(plan.collar.0)) / 2.0;
            run.print_face([-round(at), 0.0, 0.0])?;
            // Standing: the shaft twists it about its axis, across its layers, inside the part or
            // the bearing round it.
            let twist = ctx.hub_twist(grain::twist("the sleeve", grain::Z), r_in, inscribed(&plan.outside), plan.bore.size / 2.0);
            let mut g = ctx.grain("standing on its end").load(twist).load(grain::hoop("the bore", grain::Z));
            if plan.bearing.is_some() {
                g = g.load(grain::press("the collar under the bearing's inner race", grain::Z));
            }
            run.layers(g);
            out["sleeve"] = json!({
                "inside": plan.bore.describe(), "outside": plan.outside.describe(), "length_mm": plan.length,
                "wall_mm": round(inscribed(&plan.outside) - r_in),
            });
            if let Some(b) = plan.bearing {
                out["sleeve"]["collar_mm"] = json!({"diameter": round(2.0 * plan.collar.0), "height": plan.collar.1});
                hardware_list.push(format!("1 × {} bearing, {} × {} × {}", b.name, short(b.bore), short(b.outer), short(b.width_shielded)));
            }
        }
        Kind::BallStud => {
            let [w, d, t] = plan.base;
            extrude(&mut run, &name, "base", Plane::Across(0.0), &[rect([-w / 2.0, -d / 2.0], [w / 2.0, d / 2.0])], t, Op::New, json!({}))?;
            extrude(&mut run, &name, "boss", Plane::Across(0.0), &[circle([0.0, 0.0], plan.boss.0)], t + plan.boss.1, Op::Join, json!({}))?;
            let top = t + plan.boss.1;
            let depth = plan.boss.1 + t - 1.0;
            extrude(&mut run, &name, "thread", Plane::Across(top), &[circle([0.0, 0.0], plan.tap / 2.0)], depth, Op::Cut, json!({"direction": "negative"}))?;
            let holes: Vec<Piece> = plan.holes.iter().map(|h| circle(*h, plan.hole / 2.0)).collect();
            extrude(&mut run, &name, "grid holes", Plane::Across(-0.5), &holes, t + 1.0, Op::Cut, json!({}))?;
            // On the bottom, beside the boss's middle, clear of the holes.
            run.print_face([0.0, round(-d / 4.0), 0.0])?;
            // The stud's thread stands in its hole; the boss stands on the base, bent by the ball's
            // load, but the stud's thread reaches down through it past the base's top.
            run.layers(
                ctx.grain("flat on its base")
                    .load(grain::thread("the stud's thread", grain::Z))
                    .load(grain::bend("the boss", grain::Z).steel(format!("the stud's thread, {} long or more, reaches through the boss {} mm or more into the base", short(stud_thread(&plan).0), short(stud_thread(&plan).0 - plan.boss.1))))
                    .load(grain::press("the base under its screws", grain::Z)),
            );
            out["boss"] = json!({"thread": plan.thread.name(), "tapped_hole_drawn_mm": round(plan.tap), "thread_depth_mm": round(depth), "diameter_mm": round(2.0 * plan.boss.0), "height_mm": round(top)});
            out["base_mm"] = json!({"length": round(w), "width": round(d), "thickness": t, "holes": plan.holes, "hole_drawn": round(plan.hole)});
            if let Some((g, grid)) = &plan.grid {
                out["base_mm"]["grid"] = grid.describe(g, plan.comp);
            }
            let (least, most) = stud_thread(&plan);
            hardware_list.push(format!("1 × {} ball stud, its thread {} to {} mm long: screwed in down to its shoulder, it reaches through the boss into the base, short of the hole's end", plan.thread.name(), short(least), short(most)));
        }
        Kind::SpringPerch => {
            let (rf, tf) = plan.flange;
            let (rs, hs) = plan.spigot;
            extrude(&mut run, &name, "flange", Plane::Across(0.0), &[circle([0.0, 0.0], rf)], tf, Op::New, json!({}))?;
            extrude(&mut run, &name, "spigot", Plane::Across(0.0), &[circle([0.0, 0.0], rs)], tf + hs, Op::Join, json!({}))?;
            extrude(&mut run, &name, "bore", Plane::Across(-0.5), &plan.bore.outline([0.0, 0.0], 0.0), tf + hs + 1.0, Op::Cut, json!({}))?;
            // A lead-in on the spigot, so the spring starts over it.
            revolve(&mut run, &name, "spigot lead-in", &[[rs - 0.5, tf + hs], [rs + 0.5, tf + hs], [rs + 0.5, tf + hs - 1.0]], Op::Cut)?;
            hold_features(&mut run, &plan, &name, rs)?;
            run.print_face([-round((r_in + rf) / 2.0), 0.0, 0.0])?;
            run.layers(ctx.grain("standing on its flange").load(grain::press("the flange under the spring", grain::Z)).load(grain::hoop("the bore", grain::Z)));
            out["perch_mm"] = json!({"flange_diameter": round(2.0 * rf), "flange": tf, "spigot_diameter": round(2.0 * rs), "spigot_height": hs, "spring": {"outside": plan.spring.0, "inside": plan.spring.1}});
            hardware_list.push(format!("1 × spring, {} outside, {} inside", short(plan.spring.0), short(plan.spring.1)));
        }
    }
    if plan.kind != Kind::BallStud {
        out["fit"] = json!({"held_by": p.choice("hold"), "bore": plan.bore.describe()});
    }
    out["print"] = json!({"orientation": "standing on its end, the axis vertical: its walls are perimeters and its bore round", "material": "PETG or nylon"});
    if !hardware_list.is_empty() {
        out["hardware"] = json!(hardware_list);
    }
    run.finish(&mut out)?;
    warn(&mut out, &plan.warnings);
    Ok(out)
}

/// The thread a ball stud wants, from the least that reaches from the boss's top a millimetre or
/// more into the base (the boss's height and a millimetre, to the next whole millimetre) to the
/// most its tapped hole takes before the stud bottoms in it (the hole's depth: the boss's height,
/// and the base's less a millimetre).
fn stud_thread(plan: &Plan) -> (f64, f64) {
    ((plan.boss.1 + 1.0).ceil(), round(plan.boss.1 + plan.base[2] - 1.0))
}

/// The radius of the largest circle inside an outside profile.
fn inscribed(b: &Bore) -> f64 {
    match b.shape {
        Shape::D => Bore::d_flat(b.size) - b.size / 2.0,
        Shape::DoubleD => 0.35 * b.size,
        _ => b.size / 2.0,
    }
}

/// What the hold adds: a hole across for the outer part's set screw, or a slit along one side.
fn hold_features(run: &mut omicore::model::Run, plan: &Plan, name: &str, outer: f64) -> Result<(), Failure> {
    let z = match plan.kind {
        Kind::SpringPerch => plan.flange.1 + plan.spigot.1 / 2.0,
        Kind::Bearing => plan.collar.1 + (plan.length - plan.collar.1) / 2.0,
        _ => plan.length / 2.0,
    };
    match plan.hold {
        Hold::SetScrew => {
            let d = hardware::compensated(Size::M3.clearance(Clearance::Medium), plan.comp);
            let tear = moved(&teardrop(d / 2.0, Tip::Pointed, plan.layer / 2.0), Move::at(0.0, [0.0, z]));
            extrude(run, name, "set screw hole", Plane::Facing(FRAC_PI_2, outer + 0.5), &tear, outer + 0.5, Op::Cut, json!({"direction": "negative"}))?;
        }
        Hold::Clamp => {
            extrude(run, name, "slit", Plane::Across(-0.5), &[rect([0.0, -0.4], [outer + 1.0, 0.4])], plan.length + 1.0, Op::Cut, json!({}))?;
        }
        _ => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan_of(v: Value) -> Result<Plan, Failure> {
        let e = entry();
        let p = Params::check(&e, &v).unwrap();
        plan(&p, &Ctx::defaults())
    }

    #[test]
    fn a_motor_shaft_sleeve_leaves_a_wall_round_the_shaft() {
        // A 5 mm D motor shaft pressed into an 8 mm hex.
        let p = plan_of(json!({})).unwrap();
        assert_eq!(p.outside.shape, Shape::Hex);
        assert!((p.bore.size + p.bore.clearance - (5.0 - 0.05 + 0.2)).abs() < 1e-12);
        assert!(inscribed(&p.outside) - p.bore.reach() >= 0.8);
        assert!((p.length - 12.0).abs() < 1e-9);
    }

    #[test]
    fn a_bearing_sleeve_presses_into_the_bore_on_a_collar() {
        let p = plan_of(json!({"kind": "bearing", "bearing": "608", "bore_shape": "hex", "bore": 5})).unwrap();
        assert!((p.outside.size - 8.05).abs() < 1e-12);
        // The collar bears on the inner race: wider than the bore, inside the outer race.
        assert!(2.0 * p.collar.0 > 8.0 && 2.0 * p.collar.0 < 8.0 + 0.5 * (22.0 - 8.0));
        assert!((p.length - (p.collar.1 + 7.0)).abs() < 1e-9);
    }

    #[test]
    fn refusals_name_the_field() {
        let field = |v: Value| match plan_of(v) {
            Err(Failure::Input(f, _)) => f,
            other => panic!("{other:?}"),
        };
        assert_eq!(field(json!({"outside_size": 5})), "outside_size");
        assert_eq!(field(json!({"kind": "bearing", "bearing": "MR63"})), "bearing");
        assert_eq!(field(json!({"kind": "bearing", "length": 3})), "length");
        assert_eq!(field(json!({"kind": "spring_perch", "spring_id": 4})), "spring_id");
        assert_eq!(field(json!({"kind": "spring_perch", "spring_od": 10, "spring_id": 12})), "spring_id");
        assert_eq!(field(json!({"bore_shape": "d", "bore_flat": 1})), "bore_flat");
    }

    #[test]
    fn a_ball_stud_boss_sits_between_grid_holes() {
        let p = plan_of(json!({"kind": "ball_stud"})).unwrap();
        assert_eq!(p.holes.len(), 2);
        assert!((p.holes[1][0] - p.holes[0][0] - 20.0).abs() < 1e-9, "{:?}", p.holes);
        assert!(p.holes[1][0] - p.hole / 2.0 > p.boss.0);
        let toy = plan_of(json!({"kind": "ball_stud", "grid": "toy"})).unwrap();
        assert!(((toy.holes[1][0] - toy.holes[0][0]) / 8.0).fract().abs() < 1e-9);
    }
}
