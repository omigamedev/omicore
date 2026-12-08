//! Necks (plan 5.3, layer lines): where a body, standing on the bed as it prints, is slender across
//! its layers. Each slice of it at a layer step is cut into its islands, each island's section
//! measured (its area, its second moment about its weakest axis, how far its edge is from that
//! axis), and set against the height of what stands over it. A push on top of what stands over a
//! section bends it about that axis and pulls its layers apart at its edge; the section that takes
//! the least such push is the body's weakest neck.
//!
//! Pure geometry over the mesh, no declarations: the parts that know their loads say so in their
//! reply's `layer_lines` ([`omicore::grain`]). The force is rough: the material's strength along its
//! layers ([`omicore::grain::along`]) times the share it keeps across them
//! ([`omicore::grain::across`]), on the section's elastic modulus, the push at the top of what
//! stands over it; a print's walls, infill and notches change it a good deal either way.

use crate::geom::{dot, print_axes, scale, unit, V3};
use crate::mesh::{inside, signed_area, Mesh};
use omicore::outline::P;

/// The most slices a body is cut into.
pub const MOST_SLICES: f64 = 120.0;
/// A section is a neck when what stands over it is at least this many times its thickness: a stub
/// shorter than it is thick does not bend, it shears.
pub const NECK_SLENDER: f64 = 1.0;
/// A neck is a warning when what stands over it is this many times its thickness or more...
pub const WARN_SLENDER: f64 = 8.0;
/// ...and stands this tall or taller (mm): a pin a few millimetres tall is no lever.
pub const WARN_TALL: f64 = 12.0;
/// A stack goes on into the island above while its centre moves no more than a lean this far from
/// upright would move it (degrees): a post leaning over carries all of itself, a coil's wire, its
/// sections running round the coil far faster than they rise, only its own thickness.
pub const STACK_LEAN: f64 = 60.0;

/// A section of a body, one island of a slice, and what stands over it.
#[derive(Clone, Debug, PartialEq)]
pub struct Neck {
    /// How high above the bed (mm).
    pub height: f64,
    /// Its centre, in the world.
    pub at: V3,
    /// Its area (mm²).
    pub area: f64,
    /// Its elastic modulus about its weakest axis, I / c (mm³): the bending moment it takes per
    /// unit of stress at its edge.
    pub modulus: f64,
    /// Its thickness across its weakest axis, √(12 I / A) (mm): a plate's own thickness, 0.87 of a
    /// round's diameter.
    pub thickness: f64,
    /// The height of what stands over it (mm).
    pub carries: f64,
    /// The box round the island and what stands over it (world mm).
    pub lo: V3,
    pub hi: V3,
}

impl Neck {
    /// How many times its thickness what stands over it is.
    pub fn slender(&self) -> f64 {
        self.carries / self.thickness.max(1e-9)
    }

    /// The push at the top of what stands over it that breaks it across its layers (N), roughly:
    /// `along` MPa along the layers times the share `across` kept across them, on its modulus.
    pub fn push(&self, along: f64, across: f64) -> f64 {
        along * across * self.modulus / self.carries.max(1e-9)
    }

    /// The pull straight up that tears it across its layers (N), as roughly.
    pub fn pull(&self, along: f64, across: f64) -> f64 {
        along * across * self.area
    }

    /// Whether it is slender and tall enough to be a warning.
    pub fn warns(&self) -> bool {
        self.slender() >= WARN_SLENDER && self.carries >= WARN_TALL
    }
}

/// A slice's islands' properties, for each outer loop with the holes inside it.
struct Island {
    area: f64,
    centre: P,
    /// The least second moment about an axis through the centre, and the unit direction across
    /// that axis (a push along it bends the section about it).
    least: f64,
    across: P,
    /// Its box.
    lo: P,
    hi: P,
    loops: Vec<Vec<P>>,
}

