//! The geometry of a corner, apart from SolidCraft: the steering axis that caster and kingpin
//! inclination (KPI) tilt, and what follows from it at the ground (scrub radius, trail) and as the
//! wheel steers (camber). Pure math, tested natively.
//!
//! The car's frame: x forward, y out towards the wheel (a left wheel's +Y), z up; mm and degrees.
//! The formulas are the research notes' (`docs/research/notes/Printable RC vehicle
//! mechanics/suspension_steering.md`, sections 1 and 5): scrub ≈ d − r·tan λ, trail ≈ r·tan ν − e,
//! and the steered camber of a wheel turned about the steering axis (Rodrigues' formula).

pub type V3 = [f64; 3];

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn scale(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}

pub fn unit(a: V3) -> V3 {
    scale(a, 1.0 / norm(a))
}

/// `v` turned by `angle` radians about the unit axis `k`, right-handed (Rodrigues' formula).
pub fn rotate(v: V3, k: V3, angle: f64) -> V3 {
    let (s, c) = angle.sin_cos();
    add(add(scale(v, c), scale(cross(k, v), s)), scale(k, dot(k, v) * (1.0 - c)))
}

/// Micrometres (and millionths of a degree), and 0, not −0: what replies and commands carry.
pub fn round(x: f64) -> f64 {
    (x * 1e6).round() / 1e6 + 0.0
}

/// A value for a reply, to a thousandth.
pub fn milli(x: f64) -> f64 {
    (x * 1e3).round() / 1e3 + 0.0
}

/// A steering axis, as caster and kingpin inclination tilt it from vertical.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Axis {
    /// Caster ν, degrees: the top tilted rearward, seen from the side.
    pub caster: f64,
    /// Kingpin inclination λ, degrees: the top tilted inboard, seen from the front.
    pub kpi: f64,
}

impl Axis {
    /// The axis's direction, upward, in the car's frame: (−tan ν, −tan λ, 1) made unit.
    pub fn direction(&self) -> V3 {
        unit([-self.caster.to_radians().tan(), -self.kpi.to_radians().tan(), 1.0])
    }
}

/// The numbers a corner's steering axis gives, for a wheel of radius `radius` (loaded) whose
/// centre plane lies `offset` mm out from the axis at hub height and whose centre lies `lead` mm
/// ahead of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Corner {
    pub axis: Axis,
    pub radius: f64,
    pub offset: f64,
    pub lead: f64,
}

impl Corner {
    /// Where the steering axis meets the ground, from the point where it crosses hub height: ahead
    /// by r·tan ν and out by r·tan λ.
    pub fn ground_point(&self) -> V3 {
        let k = self.axis.direction();
        let t = -self.radius / k[2];
        scale(k, t)
    }

    /// The scrub radius: how far the contact patch's centre lies out from where the steering axis
    /// meets the ground, d − r·tan λ. Positive when the axis meets the ground inboard of the patch
    /// (Altair's sign), 0 for centre-point steering.
    pub fn scrub(&self) -> f64 {
        self.offset - self.ground_point()[1]
    }

    /// The mechanical trail: how far behind where the axis meets the ground the contact patch is,
    /// r·tan ν − e. Positive trail centres the steering.
    pub fn trail(&self) -> f64 {
        self.ground_point()[0] - self.lead
    }

    /// The camber of the wheel turned `steer` degrees about the steering axis, counter-clockwise
    /// seen from above (the left wheel steering left, inside the turn), degrees: positive when its
    /// top leans out. The wheel starts upright, its axle along +Y. Caster leans both wheels' tops
    /// into the turn, asin(sin ν · sin δ): the inside wheel positive and the outside negative; KPI
    /// leans both out, about asin(sin λ · cos λ · (1 − cos δ)).
    pub fn camber(&self, steer: f64) -> f64 {
        let spin = rotate([0.0, 1.0, 0.0], self.axis.direction(), steer.to_radians());
        // The axle's outer end rising tips the wheel's top in: negative camber.
        -spin[2].asin().to_degrees()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance
    }

