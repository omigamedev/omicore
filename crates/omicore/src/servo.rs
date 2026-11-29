//! Servos and their output splines, from the battery notes
//! (`docs/research/notes/Printable RC vehicle mechanics/battery_electronics.md`, section 6) and the
//! plan's section 4.3. A value no drawing confirmed is marked `// unverified`. OmiPower's servo
//! mounts and horns and OmiChassis' servo savers fit the same servos and splines. Pure data, no
//! host calls.

/// A servo class: its case, its ears and its output, mm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Servo {
    pub key: &'static str,
    pub name: &'static str,
    /// The case's largest length (along the ears) and width.
    pub body: [f64; 2],
    /// The case's height, without the output.
    pub height: f64,
    /// The ears' underside, above the case's base.
    pub ear_height: f64,
    pub ear_thickness: f64,
    /// Over the ears.
    pub ear_span: f64,
    /// The ear holes: their spacing along the length, and across (0: one hole an ear).
    pub holes: [f64; 2],
    /// An ear hole's diameter.
    pub hole: f64,
    /// The output axis: how far along the length from the case's centre, and the height of its top.
    pub output: [f64; 2],
    /// The spline its horn fits, a key of [`SPLINES`].
    pub spline: &'static str,
    /// The servo's own mounting screws, self-tapping: their diameter.
    pub screw: f64,
}

pub const SERVOS: [Servo; 2] = [
    // TowerPro SG90 and the generic 9 g RM001-S drawings: case 22.2 × 11.8 and 23.10 × 11.90, ears
    // 32.2 over, holes 27.90 apart, the ears' underside 15.8 to 16 up, 30.6 to 31 high.
    Servo {
        key: "micro",
        name: "Micro servo (SG90 class)",
        body: [23.1, 11.9],
        height: 26.0,
        ear_height: 15.8,
        ear_thickness: 2.5, // unverified
        ear_span: 32.2,
        holes: [27.9, 0.0],
        hole: 2.0,          // unverified
        output: [6.0, 31.0], // unverified: where the output lies along the case
        spline: "21t",      // unverified: no source gave the SG90's spline
        screw: 2.2,
    },
    // Futaba S3003 (39.9 × 20.1 × 36.1), Power HD's holes 49.5 × 10, the shaft 15 from the nearer
    // pair of holes; Pololu's bracket holds the case between walls 40.7 apart.
    Servo {
        key: "standard",
        name: "Standard servo (40 × 20)",
        body: [40.2, 20.2],
        height: 36.1,
        ear_height: 26.5,   // unverified
        ear_thickness: 2.5, // unverified
        ear_span: 54.5,     // unverified
        holes: [49.5, 10.0],
        hole: 3.2, // low confidence: one vendor's guide
        output: [-9.75, 42.0], // unverified: the height
        spline: "25t",
        screw: 3.0,
    },
];

pub fn servo(key: &str) -> Option<Servo> {
    SERVOS.iter().find(|s| s.key == key).copied()
}

impl Servo {
    /// The ear holes about the case's centre (x along its length, y across).
    pub fn ear_holes(&self) -> Vec<[f64; 2]> {
        let [along, across] = self.holes;
        let ys: Vec<f64> = if across > 0.0 { vec![-across / 2.0, across / 2.0] } else { vec![0.0] };
        [-along / 2.0, along / 2.0].iter().flat_map(|&x| ys.iter().map(move |&y| [x, y])).collect()
    }
}

/// A servo output spline: its teeth and its outside diameter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spline {
    pub key: &'static str,
    pub name: &'static str,
    pub teeth: u32,
    pub diameter: f64,
}

/// Hitec's horn and spline data sheet (2026), and the brands' tooth counts: Futaba 25T, Hitec 24T,
/// JR 23T.
pub const SPLINES: [Spline; 6] = [
    Spline { key: "15t", name: "15T Ø4.0 (feather)", teeth: 15, diameter: 4.0 },
    Spline { key: "21t", name: "21T Ø5.0", teeth: 21, diameter: 5.0 },
    Spline { key: "25t-micro", name: "25T Ø5.0 (micro)", teeth: 25, diameter: 5.0 },
    Spline { key: "23t", name: "23T Ø5.9 (JR, KO, Airtronics)", teeth: 23, diameter: 5.9 }, // unverified: the diameter
    Spline { key: "24t", name: "24T Ø5.76 (Hitec)", teeth: 24, diameter: 5.76 },
    Spline { key: "25t", name: "25T Ø6.0 (Futaba)", teeth: 25, diameter: 6.0 },
];

