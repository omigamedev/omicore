//! The drivetrain's numbers: a bevel differential's assembly, cone angles and speeds; a gear
//! train's ratio and the way its output turns; a slipper clutch's spring and slip torque; a portal
//! drop; the top speed; and which way two gears in mesh turn as their joints count. Pure math, no
//! host calls, tested against hand-worked values.
//!
//! The formulas are the RC notes' (`docs/research/notes/Printable RC vehicle mechanics/
//! drivetrain.md`, sections 1, 5 and 6) and the plan's (section 6.2). A number no source gave is
//! marked *proposal*.

use std::f64::consts::PI;

pub type V3 = [f64; 3];

/// Whether `spiders` spider gears, equally spaced, go together between two side gears of
/// `side_teeth` teeth: 2 · z_side / N is whole (the planetary condition with two suns). Two always
/// do, three need a side gear's teeth a multiple of 3, four an even number.
pub fn spiders_assemble(side_teeth: u32, spiders: u32) -> bool {
    spiders > 0 && (2 * side_teeth) % spiders == 0
}

/// The pitch cone angles of a spider and its side gear meshing at 90°, degrees: δ_spider =
/// atan(z_spider / z_side), δ_side = 90° − δ_spider. 10 and 16 teeth give 32.0° and 58.0°.
pub fn cone_angles(spider_teeth: u32, side_teeth: u32) -> (f64, f64) {
    let spider = f64::from(spider_teeth).atan2(f64::from(side_teeth)).to_degrees();
    (spider, 90.0 - spider)
}

/// The case turns at the mean of its two outputs: ω_case = (ω_L + ω_R) / 2.
pub fn case_speed(left: f64, right: f64) -> f64 {
    (left + right) / 2.0
}

/// The other output's speed when the case turns at `case` and one output at `one`: 2 ω_case − ω.
/// Hold one wheel and the other turns twice as fast as the case.
pub fn other_output(case: f64, one: f64) -> f64 {
    2.0 * case - one
}

/// How fast a spider spins on its pin, in the case: (ω_L − ω_R) / 2 × z_side / z_spider.
pub fn spider_spin(left: f64, right: f64, side_teeth: u32, spider_teeth: u32) -> f64 {
    (left - right) / 2.0 * f64::from(side_teeth) / f64::from(spider_teeth)
}

/// A train's ratio, input turns per output turn: the product of driven / driver teeth over its
/// meshes, each `(driver, driven)`. An idler's teeth cancel: it changes the centre distance and the
/// direction, not the ratio.
pub fn train_ratio(meshes: &[(u32, u32)]) -> f64 {
    meshes.iter().map(|&(driver, driven)| f64::from(driven) / f64::from(driver)).product()
}

/// Whether a train's output turns the same way as its input: every external mesh reverses, so an
/// even number of them keeps the direction. A 3-gear box (top gear, idler, output: two meshes)
/// keeps it, a 4-gear box reverses it.
pub fn same_direction(external_meshes: usize) -> bool {
    external_meshes % 2 == 0
}

/// The slipper's slip torque, N·m: T = n μ F r over `faces` friction faces, at a spring force
/// `force` (N) and the pads' mean radius `radius` (mm), with the friction coefficient `mu`.
pub fn slip_torque(faces: u32, mu: f64, force: f64, radius: f64) -> f64 {
    f64::from(faces) * mu * force * radius / 1000.0
}

/// A pad's mean radius for uniform wear, mm: the middle of its inner and outer radii.
pub fn pad_radius(inner: f64, outer: f64) -> f64 {
    (inner + outer) / 2.0
}

/// The friction coefficient of a TPU slipper pad on a steel plate, dry. *Proposal*: no source
/// gave pad friction coefficients (the RC notes, section 6, gaps).
pub const PAD_FRICTION: f64 = 0.35;

/// The rate of a helical spring of square wire `side` mm on a side, `mean` mm across its wire's
/// middle, with `turns` active turns, N/mm: k = G a⁴ / (5.586 D³ n), the round wire's
/// k = G d⁴ / (8 D³ n) with a square's torsion constant, 0.1406 a⁴, for the round's π d⁴ / 32.
/// A diamond, the square standing on a corner as a printed spring has it so every face leans 45°,
/// has the same section. `shear` is the material's shear modulus G, MPa.
pub fn square_coil_rate(shear: f64, side: f64, mean: f64, turns: f64) -> f64 {
    let torsion = 0.1406 * side.powi(4);
    // δ = F (D/2)² · π D n / (G J): the wire's twist over its length.
    shear * torsion / ((mean / 2.0).powi(2) * PI * mean * turns)
}

