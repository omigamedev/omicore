//! The calibration test pieces the printer command makes (plan 4.4): each a component, flat on the
//! bed and laid out on it, its values in its name. You print them, read off what printed well and
//! enter it in the profile. Every piece prints without support: the overhang fan's and the bridge
//! ladder's steepest overhangs and longest bridges are meant to sag on a printer that can't do them,
//! which is what they measure. The support-free sampler, made when asked, holds each shape of
//! omicore's support-free kit (plan 5.1), to print once and see that they need no support.
//!
//! The outlines are pure geometry, tested natively; [`build`] makes them with SolidCraft commands.

use crate::geom::round;
use omicore::hardware::{self, Clearance, Head, Nut, NutEntry, Size, INSERTS};
use omicore::kit::{self, Tip, Void};
use omicore::model::{Place, Run};
use omicore::outline::{moved, polygon, Move, Outline, Piece, P};
use omicore::settings::{Printer, Settings};
use omicore::sketch::{Plane, Sketch};
use omicore::{Failure, Host};
use serde_json::{json, Value};
use std::f64::consts::SQRT_2;

/// The holes of the hole ladder, nominal: the screws' and the common pins' and drills' sizes.
pub const LADDER: [f64; 8] = [2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0];
/// The press-fit ladder's offsets on the diameter, over the pin and the hole compensation (mm).
pub const PRESS: [f64; 7] = [-0.15, -0.10, -0.05, 0.0, 0.05, 0.10, 0.15];
/// The overhang fan's angles from vertical (degrees).
pub const FAN: [f64; 9] = [35.0, 40.0, 45.0, 50.0, 55.0, 60.0, 65.0, 70.0, 75.0];
/// The bridge ladder's spans (mm).
pub const SPANS: [f64; 7] = [5.0, 7.5, 10.0, 12.5, 15.0, 17.5, 20.0];
/// The gap card's print-in-place gaps (mm).
pub const GAPS: [f64; 7] = [0.15, 0.2, 0.25, 0.3, 0.35, 0.4, 0.5];

/// Room between pieces on the bed, and round the holes of the ladders (mm).
const SPACING: f64 = 6.0;
const WALL: f64 = 3.0;

/// Which pieces to make.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pieces {
    pub ladder: bool,
    /// The press-fit ladder, for a pin of this diameter.
    pub press: Option<f64>,
    pub fan: bool,
    pub bridges: bool,
    pub gaps: bool,
    /// The support-free sampler.
    pub sampler: bool,
}

/// A row of round holes through a plate: each hole's centre along X and its diameter as drawn,
/// and the plate's length and width. Each hole sits `WALL` from its neighbours and the ends.
pub fn ladder_row(drawn: &[f64]) -> (Vec<(f64, f64)>, f64, f64) {
    let mut x = WALL;
    let mut holes = Vec::new();
    for &d in drawn {
        holes.push((round(x + d / 2.0), d));
        x += d + WALL;
    }
    let width = drawn.iter().fold(0.0f64, |a, &b| a.max(b)) + 2.0 * WALL;
    (holes, round(x), round(width))
}

/// The overhang fan, drawn on the XZ plane (x along the bed, y up) and extruded along Y: a base
/// strip `base` thick with a pillar for each angle, and on each pillar's right a wedge whose
/// underside leans that far from vertical over air, `reach` out. Returns the outline, its length
/// and its height.
pub fn fan_outline(angles: &[f64], base: f64, reach: f64) -> (Vec<P>, f64, f64) {
    let (pillar, gap, tip, lift) = (4.0, 2.0, 1.2, 2.0);
    let z0 = base + lift;
    let mut top_edge: Vec<P> = Vec::new();
    let mut x = 2.0;
    let mut tallest = base;
    for &a in angles {
        let rise = reach / a.to_radians().tan();
        let top = z0 + rise + tip;
        tallest = tallest.max(top);
        // Up the pillar's left side, along its top to the wedge's tip, down the tip, back along the
        // underside to the pillar, and down to the base.
        top_edge.extend([[x, base], [x, top], [x + pillar + reach, top], [x + pillar + reach, top - tip], [x + pillar, z0], [x + pillar, base]]);
        x += pillar + reach + gap;
    }
    let length = x;
    let mut outline = vec![[0.0, 0.0], [length, 0.0], [length, base]];
    outline.extend(top_edge.into_iter().rev());
    outline.push([0.0, base]);
    (outline.into_iter().map(|p| p.map(round)).collect(), round(length), round(tallest))
}

