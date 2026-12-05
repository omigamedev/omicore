//! Plates cut from sheet (plan R3.4, omicore#47): grid plates whose holes match the printed Omi
//! parts', decks with a servo's cut-out and strap slots, and outlines read from the design for
//! gaskets and trim templates: a flat face's edges, a sketch's profile, or a body's silhouette.

use omicore::laser::font;
use omicore::laser::kerf;
use omicore::laser::panel::Rect;
use omicore::model::{Place, V3};
use omicore::outline::{clearance, Outline, Piece, P};
use omicore::servo::Servo;
use omicore::{Failure, Host};
use serde_json::{json, Value};
use std::f64::consts::FRAC_PI_2;

/// A rectangle `w` × `h` centred on the origin, its corners rounded to `r` (0: sharp).
pub fn rounded(w: f64, h: f64, r: f64, at: P) -> Outline {
    let (x0, y0, x1, y1) = (at[0] - w / 2.0, at[1] - h / 2.0, at[0] + w / 2.0, at[1] + h / 2.0);
    let r = r.min(w / 2.0 - 1e-6).min(h / 2.0 - 1e-6).max(0.0);
    if r < 1e-6 {
        return vec![Rect::new(x0, y0, x1, y1).piece()];
    }
    vec![
        Piece::Line(vec![[x0 + r, y0], [x1 - r, y0]]),
        Piece::Arc { c: [x1 - r, y0 + r], a: [x1 - r, y0], b: [x1, y0 + r] },
        Piece::Line(vec![[x1, y0 + r], [x1, y1 - r]]),
        Piece::Arc { c: [x1 - r, y1 - r], a: [x1, y1 - r], b: [x1 - r, y1] },
        Piece::Line(vec![[x1 - r, y1], [x0 + r, y1]]),
        Piece::Arc { c: [x0 + r, y1 - r], a: [x0 + r, y1], b: [x0, y1 - r] },
        Piece::Line(vec![[x0, y1 - r], [x0, y0 + r]]),
        Piece::Arc { c: [x0 + r, y0 + r], a: [x0, y0 + r], b: [x0 + r, y0] },
    ]
}

/// How far `p` lies inside a rectangle `w` × `h` centred on the origin, its corners rounded to `r`:
/// its distance to the outline, less than 0 outside.
pub fn inside_rounded(w: f64, h: f64, r: f64, p: P) -> f64 {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let q = [p[0].abs() - (w / 2.0 - r), p[1].abs() - (h / 2.0 - r)];
    r - q[0].max(0.0).hypot(q[1].max(0.0)) - q[0].max(q[1]).min(0.0)
}

/// The roundest corners, up to `r`, that a plate `w` × `h` centred on the origin takes with its
/// round holes (centre, diameter) and its cut-outs: rounding a corner never brings the outline
/// within 1 mm of a hole or 2 of a cut-out, or nearer than the plate's sides already are.
pub fn roundest_corners(w: f64, h: f64, r: f64, holes: &[(P, f64)], cutouts: &[Rect]) -> f64 {
    let mut kept: Vec<(P, f64, f64)> = holes.iter().map(|(c, d)| (*c, d / 2.0, 1.0)).collect();
    for c in cutouts {
        kept.extend([[c.x0, c.y0], [c.x1, c.y0], [c.x1, c.y1], [c.x0, c.y1]].map(|p| (p, 0.0, 2.0)));
    }
    let clear = |r: f64| kept.iter().all(|(p, reach, wall)| inside_rounded(w, h, r, *p) - reach >= wall.min(inside_rounded(w, h, 0.0, *p) - reach) - 1e-9);
    if clear(r) {
        return r;
    }
    // A rounder corner lies inside a less round one: the roundest that keeps every wall, halved for.
    let (mut lo, mut hi) = (0.0, r);
    for _ in 0..50 {
        let m = (lo + hi) / 2.0;
        if clear(m) {
            lo = m;
        } else {
            hi = m;
        }
    }
    lo
}

