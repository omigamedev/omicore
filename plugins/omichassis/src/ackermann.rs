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
//! and radians inside. A steering arm turns about its steering axis, which caster and KPI lean, and
//! its ball stands up its knuckle: the plan view takes each arm's ball where it is, seen in the
//! plane square to its axis ([`Lean`]), and the rest of the linkage as it lies.

use crate::geometry::{add, cross, dot, norm, scale, sub, Axis, V3};
use std::f64::consts::PI;

type P = [f64; 2];

/// Where a knuckle puts its steering arm's ball, and what the ball turns about: the left knuckle's
/// steering axis, upward (in the car: x forward, y left, z up), and how far its ball rises from
/// the arm, up the knuckle, from the arm as the plan view draws it from the kingpin at hub height.
/// The ball turns in the plane square to the axis through it, about where the axis crosses that
/// plane: the plan view takes that point as the arm's pivot, and the ball from it as that plane has
/// it. The right knuckle is the left one mirrored.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lean {
    pub axis: [f64; 3],
    pub rise: [f64; 3],
}

impl Lean {
    /// An upright steering axis, the ball on the arm: the plan view as it is.
    pub const UPRIGHT: Lean = Lean { axis: [0.0, 0.0, 1.0], rise: [0.0, 0.0, 0.0] };

    /// The left knuckle's: its steering axis leaning back by the caster and in by the KPI, the arm
    /// lying flat in the car and its ball `height` up the knuckle's Y, which the KPI tilts in at
    /// the top: (0, −h sin λ, h cos λ) from the arm.
    pub fn of(axis: Axis, height: f64) -> Lean {
        let (sl, cl) = axis.kpi.to_radians().sin_cos();
        Lean { axis: axis.direction(), rise: [0.0, -height * sl, height * cl] }
    }

    /// The left and right arms as they turn, the left one `v` as the plan view draws it from its
    /// kingpin, the kingpins `w` apart at hub height: each ball turns in the plane square to its
    /// axis through it, about where the axis crosses that plane. Caster puts the ball about h sin ν
    /// ahead of that point and the point as far back; KPI, which tilts the stud with the axis,
    /// moves the point in by about h sin λ.
    fn arms(&self, v: P, w: f64) -> (Arm, Arm) {
        let n = self.axis;
        let q = [0.0, w / 2.0, 0.0];
        let ball = [v[0] + self.rise[0], w / 2.0 + v[1] + self.rise[1], self.rise[2]];
        let centre = add(q, scale(n, dot(sub(ball, q), n)));
        let a = sub(ball, centre);
        let flip = |p: V3| [p[0], -p[1], p[2]];
        let (nr, ar) = (flip(n), flip(a));
        (Arm { centre, a, b: cross(n, a) }, Arm { centre: flip(centre), a: ar, b: cross(nr, ar) })
    }
}

/// A steering arm as it turns, in the car (x forward, y left, z up, from the front axle's middle at
/// hub height): turned δ counter-clockwise seen from above, about its steering axis through
/// `centre` square to `a` and `b`, its ball is at `centre` + `a` cos δ + `b` sin δ.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Arm {
    centre: V3,
    a: V3,
    b: V3,
}

impl Arm {
    fn ball(&self, turn: f64) -> V3 {
        let (s, c) = turn.sin_cos();
        add(self.centre, add(scale(self.a, c), scale(self.b, s)))
    }
}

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
    /// Where the knuckles put the arms' balls, seen square to their steering axes.
    pub lean: Lean,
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