/// The area, its first moments and its second moments about the origin of the polygon `poly`
/// (signed: counter-clockwise positive), by Green's theorem.
fn moments(poly: &[P]) -> [f64; 6] {
    let n = poly.len();
    let mut m = [0.0; 6];
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        let c = a[0] * b[1] - b[0] * a[1];
        m[0] += c / 2.0;
        m[1] += (a[0] + b[0]) * c / 6.0;
        m[2] += (a[1] + b[1]) * c / 6.0;
        m[3] += (a[0] * a[0] + a[0] * b[0] + b[0] * b[0]) * c / 12.0;
        m[4] += (a[1] * a[1] + a[1] * b[1] + b[1] * b[1]) * c / 12.0;
        m[5] += (a[0] * b[1] + 2.0 * a[0] * a[1] + 2.0 * b[0] * b[1] + b[0] * a[1]) * c / 24.0;
    }
    m
}

/// A slice's loops (in the print frame) grouped into islands: each outer loop with the holes whose
/// first point it holds, the smallest such outer taking a hole.
fn islands(loops: Vec<Vec<P>>) -> Vec<Island> {
    let areas: Vec<f64> = loops.iter().map(|l| signed_area(l)).collect();
    let Some(biggest) = (0..loops.len()).max_by(|a, b| areas[*a].abs().total_cmp(&areas[*b].abs())) else {
        return Vec::new();
    };
    let sign = areas[biggest].signum();
    let outers: Vec<usize> = (0..loops.len()).filter(|&i| areas[i] * sign > 0.0).collect();
    let mut groups: Vec<Vec<usize>> = outers.iter().map(|&i| vec![i]).collect();
    for i in (0..loops.len()).filter(|&i| areas[i] * sign <= 0.0) {
        let q = loops[i][0];
        let host = (0..outers.len()).filter(|&k| inside(&loops[outers[k]], q)).min_by(|a, b| areas[outers[*a]].abs().total_cmp(&areas[outers[*b]].abs()));
        if let Some(k) = host {
            groups[k].push(i);
        }
    }
    let mut out = Vec::new();
    for g in groups {
        let mut m = [0.0; 6];
        for &i in &g {
            for (k, x) in moments(&loops[i]).iter().enumerate() {
                m[k] += sign * x;
            }
        }
        let area = m[0];
        if area <= 1e-9 {
            continue;
        }
        let centre = [m[1] / area, m[2] / area];
        // The second moments about the centre: ∫x'², ∫y'², ∫x'y'.
        let sxx = m[3] - area * centre[0] * centre[0];
        let syy = m[4] - area * centre[1] * centre[1];
        let sxy = m[5] - area * centre[0] * centre[1];
        // The least eigenvalue of [[sxx, sxy], [sxy, syy]] and its direction.
        let mean = (sxx + syy) / 2.0;
        let r = (((sxx - syy) / 2.0).powi(2) + sxy * sxy).sqrt();
        let least = (mean - r).max(0.0);
        let angle = 0.5 * (2.0 * sxy).atan2(sxx - syy) + std::f64::consts::FRAC_PI_2;
        let across = [angle.cos(), angle.sin()];
        let mut lo = [f64::INFINITY; 2];
        let mut hi = [f64::NEG_INFINITY; 2];
        for q in &loops[g[0]] {
            for k in 0..2 {
                lo[k] = lo[k].min(q[k]);
                hi[k] = hi[k].max(q[k]);
            }
        }
        out.push(Island { area, centre, least, across, lo, hi, loops: g.iter().map(|&i| loops[i].clone()).collect() });
    }
    out
}

