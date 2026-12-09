//! The print check's analysis (plan 5.2): what in a body, standing one way on the bed, would print
//! badly or not at all without support. Pure geometry over the body's mesh ([`Mesh`]) and the few
//! facts SolidCraft gives about its faces ([`Hints`]); [`check`] reports each problem with where it
//! is, its value against the limit, its area and the fixes that would clear it, and [`orientations`]
//! ranks the ways the body could stand.
//!
//! Angles are from vertical, as the printer profile gives the overhang limit: a wall is 0°, a
//! ceiling 90°. A face leans past the limit when its outward normal points down by more than
//! sin(limit).
//!
//! The passes:
//! - the face pass flags every triangle that faces down past the limit, off the bed, and groups
//!   them into regions;
//! - each region is classified: a flat one is a bridge if it is held on two opposite sides and
//!   spans no more than the bridge limit, else a long bridge, a shelf (held on one side) or an
//!   island (held nowhere); one on a hole lying down is a horizontal hole (fine under 3 mm, or as
//!   a teardrop); one on a rounded edge is a downward fillet; the rest are overhangs;
//! - walls thinner than two lines (floors than two layers) and gaps narrower than the
//!   print-in-place gap, by rays cast in and out of the surface;
//! - a slice pass at layer steps, which finds material that starts in mid-air where no face
//!   faces down past the limit: the tip of a cone, a ridge pointing down;
//! - the orientation search re-implements the idea Tweaker-3 published (Schranz, 2016), not its
//!   code: candidate directions from the largest flat faces and the main axes, each scored by its
//!   overhang against its contact with the bed.

use crate::geom::{cross, dot, norm, print_axes, scale, sub, unit, V3};
use crate::mesh::{Grid, Mesh};
use std::collections::HashMap;

/// The limits a body is checked against, from the printer profile (or the form).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limits {
    /// The steepest overhang that prints, from vertical (degrees).
    pub overhang: f64,
    /// The longest flat bridge (mm).
    pub bridge: f64,
    /// The line width and the layer height (mm).
    pub line: f64,
    pub layer: f64,
    /// The thinnest wall that prints solid (mm): two lines.
    pub wall: f64,
    /// Print-in-place gaps: side by side, and one above the other (mm).
    pub gap: f64,
    pub gap_z: f64,
}

impl Limits {
    /// The limits of a printer profile.
    pub fn of(p: &omicore::settings::Printer) -> Limits {
        Limits { overhang: p.overhang, bridge: p.bridge, line: p.line, layer: p.layer, wall: p.min_wall(), gap: p.gap, gap_z: p.gap_z }
    }
}

/// A cylindrical face of the body, as `model.faces` gives it, and what the entry found out about
/// it by asking SolidCraft about points near it.
#[derive(Clone, Debug, PartialEq)]
pub struct Cylinder {
    pub name: String,
    pub origin: V3,
    pub axis: V3,
    pub radius: f64,
    /// Air on the axis' side: a hole, not a boss or a round.
    pub hole: bool,
    /// For a hole: whether its wall runs over the top of its circle, as a round hole's does (a
    /// teardrop's does not). None: not asked.
    pub round_top: Option<bool>,
    /// A fillet's face (SolidCraft names them `blend(...)`).
    pub blend: bool,
}

/// What an OmiPrint calibration piece probes on purpose: its overhangs past the limit, or its
/// bridges past the limit, are what it measures, not problems.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Probe {
    Overhangs,
    Bridges,
    /// The gap card: its coins' gaps, below the print-in-place gap and above it.
    Gaps,
}

/// What the entry knows about a body beyond its mesh.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hints {
    pub cylinders: Vec<Cylinder>,
    pub probe: Option<Probe>,
    /// The profile's material, for a neck's rough strength across its layers.
    pub material: Option<Material>,
}

/// A material's name, its strength along its layers (MPa) and the share of it kept across them,
/// rough ([`omicore::grain::along`], [`omicore::grain::across`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Material {
    pub name: String,
    pub along: f64,
    pub across: f64,
    pub source: &'static str,
}

impl Material {
    /// The printer profile's material, or None for one whose layers bond well (TPU).
    pub fn of(name: &str) -> Option<Material> {
        let (across, source) = omicore::grain::across(name)?;
        Some(Material { name: name.to_string(), along: omicore::grain::along(name)?, across, source })
    }
}

/// Which passes to run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passes {
    pub walls: bool,
    pub slices: bool,
    /// Necks across the layers ([`crate::neck`]), with the slices: off where the body is a piece
    /// being planned rather than a part being checked (Split).
    pub necks: bool,
}

impl Default for Passes {
    fn default() -> Self {
        Passes { walls: true, slices: true, necks: true }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// It needs support, or fails: the part does not print without support.
    Error,
    /// It prints, worse than it could: sagging, weak or rough.
    Warning,
    /// Worth knowing, nothing to fix.
    Info,
}

impl Severity {
    pub fn name(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "info",
        }
    }
}

/// One problem, as the report gives it.
#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    /// overhang, shelf, island, bridge, hanging-hole, hole, fillet, boss, wall, floor, gap,
    /// mid-air, below-bed, probe.
    pub kind: &'static str,
    pub severity: Severity,
    pub what: String,
    /// A point on it, and the box round it (world mm).
    pub at: V3,
    pub lo: V3,
    pub hi: V3,
    /// What was measured, against the limit, in `unit`.
    pub value: f64,
    pub limit: f64,
    pub unit: &'static str,
    /// Its area (mm²): the faces it covers.
    pub area: f64,
    /// What would clear it, best first.
    pub fixes: Vec<String>,
}

/// A body's report: its problems, worst first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Report {
    pub problems: Vec<Problem>,
    /// The weakest neck across the layers ([`crate::neck`]), if any section is one.
    pub neck: Option<crate::neck::Neck>,
    /// The body's height and footprint as it stands (mm).
    pub height: f64,
    pub footprint: [f64; 2],
}

impl Report {
    pub fn errors(&self) -> usize {
        self.problems.iter().filter(|p| p.severity == Severity::Error).count()
    }

    pub fn warnings(&self) -> usize {
        self.problems.iter().filter(|p| p.severity == Severity::Warning).count()
    }

    /// What the body's status is, in words.
    pub fn status(&self) -> &'static str {
        match (self.errors(), self.warnings()) {
            (0, 0) => "prints without support",
            (0, _) => "prints without support, with warnings",
            _ => "needs support",
        }
    }
}

fn round1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0 + 0.0
}

fn round2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0 + 0.0
}

/// The angle a face with outward normal `n` leans from vertical, the body standing with `up` up
/// (degrees): 0 for a wall, 90 for a ceiling, negative for a face that looks up.
pub fn lean(n: V3, up: V3) -> f64 {
    (-dot(n, up)).clamp(-1.0, 1.0).asin().to_degrees()
}

/// A set of triangles: their area, a point among them and the box round them.
struct Patch {
    tris: Vec<usize>,
    area: f64,
    at: V3,
    lo: V3,
    hi: V3,
}

fn patch(mesh: &Mesh, tris: Vec<usize>) -> Patch {
    let mut area = 0.0;
    let mut c = [0.0; 3];
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for &i in &tris {
        let a = mesh.tri_area(i);
        area += a;
        c = crate::geom::add(c, scale(mesh.centroid(i), a));
        for q in mesh.corners(i) {
            for k in 0..3 {
                lo[k] = lo[k].min(q[k]);
                hi[k] = hi[k].max(q[k]);
            }
        }
    }
    let c = if area > 0.0 { scale(c, 1.0 / area) } else { mesh.centroid(tris[0]) };
    // A point on the patch: the centre of its triangle nearest its middle.
    let at = tris.iter().map(|&i| mesh.centroid(i)).min_by(|a, b| norm(sub(*a, c)).total_cmp(&norm(sub(*b, c)))).unwrap_or(c);
    Patch { tris, area, at, lo, hi }
}

/// The triangles of `set` grouped into patches that share edges.
fn patches(mesh: &Mesh, near: &[[Option<usize>; 3]], set: &[usize]) -> Vec<Vec<usize>> {
    let mut member: HashMap<usize, usize> = set.iter().enumerate().map(|(k, &i)| (i, k)).collect();
    let mut out = Vec::new();
    let mut seen = vec![false; set.len()];
    for start in 0..set.len() {
        if seen[start] {
            continue;
        }
        seen[start] = true;
        let mut group = vec![set[start]];
        let mut k = 0;
        while k < group.len() {
            let i = group[k];
            for j in near[i].iter().flatten() {
                if let Some(&m) = member.get(j) {
                    if !seen[m] {
                        seen[m] = true;
                        group.push(*j);
                    }
                }
            }
            k += 1;
        }
        out.push(group);
    }
    member.clear();
    let _ = mesh;
    out
}

/// Round holes this radius and under print lying down as they are (mm): a 3 mm hole's roof sags
/// too little to matter.
pub const ROUND_HOLE: f64 = 1.5;

/// Whether triangle `i` lies on the cylinder through `origin` along the unit `axis`, of `radius`:
/// its corners on the cylinder, its normal square to the axis.
fn on_surface(mesh: &Mesh, i: usize, origin: V3, axis: V3, radius: f64) -> bool {
    let tol = 2e-3 * radius.max(1.0) + 1e-4;
    dot(mesh.normal(i), axis).abs() < 0.35
        && mesh.corners(i).iter().all(|q| {
            let w = sub(*q, origin);
            let radial = sub(w, scale(axis, dot(w, axis)));
            (norm(radial) - radius).abs() <= tol
        })
}

/// Whether triangle `i` lies on cylinder `c`.
fn on_cylinder(mesh: &Mesh, i: usize, c: &Cylinder) -> bool {
    on_surface(mesh, i, c.origin, c.axis, c.radius)
}

/// How far along its axis the cylinder through `origin` along the unit `axis`, of `radius`, runs
/// on the mesh: the least and the most position along the axis, from `origin`, of the corners of
/// the triangles on it. None: no triangle lies on it.
pub fn axial_extent(mesh: &Mesh, origin: V3, axis: V3, radius: f64) -> Option<(f64, f64)> {
    let mut range: Option<(f64, f64)> = None;
    for i in (0..mesh.t.len()).filter(|&i| mesh.tri_area(i) > 1e-12 && on_surface(mesh, i, origin, axis, radius)) {
        for q in mesh.corners(i) {
            let s = dot(sub(q, origin), axis);
            range = Some(range.map_or((s, s), |(a, b)| (a.min(s), b.max(s))));
        }
    }
    range
}

/// The body checked standing with `up` up on a bed at height `bed` along `up` (world mm). `faces_at`
/// answers which of the body's faces each point (on its surface) lies on, as SolidCraft's
/// `inspect.classify_points` does; it tells a fillet's face by its name.
pub fn check(mesh: &Mesh, up: V3, bed: f64, lim: &Limits, hints: &Hints, passes: Passes, faces_at: &mut dyn FnMut(&[V3]) -> Vec<Option<String>>) -> Report {
    check_sampled(mesh, up, bed, lim, hints, passes, SAMPLES, faces_at)
}

/// [`check`], its walls and gaps found from `samples` points of the surface at most (a run checking
/// many bodies shares its fuel out among them).
#[allow(clippy::too_many_arguments)]
pub fn check_sampled(mesh: &Mesh, up: V3, bed: f64, lim: &Limits, hints: &Hints, passes: Passes, samples: usize, faces_at: &mut dyn FnMut(&[V3]) -> Vec<Option<String>>) -> Report {
    let up = unit(up).unwrap_or([0.0, 0.0, 1.0]);
    let height = |q: V3| dot(q, up) - bed;
    let near = mesh.neighbours();
    let s = lim.overhang.to_radians().sin();
    let on_bed = (lim.layer / 2.0).min(0.1);
    let mut problems: Vec<Problem> = Vec::new();
    let (lowest, highest) = mesh.range(up);
    let (u, v) = print_axes(up);
    let (ul, uh) = mesh.range(u);
    let (vl, vh) = mesh.range(v);
    let mut report = Report { height: highest - bed, footprint: [uh - ul, vh - vl], ..Report::default() };

    // ---- below the bed -------------------------------------------------------------------------
    if lowest < bed - 0.05 {
        let deepest = (0..mesh.p.len()).min_by(|a, b| dot(mesh.p[*a], up).total_cmp(&dot(mesh.p[*b], up))).unwrap();
        let q = mesh.p[deepest];
        problems.push(Problem {
            kind: "below-bed",
            severity: Severity::Error,
            what: format!("the body reaches {} mm below the face it stands on", round2(bed - lowest)),
            at: q,
            lo: q,
            hi: q,
            value: round2(bed - lowest),
            limit: 0.0,
            unit: "mm",
            area: 0.0,
            fixes: vec!["mark its lowest flat face as the print face".into(), "let the check find the best way up".into()],
        });
    }

    // ---- the face pass -----------------------------------------------------------------------
    let steep: Vec<usize> = (0..mesh.t.len())
        .filter(|&i| {
            let n = mesh.normal(i);
            dot(n, up) < -s - 1e-9 && mesh.tri_area(i) > 1e-9 && !mesh.corners(i).iter().all(|q| height(*q) <= on_bed)
        })
        .collect();
    // Triangles on the hints' cylinders are judged as holes, bosses or fillets.
    let mut on_cyl: Vec<Vec<usize>> = vec![Vec::new(); hints.cylinders.len()];
    let mut rest = Vec::new();
    for &i in &steep {
        match hints.cylinders.iter().position(|c| on_cylinder(mesh, i, c)) {
            Some(k) => on_cyl[k].push(i),
            None => rest.push(i),
        }
    }
    let worst = |tris: &[usize]| tris.iter().map(|&i| lean(mesh.normal(i), up)).fold(0.0f64, f64::max);
    let span_up = |p: &Patch| dot(p.hi, up).max(dot(p.lo, up)) - dot(p.hi, up).min(dot(p.lo, up));
    for (c, tris) in hints.cylinders.iter().zip(on_cyl) {
        if tris.is_empty() {
            continue;
        }
        let pa = patch(mesh, tris);
        let tilt = dot(c.axis, up).abs().clamp(-1.0, 1.0).acos().to_degrees();
        let d = round2(2.0 * c.radius);
        if c.hole {
            // Round holes under about 3 mm print as they are; a teardrop's roof is within the limit.
            if c.radius <= ROUND_HOLE + 1e-6 || c.round_top == Some(false) {
                continue;
            }
            let severity = if 2.0 * c.radius <= lim.bridge + 1e-9 { Severity::Warning } else { Severity::Error };
            problems.push(Problem {
                kind: "hole",
                severity,
                what: format!("a round hole Ø{d} lying {}° from upright: its roof leans {}° from vertical", round1(tilt), round1(worst(&pa.tris))),
                at: pa.at,
                lo: pa.lo,
                hi: pa.hi,
                value: round1(worst(&pa.tris)),
                limit: round1(lim.overhang),
                unit: "°",
                area: round2(pa.area),
                fixes: vec![
                    "teardrop this hole: its point up, the flat at the top 0.83 × its radius wide (Fastener draws holes this way in a wall)".into(),
                    "turn the part so that the hole stands upright".into(),
                    format!("or keep it round under 3 mm: Ø{d} is more"),
                ],
            });
        } else {
            let layers = span_up(&pa) / lim.layer;
            let severity = if layers <= 2.0 + 1e-9 { Severity::Warning } else { Severity::Error };
            let (kind, what, fixes) = if c.blend {
                (
                    "fillet",
                    format!("a fillet of radius {} faces down: its underside leans {}° from vertical", round2(c.radius), round1(worst(&pa.tris))),
                    vec!["chamfer this edge at 45° instead of rounding it".into(), "turn the part so that the round faces up or sideways".into()],
                )
            } else {
                (
                    "boss",
                    format!("a round boss Ø{d} lies {}° from upright: its underside leans {}° from vertical", round1(tilt), round1(worst(&pa.tris))),
                    vec![
                        format!("give it a flat underside, {} mm below its axis (a D profile)", round2(c.radius * lim.overhang.to_radians().sin())),
                        "turn the part so that the boss stands upright".into(),
                    ],
                )
            };
            problems.push(Problem { kind, severity, what, at: pa.at, lo: pa.lo, hi: pa.hi, value: round1(worst(&pa.tris)), limit: round1(lim.overhang), unit: "°", area: round2(pa.area), fixes });
        }
    }
    // The other regions: flat ceilings are bridges, shelves or islands; the rest overhang. A
    // curved one may be a fillet: SolidCraft names the face a point of it is on.
    // A flat ceiling that steep triangles going down from all its edges join to the faces round
    // it is a ceiling of its own, the triangles a region of their own: the top of a 45° cone cut
    // into facets, some of which lean past the limit, round a flat roof (OmiChassis' shock cap at
    // 1/8) is a bridge held by the cone, and the cone is judged by its own lean. A ceiling held by
    // a real overhang is still held, as the overhang hangs from it, and the overhang is found on
    // its own. The flat bottom of a round underside, a fillet's or a ball's, which the faces round
    // it rise from, stays in its region. Where the ring leans past the limit, what of it the layer
    // under the roof reaches past the limit's lean is bridged with the roof: its reach, added to the
    // bridge's spans where they end on it.
    let flat_cos = (3.0f64).to_radians().cos();
    let past_limit = |i: usize| dot(mesh.normal(i), up) < -s - 1e-9;
    let flat_tri = |i: usize| dot(mesh.normal(i), up) <= -flat_cos;
    let (groups, rings): (Vec<Patch>, Vec<f64>) = patches(mesh, &near, &rest)
        .into_iter()
        .flat_map(|g| {
            let (flat, other): (Vec<usize>, Vec<usize>) = g.iter().partition(|&&i| flat_tri(i));
            if flat.is_empty() || other.is_empty() {
                return vec![(g, 0.0)];
            }
            let steep: std::collections::HashSet<usize> = other.iter().copied().collect();
            let (mut own, mut rest_of): (Vec<(Vec<usize>, f64)>, Vec<usize>) = (Vec::new(), other);
            for c in patches(mesh, &near, &flat) {
                let z = dot(mesh.p[mesh.t[c[0]][0] as usize], up);
                let hung = c.iter().all(|&i| {
                    (0..3).all(|k| match near[i][k] {
                        Some(j) if steep.contains(&j) => {
                            let (a, b) = (mesh.t[i][k], mesh.t[i][(k + 1) % 3]);
                            mesh.t[j].iter().any(|&m| m != a && m != b && dot(mesh.p[m as usize], up) < z - 1e-6)
                        }
                        _ => true,
                    })
                });
                if hung {
                    let reach = ring_reach(mesh, &near, &c, &steep, &past_limit, up, z, lim);
                    own.push((c, reach));
                } else {
                    rest_of.extend(c);
                }
            }
            if own.is_empty() {
                return vec![(g, 0.0)];
            }
            own.extend(patches(mesh, &near, &rest_of).into_iter().map(|r| (r, 0.0)));
            own
        })
        .map(|(g, reach)| (patch(mesh, g), reach))
        .unzip();
    let curved: Vec<usize> = (0..groups.len()).filter(|&k| groups[k].tris.iter().any(|&i| dot(mesh.normal(i), up) > -flat_cos)).filter(|&k| {
        let n0 = mesh.normal(groups[k].tris[0]);
        groups[k].tris.iter().any(|&i| dot(mesh.normal(i), n0) < (2.0f64).to_radians().cos())
    }).collect();
    let probes: Vec<V3> = curved.iter().map(|&k| probe_point(mesh, &groups[k].tris)).collect();
    let names = if probes.is_empty() { Vec::new() } else { faces_at(&probes) };
    let blend_of: HashMap<usize, bool> = curved.iter().zip(names.iter().chain(std::iter::repeat(&None))).map(|(&k, n)| (k, n.as_deref().is_some_and(|n| n.contains("blend")))).collect();
    let is_flat = |g: &Patch| g.tris.iter().all(|&i| dot(mesh.normal(i), up) <= -flat_cos);
    let ceilings: Vec<Ceiling> = groups.iter().filter(|g| is_flat(g)).map(|g| Ceiling::of(mesh, g, up)).collect();
    for (k, g) in groups.iter().enumerate() {
        if is_flat(g) {
            problems.extend(bridge(mesh, &near, g, up, bed, lim, &ceilings, rings[k]));
            continue;
        }
        let angle = worst(&g.tris);
        if blend_of.get(&k).copied().unwrap_or(false) {
            let layers = span_up(g) / lim.layer;
            problems.push(Problem {
                kind: "fillet",
                severity: if layers <= 2.0 + 1e-9 { Severity::Warning } else { Severity::Error },
                what: format!("a fillet faces down: its underside leans {}° from vertical", round1(angle)),
                at: g.at,
                lo: g.lo,
                hi: g.hi,
                value: round1(angle),
                limit: round1(lim.overhang),
                unit: "°",
                area: round2(g.area),
                fixes: vec!["chamfer this edge at 45° instead of rounding it".into(), "turn the part so that the round faces up or sideways".into()],
            });
            continue;
        }
        // A cone cut into small facets, such as a hole's 45° chamfer, has facets either side of its
        // true lean: a region is judged by its own lean, read with the facets round it.
        if own_lean(mesh, &near, &g.tris, up) <= lim.overhang + 1e-9 {
            continue;
        }
        // A strip of overhang reaching no more than two lines out from the wall it hangs from,
        // such as a printed thread's flank, prints because it is small: rough, not fallen.
        let area: f64 = g.tris.iter().map(|&i| mesh.tri_area(i)).sum();
        let mean = g.tris.iter().map(|&i| mesh.tri_area(i) * lean(mesh.normal(i), up)).sum::<f64>() / area.max(1e-12);
        let reach = strip_width(mesh, &near, &g.tris) * mean.to_radians().sin();
        let small = reach <= 2.0 * lim.line + 1e-9;
        let z = round1(dot(g.lo, up).min(dot(g.hi, up)) - bed);
        problems.push(Problem {
            kind: "overhang",
            severity: if small { Severity::Warning } else { Severity::Error },
            what: if small {
                format!("a small overhang leans {}° from vertical, reaching {} mm out: it prints because it is small, a little rough", round1(angle), round2(reach))
            } else {
                format!("a face leans {}° from vertical, past the {}° limit", round1(angle), round1(lim.overhang))
            },
            at: g.at,
            lo: g.lo,
            hi: g.hi,
            value: round1(angle),
            limit: round1(lim.overhang),
            unit: "°",
            area: round2(g.area),
            fixes: vec![
                format!("make it lean no more than {}° from vertical: a 45° chamfer or gusset under it", round1(lim.overhang.min(45.0))),
                "turn the part (the orientation search ranks the ways it could stand)".into(),
                format!("split the part at {z} mm above the bed, so that this face starts a piece of its own"),
            ],
        });
    }

    // ---- walls and gaps -------------------------------------------------------------------------
    if passes.walls {
        problems.extend(walls_and_gaps(mesh, up, lim, samples));
    }

    // ---- the slice pass -------------------------------------------------------------------------
    if passes.slices {
        let found = slices(mesh, up, bed, lim);
        let step = slice_step(mesh, up, bed, lim);
        for p in found {
            // A region the face pass found facing down where it starts explains it.
            let explained = problems.iter().any(|q| explains(q, &p, up, step));
            if !explained {
                problems.push(p);
            }
        }
    }

    // ---- necks across the layers ----------------------------------------------------------------
    if passes.slices && passes.necks && hints.probe.is_none() {
        // Its share of the slices, as of the points: a run of many bodies shares its fuel.
        let most = (crate::neck::MOST_SLICES as usize * samples / SAMPLES).clamp(24, crate::neck::MOST_SLICES as usize);
        let found = crate::neck::necks(mesh, up, bed, lim.layer, lim.line, most);
        let warns = crate::neck::warning(&found);
        if let Some(n) = warns {
            problems.push(neck_problem(n, hints.material.as_ref()));
        }
        // The neck the reply gives is the one it warns of, if it warns.
        report.neck = warns.or(crate::neck::weakest(&found)).cloned();
    }

    // ---- calibration pieces ---------------------------------------------------------------------
    if let Some(probe) = hints.probe {
        for p in problems.iter_mut() {
            let probed = match probe {
                Probe::Overhangs => p.kind == "overhang",
                Probe::Bridges => p.kind == "bridge",
                Probe::Gaps => p.kind == "gap",
            };
            if probed {
                p.kind = "probe";
                p.severity = Severity::Info;
                p.what = format!("{}: what this test piece measures", p.what);
                p.fixes = vec!["print it: the steepest overhang, or the longest bridge, that prints clean is your limit".into()];
            }
        }
    }
    problems.sort_by(|a, b| a.severity.cmp(&b.severity).then(b.area.total_cmp(&a.area)));
    report.problems = problems;
    report
}