/// The force of a spring of `rate` N/mm compressed `compression` mm, N.
pub fn spring_force(rate: f64, compression: f64) -> f64 {
    rate * compression.max(0.0)
}

/// The shear modulus of a printed part in a material, MPa: about 70 % of the solid plastic's,
/// for the layers' bonds. *Proposal*: no source gave printed springs' moduli.
pub fn printed_shear_modulus(material: &str) -> f64 {
    match material.to_ascii_uppercase().as_str() {
        "PLA" => 850.0,
        "ABS" | "ASA" => 560.0,
        "PA" | "PA-CF" | "NYLON" => 400.0,
        "PC" => 600.0,
        "TPU" => 7.0,
        // PETG, and what the profile names otherwise.
        _ => 480.0,
    }
}

/// A portal's drop, mm: the gears' centre distance m (z₁ + z₂) / 2, about the ground clearance it
/// gains under the axle tube (the RC notes, section 5).
pub fn portal_drop(module: f64, input_teeth: u32, output_teeth: u32) -> f64 {
    module * f64::from(input_teeth + output_teeth) / 2.0
}

/// A car's top speed, km/h: the motor's speed (kV × volts, unloaded) over the whole ratio, as the
/// wheel's circumference covers ground (the plan, `gearbox`'s top speed hint).
pub fn top_speed_kmh(kv: f64, volts: f64, ratio: f64, tire: f64) -> f64 {
    if ratio <= 0.0 {
        return 0.0;
    }
    kv * volts / ratio * PI * tire * 60.0 / 1.0e6
}

/// How far a car rolls for one turn of its motor, mm: π D / ratio.
pub fn rollout(tire: f64, ratio: f64) -> f64 {
    if ratio <= 0.0 {
        0.0
    } else {
        PI * tire / ratio
    }
}

