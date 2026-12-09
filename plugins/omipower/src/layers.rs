//! Layer lines (plan 5.3) for OmiPower's parts: the forces their loads come to, and whether what
//! carries each across the layers is sized for it. Every printed body declares its loads through
//! omicore's [`grain`]; this works out the numbers a declaration that says "sized" rests on.
//!
//! The loads are bounds, stated where they are set: a knock of [`KNOCK`] g on what a part holds, a
//! contact spring's [`SPRING_FORCE`], a servo class's stall torque ([`servo_torque`]). What a print
//! holds across its layers is [`grain::along`] × [`grain::across`]'s share; a body in TPU is strong
//! either way, and is never sized here.
//!
//! Pure: no host calls.

use crate::settings::Printer;
use omicore::grain::{self, Grain, Load};

/// Standard gravity, m/s².
pub const GRAVITY: f64 = 9.81;

/// The knock what a part holds is taken to give it, in g: a hard landing or a tumble. No safety
/// factor is applied on top of it and the layers' share. // proposal: the fleet sets no crash load;
/// 20 g is taken for a hard landing or a tumble, not a crash into a kerb at speed
pub const KNOCK: f64 = 20.0;

/// A cell's mass from its volume, g/cm³: an AA is 23 g in 8.3 cm³ (2.8), an 18650 47 g in 17.5
/// (2.7), a D 140 to 160 g in 56.5. // proposal: the cells' tables give no masses
pub const CELL_DENSITY: f64 = 2.8;

/// A pack's or a box of electronics' mass from its outside, g/cm³: a 2S hard case of 5000 mAh is
/// about 330 g in 164 cm³ (2.0), a NiMH stick of six sub-C about 380 g in 168 (2.3). // proposal
pub const PACK_DENSITY: f64 = 2.3;

/// The force a contact spring pushes its cell with, pressed home, in N. // proposal: an
/// assumption; a holder's coil springs push 2 to 8 N
pub const SPRING_FORCE: f64 = 10.0;

/// How far a standing plate may reach over its gussets, in its thicknesses, for them still to size
/// it: past that, it bends across the layers as if they were not there. OmiChassis' brackets'
/// rule.
pub const GUSSET_REACH: f64 = 4.0;

/// The shortest arm a servo's horn is taken to push a linkage by, in mm: its side load is the
/// stall torque over this. // proposal: a bought horn's inner holes are 7.5 to 10.5 out
pub const HORN_ARM: f64 = 10.0;

/// A body's grain in the printer's material, standing `on` the way the words say.
pub fn grain(printer: &Printer, on: &str) -> Grain {
    Grain::new(&printer.material, on)
}

/// What `material` holds across its layers, in MPa: along them, times the share kept across.
/// None for TPU, whose layers hold as well as its lines.
pub fn across(material: &str) -> Option<f64> {
    let (share, _) = grain::across(material)?;
    Some(grain::along(material).unwrap_or(50.0) * share)
}

/// `load`, sized when the stress `sigma` it puts across the layers (MPa) is within what the
/// material holds across them, the line saying `how` it comes to that; left as it is when not,
/// and for TPU.
pub fn sized(load: Load, material: &str, sigma: f64, how: &str) -> Load {
    match across(material) {
        Some(holds) if sigma <= holds + 1e-9 => {
            let s = (sigma * 10.0).ceil() / 10.0;
            load.sized(format!("{s} MPa across its layers {how}, under the {} {material} holds across them", (holds * 10.0).floor() / 10.0))
        }
        _ => load,
    }
}

/// The bending stress at the root of a wall `t` thick standing on its floor, pushed `per_mm` N a
/// millimetre of its length `arm` mm above its root: 6 q a / t².
pub fn wall_stress(per_mm: f64, arm: f64, t: f64) -> f64 {
    6.0 * per_mm * arm / (t * t)
}

