//! `gear-plate`: gears cut from sheet (plan R3.4, omicore#49). A spur gear, an internal ring or a
//! rack, its teeth OmiGears' (omicore's gear code), cut as a laminated stack of layers on
//! alignment pins: straight, or stepped towards a helical or herringbone gear, and on a spur gear a
//! second gear of other teeth stacked on the first, a compound gear. Every layer is a laser part
//! of its own (`omicore::laser`), the kerf made up as the laser profile says: the flanks out and
//! the bore and the pins' holes in by half of it, or by LightBurn's kerf offset.

use super::{form, note, readme, round, round2, sheet_field, short, Ctx};
use crate::gearing::{Gear, Kind, Layer, Pins, Stack, Style};
use omicore::bore::{bore_fields, Bore, BORE};
use omicore::laser::{self as lz, font, Drawing, Sheet};
use omicore::model::{Place, Run};
use omicore::outline::{Outline, Piece, P};
use omicore::schema::{choice, flag, int, num, opt, Entry, Field, Opt, Params, Ty, When, FAR};
use omicore::{Failure, Host};
use serde_json::{json, Value};

const KINDS: [Opt; 3] = [
    opt("spur", "Spur gear").image("pictures/gear-spur.png").tip("An external involute gear on a bore: OmiGears' teeth, cut from sheet"),
    opt("ring", "Internal ring").image("pictures/gear-ring.png").tip("Teeth inside a rim, for a pinion or the planets of a planetary set to run in; the pins stand in the rim"),
    opt("rack", "Rack").image("pictures/gear-rack.png").tip("Straight teeth along a bar, for a pinion to drive; the pins stand along the bar"),
];

const STYLES: [Opt; 3] = [
    opt("straight", "Straight").image("pictures/stack-straight.png").tip("Every layer the same: a thick spur gear"),
    opt("helical", "Stepped helical").image("pictures/stack-helical.png").tip("Each layer's teeth turned t · tan β / r further than the layer below: steps towards a helical gear, which meshes more smoothly. It meshes with a stack of the other hand"),
    opt("herringbone", "Stepped herringbone").image("pictures/stack-herringbone.png").tip("Turned a step a layer up to the middle, then back: no end thrust, and two of them mesh"),
];

const HANDS: [Opt; 2] = [
    opt("right", "Right hand").tip("The teeth turn counter-clockwise going up the stack, seen from above"),
    opt("left", "Left hand").tip("The teeth turn clockwise going up: the mate of a right-hand stack"),
];

/// How a hole fits what goes through it, over the size it is cut to.
const FITS: [Opt; 4] = [
    opt("press", "Press").tip("The hole 0.1 mm under the pin or the shaft (0.05 in acrylic): it holds without glue. Starting values: the profile's hole gauge tells your sheet's"),
    opt("snug", "Snug").tip("The hole the pin's or the shaft's size: it goes in with a push, and glue or a D flat holds it"),
    opt("sliding", "Sliding").tip("0.15 mm over (0.1 in acrylic): the gear turns on its shaft, an idler"),
    opt("loose", "Loose").tip("0.3 mm over (0.2 in acrylic): clearance only, for a screw"),
];

/// What a fit adds to a hole's diameter, mm: wood and card give and swell, rigid plastics don't.
pub fn allowance(fit: &str, material: &str) -> f64 {
    let rigid = matches!(material, "acrylic" | "pet");
    match (fit, rigid) {
        ("press", false) => -0.1,
        ("press", true) => -0.05,
        ("sliding", false) => 0.15,
        ("sliding", true) => 0.1,
        ("loose", false) => 0.3,
        ("loose", true) => 0.2,
        _ => 0.0,
    }
}

/// The kinds that have a bore and can carry a second gear: a spur gear's fields show for the
/// default kind, so a script that leaves `kind` out keeps them.
fn spur_only() -> When {
    When::NoneOf("kind", &["ring", "rack"])
}

