//! The `print-check` entry (plan 5.2): which bodies print without support, standing as they are
//! marked to print (their print face), as they lie (+Z up), or the best way the check finds, and
//! for each problem what it is, where, its value against the printer profile's limit, its area and
//! the fixes that would clear it.
//!
//! It reads the design and changes nothing, unless asked: to mark each body's print face the best
//! way up it found, or to mark the problems with red spheres in a component of their own, which a
//! form's preview shows as it is filled in. The report is the reply, and a line for each body in
//! SolidCraft's Messages panel.
//!
//! A run reads, for each body: where its component is placed, its mesh (`model.mesh`), its faces
//! (`model.faces`: the cylinders, to tell holes from bosses and teardrops from round holes, and
//! the flat faces it could stand on), and the face points of its curved regions lie on (a fillet's
//! face is named `blend`). The analysis is [`crate::analysis`].

use super::fastener::{as_v3, resolve, Body};
use super::{form, note, readme};
use crate::analysis::{self, Cylinder, Hints, Limits, Orientation, Passes, Probe, Problem, Report, Severity};
use crate::geom::{add, cross, dot, norm, round, scale, sub, unit, v3, V3};
use crate::mesh::Mesh;
use omicore::model;
use omicore::schema::{choice, flag, num, opt, picks, Entry, Opt, Params, When};
use omicore::settings;
use omicore::{Failure, Host, Level};
use serde_json::{json, Value};

const WAYS: [Opt; 3] = [
    opt("marked", "As marked").image("pictures/up-marked.png").tip("Each body standing on its print face, as an STL or 3MF export lays it; one with no print face lies as it is, +Z up"),
    opt("z", "As it lies, +Z up").image("pictures/up-z.png").tip("Each body as it lies in the design, standing on its lowest point"),
    opt("best", "Find the best").image("pictures/up-best.png").tip("Tries each body on its largest flat faces and along its axes, and checks it the way that prints best"),
];

/// The most bodies one run checks: four or five host calls each, within a run's 256.
pub const MOST_BODIES: u32 = 24;
/// The most problems one run marks with a sphere each.
const MOST_MARKS: usize = 40;
/// What the marks' component is called.
const MARKS: &str = "Print check marks";

pub fn entry() -> Entry {
    let best = || When::Is("up", "best");
    let fields = vec![
        picks("bodies", "Bodies (none = every visible body)", &["body"], MOST_BODIES)
            .optional()
            .help("The bodies to check: pick up to 24, or none to check every visible body. Each is checked on its own, standing the way the next field says")
            .section("What to check")
            .link(readme::CHECK),
        choice("up", "Which way up", "marked", &WAYS)
            .help("How each body stands on the bed: on its print face (Mark the print face, or Fastener's and Split's parts, set one), as it lies with +Z up, or the best way the check finds")
            .link(readme::CHECK_UP),
        flag("set_face", "Mark the best as the print face", false)
            .help("Marks each body's print face on the flat face it stands on the best way found, so an STL or 3MF export lays it so. The only change the check makes, besides marks")
            .when(best()),
        flag("lying", "Keep long parts lying down", true)
            .help("A long part stood on end breaks between its layers: the search counts that against standing it up, so an arm or a beam stays lying down")
            .when(best()),
        num("overhang", "Overhang limit (°, 0 = the profile's)", 0.0, 0.0, 80.0)
            .help("The steepest overhang that prints, in degrees from vertical: a wall is 0, a ceiling 90. 0 takes the printer profile's, 46.4° for a 0.4 mm nozzle on 0.2 mm layers. Cura's support angle is this; Prusa's, Orca's and Bambu's threshold is 90 less it")
            .section("Limits")
            .link(readme::CHECK_PASSES),
        num("bridge", "Longest bridge (mm, 0 = the profile's)", 0.0, 0.0, 100.0)
            .help("The longest flat span that prints across air, held at both ends, in mm. 0 takes the profile's: 5 is safe, 10 on a tuned printer. Up to twice it is a warning, more an error"),
        num("wall", "Thinnest wall (mm, 0 = two lines)", 0.0, 0.0, 10.0)
            .help("Walls thinner than this print hollow or not at all, in mm: two line widths (0.84 with a 0.4 nozzle) unless you set it. Under one line is an error; floors are judged by layers"),
        num("gap", "Print-in-place gap (mm, 0 = the profile's)", 0.0, 0.0, 4.0)
            .help("Faces closer than this fuse when printed, in mm: 0.30 side by side in PLA, 0.35 to 0.40 in PETG. 0 takes the profile's, and two layers one above the other"),
        flag("walls", "Walls and gaps", true)
            .help("Casts rays in and out of each body's surface to find walls thinner than two lines, floors thinner than two layers and gaps that fuse")
            .section("Passes"),
        flag("slices", "Slice pass", true)
            .help("Slices each body at layer steps and finds material that starts in mid-air where no face leans too far: a point or an edge facing down"),
        flag("between", "Gaps between the bodies", false)
            .help("The bodies are printed together, in place (a hinge, a coin in its card): also finds where one comes closer to another than the print-in-place gap"),
        flag("marks", "Mark the problems", false)
            .help("Puts a red sphere on each error and a yellow one on each warning (40 at most), in a component of their own, Print check marks: delete it when done. The form's preview shows them as you change the fields")
            .section("Marks"),
    ];
    form("print-check", "Print check", "Check", false, fields)
}