/// The bridge ladder, drawn on the XZ plane and extruded along Y: pillars `pillar` wide standing
/// `height` tall, with a bar `bar` thick over them that bridges each span. Returns the outline and
/// its length.
pub fn bridge_outline(spans: &[f64], pillar: f64, height: f64, bar: f64) -> (Vec<P>, f64) {
    let mut bottom = vec![[0.0, 0.0], [pillar, 0.0]];
    let mut x = pillar;
    for &s in spans {
        bottom.extend([[x, height], [x + s, height], [x + s, 0.0], [x + s + pillar, 0.0]]);
        x += s + pillar;
    }
    bottom.extend([[x, height + bar], [0.0, height + bar]]);
    (bottom.into_iter().map(|p| p.map(round)).collect(), round(x))
}

/// The gap card's coin, as a profile in (radius, height) turned about its axis: `t` thick, its rim
/// a 45° ridge `radius` out at mid-height, so the hole holds it.
pub fn coin_profile(radius: f64, t: f64) -> Vec<P> {
    let h = t / 2.0;
    vec![[0.0, 0.0], [radius - h, 0.0], [radius, h], [radius - h, t], [0.0, t]].into_iter().map(|p| p.map(round)).collect()
}

/// The hole a coin turns in, `gap` from it square to its 45° faces, as a profile to turn: it runs a
/// little past both faces of the card, `t` thick.
pub fn coin_hole_profile(radius: f64, t: f64, gap: f64) -> Vec<P> {
    let (h, out, over) = (t / 2.0, radius + gap * SQRT_2, 0.5);
    let r = |z: f64| out - (z - h).abs();
    vec![[0.0, -over], [r(-over), -over], [out, h], [r(t + over), t + over], [0.0, t + over]].into_iter().map(|p| p.map(round)).collect()
}

/// Where each piece goes on the bed: its lower left corner. The pieces (length, width) go in rows
/// along X, a row as wide as the bed's usable width, and the whole is centred on the origin.
pub fn layout(sizes: &[(f64, f64)], usable: f64) -> Vec<[f64; 2]> {
    let mut at = Vec::new();
    let (mut x, mut y, mut row) = (0.0, 0.0, 0.0f64);
    for &(l, w) in sizes {
        if x > 0.0 && x + l > usable {
            (x, y, row) = (0.0, y + row + SPACING, 0.0);
        }
        at.push([x, y]);
        x += l + SPACING;
        row = row.max(w);
    }
    let right = sizes.iter().zip(&at).map(|((l, _), a)| a[0] + l).fold(0.0, f64::max);
    let top = sizes.iter().zip(&at).map(|((_, w), a)| a[1] + w).fold(0.0, f64::max);
    at.iter().map(|a| [round(a[0] - right / 2.0), round(a[1] - top / 2.0)]).collect()
}

/// A text for a number in a name: `0.15`, `-0.1`, `+0.05`.
fn signed(x: f64) -> String {
    if x > 1e-12 {
        format!("+{}", round(x))
    } else {
        format!("{}", round(x))
    }
}

/// One piece made: its part, its size on the bed and what the reply says of it. Each of its bodies
/// is marked to print on its bottom face as it is made ([`Run::print_face`]: not in a preview).
struct Made {
    part: usize,
    size: (f64, f64),
    reply: Value,
}

/// The chamfer round a plate's foot, against elephant's foot: twice it, 0.3 to 0.6 mm (the plan,
/// section 4.4, as the other Omi plugins cut theirs), so a large one never eats the plate's foot or
/// the face it prints on. None when the profile has no elephant's foot.
pub fn foot_chamfer(p: &Printer) -> f64 {
    if p.elephant_foot <= 0.0 {
        return 0.0;
    }
    round((2.0 * p.elephant_foot).clamp(0.3, 0.6))
}

/// The chamfer where a ladder's hole opens on the bed: one and a half times the elephant's foot,
/// 0.3 to 0.5 mm (the plan, section 4.4), so it never runs into the next hole. None without
/// elephant's foot.
pub fn hole_chamfer(p: &Printer) -> f64 {
    if p.elephant_foot <= 0.0 {
        return 0.0;
    }
    round((1.5 * p.elephant_foot).clamp(0.3, 0.5))
}

