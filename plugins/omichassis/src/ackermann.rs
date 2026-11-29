//! Steering linkages in plan view, and how near the Ackermann condition they steer. Pure math,
//! tested natively against hand-computed values.
//!
//! The Ackermann condition is cot δo − cot δi = w/L, w the distance between the kingpins and L the
//! wheelbase (`docs/research/notes/Printable RC vehicle mechanics/suspension_steering.md`, section
//! 4). A linkage steers the inside wheel δi and the outside wheel δo; its Ackermann percentage is
//! (δi − δo) / (δi − δo,ideal) × 100: 100 is ideal, 0 parallel steering, below 0 anti-Ackermann.
//! The textbook rule, steering arms aimed at the rear axle's centre (tan β = w/2L), gives only
//! about half; the arm angle β is solved numerically for the percentage asked for, and the reply
//! shows the curve, since no one linkage holds one percentage over the whole range.
//!
//! The frame: x forward, y left, the front axle on x = 0 with the kingpins at (0, ±w/2), seen from
//! above; angles counter-clockwise (steering left). Lengths in mm, angles in degrees at the edges
//! and radians inside. The kingpins are taken as vertical: caster tilts a steering arm's path a
//! little out of the plane, which this leaves out.

use std::f64::consts::PI;

type P = [f64; 2];

/// What drives the steering arms through the tie rods.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Drive {
    /// One tie rod from arm to arm: the classic trapezoid, steered by either arm.
    Trapezoid,
    /// A rack sliding across the car, its two inner balls `half` mm either side of the centre line
    /// and level with the arms' balls when the wheels point straight on, so the tie rods lie
    /// across the car.
    Rack { half: f64 },
    /// Two bellcranks turning alike (a drag link joins them as a parallelogram), their pivots
    /// `half` mm either side of the centre line, each output arm `arm` mm long, pointing along the
    /// car at the steering arms' line, its ball level with theirs.
    Bellcranks { half: f64, arm: f64 },
}

/// A steering linkage: two steering arms, their tie rods, and what drives them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Linkage {
    /// The distance between the kingpins, w.
    pub kingpins: f64,
    /// The wheelbase, L.
    pub wheelbase: f64,
    /// The steering arm's length a: from the kingpin to its ball.
    pub arm: f64,
    /// The steering arm's angle β from the car's length, towards its middle behind the axle (or
    /// out from it in front), degrees.
    pub beta: f64,
    /// The tie rods behind the axle (rear steer); else in front of it.
    pub behind: bool,
    pub drive: Drive,
}

/// The ideal outside angle for the inside angle `inner` (radians, more than 0): cot δo = cot δi +
/// w/L.
pub fn ideal_outer(inner: f64, kingpins: f64, wheelbase: f64) -> f64 {
    (1.0 / (1.0 / inner.tan() + kingpins / wheelbase)).atan()
}

/// The Ackermann percentage of a pair of angles (radians).
pub fn percent(inner: f64, outer: f64, kingpins: f64, wheelbase: f64) -> f64 {
    (inner - outer) / (inner - ideal_outer(inner, kingpins, wheelbase)) * 100.0
}

/// The radius the rear axle's centre turns on when the inside wheel is at `inner` (radians):
/// L / tan δi + w/2.
pub fn turning_radius(inner: f64, kingpins: f64, wheelbase: f64) -> f64 {
    wheelbase / inner.tan() + kingpins / 2.0
}

fn turn(v: P, a: f64) -> P {
    let (s, c) = a.sin_cos();
    [v[0] * c - v[1] * s, v[0] * s + v[1] * c]
}

fn plus(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1]]
}

fn minus(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}

fn length(a: P) -> f64 {
    a[0].hypot(a[1])
}

/// An angle brought within π of `near`.
fn wrap(a: f64, near: f64) -> f64 {
    let mut a = a;
    while a - near > PI {
        a -= 2.0 * PI;
    }
    while near - a > PI {
        a += 2.0 * PI;
    }
    a
}