/// Where a body stands: its up, its bed's height along up, and what set it.
#[derive(Clone, Debug)]
struct Stand {
    up: V3,
    bed: f64,
    from: String,
}

/// A flat face of a body: its name, outward normal, a point that picks it (world), its area and
/// its index among the body's faces.
#[derive(Clone, Debug)]
pub(crate) struct Flat {
    pub(crate) name: String,
    pub(crate) normal: V3,
    pub(crate) point: V3,
    pub(crate) area: f64,
    pub(crate) index: Option<u64>,
}

/// What `model.faces` says of a body: its cylinders (name, origin, axis, radius, a point on the
/// face, its centroid) and its flat faces.
#[derive(Default)]
pub(crate) struct Faces {
    pub(crate) cylinders: Vec<(String, V3, V3, f64, V3, V3)>,
    pub(crate) flats: Vec<Flat>,
}

pub(crate) fn faces_of(reply: &Value) -> Faces {
    let mut out = Faces::default();
    for f in reply.get("faces").and_then(Value::as_array).into_iter().flatten() {
        let name = f.get("name").and_then(Value::as_str).unwrap_or_default().to_owned();
        let point = f.get("point").and_then(as_v3);
        let centroid = f.get("centroid").and_then(as_v3);
        if let Some(c) = f.get("cylinder").filter(|c| c.is_object()) {
            if let (Some(o), Some(a), Some(r), Some(p)) = (c.get("origin").and_then(as_v3), c.get("axis").and_then(as_v3).and_then(unit), c.get("radius").and_then(Value::as_f64), point) {
                out.cylinders.push((name, o, a, r, p, centroid.unwrap_or(p)));
            }
        } else if let (Some(n), Some(p)) = (f.get("plane_normal").and_then(as_v3).and_then(unit), point) {
            out.flats.push(Flat { name, normal: n, point: p, area: f.get("area").and_then(Value::as_f64).unwrap_or(0.0), index: f.get("index").and_then(Value::as_u64) });
        }
    }
    out
}

/// The face a piece of a face is a piece of: `name` without the qualifiers SolidCraft gives the
/// pieces a later feature split a face into, `#[` the faces round the piece `]`, `#k` after that when
/// nothing tells the pieces apart, and `#k` alone in older designs (`F4:side:l4` for
/// `F4:side:l4#[F10:top,F4:top]`). A name that is no piece's is itself.
pub(crate) fn piece_stem(name: &str) -> &str {
    let mut stem = name;
    loop {
        let mut rest = stem;
        let mut numbered = false;
        if let Some(i) = rest.rfind('#') {
            let digits = &rest[i + 1..];
            if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
                rest = &rest[..i];
                numbered = true;
            }
        }
        // `#[…]`, its brackets balanced.
        let mut qualified = None;
        if rest.ends_with(']') {
            let mut depth = 0usize;
            for (i, b) in rest.bytes().enumerate().rev() {
                match b {
                    b']' => depth += 1,
                    b'[' => {
                        depth -= 1;
                        if depth == 0 {
                            if i >= 2 && rest.as_bytes()[i - 1] == b'#' {
                                qualified = Some(&rest[..i - 1]);
                            }
                            break;
                        }
                    }
                    _ => {}
                }
            }
        }
        match qualified {
            Some(s) if !s.is_empty() => stem = s,
            _ if numbered && !rest.is_empty() => stem = rest,
            _ => return stem,
        }
    }
}

/// The flat face a body is marked to print on, from the name `body.print_faces` gives it.
///
/// That name is SolidCraft's reference to the face, which is not always the name `model.faces`
/// lists it by. A box's faces, a cylinder's caps and a face known by its history it names as
/// `model.faces` does. A face a later feature split into pieces it names whole (`F4:side:l4`),
/// where `model.faces` lists each piece (`F4:side:l4#[F10:top,F4:top]`): the pieces lie in one
/// plane, so any is the face. An extrude's cap it names by the end it closes, `F4:cap:low:<key>`
/// or `F4:cap:high:<key>`, where `model.faces` names it by its role (`F4:start`, `F4:top`,
/// `F4:bottom`); an extrude's side by the sketch curve it was swept from, `F4:side:l4`, where
/// `model.faces` may name it otherwise (`F4:side:s1.l4`, in an extrude of several profiles); and a
/// face it knows by nothing else by its index, `F4:face:12`. These it finds by their geometry, the
/// plane the extrude's sketch gives them (`timeline.inspect` the extrude, `sketch.inspect` its
/// sketch, whose plane is in its component's frame, turned into the world by the body's
/// placement):
/// - the low cap faces against the sketch's normal and the high one along it, whichever way the
///   extrude went: the largest of the extrude's flat faces that faces so;
/// - a side's plane holds its curve, a line of the sketch: the extrude's flat face, or failing one
///   any flat face, across the sketch's plane through both the line's ends.
///
/// None: no flat face is it.
pub(crate) fn print_face_flat(host: &mut dyn Host, body: &Body, name: &str, faces: &Faces) -> Option<Flat> {
    let largest = |it: &mut dyn Iterator<Item = &Flat>| it.max_by(|a, b| a.area.total_cmp(&b.area)).cloned();
    if let Some(f) = faces.flats.iter().find(|f| f.name == name) {
        return Some(f.clone());
    }
    let stem = piece_stem(name);
    if let Some(f) = largest(&mut faces.flats.iter().filter(|f| piece_stem(&f.name) == stem)) {
        return Some(f);
    }
    let (producer, role) = stem.strip_prefix('F')?.split_once(':')?;
    let feature: u64 = producer.parse().ok()?;
    let made_by = format!("F{feature}:");
    let own = |f: &&Flat| f.name.starts_with(&made_by);
    let roles: Vec<&str> = role.split(':').collect();
    match roles[..] {
        ["face", index, ..] => {
            let index: u64 = index.parse().ok()?;
            faces.flats.iter().find(|f| f.index == Some(index)).cloned()
        }
        ["cap", end, ..] | ["side", end, ..] => {
            let extrude = host.run("timeline.inspect", json!({"feature": feature})).ok()?;
            let sketch = extrude.get("definition")?.get("sketch")?.clone();
            let inspected = host.run("sketch.inspect", json!({"sketch": sketch})).ok()?;
            let plane = inspected.get("plane")?;
            let (o, x, y) = (plane.get("origin").and_then(as_v3).unwrap_or([0.0; 3]), plane.get("x_dir").and_then(as_v3)?, plane.get("y_dir").and_then(as_v3)?);
            let normal = unit(body.place.direction(cross(x, y)))?;
            if roles[0] == "cap" {
                let way = match end {
                    "low" => scale(normal, -1.0),
                    "high" => normal,
                    _ => return None,
                };
                return largest(&mut faces.flats.iter().filter(own).filter(|f| dot(f.normal, way) > 1.0 - 1e-6));
            }
            // The line the side was swept from, its ends in the world.
            let ends = line_ends(&inspected, end)?.map(|[u, v]| body.place.point(add(o, add(scale(x, u), scale(y, v)))));
            let holds = |f: &&Flat| dot(f.normal, normal).abs() < 0.99 && ends.iter().all(|q| dot(f.normal, sub(*q, f.point)).abs() < 1e-3);
            largest(&mut faces.flats.iter().filter(own).filter(holds)).or_else(|| largest(&mut faces.flats.iter().filter(holds)))
        }
        _ => None,
    }
}