/// A plate `length` × `width` × `t`, its holes through it, drawn in the part being built: the
/// sketch and the extrude, then chamfers round its foot and its holes' bottom edges against
/// elephant's foot, and `lead_in` round their tops. Returns the body.
fn plate(run: &mut Run, name: &str, (length, width, t): (f64, f64, f64), holes: &[(f64, f64)], p: &Printer, lead_in: f64) -> Result<String, Failure> {
    let mut pieces = vec![polygon(&[[0.0, 0.0], [length, 0.0], [length, width], [0.0, width]])];
    let y = width / 2.0;
    pieces.extend(holes.iter().map(|&(x, d)| Piece::Circle { c: [x, y], r: d / 2.0 }));
    let sketch = run.sketch(&Sketch::of(format!("{name} sketch"), Plane::Across(0.0), &pieces))?;
    let body = run.feature("solid.extrude", json!({"sketch": sketch, "distance": t, "operation": "new", "name": name, "body_name": name}))?;
    // Edges are picked by points in the design's coordinates, on this body alone: the pieces are made at the design's origin, where another body may have edges at the same points.
    let picks = |run: &Run, points: Vec<[f64; 3]>| -> Vec<[f64; 3]> { points.into_iter().map(|q| run.world(q).map(round)).collect() };
    let foot = foot_chamfer(p);
    if foot > 0.0 {
        let edges = picks(run, vec![[length / 2.0, 0.0, 0.0], [length, y, 0.0], [length / 2.0, width, 0.0], [0.0, y, 0.0]]);
        run.feature("solid.chamfer", json!({"edges": edges, "distance": foot, "tangent_chain": false, "body": body, "name": format!("{name} foot chamfer")}))?;
    }
    let bed = hole_chamfer(p);
    if bed > 0.0 {
        let edges = picks(run, holes.iter().map(|&(x, d)| [round(x + d / 2.0), y, 0.0]).collect());
        run.feature("solid.chamfer", json!({"edges": edges, "distance": bed, "body": body, "name": format!("{name} hole chamfer")}))?;
    }
    if lead_in > 0.0 {
        let edges = picks(run, holes.iter().map(|&(x, d)| [round(x + d / 2.0), y, t]).collect());
        run.feature("solid.chamfer", json!({"edges": edges, "distance": lead_in, "body": body, "name": format!("{name} lead-in")}))?;
    }
    run.print_face([WALL / 2.0, WALL / 2.0, 0.0])?;
    Ok(body)
}

fn hole_ladder(run: &mut Run, stem: &str, p: &Printer) -> Result<Made, Failure> {
    let drawn: Vec<f64> = LADDER.iter().map(|d| round(d + p.hole_comp)).collect();
    let (holes, length, width) = ladder_row(&drawn);
    let t = p.snap_up(4.0);
    let (part, name) = run.part(stem)?;
    plate(run, &name, (length, width, t), &holes, p, 0.0)?;
    let rows: Vec<Value> = LADDER.iter().zip(&drawn).map(|(n, d)| json!({"nominal_mm": n, "drawn_mm": d})).collect();
    Ok(Made {
        part,
        size: (length, width),
        reply: json!({"name": name, "holes": rows, "how": "Push a drill bit or a pin of each size into its hole: it should slide in. If they are tight, raise the hole compensation; if loose, lower it. Smallest on the left"}),
    })
}

fn press_ladder(run: &mut Run, stem: &str, p: &Printer, pin: f64) -> Result<Made, Failure> {
    let drawn: Vec<f64> = PRESS.iter().map(|f| round(pin + p.hole_comp + f)).collect();
    let (holes, length, width) = ladder_row(&drawn);
    let t = p.snap_up((1.2 * pin).max(4.0));
    let (part, name) = run.part(stem)?;
    plate(run, &name, (length, width, t), &holes, p, 0.5)?;
    let rows: Vec<Value> = PRESS.iter().zip(&drawn).map(|(f, d)| json!({"fit_mm": f, "drawn_mm": d})).collect();
    Ok(Made {
        part,
        size: (length, width),
        reply: json!({"name": name, "pin_mm": pin, "holes": rows, "how": "Press the pin into each hole from the top, past the 0.5 mm lead-in: the tightest that it still goes into by hand and holds is your press fit. Enter its offset as the press fit; tightest on the left"}),
    })
}

/// A part drawn on the XZ plane and extruded `depth` along +Y. Returns the body.
fn upright(run: &mut Run, name: &str, outline: &[P], depth: f64) -> Result<String, Failure> {
    let sketch = run.sketch(&Sketch::of(format!("{name} sketch"), Plane::Front(0.0), &[polygon(outline)]))?;
    run.feature("solid.extrude", json!({"sketch": sketch, "distance": depth, "direction": "negative", "operation": "new", "name": name, "body_name": name}))
}

