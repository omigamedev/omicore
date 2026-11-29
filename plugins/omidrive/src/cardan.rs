//! A universal (Cardan) joint's motion: where its output is and how fast it turns for an input
//! angle at a bend, the ripple that makes, and Spicer's advisory for fast shafts. Pure math, tested
//! against the textbook formulas (the RC notes, drivetrain.md, section 2).
//!
//! Angles are in radians. The input angle γ counts from where the joint is built: the input yoke's
//! pin square to the plane of the bend, the output yoke's pin in it. There the output lags most
//! (tan γ₂ = cos β tan γ₁), and its speed is
//!
//! ω₂ / ω₁ = cos β / (1 − sin²β sin²γ₁),
//!
//! the textbook ω₂ / ω₁ = cos β / (1 − sin²β cos²γ₁) with γ counted from a quarter turn later, the
//! input pin in the plane of the bend. SolidCraft's joint solver, driving a joint built this way,
//! gives the same output angle (fixtures in the tests).

use std::f64::consts::FRAC_PI_2;

/// The output yoke's angle when the input has turned `input` from where the joint was built, at a
/// bend of `beta`: tan γ₂ = cos β tan γ₁, continuous through every turn.
pub fn output_angle(input: f64, beta: f64) -> f64 {
    let turns = (input / std::f64::consts::PI).round();
    let rest = input - turns * std::f64::consts::PI;
    rest.sin().mul_add(beta.cos(), 0.0).atan2(rest.cos()) + turns * std::f64::consts::PI
}

/// The output's speed over the input's, at input angle `input` and bend `beta`.
pub fn speed_ratio(input: f64, beta: f64) -> f64 {
    let (sb, sg) = (beta.sin(), input.sin());
    beta.cos() / (1.0 - sb * sb * sg * sg)
}

/// The textbook's form (Wikipedia, "Universal joint"), its input angle counted from the input pin
/// lying in the plane of the bend: a quarter turn after [`speed_ratio`]'s.
pub fn textbook_ratio(input_from_plane: f64, beta: f64) -> f64 {
    let (sb, cg) = (beta.sin(), input_from_plane.cos());
    beta.cos() / (1.0 - sb * sb * cg * cg)
}

/// The speed ripple at a bend of `beta`: the slowest and fastest the output turns, as a share of
/// the input's speed (cos β and 1 / cos β, each twice a turn), and the swing between them, sin²β /
/// cos β.
pub fn ripple(beta: f64) -> (f64, f64, f64) {
    let c = beta.cos();
    (c, 1.0 / c, beta.sin().powi(2) / c)
}

/// Spicer's advisory for a heavy shaft at `rpm`: about 31.6 / ω (ω in rad/s) as the largest bend
/// that runs smoothly (the RC notes' reading of Spicer's chart: a near-constant ω²β of about 1000
/// rad/s²). Radians; a quarter turn at 0 rpm.
pub fn spicer_limit(rpm: f64) -> f64 {
    if rpm <= 0.0 {
        return FRAC_PI_2;
    }
    let omega = rpm * 2.0 * std::f64::consts::PI / 60.0;
    (31.6 / omega).min(FRAC_PI_2)
}

/// A double joint's output angle: two joints, each at `beta`, the centre yoke's two pins in one
/// plane (in phase). The second joint turns its input a quarter turn on from the first's, so it
/// undoes the first's lag: tan γ₃ = tan γ₂ / cos β₂.
pub fn double_output(input: f64, beta1: f64, beta2: f64) -> f64 {
    let middle = output_angle(input, beta1);
    let turns = (middle / std::f64::consts::PI).round();
    let rest = middle - turns * std::f64::consts::PI;
    rest.sin().atan2(rest.cos() * beta2.cos()) + turns * std::f64::consts::PI
}

