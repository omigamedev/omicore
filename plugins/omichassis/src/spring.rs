//! Coil springs, apart from SolidCraft: the rate of a printed spring of diamond wire or of a bought
//! round-wire one, its pitch and its solid length, the plastics a spring prints in, and what a
//! corner's mass does on it: the wheel rate, the ride frequency and the sag.
//!
//! A close-coiled helical spring deflects by twisting its wire: a force F twists the wire by the
//! torque F·D/2 along its length π·D·n, so it deflects δ = F·π·D³·n / (4·G·J), and its rate is
//! k = 4·G·J / (π·D³·n), with D the coil's mean diameter, n its active coils, G the material's
//! shear modulus and J the wire's torsion constant. A round wire of diameter d has J = π·d⁴/32,
//! which gives the textbook k = G·d⁴ / (8·D³·n) (suspension_steering.md, section 7). A square wire
//! of side a, which a diamond is turned by 45°, has J = 0.1406·a⁴ (Roark's 2.25·(a/2)⁴). A printed
//! spring's wire is a diamond so that both its undersides lean 45° and it prints without support;
//! its size here is the diamond's width across, its height along the axis too, so a = w/√2.
//!
//! The moduli are typical datasheet values for parts printed solid, not measured: a printed
//! spring's real rate depends on its walls, its layers and the plastic's grade, so print one, load
//! it and correct the material if it differs. Pure math, tested natively.

use std::f64::consts::PI;

/// A plastic a spring prints in: its key, its name and its shear modulus (N/mm²).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plastic {
    pub key: &'static str,
    pub name: &'static str,
    pub shear: f64,
}

/// G = E / (2 (1 + ν)), from a solid print's tensile modulus E and Poisson's ratio ν.
pub const PLASTICS: [Plastic; 5] = [
    Plastic { key: "PLA", name: "PLA", shear: 1100.0 },     // unverified: E ≈ 3.0 GPa, ν ≈ 0.35
    Plastic { key: "PETG", name: "PETG", shear: 650.0 },    // unverified: E ≈ 1.8 GPa, ν ≈ 0.38
    Plastic { key: "ASA", name: "ASA or ABS", shear: 700.0 }, // unverified: E ≈ 1.9 GPa, ν ≈ 0.35
    Plastic { key: "PA", name: "Nylon (PA)", shear: 460.0 }, // unverified: E ≈ 1.3 GPa, ν ≈ 0.4
    Plastic { key: "TPU", name: "TPU 95A", shear: 9.0 },    // unverified: E ≈ 26 MPa, ν ≈ 0.48
];

/// The plastic a key or a printer's material names: `PETG`, `pla`, `PA12`, `Nylon`, `TPU 95A`,
/// `ABS`. PETG for one it doesn't know.
pub fn plastic(name: &str) -> Plastic {
    let upper = name.to_ascii_uppercase();
    let key = if upper.contains("TPU") {
        "TPU"
    } else if upper.starts_with("PLA") {
        "PLA"
    } else if upper.starts_with("ASA") || upper.starts_with("ABS") {
        "ASA"
    } else if upper.starts_with("PA") || upper.starts_with("NYLON") {
        "PA"
    } else {
        "PETG"
    };
    PLASTICS.into_iter().find(|p| p.key == key).expect("a plastic of the table")
}

/// The shear modulus of spring steel (music wire), N/mm².
pub const STEEL_SHEAR: f64 = 79_300.0;

/// A square's torsion constant per a⁴ (Roark: K = 2.25 (a/2)⁴).
const SQUARE: f64 = 0.140_625;

/// The torsion constant of a diamond wire `w` across, mm⁴: a square of side w/√2.
pub fn diamond_torsion(w: f64) -> f64 {
    SQUARE * (w * w / 2.0).powi(2)
}

/// The rate (N/mm) of a spring of `coils` active coils of mean diameter `mean`, of a wire whose
/// torsion constant is `torsion`, in a material of shear modulus `shear`.
pub fn rate(shear: f64, torsion: f64, mean: f64, coils: f64) -> f64 {
    4.0 * shear * torsion / (PI * mean.powi(3) * coils)
}

/// The rate (N/mm) of a printed spring of diamond wire `w` across.
pub fn diamond_rate(shear: f64, w: f64, mean: f64, coils: f64) -> f64 {
    rate(shear, diamond_torsion(w), mean, coils)
}

/// The rate (N/mm) of a round-wire spring: G·d⁴ / (8·D³·n).
pub fn round_rate(shear: f64, d: f64, mean: f64, coils: f64) -> f64 {
    rate(shear, PI * d.powi(4) / 32.0, mean, coils)
}