/// The turn of `arm` that puts its ball `rod` from `to`, the one nearest `near`: none when the rod
/// cannot reach. With d = centre − to, |d + a cos δ + b sin δ| = rod, and a and b square and as
/// long, is (d·a) cos δ + (d·b) sin δ = (rod² − d² − a²) / 2, solved exactly.
fn reach(arm: &Arm, to: V3, rod: f64, near: f64) -> Option<f64> {
    let d = sub(arm.centre, to);
    let c = (rod * rod - dot(d, d) - dot(arm.a, arm.a)) / 2.0;
    let (a, b) = (dot(d, arm.a), dot(d, arm.b));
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

    /// The left steering arm as the plan view draws it, from the kingpin: behind the axle it
    /// points back and in; in front, forward and out.
    fn arm_vector(&self) -> P {
        let (s, c) = self.beta().sin_cos();
        let sign = if self.behind { -1.0 } else { 1.0 };
        [sign * self.arm * c, sign * self.arm * s]
    }

    /// The arms as they turn, left and right ([`Lean`]).
    fn arms(&self) -> (Arm, Arm) {
        self.lean.arms(self.arm_vector(), self.kingpins)
    }

    /// What the arms turn about, left and right, in plan: the kingpins at (0, ±w/2), or where the
    /// leaning steering axes cross the planes square to them through the arms' balls.
    pub fn kingpins(&self) -> (P, P) {
        let (l, r) = self.arms();
        ([l.centre[0], l.centre[1]], [r.centre[0], r.centre[1]])
    }

    /// The steering arms' balls with the wheels straight on, left and right, in plan: where the
    /// knuckles put them ([`Lean`]).
    pub fn arm_balls(&self) -> (P, P) {
        let (l, r) = self.arms();
        let (bl, br) = (l.ball(0.0), r.ball(0.0));
        ([bl[0], bl[1]], [br[0], br[1]])
    }

    /// How high the arms' balls are over the kingpins at hub height, straight on: the drive's balls
    /// are level with them.
    fn height(&self) -> f64 {
        self.arms().0.ball(0.0)[2]
    }

    /// The left arm's ball from what it turns about: how far, and its angle from the car's length
    /// in plan, as β is measured (degrees).
    pub fn ball_arm(&self) -> (f64, f64) {
        let a = self.arms().0.a;
        let sign = if self.behind { -1.0 } else { 1.0 };
        (norm(a), (sign * a[1]).atan2(sign * a[0]).to_degrees())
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

    /// The tie rods' lengths, left and right (one for a trapezoid).
    pub fn rods(&self) -> (f64, f64) {
        let (l, r) = self.arms();
        let (bl, br) = (l.ball(0.0), r.ball(0.0));
        let z = self.height();
        match self.inner_balls() {
            None => (norm(sub(bl, br)), norm(sub(bl, br))),
            Some((il, ir)) => (norm(sub(bl, [il[0], il[1], z])), norm(sub(br, [ir[0], ir[1], z]))),
        }
    }

    /// The linkage moved by `input` (mm of rack travel, or radians of the bellcranks' or the left
    /// arm's turn), from the pose `near` it: none where it cannot follow. The arms turn about their
    /// steering axes, and the drive moves in plan, level with the arms' balls straight on.
    pub fn pose(&self, input: f64, near: Pose) -> Option<Pose> {
        let (al, ar) = self.arms();
        let (rod_l, rod_r) = self.rods();
        let z = self.height();
        let level = |p: P| [p[0], p[1], z];
        let (left, right) = match self.drive {
            Drive::Trapezoid => (input, reach(&ar, al.ball(input), rod_r, near.right)?),
            Drive::Rack { .. } => {
                let (il, ir) = self.inner_balls()?;
                (reach(&al, level(plus(il, [0.0, input])), rod_l, near.left)?, reach(&ar, level(plus(ir, [0.0, input])), rod_r, near.right)?)
            }
            Drive::Bellcranks { .. } => {
                let ((pl, pr), (il, ir)) = (self.bellcrank_pivots()?, self.inner_balls()?);
                let (ol, or) = (plus(pl, turn(minus(il, pl), input)), plus(pr, turn(minus(ir, pr), input)));
                (reach(&al, level(ol), rod_l, near.left)?, reach(&ar, level(or), rod_r, near.right)?)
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
        // Rounded to a ten-thousandth before it is weighed: where the best angle lies by a dead
        // point, the rounding can take it past.
        let beta = ((lo + hi) / 2.0 * 1e4).round() / 1e4;
        let beta = if cost(beta).is_finite() && cost(beta) <= cost(best) { beta } else { best };
        Some(at(beta))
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
        Linkage { kingpins: 190.0, wheelbase: 280.0, arm: 20.0, beta, behind, drive, lean: Lean::UPRIGHT }
    }

    #[test]
    fn a_leaning_axis_moves_the_arms_ball_as_the_plane_square_to_it_sees_it() {
        // Caster ν alone: the ball, 10 mm up the upright knuckle over the arm (−12, −5), turns about
        // the point of the axis nearest it, t = 12 sin ν + 10 cos ν up the axis from the kingpin:
        // t sin ν behind it.
        let near3 = |a: V3, b: V3| (0..3).all(|i| near(a[i], b[i], 1e-12));
        let (s, c) = 20f64.to_radians().sin_cos();
        let (l, r) = Lean::of(Axis { caster: 20.0, kpi: 0.0 }, 10.0).arms([-12.0, -5.0], 0.0);
        let t = 12.0 * s + 10.0 * c;
        assert!(near3(l.centre, [-t * s, 0.0, t * c]) && near3(l.ball(0.0), [-12.0, -5.0, 10.0]), "{l:?}");
        // It turns square to the axis, its arm as long as it is far from it, the right arm mirrored.
        let axis = [-s, 0.0, c];
        assert!(near(dot(l.a, axis), 0.0, 1e-12) && near(norm(l.b), norm(l.a), 1e-12) && near(dot(l.a, l.b), 0.0, 1e-12));
        assert!(near(dot(l.a, l.a) + t * t, 144.0 + 25.0 + 100.0, 1e-9));
        assert!(near3(r.ball(0.0), [-12.0, 5.0, 10.0]) && near3(r.ball(0.3), [l.ball(-0.3)[0], -l.ball(-0.3)[1], l.ball(-0.3)[2]]));
        // KPI λ alone tilts the stud with the axis: the point it turns about is about 10 sin λ in.
        let (s, c) = 12f64.to_radians().sin_cos();
        let (l, _) = Lean::of(Axis { caster: 0.0, kpi: 12.0 }, 10.0).arms([-12.0, -5.0], 0.0);
        let t = 10.0 + 5.0 * s;
        assert!(near3(l.centre, [0.0, -t * s, t * c]), "{l:?}");
        // Upright, an arm turns in plan about its kingpin.
        let (l, r) = Lean::UPRIGHT.arms([-12.0, -5.0], 100.0);
        assert!(near3(l.centre, [0.0, 50.0, 0.0]) && near3(l.ball(0.0), [-12.0, 45.0, 0.0]) && near3(l.b, [5.0, -12.0, 0.0]) && near3(r.ball(0.0), [-12.0, -45.0, 0.0]));
        let caster = Lean::of(Axis { caster: 20.0, kpi: 0.0 }, 10.0);
        // A rear-steer arm behind the axle comes shorter and steeper.
        let l = Linkage { lean: caster, ..buggy(25.0, true, Drive::Trapezoid) };
        let (a, beta) = l.ball_arm();
        assert!(a < 20.0 && beta > 25.0, "{a} at {beta}°");
        assert!(near(buggy(25.0, true, Drive::Trapezoid).ball_arm().0, 20.0, 1e-9));
    }

    #[test]
    fn the_solved_arm_reaches_the_lock_as_it_is_rounded() {
        // 25 mm arms behind the axle reaching 40° on a rack, their balls 9.6 up knuckles on 10° of
        // caster: the best angle lies where the inside arm comes nearly in line with its tie rod at
        // the lock, and rounded to a ten-thousandth it must still get there.
        let lean = Lean::of(Axis { caster: 10.0, kpi: 0.0 }, 4.0 + 5.592083744197131);
        let l = Linkage { kingpins: 300.0, wheelbase: 260.0, arm: 25.0, beta: 20.0, behind: true, drive: Drive::Rack { half: 62.5 }, lean };
        let s = l.solved(100.0, 40.0).unwrap();
        assert!(s.misfit(100.0, 40.0, 12).is_finite() && s.range(40.0, 8).is_some(), "β {}", s.beta);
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
        let length = |a: P| a[0].hypot(a[1]);
        assert!(near(length(minus(ball, kl)), 20.0, 1e-9) && near(length(minus(ball, [bl[0], 55.0])), 25.0, 1e-9));
        // Pulling the rack right turns the wheels left behind the axle.
        assert!(pose.left > 0.0 && pose.right > 0.0);
        // A lock past the arm's dead point is out of reach.
        assert!(l.steer_left(80f64.to_radians()).is_none());
    }
}