pub fn spline(key: &str) -> Option<Spline> {
    SPLINES.iter().find(|s| s.key == key).copied()
}

impl Spline {
    /// The bore's outline points about the axis: a 90° serration, its teeth a half pitch deep,
    /// opened by `room` on the diameter. Points alternate between the roots and the tips of the
    /// bore's teeth, a tooth's root first on +X.
    pub fn bore(&self, room: f64) -> Vec<[f64; 2]> {
        let n = self.teeth;
        let outer = self.diameter / 2.0 + room / 2.0;
        let depth = std::f64::consts::PI * self.diameter / f64::from(n) / 2.0;
        (0..2 * n)
            .map(|k| {
                let a = std::f64::consts::PI * f64::from(k) / f64::from(n);
                let r = if k % 2 == 0 { outer } else { outer - depth };
                [r * a.cos(), r * a.sin()]
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn servos_are_the_drawings() {
        let micro = servo("micro").unwrap();
        assert_eq!(micro.ear_holes(), [[-13.95, 0.0], [13.95, 0.0]]);
        let standard = servo("standard").unwrap();
        assert_eq!(standard.ear_holes().len(), 4);
        assert!(standard.ear_holes().contains(&[24.75, 5.0]));
        // The shaft 15 from the nearer pair of holes.
        assert!((standard.output[0] - (-49.5 / 2.0 + 15.0)).abs() < 1e-9);
        for s in SERVOS {
            // The ears reach past the case, their holes between, and stand below its top.
            assert!(s.ear_span > s.holes[0] && s.holes[0] > s.body[0], "{}", s.key);
            assert!(s.ear_height + s.ear_thickness < s.height && s.output[1] > s.height, "{}", s.key);
            assert!(spline(s.spline).is_some());
        }
    }

    #[test]
    fn rows_match_the_drawings_and_hitecs_sheet() {
        // The 9 g micro (the battery notes, section 6): RM001-S's 23.1 × 11.9 case, 26.0 high, its
        // ear holes 27.9 apart and the ears' underside 15.8 up; SG90's 32.2 over the ears and 31
        // high overall.
        let micro = servo("micro").unwrap();
        assert_eq!((micro.body, micro.height, micro.holes, micro.ear_height, micro.ear_span, micro.output[1]), ([23.1, 11.9], 26.0, [27.9, 0.0], 15.8, 32.2, 31.0));
        // The standard: Power HD's holes 49.5 × 10, the S3003's 36.1 high, Futaba's 25T.
        let standard = servo("standard").unwrap();
        assert_eq!((standard.holes, standard.height, standard.spline), ([49.5, 10.0], 36.1, "25t"));
        // Hitec's horn and spline sheet: 15T Ø4.0, 21T Ø5.0, micro 25T Ø5.0, H24T Ø5.76, 25T Ø6.0;
        // and JR's 23 teeth.
        for (key, teeth, diameter) in [("15t", 15, 4.0), ("21t", 21, 5.0), ("25t-micro", 25, 5.0), ("24t", 24, 5.76), ("25t", 25, 6.0)] {
            let s = spline(key).unwrap();
            assert_eq!((s.teeth, s.diameter), (teeth, diameter), "{key}");
        }
        assert_eq!(spline("23t").unwrap().teeth, 23);
    }

    #[test]
    fn a_spline_bore_alternates_roots_and_tips() {
        let s = spline("25t").unwrap();
        let pts = s.bore(0.2);
        assert_eq!(pts.len(), 50);
        let r = |p: [f64; 2]| p[0].hypot(p[1]);
        assert!((r(pts[0]) - 3.1).abs() < 1e-12);
        // A half pitch deep: π × 6 / 25 / 2 = 0.377.
        assert!((r(pts[0]) - r(pts[1]) - 0.377).abs() < 1e-3);
    }
}