/// The greatest shear stress (N/mm²) in a printed spring's diamond wire `w` across, wound at mean
/// radius `mean`, pushed by `force` (N): the torque force · mean twisting a square of side
/// a = w/√2, τ = T / (0.208 a³) (Roark, a square bar's greatest stress, at the middle of its
/// sides), raised by Wahl's factor for the coil's curvature and the wire's direct shear,
/// K = (4C − 1)/(4C − 4) + 0.615/C with C = 2·mean / a. Standing, the wire lies in the layers, so
/// this stress runs along them: what each stroke asks of their bond.
pub fn diamond_stress(w: f64, mean: f64, force: f64) -> f64 {
    let a = w / 2f64.sqrt();
    let c = 2.0 * mean / a;
    let wahl = (4.0 * c - 1.0) / (4.0 * c - 4.0) + 0.615 / c;
    wahl * force * mean / (0.208 * a.powi(3))
}

/// The angle (radians) a coil's wire climbs from the plane square to its axis: its pitch over
/// the circle of its mean radius.
pub fn helix_angle(pitch: f64, mean: f64) -> f64 {
    (pitch / (2.0 * PI * mean)).atan()
}

/// A coil spring's lengths along its axis: its wire's height `wire` (a diamond's width, a round
/// wire's diameter), its active coils and its free length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coil {
    pub wire: f64,
    pub coils: f64,
    pub free: f64,
    /// The inactive coils its ends add to its solid length: a printed spring cut flat at both ends
    /// has half a coil at each, a bought one closed and ground ends of a coil each.
    pub ends: f64,
}

impl Coil {
    /// A printed spring, its two ends cut flat across the wire: free length = n·p + w.
    pub fn printed(wire: f64, coils: f64, free: f64) -> Coil {
        Coil { wire, coils, free, ends: 1.0 }
    }

    /// A bought spring with closed and ground ends.
    pub fn bought(wire: f64, coils: f64, free: f64) -> Coil {
        Coil { wire, coils, free, ends: 2.0 }
    }

    /// The rise of one active coil.
    pub fn pitch(&self) -> f64 {
        (self.free - self.ends * self.wire) / self.coils
    }

    /// Its length with every coil touching the next.
    pub fn solid(&self) -> f64 {
        (self.coils + self.ends) * self.wire
    }

    /// How far it compresses before it is solid.
    pub fn to_solid(&self) -> f64 {
        self.free - self.solid()
    }
}

/// A shock's wheel side: the rate at the wheel for an installation ratio (spring travel over
/// wheel travel), and the ride frequency of a corner mass on it, f = √(k/m) / 2π. N/mm, grams
/// and Hz.
pub fn wheel_rate(spring: f64, ratio: f64) -> f64 {
    spring * ratio * ratio
}

pub fn ride_frequency(wheel_rate: f64, grams: f64) -> f64 {
    // N/mm to N/m and grams to kilograms.
    (wheel_rate * 1000.0 / (grams / 1000.0)).sqrt() / (2.0 * PI)
}

/// Standard gravity, m/s².
pub const GRAVITY: f64 = 9.806_65;

/// What a corner of `grams` weighs at the shock through an installation ratio (spring travel over
/// wheel travel), N: by virtual work the shock carries the wheel's load over the ratio.
pub fn load_at_shock(grams: f64, ratio: f64) -> f64 {
    grams / 1000.0 * GRAVITY / ratio
}

