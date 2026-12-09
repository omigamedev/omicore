//! A worm, and optionally the worm wheel it drives, in mesh.
//!
//! A printed worm is two halves, split along its axis, each printed lying on its cut. Standing on
//! an end, its thread's lower flanks would face down at 90° less the pressure angle, 70° at 20°;
//! lying on the cut, no face of a half leans further from vertical than the lead angle, and the
//! bore, which lies flat too, is a teardrop either way up ([`Bore::lying_outline`]). Two pieces of
//! filament in holes square to the cut line the halves up, and glue holds them. Both ends are
//! chamfered at 45° from the root out past the tips, so the thread runs out to a firm edge, not a
//! sliver thinner than a layer. A machined worm (Exact) is one piece, the shape to machine: a
//! reference body, not printed.

use super::cylindrical::{worm_fields, worm_of, Style, Wheel, WORM_HAND};
use super::{entry, hand_field, hand_name, hand_tag, place_fields, print_notes, readme, refuse, round, warn, Context, HANDS};
use crate::bore::{bore_fields, fit_fields, Bore, BoreKeys, BORE};
use crate::model::{Place, Run};
use crate::outline::{polygon, Outline, Piece, P};
use crate::schema::{int, num, Entry, Params, When, FAR};
use crate::sketch::{Plane, Sketch};
use crate::{Failure, Host};
use omicore::grain;
use serde_json::{json, Value};
use std::f64::consts::{FRAC_PI_2, PI};

/// The pins that line a printed worm's halves up: pieces of 1.75 mm filament (mm).
pub(crate) const FILAMENT: f64 = 1.75;

/// How far inside the root the ends' 45° chamfers start, × the module: the chamfer cuts the core's
/// edge a little, so that it does not meet the root's edge exactly.
const CHAMFER_IN: f64 = 0.1;

/// Where a printed worm's halves take their pins: two holes square to the cut, a quarter of the
/// length in from each end, either side of the bore, so the halves go together only one way.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Pins {
    /// Each hole's centre on the cut: (x, z) in the worm's frame, its axis along Y.
    pub sites: [P; 2],
    /// The hole's radius, as drawn.
    pub radius: f64,
    /// How deep each hole goes into each half to where its 90° cone starts; the cone's tip is a
    /// radius further.
    pub depth: f64,
}

impl Pins {
    /// The pins for a worm of root radius `root` and length `len`, its bore reaching `bore_x` along
    /// the cut, holes `hole` across, a wall at least `wall` thick round each, and the ends'
    /// chamfers starting `chamfer_from` from the axis. None when they do not fit in the core.
    pub fn plan(root: f64, len: f64, bore_x: f64, hole: f64, wall: f64, chamfer_from: f64) -> Option<Pins> {
        let r = hole / 2.0;
        // A wall from the bore, where the core is deepest, and a wall inside the root.
        let x = bore_x + wall + r;
        if x + r > root - wall {
            return None;
        }
        // As deep as leaves a wall under the root at the hole's outer side, and no deeper than
        // twice the filament; at least the filament deep, to hold.
        let depth = (((root - wall).powi(2) - (x + r).powi(2)).max(0.0).sqrt() - r).min(2.0 * FILAMENT);
        // A quarter of the length in from each end: clear of the chamfers (which cut the core
        // from `chamfer_from` out, 45° deeper further in) and of the print face's point at mid-length.
        let z = len / 4.0;
        if depth < FILAMENT || z < 3.0 * r || z - r < (root - wall) - chamfer_from {
            return None;
        }
        Some(Pins { sites: [[x, z], [-x, len - z]], radius: r, depth })
    }

    /// A pin's length: the two holes' depth less a little, so it never holds the halves apart.
    pub fn length(&self) -> f64 {
        2.0 * self.depth - 0.4
    }