/// `load`, a twist, sized when the shear `tau` it puts across the layers (MPa) is within OmiDrive's
/// house rule for printed parts twisted across their layers: the material's share of
/// [`omicore::shaft::PRINTED_SHEAR`] (9.2 MPa in PETG); short, with the number, when not; left as
/// it is for TPU.
pub fn sized_twist(load: Load, material: &str, tau: f64, how: &str) -> Load {
    match twist_holds(material) {
        Some(holds) if tau <= holds + 1e-9 => {
            let s = (tau * 10.0).ceil() / 10.0;
            load.sized(format!("{s} MPa of shear across its layers {how}, under the {} {material} holds twisted across them", (holds * 10.0).floor() / 10.0))
        }
        Some(holds) => {
            let s = (tau * 10.0).ceil() / 10.0;
            load.short(format!("{s} MPa of shear across its layers {how}, over the {} {material} holds twisted across them", (holds * 10.0).floor() / 10.0))
        }
        None => load,
    }
}

/// The shear a print in `material` holds twisted across its layers, MPa: OmiDrive's rule, the
/// share kept across them of [`omicore::shaft::PRINTED_SHEAR`]. None for TPU.
pub fn twist_holds(material: &str) -> Option<f64> {
    grain::across(material).map(|(share, _)| share * omicore::shaft::PRINTED_SHEAR)
}

/// The bending stress at the root of a plate `width` wide and `t` thick standing on a base, braced
/// at its two edges by gussets `gusset_t` thick reaching `reach` back from it along the base, bent
/// by `moment` N·mm about its root's long axis: M c / I of the plate and the gussets' feet
/// together, about their centroid.
pub fn braced_stress(moment: f64, width: f64, t: f64, gusset_t: f64, reach: f64) -> f64 {
    let (a1, x1) = (width * t, t / 2.0);
    let (a2, x2) = (2.0 * gusset_t * reach, -reach / 2.0);
    let mid = (a1 * x1 + a2 * x2) / (a1 + a2);
    let inertia = width * t.powi(3) / 12.0 + a1 * (x1 - mid).powi(2) + 2.0 * gusset_t * reach.powi(3) / 12.0 + a2 * (x2 - mid).powi(2);
    moment * (t - mid).max(mid + reach) / inertia
}

/// A servo class's mass, g: an SG90's 9, a standard's 55 to 66. // proposal: the servos' tables
/// give no mass
pub fn servo_mass(key: &str) -> f64 {
    if key == "micro" {
        9.0
    } else {
        66.0
    }
}

/// The strain a snap fit flexed at each use may take along the layers, in `material`: the
/// research's design strains for a clip flexed again and again (60% of Bayer's one-time strain),
/// PETG 1.6% at its standard, PLA 1.0% (0.8 to 1.2), ABS and ASA 1.5%, nylon 3%, fibre-filled
/// nylon 1.5%; 1% for a material it does not name, 10% for TPU. // proposal: the research's
/// table, not a test of these prints
pub fn snap_strain(material: &str) -> f64 {
    use crate::hardware::Material;
    if grain::across(material).is_none() {
        return 0.1;
    }
    match Material::from_name(material) {
        Some(Material::Petg) => 0.016,
        Some(Material::Asa | Material::Abs) => 0.015,
        Some(Material::Pa) => 0.03,
        Some(Material::PaFilled) => 0.015,
        _ => 0.01,
    }
}

/// The strain a snap fit flexed once, at assembly, may take: the repeated one over 0.6 (Bayer).
pub fn snap_once(material: &str) -> f64 {
    snap_strain(material) / 0.6
}

/// How far a round body of diameter `d`, in a cradle of the printed radius `rp` whose walls wrap
/// `lips` degrees above its middle, pushes each wall out going in: d / 2 − rp cos λ; 0 when the
/// lips do not reach over it.
pub fn lip_reach(d: f64, rp: f64, lips: f64) -> f64 {
    (d / 2.0 - rp * lips.to_radians().cos()).max(0.0)
}