/// How far, as the most of a turn, a double joint's output leads or lags its input when its two
/// bends differ: 0 when they are equal.
pub fn double_error(beta1: f64, beta2: f64) -> f64 {
    (0..360).map(|k| f64::from(k).to_radians()).map(|g| (double_output(g, beta1, beta2) - g).abs()).fold(0.0, f64::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deg(x: f64) -> f64 {
        x.to_radians()
    }

    #[test]
    fn the_speed_is_the_textbooks_a_quarter_turn_on() {
        for beta in [5.0, 20.0, 30.0, 45.0] {
            for g in (0..360).step_by(7) {
                let g = deg(f64::from(g));
                let ours = speed_ratio(g, deg(beta));
                let book = textbook_ratio(g + FRAC_PI_2, deg(beta));
                assert!((ours - book).abs() < 1e-12, "{beta} {g}");
            }
        }
    }

    #[test]
    fn the_speed_is_the_output_angles_rate() {
        // A numerical derivative of the output angle against the closed form.
        let beta = deg(30.0);
        for g in (0..360).step_by(11) {
            let g = deg(f64::from(g));
            let h = 1e-6;
            let rate = (output_angle(g + h, beta) - output_angle(g - h, beta)) / (2.0 * h);
            assert!((rate - speed_ratio(g, beta)).abs() < 1e-6, "{g}: {rate}");
        }
        // Over a whole turn the output keeps up: a turn in, a turn out.
        assert!((output_angle(deg(360.0), beta) - deg(360.0)).abs() < 1e-12);
        assert!((output_angle(deg(720.0), deg(40.0)) - deg(720.0)).abs() < 1e-12);
    }

    #[test]
    fn the_ripple_is_cos_and_its_inverse() {
        // The RC notes' table: 3.1 % at 10°, 12.4 % at 20°, 28.9 % at 30°, 70.7 % at 45°.
        for (beta, swing) in [(10.0, 3.1), (20.0, 12.4), (30.0, 28.9), (45.0, 70.7)] {
            let (low, high, pp) = ripple(deg(beta));
            assert!((pp * 100.0 - swing).abs() < 0.05, "{beta}: {}", pp * 100.0);
            assert!((low - deg(beta).cos()).abs() < 1e-12 && (high * low - 1.0).abs() < 1e-12);
            // The slowest and fastest of the formula over a turn are the ripple's ends.
            let (lo, hi) = (0..3600).map(|k| speed_ratio(deg(f64::from(k) / 10.0), deg(beta))).fold((f64::MAX, f64::MIN), |(a, b), r| (a.min(r), b.max(r)));
            assert!((lo - low).abs() < 1e-9 && (hi - high).abs() < 1e-6, "{beta}");
        }
        assert_eq!(ripple(0.0), (1.0, 1.0, 0.0));
    }

    #[test]
    fn solidcraft_drives_the_joint_as_the_formula_says() {
        // SolidCraft 0.51.2's joint.list after joint.drive on a four-revolute loop at a 30° bend,
        // the input yoke's pin square to the bend's plane: the input at 30, 60 and 90 degrees, the
        // output as joint.list gave it.
        for (input, output) in [(30.0, 26.5651), (60.0, 56.3099), (90.0, 90.0)] {
            let got = output_angle(deg(input), deg(30.0)).to_degrees();
            assert!((got - output).abs() < 1e-4, "{input}: {got}");
        }
    }

    #[test]
    fn a_double_joint_with_equal_bends_runs_constant() {
        for beta in [10.0, 25.0, 40.0] {
            for g in (0..360).step_by(13) {
                let g = deg(f64::from(g));
                assert!((double_output(g, deg(beta), deg(beta)) - g).abs() < 1e-12);
            }
            assert!(double_error(deg(beta), deg(beta)) < 1e-12);
        }
        // Unequal by 5°, the output wanders: more than half a degree at 20° and 25°.
        assert!(double_error(deg(20.0), deg(25.0)).to_degrees() > 0.5);
    }

    #[test]
    fn spicers_chart_is_about_31_6_over_omega() {
        // Spicer: 3.2° at 5000 rpm, 5.8° at 3000, 11.5° at 1500; within the reading's spread.
        for (rpm, beta) in [(5000.0, 3.2), (3000.0, 5.8), (1500.0, 11.5)] {
            let got = spicer_limit(rpm).to_degrees();
            assert!((got - beta).abs() / beta < 0.12, "{rpm}: {got}");
        }
        assert_eq!(spicer_limit(0.0), FRAC_PI_2);
    }
}