fn overhang_fan(run: &mut Run, stem: &str, p: &Printer) -> Result<Made, Failure> {
    let (outline, length, height) = fan_outline(&FAN, p.snap_up(1.2), 6.0);
    let depth = 8.0;
    let (part, name) = run.part(stem)?;
    upright(run, &name, &outline, depth)?;
    run.print_face([1.0, depth / 2.0, 0.0])?;
    Ok(Made {
        part,
        size: (length, depth),
        reply: json!({"name": name, "angles_deg": FAN, "height_mm": height, "how": format!("Each wedge's underside leans further from vertical, 35° on the left to 75° on the right. The steepest that printed clean is your overhang limit; the profile now takes {:.1}°", p.overhang)}),
    })
}

fn bridge_ladder(run: &mut Run, stem: &str, p: &Printer) -> Result<Made, Failure> {
    let (outline, length) = bridge_outline(&SPANS, 4.0, 5.0, p.snap_up(1.2));
    let depth = 8.0;
    let (part, name) = run.part(stem)?;
    upright(run, &name, &outline, depth)?;
    run.print_face([2.0, depth / 2.0, 0.0])?;
    Ok(Made {
        part,
        size: (length, depth),
        reply: json!({"name": name, "spans_mm": SPANS, "how": format!("Each span is a flat bridge, 5 mm on the left to 20 mm on the right. The longest that printed without sagging is your longest bridge; the profile now takes {} mm", p.bridge)}),
    })
}

fn gap_card(run: &mut Run, stem: &str, p: &Printer) -> Result<Made, Failure> {
    let (radius, t) = (4.0, p.snap_up(3.2));
    let pitch = 2.0 * radius + 4.0;
    let (length, width) = (round(GAPS.len() as f64 * pitch + 2.0), round(2.0 * radius + 6.0));
    let y = width / 2.0;
    let (part, name) = run.part(stem)?;
    let card = format!("{name} card");
    let sketch = run.sketch(&Sketch::of(format!("{card} sketch"), Plane::Across(0.0), &[polygon(&[[0.0, 0.0], [length, 0.0], [length, width], [0.0, width]])]))?;
    let card = run.feature("solid.extrude", json!({"sketch": sketch, "distance": t, "operation": "new", "name": card, "body_name": card}))?;
    run.print_face([1.0, 1.0, 0.0])?;
    let mut coins = Vec::new();
    for (i, &g) in GAPS.iter().enumerate() {
        let x = round(1.0 + pitch / 2.0 + i as f64 * pitch);
        // A revolve takes its axis in the design's coordinates.
        let axis = json!({"origin": run.world([x, y, 0.0]).map(round), "dir": run.world_direction([0.0, 0.0, 1.0]).map(round)});
        let shift = |profile: Vec<P>| -> Vec<P> { profile.into_iter().map(|q| [round(x + q[0]), q[1]]).collect() };
        let hole = format!("{name} hole {g}");
        let s = run.sketch(&Sketch::of(format!("{hole} sketch"), Plane::Front(-y), &[polygon(&shift(coin_hole_profile(radius, t, g)))]))?;
        run.feature("solid.revolve", json!({"sketch": s, "axis": axis, "operation": "cut", "targets": [card], "name": hole}))?;
        let coin = format!("{name} coin {g}");
        let s = run.sketch(&Sketch::of(format!("{coin} sketch"), Plane::Front(-y), &[polygon(&shift(coin_profile(radius, t)))]))?;
        let body = run.feature("solid.revolve", json!({"sketch": s, "axis": axis, "operation": "new", "name": coin, "body_name": coin}))?;
        run.print_face([x, y, 0.0])?;
        coins.push(json!({"gap_mm": g, "body": body}));
    }
    Ok(Made {
        part,
        size: (length, width),
        reply: json!({"name": name, "coins": coins, "how": format!("Each coin is held in its hole by a 45° rim, the gap to it square to that rim; the smallest gap's on the left. The smallest whose coin turns free is your print-in-place gap; the profile now takes {} mm", p.gap)}),
    })
}

/// The support-free sampler's block: its length along X and its depth along Y (mm). Its height
/// follows the layer ([`sampler_height`]).
pub const SAMPLER: (f64, f64) = (92.0, 16.0);

/// Where the sampler's shapes stand along X: the voids that open on the bed (a counterbore, a nut
/// pocket, an insert pocket, the blind hole), then the holes lying along Y (a pointed teardrop, a
/// truncated one, a hexagon).
pub const SAMPLER_AT: [f64; 7] = [8.0, 21.0, 34.0, 46.0, 58.0, 70.0, 83.0];