/// Every neck of the body standing on `bed` along `up`, in at most `most` slices (at most
/// [`MOST_SLICES`]) a layer (`layer` mm) apart or more, sliced from half a step above the bed: each
/// island at least a printed line (`line` mm) thick whose stack is at least [`NECK_SLENDER`] times
/// its thickness.
///
/// What stands over an island is its stack: the islands in the slice above it goes on into (those
/// sharing at least half of the smaller's cells with it, on a grid of cells over the bed, a cell
/// either way), then theirs, and so on, while nothing from outside merges in and the whole's centre
/// moves no more than a lean of [`STACK_LEAN`] would move it. So a post leaning over carries its
/// whole height; a plate split round a window carries the plate over it; a coil's wire, whose
/// sections run round the coil far faster than they rise, carries no more than its own turn; and a
/// web beside a window stops where it merges with the other, the block over them judged as its own
/// section from there on.
///
/// Cheap, as the run's fuel wants: a slice meets only the triangles that span its height, and one
/// that meets the same upright triangles as the slice below is the same section under less, so it
/// is not measured again.
pub fn necks(mesh: &Mesh, up: V3, bed: f64, layer: f64, line: f64, most: usize) -> Vec<Neck> {
    let up = unit(up).unwrap_or([0.0, 0.0, 1.0]);
    let (u, v) = print_axes(up);
    let (lo, hi) = mesh.range(up);
    let base = bed.max(lo);
    if hi - base <= 2.0 * layer || mesh.t.is_empty() {
        return Vec::new();
    }
    let step = layer.max((hi - base) / (most.max(1) as f64).min(MOST_SLICES));
    let pts: Vec<[f64; 3]> = mesh.p.iter().map(|q| [dot(*q, u), dot(*q, v), dot(*q, up)]).collect();
    let spans: Vec<(f64, f64)> = mesh.t.iter().map(|t| {
        let h = t.map(|k| pts[k as usize][2]);
        (h[0].min(h[1]).min(h[2]), h[0].max(h[1]).max(h[2]))
    }).collect();
    let upright: Vec<bool> = (0..mesh.t.len()).map(|i| dot(mesh.normal(i), up).abs() < 1e-9).collect();
    let grid = Grid::over(&pts);
    // The slices, bottom up, each a list of its islands' places (their cells and centres); an
    // island measured is in `found`, at its slice and place. A slice the same as the one below
    // has the same places, measured once.
    let mut slices: Vec<Vec<Place>> = Vec::new();
    let mut same: Vec<bool> = Vec::new();
    let mut found: Vec<(usize, usize, f64, Island)> = Vec::new();
    let mut met_below: Option<Vec<usize>> = None;
    let mut z = base + step / 2.0;
    while z < hi - step / 2.0 {
        let k = slices.len();
        let met: Vec<usize> = (0..mesh.t.len()).filter(|&i| spans[i].0 <= z && spans[i].1 > z).collect();
        if met_below.as_ref() == Some(&met) && met.iter().all(|&i| upright[i]) {
            slices.push(slices[k - 1].clone());
            same.push(true);
            z += step;
            continue;
        }
        let mut places = Vec::new();
        for island in islands(section(&pts, &mesh.t, &met, z)) {
            places.push(Place { cells: grid.cells(&island), centre: island.centre, area: island.area, thickness: (12.0 * island.least / island.area).sqrt() });
            found.push((k, places.len() - 1, z, island));
        }
        slices.push(places);
        same.push(false);
        met_below = Some(met);
        z += step;
    }
    // Which places of the slice above each place goes on into: those sharing at least half of the
    // smaller's cells with it (the places above grown a cell every way), so that a section going on
    // into one, splitting round a hole or two merging is followed. And for each place above, the
    // places below that go on into it.
    let n = slices.len();
    let mut children: Vec<Vec<Vec<usize>>> = slices.iter().map(|s| vec![Vec::new(); s.len()]).collect();
    let mut parents: Vec<Vec<Vec<usize>>> = slices.iter().map(|s| vec![Vec::new(); s.len()]).collect();
    let mut owner = vec![u32::MAX; grid.n * grid.n];
    let mut touched: Vec<usize> = Vec::new();
    for k in 0..n.saturating_sub(1) {
        if same[k + 1] {
            for a in 0..slices[k].len() {
                children[k][a].push(a);
                parents[k + 1][a].push(a);
            }
            continue;
        }
        for (b, place) in slices[k + 1].iter().enumerate() {
            for &c in &place.cells {
                let (x, y) = (c % grid.n, c / grid.n);
                for yy in y.saturating_sub(1)..=(y + 1).min(grid.n - 1) {
                    for xx in x.saturating_sub(1)..=(x + 1).min(grid.n - 1) {
                        let o = &mut owner[yy * grid.n + xx];
                        if *o == u32::MAX {
                            *o = b as u32;
                            touched.push(yy * grid.n + xx);
                        }
                    }
                }
            }
        }
        let mut covers = vec![0usize; slices[k + 1].len()];
        for (a, place) in slices[k].iter().enumerate() {
            let mut met: Vec<usize> = Vec::new();
            for &c in &place.cells {
                let b = owner[c];
                if b != u32::MAX {
                    if covers[b as usize] == 0 {
                        met.push(b as usize);
                    }
                    covers[b as usize] += 1;
                }
            }
            met.sort_unstable();
            for b in met {
                if 2 * covers[b] >= place.cells.len().min(slices[k + 1][b].cells.len()) {
                    children[k][a].push(b);
                    parents[k + 1][b].push(a);
                }
                covers[b] = 0;
            }
        }
        for c in touched.drain(..) {
            owner[c] = u32::MAX;
        }
    }
    // What stands over a place: the places it goes on into, and theirs, slice by slice, so long as
    // nothing from outside merges in and the whole's centre moves no more than a lean of
    // STACK_LEAN would move it.
    let reach = step * STACK_LEAN.to_radians().tan() + 1.5 * grid.cell[0].max(grid.cell[1]);
    let centre = |k: usize, set: &[usize]| -> P {
        let (mut sx, mut sy, mut sa) = (0.0, 0.0, 0.0);
        for &a in set {
            let p = &slices[k][a];
            sx += p.centre[0] * p.area;
            sy += p.centre[1] * p.area;
            sa += p.area;
        }
        [sx / sa.max(1e-12), sy / sa.max(1e-12)]
    };
    let stack = |k: usize, a: usize| -> usize {
        let (mut set, mut at, mut j) = (vec![a], slices[k][a].centre, k);
        let mut levels = 1;
        while j + 1 < n {
            let mut next: Vec<usize> = set.iter().flat_map(|&a| children[j][a].iter().copied()).collect();
            next.sort_unstable();
            next.dedup();
            if next.is_empty() || next.iter().any(|&b| parents[j + 1][b].iter().any(|p| set.binary_search(p).is_err())) {
                break;
            }
            let c = centre(j + 1, &next);
            if ((c[0] - at[0]).powi(2) + (c[1] - at[1]).powi(2)).sqrt() > reach {
                break;
            }
            (set, at, j) = (next, c, j + 1);
            levels += 1;
        }
        levels
    };
    let mut out = Vec::new();
    for (k, a, z, island) in found {
        let thickness = (12.0 * island.least / island.area).sqrt();
        // The bottom of a body growing up from an edge or a point on the bed (a lying cylinder, a
        // cross on its corner) is no neck: nothing as thick under it, and thicker over it.
        let under = parents[k][a].iter().map(|&p| slices[k - 1][p].thickness).fold(0.0, f64::max);
        let over = children[k][a].iter().map(|&c| slices[k + 1][c].thickness).fold(0.0, f64::max);
        if under < 0.99 * thickness && over > 1.01 * thickness {
            continue;
        }
        let carries = ((stack(k, a) as f64 - 0.5) * step).clamp(0.0, hi - z);
        // A sliver thinner than a printed line (a tooth's tip) is the walls pass's to judge.
        if carries < NECK_SLENDER * thickness || thickness < line {
            continue;
        }
        // How far its edge is from its weakest axis.
        let c = island.loops.iter().flatten().map(|q| ((q[0] - island.centre[0]) * island.across[0] + (q[1] - island.centre[1]) * island.across[1]).abs()).fold(0.0, f64::max);
        let world = |p: P, h: f64| crate::geom::add(crate::geom::add(scale(u, p[0]), scale(v, p[1])), scale(up, h));
        let (a, b) = (world(island.lo, z), world(island.hi, z + carries));
        out.push(Neck {
            height: z - bed,
            at: world(island.centre, z),
            area: island.area,
            modulus: island.least / c.max(1e-9),
            thickness,
            carries,
            lo: [0, 1, 2].map(|k| a[k].min(b[k])),
            hi: [0, 1, 2].map(|k| a[k].max(b[k])),
        });
    }
    out
}