/// The lean of a region of steep triangles `tris` read as the surface they cut: the mean of their
/// leans and of the triangles round them on the same smooth surface (across each of their edges,
/// turning less than 25° and facing down), each triangle counted once, whatever its area. A facet
/// of a cone cut into facets that leans past the cone's own lean lies between facets that lean less,
/// so it is read near the cone's lean; a steep strip is read near its own, however small its share
/// of the surface it lies on.
fn own_lean(mesh: &Mesh, near: &[[Option<usize>; 3]], tris: &[usize], up: V3) -> f64 {
    let smooth = (25.0f64).to_radians().cos();
    let mut counted: std::collections::HashSet<usize> = tris.iter().copied().collect();
    let mut sum: f64 = tris.iter().map(|&i| lean(mesh.normal(i), up)).sum();
    for &i in tris {
        let n = mesh.normal(i);
        for j in near[i].iter().flatten().copied() {
            let m = mesh.normal(j);
            if dot(m, n) > smooth && dot(m, up) < 0.0 && mesh.tri_area(j) > 1e-9 && counted.insert(j) {
                sum += lean(m, up);
            }
        }
    }
    sum / counted.len().max(1) as f64
}

/// The runs of free edges on a ceiling's boundary (`next`: each corner's next one, and whether the
/// edge to it is held) from a held edge to a held edge that are straight to within `bow` (the line
/// printed along one covers that), or one gentle curve: each run's edges, its ends and its length.
fn carried_runs(mesh: &Mesh, next: &HashMap<u32, (u32, bool)>, bow: f64) -> Vec<(Vec<(V3, V3)>, V3, V3, f64)> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for &start in next.keys() {
        if seen.contains(&start) {
            continue;
        }
        // The loop through `start`, edge by edge.
        let mut lp: Vec<(u32, u32, bool)> = Vec::new();
        let mut k = start;
        for _ in 0..next.len() + 1 {
            seen.insert(k);
            let Some(&(m, held)) = next.get(&k) else { break };
            lp.push((k, m, held));
            k = m;
            if k == start {
                break;
            }
        }
        if k != start {
            continue;
        }
        // From a held edge, so that each run of free ones lies between two held ones.
        let Some(first) = lp.iter().position(|e| e.2) else { continue };
        lp.rotate_left(first);
        let mut i = 0;
        while i < lp.len() {
            if lp[i].2 {
                i += 1;
                continue;
            }
            let from = i;
            while i < lp.len() && !lp[i].2 {
                i += 1;
            }
            let run = &lp[from..i];
            let (a, b) = (mesh.p[run[0].0 as usize], mesh.p[run[run.len() - 1].1 as usize]);
            let length = norm(sub(b, a));
            let straight = length > 1e-9 && run.iter().all(|e| to_segment(mesh.p[e.1 as usize], a, b) <= bow + 1e-9);
            if straight || smooth(mesh, run) {
                out.push((run.iter().map(|e| (mesh.p[e.0 as usize], mesh.p[e.1 as usize])).collect(), a, b, length));
            }
        }
    }
    out
}

/// Whether a run of edges is one gentle curve, an arc anchored at both ends that its printed line
/// spans as a bridge (where a hole cuts across the end of a ceiling): no corner sharper than 35°,
/// and no more than 90° of turning in all. A U, such as a shelf's three free sides, has corners.
fn smooth(mesh: &Mesh, run: &[(u32, u32, bool)]) -> bool {
    let mut total = 0.0;
    for pair in run.windows(2) {
        let d1 = sub(mesh.p[pair[0].1 as usize], mesh.p[pair[0].0 as usize]);
        let d2 = sub(mesh.p[pair[1].1 as usize], mesh.p[pair[1].0 as usize]);
        let (n1, n2) = (norm(d1), norm(d2));
        if n1 < 1e-12 || n2 < 1e-12 {
            continue;
        }
        let turn = (dot(d1, d2) / (n1 * n2)).clamp(-1.0, 1.0).acos().to_degrees();
        if turn > 35.0 {
            return false;
        }
        total += turn;
    }
    total <= 90.0
}

/// Whether every point of a ceiling's free edges lies within `reach` of a held one: a sliver
/// along its held edges (between a hole and the bridge layer round it), which the lines printed on
/// those edges cover.
fn narrow(edges: &[(V3, V3, bool)], reach: f64) -> bool {
    let held: Vec<(V3, V3)> = edges.iter().filter(|e| e.2).map(|e| (e.0, e.1)).collect();
    !held.is_empty()
        && edges.iter().filter(|e| !e.2).all(|(a, b, _)| {
            let pieces = (norm(sub(*b, *a)) / 0.5).ceil().max(1.0) as usize;
            (0..=pieces).all(|k| {
                let q = crate::geom::add(*a, scale(sub(*b, *a), k as f64 / pieces as f64));
                held.iter().any(|(p, r)| to_segment(q, *p, *r) <= reach + 1e-9)
            })
        })
}

/// How wide a patch is, for a strip: twice its area over its boundary's length.
fn strip_width(mesh: &Mesh, near: &[[Option<usize>; 3]], tris: &[usize]) -> f64 {
    let inside: std::collections::HashSet<usize> = tris.iter().copied().collect();
    let mut boundary = 0.0;
    for &i in tris {
        let t = mesh.t[i];
        for k in 0..3 {
            if !near[i][k].is_some_and(|j| inside.contains(&j)) {
                boundary += norm(sub(mesh.p[t[(k + 1) % 3] as usize], mesh.p[t[k] as usize]));
            }
        }
    }
    let area: f64 = tris.iter().map(|&i| mesh.tri_area(i)).sum();
    if boundary > 0.0 { 2.0 * area / boundary } else { f64::INFINITY }
}

/// How far `q` is from the segment `a`–`b`.
fn to_segment(q: V3, a: V3, b: V3) -> f64 {
    let ab = sub(b, a);
    let len2 = dot(ab, ab);
    let s = if len2 > 0.0 { (dot(sub(q, a), ab) / len2).clamp(0.0, 1.0) } else { 0.0 };
    norm(sub(q, crate::geom::add(a, scale(ab, s))))
}

/// A corner of the patch that lies inside it (all its triangles in the patch), so that the face it
/// is on is the patch's: the corner most of the patch's triangles share.
fn probe_point(mesh: &Mesh, tris: &[usize]) -> V3 {
    let mut count: HashMap<u32, usize> = HashMap::new();
    for &i in tris {
        for k in mesh.t[i] {
            *count.entry(k).or_default() += 1;
        }
    }
    let best = count.into_iter().max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0))).map(|(k, _)| k).unwrap_or(mesh.t[tris[0]][0]);
    mesh.p[best as usize]
}

/// A flat ceiling, as [`bridge`] reads the others: its height along up, and its triangles laid
/// flat in the print axes, `u` and `v`, with the box round them.
struct Ceiling {
    z: f64,
    flat: Vec<[[f64; 2]; 3]>,
    lo: [f64; 2],
    hi: [f64; 2],
}

impl Ceiling {
    fn of(mesh: &Mesh, g: &Patch, up: V3) -> Ceiling {
        let (u, v) = print_axes(up);
        let flat: Vec<[[f64; 2]; 3]> = g.tris.iter().map(|&i| mesh.corners(i).map(|q| [dot(q, u), dot(q, v)])).collect();
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for q in flat.iter().flatten() {
            for k in 0..2 {
                lo[k] = lo[k].min(q[k]);
                hi[k] = hi[k].max(q[k]);
            }
        }
        Ceiling { z: dot(mesh.p[mesh.t[g.tris[0]][0] as usize], up), flat, lo, hi }
    }

    /// Whether the point `p`, laid flat in the print axes, is on it or within `d` of it.
    fn reaches(&self, p: [f64; 2], d: f64) -> bool {
        if (0..2).any(|k| p[k] < self.lo[k] - d || p[k] > self.hi[k] + d) {
            return false;
        }
        self.flat.iter().any(|t| {
            let side = |a: [f64; 2], b: [f64; 2]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
            let s = [side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0])];
            s.iter().all(|&x| x >= 0.0) || s.iter().all(|&x| x <= 0.0) || (0..3).any(|k| crate::mesh::to_segment(p, t[k], t[(k + 1) % 3]) <= d)
        })
    }
}

/// How far the ring of triangles leaning past the limit round a flat ceiling `c` (at `z`), among
/// `ring` and joined to it through them, reaches past the limit's lean within the layer under the
/// ceiling: of each point of it a layer or less below, its distance out from the ceiling's outline
/// less its drop times the tangent of the limit. That much of it prints in the roof's layer with
/// nothing under it, a bridge with the roof. 0 for a ring within the limit.
#[allow(clippy::too_many_arguments)]
fn ring_reach(mesh: &Mesh, near: &[[Option<usize>; 3]], c: &[usize], ring: &std::collections::HashSet<usize>, past_limit: &dyn Fn(usize) -> bool, up: V3, z: f64, lim: &Limits) -> f64 {
    let inside: std::collections::HashSet<usize> = c.iter().copied().collect();
    let (u, v) = print_axes(up);
    let flat = |q: V3| [dot(q, u), dot(q, v)];
    // The ceiling's outline, and the ring triangles across it.
    let mut outline: Vec<([f64; 2], [f64; 2])> = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    for &i in c {
        for k in 0..3 {
            match near[i][k] {
                Some(j) if inside.contains(&j) => {}
                across => {
                    let (a, b) = (mesh.p[mesh.t[i][k] as usize], mesh.p[mesh.t[i][(k + 1) % 3] as usize]);
                    outline.push((flat(a), flat(b)));
                    if let Some(j) = across.filter(|&j| ring.contains(&j) && past_limit(j)) {
                        stack.push(j);
                    }
                }
            }
        }
    }
    let out_from = |q: [f64; 2]| {
        outline.iter().map(|(a, b)| {
            let d = [b[0] - a[0], b[1] - a[1]];
            let l2 = d[0] * d[0] + d[1] * d[1];
            let t = if l2 > 0.0 { (((q[0] - a[0]) * d[0] + (q[1] - a[1]) * d[1]) / l2).clamp(0.0, 1.0) } else { 0.0 };
            ((q[0] - a[0] - t * d[0]).powi(2) + (q[1] - a[1] - t * d[1]).powi(2)).sqrt()
        }).fold(f64::INFINITY, f64::min)
    };
    let tan = lim.overhang.to_radians().tan();
    let mut seen: std::collections::HashSet<usize> = stack.iter().copied().collect();
    let mut most = 0.0f64;
    while let Some(i) = stack.pop() {
        let q = mesh.corners(i);
        let drop = q.map(|q| z - dot(q, up));
        if drop.iter().all(|&d| d > lim.layer) {
            continue;
        }
        // Its corners a layer or less below, and where its edges cross a layer below.
        for k in 0..3 {
            let (a, b) = (k, (k + 1) % 3);
            if drop[a] <= lim.layer {
                most = most.max(out_from(flat(q[a])) - drop[a].max(0.0) * tan);
            }
            if (drop[a] > lim.layer) != (drop[b] > lim.layer) {
                let t = (lim.layer - drop[a]) / (drop[b] - drop[a]);
                let p = crate::geom::add(q[a], scale(sub(q[b], q[a]), t));
                most = most.max(out_from(flat(p)) - lim.layer * tan);
            }
        }
        for j in near[i].iter().flatten() {
            if ring.contains(j) && past_limit(*j) && seen.insert(*j) {
                stack.push(*j);
            }
        }
    }
    most.max(0.0)
}

/// A flat ceiling: a bridge when held on two opposite sides and short enough, else a long
/// bridge, a shelf (held on one side), a hole hanging over a void, or an island. `ceilings` are
/// all the body's: the one a layer over a bridge layer's slot is how the layer is known. `ring`:
/// how far the ring round it that leans past the limit reaches past it within its layer
/// ([`ring_reach`]), added to each span where it ends on that ring.
#[allow(clippy::too_many_arguments)]
fn bridge(mesh: &Mesh, near: &[[Option<usize>; 3]], g: &Patch, up: V3, bed: f64, lim: &Limits, ceilings: &[Ceiling], ring: f64) -> Option<Problem> {
    let inside: std::collections::HashSet<usize> = g.tris.iter().copied().collect();
    let z = dot(mesh.p[mesh.t[g.tris[0]][0] as usize], up);
    // The boundary's edges, each held (the face across goes down from it) or free.
    let mut edges: Vec<(V3, V3, bool)> = Vec::new();
    let mut ringed: Vec<bool> = Vec::new();
    let s = lim.overhang.to_radians().sin();
    let mut next: HashMap<u32, (u32, bool)> = HashMap::new();
    for &i in &g.tris {
        let t = mesh.t[i];
        for k in 0..3 {
            let across = near[i][k];
            if across.is_some_and(|j| inside.contains(&j)) {
                continue;
            }
            let (a, b) = (t[k], t[(k + 1) % 3]);
            let held = across.is_some_and(|j| mesh.t[j].iter().any(|&m| m != a && m != b && dot(mesh.p[m as usize], up) < z - 1e-6));
            edges.push((mesh.p[a as usize], mesh.p[b as usize], held));
            ringed.push(held && ring > 0.0 && across.is_some_and(|j| dot(mesh.normal(j), up) < -s - 1e-9));
            next.insert(a, (b, held));
        }
    }
    let held_length: f64 = edges.iter().filter(|e| e.2).map(|e| norm(sub(e.1, e.0))).sum();
    let (u, v) = print_axes(up);
    // A free run of the boundary that is one straight line from a held edge to a held edge, no
    // longer than twice the longest bridge, is a bridge of its own: the perimeter over it is held
    // at both ends, and it carries the ceiling beside it, as across a bridge layer's slot or a nut
    // slot's mouth. Such edges count as held below. So does a longer one that the next layer
    // bridges across, a ceiling one layer up beside it: the edge of the first of a hanging hole's
    // bridge layers, which span the void from rim to rim whatever its width (the plan, 5.1, has
    // them for every pocket and seat over a void), and sag only where it is wider than the printer
    // bridges: past twice the limit, a warning.
    // The next layer up bridges across from a run where it reaches one of the run's points, a line
    // apart between its ends, to within a line.
    let next_layer_over = |a: V3, b: V3, length: f64| {
        let steps = ((length / lim.line).ceil() as usize).clamp(2, 400);
        (1..steps).any(|k| {
            let q = crate::geom::add(a, scale(sub(b, a), k as f64 / steps as f64));
            let p = [dot(q, u), dot(q, v)];
            ceilings.iter().any(|c| (c.z - z - lim.layer).abs() <= 0.5 * lim.layer && c.reaches(p, lim.line))
        })
    };
    let mut layered = 0.0f64;
    let carried: Vec<(V3, V3)> = carried_runs(mesh, &next, lim.line)
        .into_iter()
        .filter(|(_, a, b, length)| {
            if *length <= 2.0 * lim.bridge + 1e-6 {
                return true;
            }
            let bridged = next_layer_over(*a, *b, *length);
            if bridged {
                layered = layered.max(*length);
            }
            bridged
        })
        .flat_map(|(run, ..)| run)
        .collect();
    let edges: Vec<(V3, V3, bool)> = edges.into_iter().map(|(a, b, h)| (a, b, h || carried.iter().any(|(p, q)| norm(sub(*p, a)) < 1e-9 && norm(sub(*q, b)) < 1e-9))).collect();
    let at = g.at;
    let height = round1(z - bed);
    // Chords across the ceiling in each direction: every one must end on held edges at both ends.
    // The directions: every 15°, and along the boundary's longest edges, which a bridge layer's
    // lines run along whatever way its frame is turned.
    let mut ways: Vec<f64> = (0..12).map(|k| (k as f64 * 15.0).to_radians()).collect();
    let mut longest_edges: Vec<&(V3, V3, bool)> = edges.iter().collect();
    longest_edges.sort_by(|a, b| norm(sub(b.1, b.0)).total_cmp(&norm(sub(a.1, a.0))));
    for (a, b, _) in longest_edges.into_iter().take(8) {
        let e = sub(*b, *a);
        ways.push(dot(e, v).atan2(dot(e, u)));
    }
    let mut best: Option<f64> = None;
    for th in ways {
        let d = crate::geom::add(scale(u, th.cos()), scale(v, th.sin()));
        let w = crate::geom::add(scale(u, -th.sin()), scale(v, th.cos()));
        let flat: Vec<([f64; 2], [f64; 2], bool, f64)> = edges.iter().zip(&ringed).map(|((a, b, h), r)| ([dot(*a, d), dot(*a, w)], [dot(*b, d), dot(*b, w)], *h, if *r { ring } else { 0.0 })).collect();
        let (ylo, yhi) = flat.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), (a, b, ..)| (lo.min(a[1]).min(b[1]), hi.max(a[1]).max(b[1])));
        let lines = ((yhi - ylo) / 0.25).ceil().clamp(4.0, 200.0) as usize;
        let mut longest = 0.0f64;
        let mut ok = true;
        for j in 0..lines {
            let y = ylo + (yhi - ylo) * (j as f64 + 0.5) / lines as f64;
            let mut hits: Vec<(f64, bool, f64)> = flat
                .iter()
                .filter(|(a, b, ..)| (a[1] > y) != (b[1] > y))
                .map(|(a, b, h, r)| (a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]), *h, *r))
                .collect();
            hits.sort_by(|a, b| a.0.total_cmp(&b.0));
            for pair in hits.chunks(2) {
                if pair.len() < 2 {
                    continue;
                }
                if !(pair[0].1 && pair[1].1) {
                    ok = false;
                    break;
                }
                longest = longest.max(pair[1].0 - pair[0].0 + pair[0].2 + pair[1].2);
            }
            if !ok {
                break;
            }
        }
        if ok && best.is_none_or(|b| longest < b) {
            best = Some(longest);
        }
    }
    let fixes_long = |span: f64| {
        vec![
            format!("put a rib under it, or give it a pointed 45° roof, so that no span is over {} mm", round1(lim.bridge)),
            "turn the part so that this face stands up".into(),
            format!("split the part at {height} mm above the bed (a span of {} mm sags)", round1(span)),
        ]
    };
    // The first of the bridge layers over a void wider than twice the limit: it prints, sagging.
    let sags = (layered > 2.0 * lim.bridge + 1e-6).then(|| Problem {
        kind: "bridge",
        severity: Severity::Warning,
        what: format!("the first of the bridge layers over a void spans {} mm, past twice the {} mm limit: it sags on a printer that bridges no further", round1(layered), round1(lim.bridge)),
        at,
        lo: g.lo,
        hi: g.hi,
        value: round1(layered),
        limit: round1(lim.bridge),
        unit: "mm",
        area: round2(g.area),
        fixes: vec![
            "print the bridge ladder (Printer > Test pieces) and set the longest bridge your printer makes".into(),
            "make the void narrower, so that its first bridges are shorter".into(),
            "turn the part so that the void opens upwards".into(),
        ],
    });
    match best {
        Some(span) if span <= lim.bridge + 1e-6 => sags,
        None if narrow(&edges, lim.line) => sags,
        Some(span) => Some(Problem {
            kind: "bridge",
            severity: if span <= 2.0 * lim.bridge + 1e-6 { Severity::Warning } else { Severity::Error },
            what: format!("a flat bridge spans {} mm, past the {} mm limit", round1(span), round1(lim.bridge)),
            at,
            lo: g.lo,
            hi: g.hi,
            value: round1(span),
            limit: round1(lim.bridge),
            unit: "mm",
            area: round2(g.area),
            fixes: fixes_long(span),
        }),
        None => {
            // A ceiling held all round its outside with a free hole in it: a hole hanging over a
            // void, such as a counterbore that opens on the bed.
            // Each loop of the boundary: its area (signed), whether all of it is held, its points.
            let mut loops: Vec<(f64, bool, Vec<V3>)> = Vec::new();
            let mut seen = std::collections::HashSet::new();
            for &start in next.keys() {
                if seen.contains(&start) {
                    continue;
                }
                let (mut k, mut area, mut all_held, mut points) = (start, 0.0, true, Vec::new());
                for _ in 0..next.len() + 1 {
                    seen.insert(k);
                    let Some(&(m, held)) = next.get(&k) else { break };
                    let (a, b) = (mesh.p[k as usize], mesh.p[m as usize]);
                    area += dot(a, u) * dot(b, v) - dot(b, u) * dot(a, v);
                    all_held &= held;
                    points.push(a);
                    k = m;
                    if k == start {
                        break;
                    }
                }
                // A ceiling's triangles run clockwise seen from above: its outside, and its holes
                // the other way.
                loops.push((area / 2.0, all_held, points));
            }
            let outer_held = loops.iter().filter(|l| l.0 < 0.0).all(|l| l.1);
            let holes: Vec<&Vec<V3>> = loops.iter().filter(|l| l.0 > 0.0).map(|l| &l.2).collect();
            let holes_free = !holes.is_empty() && loops.iter().filter(|l| l.0 > 0.0).all(|l| !l.1);
            if outer_held && holes_free {
                // Bridge layers carry the hole (Fastener draws them over a pocket that opens on the
                // bed): the last one's opening is a square round the hole, so the hole's edge is
                // never further from a held edge than (1 - 1/√2) × its radius. Over a pocket left
                // open, a counterbore's, the step is twice that and more.
                let held_edges: Vec<(V3, V3)> = edges.iter().filter(|e| e.2).map(|e| (e.0, e.1)).collect();
                let carried = holes.iter().all(|points| {
                    let c = scale(points.iter().fold([0.0; 3], |s, q| crate::geom::add(s, *q)), 1.0 / points.len().max(1) as f64);
                    let r = points.iter().map(|q| norm(sub(*q, c))).sum::<f64>() / points.len().max(1) as f64;
                    let step = points.iter().map(|q| held_edges.iter().map(|(a, b)| to_segment(*q, *a, *b)).fold(f64::INFINITY, f64::min)).fold(0.0f64, f64::max);
                    step <= (2.0 * lim.line).max(0.3 * r) + 1e-6
                });
                if carried {
                    return None;
                }
                return Some(Problem {
                    kind: "hanging-hole",
                    severity: Severity::Error,
                    what: "a hole goes on up over a pocket that opens downwards: its edge hangs in the air".into(),
                    at,
                    lo: g.lo,
                    hi: g.hi,
                    value: height,
                    limit: 0.0,
                    unit: "mm",
                    area: round2(g.area),
                    fixes: vec![
                        "add bridge layers over the pocket (Fastener: Over a pocket that opens downwards: Bridge layers)".into(),
                        "or one sacrificial layer to drill out".into(),
                        "turn the part so that the pocket opens upwards".into(),
                    ],
                });
            }
            if held_length > 1e-6 {
                Some(Problem {
                    kind: "shelf",
                    severity: Severity::Error,
                    what: format!("a flat face {height} mm above the bed is held on one side only: it starts in the air"),
                    at,
                    lo: g.lo,
                    hi: g.hi,
                    value: height,
                    limit: 0.0,
                    unit: "mm",
                    area: round2(g.area),
                    fixes: vec![
                        "put a 45° gusset or chamfer under it".into(),
                        "turn the part (the orientation search ranks the ways it could stand)".into(),
                        format!("split the part at {height} mm above the bed, so that it starts a piece of its own on the bed"),
                    ],
                })
            } else {
                Some(Problem {
                    kind: "island",
                    severity: Severity::Error,
                    what: format!("a flat face {height} mm above the bed is held by nothing: it starts in mid-air"),
                    at,
                    lo: g.lo,
                    hi: g.hi,
                    value: height,
                    limit: 0.0,
                    unit: "mm",
                    area: round2(g.area),
                    fixes: vec![
                        "turn the part so that it starts on the bed".into(),
                        format!("split the part at {height} mm above the bed"),
                        "join it to the part below with a 45° support of its own".into(),
                    ],
                })
            }
        }
    }
}