    /// The half section of hole `k` in half `side` (+1: y ≥ 0, −1: y ≤ 0), in the plane across
    /// the axis at its height: sketch x along the worm's X, sketch y along its Y, the hole's axis
    /// the line x = its site's x. It starts half a millimetre past the cut, outside the half.
    fn section(&self, k: usize, side: f64) -> Vec<P> {
        let (x, r, d) = (self.sites[k][0], self.radius, self.depth);
        [[x, -0.5], [x + r, -0.5], [x + r, d], [x, d + r]].iter().map(|p| [round(p[0]), round(side * p[1])]).collect()
    }
}

/// What a worm's body is made of, drawn once for the whole worm or once for each half.
struct WormBody<'a> {
    /// The core's section across the axis: the root circle and the bore.
    core: &'a [Piece],
    /// Each start's thread, its section through the axis.
    sections: &'a [Vec<P>],
    /// The half section the worm is turned to its length from ([`ends_section`]).
    ends: &'a [P],
    /// A half's pin holes.
    pins: Option<&'a Pins>,
    len: f64,
    lead: f64,
    right: bool,
}

impl WormBody<'_> {
    /// Builds the worm as the body `body_name` of the part being built, its sketches and features
    /// named from `name`, or the half of it on `side` of its cut along X (+1: y ≥ 0, −1: y ≤ 0)
    /// with its pin holes. Returns the body.
    fn build(&self, run: &mut Run, name: &str, body_name: &str, side: Option<f64>) -> Result<String, Failure> {
        let core = run.sketch(&Sketch::of(format!("{name} core"), Plane::Across(0.0), self.core))?;
        let body = run.feature("solid.extrude", json!({"sketch": core, "distance": round(self.len), "operation": "new", "name": name, "body_name": body_name}))?;
        for (k, section) in self.sections.iter().enumerate() {
            let thread = if self.sections.len() == 1 { format!("{name} thread") } else { format!("{name} thread {}", k + 1) };
            // The section is drawn through the axis: sketch x is the radius, sketch y the height, and
            // the coil climbs the sketch's own y, which is the part's axis wherever the part goes.
            let sketch = run.sketch(&Sketch::of(format!("{thread} section"), Plane::Axial, &[polygon(section)]))?;
            let coil = json!({"sketch": sketch, "axis": {"type": "sketch_axis", "axis": "y"}, "pitch": round(self.lead), "height": round(self.len + 2.0 * self.lead),
                              "clockwise": !self.right, "operation": "join", "targets": [body], "name": thread});
            run.feature("solid.coil", coil)?;
        }
        // Turned to its length about the axis, its ends chamfered: a whole turn, or half of one for
        // a half. A turn goes from the sketch's side towards its normal: -Y from +X (Axial), +Y from
        // -X (AxialAt(PI)).
        let (plane, angle) = match side {
            None => (Plane::Axial, None),
            Some(s) if s > 0.0 => (Plane::AxialAt(PI), Some("180 deg")),
            Some(_) => (Plane::Axial, Some("180 deg")),
        };
        let ends = run.sketch(&Sketch::of(format!("{name} length"), plane, &[polygon(self.ends)]))?;
        let mut turn = json!({"sketch": ends, "axis": "y", "operation": "intersect", "targets": [body], "name": format!("{name} cut to length")});
        if let Some(angle) = angle {
            turn["angle"] = json!(angle);
        }
        run.feature("solid.revolve", turn)?;
        // A half's pin holes, square to its cut, each turned about its axis from a section across
        // the worm at its height.
        if let (Some(pins), Some(side)) = (self.pins, side) {
            for (k, [x, z]) in pins.sites.iter().copied().enumerate() {
                let hole = format!("{name} pin hole {}", k + 1);
                let sketch = run.sketch(&Sketch::of(format!("{hole} section"), Plane::Across(round(z)), &[polygon(&pins.section(k, side))]))?;
                let axis = json!({"origin": run.world([x, 0.0, z]).map(round), "dir": run.world_direction([0.0, 1.0, 0.0]).map(round)});
                run.feature("solid.revolve", json!({"sketch": sketch, "axis": axis, "operation": "cut", "targets": [body], "name": hole}))?;
            }
        }
        Ok(body)
    }
}

