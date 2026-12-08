//! The geometry of a track system, apart from SolidCraft: the link's sections and cuts, the drive
//! sprocket's teeth, the loop the links run round (where every pin and every link lies, and how
//! many links there are), and the outlines of the wheels and the tensioner. Pure math, tested
//! natively.
//!
//! **A link** is drawn as it prints: its outer face, the one on the ground, on the bed at z = 0;
//! its pins across it, along Y, at z = r (the barrel's radius), pin A at x = 0 and pin B at x = p
//! (the pitch); its width centred on y = 0. Seen from the side it is a slab as thick as its barrels,
//! rounded over the top at each end, and its feet lean 45° (or the printer's overhang limit) up to
//! the barrels, so nothing under it overhangs. Seen from above, three bands run along it: the
//! centre knuckle round pin A, the two outer knuckles round pin B, and the gaps between. The next
//! link's centre knuckle goes between this one's outer knuckles. A window through the middle of
//! the centre band takes the sprocket's teeth, which push on the barrels as a roller chain's
//! sprocket pushes on its rollers. Guide horns stand at the edges of the inner face, and the
//! sprocket, idler and road wheels run between them.
//!
//! **The set** is drawn in the track's own frame: the sprocket's axis is the origin, the track runs
//! in XZ (X from the sprocket to the idler, Z up) and its width along Y, the vehicle on +Y. The pins
//! go round a loop: along the bottom run, round the idler, back along the top run and round the
//! sprocket. The idler is the sprocket's size, so the runs are level and the loop closes with a
//! whole number of links: 2k + N for k links a run and N teeth, the centre distance k pitches.
//!
//! Sources: `docs/research/notes/Printable RC vehicle mechanics/wheels_tracks_motors.md`, section
//! 4 ("the RC notes"): the pitch diameter p / sin(180°/N), pockets 0.15 to 0.5 mm larger in radius
//! than the barrel, tight and loose pin holes, the link count N + 2C/p. The tooth's flanks are the
//! roller chain's: arcs of radius p − r about the next pocket, the path a barrel takes as its link
//! turns on the pin before it (Autodesk's roller chain notes, in the same section).

use omicore::outline::{polar, polygon, Move, Piece, P};
use std::f64::consts::{FRAC_PI_2, PI, SQRT_2};

/// The pitch radius of a sprocket of `teeth` for links `pitch` long: the circle the pins lie on as
/// the track wraps it, each link a chord. Half of p / sin(180°/N).
pub fn pitch_radius(pitch: f64, teeth: u32) -> f64 {
    pitch / (2.0 * (PI / f64::from(teeth)).sin())
}

/// How many links a track of `teeth` on its sprocket and an idler of the same size takes for a
/// centre distance of `k` pitches: half of each wheel's links, twice the run. The RC notes' N + 2C/p,
/// exact when C is a whole number of pitches.
pub fn link_count(teeth: u32, k: u32) -> u32 {
    teeth + 2 * k
}

/// The length of the pins' path round a loop of sprocket and idler of radius `radius`, `centre`
/// apart: the two runs and a whole circle. The links' chords make the loop a little shorter, so
/// it is more than links × pitch; the difference is what the chords cut off the arcs.
pub fn path_length(radius: f64, centre: f64) -> f64 {
    2.0 * centre + 2.0 * PI * radius
}

/// How a link hinges on the next.
#[derive(Clone, Debug, PartialEq)]
pub enum Hinge {
    /// A pin through the knuckles, held in the centre knuckle's hole (`tight` across, as drawn) and
    /// turning in the outer knuckles' (`loose`).
    Pin { pin: f64, tight: f64, loose: f64 },
    /// Studs on the outer knuckles' inner faces, `stud` across, standing `reach` into the next
    /// link's centre knuckle, whose hole (circle `hole` in radius, as drawn) lets them turn from
    /// `turn.0` to `turn.1` (radians, the next link's turn on this one: positive as the track wraps
    /// a wheel). The outer knuckles are arms, cut free of the plate from `attach` past their root,
    /// so they spread to let the next link in.
    Snap { stud: f64, reach: f64, hole: f64, attach: f64, turn: (f64, f64) },
}

/// A link, as it is built: every size as drawn, the printer's fits in it.
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub pitch: f64,
    pub width: f64,
    /// The barrel's radius: the pins lie this high over the bed, and the link is twice it thick.
    pub r: f64,
    /// Each outer knuckle's width, and the gap beside every knuckle.
    pub outer: f64,
    pub gap: f64,
    /// How far a plate's end stays clear of the barrel next to it.
    pub end: f64,
    /// The window's width across the track: the sprocket's teeth go through it.
    pub window: f64,
    /// How far the faces under the barrels lean from vertical, radians: 45°, or the printer's
    /// overhang limit when that is less.
    pub lean: f64,
    /// The grooves across the outer face, between the grousers: where along the link each runs,
    /// how deep it is, and how far either side of that it opens on the bed. Its sides lean from
    /// vertical by less than the overhang limit, and it opens where every band of the link lies
    /// on the bed, so no edge of the link hangs over it.
    pub grooves: Vec<(f64, f64, f64)>,
    /// The guide horns at the edges of the inner face: their width across the track, their height
    /// over the inner face, and how far their faces lean so that two neighbours' horns miss each
    /// other on the tightest wrap (radians).
    pub horn: Option<(f64, f64, f64)>,
    /// How far each horn's root flares in across the track, at the slopes' lean (45°, or the
    /// overhang limit) up from the inner face, so a push from the side, which bends the horn
    /// across its layers, finds its root wider ([`Link::flare_for`]). 0: none.
    pub flare: f64,
    pub hinge: Hinge,
}

/// Each point with its coordinates rounded to a micrometre, as the sketches keep them.
fn tidy(pts: &[P]) -> Vec<P> {
    pts.iter().map(|p| [round(p[0]), round(p[1])]).collect()
}

fn round(x: f64) -> f64 {
    (x * 1e6).round() / 1e6 + 0.0
}