/// Faces closer than this (mm) leave neither a gap nor a wall between them: they meet. Two faces
/// closing in to an inside corner do (a thread's flank and an end chamfer), where a ray out of one
/// meets the other across the corner at no distance; so do the two sides of a knife edge (where an
/// end chamfer grazes a thread's flank), a ray into the body from beside the edge meeting the other
/// side at once. A hundredth of a millimetre, a twentieth of a layer: far under any print-in-place
/// gap or printed line. A wall that only tapers to an edge is still found where it is thicker.
pub const NEAR_ZERO: f64 = 0.01;

/// A gap smaller in area than this (mm²) is a speck, under any line a printer lays: none to fuse.
pub const SPECK: f64 = 0.01;

/// The most points of a body's surface the walls-and-gaps pass casts from, two rays each, in and
/// out, unless told fewer: every triangle's middle, and on the longest triangles three more, halfway
/// from the middle to each corner, so that a thin part of a long one is found too. A mesh of more
/// triangles than points has its longest quarter's middles, and every so many of the rest.
pub const SAMPLES: usize = 12_000;

/// The sides of a wall that narrows: faces whose normals are more than this apart (degrees), as a
/// gear tooth's flanks are (130 to 160° on a 64P spur), close in on each other.
const NARROWING: f64 = 110.0;

/// How far short of where its sides would meet a narrowing wall must end (mm) to end in a face of
/// its own, a tooth's tip land, and not in an edge.
const BLUNT: f64 = 0.1;

/// Walls thinner than two lines (floors and roofs than two layers) and gaps narrower than the
/// print-in-place gap, by rays cast from the surface into the body and out of it.
///
/// A wall, a floor or a gap is between faces that look nearly opposite ways, within 25°. Where a
/// wall's sides close in on each other at a sharper angle (normals more than [`NARROWING`] apart),
/// as a gear tooth's flanks do, it is thin where it is narrower than its limit, if it ends in a face
/// of its own, a land, short of where its sides would meet: a ray along the wall's middle meets it
/// that far before ([`BLUNT`]). One that comes to an edge (a 45° chamfer and the bed face, a coin
/// hole's rim, a sharp corner) narrows to nothing there, and prints layer by layer as it is.
///
/// A wall is thin both ways: a ray back from the other side, along that side's own normal, meets
/// the first side again within twice the limit. A ray from a face across a corner of the body to a
/// face beside it (a thread's flank by its root, to the end face of a worm) measures no wall: the
/// body goes on beside the ray, and the ray back runs on through it.
fn walls_and_gaps(mesh: &Mesh, up: V3, lim: &Limits, samples: usize) -> Vec<Problem> {
    let grid = Grid::new(mesh);
    let reach = (2.0 * lim.layer).max(lim.wall).max(lim.gap).max(lim.gap_z) * 1.05;
    let opposite = -(25.0f64).to_radians().cos();
    let narrowing = NARROWING.to_radians().cos();
    let normals: Vec<V3> = (0..mesh.t.len()).map(|i| mesh.normal(i)).collect();
    // The points cast from, each with its triangle: every middle, longest first; more triangles
    // than points, the longest quarter's and every so many of the rest; fewer, three more points
    // on as many of the longest as fit.
    let longest = |i: usize| {
        let [a, b, c] = mesh.corners(i);
        norm(sub(b, a)).max(norm(sub(c, b))).max(norm(sub(a, c)))
    };
    let samples = samples.max(1);
    let mut order: Vec<usize> = (0..mesh.t.len()).filter(|&i| mesh.tri_area(i) > 1e-6).collect();
    order.sort_by(|a, b| longest(*b).total_cmp(&longest(*a)));
    if order.len() > samples {
        let big = samples / 4;
        let step = (order.len() - big) as f64 / (samples - big) as f64;
        let rest: Vec<usize> = (0..samples - big).map(|k| order[big + (k as f64 * step) as usize]).collect();
        order.truncate(big);
        order.extend(rest);
    }
    let extra = (samples - order.len()) / 3;
    let mut points: Vec<(usize, V3)> = order.iter().map(|&i| (i, mesh.centroid(i))).collect();
    for &i in order.iter().take(extra) {
        let g = mesh.centroid(i);
        points.extend(mesh.corners(i).map(|q| (i, scale(crate::geom::add(g, q), 0.5))));
    }
    // Each triangle's thinnest finding of each kind (KINDS): its severity, value and limit.
    const KINDS: [&str; 3] = ["wall", "floor", "gap"];
    let kind_of = |kind: &str| KINDS.iter().position(|k| *k == kind).unwrap_or(0);
    let mut thinnest: Vec<Option<(Severity, f64, f64)>> = vec![None; KINDS.len() * mesh.t.len()];
    let mut keep = |i: usize, kind: &'static str, sev: Severity, value: f64, limit: f64| match &mut thinnest[KINDS.len() * i + kind_of(kind)] {
        Some(e) => {
            e.0 = e.0.min(sev);
            e.1 = e.1.min(value);
        }
        none => *none = Some((sev, value, limit)),
    };
    for &(i, from) in &points {
        let n = normals[i];
        let vertical = dot(n, up).abs() >= std::f64::consts::FRAC_1_SQRT_2;
        if vertical {
            // A floor or a roof: the face across, nearly opposite.
            let facing = |j: usize| j != i && dot(normals[j], n) < opposite;
            if let Some((t, _)) = grid.cast(mesh, from, scale(n, -1.0), reach, &facing) {
                if t < 2.0 * lim.layer - 1e-6 && t >= NEAR_ZERO {
                    keep(i, "floor", if t < lim.layer - 1e-6 { Severity::Error } else { Severity::Warning }, t, 2.0 * lim.layer);
                }
            }
        } else {
            // A wall: the face across, nearly opposite, or closing in on this one where the wall
            // ends in a land of its own.
            let across = |j: usize| j != i && dot(normals[j], n) < narrowing;
            if let Some((t, j)) = grid.cast(mesh, from, scale(n, -1.0), reach, &across) {
                let m = normals[j];
                let q = sub(from, scale(n, t));
                let back = |k: usize| k != j && dot(normals[k], m) < narrowing;
                let thin = t < lim.wall - 1e-6
                    && t >= NEAR_ZERO
                    && (dot(m, n) < opposite || blunt(mesh, &grid, from, n, q, m))
                    // Thin both ways: a ray back from the other side, along its own normal,
                    // meets this side again within twice the limit.
                    && grid.cast(mesh, q, scale(m, -1.0), 2.0 * lim.wall, &back).is_some();
                if thin {
                    keep(i, "wall", if t < lim.line - 1e-6 { Severity::Error } else { Severity::Warning }, t, lim.wall);
                }
            }
        }
        // Out of the body: a gap, unless the faces close in to a corner, the ray meeting a
        // triangle that touches its own or the other face at no distance, or reaching across a
        // space that narrows to an inside corner.
        let gap = if vertical { lim.gap_z } else { lim.gap };
        let corner = |j: usize| mesh.t[j].iter().any(|k| mesh.t[i].contains(k));
        let apart = |j: usize| j != i && dot(normals[j], n) < opposite && !corner(j);
        if let Some((t, j)) = grid.cast(mesh, from, n, gap * 1.01, &apart) {
            if t < gap - 1e-6 && t >= NEAR_ZERO && !inside_corner(mesh, &grid, from, n, crate::geom::add(from, scale(n, t)), normals[j]) {
                keep(i, "gap", Severity::Error, t, gap);
            }
        }
    }
    // Findings of one kind within 3 mm of each other are one problem: triangles joined through
    // their neighbours on a grid of 3 mm cells, the cells found in a sorted list.
    let found: Vec<(usize, usize, Severity, f64, f64)> = thinnest.iter().enumerate().filter_map(|(slot, f)| f.map(|(s, v, l)| (slot / KINDS.len(), slot % KINDS.len(), s, v, l))).collect();
    let cell = |p: V3| p.map(|x| (x / 3.0).floor() as i64);
    let mut keyed: Vec<(usize, [i64; 3], usize)> = found.iter().enumerate().map(|(k, f)| (f.1, cell(mesh.centroid(f.0)), k)).collect();
    keyed.sort_unstable();
    let mut parent: Vec<usize> = (0..found.len()).collect();
    fn root(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    for (k, &(i, kind, ..)) in found.iter().enumerate() {
        let c = mesh.centroid(i);
        let [x, y, z] = cell(c);
        for (dx, dy, dz) in (-1..=1).flat_map(|dx| (-1..=1).flat_map(move |dy| (-1..=1).map(move |dz| (dx, dy, dz)))) {
            let key = (kind, [x + dx, y + dy, z + dz]);
            let from = keyed.partition_point(|e| (e.0, e.1) < key);
            for &(_, _, l) in keyed[from..].iter().take_while(|e| (e.0, e.1) == key) {
                if l < k && norm(sub(mesh.centroid(found[l].0), c)) < 3.0 {
                    let (a, b) = (root(&mut parent, k), root(&mut parent, l));
                    parent[a.max(b)] = a.min(b);
                }
            }
        }
    }
    let mut groups: Vec<(&'static str, Severity, f64, f64, &'static str, Vec<usize>)> = Vec::new();
    let mut group_of: Vec<Option<usize>> = vec![None; found.len()];
    for (k, &(i, kind, sev, value, limit)) in found.iter().enumerate() {
        let r = root(&mut parent, k);
        match group_of[r] {
            Some(g) => {
                let g = &mut groups[g];
                g.1 = g.1.min(sev);
                g.2 = g.2.min(value);
                g.5.push(i);
            }
            None => {
                group_of[r] = Some(groups.len());
                groups.push((KINDS[kind], sev, value, limit, "mm", vec![i]));
            }
        }
    }
    groups
        .into_iter()
        .map(|(kind, severity, value, limit, unit, tris)| (kind, severity, value, limit, unit, patch(mesh, tris)))
        // A thin wall or floor smaller than a line is square (where a thread runs out on the bed)
        // is too small to print at all, and a gap of a speck's area leaves nothing to fuse: no
        // problem.
        .filter(|(kind, _, _, _, _, pa)| if *kind == "gap" { pa.area >= SPECK } else { pa.area >= lim.line * lim.line })
        .map(|(kind, severity, value, limit, unit, pa)| {
            let (what, fixes) = match kind {
                "wall" => (
                    format!("a wall {} mm thick, thinner than two lines ({} mm)", round2(value), round2(limit)),
                    vec![format!("make it at least {} mm thick", round2(limit)), "or one line exactly, if it is meant to flex".into()],
                ),
                "floor" => (
                    format!("a floor or roof {} mm thick, thinner than two layers ({} mm)", round2(value), round2(limit)),
                    vec![format!("make it at least {} mm thick, in whole layers", round2(limit))],
                ),
                _ => (
                    format!("a gap of {} mm, narrower than the print-in-place gap ({} mm): it fuses", round2(value), round2(limit)),
                    vec![format!("widen it to {} mm or more", round2(limit)), "or close it, if the faces are meant to be one".into()],
                ),
            };
            Problem { kind, severity, what, at: pa.at, lo: pa.lo, hi: pa.hi, value: round2(value), limit: round2(limit), unit, area: round2(pa.area), fixes }
        })
        .collect()
}

/// Two faces of the body that close in on each other along `a`, through `p` (outward normal `n`)
/// and `q` (normal `m`): the middle of `p`–`q`, and how far a ray from it along `a` goes before it
/// crosses the nearer of their planes, where they would meet. None: they do not close in that way
/// (or are nearly parallel, within 3°).
fn meeting((p, n): (V3, V3), (q, m): (V3, V3), a: V3) -> Option<(V3, f64)> {
    let mid = scale(crate::geom::add(p, q), 0.5);
    let crossing = |on: V3, normal: V3| {
        let d = dot(a, normal);
        if d.abs() > 1e-9 { dot(sub(on, mid), normal) / d } else { f64::INFINITY }
    };
    let meet = crossing(p, n).min(crossing(q, m));
    (meet.is_finite() && meet > 0.0 && norm(crate::geom::add(n, m)) >= 0.05).then_some((mid, meet))
}

/// Whether a wall whose sides close in on each other, from `p` on one (outward normal `n`) to `q`
/// on the other (normal `m`), ends in a face of its own short of where its sides would meet: a ray
/// along the wall's middle, the way the two normals share, leaves the body [`BLUNT`] or more before
/// it crosses the plane of either side.
fn blunt(mesh: &Mesh, grid: &Grid, p: V3, n: V3, q: V3, m: V3) -> bool {
    let Some(a) = unit(crate::geom::add(n, m)) else { return false };
    let any = |_: usize| true;
    matches!(meeting((p, n), (q, m), a), Some((mid, meet)) if meet > BLUNT && grid.cast(mesh, mid, a, meet - BLUNT, &any).is_some())
}

/// Whether two faces across a narrow space, from `p` on one (outward normal `n`) to `q` on the
/// other (normal `m`), meet in an inside corner: a ray along the space's middle, the way it
/// narrows, reaches the surface no sooner than [`BLUNT`] before where their planes would meet.
/// Such a space closes to nothing at its corner, as a V-groove does, and is one piece of material
/// round it: no gap that fuses parts apart.
fn inside_corner(mesh: &Mesh, grid: &Grid, p: V3, n: V3, q: V3, m: V3) -> bool {
    let Some(a) = unit(scale(crate::geom::add(n, m), -1.0)) else { return false };
    let any = |_: usize| true;
    matches!(meeting((p, n), (q, m), a), Some((mid, meet)) if matches!(grid.cast(mesh, mid, a, meet + BLUNT, &any), Some((e, _)) if e >= meet - BLUNT))
}

/// Gaps between bodies printed together (a print-in-place hinge, a coin in its card): for each
/// body, the places another body faces it closer than the print-in-place gap, side by side, or
/// above or below it. Returns each problem with the index of the body it is on and the other's.
pub fn gaps_between(meshes: &[&Mesh], up: V3, lim: &Limits) -> Vec<(usize, usize, Problem)> {
    let all = crate::mesh::join(&meshes.iter().map(|m| (*m).clone()).collect::<Vec<_>>());
    let mut owner = Vec::with_capacity(all.t.len());
    for (k, m) in meshes.iter().enumerate() {
        owner.extend(std::iter::repeat_n(k, m.t.len()));
    }
    let grid = Grid::new(&all);
    let mut found: Vec<(usize, usize, f64, f64, usize)> = Vec::new();
    let step = (all.t.len() / 12000).max(1);
    for i in (0..all.t.len()).step_by(step) {
        if all.tri_area(i) < 1e-6 {
            continue;
        }
        let n = all.normal(i);
        let vertical = dot(n, up).abs() >= std::f64::consts::FRAC_1_SQRT_2;
        let gap = if vertical { lim.gap_z } else { lim.gap };
        let me = owner[i];
        let other = |j: usize| owner[j] != me && dot(all.normal(j), n) < -0.5;
        if let Some((t, j)) = grid.cast(&all, all.centroid(i), n, gap * 1.01, &other) {
            if t < gap - 1e-6 {
                found.push((me, owner[j], t, gap, i));
            }
        }
    }
    let mut groups: Vec<(usize, usize, f64, f64, Vec<usize>)> = Vec::new();
    for (a, b, t, gap, i) in found {
        let c = all.centroid(i);
        match groups.iter_mut().find(|g| g.0 == a && g.1 == b && g.4.iter().any(|&j| norm(sub(all.centroid(j), c)) < 3.0)) {
            Some(g) => {
                g.2 = g.2.min(t);
                g.4.push(i);
            }
            None => groups.push((a, b, t, gap, vec![i])),
        }
    }
    groups
        .into_iter()
        .map(|(a, b, t, gap, tris)| {
            let pa = patch(&all, tris);
            let problem = Problem {
                kind: "gap",
                severity: Severity::Error,
                what: format!("a gap of {} mm to another body printed with it, narrower than the print-in-place gap ({} mm): they fuse", round2(t), round2(gap)),
                at: pa.at,
                lo: pa.lo,
                hi: pa.hi,
                value: round2(t),
                limit: round2(gap),
                unit: "mm",
                area: round2(pa.area),
                fixes: vec![format!("move them {} mm apart or more there", round2(gap)), "or print them apart, if they are not meant to be printed together".into()],
            };
            (a, b, problem)
        })
        .collect()
}