/// How far a spring of `rate` (N/mm), compressed `preload` mm already, compresses more under
/// `load` (N): none while the preload holds it. Unbounded: past the stroke it is on its stop.
pub fn static_sag(rate: f64, preload: f64, load: f64) -> f64 {
    (load / rate - preload).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance
    }

    #[test]
    fn a_printed_spring_s_rate_is_its_diamond_wire_twisting() {
        // A diamond 4 across is a square of side 2.83: J = 0.140625 × 2.83⁴ = 0.140625 × 64 = 9.0.
        assert!(near(diamond_torsion(4.0), 9.0, 1e-12));
        // In PETG (G = 650 N/mm²), 22 mean, 6 coils: k = 4 × 650 × 9 / (π × 22³ × 6)
        // = 23 400 / 200 712 = 0.11659 N/mm.
        let k = diamond_rate(650.0, 4.0, 22.0, 6.0);
        assert!(near(k, 23_400.0 / (PI * 10_648.0 * 6.0), 1e-12) && near(k, 0.1166, 1e-4), "{k}");
        // Twice the coils, half the rate; twice the wire, sixteen times; PLA's stiffer.
        assert!(near(diamond_rate(650.0, 4.0, 22.0, 12.0), k / 2.0, 1e-12));
        assert!(near(diamond_rate(650.0, 8.0, 22.0, 6.0), 16.0 * k, 1e-9));
        assert!(diamond_rate(plastic("PLA").shear, 4.0, 22.0, 6.0) > k);
        // A square of the same width is stiffer than a round wire, about 1.43 times.
        assert!(near(rate(1.0, SQUARE * 4f64.powi(4), 20.0, 5.0) / round_rate(1.0, 4.0, 20.0, 5.0), SQUARE * 32.0 / PI, 1e-12));
    }

    #[test]
    fn a_printed_spring_s_stress_is_its_twisted_square_wire_s_raised_by_wahl() {
        // A 4 mm diamond is a square of side 2√2 = 2.828; at 11 mm mean C = 22 / 2.828 = 7.778,
        // K = 30.11 / 27.11 + 0.0791 = 1.1898. 10 N twist it by 110 N·mm: 110 / (0.208 × 22.63)
        // = 23.37 MPa, times K 27.80.
        let a = 2.0 * 2f64.sqrt();
        let c = 22.0 / a;
        let k = (4.0 * c - 1.0) / (4.0 * c - 4.0) + 0.615 / c;
        let tau = diamond_stress(4.0, 11.0, 10.0);
        assert!(near(tau, k * 110.0 / (0.208 * a.powi(3)), 1e-9) && near(tau, 27.80, 0.01) && near(k, 1.1898, 1e-4), "{tau} {k}");
        // Twice the force, twice the stress; a wire twice as thick, near an eighth.
        assert!(near(diamond_stress(4.0, 11.0, 20.0), 2.0 * tau, 1e-9));
        assert!(diamond_stress(8.0, 11.0, 10.0) < tau / 6.0);
        // A coil rising its own circumference a turn climbs 45°; flat, none.
        assert!(near(helix_angle(2.0 * PI * 5.0, 5.0), PI / 4.0, 1e-12) && helix_angle(0.0, 5.0) == 0.0);
    }

    #[test]
    fn a_round_wire_spring_is_the_textbook_one() {
        // Music wire 1.2, 18 mean, 8 coils: k = 79 300 × 1.2⁴ / (8 × 18³ × 8) = 164 435 / 373 248
        // = 0.4405 N/mm.
        let k = round_rate(STEEL_SHEAR, 1.2, 18.0, 8.0);
        assert!(near(k, 79_300.0 * 2.0736 / (8.0 * 5832.0 * 8.0), 1e-12) && near(k, 0.4405, 1e-4), "{k}");
    }

    #[test]
    fn a_spring_s_lengths_are_its_coils_and_its_ends() {
        // A printed spring 64 long of 6 coils of a 4 mm diamond: each coil rises (64 − 4) / 6 = 10,
        // it is solid at 7 × 4 = 28, 36 below its free length.
        let c = Coil::printed(4.0, 6.0, 64.0);
        assert!(near(c.pitch(), 10.0, 1e-12) && near(c.solid(), 28.0, 1e-12) && near(c.to_solid(), 36.0, 1e-12));
        // A bought one 50 long of 8 coils of 1.2 wire, closed and ground: solid at 12.
        let b = Coil::bought(1.2, 8.0, 50.0);
        assert!(near(b.solid(), 12.0, 1e-12) && near(b.pitch(), (50.0 - 2.4) / 8.0, 1e-12));
    }

    #[test]
    fn plastics_are_found_by_the_printer_s_names() {
        for (name, key) in [("PETG", "PETG"), ("pla+", "PLA"), ("PLA Tough", "PLA"), ("ABS", "ASA"), ("ASA", "ASA"), ("PA12", "PA"), ("PA-CF", "PA"), ("Nylon 6", "PA"), ("TPU 95A", "TPU"), ("PC", "PETG")] {
            assert_eq!(plastic(name).key, key, "{name}");
        }
        assert!(PLASTICS.iter().all(|p| p.shear > 0.0));
    }

    #[test]
    fn the_wheel_feels_the_spring_through_the_ratio_squared() {
        // 0.4 N/mm through a ratio of 0.6: 0.144 N/mm, 144 N/m; 400 g on it rings at
        // √(144 / 0.4) / 2π = 3.02 Hz.
        let w = wheel_rate(0.4, 0.6);
        assert!(near(w, 0.144, 1e-12));
        assert!(near(ride_frequency(w, 400.0), 360f64.sqrt() / (2.0 * PI), 1e-12) && near(ride_frequency(w, 400.0), 3.02, 0.005));
    }

    #[test]
    fn a_corner_sags_its_load_over_the_rate_less_the_preload() {
        // 400 g weighs 3.92 N at the wheel; through a ratio of 0.6 the shock carries 6.54 N.
        let load = load_at_shock(400.0, 0.6);
        assert!(near(load, 0.4 * 9.806_65 / 0.6, 1e-12) && near(load, 6.54, 0.005));
        // On 0.5 N/mm preloaded 2.95 mm (1.475 N): 13.07 − 2.95 = 10.12 mm more.
        assert!(near(static_sag(0.5, 2.95, load), load / 0.5 - 2.95, 1e-12));
        // A preload that holds the corner leaves it fully extended.
        assert_eq!(static_sag(5.0, 2.95, load), 0.0);
    }
}