/// The ends of the line `id` in a sketch as `sketch.inspect` gives it, in the sketch's own
/// coordinates: its `start_at` and `end_at`, or where its `start` and `end` points are.
fn line_ends(inspected: &Value, id: &str) -> Option<[[f64; 2]; 2]> {
    let curve = inspected.get("curves")?.as_array()?.iter().find(|c| c.get("id").and_then(Value::as_str) == Some(id))?;
    if curve.get("type").and_then(Value::as_str) != Some("line") {
        return None;
    }
    let xy = |v: &Value| -> Option<[f64; 2]> {
        let a = v.as_array()?;
        Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?])
    };
    let at = |end: &str| -> Option<[f64; 2]> {
        if let Some(p) = curve.get(format!("{end}_at").as_str()).and_then(xy) {
            return Some(p);
        }
        let point = curve.get(end)?.as_str()?;
        inspected.get("points")?.as_array()?.iter().find(|p| p.get("id").and_then(Value::as_str) == Some(point)).and_then(|p| p.get("at")).and_then(xy)
    };
    Some([at("start")?, at("end")?])
}

/// What an OmiPrint test piece probes on purpose, by the name the printer gives its body.
pub(crate) fn probe_of(body: &str) -> Option<Probe> {
    let lower = body.to_lowercase();
    if lower.starts_with("overhang fan") {
        Some(Probe::Overhangs)
    } else if lower.starts_with("bridge ladder") {
        Some(Probe::Bridges)
    } else if lower.starts_with("gap card") {
        Some(Probe::Gaps)
    } else {
        None
    }
}

/// The body's mesh in the world, as fine as SolidCraft gives it within its 16384 triangles: a
/// chord of a two-thousandth of the body's size, coarser when that is too many. `model.mesh` reads
/// a component's own body, in the component's frame, by the body's own name: a later placement's
/// world name, `Body (Component:2)`, it does not know. The body's placement takes it into the world.
pub(crate) fn read_mesh(host: &mut dyn Host, body: &Body, diag: f64) -> Result<Mesh, Failure> {
    let mut tolerance = (diag / 2000.0).clamp(0.02, 0.5);
    let mut last = String::new();
    for _ in 0..5 {
        match host.run("model.mesh", json!({"body": body.def, "tolerance": round(tolerance)})) {
            Ok(reply) => return Mesh::from_reply(&reply, &body.place).ok_or_else(|| Failure::Command("model.mesh".into(), format!("`{}` gave no mesh", body.world))),
            Err(Failure::Command(_, why)) => {
                last = why;
                tolerance *= 4.0;
            }
            Err(e) => return Err(e),
        }
    }
    Err(Failure::Input("bodies", format!("`{}` is too detailed to check: {last}", body.world)))
}

/// Which of the body's faces each point lies on, by name, as SolidCraft classifies them.
pub(crate) fn faces_at(host: &mut dyn Host, body: &str, points: &[V3]) -> Vec<Option<String>> {
    let mut out = Vec::with_capacity(points.len());
    for chunk in points.chunks(256) {
        let pts: Vec<Value> = chunk.iter().map(|p| v3(*p)).collect();
        match host.run("inspect.classify_points", json!({"body": body, "points": pts})) {
            Ok(reply) => {
                let results: Vec<Value> = reply.get("results").and_then(Value::as_array).cloned().unwrap_or_default();
                for k in 0..chunk.len() {
                    out.push(results.get(k).filter(|r| r.get("class").and_then(Value::as_str) == Some("on")).and_then(|r| r.get("face")).and_then(Value::as_str).map(str::to_owned));
                }
            }
            Err(_) => out.extend(std::iter::repeat_n(None, chunk.len())),
        }
    }
    out
}

