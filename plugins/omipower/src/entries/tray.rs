//! Trays and boxes for packs and electronics (plan, section 6.2, the LiPo tray; the visual plan's
//! `tray` card). A tray is a floor with low rails round the pack, strap slots either side and a
//! notch for its leads; a box has walls to the pack's top and a printed slide lid. Both are sized
//! from the pack's largest size plus a loose fit, and carry the grid's holes in their floor.

use super::{bed_face, extrude, face_point, finish_part, floor_field, grid_field, mm, note, readme, round, settings, strap_places, strap_slots, wall_field, Base, Lid, Op};
use crate::grid::Grid;
use crate::layers::{self, GRAVITY, KNOCK, PACK_DENSITY};
use omicore::grain;
use crate::outline::Piece;
use crate::packs::{self, Chemistry, Pack, LIPO_NOTES};
use crate::schema::{above, choice, int, num, opt, Entry, Opt, Params, When};
use crate::shapes::{circle, rect, rounded};
use crate::sketch::Plane;
use crate::{Failure, Host};
use serde_json::{json, Value};

const PACKS: [Opt; 7] = [
    opt("2s", "2S LiPo, standard").tip("A 2S hard case at the racing rules' largest: 139 × 47 × 25.1, so every legal pack fits").image("pictures/pack-2s.png"),
    opt("2s-shorty", "2S LiPo, shorty").tip("97 × 47 × 25.1: the largest shorty found").image("pictures/pack-2s-shorty.png"),
    opt("2s-low", "2S LiPo, low profile").tip("139 × 47 × 18.5").image("pictures/pack-2s-low.png"),
    opt("nimh", "NiMH stick").tip("Six sub-C cells in a stick: 140 × 48 × 25 at most").image("pictures/pack-nimh.png"),
    opt("esc", "ESC").tip("A brushed ESC of the QuicRun 1060 class: 36.5 × 32.2 × 18").image("pictures/pack-esc.png"),
    opt("receiver", "Receiver").tip("A small 3-channel receiver: 37.6 × 22.3 × 13").image("pictures/pack-receiver.png"),
    opt("custom", "Custom").tip("Your own pack or box: its length, width and height").image("pictures/pack-custom.png"),
];

const STYLES: [Opt; 2] = [
    opt("tray", "Tray").tip("A floor with low rails round the pack: straps hold it down").image("pictures/tray-tray.png"),
    opt("box", "Box with a lid").tip("Walls to the pack's top and a printed lid sliding in from the lead end").image("pictures/tray-box.png"),
];

const NOTCHES: [Opt; 3] = [
    opt("end", "At the end").tip("A notch in the end wall for the leads, 16 mm wide"),
    opt("side", "At the side").tip("A notch in the side wall near the end"),
    opt("none", "None").tip("No notch: the leads go over the rails"),
];

pub fn entry() -> Entry {
    let custom = || When::Is("pack", "custom");
    let fields = vec![
        choice("pack", "Holds", "2s", &PACKS)
            .help("The pack or the electronics it holds: sized from the largest the type comes in, plus the clearance")
            .link(readme::TRAYS)
            .section("Pack"),
        above("pack_length", "Length (mm)", 139.0, 0.0, 400.0).help("Your pack's length, in mm, its leads' plugs left out").when(custom()),
        above("pack_width", "Width (mm)", 47.0, 0.0, 300.0).help("Your pack's width, in mm").when(custom()),
        above("pack_height", "Height (mm)", 25.1, 0.0, 200.0).help("Your pack's height, in mm").when(custom()),
        num("clearance", "Clearance (mm, 0 = from the printer)", 0.0, 0.0, 2.0)
            .help("Room added to the pack's length and width, in mm. 0 takes the printer profile's loose fit, 0.55 by default; the visual plan's 0.5 is about the same"),
        choice("style", "Style", "tray", &STYLES).help("An open tray held by straps, or a closed box with a slide lid").link(readme::TRAYS).section("Tray"),
        num("rail_height", "Rails (mm)", 8.0, 2.0, 100.0).help("How high the rails stand above the floor round a tray's pack, in mm: a third of the pack's height or so").when(When::NoneOf("style", &["box"])),
        choice("lead_notch", "Lead notch", "end", &NOTCHES).help("Where the pack's leads leave: a notch in the +X end wall, or in the side near it"),
        wall_field(2.0),
        floor_field(2.0),
        int("straps", "Straps", 2, 0, 4).help("How many straps hold the pack: each passes through a slot either side. 2 for a stick pack"),
        above("strap_width", "Strap width (mm)", 20.0, 0.0, 50.0).help("Your straps' width, in mm: their slots are 1 mm wider and 3 mm across").when(When::NonZero("straps")),
        grid_field("Mounting"),
    ];
    super::entry("tray", "Tray or box", "Tray", fields)
}