/// Where an island of a slice is: the grid's cells it fills, its centre, area and thickness.
#[derive(Clone, Debug)]
struct Place {
    cells: Vec<usize>,
    centre: P,
    area: f64,
    thickness: f64,
}

/// A grid of cells over the body's footprint, for what stands over an island.
struct Grid {
    lo: P,
    cell: P,
    n: usize,
}

impl Grid {
    const N: usize = 64;

    fn over(pts: &[[f64; 3]]) -> Grid {
        let mut lo = [f64::INFINITY; 2];
        let mut hi = [f64::NEG_INFINITY; 2];
        for q in pts {
            for k in 0..2 {
                lo[k] = lo[k].min(q[k]);
                hi[k] = hi[k].max(q[k]);
            }
        }
        let n = Grid::N;
        Grid { lo, cell: [((hi[0] - lo[0]) / n as f64).max(1e-6), ((hi[1] - lo[1]) / n as f64).max(1e-6)], n }
    }

    fn index(&self, p: P) -> [usize; 2] {
        [0, 1].map(|k| (((p[k] - self.lo[k]) / self.cell[k]).floor().max(0.0) as usize).min(self.n - 1))
    }

    /// The cells whose centres the island holds (even-odd along each row), or the cell of its
    /// centre when it is too thin to hold any.
    fn cells(&self, island: &Island) -> Vec<usize> {
        let ([_, j0], [_, j1]) = (self.index(island.lo), self.index(island.hi));
        let mut out = Vec::new();
        for j in j0..=j1 {
            let y = self.lo[1] + (j as f64 + 0.5) * self.cell[1];
            let mut xs: Vec<f64> = Vec::new();
            for l in &island.loops {
                for i in 0..l.len() {
                    let (a, b) = (l[i], l[(i + 1) % l.len()]);
                    if (a[1] > y) != (b[1] > y) {
                        xs.push(a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
                    }
                }
            }
            xs.sort_by(f64::total_cmp);
            for pair in xs.chunks_exact(2) {
                let from = ((pair[0] - self.lo[0]) / self.cell[0] - 0.5).ceil().max(0.0) as usize;
                let to = ((pair[1] - self.lo[0]) / self.cell[0] - 0.5).floor();
                if to < 0.0 {
                    continue;
                }
                for x in from..=(to as usize).min(self.n - 1) {
                    out.push(j * self.n + x);
                }
            }
        }
        if out.is_empty() {
            let [x, j] = self.index(island.centre);
            out.push(j * self.n + x);
        }
        out
    }
}

/// The section at height `z` of the triangles `met` (corners `pts` in the print frame, height
/// third): closed loops, outer boundaries counter-clockwise and holes clockwise seen from above,
/// as [`Mesh::section`] gives them. A corner exactly at `z` counts as below it.
fn section(pts: &[[f64; 3]], tris: &[[u32; 3]], met: &[usize], z: f64) -> Vec<Vec<P>> {
    // Each crossing triangle's two edges that cross, from below to above as its winding runs
    // round the cap below; each edge's crossing found once, by its key in a sorted list.
    let key = |i: u32, j: u32| (i.min(j) as u64) << 32 | i.max(j) as u64;
    let mut links: Vec<(u64, u64)> = Vec::new();
    for &i in met {
        let t = tris[i];
        let above = t.map(|k| pts[k as usize][2] > z);
        if above[0] == above[1] && above[1] == above[2] {
            continue;
        }
        let lone = (0..3).find(|&k| above[k] != above[(k + 1) % 3] && above[k] != above[(k + 2) % 3]).unwrap();
        let (a, b, c) = (t[lone], t[(lone + 1) % 3], t[(lone + 2) % 3]);
        let (xab, xca) = (key(a, b), key(c, a));
        links.push(if above[lone] { (xca, xab) } else { (xab, xca) });
    }
    let mut keys: Vec<u64> = links.iter().flat_map(|l| [l.0, l.1]).collect();
    keys.sort_unstable();
    keys.dedup();
    let points: Vec<P> = keys
        .iter()
        .map(|k| {
            let (p, q) = (pts[(k >> 32) as usize], pts[(k & 0xffff_ffff) as usize]);
            let s = (p[2] - z) / (p[2] - q[2]);
            [p[0] + (q[0] - p[0]) * s, p[1] + (q[1] - p[1]) * s]
        })
        .collect();
    let mut next: Vec<Option<usize>> = vec![None; points.len()];
    for (from, to) in links {
        if let (Ok(f), Ok(t)) = (keys.binary_search(&from), keys.binary_search(&to)) {
            next[f] = Some(t);
        }
    }
    let mut loops = Vec::new();
    let mut done = vec![false; points.len()];
    for start in 0..points.len() {
        if done[start] || next[start].is_none() {
            continue;
        }
        let mut ring = vec![start];
        done[start] = true;
        let mut k = start;
        while let Some(m) = next[k] {
            if m == start || done[m] {
                break;
            }
            ring.push(m);
            done[m] = true;
            k = m;
        }
        if ring.len() >= 3 {
            ring.reverse();
            loops.push(ring.into_iter().map(|i| points[i]).collect());
        }
    }
    loops
}

/// The weakest neck: the one that takes the least push at the top of what stands over it.
pub fn weakest(necks: &[Neck]) -> Option<&Neck> {
    necks.iter().min_by(|a, b| (a.modulus / a.carries).total_cmp(&(b.modulus / b.carries)))
}

/// The most slender neck that warns, if one does.
pub fn warning(necks: &[Neck]) -> Option<&Neck> {
    necks.iter().filter(|n| n.warns()).max_by(|a, b| a.slender().total_cmp(&b.slender()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{cuboid, cylinder, join};

    const UP: V3 = [0.0, 0.0, 1.0];

    #[test]
    fn a_rectangle_s_section_is_its_area_and_its_least_moment_across_its_thin_side() {
        let isl = islands(vec![vec![[0.0, 0.0], [20.0, 0.0], [20.0, 3.0], [0.0, 3.0]]]);
        assert_eq!(isl.len(), 1);
        assert!((isl[0].area - 60.0).abs() < 1e-9);
        assert!((isl[0].least - 20.0 * 27.0 / 12.0).abs() < 1e-6, "{}", isl[0].least);
        assert!(isl[0].across[1].abs() > 0.999, "{:?}", isl[0].across);
        // Clockwise, and a hole in it: the hole is taken off.
        let isl = islands(vec![vec![[0.0, 0.0], [0.0, 10.0], [10.0, 10.0], [10.0, 0.0]], vec![[4.0, 4.0], [6.0, 4.0], [6.0, 6.0], [4.0, 6.0]]]);
        assert_eq!(isl.len(), 1);
        assert!((isl[0].area - 96.0).abs() < 1e-9, "{}", isl[0].area);
    }

    #[test]
    fn a_block_has_no_neck_and_a_pin_standing_on_it_is_one() {
        let block = cuboid([0.0; 3], [40.0, 30.0, 10.0]);
        assert!(necks(&block, UP, 0.0, 0.2, 0.42, 120).is_empty());
        // A 5 mm pin 40 mm tall on the block: the pin is the weakest neck, slender past the limit.
        let pin = join(&[block.clone(), cylinder([20.0, 15.0, 10.0], [20.0, 15.0, 50.0], 2.5, 32)]);
        let found = necks(&pin, UP, 0.0, 0.2, 0.42, 120);
        let w = weakest(&found).unwrap();
        assert!(w.height > 10.0 && (w.carries - (50.0 - w.height)).abs() < 1.0, "{w:?}");
        assert!((w.area - std::f64::consts::PI * 6.25).abs() < 0.2, "{w:?}");
        assert!((w.thickness - 0.866 * 5.0).abs() < 0.1, "{w:?}");
        let n = warning(&found).unwrap();
        assert!(n.slender() > 8.0 && n.height < 11.0, "{n:?}");
        // Its push across the layers in PLA, roughly: 50 x 0.55 MPa on π r³ / 4 over 40 mm.
        let push = n.push(50.0, 0.55);
        assert!((push - 50.0 * 0.55 * std::f64::consts::PI * 2.5f64.powi(3) / 4.0 / n.carries).abs() < 0.5, "{push}");
        // The same pin 8 mm tall: a neck, but no warning.
        let stub = join(&[block, cylinder([20.0, 15.0, 10.0], [20.0, 15.0, 18.0], 2.5, 32)]);
        let found = necks(&stub, UP, 0.0, 0.2, 0.42, 120);
        assert!(weakest(&found).is_some() && warning(&found).is_none());
    }

    #[test]
    fn a_post_leaning_over_carries_its_whole_height_and_warns() {
        // A 5 mm post 50 mm long on a block, leaning 0°, 10°, 30° and 45°: it carries its height,
        // 50 cos θ, and warns at each (11.5 to 8.2 times its thickness).
        for deg in [0.0f64, 10.0, 30.0, 45.0] {
            let t = deg.to_radians();
            let a = [15.0, 15.0, 5.0 + 2.5 * t.sin()];
            let b = [a[0] + 50.0 * t.sin(), a[1], a[2] + 50.0 * t.cos()];
            let post = join(&[cuboid([0.0; 3], [30.0, 30.0, 5.0]), cylinder(a, b, 2.5, 32)]);
            let found = necks(&post, UP, 0.0, 0.2, 0.42, 120);
            let n = warning(&found).unwrap_or_else(|| panic!("{deg}°: {:?}", weakest(&found)));
            assert!((n.carries + n.height - b[2]).abs() < 3.0, "{deg}°: {n:?}");
        }
        // A 3 mm pin 40 mm long on a 200 mm plate, leaning 10°: the grid's cells are 3 mm wide.
        let t = 10f64.to_radians();
        let a = [100.0, 100.0, 3.0 + 1.5 * t.sin()];
        let b = [a[0] + 40.0 * t.sin(), a[1], a[2] + 40.0 * t.cos()];
        let pin = join(&[cuboid([0.0; 3], [200.0, 200.0, 3.0]), cylinder(a, b, 1.5, 24)]);
        assert!(warning(&necks(&pin, UP, 0.0, 0.2, 0.42, 120)).is_some());
    }

    #[test]
    fn webs_that_merge_higher_up_carry_only_up_to_where_they_merge() {
        // A block 30 x 10 x 60 with a window 26 x 8 near the bed: each web beside the window is
        // 2 mm thick but carries only the window's 8 mm, so nothing warns.
        let block = join(&[
            cuboid([0.0; 3], [30.0, 10.0, 2.0]),
            cuboid([0.0, 0.0, 2.0], [2.0, 10.0, 10.0]),
            cuboid([28.0, 0.0, 2.0], [30.0, 10.0, 10.0]),
            cuboid([0.0, 0.0, 10.0], [30.0, 10.0, 60.0]),
        ]);
        let found = necks(&block, UP, 0.0, 0.2, 0.42, 120);
        let webs: Vec<&Neck> = found.iter().filter(|n| n.height > 2.0 && n.height < 10.0).collect();
        assert!(webs.iter().all(|n| n.carries < 8.5), "{webs:?}");
        assert!(warning(&found).is_none(), "{:?}", warning(&found));
    }

    #[test]
    fn a_plate_split_round_a_window_still_carries_all_that_stands_over_it() {
        // A plate 3 x 40 standing 50 mm on edge with a window through it from 20 to 30 mm up: its
        // foot carries the whole plate (the pieces beside the window and the plate over them, its
        // own), and warns; each piece beside the window carries only the window's height.
        let plate = join(&[
            cuboid([0.0; 3], [3.0, 40.0, 20.0]),
            cuboid([0.0, 0.0, 20.0], [3.0, 15.0, 30.0]),
            cuboid([0.0, 25.0, 20.0], [3.0, 40.0, 30.0]),
            cuboid([0.0, 0.0, 30.0], [3.0, 40.0, 50.0]),
        ]);
        let found = necks(&plate, UP, 0.0, 0.2, 0.42, 120);
        let foot = found.iter().filter(|n| n.height < 19.0).map(|n| n.carries + n.height).fold(0.0, f64::max);
        assert!(foot > 48.0, "{found:?}");
        assert!(found.iter().filter(|n| n.height > 20.5 && n.height < 29.5).all(|n| n.carries < 10.5));
        assert!(warning(&found).is_some_and(|n| n.height < 19.0));
    }

    #[test]
    fn the_bottom_of_a_body_growing_up_from_an_edge_is_no_neck() {
        // A 30 mm rod lying on the bed: its sections grow from a sliver at the bed, none held by
        // anything as thick under it, so none is a neck.
        let rod = cylinder([0.0, 0.0, 15.0], [50.0, 0.0, 15.0], 15.0, 48);
        let found = necks(&rod, UP, 0.0, 0.2, 0.42, 120);
        assert!(warning(&found).is_none() && found.iter().all(|n| n.slender() < 4.0), "{found:?}");
    }

    #[test]
    fn a_coil_s_wire_carries_no_more_than_its_turn() {
        // A coil of a 1.5 mm square wire, 10 mm across, 6 turns at a 4 mm pitch: its sections
        // run round far faster than they rise, so its stacks stop within a turn and it does not
        // warn, though its wire runs unbroken from the bed to the top.
        let (segs, turns, r, w, pitch) = (48usize, 6usize, 5.0f64, 0.75f64, 4.0f64);
        let mut p: Vec<V3> = Vec::new();
        for i in 0..=segs * turns {
            let a = std::f64::consts::TAU * i as f64 / segs as f64;
            let (c, s) = (a.cos(), a.sin());
            let z = w + pitch * i as f64 / segs as f64;
            for (dr, dz) in [(-w, -w), (w, -w), (w, w), (-w, w)] {
                p.push([(r + dr) * c, (r + dr) * s, z + dz]);
            }
        }
        let mut t: Vec<[u32; 3]> = Vec::new();
        for i in 0..(segs * turns) as u32 {
            for j in 0..4u32 {
                let (a, b, c, d) = (4 * i + j, 4 * i + (j + 1) % 4, 4 * (i + 1) + (j + 1) % 4, 4 * (i + 1) + j);
                t.push([a, c, b]);
                t.push([a, d, c]);
            }
        }
        let e = 4 * (segs * turns) as u32;
        t.extend([[0, 1, 2], [0, 2, 3], [e, e + 2, e + 1], [e, e + 3, e + 2]]);
        let coil = Mesh { p, t };
        assert!(weakest(&necks(&coil, UP, 0.0, 0.2, 0.42, 120)).is_none_or(|n| n.carries < 4.0));
        assert!(warning(&necks(&coil, UP, 0.0, 0.2, 0.42, 120)).is_none());
    }

    #[test]
    fn the_check_gives_the_neck_it_warns_of_and_split_s_pieces_are_not_judged() {
        use crate::analysis::{check, Hints, Limits, Passes};
        let lim = Limits::of(&omicore::settings::Printer::default());
        // A plate standing on edge, a short stub on top: the stub is the weakest neck, the plate
        // the one that warns, and the reply's neck is the plate.
        let m = join(&[cuboid([0.0; 3], [3.0, 40.0, 50.0]), cylinder([1.5, 20.0, 50.0], [1.5, 20.0, 53.0], 0.6, 16)]);
        let mut none = |p: &[V3]| vec![None; p.len()];
        let r = check(&m, UP, 0.0, &lim, &Hints::default(), Passes::default(), &mut none);
        let n = r.neck.clone().unwrap();
        assert!(n.warns() && r.problems.iter().any(|p| p.kind == "neck"), "{n:?}");
        // Split plans pieces: no neck pass.
        let r = check(&m, UP, 0.0, &lim, &Hints::default(), Passes { necks: false, ..Passes::default() }, &mut none);
        assert!(r.neck.is_none() && r.problems.iter().all(|p| p.kind != "neck"));
    }

    #[test]
    fn what_stands_over_a_gap_of_air_is_not_carried() {
        // A coil's next turn over the one below: a 10 mm wall, then air, then 40 mm more over it
        // (held elsewhere). The wall carries its own 10 mm, not 60.
        let coil = join(&[cuboid([0.0; 3], [3.0, 40.0, 10.0]), cuboid([0.0, 0.0, 12.0], [3.0, 40.0, 52.0])]);
        let found = necks(&coil, UP, 0.0, 0.2, 0.42, 120);
        let low: Vec<&Neck> = found.iter().filter(|n| n.height < 10.0).collect();
        assert!(!low.is_empty() && low.iter().all(|n| n.carries < 10.5), "{low:?}");
    }

    #[test]
    fn a_plate_standing_on_edge_warns_and_lying_flat_does_not() {
        let plate = cuboid([0.0; 3], [3.0, 40.0, 50.0]);
        let n = warning(&necks(&plate, UP, 0.0, 0.2, 0.42, 120)).cloned().unwrap();
        assert!((n.thickness - 3.0).abs() < 1e-6 && n.slender() > 16.0, "{n:?}");
        let flat = cuboid([0.0; 3], [50.0, 40.0, 3.0]);
        assert!(necks(&flat, [0.0, 0.0, 1.0], 0.0, 0.2, 0.42, 120).is_empty());
        // A ring standing, a tube's wall: thick across its weakest axis, no warning.
        let tube = crate::mesh::with_hole([0.0; 3], [30.0, 30.0, 40.0], &[[2.0, 2.0], [28.0, 2.0], [28.0, 28.0], [2.0, 28.0]]);
        assert!(warning(&necks(&tube, UP, 0.0, 0.2, 0.42, 120)).is_none());
    }
}

