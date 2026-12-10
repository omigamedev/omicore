//! The rack-and-pinion steering: a rack sliding across the car on a dovetail rail, its pinion the
//! servo saver's ring, the tie rods from its ends to the knuckles. The rack prints flat with its
//! teeth upright and the rail's groove opening on the bed (its 45° walls within the overhang limit,
//! its roof a short bridge); the groove is closed at the rack's right end and runs out through its
//! left one, where the rack slides onto its rail. The rail's plate carries the grid's holes on the
//! side away from the pinion.

use super::balljoint::{self, build_ball, build_link};
use super::knuckle::{self, Knuckle};
use super::steering::{describe, link_between, saver_description, Plan};
use super::{deg, extrude, mm, note, slab, Ctx, Hand, Op};
use crate::ackermann::Drive;
use crate::geometry::{add, round, sub};
use crate::grain;
use crate::gear::Rack;
use crate::grid::Grid;
use crate::model::{Place, Run};
use crate::outline::{polygon, Piece, P};
use crate::parts::{circle, hull, pilot};
use crate::schema::Params;
use crate::sketch::Plane;
use crate::{Failure, Host};
use serde_json::{json, Value};
use std::f64::consts::PI;

/// The rack's module: printed teeth, module 1 or more.
const MODULE: f64 = 1.0;
/// The rack's bar under its teeth, across: room for the rail's groove and its walls.
const BACK: f64 = 7.0;
/// The dovetail rail: its foot's width on the plate, and its height; its flanks lean 45° out.
const RAIL_FOOT: f64 = 2.0;
const RAIL_HEIGHT: f64 = 1.2;

/// The rack worked out, in its own frame: along X, its teeth up +Y with the pitch line on y = 0, its
/// bar below them, its two balls' seats at ±`half` on the bar's middle line.
pub struct RackPlan {
    pub half: f64,
    pub travel: f64,
    pub teeth: u32,
    pub length: f64,
    pub thickness: f64,
    /// The seats' line, below the pitch line.
    pub seat_y: f64,
    /// The groove under the bar: from −`groove` along X, closed there, out through the bar's +X
    /// end, where the rail slides in.
    pub groove: f64,
    pub pinion: (f64, f64),
}

impl RackPlan {
    /// The rail's half-length: with the rack straight on, its ends stop the travel and a millimetre
    /// short of the groove's closed end.
    pub fn rail(&self) -> f64 {
        self.groove - self.travel - 1.0
    }

    /// How far the rack slides each way on its rail before the groove's closed end meets the
    /// rail's end: the travel and the millimetre.
    pub fn slide(&self) -> f64 {
        self.groove - self.rail()
    }
}

/// The groove's closed end, in from the ball seat at that end of the rack.
const GROOVE_IN: f64 = 5.0;

/// The least half spacing of the rack's balls for its travel each way: its groove, closed
/// `GROOVE_IN` in from a seat, holds a rail 5 mm or more each way besides the travel and the
/// millimetre.
pub(super) fn least_half(travel: f64) -> f64 {
    travel + 6.0 + GROOVE_IN
}

pub fn rack_of(plan: &Plan) -> Result<RackPlan, Failure> {
    let Drive::Rack { half } = plan.linkage.drive else { unreachable!("a rack linkage") };
    let travel = plan.throw;
    let pitch = PI * MODULE;
    // Teeth over the pinion's travel each way, and two more pitches.
    let teeth = ((2.0 * travel + 4.0 * pitch) / pitch).ceil() as u32;
    let length = 2.0 * half + 10.0;
    let groove = half - GROOVE_IN;
    if half < least_half(travel) - 1e-9 {
        return Err(Failure::Input("arm", format!("moves the rack {} mm each way, too far for a rail between its ends: shorter steering arms, or a smaller lock", mm(travel))));
    }
    Ok(RackPlan { half, travel, teeth, length, thickness: plan.saver.thickness, seat_y: -1.25 * MODULE - BACK / 2.0, groove, pinion: super::steering::pinion_of(&plan.saver) })
}