/// A rectangle from `a` to `b`, counter-clockwise.
fn rect(a: P, b: P) -> Vec<P> {
    let (x0, x1, y0, y1) = (a[0].min(b[0]), a[0].max(b[0]), a[1].min(b[1]), a[1].max(b[1]));
    vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
}

/// A simple polygon (counter-clockwise) grown by `d` all round, its corners mitred: each side moved
/// out along its normal, and each corner where the moved sides meet. For the rectangles and 45°
/// cuts of the links and the tensioner's outline; `d` negative shrinks it.
pub fn grown(pts: &[P], d: f64) -> Vec<P> {
    let n = pts.len();
    let side = |i: usize| -> (P, P) {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dy);
        let normal = [dy / l, -dx / l];
        ([a[0] + d * normal[0], a[1] + d * normal[1]], [dx / l, dy / l])
    };
    (0..n)
        .map(|i| {
            let (p0, d0) = side((i + n - 1) % n);
            let (p1, d1) = side(i);
            // p0 + t d0 = p1 + s d1
            let cross = d0[0] * d1[1] - d0[1] * d1[0];
            if cross.abs() < 1e-12 {
                return p1;
            }
            let t = ((p1[0] - p0[0]) * d1[1] - (p1[1] - p0[1]) * d1[0]) / cross;
            [p0[0] + t * d0[0], p0[1] + t * d0[1]]
        })
        .collect()
}

impl Link {
    fn half(&self) -> f64 {
        self.width / 2.0
    }

    /// The centre knuckle's half-width: it runs from −this to this across the track.
    pub fn centre(&self) -> f64 {
        self.half() - self.outer - self.gap
    }

    /// How far a barrel's foot reaches along the bed either side of its pin: where the face that
    /// leans up from the bed to the barrel meets the bed.
    pub fn foot(&self) -> f64 {
        let (r, l) = (self.r, self.lean);
        r * l.cos() - r * (1.0 - l.sin()) * l.tan()
    }

    /// The link's side, as drawn on the plane through it square to its pins (x along it, z up):
    /// the slab with its rounded ends, the grooves under it, and the pin holes (or the snap's hole)
    /// as teardrops pointing up, so they print without supports.
    pub fn profile(&self, layer: f64) -> Vec<Piece> {
        let (p, r, l) = (self.pitch, self.r, self.lean);
        let f = self.foot();
        let mut bottom = vec![[-f, 0.0]];
        for &(x, d, w) in &self.grooves {
            bottom.extend([[x - w, 0.0], [x, d], [x + w, 0.0]]);
        }
        bottom.push([p + f, 0.0]);
        // Up the lean to where it touches barrel B, round its end and over the top, round barrel A
        // and down to its foot.
        let touch_b = [p + r * l.cos(), r - r * l.sin()];
        let touch_a = [-r * l.cos(), r - r * l.sin()];
        bottom.push(touch_b);
        // Over the top, and over the horns' side where they stand: they run across the whole width
        // here, and [`Link::horn_cut`] takes them away between the horns.
        let mut top = vec![[p, 2.0 * r]];
        top.extend(self.horn_side().unwrap_or_default());
        top.push([0.0, 2.0 * r]);
        let mut out = vec![
            Piece::Line(tidy(&bottom)),
            Piece::Arc { c: [p, r], a: [round(touch_b[0]), round(touch_b[1])], b: [p, round(2.0 * r)] },
            Piece::Line(tidy(&top)),
            Piece::Arc { c: [0.0, r], a: [0.0, round(2.0 * r)], b: [round(touch_a[0]), round(touch_a[1])] },
            Piece::Line(tidy(&[touch_a, [-f, 0.0]])),
        ];
        let hole = |d: f64, at: P| -> Vec<Piece> {
            let rr = d / 2.0;
            let tip = if rr < 2.5 { omicore::kit::Tip::Pointed } else { omicore::kit::Tip::Truncated };
            omicore::outline::moved(&omicore::kit::teardrop(rr, tip, layer / 2.0), Move::at(0.0, at))
        };
        match &self.hinge {
            Hinge::Pin { tight, loose, .. } => {
                out.extend(hole(*tight, [0.0, r]));
                out.extend(hole(*loose, [p, r]));
            }
            Hinge::Snap { hole: rh, turn, .. } => out.extend(snap_hole(*rh, *turn, [0.0, r])),
        }
        out
    }

    /// What is cut away above the bed, seen from above: room for the neighbours' knuckles (round
    /// pin A, the outer bands and the gaps; round pin B, the centre band and the gaps), and for a
    /// snap link the slots that free its outer knuckles and the lead-ins that spread them. Closed
    /// polygons that don't touch.
    pub fn cuts(&self) -> Vec<Vec<P>> {
        let (p, r, e, h) = (self.pitch, self.r, self.end, self.half());
        let c = self.centre();
        let inner = h - self.outer;
        let mut out = Vec::new();
        match &self.hinge {
            Hinge::Pin { .. } => {
                out.push(rect([-r - 1.0, c], [r + e, h + 1.0]));
                out.push(rect([-r - 1.0, -h - 1.0], [r + e, -c]));
                out.push(rect([p - r - e, -inner], [p + r + 1.0, inner]));
            }
            Hinge::Snap { reach, attach, .. } => {
                // Round pin A, the centre knuckle's corners chamfered 45° so the studs ride over them.
                let m = reach + 0.3;
                out.push(vec![[r + e, c], [r + e, h + 1.0], [-r - 1.0, h + 1.0], [-r - 1.0, c - m - 1.0], [-r + m, c]]);
                out.push(vec![[-r + m, -c], [-r - 1.0, -c + m + 1.0], [-r - 1.0, -h - 1.0], [r + e, -h - 1.0], [r + e, -c]]);
                // Round pin B and along the gaps back to the arms' roots.
                let root = r + e + attach;
                out.push(vec![[p + r + 1.0, -inner], [p + r + 1.0, inner], [root, inner], [root, c], [p - r - e, c], [p - r - e, -c], [root, -c], [root, -inner]]);
            }
        }
        out.iter().map(|poly| tidy(poly)).collect()
    }