/// The holes of a grid plate `columns` × `rows` pitches, one in the middle of each pitch square,
/// centred on the origin, row by row from −y.
pub fn grid_holes(columns: u32, rows: u32, pitch: f64) -> Vec<P> {
    let at = |k: u32, n: u32| (f64::from(k) + 0.5 - f64::from(n) / 2.0) * pitch;
    (0..rows).flat_map(|j| (0..columns).map(move |i| [at(i, columns), at(j, rows)])).collect()
}

/// A servo's cut-out in a deck: its case, 0.3 clear all round, and its ear holes for `screw` mm
/// clearance holes; centred on `at`, along X or, `turned`, along Y.
pub struct ServoCut {
    pub case: Rect,
    pub holes: Vec<(P, f64)>,
}

pub fn servo_cut(s: &Servo, at: P, turned: bool, screw_hole: f64) -> ServoCut {
    let (l, w) = (s.body[0] + 0.6, s.body[1] + 0.6);
    let (dx, dy) = if turned { (w, l) } else { (l, w) };
    let case = Rect::new(at[0] - dx / 2.0, at[1] - dy / 2.0, at[0] + dx / 2.0, at[1] + dy / 2.0);
    let holes = s.ear_holes().iter().map(|h| (if turned { [at[0] - h[1], at[1] + h[0]] } else { [at[0] + h[0], at[1] + h[1]] }, screw_hole)).collect();
    ServoCut { case, holes }
}

/// A pair of strap slots either side of a battery `battery` wide lying along X at `x`: each a strap
/// `strap` wide and 3 mm through, 1 mm clear of the battery.
pub fn strap_slots(x: f64, battery: f64, strap: f64) -> [Rect; 2] {
    let (w, h) = (strap + 2.0, 3.0);
    let y = battery / 2.0 + 1.0 + h / 2.0;
    [Rect::new(x - w / 2.0, y - h / 2.0, x + w / 2.0, y + h / 2.0), Rect::new(x - w / 2.0, -y - h / 2.0, x + w / 2.0, -y + h / 2.0)]
}

/// Where a label `text` fits on a plate: centred on one of `rows` (y), as tall as `height` or as
/// fits between `keep` (rectangles and round holes kept clear), the rows tried from the middle out.
pub fn label_spot(text: &str, height: f64, plate: Rect, rows: &[f64], keep: &[Rect], holes: &[(P, f64)]) -> Option<(P, f64)> {
    let mut order: Vec<f64> = rows.to_vec();
    let mid = (plate.y0 + plate.y1) / 2.0;
    order.sort_by(|a, b| (a - mid).abs().total_cmp(&(b - mid).abs()));
    for &y in &order {
        let mut h = height;
        while h >= 2.0 {
            let w = font::width(text, h);
            let spot = Rect::new(-w / 2.0 - 0.8, y - h / 2.0 - 0.8, w / 2.0 + 0.8, y + h / 2.0 + 0.8);
            let inside = spot.x0 > plate.x0 + 2.0 && spot.x1 < plate.x1 - 2.0 && spot.y0 > plate.y0 + 2.0 && spot.y1 < plate.y1 - 2.0;
            let clear = keep.iter().all(|k| !spot.overlaps(k)) && holes.iter().all(|(c, d)| !touches(&spot, *c, d / 2.0));
            if inside && clear {
                return Some(([0.0, y - h / 2.0], h));
            }
            h -= 0.5;
        }
    }
    None
}

/// Whether a circle about `c` of radius `r` reaches into `rect`.
fn touches(rect: &Rect, c: P, r: f64) -> bool {
    let nx = c[0].clamp(rect.x0, rect.x1);
    let ny = c[1].clamp(rect.y0, rect.y1);
    (c[0] - nx).hypot(c[1] - ny) < r
}

