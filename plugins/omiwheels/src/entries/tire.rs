//! The tire: one revolved section that fits its rim's bead seats exactly, and its tread's lugs,
//! each drawn flat beside the tread, extruded onto it and repeated round it, then the tire turned
//! round to its outside diameter. It prints in TPU on its outer side, its axis vertical: every
//! face that looks down leans 45°, or the printer's overhang limit when that is less, or stands on
//! the bed, and nothing starts in mid-air.
//!
//! By default it is chambered: closed round the rim and hollow inside, with only the material that
//! carries load. Its walls are thin and a whole number of the printer's lines (the tread band, the
//! rings, the spokes, the liner on the barrel) or of its layers (the two sidewalls, which lie flat),
//! so a slicer prints them as solid perimeters and skins, with no infill to guess at:
//!
//! - The hollow is split into ring-shaped chambers from the beads out to the tread band
//!   ([`TireShape::chambers`]). Each chamber's roof is a pointed arch whose legs lean as the
//!   slopes do and meet under the inner sidewall: the slanted webs that hold the inner sidewall up
//!   while it prints, with no support and no bridge. Rings stand between the chambers on a wide
//!   tire, as many as make the least TPU.
//! - Spokes, upright plates across every chamber, from the bead walls out to the tread band and
//!   from floor to ceiling, repeated round the tire, carry the car's weight from the tread to the
//!   beads, so the tire needs no insert: how many and how thick sets how firm it is (`firmness`:
//!   none, soft, medium, firm).
//!   Airless tires carry their load the same way (their spokes 5 to 20 % of the tire's width
//!   thick, patents on non-pneumatic tires; printed TPU airless RC tires about 0.8 mm, 2 walls for
//!   soft and 3 for firm).
//!
//! Layer lines. Printed with its axis vertical, the tire's layers are rings square to the axis.
//! The hoop tension in the tread band and the beads, and the tread's squeeze on the ground, run
//! along the layers, where printed TPU is strongest. What runs across them is what peels: bending
//! of the sidewalls and of the spokes along the axis, which a squashed tire does at its contact
//! patch (eSUN gives TPU 95A about 4.4 MPa across layers against 30 along them, secondhand). So:
//!
//! - The sidewalls and the band are unbroken: a flat sidewall is solid skins laid in its own plane,
//!   and bends along them; a wall meets it through a gusset or a haunch, never a square notch.
//! - A spoke is an upright wall: in each layer it is two or three lines laid out from the bead wall
//!   to the tread band and fused in that layer to both, and to the rings between. The load it
//!   carries, the tread pushed in towards the beads, runs along those lines, and a plate short
//!   across the tire (its length out from the beads) buckles mostly along them too. It reaches
//!   0.3 mm into every wall round its chamber, the sidewalls too, so its ends are fused over that
//!   depth rather than butted. Its roots are not flared: flared airless-tire spokes are stronger
//!   (thicker at the ends cuts their peak stress by up to a quarter, Liu et al., SAE), but a flare's
//!   slanted faces meet the chambers' cones in curves SolidCraft's kernel fails to join, and the
//!   load that the flare would spread runs along the lines anyway.
//! - The arches' legs lean at most the overhang limit, so each layer overlaps half a line of the
//!   one below and bonds to it over that width.
//!
//! Printed lying on its tread the spokes would print as overhanging plates and the bead seats out
//! of round, so the axis stays vertical. The printed insert, a bought foam one and a solid tire
//! are still made as before, for those who want them (a script or a recorded part naming one builds
//! as it did).

use super::{closed, entry, insert_field, place_fields, readme, rim_fields, round, section_of, short, spokes_field, tidy, tread_field, warn, Ctx};
use crate::section::{centre, lugs, reach, sag, tip_cut, tips, Chambers, Class, Section, Tip, TireSection, TireShape, Tread, Walls};
use crate::{Failure, Host};
use omicore::grain::{self, Grain};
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

/// The least room between a chambered tire's spokes where they meet the bead walls, in mm.
pub const SPOKE_GAP: f64 = 2.0;

pub fn tire() -> Entry {
    // Every condition here holds for the default tread (blocks) and insert (webs), so each is
    // written as none of the other values: SolidCraft keeps the field when a script leaves the
    // tread or the insert out. The joint holds only a printed insert, no default.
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
            .help("The solid TPU under the tread, over the hollow, in mm: rounded up to whole printed lines in a chambered tire. 1 to 1.5 is usual")
            .link(readme::INSERTS)
            .when(When::NoneOf("insert", &["solid"])),
        insert_field().section("Insert"),
        spokes_field().when(When::NoneOf("insert", &["printed", "foam", "solid"])),
    ]);
    f.extend(place_fields(Some(("Joints: the insert is held in the tire", "A rigid joint holding the printed insert in its tire, so they move together. Clear it to place them only", Some(When::Is("insert", "printed"))))));
    entry("tire", "Tire", "Tire", f)
}