pub fn entry() -> Entry {
    let mut fields = vec![
        choice("kind", "Gear", "spur", &KINDS).help("What is cut: a spur gear, an internal ring or a rack, each a stack of layers on alignment pins").section("Gear").link(readme::GEARS),
        int("teeth", "Teeth", 24, 6, 150).help("The number of teeth: 24 of module 2 make a 48 mm pitch circle. A ring takes at least 12"),
        num("module", "Module (mm)", 2.0, 1.0, 6.0)
            .help("The teeth's size, in mm: the pitch diameter is teeth × module, and a pair that meshes shares its module. 2 cuts cleanly in 3 mm plywood; below 1.5 the kerf takes a larger share of each tooth")
            .link(readme::GEARS),
        num("pressure_angle", "Pressure angle (°)", 20.0, 14.5, 25.0).help("The flanks' angle at the pitch circle, in degrees: 20 is standard, and a pair that meshes shares it"),
        num("backlash", "Backlash (mm)", 0.1, 0.0, 0.5).help("Taken off each tooth's thickness at the pitch circle, in mm, so a pair runs free: 0.1 suits laser-cut plywood, which swells a little"),
        num("root_fillet", "Root fillet (× module)", 0.25, 0.0, 0.4).help("The rounding at the teeth's roots, as a multiple of the module: it keeps a wooden tooth from cracking there. 0.25 to 0.38 is usual").when(spur_only()),
        num("rim", "Rim or bar (mm)", 8.0, 3.0, 50.0)
            .help("A ring's rim outside its teeth's roots, or a rack's bar below its teeth's roots, in mm: it holds the pins, a 2 mm wall each side of them")
            .when(When::OneOf("kind", &["ring", "rack"])),
        int("layers", "Layers", 3, 1, 12).help("How many sheets the gear is cut from and glued on the pins: 3 layers of 3 mm make a 9 mm face. Each layer is a part of its own").section("Stack").link(readme::STACKS),
        choice("style", "Layers", "straight", &STYLES).help("Every layer the same, or each turned a little from the one below: steps towards a helical or a herringbone gear. Laser-cut edges are square, so a stack only steps towards a helix").link(readme::STACKS),
        num("helix", "Helix angle (°)", 15.0, 1.0, 30.0)
            .help("The helix the steps follow, in degrees: each layer turns t · tan β / r, t the sheet and r the pitch radius (15° on 24 teeth of module 2 in 3 mm: 1.9° a layer)")
            .when(When::OneOf("style", &["helical", "herringbone"])),
        choice("hand", "Hand", "right", &HANDS).help("Which way the steps turn going up: a pair meshes right hand with left hand").when(When::Is("style", "helical")),
        flag("compound", "A second gear on top", false)
            .help("A compound gear: a second gear of other teeth stacked on the first, on the same pins and bore, so the two turn as one (a reduction stage in one part)")
            .when(spur_only()),
        int("teeth2", "Its teeth", 12, 6, 150).help("The second gear's teeth, same module: a 40-tooth gear with a 12-tooth one on top drives 40:12 through the next pair").when(When::On("compound")),
        int("layers2", "Its layers", 2, 1, 12).help("How many sheets the second gear is cut from, on top of the first's").when(When::On("compound")),
    ];
    fields.extend(bore());
    fields.extend([
        int("pins", "Alignment pins", 2, 0, 6).help("Pins through every layer, lining them up while the glue sets: wooden dowels, steel pins or M screws. 0: none, the bore alone lines them up").section("Pins").link(readme::GEAR_FITS),
        num("pin_d", "Pin diameter (mm)", 3.0, 2.0, 5.0).help("The pins' diameter, in mm: 3 mm dowel or steel pin, or an M3 screw; the fit sets the hole's").when(When::NonZero("pins")),
        choice("pin_fit", "Fit on the pins", "snug", &FITS).help("How tight the holes hold the pins, cut to the pin's size and this on top").when(When::NonZero("pins")),
        num("pin_circle", "Pin circle (mm, 0 = auto)", 0.0, 0.0, FAR)
            .help("The diameter of the circle the pins stand on, in mm. Automatic: midway between the bore and the teeth's roots (on a ring, in its rim), a 2 mm wall clear of both")
            .when(When::NonZero("pins").and(When::NoneOf("kind", &["rack"]))),
        flag("numbers", "Number the layers", true).help("Scores each layer's number on it, 1 at the bottom, so a stepped stack goes together in its order").section("Marks"),
        sheet_field(),
    ]);
    form("gear-plate", "Gears from sheet", "Gear plate", false, fields)
}