/// The sampler's height: room over the insert pocket, the tallest void, for its four bridge
/// layers and 3 mm more, 12 mm at least, in whole layers.
pub fn sampler_height(p: &Printer, insert_top: f64) -> f64 {
    p.snap_up((insert_top + 4.0 * p.layer + 3.0).max(12.0))
}

/// The support-free sampler (plan 5.1, and omicore's kit): a block with each shape the Omi plugins
/// draw so that a part prints without support, for M3 hardware and the profile's printer, each
/// hole drawn with the hole compensation:
/// - holes lying along Y at mid-height: a pointed teardrop (an M3 clearance hole, under 5 mm), a
///   truncated one (an M5's, 5 mm and more), half a layer taller, and an M3 nut's hexagon with a
///   flat on top;
/// - voids opening on the bed, each ceiling raised to the layer grid, and the M3 clearance hole
///   carried on over each by the kit's hanging hole, four bridge layers: a socket head's
///   counterbore, a nut's hexagonal pocket and an M3 × 5.7 insert's pocket;
/// - a blind M3 hole 6 mm up from the bed, ended by a 90° cone;
/// - 45° chamfers round its foot and the mouths on the bed, against elephant's foot.
///
/// It prints on its bottom, marked so ([`Run::print_face`]).
fn sampler(run: &mut Run, stem: &str, p: &Printer) -> Result<Made, Failure> {
    let (length, width) = SAMPLER;
    let (lh, comp, y) = (p.layer, p.hole_comp, width / 2.0);
    let drawn = |d: f64| round(hardware::compensated(d, comp));
    // The M3 screw's clearance hole, and the M5's for the truncated teardrop.
    let r = drawn(Size::M3.clearance(Clearance::Medium)) / 2.0;
    let r5 = drawn(Size::M5.clearance(Clearance::Medium)) / 2.0;
    let cb = hardware::counterbore(Size::M3, Head::Iso4762).expect("a socket head has a counterbore");
    let nut = hardware::nut_pocket(Size::M3, Nut::Iso4032, NutEntry::Face, lh).expect("an M3 hex nut has a pocket");
    // M3 × 5.7, CNC Kitchen's and Ruthex's usual M3 insert.
    let insert = INSERTS[2];
    let (cb_r, af, ins_r) = (drawn(cb.diameter) / 2.0, drawn(nut.across_flats), round(insert.cad_hole(comp)) / 2.0);
    let tops = [p.snap_up(cb.depth), p.snap_up(nut.depth), p.snap_up(insert.blind_depth(0.0))];
    let height = sampler_height(p, tops[2]);
    let (zc, blind) = (round(height / 2.0), 6.0);
    let at = SAMPLER_AT;
    // The hexagon about a centre, its flats along X, and its corners.
    let hex = |c: P| -> Vec<P> { (0..6).map(|k| omicore::outline::polar(af / 3f64.sqrt(), std::f64::consts::FRAC_PI_3 * f64::from(k))).map(|q| [round(c[0] + q[0]), round(c[1] + q[1])]).collect() };
    let (part, name) = run.part(stem)?;
    let block = run.sketch(&Sketch::of(format!("{name} sketch"), Plane::Across(0.0), &[polygon(&[[0.0, 0.0], [length, 0.0], [length, width], [0.0, width]])]))?;
    let body = run.feature("solid.extrude", json!({"sketch": block, "distance": height, "operation": "new", "name": name, "body_name": name}))?;
    // A cut from a sketch: up from a plane across the block, or along +Y through it from a plane
    // in front of it.
    let cut = |run: &mut Run, label: &str, plane: Plane, outline: &[Piece], distance: f64| -> Result<(), Failure> {
        let sketch = run.sketch(&Sketch::of(format!("{name} {label} sketch"), plane, outline))?;
        let mut args = json!({"sketch": sketch, "distance": round(distance), "operation": "cut", "targets": [body], "name": format!("{name} {label}")});
        if matches!(plane, Plane::Front(_)) {
            args["direction"] = json!("negative");
        }
        run.feature("solid.extrude", args).map(|_| ())
    };
    // The holes lying along Y, their tops up the print.
    let lying: [(&str, f64, Outline); 3] = [
        ("pointed teardrop", at[4], kit::teardrop(r, Tip::Pointed, lh / 2.0)),
        ("truncated teardrop", at[5], kit::teardrop(r5, Tip::Truncated, lh / 2.0)),
        ("hexagon", at[6], kit::flat_top_hex(af)),
    ];
    for (label, x, outline) in &lying {
        cut(run, label, Plane::Front(1.0), &moved(outline, Move::at(0.0, [*x, zc])), width + 2.0)?;
    }
    // The voids on the bed, each from under it up to its ceiling, then the hanging hole's four
    // layers and the screw hole on up through the top.
    let voids = [
        ("counterbore", at[0], Void::Circle { c: [at[0], y], r: cb_r }),
        ("nut pocket", at[1], Void::Polygon(hex([at[1], y]))),
        ("insert pocket", at[2], Void::Circle { c: [at[2], y], r: ins_r }),
    ];
    for ((label, x, void), top) in voids.iter().zip(tops) {
        let outline = match void {
            Void::Circle { c, r } => vec![Piece::Circle { c: *c, r: *r }],
            Void::Polygon(corners) => vec![polygon(corners)],
        };
        cut(run, label, Plane::Across(-1.0), &outline, top + 1.0)?;
        let layers = kit::hanging_hole([*x, y], r, void, top, lh);
        for (k, layer) in layers.iter().enumerate().filter(|(_, l)| !l.outline.is_empty()) {
            cut(run, &format!("{label} bridge {}", k + 1), Plane::Across(layer.z.0), &layer.outline, layer.z.1 - layer.z.0)?;
        }
        let from = layers.last().map_or(top, |l| l.z.1);
        cut(run, &format!("{label} screw hole"), Plane::Across(from), &[Piece::Circle { c: [*x, y], r }], height + 1.0 - from)?;
    }
    // The blind hole, turned about its axis: up from the bed and closed by a 90° cone.
    let x = at[3];
    let profile = [[x, -1.0], [x + r, -1.0], [x + r, blind], [x, round(blind + kit::end_cone_height(r))]];
    let axis = json!({"origin": run.world([x, y, 0.0]).map(round), "dir": run.world_direction([0.0, 0.0, 1.0]).map(round)});
    let sketch = run.sketch(&Sketch::of(format!("{name} blind hole sketch"), Plane::Front(-y), &[polygon(&profile)]))?;
    run.feature("solid.revolve", json!({"sketch": sketch, "axis": axis, "operation": "cut", "targets": [body], "name": format!("{name} blind hole")}))?;
    // 45° chamfers on the bed: round the foot, and round the mouths of what opens there. Edges are
    // picked by points in the design's coordinates, as the plates' are.
    let picks = |run: &Run, points: Vec<[f64; 3]>| -> Vec<[f64; 3]> { points.into_iter().map(|q| run.world(q).map(round)).collect() };
    let (foot, mouth) = (foot_chamfer(p), hole_chamfer(p));
    if foot > 0.0 {
        let edges = picks(run, vec![[length / 2.0, 0.0, 0.0], [length, y, 0.0], [length / 2.0, width, 0.0], [0.0, y, 0.0]]);
        run.feature("solid.chamfer", json!({"edges": edges, "distance": foot, "tangent_chain": false, "body": body, "name": format!("{name} foot chamfer")}))?;
    }
    if mouth > 0.0 {
        let corners = hex([at[1], y]);
        let mut mouths = vec![[at[0] + cb_r, y, 0.0], [at[2] + ins_r, y, 0.0], [at[3] + r, y, 0.0]];
        mouths.extend((0..6).map(|k| {
            let (a, b) = (corners[k], corners[(k + 1) % 6]);
            [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, 0.0]
        }));
        let edges = picks(run, mouths);
        run.feature("solid.chamfer", json!({"edges": edges, "distance": mouth, "body": body, "name": format!("{name} mouth chamfer")}))?;
    }
    // Its print face: the bottom, drawn in by its chamfer, less the mouths opened by theirs (the
    // hexagon's by the circle round it), at its deepest along the block's middle.
    let mut face = vec![polygon(&[[foot, foot], [length - foot, foot], [length - foot, width - foot], [foot, width - foot]])];
    face.extend([(at[0], cb_r), (at[2], ins_r), (at[3], r)].map(|(x, radius)| Piece::Circle { c: [x, y], r: radius + mouth }));
    face.push(Piece::Circle { c: [at[1], y], r: af / 3f64.sqrt() + mouth });
    let (point, _) = kit::print_point(&face, [0.0, y], [length, y]).ok_or_else(|| Failure::Input("sampler", "leaves the sampler no flat face to print on".into()))?;
    run.print_face([round(point[0]), round(point[1]), 0.0])?;
    Ok(Made {
        part,
        size: (length, width),
        reply: json!({
            "name": name,
            "height_mm": height,
            "shapes": [
                format!("a pointed teardrop Ø{} and a truncated one Ø{} lying along Y, half a layer taller, and an M3 nut's hexagon {af} across flats with a flat on top, a bridge {:.2} long", round(2.0 * r), round(2.0 * r5), kit::hex_bridge(af)),
                format!("opening on the bed, their ceilings on the layer grid: a counterbore Ø{} × {}, a nut pocket {af} × {} and an insert pocket Ø{} × {}, the Ø{} screw hole carried on over each by four bridge layers, a slot, a square, an octagon and a 16-gon", round(2.0 * cb_r), tops[0], tops[1], round(2.0 * ins_r), tops[2], round(2.0 * r)),
                format!("a blind hole Ø{} up {blind} mm from the bed, ended by a 90° cone", round(2.0 * r)),
                format!("45° chamfers on the bed: {foot} mm round its foot and {mouth} mm round the mouths"),
            ],
            "how": "Print it on its bottom, as it is marked, with no support: every shape should come out clean, the tops of the lying holes closed and the screw holes going on over the bridges. Print check finds nothing to support in it",
        }),
    })
}

