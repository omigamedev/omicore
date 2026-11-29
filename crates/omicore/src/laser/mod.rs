//! Parts cut from sheet on a laser: the laser profile, kerf compensation, the panels of boxes and
//! a single-stroke font, and how a laser part is built and named so that OmiLaser Export finds it
//! (`docs/plugin-guide.md`, "Laser parts and their role names").
//!
//! A laser part is a component holding a sheet body as thick as the profile's sheet, drawn flat
//! about its own origin, and its role sketches: `<part> laser cut` (the closed contours cut
//! through, which the body is extruded from), `<part> laser cut lines` (single strokes that take
//! away only the kerf), `<part> laser score` (lines marked) and `<part> laser engrave` (regions
//! filled). [`build`] makes one from a [`Drawing`].
//!
//! - [`profile`]: the laser profile in the design's `laser_*` parameters, and the material table.
//! - [`kerf`]: outlines grown by half the kerf, or by any distance.
//! - [`panel`]: panels drawn as a rectangle less rectangles, and finger counts.
//! - [`boxes`]: the panels of finger-jointed, tab-and-slot and T-slot boxes.
//! - [`font`]: the single-stroke font labels are scored in.

pub mod boxes;
pub mod font;
pub mod kerf;
pub mod panel;
pub mod profile;

pub use profile::{read, Profile, Setting};

use crate::model::Run;
use crate::outline::{clearance, Outline, Piece, P};
use crate::sketch::{Plane, Sketch};
use crate::Failure;
use serde_json::{json, Value};

/// A laser part's role: what the laser does along a sketch's curves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Closed contours cut through: the outline and its holes.
    Cut,
    /// Single strokes cut through that take away only the kerf.
    Lines,
    /// Lines marked, not cut.
    Score,
    /// Regions filled.
    Engrave,
    /// Guides never sent to the laser.
    Note,
}

impl Role {
    pub const ALL: [Role; 5] = [Role::Cut, Role::Lines, Role::Score, Role::Engrave, Role::Note];

    /// Its words in a sketch's name, after `<part> `.
    pub fn words(self) -> &'static str {
        match self {
            Role::Cut => "laser cut",
            Role::Lines => "laser cut lines",
            Role::Score => "laser score",
            Role::Engrave => "laser engrave",
            Role::Note => "laser note",
        }
    }
}

/// What a role sketch's name says besides its part and its role.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Qualifier {
    /// Cut as drawn, with no kerf offset: a test piece that measures the kerf.
    pub as_drawn: bool,
    /// Settings of its own, in place of the profile's for its role.
    pub setting: Option<Setting>,
}

/// A number as role names write it: a plain decimal, `40`, `7.5`.
fn plain(x: f64) -> String {
    let r = (x * 1000.0).round() / 1000.0;
    format!("{}", r + 0.0)
}

/// The name of part `part`'s sketch of `role`: `<part> laser cut`, with its qualifiers after it,
/// `as drawn` and then `<power>% <speed> mm/s` (` <n> passes` when more than one).
pub fn role_name(part: &str, role: Role, q: &Qualifier) -> String {
    let mut name = format!("{part} {}", role.words());
    if q.as_drawn {
        name.push_str(" as drawn");
    }
    if let Some(s) = q.setting {
        name.push_str(&format!(" {}% {} mm/s", plain(s.power), plain(s.speed)));
        if s.passes > 1 {
            name.push_str(&format!(" {} passes", s.passes));
        }
    }
    name
}