/// The half section a worm is turned to its length from: out from the axis past the tips, with a
/// 45° chamfer at each end from `from` (inside the root) out beyond the tips, `beyond`; flat ends
/// when the worm is too short for both. Sketch x is the radius and sketch y the height.
pub(crate) fn ends_section(len: f64, from: f64, tip: f64, beyond: f64) -> Vec<P> {
    let c = beyond - from;
    if 4.0 * (tip - from) > len {
        return vec![[0.0, 0.0], [beyond, 0.0], [beyond, len], [0.0, len]];
    }
    vec![[0.0, 0.0], [from, 0.0], [beyond, c], [beyond, len - c], [from, len], [0.0, len]].into_iter().map(|p| p.map(round)).collect()
}

pub fn worm() -> Entry {
    let wheel = || When::NonZero("wheel_teeth");
    let mut f = worm_fields();
    f.push(hand_field("Hand", "right", WORM_HAND, &HANDS));
    f.push(num("length", "Length (mm, 0 = auto)", 0.0, 0.0, FAR).help("The worm's length in mm. Automatic: six turns of a single thread, 6π × module; at most 40 turns"));
    f.extend(bore_fields(&BORE, "Bore (mm, 0 = none)"));
    f.push(
        int("wheel_teeth", "Worm wheel's teeth (0 = none)", 0, 0, 150)
            .help("Builds the worm wheel in mesh, with this many teeth; the ratio is its teeth over the starts: 30 makes 30:1. 0: the worm alone")
            .link(readme::WORM)
            .section("Worm wheel"),
    );
    f.push(num("wheel_thickness", "Wheel's face width (mm, 0 = auto)", 0.0, 0.0, FAR).help("The wheel's face width in mm. Automatic: 2 × module × √(q + 1)").when(wheel()));
    f.push(num("wheel_bore", "Wheel's bore (mm, 0 = none)", 0.0, 0.0, FAR).help("The wheel's bore in mm, in the same shape as the worm's. 0: none").when(wheel()));
    f.extend(fit_fields(Some("Backlash (mm)")));
    f.extend(place_fields(Some(Some(wheel()))));
    entry("worm", "Worm", "Worm", false, f)
}

