//! The `mold-box` entry (plan R3.3): a box to pour silicone round a printed master, and the silicone
//! it takes.
//!
//! Three styles. One-part: the master stands on the floor on its flat face, silicone over it, and
//! the mould opens on that face. Cut: the master hangs on its sprue (and vent pins) over the floor,
//! silicone all round, and the cured block is cut open along a zigzag to free it. Two-part: a
//! printed parting block holds the master's lower half for the first pour, with pits that become
//! the keys; it is taken out and the second half poured against the first.
//!
//! The walls are a printed frame that stands in a groove of a printed floor, or five plates with
//! finger joints, laid out flat for OmiLaser to cut. The reply gives the silicone's volume, from the
//! box less the master, and what to mix.

use super::{casting, casting_options, form, mix_reply, note, part_field, picked_body, read_body, readme, round, round2, short, Ctx, Fit};
use crate::geom::{air_traps, best_parting, best_parting_by, Frame};
use crate::materials::{self, Casting, Family, Surface};
use omicore::mesh::{High, Mesh};
use omicore::model::Run;
use omicore::outline::{polygon, Piece as Shape};
use omicore::schema::{choice, flag, int, num, opt, Entry, Opt, Params, When};
use omicore::sketch::Sketch;
use omicore::{Failure, Host};
use serde_json::{json, Value};
use std::f64::consts::PI;

const STYLES: [Opt; 3] = [
    opt("one", "One-part, open face").image("pictures/box-one.png").tip("The master stands on the floor on a flat face; the mold opens on that face, and you pour into it from there"),
    opt("cut", "One pour, cut open").image("pictures/box-cut.png").tip("The master hangs on its sprue over the floor, silicone all round; once cured, cut the block open with a zigzag to take the master out"),
    opt("two", "Two-part, with keys").image("pictures/box-two.png").tip("A printed parting block holds the master's lower half for the first pour; then the second half is poured against the first, keyed to it"),
];

const HOLDS: [Opt; 2] = [
    opt("sprue", "On its sprue").image("pictures/hold-sprue.png").tip("One post from the floor to the master's lowest point: the pour channel once the mold is turned over"),
    opt("pins", "On its sprue and vent pins").image("pictures/hold-pins.png").tip("The sprue, and a thin pin to every other low point: vents once the mold is turned over"),
];

const WALLS: [Opt; 2] = [
    opt("printed", "Printed").image("pictures/walls-printed.png").tip("A printed frame that stands in a groove in a printed floor"),
    opt("laser", "Laser-cut sheet").image("pictures/walls-laser.png").tip("Five plates with finger joints, laid out flat for OmiLaser to cut from 3 mm sheet"),
];

pub fn entry() -> Entry {
    let not_one = || When::NoneOf("style", &["one"]);
    let silicones = casting_options(false, |c| c.family.is_silicone());
    let castings = casting_options(false, |c| !c.family.is_silicone());
    let fields = vec![
        part_field("Master", "Click the printed master: the part the silicone is poured round. The box is built round it where it is, and it does not change. Editing a box, leave it empty to keep the same master")
            .optional()
            .link(readme::BOX),
        choice("style", "Mold", "cut", &STYLES).help("How the silicone mold comes off the master: an open face, a cut, or two halves").link(readme::BOX),
        choice("silicone", "Silicone", "moldstar15", &silicones).help("The mold rubber: it sets the mass to mix, the degassing and the release").section("Silicone").link(readme::MATERIALS),
        num("top", "Silicone over the top (mm)", 13.0, 10.0, 19.0).help("How deep the silicone stands over the master's highest point, in mm: ½ in (13) as Smooth-On asks, 10 at least"),
        num("sides", "Silicone round the sides (mm)", 13.0, 10.0, 25.0).help("The silicone between the master and the walls, in mm: thinner walls bulge when the mold is filled"),
        num("under", "Silicone under the master (mm)", 13.0, 10.0, 25.0).help("How far the master stands off the floor, in mm: the silicone under it").when(not_one()),
        int("keys", "Keys", 4, 3, 8).help("How many keys the two halves lock with: pits in the parting block, which the first pour fills").when(When::Is("style", "two")),
        num("zipper", "Cut depth (mm)", 3.0, 1.0, 4.0)
            .help("How deep each pass of the knife goes when you cut the block open, in mm: 3 to 4, in hills and valleys no wider than that")
            .when(When::NoneOf("style", &["one", "two"])),
        choice("hold", "Master held", "sprue", &HOLDS).help("What holds the master off the floor: they become the pour channel and the vents").section("Pouring").when(When::NoneOf("style", &["one", "two"])).link(readme::POUR),
        num("sprue", "Sprue Ø (mm)", 8.0, 4.0, 20.0).help("The pour channel's diameter, in mm: a printed post or rod the silicone forms round").when(not_one()),
        num("vent_d", "Vent pin Ø (mm)", 2.0, 1.5, 4.0).help("The vent pins' and rods' diameter, in mm: 2 prints well standing up").when(not_one()),
        choice("walls", "Walls", "printed", &WALLS).help("A printed frame and floor, or plates to cut on a laser").section("Box").link(readme::LASER),
        num("wall_t", "Wall (mm)", 2.4, 1.2, 10.0).help("The walls' thickness, in mm: 2.4 printed (about 6 lines), the sheet's thickness on a laser (3)"),
        int("fingers", "Finger pairs a joint", 3, 1, 8).help("How many finger and slot pairs join each pair of plates").when(When::Is("walls", "laser")),
        flag("model_silicone", "Model the silicone", true).help("A body of the silicone itself, the block the box holds: to see it, and to measure it"),
        choice("material", "Cast in it", "smoothcast300", &castings).help("What you will cast in the silicone mold: for the release it needs and what to watch").section("Casting").link(readme::MATERIALS),
    ];
    form("mold-box", "Mold box for silicone", "Mold box", false, fields)
}