/// The groove's section, seen along the rack, from its bottom (z = 0, the bed): the rail's
/// dovetail and the printer's gaps round it, opening on the bed.
fn groove_section(ctx: &Ctx, y: f64) -> Vec<Piece> {
    let pr = &ctx.printer;
    let (foot, top, h) = (RAIL_FOOT / 2.0 + pr.gap, RAIL_FOOT / 2.0 + RAIL_HEIGHT + pr.gap, RAIL_HEIGHT + pr.gap_z);
    vec![polygon(&[[y - foot, -0.5], [y + foot, -0.5], [y + foot, 0.0], [y + top, h], [y - top, h], [y - foot, 0.0]])]
}

/// Builds the rack. Returns its index.
fn build_rack(run: &mut Run, ctx: &Ctx, r: &RackPlan, thread: crate::hardware::Size, stem: &str) -> Result<usize, Failure> {
    let pr = &ctx.printer;
    let (index, name) = run.part(stem)?;
    let hand = Hand::DRAWN;
    // One outline, the bar and its teeth in the middle: the teeth's own outline between its first
    // two and last two points (the ends of its short bar), the whole bar's ends round them.
    let teeth = Rack { teeth: r.teeth, module: MODULE, pressure_angle: 20.0, backlash: crate::bore::print_backlash(MODULE), back: BACK };
    let points = teeth.profile().map_err(|(_, why)| Failure::Input("arm", format!("leaves a rack that cannot be drawn: {why}")))?;
    let (root, half) = (-1.25 * MODULE, r.length / 2.0);
    let mut outline: Vec<P> = vec![[-half, root - BACK], [half, root - BACK], [half, root]];
    outline.extend(points[2..points.len() - 2].iter().map(|p| [p[0] - teeth.length() / 2.0, p[1]]));
    outline.push([-half, root]);
    extrude(run, &name, "body", hand, Plane::Across(0.0), &[polygon(&outline)], 0.0, r.thickness, Op::New, json!({}))?;
    // The groove for the rail under the bar, from short of the right seat out through the left end,
    // where the rail goes in.
    let plane = Plane::Custom { origin: [round(-r.groove), 0.0, 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] };
    extrude(run, &name, "groove", hand, plane, &groove_section(ctx, r.seat_y), 0.0, r.groove + half + 0.5, Op::Cut, json!({}))?;
    let seat = pilot(thread, pr.hole_comp);
    extrude(run, &name, "seats", hand, Plane::Across(-0.5), &[circle([-r.half, r.seat_y], seat / 2.0)], 0.0, r.thickness + 1.0, Op::Cut, json!({}))?;
    // The left seat stands over the groove, which runs out under it: its hole starts two layers
    // over the groove's roof, carried by bridge layers, a slot across the roof a layer high and a
    // square round the hole the next. Its hole through the roof left the roof's bridge with an
    // edge in the air.
    let (roof, layer, half_seat) = (RAIL_HEIGHT + pr.gap_z, pr.layer, seat / 2.0);
    let across = RAIL_FOOT / 2.0 + RAIL_HEIGHT + pr.gap;
    let (x, y) = (r.half, r.seat_y);
    let rect = |w: f64, h: f64| polygon(&[[x - w, y - h], [x + w, y - h], [x + w, y + h], [x - w, y + h]]);
    extrude(run, &name, "seat slot", hand, Plane::Across(round(roof)), &[rect(half_seat, across)], 0.0, layer, Op::Cut, json!({}))?;
    extrude(run, &name, "seat square", hand, Plane::Across(round(roof + layer)), &[rect(half_seat, half_seat)], 0.0, layer, Op::Cut, json!({}))?;
    extrude(run, &name, "left seat", hand, Plane::Across(round(roof + 2.0 * layer)), &[circle([x, y], half_seat)], 0.0, r.thickness - roof - 2.0 * layer + 1.0, Op::Cut, json!({}))?;
    // On the bar's underside between the right seat and the groove's closed end, 2 mm off their
    // line towards the bar's back: 1.5 mm and more from the seat's hole, the groove's corner and
    // the back's edge.
    run.print_face(rack_face(r))?;
    run.layers(ctx.grain("flat, its teeth upright").load(grain::bend("the teeth", grain::Y)).load(grain::pull("the rack", grain::X)).load(grain::thread("the ball seats' pilots", grain::Z)));
    Ok(index)
}

