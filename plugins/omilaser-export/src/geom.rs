//! Flat geometry in millimetres: the paths, circles and ellipses a laser follows, the rigid maps
//! that place them, their bounds, and the curves of a SolidCraft sketch (`sketch.inspect`) turned
//! into them and joined end to end into contours.

use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::f64::consts::{FRAC_PI_4, PI, TAU};

pub type P = [f64; 2];

fn add(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1]]
}
fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}
fn mul(a: P, k: f64) -> P {
    [a[0] * k, a[1] * k]
}
fn dist(a: P, b: P) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// One piece of a path, from where the one before it ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    Line(P),
    /// A circular arc about `c` to `to`, counter-clockwise when `ccw`.
    Arc { c: P, to: P, ccw: bool },
    /// A cubic Bézier through its two control points to the third point.
    Cubic(P, P, P),
}

impl Seg {
    pub fn end(&self) -> P {
        match *self {
            Seg::Line(p) => p,
            Seg::Arc { to, .. } => to,
            Seg::Cubic(_, _, p) => p,
        }
    }
}

/// A path: a start, then pieces end to end. A closed one ends where it starts.
#[derive(Clone, Debug, PartialEq)]
pub struct Path {
    pub start: P,
    pub segs: Vec<Seg>,
    pub closed: bool,
}

impl Path {
    pub fn end(&self) -> P {
        self.segs.last().map_or(self.start, Seg::end)
    }

    /// The same path run the other way.
    pub fn reversed(&self) -> Path {
        let mut points = vec![self.start];
        points.extend(self.segs.iter().map(Seg::end));
        let segs = self
            .segs
            .iter()
            .enumerate()
            .rev()
            .map(|(i, s)| {
                let back = points[i];
                match *s {
                    Seg::Line(_) => Seg::Line(back),
                    Seg::Arc { c, ccw, .. } => Seg::Arc { c, to: back, ccw: !ccw },
                    Seg::Cubic(c1, c2, _) => Seg::Cubic(c2, c1, back),
                }
            })
            .collect();
        Path { start: self.end(), segs, closed: self.closed }
    }
}

/// What a laser follows: a path, or a whole circle or ellipse (LightBurn keeps those as shapes of
/// their own).
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Path(Path),
    Circle { c: P, r: f64 },
    /// An ellipse about `c`: its semi-axis `rx` along `angle` (radians from X), `ry` across it.
    Ellipse { c: P, rx: f64, ry: f64, angle: f64 },
}

impl Shape {
    /// Whether it encloses a region: a closed path, a circle or an ellipse.
    pub fn closed(&self) -> bool {
        match self {
            Shape::Path(p) => p.closed,
            _ => true,
        }
    }

    pub fn mapped(&self, m: &Map) -> Shape {
        match self {
            Shape::Path(p) => Shape::Path(m.path(p)),
            Shape::Circle { c, r } => Shape::Circle { c: m.apply(*c), r: *r },
            Shape::Ellipse { c, rx, ry, angle } => {
                let d = m.direction([angle.cos(), angle.sin()]);
                Shape::Ellipse { c: m.apply(*c), rx: *rx, ry: *ry, angle: d[1].atan2(d[0]) }
            }
        }
    }

    pub fn bounds(&self) -> Bounds {
        let mut b = Bounds::EMPTY;
        match self {
            Shape::Path(p) => {
                let mut at = p.start;
                b.add(at);
                for s in &p.segs {
                    match *s {
                        Seg::Line(to) => b.add(to),
                        Seg::Arc { c, to, ccw } => {
                            let (r, a0, sweep) = arc_angles(at, c, to, ccw);
                            b.add(to);
                            for k in 0..4 {
                                let a = f64::from(k) * PI / 2.0;
                                if within_sweep(a0, sweep, a) {
                                    b.add([c[0] + r * a.cos(), c[1] + r * a.sin()]);
                                }
                            }
                        }
                        Seg::Cubic(c1, c2, to) => {
                            b.add(to);
                            for t in cubic_extrema(at, c1, c2, to) {
                                b.add(cubic_at(at, c1, c2, to, t));
                            }
                        }
                    }
                    at = s.end();
                }
            }
            Shape::Circle { c, r } => {
                b.add([c[0] - r, c[1] - r]);
                b.add([c[0] + r, c[1] + r]);
            }
            Shape::Ellipse { c, rx, ry, angle } => {
                let (s, k) = angle.sin_cos();
                let hx = (rx * k).hypot(ry * s);
                let hy = (rx * s).hypot(ry * k);
                b.add([c[0] - hx, c[1] - hy]);
                b.add([c[0] + hx, c[1] + hy]);
            }
        }
        b
    }
}

/// A box round some shapes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub min: P,
    pub max: P,
}

impl Bounds {
    pub const EMPTY: Bounds = Bounds { min: [f64::INFINITY; 2], max: [f64::NEG_INFINITY; 2] };

    pub fn add(&mut self, p: P) {
        for ((lo, hi), x) in self.min.iter_mut().zip(self.max.iter_mut()).zip(p) {
            *lo = lo.min(x);
            *hi = hi.max(x);
        }
    }

    pub fn join(&mut self, other: &Bounds) {
        if !other.is_empty() {
            self.add(other.min);
            self.add(other.max);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.min[0] > self.max[0]
    }

    pub fn width(&self) -> f64 {
        if self.is_empty() {
            0.0
        } else {
            self.max[0] - self.min[0]
        }
    }

    pub fn height(&self) -> f64 {
        if self.is_empty() {
            0.0
        } else {
            self.max[1] - self.min[1]
        }
    }
}

/// A rigid map of the plane, as LightBurn writes one (`XForm a b c d e f`):
/// x' = a·x + c·y + e, y' = b·x + d·y + f.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Map {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    pub e: f64,
    pub f: f64,
}

impl Map {
    pub const ID: Map = Map { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: 0.0, f: 0.0 };

    pub fn translate(dx: f64, dy: f64) -> Map {
        Map { e: dx, f: dy, ..Map::ID }
    }

    pub fn apply(&self, p: P) -> P {
        [self.a * p[0] + self.c * p[1] + self.e, self.b * p[0] + self.d * p[1] + self.f]
    }

    /// A direction, turned (and mirrored) as the map turns it.
    pub fn direction(&self, v: P) -> P {
        [self.a * v[0] + self.c * v[1], self.b * v[0] + self.d * v[1]]
    }

    /// This map, then `next`.
    pub fn then(&self, next: &Map) -> Map {
        Map {
            a: next.a * self.a + next.c * self.b,
            b: next.b * self.a + next.d * self.b,
            c: next.a * self.c + next.c * self.d,
            d: next.b * self.c + next.d * self.d,
            e: next.a * self.e + next.c * self.f + next.e,
            f: next.b * self.e + next.d * self.f + next.f,
        }
    }

    /// Whether it mirrors, turning counter-clockwise into clockwise.
    pub fn mirrors(&self) -> bool {
        self.a * self.d - self.b * self.c < 0.0
    }

    pub fn path(&self, p: &Path) -> Path {
        let flip = self.mirrors();
        let segs = p
            .segs
            .iter()
            .map(|s| match *s {
                Seg::Line(to) => Seg::Line(self.apply(to)),
                Seg::Arc { c, to, ccw } => Seg::Arc { c: self.apply(c), to: self.apply(to), ccw: ccw != flip },
                Seg::Cubic(c1, c2, to) => Seg::Cubic(self.apply(c1), self.apply(c2), self.apply(to)),
            })
            .collect();
        Path { start: self.apply(p.start), segs, closed: p.closed }
    }
}

/// An arc's radius, start angle and sweep (counter-clockwise positive, never zero: an arc that
/// ends where it starts goes all the way round).
pub fn arc_angles(from: P, c: P, to: P, ccw: bool) -> (f64, f64, f64) {
    let r = dist(from, c);
    let a0 = (from[1] - c[1]).atan2(from[0] - c[0]);
    let a1 = (to[1] - c[1]).atan2(to[0] - c[0]);
    let mut sweep = if ccw { (a1 - a0).rem_euclid(TAU) } else { -(a0 - a1).rem_euclid(TAU) };
    if sweep.abs() < 1e-12 {
        sweep = if ccw { TAU } else { -TAU };
    }
    (r, a0, sweep)
}

/// Whether the angle `a` lies on the sweep from `a0`.
fn within_sweep(a0: f64, sweep: f64, a: f64) -> bool {
    let d = if sweep >= 0.0 { (a - a0).rem_euclid(TAU) } else { (a0 - a).rem_euclid(TAU) };
    d <= sweep.abs()
}

/// An arc as cubic Béziers, none over 45°, each as its two control points and its end: off the
/// circle by at most 4.2 millionths of its radius.
pub fn arc_cubics(from: P, c: P, to: P, ccw: bool) -> Vec<(P, P, P)> {
    let (r, a0, sweep) = arc_angles(from, c, to, ccw);
    let n = (sweep.abs() / FRAC_PI_4 - 1e-9).ceil().max(1.0) as usize;
    let phi = sweep / n as f64;
    let k = 4.0 / 3.0 * (phi / 4.0).tan() * r;
    let at = |a: f64| [c[0] + r * a.cos(), c[1] + r * a.sin()];
    let tangent = |a: f64| [-a.sin(), a.cos()];
    (0..n)
        .map(|i| {
            let (t0, t1) = (a0 + phi * i as f64, a0 + phi * (i + 1) as f64);
            let (p0, p3) = (at(t0), if i + 1 == n { to } else { at(t1) });
            (add(p0, mul(tangent(t0), k)), sub(p3, mul(tangent(t1), k)), p3)
        })
        .collect()
}

