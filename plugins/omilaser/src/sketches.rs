//! Sketches read back from the design: what `sketch.inspect` says a sketch draws, as omicore's
//! pieces in the sketch's own x and y, and how far they reach. Lines, arcs (counter-clockwise from
//! their start), circles and splines through their fit points; an ellipse or a conic, which no Omi
//! role sketch holds, by the points it gives. Pure, once read.

use omicore::outline::{Outline, Piece, P};
use serde_json::Value;

fn v2(v: &Value) -> Option<P> {
    let a = v.as_array()?;
    Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?])
}

/// One curve of `sketch.inspect`'s reply as a piece; `None` for a construction curve or one it
/// can't read.
pub fn piece(c: &Value) -> Option<Piece> {
    if c.get("construction").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    let at = |k: &str| c.get(k).and_then(v2);
    match c.get("type").and_then(Value::as_str)? {
        "line" => Some(Piece::Line(vec![at("start_at")?, at("end_at")?])),
        "arc" => Some(Piece::Arc { c: at("center_at")?, a: at("start_at")?, b: at("end_at")? }),
        "circle" => Some(Piece::Circle { c: at("center_at")?, r: c.get("radius")?.as_f64()? }),
        "spline" => {
            let mut pts: Vec<P> = c.get("points_at")?.as_array()?.iter().filter_map(v2).collect();
            if c.get("periodic").and_then(Value::as_bool) == Some(true) {
                if pts.len() > 1 && pts[0] == pts[pts.len() - 1] {
                    pts.pop();
                }
                Some(Piece::Closed(pts))
            } else {
                Some(Piece::Fit(pts))
            }
        }
        "ellipse" => {
            let (c0, major) = (at("center_at")?, at("major_at")?);
            let minor = c.get("minor_radius")?.as_f64()?;
            let (ax, ay) = (major[0] - c0[0], major[1] - c0[1]);
            let a = ax.hypot(ay);
            let (ux, uy) = (ax / a, ay / a);
            let pts = (0..48)
                .map(|k| {
                    let t = k as f64 * std::f64::consts::TAU / 48.0;
                    let (x, y) = (a * t.cos(), minor * t.sin());
                    [c0[0] + x * ux - y * uy, c0[1] + x * uy + y * ux]
                })
                .collect();
            Some(Piece::Closed(pts))
        }
        "conic" => Some(Piece::Fit(vec![at("start_at")?, at("apex_at")?, at("end_at")?])),
        _ => None,
    }
}

/// Every curve a sketch draws, from `sketch.inspect`'s reply.
pub fn pieces(inspected: &Value) -> Outline {
    inspected.get("curves").and_then(Value::as_array).into_iter().flatten().filter_map(piece).collect()
}

/// The box round what `pieces` draw: its lower left and upper right corners; `None` for nothing.
/// Lines, arcs and circles to their exact ends and extremes, so a part's box is never short.
pub fn reach(pieces: &[Piece]) -> Option<(P, P)> {
    use std::f64::consts::{FRAC_PI_2, TAU};
    let mut pts: Vec<P> = Vec::new();
    for piece in pieces {
        match piece {
            Piece::Circle { c, r } => pts.extend([[c[0] - r, c[1] - r], [c[0] + r, c[1] + r]]),
            Piece::Arc { c, a, b } => {
                pts.extend([*a, *b]);
                let r = (a[0] - c[0]).hypot(a[1] - c[1]);
                let from = (a[1] - c[1]).atan2(a[0] - c[0]);
                let mut sweep = ((b[1] - c[1]).atan2(b[0] - c[0]) - from).rem_euclid(TAU);
                if sweep < 1e-12 {
                    sweep = TAU;
                }
                // The arc's points furthest along ±x and ±y, where it passes them.
                for k in 0..4 {
                    let t = f64::from(k) * FRAC_PI_2;
                    if (t - from).rem_euclid(TAU) <= sweep {
                        pts.push([c[0] + r * t.cos(), c[1] + r * t.sin()]);
                    }
                }
            }
            Piece::Line(v) => pts.extend(v.iter().copied()),
            other => pts.extend(other.sample(0.02)),
        }
    }
    if pts.is_empty() {
        return None;
    }
    Some(crate::pockets::bounds(&pts))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_sketchs_curves_read_back_as_pieces() {
        let reply = json!({"curves": [
            {"id": "l1", "type": "line", "start": "p1", "end": "p2", "start_at": [0.0, 0.0], "end_at": [10.0, 0.0], "construction": false},
            {"id": "a1", "type": "arc", "center": "p3", "start": "p2", "end": "p4", "center_at": [10.0, 5.0], "start_at": [10.0, 0.0], "end_at": [10.0, 10.0], "radius": 5.0, "construction": false},
            {"id": "c1", "type": "circle", "center": "p5", "center_at": [3.0, 5.0], "radius": 1.5, "construction": false},
            {"id": "s1", "type": "spline", "points": ["p6", "p7", "p8"], "points_at": [[0.0, 10.0], [-2.0, 5.0], [0.0, 0.0]], "control": false, "degree": 3, "periodic": false, "construction": false},
            {"id": "l2", "type": "line", "start_at": [0.0, 0.0], "end_at": [0.0, 30.0], "construction": true},
        ]});
        let p = pieces(&reply);
        assert_eq!(p.len(), 4, "construction curves are left out");
        assert!(matches!(p[1], Piece::Arc { c: [10.0, 5.0], .. }));
        // The arc bulges to x = 15 exactly, the spline to about x = -2.
        let (lo, hi) = reach(&p).unwrap();
        assert!((hi[0] - 15.0).abs() < 1e-12 && (hi[1] - 10.0).abs() < 1e-9, "{hi:?}");
        assert!(lo[0] < -1.9 && lo[0] > -2.3 && lo[1].abs() < 1e-9, "{lo:?}");
        assert!(reach(&[]).is_none());
    }
}