/// The greatest strain in a cradle's wall standing from the cradle's bottom, flexed `delta` out at
/// its lip by a body going in: the wall a cantilever whose thickness at a height z is
/// r + `wall` − √(r² − (z − zc)²) (the cradle of radius `r` about the height `zc` beside it), from
/// the cradle's bottom to the lip's tip, `lips` degrees above its middle, loaded there. Plane
/// strain, per unit length: δ = P/E ∫ 12 (zl − z)² / t³ dz, ε = 6 (P/E) (zl − z) / t².
pub fn standing_lip_strain(r: f64, wall: f64, lips: f64, delta: f64) -> f64 {
    if delta <= 0.0 {
        return 0.0;
    }
    let zl = r * lips.to_radians().sin();
    let t = |z: f64| r + wall - (r * r - z * z).max(0.0).sqrt();
    let n = 2000;
    let dz = (zl + r) / n as f64;
    let at = |i: usize| -r + (i as f64 + 0.5) * dz;
    let compliance: f64 = (0..n).map(|i| 12.0 * (zl - at(i)).powi(2) / t(at(i)).powi(3) * dz).sum();
    let k = delta / compliance;
    (0..n).map(|i| 6.0 * k * (zl - at(i)) / t(at(i)).powi(2)).fold(0.0, f64::max)
}

/// The strain at the roots of a beam `length` long fixed at both ends, pushed `delta` out at two
/// points `a` from its ends, its farthest fibre `c` from its middle: M = P a (L − a) / L at the
/// roots, δ = P a³ (2L − 3a) / (6 E I L), so ε = c δ 6 (L − a) / (a² (2L − 3a)).
pub fn beam_strain(length: f64, a: f64, c: f64, delta: f64) -> f64 {
    let a = a.clamp(1e-6, length / 2.0);
    c * delta * 6.0 * (length - a) / (a * a * (2.0 * length - 3.0 * a))
}

/// What a print in `material` stretches by along its lines, its Young's modulus in MPa: 2.7 times
/// OmiDrive's printed shear moduli (Poisson's ratio 0.35), PETG 1300, PLA 2300. // proposal
pub fn printed_modulus(material: &str) -> f64 {
    use crate::hardware::Material;
    if grain::across(material).is_none() {
        return 20.0;
    }
    match Material::from_name(material) {
        Some(Material::Pla) => 2300.0,
        Some(Material::Asa | Material::Abs) => 1500.0,
        Some(Material::Pa) => 1080.0,
        _ => 1300.0,
    }
}

/// The friction of a printed lip on a cell's or a motor's steel can, for a snap fit's pull-out
/// force: Bayer's guide gives 0.2 to 0.4 for most plastics on steel; the low end. // proposal
pub const LIP_FRICTION: f64 = 0.2;

/// The force, N, that pulls a round body of diameter `d` out of a cradle printed `rp` in radius
/// whose two walls wrap `lips` degrees above its middle and each give `stiff` N a mm sideways: the
/// lip's tip `rp` out at `lips`, the body rising until its widest passes, each wall pushed out
/// P = k (√(r² − s²) − rp cos λ) at the tip's height s above the body's middle, where the
/// contact's normal stands θ above the level, tan θ = s / √(r² − s²); a snap fit's pull-out force,
/// 2 P (μ + tan θ) / (1 − μ tan θ) with [`LIP_FRICTION`], at its greatest.
pub fn pull_out(d: f64, rp: f64, lips: f64, stiff: f64) -> f64 {
    let r = d / 2.0;
    let (x, z) = (rp * lips.to_radians().cos(), rp * lips.to_radians().sin());
    let n = 400;
    (1..=n)
        .map(|i| z.min(r) * f64::from(i) / f64::from(n))
        .filter(|&s| s < r)
        .map(|s| {
            let w = (r * r - s * s).sqrt();
            let tan = s / w;
            2.0 * stiff * (w - x).max(0.0) * (LIP_FRICTION + tan) / (1.0 - LIP_FRICTION * tan)
        })
        .fold(0.0, f64::max)
}