pub fn build(host: &mut dyn Host, p: &Params, ctx: &Context) -> Result<Value, Failure> {
    let fit = ctx.fit(p, p.num("module"));
    let w = worm_of(p, fit.backlash)?;
    let right = p.choice("hand") == "right";
    let wc = w.circles();
    let bore = Bore::of(p, &BORE, &fit);
    bore.check(&BORE, wc.root)?;
    // A printed worm is two halves lying on their cut, its bore a teardrop either way up.
    let halves = fit.made_by_printing();
    let hole = if halves { bore.lying_outline([0.0, 0.0]) } else { bore.outline([0.0, 0.0], 0.0) };
    let most = 0.9 * wc.root;
    if halves && crate::outline::reach(&hole) >= most {
        return Err(Failure::Input("bore", format!("is too large for a printed worm: lying in its halves, its teardrop reaches {:.3} mm from the axis, and {most:.3} mm is the most that leaves a wall", crate::outline::reach(&hole))));
    }
    let lead = w.lead();
    let asked = p.num("length");
    let len = if asked > 0.0 { asked } else { 6.0 * PI * w.module };
    if len / lead > 40.0 {
        return Err(Failure::Input("length", format!("must be at most 40 turns of the thread ({:.1} mm)", 40.0 * lead)));
    }
    let chamfer_from = wc.root - CHAMFER_IN * w.module;
    let ends = ends_section(len, chamfer_from, wc.tip, wc.tip + w.module);
    let bore_x = hole.iter().flat_map(|q| q.sample(0.01)).map(|q| q[0].abs()).fold(0.0, f64::max);
    let pins = if halves { Pins::plan(wc.root, len, bore_x, FILAMENT + fit.clearance, ctx.printer.min_wall(), chamfer_from) } else { None };
    // The thread is its axial section coiled one turn per lead round a core cylinder: the exact ZA
    // thread. Each start's section sits a lead below the worm (start k is k axial pitches on),
    // and each coil climbs two leads past its length; turning it to length leaves the thread
    // running out on the 45° chamfer at each end. On the side the sections are drawn, +X, a
    // thread is centred at every whole axial pitch.
    let sections = (0..w.starts).map(|k| w.axial_section(f64::from(k) * PI * w.module - lead)).collect::<Result<Vec<_>, _>>().map_err(refuse)?;
    let stem = format!("Worm m{} x{} {}", w.module, w.starts, hand_tag(right));

    let wheel_teeth = p.int("wheel_teeth");
    let wheel = if wheel_teeth > 0 {
        const KEYS: BoreKeys = BoreKeys { size: "wheel_bore", shape: "bore_shape", flat: "bore_flat" };
        let gear = w.wheel(wheel_teeth);
        let asked = p.num("wheel_thickness");
        let thickness = if asked > 0.0 { asked } else { round(2.0 * w.module * (w.diameter_factor + 1.0).sqrt()) };
        let wheel = Wheel {
            stem: format!("Worm wheel z{} m{} {}", gear.teeth, w.module, hand_tag(right)),
            gear,
            style: Style::Helical,
            right,
            thickness,
            crowning: 0.0,
            bore: Bore { size: p.num("wheel_bore"), flat: 0.0, ..bore },
            hub: None,
        };
        wheel.check(&KEYS).map_err(|(field, why)| Failure::Input(if field == "teeth" { "wheel_teeth" } else { field }, why))?;
        Some(wheel)
    } else {
        None
    };

    let stems: Vec<String> = std::iter::once(stem.clone()).chain(wheel.iter().map(|x| x.stem.clone())).collect();
    let mut run = ctx.start(host, &stems, p)?;
    let (worm_index, name) = run.part(&stem)?;
    let mut core: Outline = vec![Piece::Circle { c: [0.0, 0.0], r: wc.root }];
    core.extend(hole);
    let made = WormBody { core: &core, sections: &sections, ends: &ends, pins: pins.as_ref(), len, lead, right };
    let mut bodies = Vec::new();
    if halves {
        // Each half is the whole worm turned to its length over half a turn, its cut along X; it
        // lies on the cut, which its print face's point marks: in the core, beside the bore,
        // midway between the pins.
        for (k, side) in [(1, 1.0), (2, -1.0)] {
            let half = format!("{name} half {k}");
            run.progress(0.05 + 0.35 * (k - 1) as f32, "half of the worm");
            bodies.push(made.build(&mut run, &half, &half, Some(side))?);
            run.print_face([round((bore_x + wc.root) / 2.0), 0.0, round(len / 2.0)])?;
            // Lying on its cut, a half prints along ±Y: its axis lies in the layers, and so does the
            // thread beside the cut, but the thread at its crown stands across them.
            let mut g = ctx
                .grain("lying on its cut")
                .up([0.0, side, 0.0])
                .load(grain::twist("the core, twisted between where it is driven and the mesh", grain::Z))
                .load(grain::bend("the thread beside the cut, bent by the wheel's push", grain::X))
                .load(grain::bend("the thread at the half's crown, bent by the wheel's push as it turns past", grain::Y));
            if bore.is_some() {
                let wall = wc.root - crate::outline::reach(&core[1..]);
                g = g.load(ctx.walled(grain::hoop("the bore, pushed open by its shaft", grain::Z), wall));
            }
            run.layers(g);
        }
    } else {
        // A machined worm is one piece for a lathe, not a print: standing on an end its thread's
        // lower flank would face down at 90° less the pressure angle (70° at 20°), and lying, its
        // underside. It is drawn as the shape to machine, a reference body as the Omi plugins name
        // the parts they do not print, with no print face and no layer lines; its component keeps
        // its name, and its sketches and features theirs. A worm to print is Made by: 3D printing,
        // in two halves.
        run.progress(0.05, "worm");
        bodies.push(made.build(&mut run, &name, &format!("{name} (reference)"), None)?);
    }
    let mut out = json!({
        "starts": w.starts,
        "hand": hand_name(right),
        "axial_module_mm": w.module,
        "pitch_diameter_mm": 2.0 * wc.pitch,
        "tip_diameter_mm": 2.0 * wc.tip,
        "root_diameter_mm": 2.0 * wc.root,
        "lead_mm": lead,
        "lead_angle_deg": w.lead_angle().to_degrees(),
        "length_mm": len,
        "turns": len / lead,
    });
    if bore.is_some() {
        out["bore"] = bore.describe();
    }
    if halves {
        let mut printed = json!({"halves": bodies, "lying": "each half on its cut along the axis", "chamfered_ends": ends.len() == 6});
        let note = match &pins {
            Some(pin) => {
                printed["pins"] = json!({"count": 2, "filament_mm": FILAMENT, "hole_mm": round(2.0 * pin.radius), "length_mm": round(pin.length())});
                format!(
                    "the worm prints in two halves, each lying on its cut: push two pieces of {FILAMENT} mm filament, {:.1} mm long, into one half's holes, glue the cut faces and press the other half on; the pins line the thread up",
                    pin.length()
                )
            }
            None if bore.is_some() => "the worm prints in two halves, each lying on its cut: its core has no room for pins, so glue the halves together on a rod through the bore, the thread lined up".to_string(),
            None => "the worm prints in two halves, each lying on its cut: its core has no room for pins, so glue the halves together, the thread lined up".to_string(),
        };
        printed["assembly_note"] = json!(note);
        out["printed"] = printed;
    }
    if !halves {
        out["machined"] = json!({
            "body": bodies[0],
            "note": "a machined worm: the shape to turn and mill, a reference body with no print face, which a print check over the design leaves out; standing on an end its thread's lower flank would face down at 90° less the pressure angle, so to print one choose Made by: 3D printing, which makes it in two halves that each lie on their cut",
        });
    }
    if fit.name == "print" {
        // The thread's tip, along the axis: its section's corners at the tip.
        let land = sections[0][2][1] - sections[0][1][1];
        warn(&mut out, print_notes(w.module, land, &ctx.printer));
    }
    if let Some(x) = &wheel {
        run.progress(0.8, "worm wheel");
        // The wheel's teeth lean with the worm's thread where they meet: at the wheel's mid-width,
        // which lies in the plane through the worm's axis. Its profile is turned so that a gap,
        // there, faces the worm.
        let g = &x.gear;
        let twist = g.twist(x.thickness) * if right { 1.0 } else { -1.0 };
        let turn = PI - PI / f64::from(g.teeth) - twist / 2.0;
        let index = x.build(&mut run, ctx, turn)?;
        bodies.push(run.body());
        let centre = wc.pitch + g.circles().pitch;
        // Beside the worm on +X, its axis along +Y, level with the thread nearest the worm's middle.
        let level = (len / 2.0 / (PI * w.module)).round() * PI * w.module;
        run.place(index, Place::about_x(-FRAC_PI_2).then(&Place::shift([centre, -x.thickness / 2.0, level])));
        if p.flag("joints") {
            run.turns(worm_index);
            run.turns(index);
            run.geared(worm_index, index, f64::from(w.starts), f64::from(g.teeth), false, !right);
        }
        out["wheel"] = x.describe();
        out["centre_distance_mm"] = json!(centre);
        out["ratio"] = json!(f64::from(g.teeth) / f64::from(w.starts));
        out["approximation"] = json!("the wheel is a helical gear, not throated: line contact becomes point contact, fine for light loads and printing");
        let self_locking = w.lead_angle().to_degrees() < 5.0;
        out["self_locking_note"] = json!(if self_locking { "the lead angle is under 5 degrees: the wheel is unlikely to drive the worm back" } else { "the lead angle is over 5 degrees: the wheel may drive the worm back" });
    } else {
        out["mating_note"] = json!("the Worm wheel command, or Worm wheel's teeth here, makes the wheel: the same module, starts, diameter factor, pressure angle and hand");
    }
    out["body"] = json!(bodies[0]);
    out["bodies"] = json!(bodies);
    out["fit"] = fit.describe();
    run.finish(&mut out)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{print_points, Fake};

    fn worm(params: Value) -> (Fake, Value) {
        let mut h = Fake::default();
        let out = crate::entries::build(&mut h, "worm", &params).unwrap_or_else(|e| panic!("{params}: {e:?}"));
        (h, out)
    }

    #[test]
    fn a_printed_worm_is_two_halves_each_lying_on_its_cut() {
        let (h, out) = worm(json!({}));
        let halves = ["Worm m2 x1 RH half 1", "Worm m2 x1 RH half 2"];
        assert_eq!((out["components"].clone(), out["bodies"].clone(), out["printed"]["halves"].clone()), (json!(["Worm m2 x1 RH"]), json!(halves), json!(halves)));
        assert_eq!(out["print_faces"], json!(halves));
        // Each half is the whole worm's core and thread, turned to its length over half a turn: the
        // first from -X towards +Y, the second from +X towards -Y, so they meet on the cut y = 0.
        let turns: Vec<&Value> = h.args("solid.revolve").into_iter().filter(|r| r["operation"] == json!("intersect")).collect();
        assert_eq!(turns.len(), 2);
        assert!(turns.iter().all(|t| t["angle"] == json!("180 deg") && t["axis"] == json!("y")));
        let plane = |name: &str| h.timeline.iter().find(|f| f.name == name).unwrap().args["plane"]["plane"]["x_dir"].clone();
        assert_eq!((plane("Worm m2 x1 RH half 1 length"), plane("Worm m2 x1 RH half 2 length")), (json!([-1.0, 0.0, 0.0]), json!([1.0, 0.0, 0.0])));
        assert_eq!(h.args("solid.coil").len(), 2, "each half winds its own thread");
        // Each lies on the cut, its print face's point at mid-length in the core, on y = 0.
        let points = print_points(&h);
        assert_eq!(points.len(), 2);
        assert!(points.iter().all(|(_, p)| p[1] == 0.0 && (p[2] - 6.0 * PI).abs() < 1e-6 && p[0] > 0.0 && p[0] < 7.5), "{points:?}");
        // Two filament pins line them up: a hole in each half at each, square to the cut, a
        // quarter of the length in from either end and either side of the axis, its end a cone.
        let pins = &out["printed"]["pins"];
        assert_eq!((pins["count"].clone(), pins["filament_mm"].clone(), pins["hole_mm"].clone()), (json!(2), json!(1.75), json!(2.1)));
        let holes: Vec<&Value> = h.args("solid.revolve").into_iter().filter(|r| r["operation"] == json!("cut")).collect();
        assert_eq!(holes.len(), 4);
        assert!(holes.iter().all(|r| r["axis"]["dir"] == json!([0.0, 1.0, 0.0])));
        let sites: Vec<[f64; 2]> = holes.iter().map(|r| [r["axis"]["origin"][0].as_f64().unwrap(), r["axis"]["origin"][2].as_f64().unwrap()]).collect();
        assert_eq!(sites[0], sites[2]);
        assert!((sites[0][0] + sites[1][0]).abs() < 1e-9 && (sites[0][1] - 3.0 * PI).abs() < 1e-6 && (sites[1][1] - 9.0 * PI).abs() < 1e-6, "{sites:?}");
        let section = h.sketch("Worm m2 x1 RH half 2 pin hole 1 section").unwrap();
        let ys: Vec<f64> = section.iter().flat_map(|p| p.sample(0.1)).map(|p| p[1]).collect();
        assert!(ys.iter().all(|y| *y <= 0.5 + 1e-9) && ys.iter().any(|y| *y < -1.75), "the second half's holes go into -Y: {ys:?}");
        assert!(out["printed"]["assembly_note"].as_str().unwrap().contains("filament"));
    }

    #[test]
    fn a_printed_worms_bore_is_a_teardrop_either_way_up() {
        // A 5 mm bore, 5.35 drawn: a teardrop flat-topped both ways, 2.675 mm from the axis along
        // Y, the flat 0.83 × its radius wide.
        let (h, out) = worm(json!({"bore": 5}));
        let core = h.sketch("Worm m2 x1 RH half 1 core").unwrap();
        assert_eq!(core[0], Piece::Circle { c: [0.0, 0.0], r: 7.5 }, "the root circle, then the bore");
        let bore = Bore { shape: crate::bore::Shape::Round, size: 5.0, flat: 0.0, clearance: 0.35 };
        let area = |o: &[Piece]| crate::outline::enclosed_area(o, 0.001);
        assert!((area(&core[1..]) - area(&bore.lying_outline([0.0, 0.0]))).abs() < 1e-5);
        let (top, bottom) = core[1..].iter().flat_map(|p| p.sample(0.01)).fold((f64::MIN, f64::MAX), |(t, b), p| (t.max(p[1]), b.min(p[1])));
        assert!((top - 2.675).abs() < 1e-6 && (bottom + 2.675).abs() < 1e-6);
        // The pins still fit beside it, and the print face's point is clear of both.
        assert_eq!(out["printed"]["pins"]["count"], json!(2));
        let x = print_points(&h)[0].1[0];
        assert!(x - 2.675 > 1.0 && 7.5 - x > 1.0, "{x}");
        // A bore that fits the core round but not once it is a teardrop is refused before anything
        // is built: 4.85 mm drawn comes to a point 3.43 mm out, in a core of 3.75 mm.
        let mut h = Fake::default();
        let err = crate::entries::build(&mut h, "worm", &json!({"module": 1, "bore": 4.5})).unwrap_err();
        assert!(matches!(err, Failure::Input("bore", ref why) if why.contains("teardrop")), "{err:?}");
        assert!(crate::tests::untouched(&h));
        let mut h = Fake::default();
        assert!(crate::entries::build(&mut h, "worm", &json!({"module": 1, "bore": 4.5, "fit": "exact"})).is_ok(), "a machined worm's round bore fits");
    }

    #[test]
    fn a_machined_worm_is_one_piece_a_reference_body_not_printed() {
        let (h, out) = worm(json!({"fit": "exact", "bore": 6}));
        // One body in its component of the worm's name, a reference body: no print face, no layer
        // lines, and the reply says why and how to print one.
        assert_eq!((out["bodies"].clone(), out["components"].clone(), out.get("printed")), (json!(["Worm m2 x1 RH (reference)"]), json!(["Worm m2 x1 RH"]), None));
        assert_eq!(h.bodies().into_iter().map(|b| b.0).collect::<Vec<_>>(), ["Worm m2 x1 RH (reference)"]);
        assert!(print_points(&h).is_empty() && out.get("print_faces").is_none(), "{out}");
        assert!(out.get("layer_lines").is_none_or(|l| l.as_array().is_some_and(|l| l.is_empty())), "{out}");
        assert_eq!(out["machined"]["body"], json!("Worm m2 x1 RH (reference)"));
        assert!(out["machined"]["note"].as_str().unwrap().contains("Made by: 3D printing"), "{out}");
        let turn = h.args("solid.revolve");
        assert_eq!(turn.len(), 1);
        assert!(turn[0]["operation"] == json!("intersect") && turn[0].get("angle").is_none(), "a whole turn");
        // Its features keep the worm's name: an edit of one drawn before finds them alike.
        assert_eq!(h.args("solid.extrude")[0]["name"], json!("Worm m2 x1 RH"));
        // With its wheel, the wheel alone is printed, and the joints turn the worm's component.
        let (_, out) = worm(json!({"fit": "exact", "wheel_teeth": 30}));
        assert_eq!(out["print_faces"], json!(["Worm wheel z30 m2 RH"]), "{out}");
        assert_eq!(out["components"], json!(["Worm m2 x1 RH", "Worm wheel z30 m2 RH"]), "{out}");
        assert_eq!(out["joints"], json!(["Worm m2 x1 RH axis", "Worm wheel z30 m2 RH axis"]), "{out}");
        // Its bore is the round one.
        assert_eq!(h.sketch("Worm m2 x1 RH core").unwrap()[1], Piece::Circle { c: [0.0, 0.0], r: 3.0 });
    }

    #[test]
    fn a_worms_ends_are_chamfered_at_45_degrees_from_the_root_past_the_tips() {
        // Root 7.5, tips 12: from 0.2 inside the root out to 14, 6.7 along the axis at each end.
        let s = ends_section(6.0 * PI * 2.0, 7.3, 12.0, 14.0);
        let len = round(12.0 * PI);
        assert_eq!(s, vec![[0.0, 0.0], [7.3, 0.0], [14.0, 6.7], [14.0, round(len - 6.7)], [7.3, len], [0.0, len]]);
        let lean = |a: P, b: P| (b[0] - a[0]).abs().atan2((b[1] - a[1]).abs()).to_degrees();
        assert!((lean(s[1], s[2]) - 45.0).abs() < 1e-6 && (lean(s[3], s[4]) - 45.0).abs() < 1e-6);
        // Too short for both: flat ends.
        assert_eq!(ends_section(15.0, 7.3, 12.0, 14.0), vec![[0.0, 0.0], [14.0, 0.0], [14.0, 15.0], [0.0, 15.0]]);
        let (h, _) = worm(json!({}));
        assert_eq!(h.sketch("Worm m2 x1 RH half 1 length").unwrap().len(), 6, "a hexagon's sides");
    }

    #[test]
    fn a_worms_pins_fit_in_its_core_or_are_left_out() {
        // The default worm, without a bore: a wall from the axis, the holes 3.5 deep (twice the
        // filament) and their cones inside a wall under the root.
        let pins = Pins::plan(7.5, 12.0 * PI, 0.0, 2.1, 0.84, 7.3).unwrap();
        assert!((pins.sites[0][0] - (0.84 + 1.05)).abs() < 1e-9 && (pins.sites[1][0] + pins.sites[0][0]).abs() < 1e-9);
        assert!((pins.sites[0][1] - 3.0 * PI).abs() < 1e-9 && (pins.sites[1][1] - 9.0 * PI).abs() < 1e-9);
        assert_eq!((pins.radius, pins.depth, round(pins.length())), (1.05, 3.5, 6.6));
        for (root, bore_x) in [(7.5, 0.0), (7.5, 2.675), (5.625, 0.0)] {
            let p = Pins::plan(root, 30.0, bore_x, 2.1, 0.84, root - 0.2).unwrap();
            let (x, r, d) = (p.sites[0][0], p.radius, p.depth);
            assert!(x - r >= bore_x + 0.84 - 1e-9 && ((x + r).powi(2) + d * d).sqrt() <= root - 0.84 + 1e-9 && (x * x + (d + r).powi(2)).sqrt() <= root - 0.84 + 1e-9);
            assert!(d >= FILAMENT, "{root} {bore_x}: {d}");
        }
        // A module 1 worm has no room for them, nor a short worm between its chamfers.
        assert_eq!(Pins::plan(3.75, 30.0, 0.0, 2.1, 0.84, 3.65), None);
        assert_eq!(Pins::plan(7.5, 10.0, 0.0, 2.1, 0.84, 7.3), None);
        let (_, out) = worm(json!({"module": 1}));
        assert!(out["printed"].get("pins").is_none() && out["printed"]["assembly_note"].as_str().unwrap().contains("glue"));
    }
}