    /// The cuts that chamfer the knuckles' faces where they meet the bed: each cut of
    /// [`Link::cuts`] grown by `ce`, to be cut `ce` up from the bed narrowing at 45° to the cut's
    /// own size, so a printer's elephant's foot does not close the gaps between neighbours.
    pub fn bevels(&self, ce: f64) -> Vec<Vec<P>> {
        self.cuts().iter().map(|poly| tidy(&grown(poly, ce))).collect()
    }

    /// The window's side, as drawn on the plane through the link: from barrel A, round its far side,
    /// to past the end of the centre band, the whole height, so the window opens through the link
    /// and dirt falls out of it. Barrel A stays round over its top, where the sprocket's pockets
    /// seat on it (a hair larger, so that no face is left tangent to its top), and below its
    /// middle it leans down to the bed as its foot does, so nothing in the window overhangs: its
    /// corner there stays inside the pocket's clearance.
    pub fn window_cut(&self) -> Vec<Piece> {
        let (p, r, e, l) = (self.pitch, self.r, self.end, self.lean);
        let big = r + 0.05;
        let x = p - r - e + 0.5;
        let high = round(r + big);
        // Where the barrel's side leans `l` from vertical, and where that face meets the bed.
        let touch = [round(big * l.cos()), round(r - big * l.sin())];
        let bed = round(touch[0] - touch[1] * l.tan());
        vec![
            Piece::Line(tidy(&[[0.0, high], [0.0, 2.0 * r + 1.0], [x, 2.0 * r + 1.0], [x, -1.0], [bed, -1.0], [bed, 0.0], touch])),
            Piece::Arc { c: [0.0, round(r)], a: touch, b: [0.0, high] },
        ]
    }

    /// How far barrel A's foot reaches into the window along the bed: where the window's side
    /// meets it ([`Link::window_cut`]).
    pub fn window_foot(&self) -> f64 {
        let (r, l) = (self.r, self.lean);
        let big = r + 0.05;
        big * l.cos() - (r - big * l.sin()) * l.tan()
    }

    /// Where a guide horn's front face is, along the link, at height `z` over the bed: from the
    /// outer band's start, until the face leaning `lean` from vertical through pin A passes it,
    /// so that a neighbour's horn misses it on the tightest wrap.
    fn horn_front(&self, z: f64, lean: f64) -> f64 {
        (self.r + self.end).max((z - self.r) * lean.tan())
    }

    /// Where its back face is: leaning as much through pin B.
    fn horn_back(&self, z: f64, lean: f64) -> f64 {
        self.pitch - (z - self.r) * lean.tan()
    }

    /// The guide horns' side, on the plane through the link, as the link's side runs over its top
    /// from pin B back to pin A: from the back face's foot on the inner face up to the top, along
    /// it and down the front face to its foot. The horns stand at the edges of the inner face, on
    /// the outer bands, from the bands' start to under pin B. None without horns.
    pub fn horn_side(&self) -> Option<Vec<P>> {
        let (_, height, lean) = self.horn?;
        let (r, e) = (self.r, self.end);
        let (z0, z1) = (2.0 * r, 2.0 * r + height);
        let mut pts = vec![[self.horn_back(z0, lean), z0], [self.horn_back(z1, lean), z1], [self.horn_front(z1, lean), z1]];
        // Where the front face starts to lean.
        let knee = r + (r + e) / lean.tan();
        if knee < z1 - 1e-9 && knee > z0 + 1e-9 {
            pts.push([r + e, knee]);
        }
        pts.push([self.horn_front(z0, lean), z0]);
        Some(tidy(&pts))
    }

    /// The horn's top, along the link: how long its flat top is.
    pub fn horn_top(&self) -> f64 {
        match self.horn {
            Some((_, height, lean)) => {
                let z1 = 2.0 * self.r + height;
                self.horn_back(z1, lean) - self.horn_front(z1, lean)
            }
            None => 0.0,
        }
    }

    /// How high the horn's flare rises up its inner face, from the link's inner face: its width
    /// across the track at the slopes' lean.
    pub fn flare_rise(&self) -> f64 {
        self.flare * self.lean.tan()
    }

    /// What is cut away of the horns' side ([`Link::horn_side`], which runs across the whole
    /// width) between the horns: seen along the link (y across the track, z up), from the inner
    /// face between the flares' feet, up the flares to the horns' inner faces and up them, past the
    /// horns' tops; cut from `x` along the link for `length`, past the horns' feet at both ends.
    /// None without horns.
    pub fn horn_cut(&self) -> Option<(f64, f64, Vec<P>)> {
        let (wide, height, lean) = self.horn?;
        let z0 = 2.0 * self.r;
        let (front, back) = (self.horn_front(z0, lean), self.horn_back(z0, lean));
        let y = self.half() - wide;
        let foot = y - self.flare;
        let (rise, top) = (z0 + self.flare_rise(), z0 + height + 1.0);
        let pts = if self.flare > 0.0 { vec![[-foot, z0], [foot, z0], [y, rise], [y, top], [-y, top], [-y, rise]] } else { vec![[-y, z0], [y, z0], [y, top], [-y, top]] };
        Some((front - 0.5, back - front + 1.0, tidy(&pts)))
    }

    /// How hard a push from the side at its top bends the horn at its weakest section, `flare`
    /// wide at its root: the most, over its height, of (h − z) / (L b²), for a section at `z` over
    /// the inner face L long along the link and b across the track (the horn and what is left of
    /// the flare there), h the horn's height. A section's stress is 6 F times it. None without horns.
    pub fn horn_bending(&self, flare: f64) -> Option<f64> {
        let (wide, height, lean) = self.horn?;
        let z0 = 2.0 * self.r;
        let rise = flare * self.lean.tan();
        let steps = 200;
        let mut worst: f64 = 0.0;
        for k in 0..steps {
            let z = height * f64::from(k) / f64::from(steps);
            let long = self.horn_back(z0 + z, lean) - self.horn_front(z0 + z, lean);
            let b = wide + if rise > 0.0 { (flare * (1.0 - z / rise)).max(0.0) } else { 0.0 };
            if long > 1e-9 {
                worst = worst.max((height - z) / (long * b * b));
            }
        }
        Some(worst)
    }