//// What fills the tire.
#[derive(Clone, Debug, PartialEq)]
pub enum Insert {
    /// Nothing: the tire is chambered, closed round the rim, with spokes across its chambers (none
    /// for air).
    Webs(Option<Spokes>),
    /// A printed TPU insert: its section, in the tire's frame.
    Printed(Vec<P>),
    /// A bought foam insert: its outside and inside diameters and its width.
    Foam { outside: f64, inside: f64, width: f64 },
    /// None: the tire is solid.
    Solid,
}

/// A chambered tire's spokes: upright plates across its chambers (their sections the chambers'
/// [`Chambers::spans`]), from the bead walls out to the tread band and from the floor to the
/// ceiling, repeated round the tire.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spokes {
    /// How firm, as the form names it.
    pub stiffness: &'static str,
    pub count: u32,
    /// A spoke's thickness: whole lines.
    pub thickness: f64,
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
    /// The lugs' tips that point down, each cut back to a cone under it.
    pub tips: Vec<Tip>,
    pub insert: Insert,
    /// How far the tire's downward faces lean from vertical: 45°, or the overhang limit.
    pub lean: f64,
    pub warnings: Vec<String>,
}

/// `x` mm rounded up to whole printed lines `line` wide, at least `least` of them.
fn whole_lines(x: f64, line: f64, least: u32) -> f64 {
    f64::from(((x / line - 1e-6).ceil() as u32).max(least)) * line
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
    // A chambered tire's walls are whole lines and its sidewalls whole layers; the tread band under
    // the lugs too, which the slicer then lays as perimeters, never as a gap fill.
    let walls = Walls { wall: pr.min_wall(), sidewall: ctx.layers(side), gusset: side };
    let chambered = insert == "webs";
    let mut shape = TireShape {
        outside,
        band,
        width,
        below,
        shoulder,
        tread_layer: if chambered { whole_lines(tread_layer, pr.line, 2) } else { tread_layer },
        roots,
        side,
        ribs,
        cavity: !matches!(insert, "solid" | "webs"),
        grip: (pr.hole_comp - BEAD_GRIP) / 2.0,
        chambered: chambered.then_some(walls),
    };
    // A small tire has no room for chambers, or for an insert: chambered (the default) or with a
    // printed insert, given or not (a form gives every field, and a tire recorded before chambers
    // had its insert left out, a printed one then, which fell back so), or with its insert left out,
    // it is printed solid instead, with the warning OmiWheels 0.51 gave.
    let roomy = match shape.section(sec) {
        Ok(s) if chambered => s.chambers.is_some(),
        Ok(s) => s.cavity.is_none() || s.cavity.is_some_and(|c| insert != "printed" || c.insert(pr.gap).is_some()),
        Err(_) => false,
    };
    if (chambered || (shape.cavity && (insert == "printed" || !p.given("insert")))) && !roomy {
        let what = if chambered { "chambers" } else { "an insert" };
        warnings.push(format!("a {:.0} mm tire has no room for {what}: it is printed solid, its infill its foam", 2.0 * outside));
        shape = TireShape { cavity: false, chambered: None, tread_layer, ..shape };
        insert = "solid";
    }
    let section = shape.section(sec).map_err(|(field, why)| Failure::Input(blame(field), why))?;
    let insert = match (insert, section.cavity, &section.chambers) {
        ("webs", _, Some(ch)) => Insert::Webs(spokes(p, pr, ch, band - sec.seat())),
        ("printed", Some(c), _) => Insert::Printed(c.insert(pr.gap).ok_or_else(|| Failure::Input("insert", "leaves no room for a printed insert in this tire: a larger tire, foam, or a solid one".into()))?),
        ("foam", Some(c), _) => Insert::Foam { outside: round(2.0 * c.outer), inside: round(2.0 * c.seat), width: round(c.top - c.floor) },
        _ => Insert::Solid,
    };
    if lug_height > 0.0 && lug_height < pr.min_feature() * 2.0 {
        warnings.push(format!("lugs {lug_height} mm tall are under two printed layers' width: they print as bumps"));
    }
    let tips = tips(&step, lug_height, lean, 2.0 * PI * band / f64::from(count));
    Ok(TirePlan { sec: *sec, shape, section, tread, lug_height, lugs: step, count, tips, insert, lean, warnings })
}

/// A chambered tire's spokes, as firm as the form's `spokes` asks, round a tread band whose section
/// is `h` tall over the bead seat: two lines thick, one every 1.6 `h` round the chambers' outside
/// (soft) or every `h` (medium); three lines thick, one every 0.6 `h` (firm). 8 to 72 of them, and
/// no more than leave 2 mm between them at the bead walls. None for air.
fn spokes(p: &Params, pr: &omicore::settings::Printer, ch: &Chambers, h: f64) -> Option<Spokes> {
    let asked = if p.entry().field("firmness").is_some() { p.choice("firmness") } else { "medium" };
    let (stiffness, every, lines) = match asked {
        "none" => return None,
        "soft" => ("soft", 1.6, 2),
        "firm" => ("firm", 0.6, 3),
        _ => ("medium", 1.0, 2),
    };
    let thickness = f64::from(lines) * pr.line;
    let fits = (2.0 * PI * ch.inner / (thickness + SPOKE_GAP)).floor() as u32;
    let count = ((2.0 * PI * ch.outer / (every * h)).round() as u32).clamp(8, 72).min(fits);
    (count >= 3).then_some(Spokes { stiffness, count, thickness })
}