fn cubic_at(p0: P, c1: P, c2: P, p3: P, t: f64) -> P {
    let u = 1.0 - t;
    let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
    [0, 1].map(|i| w[0] * p0[i] + w[1] * c1[i] + w[2] * c2[i] + w[3] * p3[i])
}

/// Where a cubic turns back along X or Y, strictly inside it.
fn cubic_extrema(p0: P, c1: P, c2: P, p3: P) -> Vec<f64> {
    let mut out = Vec::new();
    for i in 0..2 {
        // The derivative's coefficients: a t² + b t + c.
        let a = -p0[i] + 3.0 * c1[i] - 3.0 * c2[i] + p3[i];
        let b = 2.0 * (p0[i] - 2.0 * c1[i] + c2[i]);
        let c = c1[i] - p0[i];
        if a.abs() < 1e-12 {
            if b.abs() > 1e-12 {
                out.push(-c / b);
            }
        } else {
            let disc = b * b - 4.0 * a * c;
            if disc >= 0.0 {
                let s = disc.sqrt();
                out.push((-b + s) / (2.0 * a));
                out.push((-b - s) / (2.0 * a));
            }
        }
    }
    out.retain(|t| *t > 0.0 && *t < 1.0);
    out
}

/// A sketch curve, as `sketch.inspect` gives it, made into a path or a closed shape: `Ok(None)`
/// for a construction curve, `Err` with why for one the exporter can't follow.
pub fn curve(c: &Value) -> Result<Option<Shape>, String> {
    if c.get("construction").and_then(Value::as_bool) == Some(true) {
        return Ok(None);
    }
    let kind = c.get("type").and_then(Value::as_str).unwrap_or("");
    let at = |key: &str| -> Result<P, String> {
        let v = c.get(key).and_then(Value::as_array).ok_or_else(|| format!("a {kind} without its {key}"))?;
        match (v.first().and_then(Value::as_f64), v.get(1).and_then(Value::as_f64)) {
            (Some(x), Some(y)) if x.is_finite() && y.is_finite() => Ok([x, y]),
            _ => Err(format!("a {kind} whose {key} is not a point")),
        }
    };
    let number = |key: &str| c.get(key).and_then(Value::as_f64).filter(|x| x.is_finite());
    let open = |start: P, segs: Vec<Seg>| Shape::Path(Path { start, segs, closed: false });
    Ok(Some(match kind {
        "line" => open(at("start_at")?, vec![Seg::Line(at("end_at")?)]),
        "arc" => open(at("start_at")?, vec![Seg::Arc { c: at("center_at")?, to: at("end_at")?, ccw: true }]),
        "circle" => {
            let r = number("radius").filter(|r| *r > 0.0).ok_or("a circle without its radius")?;
            Shape::Circle { c: at("center_at")?, r }
        }
        "ellipse" => {
            let (c, major) = (at("center_at")?, at("major_at")?);
            let rx = dist(c, major);
            let ry = number("minor_radius").filter(|r| *r > 0.0).ok_or("an ellipse without its minor radius")?;
            if rx <= 0.0 {
                return Err("an ellipse of no size".into());
            }
            Shape::Ellipse { c, rx, ry, angle: (major[1] - c[1]).atan2(major[0] - c[0]) }
        }
        "spline" => spline(c)?,
        "conic" => {
            let rho = number("rho").filter(|r| *r > 0.0 && *r < 1.0).ok_or("a conic without its rho")?;
            let (a, apex, b) = (at("start_at")?, at("apex_at")?, at("end_at")?);
            // A rational quadratic Bézier: its middle weight w makes the shoulder point rho of the way
            // from the chord's middle to the apex, rho = w / (1 + w).
            let w = rho / (1.0 - rho);
            let segs = (1..=CONIC_SAMPLES)
                .map(|i| {
                    let t = i as f64 / CONIC_SAMPLES as f64;
                    let u = 1.0 - t;
                    let (wa, wm, wb) = (u * u, 2.0 * u * t * w, t * t);
                    let s = wa + wm + wb;
                    Seg::Line([0, 1].map(|k| (wa * a[k] + wm * apex[k] + wb * b[k]) / s))
                })
                .collect();
            open(a, segs)
        }
        other => return Err(format!("a curve of a kind it does not know (`{other}`)")),
    }))
}

/// Straight pieces a conic is followed with.
const CONIC_SAMPLES: usize = 48;
/// Straight pieces each knot span of a control spline is followed with, as SolidCraft draws one.
const SPAN_SAMPLES: usize = 24;

/// A spline curve: a fit spline's exact cubic pieces, as SolidCraft makes them, or a control
/// spline followed closely by straight pieces.
fn spline(c: &Value) -> Result<Shape, String> {
    let points: Vec<P> = c
        .get("points_at")
        .and_then(Value::as_array)
        .ok_or("a spline without its points")?
        .iter()
        .map(|p| match (p.get(0).and_then(Value::as_f64), p.get(1).and_then(Value::as_f64)) {
            (Some(x), Some(y)) if x.is_finite() && y.is_finite() => Ok([x, y]),
            _ => Err("a spline point that is not a point".to_string()),
        })
        .collect::<Result<_, _>>()?;
    let periodic = c.get("periodic").and_then(Value::as_bool) == Some(true);
    let control = c.get("control").and_then(Value::as_bool) == Some(true);
    if points.len() < 2 {
        return Err("a spline of fewer than two points".into());
    }
    if control {
        let degree = c.get("degree").and_then(Value::as_u64).unwrap_or(3).clamp(1, 9) as usize;
        let nums = |key: &str| c.get(key).and_then(Value::as_array).map(|v| v.iter().filter_map(Value::as_f64).collect::<Vec<f64>>()).unwrap_or_default();
        let polyline = control_polyline(&points, degree, &nums("knots"), &nums("weights"), periodic)?;
        let start = polyline[0];
        let segs = polyline[1..].iter().map(|p| Seg::Line(*p)).collect();
        return Ok(Shape::Path(Path { start, segs, closed: periodic }));
    }
    let handles: Vec<P> = c
        .get("tangent_handles")
        .and_then(Value::as_array)
        .map(|hs| hs.iter().filter_map(|h| h.get("at").and_then(Value::as_array)).filter_map(|a| Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?])).collect())
        .unwrap_or_default();
    let pieces = if handles.is_empty() { fit_cubics(&points, periodic)? } else { handle_cubics(&points, &handles, periodic)? };
    let segs = pieces.iter().map(|q| Seg::Cubic(q[1], q[2], q[3])).collect();
    Ok(Shape::Path(Path { start: points[0], segs, closed: periodic }))
}

/// The cubic pieces of the fit spline through `p`: natural cubic interpolation with chord-length
/// parameters, or for a periodic one (its last point its first again) the closed C2 interpolation,
/// the curve SolidCraft draws through its fit points.
pub fn fit_cubics(p: &[P], periodic: bool) -> Result<Vec<[P; 4]>, String> {
    if periodic {
        if p.len() < 4 || p.first() != p.last() {
            return Err("a closed spline that does not close".into());
        }
        let n = p.len() - 1;
        let h: Vec<f64> = (0..n).map(|i| dist(p[i], p[i + 1])).collect();
        if h.iter().any(|x| *x <= 1e-9) {
            return Err("a closed spline with two points in one place".into());
        }
        let prev = |i: usize| (i + n - 1) % n;
        // h[i-1]·M[i-1] + 2(h[i-1] + h[i])·M[i] + h[i]·M[i+1] = 6·(slope[i] − slope[i-1]), round the loop.
        let lower: Vec<f64> = (0..n).map(|i| h[prev(i)]).collect();
        let diag: Vec<f64> = (0..n).map(|i| 2.0 * (h[prev(i)] + h[i])).collect();
        let upper: Vec<f64> = h.clone();
        let rhs: Vec<P> = (0..n).map(|i| mul(sub(mul(sub(p[i + 1], p[i]), 1.0 / h[i]), mul(sub(p[i], p[prev(i)]), 1.0 / h[prev(i)])), 6.0)).collect();
        let m = cyclic_solve(&lower, &diag, &upper, &rhs).ok_or("a closed spline whose curve does not solve")?;
        return Ok((0..n)
            .map(|i| {
                let j = (i + 1) % n;
                let chord = sub(p[i + 1], p[i]);
                let k = h[i] * h[i] / 6.0;
                let t0 = sub(chord, mul(add(mul(m[i], 2.0), m[j]), k));
                let t1 = add(chord, mul(add(m[i], mul(m[j], 2.0)), k));
                [p[i], add(p[i], mul(t0, 1.0 / 3.0)), sub(p[i + 1], mul(t1, 1.0 / 3.0)), p[i + 1]]
            })
            .collect());
    }
    let n = p.len();
    let h: Vec<f64> = (0..n - 1).map(|i| dist(p[i], p[i + 1]).max(1e-9)).collect();
    if n == 2 {
        let d = sub(p[1], p[0]);
        return Ok(vec![[p[0], add(p[0], mul(d, 1.0 / 3.0)), sub(p[1], mul(d, 1.0 / 3.0)), p[1]]]);
    }
    // The natural ends: no curvature at the first and last points. Thomas' algorithm for the rest.
    let m_count = n - 2;
    let mut diag: Vec<f64> = (0..m_count).map(|i| 2.0 * (h[i] + h[i + 1])).collect();
    let mut rhs: Vec<P> = (0..m_count).map(|i| mul(sub(mul(sub(p[i + 2], p[i + 1]), 1.0 / h[i + 1]), mul(sub(p[i + 1], p[i]), 1.0 / h[i])), 6.0)).collect();
    for i in 1..m_count {
        let w = h[i] / diag[i - 1];
        diag[i] -= w * h[i];
        rhs[i] = sub(rhs[i], mul(rhs[i - 1], w));
    }
    let mut sol = vec![[0.0; 2]; m_count];
    for i in (0..m_count).rev() {
        let next = if i + 1 < m_count { mul(sol[i + 1], h[i + 1]) } else { [0.0; 2] };
        sol[i] = mul(sub(rhs[i], next), 1.0 / diag[i]);
    }
    let mm = |i: usize| if i == 0 || i == n - 1 { [0.0; 2] } else { sol[i - 1] };
    Ok((0..n - 1)
        .map(|i| {
            let slope = mul(sub(p[i + 1], p[i]), 1.0 / h[i]);
            let d0 = sub(slope, mul(add(mul(mm(i), 2.0), mm(i + 1)), h[i] / 6.0));
            let d1 = add(slope, mul(add(mm(i), mul(mm(i + 1), 2.0)), h[i] / 6.0));
            [p[i], add(p[i], mul(d0, h[i] / 3.0)), sub(p[i + 1], mul(d1, h[i] / 3.0)), p[i + 1]]
        })
        .collect())
}

