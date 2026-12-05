//! The tire: one revolved section that fits its rim's bead seats exactly, hollow for an insert or
//! solid, and its tread's lugs, each drawn flat beside the tread, extruded onto it and repeated
//! round it, then the tire turned round to its outside diameter. It prints in TPU on its outer
//! side, its axis vertical: every face that looks down, the hollow's roof and the lugs' undersides
//! among them and the shoulder's chamfer on the bed, leans 45°, or the printer's overhang limit
//! when that is less.

use super::{closed, entry, insert_field, place_fields, readme, rim_fields, round, section_of, short, tidy, tread_field, warn, Ctx};
use crate::section::{centre, lugs, reach, sag, Class, Section, TireSection, TireShape, Tread};
use crate::{Failure, Host};
use omicore::model::{Place, Run};
use omicore::outline::{Piece, P};
use omicore::schema::{int, num, Entry, Params, When};
use omicore::sketch::{Plane, Sketch};
use serde_json::{json, Value};
use std::f64::consts::PI;

/// How much smaller than the rim's seat a printed TPU bead is, on the diameter, so it grips: the
/// RC notes give 0 to 0.5 (EuroRC's ±0.5 mm match).
pub const BEAD_GRIP: f64 = 0.3;

/// How far a beadlock ring squeezes the tire's outer bead.
pub const SQUEEZE: f64 = 0.3;

/// How far past the tire's outside circle each lug's flat sketch lies: the turning that trims the
/// lugs' tops to the circle then cuts every top through, never touching one along a line.
pub const LUG_LIFT: f64 = 0.1;

pub fn tire() -> Entry {
    // Every condition here holds for the default tread (blocks) and insert (printed), so each is
    // written as none of the other values: SolidCraft keeps the field when a script leaves the
    // tread or the insert out.
    let mut f = rim_fields("Rim");
    f.extend([
        num("diameter", "Outside Ø (mm, 0 = from the class)", 0.0, 0.0, 400.0)
            .help("The tire's diameter over its tread, in mm. 0: the class's, 85 for a 2.2 in buggy at 1/10")
            .link(readme::TIRES)
            .section("Tire"),
        num("tire_width", "Tire width (mm, 0 = from the class)", 0.0, 0.0, 200.0)
            .help("The tire's width, in mm: it wraps the rim's lips, so at least the rim's width and two sidewalls. 0: the class's, 35 on a 2.2 in buggy"),
        tread_field(),
        num("lug_height", "Lug height (mm, 0 = from the class)", 0.0, 0.0, 10.0)
            .help("How far the lugs or ribs stand out, in mm. 0: the class's, 2 on a 1/10 buggy, crawler lugs taller")
            .when(When::NoneOf("tread", &["slick"])),
        int("lugs", "Lugs round the tire (0 = from the size)", 0, 0, 90)
            .help("How many times the tread's lugs repeat round the tire, 8 to 90. 0: one every 0.3 of the tire's width round the tread, every 0.5 for crawler lugs")
            .when(When::NoneOf("tread", &["slick", "ribs"])),
        num("tread_layer", "Tread layer (mm)", 1.2, 0.84, 3.0)
            .help("The solid TPU under the tread, over the insert, in mm. 1 to 1.5 is usual")
            .link(readme::INSERTS)
            .when(When::NoneOf("insert", &["solid"])),
        insert_field().section("Insert"),
    ]);
    f.extend(place_fields(Some(("Joints: the insert is held in the tire", "A rigid joint holding the printed insert in its tire, so they move together. Clear it to place them only", Some(When::NoneOf("insert", &["foam", "solid"]))))));
    entry("tire", "Tire", "Tire", f)
}

/// What fills the tire.
#[derive(Clone, Debug, PartialEq)]
pub enum Insert {
    /// A printed TPU insert: its section, in the tire's frame.
    Printed(Vec<P>),
    /// A bought foam insert: its outside and inside diameters and its width.
    Foam { outside: f64, inside: f64, width: f64 },
    /// None: the tire is solid.
    Solid,
}