    #[test]
    fn a_vertical_axis_meets_the_ground_under_itself() {
        let c = Corner { axis: Axis { caster: 0.0, kpi: 0.0 }, radius: 42.5, offset: 12.0, lead: 0.0 };
        assert_eq!(c.axis.direction(), [0.0, 0.0, 1.0]);
        // No KPI: the scrub radius is the offset; no caster: no trail.
        assert!(near(c.scrub(), 12.0, 1e-12) && near(c.trail(), 0.0, 1e-12));
        assert!(near(c.camber(30.0), 0.0, 1e-12));
    }

    #[test]
    fn scrub_and_trail_follow_the_research_notes_formulas() {
        // A 1/10 wheel of 55 mm radius on 25° of caster: r · tan 25° = 25.6 mm of trail (the notes'
        // worked example).
        let c = Corner { axis: Axis { caster: 25.0, kpi: 0.0 }, radius: 55.0, offset: 0.0, lead: 0.0 };
        assert!(near(c.trail(), 55.0 * 25f64.to_radians().tan(), 1e-9) && near(c.trail(), 25.65, 0.01));
        // A wheel centre 3 mm ahead of the axis takes 3 off.
        assert!(near(Corner { lead: 3.0, ..c }.trail(), 22.65, 0.01));
        // KPI 10° on a 42.5 mm wheel whose centre plane is 12 mm out: 12 − 42.5 · tan 10° = 4.506.
        let k = Corner { axis: Axis { caster: 0.0, kpi: 10.0 }, radius: 42.5, offset: 12.0, lead: 0.0 };
        assert!(near(k.scrub(), 12.0 - 42.5 * 10f64.to_radians().tan(), 1e-9) && near(k.scrub(), 4.506, 0.001));
        // Zero scrub needs d = r · tan λ.
        assert!(near(Corner { offset: 42.5 * 10f64.to_radians().tan(), ..k }.scrub(), 0.0, 1e-9));
        // Caster and KPI together: each holds its own, measured along x and y at the ground.
        let both = Corner { axis: Axis { caster: 10.0, kpi: 8.0 }, radius: 42.5, offset: 12.0, lead: 0.0 };
        assert!(near(both.trail(), 42.5 * 10f64.to_radians().tan(), 1e-9));
        assert!(near(both.scrub(), 12.0 - 42.5 * 8f64.to_radians().tan(), 1e-9));
    }

    #[test]
    fn steering_tilts_the_wheels_as_the_notes_say() {
        // The notes' example: 25° of caster at 30° of steer gives about 12.2° of camber, the inside
        // wheel positive (asin(sin ν sin δ)) and the outside one negative.
        let c = Corner { axis: Axis { caster: 25.0, kpi: 0.0 }, radius: 55.0, offset: 0.0, lead: 0.0 };
        let exact = (25f64.to_radians().sin() * 30f64.to_radians().sin()).asin().to_degrees();
        assert!(near(c.camber(30.0), exact, 1e-9) && near(exact, 12.2, 0.05));
        assert!(near(c.camber(-30.0), -exact, 1e-9));
        // 10° of KPI adds about 1.3° of positive camber to both.
        let k = Corner { axis: Axis { caster: 0.0, kpi: 10.0 }, ..c };
        let kpi = |d: f64| (10f64.to_radians().sin() * 10f64.to_radians().cos() * (1.0 - d.to_radians().cos())).asin().to_degrees();
        assert!(near(k.camber(30.0), kpi(30.0), 1e-9) && near(k.camber(-30.0), kpi(30.0), 1e-9) && near(kpi(30.0), 1.32, 0.01));
    }

    #[test]
    fn a_turn_about_an_axis_is_right_handed() {
        let v = rotate([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], std::f64::consts::FRAC_PI_2);
        assert!(near(v[0], 0.0, 1e-12) && near(v[1], 1.0, 1e-12));
        assert!(near(norm(rotate([1.0, 2.0, 3.0], unit([1.0, 1.0, 0.0]), 0.7)), norm([1.0, 2.0, 3.0]), 1e-12));
        assert_eq!((round(-1e-9), milli(2.34567)), (0.0, 2.346));
    }
}