/// Solves a cyclic tridiagonal system (each row `lower[i]·x[i-1] + diag[i]·x[i] + upper[i]·x[i+1]
/// = rhs[i]`, the indices round the loop) by Sherman and Morrison's correction of a plain one.
fn cyclic_solve(lower: &[f64], diag: &[f64], upper: &[f64], rhs: &[P]) -> Option<Vec<P>> {
    let n = diag.len();
    if n < 3 {
        return None;
    }
    let (alpha, beta) = (upper[n - 1], lower[0]);
    let gamma = -diag[0];
    let mut d = diag.to_vec();
    d[0] -= gamma;
    d[n - 1] -= alpha * beta / gamma;
    let thomas = |r: Vec<P>| -> Option<Vec<P>> {
        let (mut c, mut r, mut d) = (upper.to_vec(), r, d.clone());
        for i in 1..n {
            let w = lower[i] / d[i - 1];
            if !w.is_finite() {
                return None;
            }
            d[i] -= w * c[i - 1];
            r[i] = sub(r[i], mul(r[i - 1], w));
        }
        c[n - 1] = 0.0;
        let mut x = vec![[0.0; 2]; n];
        for i in (0..n).rev() {
            let next = if i + 1 < n { mul(x[i + 1], c[i]) } else { [0.0; 2] };
            x[i] = mul(sub(r[i], next), 1.0 / d[i]);
            if !x[i][0].is_finite() || !x[i][1].is_finite() {
                return None;
            }
        }
        Some(x)
    };
    let x = thomas(rhs.to_vec())?;
    let mut u = vec![[0.0; 2]; n];
    u[0] = [gamma, gamma];
    u[n - 1] = [alpha, alpha];
    let z = thomas(u)?;
    let factor = [0, 1].map(|k| (x[0][k] + beta * x[n - 1][k] / gamma) / (1.0 + z[0][k] + beta * z[n - 1][k] / gamma));
    Some(x.iter().zip(&z).map(|(x, z)| [x[0] - factor[0] * z[0], x[1] - factor[1] * z[1]]).collect())
}

/// The length a fit spline's tangent handle at point `i` is measured against, as SolidCraft
/// measures it: a third of the mean of the chords either side (of the one chord at an open end).
fn handle_unit(p: &[P], periodic: bool, i: usize) -> f64 {
    let chord = |a: usize, b: usize| (a < p.len() && b < p.len()).then(|| dist(p[a], p[b]));
    let count = if periodic { p.len().saturating_sub(1) } else { p.len() };
    let before = if i > 0 {
        chord(i - 1, i)
    } else if periodic && count > 0 {
        chord(count - 1, count)
    } else {
        None
    };
    let after = if i + 1 < p.len() { chord(i, i + 1) } else { None };
    let unit = match (before, after) {
        (Some(a), Some(b)) => (a + b) / 2.0,
        (Some(a), None) | (None, Some(a)) => a,
        (None, None) => 1.0,
    } / 3.0;
    if unit.is_finite() {
        unit.max(1e-9)
    } else {
        1.0
    }
}

/// The cubic pieces of a fit spline whose tangent handles were moved: each fit point's handle
/// gives the curve's direction and speed there.
fn handle_cubics(p: &[P], handles: &[P], periodic: bool) -> Result<Vec<[P; 4]>, String> {
    let count = if periodic { p.len().saturating_sub(1) } else { p.len() };
    if handles.len() != count {
        return Err("a spline whose tangent handles do not match its points".into());
    }
    let d: Vec<P> = handles
        .iter()
        .enumerate()
        .map(|(i, h)| {
            let v = if periodic || i + 1 < p.len() { sub(*h, p[i]) } else { sub(p[i], *h) };
            mul(v, 1.0 / handle_unit(p, periodic, i))
        })
        .collect();
    let spans = if periodic { count } else { p.len() - 1 };
    Ok((0..spans)
        .map(|i| {
            let next = if i + 1 == count { 0 } else { i + 1 };
            let chord = dist(p[i], p[i + 1]).max(1e-9);
            [p[i], add(p[i], mul(d[i], chord / 3.0)), sub(p[i + 1], mul(d[next], chord / 3.0)), p[i + 1]]
        })
        .collect())
}

/// A control spline as points along it: the clamped uniform B-spline over its points unless it
/// gives its own knots and weights, or the closed uniform one when periodic, as SolidCraft makes
/// them; each knot span followed by [`SPAN_SAMPLES`] straight pieces.
fn control_polyline(ctrl: &[P], degree: usize, knots: &[f64], weights: &[f64], periodic: bool) -> Result<Vec<P>, String> {
    let n = ctrl.len();
    let w: Vec<f64> = if weights.len() == n { weights.to_vec() } else { vec![1.0; n] };
    if w.iter().any(|x| x.is_nan() || *x <= 0.0) {
        return Err("a spline with a weight that is not positive".into());
    }
    let (pts, wts, d, knots, lo, hi) = if periodic {
        let d = degree;
        if n < d + 1 {
            return Err("a closed spline of too few points for its degree".into());
        }
        let pts: Vec<P> = (0..n + d).map(|i| ctrl[i % n]).collect();
        let wts: Vec<f64> = (0..n + d).map(|i| w[i % n]).collect();
        let knots: Vec<f64> = (0..=n + 2 * d).map(|i| i as f64).collect();
        (pts, wts, d, knots, d as f64, (n + d) as f64)
    } else {
        let d = degree.min(n - 1);
        let knots = if knots.len() == n + d + 1 {
            knots.to_vec()
        } else {
            let spans = n - d;
            let mut k = vec![0.0; d + 1];
            k.extend((1..spans).map(|i| i as f64 / spans as f64));
            k.extend(std::iter::repeat_n(1.0, d + 1));
            k
        };
        if knots.windows(2).any(|w| w[1] < w[0]) {
            return Err("a spline whose knots go backwards".into());
        }
        let (lo, hi) = (knots[d], knots[n]);
        (ctrl.to_vec(), w, d, knots, lo, hi)
    };
    // Every distinct knot inside the domain bounds a span.
    let mut breaks: Vec<f64> = knots.iter().copied().filter(|k| *k >= lo && *k <= hi).collect();
    breaks.dedup();
    if breaks.len() < 2 {
        return Err("a spline of no length".into());
    }
    let mut out = Vec::new();
    for span in breaks.windows(2) {
        for s in 0..SPAN_SAMPLES {
            if !out.is_empty() && s == 0 {
                continue;
            }
            out.push(de_boor(&pts, &wts, d, &knots, span[0] + (span[1] - span[0]) * s as f64 / SPAN_SAMPLES as f64));
        }
        out.push(de_boor(&pts, &wts, d, &knots, span[1]));
    }
    out.dedup();
    if periodic {
        if let Some(first) = out.first().copied() {
            *out.last_mut().unwrap_or(&mut [0.0; 2]) = first;
        }
    }
    Ok(out)
}