/// Everything a tire is built from, worked out and checked.
#[derive(Clone, Debug)]
pub struct TirePlan {
    pub sec: Section,
    pub shape: TireShape,
    pub section: TireSection,
    pub tread: Tread,
    pub lug_height: f64,
    /// One step of the tread's lugs, and how many steps go round the tire.
    pub lugs: Vec<Vec<P>>,
    pub count: u32,
    pub insert: Insert,
    pub warnings: Vec<String>,
}

/// The tire's plan, for the rim `sec` of `class`. The tire's own form gives every size; the rim's,
/// which builds the tire too, gives its tread and insert, and the rest are the class's.
pub fn plan(p: &Params, ctx: &Ctx, class: &Class, sec: &Section) -> Result<TirePlan, Failure> {
    let pr = &ctx.printer;
    let has = |key: &str| p.entry().field(key).is_some();
    let given = |key: &str| if has(key) { p.num(key) } else { 0.0 };
    // A refusal blames the field the form has: the rim's form has no tire sizes, only its Tire flag.
    let blame = |field: &'static str| if has(field) { field } else { "tire" };
    let tread = Tread::from_key(p.choice("tread"));
    let mut insert = p.choice("insert");
    let outside = if given("diameter") > 0.0 { given("diameter") } else { class.tire } / 2.0;
    // The lugs' height: the class's, for the tread, but never more than a third of the tire's
    // side; one typed may be up to 45 % of it.
    let side_height = |lug: f64| outside - lug - sec.seat();
    let lug_height = match given("lug_height") {
        h if h > 0.0 && tread != Tread::Slick => h,
        _ => {
            let h = tread.lug_height(class.lug);
            if h > 0.3 * side_height(h) { (0.3 * (outside - sec.seat()) / 1.3 * 10.0).floor() / 10.0 } else { h }
        }
    };
    let side = (3.0 * pr.line).max(pr.min_wall());
    let least = if sec.beadlock { sec.width + SQUEEZE + side } else { sec.width + 2.0 * side };
    // On a beadlock the tire's outer side is clamped flush with the rim's face, so by default it is
    // the rim's width and a sidewall past the inner lip; else the class's, centred on the rim.
    let width = match given("tire_width") {
        w if w > 0.0 => w,
        _ if sec.beadlock => ((least + side) * 2.0).ceil() / 2.0,
        _ => class.tire_width.max((least * 2.0).ceil() / 2.0),
    };
    let below = if sec.beadlock { SQUEEZE } else { (width - sec.width) / 2.0 };
    let lean = ctx.lean();
    let band = outside - lug_height;
    let height = band - sec.seat();
    if lug_height > 0.45 * height {
        return Err(Failure::Input(blame("lug_height"), format!("is {lug_height} mm, too tall on a tire whose side is {height:.1} mm: at most {:.1}", 0.45 * height)));
    }
    let shoulder = (0.08 * height).clamp(ctx.bed_chamfer(), 3.0);
    let tread_layer = if has("tread_layer") { p.num("tread_layer") } else { 1.2 };
    let (step, count, roots) = if tread.has_lugs() {
        let asked = if has("lugs") { p.int("lugs") } else { 0 };
        if (1..8).contains(&asked) {
            return Err(Failure::Input("lugs", format!("is {asked}; a tread repeats at least 8 times round the tire")));
        }
        let count = if asked > 0 { asked } else { ((2.0 * PI * band / tread.pitch(width)).round() as u32).clamp(8, 90) };
        let step = lugs(tread, 2.0 * PI * band / f64::from(count), width, lean);
        let roots = step.iter().map(|l| sag(band, reach(l))).fold(0.0, f64::max) + 0.25;
        (step, count, roots)
    } else {
        (Vec::new(), 0, 0.0)
    };
    let ribs = if tread == Tread::Ribs && lug_height > 0.0 {
        let pitch = 2.0 * sec.rise(lug_height) + 2.0 * lug_height;
        (lug_height, (((width - shoulder - sec.rise(shoulder)) / pitch).floor() as u32).max(1))
    } else {
        (0.0, 0)
    };
    let mut warnings = Vec::new();
    let mut shape = TireShape { outside, band, width, below, shoulder, tread_layer, roots, side, ribs, cavity: insert != "solid", grip: (pr.hole_comp - BEAD_GRIP) / 2.0 };
    // A small tire has no room for an insert: left at the default, it is printed solid instead.
    let roomy = shape.section(sec).ok().and_then(|s| s.cavity).is_some_and(|c| insert != "printed" || c.insert(pr.gap).is_some());
    if shape.cavity && !roomy && !p.given("insert") {
        warnings.push(format!("a {:.0} mm tire has no room for an insert: it is printed solid, its infill its foam", 2.0 * outside));
        shape.cavity = false;
        insert = "solid";
    }
    let section = shape.section(sec).map_err(|(field, why)| Failure::Input(blame(field), why))?;
    let insert = match (insert, section.cavity) {
        ("printed", Some(c)) => Insert::Printed(c.insert(pr.gap).ok_or_else(|| Failure::Input("insert", "leaves no room for a printed insert in this tire: a larger tire, foam, or a solid one".into()))?),
        ("foam", Some(c)) => Insert::Foam { outside: round(2.0 * c.outer), inside: round(2.0 * c.seat), width: round(c.top - c.floor) },
        _ => Insert::Solid,
    };
    if lug_height > 0.0 && lug_height < pr.min_feature() * 2.0 {
        warnings.push(format!("lugs {lug_height} mm tall are under two printed layers' width: they print as bumps"));
    }
    Ok(TirePlan { sec: *sec, shape, section, tread, lug_height, lugs: step, count, insert, warnings })
}