/// Where a label fits in a region of any shape: at its deepest point, as tall as `height` or as
/// fits there. None when not even 2 mm capitals fit.
pub fn label_in(text: &str, height: f64, region: &[Piece]) -> Option<(P, f64)> {
    let (p, depth) = omicore::laser::deepest_point(region, &[], &[])?;
    let mut h = height;
    while h >= 2.0 {
        let w = font::width(text, h);
        // The text's box, its corners within the region and clear of its edges.
        let corners = [[p[0] - w / 2.0, p[1] - h / 2.0], [p[0] + w / 2.0, p[1] - h / 2.0], [p[0] + w / 2.0, p[1] + h / 2.0], [p[0] - w / 2.0, p[1] + h / 2.0], [p[0], p[1] + h / 2.0], [p[0], p[1] - h / 2.0]];
        if (w / 2.0).hypot(h / 2.0) < depth && corners.iter().all(|c| clearance(region, *c) > 0.8) {
            return Some(([p[0], p[1] - h / 2.0], h));
        }
        h -= 0.5;
    }
    None
}

fn v3(v: &Value) -> Option<V3> {
    let a = v.as_array()?;
    Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?, a.get(2)?.as_f64()?])
}

fn v2(v: &Value) -> Option<P> {
    let a = v.as_array()?;
    Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?])
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn unit(a: V3) -> V3 {
    let l = dot(a, a).sqrt();
    if l > 0.0 {
        a.map(|c| c / l)
    } else {
        a
    }
}

/// An outline read from the design, drawn in a frame of its own: the frame (its x and y in the
/// outline's plane, its z the plane's normal), and the outline's pieces in it.
pub struct Read {
    pub frame: Place,
    pub pieces: Outline,
    /// What could not be read exactly.
    pub warnings: Vec<String>,
}

/// The circle through three points, its centre and radius; none when they lie in a line.
fn circle_through(a: P, m: P, b: P) -> Option<(P, f64)> {
    let d = 2.0 * (a[0] * (m[1] - b[1]) + m[0] * (b[1] - a[1]) + b[0] * (a[1] - m[1]));
    if d.abs() < 1e-12 {
        return None;
    }
    let sq = |p: P| p[0] * p[0] + p[1] * p[1];
    let ux = (sq(a) * (m[1] - b[1]) + sq(m) * (b[1] - a[1]) + sq(b) * (a[1] - m[1])) / d;
    let uy = (sq(a) * (b[0] - m[0]) + sq(m) * (a[0] - b[0]) + sq(b) * (m[0] - a[0])) / d;
    let c = [ux, uy];
    Some((c, (a[0] - c[0]).hypot(a[1] - c[1])))
}

/// One edge as `model.edges` gives it (its start, middle and end in the face's frame, and its
/// length) as a piece: a circle when it closes on itself, a line when it is as long as its chord,
/// else the arc through its three points. The second value says when that arc is not as long as
/// the edge: a curve that is neither, drawn as the nearest arc.
pub fn edge_piece(s: P, m: P, e: P, length: f64) -> (Piece, bool) {
    let d = |a: P, b: P| (a[0] - b[0]).hypot(a[1] - b[1]);
    if d(s, e) < 1e-6 {
        let c = [(s[0] + m[0]) / 2.0, (s[1] + m[1]) / 2.0];
        let r = d(s, m) / 2.0;
        return (Piece::Circle { c, r }, (std::f64::consts::TAU * r - length).abs() > 0.01 * length.max(1.0));
    }
    let chord = d(s, e);
    if (length - chord).abs() <= 1e-6 * length.max(1.0) + 1e-9 {
        return (Piece::Line(vec![s, e]), false);
    }
    let Some((c, r)) = circle_through(s, m, e) else { return (Piece::Line(vec![s, e]), false) };
    let turn = (m[0] - s[0]) * (e[1] - m[1]) - (m[1] - s[1]) * (e[0] - m[0]);
    let ang = |p: P| (p[1] - c[1]).atan2(p[0] - c[0]);
    let sweep = if turn > 0.0 { (ang(e) - ang(s)).rem_euclid(std::f64::consts::TAU) } else { (ang(s) - ang(e)).rem_euclid(std::f64::consts::TAU) };
    let off = (r * sweep - length).abs() > 0.01 * length;
    (if turn > 0.0 { Piece::Arc { c, a: s, b: e } } else { Piece::Arc { c, a: e, b: s } }, off)
}