/// The point of a (rational) B-spline at `t`, by de Boor's algorithm.
fn de_boor(p: &[P], w: &[f64], d: usize, k: &[f64], t: f64) -> P {
    let n = p.len();
    // The span: the last knot interval [k[s], k[s+1]) holding t, within d..n-1.
    let mut s = d;
    while s + 1 < n && k[s + 1] <= t {
        s += 1;
    }
    let mut v: Vec<[f64; 3]> = (0..=d).map(|j| {
        let i = s + j - d;
        [p[i][0] * w[i], p[i][1] * w[i], w[i]]
    }).collect();
    for r in 1..=d {
        for j in (r..=d).rev() {
            let i = s + j - d;
            let den = k[i + d - r + 1] - k[i];
            let a = if den.abs() < 1e-300 { 0.0 } else { (t - k[i]) / den };
            v[j] = [0, 1, 2].map(|c| (1.0 - a) * v[j - 1][c] + a * v[j][c]);
        }
    }
    let h = v[d];
    [h[0] / h[2], h[1] / h[2]]
}

/// Points nearer than this (mm) are one point where curves meet.
pub const JOIN: f64 = 1e-4;

/// A piece's length from `from`, or more: a cubic's control polygon's, never shorter than the
/// curve. An arc that ends where it starts goes all the way round, as SolidCraft draws one.
fn length(from: P, s: &Seg) -> f64 {
    match *s {
        Seg::Line(to) => dist(from, to),
        Seg::Arc { c, to, ccw } => {
            let (r, _, sweep) = arc_angles(from, c, to, ccw);
            r * sweep.abs()
        }
        Seg::Cubic(c1, c2, to) => dist(from, c1) + dist(c1, c2) + dist(c2, to),
    }
}

/// Whether a piece from `from` is shorter than [`JOIN`]: a speck no laser cuts, which joined to
/// nothing would close on itself, an arc so short all the way round its circle.
fn speck(from: P, s: &Seg) -> bool {
    length(from, s) < JOIN
}

/// An open path without its specks: `None` when nothing else is left.
fn without_specks(p: Path) -> Option<Path> {
    let mut at = p.start;
    let mut segs = Vec::with_capacity(p.segs.len());
    for s in p.segs {
        if !speck(at, &s) {
            at = s.end();
            segs.push(s);
        }
    }
    (!segs.is_empty()).then_some(Path { segs, ..p })
}

/// Points along a path, its curves followed by short lines: an arc by its Béziers, each Bézier by
/// sixteen.
fn flatten(p: &Path) -> Vec<P> {
    let follow = |out: &mut Vec<P>, mut from: P, cubics: &[(P, P, P)]| {
        for &(c1, c2, to) in cubics {
            out.extend((1..=16).map(|k| cubic_at(from, c1, c2, to, f64::from(k) / 16.0)));
            from = to;
        }
    };
    let mut out = vec![p.start];
    let mut at = p.start;
    for s in &p.segs {
        match *s {
            Seg::Line(to) => out.push(to),
            Seg::Arc { c, to, ccw } => follow(&mut out, at, &arc_cubics(at, c, to, ccw)),
            Seg::Cubic(c1, c2, to) => follow(&mut out, at, &[(c1, c2, to)]),
        }
        at = s.end();
    }
    out
}

/// The distance from `q` to the segment from `a` to `b`.
fn segment_distance(q: P, a: P, b: P) -> f64 {
    let ab = sub(b, a);
    let length2 = ab[0] * ab[0] + ab[1] * ab[1];
    let t = if length2 > 0.0 { ((q[0] - a[0]) * ab[0] + (q[1] - a[1]) * ab[1]) / length2 } else { 0.0 };
    dist(q, add(a, mul(ab, t.clamp(0.0, 1.0))))
}

/// Whether an open path runs inside what closed shapes enclose (even-odd, so a hole's inside is
/// not), farther than a thousandth of a millimetre from their edges: a line a cut sketch cuts
/// through its part, as an axis or a centre line drawn across the part would be.
pub fn runs_inside(open: &Path, closed: &[Shape]) -> bool {
    const EDGE: f64 = 1e-3;
    // A circle as itself, anything else as the polygon of points along its edge.
    let rings: Vec<Result<(P, f64), Vec<P>>> = closed
        .iter()
        .map(|s| match *s {
            Shape::Circle { c, r } => Ok((c, r)),
            Shape::Ellipse { c, rx, ry, angle } => {
                let (sin, cos) = angle.sin_cos();
                Err((0..256)
                    .map(|i| {
                        let t = TAU * f64::from(i) / 256.0;
                        let (x, y) = (rx * t.cos(), ry * t.sin());
                        [c[0] + x * cos - y * sin, c[1] + x * sin + y * cos]
                    })
                    .collect())
            }
            Shape::Path(ref p) => Err(flatten(p)),
        })
        .collect();
    let inside = |q: P| -> bool {
        let mut odd = false;
        for ring in &rings {
            match ring {
                Ok((c, r)) => {
                    let d = dist(q, *c);
                    if (d - r).abs() < EDGE {
                        return false;
                    }
                    odd ^= d < *r;
                }
                Err(v) => {
                    for (a, b) in v.iter().zip(v.iter().cycle().skip(1)) {
                        if segment_distance(q, *a, *b) < EDGE {
                            return false;
                        }
                        if (a[1] > q[1]) != (b[1] > q[1]) && q[0] < a[0] + (q[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]) {
                            odd = !odd;
                        }
                    }
                }
            }
        }
        odd
    };
    // Along the path, a point at least every quarter of a millimetre.
    flatten(open).windows(2).any(|w| {
        let n = (dist(w[0], w[1]) / 0.25).ceil().clamp(1.0, 4096.0) as usize;
        (0..n).any(|k| inside(add(w[0], mul(sub(w[1], w[0]), (k as f64 + 0.5) / n as f64))))
    })
}

/// The area a path sweeps about the origin, ∫ (x dy − y dx) / 2 along it: round a loop, the area
/// the loop encloses, counter-clockwise positive.
fn swept(p: &Path) -> f64 {
    let cross = |a: P, b: P| a[0] * b[1] - a[1] * b[0];
    let mut at = p.start;
    let mut twice = 0.0;
    for s in &p.segs {
        twice += match *s {
            Seg::Line(to) => cross(at, to),
            Seg::Arc { c, to, ccw } => {
                let (r, _, sweep) = arc_angles(at, c, to, ccw);
                r * r * sweep + c[0] * (to[1] - at[1]) - c[1] * (to[0] - at[0])
            }
            // The integrals of the cubic Bernstein polynomials, each against another's derivative.
            Seg::Cubic(c1, c2, to) => 0.6 * cross(at, c1) + 0.3 * cross(at, c2) + 0.1 * cross(at, to) + 0.3 * cross(c1, c2) + 0.3 * cross(c1, to) + 0.6 * cross(c2, to),
        };
        at = s.end();
    }
    twice / 2.0
}

/// The direction a cubic leaves its start in, and its curvature there, left positive.
fn cubic_leaving(p0: P, c1: P, c2: P, p3: P) -> (P, f64) {
    let len = |v: P| v[0].hypot(v[1]);
    let d = [sub(c1, p0), sub(c2, p0), sub(p3, p0)].into_iter().find(|v| len(*v) > 1e-12).unwrap_or([1.0, 0.0]);
    // B'(0) = 3 (c1 − p0) and B''(0) = 6 (c2 − 2 c1 + p0): the curvature is B' × B'' / |B'|³.
    let (b1, b2) = (mul(sub(c1, p0), 3.0), mul(add(sub(c2, mul(c1, 2.0)), p0), 6.0));
    let s = len(b1);
    (d, if s > 1e-12 { (b1[0] * b2[1] - b1[1] * b2[0]) / (s * s * s) } else { 0.0 })
}

/// How a path leaves its two ends, as the points where curves meet sort the curves round them:
/// from its start along it, and from its end back along it. Each is the direction's angle, to a
/// nanoradian so that curves leaving the same way tie, then the curvature there, left positive:
/// of two that leave the same way, the one turning more to the left comes after, counter-clockwise.
fn leaving(p: &Path) -> [(i64, f64); 2] {
    let key = |d: P, turn: f64| {
        let a = d[1].atan2(d[0]);
        let a = if a == -PI { PI } else { a };
        ((a * 1e9).round() as i64, turn)
    };
    // An arc's direction at a point of it, going its way round, and its curvature.
    let arc = |at: P, c: P, ccw: bool| {
        let r = sub(at, c);
        let k = 1.0 / r[0].hypot(r[1]);
        if ccw {
            key([-r[1], r[0]], k)
        } else {
            key([r[1], -r[0]], -k)
        }
    };
    let first = match p.segs.first() {
        Some(&Seg::Line(to)) => key(sub(to, p.start), 0.0),
        Some(&Seg::Arc { c, ccw, .. }) => arc(p.start, c, ccw),
        Some(&Seg::Cubic(c1, c2, to)) => {
            let (d, k) = cubic_leaving(p.start, c1, c2, to);
            key(d, k)
        }
        None => (0, 0.0),
    };
    let from = p.segs.len().checked_sub(2).map_or(p.start, |k| p.segs[k].end());
    let last = match p.segs.last() {
        Some(&Seg::Line(to)) => key(sub(from, to), 0.0),
        // Back along an arc is the other way round it.
        Some(&Seg::Arc { c, to, ccw }) => arc(to, c, !ccw),
        Some(&Seg::Cubic(c1, c2, to)) => {
            let (d, k) = cubic_leaving(to, c2, c1, from);
            key(d, k)
        }
        None => (0, 0.0),
    };
    [first, last]
}