/// The kinds of problem the face pass finds where the part faces down: one of them, where material
/// starts in mid-air, is what starts there. A thin wall, a floor or a gap is not, and their boxes
/// can span the part.
const FACING_DOWN: [&str; 8] = ["overhang", "shelf", "island", "bridge", "hanging-hole", "hole", "fillet", "boss"];

/// Whether the face pass's problem `q` is what the slice pass found starting in mid-air at `p`: a
/// region facing down whose box holds the start, within a millimetre, and whose lowest point is
/// where it starts, within a slice and that millimetre.
fn explains(q: &Problem, p: &Problem, up: V3, step: f64) -> bool {
    if !FACING_DOWN.contains(&q.kind) {
        return false;
    }
    let within = (0..3).all(|k| p.at[k] >= q.lo[k] - 1.0 && p.at[k] <= q.hi[k] + 1.0);
    let corner = |c: usize| [0, 1, 2].map(|k| if c >> k & 1 == 0 { q.lo[k] } else { q.hi[k] });
    let lowest = (0..8).map(|c| dot(corner(c), up)).fold(f64::INFINITY, f64::min);
    within && dot(p.at, up) <= lowest + step + 1.0
}

/// A neck slender enough to warn of, as a problem: where it is, how slender, and roughly what
/// breaks it across its layers in the profile's material.
fn neck_problem(n: &crate::neck::Neck, material: Option<&Material>) -> Problem {
    let slender = round1(n.slender());
    let mut what = format!(
        "slender across its layers {} mm above the bed: {} mm² of section, {} mm thick, under {} mm standing over it, {slender} times its thickness",
        round1(n.height),
        round1(n.area),
        round2(n.thickness),
        round1(n.carries)
    );
    if let Some(m) = material {
        what += &format!(
            "; roughly {} N pushed sideways at its top breaks it across its layers in {} (rough: {} MPa along the layers, {} of it across them)",
            round1(n.push(m.along, m.across)),
            m.name,
            m.along,
            m.across
        );
    }
    Problem {
        kind: "neck",
        severity: Severity::Warning,
        what,
        at: n.at,
        lo: n.lo,
        hi: n.hi,
        value: slender,
        limit: crate::neck::WARN_SLENDER,
        unit: "thicknesses",
        area: round2(n.area),
        fixes: vec![
            "print it lying, so that its length runs along the layers".into(),
            "put steel through the layers: a screw, a pin or a rod down its length".into(),
            "thicken it, and fillet or gusset its root".into(),
            "split it so that each piece prints lying down".into(),
        ],
    }
}

/// How far past the layer below, in layers of the profile (2 mm at 0.2 mm), material may reach and
/// still be held, however tall the body: an edge facing down that climbs a layer in this many,
/// atan(1/10) = 5.7° from the bed, prints on the edge below it. A printed spring's wire, its lower
/// edge climbing 11°, reaches 5.1 layers; ridges climbing 5°, 3° and 1° reach 11.4, 19 and 57:
/// they start in mid-air. A level edge held at one end is held this far from it.
pub const HELD_REACH_LAYERS: f64 = 10.0;

/// How far apart the slice pass's slices are: a layer, or a three-hundredth of the body's height.
fn slice_step(mesh: &Mesh, up: V3, bed: f64, lim: &Limits) -> f64 {
    let (lo, hi) = mesh.range(up);
    lim.layer.max((hi - bed.min(lo)) / 300.0)
}

/// The slice pass: the body sliced at layer steps (or, over 60 mm tall, a three-hundredth of its
/// height, the slices between taken again a layer apart where material reaches past what holds
/// it), each slice drawn on a grid of cells; material with nothing under it in the slice below
/// starts in mid-air unless it is within [`HELD_REACH_LAYERS`] layers of the slice below's
/// material: of its own piece of the slice, where the cells joining them are not sampled, and
/// wherever material joins them. A run of material further out is an edge facing down that climbs
/// too little, at any turn of the body: held at one end only, it starts in mid-air; held at either
/// end, it is a bridge whatever its length, judged by its span along the edge as a flat bridge is
/// (a warning past the longest bridge up to twice it, an error further). Over a face leaning past
/// 78.7°, or a flat ceiling, it is the face pass's (an overhang, a bridge or a shelf).
fn slices(mesh: &Mesh, up: V3, bed: f64, lim: &Limits) -> Vec<Problem> {
    let (u, v) = print_axes(up);
    let (lo, hi) = mesh.range(up);
    let (ul, uh) = mesh.range(u);
    let (vl, vh) = mesh.range(v);
    let height = hi - bed.min(lo);
    if height <= lim.layer {
        return Vec::new();
    }
    let step = slice_step(mesh, up, bed, lim);
    let cell = 0.2f64.max((uh - ul).max(vh - vl) / 200.0);
    let nx = ((uh - ul) / cell).ceil() as usize + 3;
    let ny = ((vh - vl) / cell).ceil() as usize + 3;
    let (x0, y0) = (ul - cell, vl - cell);
    // The triangles each slice can meet, by their range along up.
    let spans: Vec<(f64, f64)> = (0..mesh.t.len()).map(|i| {
        let h = mesh.corners(i).map(|q| dot(q, up));
        (h[0].min(h[1]).min(h[2]), h[0].max(h[1]).max(h[2]))
    }).collect();
    // Triangles that stand upright: a slice that meets only these, and the same ones as the slice
    // below, is the same section.
    let upright: Vec<bool> = (0..mesh.t.len()).map(|i| dot(mesh.normal(i), up).abs() < 1e-9).collect();
    // Triangles facing down so far that a slice grows over them by half the held reach or more
    // (past atan 5, 78.7°), flat ones too: ceilings and overhangs the face pass judges, which the
    // slices would otherwise find in mid-air a little at a time. A face near 45°, cut into facets
    // that lean either side of the limit, is not among them, so that its edge facing down is
    // judged alike however its facets fall.
    let past = -(HELD_REACH_LAYERS / 2.0).atan().sin();
    let steep: Vec<usize> = (0..mesh.t.len()).filter(|&i| dot(mesh.normal(i), up) < past).collect();
    // The reach that holds material: a fixed length, ten layers, not ten of the slices, which
    // stand further apart on a tall body.
    let far = HELD_REACH_LAYERS * lim.layer;
    let span_cells = (far / cell).ceil() as i64;
    // Each corner by its position, so that the triangles either side of an edge name it alike
    // however the mesh numbers its corners.
    let weld = weld(mesh);
    let mut below: Option<Vec<bool>> = None;
    let mut segs_below: Vec<([f64; 2], [f64; 2])> = Vec::new();
    let mut met_below: Vec<usize> = Vec::new();
    let mut out = Vec::new();
    // Which cell a point of the plane lies in.
    let cell_at = |q: [f64; 2]| {
        let (x, y) = ((q[0] - x0) / cell, (q[1] - y0) / cell);
        (x >= 0.0 && y >= 0.0 && (x as usize) < nx && (y as usize) < ny).then(|| y as usize * nx + x as usize)
    };
    // Material of the slice below that no cell's middle sampled and that was not judged: it holds
    // nothing.
    let mut untrusted_below = vec![false; nx * ny];
    let mut edge_below = vec![false; nx * ny];
    let mut z = bed.max(lo) + step / 2.0;
    // How far the slice is above the slice below, and up to where the slices are a layer apart:
    // where a slice a step above the one below finds material reaching past what holds it, the
    // slices between are taken again a layer apart, as they print, so that an edge that climbs is
    // judged by the layer however tall the body is.
    let mut st = step;
    let mut fine_to = f64::NEG_INFINITY;
    while z < hi {
        // A slice's reach over a face leaning to the overhang's limit, no further than the reach
        // that holds material.
        let reach = (((st * lim.overhang.to_radians().tan()) / cell).ceil() as usize).max(1).min(((far / cell).floor() as usize).max(1));
        let met: Vec<usize> = (0..mesh.t.len()).filter(|&i| spans[i].0 <= z && spans[i].1 >= z).collect();
        if below.is_some() && met == met_below && met.iter().all(|&i| upright[i]) {
            st = if z < fine_to - 1e-9 { lim.layer } else { step };
            z += st;
            continue;
        }
        // The slice's segments, each with the two mesh edges it crosses (by their welded corners),
        // then each row of cells filled between its crossings, each cell owned by the segment its
        // run starts on.
        let mut segs: Vec<([f64; 2], [f64; 2])> = Vec::new();
        let mut edges: Vec<(u64, usize)> = Vec::new();
        for &i in &met {
            let c = mesh.corners(i);
            let t = mesh.t[i];
            let h = c.map(|q| dot(q, up) - z);
            let mut pts: Vec<[f64; 2]> = Vec::new();
            let mut keys: Vec<u64> = Vec::new();
            for k in 0..3 {
                let (a, b) = (k, (k + 1) % 3);
                if (h[a] > 0.0) != (h[b] > 0.0) {
                    let s = h[a] / (h[a] - h[b]);
                    let q = crate::geom::add(c[a], scale(sub(c[b], c[a]), s));
                    pts.push([dot(q, u), dot(q, v)]);
                    let (wa, wb) = (weld[t[a] as usize] as u64, weld[t[b] as usize] as u64);
                    keys.push(wa.min(wb) << 32 | wa.max(wb));
                }
            }
            if pts.len() == 2 {
                edges.extend(keys.iter().map(|&key| (key, segs.len())));
                segs.push((pts[0], pts[1]));
            }
        }
        let mut grid = vec![false; nx * ny];
        let mut owner = vec![u32::MAX; nx * ny];
        let mut pairs: Vec<(usize, usize)> = Vec::new();
        for j in 0..ny {
            let y = y0 + (j as f64 + 0.5) * cell;
            let mut xs: Vec<(f64, usize)> = segs.iter().enumerate().filter(|(_, (a, b))| (a[1] > y) != (b[1] > y)).map(|(s, (a, b))| (a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]), s)).collect();
            xs.sort_by(|a, b| a.0.total_cmp(&b.0));
            for pair in xs.chunks(2) {
                if pair.len() < 2 {
                    continue;
                }
                // Both crossings bound the same piece of material.
                pairs.push((pair[0].1, pair[1].1));
                let from = ((pair[0].0 - x0) / cell - 0.5).ceil().max(0.0) as usize;
                let to = ((pair[1].0 - x0) / cell - 0.5).floor().min(nx as f64 - 1.0);
                if to < 0.0 {
                    continue;
                }
                for x in from..=(to as usize) {
                    grid[j * nx + x] = true;
                    owner[j * nx + x] = pair[0].1 as u32;
                }
            }
        }
        // The slice's pieces of material, as the outlines bound them, not as the cells sample them:
        // a cell's piece is its owner's, the segments joined where they cross the same edge and
        // where one run of cells lies between them. Worked out only when a piece of cells floats.
        let mut regions: Option<(Vec<usize>, Vec<bool>)> = None;
        // The cells over a face of the face pass's, within the step below the slice.
        let mut ceilings: Option<Vec<bool>> = None;
        // The slice below as its outline, and the faces between the two slices, worked out when
        // material reaches past what holds it.
        let mut outline_below: Option<Outline> = None;
        // This slice's material sampled by no cell's middle and not judged; what it finds.
        let mut untrusted = vec![false; nx * ny];
        let mut found: Vec<Problem> = Vec::new();
        // The cells the outline crosses: material too thin for a cell's centre to sample (the
        // first slice of a level edge, the tip of a coil's wire), which joins what the centres
        // sample apart to what holds it, and which is judged where it holds nothing else.
        let edge = traced(&segs, (x0, y0, cell, nx, ny));
        // A slice with material only where the slice below has it holds all of it; one with
        // material too thin for a cell's middle where the slice below had none is judged too.
        let grows = below.as_ref().is_some_and(|prev| {
            grid.iter().zip(prev).any(|(g, p)| *g && !*p)
                || (0..nx * ny).any(|k| {
                    edge[k] && !grid[k] && !prev[k] && !edge_below[k] && {
                        let (x, j) = ((k % nx) as i64, (k / nx) as i64);
                        !(-1..=1).any(|dy| (-1..=1).any(|dx| {
                            let (xx, jj) = (x + dx, j + dy);
                            xx >= 0 && jj >= 0 && xx < nx as i64 && jj < ny as i64 && grid[jj as usize * nx + xx as usize]
                        }))
                    }
                })
        });
        if let Some(prev) = below.as_ref().filter(|_| grows) {
            // Held: on or beside material in the slice below, within the overhang's reach (a
            // square's reach: the slice below dilated along its rows, then its columns).
            let held = dilate(prev, nx, ny, reach);
            // Cells with nothing under them, in pieces; a piece that touches no held cell floats.
            let mut seen = vec![false; nx * ny];
            for start in 0..nx * ny {
                if !(grid[start] || edge[start]) || held[start] || seen[start] {
                    continue;
                }
                let mut stack = vec![start];
                seen[start] = true;
                let mut cells = Vec::new();
                let mut contacts = Vec::new();
                while let Some(k) = stack.pop() {
                    cells.push(k);
                    let (x, j) = (k % nx, k / nx);
                    for (dx, dy) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1), (-1, -1), (1, 1), (-1, 1), (1, -1)] {
                        let (xx, jj) = (x as i64 + dx, j as i64 + dy);
                        if xx < 0 || jj < 0 || xx >= nx as i64 || jj >= ny as i64 {
                            continue;
                        }
                        let m = jj as usize * nx + xx as usize;
                        if !grid[m] && !edge[m] {
                            continue;
                        }
                        if held[m] {
                            contacts.push(m);
                        } else if !seen[m] {
                            seen[m] = true;
                            stack.push(m);
                        }
                    }
                }
                let touches = !contacts.is_empty();
                // Whether held material lies within `far` of a cell: any, or (`piece`) only of the
                // cell's own piece of the slice.
                let near_held = |k: usize, piece: Option<&[usize]>| -> bool {
                    let (x, j) = ((k % nx) as i64, (k / nx) as i64);
                    let own = piece.map(|root| (owner[k] != u32::MAX).then(|| root[owner[k] as usize]));
                    for dy in -span_cells..=span_cells {
                        for dx in -span_cells..=span_cells {
                            let (xx, jj) = (x + dx, j + dy);
                            if xx < 0 || jj < 0 || xx >= nx as i64 || jj >= ny as i64 || ((dx * dx + dy * dy) as f64).sqrt() * cell > far + 1e-9 {
                                continue;
                            }
                            let m = jj as usize * nx + xx as usize;
                            if !(grid[m] || edge[m]) || !held[m] {
                                continue;
                            }
                            match (own, piece) {
                                (Some(Some(r)), Some(root)) if owner[m] != u32::MAX && root[owner[m] as usize] == r => return true,
                                (Some(_), _) => {}
                                (None, _) => return true,
                            }
                        }
                    }
                    false
                };
                let centre: Vec<usize> = cells.iter().copied().filter(|&k| grid[k]).collect();
                if !touches && centre.is_empty() {
                    // Too thin for a cell's middle, held by nothing near: unjudged, so it holds
                    // nothing either.
                    for &k in &cells {
                        untrusted[k] = true;
                    }
                    continue;
                }
                // What starts in mid-air, how far it reaches past what holds it (none: held
                // nowhere), and what bridges past the limit between material holding it at either
                // end, the longest span.
                let mut hanging: Vec<usize> = Vec::new();
                let mut past = 0.0f64;
                let mut spanning: Vec<usize> = Vec::new();
                let mut longest = 0.0f64;
                if touches {
                    // Joined to held material: what reaches too far from it, over faces that lean
                    // within the limit, is a bridge where held at either end, else in mid-air.
                    let mask = ceilings.get_or_insert_with(|| ceiling_cells(mesh, &steep, &spans, z, st, (u, v), (x0, y0, cell, nx, ny)));
                    // Where it reaches: its cells' middles, and its outline every half a cell,
                    // exact where material too thin for a cell's middle reaches furthest; each with
                    // its cell, none over a face the face pass judges.
                    let mine: std::collections::HashSet<usize> = cells.iter().copied().collect();
                    let mut pts: Vec<([f64; 2], usize)> = centre.iter().filter(|&&k| !mask[k]).map(|&k| ([x0 + ((k % nx) as f64 + 0.5) * cell, y0 + ((k / nx) as f64 + 0.5) * cell], k)).collect();
                    let (mut bl, mut bh) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
                    for &k in &cells {
                        let (x, y) = (x0 + (k % nx) as f64 * cell, y0 + (k / nx) as f64 * cell);
                        bl = [bl[0].min(x), bl[1].min(y)];
                        bh = [bh[0].max(x + cell), bh[1].max(y + cell)];
                    }
                    for (a, b) in &segs {
                        if a[0].max(b[0]) < bl[0] || a[0].min(b[0]) > bh[0] || a[1].max(b[1]) < bl[1] || a[1].min(b[1]) > bh[1] {
                            continue;
                        }
                        let n = ((b[0] - a[0]).hypot(b[1] - a[1]) / (cell / 2.0)).ceil().max(1.0) as usize;
                        for i in 0..=n {
                            let t = i as f64 / n as f64;
                            let q = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
                            if let Some(k) = cell_at(q).filter(|k| mine.contains(k) && !mask[*k]) {
                                pts.push((q, k));
                            }
                        }
                    }
                    // How far each is from the material of the slice below, to its outline.
                    let outline = outline_below.get_or_insert_with(|| {
                        let trusted: Vec<([f64; 2], [f64; 2])> = segs_below.iter().copied().filter(|(a, b)| ![*a, *b, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]].iter().any(|q| cell_at(*q).is_some_and(|k| untrusted_below[k]))).collect();
                        Outline::of(&trusted, far)
                    });
                    let from: Vec<f64> = pts.iter().map(|(q, _)| outline.distance(*q)).collect();
                    // Within the reach, or (an edge held at either end is judged as a bridge
                    // whatever its length) within half the longest bridge, it is held.
                    let near = far.min(lim.bridge / 2.0);
                    let judged: Vec<usize> = (0..pts.len()).filter(|&i| from[i] > near).collect();
                    if !judged.is_empty() {
                        // It reaches as far as the held cells beside it that stand on nothing (the
                        // overhang's reach), up to that reach from it; what holds it is the
                        // material beside those that stands on the slice below.
                        let mut depth = vec![u8::MAX; nx * ny];
                        let mut nodes = cells.clone();
                        for &k in &cells {
                            depth[k] = 0;
                        }
                        let mut on = Vec::new();
                        let mut at = 0;
                        while at < nodes.len() {
                            let k = nodes[at];
                            at += 1;
                            let (x, j) = ((k % nx) as i64, (k / nx) as i64);
                            for (dx, dy) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1), (-1, -1), (1, 1), (-1, 1), (1, -1)] {
                                let (xx, jj) = (x + dx, j + dy);
                                if xx < 0 || jj < 0 || xx >= nx as i64 || jj >= ny as i64 {
                                    continue;
                                }
                                let m = jj as usize * nx + xx as usize;
                                if !(grid[m] || edge[m]) || depth[m] != u8::MAX {
                                    continue;
                                }
                                if prev[m] {
                                    on.push(m);
                                } else if held[m] && (depth[k] as usize) <= reach {
                                    depth[m] = depth[k] + 1;
                                    nodes.push(m);
                                }
                            }
                        }
                        let mut targets: Vec<usize> = judged.iter().map(|&i| pts[i].1).collect();
                        targets.sort_unstable();
                        targets.dedup();
                        let spans_of: HashMap<usize, Option<f64>> = targets.iter().copied().zip(bridged(&nodes, &on, &targets, (nx, ny, cell)).into_iter().map(|(s, _)| s)).collect();
                        // Spans run between the middles of the cells that hold it, half a cell
                        // into the material either side: a cell less, within a cell's sampling.
                        for &i in &judged {
                            let k = pts[i].1;
                            match spans_of[&k].map(|s| s - cell) {
                                Some(s) if s <= lim.bridge + cell => {}
                                Some(s) => {
                                    spanning.push(k);
                                    longest = longest.max(s);
                                }
                                None if from[i] > far => {
                                    hanging.push(k);
                                    past = past.max(from[i]);
                                }
                                None => {}
                            }
                        }
                        for list in [&mut hanging, &mut spanning] {
                            list.sort_unstable();
                            list.dedup();
                        }
                    }
                } else {
                    // Touching none held, sampled apart from it: held where all of it is within
                    // reach of held material of its own piece, the tip of a coil's wire.
                    let (root, _) = regions.get_or_insert_with(|| pieces_held(&segs, &edges, &pairs, &grid, &held, &owner));
                    if !centre.iter().all(|&k| near_held(k, Some(root))) {
                        hanging = centre;
                        past = f64::INFINITY;
                    }
                }
                // Where cells lie: their middle, their box, their area.
                let place = |cells: &[usize]| {
                    let (mut cx, mut cy) = (0.0, 0.0);
                    let (mut xl, mut xh, mut yl, mut yh) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
                    for &k in cells {
                        let (x, y) = (x0 + ((k % nx) as f64 + 0.5) * cell, y0 + ((k / nx) as f64 + 0.5) * cell);
                        cx += x;
                        cy += y;
                        xl = xl.min(x);
                        xh = xh.max(x);
                        yl = yl.min(y);
                        yh = yh.max(y);
                    }
                    let n = cells.len() as f64;
                    let to_world = |a: f64, b: f64| crate::geom::add(crate::geom::add(scale(u, a), scale(v, b)), scale(up, z));
                    let (c1, c2) = (to_world(xl, yl), to_world(xh, yh));
                    (to_world(cx / n, cy / n), [0, 1, 2].map(|k| c1[k].min(c2[k])), [0, 1, 2].map(|k| c1[k].max(c2[k])), round2(n * cell * cell))
                };
                let h = round1(z - bed);
                if !hanging.is_empty() {
                    let (at, lo3, hi3, area) = place(&hanging);
                    let held_by = if past.is_finite() {
                        format!("held at one end only, reaching {} mm past what holds it", round1(past))
                    } else {
                        "held at neither end".into()
                    };
                    found.push(Problem {
                        kind: "mid-air",
                        severity: Severity::Error,
                        what: format!("material starts in mid-air {h} mm above the bed: a point or an edge facing down, {held_by}"),
                        at,
                        lo: lo3,
                        hi: hi3,
                        value: h,
                        limit: 0.0,
                        unit: "mm",
                        area,
                        fixes: vec![
                            "give it a 45° cone or slope down to the part below".into(),
                            "turn the part so that it starts on the bed".into(),
                            format!("split the part at {h} mm above the bed"),
                        ],
                    });
                }
                if !spanning.is_empty() {
                    let (at, lo3, hi3, area) = place(&spanning);
                    found.push(Problem {
                        kind: "bridge",
                        // As the face pass judges a flat bridge: a warning up to twice the limit
                        // (within the cell the span is read to), an error past it.
                        severity: if longest <= 2.0 * lim.bridge + cell { Severity::Warning } else { Severity::Error },
                        what: format!("an edge facing down starts {h} mm above the bed, held at either end, and bridges {} mm between them, past the {} mm limit", round1(longest), round1(lim.bridge)),
                        at,
                        lo: lo3,
                        hi: hi3,
                        value: round1(longest),
                        limit: round1(lim.bridge),
                        unit: "mm",
                        area,
                        fixes: vec![
                            format!("put a rib or a 45° slope under it, so that no span is over {} mm", round1(lim.bridge)),
                            "turn the part so that the edge climbs from where it is held".into(),
                            format!("split the part at {h} mm above the bed"),
                        ],
                    });
                }
            }
        }
        if !found.is_empty() && st > lim.layer + 1e-9 {
            // Taken again a layer at a time from the slice below.
            fine_to = z;
            z += lim.layer - st;
            st = lim.layer;
            continue;
        }
        out.append(&mut found);
        below = Some(grid);
        segs_below = segs;
        untrusted_below = untrusted;
        edge_below = edge;
        met_below = met;
        st = if z < fine_to - 1e-9 { lim.layer } else { step };
        z += st;
    }
    out
}