/// Where the tire's print face is marked: the deepest point of its outer side on the bed, the
/// ring from the bead (or the lip it wraps) out to the shoulder's chamfer.
pub fn print_point(tp: &TirePlan) -> Option<(P, f64)> {
    let inner = tp.section.outline[0][0];
    let ring = [Piece::Circle { c: [0.0, 0.0], r: tp.shape.band - tp.shape.shoulder }, Piece::Circle { c: [0.0, 0.0], r: inner }];
    omicore::kit::print_point(&ring, [inner, 0.0], [tp.shape.band, 0.0])
}

/// The material a tire and its insert print in, whatever the printer profile's: TPU's layers bond
/// about as well as its lines, so nothing in it is weak across them ([`omicore::grain::across`]).
const TPU: &str = "TPU 95A";

/// The tire's loads against its layers (the module's "Layer lines"): the hoops and the tread's
/// squeeze along them; the sidewalls, the arches and the spokes bent along the axis as the tire
/// squashes, across them, which TPU takes.
fn tire_grain(tp: &TirePlan) -> Grain {
    let mut g = Grain::new(TPU, "on its outer side, the axis vertical")
        .load(grain::hoop("the tread band and the beads, round the rim", grain::Z))
        .load(grain::bend("the sidewalls, flexed as the tire squashes", grain::X));
    if tp.lug_height > 0.0 || tp.shape.ribs.1 > 0 {
        g = g.load(grain::bend("the lugs, pushed by the ground", grain::X));
    }
    if tp.section.chambers.is_some() {
        g = g.load(grain::bend("the arches' legs and the spokes, bent along the axis as the tire squashes", grain::Z));
        if let Insert::Webs(Some(_)) = tp.insert {
            g = g.load(grain::press("the spokes, pressed from the tread to the beads", grain::X));
        }
    }
    g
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
    // A chambered tire: its chambers turned out of the section in one revolve, then its spokes,
    // one drawn on a plane through the axis, `thickness` to one side of it, pushed through to as
    // far the other side, and repeated round the tire.
    if let Some(ch) = &tp.section.chambers {
        let cells: Vec<Piece> = ch.cells.iter().map(|c| closed(&tidy(c))).collect();
        let s = run.sketch(&Sketch::of(format!("{name} chambers profile"), Plane::Axial, &cells))?;
        run.feature("solid.revolve", json!({"sketch": s, "axis": "y", "operation": "cut", "targets": [body], "name": format!("{name} chambers")}))?;
        if let Insert::Webs(Some(sp)) = &tp.insert {
            let feature = format!("{name} spoke");
            let spans: Vec<Piece> = ch.spans.iter().map(|c| closed(&tidy(c))).collect();
            let plane = Plane::Custom { origin: [0.0, sp.thickness / 2.0, 0.0], x: [1.0, 0.0, 0.0], y: [0.0, 0.0, 1.0] };
            let s = run.sketch(&Sketch::of(format!("{feature} profile"), plane, &spans))?;
            run.feature("solid.extrude", json!({"sketch": s, "distance": round(sp.thickness), "operation": "join", "targets": [body], "name": feature}))?;
            let axis = run.axis();
            run.feature("solid.pattern.circular", json!({"features": [feature], "axis": axis, "count": sp.count, "name": format!("{name} spokes")}))?;
        }
    }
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
        // Under each lug's tip that points down, the lug cut back to a cone from the band: a
        // triangle through the axis at the tip, pushed either side of it as far as the lug is
        // wide there, and repeated round the tire with the lugs.
        let mut cuts = Vec::new();
        for (k, tip) in tp.tips.iter().enumerate() {
            let a = -PI / 2.0 + tip.at[0] / shape.band;
            let (sin, cos) = a.sin_cos();
            let normal = [sin, -cos, 0.0];
            let tip_name = if tp.tips.len() > 1 { format!("{name} lug tip {}", k + 1) } else { format!("{name} lug tip") };
            for (b, band) in tip.bands.iter().enumerate() {
                // Round the tire (u) is against the plane's normal: the cut spans from `on` past
                // the tip back to `back` short of it.
                let origin = [-band.on * normal[0], -band.on * normal[1], 0.0];
                let plane = Plane::Custom { origin, x: [cos, sin, 0.0], y: [0.0, 0.0, 1.0] };
                let feature = if tip.bands.len() > 1 { format!("{tip_name} band {}", b + 1) } else { tip_name.clone() };
                let section = tip_cut(tip, band, shape.band, far, tp.lean);
                let s = run.sketch(&Sketch::of(format!("{feature} profile"), plane, &[closed(&tidy(&section))]))?;
                run.feature("solid.extrude", json!({"sketch": s, "distance": round(band.back + band.on), "operation": "cut", "targets": [body], "name": feature}))?;
                cuts.push(feature);
            }
        }
        if !cuts.is_empty() {
            let axis = run.axis();
            run.feature("solid.pattern.circular", json!({"features": cuts, "axis": axis, "count": tp.count, "name": format!("{name} lug tips round")}))?;
        }
    }
    // On its outer side, the sidewall's middle: the ring from the bead out to the shoulder's
    // chamfer.
    if let Some((at, _)) = print_point(tp) {
        run.print_face([round(at[0]), round(at[1]), 0.0])?;
    }
    run.layers(tire_grain(tp));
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
            run.layers(Grain::new(TPU, "on its flat side, the axis vertical").load(grain::press("the insert, squashed between the tread and the rim", grain::X)));
            bodies.push(run.body());
            run.place(insert, Place::shift([0.0, 0.0, base + z0]));
            insert_part = Some(insert);
            out["insert"] = json!({"type": "printed", "part": iname, "print": "TPU, 1 wall, no top or bottom layers, 4 to 6 % gyroid: it squashes as foam does"});
        }
        Insert::Foam { outside, inside, width } => {
            out["insert"] = json!({"type": "foam", "outside_diameter_mm": outside, "inside_diameter_mm": inside, "width_mm": width, "note": "a foam ring about this size fills the tire: cut a bought insert to it"});
        }
        Insert::Solid => out["insert"] = json!({"type": "none", "note": "the tire prints solid: its infill is its foam"}),
        Insert::Webs(spokes) => {
            let ch = tp.section.chambers.as_ref();
            let mut v = json!({
                "type": "chambers",
                "note": "no insert: the tire is closed round the rim and hollow inside, its chambers' pointed roofs printing without support and its spokes carrying the load",
                "chambers": ch.map_or(0, |c| c.cells.len()),
                "walls_mm": round(tp.shape.chambered.map_or(0.0, |w| w.wall)),
                "sidewalls_mm": round(tp.shape.chambered.map_or(0.0, |w| w.sidewall)),
                "tread_band_mm": round(tp.shape.tread_layer + tp.shape.roots),
            });
            v["spokes"] = match spokes {
                Some(sp) => json!({"stiffness": sp.stiffness, "count": sp.count, "thickness_mm": round(sp.thickness)}),
                None => json!({"stiffness": "none", "count": 0}),
            };
            out["insert"] = v;
        }
    }
    let lean = round(tp.sec.lean.to_degrees() * 10.0) / 10.0;
    if let Insert::Webs(_) = tp.insert {
        out["print"] = json!({
            "material": "TPU 95A (85A on a direct-drive printer for a softer tire)",
            "orientation": format!("on its outer side, the axis vertical: the shoulder's chamfer on the bed; the chambers' arched roofs, the spokes' roots and the lugs' undersides lean at most {lean}° from vertical, and every lug's tip grows out of the tread band, so it needs no support"),
            "settings": format!("2 walls, {} mm top and bottom (the sidewalls' thickness, so they print solid), 10 % gyroid: the tread band, rings, liner and spokes are whole lines and print as walls, and only the beads and the haunches over the arches take infill; slowly, 25 to 40 mm/s", round(tp.shape.chambered.map_or(1.2, |w| w.sidewall))),
            "layers": "the layers are rings round the axis: the tread's hoop tension and squeeze run along them. So does a spoke's load, the tread pushed in to the beads: each layer of a spoke is lines laid from the bead wall to the band. The sidewalls and the arches' legs bend across the layers as the tire squashes, so no wall meets another in a square notch and each arch's layer overlaps half a line of the one below; print TPU hot enough to bond (230 to 240 °C) and don't cool it hard",
            "mounting": "warm the tire (hot water or a hair dryer) and roll its beads over the lips into their seats, the liner over the barrel between them; the ridges keep them out at the lips. TPU grows and slips when hot: a beadlock, or a drop of CA on each bead, holds it",
        });
        return Ok((tire, insert_part, bodies, out));
    }
    let core = if matches!(tp.insert, Insert::Solid) { "8 to 12 % gyroid infill, the tire's foam" } else { "15 % gyroid infill" };
    out["print"] = json!({
        "material": "TPU 95A (85A on a direct-drive printer for more grip)",
        "orientation": format!("on its outer side, the axis vertical: the shoulder's chamfer on the bed, the hollow's roof and the lugs' undersides lean at most {lean}° from vertical, and every lug's tip grows out of the tread band, so it needs no support"),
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
    use serde_json::Value;
    use crate::section::SPOKE_PAST;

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

    /// The volume a section (r, z) sweeps turned once round the axis: 2π ∫ r dA (Pappus).
    fn swept(o: &[P]) -> f64 {
        let m: f64 = (0..o.len()).map(|i| {
            let (a, b) = (o[i], o[(i + 1) % o.len()]);
            (a[0] + b[0]) * (a[0] * b[1] - b[0] * a[1])
        }).sum::<f64>() / 6.0;
        2.0 * PI * m.abs()
    }

    /// A chambered tire, even with firm spokes, takes at most 60 % of the TPU the hollow tire and
    /// its printed insert did, and less on the larger classes: its section's volume turned round
    /// the axis (the lugs, the same on both, left out), the chambers taken away and the spokes
    /// added.
    #[test]
    fn a_chambered_tire_takes_far_less_tpu_than_a_hollow_one_and_its_insert() {
        for (values, most) in [(json!({}), 0.6), (json!({"class": "crawler", "tread": "crawler"}), 0.45), (json!({"class": "monster", "tread": "chevrons"}), 0.4), (json!({"class": "truck"}), 0.5)] {
            let volume = |insert: &str, firmness: &str| {
                let mut v = values.clone();
                v["insert"] = json!(insert);
                v["firmness"] = json!(firmness);
                let entry = tire();
                let p = Params::check(&entry, &v).unwrap();
                let ctx = Ctx::defaults();
                let (class, sec) = section_of(&p, &ctx).unwrap();
                let tp = plan(&p, &ctx, &class, &sec).unwrap();
                let mut tpu = swept(&tp.section.outline);
                if let Some(ch) = &tp.section.chambers {
                    tpu -= ch.cells.iter().map(|c| swept(c)).sum::<f64>();
                }
                match &tp.insert {
                    Insert::Printed(insert) => tpu += swept(insert),
                    Insert::Webs(Some(sp)) => {
                        let ch = tp.section.chambers.as_ref().unwrap();
                        tpu += f64::from(sp.count) * sp.thickness * ch.spans.iter().map(|c| area(c)).sum::<f64>();
                    }
                    _ => {}
                }
                tpu
            };
            let printed = volume("printed", "medium");
            let firm = volume("webs", "firm");
            assert!(firm <= most * printed && volume("webs", "medium") < firm && volume("webs", "none") < volume("webs", "soft"), "{values}: {firm:.0} against {printed:.0} mm³");
        }
    }

    /// The edges of a closed polygon.
    fn edges(o: &[P]) -> Vec<(P, P)> {
        (0..o.len()).map(|i| (o[i], o[(i + 1) % o.len()])).collect()
    }

    /// Whether `p` lies inside the closed polygon `o`.
    fn inside(o: &[P], p: P) -> bool {
        edges(o).iter().filter(|(a, b)| (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])).count() % 2 == 1
    }

    /// A printer with a `nozzle`, its lines 1.05 of it and its layers half of it, and the overhang
    /// limit those give or `overhang`.
    fn printer(nozzle: f64, overhang: Option<f64>) -> omicore::settings::Printer {
        let mut p = omicore::settings::Printer::default();
        p.nozzle = nozzle;
        p.line = 1.05 * nozzle;
        p.layer = 0.5 * nozzle;
        p.gap = omicore::settings::side_gap(nozzle);
        p.gap_z = 2.0 * p.layer;
        p.overhang = overhang.unwrap_or_else(|| omicore::settings::overhang_limit(p.line, p.layer));
        p
    }

    /// Every class at its own size (and the scale's at 1/8, 1/10 and 1/24), with every tread on a
    /// thin, the usual and a thick tread layer, on a plain rim and a beadlock, hollow for a printed
    /// insert and chambered at every firmness, on nozzles from 0.2 to 1 mm whose overhang limits
    /// are their own or from 20° to 60°: the tire's section is one loop that never crosses itself.
    /// A hollow keeps a wall inside the tread's shoulder (the thinner of the sidewall and the tread
    /// layer), and the printed insert sits in it, the print-in-place gap from every wall, every
    /// face of it that looks down leaning at most the slopes' lean. A chambered tire's walls are
    /// whole lines (the sidewalls whole layers), its chambers lie inside the section a wall from it
    /// and from each other, every face over them that looks down leans at most the lean (none is
    /// flat), and its spokes lie within the section and apart. Every lug's tip that points down is
    /// cut back to a cone that takes all of the lug under it and reaches no other lug. A tire too
    /// small for chambers is made solid, the dialog's too (which gives the insert).
    #[test]
    fn a_hollow_tire_keeps_a_wall_inside_its_shoulder_in_every_class_and_tread() {
        let (mut hollow, mut chambered, mut tipped) = (0, 0, 0);
        let classes = [("scale", 8.0), ("scale", 10.0), ("scale", 24.0), ("touring", 10.0), ("crawler", 10.0), ("buggy", 10.0), ("truck", 10.0), ("buggy8", 10.0), ("monster", 10.0), ("micro", 10.0)];
        let inserts = [("printed", "medium"), ("webs", "none"), ("webs", "soft"), ("webs", "firm")];
        let printers = [0.2, 0.25, 0.4, 0.6, 1.0].into_iter().flat_map(|nozzle| [None, Some(20.0), Some(25.0), Some(35.0), Some(60.0)].map(|o| (nozzle, o)));
        for ((nozzle, overhang), (key, n)) in printers.flat_map(|pr| classes.map(|c| (pr, c))) {
            let usual = nozzle == 0.4 && overhang.is_none();
            for tread in ["slick", "ribs", "blocks", "chevrons", "crawler"] {
                for tread_layer in [0.84, 1.2, 3.0] {
                    for beadlock in ["none", "ring"] {
                        for (insert, firmness) in inserts {
                            let entry = tire();
                            let values = json!({"class": key, "tread": tread, "tread_layer": tread_layer, "beadlock": beadlock, "insert": insert, "firmness": firmness});
                            let p = Params::check(&entry, &values).unwrap();
                            let ctx = Ctx { scale: Scale { n }, printer: if usual { Ctx::defaults().printer } else { printer(nozzle, overhang) }, ..Ctx::defaults() };
                            // An unusual printer may refuse the rim or the tire for its own sizes.
                            let Ok((class, sec)) = section_of(&p, &ctx) else {
                                assert!(!usual, "{key} 1/{n} {values}");
                                continue;
                            };
                            let tp = match plan(&p, &ctx, &class, &sec) {
                                Ok(tp) => tp,
                                Err(Failure::Input(field, why)) => {
                                    // Only on an unusual printer, for a size; never the chambers
                                    // or a printed insert, which a tire too small for prints solid.
                                    assert!(!usual && field != "insert", "{key} 1/{n} nozzle {nozzle} {overhang:?} {values}: {field} {why}");
                                    continue;
                                }
                                Err(e) => panic!("{values}: {e:?}"),
                            };
                            if insert == "webs" && tp.section.chambers.is_none() {
                                assert!(matches!(tp.insert, Insert::Solid) && tp.warnings.iter().any(|w| w.contains("no room for chambers")), "{values}");
                            }
                            if insert == "printed" && !matches!(tp.insert, Insert::Printed(_)) {
                                assert!(matches!(tp.insert, Insert::Solid) && tp.warnings.iter().any(|w| w.contains("no room for an insert")), "{values}");
                            }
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
                            assert!((sh.shoulder.atan2(shoulder.1[1]) - sec.lean).abs() < 1e-9 && sec.lean <= ctx.printer.overhang.min(45.0).to_radians() + 1e-12, "{key} 1/{n} {values} {overhang:?}");
                            check_tips(&tp, &values);
                            tipped += tp.tips.len();
                            if let Some(ch) = &tp.section.chambers {
                                chambered += 1;
                                check_chambers(&tp, ch, &ctx, &values);
                            }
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
        }
        assert!(hollow > 2000 && chambered > 15000 && tipped > 10000, "{hollow} hollow tires, {chambered} chambered, {tipped} lug tips");
    }

    /// Whether `n` is a whole number of `unit`s.
    fn whole(n: f64, unit: f64) -> bool {
        ((n / unit).round() * unit - n).abs() < 1e-9
    }

    /// Lugs given, from 8 to 90 round the tire, on every tread with lugs, in every class, on the
    /// printers of the sweep: every lug tip's chamfer reaches no other lug, held short of one that
    /// leans into its reach when no number of bands keeps clear, and takes all of its own lug
    /// otherwise; its bands are never empty.
    #[test]
    fn a_lug_tips_chamfer_reaches_no_other_lug_whatever_the_lugs_given() {
        let (mut tips, mut held) = (0, 0);
        let classes = [("scale", 8.0), ("scale", 24.0), ("crawler", 10.0), ("buggy", 10.0), ("truck", 10.0), ("monster", 10.0), ("micro", 10.0)];
        let printers = [0.2, 0.4, 1.0].into_iter().flat_map(|nozzle| [None, Some(20.0), Some(60.0)].map(|o| (nozzle, o)));
        for ((nozzle, overhang), (key, n)) in printers.flat_map(|pr| classes.map(|c| (pr, c))) {
            let ctx = Ctx { scale: Scale { n }, printer: printer(nozzle, overhang), ..Ctx::defaults() };
            for tread in ["blocks", "chevrons", "crawler"] {
                for lugs in [8, 10, 12, 16, 20, 30, 45, 60, 90] {
                    let values = json!({"class": key, "tread": tread, "lugs": lugs});
                    let entry = tire();
                    let p = Params::check(&entry, &values).unwrap();
                    let Ok((class, sec)) = section_of(&p, &ctx) else { continue };
                    let Ok(tp) = plan(&p, &ctx, &class, &sec) else { continue };
                    check_tips(&tp, &values);
                    tips += tp.tips.len();
                    for tip in &tp.tips {
                        held += usize::from(tip.bands.iter().any(|b| b.held));
                    }
                }
            }
        }
        assert!(tips > 1000 && held > 100, "{tips} tips, {held} held");
    }

    /// Where the inner shoulder's chamfer cuts the last chamber (a crawler tire 124 mm across,
    /// slick on a 0.84 mm tread layer, on a 0.2 mm nozzle whose overhang limit is 20°), its roof
    /// stands under the ceiling, a wall from the chamfer, and leans no more than the arches.
    #[test]
    fn the_last_chamber_keeps_a_wall_from_the_inner_shoulder() {
        let values = json!({"class": "crawler", "diameter": 124.0, "tread": "slick", "tread_layer": 0.84});
        let entry = tire();
        let p = Params::check(&entry, &values).unwrap();
        let ctx = Ctx { printer: printer(0.2, Some(20.0)), ..Ctx::defaults() };
        let (class, sec) = section_of(&p, &ctx).unwrap();
        let tp = plan(&p, &ctx, &class, &sec).unwrap();
        let ch = tp.section.chambers.as_ref().unwrap();
        let last = ch.cells.last().unwrap();
        let top = last.iter().map(|q| q[1]).fold(f64::MIN, f64::max);
        assert!(top < ch.ceiling - 0.05, "the last chamber reaches {top:.3}, the ceiling {:.3}", ch.ceiling);
        check_chambers(&tp, ch, &ctx, &values);
    }

    /// A chambered tire's walls, chambers and spokes ([`a_hollow_tire_keeps_a_wall_inside_its_shoulder_in_every_class_and_tread`]).
    fn check_chambers(tp: &TirePlan, ch: &Chambers, ctx: &Ctx, values: &Value) {
        let (pr, lean) = (&ctx.printer, tp.sec.lean);
        let walls = tp.shape.chambered.unwrap();
        // Whole lines, and whole layers for the sidewalls, which lie flat.
        assert!(whole(walls.wall, pr.line) && whole(tp.shape.tread_layer, pr.line) && whole(tp.shape.side, pr.line) && whole(walls.sidewall, pr.layer), "{values}: {walls:?}");
        assert!(walls.wall >= pr.min_wall() && walls.sidewall >= tp.shape.side, "{values}");
        let o = &tp.section.outline;
        for (i, cell) in ch.cells.iter().enumerate() {
            assert!(area(cell) > 1.0, "{values}: chamber {i} runs clockwise or is empty: {cell:?}");
            // One loop that never crosses itself.
            let sides = edges(cell);
            for a in 0..sides.len() {
                for b in a + 2..sides.len() {
                    if !(a == 0 && b == sides.len() - 1) {
                        assert!(apart(sides[a], sides[b]) > 1e-6, "{values}: chamber {i} crosses itself");
                    }
                }
            }
            // A wall inside the section, and a wall from the next chamber.
            for &q in cell {
                assert!(inside(o, q), "{values}: chamber {i}'s {q:?} is outside the tire");
                let thinnest = edges(o).iter().map(|&(a, b)| to_segment(q, a, b)).fold(f64::MAX, f64::min);
                assert!(thinnest >= walls.wall - 1e-6, "{values}: chamber {i}'s {q:?} is {thinnest:.3} from the tire's outside");
            }
            for other in &ch.cells[i + 1..] {
                for e in edges(other) {
                    assert!(sides.iter().all(|&s| apart(s, e) >= walls.wall - 1e-6), "{values}: chambers {i} and the next are under a wall apart");
                }
            }
            // Its roof, every edge with TPU over it, leans at most the lean: none is flat.
            for (a, b) in sides {
                let (dr, dz) = (b[0] - a[0], b[1] - a[1]);
                if dr < -1e-9 {
                    assert!(dr.abs().atan2(dz.abs()) <= lean + 1e-9, "{values}: chamber {i}'s roof from {a:?} to {b:?} looks down past the lean");
                }
            }
            // The arch's apex touches the ceiling, but the last chamber's where the inner
            // shoulder's chamfer cuts it lower; none rises past it.
            let top = cell.iter().map(|p| p[1]).fold(f64::MIN, f64::max);
            let last = i == ch.cells.len() - 1;
            assert!(top <= ch.ceiling + 1e-9 && (last || (top - ch.ceiling).abs() < 1e-9), "{values}: chamber {i} stops {:.3} under the ceiling", ch.ceiling - top);
        }
        // The spokes' sections: each chamber's grown SPOKE_PAST into the walls round it, so the
        // spoke fills the chamber across and joins every wall, and stays inside the tire, a wall
        // less SPOKE_PAST from its outside. Whole lines thick, and 2 mm apart at the bead walls.
        assert_eq!(ch.spans.len(), ch.cells.len(), "{values}");
        for (i, (span, cell)) in ch.spans.iter().zip(&ch.cells).enumerate() {
            assert!(area(span) > area(cell), "{values}: spoke {i}");
            for &q in cell {
                let gap = edges(span).iter().map(|&(a, b)| to_segment(q, a, b)).fold(f64::MAX, f64::min);
                let grow = SPOKE_PAST.min(0.35 * walls.wall).min(0.5 * walls.sidewall * lean.sin());
                assert!(inside(span, q) && gap >= grow * 0.69, "{values}: chamber {i}'s {q:?} is {gap:.3} inside its spoke");
            }
            for &q in span {
                let thinnest = edges(o).iter().map(|&(a, b)| to_segment(q, a, b)).fold(f64::MAX, f64::min);
                assert!(inside(o, q) && thinnest >= walls.wall - SPOKE_PAST - 1e-6, "{values}: spoke {i}'s {q:?} is {thinnest:.3} from the tire's outside
{span:?}
{cell:?}
{o:?}");
            }
            for other in &ch.spans[i + 1..] {
                for e in edges(other) {
                    assert!(edges(span).iter().all(|&s| apart(s, e) > 0.1), "{values}: spokes {i} and the next touch");
                }
                assert!(!other.iter().any(|&q| inside(span, q)) && !span.iter().any(|&q| inside(other, q)), "{values}: spokes {i} and the next overlap");
            }
        }
        if let Insert::Webs(Some(sp)) = &tp.insert {
            // 8 to 72 of them, fewer only where the bead walls take no more 2 mm apart.
            let fits = (2.0 * PI * ch.inner / (sp.thickness + SPOKE_GAP)).floor() as u32;
            assert!(whole(sp.thickness, pr.line) && sp.thickness >= pr.min_wall(), "{values}: {sp:?}");
            assert!((3..=72).contains(&sp.count) && (sp.count >= 8 || sp.count == fits), "{values}: {sp:?}, {fits} fit");
            let at_beads = 2.0 * PI * ch.inner / f64::from(sp.count);
            assert!(at_beads >= sp.thickness + SPOKE_GAP - 1e-9, "{values}: {} spokes crowd the bead walls", sp.count);
        }
    }

    /// The chamfers under a tire's lug tips ([`a_hollow_tire_keeps_a_wall_inside_its_shoulder_in_every_class_and_tread`]):
    /// each under a lug that stands off the bed, in bands one over the other from just under the
    /// tip, each taking all of the lug the cone leaves under it in its heights, and none touching
    /// another lug, of its step or the next ones round, where the cone stands inside the lugs.
    fn check_tips(tp: &TirePlan, values: &Value) {
        if tp.lugs.is_empty() {
            return;
        }
        let pitch = 2.0 * PI * tp.shape.band / f64::from(tp.count);
        let k = tp.lean.tan();
        for (i, lug) in tp.lugs.iter().enumerate() {
            let low = lug.iter().map(|p| p[1]).fold(f64::MAX, f64::min);
            // Under every lug that stands off the bed, but where lugs wedged together leave none.
            let has = tp.tips.iter().any(|t| t.lug == i);
            let wedged = tp.tips.iter().any(|t| t.bands.iter().any(|b| b.held));
            assert!(if wedged { !has || low > 1e-6 } else { has == (low > 1e-6) }, "{values}: lug {i}'s tip");
        }
        for tip in &tp.tips {
            let lug = &tp.lugs[tip.lug];
            let top = lug.iter().map(|p| p[1]).fold(f64::MIN, f64::max);
            let bands = &tip.bands;
            assert!(tip.from < tip.at[1] && tip.to > tip.at[1] && !bands.is_empty() && bands.len() <= crate::section::TIP_BANDS as usize, "{values}: {tip:?}");
            // One over the other from just under the tip to the lug's top, but for any held to
            // nothing between lugs wedged together, and each at least TIP_LEAST across.
            let held = bands.iter().any(|b| b.held);
            assert!(held || ((bands[0].z0 - tip.from).abs() < 1e-9 && (bands[bands.len() - 1].z1 - tip.to.min(top)).abs() < 1e-9), "{values}: {tip:?}");
            assert!(bands[0].z0 >= tip.from - 1e-9 && bands[bands.len() - 1].z1 <= tip.to.min(top) + 1e-9, "{values}: {tip:?}");
            for (a, b) in bands.iter().zip(bands.iter().skip(1)) {
                assert!(if held { a.z1 <= b.z0 + 1e-9 } else { (a.z1 - b.z0).abs() < 1e-9 }, "{values}: {tip:?}");
            }
            for b in bands {
                assert!(b.z0 < b.z1 && b.back + b.on >= crate::section::TIP_LEAST - 1e-9, "{values}: {tip:?}");
            }
            let under = |z: f64| crate::section::TIP_START + (z - tip.from) * k < tp.lug_height - 1e-6;
            for band in bands {
                for s in 0..=20 {
                    let z = band.z0 + (band.z1 - band.z0) * f64::from(s) / 20.0;
                    if !under(z) {
                        continue;
                    }
                    let (cut_lo, cut_hi) = (tip.at[0] - band.back, tip.at[0] + band.on);
                    // It takes all of its lug here, unless held short of a lug beside it.
                    if let Some((lo, hi)) = crate::section::lug_span(lug, z).filter(|_| !band.held) {
                        assert!(lo >= cut_lo - 1e-6 && hi <= cut_hi + 1e-6, "{values}: the chamfer under lug {}'s tip misses it at z = {z:.2}: {lo:.2}..{hi:.2} against {cut_lo:.2}..{cut_hi:.2}", tip.lug);
                    }
                    // And no other.
                    for (j, other) in tp.lugs.iter().enumerate() {
                        for step in [-1.0, 0.0, 1.0] {
                            if j == tip.lug && step == 0.0 {
                                continue;
                            }
                            if let Some((lo, hi)) = crate::section::lug_span(other, z) {
                                assert!(hi + step * pitch < cut_lo || lo + step * pitch > cut_hi, "{values}: the chamfer under lug {}'s tip reaches lug {j} at z = {z:.2}", tip.lug);
                            }
                        }
                    }
                }
            }
            // Its own lug is not there under the tip.
            assert!(crate::section::lug_span(lug, tip.from).is_none(), "{values}: {tip:?}");
        }
    }
}