/// The turn about `pivot` that puts the end of `arm` (a vector from the pivot) `rod` from `to`,
/// the one nearest `near`: none when the rod cannot reach. |pivot + R(δ)·arm − to| = rod is
/// A cos δ + B sin δ = c, solved exactly.
fn reach(pivot: P, arm: P, to: P, rod: f64, near: f64) -> Option<f64> {
    let d = minus(pivot, to);
    let c = (rod * rod - length(d).powi(2) - length(arm).powi(2)) / 2.0;
    let (a, b) = (d[0] * arm[0] + d[1] * arm[1], -d[0] * arm[1] + d[1] * arm[0]);
    let rho = a.hypot(b);
    if rho < 1e-12 || (c / rho).abs() > 1.0 {
        return None;
    }
    let (base, spread) = (b.atan2(a), (c / rho).acos());
    let (one, other) = (wrap(base + spread, near), wrap(base - spread, near));
    Some(if (one - near).abs() <= (other - near).abs() { one } else { other })
}

/// One position of a linkage: both wheels' angles, radians, counter-clockwise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// What moved it: the rack's travel (mm), a bellcrank's turn or the left arm's own (radians).
    pub input: f64,
    pub left: f64,
    pub right: f64,
}

/// A position along the steering range: the inside and outside wheels' angles (degrees), the
/// ideal outside angle, the Ackermann percentage, and the error (degrees, the outside wheel's
/// angle less the ideal one: positive when it turns too far).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub input: f64,
    pub inner: f64,
    pub outer: f64,
    pub ideal: f64,
    pub percent: f64,
    pub error: f64,
}

impl Linkage {
    fn beta(&self) -> f64 {
        self.beta.to_radians()
    }

    /// The kingpins, left and right.
    pub fn kingpins(&self) -> (P, P) {
        ([0.0, self.kingpins / 2.0], [0.0, -self.kingpins / 2.0])
    }

    /// The steering arms' balls with the wheels straight on, left and right.
    pub fn arm_balls(&self) -> (P, P) {
        let (kl, kr) = self.kingpins();
        let (s, c) = self.beta().sin_cos();
        let (a, sign) = (self.arm, if self.behind { -1.0 } else { 1.0 });
        // Behind the axle an arm points back and in; in front, forward and out.
        (plus(kl, [sign * a * c, sign * a * s]), plus(kr, [sign * a * c, -sign * a * s]))
    }

    /// The drive's points the tie rods' inner ends are on, straight on, left and right; none for a
    /// trapezoid, whose rod joins the arms.
    pub fn inner_balls(&self) -> Option<(P, P)> {
        let (bl, br) = self.arm_balls();
        match self.drive {
            Drive::Trapezoid => None,
            Drive::Rack { half } | Drive::Bellcranks { half, .. } => Some(([bl[0], half], [br[0], -half])),
        }
    }

    /// The bellcranks' pivots, left and right, for a bellcrank drive.
    pub fn bellcrank_pivots(&self) -> Option<(P, P)> {
        let Drive::Bellcranks { half, arm } = self.drive else { return None };
        let (bl, _) = self.arm_balls();
        // On the axle's side of the tie rods: ahead of them behind the axle, behind them in front.
        let x = bl[0] + if self.behind { arm } else { -arm };
        Some(([x, half], [x, -half]))
    }

    /// The tie rods' lengths in plan view, left and right (one for a trapezoid).
    pub fn rods(&self) -> (f64, f64) {
        let (bl, br) = self.arm_balls();
        match self.inner_balls() {
            None => (length(minus(bl, br)), length(minus(bl, br))),
            Some((il, ir)) => (length(minus(bl, il)), length(minus(br, ir))),
        }
    }

    /// The linkage moved by `input` (mm of rack travel, or radians of the bellcranks' or the left
    /// arm's turn), from the pose `near` it: none where it cannot follow.
    pub fn pose(&self, input: f64, near: Pose) -> Option<Pose> {
        let (kl, kr) = self.kingpins();
        let (bl, br) = self.arm_balls();
        let (vl, vr) = (minus(bl, kl), minus(br, kr));
        let (rod_l, rod_r) = self.rods();
        let (left, right) = match self.drive {
            Drive::Trapezoid => {
                let ball = plus(kl, turn(vl, input));
                (input, reach(kr, vr, ball, rod_r, near.right)?)
            }
            Drive::Rack { .. } => {
                let (il, ir) = self.inner_balls()?;
                (reach(kl, vl, plus(il, [0.0, input]), rod_l, near.left)?, reach(kr, vr, plus(ir, [0.0, input]), rod_r, near.right)?)
            }
            Drive::Bellcranks { .. } => {
                let ((pl, pr), (il, ir)) = (self.bellcrank_pivots()?, self.inner_balls()?);
                let (ol, or) = (plus(pl, turn(minus(il, pl), input)), plus(pr, turn(minus(ir, pr), input)));
                (reach(kl, vl, ol, rod_l, near.left)?, reach(kr, vr, or, rod_r, near.right)?)
            }
        };
        Some(Pose { input, left, right })
    }