/// The box's style.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    One,
    Cut,
    Two,
}

/// The inputs, read and checked.
#[derive(Clone, Debug)]
pub struct Asked {
    pub style: Style,
    pub silicone: Casting,
    pub top: f64,
    pub sides: f64,
    pub under: f64,
    pub keys: u32,
    pub zipper: f64,
    pub pins: bool,
    pub sprue: f64,
    pub vent_d: f64,
    pub laser: bool,
    pub wall_t: f64,
    pub fingers: u32,
    pub model_silicone: bool,
    pub casting: Casting,
}

pub fn ask(p: &Params) -> Result<Asked, Failure> {
    let style = match p.choice("style") {
        "one" => Style::One,
        "two" => Style::Two,
        _ => Style::Cut,
    };
    let silicone = casting(p, "silicone")?;
    let laser = p.choice("walls") == "laser";
    if laser && p.num("wall_t") < 2.0 {
        return Err(Failure::Input("wall_t", "is thinner than any sheet a laser box is cut from: 3 mm plywood or MDF is usual".into()));
    }
    Ok(Asked {
        style,
        silicone,
        top: p.num("top"),
        sides: p.num("sides"),
        under: if style == Style::One { 0.0 } else { p.num("under") },
        keys: p.int("keys"),
        zipper: p.num("zipper"),
        pins: p.choice("hold") == "pins",
        sprue: p.num("sprue"),
        vent_d: p.num("vent_d"),
        laser,
        wall_t: p.num("wall_t"),
        fingers: p.int("fingers"),
        model_silicone: p.flag("model_silicone"),
        casting: casting(p, "material")?,
    })
}

/// A rod or post: (x, y) and its radius, from `z0` up to `z1`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rod {
    pub at: [f64; 2],
    pub r: f64,
    pub z0: f64,
    pub z1: f64,
}

/// The box worked out.
#[derive(Clone, Debug)]
pub struct Plan {
    /// The silicone's box, the frame's inside as it is built: x and y, and its floor and fill line.
    pub x: (f64, f64),
    pub y: (f64, f64),
    pub floor: f64,
    pub fill: f64,
    /// The room the frame stands round the silicone asked for with, each side: a sliding fit's, so
    /// the parting block, the silicone asked for round the master, slides into the frame.
    pub room: f64,
    /// Where a two-part mould parts.
    pub h: Option<f64>,
    /// The sprue and vent posts under the master (cut), or rods over it (two-part).
    pub rods: Vec<Rod>,
    /// The two-part keys: pits in the parting block, (x, y), and their radius.
    pub keys: Vec<[f64; 2]>,
    pub key_r: f64,
    /// The volume of silicone each pour takes, mm³: one, or the first and second halves.
    pub pours: Vec<f64>,
    pub warnings: Vec<String>,
}

/// The volume of silicone the box from `z0` to `z1` over (x, y) takes round `master` and `rods`,
/// mm³: the box less the master's part inside it and the rods' parts inside it.
pub fn silicone_volume(x: (f64, f64), y: (f64, f64), z0: f64, z1: f64, master: &Mesh, rods: &[Rod]) -> f64 {
    let up = [0.0, 0.0, 1.0];
    let boxed = (x.1 - x.0) * (y.1 - y.0) * (z1 - z0);
    let inside = master.volume_below(up, z1) - master.volume_below(up, z0);
    let rods: f64 = rods.iter().map(|r| PI * r.r * r.r * (r.z1.min(z1) - r.z0.max(z0)).max(0.0)).sum();
    boxed - inside - rods
}

/// How much more a mm² of undercut in the printed parting block weighs than one in the silicone
/// half over it, when the two-part mould chooses where it parts: the block cannot give at all.
const RIGID: f64 = 1e4;

/// A hemisphere's volume: a key's bump or pit.
fn hemisphere(r: f64) -> f64 {
    2.0 / 3.0 * PI * r * r * r
}