    /// The narrowest flare, to a tenth of a mm and at most `most` wide, with which the horn's root,
    /// bent across the layers at their share `share` of the strength along them, breaks no sooner
    /// than a plain horn whose [`Link::horn_bending`] is `plain` would bent along them: and how
    /// many times that horn's push it then takes. The widest when none is enough. None, or at
    /// least `least` (a printed line: a thinner one is a sliver that prints as nothing).
    pub fn flare_for(&self, share: f64, most: f64, plain: f64, least: f64) -> (f64, f64) {
        let times = |f: f64| self.horn_bending(f).map_or(0.0, |b| share * plain / b);
        let start = (least * 10.0 - 1e-9).ceil() / 10.0;
        if times(0.0) >= 1.0 || start > most + 1e-9 {
            return (0.0, times(0.0));
        }
        let mut f = start;
        while times(f) < 1.0 && f + 0.1 <= most + 1e-9 {
            f = ((f + 0.1) * 10.0).round() / 10.0;
        }
        (f, times(f))
    }

    /// A snap link's stud, as drawn on the plane through the link: a teardrop pointing down round
    /// pin B, so it prints standing out of the arm's face without support.
    pub fn stud(&self) -> Option<Vec<Piece>> {
        match self.hinge {
            Hinge::Snap { stud, .. } => Some(omicore::outline::moved(&omicore::kit::teardrop(stud / 2.0, omicore::kit::Tip::Pointed, 0.0), Move::at(PI, [self.pitch, self.r]))),
            Hinge::Pin { .. } => None,
        }
    }

    /// Where the link's flat faces lie on the bed, as rectangles that are surely flat and on the
    /// bed: the pads of the outer bands and of the centre band beside the window, between the
    /// grooves, less `ce` all round (the bevels on the knuckles' faces). For the print face.
    pub fn pads(&self, ce: f64) -> Vec<(P, P)> {
        let (p, r, e, f, h) = (self.pitch, self.r, self.end, self.foot(), self.half());
        let c = self.centre();
        // A snap link's centre knuckle has its corners chamfered back from its end.
        let start = match self.hinge {
            Hinge::Snap { reach, .. } => (-f).max(-r + reach + 0.4),
            Hinge::Pin { .. } => -f,
        };
        let mut bands: Vec<(f64, f64, f64, f64)> = vec![(r + e, p + f, h - self.outer, h)];
        if self.window / 2.0 < c {
            bands.push((start, p - r - e, self.window / 2.0, c));
        }
        let mut out = Vec::new();
        for (x0, x1, y0, y1) in bands {
            // Split along the link by the grooves.
            let mut edges = vec![x0];
            for &(x, _, w) in &self.grooves {
                if x + w > x0 && x - w < x1 {
                    edges.extend([x - w, x + w]);
                }
            }
            edges.push(x1);
            for pair in edges.chunks(2) {
                let (a, b) = (pair[0].max(x0) + ce, pair[1].min(x1) - ce);
                if b > a && y1 - y0 > 2.0 * ce {
                    out.push(([a, y0 + ce], [b, y1 - ce]));
                }
            }
        }
        out
    }

    /// Where the link's print face is marked, on its bed face: the middle of its largest pad, and
    /// how deep in its pad that is. None when no pad is [`omicore::kit::PRINT_FACE_MARGIN`] deep.
    pub fn print_point(&self, ce: f64) -> Option<(P, f64)> {
        self.pads(ce)
            .into_iter()
            .filter_map(|(a, b)| {
                let mid = (a[1] + b[1]) / 2.0;
                omicore::kit::print_point(&[polygon(&rect(a, b))], [a[0], mid], [b[0], mid])
            })
            .max_by(|x, y| x.1.total_cmp(&y.1))
    }
}

/// The hole a snap link's studs turn in, round `at`: a teardrop pointing up (for printing) on a
/// circle of radius `r`, with room below for the stud's own point, a teardrop pointing down, as the
/// stud turns from `turn.0` to `turn.1` (the next link's turn on the stud's: the stud turns the
/// other way in the hole).
pub fn snap_hole(r: f64, turn: (f64, f64), at: P) -> Vec<Piece> {
    let pt = |radius: f64, a: f64| -> P {
        let q = polar(radius, a);
        [round(at[0] + q[0]), round(at[1] + q[1])]
    };
    // The stud's point lies down (270°) on its own link; in this one it turns by −turn.
    let (a0, a1) = (-turn.1, -turn.0);
    let deg = |d: f64| d.to_radians();
    let tip = SQRT_2 * r;
    let roof = Piece::Line(vec![pt(r, deg(45.0)), [round(at[0]), round(at[1] + tip)], pt(r, deg(135.0))]);
    let left = Piece::Arc { c: at, a: pt(r, deg(135.0)), b: pt(r, deg(225.0) + a0) };
    let flank_l = Piece::Line(vec![pt(r, deg(225.0) + a0), pt(tip, deg(270.0) + a0)]);
    let point = Piece::Arc { c: at, a: pt(tip, deg(270.0) + a0), b: pt(tip, deg(270.0) + a1) };
    let flank_r = Piece::Line(vec![pt(tip, deg(270.0) + a1), pt(r, deg(315.0) + a1)]);
    let right = Piece::Arc { c: at, a: pt(r, deg(315.0) + a1), b: pt(r, deg(45.0)) };
    vec![roof, left, flank_l, point, flank_r, right]
}

/// The drive sprocket: `teeth` pockets on the pitch circle, each a circle of radius `seat` (the
/// barrel and its clearance), the teeth between them with roller-chain flanks, cut off at `tip`
/// from the axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sprocket {
    pub teeth: u32,
    pub pitch: f64,
    pub seat: f64,
    pub tip: f64,
}