/// The root of `k`'s set, in a forest of sets kept as each one's parent.
fn root(parent: &mut [usize], mut k: usize) -> usize {
    while parent[k] != k {
        parent[k] = parent[parent[k]];
        k = parent[k];
    }
    k
}

/// One way along one of the open paths [`chain`] joins: its index, and whether as drawn.
type Way = (usize, bool);

/// The open paths [`chain`] joins, as a graph: each path runs between the points where its ends
/// meet others' (ends nearer than [`JOIN`] are one point).
struct Pieces {
    paths: Vec<Path>,
    /// Each path's start and end, as those points.
    ends: Vec<[usize; 2]>,
    /// How many points there are.
    points: usize,
    /// The area each path sweeps.
    areas: Vec<f64>,
    /// Each path's length, or a little more.
    lengths: Vec<f64>,
}

impl Pieces {
    fn new(paths: Vec<Path>) -> Pieces {
        let n = paths.len();
        let end = |k: usize| if k.is_multiple_of(2) { paths[k / 2].start } else { paths[k / 2].end() };
        let cell = |p: P| ((p[0] / JOIN).round() as i64, (p[1] / JOIN).round() as i64);
        // Ends in one set when nearer than JOIN, through any number of others.
        let mut parent: Vec<usize> = (0..2 * n).collect();
        let mut grid: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        for k in 0..2 * n {
            let (cx, cy) = cell(end(k));
            for dx in -1..=1 {
                for dy in -1..=1 {
                    for &j in grid.get(&(cx + dx, cy + dy)).into_iter().flatten() {
                        if dist(end(j), end(k)) <= JOIN {
                            let (a, b) = (root(&mut parent, j), root(&mut parent, k));
                            parent[a] = b;
                        }
                    }
                }
            }
            grid.entry((cx, cy)).or_default().push(k);
        }
        let mut point: HashMap<usize, usize> = HashMap::new();
        let mut ends = vec![[0; 2]; n];
        for k in 0..2 * n {
            let r = root(&mut parent, k);
            let next = point.len();
            ends[k / 2][k % 2] = *point.entry(r).or_insert(next);
        }
        let areas = paths.iter().map(swept).collect();
        let lengths = paths
            .iter()
            .map(|p| {
                let (mut at, mut total) = (p.start, 0.0);
                for s in &p.segs {
                    total += length(at, s);
                    at = s.end();
                }
                total
            })
            .collect();
        Pieces { points: point.len(), paths, ends, areas, lengths }
    }

    /// Of a group's faces and their areas, those that become its contours: its outside, unless
    /// pieces drawn twice over make faces of no area between them (closed shapes drawn side by
    /// side, each with its own copy of the side they share) and no piece borders two of its
    /// regions: then each region, as each shape was drawn.
    fn contours(&self, mut faces: Vec<(f64, Vec<Way>)>) -> Vec<Vec<Way>> {
        let flat = |(area, face): &(f64, Vec<Way>)| area.abs() <= JOIN * face.iter().map(|w| self.lengths[w.0]).sum::<f64>();
        if faces.iter().any(flat) {
            let regions: Vec<&(f64, Vec<Way>)> = faces.iter().filter(|f| f.0 > 0.0 && !flat(f)).collect();
            let mut seen = HashSet::new();
            if !regions.is_empty() && regions.iter().flat_map(|(_, face)| face).all(|w| seen.insert(w.0)) {
                return regions.into_iter().map(|(_, face)| face.clone()).collect();
            }
        }
        let k = (0..faces.len()).min_by(|&a, &b| faces[a].0.total_cmp(&faces[b].0)).unwrap_or(0);
        vec![faces.swap_remove(k).1]
    }

    fn tail(&self, (i, forward): Way) -> usize {
        self.ends[i][usize::from(!forward)]
    }

    fn head(&self, (i, forward): Way) -> usize {
        self.ends[i][usize::from(forward)]
    }

    fn path(&self, (i, forward): Way) -> Path {
        if forward {
            self.paths[i].clone()
        } else {
            self.paths[i].reversed()
        }
    }

    fn area(&self, (i, forward): Way) -> f64 {
        if forward {
            self.areas[i]
        } else {
            -self.areas[i]
        }
    }

    /// The `live` paths no loop of them runs through, whose taking away parts the points at their
    /// ends: a line from a contour to nowhere, or between two contours (Tarjan's bridges).
    fn bridges(&self, live: &[bool]) -> Vec<bool> {
        // Round each point, its paths and the points at their other ends.
        let mut around: Vec<Vec<(usize, usize)>> = vec![Vec::new(); self.points];
        for (i, e) in self.ends.iter().enumerate().filter(|(i, _)| live[*i]) {
            around[e[0]].push((i, e[1]));
            around[e[1]].push((i, e[0]));
        }
        let mut seen = vec![usize::MAX; self.points];
        let mut low = vec![0; self.points];
        let mut bridge = vec![false; self.paths.len()];
        let mut order = 0;
        for start in 0..self.points {
            if seen[start] != usize::MAX || around[start].is_empty() {
                continue;
            }
            seen[start] = order;
            low[start] = order;
            order += 1;
            // Depth first: each point, the path it was reached by, the next of its paths to try.
            let mut stack = vec![(start, usize::MAX, 0)];
            while let Some(&(v, by, next)) = stack.last() {
                if let Some(&(i, w)) = around[v].get(next) {
                    if let Some(top) = stack.last_mut() {
                        top.2 += 1;
                    }
                    if i == by {
                        continue;
                    }
                    if seen[w] == usize::MAX {
                        seen[w] = order;
                        low[w] = order;
                        order += 1;
                        stack.push((w, i, 0));
                    } else {
                        low[v] = low[v].min(seen[w]);
                    }
                } else {
                    stack.pop();
                    if let Some(&(u, _, _)) = stack.last() {
                        low[u] = low[u].min(low[v]);
                        if low[v] > seen[u] {
                            bridge[by] = true;
                        }
                    }
                }
            }
        }
        bridge
    }

    /// The group of `live` paths each point is in, as one point of it.
    fn groups(&self, live: &[bool]) -> Vec<usize> {
        let mut parent: Vec<usize> = (0..self.points).collect();
        for e in self.ends.iter().enumerate().filter(|(i, _)| live[*i]).map(|(_, e)| e) {
            let (a, b) = (root(&mut parent, e[0]), root(&mut parent, e[1]));
            parent[a] = b;
        }
        (0..self.points).map(|p| root(&mut parent, p)).collect()
    }

    /// The faces the `live` paths bound, each as the ways round it with the face on their left: a
    /// region they enclose counter-clockwise, the outside of a group of them clockwise round it.
    fn faces(&self, live: &[bool]) -> Vec<Vec<Way>> {
        // Round each point, the ways that leave it, counter-clockwise. Ways that leave it alike, as
        // pieces drawn twice over do, go as if each path lay a hair to its own left, the more the
        // later it comes: in the same order at both ends of two such pieces, so they never cross.
        let mut round: Vec<Vec<(i64, f64, i64, Way)>> = vec![Vec::new(); self.points];
        for (i, p) in self.paths.iter().enumerate().filter(|(i, _)| live[*i]) {
            let [start, end] = leaving(p);
            let hair = 2 * i as i64 + 1;
            round[self.ends[i][0]].push((start.0, start.1, hair, (i, true)));
            round[self.ends[i][1]].push((end.0, end.1, -hair, (i, false)));
        }
        // Each way's place round the point it leaves, back and forward.
        let mut place = vec![[0; 2]; self.paths.len()];
        for r in &mut round {
            r.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
            for (k, &(.., (i, forward))) in r.iter().enumerate() {
                place[i][usize::from(forward)] = k;
            }
        }
        // After a way, at the point it reaches: the next way clockwise from the one back along it.
        let next = |w: Way| -> Way {
            let r = &round[self.head(w)];
            let back = place[w.0][usize::from(!w.1)];
            r[(back + r.len() - 1) % r.len()].3
        };
        let mut done = vec![[false; 2]; self.paths.len()];
        let mut out = Vec::new();
        for i in (0..self.paths.len()).filter(|i| live[*i]) {
            for forward in [true, false] {
                let mut w = (i, forward);
                let mut face = Vec::new();
                while !done[w.0][usize::from(w.1)] {
                    done[w.0][usize::from(w.1)] = true;
                    face.push(w);
                    w = next(w);
                }
                if !face.is_empty() {
                    out.push(face);
                }
            }
        }
        out
    }

    /// A closed walk round a face as the loops in it that pass no point twice: two contours that
    /// touch at a corner are walked round as one, and come apart there.
    fn loops(&self, walk: &[Way]) -> Vec<Vec<Way>> {
        let mut out = Vec::new();
        // The points walked through since the last loop closed, and where each is in that walk.
        let mut points = vec![self.tail(walk[0])];
        let mut place: HashMap<usize, usize> = HashMap::from([(points[0], 0)]);
        let mut ways: Vec<Way> = Vec::new();
        for &w in walk {
            ways.push(w);
            let v = self.head(w);
            match place.get(&v).copied() {
                Some(k) => {
                    out.push(ways.split_off(k));
                    for p in points.drain(k + 1..) {
                        place.remove(&p);
                    }
                }
                None => {
                    place.insert(v, points.len());
                    points.push(v);
                }
            }
        }
        out
    }