/// The bore's fields: omicore's, a 5 mm D by default (a NEMA 17 motor's shaft), shown for a spur
/// gear, and their fit.
fn bore() -> Vec<Field> {
    let mut fields = bore_fields(&BORE, "Bore (mm, 0 = none)");
    for f in &mut fields {
        match f.key {
            "bore" => {
                *f = f.clone().starting(5.0).when(spur_only()).section("Bore").link(readme::GEAR_FITS);
            }
            "bore_shape" => {
                if let Ty::Choice { default, .. } = &mut f.ty {
                    *default = "d";
                }
                *f = f.clone().when(spur_only());
            }
            // With a D the default shape, the flat shows unless another shape is chosen.
            "bore_flat" => {
                f.when = Some(When::NonZero("bore").and(When::NoneOf("bore_shape", &["round", "hex", "square", "keyway"])).and(spur_only()));
            }
            _ => {}
        }
    }
    fields.push(choice("bore_fit", "Fit on the shaft", "snug", &FITS).help("How tight the bore holds its shaft: snug on a D shaft, sliding for a gear that turns on its shaft").when(When::NonZero("bore").and(spur_only())));
    fields
}

/// The stack the inputs ask for, checked.
pub fn plan(p: &Params, ctx: &Ctx, sheet: &Sheet) -> Result<Stack, Failure> {
    let kind = match p.choice("kind") {
        "ring" => Kind::Ring,
        "rack" => Kind::Rack,
        _ => Kind::Spur,
    };
    let style = match p.choice("style") {
        "helical" => Style::Helical,
        "herringbone" => Style::Herringbone,
        _ => Style::Straight,
    };
    let material = ctx.profile.material.as_str();
    let mut gears = vec![Gear { teeth: p.int("teeth"), layers: p.int("layers") }];
    if kind == Kind::Spur && p.flag("compound") {
        gears.push(Gear { teeth: p.int("teeth2"), layers: p.int("layers2") });
    }
    let mut bore = Bore::of(p, &BORE, &omicore::bore::Fit { backlash: 0.0, clearance: 0.0, running: 0.0, seat: 0.0, name: "laser" });
    if kind != Kind::Spur {
        bore = Bore::NONE;
    } else if bore.is_some() {
        bore.clearance = allowance(p.choice("bore_fit"), material);
    }
    let count = p.int("pins");
    let diameter = p.num("pin_d");
    let pins = Pins { count, diameter, hole: diameter + if count > 0 { allowance(p.choice("pin_fit"), material) } else { 0.0 }, circle: p.num("pin_circle") / 2.0 };
    let stack = Stack {
        kind,
        module: p.num("module"),
        pressure_angle: p.num("pressure_angle"),
        backlash: p.num("backlash"),
        root_fillet: if kind == Kind::Spur { p.num("root_fillet") } else { 0.0 },
        gears,
        style,
        helix: if style == Style::Straight { 0.0 } else { p.num("helix") },
        left: style == Style::Helical && p.choice("hand") == "left",
        t: sheet.t,
        rim: p.num("rim"),
        pins,
        bore,
    };
    if stack.gears.len() > 1 && stack.gears[1].teeth == stack.gears[0].teeth {
        return Err(Failure::Input("teeth2", "is the first gear's: a compound gear's two gears differ, or add layers instead".into()));
    }
    stack.check().map_err(|(f, why)| Failure::Input(f, why))?;
    Ok(stack)
}

/// The stack's name: what it is, its teeth and its module.
fn stack_name(s: &Stack) -> String {
    let what = match s.kind {
        Kind::Spur => "Gear",
        Kind::Ring => "Ring",
        Kind::Rack => "Rack",
    };
    let teeth: Vec<String> = s.gears.iter().map(|g| g.teeth.to_string()).collect();
    format!("{what} z{} m{}", teeth.join("-"), short(s.module))
}