/// Works the box out round the master's mesh `m`, its frame standing `room` further out each side
/// than the silicone asked for round the sides.
pub fn plan(a: &Asked, m: &Mesh, room: f64) -> Result<Plan, Failure> {
    let (lo, hi) = m.bounds().ok_or_else(|| Failure::Input("part", "has no mesh".into()))?;
    let up = [0.0, 0.0, 1.0];
    let x = (lo[0] - a.sides - room, hi[0] + a.sides + room);
    let y = (lo[1] - a.sides - room, hi[1] + a.sides + room);
    let floor = lo[2] - a.under;
    let fill = hi[2] + a.top;
    let mut warnings = Vec::new();
    let mut rods = Vec::new();
    let mut keys = Vec::new();
    let mut h = None;
    let key_r = (a.sides / 4.0).clamp(2.5, 5.0);
    match a.style {
        Style::One => {
            // It stands on its bottom: that face must be flat, and large enough to seal.
            let flat: f64 = (0..m.triangles.len())
                .filter(|&t| m.corners(t).iter().all(|p| p[2] <= lo[2] + 0.05))
                .map(|t| m.triangle_area(t))
                .sum();
            let footprint = (hi[0] - lo[0]) * (hi[1] - lo[1]);
            if flat < 0.15 * footprint {
                warnings.push(format!("the master has only {:.0} mm² flat on its bottom: it may not seal on the floor. Glue it down and seal round it with clay, or choose the cut style", flat));
            }
        }
        Style::Cut => {
            // Its sprue up to the lowest point, and vent pins up to the other low points: turned
            // over to cast, they are the pour channel and the vents at the high points.
            let lows = air_traps(m, [0.0, 0.0, -1.0], f64::NEG_INFINITY, (2.0 * a.sprue).max(4.0), 16);
            let lowest = lows.first().ok_or_else(|| Failure::Input("part", "has no lowest point".into()))?;
            rods.push(Rod { at: [lowest.at[0], lowest.at[1]], r: a.sprue / 2.0, z0: floor, z1: lowest.at[2] });
            if a.pins {
                for low in lows.iter().skip(1) {
                    rods.push(Rod { at: [low.at[0], low.at[1]], r: a.vent_d / 2.0, z0: floor, z1: low.at[2] });
                }
            }
        }
        Style::Two => {
            // The printed parting block that holds the master's lower half is rigid: it parts where
            // nothing below faces up, which would lock the block round the master, and else where
            // least catches the first pour's silicone.
            let cut = best_parting_by(m, up, 1.0, (1.0, RIGID)).ok_or_else(|| Failure::Input("part", "is too thin to part in two".into()))?;
            if cut.lower > 1.0 {
                return Err(Failure::Input(
                    "style",
                    format!("two-part leaves {:.0} mm² of the master facing up below its parting, wherever it parts: the printed parting block that holds its lower half would lock round it. Turn the master over, or pour it in one and cut it open (Mold: One pour, cut open)", cut.lower),
                ));
            }
            let widest = best_parting(m, up, 1.0).map_or(cut.h, |b| b.h);
            if cut.upper > 1.0 {
                let moved = if (widest - cut.h).abs() > 0.05 { format!(" (parted {:.1} mm up, off its widest section at {widest:.1} mm, so that the parting block comes off)", cut.h) } else { String::new() };
                warnings.push(format!("the master has {:.0} mm² above its parting that faces down{moved}: the first pour's silicone stretches past small undercuts there, but tears on deep ones", cut.upper));
            }
            h = Some(cut.h);
            // The sprue and vents rise from the master's high points through the first pour.
            let highs: Vec<High> = air_traps(m, up, cut.h + 0.5, (2.0 * a.sprue).max(4.0), 16);
            for (i, top) in highs.iter().enumerate() {
                let r = if i == 0 { a.sprue / 2.0 } else { a.vent_d / 2.0 };
                rods.push(Rod { at: [top.at[0], top.at[1]], r, z0: top.at[2], z1: fill + 2.0 });
            }
            // Keys round the master, half way out the side, spaced evenly but the first.
            let (ua, ub, va, vb) = (lo[0] - a.sides / 2.0, hi[0] + a.sides / 2.0, lo[1] - a.sides / 2.0, hi[1] + a.sides / 2.0);
            let (ea, eb) = (ub - ua, vb - va);
            let perimeter = 2.0 * (ea + eb);
            let n = a.keys as usize;
            for k in 0..n {
                let s = ((k as f64 + 0.5) / n as f64 + if k == 0 { 0.2 / n as f64 } else { 0.0 }) * perimeter;
                let s = s.rem_euclid(perimeter);
                keys.push(if s < ea {
                    [ua + s, va]
                } else if s < ea + eb {
                    [ub, va + s - ea]
                } else if s < 2.0 * ea + eb {
                    [ub - (s - ea - eb), vb]
                } else {
                    [ua, vb - (s - 2.0 * ea - eb)]
                });
            }
        }
    }
    let pours = match (a.style, h) {
        (Style::Two, Some(h)) => {
            let bumps = keys.len() as f64 * hemisphere(key_r);
            vec![silicone_volume(x, y, h, fill, m, &rods) + bumps, silicone_volume(x, y, floor, h, m, &rods) - bumps]
        }
        _ => vec![silicone_volume(x, y, floor, fill, m, &rods)],
    };
    Ok(Plan { x, y, floor, fill, room, h, rods, keys, key_r, pours, warnings })
}

/// How deep the floor's groove is, that the printed frame stands in.
const GROOVE: f64 = 1.2;
/// The printed floor's thickness, and how far it reaches past the frame.
const FLOOR: f64 = 3.0;
const MARGIN: f64 = 4.0;
/// How far the frame and the rods stand over the fill line.
const FREEBOARD: f64 = 3.0;

fn rect(x: (f64, f64), y: (f64, f64)) -> Shape {
    polygon(&[[x.0, y.0], [x.1, y.0], [x.1, y.1], [x.0, y.1]].map(|p| [round(p[0]), round(p[1])]))
}

fn grow(x: (f64, f64), by: f64) -> (f64, f64) {
    (x.0 - by, x.1 + by)
}