    /// A loop as a closed path, as drawn: from the start of the first path in it, the way that path
    /// was drawn, ending exactly where it starts; with that first path.
    fn contour(&self, mut ways: Vec<Way>) -> (usize, Path) {
        let first = |ways: &[Way]| (0..ways.len()).min_by_key(|&k| ways[k].0).unwrap_or(0);
        if !ways[first(&ways)].1 {
            ways.reverse();
            for w in &mut ways {
                w.1 = !w.1;
            }
        }
        let k = first(&ways);
        ways.rotate_left(k);
        let mut run = self.path(ways[0]);
        for &w in &ways[1..] {
            run.segs.extend(self.path(w).segs);
        }
        let start = run.start;
        if let Some(last) = run.segs.last_mut() {
            match last {
                Seg::Line(p) | Seg::Arc { to: p, .. } | Seg::Cubic(_, _, p) => *p = start,
            }
        }
        run.closed = true;
        (ways[0].0, run)
    }
}

/// Joins open paths end to end into contours and strokes; closed shapes are kept as they are.
/// Pieces shorter than [`JOIN`] are left out first.
///
/// Contours come first, and never take in a stroke, which would open them: where three pieces or
/// more meet, each group of pieces that close is walked round its outside, which is its contour
/// (or its contours, where they touch at a corner), and what is left inside is taken again; closed
/// shapes drawn side by side, each with its own copy of the side they share, stay apart. A
/// piece no loop runs through (a line from a contour to nowhere, an axis drawn across one between
/// two of its corners once the outline is taken, a line between two contours) is a stroke, and
/// the strokes are joined end to end into the longest runs they make: where three or more meet,
/// those left over start runs of their own. Each run keeps the way its first piece was drawn, and
/// they come in the order of their first pieces.
pub fn chain(shapes: Vec<Shape>) -> Vec<Shape> {
    let mut out = Vec::new();
    let mut open = Vec::new();
    for s in shapes {
        match s {
            Shape::Path(p) if !p.closed => open.extend(without_specks(p)),
            other => out.push(other),
        }
    }
    let g = Pieces::new(open);
    let n = g.paths.len();
    // Each run, with the first path in it.
    let mut runs: Vec<(usize, Path)> = Vec::new();
    let mut live = vec![true; n];
    let mut stroke = vec![false; n];
    loop {
        for (i, bridge) in g.bridges(&live).into_iter().enumerate() {
            if bridge {
                live[i] = false;
                stroke[i] = true;
            }
        }
        if !live.contains(&true) {
            break;
        }
        // Each group's faces, with their areas: its outside the one of least area, the only one
        // clockwise.
        let group = g.groups(&live);
        let mut faces: Vec<Vec<(f64, Vec<Way>)>> = vec![Vec::new(); g.points];
        for face in g.faces(&live) {
            let area: f64 = face.iter().map(|w| g.area(*w)).sum();
            faces[group[g.tail(face[0])]].push((area, face));
        }
        for walk in faces.into_iter().filter(|f| !f.is_empty()).flat_map(|f| g.contours(f)) {
            for ways in g.loops(&walk) {
                // A loop that runs along a piece and back (only crossing pieces can make one) is
                // no contour: its pieces are strokes.
                let mut seen = HashSet::new();
                let twice = !ways.iter().all(|w| seen.insert(w.0));
                for w in &ways {
                    live[w.0] = false;
                    stroke[w.0] = twice;
                }
                if !twice {
                    runs.push(g.contour(ways));
                }
            }
        }
    }
    // The strokes, end to end: forward from each one's end, then back from its start.
    let mut at: Vec<Vec<usize>> = vec![Vec::new(); g.points];
    for i in (0..n).filter(|i| stroke[*i]) {
        at[g.ends[i][0]].push(i);
        at[g.ends[i][1]].push(i);
    }
    let mut used = vec![false; n];
    for first in 0..n {
        if !stroke[first] || used[first] {
            continue;
        }
        used[first] = true;
        let mut run = g.paths[first].clone();
        let [mut tail, mut head] = g.ends[first];
        while let Some(i) = at[head].iter().copied().find(|i| !used[*i]) {
            used[i] = true;
            let w = (i, g.ends[i][0] == head);
            head = g.head(w);
            run.segs.extend(g.path(w).segs);
        }
        while let Some(i) = at[tail].iter().copied().find(|i| !used[*i]) {
            used[i] = true;
            let w = (i, g.ends[i][1] == tail);
            tail = g.tail(w);
            let mut before = g.path(w);
            before.segs.extend(run.segs);
            run = before;
        }
        runs.push((first, run));
    }
    runs.sort_by_key(|(first, _)| *first);
    out.extend(runs.into_iter().map(|(_, p)| Shape::Path(p)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn near(a: P, b: P) -> bool {
        dist(a, b) < 1e-9
    }

    #[test]
    fn arcs_become_cubics_that_stay_on_their_circle() {
        // A quarter turn counter-clockwise: two cubics of 45°.
        let quarter = arc_cubics([10.0, 0.0], [0.0, 0.0], [0.0, 10.0], true);
        assert_eq!(quarter.len(), 2);
        assert!(near(quarter[1].2, [0.0, 10.0]));
        let mut from = [10.0, 0.0];
        for (c1, c2, to) in &quarter {
            for i in 0..=20 {
                let r = dist(cubic_at(from, *c1, *c2, *to, f64::from(i) / 20.0), [0.0, 0.0]);
                assert!((r - 10.0).abs() < 10.0 * 4.3e-6, "{r}");
            }
            from = *to;
        }
        // The first control point lies along the tangent, k·r = 4/3·tan(π/16)·10 from the start.
        assert!(near(quarter[0].0, [10.0, 4.0 / 3.0 * (PI / 16.0).tan() * 10.0]));
        // Clockwise the other way round: three quarters.
        assert_eq!(arc_cubics([10.0, 0.0], [0.0, 0.0], [0.0, 10.0], false).len(), 6);
        // An arc that ends where it starts goes all the way round.
        assert_eq!(arc_angles([1.0, 0.0], [0.0, 0.0], [1.0, 0.0], true).2, TAU);
    }

    #[test]
    fn bounds_hold_arcs_and_curves_tightly() {
        // A half circle above the X axis, closed by its diameter.
        let half = Shape::Path(Path { start: [5.0, 0.0], segs: vec![Seg::Arc { c: [0.0, 0.0], to: [-5.0, 0.0], ccw: true }, Seg::Line([5.0, 0.0])], closed: true });
        let b = half.bounds();
        assert!(near(b.min, [-5.0, 0.0]) && near(b.max, [5.0, 5.0]), "{b:?}");
        // A cubic's hull is wider than the curve.
        let hump = Shape::Path(Path { start: [0.0, 0.0], segs: vec![Seg::Cubic([0.0, 4.0], [4.0, 4.0], [4.0, 0.0])], closed: false });
        assert!((hump.bounds().max[1] - 3.0).abs() < 1e-12);
        // A turned ellipse.
        let e = Shape::Ellipse { c: [0.0, 0.0], rx: 2.0, ry: 1.0, angle: PI / 2.0 };
        assert!(near(e.bounds().max, [1.0, 2.0]));
    }

    #[test]
    fn maps_turn_and_mirror_arcs_as_they_should() {
        let p = Path { start: [1.0, 0.0], segs: vec![Seg::Arc { c: [0.0, 0.0], to: [0.0, 1.0], ccw: true }], closed: false };
        let quarter_turn = Map { a: 0.0, b: 1.0, c: -1.0, d: 0.0, e: 10.0, f: 0.0 };
        let turned = quarter_turn.path(&p);
        assert!(near(turned.start, [10.0, 1.0]) && turned.segs[0] == Seg::Arc { c: [10.0, 0.0], to: [9.0, 0.0], ccw: true });
        let mirror = Map { d: -1.0, ..Map::ID };
        assert!(matches!(mirror.path(&p).segs[0], Seg::Arc { ccw: false, .. }));
        // then() applies the first map, then the second.
        let m = Map::translate(1.0, 2.0).then(&quarter_turn);
        assert!(near(m.apply([0.0, 0.0]), quarter_turn.apply([1.0, 2.0])));
    }

    #[test]
    fn a_natural_fit_spline_passes_through_its_points_smoothly() {
        let p = [[0.0, 0.0], [10.0, 5.0], [20.0, 0.0], [30.0, 8.0]];
        let pieces = fit_cubics(&p, false).unwrap();
        assert_eq!(pieces.len(), 3);
        for (i, q) in pieces.iter().enumerate() {
            assert!(near(q[0], p[i]) && near(q[3], p[i + 1]));
        }
        // The tangent is continuous at each inner point, in chord-length terms.
        for i in 0..2 {
            let (a, b) = (pieces[i], pieces[i + 1]);
            let (ha, hb) = (dist(p[i], p[i + 1]), dist(p[i + 1], p[i + 2]));
            assert!(dist(mul(sub(a[3], a[2]), 3.0 / ha), mul(sub(b[1], b[0]), 3.0 / hb)) < 1e-9);
        }
        // Natural ends: no curvature at the first point (P0 − 2·P1 + P2 = 0).
        let q = pieces[0];
        assert!(dist(add(sub(q[0], mul(q[1], 2.0)), q[2]), [0.0, 0.0]) < 1e-9);
        // Two points make a straight piece.
        let line = fit_cubics(&[[0.0, 0.0], [3.0, 0.0]], false).unwrap();
        assert!(near(line[0][1], [1.0, 0.0]) && near(line[0][2], [2.0, 0.0]));
    }

    #[test]
    fn a_closed_fit_spline_is_smooth_all_round() {
        // SolidCraft's own test points: unequal chords.
        let p = [[0.0, 0.0], [4.0, 0.0], [3.0, 2.0], [-1.0, 1.0], [0.0, 0.0]];
        let pieces = fit_cubics(&p, true).unwrap();
        assert_eq!(pieces.len(), 4);
        for i in 0..4 {
            let j = (i + 1) % 4;
            let (a, b) = (pieces[i], pieces[j]);
            let (ha, hb) = (dist(p[i], p[i + 1]), dist(p[j], p[j + 1]));
            assert!(near(a[3], b[0]));
            assert!(dist(mul(sub(a[3], a[2]), 3.0 / ha), mul(sub(b[1], b[0]), 3.0 / hb)) < 1e-9, "tangent at {j}");
            let curv = |q: [P; 4], h: f64, end: bool| if end { mul(add(sub(q[3], mul(q[2], 2.0)), q[1]), 6.0 / (h * h)) } else { mul(add(sub(q[2], mul(q[1], 2.0)), q[0]), 6.0 / (h * h)) };
            assert!(dist(curv(a, ha, true), curv(b, hb, false)) < 1e-9, "curvature at {j}");
        }
        // A square's corners make a rounded square: symmetric about its middle.
        let sq = fit_cubics(&[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0], [0.0, 0.0]], true).unwrap();
        let b = Shape::Path(Path { start: [0.0, 0.0], segs: sq.iter().map(|q| Seg::Cubic(q[1], q[2], q[3])).collect(), closed: true }).bounds();
        assert!(((b.min[0] + b.max[0]) / 2.0 - 5.0).abs() < 1e-9 && ((b.min[1] + b.max[1]) / 2.0 - 5.0).abs() < 1e-9 && b.width() > 10.0);
    }

    #[test]
    fn handles_left_where_solidcraft_puts_them_keep_the_natural_curve() {
        let p = [[0.0, 0.0], [10.0, 5.0], [20.0, 0.0]];
        let natural = fit_cubics(&p, false).unwrap();
        // SolidCraft's handles: the derivative per unit chord times the handle unit.
        let spans: Vec<(P, P)> = natural.iter().map(|q| (mul(sub(q[1], q[0]), 3.0), mul(sub(q[3], q[2]), 3.0))).collect();
        let handles: Vec<P> = (0..3)
            .map(|i| {
                let (derivative, chord) = if i == 0 { (spans[0].0, dist(p[0], p[1])) } else { (spans[i - 1].1, dist(p[i - 1], p[i])) };
                let d = mul(derivative, 1.0 / chord);
                if i + 1 == p.len() { sub(p[i], mul(d, handle_unit(&p, false, i))) } else { add(p[i], mul(d, handle_unit(&p, false, i))) }
            })
            .collect();
        let with = handle_cubics(&p, &handles, false).unwrap();
        for (a, b) in natural.iter().zip(&with) {
            for k in 0..4 {
                assert!(dist(a[k], b[k]) < 1e-9, "{a:?} {b:?}");
            }
        }
    }

    #[test]
    fn control_splines_are_followed_through_their_knots() {
        // A clamped quadratic over three points is the Bézier of those points.
        let pts = control_polyline(&[[0.0, 0.0], [5.0, 10.0], [10.0, 0.0]], 2, &[], &[], false).unwrap();
        assert!(near(pts[0], [0.0, 0.0]) && near(*pts.last().unwrap(), [10.0, 0.0]));
        assert!(pts.iter().any(|p| near(*p, [5.0, 5.0])), "the middle of the curve");
        // Equal weights change nothing; a closed one comes back to its start.
        let w = control_polyline(&[[0.0, 0.0], [5.0, 10.0], [10.0, 0.0]], 2, &[], &[2.0, 2.0, 2.0], false).unwrap();
        assert!(pts.iter().zip(&w).all(|(a, b)| near(*a, *b)));
        let closed = control_polyline(&[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]], 3, &[], &[], true).unwrap();
        assert!(near(closed[0], *closed.last().unwrap()));
    }

    #[test]
    fn sketch_curves_read_as_shapes() {
        let line = json!({"type": "line", "start_at": [0.0, 0.0], "end_at": [3.0, 4.0], "construction": false});
        assert_eq!(curve(&line).unwrap(), Some(Shape::Path(Path { start: [0.0, 0.0], segs: vec![Seg::Line([3.0, 4.0])], closed: false })));
        let arc = json!({"type": "arc", "center_at": [35.0, 5.0], "start_at": [35.0, 0.0], "end_at": [40.0, 5.0], "radius": 5.0});
        assert_eq!(curve(&arc).unwrap(), Some(Shape::Path(Path { start: [35.0, 0.0], segs: vec![Seg::Arc { c: [35.0, 5.0], to: [40.0, 5.0], ccw: true }], closed: false })));
        assert_eq!(curve(&json!({"type": "circle", "center_at": [1.0, 2.0], "radius": 3.0})).unwrap(), Some(Shape::Circle { c: [1.0, 2.0], r: 3.0 }));
        assert_eq!(curve(&json!({"type": "line", "construction": true})).unwrap(), None);
        assert!(curve(&json!({"type": "wobble"})).is_err());
        let e = curve(&json!({"type": "ellipse", "center_at": [0.0, 0.0], "major_at": [0.0, 4.0], "minor_radius": 1.0})).unwrap().unwrap();
        assert!(matches!(e, Shape::Ellipse { rx, ry, angle, .. } if rx == 4.0 && ry == 1.0 && (angle - PI / 2.0).abs() < 1e-12));
        let conic = curve(&json!({"type": "conic", "start_at": [0.0, 0.0], "apex_at": [5.0, 5.0], "end_at": [10.0, 0.0], "rho": 0.5})).unwrap().unwrap();
        // rho 0.5 is a parabola, its shoulder halfway to the apex.
        let Shape::Path(p) = conic else { panic!() };
        assert!(p.segs.iter().any(|s| near(s.end(), [5.0, 2.5])));
        let periodic = json!({"type": "spline", "control": false, "degree": 3, "periodic": true, "points_at": [[25.0, 12.0], [30.0, 12.0], [30.0, 17.0], [25.0, 17.0], [25.0, 12.0]], "tangent_handles": []});
        assert!(matches!(curve(&periodic).unwrap(), Some(Shape::Path(Path { closed: true, ref segs, .. })) if segs.len() == 4));
    }

    #[test]
    fn curves_that_meet_join_into_contours() {
        // A rounded rectangle drawn as four pieces in no order, one of them backwards.
        let pieces = vec![
            Shape::Path(Path { start: [40.0, 20.0], segs: vec![Seg::Line([0.0, 20.0])], closed: false }),
            Shape::Path(Path { start: [0.0, 0.0], segs: vec![Seg::Line([35.0, 0.0])], closed: false }),
            Shape::Path(Path { start: [40.0, 20.0], segs: vec![Seg::Line([40.0, 5.0])], closed: false }),
            Shape::Path(Path { start: [35.0, 0.0], segs: vec![Seg::Arc { c: [35.0, 5.0], to: [40.0, 5.0], ccw: true }], closed: false }),
            Shape::Path(Path { start: [0.0, 20.0], segs: vec![Seg::Line([0.0, 0.0])], closed: false }),
            Shape::Circle { c: [10.0, 10.0], r: 1.6 },
            // A stroke on its own.
            Shape::Path(Path { start: [20.0, 2.0], segs: vec![Seg::Line([20.0, 18.0])], closed: false }),
        ];
        let joined = chain(pieces);
        assert_eq!(joined.len(), 3, "{joined:#?}");
        assert!(matches!(&joined[0], Shape::Circle { .. }));
        let Shape::Path(outline) = &joined[1] else { panic!() };
        assert!(outline.closed && outline.segs.len() == 5 && near(outline.end(), outline.start));
        // The arc kept its way round as it was walked.
        let b = joined[1].bounds();
        assert!(near(b.min, [0.0, 0.0]) && near(b.max, [40.0, 20.0]), "{b:?}");
        let Shape::Path(stroke) = &joined[2] else { panic!() };
        assert!(!stroke.closed);
    }

    #[test]
    fn specks_are_left_out_before_curves_are_joined() {
        let path = |start: P, segs: Vec<Seg>| Shape::Path(Path { start, segs, closed: false });
        // An arc a hundred-thousandth of a millimetre long: its ends within JOIN of each other, it
        // must not close into a whole circle of its radius.
        let a: f64 = 1e-6;
        assert_eq!(chain(vec![path([10.0, 0.0], vec![Seg::Arc { c: [0.0, 0.0], to: [10.0 * a.cos(), 10.0 * a.sin()], ccw: true }])]), vec![]);
        // A line as short goes too; a speck inside a stroke leaves the rest of it.
        assert_eq!(chain(vec![path([0.0, 0.0], vec![Seg::Line([0.00005, 0.0])])]), vec![]);
        let stroke = chain(vec![path([0.0, 0.0], vec![Seg::Line([5.0, 0.0]), Seg::Line([5.0, 0.00005]), Seg::Line([10.0, 0.0])])]);
        assert_eq!(stroke, vec![path([0.0, 0.0], vec![Seg::Line([5.0, 0.0]), Seg::Line([10.0, 0.0])])]);
        // An arc that goes nearly all the way round, its ends as near, is a circle.
        let round = chain(vec![path([10.0, 0.0], vec![Seg::Arc { c: [0.0, 0.0], to: [10.0 * a.cos(), -10.0 * a.sin()], ccw: true }])]);
        let [Shape::Path(p)] = &round[..] else { panic!("{round:?}") };
        let b = round[0].bounds();
        assert!(p.closed && near(b.min, [-10.0, -10.0]) && near(b.max, [10.0, 10.0]), "{b:?}");
    }

    fn line(a: P, b: P) -> Shape {
        Shape::Path(Path { start: a, segs: vec![Seg::Line(b)], closed: false })
    }

    #[test]
    fn an_axis_across_an_outline_never_opens_it() {
        // A diamond mirrored about its axis: each half drawn to the axis' ends, the axis drawn
        // first, as a mirror line is.
        let (t, r, b, l) = ([0.0, 10.0], [5.0, 0.0], [0.0, -10.0], [-5.0, 0.0]);
        let joined = chain(vec![line(t, b), line(t, r), line(r, b), line(b, l), line(l, t)]);
        assert_eq!(joined.len(), 2, "{joined:#?}");
        // The axis a stroke of its own; the outline closed, all four sides, as its first side runs.
        assert_eq!(joined[0], line(t, b));
        let Shape::Path(outline) = &joined[1] else { panic!("{joined:#?}") };
        assert_eq!((outline.closed, outline.start, outline.segs.clone()), (true, t, vec![Seg::Line(r), Seg::Line(b), Seg::Line(l), Seg::Line(t)]));
        // The same with the axis drawn last, and a line beyond each of its ends.
        let joined = chain(vec![line(t, r), line(r, b), line(b, l), line(l, t), line([0.0, 15.0], t), line(t, b), line(b, [0.0, -15.0])]);
        assert_eq!(joined.len(), 2, "{joined:#?}");
        assert!(matches!(&joined[0], Shape::Path(p) if p.closed && p.segs.len() == 4), "{joined:#?}");
        assert!(matches!(&joined[1], Shape::Path(p) if !p.closed && p.start == [0.0, 15.0] && p.end() == [0.0, -15.0] && p.segs.len() == 3), "{joined:#?}");
    }

    #[test]
    fn a_line_from_a_contour_is_a_stroke_and_the_contour_stays_closed() {
        // A circle drawn as two arcs, a stick out of it drawn first.
        let arc = |a: P, b: P| Shape::Path(Path { start: a, segs: vec![Seg::Arc { c: [0.0, 0.0], to: b, ccw: true }], closed: false });
        let joined = chain(vec![line([10.0, 0.0], [20.0, 0.0]), arc([10.0, 0.0], [-10.0, 0.0]), arc([-10.0, 0.0], [10.0, 0.0])]);
        assert_eq!(joined.len(), 2, "{joined:#?}");
        assert_eq!(joined[0], line([10.0, 0.0], [20.0, 0.0]));
        let Shape::Path(round) = &joined[1] else { panic!("{joined:#?}") };
        let bounds = joined[1].bounds();
        assert!(round.closed && round.segs.len() == 2 && near(bounds.min, [-10.0, -10.0]) && near(bounds.max, [10.0, 10.0]), "{round:?}");
        // Three strokes that meet: two make a run, the one left over a run of its own.
        let joined = chain(vec![line([0.0, 0.0], [5.0, 0.0]), line([5.0, 0.0], [10.0, 0.0]), line([5.0, 0.0], [5.0, 5.0])]);
        assert_eq!(joined.iter().map(|s| matches!(s, Shape::Path(p) if !p.closed)).collect::<Vec<_>>(), [true, true]);
    }

    #[test]
    fn a_hole_that_touches_its_outline_and_contours_joined_by_a_line_all_close() {
        let poly = |p: &[P]| -> Vec<Shape> { p.windows(2).map(|w| line(w[0], w[1])).collect() };
        // A square, a triangle inside it touching its corner (0, 0), and a square beside it joined
        // to it by a line between their corners.
        let mut pieces = poly(&[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0], [0.0, 0.0]]);
        pieces.extend(poly(&[[0.0, 0.0], [4.0, 1.0], [1.0, 4.0], [0.0, 0.0]]));
        pieces.push(line([10.0, 10.0], [20.0, 20.0]));
        pieces.extend(poly(&[[20.0, 20.0], [30.0, 20.0], [30.0, 30.0], [20.0, 30.0], [20.0, 20.0]]));
        let joined = chain(pieces);
        let closed: Vec<usize> = joined.iter().filter_map(|s| match s {
            Shape::Path(p) if p.closed => Some(p.segs.len()),
            _ => None,
        }).collect();
        assert_eq!(closed, [4, 3, 4], "{joined:#?}");
        assert_eq!(joined.iter().filter(|s| !s.closed()).count(), 1, "the line between the squares");
    }

    #[test]
    fn a_line_inside_an_outline_is_told_from_one_outside_it() {
        let square = |x0: f64, y0: f64, w: f64| {
            Shape::Path(Path { start: [x0, y0], segs: vec![Seg::Line([x0 + w, y0]), Seg::Line([x0 + w, y0 + w]), Seg::Line([x0, y0 + w]), Seg::Line([x0, y0])], closed: true })
        };
        let open = |a: P, b: P| Path { start: a, segs: vec![Seg::Line(b)], closed: false };
        // A plate with a square window and a round hole.
        let plate = vec![square(0.0, 0.0, 40.0), square(5.0, 5.0, 10.0), Shape::Circle { c: [30.0, 30.0], r: 5.0 }];
        // An axis past the outline at both ends, and one between two of its corners.
        assert!(runs_inside(&open([20.0, -5.0], [20.0, 45.0]), &plate));
        assert!(runs_inside(&open([0.0, 0.0], [40.0, 40.0]), &plate));
        // Outside it, along its edge, or in a hole: not in the part.
        assert!(!runs_inside(&open([-5.0, -5.0], [-5.0, 45.0]), &plate));
        assert!(!runs_inside(&open([0.0, 0.0], [40.0, 0.0]), &plate));
        assert!(!runs_inside(&open([7.0, 7.0], [13.0, 13.0]), &plate));
        assert!(!runs_inside(&open([27.0, 30.0], [33.0, 30.0]), &plate));
        // Out of a hole into the part: in it.
        assert!(runs_inside(&open([10.0, 10.0], [10.0, 20.0]), &plate));
        // A curved outline: a line across it, and one that touches it.
        let round = vec![Shape::Path(Path {
            start: [10.0, 0.0],
            segs: vec![Seg::Arc { c: [0.0, 0.0], to: [-10.0, 0.0], ccw: true }, Seg::Arc { c: [0.0, 0.0], to: [10.0, 0.0], ccw: true }],
            closed: true,
        })];
        assert!(runs_inside(&open([-20.0, 1.0], [20.0, 1.0]), &round));
        assert!(!runs_inside(&open([-20.0, 10.0], [20.0, 10.0]), &round));
    }

    #[test]
    fn closed_shapes_side_by_side_each_with_its_own_side_stay_apart() {
        // Two squares drawn side by side, each closed: the side they share drawn twice, once by each.
        let poly = |p: &[P]| -> Vec<Shape> { p.windows(2).map(|w| line(w[0], w[1])).collect() };
        let mut pieces = poly(&[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0], [0.0, 0.0]]);
        pieces.extend(poly(&[[10.0, 0.0], [20.0, 0.0], [20.0, 10.0], [10.0, 10.0], [10.0, 0.0]]));
        let joined = chain(pieces);
        assert_eq!(joined.len(), 2, "{joined:#?}");
        for (s, x) in joined.iter().zip([0.0, 10.0]) {
            let b = s.bounds();
            assert!(matches!(s, Shape::Path(p) if p.closed && p.segs.len() == 4) && near(b.min, [x, 0.0]) && near(b.max, [x + 10.0, 10.0]), "{joined:#?}");
        }
    }

    #[test]
    fn contours_that_touch_at_a_corner_stay_apart() {
        // Two squares drawn as lines, sharing the corner (10, 10), the second drawn first.
        let square = |x: f64, y: f64| -> Vec<Shape> {
            let p = [[x, y], [x + 10.0, y], [x + 10.0, y + 10.0], [x, y + 10.0], [x, y]];
            p.windows(2).map(|w| Shape::Path(Path { start: w[0], segs: vec![Seg::Line(w[1])], closed: false })).collect()
        };
        let mut lines = square(10.0, 10.0);
        lines.extend(square(0.0, 0.0));
        let joined = chain(lines);
        assert_eq!(joined.len(), 2, "{joined:#?}");
        assert!(joined.iter().all(|s| matches!(s, Shape::Path(p) if p.closed && p.segs.len() == 4)));
    }
}