/// A layer's part name: the stack's, and its number up the stack when there are more than one.
fn layer_name(s: &Stack, l: &Layer) -> String {
    let total = s.layers().len();
    if total == 1 {
        stack_name(s)
    } else {
        format!("{} layer {}", stack_name(s), l.number + 1)
    }
}

/// A layer's number scored at `at` (the middle of its face's widest place, `depth` from its
/// edges), as tall as fits there, at most 6 mm; none when not even 1.5 mm capitals fit.
fn number(text: &str, at: P, depth: f64) -> Option<(Vec<Piece>, f64)> {
    let n = text.chars().count() as f64;
    // The text's box, w × h, within the circle of radius `depth` less a margin.
    let aspect = (5.0 * n - 1.0) / 6.0;
    let h = (2.0 * (depth - 0.6) / (aspect * aspect + 1.0).sqrt()).min(6.0);
    if h < 1.5 {
        return None;
    }
    let strokes = font::strokes(text, [at[0], at[1] - h / 2.0], h, font::Align::Centre, 0.0);
    Some((strokes.into_iter().map(Piece::Line).collect(), h))
}

pub fn build(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let ctx = Ctx::read(host)?;
    let sheet = ctx.sheet(p);
    let stack = plan(p, &ctx, &sheet)?;
    let layers = stack.layers();
    // Every layer's cut, before the first command that changes the design.
    let input = |(f, why): (&'static str, String)| Failure::Input(f, why);
    let cuts: Vec<Outline> = layers.iter().map(|l| stack.cut(l, sheet.grow)).collect::<Result<_, _>>().map_err(input)?;
    // The label and the point the sheet's surface and the print face are picked at: on the face
    // the teeth and the holes leave, the same on every layer, whichever way its teeth turn.
    let face = stack.face().map_err(input)?;
    let (spot, depth) = lz::deepest_point(&face, &[], &[]).ok_or_else(|| Failure::Input("pin_d", "leaves no face between the holes and the teeth".into()))?;
    let names: Vec<String> = layers.iter().map(|l| layer_name(&stack, l)).collect();
    let marks: Vec<Option<Vec<Piece>>> = layers.iter().map(|l| if p.flag("numbers") { number(&(l.number + 1).to_string(), spot, depth).map(|(s, _)| s) } else { None }).collect();
    let mut warnings: Vec<String> = ctx.printer_warnings.clone();
    let land = stack.tip_land();
    let kerf = ctx.profile.kerf;
    if land < 3.0 * kerf {
        warnings.push(format!("the teeth's tips are {:.2} mm across, under three kerfs ({:.2} mm): they burn thin and char. Use a larger module", land, 3.0 * kerf));
    }

    let mut run = Run::start_in_design(host, &names, "XY")?.previewing(ctx.preview);
    lz::make_rule(&mut run, &sheet, &ctx.profile.material)?;
    // The cuts are grown already, each as its shape wants: the teeth by their involute's own offset.
    let grown = Sheet { grow: 0.0, ..sheet.clone() };
    let total = layers.len();
    let mut first = None;
    for ((l, cut), mark) in layers.iter().zip(&cuts).zip(&marks) {
        run.progress(l.number as f32 / total as f32, &format!("layer {} of {total}", l.number + 1));
        let (part, name) = run.part(&names[l.number as usize])?;
        let mut d = Drawing::cutting(cut.clone());
        if let Some(strokes) = mark {
            d.score.extend(strokes.iter().cloned());
        }
        let point = lz::deepest_point(&face, &d.score, &[]).map(|(q, _)| q).unwrap_or(spot);
        d.pieces = vec![point];
        lz::build(&mut run, &name, &d, &grown, "teeth")?;
        run.place(part, Place::shift([0.0, 0.0, round(f64::from(l.number) * sheet.t)]));
        match first {
            None => {
                first = Some(part);
                if stack.kind == Kind::Rack {
                    run.slides(part);
                } else {
                    run.turns(part);
                }
            }
            Some(bottom) => run.fixed_on(part, bottom),
        }
    }
    let mut out = reply(&stack, &ctx, &sheet, p);
    if !warnings.is_empty() {
        out["warnings"] = json!(warnings);
    }
    run.finish(&mut out)?;
    Ok(out)
}

/// What the reply says: the gear, the stack, the bore and pins, the laser, and how to put it
/// together.
fn reply(s: &Stack, ctx: &Ctx, sheet: &Sheet, p: &Params) -> Value {
    let layers = s.layers().len();
    let mut out = json!({
        "kind": p.choice("kind"),
        "teeth": s.gears[0].teeth,
        "module": s.module,
        "pressure_angle_deg": s.pressure_angle,
        "backlash_mm": s.backlash,
        "layers": layers,
        "face_width_mm": round2(layers as f64 * sheet.t),
        "laser": ctx.describe(sheet),
    });
    match s.kind {
        Kind::Spur => {
            let g = s.spur(s.gears[0].teeth).circles();
            out["pitch_diameter_mm"] = json!(round2(2.0 * g.pitch));
            out["tip_diameter_mm"] = json!(round2(2.0 * g.tip));
            out["root_diameter_mm"] = json!(round2(2.0 * g.root));
        }
        Kind::Ring => {
            let r = s.ring();
            let c = r.circles();
            out["pitch_diameter_mm"] = json!(round2(2.0 * c.pitch));
            out["tip_diameter_mm"] = json!(round2(2.0 * c.tip));
            out["outer_diameter_mm"] = json!(round2(2.0 * r.outer_radius()));
            out["least_pinion_difference"] = json!(r.min_difference());
        }
        Kind::Rack => {
            let r = s.rack();
            out["pitch_mm"] = json!(round2(r.pitch()));
            out["length_mm"] = json!(round2(r.length()));
        }
    }
    if s.gears.len() > 1 {
        let g = s.spur(s.gears[1].teeth).circles();
        out["second_gear"] = json!({"teeth": s.gears[1].teeth, "layers": s.gears[1].layers, "pitch_diameter_mm": round2(2.0 * g.pitch), "tip_diameter_mm": round2(2.0 * g.tip)});
    }
    if s.style != Style::Straight {
        let per_layer: Vec<f64> = (0..s.gears.len()).map(|g| round2(s.step(g).abs().to_degrees())).collect();
        out["steps"] = json!({"style": p.choice("style"), "helix_deg": s.helix, "hand": if s.style == Style::Helical { if s.left { "left" } else { "right" } } else { "both" }, "turn_per_layer_deg": per_layer});
        if s.kind == Kind::Rack {
            out["steps"]["move_per_layer_mm"] = json!(round2(s.step(0).abs()));
            out["steps"].as_object_mut().map(|o| o.remove("turn_per_layer_deg"));
        }
    }
    if s.bore.is_some() {
        let mut b = s.bore.describe();
        b["fit"] = json!(p.choice("bore_fit"));
        b["allowance_mm"] = json!(s.bore.clearance);
        out["bore"] = b;
    }
    if s.pins.count > 0 {
        let at = s.pin_positions().unwrap_or_default();
        let mut pins = json!({"count": s.pins.count, "pin_mm": s.pins.diameter, "hole_mm": round(s.pins.hole), "fit": p.choice("pin_fit"), "length_mm": round2(layers as f64 * sheet.t)});
        if s.kind != Kind::Rack {
            pins["circle_diameter_mm"] = json!(round2(2.0 * at.first().map_or(0.0, |q| q[0].hypot(q[1]))));
        }
        out["pins"] = pins;
    }
    let kerf = match ctx.profile.kerf_in {
        lz::profile::KerfIn::Geometry => format!("The cut runs half the {} mm kerf outside the teeth and inside the holes: keep LightBurn's kerf offset at 0", short(ctx.profile.kerf)),
        lz::profile::KerfIn::Layer => format!("The teeth and holes are drawn as they come out: set the cut layer's kerf offset in LightBurn to {} mm, half the kerf", short(ctx.profile.kerf / 2.0)),
    };
    let mut notes = vec![kerf];
    if layers > 1 {
        notes.push(if s.pins.count > 0 {
            format!("Glue the {layers} layers in order, 1 at the bottom, on {} pins {} mm across and {} mm long", s.pins.count, short(s.pins.diameter), short(layers as f64 * sheet.t))
        } else {
            format!("Glue the {layers} layers in order, 1 at the bottom, lined up on the bore")
        });
    }
    match s.style {
        Style::Helical => notes.push("A stepped helical gear meshes with a stack of the other hand, the same helix angle and the same sheet".into()),
        Style::Herringbone => notes.push("A stepped herringbone meshes with another of the same helix angle and sheet, and takes no end thrust".into()),
        Style::Straight => {}
    }
    notes.push("Cut each layer with OmiLaser Export's LightBurn project, or export its flat pattern as DXF with OmiLaser's LightBurn profile (dxf/lightburn.json in the plugin's folder); Layout lays them out on a sheet".into());
    note(&mut out, "notes", notes);
    out
}

#[cfg(test)]
mod tests {
    use super::super::execute;
    use super::*;
    use omicore::outline::clearance;

    /// OmiLaser, as the fake host sees it.
    struct Laser;
    impl omicore::fake::Plugin for Laser {
        const COMMANDS: &'static [&'static str] = &crate::COMMANDS;
    }
    type Fake = omicore::fake::Fake<Laser>;

    fn run(h: &mut Fake, params: Value) -> Result<Value, Failure> {
        execute(h, "gear-plate", &params)
    }

    fn built(params: Value) -> (Fake, Value) {
        let mut h = Fake::default();
        let out = run(&mut h, params.clone()).unwrap_or_else(|e| panic!("{params}: {e:?}"));
        (h, out)
    }

    fn refused(params: Value) -> &'static str {
        let mut h = Fake::default();
        match run(&mut h, params.clone()) {
            Err(Failure::Input(field, why)) => {
                assert!(h.features().is_empty(), "{params}: refused after building {:?}", h.features());
                assert!(!why.is_empty());
                field
            }
            other => panic!("{params}: {other:?}"),
        }
    }

    #[test]
    fn the_defaults_cut_three_layers_of_a_24_tooth_gear_on_two_pins() {
        let (h, out) = built(json!({}));
        assert_eq!(out["components"], json!(["Gear z24 m2 layer 1", "Gear z24 m2 layer 2", "Gear z24 m2 layer 3"]));
        assert_eq!(out["print_faces"], out["components"]);
        assert_eq!((out["layers"].clone(), out["face_width_mm"].clone()), (json!(3), json!(9.0)));
        // Each layer: its cut sketch, the body extruded from it, its number scored, made sheet
        // metal with the 3 mm rule, laid on its bottom to print.
        for k in 1..=3 {
            let name = format!("Gear z24 m2 layer {k}");
            assert!(h.sketch(&format!("{name} laser cut")).is_some(), "{name}");
            assert!(h.sketch(&format!("{name} laser score")).is_some(), "{name}");
        }
        let recognized = h.args("sheet.recognize");
        assert_eq!(recognized.len(), 3);
        assert!(recognized.iter().all(|a| a["rule"] == json!("OmiLaser 3 mm")));
        assert_eq!(h.args("sheet.manage_rules").len(), 1);
        // Stacked one sheet apart on the axis: the bottom layer turns, the others ride on it.
        let moves = h.args("occurrence.move");
        assert_eq!(moves.len(), 2);
        assert_eq!(moves[1]["to_matrix"][11], json!(6.0));
        let joints: Vec<&str> = h.args("joint.as_built").iter().map(|a| a["type"].as_str().unwrap()).collect();
        assert_eq!(joints, ["revolute", "rigid", "rigid"]);
        // The cut grows half the 0.1 mm kerf: the bore and pins shrink by it, the tips grow.
        let cut = h.sketch("Gear z24 m2 layer 1 laser cut").unwrap();
        let pins: Vec<f64> = cut.iter().filter_map(|p| if let Piece::Circle { r, .. } = p { Some(*r) } else { None }).collect();
        assert_eq!(pins, [1.45, 1.45]);
        let reach = omicore::outline::reach(&cut);
        assert!((reach - 26.05).abs() < 1e-6, "{reach}");
        assert_eq!(out["pins"]["hole_mm"], json!(3.0));
        assert_eq!(out["bore"]["shape"], json!("d"));
        assert!(out["notes"].as_array().unwrap().iter().any(|n| n.as_str().unwrap().contains("kerf offset at 0")));
        // The print face's point lies well inside the face, clear of the holes and the number.
        let drawn = stack_face(&h, "Gear z24 m2 layer 1");
        for (_, _, point) in &h.print_faces {
            let q = [point[0].as_f64().unwrap(), point[1].as_f64().unwrap()];
            assert!(clearance(&drawn, q) > 3.0, "{q:?}");
        }
    }

    /// A layer's face as its cut sketch draws it: the gear's outline and its holes.
    fn stack_face(h: &Fake, part: &str) -> Outline {
        h.sketch(&format!("{part} laser cut")).unwrap()
    }

    #[test]
    fn a_layer_mode_profile_draws_the_teeth_as_they_come_out() {
        let mut h = Fake::default();
        h.set_param("laser_kerf_in", "layer", "text");
        let out = run(&mut h, json!({"layers": 1})).unwrap();
        assert_eq!(out["components"], json!(["Gear z24 m2"]));
        let cut = h.sketch("Gear z24 m2 laser cut").unwrap();
        assert!((omicore::outline::reach(&cut) - 26.0).abs() < 1e-6);
        assert!(out["notes"][0].as_str().unwrap().contains("0.05 mm, half the kerf"));
    }

    #[test]
    fn a_stepped_stack_turns_each_layers_teeth_about_the_pins() {
        let (h, out) = built(json!({"style": "helical", "helix": 20, "layers": 4}));
        let step = 3.0 * 20f64.to_radians().tan() / 24.0;
        assert_eq!(out["steps"]["turn_per_layer_deg"], json!([round2(step.to_degrees())]));
        // The pins' holes are where they were on every layer; the teeth are not.
        let circles = |o: &Outline| o.iter().filter_map(|p| if let Piece::Circle { c, r } = p { Some((*c, *r)) } else { None }).collect::<Vec<_>>();
        let (a, b) = (h.sketch("Gear z24 m2 layer 1 laser cut").unwrap(), h.sketch("Gear z24 m2 layer 2 laser cut").unwrap());
        assert_eq!(circles(&a), circles(&b));
        assert_ne!(a, b);
        // A herringbone comes back: its first and last layers alike.
        let (h, _) = built(json!({"style": "herringbone", "layers": 4}));
        assert_eq!(h.sketch("Gear z24 m2 layer 1 laser cut"), h.sketch("Gear z24 m2 layer 4 laser cut"));
        assert_ne!(h.sketch("Gear z24 m2 layer 1 laser cut"), h.sketch("Gear z24 m2 layer 2 laser cut"));
    }

    #[test]
    fn a_compound_gear_stacks_a_second_gear_on_the_same_pins() {
        let (h, out) = built(json!({"teeth": 40, "compound": true, "teeth2": 14, "layers": 2, "layers2": 3, "bore": 5, "pin_d": 2}));
        let names: Vec<&str> = out["components"].as_array().unwrap().iter().map(|c| c.as_str().unwrap()).collect();
        assert_eq!(names.len(), 5);
        assert!(names.iter().all(|n| n.starts_with("Gear z40-14 m2 layer")), "{names:?}");
        assert_eq!(out["second_gear"]["teeth"], json!(14));
        // The top layers are the 14-tooth gear's: their tips 16 mm out (and the kerf's half).
        let top = h.sketch("Gear z40-14 m2 layer 5 laser cut").unwrap();
        assert!((omicore::outline::reach(&top) - 16.05).abs() < 1e-6);
        let bottom = h.sketch("Gear z40-14 m2 layer 1 laser cut").unwrap();
        assert!((omicore::outline::reach(&bottom) - 42.05).abs() < 1e-6);
        // The same pins, on a circle that fits the smaller gear.
        let pins = |o: &Outline| o.iter().filter_map(|p| if let Piece::Circle { c, .. } = p { Some(*c) } else { None }).collect::<Vec<_>>();
        assert_eq!(pins(&top), pins(&bottom));
        assert!(pins(&top)[0][0] + 1.0 + 2.0 <= 14.0 - 2.5 + 1e-9);
    }

    #[test]
    fn rings_and_racks_hold_their_pins_in_the_rim() {
        let (h, out) = built(json!({"kind": "ring", "teeth": 60, "layers": 2}));
        assert_eq!(out["components"], json!(["Ring z60 m2 layer 1", "Ring z60 m2 layer 2"]));
        assert!(out.get("bore").is_none());
        let cut = h.sketch("Ring z60 m2 layer 1 laser cut").unwrap();
        // The rim's outside, 62.5 + 8 out and half a kerf more.
        assert!((omicore::outline::reach(&cut) - 70.55).abs() < 1e-6);
        let (h, out) = built(json!({"kind": "rack", "teeth": 20, "layers": 2, "style": "helical", "helix": 10}));
        assert_eq!(out["components"], json!(["Rack z20 m2 layer 1", "Rack z20 m2 layer 2"]));
        assert!(out["steps"]["move_per_layer_mm"].as_f64().unwrap() > 0.5);
        assert_eq!(h.args("joint.as_built")[0]["type"], json!("slider"));
    }

    #[test]
    fn a_preview_builds_the_layers_without_sheet_metal_or_print_faces() {
        let mut h = Fake { preview: true, ..Fake::default() };
        let out = run(&mut h, json!({})).unwrap();
        assert!(h.args("sheet.recognize").is_empty() && h.args("sheet.manage_rules").is_empty() && h.print_faces.is_empty());
        assert_eq!(out["components"].as_array().unwrap().len(), 3);
        assert!(out.get("print_faces").is_none());
    }

    #[test]
    fn what_cannot_be_cut_is_refused_before_anything_is_built() {
        assert_eq!(refused(json!({"bore": 40})), "bore");
        assert_eq!(refused(json!({"teeth": 8, "pin_d": 5})), "pin_d");
        assert_eq!(refused(json!({"pin_circle": 46})), "pin_circle");
        assert_eq!(refused(json!({"kind": "ring", "teeth": 10})), "teeth");
        assert_eq!(refused(json!({"kind": "rack", "rim": 4})), "rim");
        assert_eq!(refused(json!({"compound": true, "teeth2": 24})), "teeth2");
        assert_eq!(refused(json!({"compound": true, "layers": 9, "layers2": 8})), "layers2");
        assert_eq!(refused(json!({"teeth": 4})), "teeth");
        // A bad laser parameter is the sheet's to blame.
        let mut h = Fake::default();
        h.set_param("laser_kerf", "3 mm", "mm");
        assert!(matches!(run(&mut h, json!({})), Err(Failure::Input("sheet", _))));
    }

    #[test]
    fn the_tallest_stacks_stay_within_256_host_calls() {
        for params in [
            json!({"teeth": 150, "compound": true, "teeth2": 140, "layers": 12, "layers2": 4, "style": "helical", "helix": 30}),
            json!({"kind": "ring", "teeth": 150, "layers": 12, "pins": 6, "style": "herringbone"}),
            json!({"kind": "rack", "teeth": 150, "layers": 12, "pins": 6}),
        ] {
            let (h, out) = built(params.clone());
            assert_eq!(out["layers"].as_u64(), Some(if params["compound"] == json!(true) { 16 } else { 12 }));
            assert!(h.calls.len() <= 256, "{params}: {} host calls", h.calls.len());
        }
    }

    #[test]
    fn fits_give_and_take_by_material() {
        assert_eq!(allowance("press", "plywood"), -0.1);
        assert_eq!(allowance("press", "acrylic"), -0.05);
        assert_eq!(allowance("snug", "mdf"), 0.0);
        assert_eq!(allowance("sliding", "pet"), 0.1);
        let (_, out) = built(json!({"pin_fit": "press", "bore_fit": "sliding"}));
        assert_eq!(out["pins"]["hole_mm"], json!(2.9));
        assert_eq!(out["bore"]["allowance_mm"], json!(0.15));
        assert!(crate::gearing::MAX_LAYERS >= 12);
    }
}