    /// Which way the input turns the wheels left: +1 or −1.
    fn sense(&self) -> f64 {
        let step = self.step();
        match self.pose(step, Pose { input: 0.0, left: 0.0, right: 0.0 }) {
            Some(p) if p.left < 0.0 => -1.0,
            _ => 1.0,
        }
    }

    /// A small step of the input: a hundredth of the arm, in mm or as an angle.
    fn step(&self) -> f64 {
        match self.drive {
            Drive::Rack { .. } => self.arm / 100.0,
            Drive::Bellcranks { arm, .. } => 1.0 / (100.0 * (arm / self.arm).max(0.2)),
            Drive::Trapezoid => 0.01,
        }
    }

    /// The pose that turns the left wheel (inside a left turn) to `inner` radians, from straight
    /// on: none when the linkage cannot turn it that far. Steps out along the input and closes in
    /// by halves.
    pub fn steer_left(&self, inner: f64) -> Option<Pose> {
        let (sense, step) = (self.sense(), self.step());
        let mut last = Pose { input: 0.0, left: 0.0, right: 0.0 };
        for k in 1..=100_000 {
            let next = self.pose(sense * step * f64::from(k), last)?;
            if next.left >= inner {
                let (mut lo, mut hi) = (last, next);
                for _ in 0..60 {
                    let mid = self.pose((lo.input + hi.input) / 2.0, lo)?;
                    if mid.left >= inner {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                return Some(hi);
            }
            // A linkage past its dead point turns back: it never gets there.
            if next.left < last.left {
                return None;
            }
            last = next;
        }
        None
    }

    /// The steering range from straight on to `lock` degrees on the inside wheel, in `samples`
    /// steps: each step's angles, ideal angle, percentage and error. None when the linkage cannot
    /// reach the lock.
    pub fn range(&self, lock: f64, samples: u32) -> Option<Vec<Point>> {
        let (w, l) = (self.kingpins, self.wheelbase);
        (1..=samples)
            .map(|k| {
                let inner = (lock * f64::from(k) / f64::from(samples)).to_radians();
                let pose = self.steer_left(inner)?;
                let ideal = ideal_outer(pose.left, w, l);
                Some(Point {
                    input: pose.input,
                    inner: pose.left.to_degrees(),
                    outer: pose.right.to_degrees(),
                    ideal: ideal.to_degrees(),
                    percent: percent(pose.left, pose.right, w, l),
                    error: (pose.right - ideal).to_degrees(),
                })
            })
            .collect()
    }

    /// How far the outside wheel's angle strays from the one `target` percent of Ackermann asks for
    /// over the range: the sum of the squares of the differences (radians²), at `samples` inside
    /// angles up to the lock. Infinite when the lock is out of reach.
    pub fn misfit(&self, target: f64, lock: f64, samples: u32) -> f64 {
        let (w, l) = (self.kingpins, self.wheelbase);
        let Some(points) = self.range(lock, samples) else { return f64::INFINITY };
        points
            .iter()
            .map(|p| {
                let inner = p.inner.to_radians();
                let wanted = inner - target / 100.0 * (inner - ideal_outer(inner, w, l));
                (p.outer.to_radians() - wanted).powi(2)
            })
            .sum()
    }

    /// This linkage with the arm angle that comes nearest `target` percent of Ackermann up to the
    /// lock (least squares over the outside wheel's angle), β from −40° to 60°: none when no angle
    /// reaches the lock. A search every degree, then by golden sections round the best.
    pub fn solved(&self, target: f64, lock: f64) -> Option<Linkage> {
        const SAMPLES: u32 = 12;
        let at = |beta: f64| Linkage { beta, ..*self };
        let cost = |beta: f64| at(beta).misfit(target, lock, SAMPLES);
        let best = (-40..=60).map(f64::from).filter(|b| cost(*b).is_finite()).min_by(|a, b| cost(*a).total_cmp(&cost(*b)))?;
        let (mut lo, mut hi) = (best - 1.0, best + 1.0);
        let g = (5f64.sqrt() - 1.0) / 2.0;
        for _ in 0..40 {
            let (m1, m2) = (hi - g * (hi - lo), lo + g * (hi - lo));
            if cost(m1) <= cost(m2) {
                hi = m2;
            } else {
                lo = m1;
            }
        }
        let beta = (lo + hi) / 2.0;
        let beta = if cost(beta).is_finite() && cost(beta) <= cost(best) { beta } else { best };
        Some(at((beta * 1e4).round() / 1e4))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance
    }

    #[test]
    fn the_ideal_outside_angle_is_the_hand_computed_one() {
        // L = 280, w = 190, 30° inside: cot δo = cot 30° + 190/280 = 1.73205 + 0.67857 = 2.41062,
        // δo = 22.53°; the rear axle's centre turns on 280 / tan 30° + 95 = 580 mm (the notes).
        let o = ideal_outer(30f64.to_radians(), 190.0, 280.0).to_degrees();
        assert!(near(o, (1.0 / (3f64.sqrt() + 190.0 / 280.0)).atan().to_degrees(), 1e-12) && near(o, 22.53, 0.01), "{o}");
        assert!(near(turning_radius(30f64.to_radians(), 190.0, 280.0), 579.97, 0.01));
        // Firgelli's car, wheelbase 1.95 m and track 1.30 m: 40° inside wants 28.3° outside.
        assert!(near(ideal_outer(40f64.to_radians(), 1300.0, 1950.0).to_degrees(), 28.28, 0.01));
        // The ideal pair is 100 %; equal angles 0 %.
        let i = 25f64.to_radians();
        assert!(near(percent(i, ideal_outer(i, 160.0, 260.0), 160.0, 260.0), 100.0, 1e-9) && near(percent(i, i, 160.0, 260.0), 0.0, 1e-12));
    }

    /// The notes' 1/10 buggy: w = 190, L = 280, 20 mm arms.
    fn buggy(beta: f64, behind: bool, drive: Drive) -> Linkage {
        Linkage { kingpins: 190.0, wheelbase: 280.0, arm: 20.0, beta, behind, drive }
    }

    #[test]
    fn the_textbook_rule_gives_about_half_of_ackermann() {
        // Arms aimed at the rear axle's centre, tan β = w/2L: 18.7°. Near the centre a trapezoid
        // gives δi − δo ≈ K δi², K = tan β + 2a sin²β / (T cos β) with T = w − 2a sin β behind the
        // axle (+ in front, and − before the second term), against the ideal's w/L: 53.6 % and 46.8 %.
        let beta = (190.0f64 / 560.0).atan();
        let k = |behind: bool| {
            let (s, c) = beta.sin_cos();
            let t = if behind { 190.0 - 40.0 * s } else { 190.0 + 40.0 * s };
            let second = 40.0 * s * s / (t * c);
            (beta.tan() + if behind { second } else { -second }) * 280.0 / 190.0 * 100.0
        };
        for (behind, at_2) in [(true, 54.0), (false, 47.5)] {
            let l = buggy(beta.to_degrees(), behind, Drive::Trapezoid);
            // Half a degree in, the series holds to a tenth of a percent.
            let p = l.range(0.5, 1).unwrap()[0];
            assert!(near(p.inner, 0.5, 1e-6));
            assert!(near(p.percent, k(behind), 0.2), "behind {behind}: {} against {}", p.percent, k(behind));
            // At 2° the notes' 54 % and 47.5 %.
            let p = l.range(2.0, 1).unwrap()[0];
            assert!(near(p.percent, at_2, 0.5), "behind {behind}: {} at 2°", p.percent);
        }
        assert!(near(k(true), 53.6, 0.1) && near(k(false), 46.8, 0.1));
        // Over the range, behind the axle: the notes' 58, 64, 72 and 76 % at 10°, 20°, 30° and 35°.
        let l = buggy(beta.to_degrees(), true, Drive::Trapezoid);
        let at = |inner: f64| l.range(inner, 1).unwrap()[0].percent;
        for (inner, want) in [(10.0, 58.0), (20.0, 64.0), (30.0, 72.0), (35.0, 76.0)] {
            assert!(near(at(inner), want, 1.0), "{inner}°: {} against {want}", at(inner));
        }
    }

    #[test]
    fn a_steeper_arm_gives_more_ackermann_and_tan_beta_w_over_l_about_all_of_it() {
        // β = atan(w/L), 34.2°, in front of the axle: the notes' 92, 98, 106 and 110 %.
        let l = buggy((190.0f64 / 280.0).atan().to_degrees(), false, Drive::Trapezoid);
        for (inner, want) in [(10.0, 92.0), (20.0, 98.0), (30.0, 106.0), (35.0, 110.0)] {
            let p = l.range(inner, 1).unwrap()[0];
            assert!(near(p.percent, want, 1.0), "{inner}°: {} against {want}", p.percent);
        }
        // Parallel arms steer both wheels alike: 0 %.
        let parallel = buggy(0.0, true, Drive::Trapezoid);
        let p = parallel.range(30.0, 1).unwrap()[0];
        assert!(near(p.outer, p.inner, 1e-6) && near(p.percent, 0.0, 1e-6));
    }

    #[test]
    fn the_solved_arm_comes_near_the_target_over_the_range() {
        // The notes' least-squares trapezoid behind the axle, 2° to 30°: about 27.5°, giving 88 % to
        // 110 %. Solved here over the outside wheel's angle to 30°.
        let solved = buggy(0.0, true, Drive::Trapezoid).solved(100.0, 30.0).unwrap();
        assert!(near(solved.beta, 27.5, 2.0), "{}", solved.beta);
        let points = solved.range(30.0, 6).unwrap();
        assert!(points.iter().all(|p| p.error.abs() < 1.0), "{points:?}");
        // A rack and bellcranks solve too, and a target of 0 % solves to parallel arms.
        for drive in [Drive::Rack { half: 30.0 }, Drive::Bellcranks { half: 40.0, arm: 15.0 }] {
            let s = buggy(0.0, true, drive).solved(100.0, 30.0).unwrap();
            let worst = s.range(30.0, 6).unwrap().iter().map(|p| p.error.abs()).fold(0.0, f64::max);
            assert!(worst < 1.5, "{drive:?}: β {} strays {worst}°", s.beta);
            let zero = buggy(20.0, true, drive).solved(0.0, 30.0).unwrap();
            assert!(zero.range(30.0, 6).unwrap().iter().all(|p| p.percent.abs() < 15.0), "{drive:?}: β {}", zero.beta);
        }
    }

    #[test]
    fn a_rack_steers_its_inner_balls_across_and_the_angles_are_hand_checked() {
        // A rack whose balls sit at ±60 behind 20 mm arms at 30°: the arm balls at (−17.32, ±85),
        // tie rods 25 long. Moved 5 mm left, the left rod pulls its ball to y = 90 at x = −17.32 ± …
        let l = buggy(30.0, true, Drive::Rack { half: 60.0 });
        let (bl, br) = l.arm_balls();
        assert!(near(bl[0], -20.0 * 30f64.to_radians().cos(), 1e-12) && near(bl[1], 95.0 - 10.0, 1e-12) && near(br[1], -85.0, 1e-12));
        let (rod_l, rod_r) = l.rods();
        assert!(near(rod_l, 25.0, 1e-9) && near(rod_r, 25.0, 1e-9));
        let pose = l.pose(-5.0, Pose { input: 0.0, left: 0.0, right: 0.0 }).unwrap();
        // Each arm's ball stays 20 from its kingpin and 25 from its rod's inner ball.
        let (kl, _) = l.kingpins();
        let ball = plus(kl, turn(minus(bl, kl), pose.left));
        assert!(near(length(minus(ball, kl)), 20.0, 1e-9) && near(length(minus(ball, [bl[0], 55.0])), 25.0, 1e-9));
        // Pulling the rack right turns the wheels left behind the axle.
        assert!(pose.left > 0.0 && pose.right > 0.0);
        // A lock past the arm's dead point is out of reach.
        assert!(l.steer_left(80f64.to_radians()).is_none());
    }
}