/// A flat face's outline: its edges, read with `model.faces` and `model.edges`, in a frame on the
/// face, its x along the face's longest straight edge. The face is the pick's index of the body's
/// faces, or the face nearest the point picked. Refuses a face that is not flat.
pub fn face_outline(host: &mut dyn Host, field: &'static str, body: &str, index: Option<u64>, point: Option<V3>) -> Result<Read, Failure> {
    let reply = host.run("model.faces", json!({"body": body}))?;
    let faces = reply.get("faces").and_then(Value::as_array).cloned().unwrap_or_default();
    let found = index
        .and_then(|i| faces.iter().find(|f| f.get("index").and_then(Value::as_u64) == Some(i)))
        .or_else(|| {
            // Without an index: a flat face whose plane holds the point, the nearest of them; then
            // any face, by how near its own point is.
            let at = point?;
            let off_plane = |f: &Value| match (f.get("plane_normal").and_then(v3), f.get("point").and_then(v3)) {
                (Some(n), Some(q)) => dot(sub(at, q), unit(n)).abs() > 1e-3,
                _ => true,
            };
            let near = |f: &Value| f.get("point").and_then(v3).map_or(f64::MAX, |q| dot(sub(q, at), sub(q, at)));
            faces.iter().min_by(|a, b| (off_plane(a), near(a)).partial_cmp(&(off_plane(b), near(b))).unwrap_or(std::cmp::Ordering::Equal))
        })
        .ok_or_else(|| Failure::Input(field, format!("`{body}` has no such face")))?;
    let Some(n) = found.get("plane_normal").and_then(v3).map(unit) else {
        return Err(Failure::Input(field, "is not flat: pick a flat face, whose outline a gasket can follow".into()));
    };
    let name = found.get("name").and_then(Value::as_str).unwrap_or_default().to_owned();
    let origin = found.get("centroid").and_then(v3).or_else(|| found.get("point").and_then(v3)).unwrap_or([0.0; 3]);
    let edges = host.run("model.edges", json!({"body": body}))?;
    let mine: Vec<&Value> = edges
        .get("edges")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|e| e.get("name").and_then(Value::as_str).is_some_and(|en| en.starts_with(&format!("{name}|")) || en.ends_with(&format!("|{name}"))))
        .collect();
    if mine.is_empty() {
        return Err(Failure::Input(field, format!("SolidCraft lists no edges for `{body}`'s face {name}: pick another face")));
    }
    // The frame's x along the longest straight edge, else the world's X or Y as it lies on the face.
    let straight = mine
        .iter()
        .filter_map(|e| {
            let (s, t, len) = (e.get("start").and_then(v3)?, e.get("end").and_then(v3)?, e.get("length").and_then(Value::as_f64)?);
            let chord = dot(sub(t, s), sub(t, s)).sqrt();
            ((len - chord).abs() <= 1e-6 * len.max(1.0)).then_some((sub(t, s), len))
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(d, _)| d);
    let flat = |d: V3| sub(d, n.map(|c| c * dot(d, n)));
    let mut ex = straight.map(|d| unit(flat(d))).unwrap_or_else(|| unit(flat([1.0, 0.0, 0.0])));
    if dot(ex, ex) < 0.5 {
        ex = unit(flat([0.0, 1.0, 0.0]));
    }
    let ey = cross(n, ex);
    let to2 = |p: V3| [dot(sub(p, origin), ex), dot(sub(p, origin), ey)];
    let mut pieces = Vec::new();
    let mut warnings = Vec::new();
    for e in mine {
        let (Some(s), Some(m), Some(t), Some(len)) = (e.get("start").and_then(v3), e.get("mid").and_then(v3), e.get("end").and_then(v3), e.get("length").and_then(Value::as_f64)) else { continue };
        let (piece, approx) = edge_piece(to2(s), to2(m), to2(t), len);
        if approx {
            warnings.push(format!("an edge of the face, {}, is neither a line nor an arc: drawn as the arc through its ends and its middle", e.get("name").and_then(Value::as_str).unwrap_or("?")));
        }
        pieces.push(piece);
    }
    Ok(Read { frame: Place { x: ex, y: ey, z: n, at: origin }, pieces, warnings })
}