/// The posts or rods as one body of the run's open part, each extruded from its foot to its top:
/// from `floor` when it is a number (posts standing on a floor), else from just inside the master
/// at its foot (rods rising from it). The first makes the body, the others join it apart.
fn rods_body(run: &mut Run, name: &str, rods: &[Rod], floor: f64) -> Result<(), Failure> {
    for (i, r) in rods.iter().enumerate() {
        let z0 = if floor.is_finite() { floor } else { r.z0 - 0.3 };
        let label = if i == 0 { "sprue".to_string() } else { format!("vent {i}") };
        let circle = Shape::Circle { c: [round(r.at[0]), round(r.at[1])], r: round(r.r) };
        let s = run.sketch(&Sketch::of(format!("{name} {label} sketch"), Frame::Z.level(z0), &[circle]))?;
        let mut args = json!({"sketch": s, "distance": round(r.z1 - z0), "operation": if i == 0 { "new" } else { "join" }, "name": format!("{name} {label}")});
        if i == 0 {
            args["body_name"] = json!(name);
        } else {
            args["targets"] = json!([name]);
            args["touching"] = json!("one_body");
        }
        run.feature("solid.extrude", args)?;
    }
    Ok(())
}

/// Extrudes a new body from `shapes` on the level `z0` up to `z1`, in the run's open part.
#[allow(clippy::too_many_arguments)]
fn slab(run: &mut Run, name: &str, label: &str, shapes: &[Shape], z0: f64, z1: f64, op: &str, target: Option<&str>) -> Result<String, Failure> {
    let s = run.sketch(&Sketch::of(format!("{name} {label} sketch"), Frame::Z.level(z0), shapes))?;
    let mut args = json!({"sketch": s, "distance": round(z1 - z0), "operation": op, "name": format!("{name} {label}")});
    match target {
        Some(t) => args["targets"] = json!([t]),
        None => args["body_name"] = json!(name),
    }
    if op == "new" {
        run.feature("solid.extrude", args)
    } else {
        run.feature("solid.extrude", args)?;
        Ok(target.unwrap_or_default().to_owned())
    }
}