/// Makes the pieces asked for, each a component laid out on the bed, and marks each body's print
/// face. `s` is the profile the pieces are drawn for.
pub fn build(host: &mut dyn Host, which: &Pieces, s: &Settings) -> Result<Value, Failure> {
    let p = &s.printer;
    let comp = round(p.hole_comp);
    let mut stems: Vec<(&str, String)> = Vec::new();
    if which.ladder {
        stems.push(("ladder", format!("Hole ladder 2-10 mm {}", signed(comp))));
    }
    if let Some(pin) = which.press {
        stems.push(("press", format!("Press-fit ladder {} mm -0.15 to +0.15", round(pin))));
    }
    if which.fan {
        stems.push(("fan", "Overhang fan 35-75 deg".into()));
    }
    if which.bridges {
        stems.push(("bridges", "Bridge ladder 5-20 mm".into()));
    }
    if which.gaps {
        stems.push(("gaps", "Gap card 0.15-0.5 mm".into()));
    }
    if which.sampler {
        stems.push(("sampler", "Support-free sampler M3".into()));
    }
    let names: Vec<String> = stems.iter().map(|(_, s)| s.clone()).collect();
    // In the design itself, whatever component is active: the pieces' chamfers and print faces
    // are picked by points, and SolidCraft 0.51.2 misplaces such picks in a component placed away
    // from the origin.
    let mut run = Run::start_in_design(host, &names, "XY")?;
    let mut made = Vec::new();
    for (i, (kind, stem)) in stems.iter().enumerate() {
        run.progress(i as f32 / stems.len() as f32, stem);
        made.push(match *kind {
            "ladder" => hole_ladder(&mut run, stem, p)?,
            "press" => press_ladder(&mut run, stem, p, which.press.unwrap_or(5.0))?,
            "fan" => overhang_fan(&mut run, stem, p)?,
            "bridges" => bridge_ladder(&mut run, stem, p)?,
            "sampler" => sampler(&mut run, stem, p)?,
            _ => gap_card(&mut run, stem, p)?,
        });
    }
    let usable = p.usable();
    let at = layout(&made.iter().map(|m| m.size).collect::<Vec<_>>(), usable[0]);
    for (m, a) in made.iter().zip(&at) {
        run.place(m.part, Place::shift([a[0], a[1], 0.0]));
    }
    let mut out = json!({"profile": {"nozzle_mm": p.nozzle, "layer_mm": p.layer, "hole_comp_mm": p.hole_comp, "material": p.material}});
    run.finish(&mut out)?;
    let width = at.iter().zip(&made).map(|(a, m)| a[0] + m.size.0).fold(f64::MIN, f64::max) - at.iter().map(|a| a[0]).fold(f64::MAX, f64::min);
    let depth = at.iter().zip(&made).map(|(a, m)| a[1] + m.size.1).fold(f64::MIN, f64::max) - at.iter().map(|a| a[1]).fold(f64::MAX, f64::min);
    out["pieces"] = json!(made.iter().map(|m| m.reply.clone()).collect::<Vec<_>>());
    out["bed_mm"] = json!({"used": [round(width), round(depth)], "usable": [usable[0], usable[1]]});
    if width > usable[0] + 1e-9 || depth > usable[1] + 1e-9 {
        crate::entries::note(&mut out, "warnings", [format!("the pieces take {:.0} × {:.0} mm, more than the bed's usable {:.0} × {:.0}: print them in two goes", width, depth, usable[0], usable[1])]);
    }
    out["print_notes"] = json!([
        format!("print them in {} with the profile's {} mm layers, as your parts", p.material, p.layer),
        "every piece is marked to print on its bottom face; no supports",
    ]);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use omicore::outline::area;

    #[test]
    fn a_ladders_holes_keep_their_walls() {
        let (holes, length, width) = ladder_row(&[2.2, 3.2, 10.2]);
        assert_eq!(holes, [(4.1, 2.2), (9.8, 3.2), (19.5, 10.2)]);
        assert_eq!((length, width), (27.6, 16.2));
        // Every hole is WALL from its neighbours and the ends.
        for w in holes.windows(2) {
            assert!(((w[1].0 - w[1].1 / 2.0) - (w[0].0 + w[0].1 / 2.0) - WALL).abs() < 1e-9);
        }
    }

    #[test]
    fn the_fans_undersides_lean_their_angles_from_vertical() {
        let (outline, length, height) = fan_outline(&FAN, 1.2, 6.0);
        assert!(area(&outline) > 0.0, "counter-clockwise");
        // Each underside: from the pillar at the wedge's foot, up and out to its tip.
        let mut found = Vec::new();
        for w in outline.windows(2) {
            let (dx, dy) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
            if dx.abs() > 1e-9 && dy.abs() > 1e-9 {
                found.push((dx.abs() / dy.abs()).atan().to_degrees());
            }
        }
        found.sort_by(f64::total_cmp);
        assert_eq!(found.len(), FAN.len());
        for (a, b) in found.iter().zip(FAN) {
            assert!((a - b).abs() < 1e-4, "{a} against {b}");
        }
        // Nine pillars of 4, reaches of 6 and gaps of 2, from 2 in; the 35° wedge is the tallest.
        assert_eq!(length, 2.0 + 9.0 * 12.0);
        assert!((height - (3.2 + 6.0 / 35f64.to_radians().tan() + 1.2)).abs() < 1e-6);
    }

    #[test]
    fn the_bridge_ladder_spans_its_gaps() {
        let (outline, length) = bridge_outline(&SPANS, 4.0, 5.0, 1.2);
        assert_eq!(length, 4.0 * 8.0 + SPANS.iter().sum::<f64>());
        // The bar's underside, at the pillars' height, runs across each span.
        let spans: Vec<f64> = outline.windows(2).filter(|w| w[0][1] == 5.0 && w[1][1] == 5.0).map(|w| w[1][0] - w[0][0]).collect();
        assert_eq!(spans, SPANS);
        // Its area: the bar and the pillars.
        let want = length * 1.2 + 8.0 * 4.0 * 5.0;
        assert!((area(&outline).abs() - want).abs() < 1e-9);
    }

    #[test]
    fn a_coin_turns_in_its_hole_held_by_its_rim_the_gap_away() {
        let (radius, t) = (4.0, 3.2);
        let coin = coin_profile(radius, t);
        for g in GAPS {
            let hole = coin_hole_profile(radius, t, g);
            // The rims are parallel 45° lines; their distance square to them is the gap.
            let (c, h) = (coin[2], hole[2]);
            assert!(((h[0] - c[0]) / SQRT_2 - g).abs() < 1e-6, "{g}");
            // The coin is wider than the hole's mouth on both faces: it stays in.
            let mouth = (radius + g * SQRT_2) - t / 2.0;
            assert!(radius > mouth + 0.5, "{g}");
            // At the bed the gap is open: the coin's foot and the hole's are apart.
            assert!(mouth - coin[1][0] > 0.2, "{g}");
        }
    }

    #[test]
    fn pieces_go_in_rows_across_the_bed_centred_on_its_middle() {
        let sizes = [(100.0, 10.0), (100.0, 20.0), (100.0, 8.0)];
        let at = layout(&sizes, 250.0);
        // Two in the first row, the third in the next; the whole centred.
        assert_eq!(at, [[-103.0, -17.0], [3.0, -17.0], [-103.0, 9.0]]);
        // One piece alone sits on the middle.
        assert_eq!(layout(&[(50.0, 10.0)], 250.0), [[-25.0, -5.0]]);
    }

    #[test]
    fn names_carry_signed_values() {
        assert_eq!((signed(0.2), signed(0.0), signed(-0.1)), ("+0.2".to_string(), "0".to_string(), "-0.1".to_string()));
    }
}