/// The sideways stiffness, N/mm, of a beam `length` long fixed at both ends, pushed at two points
/// `a` from its ends, its second moment `inertia` mm⁴ in `modulus` MPa: the two forces together
/// over the deflection under them, 12 E I L / (a³ (2L − 3a)) ([`beam_strain`]).
pub fn beam_stiffness(length: f64, a: f64, inertia: f64, modulus: f64) -> f64 {
    let a = a.clamp(1e-6, length / 2.0);
    12.0 * modulus * inertia * length / (a.powi(3) * (2.0 * length - 3.0 * a))
}

/// A servo class's stall torque, N·mm, at its highest rated voltage: a micro's is an MG90S's 2.2
/// kg·cm at 6 V (an SG90's is 1.8), a standard's 20 kg·cm, a high-torque 40 × 20's such as the
/// DS3218's. // proposal: the servos' tables give no torque
pub fn servo_torque(key: &str) -> f64 {
    let kg_cm = if key == "micro" { 2.2 } else { 20.0 };
    kg_cm * GRAVITY * 10.0
}

/// The bending stress at the root of a round pin `d` across, pushed `force` N `arm` above it.
pub fn pin_stress(force: f64, arm: f64, d: f64) -> f64 {
    32.0 * force * arm / (std::f64::consts::PI * d.powi(3))
}

/// The shear stress in a tube `outer` and `inner` across, twisted by `torque` N·mm.
pub fn tube_shear(torque: f64, outer: f64, inner: f64) -> f64 {
    let j = std::f64::consts::PI / 32.0 * (outer.powi(4) - inner.powi(4));
    torque * outer / 2.0 / j
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_print_holds_across_its_layers() {
        assert!((across("PETG").unwrap() - 45.0 * 0.46).abs() < 1e-9);
        assert!((across("PLA").unwrap() - 50.0 * 0.55).abs() < 1e-9);
        assert_eq!(across("TPU 95A"), None);
    }

    #[test]
    fn a_load_is_sized_only_within_what_the_layers_hold() {
        let l = grain::bend("the wall", grain::Z);
        assert!(sized(l.clone(), "PETG", 20.0, "at its root").by.is_some());
        assert!(sized(l.clone(), "PETG", 21.0, "at its root").by.is_none());
        assert!(sized(l, "ASA", 12.0, "at its root").by.is_none());
    }

    /// The lip strains worked out for the plan's battery holder, as a script of the model gave
    /// them: an AA's 1.6 mm walls at 20° flex 1.17% standing.
    #[test]
    fn a_standing_lip_strains_as_the_model_says() {
        let rp = (14.5 + 0.35) / 2.0;
        let r = (14.5 + 0.55) / 2.0;
        let delta = lip_reach(14.5, rp, 20.0);
        assert!((delta - 0.273).abs() < 0.002, "{delta}");
        let e = standing_lip_strain(r, 1.6, 20.0, delta);
        assert!((e - 0.0117).abs() < 0.0003, "{e}");
        assert_eq!(standing_lip_strain(r, 1.6, 0.0, lip_reach(14.5, rp, 0.0)), 0.0);
    }

    #[test]
    fn a_beam_strains_least_pushed_in_its_middle() {
        // A load in the middle: M = P L / 8, δ = P L³ / (192 E I): ε = 24 c δ / L².
        let e = beam_strain(50.0, 25.0, 1.0, 0.3);
        assert!((e - 24.0 * 0.3 / 2500.0).abs() < 1e-12, "{e}");
        assert!(beam_strain(50.0, 50.0 / 3.0, 1.0, 0.3) > e);
        assert!(beam_strain(50.0, 12.5, 1.0, 0.3) > beam_strain(50.0, 50.0 / 3.0, 1.0, 0.3));
    }

    #[test]
    fn the_servos_stall_torques() {
        assert!((servo_torque("micro") - 215.82).abs() < 0.01);
        assert!((servo_torque("standard") - 1962.0).abs() < 0.01);
    }
}