/// Where two circles meet: the point of the circle about `c0` of radius `r0` that is also on the
/// circle about `c1` of radius `r1`, on the left of the line from `c0` to `c1` (`left`) or its right.
fn meet(c0: P, r0: f64, c1: P, r1: f64, left: bool) -> Option<P> {
    let (dx, dy) = (c1[0] - c0[0], c1[1] - c0[1]);
    let d = dx.hypot(dy);
    if d < 1e-12 || d > r0 + r1 || d < (r0 - r1).abs() {
        return None;
    }
    let a = (r0 * r0 - r1 * r1 + d * d) / (2.0 * d);
    let h = (r0 * r0 - a * a).max(0.0).sqrt();
    let (ux, uy) = (dx / d, dy / d);
    let base = [c0[0] + a * ux, c0[1] + a * uy];
    let s = if left { 1.0 } else { -1.0 };
    Some([base[0] - s * h * uy, base[1] + s * h * ux])
}

impl Sprocket {
    /// The pitch circle's radius: half of p / sin(180°/N).
    pub fn radius(&self) -> f64 {
        pitch_radius(self.pitch, self.teeth)
    }

    /// The root circle's radius: the pockets' bottoms.
    pub fn root(&self) -> f64 {
        self.radius() - self.seat
    }

    /// The angle from one pocket to the next, radians.
    pub fn step(&self) -> f64 {
        2.0 * PI / f64::from(self.teeth)
    }

    /// The radius of a tooth's flanks: each is an arc about the pocket beyond it.
    pub fn flank(&self) -> f64 {
        self.pitch - self.seat
    }

    /// How far from the axis a tooth's flanks would meet in a point, without the tip circle.
    pub fn point(&self) -> f64 {
        let half = self.step() / 2.0;
        let f = self.flank();
        self.radius() * half.cos() + (f * f - self.pitch * self.pitch / 4.0).max(0.0).sqrt()
    }

    /// The centre of pocket `k`, at k steps from +X.
    pub fn pocket(&self, k: u32) -> P {
        polar(self.radius(), f64::from(k) * self.step())
    }

    /// A tooth's thickness across the pitch circle: the chord between two pockets less both seats.
    pub fn thickness(&self) -> f64 {
        self.pitch - 2.0 * self.seat
    }

    /// Where tooth 0's flanks meet a circle of radius `rt`: the flank facing pocket 0 (an arc
    /// about pocket 1) and the one facing pocket 1 (about pocket 0).
    fn tip_points(&self, rt: f64) -> Option<(P, P)> {
        let (p0, p1) = (self.pocket(0), self.pocket(1));
        let f = self.flank();
        // The flank facing pocket 0 lies on the circle about pocket 1, on pocket 0's side of the
        // tooth: the meeting nearer +X.
        let q = meet([0.0, 0.0], rt, p1, f, false)?;
        let q2 = meet([0.0, 0.0], rt, p0, f, true)?;
        Some((q, q2))
    }

    /// The tooth's width across its tip, at the tip circle: 0 when its flanks meet inside it.
    pub fn land(&self) -> f64 {
        match self.tip_points(self.tip) {
            Some((q, q2)) if self.tip < self.point() => (q2[1].atan2(q2[0]) - q[1].atan2(q[0])).max(0.0) * self.tip,
            _ => 0.0,
        }
    }

    /// The tip radius whose land is `width`, at most `most`: found by halving.
    pub fn tip_for(&self, width: f64, most: f64) -> f64 {
        let mut s = *self;
        let (mut lo, mut hi) = (self.radius(), most.min(self.point()));
        s.tip = hi;
        if s.land() >= width {
            return hi;
        }
        for _ in 0..60 {
            let mid = (lo + hi) / 2.0;
            s.tip = mid;
            if s.land() >= width {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo
    }

    /// The sprocket's outline round its axis: for each tooth, its flank, its tip and its other
    /// flank, then the next pocket. Arcs throughout, which meet where they are tangent: the
    /// pockets and the flanks touch on the line between two pockets.
    pub fn outline(&self) -> Vec<Piece> {
        let n = self.teeth;
        let s = self.seat;
        let (q, q2) = self.tip_points(self.tip).unwrap_or(([self.tip, 0.0], [self.tip, 0.0]));
        let mut out = Vec::new();
        let r2 = |p: P| [round(p[0]), round(p[1])];
        for k in 0..n {
            let turn = Move::turn(f64::from(k) * self.step());
            let (p0, p1, p2) = (self.pocket(k), self.pocket(k + 1), self.pocket(k + 2));
            let towards = |from: P, to: P, by: f64| [from[0] + by * (to[0] - from[0]) / self.pitch, from[1] + by * (to[1] - from[1]) / self.pitch];
            // Where the flanks touch the pockets either side, on the lines between pockets.
            let t0 = towards(p0, p1, s);
            let t1 = towards(p1, p0, s);
            let next = towards(p1, p2, s);
            let (a, b) = (turn.point(q), turn.point(q2));
            out.push(Piece::Arc { c: r2(p1), a: r2(t0), b: r2(a) });
            out.push(Piece::Arc { c: [0.0, 0.0], a: r2(a), b: r2(b) });
            out.push(Piece::Arc { c: r2(p0), a: r2(b), b: r2(t1) });
            out.push(Piece::Arc { c: r2(p1), a: r2(next), b: r2(t1) });
        }
        out
    }
}

/// The loop the pins go round: a sprocket of `teeth` at the origin and an idler of its size `k`
/// pitches ahead, in the track's XZ plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loop {
    pub pitch: f64,
    pub teeth: u32,
    pub k: u32,
}

/// Which part of the loop a link lies on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Run {
    Bottom,
    Idler,
    Top,
    Sprocket,
}

impl Loop {
    pub fn radius(&self) -> f64 {
        pitch_radius(self.pitch, self.teeth)
    }

    /// From the sprocket's axis to the idler's.
    pub fn centre(&self) -> f64 {
        f64::from(self.k) * self.pitch
    }

    pub fn links(&self) -> u32 {
        link_count(self.teeth, self.k)
    }

    /// How long the track is round its pins: links × pitch.
    pub fn length(&self) -> f64 {
        f64::from(self.links()) * self.pitch
    }