/// Where the rack's print face is marked, in its frame as it prints.
pub fn rack_face(r: &RackPlan) -> [f64; 3] {
    [round(-(r.half + r.groove) / 2.0), round(r.seat_y - 2.0), 0.0]
}

/// Builds the rail's plate: in the rack's frame, its top under the rack's bar, the dovetail rail
/// along it, the grid's holes in a row on the side away from the teeth. Returns its index and how
/// many holes it has.
fn build_rail(run: &mut Run, ctx: &Ctx, r: &RackPlan, grid: Option<Grid>, stem: &str) -> Result<(usize, usize), Failure> {
    let pr = &ctx.printer;
    let (index, name) = run.part(stem)?;
    let hand = Hand::DRAWN;
    let base = 3.0;
    let rail = r.rail();
    // The plate reaches past the rail's ends, which stop short of its rounded corners.
    let plate = rail + 3.0;
    let hole = grid.map_or(0.0, |g| g.drawn(pr.hole_comp));
    let pitch = grid.map_or(10.0, |g| g.pitch);
    // From under the bar's toothed side out past the grid's row.
    let (y0, y1) = (r.seat_y - BACK / 2.0 - (hole + 4.0).max(pitch), r.seat_y + BACK / 2.0 - 0.5);
    let holes: Vec<P> = match grid {
        Some(g) => g.row(g.fits(2.0 * plate, hole / 2.0 + 1.5)).into_iter().map(|x| [x, round(y0 + hole / 2.0 + 2.0)]).collect(),
        None => Vec::new(),
    };
    let outline = |i: f64| {
        let r0 = 2.0f64.min((y1 - y0) / 2.0);
        let mut o = hull(&[[-plate + r0, y0 + r0], [plate - r0, y0 + r0], [plate - r0, y1 - r0], [-plate + r0, y1 - r0]], r0 - i);
        o.extend(holes.iter().map(|&c| circle(c, hole / 2.0 + i)));
        o
    };
    slab(run, &name, "plate", hand, &outline, base, ctx.bed_chamfer(), Op::New)?;
    // The rail: a dovetail along X, its flanks leaning 45° out as it rises.
    let (foot, top) = (RAIL_FOOT / 2.0, RAIL_FOOT / 2.0 + RAIL_HEIGHT);
    let y = r.seat_y;
    // Its foot sunk half a millimetre into the plate, so the two meet in a volume, not a face.
    let section = vec![polygon(&[[y - foot, base - 0.5], [y + foot, base - 0.5], [y + foot, base], [y + top, base + RAIL_HEIGHT], [y - top, base + RAIL_HEIGHT], [y - foot, base]])];
    let plane = Plane::Custom { origin: [round(-rail), 0.0, 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] };
    extrude(run, &name, "rail", hand, plane, &section, 0.0, 2.0 * rail, Op::Join, json!({}))?;
    run.print_face([0.0, round((y1 + r.seat_y + BACK / 2.0 + y0) / 4.0), 0.0])?;
    run.layers(ctx.grain("flat").load(grain::bend("the rail", grain::X)).load(grain::bend("the dovetail's flanks", grain::Y)));
    Ok((index, holes.len()))
}