/// How many points along a hole lying down are asked whether its wall runs over its top.
const TOPS: usize = 5;

/// Which of the body's cylinders are holes, and which holes run round over their top, as
/// SolidCraft classifies a point just inside each and the top of each circle at points along it,
/// as far as its triangles in `mesh` (the body's, in the world) reach along its axis: a hole
/// cross-drilled at one of them still shows its top at the others.
pub(crate) fn cylinders(host: &mut dyn Host, body: &str, faces: &Faces, up: V3, mesh: &Mesh) -> Vec<Cylinder> {
    let mut asked: Vec<V3> = Vec::new();
    for (_, o, a, r, p, _) in &faces.cylinders {
        let w = sub(*p, *o);
        let radial = unit(sub(w, scale(*a, dot(w, *a)))).unwrap_or([1.0, 0.0, 0.0]);
        asked.push(sub(*p, scale(radial, (0.3 * r).min(0.3))));
    }
    // The tops of those that lie down and are large enough to be judged by theirs.
    let mut tops: Vec<std::ops::Range<usize>> = Vec::new();
    for (_, o, a, r, _, c) in &faces.cylinders {
        let start = asked.len();
        if let Some(z) = unit(sub(up, scale(*a, dot(up, *a)))).filter(|_| *r > analysis::ROUND_HOLE + 1e-6) {
            let along: Vec<f64> = match analysis::axial_extent(mesh, *o, *a, *r) {
                Some((s0, s1)) if s1 - s0 > 1e-6 => (0..TOPS).map(|k| s0 + (s1 - s0) * (k as f64 + 0.5) / TOPS as f64).collect(),
                _ => vec![dot(sub(*c, *o), *a)],
            };
            asked.extend(along.iter().map(|s| add(add(*o, scale(*a, *s)), scale(z, *r))));
        }
        tops.push(start..asked.len());
    }
    let mut classes: Vec<Option<(String, Option<String>)>> = Vec::new();
    for chunk in asked.chunks(256) {
        let pts: Vec<Value> = chunk.iter().map(|q| v3(*q)).collect();
        let reply = host.run("inspect.classify_points", json!({"body": body, "points": pts})).ok();
        let results: Vec<Value> = reply.and_then(|r| r.get("results").and_then(Value::as_array).cloned()).unwrap_or_default();
        for k in 0..chunk.len() {
            classes.push(results.get(k).map(|r| (r.get("class").and_then(Value::as_str).unwrap_or_default().to_owned(), r.get("face").and_then(Value::as_str).map(str::to_owned))));
        }
    }
    let mut out = Vec::new();
    for (k, (name, o, a, r, _, _)) in faces.cylinders.iter().enumerate() {
        let hole = match classes.get(k).cloned().flatten() {
            Some((class, _)) if class == "outside" => true,
            Some((class, _)) if class == "inside" => false,
            _ => continue,
        };
        // Round over its top where its wall reaches the top of its circle anywhere along it.
        let on_top = |i: usize| matches!(classes.get(i).cloned().flatten(), Some((class, Some(face))) if class == "on" && face == *name);
        let round_top = (!tops[k].is_empty()).then(|| tops[k].clone().any(on_top));
        out.push(Cylinder { name: name.clone(), origin: *o, axis: *a, radius: *r, hole, round_top: if hole { round_top } else { None }, blend: name.contains("blend") });
    }
    out
}

/// The limits the form asks for: the profile's, each one the form sets replacing it.
fn limits(p: &Params, printer: &settings::Printer) -> Limits {
    let mut lim = Limits::of(printer);
    let set = |key: &str| Some(p.num(key)).filter(|v| *v > 0.0);
    if let Some(v) = set("overhang") {
        lim.overhang = v;
    }
    if let Some(v) = set("bridge") {
        lim.bridge = v;
    }
    if let Some(v) = set("wall") {
        lim.wall = v;
    }
    if let Some(v) = set("gap") {
        lim.gap = v;
    }
    lim
}

fn problem_json(p: &Problem) -> Value {
    json!({
        "kind": p.kind,
        "severity": p.severity.name(),
        "what": p.what,
        "at": v3(p.at).as_array().map(|a| a.iter().map(|x| json!((x.as_f64().unwrap_or(0.0) * 100.0).round() / 100.0)).collect::<Vec<_>>()),
        "box": {"min": p.lo.map(|x| (x * 100.0).round() / 100.0), "max": p.hi.map(|x| (x * 100.0).round() / 100.0)},
        "value": p.value,
        "limit": p.limit,
        "unit": p.unit,
        "area_mm2": p.area,
        "fixes": p.fixes,
    })
}

fn orientation_json(o: &Orientation, from: V3) -> Value {
    json!({
        "up": o.up.map(|x| (x * 1e4).round() / 1e4 + 0.0),
        "turn": analysis::turn(from, o.up),
        "cost": (o.cost * 1000.0).round() / 1000.0,
        "overhang_mm2": (o.overhang * 10.0).round() / 10.0,
        "on_bed_mm2": (o.contact * 10.0).round() / 10.0,
        "height_mm": (o.height * 100.0).round() / 100.0,
        "on_a_face": o.on_face,
    })
}