/// The notch for a pack's leads. // proposal: room for a 2S pack's main and balance leads
const NOTCH: f64 = 16.0;

/// The walls round a pack, sized for its knock: a pack thrown against a wall bends it at its foot
/// across the layers. The pack's mass is its size's ([`PACK_DENSITY`]); a knock of [`KNOCK`] g
/// pushes it on an end wall, or a side wall, along its length less a notch in it, at its
/// middle's height or the wall's top, whichever is lower (it tips over a rail's top). Each wall is
/// thickened outward from the one asked for, to two decimals, until its foot holds that across
/// the layers ([`layers::across`]): the pocket stays the pack's, where it was. The end walls are
/// sized each on its own; the side walls alike, as the thicker needs, for the lid's grooves.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Walls {
    /// The walls' thickness: along the pack's sides, and across its ends, at −X and at +X.
    sides: f64,
    ends: [f64; 2],
    /// The pack's mass, in g, and the greatest stress its knock puts across the walls' layers.
    mass: f64,
    stress: f64,
}

impl Walls {
    fn plan(pack: &Pack, inner: [f64; 2], stand: f64, wall: f64, notch: &str, material: &str) -> Walls {
        let [l, w, h] = pack.size;
        let mass = l * w * h / 1000.0 * PACK_DENSITY;
        let push = mass / 1000.0 * KNOCK * GRAVITY;
        let arm = stand.min(h / 2.0);
        let along = |length: f64| push / length.max(1.0);
        // The lead notch is in the +X end wall, or in the +Y side wall.
        let ends = [along(inner[1]), along(inner[1] - if notch == "end" { NOTCH } else { 0.0 })];
        let sides = along(inner[0] - if notch == "side" { NOTCH } else { 0.0 });
        // Up to 10 mm, the form's thickest wall.
        let thick = |q: f64| match layers::across(material) {
            Some(holds) => wall.max(((6.0 * q * arm / holds).sqrt() * 100.0).ceil() / 100.0).min(10.0_f64.max(wall)),
            None => wall,
        };
        let (te, ts) = ([thick(ends[0]), thick(ends[1])], thick(sides));
        let stress = layers::wall_stress(ends[0], arm, te[0]).max(layers::wall_stress(ends[1], arm, te[1])).max(layers::wall_stress(sides, arm, ts));
        Walls { sides: ts, ends: te, mass, stress }
    }
}

