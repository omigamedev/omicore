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
use omicore::mesh::{Detail, Fineness};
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
/// What an Omi command names a body it shows but does not print: a bought or machined part.
const REFERENCE: &str = " (reference)";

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
/// None: no flat face is it. The two commands it may send ask about a feature the face's own name
/// gives and the sketch that feature names, so neither can be refused (a refused command ends the
/// run in SolidCraft 0.51.2, whatever the plugin does after it).
pub(crate) fn print_face_flat(host: &mut dyn Host, body: &Body, name: &str, faces: &Faces) -> Result<Option<Flat>, Failure> {
    if let Some(f) = faces.flats.iter().find(|f| f.name == name) {
        return Ok(Some(f.clone()));
    }
    let stem = piece_stem(name);
    if let Some(f) = largest(&mut faces.flats.iter().filter(|f| piece_stem(&f.name) == stem)) {
        return Ok(Some(f));
    }
    let Some((producer, role)) = stem.strip_prefix('F').and_then(|s| s.split_once(':')) else { return Ok(None) };
    let Ok(feature) = producer.parse::<u64>() else { return Ok(None) };
    let roles: Vec<&str> = role.split(':').collect();
    match roles[..] {
        ["face", index, ..] => Ok(index.parse::<u64>().ok().and_then(|index| faces.flats.iter().find(|f| f.index == Some(index)).cloned())),
        ["cap", "low" | "high", ..] | ["side", _, ..] => {
            let extrude = host.run("timeline.inspect", json!({"feature": feature}))?;
            let Some(sketch) = extrude.get("definition").and_then(|d| d.get("sketch")).filter(|s| !s.is_null()).cloned() else { return Ok(None) };
            let inspected = host.run("sketch.inspect", json!({"sketch": sketch}))?;
            Ok(flat_of_extrude(body, feature, &roles, &inspected, faces))
        }
        _ => Ok(None),
    }
}

/// The largest of `faces`.
fn largest(it: &mut dyn Iterator<Item = &Flat>) -> Option<Flat> {
    it.max_by(|a, b| a.area.total_cmp(&b.area)).cloned()
}