pub fn build(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let a = ask(p)?;
    let name = picked_body(p, "part")?.ok_or_else(|| Failure::Input("part", "pick the master to pour silicone round".into()))?;
    let ctx = Ctx::read(host, true)?;
    let body = read_body(host, "part", &name)?;
    let t = a.wall_t;
    // The frame stands round the silicone asked for with a sliding fit's room, and in the floor's
    // groove with the same; its inside is the silicone's box.
    let fit = ctx.fit(Fit::Sliding) / 2.0;
    let plan = plan(&a, &body.mesh, fit)?;
    // The parting block's pocket round the master, each side.
    let pocket = ctx.fit(Fit::Snug) / 2.0;
    let (fx, fy) = (plan.x, plan.y);
    let (ox, oy) = (grow(fx, t), grow(fy, t));
    let fb = plan.floor;
    let frame_top = plan.fill + FREEBOARD;
    let mut stems: Vec<String> = Vec::new();
    let floor_stem = format!("{name} mold box floor");
    let walls_stem = format!("{name} mold box walls");
    let panels_stem = format!("{name} mold box panels");
    let block_stem = format!("{name} parting block");
    let rods_stem = format!("{name} pour rods");
    let posts_stem = format!("{name} sprue posts");
    let silicone_stem = format!("{name} silicone");
    if a.laser {
        stems.push(panels_stem.clone());
    } else {
        stems.extend([floor_stem.clone(), walls_stem.clone()]);
    }
    match a.style {
        Style::Two => stems.extend([block_stem.clone(), rods_stem.clone()]),
        Style::Cut if a.laser => stems.push(posts_stem.clone()),
        _ => {}
    }
    if a.model_silicone {
        stems.push(silicone_stem.clone());
    }
    let mut run = Run::start_in_design(host, &stems, "XY")?.previewing(ctx.preview);
    let mut printed: Vec<Value> = Vec::new();
    // The bodies the silicone is poured round besides the master: posts and rods.
    let mut tools: Vec<String> = Vec::new();
    let mid_x = (ox.0 + ox.1) / 2.0;
    if a.laser {
        // Five plates, each a sheet `t` thick, overlapping at the joints for the finger joints.
        let (_, pname) = run.part(&panels_stem)?;
        let floor_panel = slab(&mut run, &pname, "floor", &[rect(ox, oy)], fb - t, fb, "new", None)?;
        let mut panels = vec![floor_panel.clone()];
        let walls = [
            ("front", (ox, (oy.0, fy.0))),
            ("back", (ox, (fy.1, oy.1))),
            ("left", ((ox.0, fx.0), oy)),
            ("right", ((fx.1, ox.1), oy)),
        ];
        for (label, (wx, wy)) in walls {
            let s = run.sketch(&Sketch::of(format!("{pname} {label} sketch"), Frame::Z.level(fb - t), &[rect(wx, wy)]))?;
            let made = run.beside("solid.extrude", json!({"sketch": s, "distance": round(frame_top - (fb - t)), "operation": "new", "name": format!("{pname} {label}"), "body_name": format!("{pname} {label}")}))?;
            panels.push(made);
        }
        let count = a.fingers;
        // The floor to each wall, then the front and back to the sides.
        run.feature("solid.finger_joint", json!({"bodies": panels, "count": count, "name": format!("{pname} floor joints")}))?;
        run.feature("solid.finger_joint", json!({"bodies": [panels[1], panels[3], panels[4]], "count": count, "name": format!("{pname} front joints")}))?;
        run.feature("solid.finger_joint", json!({"bodies": [panels[2], panels[3], panels[4]], "count": count, "name": format!("{pname} back joints")}))?;
        // Laid out flat in a row beside the box: each wall turned down about its lower edge onto
        // the floor plate's level, a wall square to Y about X, one square to X about Y.
        let height = frame_top - (fb - t);
        let mut x = ox.1 + 20.0;
        for (i, (label, (wx, wy))) in walls.iter().enumerate() {
            let (axis, angle, width) = if wx.1 - wx.0 > wy.1 - wy.0 { ([1.0, 0.0, 0.0], -90.0, wx.1 - wx.0) } else { ([0.0, 1.0, 0.0], 90.0, height) };
            let origin = [wx.0, wy.0, fb - t];
            run.feature(
                "solid.move",
                json!({"bodies": [panels[i + 1]], "axis": axis, "angle": format!("{angle} deg"), "origin": origin.map(round), "translate": [round(x - wx.0), 0.0, round(t)], "name": format!("{pname} {label} laid flat")}),
            )?;
            x += width + 10.0;
        }
        printed.push(json!({"piece": pname, "cut": format!("{} plates of {} mm sheet, finger-jointed, laid flat: cut them with OmiLaser", panels.len(), short(t))}));
        if a.style == Style::Cut && !plan.rods.is_empty() {
            // The posts, printed apart, glued to the floor plate.
            let (_, sname) = run.part(&posts_stem)?;
            rods_body(&mut run, &sname, &plan.rods, fb)?;
            run.print_face([plan.rods[0].at[0], plan.rods[0].at[1], fb])?;
            tools.push(sname.clone());
            printed.push(json!({"piece": sname, "prints": "standing on their feet; glue each to the floor plate under the master's low point it holds"}));
        }
    } else {
        // The floor: a plate past the frame, with a groove the frame stands in.
        let (_, fname) = run.part(&floor_stem)?;
        let (gx, gy) = (grow(ox, fit), grow(oy, fit));
        let (ix, iy) = (grow(fx, -fit), grow(fy, -fit));
        let floor = slab(&mut run, &fname, "plate", &[rect(grow(ox, MARGIN), grow(oy, MARGIN))], fb - FLOOR, fb, "new", None)?;
        slab(&mut run, &fname, "groove", &[rect(gx, gy), rect(ix, iy)], fb - GROOVE, fb, "cut", Some(&floor))?;
        if a.style == Style::Cut {
            // The posts the master stands on, up from the floor.
            for (i, r) in plan.rods.iter().enumerate() {
                let label = if i == 0 { "sprue".to_string() } else { format!("vent pin {i}") };
                slab(&mut run, &fname, &label, &[Shape::Circle { c: [round(r.at[0]), round(r.at[1])], r: round(r.r) }], fb, r.z1, "join", Some(&floor))?;
            }
            tools.push(floor.clone());
        }
        run.print_face([mid_x, (oy.0 + oy.1) / 2.0, fb - FLOOR])?;
        printed.push(json!({"piece": fname, "prints": "flat, its groove up"}));
        // The frame: four walls in one, standing in the groove.
        let (_, wname) = run.part(&walls_stem)?;
        slab(&mut run, &wname, "frame", &[rect(ox, oy), rect(fx, fy)], fb - GROOVE, frame_top, "new", None)?;
        run.print_face([mid_x, oy.0 + t / 2.0, fb - GROOVE])?;
        printed.push(json!({"piece": wname, "prints": "standing on its foot, as it stands in the floor"}));
    }
    // The two-part style: the parting block, and the rods over the master.
    if let (Style::Two, Some(h)) = (a.style, plan.h) {
        let (_, bname) = run.part(&block_stem)?;
        // The block slides into the frame.
        let (bx, by) = (grow(plan.x, -plan.room), grow(plan.y, -plan.room));
        let block = slab(&mut run, &bname, "block", &[rect(bx, by)], fb, h, "new", None)?;
        // The printed master sits in a printed pocket with the profile's snug fit: it drops in
        // and lifts out, and the silicone can't run under it.
        run.feature("solid.combine", json!({"target": block, "tools": [name], "keep_tools": true, "operation": "cut", "offset": round(pocket), "name": format!("{bname} master")}))?;
        for (i, k) in plan.keys.iter().enumerate() {
            run.feature("solid.sphere", json!({"radius": round(plan.key_r), "center": [round(k[0]), round(k[1]), round(h)], "operation": "cut", "targets": [block], "name": format!("{bname} key {}", i + 1)}))?;
        }
        run.print_face([bx.0 + 2.0, (by.0 + by.1) / 2.0, fb])?;
        printed.push(json!({"piece": bname, "prints": "as it lies, its parting face up"}));
        if !plan.rods.is_empty() {
            let (_, rname) = run.part(&rods_stem)?;
            rods_body(&mut run, &rname, &plan.rods, f64::NAN)?;
            // Each dips into the master from its foot: cut back to the master's surface.
            run.feature("solid.combine", json!({"target": rname, "tools": [name], "keep_tools": true, "operation": "cut", "name": format!("{rname} on the master")}))?;
            // They print standing on their tops, which are level.
            run.print_face([plan.rods[0].at[0], plan.rods[0].at[1], plan.fill + 2.0])?;
            tools.push(rname.clone());
            printed.push(json!({"piece": rname, "prints": "standing on their tops; glue each foot to the master where it stands"}));
        }
    }
    // The silicone itself: the box less the master, the posts and rods, with its keys.
    let mut silicone = Vec::new();
    if a.model_silicone {
        let (_, sname) = run.part(&silicone_stem)?;
        let pours: Vec<(String, f64, f64)> = match plan.h {
            Some(h) => vec![(format!("{sname} top"), h, plan.fill), (format!("{sname} bottom"), fb, h)],
            None => vec![(sname.clone(), fb, plan.fill)],
        };
        for (i, (label, z0, z1)) in pours.iter().enumerate() {
            let s = run.sketch(&Sketch::of(format!("{label} sketch"), Frame::Z.level(*z0), &[rect(plan.x, plan.y)]))?;
            let args = json!({"sketch": s, "distance": round(z1 - z0), "operation": "new", "name": label, "body_name": label});
            let made = if i == 0 { run.feature("solid.extrude", args)? } else { run.beside("solid.extrude", args)? };
            // The posts stand in the one pour; the two-part rods rise through the first.
            let mut cut_by = vec![name.clone()];
            if i == 0 {
                cut_by.extend(tools.iter().cloned());
            }
            run.feature("solid.combine", json!({"target": made, "tools": cut_by, "keep_tools": true, "operation": "cut", "name": format!("{label} master")}))?;
            if let Some(h) = plan.h {
                for (k, key) in plan.keys.iter().enumerate() {
                    let op = if i == 0 { "join" } else { "cut" };
                    run.feature("solid.sphere", json!({"radius": round(plan.key_r), "center": [round(key[0]), round(key[1]), round(h)], "operation": op, "targets": [made], "name": format!("{label} key {}", k + 1)}))?;
                }
            }
            silicone.push(made);
        }
    }
    let total: f64 = plan.pours.iter().sum();
    let surface = Surface::printed(&ctx.printer.material);
    let pairing = materials::pair(&a.silicone, surface);
    let silicone_mould = Surface::silicone(&a.silicone).unwrap_or(Surface::PlatinumSilicone);
    let casting_pair = materials::pair(&a.casting, silicone_mould);
    let mut out = json!({
        "master": body.name,
        "style": match a.style { Style::One => "one-part", Style::Cut => "cut", Style::Two => "two-part" },
        "silicone": a.silicone.name,
        "box_inside_mm": [round2(plan.x.1 - plan.x.0), round2(plan.y.1 - plan.y.0), round2(plan.fill - plan.floor)],
        "fill_line_mm": round2(plan.fill),
        "silicone_volume_cm3": round2(total / 1000.0),
        "mix": mix_reply(&a.silicone, total),
        "pieces": printed,
        "master_pairing": {"master": surface.name(), "verdict": pairing.verdict.name(), "release": pairing.release, "notes": pairing.notes},
        "casting_pairing": {"material": a.casting.name, "verdict": casting_pair.verdict.name(), "release": casting_pair.release, "notes": casting_pair.notes},
        "safety": materials::safety(&a.silicone),
        "settings": ctx.describe(),
    });
    if let Some(h) = plan.h {
        out["parting_mm"] = json!(round2(h));
        out["parting_block"] = json!({"pocket_clearance_mm": round2(pocket), "fit": "snug, each side"});
    }
    if plan.pours.len() == 2 {
        out["pours_cm3"] = json!({"first_top_half": round2(plan.pours[0] / 1000.0), "second_bottom_half": round2(plan.pours[1] / 1000.0)});
        out["mix_each_pour"] = json!([mix_reply(&a.silicone, plan.pours[0]), mix_reply(&a.silicone, plan.pours[1])]);
        out["keys"] = json!({"count": plan.keys.len(), "radius_mm": round2(plan.key_r)});
    }
    if !plan.rods.is_empty() {
        out["sprue_and_vents"] = json!(plan.rods.iter().map(|r| json!({"at": [round2(r.at[0]), round2(r.at[1])], "diameter_mm": round2(2.0 * r.r)})).collect::<Vec<_>>());
    }
    if !silicone.is_empty() {
        out["silicone_bodies"] = json!(silicone);
    }
    let mut steps = vec![
        format!("seal the printed master with {} or a clear acrylic coat, so its layer lines don't show and it can't spoil the cure", materials::XTC_3D),
        "seal the box's joints from outside with hot glue or clay before you pour".to_string(),
    ];
    match a.style {
        Style::One => steps.push("glue the master's flat face to the floor; pour in one thin stream at the lowest corner, and let the silicone rise over the master".into()),
        Style::Cut => {
            steps.push("glue the master onto its sprue post (and pins); pour in one thin stream at a corner, away from the master".into());
            steps.push(format!("once cured, take the block off the floor and cut it open from the inside out, no deeper than {} mm a pass, in hills and valleys no wider than that, at least two passes between the master and the block's edge, staggered so the halves cannot slide", short(a.zipper)));
            steps.push("turn the mold over: the sprue post's hole is where you pour, the pins' holes are the vents".into());
        }
        Style::Two => {
            steps.push("set the master in the parting block, the rods glued to its top, and pour the first half over it".into());
            steps.push("once cured, turn it over, take the parting block out, brush Ease Release 200 on the silicone (a must: silicone sticks to silicone) and pour the second half".into());
        }
    }
    let degas = match a.silicone.degas {
        materials::Degas::Vacuum | materials::Degas::VacuumOptional => "vacuum the mixed silicone at 29 inHg until it rises, breaks and falls",
        _ => "no vacuum needed",
    };
    steps.push(degas.to_string());
    out["steps"] = json!(steps);
    if a.silicone.family == Family::TinSilicone && a.casting.family == Family::PlatinumSilicone {
        note(&mut out, "warnings", ["a tin silicone mold keeps platinum silicone from curing: choose a platinum silicone for this mold".to_string()]);
    }
    let mut warnings = plan.warnings.clone();
    warnings.extend(pairing.warnings);
    warnings.extend(casting_pair.warnings);
    note(&mut out, "warnings", warnings);
    run.finish(&mut out)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use omicore::model::V3;

    fn cube(lo: V3, hi: V3) -> Mesh {
        let p = |x: usize, y: usize, z: usize| [if x == 0 { lo[0] } else { hi[0] }, if y == 0 { lo[1] } else { hi[1] }, if z == 0 { lo[2] } else { hi[2] }];
        let positions = vec![p(0, 0, 0), p(1, 0, 0), p(1, 1, 0), p(0, 1, 0), p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)];
        let quads = [[0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4], [2, 3, 7, 6], [1, 2, 6, 5], [0, 4, 7, 3]];
        Mesh { positions, triangles: quads.iter().flat_map(|q| [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]).collect() }
    }

    fn asked(style: Style) -> Asked {
        Asked {
            style,
            silicone: *materials::find("moldstar15").unwrap(),
            top: 13.0,
            sides: 13.0,
            under: if style == Style::One { 0.0 } else { 13.0 },
            keys: 4,
            zipper: 3.0,
            pins: false,
            sprue: 8.0,
            vent_d: 2.0,
            laser: false,
            wall_t: 2.4,
            fingers: 3,
            model_silicone: true,
            casting: *materials::find("smoothcast300").unwrap(),
        }
    }

    #[test]
    fn the_silicone_is_the_box_less_the_master_and_its_rods() {
        // A master 20 × 20 × 10 in a box 13 bigger each side, 13 under it and over it.
        let m = cube([0.0, 0.0, 0.0], [20.0, 20.0, 10.0]);
        let v = silicone_volume((-13.0, 33.0), (-13.0, 33.0), -13.0, 23.0, &m, &[]);
        assert!((v - (46.0 * 46.0 * 36.0 - 4000.0)).abs() < 1e-6, "{v}");
        // A sprue post Ø8 from the floor to the master takes its own volume.
        let post = Rod { at: [10.0, 10.0], r: 4.0, z0: -13.0, z1: 0.0 };
        let with = silicone_volume((-13.0, 33.0), (-13.0, 33.0), -13.0, 23.0, &m, &[post]);
        assert!((v - with - PI * 16.0 * 13.0).abs() < 1e-6);
        // Only the part of the master inside the box counts: a box from 5 up holds half of it.
        let half = silicone_volume((-13.0, 33.0), (-13.0, 33.0), 5.0, 23.0, &m, &[]);
        assert!((half - (46.0 * 46.0 * 18.0 - 2000.0)).abs() < 1e-6, "{half}");
    }

    #[test]
    fn a_one_part_box_starts_at_the_masters_bottom() {
        let m = cube([0.0, 0.0, 0.0], [20.0, 20.0, 10.0]);
        let p = plan(&asked(Style::One), &m, 0.0).unwrap();
        assert_eq!((p.floor, p.fill), (0.0, 23.0));
        assert!(p.rods.is_empty() && p.warnings.is_empty());
        assert!((p.pours[0] - (46.0 * 46.0 * 23.0 - 4000.0)).abs() < 1e-6);
        // 46 × 46 × 23 less the master is 44.7 cm³: 52.7 g of Mold Star 15 at 1.18.
        let mix = materials::mix(&asked(Style::One).silicone, p.pours[0] / 1000.0);
        assert!((mix.mass_g - p.pours[0] / 1000.0 * 1.18).abs() < 1e-9);
    }

    #[test]
    fn the_silicone_fills_the_frame_with_its_room() {
        // A frame standing 0.275 further out each side than the 13 mm asked for: the silicone is
        // the box it stands round, and the volume is that box's.
        let m = cube([0.0, 0.0, 0.0], [20.0, 20.0, 10.0]);
        let p = plan(&asked(Style::One), &m, 0.275).unwrap();
        assert_eq!((p.x, p.y, p.room), ((-13.275, 33.275), (-13.275, 33.275), 0.275));
        assert!((p.pours[0] - (46.55 * 46.55 * 23.0 - 4000.0)).abs() < 1e-6, "{}", p.pours[0]);
    }

    #[test]
    fn a_cut_box_hangs_the_master_on_its_sprue_and_pins() {
        let m = cube([0.0, 0.0, 0.0], [20.0, 20.0, 10.0]);
        let p = plan(&asked(Style::Cut), &m, 0.0).unwrap();
        assert_eq!(p.floor, -13.0);
        assert_eq!(p.rods.len(), 1);
        let r = p.rods[0];
        assert_eq!((r.r, r.z0, r.z1), (4.0, -13.0, 0.0));
        // The silicone less the post.
        assert!((p.pours[0] - (46.0 * 46.0 * 36.0 - 4000.0 - PI * 16.0 * 13.0)).abs() < 1e-6);
    }

    #[test]
    fn a_two_part_box_parts_the_master_and_keys_the_halves() {
        let m = cube([0.0, 0.0, 0.0], [20.0, 20.0, 10.0]);
        let a = asked(Style::Two);
        let p = plan(&a, &m, 0.0).unwrap();
        assert_eq!(p.h, Some(5.0));
        assert_eq!(p.keys.len(), 4);
        // The sprue rod rises from the master's top through the first pour.
        assert_eq!((p.rods.len(), p.rods[0].z0, p.rods[0].z1), (1, 10.0, 25.0));
        // The two pours add up to the box less the master and the rod, the keys moving silicone
        // from the second pour to the first.
        let whole = 46.0 * 46.0 * 36.0 - 4000.0 - PI * 16.0 * 13.0;
        assert!((p.pours[0] + p.pours[1] - whole).abs() < 1e-6);
        assert!(p.pours[0] > 46.0 * 46.0 * 18.0 - 2000.0 - PI * 16.0 * 13.0);
        // Keys are spaced so the halves go together one way.
        let gaps: Vec<f64> = (0..4).map(|i| (p.keys[i][0] - p.keys[(i + 1) % 4][0]).hypot(p.keys[i][1] - p.keys[(i + 1) % 4][1])).collect();
        assert!(gaps.iter().fold(f64::MIN, |a, b| a.max(*b)) - gaps.iter().fold(f64::MAX, |a, b| a.min(*b)) > 1.0, "{gaps:?}");
    }

    /// A driver figure as tests/driver.sc draws it: shoulders Ø28 and 6 tall, a neck Ø10, a head Ø20
    /// round z = 20; revolved about Z.
    fn driver() -> Mesh {
        let mut section = vec![[0.001, 0.0], [14.0, 0.0], [14.0, 6.0], [5.0, 6.0]];
        // The head from where the neck meets it, 60° under its equator, to its top.
        section.extend((0..=15).map(|k| {
            let a = (-60.0 + 10.0 * k as f64).to_radians();
            [(10.0 * a.cos()).max(0.001), 20.0 + 10.0 * a.sin()]
        }));
        crate::geom::revolved(&section, 48)
    }

    #[test]
    fn a_two_part_box_parts_where_its_block_comes_off_the_master() {
        // Widest at its head's equator, the driver would leave its shoulders' top (537 mm²) facing
        // up in the parting block's half: a printed block would lock round them. It parts in its
        // shoulders instead, the head's underside over the parting for the silicone to stretch past.
        let m = driver();
        let widest = best_parting(&m, [0.0, 0.0, 1.0], 1.0).unwrap();
        assert!(widest.h > 19.0 && widest.h < 21.0 && widest.lower > 500.0, "{widest:?}");
        let p = plan(&asked(Style::Two), &m, 0.0).unwrap();
        let h = p.h.unwrap();
        let cut = crate::geom::undercuts(&m, [0.0, 0.0, 1.0], h);
        assert!(h > 1.0 && h < 6.0 && cut.lower < 1e-6 && cut.upper > 500.0, "{cut:?}");
        assert!(p.warnings.iter().any(|w| w.contains("so that the parting block comes off")), "{:?}", p.warnings);
        // A cone standing on its base faces up below any parting: no block comes off it. Its side
        // in 30 rows, so that some lie under the least parting.
        let mut side = vec![[0.001, 0.0]];
        side.extend((0..=30).map(|k| [(10.0 - k as f64 / 3.0).max(0.001), 0.5 * k as f64]));
        let cone = crate::geom::revolved(&side, 48);
        assert!(matches!(plan(&asked(Style::Two), &cone, 0.0), Err(Failure::Input("style", _))));
        // Turned over, it lifts out of the block, which holds all but its top millimetre.
        let over = Mesh { positions: cone.positions.iter().map(|p| [p[0], -p[1], 15.0 - p[2]]).collect(), triangles: cone.triangles.clone() };
        let p = plan(&asked(Style::Two), &over, 0.0).unwrap();
        let cut = crate::geom::undercuts(&over, [0.0, 0.0, 1.0], p.h.unwrap());
        assert!(cut.lower < 1e-6 && p.h.unwrap() > 13.0, "{cut:?}");
    }

    #[test]
    fn a_master_that_does_not_stand_flat_is_warned_of() {
        // A cube stood on its edge has no flat bottom: here, one turned 45° about X.
        let c = cube([-5.0, -5.0, -5.0], [5.0, 5.0, 5.0]);
        let (s, k) = (std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2);
        let turned = Mesh { positions: c.positions.iter().map(|p| [p[0], k * p[1] - s * p[2], s * p[1] + k * p[2]]).collect(), triangles: c.triangles.clone() };
        let p = plan(&asked(Style::One), &turned, 0.0).unwrap();
        assert!(p.warnings.iter().any(|w| w.contains("flat on its bottom")), "{:?}", p.warnings);
    }
}