/// A slice's outline, for how far a point lies from the material it bounds.
struct Outline {
    segs: Vec<([f64; 2], [f64; 2])>,
    /// The segments by the squares of `size` they reach into.
    squares: HashMap<(i64, i64), Vec<u32>>,
    /// The segments by the rows of `size` they cross.
    rows: HashMap<i64, Vec<u32>>,
    size: f64,
    /// As many rings of squares as span the outline.
    rings: i64,
}

impl Outline {
    fn of(segs: &[([f64; 2], [f64; 2])], size: f64) -> Outline {
        let mut squares: HashMap<(i64, i64), Vec<u32>> = HashMap::new();
        let mut rows: HashMap<i64, Vec<u32>> = HashMap::new();
        for (n, (a, b)) in segs.iter().enumerate() {
            let (xl, xh) = ((a[0].min(b[0]) / size).floor() as i64, (a[0].max(b[0]) / size).floor() as i64);
            let (yl, yh) = ((a[1].min(b[1]) / size).floor() as i64, (a[1].max(b[1]) / size).floor() as i64);
            for y in yl..=yh {
                rows.entry(y).or_default().push(n as u32);
                for x in xl..=xh {
                    squares.entry((x, y)).or_default().push(n as u32);
                }
            }
        }
        let span = segs.iter().flat_map(|(a, b)| [*a, *b]).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), q| (lo.min(q[0]).min(q[1]), hi.max(q[0]).max(q[1])));
        let rings = if span.0.is_finite() { ((span.1 - span.0) / size).ceil() as i64 * 2 + 2 } else { 0 };
        Outline { segs: segs.to_vec(), squares, rows, size, rings }
    }

    /// How far `q` lies from the material the outline bounds: none inside it, and no end where
    /// the outline is empty.
    fn distance(&self, q: [f64; 2]) -> f64 {
        let row = (q[1] / self.size).floor() as i64;
        let crossings = self.rows.get(&row).map_or(0, |list| {
            list.iter().filter(|&&n| {
                let (a, b) = self.segs[n as usize];
                (a[1] > q[1]) != (b[1] > q[1]) && a[0] + (q[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) > q[0]
            }).count()
        });
        if crossings % 2 == 1 {
            return 0.0;
        }
        // Squares in rings round the point's, until the nearest found is nearer than the ring.
        let (cx, cy) = ((q[0] / self.size).floor() as i64, (q[1] / self.size).floor() as i64);
        let mut least = f64::INFINITY;
        for r in 0..=self.rings {
            for y in cy - r..=cy + r {
                for x in cx - r..=cx + r {
                    if (y - cy).abs() != r && (x - cx).abs() != r {
                        continue;
                    }
                    for &n in self.squares.get(&(x, y)).map_or(&[][..], |l| &l[..]) {
                        let (a, b) = self.segs[n as usize];
                        least = least.min(to_segment2(q, a, b));
                    }
                }
            }
            if least <= r as f64 * self.size {
                break;
            }
        }
        least
    }
}

/// How far `q` lies from the segment from `a` to `b`, in the plane.
fn to_segment2(q: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len = dx * dx + dy * dy;
    let t = if len > 0.0 { (((q[0] - a[0]) * dx + (q[1] - a[1]) * dy) / len).clamp(0.0, 1.0) } else { 0.0 };
    (q[0] - a[0] - t * dx).hypot(q[1] - a[1] - t * dy)
}

/// The cells of a grid (`x0`, `y0`, `cell`, `nx`, `ny`) that the segments pass through, each
/// sampled every quarter cell.
fn traced(segs: &[([f64; 2], [f64; 2])], grid: (f64, f64, f64, usize, usize)) -> Vec<bool> {
    let (x0, y0, cell, nx, ny) = grid;
    let mut on = vec![false; nx * ny];
    for (a, b) in segs {
        let n = ((b[0] - a[0]).hypot(b[1] - a[1]) / (cell / 4.0)).ceil().max(1.0) as usize;
        for i in 0..=n {
            let s = i as f64 / n as f64;
            let (x, y) = ((a[0] + s * (b[0] - a[0]) - x0) / cell, (a[1] + s * (b[1] - a[1]) - y0) / cell);
            if x >= 0.0 && y >= 0.0 && (x as usize) < nx && (y as usize) < ny {
                on[y as usize * nx + x as usize] = true;
            }
        }
    }
    on
}

/// Of a piece of a slice with nothing under it (`group`, cells of a grid `nx` by `ny` of `cell`),
/// held where it meets `contacts` (held cells beside it): for each of `targets`, the shortest span
/// through the piece between two places that hold it at either end, if any, and how far it is
/// through the piece from the nearest place that holds it. The held cells beside the piece fall in
/// clusters; two of them hold a cell at either end of a bridge when they lie at least half the way
/// along it apart, as the supports of a level edge do, and the two sides of a cantilever's root do
/// not. Distances run through the piece's cells, so a curved edge counts its length.
fn bridged(group: &[usize], contacts: &[usize], targets: &[usize], grid: (usize, usize, f64)) -> Vec<(Option<f64>, f64)> {
    use std::cmp::Reverse;
    let (nx, ny, cell) = grid;
    let n = nx * ny;
    let neighbours = |k: usize| {
        let (x, j) = ((k % nx) as i64, (k / nx) as i64);
        // Sixteen ways, so that a path along a line at any angle is within 3% of its length.
        [(-1i64, 0i64), (1, 0), (0, -1), (0, 1), (-1, -1), (1, 1), (-1, 1), (1, -1), (1, 2), (2, 1), (-1, 2), (-2, 1), (1, -2), (2, -1), (-1, -2), (-2, -1)].into_iter().filter_map(move |(dx, dy)| {
            let (xx, jj) = (x + dx, j + dy);
            (xx >= 0 && jj >= 0 && xx < nx as i64 && jj < ny as i64).then(|| (jj as usize * nx + xx as usize, cell * ((dx * dx + dy * dy) as f64).sqrt()))
        })
    };
    // The contacts in clusters, the largest first, no more than 24.
    let mut label = vec![u32::MAX; n];
    let mut is_contact = vec![false; n];
    for &k in contacts {
        is_contact[k] = true;
    }
    let mut clusters: Vec<Vec<usize>> = Vec::new();
    for &s in contacts {
        if label[s] != u32::MAX {
            continue;
        }
        let id = clusters.len() as u32;
        label[s] = id;
        let (mut stack, mut members) = (vec![s], Vec::new());
        while let Some(k) = stack.pop() {
            members.push(k);
            for (m, w) in neighbours(k) {
                if w < 1.5 * cell && is_contact[m] && label[m] == u32::MAX {
                    label[m] = id;
                    stack.push(m);
                }
            }
        }
        clusters.push(members);
    }
    clusters.sort_by_key(|c| Reverse(c.len()));
    clusters.truncate(24);
    // Each cluster's distance through the piece to each of its cells.
    let mut index = vec![u32::MAX; n];
    for (i, &k) in group.iter().enumerate() {
        index[k] = i as u32;
    }
    let dist: Vec<Vec<f64>> = clusters.iter().map(|c| {
        let mut d = vec![f64::INFINITY; group.len()];
        let mut heap = std::collections::BinaryHeap::new();
        for &s in c {
            for (m, w) in neighbours(s) {
                let i = index[m];
                if i != u32::MAX && w < d[i as usize] {
                    d[i as usize] = w;
                    heap.push(Reverse((w.to_bits(), i)));
                }
            }
        }
        while let Some(Reverse((wb, i))) = heap.pop() {
            let w = f64::from_bits(wb);
            if w > d[i as usize] {
                continue;
            }
            for (m, step) in neighbours(group[i as usize]) {
                let j = index[m];
                if j != u32::MAX && w + step < d[j as usize] {
                    d[j as usize] = w + step;
                    heap.push(Reverse(((w + step).to_bits(), j)));
                }
            }
        }
        d
    }).collect();
    // How far apart each two clusters lie.
    let pos = |k: usize| ((k % nx) as f64 * cell, (k / nx) as f64 * cell);
    let apart: Vec<Vec<f64>> = clusters.iter().map(|a| clusters.iter().map(|b| {
        let mut least = f64::INFINITY;
        for &p in a {
            let (px, py) = pos(p);
            for &q in b {
                let (qx, qy) = pos(q);
                least = least.min((px - qx).hypot(py - qy));
            }
        }
        least
    }).collect()).collect();
    targets.iter().map(|&t| {
        let i = index[t] as usize;
        let from = dist.iter().map(|d| d[i]).fold(f64::INFINITY, f64::min);
        let mut span: Option<f64> = None;
        for a in 0..clusters.len() {
            for b in a + 1..clusters.len() {
                let s = dist[a][i] + dist[b][i];
                if s.is_finite() && apart[a][b] >= s / 2.0 && span.is_none_or(|x| s < x) {
                    span = Some(s);
                }
            }
        }
        (span, from)
    }).collect()
}

/// The cells (a grid `nx` by `ny` of `cell`, from `x0`, `y0` along `axes`) over a triangle of
/// `steep` that reaches into the step below the slice at `z`, grown by a cell: material there
/// stands on a ceiling or a face near flat, which the face pass judges.
#[allow(clippy::too_many_arguments)]
fn ceiling_cells(mesh: &Mesh, steep: &[usize], spans: &[(f64, f64)], z: f64, step: f64, axes: (V3, V3), grid: (f64, f64, f64, usize, usize)) -> Vec<bool> {
    let (u, v) = axes;
    let (x0, y0, cell, nx, ny) = grid;
    let mut on = vec![false; nx * ny];
    for &i in steep {
        if spans[i].1 < z - step - 1e-9 || spans[i].0 > z + 1e-9 {
            continue;
        }
        let c = mesh.corners(i).map(|q| [dot(q, u), dot(q, v)]);
        let cross = |a: [f64; 2], b: [f64; 2], p: [f64; 2]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
        let area = cross(c[0], c[1], c[2]);
        if area.abs() < 1e-12 {
            continue;
        }
        let lo = |k: usize| c.iter().map(|q| q[k]).fold(f64::INFINITY, f64::min);
        let hi = |k: usize| c.iter().map(|q| q[k]).fold(f64::NEG_INFINITY, f64::max);
        let (xa, xb) = (((lo(0) - x0) / cell - 0.5).floor().max(0.0) as usize, (((hi(0) - x0) / cell - 0.5).ceil().max(0.0) as usize).min(nx - 1));
        let (ya, yb) = (((lo(1) - y0) / cell - 0.5).floor().max(0.0) as usize, (((hi(1) - y0) / cell - 0.5).ceil().max(0.0) as usize).min(ny - 1));
        for j in ya..=yb {
            for x in xa..=xb {
                let q = [x0 + (x as f64 + 0.5) * cell, y0 + (j as f64 + 0.5) * cell];
                let w = [cross(c[1], c[2], q), cross(c[2], c[0], q), cross(c[0], c[1], q)].map(|w| w * area.signum());
                if w.iter().all(|&w| w >= -1e-12) {
                    on[j * nx + x] = true;
                }
            }
        }
    }
    dilate(&on, nx, ny, 1)
}

/// Each of the mesh's corners numbered by its position: corners at the same point get the same
/// number, the lowest index among them. Sorted, not hashed, as [`Mesh::neighbours`].
fn weld(mesh: &Mesh) -> Vec<u32> {
    let mut order: Vec<u32> = (0..mesh.p.len() as u32).collect();
    let key = |i: u32| mesh.p[i as usize];
    order.sort_unstable_by(|&a, &b| {
        let (p, q) = (key(a), key(b));
        p[0].total_cmp(&q[0]).then(p[1].total_cmp(&q[1])).then(p[2].total_cmp(&q[2])).then(a.cmp(&b))
    });
    let mut out = vec![0u32; mesh.p.len()];
    let mut first = 0usize;
    for k in 0..order.len() {
        if k > 0 && key(order[k]) != key(order[k - 1]) {
            first = k;
        }
        out[order[k] as usize] = order[first];
    }
    out
}

/// The slice's pieces of material: for each segment the piece it bounds (a representative
/// segment), and for each piece whether any of its cells is held. Segments that cross the same
/// mesh edge (`edges`: the edge's key and the segment) follow on from each other round an outline;
/// the two crossings of a run of cells (`pairs`) bound the same piece, an outline and the holes in
/// it. So two pieces are one only where material joins them in the slice.
fn pieces_held(segs: &[([f64; 2], [f64; 2])], edges: &[(u64, usize)], pairs: &[(usize, usize)], grid: &[bool], held: &[bool], owner: &[u32]) -> (Vec<usize>, Vec<bool>) {
    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    let mut parent: Vec<usize> = (0..segs.len()).collect();
    let join = |parent: &mut [usize], a: usize, b: usize| {
        let (ra, rb) = (find(parent, a), find(parent, b));
        if ra != rb {
            parent[ra.max(rb)] = ra.min(rb);
        }
    };
    let mut by_edge = edges.to_vec();
    by_edge.sort_unstable();
    for w in by_edge.windows(2) {
        if w[0].0 == w[1].0 {
            join(&mut parent, w[0].1, w[1].1);
        }
    }
    for &(a, b) in pairs {
        join(&mut parent, a, b);
    }
    let root: Vec<usize> = (0..segs.len()).map(|s| find(&mut parent, s)).collect();
    let mut held_piece = vec![false; segs.len()];
    for k in 0..grid.len() {
        if grid[k] && held[k] && owner[k] != u32::MAX {
            held_piece[root[owner[k] as usize]] = true;
        }
    }
    (root, held_piece)
}

/// `cells` (a grid `nx` wide, `ny` high) grown by `reach` cells every way, a square's reach: a
/// cell is set when any within `reach` along both rows and columns is. Two passes of running
/// counts, so it takes the same time whatever the reach.
fn dilate(cells: &[bool], nx: usize, ny: usize, reach: usize) -> Vec<bool> {
    let mut rows = vec![false; nx * ny];
    for j in 0..ny {
        grow_line(cells, &mut rows, j * nx, 1, nx, reach);
    }
    let mut out = vec![false; nx * ny];
    for x in 0..nx {
        grow_line(&rows, &mut out, x, nx, ny, reach);
    }
    out
}

/// One line of `cells`, `n` long from `start`, `stride` apart, grown by `reach` into `out`: a
/// window of 2 reach + 1 cells slides along it, its count of set cells kept as it goes.
fn grow_line(cells: &[bool], out: &mut [bool], start: usize, stride: usize, n: usize, reach: usize) {
    if n == 0 {
        return;
    }
    let at = |i: usize| start + i * stride;
    let mut count = 0usize;
    for i in 0..=reach.min(n - 1) {
        count += cells[at(i)] as usize;
    }
    for i in 0..n {
        out[at(i)] = count > 0;
        if i + reach + 1 < n {
            count += cells[at(i + reach + 1)] as usize;
        }
        if i >= reach {
            count -= cells[at(i - reach)] as usize;
        }
    }
}

/// One way the body could stand, and how well it would print so.
#[derive(Clone, Debug, PartialEq)]
pub struct Orientation {
    pub up: V3,
    /// Lower is better.
    pub cost: f64,
    /// The area facing down past the limit, off the bed (mm²).
    pub overhang: f64,
    /// The area on the bed (mm²).
    pub contact: f64,
    pub height: f64,
    /// It stands on a flat face of its own: its outward normal is -up.
    pub on_face: bool,
}

/// How well the body prints standing with `up` up. The cost is Tweaker-3's published idea, not its
/// code or its trained numbers: the area facing down past the limit, weighted by the square of how
/// far past it leans, over the area on the bed and its outline, so that a broad base pays for a
/// little overhang; and, with `lying`, a long part is kept lying down, so that its layers run along
/// it (an arm stood on end breaks between them).
pub fn cost(mesh: &Mesh, up: V3, lim: &Limits, lying: bool) -> Orientation {
    cost_of(&Shape::of(mesh), up, lim, lying)
}

/// What the cost of each way up reads of a mesh, worked out once for all of them: the triangles
/// across each edge, each triangle's normal and area, the whole area, the box's diagonal and the
/// main axes.
struct Shape<'a> {
    mesh: &'a Mesh,
    near: Vec<[Option<usize>; 3]>,
    normals: Vec<V3>,
    areas: Vec<f64>,
    total: f64,
    diag: f64,
    axes: [V3; 3],
}