pub fn build(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let s = settings(host)?;
    let printer = &s.printer;
    let pack: Pack = match p.choice("pack") {
        "custom" => Pack { key: "custom", name: "custom pack", size: [p.num("pack_length"), p.num("pack_width"), p.num("pack_height")], chemistry: Chemistry::LiPo },
        key => packs::pack(key).ok_or_else(|| Failure::Input("pack", "is not a pack this tray knows".into()))?,
    };
    let (wall, floor) = (p.num("wall"), p.num("floor"));
    if wall + 1e-9 < printer.min_wall() {
        return Err(Failure::Input("wall", format!("is thinner than two printed lines ({} mm with this printer)", mm(round(printer.min_wall())))));
    }
    let room = match p.num("clearance") {
        x if x > 0.0 => x,
        _ => printer.fit_loose,
    };
    let [l, w, h] = pack.size;
    let inner = [l + room, w + room];
    let boxed = p.choice("style") == "box";
    let notch = p.choice("lead_notch");
    // How high the walls stand over the floor: a box's to its lid's underside, and its lid.
    let stand = if boxed {
        h + room / 2.0 + 0.5
    } else {
        let rail = p.num("rail_height");
        if rail > h + 1e-9 {
            return Err(Failure::Input("rail_height", format!("is {} mm, higher than the pack, {} mm: choose the box", mm(rail), mm(h))));
        }
        rail
    };
    let walls = Walls::plan(&pack, inner, stand, wall, notch, &printer.material);
    // The body from −X to +X: the pocket stays centred, each end wall its own thickness.
    let (x0, x1) = (-inner[0] / 2.0 - walls.ends[0], inner[0] / 2.0 + walls.ends[1]);
    let outer = [x1 - x0, inner[1] + 2.0 * walls.sides];
    let (top, lid) = if boxed {
        let z = floor + stand;
        let lid = Lid::new(inner[1] / 2.0, (-inner[0] / 2.0, x1), z, walls.sides, printer).map_err(|why| Failure::Input("style", why))?;
        (z + lid.thickness, Some(lid))
    } else {
        (floor + stand, None)
    };
    if notch == "side" && inner[0] < NOTCH + 8.0 {
        return Err(Failure::Input("lead_notch", format!("a side notch needs a pack {} mm long or more", mm(NOTCH + 8.0))));
    }
    // An end notch leaves a wall's thickness of end wall either side of it, so the wall keeps its
    // corners and the pack's end bears on them. // proposal: the wall's thickness
    if notch == "end" && inner[1] < NOTCH + 2.0 * wall {
        return Err(Failure::Input("lead_notch", format!("an end notch, {} mm wide, needs a pack {} mm wide or more: choose the side notch or none", mm(NOTCH), mm(round(NOTCH + 2.0 * wall)))));
    }
    // As many straps as asked for and fit along the pack, each with 4 mm beside it.
    let asked = p.int("straps");
    let strap = p.num("strap_width");
    let fit = (inner[0] / (strap + 4.0)).floor() as u32;
    if asked > 0 && fit == 0 {
        return Err(Failure::Input("strap_width", format!("is {} mm: no strap that wide fits along a {} mm pack", mm(strap), mm(round(inner[0])))));
    }
    let straps = asked.min(fit);
    let grid = Grid::of(p.choice("grid"), s.scale);
    let hole = grid.map_or(0.0, |g| g.drawn(printer.hole_comp));
    let holes = grid.map_or(Vec::new(), |g| g.holes(inner, hole / 2.0 + 1.5));
    // The strap flanges' plate, centred, reaching as far as the body's farther end.
    let mut base = Base { half: [x1.max(-x0), outer[1] / 2.0], corner: 3.0, ..Base::default() };
    if straps > 0 {
        let (slots, reach) = strap_slots(&strap_places(inner[0], straps), outer[1] / 2.0, strap);
        base.slots = slots;
        base.half[1] = reach;
    }
    let label = match pack.key {
        "2s" => "2S".to_string(),
        "2s-shorty" => "2S shorty".to_string(),
        "2s-low" => "2S low".to_string(),
        "nimh" => "NiMH stick".to_string(),
        "esc" => "ESC".to_string(),
        "receiver" => "receiver".to_string(),
        _ => format!("{}x{}x{}", mm(l), mm(w), mm(h)),
    };
    let noun = if boxed { "box" } else { "tray" };
    let stem = format!("{} {noun} {label}", if pack.chemistry == Chemistry::Electronics { "Electronics" } else { "Battery" });
    let lid_stem = format!("{} lid {label}", if pack.chemistry == Chemistry::Electronics { "Electronics" } else { "Battery" });
    let mut stems = vec![stem.clone()];
    if lid.is_some() {
        stems.push(lid_stem.clone());
    }
    let [ox, oy] = outer;
    let grid_holes: Vec<Piece> = holes.iter().map(|&c| circle(c, hole / 2.0)).collect();
    // It prints on its floor: the strap flanges' plate and the body's footprint, less the chamfer
    // round them, the strap slots and the grid's holes. The point lies well inside the walls.
    // Without flanges, the body's footprint is taken as wide as its nearer end reaches each way,
    // well inside it.
    let near = x1.min(-x0);
    let bed = if straps > 0 { base.bed(printer, &grid_holes) } else { bed_face([near, oy / 2.0], wall.min(3.0), printer, &grid_holes) };
    let face = face_point(&bed, near).ok_or_else(|| Failure::Input("wall", "leaves the floor no flat face to print on".into()))?;
    let (mut run, preview) = super::start(host, &stems)?;
    let (tray, name) = run.part(&stem)?;
    extrude(&mut run, &name, "body", Plane::Across(0.0), &rounded([x0, -oy / 2.0], [x1, oy / 2.0], wall.min(3.0)), 0.0, top, Op::New)?;
    if straps > 0 {
        extrude(&mut run, &name, "strap flanges", Plane::Across(0.0), &base.outline(), 0.0, floor.clamp(2.0, 3.0).min(top), Op::Join)?;
    }
    let [ix, iy] = inner;
    extrude(&mut run, &name, "pocket", Plane::Across(floor), &[rect([-ix / 2.0, -iy / 2.0], [ix / 2.0, iy / 2.0])], 0.0, top + 1.0 - floor, Op::Cut)?;
    let leads: Vec<Piece> = match notch {
        "end" => vec![rect([ix / 2.0 - 0.5, -NOTCH / 2.0], [x1 + 0.5, NOTCH / 2.0])],
        "side" => vec![rect([ix / 2.0 - 4.0 - NOTCH, iy / 2.0 - 0.5], [ix / 2.0 - 4.0, oy / 2.0 + 0.5])],
        _ => Vec::new(),
    };
    // A box's leads leave above its floor: the pack sits on 2 mm of wall there.
    let notch_foot = if boxed { floor + 2.0 } else { floor };
    extrude(&mut run, &name, "lead notch", Plane::Across(notch_foot), &leads, 0.0, top + 1.0 - notch_foot, Op::Cut)?;
    if !holes.is_empty() {
        extrude(&mut run, &name, "grid holes", Plane::Across(-0.5), &grid_holes, 0.0, floor + 1.0, Op::Cut)?;
    }
    if let Some(lid) = &lid {
        lid.cut(&mut run, &name, top)?;
    }
    finish_part(&mut run, &name, &[[0.0, -base.half[1], 0.0]], face, printer, preview)?;
    let m = printer.material.as_str();
    let mut g = layers::grain(printer, "on its floor, open side up").load(layers::sized(
        grain::bend("the walls, the pack knocked against them", grain::Z),
        m,
        walls.stress,
        &format!("at their foot, a {} g {} knocked at {KNOCK} g", walls.mass.round(), if pack.chemistry == Chemistry::Electronics { "box" } else { "pack" }),
    ));
    if let Some(lid) = &lid {
        g = g.load(lid.neck(walls.sides, walls.mass, m));
    }
    if straps > 0 {
        g = g.load(grain::bend("the strap slots' outer bars, pulled by the straps", grain::X));
    }
    if grid.is_some() {
        g = g.load(grain::press("the floor, held on the grid by its pins", grain::Z));
    }
    run.layers(g);
    let body = run.body();
    let mut lid_index = None;
    if let Some(lid) = &lid {
        lid_index = Some(lid.build(&mut run, &lid_stem, printer, preview)?);
    }
    // The lid slides on the box, so it goes wherever the box is moved.
    if let Some(i) = lid_index {
        run.slides_on(i, Some(tray), None);
    }
    let mut hardware = Vec::new();
    if straps > 0 {
        hardware.push(format!("{straps} × hook-and-loop strap {} mm wide, about {} mm long", mm(strap), mm((2.0 * (w + h + floor) + 40.0).round())));
    }
    let mut out = json!({
        "pack": pack.name,
        "style": noun,
        "inside_mm": [round(ix), round(iy), round(top - floor)],
        "clearance_mm": round(room),
        "size_mm": [round(ox), round(2.0 * base.half[1]), round(top)],
        "grid_holes": holes.len(),
        "hardware": hardware,
        "print": {"face": "the floor, open side up", "material": printer.material, "walls_mm": wall},
        "walls_mm": {"sides": round(walls.sides), "ends": [round(walls.ends[0]), round(walls.ends[1])]},
        "body": body,
    });
    if let Some(g) = grid {
        out["grid"] = g.describe(p.choice("grid"), printer.hole_comp);
    }
    if pack.chemistry == Chemistry::LiPo {
        note(&mut out, "notes", LIPO_NOTES.iter().map(|n| n.to_string()).collect());
    }
    if straps < asked {
        note(&mut out, "notes", vec![format!("{straps} of the {asked} straps asked for fit along the pack")]);
    }
    // Each wall thickened, named with its thickness.
    let mut thick = Vec::new();
    if walls.sides > wall + 1e-9 {
        thick.push(format!("side walls {} mm", mm(round(walls.sides))));
    }
    match walls.ends {
        [a, b] if (a - b).abs() < 1e-9 && a > wall + 1e-9 => thick.push(format!("end walls {} mm", mm(round(a)))),
        [a, b] => {
            if a > wall + 1e-9 {
                thick.push(format!("−X end wall {} mm", mm(round(a))));
            }
            if b > wall + 1e-9 {
                thick.push(format!("+X end wall {} mm{}", mm(round(b)), if notch == "end" { ", beside the lead notch" } else { "" }));
            }
        }
    }
    if !thick.is_empty() {
        note(
            &mut out,
            "notes",
            vec![format!(
                "its {}, not {}: a {} g {} knocked at {KNOCK} g against them would bend thinner ones apart across their layers",
                thick.join(", "),
                mm(wall),
                walls.mass.round(),
                if pack.chemistry == Chemistry::Electronics { "box" } else { "pack" }
            )],
        );
    }
    run.finish(&mut out)?;
    if lid_index.is_some() {
        out["motion_note"] = json!("the lid slides along X on a slider joint: drive it to open the box");
    }
    Ok(out)
}