/// A sketch's curves, as `sketch.inspect` gives them, by id: lines, arcs (counter-clockwise from
/// their start), circles and splines.
fn sketch_curve(c: &Value) -> Option<Piece> {
    match c.get("type").and_then(Value::as_str)? {
        "line" => Some(Piece::Line(vec![v2(c.get("start_at")?)?, v2(c.get("end_at")?)?])),
        "arc" => Some(Piece::Arc { c: v2(c.get("center_at")?)?, a: v2(c.get("start_at")?)?, b: v2(c.get("end_at")?)? }),
        "circle" => Some(Piece::Circle { c: v2(c.get("center_at")?)?, r: c.get("radius")?.as_f64()? }),
        "spline" => {
            let pts: Vec<P> = c.get("points_at")?.as_array()?.iter().filter_map(v2).collect();
            if c.get("periodic").and_then(Value::as_bool) == Some(true) {
                let mut pts = pts;
                if pts.len() > 1 && pts[0] == pts[pts.len() - 1] {
                    pts.pop();
                }
                Some(Piece::Closed(pts))
            } else {
                Some(Piece::Fit(pts))
            }
        }
        _ => None,
    }
}

/// The frame of a sketch as `sketch.inspect` gives its plane: its origin, its x and y, its normal.
fn sketch_frame(inspected: &Value) -> Place {
    let plane = inspected.get("world_plane").or_else(|| inspected.get("plane")).cloned().unwrap_or(Value::Null);
    let o = plane.get("origin").and_then(v3).unwrap_or([0.0; 3]);
    let x = plane.get("x_dir").and_then(v3).map(unit).unwrap_or([1.0, 0.0, 0.0]);
    let y = plane.get("y_dir").and_then(v3).map(unit).unwrap_or([0.0, 1.0, 0.0]);
    Place { x, y, z: cross(x, y), at: o }
}

/// The pieces of one of a sketch's profiles, its outer loop and its holes, from `sketch.inspect`'s
/// reply: the profile `index`, or the largest.
fn profile_pieces(inspected: &Value, index: Option<u64>, field: &'static str) -> Result<Outline, Failure> {
    let profiles = inspected.get("profiles").and_then(Value::as_array).cloned().unwrap_or_default();
    let profile = match index {
        Some(i) => profiles.iter().find(|p| p.get("index").and_then(Value::as_u64) == Some(i)),
        None => profiles.iter().max_by(|a, b| a.get("area_mm2").and_then(Value::as_f64).unwrap_or(0.0).total_cmp(&b.get("area_mm2").and_then(Value::as_f64).unwrap_or(0.0))),
    }
    .ok_or_else(|| Failure::Input(field, "the sketch has no closed profile: draw or project a closed outline".into()))?;
    let curves = inspected.get("curves").and_then(Value::as_array).cloned().unwrap_or_default();
    let by_id = |id: &str| curves.iter().find(|c| c.get("id").and_then(Value::as_str) == Some(id)).and_then(sketch_curve);
    let ids = |v: &Value| -> Vec<String> { v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect() };
    let mut out = Vec::new();
    for id in ids(profile.get("curves").unwrap_or(&Value::Null)) {
        out.extend(by_id(&id));
    }
    for hole in profile.get("holes").and_then(Value::as_array).into_iter().flatten() {
        for id in ids(hole) {
            out.extend(by_id(&id));
        }
    }
    if out.is_empty() {
        return Err(Failure::Input(field, "its profile's curves can't be read".into()));
    }
    Ok(out)
}