impl<'a> Shape<'a> {
    fn of(mesh: &'a Mesh) -> Shape<'a> {
        let areas: Vec<f64> = (0..mesh.t.len()).map(|i| mesh.tri_area(i)).collect();
        Shape { mesh, near: mesh.neighbours(), normals: (0..mesh.t.len()).map(|i| mesh.normal(i)).collect(), total: areas.iter().sum::<f64>().max(1e-9), areas, diag: mesh.diagonal().max(1e-9), axes: mesh.axes() }
    }
}

/// [`cost`], of a mesh read once for every way up the search tries.
fn cost_of(shape: &Shape, up: V3, lim: &Limits, lying: bool) -> Orientation {
    let (mesh, near, total) = (shape.mesh, &shape.near, shape.total);
    let up = unit(up).unwrap_or([0.0, 0.0, 1.0]);
    let s = lim.overhang.to_radians().sin();
    let (lo, hi) = mesh.range(up);
    let mut contact = 0.0;
    let mut penalty = 0.0;
    let mut overhang = 0.0;
    let mut on_bed = vec![false; mesh.t.len()];
    for (i, bed) in on_bed.iter_mut().enumerate() {
        let n = shape.normals[i];
        let c = dot(n, up);
        let a = shape.areas[i];
        let h = mesh.corners(i).map(|q| dot(q, up) - lo).into_iter().fold(0.0f64, f64::max);
        if c < -0.999 && h <= lim.layer / 2.0 {
            contact += a;
            *bed = true;
        } else if c < -s {
            overhang += a;
            penalty += a * (1.0 + 4.0 * (-c - s) * (-c - s) / ((1.0 - s) * (1.0 - s)).max(1e-9));
        }
    }
    let contour: f64 = (0..mesh.t.len())
        .filter(|&i| on_bed[i])
        .flat_map(|i| (0..3).map(move |k| (i, k)))
        .filter(|&(i, k)| !near[i][k].is_some_and(|j| on_bed[j]))
        .map(|(i, k)| {
            let t = mesh.t[i];
            norm(sub(mesh.p[t[(k + 1) % 3] as usize], mesh.p[t[k] as usize]))
        })
        .sum();
    let over = penalty / total;
    let base = contact / total;
    let edge = contour / total.sqrt();
    let height = hi - lo;
    let mut cost = over * (1.0 + 1.0 / (1.0 + 10.0 * base + edge)) + 0.05 * (1.0 - base).max(0.0) + 0.02 * height / shape.diag;
    if lying {
        let axes = shape.axes;
        let (a0, a1) = (mesh.range(axes[0]), mesh.range(axes[1]));
        let long = a0.1 - a0.0;
        let elongation = if long > 1e-9 { 1.0 - (a1.1 - a1.0) / long } else { 0.0 };
        cost += 0.15 * elongation * dot(axes[0], up).powi(2);
    }
    Orientation { up, cost, overhang, contact, height, on_face: contact > 1e-6 }
}

/// The ways the body could stand, best first: down on each of its ten largest flat faces, and
/// along its main axes and the world's, each scored by [`cost`].
pub fn orientations(mesh: &Mesh, lim: &Limits, lying: bool) -> Vec<Orientation> {
    let shape = Shape::of(mesh);
    // Flat faces: triangles of one normal, by their area. A triangle joins the first cluster
    // within 1° of it, the clusters sought among those of nearly its normal (to a 64th, in each
    // coordinate), sorted, so that a mesh of many normals (a gear's flanks) is sorted, not searched
    // through for each triangle.
    let key = |n: V3| n.map(|c| (c * 64.0).round() as i32);
    let mut order: Vec<usize> = (0..mesh.t.len()).filter(|&i| norm(shape.normals[i]) >= 0.5).collect();
    order.sort_by_key(|&i| (key(shape.normals[i]), i));
    let mut clusters: Vec<(V3, f64, [i32; 3])> = Vec::new();
    let close = (1.0f64).to_radians().cos();
    for i in order {
        let (n, a) = (shape.normals[i], shape.areas[i]);
        let k = key(n);
        // The clusters made so far whose key is within one of this one's: those it could join.
        let near = |c: &(V3, f64, [i32; 3])| (0..3).all(|j| (c.2[j] - k[j]).abs() <= 1) && dot(c.0, n) > close;
        match clusters.iter_mut().rev().take(512).find(|c| near(c)) {
            Some(c) => c.1 += a,
            None => clusters.push((n, a, k)),
        }
    }
    clusters.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut ups: Vec<V3> = clusters.iter().take(10).map(|(n, _, _)| scale(*n, -1.0)).collect();
    let axes = shape.axes;
    for d in [[0.0, 0.0, 1.0], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, -1.0, 0.0]].into_iter().chain(axes.iter().flat_map(|a| [*a, scale(*a, -1.0)])) {
        ups.push(d);
    }
    let mut kept: Vec<V3> = Vec::new();
    for d in ups {
        if !kept.iter().any(|k| dot(*k, d) > (5.0f64).to_radians().cos()) {
            kept.push(d);
        }
    }
    let mut out: Vec<Orientation> = kept.into_iter().map(|d| cost_of(&shape, d, lim, lying)).collect();
    // Of ways that print as well, the one nearest +Z up, as the part was drawn.
    let key = |o: &Orientation| o.cost + 1e-4 * (1.0 - o.up[2]);
    out.sort_by(|a, b| key(a).total_cmp(&key(b)));
    out
}

