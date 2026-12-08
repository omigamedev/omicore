//! Necks (plan 5.3, layer lines): where a body, standing on the bed as it prints, is slender across
//! its layers. Each slice of it at a layer step is cut into its islands, each island's section
//! measured (its area, its second moment about its weakest axis, how far its edge is from that
//! axis), and set against the height of what stands over it. A push on top of what stands over a
//! section bends it about that axis and pulls its layers apart at its edge; the section that takes
//! the least such push is the body's weakest neck.
//!
//! Pure geometry over the mesh, no declarations: the parts that know their loads say so in their
//! reply's `layers` ([`omicore::grain`]). The force is rough: the material's strength along its
//! layers ([`omicore::grain::along`]) times the share it keeps across them
//! ([`omicore::grain::across`]), on the section's elastic modulus, the push at the top of what
//! stands over it; a print's walls, infill and notches change it a good deal either way.

use crate::geom::{dot, print_axes, scale, unit, V3};
use crate::mesh::{inside, signed_area, Mesh};
use omicore::outline::P;

/// The most slices a body is cut into.
const MOST_SLICES: f64 = 120.0;
/// A section is a neck when what stands over it is at least this many times its thickness: a stub
/// shorter than it is thick does not bend, it shears.
pub const NECK_SLENDER: f64 = 1.0;
/// A neck is a warning when what stands over it is this many times its thickness or more...
pub const WARN_SLENDER: f64 = 8.0;
/// ...and stands this tall or taller (mm): a pin a few millimetres tall is no lever.
pub const WARN_TALL: f64 = 12.0;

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

/// Every neck of the body standing on `bed` along `up`, at most [`MOST_SLICES`] slices a layer
/// (`layer` mm) apart or more, sliced from half a step above the bed: each island whose stack is
/// at least [`NECK_SLENDER`] times its thickness.
pub fn necks(mesh: &Mesh, up: V3, bed: f64, layer: f64) -> Vec<Neck> {
    let up = unit(up).unwrap_or([0.0, 0.0, 1.0]);
    let (u, v) = print_axes(up);
    let (lo, hi) = mesh.range(up);
    let base = bed.max(lo);
    if hi - base <= 2.0 * layer || mesh.t.is_empty() {
        return Vec::new();
    }
    let step = layer.max((hi - base) / MOST_SLICES);
    // Each triangle's box in the print frame, for what stands over an island.
    let boxes: Vec<([f64; 2], [f64; 2], f64)> = (0..mesh.t.len())
        .map(|i| {
            let c = mesh.corners(i).map(|q| [dot(q, u), dot(q, v), dot(q, up)]);
            let lo = [c[0][0].min(c[1][0]).min(c[2][0]), c[0][1].min(c[1][1]).min(c[2][1])];
            let hi = [c[0][0].max(c[1][0]).max(c[2][0]), c[0][1].max(c[1][1]).max(c[2][1])];
            (lo, hi, c[0][2].max(c[1][2]).max(c[2][2]))
        })
        .collect();
    let mut out = Vec::new();
    let mut z = base + step / 2.0;
    while z < hi - step / 2.0 {
        let loops: Vec<Vec<P>> = mesh.section(up, z).into_iter().map(|l| l.into_iter().map(|q| [dot(q, u), dot(q, v)]).collect()).collect();
        for island in islands(loops) {
            // What stands over it: the triangles over its box, as high as they reach.
            let top = boxes.iter().filter(|(a, b, _)| a[0] <= island.hi[0] && b[0] >= island.lo[0] && a[1] <= island.hi[1] && b[1] >= island.lo[1]).map(|(_, _, h)| *h).fold(z, f64::max);
            let carries = top - z;
            let thickness = (12.0 * island.least / island.area).sqrt();
            if carries < NECK_SLENDER * thickness || thickness <= 0.0 {
                continue;
            }
            // How far its edge is from its weakest axis.
            let c = island.loops.iter().flatten().map(|q| ((q[0] - island.centre[0]) * island.across[0] + (q[1] - island.centre[1]) * island.across[1]).abs()).fold(0.0, f64::max);
            let world = |p: P, h: f64| crate::geom::add(crate::geom::add(scale(u, p[0]), scale(v, p[1])), scale(up, h));
            let (a, b) = (world(island.lo, z), world(island.hi, top));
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
        z += step;
    }
    out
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
        assert!(necks(&block, UP, 0.0, 0.2).is_empty());
        // A 5 mm pin 40 mm tall on the block: the pin is the weakest neck, slender past the limit.
        let pin = join(&[block.clone(), cylinder([20.0, 15.0, 10.0], [20.0, 15.0, 50.0], 2.5, 32)]);
        let found = necks(&pin, UP, 0.0, 0.2);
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
        let found = necks(&stub, UP, 0.0, 0.2);
        assert!(weakest(&found).is_some() && warning(&found).is_none());
    }

    #[test]
    fn a_plate_standing_on_edge_warns_and_lying_flat_does_not() {
        let plate = cuboid([0.0; 3], [3.0, 40.0, 50.0]);
        let n = warning(&necks(&plate, UP, 0.0, 0.2)).cloned().unwrap();
        assert!((n.thickness - 3.0).abs() < 1e-6 && n.slender() > 16.0, "{n:?}");
        let flat = cuboid([0.0; 3], [50.0, 40.0, 3.0]);
        assert!(necks(&flat, [0.0, 0.0, 1.0], 0.0, 0.2).is_empty());
        // A ring standing, a tube's wall: thick across its weakest axis, no warning.
        let tube = crate::mesh::with_hole([0.0; 3], [30.0, 30.0, 40.0], &[[2.0, 2.0], [28.0, 2.0], [28.0, 28.0], [2.0, 28.0]]);
        assert!(warning(&necks(&tube, UP, 0.0, 0.2)).is_none());
    }
}