/// A picked sketch profile's outline (`sketch.inspect`), in its sketch's frame.
pub fn sketch_outline(host: &mut dyn Host, field: &'static str, sketch: &Value, index: Option<u64>) -> Result<Read, Failure> {
    let inspected = host.run("sketch.inspect", json!({"sketch": sketch}))?;
    let pieces = profile_pieces(&inspected, index, field)?;
    Ok(Read { frame: sketch_frame(&inspected), pieces, warnings: Vec::new() })
}

/// A body's silhouette seen along an axis: projected into a sketch made for it on the origin
/// plane square to the view, read, and the sketch deleted again. Its frame is that plane's.
pub fn silhouette(host: &mut dyn Host, field: &'static str, body: &str, plane: &str) -> Result<Read, Failure> {
    let made = host.run("sketch.create", json!({"plane": plane}))?;
    let id = made.get("sketch").cloned().unwrap_or(Value::Null);
    let projected = host.run("sketch.project", json!({"refs": [{"body": body}], "construction": false}));
    host.run("sketch.finish", json!({}))?;
    let read = projected.and_then(|_| host.run("sketch.inspect", json!({"sketch": id})));
    if !id.is_null() {
        host.run("timeline.delete", json!({"feature": id}))?;
    }
    let inspected = read?;
    let pieces = profile_pieces(&inspected, None, field).map_err(|_| Failure::Input(field, format!("`{body}`'s silhouette from this side has no closed outline")))?;
    Ok(Read { frame: sketch_frame(&inspected), pieces, warnings: Vec::new() })
}

/// The outline grown out by `offset` (holes kept), each round hole up to `bolt` across shrunk to
/// what it prints at (`hole_comp` off its diameter) when the face is a printed part's. For a gasket.
pub fn gasket(pieces: &[Piece], offset: f64, hole_comp: Option<f64>, bolt: f64) -> Result<Outline, String> {
    let shrunk: Outline = kerf::oriented(pieces)?
        .into_iter()
        .map(|(l, hole)| match (l, hole_comp) {
            (kerf::Loop::Circle { c, r }, Some(comp)) if hole && 2.0 * r <= bolt + 1e-9 => kerf::Loop::Circle { c, r: (r - comp / 2.0).max(0.05) },
            (l, _) => l,
        })
        .collect::<Vec<_>>()
        .iter()
        .flat_map(|l| kerf::pieces(std::slice::from_ref(l)))
        .collect();
    kerf::grow_each(&shrunk, offset, 0.0)
}

/// A template's frame round an outline: the outline's box grown by `margin`, its corners rounded,
/// and the outline its window.
pub fn window(pieces: &[Piece], margin: f64) -> Outline {
    let pts: Vec<P> = pieces.iter().flat_map(|p| p.sample(0.05)).collect();
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    for p in &pts {
        for k in 0..2 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    let (w, h) = (hi[0] - lo[0] + 2.0 * margin, hi[1] - lo[1] + 2.0 * margin);
    let mut out = rounded(w, h, 3.0, [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0]);
    // Only the outline's outer loop is the window: what lies inside it falls out with it.
    if let Ok(loops) = kerf::oriented(pieces) {
        for (l, hole) in loops {
            if !hole {
                out.extend(kerf::pieces(&[l]));
            }
        }
    }
    out
}

/// The planes a silhouette is seen on, and how far round a template lies from the body.
pub fn view_plane(view: &str) -> &'static str {
    // The Omi vehicles face +X, Y to their left: a body's side is seen on XZ, its front on YZ.
    match view {
        "side" => "XZ",
        "front" => "YZ",
        _ => "XY",
    }
}

/// A quarter turn, for decks whose servo lies along Y.
pub const QUARTER: f64 = FRAC_PI_2;

#[cfg(test)]
mod tests {
    use super::*;
    use omicore::outline::enclosed_area;

