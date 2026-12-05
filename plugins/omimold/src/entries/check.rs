//! The `mold-check` entry (plan R3.3): a read-only check of a part against the mould it is cast in,
//! along the mould's pull. It changes nothing.
//!
//! On the part's mesh: undercuts each half drags against, faces with less draft than the casting
//! needs, the high points where air is trapped, sections too thin to fill or too thick to cast, and
//! sharp inside corners. With the mould's pieces picked too: whether each high point has a vent,
//! where the mould's wall is thinner than it should be, and whether each printed piece prints
//! without support. And the pairing of the casting with the mould (and the silicone with the
//! master): release, sealing, test patches, heat, pot life and shrinkage. Each problem says where
//! it is, its value against the limit, and the fixes, best first.
//!
//! SolidCraft's draft analysis (`inspect.draft`) colours the same undercuts on the part, but
//! turning it on is an edit, which a reading entry may not make: the reply gives its settings.

use super::{casting, casting_options, custom_fields, form, opening, part_field, picked_body, pull_fields, read_body, readme, round2, v3, Ctx};
use crate::geom::{best_parting, traps_under, undercuts, Frame, SEAM, SQUARE};
use crate::materials::{self, Casting, Family, Surface};
use omicore::mesh::{add, dot, norm, scale, sub, Mesh};
use omicore::model::V3;
use omicore::schema::{choice, flag, num, opt, picks, Entry, Opt, Params, When};
use omicore::{Failure, Host};
use serde_json::{json, Value};

const KINDS: [Opt; 2] = [
    opt("rigid", "A printed rigid mold").image("pictures/kind-rigid.png").tip("The part is cast straight into printed pieces: they need draft and no undercut"),
    opt("silicone", "A silicone mold").image("pictures/kind-silicone.png").tip("The part is a master in a mold box: silicone takes square walls and stretches past light undercuts"),
];

/// The most mould pieces one check takes.
const MOST_PIECES: u32 = 8;
/// The most points `inspect.classify_points` takes in one call.
const CLASSIFY_POINTS: usize = 256;
/// The undercuts too small, and leaning too little, to be the part's rather than its mesh's: a
/// triangle 1.25 mm high on a round wall meshed to 0.05 mm leans 2.3°.
const NOISE_AREA: f64 = 2.0;
const NOISE_LEAN: f64 = 5.0;

pub fn entry() -> Entry {
    let silicones = casting_options(false, |c| c.family.is_silicone());
    let mut fields = vec![
        part_field("Part", "Click the part to cast, or the master a silicone mold is poured round: the check reads it and changes nothing").link(readme::CHECK),
        choice("kind", "Mold", "rigid", &KINDS).help("What the part is cast in: rigid printed pieces, or silicone, which forgives more").link(readme::CHECK),
    ];
    fields.extend(pull_fields(false));
    fields.extend([
        choice("material", "Casting material", "vytaflex30", &casting_options(true, |_| true))
            .help("What is cast: it sets the draft a rigid mold needs, the sections it fills, and the pairing")
            .section("Materials")
            .link(readme::MATERIALS),
    ]);
    fields.extend(custom_fields());
    fields.extend([
        choice("silicone", "Silicone", "moldstar15", &silicones).help("The silicone the mold is poured of, for its pairing with the master and the casting").when(When::Is("kind", "silicone")),
        num("min_draft", "Least draft (°, 0 = from the material)", 0.0, 0.0, 10.0)
            .help("The draft every face along the pull needs, in degrees. 0: 1° for rigid castings (urethane plastic, epoxy) in a rigid mold, none for rubbers or in silicone"),
        flag("with_pieces", "Check the mold's pieces too", false)
            .help("Pick the mold's pieces as well, to check that every high point has a vent, that the walls are thick enough, and that each printed piece prints without support")
            .section("Mold pieces")
            .link(readme::CHECK),
        picks("pieces", "Mold pieces", &["body"], MOST_PIECES).help("Click each piece of the mold, up to 8: printed pieces, or the silicone of a silicone mold").when(When::On("with_pieces")),
        num("min_wall", "Thinnest mold wall (mm, 0 = 3 rigid, 10 silicone)", 0.0, 0.0, 30.0)
            .help("The least mold round the cavity, in mm. 0: 3 for a printed mold, 10 of silicone (Formlabs' least; Smooth-On asks 13)")
            .when(When::On("with_pieces")),
    ]);
    form("mold-check", "Mold check", "Mold check", true, fields)
}

/// How bad a problem is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Error,
    Warning,
    Note,
}

impl Severity {
    fn name(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Note => "note",
        }
    }
}

/// One problem the check found.
#[derive(Clone, Debug)]
pub struct Finding {
    pub severity: Severity,
    pub what: String,
    /// Where: a point on it, and its box; none for a problem of the materials.
    pub at: Option<V3>,
    pub bbox: Option<(V3, V3)>,
    /// What was measured, against the limit.
    pub value: String,
    pub limit: String,
    /// Its size, for ranking: an area in mm², a length, or 0.
    pub size: f64,
    pub fixes: Vec<String>,
}

impl Finding {
    fn json(&self, rank: usize) -> Value {
        let mut out = json!({
            "rank": rank,
            "severity": self.severity.name(),
            "what": self.what,
            "value": self.value,
            "limit": self.limit,
            "fixes": self.fixes,
        });
        if let Some(at) = self.at {
            out["at"] = v3(at);
        }
        if let Some((lo, hi)) = self.bbox {
            out["box"] = json!({"min": v3(lo), "max": v3(hi)});
        }
        if self.size > 0.0 {
            out["size"] = json!(round2(self.size));
        }
        out
    }
}

/// The inputs, read.
#[derive(Clone, Debug)]
pub struct Asked {
    pub silicone_mould: bool,
    pub material: Casting,
    pub silicone: Casting,
    pub min_draft: f64,
    pub min_wall: f64,
}

pub fn ask(p: &Params) -> Result<Asked, Failure> {
    let silicone_mould = p.choice("kind") == "silicone";
    let min_wall = match p.num("min_wall") {
        w if w > 0.0 => w,
        _ if silicone_mould => 10.0,
        _ => 3.0,
    };
    Ok(Asked { silicone_mould, material: casting(p, "material")?, silicone: casting(p, "silicone")?, min_draft: p.num("min_draft"), min_wall })
}