/// A spur gear stage's efficiency, as gearboxes' makers give it: about 0.95 a mesh. *Proposal*:
/// the RC notes give 85 % for two stages (section 4).
pub const MESH_EFFICIENCY: f64 = 0.95;

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// Whether two gears in mesh at `contact` turn the same way as their joints count them: gear A
/// about the line through `at_a` along `axis_a`, gear B about the line through `at_b` along
/// `axis_b`, each turning positively by the right-hand rule about its axis. They roll without
/// slipping, so their surfaces move together at the contact: the same way when turning both
/// forward moves the contact the same way on both. SolidCraft's gear coupling turns the driven
/// joint the other way unless it is internal; this says which to ask for, whatever the axes.
pub fn same_way(axis_a: V3, at_a: V3, axis_b: V3, at_b: V3, contact: V3) -> bool {
    let va = cross(axis_a, sub(contact, at_a));
    let vb = cross(axis_b, sub(contact, at_b));
    dot(va, vb) > 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn spiders_assemble_when_twice_the_side_teeth_share_them_out() {
        // 2 × 16 / 4 = 8, 2 × 16 / 3 is not whole; 2 always assembles.
        assert!(spiders_assemble(16, 4) && spiders_assemble(16, 2) && !spiders_assemble(16, 3));
        assert!(spiders_assemble(18, 3) && spiders_assemble(15, 2) && !spiders_assemble(15, 4));
        assert!(spiders_assemble(14, 4) && !spiders_assemble(13, 4) && !spiders_assemble(10, 0));
    }

    #[test]
    fn cone_angles_are_the_notes() {
        // The notes: 10/16 gives 32.0° and 58.0°; 10/14 35.5° and 54.5°; 11/16 34.5° and 55.5°.
        let (s, d) = cone_angles(10, 16);
        assert!(near(s, 32.005, 0.001) && near(d, 57.995, 0.001), "{s} {d}");
        let (s, d) = cone_angles(10, 14);
        assert!(near(s, 35.54, 0.01) && near(d, 54.46, 0.01));
        let (s, _) = cone_angles(11, 16);
        assert!(near(s, 34.51, 0.01));
    }

    #[test]
    fn one_wheel_held_turns_the_other_twice_as_fast() {
        // The case at 100 rpm, the left wheel held: the right at 200, the spiders at 100 × 16/10.
        assert_eq!(other_output(100.0, 0.0), 200.0);
        assert_eq!(case_speed(0.0, 200.0), 100.0);
        assert!(near(spider_spin(0.0, 200.0, 16, 10), -160.0, 1e-9));
        // Straight ahead, nothing spins in the case.
        assert_eq!(spider_spin(100.0, 100.0, 16, 10), 0.0);
        assert_eq!(other_output(100.0, 100.0), 100.0);
    }

    #[test]
    fn idlers_change_the_direction_not_the_ratio() {
        // A 15 tooth pinion on a 60 tooth spur, then a 20 tooth top gear through a 26 tooth idler to
        // a 52 tooth output: 4 × 2.6 = 10.4, as the B6's internal 2.60 has it.
        let ratio = train_ratio(&[(15, 60), (20, 26), (26, 52)]);
        assert!(near(ratio, 10.4, 1e-12));
        assert!(near(train_ratio(&[(20, 26), (26, 52)]), train_ratio(&[(20, 52)]), 1e-12));
        // The 3-gear box keeps the top shaft's direction (two meshes), the 4-gear box reverses it.
        assert!(same_direction(2) && !same_direction(3) && !same_direction(1));
    }

    #[test]
    fn the_slippers_spring_and_torque_are_worked_by_hand() {
        // A diamond wire 4 mm on a side, 12 mm across its middle, 3 active turns, in a printed
        // material of G = 480 MPa: k = 480 × 0.1406 × 256 / (36 × π × 12 × 3) = 4.244 N/mm.
        let k = square_coil_rate(480.0, 4.0, 12.0, 3.0);
        assert!(near(k, 480.0 * 0.1406 * 256.0 / (36.0 * PI * 36.0), 1e-12));
        assert!(near(k, 4.244, 0.001), "{k}");
        // It agrees with the round wire's formula's shape: 5.586 for the round's 8.
        assert!(near(480.0 * 256.0 / (5.586 * 1728.0 * 3.0), k, 0.001));
        // Compressed 6 mm: 25.5 N. Two TPU pads on steel (μ 0.35) at a 9.5 mm mean radius slip
        // at 2 × 0.35 × 25.47 × 9.5 = 169 N·mm.
        let f = spring_force(k, 6.0);
        assert!(near(f, 25.46, 0.01), "{f}");
        let t = slip_torque(2, PAD_FRICTION, f, pad_radius(6.0, 13.0));
        assert!(near(t, 0.16933, 0.0001), "{t}");
        // A single pad slips at half that; a bought 10 N/mm spring pressed 3 mm, 30 N.
        assert!(near(slip_torque(1, PAD_FRICTION, f, 9.5), t / 2.0, 1e-12));
        assert_eq!(spring_force(10.0, 3.0), 30.0);
        assert_eq!(spring_force(10.0, -1.0), 0.0);
    }

    #[test]
    fn a_portal_drops_by_its_centre_distance() {
        // The card's 12 → 24 teeth at module 1: 18 mm lower, 2:1 slower.
        assert_eq!(portal_drop(1.0, 12, 24), 18.0);
        assert_eq!(train_ratio(&[(12, 24)]), 2.0);
        // TRX-4: 3.09 × about 2.56 makes its 7.90 at the axle.
        assert!(near(train_ratio(&[(11, 34)]) * 2.556, 7.90, 0.01));
    }

    #[test]
    fn top_speed_follows_kv_volts_ratio_and_tire() {
        // 3000 kV at 7.4 V is 22,200 rpm; over 10.4 to an 85 mm tire: 34.2 km/h.
        let v = top_speed_kmh(3000.0, 7.4, 10.4, 85.0);
        assert!(near(v, 22_200.0 / 10.4 * PI * 85.0 * 60.0 / 1.0e6, 1e-9) && near(v, 34.2, 0.05), "{v}");
        assert!(near(rollout(85.0, 10.4), PI * 85.0 / 10.4, 1e-12));
        assert_eq!(top_speed_kmh(3000.0, 7.4, 0.0, 85.0), 0.0);
    }

    #[test]
    fn meshing_gears_turn_their_joints_one_way_or_the_other() {
        // Two spur gears side by side, both axes up, touching between them: they turn opposite
        // ways (an external mesh); a pinion inside a ring turns the same way.
        assert!(!same_way([0.0, 0.0, 1.0], [0.0; 3], [0.0, 0.0, 1.0], [30.0, 0.0, 0.0], [10.0, 0.0, 0.0]));
        assert!(same_way([0.0, 0.0, 1.0], [0.0; 3], [0.0, 0.0, 1.0], [5.0, 0.0, 0.0], [10.0, 0.0, 0.0]));
        // A bevel pinion along +X, its axis pointing at the apex (−X), driving a ring on a case
        // that turns about +Z: the contact (R sin δ, 0, R cos δ) from the apex moves the same way
        // on both for positive turns.
        let (r, d) = (21.0, 72.0f64.to_radians());
        let contact = [r * d.sin(), 0.0, r * d.cos()];
        assert!(same_way([0.0, 0.0, 1.0], [0.0; 3], [-1.0, 0.0, 0.0], [0.0; 3], contact));
        // Turn the pinion's axis round and its joint counts the other way.
        assert!(!same_way([0.0, 0.0, 1.0], [0.0; 3], [1.0, 0.0, 0.0], [0.0; 3], contact));
    }
}