/// The turn that takes `from` to `to`, in words: "turn 90° about X".
pub fn turn(from: V3, to: V3) -> String {
    let c = dot(from, to).clamp(-1.0, 1.0);
    let angle = c.acos().to_degrees();
    if angle < 0.5 {
        return "as it is".into();
    }
    let axis = unit(cross(from, to)).unwrap_or_else(|| {
        // Upside down: about any axis square to it.
        let (a, _) = print_axes(from);
        a
    });
    let names = [("X", [1.0, 0.0, 0.0]), ("Y", [0.0, 1.0, 0.0]), ("Z", [0.0, 0.0, 1.0])];
    for (name, a) in names {
        let d = dot(axis, a);
        if d.abs() > 0.9999 {
            let sign = if d < 0.0 { "-" } else { "" };
            return format!("turn {}° about {sign}{name}", round1(angle));
        }
    }
    format!("turn {}° about ({}, {}, {})", round1(angle), round2(axis[0]), round2(axis[1]), round2(axis[2]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{cuboid, cylinder, join, prism, with_hole};

    const UP: V3 = [0.0, 0.0, 1.0];

    fn limits() -> Limits {
        Limits::of(&omicore::settings::Printer::default())
    }

    fn run(mesh: &Mesh, hints: &Hints) -> Report {
        check(mesh, UP, mesh.range(UP).0, &limits(), hints, Passes::default(), &mut |pts: &[V3]| vec![None; pts.len()])
    }

    fn kinds(r: &Report) -> Vec<(&'static str, Severity)> {
        r.problems.iter().map(|p| (p.kind, p.severity)).collect()
    }

    /// A profile drawn in XZ (x along X, y up Z) pushed `depth` along Y.
    fn upright(outline: &[[f64; 2]], depth: f64) -> Mesh {
        let m = prism(outline, 0.0, depth);
        Mesh { p: m.p.iter().map(|q| [q[0], q[2], q[1]]).collect(), t: m.t.iter().map(|t| [t[0], t[2], t[1]]).collect() }
    }

    #[test]
    fn a_box_prints_without_support() {
        let r = run(&cuboid([0.0; 3], [40.0, 20.0, 10.0]), &Hints::default());
        assert!(r.problems.is_empty(), "{:?}", r.problems);
        assert_eq!(r.status(), "prints without support");
        assert!((r.height - 10.0).abs() < 1e-9);
    }

    #[test]
    fn a_shelf_sticking_out_of_a_wall_is_held_on_one_side() {
        // A wall 5 thick and 30 tall with a shelf 20 long, 4 thick, at 20 up: an L upside down.
        let l = [[0.0, 0.0], [5.0, 0.0], [5.0, 20.0], [25.0, 20.0], [25.0, 24.0], [5.0, 24.0], [5.0, 30.0], [0.0, 30.0]];
        let r = run(&upright(&l, 10.0), &Hints::default());
        let shelf = r.problems.iter().find(|p| p.kind == "shelf").unwrap_or_else(|| panic!("{:?}", r.problems));
        assert_eq!(shelf.severity, Severity::Error);
        assert!((shelf.area - 200.0).abs() < 1e-6 && (shelf.value - 20.0).abs() < 1e-9);
        assert!(shelf.fixes[0].contains("gusset"));
        assert_eq!(r.status(), "needs support");
        // With a 45° gusset under it, it prints.
        let gusset = [[0.0, 0.0], [5.0, 0.0], [5.0, 4.0], [25.0, 24.0], [5.0, 24.0], [5.0, 30.0], [0.0, 30.0]];
        let r = run(&upright(&gusset, 10.0), &Hints::default());
        assert_eq!(r.errors(), 0, "{:?}", r.problems);
    }

    #[test]
    fn a_bridge_between_two_pillars_is_fine_short_and_long_past_the_limit() {
        // Two pillars 5 wide, 10 tall, a span between them, and a bar 2 thick over them.
        let bar = |span: f64| vec![[0.0, 0.0], [5.0, 0.0], [5.0, 10.0], [5.0 + span, 10.0], [5.0 + span, 0.0], [10.0 + span, 0.0], [10.0 + span, 12.0], [0.0, 12.0]];
        assert!(run(&upright(&bar(4.0), 8.0), &Hints::default()).problems.is_empty());
        let r = run(&upright(&bar(8.0), 8.0), &Hints::default());
        assert_eq!(kinds(&r), [("bridge", Severity::Warning)]);
        assert!((r.problems[0].value - 8.0).abs() < 0.3, "{:?}", r.problems[0]);
        assert_eq!(r.status(), "prints without support, with warnings");
        assert_eq!(kinds(&run(&upright(&bar(14.0), 8.0), &Hints::default())), [("bridge", Severity::Error)]);
        // The bridge ladder probes its long bridges: they are what it measures.
        let probe = Hints { probe: Some(Probe::Bridges), ..Hints::default() };
        assert_eq!(kinds(&run(&upright(&bar(14.0), 8.0), &probe)), [("probe", Severity::Info)]);
    }

    #[test]
    fn a_floating_block_is_an_island_and_a_steep_face_an_overhang() {
        let floating = join(&[cuboid([0.0; 3], [10.0, 10.0, 10.0]), cuboid([20.0, 0.0, 5.0], [30.0, 10.0, 8.0])]);
        let r = run(&floating, &Hints::default());
        assert_eq!(kinds(&r), [("island", Severity::Error)]);
        // A wedge whose underside leans 60° from vertical, held at its foot.
        let a = 60f64.to_radians();
        let wedge = [[0.0, 0.0], [5.0, 0.0], [5.0 + 10.0 * a.tan(), 10.0], [0.0, 10.0]];
        let r = run(&upright(&wedge, 6.0), &Hints::default());
        let o = &r.problems[0];
        assert_eq!((o.kind, o.severity), ("overhang", Severity::Error));
        assert!((o.value - 60.0).abs() < 0.1 && (o.limit - 46.4).abs() < 0.1, "{o:?}");
        // At 40° it prints.
        let b = 40f64.to_radians();
        let fine = [[0.0, 0.0], [5.0, 0.0], [5.0 + 10.0 * b.tan(), 10.0], [0.0, 10.0]];
        assert!(run(&upright(&fine, 6.0), &Hints::default()).problems.is_empty());
        // The overhang fan probes its steep wedges.
        let probe = Hints { probe: Some(Probe::Overhangs), ..Hints::default() };
        assert_eq!(run(&upright(&wedge, 6.0), &probe).errors(), 0);
    }

    #[test]
    fn a_hole_lying_down_is_judged_by_its_size_and_its_top() {
        // A 12-sided hole Ø6 along Y through a block, its axis at z = 10.
        let ring: Vec<[f64; 2]> = (0..24).map(|k| {
            let a = std::f64::consts::TAU * k as f64 / 24.0;
            [20.0 + 3.0 * a.cos(), 10.0 + 3.0 * a.sin()]
        }).collect();
        // Drawn in XZ and pushed along Y: the hole runs along Y.
        let block = with_hole([0.0, 0.0, 0.0], [40.0, 20.0, 10.0], &ring.iter().map(|q| [q[0], q[1] - 10.0 + 5.0]).collect::<Vec<_>>());
        // with_hole drills along Z; turn the block so the hole lies along Y.
        let m = Mesh { p: block.p.iter().map(|q| [q[0], q[2], q[1] + 5.0]).collect(), t: block.t.iter().map(|t| [t[0], t[2], t[1]]).collect() };
        let cyl = |round_top| Cylinder { name: "F2:side".into(), origin: [20.0, 0.0, 10.0], axis: [0.0, 1.0, 0.0], radius: 3.0, hole: true, round_top, blend: false };
        let r = run(&m, &Hints { cylinders: vec![cyl(Some(true))], ..Hints::default() });
        let hole = r.problems.iter().find(|p| p.kind == "hole").unwrap_or_else(|| panic!("{:?}", r.problems));
        assert_eq!(hole.severity, Severity::Error, "Ø6 is over the 5 mm bridge: an error");
        assert!(hole.fixes[0].contains("teardrop"));
        assert!(!r.problems.iter().any(|p| p.kind == "overhang"), "its roof is the hole's, not an overhang");
        // A teardrop: fine.
        assert!(run(&m, &Hints { cylinders: vec![cyl(Some(false))], ..Hints::default() }).problems.iter().all(|p| p.kind != "hole"));
        // Ø3 or less stays round.
        let small = Cylinder { radius: 1.5, ..cyl(Some(true)) };
        assert!(run(&m, &Hints { cylinders: vec![small], ..Hints::default() }).problems.iter().all(|p| p.kind != "hole"));
    }

    #[test]
    fn thin_walls_and_narrow_gaps_are_found() {
        // Two slabs 0.6 thick standing 0.2 apart: two thin walls and a gap that fuses.
        let m = join(&[cuboid([0.0; 3], [0.6, 20.0, 10.0]), cuboid([0.8, 0.0, 0.0], [1.4, 20.0, 10.0])]);
        let r = run(&m, &Hints::default());
        let walls: Vec<&Problem> = r.problems.iter().filter(|p| p.kind == "wall").collect();
        assert!(!walls.is_empty() && walls.iter().all(|w| w.severity == Severity::Warning && (w.value - 0.6).abs() < 1e-6), "{walls:?}");
        let gap = r.problems.iter().find(|p| p.kind == "gap").unwrap_or_else(|| panic!("{:?}", r.problems));
        assert!((gap.value - 0.2).abs() < 1e-6 && gap.severity == Severity::Error);
        // One line thick: an error.
        let r = run(&cuboid([0.0; 3], [0.3, 20.0, 10.0]), &Hints::default());
        assert!(r.problems.iter().any(|p| p.kind == "wall" && p.severity == Severity::Error));
    }

    #[test]
    fn faces_closing_in_to_an_inside_corner_leave_no_gap() {
        // A block 20 x 20 x 10 with a V-notch down its top, 1 mm wide at the top and closing to an
        // edge 8 mm down; the last 0.06 mm of each side of the notch is a strip of its own, as a
        // mesher leaves faces near an edge (the 30° worm's thread flank meeting its end chamfer).
        // A ray from that strip meets the other side across the corner at 0.005 mm: no gap, the
        // faces meet. Higher up the notch is 0.33 mm wide and more, wider than the gap.
        let notch = [[0.0, 0.0], [20.0, 0.0], [20.0, 10.0], [10.5, 10.0], [10.00375, 2.06], [10.0, 2.0], [9.99625, 2.06], [9.5, 10.0], [0.0, 10.0]];
        let r = check(&upright(&notch, 20.0), UP, 0.0, &limits(), &Hints::default(), Passes { walls: true, slices: false, necks: false }, &mut |pts: &[V3]| vec![None; pts.len()]);
        assert!(!r.problems.iter().any(|p| p.kind == "gap"), "{:?}", r.problems.iter().filter(|p| p.kind == "gap").collect::<Vec<_>>());
        // Two faces of one body 0.2 mm apart across a slot are a gap all the same.
        let slot = [[0.0, 0.0], [20.0, 0.0], [20.0, 10.0], [10.1, 10.0], [10.1, 2.0], [9.9, 2.0], [9.9, 10.0], [0.0, 10.0]];
        let r = check(&upright(&slot, 20.0), UP, 0.0, &limits(), &Hints::default(), Passes { walls: true, slices: false, necks: false }, &mut |pts: &[V3]| vec![None; pts.len()]);
        let gap = r.problems.iter().find(|p| p.kind == "gap").unwrap_or_else(|| panic!("{:?}", kinds(&r)));
        assert!((gap.value - 0.2).abs() < 1e-6, "{gap:?}");
    }

    #[test]
    fn the_two_sides_of_a_knife_edge_are_no_wall() {
        // A block 20 x 20 x 10 with a knife edge along its top, 0.03 mm tall and 0.0053 mm wide at
        // its foot, its sides 10° apart: what is left where an end chamfer grazes a thread's flank
        // (the steepest worm's, 3 starts on q = 5.2). A ray from either side meets the other at
        // once, under 0.01 mm: the sides meet there, in an edge, and leave no wall to print.
        let knife = |foot: f64, tall: f64| vec![[0.0, 0.0], [20.0, 0.0], [20.0, 10.0], [10.0 + foot, 10.0], [10.0 + foot / 2.0, 10.0 + tall], [10.0, 10.0], [0.0, 10.0]];
        let r = run(&upright(&knife(0.0053, 0.03), 20.0), &Hints::default());
        assert!(!r.problems.iter().any(|p| p.kind == "wall"), "{:?}", r.problems.iter().filter(|p| p.kind == "wall").collect::<Vec<_>>());
        // A fin 3 mm tall that tapers to an edge from 0.5 mm at its foot is thin where it is
        // thicker than that.
        let r = run(&upright(&knife(0.5, 3.0), 20.0), &Hints::default());
        let wall = r.problems.iter().find(|p| p.kind == "wall").unwrap_or_else(|| panic!("{:?}", kinds(&r)));
        assert!(wall.severity == Severity::Error && wall.value >= NEAR_ZERO && wall.value < 0.5, "{wall:?}");
    }

    #[test]
    fn a_ray_across_a_corner_to_a_face_beside_it_measures_no_wall() {
        // A module 1 worm's end in its axial section (along X; its radius along Y), pushed 10 along
        // Z: the core out to the thread's root at 4.75, its end face at x = 0 up to 4.65 and a 45°
        // chamfer from there; the last tooth, cut by the chamfer, leaves a ridge whose flank by the
        // root faces the end face 160° apart, then a root gap and the next tooth. A ray from the
        // flank runs 0.67 mm through the core's corner to the end face, but the body goes on
        // beside it: a ray back from the end face runs on along the core. No wall.
        let end = [[0.0, 0.0], [20.0, 0.0], [20.0, 7.0], [1.3, 7.0], [1.3, 4.75], [0.65, 4.75], [0.616, 4.844], [0.504, 5.154], [0.0, 4.65]];
        let r = run(&prism(&end, 0.0, 10.0), &Hints::default());
        assert!(!r.problems.iter().any(|p| p.kind == "wall"), "{:?}", r.problems.iter().filter(|p| p.kind == "wall").collect::<Vec<_>>());
        // A plate 0.6 thick standing out of the block's top is thin both ways.
        let plate = [[0.0, 0.0], [20.0, 0.0], [20.0, 5.0], [10.6, 5.0], [10.6, 9.0], [10.0, 9.0], [10.0, 5.0], [0.0, 5.0]];
        let r = run(&prism(&plate, 0.0, 10.0), &Hints::default());
        assert!(r.problems.iter().any(|p| p.kind == "wall" && (p.value - 0.6).abs() < 1e-6), "{:?}", kinds(&r));
    }

    #[test]
    fn a_tooth_whose_flanks_close_in_is_thin_where_it_ends_in_a_land() {
        // A tooth 1 mm wide at its root on a bar, 1.5 tall, its flanks closing in at 15° each to a
        // tip land 0.2 mm wide, as a 64P gear's do: its flanks' normals are 150° apart, not
        // nearly opposite, yet its upper part is thinner than two lines, its tip than one.
        let tooth = |land: f64| vec![[0.0, 0.0], [10.0, 0.0], [10.0, 2.0], [5.5, 2.0], [5.0 + land / 2.0, 3.5], [5.0 - land / 2.0, 3.5], [4.5, 2.0], [0.0, 2.0]];
        let r = run(&upright(&tooth(0.2), 3.0), &Hints::default());
        let wall = r.problems.iter().find(|p| p.kind == "wall").unwrap_or_else(|| panic!("{:?}", kinds(&r)));
        assert!(wall.severity == Severity::Error && wall.value < lim_line(), "{wall:?}");
        // A tooth that comes to a point narrows to an edge, which prints as it is: no wall.
        let pointed = [[0.0, 0.0], [10.0, 0.0], [10.0, 2.0], [5.5, 2.0], [5.0, 3.5], [4.5, 2.0], [0.0, 2.0]];
        assert!(!run(&upright(&pointed, 3.0), &Hints::default()).problems.iter().any(|p| p.kind == "wall"), "{:?}", kinds(&run(&upright(&pointed, 3.0), &Hints::default())));
    }

    fn lim_line() -> f64 {
        limits().line
    }

    #[test]
    fn a_thin_fin_of_small_triangles_beside_a_large_mesh_is_found() {
        // A drum of 9600 triangles, each larger than any of a fin's 12 beside it, 0.3 mm thick:
        // every triangle's middle is cast from, not only the largest six thousand's.
        let drum = cylinder([0.0, 0.0, 0.0], [0.0, 0.0, 100.0], 50.0, 2400);
        let fin = cuboid([60.0, 0.0, 0.0], [60.3, 2.0, 2.0]);
        assert!((0..fin.t.len()).all(|i| fin.tri_area(i) < (0..drum.t.len()).map(|j| drum.tri_area(j)).fold(f64::INFINITY, f64::min)));
        let r = run(&join(&[drum, fin]), &Hints::default());
        assert!(r.problems.iter().any(|p| p.kind == "wall" && (p.value - 0.3).abs() < 1e-6 && p.lo[0] >= 59.9), "{:?}", kinds(&r));
    }

    /// The surface of the solid cells of a grid whose lines lie at `xs`, `ys` and `zs`: each face
    /// between a solid cell and an empty one (or the outside) two triangles, wound outward, their
    /// corners shared.
    fn cells(xs: &[f64], ys: &[f64], zs: &[f64], solid: impl Fn([usize; 3]) -> bool) -> Mesh {
        let n = [xs.len() - 1, ys.len() - 1, zs.len() - 1];
        let p: Vec<V3> = (0..zs.len()).flat_map(|k| (0..ys.len()).flat_map(move |j| (0..xs.len()).map(move |i| [xs[i], ys[j], zs[k]]))).collect();
        let at = |c: [usize; 3]| (c[0] + xs.len() * (c[1] + ys.len() * c[2])) as u32;
        let is = |c: [i64; 3]| (0..3).all(|a| c[a] >= 0 && (c[a] as usize) < n[a]) && solid(c.map(|x| x as usize));
        let mut t = Vec::new();
        for k in 0..n[2] {
            for j in 0..n[1] {
                for i in 0..n[0] {
                    let c = [i, j, k];
                    if !solid(c) {
                        continue;
                    }
                    for axis in 0..3 {
                        let (b, d) = ((axis + 1) % 3, (axis + 2) % 3);
                        for high in [false, true] {
                            let mut other = c.map(|x| x as i64);
                            other[axis] += if high { 1 } else { -1 };
                            if is(other) {
                                continue;
                            }
                            // The face's corners round its plane, b then d, counter-clockwise
                            // seen from outside.
                            let corner = |db: usize, dd: usize| {
                                let mut q = c;
                                q[axis] += high as usize;
                                q[b] += db;
                                q[d] += dd;
                                at(q)
                            };
                            let quad = [corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)];
                            let quad = if high { quad } else { [quad[0], quad[3], quad[2], quad[1]] };
                            t.push([quad[0], quad[1], quad[2]]);
                            t.push([quad[0], quad[2], quad[3]]);
                        }
                    }
                }
            }
        }
        Mesh { p, t }
    }

    #[test]
    fn a_hanging_holes_bridge_layers_print_however_wide_the_void() {
        // A block 30 x 30 x 10 with a pocket 14 x 14 x 3 opening on the bed, and a hole 4 x 4
        // going on up from it on bridge layers, as omicore's hanging hole lays them (here square
        // to the axes): the first, at 3 mm, leaves a slot 4 mm wide across the pocket, the second
        // closes the slot to a square. The first layer's two bridges span the pocket, 14 mm, past
        // twice the 5 mm limit: they print, sagging on a printer that bridges no further.
        let lines = [0.0, 8.0, 13.0, 17.0, 22.0, 30.0];
        let zs = [0.0, 3.0, 3.2, 3.4, 10.0];
        let pocket = |c: [usize; 3]| (1..=3).contains(&c[0]) && (1..=3).contains(&c[1]);
        let hung = cells(&lines, &lines, &zs, |c| !(c[2] == 0 && pocket(c) || c[2] == 1 && pocket(c) && c[1] == 2 || c[2] >= 2 && c[0] == 2 && c[1] == 2));
        assert!((hung.volume() - (9000.0 - 14.0 * 14.0 * 3.0 - 14.0 * 4.0 * 0.2 - 16.0 * 6.8)).abs() < 1e-6, "{}", hung.volume());
        let r = check(&hung, UP, 0.0, &limits(), &Hints::default(), Passes { walls: false, slices: false, necks: false }, &mut |pts: &[V3]| vec![None; pts.len()]);
        assert_eq!(kinds(&r), [("bridge", Severity::Warning), ("bridge", Severity::Warning)], "{:?}", r.problems);
        assert!(r.problems.iter().all(|p| p.value == 14.0 && p.what.contains("bridge layers")), "{:?}", r.problems);
        // Without the second layer, the slot going on up: the bridges beside it are flat bridges
        // 14 mm long held at their ends only, past twice the limit.
        let slot = cells(&lines, &lines, &zs, |c| !(c[2] == 0 && pocket(c) || c[2] >= 1 && pocket(c) && c[1] == 2));
        let r = check(&slot, UP, 0.0, &limits(), &Hints::default(), Passes { walls: false, slices: false, necks: false }, &mut |pts: &[V3]| vec![None; pts.len()]);
        assert!(r.problems.iter().any(|p| p.kind == "bridge" && p.severity == Severity::Error && p.value == 14.0), "{:?}", r.problems);
    }

    #[test]
    fn a_wide_hanging_hole_is_known_by_the_layer_over_its_slot() {
        // As above, the hole 8 x 8: the first layer's slot is 8 mm wide across the 14 mm pocket,
        // and the second layer's bridges, across the slot either side of the square, reach only
        // its last 3 mm at each end, the square between them. The first layer is a bridge layer
        // all the same, and sags.
        let lines = [0.0, 8.0, 11.0, 19.0, 22.0, 30.0];
        let zs = [0.0, 3.0, 3.2, 3.4, 10.0];
        let pocket = |c: [usize; 3]| (1..=3).contains(&c[0]) && (1..=3).contains(&c[1]);
        let hung = cells(&lines, &lines, &zs, |c| !(c[2] == 0 && pocket(c) || c[2] == 1 && pocket(c) && c[1] == 2 || c[2] >= 2 && c[0] == 2 && c[1] == 2));
        let r = check(&hung, UP, 0.0, &limits(), &Hints::default(), Passes { walls: false, slices: false, necks: false }, &mut |pts: &[V3]| vec![None; pts.len()]);
        assert_eq!(r.errors(), 0, "{:?}", r.problems);
        assert_eq!(r.problems.iter().filter(|p| p.what.contains("bridge layers") && p.value == 14.0).count(), 2, "{:?}", r.problems);
    }

    #[test]
    fn a_speck_of_a_gap_is_none() {
        // A speck 0.05 mm across, 0.1 mm off a block's side: under any line, nothing to fuse.
        let m = join(&[cuboid([0.0; 3], [20.0, 20.0, 10.0]), cuboid([20.1, 5.0, 5.0], [20.15, 5.05, 5.05])]);
        let r = check(&m, UP, 0.0, &limits(), &Hints::default(), Passes { walls: true, slices: false, necks: false }, &mut |pts: &[V3]| vec![None; pts.len()]);
        assert!(!r.problems.iter().any(|p| p.kind == "gap"), "{:?}", r.problems.iter().filter(|p| p.kind == "gap").collect::<Vec<_>>());
    }

    #[test]
    fn a_point_facing_down_in_mid_air_is_found_by_the_slices() {
        // A cone point down, 30° from vertical, hanging under a block: no face leans past the
        // limit, but its tip starts in mid-air.
        let block = cuboid([-10.0, -10.0, 20.0], [10.0, 10.0, 24.0]);
        let mut cone = cylinder([0.0, 0.0, 10.0], [0.0, 0.0, 20.0], 10.0 * 30f64.to_radians().tan(), 32);
        // Pull the bottom ring to a point.
        let n = 32;
        for k in 0..n {
            cone.p[k] = [0.0, 0.0, 10.0];
        }
        let base = cuboid([-1.0, -1.0, 0.0], [1.0, 1.0, 1.0]);
        let m = join(&[block, cone, base]);
        let r = check(&m, UP, 0.0, &limits(), &Hints::default(), Passes { walls: false, slices: true, necks: true }, &mut |pts: &[V3]| vec![None; pts.len()]);
        assert!(r.problems.iter().any(|p| p.kind == "mid-air" && (p.value - 10.0).abs() < 1.0), "{:?}", kinds(&r));
    }

    #[test]
    fn a_thin_wall_beside_a_point_in_mid_air_does_not_hide_it() {
        // The cone point hanging under a block, and beside it a fin 0.6 mm thick on the bed, 0.8 mm
        // from the cone's axis and 11 tall: a thin wall, a warning whose box holds the point.
        let block = cuboid([-10.0, -10.0, 20.0], [10.0, 10.0, 24.0]);
        let mut cone = cylinder([0.0, 0.0, 10.0], [0.0, 0.0, 20.0], 10.0 * 30f64.to_radians().tan(), 32);
        for k in 0..32 {
            cone.p[k] = [0.0, 0.0, 10.0];
        }
        let fin = cuboid([-15.0, 0.8, 0.0], [15.0, 1.4, 11.0]);
        let r = run(&join(&[block, cone, fin]), &Hints::default());
        let wall = r.problems.iter().find(|p| p.kind == "wall").unwrap_or_else(|| panic!("{:?}", kinds(&r)));
        assert!(wall.severity == Severity::Warning && wall.lo[1] - 1.0 <= 0.0 && wall.hi[2] >= 10.0, "{wall:?}");
        // The point still starts in mid-air: an error of its own.
        assert!(r.problems.iter().any(|p| p.kind == "mid-air" && (p.value - 10.0).abs() < 1.0), "{:?}", kinds(&r));
    }

    /// A cone 1 tall widening upwards from radius `r` to `big`, `n` facets round, its top ring
    /// turned half a facet from its bottom one as a mesher leaves a chamfer: its facets lean either
    /// side of the cone's own lean.
    fn staggered_cone(r: f64, big: f64, n: usize) -> Mesh {
        let at = |radius: f64, a: f64, z: f64| [radius * a.cos(), radius * a.sin(), z];
        let step = std::f64::consts::TAU / n as f64;
        let mut p: Vec<V3> = (0..n).map(|k| at(r, k as f64 * step, 0.0)).collect();
        p.extend((0..n).map(|k| at(big, (k as f64 + 0.5) * step, 1.0)));
        p.push([0.0, 0.0, 0.0]);
        p.push([0.0, 0.0, 1.0]);
        let (n32, bc, tc) = (n as u32, 2 * n as u32, 2 * n as u32 + 1);
        let mut t = Vec::new();
        for k in 0..n32 {
            let j = (k + 1) % n32;
            t.push([k, j, n32 + k]);
            t.push([n32 + k, j, n32 + j]);
            t.push([bc, j, k]);
            t.push([tc, n32 + k, n32 + j]);
        }
        Mesh { p, t }
    }

    #[test]
    fn a_cone_cut_into_facets_is_judged_by_its_mean_lean() {
        // Twelve facets round, leaning about 48° and 43° in turn: some past the 46.4° limit, the
        // cone as a whole within it.
        let cone = staggered_cone(2.094, 3.133, 12);
        let leans: Vec<f64> = (0..48).step_by(4).flat_map(|k| [lean(cone.normal(k), UP), lean(cone.normal(k + 1), UP)]).collect();
        assert!(leans.iter().any(|a| *a > 47.0) && leans.iter().any(|a| *a < 44.0), "{leans:?}");
        let r = run(&cone, &Hints::default());
        assert!(!r.problems.iter().any(|p| p.kind == "overhang"), "{:?}", r.problems);
        // Wider, every facet past 52°: an overhang.
        let r = run(&staggered_cone(2.094, 3.6, 12), &Hints::default());
        assert!(r.problems.iter().any(|p| p.kind == "overhang" && p.severity == Severity::Error), "{:?}", r.problems);
    }

    /// A round block `outer` wide and 4 tall with a hollow opening on the bed: a cone `n` facets
    /// round narrowing from radius `mouth` on the bed to `roof` `h` up, its top ring turned half a
    /// facet as a mesher leaves it, under a flat roof there.
    fn coned_hollow(mouth: f64, roof: f64, h: f64, n: usize) -> Mesh {
        let (outer, top) = (mouth + 3.0, 4.0);
        let at = |radius: f64, a: f64, z: f64| [radius * a.cos(), radius * a.sin(), z];
        let step = std::f64::consts::TAU / n as f64;
        let ring = |radius: f64, z: f64, turn: f64| (0..n).map(move |k| at(radius, (k as f64 + turn) * step, z));
        let mut p: Vec<V3> = ring(outer, 0.0, 0.0).chain(ring(outer, top, 0.0)).chain(ring(mouth, 0.0, 0.0)).chain(ring(roof, h, 0.5)).collect();
        p.push([0.0, 0.0, top]);
        p.push([0.0, 0.0, h]);
        let n32 = n as u32;
        let (a, b, c, d, tc, rc) = (0, n32, 2 * n32, 3 * n32, 4 * n32, 4 * n32 + 1);
        let mut t = Vec::new();
        for k in 0..n32 {
            let j = (k + 1) % n32;
            t.extend([[a + k, a + j, b + k], [b + k, a + j, b + j], [tc, b + k, b + j]]);
            t.extend([[a + k, c + k, a + j], [a + j, c + k, c + j]]);
            t.extend([[c + k, d + k, c + j], [d + k, d + j, c + j], [rc, d + j, d + k]]);
        }
        Mesh { p, t }
    }

    /// A hollow open on the bed, `n` sides round: a wall of radius `mouth` rising `wall`, then a
    /// ring narrowing to `roof` over `h` more, then a flat roof.
    fn ringed_hollow(mouth: f64, roof: f64, wall: f64, h: f64, n: usize) -> Mesh {
        let (outer, top) = (mouth + 3.0, wall + h + 3.0);
        let at = |radius: f64, a: f64, z: f64| [radius * a.cos(), radius * a.sin(), z];
        let step = std::f64::consts::TAU / n as f64;
        let ring = |radius: f64, z: f64| (0..n).map(move |k| at(radius, k as f64 * step, z));
        let mut p: Vec<V3> = ring(outer, 0.0).chain(ring(outer, top)).chain(ring(mouth, 0.0)).chain(ring(mouth, wall)).chain(ring(roof, wall + h)).collect();
        p.push([0.0, 0.0, top]);
        p.push([0.0, 0.0, wall + h]);
        let n32 = n as u32;
        let (a, b, c, e, d, tc, rc) = (0, n32, 2 * n32, 3 * n32, 4 * n32, 5 * n32, 5 * n32 + 1);
        let mut t = Vec::new();
        for k in 0..n32 {
            let j = (k + 1) % n32;
            t.extend([[a + k, a + j, b + k], [b + k, a + j, b + j], [tc, b + k, b + j]]);
            t.extend([[a + k, c + k, a + j], [a + j, c + k, c + j]]);
            t.extend([[c + k, e + k, c + j], [e + k, e + j, c + j]]);
            t.extend([[e + k, d + k, e + j], [d + k, d + j, e + j], [rc, d + j, d + k]]);
        }
        Mesh { p, t }
    }

    #[test]
    fn a_flat_roof_with_a_ring_leaning_far_past_the_limit_bridges_the_ring_too() {
        // A roof 4.8 mm across, ringed by a face leaning 80° that reaches 0.84 mm out from it
        // (dropping 0.15 mm, within the layer under the roof), on a wall 3 mm high: the roof's layer
        // spans 4.8 mm and the ring's 0.84 mm either side, less the 0.15 mm its drop holds at the
        // 46.4° limit: 6.2 mm, past the 5 mm limit.
        let h = 0.84 / 80f64.to_radians().tan();
        let hollow = ringed_hollow(2.4 + 0.84, 2.4, 3.0, h, 64);
        let leans: Vec<f64> = (0..hollow.t.len()).map(|i| lean(hollow.normal(i), UP)).filter(|a| *a > 46.4 && *a < 89.0).collect();
        assert!(leans.iter().all(|a| (a - 80.0).abs() < 0.5), "{leans:?}");
        let r = run(&hollow, &Hints::default());
        let bridge = r.problems.iter().find(|p| p.kind == "bridge").unwrap_or_else(|| panic!("{:?}", r.problems));
        assert!((bridge.value - 6.2).abs() <= 0.1, "{bridge:?}");
        // The same roof on a ring leaning 45°, reaching 0.84 mm over 0.84 mm: within the limit, its
        // own layers hold it; the roof a bridge under the limit.
        let r = run(&ringed_hollow(2.4 + 0.84, 2.4, 3.0, 0.84, 64), &Hints::default());
        assert!(!r.problems.iter().any(|p| p.kind == "bridge" || p.kind == "overhang"), "{:?}", r.problems);
        // A ring leaning 60°, reaching 0.84 mm over 0.48 mm: of its first layer, 0.35 mm out less
        // the 0.21 mm the limit's lean holds, 0.14 mm either side: the roof's span 5.1 mm.
        let r = run(&ringed_hollow(2.4 + 0.84, 2.4, 3.0, 0.84 / 60f64.to_radians().tan(), 64), &Hints::default());
        let bridge = r.problems.iter().find(|p| p.kind == "bridge").unwrap_or_else(|| panic!("{:?}", r.problems));
        assert!((bridge.value - 5.1).abs() <= 0.1, "{bridge:?}");
    }

    #[test]
    fn a_flat_roof_on_a_45_degree_cone_cut_into_facets_is_a_bridge_however_its_facets_lean() {
        // The cone's facets lean about 48° and 43° in turn, some past the 46.4° limit, the cone
        // within it; its roof 4.2 mm across, a bridge under the 5 mm limit: nothing to find, as
        // on a cone whose facets all lean within the limit.
        let hollow = coned_hollow(3.133, 2.094, 1.0, 12);
        let steep: Vec<f64> = (0..hollow.t.len()).map(|i| lean(hollow.normal(i), UP)).filter(|a| *a > 46.4 && *a < 89.0).collect();
        assert!(!steep.is_empty(), "no facet leans past the limit");
        let r = run(&hollow, &Hints::default());
        assert!(r.problems.is_empty(), "{:?}", r.problems);
        // The cone leaning 52° and more: an overhang, the roof still a bridge.
        let r = run(&coned_hollow(3.6, 2.094, 1.0, 12), &Hints::default());
        assert!(r.problems.iter().any(|p| p.kind == "overhang" && p.severity == Severity::Error && p.value > 50.0), "{:?}", r.problems);
        // The roof 6.1 mm across its twelve sides' flats: past the 5 mm limit, a bridge too long.
        let r = run(&coned_hollow(4.18, 3.14, 1.0, 12), &Hints::default());
        assert!(r.problems.iter().any(|p| p.kind == "bridge" && (p.value - 6.1).abs() < 0.05), "{:?}", r.problems);
        // A flat bottom that the faces round it rise from, as a round underside's, stays with them:
        // a cone leaning 60° widening up from a flat 4 mm across, under a block, is a face leaning
        // 90° at its bottom, not a bridge held by nothing beside an overhang.
        let block = cuboid([-10.0, -10.0, 14.0], [10.0, 10.0, 18.0]);
        let mut cone = cylinder([0.0, 0.0, 10.0], [0.0, 0.0, 14.0], 2.0, 32);
        for k in 32..64 {
            let a = std::f64::consts::TAU * (k - 32) as f64 / 32.0;
            cone.p[k] = [(2.0 + 4.0 * 60f64.to_radians().tan()) * a.cos(), (2.0 + 4.0 * 60f64.to_radians().tan()) * a.sin(), 14.0];
        }
        let m = join(&[block, cone, cuboid([-1.0, -1.0, 0.0], [1.0, 1.0, 10.0])]);
        let r = run(&m, &Hints::default());
        assert!(r.problems.iter().any(|p| p.kind == "overhang" && p.severity == Severity::Error && p.value > 89.0), "{:?}", r.problems);
    }

    #[test]
    fn a_steep_strip_is_judged_by_its_own_lean_not_its_surfaces() {
        // An underside rising at 45° from the bed with a strip at 62° across it, a twentieth of
        // its width: the surface leans 45.85° on average (3.7° spread), within the 46.4° limit,
        // but the strip itself leans 62°.
        let s = 62f64.to_radians();
        let (a, b) = ([15.0, 10.0], [15.0 + 1.49 * s.sin(), 10.0 + 1.49 * s.cos()]);
        let underside = [[0.0, 0.0], [5.0, 0.0], a, b, [b[0] + 10.0, b[1] + 10.0], [b[0] + 10.0, b[1] + 13.0], [0.0, b[1] + 13.0]];
        let r = run(&upright(&underside, 10.0), &Hints::default());
        let o = r.problems.iter().find(|p| p.kind == "overhang").unwrap_or_else(|| panic!("{:?}", r.problems));
        assert!((o.value - 62.0).abs() < 0.1 && o.severity == Severity::Error, "{o:?}");
        // The same surface without the strip prints.
        let plain = [[0.0, 0.0], [5.0, 0.0], [b[0] + 10.0, b[0] + 5.0], [b[0] + 10.0, b[0] + 8.0], [0.0, b[0] + 8.0]];
        assert!(run(&upright(&plain, 10.0), &Hints::default()).problems.is_empty());
    }

    #[test]
    fn a_free_edge_is_carried_when_it_runs_straight_or_gently_from_held_to_held() {
        // An arc of 80° in eight pieces turns 10° at each corner; a U turns 90° twice.
        let arc: Vec<V3> = (0..=8).map(|k| {
            let a = (50.0 + 10.0 * k as f64).to_radians();
            [2.0 * a.cos(), 2.0 * a.sin(), 0.0]
        }).collect();
        let u = vec![[0.0, 0.0, 0.0], [0.0, 2.0, 0.0], [10.0, 2.0, 0.0], [10.0, 0.0, 0.0]];
        for (points, gentle) in [(arc, true), (u, false)] {
            let mesh = Mesh { p: points.clone(), t: Vec::new() };
            let run: Vec<(u32, u32, bool)> = (0..points.len() as u32 - 1).map(|k| (k, k + 1, false)).collect();
            assert_eq!(smooth(&mesh, &run), gentle, "{points:?}");
        }
        // A sliver along a held edge is narrow; a shelf's free side 2 mm out is not.
        let held = ([0.0, 0.0, 0.0], [10.0, 0.0, 0.0], true);
        assert!(narrow(&[held, ([10.0, 0.0, 0.0], [5.0, 0.3, 0.0], false), ([5.0, 0.3, 0.0], [0.0, 0.0, 0.0], false)], 0.42));
        assert!(!narrow(&[held, ([10.0, 0.0, 0.0], [10.0, 2.0, 0.0], false), ([10.0, 2.0, 0.0], [0.0, 2.0, 0.0], false), ([0.0, 2.0, 0.0], [0.0, 0.0, 0.0], false)], 0.42));
    }

    #[test]
    fn a_sharp_edge_is_no_thin_floor() {
        // A ramp 20 long rising at 45° from the bed to 10 high: at its foot the bed face and the
        // ramp close in at 45°, as round a coin hole's rim. That is an edge, which prints layer by
        // layer as it is, not a floor or a wall too thin to print.
        // Its bed face and its ramp in strips 0.5 mm wide, as a mesher leaves faces near an edge,
        // so rays start close to the foot.
        let mut outline: Vec<[f64; 2]> = (0..20).map(|k| [0.5 * k as f64, 0.0]).collect();
        outline.push([10.0, 0.0]);
        outline.extend((0..20).rev().map(|k| [0.5 * k as f64 + 0.5, 0.5 * k as f64 + 0.5]).filter(|q| q[0] > 0.0));
        let mut block = crate::mesh::prism(&outline, 0.0, 20.0);
        // The prism stands along Z; lay it so that its outline is in the YZ plane, X along its length.
        for q in block.p.iter_mut() {
            *q = [q[2], q[0], q[1]];
        }
        if block.volume() < 0.0 {
            for t in block.t.iter_mut() {
                t.swap(1, 2);
            }
        }
        let r = run(&block, &Hints::default());
        assert!(!r.problems.iter().any(|p| p.kind == "floor" || p.kind == "wall"), "{:?}", r.problems);
    }

    /// A coil of diamond wire `w` across about the Z axis at mean radius `rm`, rising `pitch` a
    /// turn for `turns` turns, `n` stations a turn, its wire's lowest corner at `z0` where it starts:
    /// a printed spring as OmiChassis draws it, standing on the start of its wire.
    fn coil(rm: f64, w: f64, pitch: f64, turns: f64, n: usize, z0: f64) -> Mesh {
        let h = w / 2.0;
        let section = [[rm - h, h], [rm, 0.0], [rm + h, h], [rm, w]];
        let stations = (turns * n as f64).round() as usize;
        let mut p = Vec::new();
        for i in 0..=stations {
            let th = std::f64::consts::TAU * i as f64 / n as f64;
            let rise = z0 + pitch * th / std::f64::consts::TAU;
            p.extend(section.map(|[r, z]| [r * th.cos(), r * th.sin(), rise + z]));
        }
        let mut t = Vec::new();
        for i in 0..stations as u32 {
            for k in 0..4u32 {
                let (a, b) = (4 * i + k, 4 * i + (k + 1) % 4);
                t.push([a, b + 4, b]);
                t.push([a, a + 4, b + 4]);
            }
        }
        let last = 4 * stations as u32;
        t.extend([[0, 1, 2], [0, 2, 3], [last, last + 2, last + 1], [last, last + 3, last + 2]]);
        Mesh { p, t }
    }

    /// The mesh with every triangle given corners of its own, as a mesher that splits its faces
    /// may hand it over.
    fn unwelded(m: &Mesh) -> Mesh {
        let p: Vec<V3> = m.t.iter().flat_map(|t| t.map(|k| m.p[k as usize])).collect();
        Mesh { p, t: (0..m.t.len() as u32).map(|i| [3 * i, 3 * i + 1, 3 * i + 2]).collect() }
    }

    fn turned(m: &Mesh, deg: f64) -> Mesh {
        m.moved(&omicore::model::Place::about_z(deg.to_radians()))
    }

    fn mid_air(m: &Mesh, bed: f64) -> Vec<Problem> {
        let r = check(m, UP, bed, &limits(), &Hints::default(), Passes { walls: false, slices: true, necks: false }, &mut |pts: &[V3]| vec![None; pts.len()]);
        r.problems.into_iter().filter(|p| p.kind == "mid-air").collect()
    }

    /// What starts in mid-air (its height) and what bridges (its span), each with its severity.
    fn starts(m: &Mesh) -> (Vec<f64>, Vec<(f64, Severity)>) {
        let r = check(m, UP, 0.0, &limits(), &Hints::default(), Passes { walls: false, slices: true, necks: false }, &mut |pts: &[V3]| vec![None; pts.len()]);
        let hang = r.problems.iter().filter(|p| p.kind == "mid-air").map(|p| p.value).collect();
        let span = r.problems.iter().filter(|p| p.kind == "bridge").map(|p| (p.value, p.severity)).collect();
        (hang, span)
    }

    #[test]
    fn a_coil_climbing_from_the_bed_starts_nowhere_in_mid_air_however_it_is_turned() {
        // OmiChassis' default printed spring: a 5.7 mm diamond at 12.15 mm, 14.94 mm a turn, four
        // turns. Each slice of its wire ends in a tip thinner than a cell of the slice pass's grid,
        // the wire's lower edge, which climbs 11° from the bed: the grid samples a cell or two of it
        // apart from the rest, here at one height, there at another as the coil is turned. They are
        // the wire held all along, and no face of it leans past 45°.
        for n in [48, 180] {
            let spring = coil(12.15, 5.7, 14.94, 4.0, n, 0.0);
            for m in [spring.clone(), unwelded(&spring)] {
                for deg in [0.0, 5.0, 7.0, 10.0, 14.0, 20.0, 30.0, 45.0] {
                    let found = mid_air(&turned(&m, deg), 0.0);
                    assert!(found.is_empty(), "{n} stations, turned {deg}°: {found:?}");
                }
            }
        }
    }

    /// A bar of diamond section 2 mm wide (its faces leaning 45°) from `x0` to `x1` along X, its
    /// lower edge at `z0` and `z1` there: its ends upright, its section the same all along.
    fn diamond_bar(x0: f64, z0: f64, x1: f64, z1: f64) -> Mesh {
        let section = |x: f64, z: f64| [[x, 0.0, z], [x, 1.0, z + 1.0], [x, 0.0, z + 2.0], [x, -1.0, z + 1.0]];
        let p: Vec<V3> = section(x0, z0).into_iter().chain(section(x1, z1)).collect();
        let centre = [(x0 + x1) / 2.0, 0.0, (z0 + z1) / 2.0 + 1.0];
        let mut t: Vec<[u32; 3]> = vec![[0, 1, 2], [0, 2, 3], [4, 5, 6], [4, 6, 7]];
        for k in 0..4u32 {
            let n = (k + 1) % 4;
            t.push([k, n, n + 4]);
            t.push([k, n + 4, k + 4]);
        }
        // Each triangle wound to face out.
        for tri in &mut t {
            let c = tri.map(|k| p[k as usize]);
            let (a, b) = (sub(c[1], c[0]), sub(c[2], c[0]));
            let normal = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
            let mid = [0, 1, 2].map(|k| (c[0][k] + c[1][k] + c[2][k]) / 3.0);
            if dot(normal, sub(mid, centre)) < 0.0 {
                tri.swap(1, 2);
            }
        }
        Mesh { p, t }
    }

    #[test]
    fn a_ridge_climbing_too_little_or_lying_level_hangs_from_one_end_or_bridges_between_two_however_it_is_turned() {
        // A post on the bed with a diamond bar 20 mm out of its side, its lower edge climbing 1°
        // (11.5 mm of new edge a layer) or 3° (3.8 mm), or lying level: no face leans past 45°,
        // and each slice of the bar reaches far past what holds it at one end only: in mid-air at
        // every turn, the level one 20 mm past its post.
        let post = |x: f64| cuboid([x - 2.0, -2.0, 0.0], [x + 2.0, 2.0, 12.0]);
        let out = |deg: f64| join(&[post(0.0), diamond_bar(2.0, 5.0, 22.0, 5.0 + 20.0 * deg.to_radians().tan())]);
        // A bar lying level between two posts `gap` apart: held at either end, a bridge as long as
        // the gap, judged as the face pass judges a flat bridge: within the 5 mm limit at 4 and 5
        // mm, a warning past it up to twice it (6 mm), an error further (12 and 40 mm).
        let between = |gap: f64| join(&[post(-gap / 2.0 - 2.0), post(gap / 2.0 + 2.0), diamond_bar(-gap / 2.0, 5.0, gap / 2.0, 5.0)]);
        let turns = [0.0, 5.0, 7.0, 10.0, 14.0, 20.0, 30.0, 45.0];
        let (warn, err) = (Severity::Warning, Severity::Error);
        for (what, m, bridge) in [("1°", out(1.0), None), ("3°", out(3.0), None), ("level, 20 out", out(0.0), None), ("4 between", between(4.0), Some(None)), ("5 between", between(5.0), Some(None)), ("6 between", between(6.0), Some(Some((6.0, warn)))), ("12 between", between(12.0), Some(Some((12.0, err)))), ("40 between", between(40.0), Some(Some((40.0, err))))] {
            for mesh in [m.clone(), unwelded(&m)] {
                for deg in turns {
                    let (hang, span) = starts(&turned(&mesh, deg));
                    match bridge {
                        None => assert!(!hang.is_empty() && hang.iter().all(|h| (5.0..=6.5).contains(h)) && span.is_empty(), "{what} turned {deg}°: {hang:?} {span:?}"),
                        Some(None) => assert!(hang.is_empty() && span.is_empty(), "{what} turned {deg}°: {hang:?} {span:?}"),
                        Some(Some((gap, grade))) => assert!(hang.is_empty() && span.len() == 1 && span[0].1 == grade && (span[0].0 - gap).abs() <= 0.03 * gap + 0.2, "{what} turned {deg}°: {hang:?} {span:?}"),
                    }
                }
            }
        }
        // The same bar climbing 11°, as a printed spring's wire does, prints on its own edge.
        for deg in turns {
            assert_eq!(starts(&turned(&out(11.0), deg)), (Vec::new(), Vec::new()), "11° turned {deg}°");
        }
    }

    /// A mesh kept as a test fixture: u32 corner and triangle counts, f32 x, y, z per corner, u32
    /// corners per triangle, little-endian; SolidCraft's mesh of a body as the print check reads it,
    /// turned so that the way it prints is +Z and standing on z = 0.
    fn fixture(bytes: &[u8]) -> Mesh {
        let word = |k: usize| u32::from_le_bytes(bytes[4 * k..4 * k + 4].try_into().unwrap());
        let (n, m) = (word(0) as usize, word(1) as usize);
        let f = |k: usize| f32::from_bits(word(k)) as f64;
        let p = (0..n).map(|i| [f(2 + 3 * i), f(3 + 3 * i), f(4 + 3 * i)]).collect();
        let t = (0..m).map(|i| [word(2 + 3 * n + 3 * i), word(3 + 3 * n + 3 * i), word(4 + 3 * n + 3 * i)]).collect();
        Mesh { p, t }
    }

    #[test]
    fn omidrive_s_cross_starts_nowhere_its_yoke_s_ears_hang_and_its_slipper_spring_s_end_bridges_however_they_are_turned() {
        let turns = [0.0, 5.0, 7.0, 10.0, 14.0, 20.0, 30.0, 45.0];
        // As SolidCraft meshes them for the print check, each turned as it prints, then about its
        // up. OmiDrive's U-joint cross (0.02 mm): tips of its slices sampled apart from the rest,
        // all within reach of it.
        let cross = fixture(include_bytes!("fixtures/ujoint-cross.bin"));
        for deg in turns {
            assert_eq!(starts(&turned(&cross, deg)), (Vec::new(), Vec::new()), "cross turned {deg}°");
        }
        // The double U-joint's centre yoke (0.02 mm) lies on its side, its ears' undersides 45°
        // roofs meeting in a level edge 4.59 mm over the bed, reaching 7.1 and 7.8 mm out from the
        // 3.2 mm its middle stands on, held at that end only: each in mid-air.
        let yoke = fixture(include_bytes!("fixtures/ujoint-centre-yoke.bin"));
        for deg in turns {
            let (hang, span) = starts(&turned(&yoke, deg));
            assert!(hang.len() == 2 && hang.iter().all(|h| (4.5..=5.0).contains(h)) && span.is_empty(), "yoke turned {deg}°: {hang:?} {span:?}");
        }
        // The dual slipper's spring (0.071 mm): its last turn closed, the wire's lower edge level at
        // 21.33 mm for 137° round (12.2 mm at its 5.12 mm radius), held where it leaves the
        // climbing wire and where the turn below rises to meet it: a bridge of about 12 mm, past
        // the 5 mm limit.
        let spring = fixture(include_bytes!("fixtures/slipper-spring.bin"));
        for deg in turns {
            let (hang, span) = starts(&turned(&spring, deg));
            assert!(hang.is_empty() && span.len() == 1 && span[0].1 == Severity::Error && (11.8..=12.8).contains(&span[0].0), "slipper spring turned {deg}°: {hang:?} {span:?}");
        }
    }

    #[test]
    fn a_coil_or_a_ridge_off_the_bed_starts_in_mid_air_however_it_is_turned() {
        // The same coil lifted 3 mm over a bed with only a pad inside it: its wire's start hangs.
        let spring = join(&[coil(12.15, 5.7, 14.94, 4.0, 96, 3.0), cuboid([-2.0, -2.0, 0.0], [2.0, 2.0, 1.0])]);
        // A diamond bar lying across, 2 mm wide, its lower edge 5 mm over a block it does not
        // touch: no face of either leans past 45°, the bar's edge starts in mid-air.
        let bar = {
            let m = upright(&[[-1.0, 6.0], [0.0, 5.0], [1.0, 6.0], [0.0, 7.0]], 20.0);
            Mesh { p: m.p.iter().map(|q| [q[0], q[1] - 10.0, q[2]]).collect(), t: m.t }
        };
        let block = cuboid([-10.0, -10.0, 0.0], [10.0, 10.0, 2.0]);
        // A cone's point, 30° from vertical, under a block standing on a post.
        let mut cone = cylinder([0.0, 0.0, 10.0], [0.0, 0.0, 20.0], 10.0 * 30f64.to_radians().tan(), 32);
        for k in 0..32 {
            cone.p[k] = [0.0, 0.0, 10.0];
        }
        let hung = join(&[cuboid([-10.0, -10.0, 20.0], [10.0, 10.0, 24.0]), cone, cuboid([8.0, 8.0, 0.0], [10.0, 10.0, 20.0])]);
        for (what, m, height) in [("coil", spring, 3.0), ("bar", join(&[bar, block]), 5.0), ("cone", hung, 10.0)] {
            for mesh in [m.clone(), unwelded(&m)] {
                for deg in [0.0, 5.0, 7.0, 10.0, 14.0, 20.0, 30.0, 45.0] {
                    let found = mid_air(&turned(&mesh, deg), 0.0);
                    assert!(found.iter().any(|p| (p.value - height).abs() <= 0.5), "{what} turned {deg}°: {found:?}");
                }
            }
        }
    }

    #[test]
    fn a_level_edge_is_held_2_mm_and_a_climbing_one_from_5_7_degrees_however_tall_the_body_and_however_it_is_turned() {
        // The slices of a body over 60 mm tall stand further apart than a layer; what reaches past
        // what holds it is judged again a layer at a time. Beside a pillar 70 mm tall (slices 0.23
        // mm apart) and one 330 mm tall (1.1 mm), as with none: a level bar 12 mm between posts
        // bridges 12 mm, an error; a level edge reaching 3 mm or 8 mm from its post starts in
        // mid-air, one reaching 1.5 mm is held; an edge climbing 5° from its post (2.3 mm of new
        // edge a layer) starts in mid-air, one climbing 6° (1.9 mm) or 8° (1.4 mm) is held, the
        // threshold atan(1/10) = 5.7° at every turn.
        let post = |x: f64| cuboid([x - 2.0, -2.0, 0.0], [x + 2.0, 2.0, 12.0]);
        let between = |gap: f64| join(&[post(-gap / 2.0 - 2.0), post(gap / 2.0 + 2.0), diamond_bar(-gap / 2.0, 5.0, gap / 2.0, 5.0)]);
        let out = |len: f64, deg: f64| join(&[post(0.0), diamond_bar(2.0, 5.0, 2.0 + len, 5.0 + len * deg.to_radians().tan())]);
        // The verdicts: a bridge of this span, an error; in mid-air; nothing.
        enum Verdict {
            Bridge(f64),
            Hangs,
            Held,
        }
        let cases = [("12 between", between(12.0), Verdict::Bridge(12.0)), ("3 out", out(3.0, 0.0), Verdict::Hangs), ("8 out", out(8.0, 0.0), Verdict::Hangs), ("1.5 out", out(1.5, 0.0), Verdict::Held), ("5°", out(20.0, 5.0), Verdict::Hangs), ("6°", out(20.0, 6.0), Verdict::Held), ("8°", out(20.0, 8.0), Verdict::Held)];
        for tall in [0.0, 70.0, 330.0] {
            for (what, m, verdict) in &cases {
                let m = if tall > 0.0 { join(&[m.clone(), cuboid([30.0, 30.0, 0.0], [36.0, 36.0, tall])]) } else { m.clone() };
                for deg in [0.0, 7.0, 20.0, 45.0] {
                    let (hang, span) = starts(&turned(&m, deg));
                    let ok = match verdict {
                        Verdict::Bridge(gap) => hang.is_empty() && span.len() == 1 && span[0].1 == Severity::Error && (span[0].0 - gap).abs() <= 0.03 * gap + 0.2,
                        Verdict::Hangs => !hang.is_empty() && hang.iter().all(|h| (5.0..=6.9).contains(h)) && span.is_empty(),
                        Verdict::Held => hang.is_empty() && span.is_empty(),
                    };
                    assert!(ok, "{what} beside {tall} mm, turned {deg}°: {hang:?} {span:?}");
                }
            }
        }
    }

    #[test]
    fn dilating_a_grid_reaches_as_far_as_the_square_it_should() {
        let (nx, ny) = (23, 17);
        let cells: Vec<bool> = (0..nx * ny).map(|k| (k * 7919) % 31 == 0).collect();
        for reach in [0, 1, 2, 5, 30] {
            let got = dilate(&cells, nx, ny, reach);
            for j in 0..ny {
                for x in 0..nx {
                    let want = (j.saturating_sub(reach)..=(j + reach).min(ny - 1)).any(|jj| (x.saturating_sub(reach)..=(x + reach).min(nx - 1)).any(|xx| cells[jj * nx + xx]));
                    assert_eq!(got[j * nx + x], want, "reach {reach} at ({x}, {j})");
                }
            }
        }
    }

    #[test]
    fn a_tall_piece_with_holes_checks_quickly() {
        // A piece 200 tall standing on its 60 x 40 cut face, a 64-sided hole down its middle: the
        // slice pass and the rays must not take long (fuel, in SolidCraft).
        let ring: Vec<[f64; 2]> = (0..64).map(|k| {
            let a = std::f64::consts::TAU * k as f64 / 64.0;
            [30.0 + 5.0 * a.cos(), 20.0 + 5.0 * a.sin()]
        }).collect();
        let m = with_hole([0.0, 0.0, 0.0], [60.0, 40.0, 200.0], &ring);
        let t = std::time::Instant::now();
        let r = run(&m, &Hints::default());
        let took = t.elapsed();
        assert!(r.errors() == 0, "{:?}", r.problems);
        assert!(took.as_millis() < 50, "took {took:?}");
        // A cone 150 tall widening from Ø40 to Ø120, its sides 15° from upright: every slice
        // grows on the one below, so each is drawn and searched in full.
        let ring: Vec<[f64; 2]> = (0..64).map(|k| {
            let a = std::f64::consts::TAU * k as f64 / 64.0;
            [20.0 * a.cos(), 20.0 * a.sin()]
        }).collect();
        let mut cone = crate::mesh::prism(&ring, 0.0, 150.0);
        for q in cone.p.iter_mut().filter(|q| q[2] > 1.0) {
            *q = [q[0] * 3.0, q[1] * 3.0, q[2]];
        }
        let t = std::time::Instant::now();
        let r = run(&cone, &Hints::default());
        let took = t.elapsed();
        assert!(r.errors() == 0, "{:?}", r.problems);
        assert!(took.as_millis() < 400, "took {took:?}");
    }

    #[test]
    fn the_best_way_up_lies_a_long_part_down_and_an_l_on_its_side() {
        let lim = limits();
        // A bar 100 x 10 x 10 stood on end: the search lays it down.
        let bar = cuboid([0.0; 3], [10.0, 10.0, 100.0]);
        let best = &orientations(&bar, &lim, true)[0];
        assert!(dot(best.up, UP).abs() < 0.01, "{best:?}");
        // The upside-down L of the shelf test stands best on its side, its profile flat.
        let l = [[0.0, 0.0], [5.0, 0.0], [5.0, 20.0], [25.0, 20.0], [25.0, 24.0], [5.0, 24.0], [5.0, 30.0], [0.0, 30.0]];
        let m = upright(&l, 10.0);
        let ranked = orientations(&m, &lim, true);
        assert!(ranked[0].overhang < 1e-6 && dot(ranked[0].up, [0.0, 1.0, 0.0]).abs() > 0.99, "{:?}", ranked[0]);
        assert_eq!(turn(UP, [0.0, -1.0, 0.0]), "turn 90° about X");
        assert_eq!(turn(UP, UP), "as it is");
    }
}