/// A direction for the reply's prose: "(0, 0, 1)".
fn direction(d: V3) -> String {
    let c = d.map(|c| format!("{}", (c * 1000.0).round() / 1000.0 + 0.0));
    format!("({}, {}, {})", c[0], c[1], c[2])
}

/// A region's area, a point on it near its middle, and its box.
fn region_measure(m: &Mesh, tris: &[usize]) -> (f64, V3, (V3, V3)) {
    let mut area = 0.0;
    let mut mid = [0.0; 3];
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for &t in tris {
        let a = m.triangle_area(t);
        area += a;
        mid = add(mid, scale(m.centroid(t), a));
        for p in m.corners(t) {
            lo = [0, 1, 2].map(|i| lo[i].min(p[i]));
            hi = [0, 1, 2].map(|i| hi[i].max(p[i]));
        }
    }
    let mid = if area > 0.0 { scale(mid, 1.0 / area) } else { m.centroid(tris[0]) };
    // The centroid of the region's triangle nearest its middle, so the point lies on it.
    let on = tris.iter().map(|&t| m.centroid(t)).min_by(|a, b| norm(sub(*a, mid)).total_cmp(&norm(sub(*b, mid)))).unwrap_or(mid);
    (area, on, (lo, hi))
}

/// The pulls a check weighs: each axis, with the least undercut it parts with.
pub type Axes = Vec<(&'static str, V3, f64)>;

pub fn axes(m: &Mesh) -> Axes {
    [("X", [1.0, 0.0, 0.0]), ("Y", [0.0, 1.0, 0.0]), ("Z", [0.0, 0.0, 1.0])].into_iter().filter_map(|(name, d)| best_parting(m, d, 0.5).map(|c| (name, d, c.undercut()))).collect()
}

/// The undercuts each half drags against: regions of faces facing down above the parting `h` (the
/// top pulls up along `w`) and up below it, each with its area, its worst angle and the fixes.
/// `best_h` is the widest section, which the Parting moved field counts from; `axes` the other
/// pulls to suggest.
pub fn undercut_findings(m: &Mesh, w: V3, h: f64, best_h: f64, axes: &[(&'static str, V3, f64)], rigid_casting: bool, silicone_mould: bool) -> Vec<Finding> {
    let s = SQUARE.to_radians().sin();
    let now = undercuts(m, w, h).undercut();
    let (span_lo, span_hi) = m.span(w).unwrap_or((h, h));
    let mut out = Vec::new();
    for top in [true, false] {
        let chosen: Vec<bool> = (0..m.triangles.len())
            .map(|t| {
                let Some(n) = m.normal(t) else { return false };
                let c = dot(m.centroid(t), w);
                if top {
                    c > h && dot(n, w) < -s
                } else {
                    c <= h && dot(n, w) > s
                }
            })
            .collect();
        for region in m.regions(&chosen) {
            let (area, at, bbox) = region_measure(m, &region);
            // Its worst face: how far past square to the pull, in degrees.
            let worst = region.iter().filter_map(|&t| m.normal(t)).map(|n| (if top { -dot(n, w) } else { dot(n, w) }).clamp(-1.0, 1.0).asin().to_degrees()).fold(0.0, f64::max);
            // A sliver leaning a few degrees is the mesh's, not the part's: a wall's triangles
            // lean by the chord's sag over their height where a round face meets a flat one.
            if area < 0.5 || (area < NOISE_AREA && worst < NOISE_LEAN) {
                continue;
            }
            let half = if top { "top" } else { "bottom" };
            let mut fixes = Vec::new();
            // Moving the parting past it, if that leaves less undercut overall; or back to the
            // widest section.
            let (lo, hi) = (dot(bbox.0, w).min(dot(bbox.1, w)), dot(bbox.0, w).max(dot(bbox.1, w)));
            let moved = if top { hi + 0.1 } else { lo - 0.1 };
            let mut moved_helps = false;
            if moved > span_lo + 0.3 && moved < span_hi - 0.3 {
                let after = undercuts(m, w, moved).undercut().max(0.0) + 0.0;
                if after < now - area * 0.5 {
                    moved_helps = true;
                    fixes.push(format!(
                        "move the parting {} {:.1} mm, to {moved:.1} mm along the pull (Parting moved: {:+.1} mm from the widest section): the undercut drops from {now:.0} to {after:.0} mm²",
                        if moved > h { "up" } else { "down" },
                        (moved - h).abs(),
                        moved - best_h
                    ));
                }
            }
            let at_best = undercuts(m, w, best_h).undercut().max(0.0) + 0.0;
            if !moved_helps && (best_h - h).abs() > 0.05 && at_best < now - area * 0.5 {
                fixes.push(format!("part it at the widest section (Parting: at the silhouette): {at_best:.0} mm² of undercut"));
            }
            if let Some((axis, _, u)) = axes.iter().copied().filter(|(_, d, u)| dot(*d, w).abs() < 0.999 && *u < now - area * 0.5).min_by(|a, b| a.2.total_cmp(&b.2)) {
                fixes.push(format!("pull along {axis} instead: {:.0} mm² of undercut", u.max(0.0) + 0.0));
            }
            if worst < 30.0 {
                fixes.push(format!("draft these faces with SolidCraft's Draft (solid.draft), {}° or more, from the parting plane", if rigid_casting { 3 } else { 1 }));
            }
            fixes.push(format!("split the {half} half across the part (mold: 3 or 4 pieces), so it pulls sideways"));
            if !silicone_mould {
                fixes.push("cast it in a silicone mold instead (mold-box): silicone stretches past light undercuts".into());
            }
            let severity = if silicone_mould && worst < 15.0 && area < 50.0 { Severity::Note } else if rigid_casting || area > 25.0 { Severity::Error } else { Severity::Warning };
            out.push(Finding {
                severity,
                what: format!("undercut in the {half} half: faces that face {} and catch it as it pulls {}", if top { "down" } else { "up" }, if top { "up" } else { "down" }),
                at: Some(at),
                bbox: Some(bbox),
                value: format!("{area:.0} mm², up to {worst:.0}° past square to the pull"),
                limit: "none: every face of a half must face the way it pulls, or square to it".into(),
                size: area,
                fixes,
            });
        }
    }
    out
}

/// Faces along the pull with less draft than `least` degrees (and those under `warn`): regions of
/// them, with their area. A face past square the wrong way for its half (parted at `h`) is an
/// undercut, counted there.
pub fn draft_findings(m: &Mesh, w: V3, h: f64, least: f64, warn: f64) -> Vec<Finding> {
    if least <= 0.0 {
        return Vec::new();
    }
    let below = warn.max(least).to_radians().sin();
    let square = SQUARE.to_radians().sin();
    // How far each face leans the way its half pulls: negative for one leaning the other way, though
    // within square.
    let along = |t: usize| m.normal(t).map(|n| if dot(m.centroid(t), w) > h { dot(n, w) } else { -dot(n, w) });
    let chosen: Vec<bool> = (0..m.triangles.len()).map(|t| along(t).is_some_and(|a| a >= -square && a < below)).collect();
    let mut out = Vec::new();
    for region in m.regions(&chosen) {
        let (area, at, bbox) = region_measure(m, &region);
        if area < 1.0 {
            continue;
        }
        // Signed: a face 0.9° the wrong way has −0.9° of draft, not 0.9°.
        let least_found = region.iter().filter_map(|&t| along(t)).map(|a| a.clamp(-1.0, 1.0).asin().to_degrees()).fold(f64::MAX, f64::min);
        let severity = if least_found < least { Severity::Error } else { Severity::Warning };
        out.push(Finding {
            severity,
            what: "faces along the pull with too little draft: a rigid casting drags on them and sticks".into(),
            at: Some(at),
            bbox: Some(bbox),
            value: format!("{area:.0} mm² at {least_found:.1}° of draft"),
            limit: format!("{least}° at least, {warn}° better"),
            size: area,
            fixes: vec![format!("draft them {warn}° or more with SolidCraft's Draft (solid.draft) from the parting plane"), "cast a flexible material (urethane rubber) that comes off square walls".into(), "cast it in silicone (mold-box)".into()],
        });
    }
    out
}

/// The high points of the cavity along `w` above `above`, where air is trapped.
pub fn traps(m: &Mesh, w: V3, above: f64) -> Vec<omicore::mesh::High> {
    m.highs(w, 0.01).into_iter().filter(|t| t.height > above).collect()
}

/// The air traps, each with whether a vent lets it out (`vented`, when the pieces were checked),
/// and flat ceilings that trap a skin of air.
pub fn trap_findings(m: &Mesh, w: V3, above: f64, vented: &dyn Fn(V3) -> Option<bool>) -> Vec<Finding> {
    let mut out = Vec::new();
    for high in traps(m, w, above) {
        let v = vented(high.at);
        if v == Some(true) {
            continue;
        }
        let (severity, what, fix) = match v {
            Some(false) => (Severity::Error, "air trap: a high point with no vent over it", "drill a vent of 1.5 mm up from it through the top piece, or make the mold again with Vents: at every high point"),
            _ => (Severity::Warning, "air trap: a high point that needs a vent", "the mold needs a vent up from here: mold puts one at every high point"),
        };
        let mut fixes = vec![fix.to_string()];
        if high.reach > 15.0 {
            fixes.push(format!("this high place is a flat ceiling {:.0} mm across: tilt the part 3 to 5° so air runs to one corner, and vent that corner", high.reach));
        }
        fixes.push("fill from the bottom and pour slowly, so the resin pushes the air ahead of it".into());
        out.push(Finding { severity, what: what.into(), at: Some(high.at), bbox: None, value: format!("{:.1} mm up the pull", high.height), limit: "a vent at every high point".into(), size: high.area, fixes });
    }
    out
}

/// The high points under the parting (`closed`, [`crate::geom::traps_under`]'s), pockets the
/// bottom piece closes over: each keeps its air unless a vent is drilled up from it, which `vented`
/// says (when the pieces were checked).
pub fn closed_trap_findings(closed: &[omicore::mesh::High], h: f64, vented: &dyn Fn(V3) -> Option<bool>) -> Vec<Finding> {
    let mut out = Vec::new();
    for high in closed {
        let v = vented(high.at);
        if v == Some(true) {
            continue;
        }
        let severity = if v == Some(false) { Severity::Error } else { Severity::Warning };
        out.push(Finding {
            severity,
            what: "air trap below the parting: a high point the bottom piece closes over, which keeps its air".into(),
            at: Some(high.at),
            bbox: None,
            value: format!("{:.1} mm up the pull, {:.1} under the parting", high.height, h - high.height),
            limit: "a vent at every high point; the mold vents only those over the parting".into(),
            size: high.area,
            fixes: vec![
                "drill a vent of 1.5 mm up from it through the bottom piece and out of the mold".into(),
                "move the parting below it (Parting moved), so that the top piece holds it and the mold vents it".into(),
                "fill from the bottom and pour slowly, so the resin pushes the air ahead of it".into(),
            ],
        });
    }
    out
}

/// Sections of the casting thinner than the material fills, or thicker than it may be cast:
/// sampled under up to `most` of the mesh's triangles, largest first.
pub fn section_findings(m: &Mesh, c: &Casting, most: usize) -> Vec<Finding> {
    let mut order: Vec<usize> = (0..m.triangles.len()).collect();
    order.sort_by(|a, b| m.triangle_area(*b).total_cmp(&m.triangle_area(*a)));
    let step = (order.len() / most.max(1)).max(1);
    let mut thin: Option<(f64, V3)> = None;
    let mut thick: Option<(f64, V3)> = None;
    for &t in order.iter().step_by(step).take(most) {
        let Some(d) = m.thickness(t) else { continue };
        let at = m.centroid(t);
        if d < c.thinnest() && thin.is_none_or(|(b, _)| d < b) {
            thin = Some((d, at));
        }
        if let (Some(x), Some(n)) = (c.thickest, m.normal(t)) {
            // How thick it is round the section's middle: the shortest chord through it, along
            // the normal and the two directions square to it, as a ball inside would measure it.
            let mid = sub(at, scale(n, d / 2.0));
            let across = Frame::along(n);
            let chord = |dir: V3| -> Option<f64> { Some(m.ray(mid, dir, None)? + m.ray(mid, scale(dir, -1.0), None)?) };
            let local = [chord(across.u), chord(across.v)].into_iter().flatten().fold(d, f64::min);
            if local > x && thick.is_none_or(|(b, _)| local > b) {
                thick = Some((local, at));
            }
        }
    }
    let mut out = Vec::new();
    if let Some((d, at)) = thin {
        out.push(Finding {
            severity: Severity::Warning,
            what: format!("a section too thin for {} to fill", c.name),
            at: Some(at),
            bbox: None,
            value: format!("{d:.2} mm thick"),
            limit: format!("{} mm at least (inferred: the research notes give no maker's figure)", c.thinnest()),
            size: 0.0,
            fixes: vec!["thicken the section".into(), "cast a thinner material: Smooth-Cast 300 and 305 flow at 80 cps".into(), "vent it at its far end and pour slowly".into()],
        });
    }
    if let (Some((d, at)), Some(x)) = (thick, c.thickest) {
        out.push(Finding {
            severity: Severity::Error,
            what: format!("a section thicker than {} may be cast in one pour: it overheats as it cures", c.name),
            at: Some(at),
            bbox: None,
            value: format!("{d:.1} mm thick"),
            limit: format!("{x} mm (its maker's), 19 mm with a fan"),
            size: 0.0,
            fixes: vec!["pour it in layers, each once the one before has cured".into(), "core the part out".into(), "cast a urethane instead".into()],
        });
    }
    out
}

/// Sharp inside corners of the casting: edges where two faces meet at more than 45° turning into
/// the material, which hold bubbles and tear silicone. Their total length, and the longest.
pub fn corner_findings(m: &Mesh) -> Vec<Finding> {
    let mut edges: std::collections::HashMap<(usize, usize), Vec<usize>> = std::collections::HashMap::new();
    for (t, tri) in m.triangles.iter().enumerate() {
        for (a, b) in [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
            edges.entry((a.min(b), a.max(b))).or_default().push(t);
        }
    }
    let mut total = 0.0;
    let mut longest: Option<(f64, V3)> = None;
    for ((a, b), tris) in &edges {
        if tris.len() != 2 {
            continue;
        }
        let (Some(n1), Some(n2)) = (m.normal(tris[0]), m.normal(tris[1])) else { continue };
        if dot(n1, n2) > 45f64.to_radians().cos() {
            continue;
        }
        // Concave: the second triangle's far corner stands out past the first one's plane.
        let far = m.triangles[tris[1]].iter().copied().find(|i| i != a && i != b).unwrap_or(*a);
        if dot(sub(m.positions[far], m.positions[*a]), n1) <= 1e-6 {
            continue;
        }
        let length = norm(sub(m.positions[*b], m.positions[*a]));
        total += length;
        let mid = scale(add(m.positions[*a], m.positions[*b]), 0.5);
        if longest.is_none_or(|(l, _)| length > l) {
            longest = Some((length, mid));
        }
    }
    match longest {
        Some((_, at)) if total > 1.0 => vec![Finding {
            severity: Severity::Note,
            what: "sharp inside corners: bubbles cling to them, and a silicone mold tears at its sharp edges there".into(),
            at: Some(at),
            bbox: None,
            value: format!("{total:.0} mm of edges sharper than 45°"),
            limit: "rounded, 0.5 to 1 mm".into(),
            size: total,
            fixes: vec!["round them with 0.5 to 1 mm fillets".into(), "vent the deepest of them".into()],
        }],
        _ => Vec::new(),
    }
}

/// A place on the part's surface where the mould's wall is measured: the point, its outward
/// normal, and the point `wall` out along it, in the mould.
#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub on: V3,
    pub normal: V3,
    pub out: V3,
}

/// Up to `most` places spread evenly over the part's surface: the middles of the triangles each
/// face is cut into, about as many to a face as its share of the area.
pub fn wall_samples(m: &Mesh, wall: f64, most: usize) -> Vec<Sample> {
    let area = m.area();
    if area <= 0.0 || most == 0 {
        return Vec::new();
    }
    let cell = area / most as f64;
    let mut out = Vec::new();
    for t in 0..m.triangles.len() {
        let Some(n) = m.normal(t) else { continue };
        let [a, b, c] = m.corners(t);
        let k = ((m.triangle_area(t) / cell).sqrt().ceil() as usize).max(1);
        let at = |u: f64, v: f64| add(a, add(scale(sub(b, a), u / k as f64), scale(sub(c, a), v / k as f64)));
        for i in 0..k {
            for j in 0..k - i {
                let (i, j) = (i as f64, j as f64);
                let mut middles = vec![at(i + 1.0 / 3.0, j + 1.0 / 3.0)];
                if i + j + 1.0 < k as f64 {
                    middles.push(at(i + 2.0 / 3.0, j + 2.0 / 3.0));
                }
                out.extend(middles.into_iter().map(|on| Sample { on, normal: n, out: add(on, scale(n, wall)) }));
            }
        }
    }
    if out.len() > most {
        let step = out.len() as f64 / most as f64;
        out = (0..most).map(|i| out[(i as f64 * step) as usize]).collect();
    }
    out
}

/// Four points round a sample's outer point, `reach` from it square to its normal, in two
/// opposite pairs: when both of a pair are in the mould, the outer point lies in a channel
/// between them (a sprue, a vent, a runner or a hole), which the mould runs on past.
pub fn beside(s: &Sample, reach: f64) -> [V3; 4] {
    let f = Frame::along(s.normal);
    [f.u, scale(f.u, -1.0), f.v, scale(f.v, -1.0)].map(|d| add(s.out, scale(d, reach)))
}

/// The samples whose outer point is in no piece (`inside` false) and not in a channel (`near`,
/// four to each such sample in turn, as [`beside`] gives them): where the mould is too thin.
pub fn thin_places(samples: &[Sample], inside: &[bool], near: &[bool]) -> Vec<V3> {
    let channel = |k: usize| near.get(k * 4..k * 4 + 4).is_some_and(|b| (b[0] && b[1]) || (b[2] && b[3]));
    samples.iter().zip(inside).filter(|(_, i)| !**i).enumerate().filter(|(k, _)| !channel(*k)).map(|(_, (s, _))| s.on).collect()
}

/// How a piece prints lying with `up` up: the area that overhangs past `limit`° from vertical,
/// other than flat ceilings no wider than `bridge` that the printer bridges, and a point on the
/// largest overhang.
pub fn overhang(m: &Mesh, up: V3, limit: f64, bridge: f64) -> (f64, Option<V3>) {
    let Some((bed, _)) = m.span(up) else { return (0.0, None) };
    let sin = limit.to_radians().sin();
    let f = Frame::along(up);
    let chosen: Vec<bool> = (0..m.triangles.len()).map(|t| m.normal(t).is_some_and(|n| dot(n, up) < -sin) && dot(m.centroid(t), up) > bed + 0.3).collect();
    let mut area = 0.0;
    let mut worst: Option<(f64, V3)> = None;
    for region in m.regions(&chosen) {
        let (ra, at, _) = region_measure(m, &region);
        if region.iter().filter_map(|&t| m.normal(t)).all(|n| dot(n, up) < -0.999) {
            // A flat ceiling: bridged when its narrower side is within the printer's bridge.
            let (mut u, mut v) = ((f64::MAX, f64::MIN), (f64::MAX, f64::MIN));
            for p in region.iter().flat_map(|&t| m.corners(t)) {
                u = (u.0.min(dot(p, f.u)), u.1.max(dot(p, f.u)));
                v = (v.0.min(dot(p, f.v)), v.1.max(dot(p, f.v)));
            }
            if (u.1 - u.0).min(v.1 - v.0) <= bridge + 0.5 {
                continue;
            }
        }
        area += ra;
        if worst.is_none_or(|(a, _)| ra > a) {
            worst = Some((ra, at));
        }
    }
    (area, worst.map(|w| w.1))
}

/// For each point, whether it lies in the material of any of `bodies` (on a face counts too), in
/// calls of at most 256 points.
fn in_material(host: &mut dyn Host, bodies: &[String], points: &[V3]) -> Result<Vec<bool>, Failure> {
    let mut out = vec![false; points.len()];
    for body in bodies {
        for (k, chunk) in points.chunks(CLASSIFY_POINTS).enumerate() {
            let r = host.run("inspect.classify_points", json!({"body": body, "points": chunk.iter().map(|p| v3(*p)).collect::<Vec<_>>()}))?;
            for (i, res) in r.get("results").and_then(Value::as_array).into_iter().flatten().enumerate() {
                if res.get("class").and_then(Value::as_str) != Some("outside") {
                    if let Some(slot) = out.get_mut(k * CLASSIFY_POINTS + i) {
                        *slot = true;
                    }
                }
            }
        }
    }
    Ok(out)
}

/// A piece's flat faces, largest first, from `model.faces`: each one's outward normal and a point
/// on it.
fn flat_faces(host: &mut dyn Host, piece: &str, most: usize) -> Result<Vec<(V3, V3)>, Failure> {
    let reply = host.run("model.faces", json!({"body": piece}))?;
    let as_v3 = |v: Option<&Value>| -> Option<V3> {
        let a = v?.as_array()?;
        Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?, a.get(2)?.as_f64()?])
    };
    let mut flats: Vec<(f64, V3, V3)> = reply
        .get("faces")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|f| {
            let n = as_v3(f.get("plane_normal"))?;
            let at = as_v3(f.get("point")).or_else(|| as_v3(f.get("centroid")))?;
            Some((f.get("area").and_then(Value::as_f64).unwrap_or(0.0), n, at))
        })
        .collect();
    flats.sort_by(|a, b| b.0.total_cmp(&a.0));
    Ok(flats.into_iter().take(most).map(|(_, n, at)| (n, at)).collect())
}