/// A role sketch's name read back: its part, its role and its qualifiers; `None` for a name that
/// isn't one. Read from its end: the passes, the settings, `as drawn`, then the role.
pub fn parse_role_name(name: &str) -> Option<(String, Role, Qualifier)> {
    let mut rest = name.trim_end();
    let mut q = Qualifier::default();
    let mut passes = 1;
    if let Some(head) = rest.strip_suffix(" passes") {
        let (before, n) = head.rsplit_once(' ')?;
        passes = n.parse::<u32>().ok().filter(|n| *n >= 1)?;
        rest = before;
    }
    if let Some(head) = rest.strip_suffix(" mm/s") {
        let (before, speed) = head.rsplit_once(' ')?;
        let (before, power) = before.rsplit_once(' ')?;
        let power: f64 = power.strip_suffix('%')?.parse().ok()?;
        let speed: f64 = speed.parse().ok()?;
        q.setting = Some(Setting { power, speed, passes });
        rest = before;
    } else if passes != 1 {
        return None;
    }
    if let Some(head) = rest.strip_suffix(" as drawn") {
        q.as_drawn = true;
        rest = head;
    }
    // The longest role first: `laser cut lines` ends in no other role's words.
    for role in [Role::Lines, Role::Cut, Role::Score, Role::Engrave, Role::Note] {
        if let Some(part) = rest.strip_suffix(&format!(" {}", role.words())) {
            if !part.is_empty() {
                return Some((part.to_owned(), role, q));
            }
        }
    }
    None
}

/// How deep a score line is cut into the body, mm: so it shows, and SolidCraft's flat-pattern DXF
/// carries it as a pocket.
pub const SCORE_DEPTH: f64 = 0.1;
/// How deep an engraved region is cut into the body, mm.
pub const ENGRAVE_DEPTH: f64 = 0.2;
/// The narrowest a score line's groove is, mm: a kerf, but not less.
pub const SCORE_WIDTH: f64 = 0.1;

/// What a laser part is cut and marked with, in its own frame, mm, before kerf.
#[derive(Clone, Debug, Default)]
pub struct Drawing {
    /// Closed loops: the outline and its holes (the material between them by the even-odd rule),
    /// as the part should come out.
    pub cut: Outline,
    /// Single cut strokes, open or closed, that take away only the kerf.
    pub lines: Vec<Piece>,
    /// Lines scored: strokes of the font, scales, marks.
    pub score: Vec<Piece>,
    /// Closed regions engraved with the profile's settings.
    pub engrave: Outline,
    /// Closed regions engraved with settings of their own.
    pub cells: Vec<(Outline, Setting)>,
    /// Cut as drawn, with no kerf compensation.
    pub as_drawn: bool,
    /// Points well inside the top face of each piece the cut lines leave, one a piece; empty for
    /// a part in one piece, whose point [`build`] finds.
    pub pieces: Vec<P>,
}

impl Drawing {
    /// A drawing whose cut is `cut`.
    pub fn cutting(cut: Outline) -> Drawing {
        Drawing { cut, ..Drawing::default() }
    }

    /// Adds strokes of text to the score lines.
    pub fn score_text(&mut self, text: &str, at: P, height: f64, align: font::Align) {
        for s in font::strokes(text, at, height, align, 0.0) {
            self.score.push(Piece::Line(s));
        }
    }
}

/// The sheet a run cuts its parts from.
#[derive(Clone, Debug)]
pub struct Sheet {
    /// Its thickness, mm.
    pub t: f64,
    /// What every outline grows by for the kerf, mm: half of it, or 0 when LightBurn makes it up.
    pub grow: f64,
    /// The kerf itself, mm: how wide a cut line's slot and a score line's groove are drawn.
    pub kerf: f64,
    /// The sheet metal rule parts are recognised with.
    pub rule: String,
    /// A preview leaves out the sheet metal recognition and the print faces.
    pub preview: bool,
}

impl Sheet {
    /// The sheet of `profile`, or of thickness `t` where a form gives one.
    pub fn of(profile: &Profile, t: Option<f64>, preview: bool) -> Sheet {
        let t = t.filter(|t| *t > 0.0).unwrap_or(profile.sheet);
        Sheet { t, grow: profile.half_kerf(), kerf: profile.kerf, rule: rule_name(t), preview }
    }
}

/// The sheet metal rule parts `t` mm thick are recognised with: one rule a thickness, so a design
/// with parts of two sheets keeps both.
pub fn rule_name(t: f64) -> String {
    format!("OmiLaser {} mm", plain(t))
}