    /// Every pin, (x, z), in order round the loop: from under the sprocket along the bottom run,
    /// round the idler, back along the top run and round the sprocket.
    pub fn pins(&self) -> Vec<P> {
        let (p, r, k, half) = (self.pitch, self.radius(), self.k, self.teeth / 2);
        let step = 2.0 * PI / f64::from(self.teeth);
        let c = self.centre();
        let mut out: Vec<P> = (0..=k).map(|i| [f64::from(i) * p, -r]).collect();
        out.extend((1..=half).map(|j| {
            let q = polar(r, -FRAC_PI_2 + f64::from(j) * step);
            [c + q[0], q[1]]
        }));
        out.extend((1..=k).map(|i| [c - f64::from(i) * p, r]));
        out.extend((1..half).map(|j| polar(r, FRAC_PI_2 + f64::from(j) * step)));
        // The top run's last pin lies on the sprocket's top: drop the rounding there.
        out.iter().map(|q| [round(q[0]), round(q[1])]).collect()
    }

    /// Where link `i` lies: from pin `i` to the next, its heading in the XZ plane (radians from +X
    /// towards +Z), and the run it is on.
    pub fn link(&self, i: u32) -> (P, f64, Run) {
        let pins = self.pins();
        let n = pins.len();
        let (a, b) = (pins[i as usize % n], pins[(i as usize + 1) % n]);
        let heading = (b[1] - a[1]).atan2(b[0] - a[0]);
        let half = self.teeth / 2;
        let run = if i < self.k {
            Run::Bottom
        } else if i < self.k + half {
            Run::Idler
        } else if i < 2 * self.k + half {
            Run::Top
        } else {
            Run::Sprocket
        };
        (a, heading, run)
    }
}

/// A wheel's half-section to revolve, (r, z): its rim `radius` and `width`, its rim's edges on the
/// bed and on top chamfered `rim` = (in from the rim, along the axis), its bore of radius `bore`
/// through, with its mouth on the bed chamfered by `ce`, and a seat for bearings from the top,
/// `seat` = (radius, depth), when it turns on bearings.
pub fn wheel_profile(radius: f64, width: f64, bore: f64, seat: Option<(f64, f64)>, ce: f64, rim: (f64, f64)) -> Vec<P> {
    let (cr, ca) = rim;
    let mut pts = vec![[bore + ce, 0.0], [radius - cr, 0.0], [radius, ca], [radius, width - ca], [radius - cr, width]];
    match seat {
        Some((sr, depth)) => pts.extend([[sr, width], [sr, width - depth], [bore, width - depth]]),
        None => pts.push([bore, width]),
    }
    pts.push([bore, ce]);
    tidy(&pts)
}

/// The tensioner plate, as it prints: its outline `wide` along X about the Y axis, from `below`
/// under X to `top` over it, its corners cut at 45° by half of `below`.
pub fn plate(wide: f64, below: f64, top: f64) -> Vec<P> {
    let (h, k) = (wide / 2.0, below / 2.0);
    tidy(&[[-h, -below + k], [-h + k, -below], [h - k, -below], [h, -below + k], [h, top - k], [h - k, top], [-h + k, top], [-h, top - k]])
}