fn short(p: V3) -> String {
    format!("({}, {}, {})", (p[0] * 10.0).round() / 10.0, (p[1] * 10.0).round() / 10.0, (p[2] * 10.0).round() / 10.0)
}

/// One body checked, for the reply.
struct Checked {
    body: Body,
    stand: Stand,
    report: Report,
    ranked: Vec<Orientation>,
    flats: Vec<Flat>,
}

pub fn build(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let picked: Vec<String> = p
        .raw("bodies")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|pick| pick.get("name").or_else(|| pick.get("body")).and_then(Value::as_str).map(str::to_owned).ok_or_else(|| Failure::Input("bodies", format!("each pick must be a body: {pick}"))))
        .collect::<Result<_, _>>()?;
    let way = p.choice("up").to_owned();
    let marks = p.flag("marks");
    // A preview shows only the marks: without them it has nothing to show.
    if !marks && host.run("plugin.preview", json!({}))?.get("preview").and_then(Value::as_bool) == Some(true) {
        return Ok(json!({"preview": true}));
    }
    let printer = settings::read(host)?.printer;
    let lim = limits(p, &printer);
    let names = host.run("inspect.measure", json!({"names_only": true}))?;
    let world_names: Vec<(String, String)> = names
        .get("bodies")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|b| Some((b.get("name")?.as_str()?.to_owned(), b.get("definition").and_then(Value::as_str).or_else(|| b.get("name")?.as_str())?.to_owned())))
        .collect();
    let wanted: Vec<String> = if picked.is_empty() {
        let doc = host.run("document.inspect", json!({"measure": false, "timeline": false, "bodies": true}))?;
        let hidden: Vec<&str> = doc.get("bodies").and_then(Value::as_array).into_iter().flatten().filter(|b| b.get("visible") == Some(&json!(false))).filter_map(|b| b.get("name").and_then(Value::as_str)).collect();
        world_names.iter().filter(|(w, d)| !hidden.contains(&d.as_str()) && !d.starts_with(MARKS) && !w.starts_with("Print check mark")).map(|(w, _)| w.clone()).collect()
    } else {
        let mut seen = Vec::new();
        for b in picked {
            if !world_names.iter().any(|(w, _)| *w == b) {
                return Err(Failure::Input("bodies", format!("there is no body called `{b}`")));
            }
            if !seen.contains(&b) {
                seen.push(b);
            }
        }
        seen
    };
    if wanted.is_empty() {
        return Err(Failure::Input("bodies", "there is no visible body to check".into()));
    }
    if wanted.len() > MOST_BODIES as usize {
        return Err(Failure::Input("bodies", format!("the design shows {} bodies; a run checks at most {MOST_BODIES}: pick the ones to check", wanted.len())));
    }
    let comps = host.run("component.list", json!({"compact": true, "bodies": true}))?;
    let bodies: Vec<Body> = wanted.iter().map(|w| resolve(w, &names, &comps)).collect::<Result<_, _>>()?;
    let measured = host.run("inspect.measure", json!({"bodies": wanted}))?;
    let marked = if way == "marked" { Some(host.run("body.print_faces", json!({"bodies": wanted}))?) } else { None };
    let passes = Passes { walls: p.flag("walls"), slices: p.flag("slices") };
    let mut checked: Vec<Checked> = Vec::new();
    let mut meshes: Vec<Mesh> = Vec::new();
    for (k, body) in bodies.into_iter().enumerate() {
        host.progress(k as f32 / wanted.len() as f32, &body.world);
        let m = measured.get("bodies").and_then(Value::as_array).into_iter().flatten().find(|b| b.get("name").and_then(Value::as_str) == Some(body.world.as_str()));
        let bbox = m.and_then(|b| b.get("bbox"));
        let diag = match (bbox.and_then(|b| b.get("min")).and_then(as_v3), bbox.and_then(|b| b.get("max")).and_then(as_v3)) {
            (Some(lo), Some(hi)) => norm(sub(hi, lo)),
            _ => return Err(Failure::Input("bodies", format!("`{}` can't be measured: is it a solid?", body.world))),
        };
        let mesh = read_mesh(host, &body, diag)?;
        let faces = faces_of(&host.run("model.faces", json!({"body": body.world}))?);
        let lowest = |up: V3| mesh.range(up).0;
        let z = [0.0, 0.0, 1.0];
        let stand = match way.as_str() {
            "best" => {
                let ranked = analysis::orientations(&mesh, &lim, p.flag("lying"));
                let up = ranked[0].up;
                Stand { up, bed: lowest(up), from: format!("the best way found: {}", analysis::turn(z, up)) }
            }
            "marked" => {
                let entry = marked
                    .as_ref()
                    .and_then(|r| r.get("bodies"))
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .find(|b| b.get("body").and_then(Value::as_str) == Some(body.world.as_str()));
                let status = entry.and_then(|b| b.get("status")).and_then(Value::as_str);
                let set = entry.filter(|_| status == Some("set")).and_then(|b| b.get("face").and_then(Value::as_str)).map(str::to_owned);
                match set.as_ref().map(|name| print_face_flat(host, &body, name, &faces)) {
                    Some(Some(f)) => {
                        let up = scale(f.normal, -1.0);
                        Stand { up, bed: dot(f.point, up), from: format!("its print face {}", f.name) }
                    }
                    Some(None) => Stand { up: z, bed: lowest(z), from: "+Z: its print face is none of its flat faces".into() },
                    // Marked once, but the face is gone or no longer flat: an export lays it as it lies.
                    None if status == Some("lost") => {
                        let why = entry.and_then(|b| b.get("problem")).and_then(Value::as_str).unwrap_or("the face is gone");
                        Stand { up: z, bed: lowest(z), from: format!("+Z: its print face is lost ({why})") }
                    }
                    None => Stand { up: z, bed: lowest(z), from: "+Z: it has no print face".into() },
                }
            }
            _ => Stand { up: z, bed: lowest(z), from: "+Z, as it lies".into() },
        };
        let hints = Hints { cylinders: cylinders(host, &body.world, &faces, stand.up, &mesh), probe: probe_of(&body.world).or_else(|| probe_of(&body.def)) };
        let world = body.world.clone();
        let report = analysis::check(&mesh, stand.up, stand.bed, &lim, &hints, passes, &mut |pts: &[V3]| faces_at(host, &world, pts));
        // The ways it could stand, when it was asked or when it needs support as it stands.
        let ranked = if way == "best" || report.errors() > 0 { analysis::orientations(&mesh, &lim, p.flag("lying")) } else { Vec::new() };
        checked.push(Checked { body, stand, report, ranked, flats: faces.flats });
        meshes.push(mesh);
    }
    // Gaps between bodies printed together.
    if p.flag("between") && meshes.len() > 1 {
        let refs: Vec<&Mesh> = meshes.iter().collect();
        let up = checked[0].stand.up;
        for (a, b, mut problem) in analysis::gaps_between(&refs, up, &lim) {
            let other = checked[b].body.world.clone();
            problem.what = format!("{} (to `{other}`)", problem.what);
            if probe_of(&checked[a].body.world).or_else(|| probe_of(&other)) == Some(Probe::Gaps) || other.to_lowercase().contains(" coin ") && checked[a].body.world.to_lowercase().contains("gap card") {
                problem.kind = "probe";
                problem.severity = Severity::Info;
                problem.what = format!("{}: what this test piece measures", problem.what);
            }
            checked[a].report.problems.push(problem);
        }
        for c in checked.iter_mut() {
            c.report.problems.sort_by(|x, y| x.severity.cmp(&y.severity).then(y.area.total_cmp(&x.area)));
        }
    }
    // The print face of the best way up, when asked.
    let mut faces_set = Vec::new();
    let mut face_warnings = Vec::new();
    if way == "best" && p.flag("set_face") {
        for c in &checked {
            let up = c.stand.up;
            let on = c.flats.iter().filter(|f| dot(f.normal, up) < -0.999 && (dot(f.point, up) - c.stand.bed).abs() < 0.05).max_by(|a, b| a.area.total_cmp(&b.area));
            let Some(f) = on else {
                face_warnings.push(format!("{} stands on no flat face its best way up: mark its print face yourself", c.body.world));
                continue;
            };
            match host.run("body.print_face", json!({"body": c.body.world, "point": v3(f.point)})) {
                Ok(_) => faces_set.push((c.body.world.clone(), f.name.clone())),
                Err(Failure::Command(_, why)) => face_warnings.push(format!("{} has no print face: {why}", c.body.world)),
                Err(e) => return Err(e),
            }
        }
    }
    // The reply, and a line for each body in the Messages panel.
    let mut out = json!({
        "convention": "angles are from vertical: a wall is 0°, a ceiling 90°",
        "limits": {
            "overhang_deg": (lim.overhang * 10.0).round() / 10.0,
            "bridge_mm": round(lim.bridge),
            "wall_mm": round(lim.wall),
            "line_mm": round(lim.line),
            "layer_mm": round(lim.layer),
            "gap_mm": round(lim.gap),
            "gap_z_mm": round(lim.gap_z),
        },
        "slicers": {
            "cura_support_overhang_angle_deg": (lim.overhang * 10.0).round() / 10.0,
            "prusa_orca_bambu_support_threshold_deg": ((90.0 - lim.overhang) * 10.0).round() / 10.0,
        },
    });
    let mut bodies_out = Vec::new();
    let mut all_pass = true;
    for c in &checked {
        let r = &c.report;
        all_pass &= r.errors() == 0;
        let current = analysis::cost(&meshes[bodies_out.len()], c.stand.up, &lim, p.flag("lying"));
        let mut problems: Vec<Value> = Vec::new();
        for pr in r.problems.iter().take(50) {
            let mut v = problem_json(pr);
            // A better way up goes first among the fixes of what needs support.
            if pr.severity == Severity::Error {
                if let Some(b) = c.ranked.first().filter(|b| b.cost < 0.7 * current.cost && dot(b.up, c.stand.up) < 0.999) {
                    let fix = format!("{} (cost {:.2} → {:.2})", analysis::turn(c.stand.up, b.up), current.cost, b.cost);
                    if let Some(f) = v["fixes"].as_array_mut() {
                        f.insert(0, json!(fix));
                    }
                }
            }
            problems.push(v);
        }
        let mut b = json!({
            "body": c.body.world,
            "up": c.stand.up.map(|x| (x * 1e4).round() / 1e4 + 0.0),
            "standing": c.stand.from,
            "status": r.status(),
            "errors": r.errors(),
            "warnings": r.warnings(),
            "height_mm": (r.height * 100.0).round() / 100.0,
            "footprint_mm": r.footprint.map(|x| (x * 100.0).round() / 100.0),
            "problems": problems,
        });
        if r.problems.len() > 50 {
            b["more_problems"] = json!(r.problems.len() - 50);
        }
        if !c.ranked.is_empty() {
            b["ways_up"] = json!(c.ranked.iter().take(3).map(|o| orientation_json(o, c.stand.up)).collect::<Vec<_>>());
        }
        if let Some((_, face)) = faces_set.iter().find(|(w, _)| *w == c.body.world) {
            b["print_face_set"] = json!(face);
        }
        // The Messages panel: one line for the body, one for each thing that needs support.
        let errors: Vec<&Problem> = r.problems.iter().filter(|q| q.severity == Severity::Error).collect();
        let warnings: Vec<&Problem> = r.problems.iter().filter(|q| q.severity == Severity::Warning).collect();
        match (errors.len(), warnings.len()) {
            (0, 0) => host.log(Level::Info, &format!("{}: prints without support, standing on {}", c.body.world, c.stand.from)),
            (0, w) => host.log(Level::Warn, &format!("{}: prints without support, with {w} warning{}: {} at {}", c.body.world, if w == 1 { "" } else { "s" }, warnings[0].what, short(warnings[0].at))),
            (e, _) => {
                host.log(Level::Error, &format!("{}: needs support: {e} problem{}, standing on {}", c.body.world, if e == 1 { "" } else { "s" }, c.stand.from));
                for q in errors.iter().take(8) {
                    host.log(Level::Error, &format!("{}: {} at {}; fix: {}", c.body.world, q.what, short(q.at), q.fixes.first().cloned().unwrap_or_default()));
                }
            }
        }
        bodies_out.push(b);
    }
    out["bodies"] = json!(bodies_out);
    out["passed"] = json!(all_pass);
    out["checked"] = json!(checked.len());
    // The bodies laid on a print face, as every Omi command that marks one lists them.
    if !faces_set.is_empty() {
        out["print_faces"] = json!(faces_set.iter().map(|(body, _)| body).collect::<Vec<_>>());
    }
    note(&mut out, "warnings", face_warnings);
    // Marks: a sphere on each error and warning, in a component of their own.
    if marks {
        let mut to_mark: Vec<(&Problem, &str)> = Vec::new();
        for c in &checked {
            for pr in c.report.problems.iter().filter(|q| q.severity != Severity::Info) {
                to_mark.push((pr, c.body.world.as_str()));
            }
        }
        to_mark.sort_by(|a, b| a.0.severity.cmp(&b.0.severity).then(b.0.area.total_cmp(&a.0.area)));
        to_mark.truncate(MOST_MARKS);
        if !to_mark.is_empty() {
            let stems = vec![MARKS.to_string()];
            let (suffix, active) = model::free_suffix(host, &stems)?;
            let comp = format!("{MARKS}{suffix}");
            host.run("component.create", json!({"name": comp, "parent": 0, "grounded": false}))?;
            let (mut red, mut yellow) = (Vec::new(), Vec::new());
            for (k, (pr, _)) in to_mark.iter().enumerate() {
                let size = norm(sub(pr.hi, pr.lo));
                let name = format!("Print check mark {}{suffix}", k + 1);
                let made = host.run("solid.sphere", json!({"center": v3(pr.at), "radius": round((0.12 * size).clamp(0.8, 4.0)), "operation": "new", "name": name, "body_name": name}))?;
                let body = made.get("created_bodies").and_then(|b| b.get(0)).and_then(Value::as_str).map_or(name, str::to_owned);
                if pr.severity == Severity::Error {
                    red.push(body);
                } else {
                    yellow.push(body);
                }
            }
            for (list, colour) in [(red, "#d1495b"), (yellow, "#f2c14e")] {
                if !list.is_empty() {
                    host.run("appearance.assign", json!({"bodies": list, "color": colour}))?;
                }
            }
            host.run("component.activate", json!({"component": if active == 0 { json!("root") } else { json!(active) }}))?;
            out["marks"] = json!({"component": comp, "count": to_mark.len()});
        }
    }
    if !all_pass {
        note(&mut out, "notes", ["a fix is advice: for an Omi part, change its input and run its command again; for any other body, change its features".to_string()]);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_piece_of_a_face_is_known_by_the_face_it_is_a_piece_of() {
        assert_eq!(piece_stem("F4:side:l4#[F10:top,F4:top,F8:side:l9]"), "F4:side:l4");
        assert_eq!(piece_stem("F2:top#[F4:side:l1]#2"), "F2:top");
        assert_eq!(piece_stem("F2:top#[F4:side:l1]#[F5:+x]"), "F2:top");
        assert_eq!(piece_stem("F2:top#3"), "F2:top");
        assert_eq!(piece_stem("F2:side:a1#[F2:start,F6:side:l11]"), "F2:side:a1");
        for whole in ["F2:top", "F12:top@F13.1", "F4:cap:low:7413f5", "#[F1:top]", "F2:top#", "F2:top#x"] {
            assert_eq!(piece_stem(whole), whole);
        }
    }

    #[test]
    fn test_pieces_are_known_by_their_names() {
        assert_eq!(probe_of("Overhang fan 35-75 deg"), Some(Probe::Overhangs));
        assert_eq!(probe_of("Bridge ladder 5-20 mm (2)"), Some(Probe::Bridges));
        assert_eq!(probe_of("Gap card 0.15-0.5 mm card"), Some(Probe::Gaps));
        assert_eq!(probe_of("Bracket"), None);
    }

    /// A host that answers only `inspect.classify_points`, each point by `class`.
    struct Classify<F: FnMut(V3) -> Value>(F);

    impl<F: FnMut(V3) -> Value> Host for Classify<F> {
        fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
            assert_eq!(command, "inspect.classify_points");
            let results: Vec<Value> = args["points"].as_array().unwrap().iter().map(|p| (self.0)([0, 1, 2].map(|i| p[i].as_f64().unwrap()))).collect();
            Ok(json!({"results": results}))
        }
        fn progress(&mut self, _: f32, _: &str) {}
        fn cancelled(&mut self) -> bool {
            false
        }
        fn open_form(&mut self, _: &str, _: &Value) -> Result<(), Failure> {
            Ok(())
        }
    }

    #[test]
    fn a_hole_lying_down_is_round_where_its_top_shows_anywhere_along_it() {
        // A 40 x 20 x 20 block with a Ø6 hole along Y at x = 20, z = 10, 24-sided, cross-drilled
        // from above at its middle (y 6 to 14): the top of its circle is air there.
        let ring: Vec<[f64; 2]> = (0..24).map(|k| {
            let a = std::f64::consts::TAU * k as f64 / 24.0;
            [20.0 + 3.0 * a.cos(), 10.0 + 3.0 * a.sin()]
        }).collect();
        let block = crate::mesh::with_hole([0.0; 3], [40.0, 20.0, 20.0], &ring);
        let mesh = Mesh { p: block.p.iter().map(|q| [q[0], q[2], q[1]]).collect(), t: block.t.iter().map(|t| [t[0], t[2], t[1]]).collect() };
        let faces = faces_of(&json!({"faces": [{"name": "F2:side", "cylinder": {"origin": [20.0, 0.0, 10.0], "axis": [0.0, 1.0, 0.0], "radius": 3.0}, "point": [23.0, 10.0, 10.0], "centroid": [20.0, 10.0, 10.0]}]}));
        let mut host = Classify(|q: V3| {
            let on_top = (q[0] - 20.0).abs() < 1e-9 && (q[2] - 13.0).abs() < 1e-9 && !(6.0..=14.0).contains(&q[1]);
            if on_top {
                json!({"class": "on", "face": "F2:side", "normal": [0.0, 0.0, -1.0]})
            } else {
                json!({"class": "outside"})
            }
        });
        let found = cylinders(&mut host, "Block", &faces, [0.0, 0.0, 1.0], &mesh);
        assert_eq!(found.len(), 1);
        assert!(found[0].hole);
        assert_eq!(found[0].round_top, Some(true), "its top shows either side of the cross hole");
        // A teardrop's wall reaches its top nowhere along it.
        let mut teardrop = Classify(|_: V3| json!({"class": "outside"}));
        assert_eq!(cylinders(&mut teardrop, "Block", &faces, [0.0, 0.0, 1.0], &mesh)[0].round_top, Some(false));
    }

    /// A host whose `model.mesh` knows the body `Bracket`, a tetrahedron in its component's frame,
    /// by its own name only, as SolidCraft's does.
    struct Meshes;

    impl Host for Meshes {
        fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
            assert_eq!(command, "model.mesh");
            match args["body"].as_str() {
                Some("Bracket") => Ok(json!({"positions": [[0, 0, 0], [1, 0, 0], [0, 1, 0], [0, 0, 1]], "triangles": [[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]], "frame": "component-local-mm"})),
                _ => Err(Failure::Command("model.mesh".into(), "invalid parameters for `model.mesh`: unknown body".into())),
            }
        }
        fn progress(&mut self, _: f32, _: &str) {}
        fn cancelled(&mut self) -> bool {
            false
        }
        fn open_form(&mut self, _: &str, _: &Value) -> Result<(), Failure> {
            Ok(())
        }
    }

    #[test]
    fn a_later_placements_body_is_meshed_by_its_own_name_and_placed_in_the_world() {
        // The bracket's second placement, turned a quarter about Z and moved (160, 50, 0).
        let place = model::Place { x: [0.0, 1.0, 0.0], y: [-1.0, 0.0, 0.0], z: [0.0, 0.0, 1.0], at: [160.0, 50.0, 0.0] };
        let body = Body { world: "Bracket (Bracket:2)".into(), def: "Bracket".into(), component: 1, occurrence: Some(4), place, path: vec![4] };
        let mesh = read_mesh(&mut Meshes, &body, 50.0).unwrap();
        // Its own X goes along the world's +Y.
        assert_eq!(mesh.p[1], [160.0, 51.0, 0.0]);
        assert_eq!(mesh.p[2], [159.0, 50.0, 0.0]);
    }

    #[test]
    fn faces_read_into_cylinders_and_flats() {
        let reply = json!({"faces": [
            {"name": "F2:side", "cylinder": {"origin": [0, 15, 10], "axis": [1, 0, 0], "radius": 3.0}, "plane_normal": null, "point": [0.17, 17.9, 9.2], "centroid": [30, 15, 9.7]},
            {"name": "F1:-z", "plane_normal": [0, 0, -1], "point": [31, 18, 0], "area": 1620.0},
            {"name": "F9:odd", "plane_normal": null, "point": null},
        ]});
        let f = faces_of(&reply);
        assert_eq!((f.cylinders.len(), f.flats.len()), (1, 1));
        assert_eq!(f.flats[0].normal, [0.0, 0.0, -1.0]);
    }
}