    #[test]
    fn a_grid_plates_holes_sit_in_the_middle_of_each_pitch() {
        let holes = grid_holes(12, 8, 10.0);
        assert_eq!(holes.len(), 96);
        assert_eq!(holes[0], [-55.0, -35.0]);
        assert_eq!(holes[95], [55.0, 35.0]);
        let plate = rounded(120.0, 80.0, 3.0, [0.0, 0.0]);
        assert!((enclosed_area(&plate, 0.001) - (9600.0 - (4.0 - std::f64::consts::PI) * 9.0)).abs() < 1e-3);
        assert_eq!(rounded(10.0, 10.0, 0.0, [0.0, 0.0]).len(), 1);
    }

    #[test]
    fn a_plates_corners_round_no_further_than_its_corner_holes_keep_a_wall() {
        // Inside a rounded rectangle: its distance to the outline.
        assert!((inside_rounded(120.0, 80.0, 20.0, [0.0, 0.0]) - 40.0).abs() < 1e-12);
        assert!((inside_rounded(120.0, 80.0, 0.0, [-55.0, -35.0]) - 5.0).abs() < 1e-12);
        // 20 mm corners leave the corner holes of a 12 × 8 plate outside it: 21.2 from the arc's centre.
        assert!(inside_rounded(120.0, 80.0, 20.0, [-55.0, -35.0]) < -1.2);
        let holes: Vec<(P, f64)> = grid_holes(12, 8, 10.0).into_iter().map(|c| (c, 3.4)).collect();
        // The roundest that keeps 1 mm round an M3 hole 5 in from both sides: √2 (r − 5) + 1.7 + 1 = r.
        let r = roundest_corners(120.0, 80.0, 20.0, &holes, &[]);
        let want = (5.0 * 2f64.sqrt() - 2.7) / (2f64.sqrt() - 1.0);
        assert!((r - want).abs() < 1e-6, "{r} against {want}");
        assert_eq!(roundest_corners(120.0, 80.0, 3.0, &holes, &[]), 3.0);
        // Holes nearer the sides than 1 mm (M3 on a 5 mm grid) keep what the sides leave them.
        let tight: Vec<(P, f64)> = grid_holes(4, 4, 5.0).into_iter().map(|c| (c, 3.4)).collect();
        assert_eq!(roundest_corners(20.0, 20.0, 0.5, &tight, &[]), 0.5);
        assert!(roundest_corners(20.0, 20.0, 3.0, &tight, &[]) < 3.0);
        // A cut-out keeps 2 mm.
        let slot = Rect::new(40.0, 25.0, 57.0, 37.0);
        let r = roundest_corners(120.0, 80.0, 20.0, &[], &[slot]);
        assert!((inside_rounded(120.0, 80.0, r, [57.0, 37.0]) - 2.0).abs() < 1e-6, "{r}");
    }

    #[test]
    fn an_edge_reads_as_a_line_an_arc_or_a_circle() {
        // A line: as long as its chord.
        assert!(matches!(edge_piece([0.0, 0.0], [5.0, 0.0], [10.0, 0.0], 10.0).0, Piece::Line(_)));
        // A full circle: its start is its end, its middle across from them.
        let (c, off) = edge_piece([1.7, 0.0], [-1.7, 0.0], [1.7, 0.0], std::f64::consts::TAU * 1.7);
        assert!(matches!(c, Piece::Circle { c, r } if c == [0.0, 0.0] && (r - 1.7).abs() < 1e-12) && !off);
        // A quarter arc, either way round.
        let (s, m, e) = ([5.0, 0.0], [5.0 * 0.5f64.sqrt(), 5.0 * 0.5f64.sqrt()], [0.0, 5.0]);
        let (a, off) = edge_piece(s, m, e, FRAC_PI_2 * 5.0);
        assert!(matches!(a, Piece::Arc { c, a, b } if (c[0].abs() + c[1].abs()) < 1e-9 && a == s && b == e) && !off);
        let (b, _) = edge_piece(e, m, s, FRAC_PI_2 * 5.0);
        assert!(matches!(b, Piece::Arc { a, b, .. } if a == s && b == e));
        // A curve longer than its arc is flagged.
        assert!(edge_piece(s, m, e, 9.0).1);
    }