/// A slot through a plate: `length` between the centres of its round ends, of radius `r`, along X
/// about `at`.
pub fn slot(at: P, length: f64, r: f64) -> Vec<Piece> {
    let (x0, x1, y) = (at[0] - length / 2.0, at[0] + length / 2.0, at[1]);
    let p = |x: f64, dy: f64| [round(x), round(y + dy)];
    vec![
        Piece::Line(vec![p(x0, -r), p(x1, -r)]),
        Piece::Arc { c: p(x1, 0.0), a: p(x1, -r), b: p(x1, r) },
        Piece::Line(vec![p(x1, r), p(x0, r)]),
        Piece::Arc { c: p(x0, 0.0), a: p(x0, r), b: p(x0, -r) },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use omicore::outline::{clearance, enclosed_area};

    fn near(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() < tol
    }

    #[test]
    fn the_pitch_diameter_is_the_research_notes_and_every_link_is_a_chord_of_it() {
        // 11 mm × 12 teeth: 42.5 across, the "about 42 mm" build; 20 teeth: 70.3, "about 69".
        assert!(near(2.0 * pitch_radius(11.0, 12), 42.5, 0.01));
        assert!(near(2.0 * pitch_radius(11.0, 20), 70.32, 0.01));
        // Each pocket is a pitch from the next: a link wraps the sprocket as a chord.
        for teeth in [8, 12, 13, 20, 30] {
            let s = Sprocket { teeth, pitch: 11.0, seat: 3.8, tip: 24.0 };
            let (a, b) = (s.pocket(3), s.pocket(4));
            assert!(near((b[0] - a[0]).hypot(b[1] - a[1]), 11.0, 1e-9), "{teeth}");
        }
    }

    #[test]
    fn a_track_takes_twice_its_run_and_the_sprockets_teeth_and_closes_round_its_pins() {
        // The RC notes' N + 2C/p: 12 teeth and 18 pitches each way, 48 links.
        assert_eq!(link_count(12, 18), 48);
        let l = Loop { pitch: 11.0, teeth: 12, k: 18 };
        assert_eq!((l.links(), l.centre()), (48, 198.0));
        let pins = l.pins();
        assert_eq!(pins.len(), 48);
        // Every link is a pitch long, the last one back to the first pin: the loop is closed.
        for i in 0..pins.len() {
            let (a, b) = (pins[i], pins[(i + 1) % pins.len()]);
            assert!(near((b[0] - a[0]).hypot(b[1] - a[1]), 11.0, 1e-5), "link {i}: {a:?} to {b:?}");
        }
        // The runs are level, a pitch radius under and over the axes; the idler's pins round it.
        let r = l.radius();
        assert!(pins[..19].iter().all(|p| near(p[1], -r, 1e-6)));
        assert!(pins[19..24].iter().all(|p| near((p[0] - 198.0).hypot(p[1]), r, 1e-5)));
        assert_eq!(pins[24], [198.0, round(r)]);
        // Headings: level along the bottom, half a step turned on each wheel, back along the top.
        let (_, h0, run0) = l.link(0);
        let (_, h18, run18) = l.link(18);
        let (_, h24, run24) = l.link(24);
        let (_, h47, run47) = l.link(47);
        assert_eq!((run0, run18, run24, run47), (Run::Bottom, Run::Idler, Run::Top, Run::Sprocket));
        assert!(near(h0, 0.0, 1e-6) && near(h18, PI / 12.0, 1e-6) && near(h24.abs(), PI, 1e-6) && near(h47, -PI / 12.0, 1e-6), "{h0} {h18} {h24} {h47}");
    }

    #[test]
    fn the_path_is_a_little_longer_than_the_links_because_chords_cut_the_arcs() {
        let l = Loop { pitch: 11.0, teeth: 12, k: 18 };
        let path = path_length(l.radius(), l.centre());
        // 2 × 198 + 2π × 21.25 = 529.5, against 48 × 11 = 528.
        assert!(near(path, 529.52, 0.01), "{path}");
        assert!(path > l.length() && path - l.length() < 0.01 * l.length());
        // The chords' share: a whole circle of 12 chords against its arc.
        let chords = 12.0 * 11.0;
        assert!(near(path - l.length(), 2.0 * PI * l.radius() - chords, 1e-9));
    }

    #[test]
    fn the_sprockets_teeth_seat_the_barrels_with_their_clearance_and_clear_them_as_they_roll_in() {
        // A 6.6 mm barrel (r 3.3) and the RC notes' 0.5 clearance: pockets of 3.8.
        let mut s = Sprocket { teeth: 12, pitch: 11.0, seat: 3.8, tip: 0.0 };
        s.tip = s.tip_for(1.0, s.radius() + 0.75 * 3.3);
        assert!(near(s.land(), 1.0, 1e-3) || s.tip == s.radius() + 0.75 * 3.3, "{}", s.land());
        assert!(near(s.thickness(), 3.4, 1e-9) && near(s.root(), 21.25 - 3.8, 0.01));
        let outline = s.outline();
        assert_eq!(outline.len(), 48);
        // The pockets' bottoms are the root circle: no point of the outline lies inside it, and the
        // barrel seated in a pocket is clear of the teeth by its clearance.
        let area = enclosed_area(&outline, 0.01);
        assert!(area > PI * s.root().powi(2) && area < PI * s.tip.powi(2), "{area}");
        for k in 0..12 {
            let c = s.pocket(k);
            let barrel = clearance(&outline, c);
            assert!(barrel < 0.0 && near(-barrel, 3.8, 1e-3), "pocket {k}: {barrel}");
        }
        // A barrel rolling into a pocket swings about the pin before it: every point of its path
        // is outside the sprocket by its clearance less a hair.
        let r = 3.3;
        let (p0, p1) = (s.pocket(0), s.pocket(1));
        for step in 0..=40 {
            let a = f64::from(step) / 40.0 * 0.6;
            let dir = [(p1[0] - p0[0]) / 11.0, (p1[1] - p0[1]) / 11.0];
            let (sa, ca) = a.sin_cos();
            let at = [p0[0] + 11.0 * (dir[0] * ca + dir[1] * sa), p0[1] + 11.0 * (-dir[0] * sa + dir[1] * ca)];
            assert!(-clearance(&outline, at) >= r - 1e-6, "rolling in by {a}: {at:?}");
        }
    }

    #[test]
    fn a_link_closes_round_its_barrels_and_its_cuts_leave_the_knuckles_interleaved() {
        let link = Link {
            pitch: 11.0,
            width: 40.0,
            r: 3.3,
            outer: 10.0,
            gap: 0.55,
            end: 0.55,
            window: 13.0,
            lean: PI / 4.0,
            grooves: vec![(5.5, 1.6, 0.92)],
            horn: Some((4.0, 5.0, (15.0f64 + 5.0).to_radians())),
            flare: 3.0,
            hinge: Hinge::Pin { pin: 1.75, tight: 1.9, loose: 2.3 },
        };
        // 45°: the feet reach 0.414 r either side of the pins.
        assert!(near(link.foot(), 3.3 * (SQRT_2 - 1.0), 1e-9));
        let side = link.profile(0.2);
        // The slab, less two holes and the groove: about 2r × p plus the ends' rounding, and the
        // horns' side over it, 5 tall and under a pitch long.
        let area = enclosed_area(&side, 0.01);
        assert!(area > 6.6 * 11.0 - 2.0 * 2.0 + 5.0 * 2.0 && area < 6.6 * 11.0 + PI * 3.3 * 3.3 + 5.0 * 11.0, "{area}");
        // The holes lie round the pins; the pins are a pitch apart, r over the bed.
        assert!(clearance(&side, [0.0, 3.3]) < 0.0 && clearance(&side, [11.0, 3.3]) < 0.0);
        assert!(clearance(&side, [5.5, 4.5]) > 0.5, "the plate over the groove");
        assert!(clearance(&side, [5.5, 0.8]) < 0.0 && clearance(&side, [4.4, 0.3]) > 0.0, "the groove opens 0.92 either side of its middle");
        // Cut from above: the neighbours' knuckles have room, and a band of the plate stays whole.
        let cuts = link.cuts();
        let inside = |p: P| cuts.iter().any(|c| clearance(&[polygon(c)], p) > 0.0);
        assert!(inside([0.0, 15.0]) && inside([0.0, -15.0]) && inside([11.0, 0.0]) && inside([11.0, 9.0]));
        assert!(!inside([0.0, 0.0]) && !inside([11.0, 15.0]) && !inside([5.5, 0.0]) && !inside([5.5, 15.0]));
        // The horn: its front face clear of the neighbour's barrel, its top 2 mm or so long; drawn on
        // the side over the top, from its back foot to its front foot.
        let horn = link.horn_side().unwrap();
        assert!(near(horn[horn.len() - 1][0], 3.85, 1e-6) && near(horn[0][1], 6.6, 1e-9) && link.horn_top() > 1.5 && link.horn_top() < 6.0, "{horn:?}");
        assert!(clearance(&side, [7.0, 9.0]) > 0.5 && clearance(&side, [7.0, 12.0]) < 0.0, "the side stands up over the top as the horn");
        // Between the horns the side is cut back to the inner face, leaving each horn its flare:
        // 3 mm across at 45°, from 13 mm out (16 less the flare) to the horn's face at 16.
        let (x, long, cut) = link.horn_cut().unwrap();
        assert!(x < 3.85 && x + long > horn[0][0], "{x} {long}");
        let cut = [polygon(&cut)];
        assert!(clearance(&cut, [0.0, 8.0]) > 1.0 && clearance(&cut, [14.0, 6.7]) < 0.0 && clearance(&cut, [12.5, 6.7]) > 0.0 && clearance(&cut, [15.5, 9.7]) > 0.0 && clearance(&cut, [17.0, 9.0]) < 0.0);
        // Bent from the side, the flared root takes more than the plain horn, and the more the
        // higher it rises: its weak section moves up the horn to the flare's top, where the moment
        // is less. Across PETG's layers (0.46) a flare of 3 mm, rising 3 of the horn's 5, is not
        // enough, and the narrowest enough is under 3.5.
        let times = |f: f64| 0.46 * link.horn_bending(0.0).unwrap() / link.horn_bending(f).unwrap();
        assert!(times(1.0) > 0.46 && times(1.0) < times(2.0) && times(2.0) < times(3.0) && times(3.0) < 1.0, "{} {}", times(1.0), times(3.0));
        let (f, t) = link.flare_for(0.46, 6.0, link.horn_bending(0.0).unwrap(), 0.42);
        assert!(f > 3.0 && f <= 3.5 && t >= 1.0, "{f} {t}");
        assert_eq!(link.flare_for(0.46, 0.5, link.horn_bending(0.0).unwrap(), 0.42).0, 0.5);
        // A horn a mm thicker needs less flare to take what the plain one did.
        let thicker = Link { horn: Some((5.0, 5.0, (15.0f64 + 5.0).to_radians())), ..link.clone() };
        assert!(thicker.flare_for(0.46, 6.0, link.horn_bending(0.0).unwrap(), 0.42).0 < f);
        // In the window barrel A leans down to the bed as its foot does: the window cut runs round
        // its top, and its corner on the bed stays inside a 0.5 mm pocket's clearance of the pin.
        let window = link.window_cut();
        assert!(clearance(&window, [5.0, 3.3]) > 0.0 && clearance(&window, [0.5, 6.0]) < 0.0 && clearance(&window, [0.3, 0.2]) < 0.0);
        let foot = link.window_foot();
        assert!(near(foot, 3.35 * 0.5f64.sqrt() - (3.3 - 3.35 * 0.5f64.sqrt()), 1e-9) && foot.hypot(3.3) < 3.3 + 0.5, "{foot}");
        assert!(clearance(&window, [foot + 0.05, 0.01]) > 0.0 && clearance(&window, [foot - 0.05, 0.01]) < 0.0);
        // The print face lies on a pad of the outer band, between the groove and the feet.
        let (at, depth) = link.print_point(0.4).unwrap();
        assert!(depth >= omicore::kit::PRINT_FACE_MARGIN && at[1] > 10.0 && !(4.5..6.5).contains(&at[0]), "{at:?} {depth}");
    }

    #[test]
    fn a_snap_links_hole_lets_its_neighbours_stud_turn_and_holds_it_along_the_track() {
        let r = 1.0;
        let hole = snap_hole(r, (-0.2, 0.6), [0.0, 0.0]);
        // Tight across: the stud's round sides touch the circle at 0° and 180°, and the roof's and
        // the flanks' lines are tangent to it.
        assert!(near(clearance(&hole, [0.0, 0.0]), r, 1e-5));
        // Room for the stud's point (√2 r down) as it turns back 0.2 and forward 0.6 rad.
        for a in [-0.6f64, -0.3, 0.0, 0.2] {
            let p = polar(SQRT_2 * r - 1e-3, -FRAC_PI_2 + a);
            assert!(clearance(&hole, p) > 0.0, "{a}: {p:?}");
        }
        // The roof's point, for printing, and nothing to the sides past the circle.
        assert!(clearance(&hole, [0.0, SQRT_2 * r - 1e-3]) > 0.0 && clearance(&hole, [1.05 * r, 0.0]) < 0.0);
    }

    #[test]
    fn a_grown_polygon_keeps_its_sides_parallel_and_moves_them_out() {
        let g = grown(&rect([0.0, 0.0], [4.0, 2.0]), 0.5);
        assert_eq!(g, vec![[-0.5, -0.5], [4.5, -0.5], [4.5, 2.5], [-0.5, 2.5]]);
        // A 45° corner stays 45°.
        let g = grown(&[[0.0, 0.0], [2.0, 0.0], [0.0, 2.0]], 0.1);
        assert!(near(g[1][0] - g[2][1], 0.0, 1e-9) && g[0][0] < 0.0);
        // Shrunk.
        assert_eq!(grown(&rect([0.0, 0.0], [4.0, 2.0]), -0.5), vec![[0.5, 0.5], [3.5, 0.5], [3.5, 1.5], [0.5, 1.5]]);
    }

    #[test]
    fn a_wheel_revolves_from_its_bore_out_and_takes_its_bearings_from_the_top() {
        let w = wheel_profile(15.0, 20.0, 2.5, Some((6.6, 10.0)), 0.4, (0.4, 0.4));
        assert_eq!(w.first(), Some(&[2.9, 0.0]));
        assert!(w.contains(&[6.6, 20.0]) && w.contains(&[6.6, 10.0]) && w.contains(&[2.5, 10.0]));
        assert!(enclosed_area(&[polygon(&w)], 0.01) > 12.0 * 20.0 - 4.1 * 10.0 - 1.0);
        // A plate and its slot.
        let p = plate(20.0, 5.0, 20.0);
        assert_eq!(p.len(), 8);
        let outline = [polygon(&p)];
        assert!(clearance(&outline, [0.0, 0.0]) > 4.9 && clearance(&outline, [0.0, 19.0]) > 0.9 && clearance(&outline, [10.5, 0.0]) < 0.0);
        let s = slot([20.0, 0.0], 10.0, 1.7);
        assert!(clearance(&s, [20.0, 0.0]) > 1.6 && clearance(&s, [26.8, 0.0]) < 0.0);
    }
}