pub fn build(host: &mut dyn Host, p: &Params) -> Result<Value, Failure> {
    let a = ask(p)?;
    let name = picked_body(p, "part")?.ok_or_else(|| Failure::Input("part", "pick the part to check".into()))?;
    let ctx = Ctx::read(host, false)?;
    // The mould's pieces, when the form shows them; the part itself is not one.
    let mut pieces: Vec<String> = Vec::new();
    if p.flag("with_pieces") {
        let picked = p.raw("pieces").and_then(Value::as_array).cloned().unwrap_or_default();
        if picked.is_empty() {
            return Err(Failure::Input("pieces", "pick the mold's pieces, or clear Check the mold's pieces too".into()));
        }
        for v in picked {
            let piece = v.get("name").or_else(|| v.get("body")).and_then(Value::as_str).map(str::to_owned).ok_or_else(|| Failure::Input("pieces", format!("the pick names no body: {v}")))?;
            if piece != name && !pieces.contains(&piece) {
                pieces.push(piece);
            }
        }
    }
    let body = read_body(host, "part", &name)?;
    let m = &body.mesh;
    let op = opening(host, p, m, 0.5)?;
    let (w, h) = (op.frame.w, op.parting.h);
    let best_h = best_parting(m, w, 0.5).map_or(h, |b| b.h);
    let axes = axes(m);
    let rigid_casting = !a.silicone_mould && a.material.family.is_rigid();
    let (least, warn) = match a.min_draft {
        d if d > 0.0 => (d, d.max(3.0)),
        _ if rigid_casting => a.material.draft(),
        _ => (0.0, 0.0),
    };
    let mut findings = Vec::new();
    findings.extend(undercut_findings(m, w, h, best_h, &axes, rigid_casting, a.silicone_mould));
    if !a.silicone_mould {
        findings.extend(draft_findings(m, w, h, least, warn));
    }
    // Vents: whether the mould is open just over each high point, those over the parting and those
    // under it, which the bottom piece closes over.
    let (_, closed) = traps_under(m, w, h);
    let highs: Vec<V3> = traps(m, w, h + SEAM).into_iter().chain(closed.iter().cloned()).map(|t| t.at).take(CLASSIFY_POINTS).collect();
    let blocked = if pieces.is_empty() || highs.is_empty() { Vec::new() } else { in_material(host, &pieces, &highs.iter().map(|q| add(*q, scale(w, 1.0))).collect::<Vec<_>>())? };
    let vented = |at: V3| -> Option<bool> { highs.iter().position(|q| norm(sub(*q, at)) < 1e-9).and_then(|i| blocked.get(i)).map(|b| !b) };
    findings.extend(trap_findings(m, w, h + SEAM, &vented));
    findings.extend(closed_trap_findings(&closed, h, &vented));
    findings.extend(section_findings(m, &a.material, 300));
    findings.extend(corner_findings(m));
    let mut piece_reports = Vec::new();
    if !pieces.is_empty() {
        // The mould's wall round the cavity: places pushed out the least wall that are in no
        // piece, nor beside one.
        let samples = wall_samples(m, a.min_wall, CLASSIFY_POINTS);
        let inside = in_material(host, &pieces, &samples.iter().map(|s| s.out).collect::<Vec<_>>())?;
        let reach = (2.0 * a.min_wall).max(6.0);
        let open: Vec<V3> = samples.iter().zip(&inside).filter(|(_, i)| !**i).flat_map(|(s, _)| beside(s, reach)).collect();
        let near = in_material(host, &pieces, &open)?;
        let thin = thin_places(&samples, &inside, &near);
        if thin.len() >= 2 {
            let mut lo = [f64::MAX; 3];
            let mut hi = [f64::MIN; 3];
            for q in &thin {
                lo = [0, 1, 2].map(|i| lo[i].min(q[i]));
                hi = [0, 1, 2].map(|i| hi[i].max(q[i]));
            }
            findings.push(Finding {
                severity: Severity::Error,
                what: if a.silicone_mould { "silicone thinner than the least round the master: it bulges and tears when filled" } else { "the mold's wall is thinner than the least round the cavity" }.into(),
                at: Some(thin[0]),
                bbox: Some((lo, hi)),
                value: format!("{} of {} places checked have less than {} mm of mold outside them", thin.len(), samples.len(), a.min_wall),
                limit: format!("{} mm", a.min_wall),
                size: thin.len() as f64,
                fixes: vec![
                    if a.silicone_mould { "pour more silicone round it: make the box bigger (mold-box: Silicone round the sides, over the top)" } else { "make the wall thicker (mold: Wall round the cavity)" }.into(),
                    "move the part away from the mold's side".into(),
                ],
            });
        }
        // Each printed piece: how it prints lying on each of its largest flat faces, the best of
        // them, and whether it has a print face marked. SolidCraft names a print face in its own
        // way, not as model.faces does, so the check finds the face it prints best on.
        if !a.silicone_mould {
            let comps = host.run("component.list", json!({"compact": true}))?;
            let marks = host.run("body.print_faces", json!({ "bodies": pieces }))?;
            // How detailed each piece is, for the chord its mesh is read at (up to 0.2 mm).
            let measured = host.run("inspect.measure", json!({ "bodies": pieces }))?;
            let (limit, bridge) = (ctx.printer.overhang, ctx.printer.bridge);
            for piece in &pieces {
                let entry = measured.get("bodies").and_then(Value::as_array).into_iter().flatten().find(|b| b.get("name").and_then(Value::as_str) == Some(piece.as_str())).cloned().unwrap_or(Value::Null);
                let (pm, _) = omicore::mesh::read(host, "pieces", piece, &entry, &comps, 0.2)?;
                let flats = flat_faces(host, piece, 6)?;
                let best = flats.iter().map(|&(n, at)| (n, at, overhang(&pm, scale(n, -1.0), limit, bridge))).min_by(|x, y| x.2 .0.total_cmp(&y.2 .0));
                let status = marks.get("bodies").and_then(Value::as_array).into_iter().flatten().find(|b| b.get("body").and_then(Value::as_str) == Some(piece.as_str())).and_then(|b| b.get("status")).and_then(Value::as_str).unwrap_or("none").to_owned();
                match best {
                    Some((n, at, (area, worst))) => {
                        piece_reports.push(json!({"piece": piece, "print_face_marked": status, "prints_best_on": {"point": v3(at), "normal": v3(n)}, "overhang_mm2": round2(area)}));
                        if area > 2.0 {
                            findings.push(Finding {
                                severity: Severity::Error,
                                what: format!("{piece} needs support however it lies"),
                                at: worst,
                                bbox: None,
                                value: format!("{area:.0} mm² overhanging past {limit:.0}° from vertical, lying on its face at {}", direction(at)),
                                limit: format!("{limit:.0}°, the printer profile's overhang limit"),
                                size: area,
                                fixes: vec![
                                    "remove the undercut that makes the overhang: the cavity of a piece without undercut is a bowl, printed parting face up".into(),
                                    "split the piece (mold: 3 or 4 pieces)".into(),
                                ],
                            });
                        }
                    }
                    None => piece_reports.push(json!({"piece": piece, "print_face_marked": status, "prints_best_on": Value::Null, "note": "no flat face to lie on"})),
                }
                if status != "set" {
                    findings.push(Finding {
                        severity: if status == "lost" { Severity::Warning } else { Severity::Note },
                        what: format!("{piece} has {} print face", if status == "lost" { "lost its" } else { "no" }),
                        at: None,
                        bbox: None,
                        value: format!("print face: {status}"),
                        limit: "a marked print face, so it is laid on it when exported".into(),
                        size: 0.0,
                        fixes: vec![match best {
                            Some((_, at, _)) => format!("mark the face it prints best on, at {}, as its print face", direction(at)),
                            None => "mark the face it prints on as its print face".into(),
                        }],
                    });
                }
            }
        }
    }
    // The pairings: the casting against the mould, and the silicone against the master.
    let print = Surface::printed(&ctx.printer.material);
    let mould = if a.silicone_mould { Surface::silicone(&a.silicone).unwrap_or(Surface::PlatinumSilicone) } else { print };
    let pairing = materials::pair(&a.material, mould);
    let mut pairings = vec![json!({"casting": a.material.name, "against": mould.name(), "verdict": pairing.verdict.name(), "release": pairing.release, "notes": pairing.notes, "warnings": pairing.warnings})];
    let mut paired = vec![(a.material, pairing.clone())];
    if a.silicone_mould {
        let master = materials::pair(&a.silicone, print);
        pairings.push(json!({"casting": a.silicone.name, "against": print.name(), "verdict": master.verdict.name(), "release": master.release, "notes": master.notes, "warnings": master.warnings}));
        paired.push((a.silicone, master));
    }
    for (c, pr) in &paired {
        let severity = match pr.verdict {
            materials::Verdict::No => Some(Severity::Error),
            materials::Verdict::TestPatch | materials::Verdict::Seal => Some(Severity::Warning),
            _ if !pr.warnings.is_empty() => Some(Severity::Warning),
            _ => None,
        };
        if let Some(severity) = severity {
            let mut fixes = pr.warnings.clone();
            fixes.extend(pr.notes.iter().take(1).cloned());
            findings.push(Finding { severity, what: format!("{} against {}: {}", c.name, if c.name == a.material.name { mould.name() } else { print.name() }, pr.verdict.name()), at: None, bbox: None, value: pr.release.clone(), limit: "the makers' pairing rules".into(), size: 0.0, fixes });
        }
    }
    if a.material.family == Family::PlatinumSilicone && a.silicone_mould && a.silicone.family == Family::TinSilicone {
        findings.push(Finding {
            severity: Severity::Error,
            what: "platinum silicone cast in a tin silicone mold will not cure".into(),
            at: None,
            bbox: None,
            value: a.silicone.name.into(),
            limit: "never tin and platinum silicone in one chain".into(),
            size: 0.0,
            fixes: vec!["pour the mold of a platinum silicone (Mold Star, Dragon Skin)".into()],
        });
    }
    // Ranked: errors first, then warnings and notes, the largest first in each.
    findings.sort_by(|x, y| x.severity.cmp(&y.severity).then(y.size.total_cmp(&x.size)));
    let angle = least.max(SQUARE);
    let overlay = json!({
        "command": "inspect.draft",
        "params": {"pull": v3(w), "angle": angle},
        "how": format!("Inspect > Draft Analysis, pulled along {} at {angle:.1}°, colours the undercuts listed here on the part", direction(w)),
    });
    let errors = findings.iter().filter(|f| f.severity == Severity::Error).count();
    let verdict = match (errors, findings.iter().filter(|f| f.severity == Severity::Warning).count()) {
        (0, 0) => "fills and opens: no problem found".to_string(),
        (0, w) => format!("fills and opens, with {w} thing(s) to watch"),
        (e, _) => format!("{e} problem(s) to fix before casting"),
    };
    Ok(json!({
        "part": body.name,
        "mold": if a.silicone_mould { "silicone" } else { "rigid printed" },
        "pull": v3(w),
        "pull_from": op.pull,
        "parting_mm": round2(h),
        "widest_section_mm": round2(best_h),
        "undercut_mm2": {"top": round2(op.parting.upper), "bottom": round2(op.parting.lower)},
        "undercut_by_axis_mm2": axes.iter().map(|(axis, _, u)| (axis.to_string(), json!(round2(u.max(0.0) + 0.0)))).collect::<serde_json::Map<String, Value>>(),
        "least_draft_deg": least,
        "verdict": verdict,
        "problems": findings.len(),
        "findings": findings.iter().enumerate().map(|(i, f)| f.json(i + 1)).collect::<Vec<_>>(),
        "pieces_checked": piece_reports,
        "pairings": pairings,
        "draft_analysis": overlay,
        "settings": ctx.describe(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cube(lo: V3, hi: V3) -> Mesh {
        let p = |x: usize, y: usize, z: usize| [if x == 0 { lo[0] } else { hi[0] }, if y == 0 { lo[1] } else { hi[1] }, if z == 0 { lo[2] } else { hi[2] }];
        let positions = vec![p(0, 0, 0), p(1, 0, 0), p(1, 1, 0), p(0, 1, 0), p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)];
        let quads = [[0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4], [2, 3, 7, 6], [1, 2, 6, 5], [0, 4, 7, 3]];
        Mesh { positions, triangles: quads.iter().flat_map(|q| [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]).collect() }
    }

    /// A T standing on its stem: a mushroom whose cap overhangs the stem, which no plane square to
    /// Z parts without an undercut below the cap.
    fn mushroom() -> Mesh {
        let section = [[0.001, 0.0], [5.0, 0.0], [5.0, 10.0], [15.0, 10.0], [15.0, 16.0], [0.001, 16.0]];
        crate::geom::revolved(&section, 48)
    }

    const UP: V3 = [0.0, 0.0, 1.0];

    #[test]
    fn a_box_is_clear_but_for_its_draft_and_its_top() {
        let m = cube([0.0, 0.0, 0.0], [40.0, 30.0, 10.0]);
        assert!(undercut_findings(&m, UP, 5.0, 5.0, &axes(&m), false, false).is_empty());
        // Square walls: 0° of draft against 1° for a rigid casting.
        let d = draft_findings(&m, UP, 5.0, 1.0, 3.0);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].severity, Severity::Error);
        assert!((d[0].size - 2.0 * (400.0 + 300.0)).abs() < 1e-6, "{}", d[0].size);
        assert!(draft_findings(&m, UP, 5.0, 0.0, 0.0).is_empty(), "a flexible casting needs none");
        // Its top is one high point: an air trap unless vented.
        let t = trap_findings(&m, UP, 5.3, &|_| None);
        assert_eq!((t.len(), t[0].severity), (1, Severity::Warning));
        assert!(trap_findings(&m, UP, 5.3, &|_| Some(true)).is_empty());
        assert_eq!(trap_findings(&m, UP, 5.3, &|_| Some(false))[0].severity, Severity::Error);
        // A box has no inside corner, and lies flat on any face.
        assert!(corner_findings(&m).is_empty());
        for up in [UP, [0.0, 0.0, -1.0], [1.0, 0.0, 0.0]] {
            assert_eq!(overhang(&m, up, 45.0, 10.0).0, 0.0, "{up:?}");
        }
    }

    /// A block from `lo` to `hi` whose top is grown by `grow` all round: its walls lean out as they
    /// rise (in as they rise for a negative `grow`).
    fn frustum(lo: V3, hi: V3, grow: f64) -> Mesh {
        let mut m = cube(lo, hi);
        for p in m.positions.iter_mut().filter(|p| p[2] == hi[2]) {
            p[0] += if p[0] == hi[0] { grow } else { -grow };
            p[1] += if p[1] == hi[1] { grow } else { -grow };
        }
        m
    }

    #[test]
    fn a_face_leaning_the_wrong_way_has_negative_draft() {
        // A block 10 tall whose walls lean out 0.9° as they rise, parted under it: every wall is in
        // the top half, which pulls up, and leans 0.9° the wrong way, inside square, so no undercut.
        let lean = 10.0 * 0.9f64.to_radians().tan();
        let m = frustum([0.0, 0.0, 0.0], [20.0, 20.0, 10.0], lean);
        let d = draft_findings(&m, UP, -1.0, 0.5, 3.0);
        assert_eq!(d.len(), 1);
        assert!(d[0].value.ends_with("at -0.9° of draft"), "{}", d[0].value);
        assert_eq!(d[0].severity, Severity::Error, "less than the 0.5° asked for");
        // Leaning in as they rise, the walls have 0.9° of draft: enough for 0.5°, short of 3°.
        let m = frustum([0.0, 0.0, 0.0], [20.0, 20.0, 10.0], -lean);
        let d = draft_findings(&m, UP, -1.0, 0.5, 3.0);
        assert_eq!(d.len(), 1);
        assert!(d[0].value.ends_with("at 0.9° of draft"), "{}", d[0].value);
        assert_eq!(d[0].severity, Severity::Warning);
    }

    #[test]
    fn a_mushroom_parted_below_its_cap_has_an_undercut_in_the_top_and_its_fixes() {
        let m = mushroom();
        let axes = axes(&m);
        // Its widest section is in the cap; parted half way up the stem, the cap's underside faces
        // down in the top half.
        let best = best_parting(&m, UP, 0.5).unwrap().h;
        assert!(best > 10.0 && best < 16.0, "{best}");
        let found = undercut_findings(&m, UP, 5.0, best, &axes, false, false);
        assert_eq!(found.len(), 1);
        let f = &found[0];
        assert!(f.what.contains("top half"));
        assert!((f.size - std::f64::consts::PI * (225.0 - 25.0)).abs() / f.size < 0.02, "{}", f.size);
        // Parting just over the cap's underside clears it: 5.1 mm up, counted in the form from
        // the widest section.
        let moved = f.fixes.iter().find(|x| x.starts_with("move the parting up 5.1 mm, to 10.1 mm")).unwrap_or_else(|| panic!("{:?}", f.fixes));
        assert!(moved.contains(&format!("{:+.1} mm from the widest section", 10.1 - best)), "{moved}");
        assert!(moved.ends_with("to 0 mm²"), "{moved}");
        // Pulled sideways it parts through its axis, with no undercut; Z, its own pull, is not
        // suggested.
        assert!(f.fixes.iter().any(|x| x == "pull along X instead: 0 mm² of undercut" || x == "pull along Y instead: 0 mm² of undercut"), "{:?}", f.fixes);
        assert!(!f.fixes.iter().any(|x| x.starts_with("pull along Z")), "{:?}", f.fixes);
        // The stem meets the cap in an inside corner all round.
        let corners = corner_findings(&m);
        assert_eq!(corners.len(), 1);
        assert!((corners[0].size - 2.0 * std::f64::consts::PI * 5.0).abs() < 1.0, "{}", corners[0].size);
    }

    #[test]
    fn a_mushroom_prints_on_its_cap_not_on_its_stem() {
        let m = mushroom();
        // On its stem, the cap's underside hangs out 10 mm all round: more than a bridge.
        let (area, at) = overhang(&m, UP, 45.0, 10.0);
        assert!((area - std::f64::consts::PI * (225.0 - 25.0)).abs() / area < 0.02, "{area}");
        assert!(at.is_some_and(|p| (p[2] - 10.0).abs() < 1e-6), "{at:?}");
        // Upside down on its cap, it stands up from it.
        assert_eq!(overhang(&m, [0.0, 0.0, -1.0], 45.0, 10.0).0, 0.0);
        // A flat ceiling the printer bridges is no overhang: a roof 6 mm wide over a base.
        let mut roof = cube([0.0, 0.0, 0.0], [20.0, 30.0, 1.0]);
        let top = cube([7.0, 0.0, 4.0], [13.0, 30.0, 6.0]);
        let n = roof.positions.len();
        roof.positions.extend(top.positions);
        roof.triangles.extend(top.triangles.iter().map(|t| t.map(|i| i + n)));
        assert_eq!(overhang(&roof, UP, 45.0, 10.0).0, 0.0);
        assert!((overhang(&roof, UP, 45.0, 4.0).0 - 180.0).abs() < 1e-6, "wider than a 4 mm bridge");
    }

    #[test]
    fn thin_walls_are_told_from_the_channels_through_the_mould() {
        let m = cube([0.0, 0.0, 0.0], [40.0, 30.0, 10.0]);
        let samples = wall_samples(&m, 3.0, 256);
        assert!(samples.len() > 100 && samples.len() <= 256, "{}", samples.len());
        // Spread over every face, about as its area: the 40 x 30 top and bottom hold the most.
        let on = |axis: usize, at: f64| samples.iter().filter(|s| (s.on[axis] - at).abs() < 1e-9).count();
        let (top, end) = (on(2, 10.0), on(0, 40.0));
        assert!(top > 0 && end > 0 && top > end, "{top} on the top, {end} on an end");
        for s in &samples {
            assert!((norm(sub(s.out, s.on)) - 3.0).abs() < 1e-9);
            for q in beside(s, 6.0) {
                assert!(dot(sub(q, s.out), s.normal).abs() < 1e-9, "beside, square to the normal");
                assert!((norm(sub(q, s.out)) - 6.0).abs() < 1e-9);
            }
        }
        // Three samples' outer points are in no piece: the first between mould on both sides (a
        // vent), the second with mould on one side only (the other piece, past the parting), the
        // third with none (the mould ends there).
        let inside: Vec<bool> = (0..samples.len()).map(|i| i >= 3).collect();
        let near = [false, false, true, true, true, false, false, false, false, false, false, false];
        assert_eq!(thin_places(&samples, &inside, &near), vec![samples[1].on, samples[2].on]);
    }

    #[test]
    fn sections_too_thin_or_too_thick_are_found() {
        // A plate 0.8 thick: too thin for urethane rubber (1.5), fine for nothing thicker.
        let thin = cube([0.0, 0.0, 0.0], [40.0, 30.0, 0.8]);
        let rubber = *materials::find("vytaflex30").unwrap();
        let f = section_findings(&thin, &rubber, 100);
        assert_eq!(f.len(), 1);
        assert!(f[0].value.starts_with("0.80"), "{}", f[0].value);
        // A block 20 thick: too thick for EpoxAcast 690 in one pour (9.5 mm).
        let thick = cube([0.0, 0.0, 0.0], [40.0, 30.0, 20.0]);
        let epoxy = *materials::find("epoxacast690").unwrap();
        let f = section_findings(&thick, &epoxy, 100);
        assert!(f.iter().any(|x| x.severity == Severity::Error && x.value.starts_with("20.0")), "{:?}", f.iter().map(|x| &x.value).collect::<Vec<_>>());
        assert!(section_findings(&thick, &rubber, 100).is_empty());
    }

    #[test]
    fn directions_read_plainly() {
        assert_eq!(direction([0.0, -0.0, 1.0]), "(0, 0, 1)");
        let half = std::f64::consts::FRAC_1_SQRT_2;
        assert_eq!(direction([half, 0.0, -half]), "(0.707, 0, -0.707)");
    }
}