/// Where the tire's print face is marked: the deepest point of its outer side on the bed, the
/// ring from the bead (or the lip it wraps) out to the shoulder's chamfer.
pub fn print_point(tp: &TirePlan) -> Option<(P, f64)> {
    let inner = tp.section.outline[0][0];
    let ring = [Piece::Circle { c: [0.0, 0.0], r: tp.shape.band - tp.shape.shoulder }, Piece::Circle { c: [0.0, 0.0], r: inner }];
    omicore::kit::print_point(&ring, [inner, 0.0], [tp.shape.band, 0.0])
}

/// The tire's and its insert's names, before a run's suffix.
pub(crate) fn stems(tp: &TirePlan) -> (String, String) {
    let size = format!("{} x {}", short(2.0 * tp.shape.outside), short(tp.shape.width));
    (format!("Tire {size}"), format!("Tire insert {size}"))
}

/// Builds the tire, and its printed insert, in `run`: the tire's frame at `base` along the set's
/// axis. Returns the tire's part, the insert's, their bodies and what the reply says of them.
pub(crate) fn build_parts(run: &mut Run, tp: &TirePlan, tire_stem: &str, insert_stem: &str, base: f64) -> Result<(usize, Option<usize>, Vec<String>, Value), Failure> {
    let shape = &tp.shape;
    let (tire, name) = run.part(tire_stem)?;
    let s = run.sketch(&Sketch::of(format!("{name} section"), Plane::Axial, &[closed(&tidy(&tp.section.outline))]))?;
    let body = run.feature("solid.revolve", json!({"sketch": s, "axis": "y", "operation": "new", "name": name, "body_name": name}))?;
    // Each lug: drawn flat on a plane over its middle, just past the tire's outside circle,
    // extruded in onto the band, and repeated round the tire.
    for (k, lug) in tp.lugs.iter().enumerate() {
        let (mid, band) = (centre(lug), shape.band);
        let flat: Vec<P> = lug.iter().map(|&[u, z]| [band * ((u - mid) / band).sin(), z]).collect();
        let feature = if tp.lugs.len() > 1 { format!("{name} lugs {}", k + 1) } else { format!("{name} lugs") };
        let s = run.sketch(&Sketch::of(format!("{feature} profile"), Plane::Facing(-PI / 2.0 + mid / band, shape.outside + LUG_LIFT), &[closed(&tidy(&flat))]))?;
        let depth = LUG_LIFT + tp.lug_height + sag(band, reach(lug)) + 0.25;
        run.feature("solid.extrude", json!({"sketch": s, "distance": round(depth), "direction": "negative", "operation": "join", "targets": [body], "name": feature}))?;
        let axis = run.axis();
        run.feature("solid.pattern.circular", json!({"features": [feature], "axis": axis, "count": tp.count, "name": format!("{feature} round")}))?;
    }
    // A flat top stands past the outside circle towards its ends, √(r² + x²) from the axis: the
    // tire is turned to its outside diameter, so it is round and as large as the reply says. On
    // many lugs that is slow (seconds for a buggy's chevrons), and a preview shows the tire as well
    // without it, as it does the rim without its vents.
    if !tp.lugs.is_empty() && !run.preview()? {
        let far = tp.lugs.iter().map(|l| (shape.outside + LUG_LIFT).hypot(reach(l))).fold(0.0, f64::max) + 0.5;
        let ring = [[shape.outside, -0.5], [far, -0.5], [far, shape.width + 0.5], [shape.outside, shape.width + 0.5]];
        let s = run.sketch(&Sketch::of(format!("{name} turned profile"), Plane::Axial, &[closed(&tidy(&ring))]))?;
        run.feature("solid.revolve", json!({"sketch": s, "axis": "y", "operation": "cut", "targets": [body], "name": format!("{name} turned")}))?;
    }
    // On its outer side, the sidewall's middle: the ring from the bead out to the shoulder's
    // chamfer.
    if let Some((at, _)) = print_point(tp) {
        run.print_face([round(at[0]), round(at[1]), 0.0])?;
    }
    let mut bodies = vec![run.body()];
    run.place(tire, Place::shift([0.0, 0.0, base]));
    let mut out = json!({
        "tire": name,
        "outside_diameter_mm": round(2.0 * shape.outside),
        "width_mm": round(shape.width),
        "bead_diameter_mm": round(tp.sec.bead + 2.0 * shape.grip),
        "fits_rim": {"bead_seat_mm": tp.sec.bead, "width_mm": tp.sec.width, "beadlock": tp.sec.beadlock},
        "tread": tp.tread.key(),
    });
    if tp.lug_height > 0.0 {
        out["lug_height_mm"] = json!(tp.lug_height);
    }
    if tp.count > 0 {
        out["lugs_round"] = json!(tp.count);
    }
    if tp.shape.ribs.1 > 0 {
        out["ribs"] = json!(tp.shape.ribs.1);
    }
    let mut insert_part = None;
    match &tp.insert {
        Insert::Printed(section) => {
            let z0 = section.iter().map(|p| p[1]).fold(f64::MAX, f64::min);
            let own: Vec<P> = section.iter().map(|&[r, z]| [r, z - z0]).collect();
            let (insert, iname) = run.part(insert_stem)?;
            let s = run.sketch(&Sketch::of(format!("{iname} section"), Plane::Axial, &[closed(&tidy(&own))]))?;
            run.feature("solid.revolve", json!({"sketch": s, "axis": "y", "operation": "new", "name": iname, "body_name": iname}))?;
            run.print_face([round((own[0][0] + own[1][0]) / 2.0), 0.0, 0.0])?;
            bodies.push(run.body());
            run.place(insert, Place::shift([0.0, 0.0, base + z0]));
            insert_part = Some(insert);
            out["insert"] = json!({"type": "printed", "part": iname, "print": "TPU, 1 wall, no top or bottom layers, 4 to 6 % gyroid: it squashes as foam does"});
        }
        Insert::Foam { outside, inside, width } => {
            out["insert"] = json!({"type": "foam", "outside_diameter_mm": outside, "inside_diameter_mm": inside, "width_mm": width, "note": "a foam ring about this size fills the tire: cut a bought insert to it"});
        }
        Insert::Solid => out["insert"] = json!({"type": "none", "note": "the tire prints solid: its infill is its foam"}),
    }
    let core = if matches!(tp.insert, Insert::Solid) { "8 to 12 % gyroid infill, the tire's foam" } else { "15 % gyroid infill" };
    out["print"] = json!({
        "material": "TPU 95A (85A on a direct-drive printer for more grip)",
        "orientation": format!("on its outer side, the axis vertical: the shoulder's chamfer on the bed, the hollow's roof and the lugs' undersides lean at most {}° from vertical, so it needs no support", round(tp.sec.lean.to_degrees() * 10.0) / 10.0),
        "settings": format!("3 walls, {} mm top and bottom, {core}; slowly, 25 to 40 mm/s", round(tp.shape.tread_layer)),
        "mounting": "warm the tire (hot water or a hair dryer) and roll its beads over the lips into their seats; the ridges keep them out at the lips. TPU grows and slips when hot: a beadlock, or a drop of CA on each bead, holds it",
    });
    Ok((tire, insert_part, bodies, out))
}