    #[test]
    fn a_gasket_grows_past_its_face_and_its_printed_holes_shrink_to_what_they_print_at() {
        // A face 30 × 20 with two M3 holes drawn 3.6 (3.4 + 0.2 compensation) and a bore of 12.
        let face = vec![
            Rect::new(0.0, 0.0, 30.0, 20.0).piece(),
            Piece::Circle { c: [5.0, 5.0], r: 1.8 },
            Piece::Circle { c: [25.0, 15.0], r: 1.8 },
            Piece::Circle { c: [15.0, 10.0], r: 6.0 },
        ];
        let g = gasket(&face, 2.0, Some(0.2), 8.0).unwrap();
        let radii: Vec<f64> = g.iter().filter_map(|p| if let Piece::Circle { r, .. } = p { Some(*r) } else { None }).collect();
        assert_eq!(radii.len(), 3);
        assert!(radii.iter().filter(|r| (**r - 1.7).abs() < 1e-9).count() == 2 && radii.iter().any(|r| (*r - 6.0).abs() < 1e-9), "{radii:?}");
        let pts: Vec<P> = g.iter().flat_map(|p| p.sample(0.1)).collect();
        assert!((pts.iter().map(|p| p[0]).fold(f64::MAX, f64::min) + 2.0).abs() < 1e-9);
        // A bought part's holes stay as drawn.
        let exact = gasket(&face, 0.0, None, 8.0).unwrap();
        assert!(exact.iter().any(|p| matches!(p, Piece::Circle { r, .. } if (*r - 1.8).abs() < 1e-9)));
    }

    #[test]
    fn a_servo_and_its_straps_go_where_the_deck_puts_them() {
        let micro = omicore::servo::servo("micro").unwrap();
        let cut = servo_cut(&micro, [-30.0, 0.0], false, 2.4);
        assert!((cut.case.width() - 23.7).abs() < 1e-9 && (cut.case.height() - 12.5).abs() < 1e-9);
        assert_eq!(cut.holes.iter().map(|(c, _)| *c).collect::<Vec<_>>(), [[-43.95, 0.0], [-16.05, 0.0]]);
        let turned = servo_cut(&micro, [0.0, 0.0], true, 2.4);
        assert!((turned.case.height() - 23.7).abs() < 1e-9);
        let [a, b] = strap_slots(25.0, 47.0, 20.0);
        assert_eq!((a.width(), a.height()), (22.0, 3.0));
        assert!((a.y0 - 24.5).abs() < 1e-9 && (b.y1 + 24.5).abs() < 1e-9);
    }

    #[test]
    fn a_label_sits_between_rows_of_holes() {
        let plate = Rect::new(-60.0, -40.0, 60.0, 40.0);
        let holes: Vec<(P, f64)> = grid_holes(12, 8, 10.0).into_iter().map(|c| (c, 3.4)).collect();
        // Rows 10 apart: between two, 6.6 of room, so 5 mm capitals fit.
        let rows: Vec<f64> = (1..8).map(|k| -40.0 + 10.0 * f64::from(k)).collect();
        let (at, h) = label_spot("GRID 12X8", 5.0, plate, &rows, &[], &holes).unwrap();
        assert_eq!((at[1], h), (-2.5, 5.0));
        // With holes for pins, 4.95 across, the capitals shrink.
        let pins: Vec<(P, f64)> = grid_holes(12, 8, 10.0).into_iter().map(|c| (c, 4.95)).collect();
        let (_, h) = label_spot("GRID 12X8", 5.0, plate, &rows, &[], &pins).unwrap();
        assert!(h < 5.0 && h >= 3.0, "{h}");
    }
}