/// The flat face an extrude's cap or side is ([`print_face_flat`]), from its sketch as
/// `sketch.inspect` gives it: `roles` are the face's name after `F<feature>:`.
fn flat_of_extrude(body: &Body, feature: u64, roles: &[&str], inspected: &Value, faces: &Faces) -> Option<Flat> {
    let made_by = format!("F{feature}:");
    let own = |f: &&Flat| f.name.starts_with(&made_by);
    let end = *roles.get(1)?;
    let plane = inspected.get("plane")?;
    let (o, x, y) = (plane.get("origin").and_then(as_v3).unwrap_or([0.0; 3]), plane.get("x_dir").and_then(as_v3)?, plane.get("y_dir").and_then(as_v3)?);
    let normal = unit(body.place.direction(cross(x, y)))?;
    if roles[0] == "cap" {
        let way = if end == "low" { scale(normal, -1.0) } else { normal };
        return largest(&mut faces.flats.iter().filter(own).filter(|f| dot(f.normal, way) > 1.0 - 1e-6));
    }
    // The line the side was swept from, its ends in the world.
    let ends = line_ends(inspected, end)?.map(|[u, v]| body.place.point(add(o, add(scale(x, u), scale(y, v)))));
    let holds = |f: &&Flat| dot(f.normal, normal).abs() < 0.99 && ends.iter().all(|q| dot(f.normal, sub(*q, f.point)).abs() < 1e-3);
    largest(&mut faces.flats.iter().filter(own).filter(holds)).or_else(|| largest(&mut faces.flats.iter().filter(holds)))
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

/// The most triangles `model.mesh` hands a plugin: SolidCraft's transfer budget, which omicore's
/// rule for how detailed a mesh comes out keeps every request within ([`omicore::mesh::Detail`]).
pub const MESH_TRIANGLES: f64 = omicore::mesh::MOST_TRIANGLES;

/// The one line a body's wall, floor and gap readings within twice the chord of their limit take,
/// however many: a wall or a gap is read between facets, each of which may stand up to the chord
/// off the curved face it stands for, so such a reading may be either side of the limit, and so
/// may one that passed by as little, which is not reported. None when there is none, or when the
/// body's mesh is exact (flat faces only, or a mesh body).
/// The line for a body checked on a mesh coarser than it is best checked at: why, and, for one
/// held to its estimate, what may be missed.
fn coarse_line(c: &Checked) -> String {
    let (body, chord, fine) = (&c.body.world, round(c.chord), round(c.fine));
    if c.held {
        format!("{body} has a free-form face (a helical sweep such as a thread or coil), so it was checked on a mesh of chord {chord} mm, coarser than the {fine} mm it is best checked at, to be sure its mesh fits what SolidCraft hands a plugin: thin walls and overhangs under about {chord} mm may be missed or misread")
    } else {
        format!("{body} was checked on a mesh of chord {chord} mm, coarser than the {fine} mm it is best checked at, so that its mesh fits the {MESH_TRIANGLES} triangles SolidCraft hands a plugin")
    }
}

fn near_limit(body: &str, problems: &[analysis::Problem], chord: f64, exact: bool) -> Option<String> {
    let near = problems.iter().filter(|p| matches!(p.kind, "wall" | "floor" | "gap") && p.limit - p.value <= 2.0 * chord + 1e-9).count();
    (!exact && near > 0).then(|| {
        format!(
            "{body}: {near} wall, floor or gap reading{} within {} mm of the limit, twice the {} mm chord its mesh was read at, by which a curved face's facets may read it thinner or thicker: it may be within the limit, and a wall or gap that passed by as little may not be; check them in the slicer",
            if near == 1 { " is" } else { "s are" },
            round(2.0 * chord),
            round(chord)
        )
    })
}

/// A body found reaching below its print face by no more than twice the chord its mesh was read
/// at, and no more than half a layer (`layer`): a warning, not an error. SolidCraft's mesh of a curved face trimmed by a flat one may put a
/// corner off the trimmed face, past the flat: OmiDrive's keyed shaft, read at 0.03 mm, has corners
/// of its end chamfer 4.6 mm from its axis, 0.053 mm under the flat it lies on, where the solid
/// has nothing; at 0.01 and 0.1 mm they are 0.015 mm under it and on it. So the reading says only
/// that the body may reach that far: the slicer's preview tells. Half a layer bounds it whatever
/// the chord: a body read at 0.3 mm could otherwise sink 0.6 mm, three layers, unreported. Deeper,
/// or on an exact mesh (flat faces only, or a mesh body), it stays an error.
fn below_bed_by_facets(problems: &mut [analysis::Problem], chord: f64, layer: f64, exact: bool) {
    let mut changed = false;
    for p in problems.iter_mut().filter(|p| p.kind == "below-bed" && p.severity == Severity::Error) {
        if !exact && p.value <= (2.0 * chord).min(layer / 2.0) + 1e-9 {
            p.severity = Severity::Warning;
            p.what = format!("{}: within twice the {:.3} mm chord its mesh was read at, by which the mesh of a curved face cut by the print face may reach past it, so it may not reach below at all; check it in the slicer", p.what, chord);
            changed = true;
        }
    }
    if changed {
        problems.sort_by(|a, b| a.severity.cmp(&b.severity).then(b.area.total_cmp(&a.area)));
    }
}

/// The most `model.mesh` requests one body's mesh takes, where the run's host calls leave them:
/// 8, as main's check took. A body that is not free-form goes as far each time as main's did; a
/// free-form one, one step of omicore's ladder at a time, from where its estimate holds it.
pub const MESH_REQUESTS: usize = 8;

/// A body's mesh in the world, and the chord it was read at (mm).
pub(crate) struct Meshed {
    pub(crate) mesh: Mesh,
    pub(crate) tolerance: f64,
}

/// The chord a body is best checked at: a two-thousandth of its size, from 0.02 to 0.5 mm.
pub(crate) fn fine_chord(diag: f64) -> f64 {
    (diag / 2000.0).clamp(0.02, 0.5)
}

/// The body's mesh in the world, as fine as fits SolidCraft's budget ([`MESH_TRIANGLES`]): at
/// [`fine_chord`], or coarser where that would be too many triangles, no coarser than a tenth of
/// its size. None when even that would be, by omicore's rule ([`Detail::fits`]: a body of more
/// than 8192 corners, a mesh body of more than 16384 triangles, or one whose estimate is past the
/// budget at a tenth of its size), and then nothing is asked.
///
/// No request may be refused: a refused one ends the run. omicore's [`Fineness`] chooses each, in
/// at most `requests`: a body whose faces are all flat, or a mesh body, meshes the same at every
/// chord, in one; any other is asked first where its estimate holds half the budget, then finer
/// by the counts it has given, as far as they say fits with room for the mesher's steps, as main's
/// check asked; a free-form body (a sweep, an imported surface: [`Detail::free`]) one step of omicore's ladder
/// at a time, and only where its estimate, its curved faces' part four times over, fits as well.
///
/// `model.mesh` reads a component's own body, in the component's frame, by the body's own name: a
/// later placement's world name, `Body (Component:2)`, it does not know. The body's placement takes
/// it into the world.
pub(crate) fn mesh_within(host: &mut dyn Host, body: &Body, diag: f64, detail: &Detail, requests: usize) -> Result<Option<Meshed>, Failure> {
    let fine = fine_chord(diag);
    mesh_at(host, body, fine, (diag / 10.0).max(fine), detail, requests)
}

/// [`mesh_within`], wanted at the chord `fine` and read no coarser than `coarsest` (mm).
pub(crate) fn mesh_at(host: &mut dyn Host, body: &Body, fine: f64, coarsest: f64, detail: &Detail, requests: usize) -> Result<Option<Meshed>, Failure> {
    let Some((reply, tolerance)) = omicore::mesh::ask(host, &body.def, Fineness::new(detail, fine, coarsest), requests)? else {
        return Ok(None);
    };
    let mesh = Mesh::from_reply(&reply, &body.place).ok_or_else(|| Failure::Command("model.mesh".into(), format!("`{}` gave no mesh", body.world)))?;
    Ok(Some(Meshed { mesh, tolerance }))
}

/// The body's mesh in the world, as [`mesh_within`] reads it, how detailed it is asked of
/// `inspect.measure` first. Refused when the body is too detailed to read.
#[cfg(test)]
pub(crate) fn read_mesh(host: &mut dyn Host, body: &Body, diag: f64) -> Result<Mesh, Failure> {
    read_mesh_in(host, body, diag, MESH_REQUESTS, None)
}

/// [`read_mesh`] in `requests` + 1 calls at most. `faces`, `model.faces`' reply on the body when
/// the caller has it, tells a free-form body from one `inspect.measure` can't ([`Detail::listed`]);
/// without it, it is asked when it would tell, in place of a request for the mesh.
pub(crate) fn read_mesh_in(host: &mut dyn Host, body: &Body, diag: f64, requests: usize, faces: Option<&Value>) -> Result<Mesh, Failure> {
    let measured = host.run("inspect.measure", json!({"bodies": [body.world]}))?;
    let mut detail = Detail::of(measured.pointer("/bodies/0").unwrap_or(&Value::Null));
    let mut requests = requests;
    match faces {
        Some(faces) => detail.listed(faces),
        None if detail.unlisted() => {
            detail.listed(&host.run("model.faces", json!({"body": body.world}))?);
            requests = requests.saturating_sub(1).max(1);
        }
        None => {}
    }
    match mesh_within(host, body, diag, &detail, requests)? {
        Some(m) => Ok(m.mesh),
        None => Err(Failure::Input("bodies", format!("`{}` is too detailed to check: its mesh would be more than the {MESH_TRIANGLES} triangles SolidCraft hands a plugin", body.world))),
    }
}

/// The points `inspect.classify_points` is asked about at once.
const CLASSIFIED: usize = 256;

/// Which of the body's faces each point lies on, by name, as SolidCraft classifies them: one call
/// for each 256 points. A refused call ends the run in SolidCraft 0.51.2, so its failure is the
/// run's.
pub(crate) fn faces_at(host: &mut dyn Host, body: &str, points: &[V3]) -> Result<Vec<Option<String>>, Failure> {
    let mut out = Vec::with_capacity(points.len());
    for chunk in points.chunks(CLASSIFIED) {
        let pts: Vec<Value> = chunk.iter().map(|p| v3(*p)).collect();
        let reply = host.run("inspect.classify_points", json!({"body": body, "points": pts}))?;
        let results: Vec<Value> = reply.get("results").and_then(Value::as_array).cloned().unwrap_or_default();
        for k in 0..chunk.len() {
            out.push(results.get(k).filter(|r| r.get("class").and_then(Value::as_str) == Some("on")).and_then(|r| r.get("face")).and_then(Value::as_str).map(str::to_owned));
        }
    }
    Ok(out)
}

/// The calls [`faces_at`] takes for `points` points.
pub(crate) fn faces_at_calls(points: usize) -> usize {
    points.div_ceil(CLASSIFIED)
}

/// A classifier for `analysis::check` that asks SolidCraft ([`faces_at`]) in at most `calls` host
/// calls, counting them in `sent`, then answers that it doesn't know (as for a mesh body): a run
/// that plans its calls ahead gives each body its share. The first failure it meets is kept in
/// `failed`, for the run to end with once the check is done.
pub(crate) fn classifier<'a>(host: &'a mut dyn Host, body: &'a str, calls: usize, failed: &'a mut Option<Failure>, sent: &'a mut usize) -> impl FnMut(&[V3]) -> Vec<Option<String>> + 'a {
    move |pts: &[V3]| {
        let need = faces_at_calls(pts.len());
        if failed.is_some() || *sent + need > calls {
            return vec![None; pts.len()];
        }
        *sent += need;
        faces_at(host, body, pts).unwrap_or_else(|e| {
            *failed = Some(e);
            vec![None; pts.len()]
        })
    }
}

/// How many points along a hole lying down are asked whether its wall runs over its top.
const TOPS: usize = 5;

/// The most calls [`cylinders`] takes for a body of `faces`: a point inside each cylinder and
/// [`TOPS`] along the top of each, 256 a call.
pub(crate) fn cylinder_calls(faces: &Faces) -> usize {
    faces_at_calls(faces.cylinders.len() * (1 + TOPS))
}

/// Which of the body's cylinders are holes, and which holes run round over their top, as
/// SolidCraft classifies a point just inside each and the top of each circle at points along it,
/// as far as its triangles in `mesh` (the body's, in the world) reach along its axis: a hole
/// cross-drilled at one of them still shows its top at the others. At most [`cylinder_calls`]
/// calls; a refused one ends the run in SolidCraft 0.51.2, so its failure is the run's.
pub(crate) fn cylinders(host: &mut dyn Host, body: &str, faces: &Faces, up: V3, mesh: &Mesh) -> Result<Vec<Cylinder>, Failure> {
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
    for chunk in asked.chunks(CLASSIFIED) {
        let pts: Vec<Value> = chunk.iter().map(|q| v3(*q)).collect();
        let reply = host.run("inspect.classify_points", json!({"body": body, "points": pts}))?;
        let results: Vec<Value> = reply.get("results").and_then(Value::as_array).cloned().unwrap_or_default();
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
    Ok(out)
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

/// A body's weakest neck across its layers, for its line in the reply: where, its section, what
/// stands over it, and roughly what breaks it in the profile's `material` (none for TPU).
fn neck_json(n: &crate::neck::Neck, material: &str) -> Value {
    let r1 = |x: f64| (x * 10.0).round() / 10.0 + 0.0;
    let mut v = json!({
        "height_mm": r1(n.height),
        "area_mm2": r1(n.area),
        "thickness_mm": round(n.thickness),
        "carries_mm": r1(n.carries),
        "slender": r1(n.slender()),
        "warns": n.warns(),
    });
    if let Some(m) = analysis::Material::of(material) {
        v["material"] = json!(m.name);
        v["push_n"] = json!(r1(n.push(m.along, m.across)));
        v["pull_n"] = json!(r1(n.pull(m.along, m.across)));
        v["rough"] = json!(format!("{} MPa along the layers, {} of it across them ({}), on the section alone: walls, infill and notches change it a good deal", m.along, m.across, m.source));
    }
    v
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
    /// The chord its mesh was read at, and the one it is best checked at (mm).
    chord: f64,
    fine: f64,
    /// Its mesh is its faces as they are: flat faces only, or a mesh body.
    exact: bool,
    /// It has a free-form face ([`Detail::free`]), so its mesh was read no finer than its estimate
    /// holds.
    held: bool,
}

/// The host calls an ordinary entry has. SolidCraft 0.51.2 counts each command, each line for the
/// Messages panel and each progress report against them; running out ends the run.
const HOST_CALLS: usize = 256;
/// The calls a body takes besides its meshes, at most as a run plans them: its progress report,
/// its faces, the points asked about its holes and its rounded regions, and the feature and the
/// sketch its print face is found by.
const PER_BODY: usize = 6;
/// The most lines a run writes to the Messages panel: one for each body, then the errors, worst
/// bodies first, eight a body at most.
const MOST_LOG_LINES: usize = 48;
/// The most faces a run lists for a body: `model.faces`' reply on more would be over the 1 MiB a
/// command's reply to a plugin may be, which ends the run.
const MOST_FACES: f64 = 2400.0;
/// The points of the bodies' surfaces the walls-and-gaps pass casts from in one run, shared among
/// its bodies, each at most `analysis::SAMPLES`. A run has 10 billion fuel; checking a 64P spur of
/// 5000 triangles from 12000 points takes about 0.7 billion of it, its walls and gaps about half.
const RUN_SAMPLES: usize = 48_000;

/// A host that counts the calls a run makes, as SolidCraft 0.51.2 does: commands, lines for the
/// Messages panel and progress reports. Asking whether the run was cancelled is free.
pub(crate) struct Counted<'a> {
    host: &'a mut dyn Host,
    pub(crate) calls: usize,
}

impl<'a> Counted<'a> {
    pub(crate) fn new(host: &'a mut dyn Host) -> Counted<'a> {
        Counted { host, calls: 0 }
    }
}

impl Host for Counted<'_> {
    fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
        self.calls += 1;
        self.host.run(command, args)
    }
    fn progress(&mut self, fraction: f32, message: &str) {
        self.calls += 1;
        self.host.progress(fraction, message);
    }
    fn cancelled(&mut self) -> bool {
        self.host.cancelled()
    }
    fn open_form(&mut self, entry: &str, params: &Value) -> Result<(), Failure> {
        self.calls += 1;
        self.host.open_form(entry, params)
    }
    fn log(&mut self, level: Level, message: &str) {
        self.calls += 1;
        self.host.log(level, message);
    }
}

pub fn build(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let mut counted = Counted::new(host);
    let host = &mut counted;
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
    // Reference bodies (a bought or machined part an Omi command shows beside the printed ones,
    // named "… (reference)") are not printed: left out unless picked, and listed as skipped.
    let mut references: Vec<String> = Vec::new();
    let wanted: Vec<String> = if picked.is_empty() {
        let doc = host.run("document.inspect", json!({"measure": false, "timeline": false, "bodies": true}))?;
        let hidden: Vec<&str> = doc.get("bodies").and_then(Value::as_array).into_iter().flatten().filter(|b| b.get("visible") == Some(&json!(false))).filter_map(|b| b.get("name").and_then(Value::as_str)).collect();
        let shown: Vec<&(String, String)> = world_names.iter().filter(|(w, d)| !hidden.contains(&d.as_str()) && !d.starts_with(MARKS) && !w.starts_with("Print check mark")).collect();
        references = shown.iter().filter(|(w, d)| d.ends_with(REFERENCE) || w.ends_with(REFERENCE)).map(|(w, _)| w.clone()).collect();
        shown.into_iter().filter(|(w, _)| !references.contains(w)).map(|(w, _)| w.clone()).collect()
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
        let only = if references.is_empty() { String::new() } else { format!(" but reference bodies, which are not printed ({}): pick one to check it", references.join(", ")) };
        return Err(Failure::Input("bodies", format!("there is no visible body to check{only}")));
    }
    if wanted.len() > MOST_BODIES as usize {
        return Err(Failure::Input("bodies", format!("the design shows {} bodies; a run checks at most {MOST_BODIES}: pick the ones to check", wanted.len())));
    }
    let comps = host.run("component.list", json!({"compact": true, "bodies": true}))?;
    let bodies: Vec<Body> = wanted.iter().map(|w| resolve(w, &names, &comps)).collect::<Result<_, _>>()?;
    let measured = host.run("inspect.measure", json!({"bodies": wanted}))?;
    let marked = if way == "marked" { Some(host.run("body.print_faces", json!({"bodies": wanted}))?) } else { None };
    let passes = Passes { walls: p.flag("walls"), slices: p.flag("slices"), necks: true };
    let mut checked: Vec<Checked> = Vec::new();
    let mut unchecked: Vec<(String, String)> = Vec::new();
    let mut meshes: Vec<Mesh> = Vec::new();
    // The calls kept for after the bodies: the Messages lines, the marks, the print faces marked.
    let n = wanted.len();
    let after = MOST_LOG_LINES.min(9 * n) + usize::from(!references.is_empty()) + if marks { MOST_MARKS + 6 } else { 0 } + if way == "best" && p.flag("set_face") { n } else { 0 };
    for (k, body) in bodies.into_iter().enumerate() {
        host.progress(k as f32 / n as f32, &body.world);
        let m = measured.get("bodies").and_then(Value::as_array).into_iter().flatten().find(|b| b.get("name").and_then(Value::as_str) == Some(body.world.as_str()));
        let bbox = m.and_then(|b| b.get("bbox"));
        let diag = match (bbox.and_then(|b| b.get("min")).and_then(as_v3), bbox.and_then(|b| b.get("max")).and_then(as_v3)) {
            (Some(lo), Some(hi)) => norm(sub(hi, lo)),
            _ => return Err(Failure::Input("bodies", format!("`{}` can't be measured: is it a solid?", body.world))),
        };
        // Its faces, unless it is a mesh body (which has no print face, and no point on which
        // SolidCraft classifies), or one with too many to list: they tell a free-form body, whose
        // mesh is read more warily, from a gear's flanks.
        let mut detail = Detail::of(m.unwrap_or(&Value::Null));
        let listed = !detail.mesh_body && detail.faces.is_none_or(|f| f <= MOST_FACES);
        let faces = if listed {
            let reply = host.run("model.faces", json!({"body": body.world}))?;
            detail.listed(&reply);
            faces_of(&reply)
        } else {
            Faces::default()
        };
        // Its mesh, in as many requests as the run's host calls leave each body still to check.
        let left = n - k;
        let spare = HOST_CALLS.saturating_sub(host.calls + after + PER_BODY * left);
        let Some(Meshed { mesh, tolerance }) = mesh_within(host, &body, diag, &detail, (spare / left).clamp(1, MESH_REQUESTS))? else {
            unchecked.push((body.world.clone(), format!("too detailed to check: its mesh would hold more than the {MESH_TRIANGLES} triangles SolidCraft hands a plugin")));
            continue;
        };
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
                let flat = match set.as_ref() {
                    Some(name) => Some(print_face_flat(host, &body, name, &faces)?),
                    None => None,
                };
                match flat {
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
        let hints = Hints { cylinders: cylinders(host, &body.world, &faces, stand.up, &mesh)?, probe: probe_of(&body.world).or_else(|| probe_of(&body.def)), material: analysis::Material::of(&printer.material) };
        let world = body.world.clone();
        // A mesh body has no point on which SolidCraft classifies.
        let classified = if detail.mesh_body { 0 } else { usize::MAX };
        // Its walls and gaps from its share of the points the run's fuel allows.
        let samples = (RUN_SAMPLES / n).min(analysis::SAMPLES);
        let mut failed = None;
        let mut report = analysis::check_sampled(&mesh, stand.up, stand.bed, &lim, &hints, passes, samples, &mut classifier(host, &world, classified, &mut failed, &mut 0));
        if let Some(e) = failed {
            return Err(e);
        }
        let exact = detail.mesh_body || detail.curved == Some(0.0);
        below_bed_by_facets(&mut report.problems, tolerance, lim.layer, exact);
        // The ways it could stand, when it was asked or when it needs support as it stands.
        let ranked = if way == "best" || report.errors() > 0 { analysis::orientations(&mesh, &lim, p.flag("lying")) } else { Vec::new() };
        checked.push(Checked { body, stand, report, ranked, flats: faces.flats, chord: tolerance, fine: fine_chord(diag), exact, held: detail.free });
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
            // A point `model.faces` gives on a flat face: SolidCraft marks the face it is on.
            host.run("body.print_face", json!({"body": c.body.world, "point": v3(f.point)}))?;
            faces_set.push((c.body.world.clone(), f.name.clone()));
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
    let mut all_pass = unchecked.is_empty();
    // The Messages lines: one for each body, and the errors in what is left of MOST_LOG_LINES.
    let mut error_lines = MOST_LOG_LINES.saturating_sub(checked.len() + unchecked.len());
    for c in &checked {
        if c.chord > c.fine * 1.01 {
            face_warnings.push(coarse_line(c));
        }
        if let Some(line) = near_limit(&c.body.world, &c.report.problems, c.chord, c.exact) {
            face_warnings.push(line);
        }
    }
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
            "chord_mm": round(c.chord),
            "problems": problems,
        });
        if r.problems.len() > 50 {
            b["more_problems"] = json!(r.problems.len() - 50);
        }
        if let Some(n) = &r.neck {
            b["neck"] = neck_json(n, &printer.material);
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
                let shown = error_lines.min(8);
                error_lines -= shown;
                for q in errors.iter().take(shown) {
                    host.log(Level::Error, &format!("{}: {} at {}; fix: {}", c.body.world, q.what, short(q.at), q.fixes.first().cloned().unwrap_or_default()));
                }
            }
        }
        bodies_out.push(b);
    }
    // The bodies not checked, and why.
    for (body, why) in &unchecked {
        bodies_out.push(json!({"body": body, "up": null, "standing": "not checked", "status": "not checked", "why": why, "errors": 0, "warnings": 0, "problems": []}));
        host.log(Level::Warn, &format!("{body}: not checked: {why}"));
    }
    out["bodies"] = json!(bodies_out);
    if !references.is_empty() {
        out["skipped"] = json!(references.iter().map(|b| json!({"body": b, "why": "a reference body: a bought or machined part, not printed (pick it to check it anyway)"})).collect::<Vec<_>>());
        host.log(Level::Info, &format!("not checked, reference bodies (not printed): {}", references.join(", ")));
    }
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
    fn a_classifier_sends_no_more_calls_than_it_is_given_and_passes_a_failure_on() {
        let on = |_: V3| json!({"class": "on", "face": "F1:top"});
        let points = vec![[0.0; 3]; 300];
        // 300 points take two calls: with one left it asks nothing, and doesn't know.
        let mut asked = 0;
        let mut host = Classify(|q: V3| {
            asked += 1;
            on(q)
        });
        let (mut failed, mut sent) = (None, 0);
        let names = classifier(&mut host, "Block", 1, &mut failed, &mut sent)(&points);
        assert!(names.iter().all(Option::is_none));
        assert_eq!((sent, asked), (0, 0));
        // With two it asks in two, and a later question past them is not sent.
        let mut host = Classify(on);
        let mut classify = classifier(&mut host, "Block", 2, &mut failed, &mut sent);
        assert!(classify(&points).iter().all(|n| n.as_deref() == Some("F1:top")));
        assert!(classify(&points[..1]).iter().all(Option::is_none));
        drop(classify);
        assert_eq!(sent, 2);
        // A refused call is the run's failure, kept for it to end with.
        struct Refuses;
        impl Host for Refuses {
            fn run(&mut self, command: &str, _: Value) -> Result<Value, Failure> {
                Err(Failure::Command(command.into(), "unknown body".into()))
            }
            fn progress(&mut self, _: f32, _: &str) {}
            fn cancelled(&mut self) -> bool {
                false
            }
            fn open_form(&mut self, _: &str, _: &Value) -> Result<(), Failure> {
                Ok(())
            }
        }
        let (mut failed, mut sent) = (None, 0);
        classifier(&mut Refuses, "Block", usize::MAX, &mut failed, &mut sent)(&points);
        assert!(matches!(failed, Some(Failure::Command(c, _)) if c == "inspect.classify_points"));
        assert!(cylinders(&mut Refuses, "Block", &faces_of(&json!({"faces": [{"name": "F2:side", "cylinder": {"origin": [0.0, 0.0, 0.0], "axis": [0.0, 0.0, 1.0], "radius": 3.0}, "point": [3.0, 0.0, 0.0]}]})), [0.0, 0.0, 1.0], &Mesh { p: Vec::new(), t: Vec::new() }).is_err());
        // A body's holes take a call for each 256 points: one inside each and five along its top.
        let many = json!({"faces": (0..50).map(|k| json!({"name": format!("F2:side{k}"), "cylinder": {"origin": [k as f64 * 10.0, 0.0, 0.0], "axis": [0.0, 0.0, 1.0], "radius": 3.0}, "point": [k as f64 * 10.0 + 3.0, 0.0, 0.0]})).collect::<Vec<_>>()});
        assert_eq!(cylinder_calls(&faces_of(&many)), 2);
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
        let found = cylinders(&mut host, "Block", &faces, [0.0, 0.0, 1.0], &mesh).unwrap();
        assert_eq!(found.len(), 1);
        assert!(found[0].hole);
        assert_eq!(found[0].round_top, Some(true), "its top shows either side of the cross hole");
        // A teardrop's wall reaches its top nowhere along it.
        let mut teardrop = Classify(|_: V3| json!({"class": "outside"}));
        assert_eq!(cylinders(&mut teardrop, "Block", &faces, [0.0, 0.0, 1.0], &mesh).unwrap()[0].round_top, Some(false));
    }

    /// A host whose `model.mesh` knows the body `Bracket`, a tetrahedron in its component's frame,
    /// by its own name only, as SolidCraft's does.
    struct Meshes;

    impl Host for Meshes {
        fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
            if command == "inspect.measure" {
                return Ok(json!({"bodies": []}));
            }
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

    /// A host whose one body's mesh grows as its chord shrinks, `triangles(chord)`, and which
    /// refuses a mesh over SolidCraft's budget as SolidCraft 0.51.2 does: a refused request ends
    /// the run, so it is kept, for the test to fail on. `inspect.measure` counts the body as
    /// `counts` gives it.
    struct Growing<F: Fn(f64) -> usize> {
        triangles: F,
        /// `model.faces`' kind for its curved face.
        kind: Value,
        counts: Value,
        asked: Vec<(f64, usize)>,
        refused: Vec<(f64, usize)>,
    }

    impl<F: Fn(f64) -> usize> Host for Growing<F> {
        fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
            match command {
                "inspect.measure" => Ok(json!({"bodies": [self.counts]})),
                "model.faces" => Ok(json!({"faces": [self.kind]})),
                "model.mesh" => {
                    let chord = args["tolerance"].as_f64().unwrap();
                    let wanted = (self.triangles)(chord);
                    if wanted as f64 > MESH_TRIANGLES {
                        self.refused.push((chord, wanted));
                        return Err(Failure::Command("model.mesh".into(), format!("invalid parameters for `model.mesh`: mesh exceeds the plugin transfer budget: {wanted} triangles, at most 16384")));
                    }
                    self.asked.push((chord, wanted));
                    // A cylinder of `wanted / 4` sides: four triangles a side.
                    let m = crate::mesh::cylinder([0.0, 0.0, 0.0], [0.0, 0.0, 50.0], 40.0, wanted / 4);
                    Ok(json!({"positions": m.p, "triangles": m.t, "frame": "component-local-mm"}))
                }
                other => panic!("{other}"),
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

    fn body() -> Body {
        Body { world: "Disc".into(), def: "Disc".into(), component: 0, occurrence: None, place: model::Place::HOME, path: Vec::new() }
    }

    #[test]
    fn a_mesh_over_the_budget_at_its_finest_is_read_coarser_and_no_request_is_refused() {
        // A body of one curved face whose mesh grows as fast as its chord shrinks (a surface
        // curved both ways), 32000 triangles at its finest chord (0.05 mm for its 100 mm), as the
        // 30 degree worm's whole was: once asked for, the run would end.
        let counts = json!({"name": "Disc", "vertices": 2, "edges": 3, "faces": 3, "face_types": {"other": 1, "plane": 2}});
        let grows = |chord: f64| 4 * (400.0 / chord).ceil() as usize;
        // Its curved face an extruded spline, as a gear's flank is.
        let flank = json!({"name": "F1:side:s1", "surface_type": "spline", "exact": true});
        let mut host = Growing { triangles: grows, kind: flank.clone(), counts: counts.clone(), asked: Vec::new(), refused: Vec::new() };
        let mesh = read_mesh(&mut host, &body(), 100.0).unwrap();
        assert!(host.refused.is_empty(), "refused {:?}, after {:?}", host.refused, host.asked);
        assert!(host.asked.len() <= MESH_REQUESTS, "{:?}", host.asked);
        // Its estimate can't tell (no volume), so it is asked first at its coarsest, a tenth of its
        // size, then as far as its counts let go: a quarter of the budget at least.
        assert!(mesh.t.len() as f64 > MESH_TRIANGLES / 4.0 && mesh.t.len() as f64 <= MESH_TRIANGLES, "{} triangles, asked {:?}", mesh.t.len(), host.asked);
        // A mesher that doubles its pieces at once, where they grow too long: the most it can make.
        let doubles = |chord: f64| 4 * 2f64.powf((400.0 / chord).log2().ceil()) as usize;
        let mut host = Growing { triangles: doubles, kind: flank, counts: counts.clone(), asked: Vec::new(), refused: Vec::new() };
        read_mesh(&mut host, &body(), 100.0).unwrap();
        assert!(host.refused.is_empty(), "refused {:?}, after {:?}", host.refused, host.asked);
        // A free-form face (a sweep) whose estimate can't tell: read at its coarsest, once.
        let sweep = json!({"name": "F1:face:4", "surface_type": "other", "exact": false});
        let mut host = Growing { triangles: grows, kind: sweep, counts, asked: Vec::new(), refused: Vec::new() };
        read_mesh(&mut host, &body(), 100.0).unwrap();
        assert_eq!(host.asked, [(10.0, 160)]);
        // A body of flat faces meshes the same at every chord: asked once, at its finest.
        let flat = json!({"name": "Disc", "vertices": 8, "edges": 12, "faces": 6, "face_types": {"plane": 6}});
        let mut host = Growing { triangles: |_| 12, kind: Value::Null, counts: flat, asked: Vec::new(), refused: Vec::new() };
        read_mesh(&mut host, &body(), 100.0).unwrap();
        assert_eq!(host.asked, [(0.05, 12)]);
    }

    #[test]
    fn a_body_reaching_below_its_face_by_its_mesh_s_error_is_a_warning_deeper_an_error() {
        let below = |value: f64| analysis::Problem {
            kind: "below-bed",
            severity: analysis::Severity::Error,
            what: format!("the body reaches {value} mm below the face it stands on"),
            at: [0.0; 3],
            lo: [0.0; 3],
            hi: [0.0; 3],
            value,
            limit: 0.0,
            unit: "mm",
            area: 0.0,
            fixes: Vec::new(),
        };
        // OmiDrive's keyed shaft read at 0.03 mm: 0.053 under, within twice the chord.
        let mut found = vec![below(0.05), below(0.07)];
        below_bed_by_facets(&mut found, 0.03, 0.2, false);
        assert_eq!(found.iter().map(|p| (p.value, p.severity)).collect::<Vec<_>>(), [(0.07, Severity::Error), (0.05, Severity::Warning)]);
        assert!(found[1].what.contains("check it in the slicer"), "{}", found[1].what);
        // On an exact mesh no facet stands off its face: an error however shallow.
        let mut exact = vec![below(0.05)];
        below_bed_by_facets(&mut exact, 0.03, 0.2, true);
        assert_eq!(exact[0].severity, Severity::Error);
        // A body sunk a full layer is an error however coarse its mesh: read at 0.3 mm, twice the
        // chord would excuse 0.6 mm; half a layer, 0.1 mm, is the most excused.
        for chord in [0.03, 0.1, 0.3, 0.5] {
            let mut sunk = vec![below(0.2), below(0.1)];
            below_bed_by_facets(&mut sunk, chord, 0.2, false);
            let shallow = if 2.0 * chord >= 0.1 { Severity::Warning } else { Severity::Error };
            assert_eq!(sunk.iter().map(|p| (p.value, p.severity)).collect::<Vec<_>>(), [(0.2, Severity::Error), (0.1, shallow)], "chord {chord}");
        }
    }

    #[test]
    fn walls_near_their_limit_on_a_coarse_mesh_take_one_line_for_the_body() {
        let problem = |kind: &'static str, value: f64| analysis::Problem {
            kind,
            severity: analysis::Severity::Warning,
            what: String::new(),
            at: [0.0; 3],
            lo: [0.0; 3],
            hi: [0.0; 3],
            value,
            limit: 0.84,
            unit: "mm",
            area: 1.0,
            fixes: Vec::new(),
        };
        // Two walls and a gap within 0.5 mm of their limit at a chord of 0.25 mm, a wall further,
        // and an overhang, which is no reading between facets.
        let problems = [problem("wall", 0.80), problem("wall", 0.40), problem("gap", 0.5), problem("wall", 0.2), problem("overhang", 0.83)];
        let line = near_limit("Tire", &problems, 0.25, false).unwrap();
        assert!(line.starts_with("Tire: 3 wall, floor or gap readings are within 0.5 mm of the limit, twice the 0.25 mm chord"), "{line}");
        assert_eq!(near_limit("Tire", &problems[..1], 0.25, false).unwrap().split(" within").next(), Some("Tire: 1 wall, floor or gap reading is"));
        // Nothing near, or an exact mesh: no line.
        assert_eq!(near_limit("Tire", &problems[3..], 0.25, false), None);
        assert_eq!(near_limit("Plate", &problems, 0.25, true), None);
    }

    #[test]
    fn a_body_too_detailed_even_coarse_is_not_asked_for() {
        // More corners than SolidCraft hands a plugin: no chord makes its mesh fit.
        let counts = json!({"name": "Disc", "vertices": 9000, "edges": 13000, "faces": 4000, "face_types": {"plane": 4000}});
        let mut host = Growing { triangles: |_| 20000, kind: Value::Null, counts, asked: Vec::new(), refused: Vec::new() };
        match read_mesh(&mut host, &body(), 100.0) {
            Err(Failure::Input("bodies", why)) => assert!(why.contains("too detailed"), "{why}"),
            other => panic!("{:?}", other.map(|m| m.t.len())),
        }
        assert!(host.asked.is_empty() && host.refused.is_empty());
        // A mesh body is its own triangles at every chord: one of 20000 is never asked for.
        let counts = json!({"name": "Disc", "vertices": 10002, "faces": 20000, "face_types": {"mesh": 20000}, "measured_by": "mesh"});
        let mut host = Growing { triangles: |_| 20000, kind: Value::Null, counts, asked: Vec::new(), refused: Vec::new() };
        assert!(read_mesh(&mut host, &body(), 100.0).is_err());
        assert!(host.asked.is_empty() && host.refused.is_empty());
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