/// Makes the run's sheet metal rule for `sheet` (`sheet.manage_rules`): its thickness, and the
/// material it is for. Once a run, before [`build`]; a preview needs none.
pub fn make_rule(run: &mut Run, sheet: &Sheet, material: &str) -> Result<(), Failure> {
    if sheet.preview {
        return Ok(());
    }
    run.modify("sheet.manage_rules", json!({"name": sheet.rule, "thickness": format!("{} mm", plain(sheet.t)), "material": material}))?;
    Ok(())
}

/// Micrometres keep the commands short.
fn um(x: f64) -> f64 {
    (x * 1e6).round() / 1e6 + 0.0
}

/// How far `p` lies from the nearest of `strokes` (lines run through their points).
fn to_strokes(strokes: &[Piece], p: P) -> f64 {
    let mut best = f64::INFINITY;
    for s in strokes {
        let pts = s.sample(0.05);
        for w in pts.windows(2) {
            let (a, b) = (w[0], w[1]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l2 = dx * dx + dy * dy;
            let t = if l2 > 0.0 { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
            best = best.min((p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy));
        }
        if let Piece::Circle { c, r } = s {
            best = best.min(((p[0] - c[0]).hypot(p[1] - c[1]) - r).abs());
        }
    }
    best
}

/// The point of a face deepest in it: inside `cut`'s material and as far as can be from its edges,
/// from `marks` (strokes) and from `regions` (closed loops cut into it). Searched on a grid over the
/// cut's bounds, then about the best of it.
pub fn deepest_point(cut: &[Piece], marks: &[Piece], regions: &[Piece]) -> Option<(P, f64)> {
    let pts: Vec<P> = cut.iter().flat_map(|p| p.sample(0.2)).collect();
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    for p in &pts {
        for k in 0..2 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    if pts.is_empty() {
        return None;
    }
    let depth = |p: P| {
        let mut d = clearance(cut, p);
        if d <= 0.0 {
            return d;
        }
        if !marks.is_empty() {
            d = d.min(to_strokes(marks, p));
        }
        if !regions.is_empty() {
            d = d.min(-clearance(regions, p));
        }
        d
    };
    let mut best: Option<(P, f64)> = None;
    let n = 48;
    for i in 0..=n {
        for j in 0..=n {
            let p = [lo[0] + (hi[0] - lo[0]) * i as f64 / n as f64, lo[1] + (hi[1] - lo[1]) * j as f64 / n as f64];
            let d = depth(p);
            if best.is_none_or(|(_, b)| d > b) {
                best = Some((p, d));
            }
        }
    }
    // Finer about the best.
    let (mut p, mut d) = best?;
    let mut step = ((hi[0] - lo[0]).max(hi[1] - lo[1])) / n as f64;
    for _ in 0..12 {
        let mut moved = false;
        for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (0.7, 0.7), (-0.7, 0.7), (0.7, -0.7), (-0.7, -0.7)] {
            let q = [p[0] + dx * step, p[1] + dy * step];
            let e = depth(q);
            if e > d {
                (p, d, moved) = (q, e, true);
            }
        }
        if !moved {
            step /= 2.0;
        }
    }
    (d > 0.0).then_some(([um(p[0]), um(p[1])], d))
}

/// Whether `pieces` hold a closed loop of their own: a circle, a closed spline, or a line or a fit
/// that ends where it starts.
fn has_loop(pieces: &[Piece]) -> bool {
    let closes = |pts: &[P]| pts.len() > 3 && (pts[0][0] - pts[pts.len() - 1][0]).hypot(pts[0][1] - pts[pts.len() - 1][1]) < 1e-9;
    pieces.iter().any(|piece| match piece {
        Piece::Circle { .. } | Piece::Closed(_) => true,
        Piece::Line(pts) | Piece::Fit(pts) => closes(pts),
        Piece::Arc { .. } => false,
    })
}

/// Adds `role`, a role sketch of `pieces` a thin cut follows (cut lines, score lines), and returns
/// the sketch the cut is made from and, when it is not the role sketch, the curves it follows.
///
/// SolidCraft 0.51.2 refuses a thin extrude of a sketch that holds no closed profile once any body
/// of the design is sheet metal ("has no closed profiles"), though the thin cut itself follows
/// open curves, and naming them in `curves` does not help. A role sketch of open strokes alone (a
/// label without a closed letter, a living hinge's slits) is added as it is, for the exporter, and
/// the cut is made from a copy of it, `copy` (no role name, so the exporter leaves it out), which
/// also holds a 1 mm square off to the side: the cut names the strokes' curves, so the square is
/// not cut.
fn strokes(run: &mut Run, role: &Sketch, pieces: &[Piece], copy: &str) -> Result<(Value, Option<Vec<Value>>), Failure> {
    let s = run.sketch(role)?;
    if has_loop(pieces) {
        return Ok((s, None));
    }
    let mut helper = Sketch::of(copy, role.plane, pieces);
    let curves: Vec<Value> = helper.feature(0)["sketch"]["curves"].as_array().map(|c| c.iter().map(|c| c["id"].clone()).collect()).unwrap_or_default();
    let lo = pieces.iter().flat_map(|p| p.sample(0.5)).fold([f64::MAX; 2], |m, q| [m[0].min(q[0]), m[1].min(q[1])]);
    let at = [lo[0] - 3.0, lo[1] - 3.0];
    helper.add(&crate::outline::polygon(&[at, [at[0] + 1.0, at[1]], [at[0] + 1.0, at[1] + 1.0], [at[0], at[1] + 1.0]]));
    Ok((run.sketch(&helper)?, Some(curves)))
}

/// What [`build`] made: the part's body, and every body its pieces are.
#[derive(Clone, Debug)]
pub struct Built {
    pub body: String,
    pub bodies: Vec<String>,
    /// The cut as the laser follows it: grown for the kerf unless cut as drawn.
    pub cut: Outline,
}

/// Builds a laser part from `d` in the run's open part, named `name` (the part's name): its role
/// sketches, the body extruded from the cut, the cut lines through it, the engraving and the score
/// lines cut into its top, and unless the run previews, the body made sheet metal with the run's
/// rule (`sheet.recognize`, its top face the sheet's surface, so its flat pattern is seen from the
/// laser; a part without holes is scored after this, see below) and laid on its bottom face to
/// print. `field` is the input an outline that can't be grown for the kerf is blamed on.
pub fn build(run: &mut Run, name: &str, d: &Drawing, sheet: &Sheet, field: &'static str) -> Result<Built, Failure> {
    let t = sheet.t;
    let cut = if d.as_drawn || sheet.grow <= 0.0 { d.cut.clone() } else { kerf::grow(&d.cut, sheet.grow).map_err(|why| Failure::Input(field, format!("can't be cut with this kerf: {why}")))? };
    let q = Qualifier { as_drawn: d.as_drawn, setting: None };
    let s = run.sketch(&Sketch::of(role_name(name, Role::Cut, &q), Plane::Across(0.0), &cut))?;
    let body = run.feature("solid.extrude", json!({"sketch": s, "distance": um(t), "operation": "new", "name": name, "body_name": name}))?;
    let mut bodies = vec![body.clone()];
    let line_width = sheet.kerf.max(0.05);
    if !d.lines.is_empty() {
        let role = Sketch::of(role_name(name, Role::Lines, &Qualifier::default()), Plane::Across(0.0), &d.lines);
        let (s, curves) = strokes(run, &role, &d.lines, &format!("{name} cut lines sketch"))?;
        let mut args = json!({"sketch": s, "thin": true, "thickness": um(line_width), "side": "center", "distance": um(t), "operation": "cut", "targets": [body], "name": format!("{name} cut lines")});
        if let Some(curves) = curves {
            args["curves"] = json!(curves);
        }
        let reply = run.modify("solid.extrude", args)?;
        for b in reply.get("created_bodies").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
            if !bodies.iter().any(|x| x == b) {
                bodies.push(b.to_owned());
            }
        }
    }
    let top = Plane::Across(t);
    let engrave = ENGRAVE_DEPTH.min(t / 3.0);
    let engrave_into = |run: &mut Run, sketch: Sketch, label: String| -> Result<(), Failure> {
        let s = run.sketch(&sketch)?;
        run.modify("solid.extrude", json!({"sketch": s, "distance": um(engrave), "direction": "negative", "operation": "cut", "targets": bodies, "name": label}))?;
        Ok(())
    };
    if !d.engrave.is_empty() {
        engrave_into(run, Sketch::of(role_name(name, Role::Engrave, &Qualifier::default()), top, &d.engrave), format!("{name} engraving"))?;
    }
    for (k, (cell, setting)) in d.cells.iter().enumerate() {
        let q = Qualifier { as_drawn: false, setting: Some(*setting) };
        engrave_into(run, Sketch::of(role_name(name, Role::Engrave, &q), top, cell), format!("{name} engraving {}", k + 1))?;
    }
    // The score lines are cut before the body is made sheet metal when its cut has holes, and after
    // when it has none: SolidCraft 0.51.2's kernel fails either way on some parts. It fails to
    // recognise a face scored with many strokes ("planar regions: solidcore failed": the fit
    // ladder's slot bar, which has no holes), and refuses a cut into a recognised body with some
    // holes ("sheet machining depth is below the supported resolution": the hole gauge, at radii
    // with no pattern). Each part OmiLaser makes works in its order, and the flat pattern keeps the
    // score lines as pockets in both.
    let holed = kerf::oriented(&cut).map_or(true, |loops| loops.iter().any(|(_, hole)| *hole));
    let scored_first = holed || sheet.preview;
    if scored_first {
        score(run, name, d, sheet, &bodies)?;
    }
    // The point the part's own body is laid on to print: after cut lines part it, the body that
    // kept the part's name may be any of the pieces.
    let mut own: Option<P> = None;
    if !sheet.preview {
        // Each piece's top face, clear of its marks: given for a part in pieces, else found.
        let mut regions: Vec<Piece> = d.engrave.clone();
        regions.extend(d.cells.iter().flat_map(|(c, _)| c.iter().cloned()));
        let points: Vec<P> = if d.pieces.is_empty() {
            let mut marks = d.score.clone();
            marks.extend(d.lines.iter().cloned());
            deepest_point(&cut, &marks, &regions).map(|(p, _)| vec![p]).unwrap_or_default()
        } else {
            d.pieces.clone()
        };
        if bodies.len() == 1 {
            if let Some(p) = points.first() {
                run.modify("sheet.recognize", json!({"body": body, "rule": sheet.rule, "face": run.world([p[0], p[1], t]).map(um)}))?;
                own = Some(*p);
            }
        } else {
            // Which body each point is on: the one whose box holds it.
            let measured = run.modify("inspect.measure", json!({"bodies": bodies}))?;
            for b in measured.get("bodies").and_then(Value::as_array).into_iter().flatten() {
                let (Some(n), Some(lo), Some(hi)) = (b.get("name").and_then(Value::as_str), b.pointer("/bbox/min").and_then(Value::as_array), b.pointer("/bbox/max").and_then(Value::as_array)) else { continue };
                let (lo, hi): (Vec<f64>, Vec<f64>) = (lo.iter().filter_map(Value::as_f64).collect(), hi.iter().filter_map(Value::as_f64).collect());
                if lo.len() < 2 || hi.len() < 2 {
                    continue;
                }
                let inside = |p: &&P| {
                    let w = run.world([p[0], p[1], t]);
                    w[0] > lo[0] && w[0] < hi[0] && w[1] > lo[1] && w[1] < hi[1]
                };
                if let Some(p) = points.iter().find(inside) {
                    let face = run.world([p[0], p[1], t]).map(um);
                    run.modify("sheet.recognize", json!({"body": n, "rule": sheet.rule, "face": face}))?;
                    if n == body {
                        own = Some(*p);
                    }
                }
            }
        }
    }
    if !scored_first {
        score(run, name, d, sheet, &bodies)?;
    }
    if let Some(p) = own {
        run.print_face([p[0], p[1], 0.0])?;
    }
    Ok(Built { body, bodies, cut })
}

/// The score lines of `d`, a part named `name` whose bodies are `bodies`: their role sketch, and
/// grooves a kerf wide cut along them into the top face.
fn score(run: &mut Run, name: &str, d: &Drawing, sheet: &Sheet, bodies: &[String]) -> Result<(), Failure> {
    if d.score.is_empty() {
        return Ok(());
    }
    let t = sheet.t;
    let role = Sketch::of(role_name(name, Role::Score, &Qualifier::default()), Plane::Across(t), &d.score);
    let (s, curves) = strokes(run, &role, &d.score, &format!("{name} scoring sketch"))?;
    let mut args = json!({
        "sketch": s,
        "thin": true,
        "thickness": um(sheet.kerf.max(SCORE_WIDTH)),
        "side": "center",
        "distance": um(SCORE_DEPTH.min(t / 4.0)),
        "direction": "negative",
        "operation": "cut",
        "targets": bodies,
        "name": format!("{name} scoring"),
    });
    if let Some(curves) = curves {
        args["curves"] = json!(curves);
    }
    run.modify("solid.extrude", args)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outline::polygon;

    #[test]
    fn role_names_read_back_as_they_were_written() {
        let cases = [
            ("Deck 12 x 8", Role::Cut, Qualifier::default(), "Deck 12 x 8 laser cut"),
            ("Deck 12 x 8 (2)", Role::Score, Qualifier::default(), "Deck 12 x 8 (2) laser score"),
            ("Kerf comb", Role::Cut, Qualifier { as_drawn: true, setting: None }, "Kerf comb laser cut as drawn"),
            ("Kerf comb", Role::Lines, Qualifier::default(), "Kerf comb laser cut lines"),
            ("Engrave grid", Role::Engrave, Qualifier { as_drawn: false, setting: Some(Setting { power: 40.0, speed: 7.5, passes: 1 }) }, "Engrave grid laser engrave 40% 7.5 mm/s"),
            ("Engrave grid", Role::Engrave, Qualifier { as_drawn: false, setting: Some(Setting { power: 100.0, speed: 3.0, passes: 2 }) }, "Engrave grid laser engrave 100% 3 mm/s 2 passes"),
            ("Box lid", Role::Note, Qualifier::default(), "Box lid laser note"),
        ];
        for (part, role, q, name) in cases {
            assert_eq!(role_name(part, role, &q), name);
            assert_eq!(parse_role_name(name), Some((part.to_owned(), role, q)), "{name}");
        }
        // A part's own name may hold the words; the role is read from the end.
        assert_eq!(parse_role_name("Laser cut demo laser score").map(|(p, r, _)| (p, r)), Some(("Laser cut demo".to_owned(), Role::Score)));
        for not in ["Deck profile", "laser cut", "Deck laser cutting", "Deck laser engrave 40 30 mm/s", "Deck laser cut 2 passes"] {
            assert_eq!(parse_role_name(not), None, "{not}");
        }
    }

    #[test]
    fn a_faces_deepest_point_keeps_clear_of_its_holes_and_its_marks() {
        let plate = vec![polygon(&[[0.0, 0.0], [40.0, 0.0], [40.0, 20.0], [0.0, 20.0]]), Piece::Circle { c: [20.0, 10.0], r: 3.0 }];
        let (p, d) = deepest_point(&plate, &[], &[]).unwrap();
        // Midway between the left edge and the hole: 8.5 from both.
        assert!(d > 8.4 && d < 8.6 && clearance(&plate, p) > 8.4, "{p:?} {d}");
        // A score line across the middle of the left half pushes it away.
        let line = vec![Piece::Line(vec![[0.0, 10.0], [17.0, 10.0]])];
        let (q, e) = deepest_point(&plate, &line, &[]).unwrap();
        assert!(to_strokes(&line, q) >= e - 1e-9 && e > 4.0, "{q:?} {e}");
        assert!(deepest_point(&[], &[], &[]).is_none());
    }

    #[test]
    fn rules_are_named_by_thickness() {
        assert_eq!(rule_name(3.0), "OmiLaser 3 mm");
        assert_eq!(rule_name(1.5), "OmiLaser 1.5 mm");
        let p = Profile::default();
        let s = Sheet::of(&p, None, false);
        assert_eq!((s.t, s.grow, s.rule.as_str()), (3.0, 0.05, "OmiLaser 3 mm"));
        assert_eq!(Sheet::of(&p, Some(6.0), true).t, 6.0);
    }
}