pub fn build(host: &mut dyn Host, p: &Params, ctx: &Ctx) -> Result<Value, Failure> {
    let (class, sec) = section_of(p, ctx)?;
    let mut tp = plan(p, ctx, &class, &sec)?;
    tp.warnings.extend(super::widened(p, &class, &sec));
    let (tire_stem, insert_stem) = stems(&tp);
    let mut stems = vec![tire_stem.clone()];
    if matches!(tp.insert, Insert::Printed(_)) {
        stems.push(insert_stem.clone());
    }
    let mut run = Run::start(host, &stems, p.choice("plane"))?.previewing(ctx.preview);
    run.progress(0.1, "tire");
    let (tire, insert, bodies, mut out) = build_parts(&mut run, &tp, &tire_stem, &insert_stem, 0.0)?;
    if let (Some(insert), true, false) = (insert, p.flag("joints"), ctx.preview) {
        run.fixed_on(insert, tire);
    }
    out["class"] = json!(class.title);
    out["body"] = json!(bodies[0]);
    out["bodies"] = json!(bodies);
    out["settings"] = ctx.describe();
    run.finish(&mut out)?;
    if out.get("joints").is_some() {
        out["motion_note"] = json!("the insert is held in the tire by a rigid joint: move the tire and the insert goes with it");
    }
    warn(&mut out, &tp.warnings);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entries::section_of;
    use omicore::outline::area;
    use omicore::settings::Scale;

    /// How far `p` lies from the segment from `a` to `b`.
    fn to_segment(p: P, a: P, b: P) -> f64 {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len2 = dx * dx + dy * dy;
        let t = if len2 > 0.0 { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
        (p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy)
    }

    /// How far apart two segments are: 0 when they cross.
    fn apart((a, b): (P, P), (c, d): (P, P)) -> f64 {
        let turn = |p: P, q: P, r: P| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
        if turn(a, b, c) * turn(a, b, d) < 0.0 && turn(c, d, a) * turn(c, d, b) < 0.0 {
            return 0.0;
        }
        to_segment(a, c, d).min(to_segment(b, c, d)).min(to_segment(c, a, b)).min(to_segment(d, a, b))
    }

    /// The edges of a closed polygon.
    fn edges(o: &[P]) -> Vec<(P, P)> {
        (0..o.len()).map(|i| (o[i], o[(i + 1) % o.len()])).collect()
    }

    /// Whether `p` lies inside the closed polygon `o`.
    fn inside(o: &[P], p: P) -> bool {
        edges(o).iter().filter(|(a, b)| (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])).count() % 2 == 1
    }

    /// Every class at its own size (and the scale's at 1/8, 1/10 and 1/24), with every tread on a
    /// thin, the usual and a thick tread layer, on a plain rim and a beadlock: the tire's section is
    /// one loop that never crosses itself, its hollow keeps a wall inside the tread's shoulder (the
    /// thinner of the sidewall and the tread layer), and the printed insert sits in the hollow, the
    /// print-in-place gap from every wall, every face of it that looks down leaning at most the
    /// slopes' lean. On a printer whose overhang limit is 35° too, where the shoulder's chamfer on
    /// the bed leans 35°.
    #[test]
    fn a_hollow_tire_keeps_a_wall_inside_its_shoulder_in_every_class_and_tread() {
        let mut hollow = 0;
        let classes = [("scale", 8.0), ("scale", 10.0), ("scale", 24.0), ("touring", 10.0), ("crawler", 10.0), ("buggy", 10.0), ("truck", 10.0), ("buggy8", 10.0), ("monster", 10.0), ("micro", 10.0)];
        for (key, n, overhang) in classes.into_iter().flat_map(|(key, n)| [(key, n, None), (key, n, Some(35.0))]) {
            for tread in ["slick", "ribs", "blocks", "chevrons", "crawler"] {
                for tread_layer in [0.84, 1.2, 3.0] {
                    for beadlock in ["none", "ring"] {
                        let entry = tire();
                        let values = json!({"class": key, "tread": tread, "tread_layer": tread_layer, "beadlock": beadlock});
                        let p = Params::check(&entry, &values).unwrap();
                        let mut ctx = Ctx { scale: Scale { n }, ..Ctx::defaults() };
                        if let Some(limit) = overhang {
                            ctx.printer.overhang = limit;
                        }
                        let (class, sec) = section_of(&p, &ctx).unwrap();
                        let tp = plan(&p, &ctx, &class, &sec).unwrap_or_else(|e| panic!("{values}: {e:?}"));
                        let o = &tp.section.outline;
                        let sides = edges(o);
                        let n_sides = sides.len();
                        for i in 0..n_sides {
                            for j in i + 2..n_sides {
                                if i == 0 && j == n_sides - 1 {
                                    continue;
                                }
                                assert!(apart(sides[i], sides[j]) > 1e-6, "{key} 1/{n} {values}: the section crosses itself at {:?} and {:?}", sides[i], sides[j]);
                            }
                        }
                        // The shoulder's chamfer on the bed leans as the slopes do, within the limit.
                        let sh = &tp.shape;
                        let shoulder = ([sh.band - sh.shoulder, 0.0], [sh.band, sh.shoulder_rise(&sec)]);
                        let chamfer = o.windows(2).find(|w| w[0] == shoulder.0).map(|w| w[1]);
                        assert_eq!(chamfer, Some(shoulder.1), "{key} 1/{n} {values} {overhang:?}: the shoulder's chamfer");
                        assert!((sh.shoulder.atan2(shoulder.1[1]) - sec.lean).abs() < 1e-9 && sec.lean <= overhang.unwrap_or(45.0).to_radians() + 1e-12, "{key} 1/{n} {values} {overhang:?}");
                        let Some(c) = tp.section.cavity else { continue };
                        hollow += 1;
                        let wall = sh.side.min(sh.tread_layer);
                        let cavity = c.outline(sec.marks()[3] + sh.below);
                        for side in edges(&cavity) {
                            assert!(apart(side, shoulder) >= wall - 1e-6, "{key} 1/{n} {values}: the hollow's {side:?} is {:.3} mm inside the shoulder, under the {wall} mm wall", apart(side, shoulder));
                        }
                        let gap = ctx.printer.gap;
                        if let Insert::Printed(insert) = &tp.insert {
                            for &q in insert {
                                assert!(inside(&cavity, q) && edges(&cavity).iter().all(|&e| to_segment(q, e.0, e.1) >= gap - 1e-6), "{key} 1/{n} {values}: the insert's {q:?} is not {gap} inside the hollow");
                            }
                            let ccw = area(insert) > 0.0;
                            let z0 = insert.iter().map(|q| q[1]).fold(f64::MAX, f64::min);
                            for (a, b) in edges(insert) {
                                let (dr, dz) = (b[0] - a[0], b[1] - a[1]);
                                let down = if ccw { -dr } else { dr } < -1e-9;
                                let on_bed = (a[1] - z0).abs() < 1e-9 && (b[1] - z0).abs() < 1e-9;
                                assert!(!down || on_bed || dr.abs().atan2(dz.abs()) <= sec.lean + 1e-9, "{key} 1/{n} {values}: the insert's {a:?} to {b:?} looks down past the lean");
                            }
                        }
                    }
                }
            }
        }
        assert!(hollow > 200, "{hollow} hollow tires");
    }
}