pub fn build(host: &mut dyn Host, p: &Params, ctx: &Ctx, plan: &Plan) -> Result<Value, Failure> {
    let pr = &ctx.printer;
    let show = p.flag("reference") && !ctx.preview;
    let joints = p.flag("joints") && !ctx.preview;
    let r = rack_of(plan)?;
    let ball = plan.ball;
    let rise = ball.rise();
    let l = &plan.linkage;
    let knuckles: Option<(Knuckle, Knuckle)> = match &plan.knuckle {
        Some(k) => Some((k.clone(), super::steering::knuckle_of(p, ctx, l, plan.lock, true)?)),
        None => None,
    };
    let places = |k: &Knuckle, y: f64| k.to_car().then(&Place::shift([0.0, y, 0.0]));
    let (arm_l, arm_r) = match &knuckles {
        Some((kl, kr)) => {
            let at = |k: &Knuckle, y: f64| places(k, y).point(k.hand().point(add(k.arm_seat().expect("a front knuckle's arm"), [0.0, rise, 0.0])));
            (at(kl, plan.kingpins / 2.0), at(kr, -plan.kingpins / 2.0))
        }
        None => {
            let (bl, br) = l.arm_balls();
            let z = super::sized(p.num("wheel"), 85.0, 20.0, 1.0, ctx.scale) / 2.0 + 8.0;
            ([bl[0], bl[1], z], [br[0], br[1], z])
        }
    };
    let z_ball = (arm_l[2] + arm_r[2]) / 2.0;
    let x_t = (arm_l[0] + arm_r[0]) / 2.0;
    // The rack across the car: its X along the car's Y, its teeth facing back, its seats' line on x_t.
    let bottom = z_ball - rise - r.thickness;
    let at_x = x_t + r.seat_y;
    let rack_place = Place { x: [0.0, 1.0, 0.0], y: [-1.0, 0.0, 0.0], z: [0.0, 0.0, 1.0], at: [round(at_x), 0.0, round(bottom)] };
    let (teeth, pitch_r) = r.pinion;
    let pinion_at = [at_x - pitch_r, 0.0];
    let top = bottom + r.thickness;
    let seat_l = [x_t, r.half, z_ball];
    let seat_r = [x_t, -r.half, z_ball];
    let tie = (crate::geometry::norm(sub(arm_l, seat_l)) + crate::geometry::norm(sub(arm_r, seat_r))) / 2.0;
    let tie_plan = super::steering::link_plan(p, ctx, tie, "Tie rod")?;
    // The tie rods' cups take the arms' studs as caster and KPI tilt them, every way to the lock.
    let tilt = match &knuckles {
        Some(k) => Some(super::steering::check_tilt(p, ctx, plan, k, &tie_plan, &|input: f64, right: bool| add(if right { seat_r } else { seat_l }, [0.0, input, 0.0]))?),
        None => None,
    };
    let saver_name = super::steering::saver_stem(&plan.saver, true);
    let rack_stem = format!("Steering rack m{} x{}", mm(MODULE), r.teeth);
    let rail_stem = "Rack rail".to_string();
    let mut stems = vec![saver_name.clone(), rack_stem.clone(), rail_stem.clone(), super::steering::servo_stem(&plan.servo), balljoint::stud_stem(&ball)];
    stems.extend(balljoint::link_stems(&tie_plan, false));
    if let Some((kl, kr)) = &knuckles {
        stems.extend(knuckle::stems(kl));
        stems.extend(knuckle::stems(kr));
    }
    stems.sort();
    stems.dedup();
    let mut run = ctx.start(host, &stems)?;
    let mut out = json!({"mechanism": "rack", "settings": ctx.describe()});
    let servo = if show {
        let s = super::steering::build_servo(&mut run, &plan.servo)?;
        let base = top - r.thickness + plan.saver.depth - plan.servo.output[1];
        run.place(s, Place::shift([round(pinion_at[0]), 0.0, round(base)]));
        Some(s)
    } else {
        None
    };
    let pinion = super::steering::build_saver(&mut run, ctx, &plan.saver, &[], Some((teeth, pitch_r)), &ball, &saver_name)?;
    // Upside down as it prints, its tooth 0 towards the rack on +X. The rack's teeth are centred
    // half a pitch in from its ends, so an odd number puts a tooth at its middle, where the pinion
    // meets it, and the pinion turns half a tooth to meet it with a gap; an even number puts a gap
    // there, which tooth 0 meets.
    let half_tooth = if r.teeth % 2 == 1 { PI / teeth } else { 0.0 };
    run.place(pinion, Place::about_z(half_tooth).then(&Place::about_x(PI)).then(&Place::shift([round(pinion_at[0]), 0.0, round(top)])));
    let rack = build_rack(&mut run, ctx, &r, ball.thread(), &rack_stem)?;
    run.place(rack, rack_place);
    let (rail, holes) = build_rail(&mut run, ctx, &r, plan.grid, &rail_stem)?;
    run.place(rail, Place::shift([0.0, 0.0, -3.0]).then(&rack_place));
    let first = build_ball(&mut run, ctx, &ball, show)?;
    let mut studs = Vec::new();
    for (k, at) in [seat_l, seat_r].iter().enumerate() {
        let pose = super::steering::stud_place(*at, rise);
        studs.push(match first {
            Some(s) if k == 0 => {
                run.place(s, pose);
                Some(s)
            }
            Some(s) => Some(run.again(s, pose)?),
            None => None,
        });
    }
    let tie_l = build_link(&mut run, ctx, &tie_plan, false, show)?;
    let centre = tie_plan.cup.map_or(0.0, |c| c.centre());
    let (w_l, w_r) = (link_between(seat_l, arm_l, centre), link_between(seat_r, arm_r, centre));
    let mut parts: Vec<usize> = tie_l.ends.to_vec();
    parts.extend(tie_l.rod);
    parts.extend(tie_l.rings.iter().copied());
    parts.sort_unstable();
    parts.dedup();
    let mut copies = Vec::new();
    for part in &parts {
        let own = run.parts()[*part].place;
        copies.push((*part, run.again(*part, own.then(&w_r))?));
        run.place(*part, own.then(&w_l));
    }
    let copy = |part: usize| copies.iter().find(|(p, _)| *p == part).map_or(part, |(_, c)| *c);
    let mut built_knuckles = Vec::new();
    if let Some((kl, kr)) = &knuckles {
        let mut shared = Vec::new();
        for (k, y) in [(kl, plan.kingpins / 2.0), (kr, -plan.kingpins / 2.0)] {
            let mut kout = json!({});
            let b = knuckle::build_knuckle(&mut run, ctx, k, places(k, y), first, &mut shared, show, &mut kout)?;
            built_knuckles.push((k.clone(), y, b));
        }
    }
    if joints {
        if let Some(s) = servo {
            run.fixed(s);
        }
        run.fixed(rail);
        // As far as the rail lets the rack slide, and the pinion as far as that turns it.
        let turn = (r.slide() / pitch_r).to_degrees();
        run.turns_about(pinion, None, [pinion_at[0], pinion_at[1], top], [0.0, 0.0, 1.0], Some((-turn, turn)));
        run.slides_on(rack, Some(rail), Some((-r.slide(), r.slide())));
        run.racked(pinion, rack, pitch_r, false);
        for s in studs.iter().flatten() {
            run.fixed_on(*s, rack);
        }
        for (end, stud, seat, arm_ball, right) in [(tie_l.ends[0], studs[0], seat_l, arm_l, false), (copy(tie_l.ends[0]), studs[1], seat_r, arm_r, true)] {
            run.ball(end, Some(stud.unwrap_or(rack)), seat);
            let other = if right { copy(tie_l.ends[1]) } else { tie_l.ends[1] };
            if other != end {
                run.fixed_on(other, end);
            }
            for part in tie_l.rod.iter().chain(tie_l.rings.iter()) {
                run.fixed_on(if right { copy(*part) } else { *part }, end);
            }
            if let Some((_, _, b)) = built_knuckles.get(if right { 1 } else { 0 }) {
                run.ball(end, Some(b.studs.last().copied().unwrap_or(b.knuckle)), arm_ball);
            }
        }
        for (k, y, b) in &built_knuckles {
            run.turns_about(b.knuckle, None, add(k.car(k.q()), [0.0, *y, 0.0]), k.car_dir(k.k()), Some((-k.lock, k.lock)));
            for s in b.studs.iter().chain(b.extra.iter()) {
                run.fixed_on(*s, b.knuckle);
            }
        }
    }
    describe(&mut out, plan);
    out["linkage"] = json!({
        "rack_mm": {"length": round(r.length), "teeth": r.teeth, "module": MODULE, "balls_apart": round(2.0 * r.half), "travel_each_way": round(r.travel)},
        "pinion": {"teeth": teeth, "pitch_radius_mm": round(pitch_r), "rack_travel_per_turn_mm": round(2.0 * PI * pitch_r)},
        "tie_rods_mm": round(tie),
        "rail": {"length_mm": round(2.0 * r.rail()), "grid_holes": holes, "slides_each_way_mm": round(r.slide()), "goes_in": "at the rack's left end, where its groove opens"},
        "balls_height_mm": round(z_ball),
    });
    if let Some((tilt, swing)) = tilt {
        out["linkage"]["tie_rod_cups_deg"] = json!({"tilt_to_lock": deg(tilt), "swing": deg(swing)});
    }
    let servo_turn = (r.travel / pitch_r).to_degrees();
    out["servo"] = json!({"servo": plan.servo.name, "turn_each_way_deg": deg(servo_turn), "saver": saver_description(&plan.saver)});
    if let Some((kl, _)) = &knuckles {
        let mut k = json!({});
        knuckle::describe(&mut k, kl, &built_knuckles[0].2, ctx);
        out["knuckle"] = json!({"scrub_radius_mm": k["scrub_radius_mm"], "trail_mm": k["trail_mm"], "camber_at_lock_deg": k["camber_at_lock_deg"], "thickness_mm": round(kl.thickness)});
    }
    if let Some(g) = plan.grid {
        out["grid"] = g.describe(p.choice("grid"), pr.hole_comp);
    }
    let mut hardware = vec![ball.hardware(2 + 3 * built_knuckles.len())];
    hardware.push(format!("the servo's own screw through the pinion's hub into its output (Ø{})", mm(2.4)));
    if plan.saver.horn.is_some() {
        hardware.push("2 × M2 × 8 screw through the pinion's hub into the servo's horn".into());
    }
    if tie_plan.rod != "printed" {
        let shank = tie_plan.shank.expect("a link's shank");
        let (rod, _) = balljoint::rod_length(&shank, tie_plan.length);
        hardware.push(format!("2 × {} {} {} mm (tie rods)", shank.thread.name(), if tie_plan.rod == "turnbuckle" { "turnbuckle" } else { "threaded rod" }, mm(rod)));
    }
    out["hardware"] = json!(hardware);
    out["print"] = json!({"orientation": "every part flat: the rack with its teeth upright and its rail's groove opening on the bed, the pinion upside down, its spline opening upward", "material": pr.material, "assembly": "slide the rack onto its rail from the rack's left end, where the groove opens, before screwing in its ball studs"});
    run.finish(&mut out)?;
    if joints {
        out["motion_note"] = json!("drive the pinion's joint to steer: the rack slides on its rail, coupled to the pinion, and the tie rods turn both knuckles");
    }
    let mut notes = vec![super::steering::solved_note(plan)];
    if let Some(n) = super::steering::kingpin_note(p, ctx, plan) {
        notes.push(n);
    }
    note(&mut out, "notes", &notes);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entries::steering;
    use crate::schema::Params;

    #[test]
    fn the_rack_s_face_is_clear_of_its_seat_its_groove_and_its_back() {
        for values in [json!({"mechanism": "rack"}), json!({"mechanism": "rack", "arm": 10, "kingpins": 120}), json!({"mechanism": "rack", "arm": 25, "kingpins": 300, "lock": 40})] {
            let ctx = Ctx::defaults();
            let e = steering::entry();
            let p = Params::check(&e, &values).unwrap();
            let plan = steering::plan(&p, &ctx).unwrap();
            let r = rack_of(&plan).unwrap();
            let f = rack_face(&r);
            // Between the right seat and the groove's closed end.
            let seat = pilot(plan.ball.thread(), ctx.printer.hole_comp) / 2.0;
            let from_seat = (f[0] + r.half).hypot(f[1] - r.seat_y) - seat;
            let mouth = RAIL_FOOT / 2.0 + ctx.printer.gap;
            let from_groove = (f[0] + r.groove).hypot((f[1] - r.seat_y).abs() - mouth);
            let from_back = f[1] - (-1.25 * MODULE - BACK);
            assert!(f[0] < -r.groove && from_seat >= 1.5 && from_groove >= 1.5 && from_back >= 1.5, "{values}: {from_seat} {from_groove} {from_back}");
        }
    }

    #[test]
    fn the_pinion_s_teeth_mesh_with_the_rack_s_as_they_are_placed() {
        use crate::tests::{placed, Fake};
        // Racks of an even and an odd number of teeth: a gap or a tooth at their middle, where the
        // pinion meets them.
        let mut counts = Vec::new();
        for values in [json!({"mechanism": "rack"}), json!({"mechanism": "rack", "lock": 25}), json!({"mechanism": "rack", "arm": 25, "kingpins": 300, "lock": 40})] {
            let mut h = Fake::default();
            crate::entries::execute(&mut h, "steering", &values).unwrap();
            let rack = h.comps.iter().find(|c| c.name.starts_with("Steering rack")).unwrap().name.clone();
            let pinion = h.comps.iter().find(|c| c.name.starts_with("Servo saver pinion")).unwrap().name.clone();
            counts.push(rack.rsplit('x').next().unwrap().parse::<u32>().unwrap() % 2);
            let (rp, pp) = (placed(&h, &rack), placed(&h, &pinion));
            let body = h.sketch(&format!("{rack} body profile")).unwrap();
            let gear = h.sketch(&format!("{pinion} pinion profile")).unwrap();
            // The pinion's outline, placed, in the rack's frame: none of it in the rack's teeth.
            let into_rack = rp.inverse();
            let deepest = crate::tests::along(&gear)
                .into_iter()
                .map(|p| {
                    let q = into_rack.point(pp.point([p[0], p[1], 0.0]));
                    crate::outline::clearance(&body, [q[0], q[1]])
                })
                .fold(f64::NEG_INFINITY, f64::max);
            assert!(deepest <= 0.01, "{values}: the pinion's teeth lie {deepest} mm into the rack's");
        }
        assert!(counts.contains(&0) && counts.contains(&1), "{counts:?}");
    }

    #[test]
    fn the_rack_slides_onto_its_rail_through_its_groove_s_open_end_and_no_further_than_the_rail_lets_it() {
        use crate::tests::{feature, Fake};
        for values in [json!({"mechanism": "rack"}), json!({"mechanism": "rack", "arm": 25, "kingpins": 300, "lock": 40})] {
            let mut h = Fake::default();
            crate::entries::execute(&mut h, "steering", &values).unwrap();
            let rack = h.comps.iter().find(|c| c.name.starts_with("Steering rack")).unwrap().name.clone();
            // The bar's ends, and where the groove under it runs along it.
            let body = h.sketch(&format!("{rack} body profile")).unwrap();
            let end = body.iter().flat_map(|p| p.sample(0.1)).map(|p| p[0].abs()).fold(0.0, f64::max);
            let along = |name: &str| {
                let x0 = feature(&h, &format!("{name} profile")).args["plane"]["plane"]["origin"][0].as_f64().unwrap();
                (x0, x0 + feature(&h, name).args["distance"].as_f64().unwrap())
            };
            let (g0, g1) = along(&format!("{rack} groove"));
            assert!(g0 > -end && g1 >= end, "{values}: the groove runs from {g0} to {g1} in a bar ±{end}");
            // The rail, in the rack's frame straight on, and the slider's limits: the rack's
            // closed end stops at the rail's end.
            let (r0, r1) = along("Rack rail rail");
            assert!(r0 > g0 && r1 < end, "{values}: the rail runs from {r0} to {r1}");
            let slider = h.args("joint.as_built").into_iter().find(|j| j["type"] == json!("slider")).unwrap();
            let limits = &slider["limits"][0];
            let most = limits[0].as_f64().unwrap().abs().max(limits[1].as_f64().unwrap().abs());
            assert!(most <= r0 - g0 + 1e-6, "{values}: the rack slides {most} on a rail that lets it {}", r0 - g0);
            // The pinion turns as far as that.
            let pinion = h.args("joint.as_built").into_iter().find(|j| j["type"] == json!("revolute") && j["name"].as_str().unwrap().starts_with("Servo saver")).unwrap();
            let (teeth, pitch_r) = super::super::steering::pinion_of(&steering::plan(&Params::check(&steering::entry(), &values).unwrap(), &Ctx::defaults()).unwrap().saver);
            assert!(teeth > 0.0 && (pinion["limits"][0][1].as_f64().unwrap().to_radians() * pitch_r - most).abs() < 1e-6, "{pinion}");
        }
    }
}
