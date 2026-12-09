//! Brackets and mounts on the building-block grid (plan, section 6.2, `bracket`; the visual plan's
//! `bracket` card): angle brackets with 45° gussets, U channels, gusset plates, tube clamps, body
//! posts, shock towers, servo mounts sized from omicore's servo table, the steering's bellcrank
//! post and TPU bumpers. Their holes are the grid's (for its pins), clearance holes for a screw, a
//! screw's pilots or a diameter given, one pitch apart, each centre at least its radius and
//! 1.35 mm from an edge (the plan's rule). Plates are 3 mm at 1/10, at least 2 and by default
//! 1.5 × the screw their holes take.
//!
//! Each prints without supports on its widest flat face: an angle bracket or a tower on its lying
//! leg, its standing leg's holes teardrops (round under 3 mm), its inside corner filleted at
//! max(1, t/2) and its gussets leaning 45°; a channel on its base, opening upward; a gusset plate
//! and a bumper flat; a clamp, a post and the mounts standing on their bases.

use super::block::{beam_thickness, beam_width};
use super::shock::{self, Eye};
use super::steering::{build_post, build_servo, post_holes, servo_stem, POST_BOSS};
use super::{declare, extrude, mm, note, readme, reference_field, revolve, slab, Ctx, Hand, Op};
use crate::geometry::{round, V3};
use crate::grain;
use crate::grid::Grid;
use crate::hardware::{nut_pocket, pt_hole, Clearance, Material, Nut, NutEntry, Size};
use crate::kit::{flat_top_hex, hex_bridge, print_point, teardrop, Tip};
use crate::model::{Place, Run};
use crate::outline::{moved, polygon, Move, Piece, P};
use crate::parts::{circle, hull, pilot, rect};
use crate::schema::{choice, flag, int, num, opt, Entry, Opt, Params, When};
use crate::servo::{self, Servo};
use crate::sketch::Plane;
use crate::{Failure, Host};
use serde_json::{json, Value};
use std::f64::consts::FRAC_PI_2;

/// A hole's centre lies at least its radius and this much from an edge (the plan's rule).
pub const EDGE: f64 = 1.35;

/// The steering's bellcrank post's boss, as the steering command builds it.
const STEERING_BOSS: f64 = 8.0;

const KINDS: [Opt; 9] = [
    opt("angle", "Angle bracket").tip("An L of two legs of holes at 90°, a fillet inside and a 45° gusset at each end: it joins a plate to a wall").image("pictures/bracket-angle.png"),
    opt("channel", "U channel").tip("A base and two walls, holes through all three: it holds a beam on edge, or an eye on a pin across").image("pictures/bracket-channel.png"),
    opt("gusset", "Gusset plate").tip("A flat triangle of holes, two legs at 90°: it squares two beams in a plane").image("pictures/bracket-gusset.png"),
    opt("clamp", "Tube clamp").tip("A split ring holding a tube upright, on a tab of two holes, an M3 screw and nut across the split").image("pictures/bracket-clamp.png"),
    opt("post", "Body post").tip("A 6 mm post on a base of two holes, with holes across it for the body's clips").image("pictures/bracket-post.png"),
    opt("tower", "Shock tower").tip("A plate on a foot of holes, rows of M3 pilots along its top for the shocks' eyes or ball studs").image("pictures/bracket-tower.png"),
    opt("servo", "Servo mount").tip("A base of holes and two posts under a servo's ears, with pilots for the servo's own screws").image("pictures/bracket-servo.png"),
    opt("steering", "Steering post").tip("The steering's bellcrank post: a boss with an M3 pilot the bellcrank turns on, on a base of grid holes").image("pictures/bracket-steering.png"),
    opt("bumper", "Bumper").tip("A flat bar with round ends and two holes, printed in TPU: it gives when the car hits").image("pictures/bracket-bumper.png"),
];

const GRIDS: [Opt; 2] = [
    opt("omi", "Omi grid (10 mm at 1/10, scales)").tip("Holes 10 mm apart at 1/10, following the model's scale: the Omi blocks' grid"),
    opt("toy", "Toy grid (8 mm)").tip("Holes 8 mm apart at every scale, for building-block toys' pins"),
];

const FIXINGS: [Opt; 4] = [
    opt("grid", "Grid holes").tip("The grid's holes, 4.8 at 1/10 with the hole compensation, for the grid's pins"),
    opt("screw", "Screw holes").tip("Clearance holes for the screw you choose (ISO 273 medium), its nut on the far side"),
    opt("pilot", "Pilot holes").tip("Holes a machine screw cuts its own thread in, or a ball stud screws into"),
    opt("custom", "Custom holes").tip("Holes of the diameter you give, with the hole compensation"),
];

const SCREWS: [Opt; 4] = [
    opt("M2", "M2").tip("For 1/18 and smaller"),
    opt("M2.5", "M2.5").tip("For 1/14 to 1/16"),
    opt("M3", "M3").tip("The 1/10 car's screw"),
    opt("M4", "M4").tip("For 1/8 and larger"),
];

const SERVOS: [Opt; 2] = [
    opt("standard", "Standard (40 × 20)").tip("A 40.2 × 20.2 case, four ear holes 49.5 × 10 apart"),
    opt("micro", "Micro (9 g, SG90 class)").tip("A 23.1 × 11.9 case, an ear hole each end, 27.9 apart"),
];

pub fn entry() -> Entry {
    let kind = |k: &'static str| When::Is("kind", k);
    let fields = vec![
        choice("kind", "Bracket", "angle", &KINDS)
            .help("What to make: an angle bracket, a channel, a gusset plate, a tube clamp, a body post, a shock tower, a servo mount, the steering's post or a bumper")
            .link(readme::BRACKETS)
            .section("Bracket"),
        choice("grid", "Grid", "omi", &GRIDS).help("The grid its holes are on: the Omi grid follows the model's scale, the toy grid is 8 mm at every scale").link(readme::GRID),
        num("pitch", "Pitch (mm, 0 = the grid's)", 0.0, 0.0, 30.0).help("Between neighbouring holes, in mm: 10 at 1/10 on the Omi grid, as the blocks you pin it to").link(readme::GRID).when(When::NoneOf("grid", &["toy"])),
        choice("fixing", "Holes", "grid", &FIXINGS).help("The grid's holes for its pins, clearance holes for screws, pilots a screw cuts its thread in, or a diameter you give").link(readme::BRACKETS).when(When::NoneOf("kind", &["steering"])),
        choice("screw", "Screw", "M3", &SCREWS).help("The screw its holes are for: M3 on most of a 1/10 car").when(When::OneOf("fixing", &["screw", "pilot"])),
        num("hole", "Hole Ø (mm)", 4.0, 1.0, 12.0).help("The holes' diameter, in mm, before the hole compensation: 4 for a 4 mm rod").when(When::Is("fixing", "custom")),
        num("thickness", "Thickness (mm, 0 = from the scale)", 0.0, 0.0, 15.0)
            .help("Its plates, in mm: 3 at 1/10 and at least 1.5 × a screw its holes take (a tower's M3: 4.6), a bumper 6; from 2 to 15")
            .when(When::NoneOf("kind", &["steering"])),
        int("holes", "Holes", 3, 1, 20)
            .help("Holes one pitch apart: along an angle bracket's lying leg or a gusset's first leg, along a channel, across a tower; a bumper's length in pitches")
            .section("Holes")
            .when(When::NoneOf("kind", &["clamp", "post", "servo", "steering"])),
        int("holes_b", "Second leg's holes", 3, 1, 20)
            .help("Holes up an angle bracket's standing leg or along a gusset's second leg; a tower's rows of shock holes, down from its top")
            .when(When::NoneOf("kind", &["channel", "clamp", "post", "servo", "steering", "bumper"])),
        int("across", "Holes across", 1, 1, 10).help("How many holes wide an angle bracket is, along its bend").when(When::NoneOf("kind", &["channel", "gusset", "clamp", "post", "tower", "servo", "steering", "bumper"])),
        flag("gussets", "45° gussets", true).help("A 45° web at each end of an angle bracket or a tower, from leg to leg: much stiffer").when(When::NoneOf("kind", &["channel", "gusset", "clamp", "post", "servo", "steering", "bumper"])),
        num("height", "Height (mm, 0 = from the scale)", 0.0, 0.0, 200.0)
            .help("A channel's walls (a beam's width), a tower's plate (50 at 1/10), a body post (60 at 1/10) or the steering post's boss (8), in mm")
            .section("Sizes")
            .when(When::OneOf("kind", &["channel", "tower", "post", "steering"])),
        num("shock_diameter", "Shocks' Ø (mm, 0 = this scale's)", 0.0, 0.0, 80.0)
            .help("The widest the tower's shocks are across, their collar or their spring, in mm (a shock's reply gives it as widest_mm): the printed standoffs hold their axes half of it and a millimetre from the plate. 0: the shock made at the model's scale, 32 at 1/10")
            .when(kind("tower")),
        num("inside", "Inside (mm, 0 = a beam on edge)", 0.0, 0.0, 100.0)
            .help("Between a channel's walls, in mm, at least its base's holes and a printed line beside each. 0: a grid beam's thickness and the profile's sliding fit")
            .when(kind("channel")),
        num("tube", "Tube Ø (mm, 0 = from the scale)", 0.0, 0.0, 30.0).help("The tube the clamp holds, in mm: 8 at 1/10. Its bore takes the profile's snug fit").when(kind("clamp")),
        num("post_diameter", "Post Ø (mm, 0 = from the scale)", 0.0, 0.0, 20.0)
            .help("The body post, in mm: 6 at 1/10, what body clips and post kits take. It stands a millimetre clear of its base's holes, so 13 at most at 1/10")
            .when(kind("post")),
        choice("servo", "Servo", "standard", &SERVOS).help("The servo the mount holds, its case and ears from the makers' drawings").link(readme::BRACKETS).when(kind("servo")),
        reference_field("Adds the servo where it sits, as a body of its own: a reference, not printed").section("Options").when(kind("servo")),
    ];
    declare("bracket", "Bracket", "Bracket", fields)
}

/// The holes a bracket's fixing makes, as drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Holes {
    /// After the hole compensation.
    pub diameter: f64,
    /// The screw of screw and pilot holes.
    pub screw: Option<Size>,
}

/// An angle bracket or a tower: lying on its leg along −Y from the bend, the other leg standing
/// at y ∈ [0, t] from the lying leg's top, along X across.
#[derive(Clone, Debug, PartialEq)]
pub struct L {
    pub width: f64,
    /// The lying leg's holes (x, y), its length from the standing leg's inside face.
    pub lying: Vec<P>,
    pub lying_len: f64,
    /// The standing leg's height above the lying leg's top, its holes (x, z) and their size.
    pub standing: f64,
    pub upright: Vec<P>,
    pub upright_d: f64,
    /// Each gusset's thickness and its legs: along the lying leg, and (`gusset_up`) up the
    /// standing one, as far as sizing the standing leg across its layers needs ([`leg_times`]),
    /// which is `times`; its lever, the top standing holes over the lying leg.
    pub gusset: Option<(f64, f64)>,
    pub gusset_up: f64,
    pub times: f64,
    pub lever: f64,
    /// A tower's standoffs for its shocks' eyes.
    pub standoff: Option<Standoff>,
    /// A tower printed on its end, as it is when the printer takes it so ([`build_tower`]).
    pub on_end: bool,
}

/// How far a tower's shocks clear its plate.
const SHOCK_CLEARANCE: f64 = 1.0;

/// The washer between a shock's eye and what it is screwed to.
const WASHER: f64 = 0.5;

/// A tower's standoff: a printed sleeve on a pilot, an M3 screw through a shock's eye, a washer and
/// it into the pilot, holding the shock's axis clear of the plate.
#[derive(Clone, Debug, PartialEq)]
pub struct Standoff {
    /// Its length, its outside radius and its bore as drawn.
    pub length: f64,
    pub outside: f64,
    pub bore: f64,
    /// The shocks' widest diameter it clears, and how far it holds their axes from the plate.
    pub clears: f64,
    pub axis: f64,
}

/// A channel along X: its holes' x, the room between its walls, their height and how high their
/// holes are, all above the base's top.
#[derive(Clone, Debug, PartialEq)]
pub struct Channel {
    pub width: f64,
    pub xs: Vec<f64>,
    pub inside: f64,
    pub height: f64,
    pub level: f64,
}

/// A tube clamp: its ring about the origin, the tab's holes behind it (−Y), the split and the
/// ears with the screw across them in front (+Y).
#[derive(Clone, Debug, PartialEq)]
pub struct Clamp {
    pub tube: f64,
    pub bore: f64,
    pub ring: f64,
    pub height: f64,
    pub tab: Vec<P>,
    pub slot: f64,
    /// The screw's hole as drawn and its axis's (y, z).
    pub screw: f64,
    pub at: P,
    /// The ears' half-width along X and how far they reach along +Y.
    pub ears: [f64; 2],
    /// The nut's pocket across flats as drawn, and its depth.
    pub nut: f64,
    pub nut_depth: f64,
}

/// A body post on a bar of two holes a pitch either side.
#[derive(Clone, Debug, PartialEq)]
pub struct Post {
    pub diameter: f64,
    pub height: f64,
    /// The bar's half-width, the 45° foot's reach and the clips' holes (their size, their z).
    pub bar: f64,
    pub foot: f64,
    pub clip: f64,
    pub clips: Vec<f64>,
    /// How wide it is up its lower part: (height over the base, diameter) from its root, `root`
    /// across, narrowing to the post's diameter `taper` up it ([`post_flare`]); and what it then
    /// carries ([`post_times`]), pushed at its top clip's hole, `lever` up.
    pub flare: Vec<P>,
    pub root: f64,
    pub taper: f64,
    pub lever: f64,
    pub times: f64,
}

/// A post's diameter `z` over its base on `flare` (`d` above it).
pub fn flared(flare: &[P], d: f64, z: f64) -> f64 {
    match flare.iter().position(|q| q[0] >= z) {
        None => d,
        Some(0) => flare[0][1],
        Some(i) => {
            let ([z0, d0], [z1, d1]) = (flare[i - 1], flare[i]);
            d0 + (d1 - d0) * (z - z0) / (z1 - z0).max(1e-12)
        }
    }
    .max(d)
}

/// How wide a body post `d` across must be up its height for its every section to carry across
/// its layers what the plain post carries along them (see [`post_times`]), no wider than `widest`,
/// never widening upward: knots every [`FLARE_STEP`] over the base, each as wide as the post must be
/// anywhere above the knot before it, so the straight lines between them hold everything above
/// their lower ends; ending where it is the post; then their upper hull.
pub fn post_flare(d: f64, widest: f64, lever: f64, share: f64, holes: &[f64], c: f64) -> Vec<P> {
    let ratio = |z: f64, across: f64| {
        let strip = if holes.iter().any(|&h| {
            let (low, high) = hole_band(h, c / 2.0);
            (low..=high).contains(&z)
        }) {
            c / 2.0
        } else {
            0.0
        };
        share * holed_modulus(across / 2.0, strip) / holed_modulus(d / 2.0, 0.0) * lever / (lever - z)
    };
    // The least diameter each height takes, every tenth of a millimetre.
    let n = (lever * 10.0).ceil() as usize;
    let need: Vec<f64> = (0..n)
        .map(|i| {
            let z = f64::from(i as u32) / 10.0;
            if ratio(z, d) >= 1.0 {
                return d;
            }
            if ratio(z, widest) < 1.0 {
                return widest;
            }
            let (mut lo, mut hi) = (d, widest);
            for _ in 0..30 {
                let mid = (lo + hi) / 2.0;
                if ratio(z, mid) >= 1.0 {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            hi
        })
        .collect();
    // Never widening upward: the most anything above takes.
    let mut above = vec![d; n + 1];
    for i in (0..n).rev() {
        above[i] = above[i + 1].max(need[i]);
    }
    let at = |z: f64| above[((z * 10.0).floor() as usize).min(n)];
    let up = |x: f64| (x * 100.0).ceil() / 100.0;
    let mut flare = vec![[0.0, up(at(0.0))]];
    let mut z = 0.0;
    while z < lever && at(z) > d + 1e-9 {
        let next = z + FLARE_STEP;
        flare.push([next.min(lever), up(at(z))]);
        z = next;
    }
    if flare.len() == 1 {
        return Vec::new();
    }
    // Then the post, a step on. The knots' upper hull, every line over them: a smooth flare, no
    // narrower anywhere than the knots' lines (each line of the hull stands on or over them).
    flare.push([(z + FLARE_STEP).min(lever), d]);
    let mut hull: Vec<P> = Vec::new();
    for q in flare {
        while hull.len() >= 2 {
            let (a, b) = (hull[hull.len() - 2], hull[hull.len() - 1]);
            // b on or under the line from a to q: it goes.
            if (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]) >= -1e-12 {
                hull.pop();
            } else {
                break;
            }
        }
        hull.push(q);
    }
    hull
}

/// The flare's knots apart (mm, chosen: a smooth flare in a few lines).
const FLARE_STEP: f64 = 2.0;

/// What a body post `d` across carries across its layers, as wide as `flare` up its lower part,
/// its clips' holes `c` across through it along Y at `holes` (their centres' heights), as a share
/// of what the plain post carries along them, both pushed `lever` over the base: the least over
/// its height. At a height z, s · Z(z) / Z(plain root) · lever / (lever − z),
/// Z the least section modulus of the post's round section there less the hole's strip across it
/// ([`holed_modulus`]), the plain post's root a whole circle d across.
pub fn post_times(d: f64, flare: &[P], lever: f64, share: f64, holes: &[f64], c: f64) -> f64 {
    const STEPS: u32 = 400;
    let across = |z: f64| flared(flare, d, z);
    let plain = holed_modulus(d / 2.0, 0.0);
    let at = |z: f64, strip: f64| share * holed_modulus(across(z) / 2.0, strip) / plain * lever / (lever - z);
    let mut least = (0..STEPS).map(|i| at(lever * f64::from(i) / f64::from(STEPS), 0.0)).fold(f64::INFINITY, f64::min);
    // Across each hole, its strip as wide as the hole at its widest all the way up it.
    for &h in holes {
        let (low, high) = hole_band(h, c / 2.0);
        for k in 0..=16 {
            let z = low + (high - low) * f64::from(k) / 16.0;
            if z < lever - 1e-9 {
                least = least.min(at(z, c / 2.0));
            }
        }
    }
    least
}

/// The heights a hole of radius `r` centred at `c`, drawn by `level` (round, or a teardrop pointing
/// up whose tip stands √2 r over its centre), takes out of a part: counted as wide as it is at its
/// centre all the way up, which it is nowhere else.
pub fn hole_band(c: f64, r: f64) -> (f64, f64) {
    (c - r, c + r * std::f64::consts::SQRT_2)
}

/// The least section modulus of a round section `radius` across with a strip `half` either side
/// of its middle taken out along Y (a hole through it), bent either way: about X, the strip at
/// its furthest fibres, its furthest fibre then √(r² − a²) out; about Y, the strip on its neutral
/// axis. By Simpson's rule over the strip.
pub fn holed_modulus(radius: f64, half: f64) -> f64 {
    let full = std::f64::consts::PI * radius.powi(4) / 4.0;
    let a = half.min(radius);
    if a <= 0.0 {
        return full / radius;
    }
    let simpson = |f: &dyn Fn(f64) -> f64| {
        const N: u32 = 64;
        let h = 2.0 * a / f64::from(N);
        (0..=N)
            .map(|i| {
                let x = -a + h * f64::from(i);
                let w = if i == 0 || i == N { 1.0 } else if i % 2 == 1 { 4.0 } else { 2.0 };
                w * f(x)
            })
            .sum::<f64>()
            * h
            / 3.0
    };
    let chord = |x: f64| (radius * radius - x * x).max(0.0).sqrt();
    let about_x = (full - simpson(&|x| 2.0 / 3.0 * chord(x).powi(3))) / (radius * radius - a * a).max(1e-12).sqrt();
    let about_y = (full - simpson(&|x| 2.0 * chord(x) * x * x)) / radius;
    about_x.min(about_y)
}

/// A servo mount: its case centred on the origin between two posts.
#[derive(Clone, Debug, PartialEq)]
pub struct Mount {
    pub servo: Servo,
    /// The posts' inside faces and outside ends (x), the base's half-sizes and holes.
    pub inner: f64,
    pub outer: f64,
    pub half: [f64; 2],
    pub holes: Vec<P>,
    /// The ear screws' pilots and how deep they go.
    pub pilot: f64,
    pub depth: f64,
    /// Each post's gusset on its outer face, over the base: how far out it reaches at the base
    /// and how far up the post; and what the post then carries ([`post_gusset_times`]).
    pub gusset: [f64; 2],
    pub times: f64,
}

/// What a servo mount's post `thick` along X (from its inner face) by `width` along Y carries
/// across its layers, with a gusset on its outer face reaching `out` at the base and nothing `up`
/// higher, as wide as the post, and the ear screws' pilots `pilot` across at `pilots` (from the
/// inner face's middle) down to `from` over the base, as a share of what the plain post carries
/// along them, both pushed at its top, the servo's ears, `lever` over the base: the least over its
/// height. At a height z the section is thick + out (1 − z / up) by the width, less the pilots there,
/// bent by the push times (lever − z) either way: s · Z(z) / Z(plain) · lever / (lever − z), Z the
/// section's modulus about the axis it bends about, I over its furthest fibre, against the plain
/// post's about the same axis. With no pilots that is k² pushed along X and k along Y, k the
/// thickness over the plain post's.
#[allow(clippy::too_many_arguments)]
pub fn post_gusset_times(thick: f64, width: f64, out: f64, up: f64, lever: f64, share: f64, pilots: &[P], pilot: f64, from: f64) -> f64 {
    const STEPS: u32 = 400;
    let w = width / 2.0;
    let modulus = |deep: f64, holes: &[P]| {
        let r = pilot / 2.0;
        let hole = std::f64::consts::PI * r * r;
        let area = deep * width - hole * holes.len() as f64;
        let xc = (deep * width * deep / 2.0 - holes.iter().map(|q| hole * q[0]).sum::<f64>()) / area;
        let ixx = deep * width.powi(3) / 12.0 - holes.iter().map(|q| hole * r * r / 4.0 + hole * q[1] * q[1]).sum::<f64>();
        let iyy = width * deep.powi(3) / 12.0 + deep * width * (deep / 2.0 - xc).powi(2) - holes.iter().map(|q| hole * r * r / 4.0 + hole * (q[0] - xc).powi(2)).sum::<f64>();
        [ixx / w, iyy / xc.max(deep - xc)]
    };
    let plain = modulus(thick, &[]);
    let at = |z: f64| {
        let deep = thick + out * (1.0 - z / up.max(1e-9)).max(0.0);
        let [zx, zy] = modulus(deep, if z >= from { pilots } else { &[] });
        share * (zx / plain[0]).min(zy / plain[1]) * lever / (lever - z)
    };
    (0..STEPS).map(|i| lever * f64::from(i) / f64::from(STEPS)).chain([from]).filter(|&z| z < lever - 1e-9).map(at).fold(f64::INFINITY, f64::min)
}

/// What each kind is, worked out.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    L(L),
    Channel(Channel),
    Gusset { legs: [u32; 2], centres: Vec<P> },
    Clamp(Clamp),
    Post(Post),
    Servo(Mount),
    Steering { boss: f64 },
    Bumper { length: f64, radius: f64 },
}

/// What the form asks for, worked out.
#[derive(Clone, Debug)]
pub struct Plan {
    pub kind: String,
    pub grid: Grid,
    pub grid_name: String,
    pub fixing: String,
    pub holes: Holes,
    pub thickness: f64,
    /// How far a hole's centre lies from an edge: half a pitch, or r + 1.35 when that is more.
    pub edge: f64,
    /// An angle bracket's or a tower's inside fillet: max(1, t/2).
    pub fillet: f64,
    pub shape: Shape,
}

pub fn plan(p: &Params, ctx: &Ctx) -> Result<Plan, Failure> {
    let pr = &ctx.printer;
    let kind = p.choice("kind").to_string();
    let grid_name = p.choice("grid").to_string();
    let grid = if grid_name == "toy" {
        Grid::TOY
    } else {
        let g = Grid::omi(ctx.scale);
        Grid { pitch: if p.num("pitch") > 0.0 { p.num("pitch") } else { g.pitch }, hole: g.hole }
    };
    if grid.pitch < 5.0 - 1e-9 {
        return Err(Failure::Input("pitch", format!("is {} mm: the grid's pitch is 5 mm or more", mm(grid.pitch))));
    }
    // The steering's post is the steering's own: the grid's holes.
    let fixing = if kind == "steering" { "grid" } else { p.choice("fixing") };
    let screw = Size::from_name(p.choice("screw")).unwrap_or(Size::M3);
    let holes = match fixing {
        "screw" => Holes { diameter: ctx.hole(screw.clearance(Clearance::Medium)), screw: Some(screw) },
        "pilot" => Holes { diameter: pilot(screw, pr.hole_comp), screw: Some(screw) },
        "custom" => Holes { diameter: ctx.hole(p.num("hole")), screw: None },
        _ => Holes { diameter: grid.drawn(pr.hole_comp), screw: None },
    };
    // Two lines of wall between neighbouring holes.
    if holes.diameter + 2.0 * pr.min_wall() > grid.pitch + 1e-9 {
        let field = match fixing {
            "screw" | "pilot" => "screw",
            "custom" => "hole",
            _ => "pitch",
        };
        return Err(Failure::Input(field, format!("makes {} mm holes, too large {} mm apart: two lines of wall between them", mm(holes.diameter), mm(grid.pitch))));
    }
    let given = p.num("thickness");
    // A screw's plate is 1.5 × the screw at least, a tower's for the shocks' M3 screws.
    let least = match (kind.as_str(), holes.screw) {
        ("tower", s) => 1.5 * s.map_or(3.0, |s| s.diameter().max(3.0)),
        (_, Some(s)) => 1.5 * s.diameter(),
        _ => 0.0,
    };
    let thickness = ctx.layers(match kind.as_str() {
        "steering" => 3.0,
        _ if given > 0.0 => given,
        "bumper" => ctx.scale.size(6.0, 3.0, 0.5),
        _ => ctx.scale.size(3.0, 2.0, 0.5).max(least),
    });
    if thickness < 2.0 - 1e-9 {
        return Err(Failure::Input("thickness", format!("is {} mm: a bracket's plates are 2 mm or more", mm(thickness))));
    }
    let r = holes.diameter / 2.0;
    let edge = (grid.pitch / 2.0).max(r + EDGE);
    let fillet = (thickness / 2.0).max(1.0);
    let (count, count_b, across) = (p.int("holes"), p.int("holes_b"), p.int("across"));
    let usable = pr.usable();
    let bed = usable[0].min(usable[1]);
    let too_long = |field: &'static str, what: &str, size: f64| Err(Failure::Input(field, format!("makes {what} {} mm, more than the bed takes, {} mm", mm(size), mm(bed))));
    let shape = match kind.as_str() {
        "angle" | "tower" => {
            let height = if kind == "tower" { tower_height(p, ctx, &grid, thickness, fillet, count_b) } else { 0.0 };
            let mut l = l_of(&kind, &grid, &holes, thickness, edge, fillet, p.flag("gussets"), [count, count_b, across], height, ctx)?;
            if kind == "tower" {
                l.standoff = standoff_of(p, ctx)?;
                // On its end, as tall as it is wide, its L on the bed; lying, as an angle bracket,
                // on a printer too short for that.
                l.on_end = l.width <= usable[2] && l.standing + thickness <= usable[0].max(usable[1]) && l.lying_len + thickness <= bed;
            }
            if !l.on_end && l.width > bed {
                return too_long(if kind == "tower" { "holes" } else { "across" }, "it", l.width);
            }
            if !l.on_end && l.lying_len + thickness > bed {
                return too_long("holes", "its lying leg", l.lying_len + thickness);
            }
            if !l.on_end && l.standing + thickness > usable[2] {
                return Err(Failure::Input(if kind == "tower" { "height" } else { "holes_b" }, format!("makes it {} mm tall, more than the printer takes", mm(l.standing + thickness))));
            }
            Shape::L(l)
        }
        "channel" => {
            let ch = channel_of(p, ctx, &grid, grid_name == "toy", &holes, edge, count)?;
            if ch.width > bed {
                return too_long("holes", "it", ch.width);
            }
            Shape::Channel(ch)
        }
        "gusset" => {
            for (field, n) in [("holes", count), ("holes_b", count_b)] {
                if n < 2 {
                    return Err(Failure::Input(field, format!("is {n}: each of a gusset's legs has a hole besides the corner's")));
                }
            }
            let (a, b) = (f64::from(count - 1), f64::from(count_b - 1));
            if a.max(b) * grid.pitch + 2.0 * edge > bed {
                return too_long(if a >= b { "holes" } else { "holes_b" }, "a leg", a.max(b) * grid.pitch + 2.0 * edge);
            }
            // The grid's holes inside the triangle of its legs, the hypotenuse's too.
            let centres = (0..count).flat_map(|k| (0..count_b).map(move |j| (k, j))).filter(|&(k, j)| f64::from(k) / a + f64::from(j) / b <= 1.0 + 1e-9).map(|(k, j)| [f64::from(k) * grid.pitch, f64::from(j) * grid.pitch]).collect();
            Shape::Gusset { legs: [count, count_b], centres }
        }
        "clamp" => Shape::Clamp(clamp_of(p, ctx, &grid, edge)),
        "post" => Shape::Post(post_of(p, ctx, &grid, &holes, edge, thickness)?),
        "servo" => Shape::Servo(mount_of(servo::servo(p.choice("servo")).unwrap_or(servo::SERVOS[1]), ctx, &grid, &holes, edge)?),
        "steering" => Shape::Steering { boss: if p.num("height") > 0.0 { p.num("height") } else { STEERING_BOSS } },
        _ => {
            let length = f64::from(count.max(3)) * grid.pitch;
            if length > bed {
                return too_long("holes", "it", length);
            }
            Shape::Bumper { length, radius: edge.max(grid.pitch) }
        }
    };
    Ok(Plan { kind, grid, grid_name, fixing: fixing.to_string(), holes, thickness, edge, fillet, shape })
}

/// A row's distance from the other leg's inside face, with holes of radius `r` and centres
/// `edge` from an edge: clear of the fillet.
fn first_row(r: f64, edge: f64, fillet: f64) -> f64 {
    edge.max(r + fillet + 0.3)
}

/// The shocks' holes in a tower: M3 pilots, as the arms' shock holes.
fn shock_pilot(ctx: &Ctx) -> f64 {
    pilot(Size::M3, ctx.printer.hole_comp)
}

/// A tower's height: as given, or 50 at 1/10 and tall enough for its rows of shock holes.
fn tower_height(p: &Params, ctx: &Ctx, grid: &Grid, t: f64, fillet: f64, rows: u32) -> f64 {
    if p.num("height") > 0.0 {
        return p.num("height");
    }
    let d = shock_pilot(ctx);
    let e = (grid.pitch / 2.0).max(d / 2.0 + EDGE);
    let needed = t + first_row(d / 2.0, e, fillet) + f64::from(rows.max(1) - 1) * grid.pitch + e;
    ctx.scale.size(50.0, 15.0, 1.0).max(needed.ceil())
}

#[allow(clippy::too_many_arguments)]
fn l_of(kind: &str, grid: &Grid, holes: &Holes, t: f64, edge: f64, fillet: f64, gussets: bool, counts: [u32; 3], height: f64, ctx: &Ctx) -> Result<L, Failure> {
    let p = grid.pitch;
    let r = holes.diameter / 2.0;
    let d0 = first_row(r, edge, fillet);
    let tower = kind == "tower";
    let (n_x, n_lying) = if tower { (counts[0], 1) } else { (counts[2], counts[0]) };
    let xs = grid.row(n_x as usize);
    let lying: Vec<P> = (0..n_lying).flat_map(|k| xs.iter().map(move |&x| [x, -(d0 + f64::from(k) * p)])).collect();
    let lying_len = d0 + f64::from(n_lying - 1) * p + edge;
    let rows = counts[1];
    let (standing, upright, upright_d, margin): (f64, Vec<P>, f64, f64) = if tower {
        let d = shock_pilot(ctx);
        let e = (p / 2.0).max(d / 2.0 + EDGE);
        let lowest = height - e - f64::from(rows - 1) * p;
        if lowest < t + first_row(d / 2.0, e, fillet) - 1e-9 {
            return Err(Failure::Input("holes_b", format!("puts {rows} rows of shock holes {} mm apart on a {} mm tower: fewer rows, or a taller tower", mm(p), mm(height))));
        }
        let upright = (0..rows).flat_map(|k| xs.iter().map(move |&x| [x, height - e - f64::from(k) * p])).collect();
        (height - t, upright, d, edge.max(e))
    } else {
        let upright = (0..rows).flat_map(|k| xs.iter().map(move |&x| [x, t + d0 + f64::from(k) * p])).collect();
        (d0 + f64::from(rows - 1) * p + edge, upright, holes.diameter, edge)
    };
    let gusset = gussets.then(|| (t, 0.8 * lying_len.min(standing)));
    let width = f64::from(n_x - 1) * p + 2.0 * (margin + gusset.map_or(0.0, |g| g.0));
    // An angle bracket's gussets reach up its standing leg as far as sizing it across its layers
    // needs, at 45° where that is enough, to its top at most (a tower's are its own).
    let share = grain::across(&ctx.printer.material).map_or(1.0, |a| a.0);
    let lever = upright.iter().map(|q| q[1] - t).fold(0.0, f64::max).max(1.0);
    // The standing holes' rows: each row's height over the lying leg, the holes' radius, and the
    // width of the leg they take.
    let mut rows: Vec<(f64, f64, f64)> = Vec::new();
    for q in &upright {
        match rows.iter_mut().find(|row| (row.0 - (q[1] - t)).abs() < 1e-6) {
            Some(row) => row.2 += upright_d,
            None => rows.push((q[1] - t, upright_d / 2.0, upright_d)),
        }
    }
    let (gusset_up, times) = match gusset {
        Some((gw, run)) if !tower => {
            let times = |up: f64| leg_times(width, t, gw, run, up, lever, share, &rows);
            let up = if times(run) >= 1.0 || times(standing) < 1.0 {
                if times(run) >= 1.0 { run } else { standing }
            } else {
                let (mut lo, mut hi) = (run, standing);
                for _ in 0..40 {
                    let mid = (lo + hi) / 2.0;
                    if times(mid) >= 1.0 {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                ((hi * 10.0).ceil() / 10.0).min(standing)
            };
            (up, times(up))
        }
        Some((_, run)) => (run, share),
        None => (0.0, share),
    };
    Ok(L { width, lying, lying_len, standing, upright, upright_d, gusset, gusset_up, times, lever, standoff: None, on_end: false })
}

/// What an angle bracket's standing leg, `width` by `t`, carries across its layers, with a gusset
/// `gw` thick at each end reaching `run` along the lying leg and `up` the standing one, as a share
/// of what the plain leg carries along them, both pushed `lever` over the lying leg: the least over
/// its height. At a height z the section is the leg, less its holes in a row there (`rows`: each
/// row's centre, its holes' radius and how much of the leg's width they take, counted over their
/// [`hole_band`]), and the two gussets' webs (as deep as the gussets reach there, the fillet left
/// out), bent by the push times (lever − z); a section bends as its least section modulus, I over
/// its furthest fibre, so s · Z(z) / Z(plain root) · lever / (lever − z).
#[allow(clippy::too_many_arguments)]
pub fn leg_times(width: f64, t: f64, gw: f64, run: f64, up: f64, lever: f64, share: f64, rows: &[(f64, f64, f64)]) -> f64 {
    const STEPS: u32 = 400;
    let modulus = |width: f64, depth: f64| {
        let (a1, y1) = (width * t, t / 2.0);
        let (a2, y2) = (2.0 * gw * depth, -depth / 2.0);
        let y = (a1 * y1 + a2 * y2) / (a1 + a2);
        let i = width * t.powi(3) / 12.0 + a1 * (y1 - y).powi(2) + 2.0 * gw * depth.powi(3) / 12.0 + a2 * (y2 - y).powi(2);
        i / (t - y).max(y + depth)
    };
    let plain = modulus(width, 0.0);
    let at = |z: f64| {
        let depth = if up > 0.0 { run * (1.0 - z / up).max(0.0) } else { 0.0 };
        let taken = rows
            .iter()
            .filter(|&&(c, r, _)| {
                let (low, high) = hole_band(c, r);
                (low..=high).contains(&z)
            })
            .map(|row| row.2)
            .fold(0.0, f64::max);
        share * modulus(width - taken, depth) / plain * lever / (lever - z)
    };
    let bands = rows.iter().flat_map(|&(c, r, _)| {
        let (low, high) = hole_band(c, r);
        (0..=16).map(move |k| low + (high - low) * f64::from(k) / 16.0)
    });
    (0..STEPS).map(|i| lever * f64::from(i) / f64::from(STEPS)).chain(bands).filter(|&z| z < lever - 1e-9).map(at).fold(f64::INFINITY, f64::min)
}

/// A tower's standoffs, for shocks as wide as the form's `shock_diameter` (0: the shock the shock
/// command makes at the design's scale): long enough that, on an eye of an M3 screw and its
/// washer, the shock clears the plate by [`SHOCK_CLEARANCE`]; their bore the screw's clearance
/// hole. None for shocks thin enough to clear it on their eye alone.
fn standoff_of(p: &Params, ctx: &Ctx) -> Result<Option<Standoff>, Failure> {
    let clears = if p.num("shock_diameter") > 0.0 {
        p.num("shock_diameter")
    } else {
        let widest = shock::default_widest(ctx).map_err(|_| Failure::Input("shock_diameter", "is 0, and no shock can be made at this scale to take it from: give the shocks' diameter".into()))?;
        2.0 * widest
    };
    let eye = Eye::for_m3(ctx);
    let reach = clears / 2.0 + SHOCK_CLEARANCE - eye.width / 2.0 - WASHER;
    if reach <= 0.0 {
        return Ok(None);
    }
    // A millimetre at least, a sleeve to print rather than a ring.
    let length = ctx.layers(reach.max(1.0));
    let bore = ctx.hole(Size::M3.clearance(Clearance::Medium));
    // As wide as the eye, and enough round its bore for a flat face on the bed.
    let outside = (eye.width / 2.0).max(bore / 2.0 + ctx.bed_chamfer() + 1.2);
    Ok(Some(Standoff { length, outside, bore, clears, axis: length + WASHER + eye.width / 2.0 }))
}

/// A standoff's stem: its length.
fn standoff_stem(so: &Standoff) -> String {
    format!("Shock standoff {}", mm(so.length))
}

#[allow(clippy::too_many_arguments)]
fn channel_of(p: &Params, ctx: &Ctx, grid: &Grid, toy: bool, holes: &Holes, edge: f64, count: u32) -> Result<Channel, Failure> {
    let pr = &ctx.printer;
    let inside = if p.num("inside") > 0.0 { p.num("inside") } else { beam_thickness(grid, toy, ctx) + pr.hole_comp + pr.fit_sliding };
    // The walls stand clear of the base's holes, a printed line of the base's top beside each.
    let clear = holes.diameter + 2.0 * pr.line;
    if inside < clear - 1e-9 {
        return Err(Failure::Input("inside", format!("is {} mm: the walls would stand over the base's {} mm holes; {} mm or more", mm(inside), mm(holes.diameter), mm(clear))));
    }
    // The walls' holes where a grid beam standing on edge on the base has its own, half its width
    // up, whatever the walls' height; their centres r + 1.35 under the top. The walls are a beam's
    // width tall, or taller for that.
    let level = beam_width(grid) / 2.0;
    let least = level + holes.diameter / 2.0 + EDGE;
    let height = if p.num("height") > 0.0 { p.num("height") } else { beam_width(grid).max(least) };
    if height < least - 1e-9 {
        return Err(Failure::Input("height", format!("is {} mm: the walls' {} mm holes, {} mm up where a beam on edge has its holes, need {} mm", mm(height), mm(holes.diameter), mm(level), mm(least))));
    }
    let xs = grid.row(count as usize);
    Ok(Channel { width: f64::from(count - 1) * grid.pitch + 2.0 * edge, xs, inside, height, level })
}

fn clamp_of(p: &Params, ctx: &Ctx, grid: &Grid, edge: f64) -> Clamp {
    let pr = &ctx.printer;
    let tube = if p.num("tube") > 0.0 { p.num("tube") } else { ctx.scale.size(8.0, 3.0, 0.5) };
    let bore = ctx.hole(tube + pr.fit_snug);
    let wall = 2.4f64.max(2.0 * pr.min_wall());
    let ring = bore / 2.0 + wall;
    let nut = nut_pocket(Size::M3, Nut::Iso4032, NutEntry::Face, pr.layer).expect("an M3 nut's pocket");
    let screw = ctx.hole(Size::M3.clearance(Clearance::Medium));
    let hex = nut.across_flats + pr.hole_comp;
    let height = ctx.layers((1.2 * tube).max(hex + 2.4).max(grid.pitch));
    let slot = (2.0 * pr.min_wall()).max(1.5);
    // The screw beside the bore with 1.2 of wall between, the ears round its nut 1.2 beyond.
    let y = bore / 2.0 + 1.2 + screw / 2.0;
    let reach = y + hex_bridge(hex) + 1.2;
    let half = slot / 2.0 + nut.depth + 1.6;
    // The tab's two holes behind the ring, overlapping it by half its wall.
    let y_tab = -(ring - wall / 2.0 + edge);
    let tab = vec![[-grid.pitch / 2.0, y_tab], [grid.pitch / 2.0, y_tab]];
    Clamp { tube, bore, ring, height, tab, slot, screw, at: [y, height / 2.0], ears: [half, reach], nut: hex, nut_depth: nut.depth }
}

fn post_of(p: &Params, ctx: &Ctx, grid: &Grid, holes: &Holes, edge: f64, t: f64) -> Result<Post, Failure> {
    let pr = &ctx.printer;
    let d = if p.num("post_diameter") > 0.0 { p.num("post_diameter") } else { ctx.scale.size(6.0, 4.0, 0.5) };
    // Body clips are 1.5 mm wire: their holes take the loose fit.
    let clip = ctx.hole(1.5 + pr.fit_loose);
    if d < clip + 2.0 * pr.min_wall() - 1e-9 {
        return Err(Failure::Input("post_diameter", format!("is {} mm: too thin for the clips' {} mm holes and two lines of wall round them", mm(d), mm(clip))));
    }
    // The post and its foot stand a millimetre clear of the base's holes, a pitch either side.
    let r = holes.diameter / 2.0;
    let most = 2.0 * (grid.pitch - r - 1.0);
    if d > most + 1e-9 {
        return Err(Failure::Input("post_diameter", format!("is {} mm: it would stand over its base's {} mm holes, {} mm either side; {} mm at most", mm(d), mm(holes.diameter), mm(grid.pitch), mm(most))));
    }
    let height = if p.num("height") > 0.0 { p.num("height") } else { ctx.scale.size(60.0, 15.0, 1.0) };
    let bar = edge.max(d / 2.0 + 1.5);
    let plain_foot = (bar - d / 2.0).min(grid.pitch - r - 1.0 - d / 2.0).clamp(0.0, 3.0);
    let top = t + height;
    // A clip's hole 4 under the top, then every 5 mm down its top 25, clear of the foot.
    let clips: Vec<f64> = (0..5).map(|k| top - 4.0 - 5.0 * f64::from(k)).filter(|&z| z - clip / 2.0 >= t + plain_foot + 1.0 - 1e-9).collect();
    if clips.is_empty() {
        return Err(Failure::Input("height", format!("is {} mm: a body post takes its clip's hole 4 mm under its top, above its foot", mm(height))));
    }
    // The body pushes it at a clip's hole, the top one the furthest up. It flares down to its root
    // as each height needs to carry across its layers what the plain post carries along them,
    // the clips' holes through it counted, a millimetre clear of the base's holes at most. Every
    // clip's hole stays where it was.
    let lever = clips[0] - t;
    let share = grain::across(&pr.material).map_or(1.0, |a| a.0);
    let widest = 2.0 * (grid.pitch - r - 1.0);
    let holes: Vec<f64> = clips.iter().map(|z| z - t).collect();
    let mut flare = if share >= 1.0 { Vec::new() } else { post_flare(d, widest, lever, share, &holes, clip) };
    // Sampled a tenth of a millimetre apart, it may fall a hair short between the samples: a
    // hundredth wider at a time until it does not, or it is as wide as it may be.
    while !flare.is_empty() && flare[0][1] < widest - 1e-9 && post_times(d, &flare, lever, share, &holes, clip) < 1.0 {
        let last = flare.len() - 1;
        for q in &mut flare[..last] {
            q[1] = (q[1] + 0.01).min(widest);
        }
    }
    let (root, taper) = flare.first().zip(flare.last()).map_or((d, 0.0), |(a, b)| (a[1], b[0]));
    let foot = (bar - root / 2.0).min(grid.pitch - r - 1.0 - root / 2.0).clamp(0.0, 3.0);
    let times = if share >= 1.0 { share } else { post_times(d, &flare, lever, share, &holes, clip) };
    Ok(Post { diameter: d, height, bar, foot, clip, clips, flare, root, taper, lever, times })
}

fn mount_of(s: Servo, ctx: &Ctx, grid: &Grid, holes: &Holes, edge: f64) -> Result<Mount, Failure> {
    let pr = &ctx.printer;
    let [l, w] = s.body;
    // The case between the posts: the hole compensation and the loose fit.
    let inner = (l + pr.hole_comp + pr.fit_loose) / 2.0;
    let material = pr.material_kind().unwrap_or(Material::Petg);
    let pilot = pt_hole(s.screw, material, pr.hole_comp).map_or(s.screw, |h| h.pilot);
    let x_ear = s.holes[0] / 2.0;
    if x_ear - pilot / 2.0 - 1.0 < inner - 1e-9 {
        return Err(Failure::Input("servo", format!("leaves its ear screws' pilots {} mm from the case: too close for the posts to hold them", mm(x_ear - pilot / 2.0 - inner))));
    }
    let outer = (s.ear_span / 2.0).max(x_ear + pilot / 2.0 + EDGE);
    let depth = ctx.layers((2.0 * s.screw + 1.0).min(s.ear_height - 1.0));
    // The base's holes in a row either side of the case, clear of it, on the grid.
    let r = holes.diameter / 2.0;
    let p = grid.pitch;
    let j = (1u32..).find(|&j| f64::from(j) * p / 2.0 >= w / 2.0 + r + 1.0 - 1e-9).unwrap_or(1);
    let y = f64::from(j) * p / 2.0;
    let xs = grid.row(grid.fits(2.0 * outer, edge).max(1));
    let holes: Vec<P> = [-y, y].iter().flat_map(|&y| xs.iter().map(move |&x| [x, y])).collect();
    // A gusset on each post's outer face, the base as much longer: the thickness that sizes the post
    // falls off in a straight line, from (outer − inner)(1 / s − 1) more at the base to none
    // ear_height (1 − s) up it, so the gusset is that triangle, to the tenth of a millimetre over.
    let thick = outer - inner;
    let share = grain::across(&pr.material).map_or(1.0, |a| a.0);
    let up10 = |x: f64| (x * 10.0 - 1e-6).ceil() / 10.0;
    let gusset = if share < 1.0 { [up10(thick * (1.0 / share - 1.0)), up10(s.ear_height * (1.0 - share))] } else { [0.0, 0.0] };
    // Post a's pilots, from its inner face's middle.
    let pilots: Vec<P> = s.ear_holes().iter().filter(|q| q[0] > 0.0).map(|q| [q[0] - inner, q[1]]).collect();
    let times = post_gusset_times(thick, w, gusset[0], gusset[1], s.ear_height, share, &pilots, pilot, s.ear_height - depth);
    Ok(Mount { servo: s, inner, outer, half: [outer + gusset[0], y + edge], holes, pilot, depth, gusset, times })
}

/// The run's part's stem.
fn stem(plan: &Plan, p: &Params) -> String {
    let g = mm(plan.grid.pitch);
    match &plan.shape {
        Shape::L(l) if plan.kind == "tower" => format!("Shock tower {} x {}", p.int("holes"), mm(l.standing + plan.thickness)),
        Shape::L(_) => {
            let wide = if p.int("across") > 1 { format!(" ({} wide)", p.int("across")) } else { String::new() };
            format!("Angle bracket {}-{} x {g}{wide}", p.int("holes"), p.int("holes_b"))
        }
        Shape::Channel(ch) => format!("U channel {} x {g}", ch.xs.len()),
        Shape::Gusset { legs, .. } => format!("Gusset plate {}-{} x {g}", legs[0], legs[1]),
        Shape::Clamp(cl) => format!("Tube clamp {}", mm(cl.tube)),
        Shape::Post(post) => format!("Body post {} x {}", mm(post.diameter), mm(post.height)),
        Shape::Servo(m) => format!("Servo mount {}", if m.servo.key == "micro" { "micro" } else { "standard" }),
        Shape::Steering { boss } => format!("Steering post {}", mm(*boss)),
        Shape::Bumper { length, .. } => format!("Bumper {}", mm(*length)),
    }
}

/// A plane square to X at `x`: sketch x the part's Y, sketch y its Z, extruding along +X.
fn side(x: f64) -> Plane {
    Plane::Custom { origin: [round(x), 0.0, 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] }
}

/// A level hole's section: a teardrop pointing up, or round under 3 mm.
fn level(d: f64, ctx: &Ctx) -> Vec<Piece> {
    let r = d / 2.0;
    if d < 3.0 {
        vec![circle([0.0, 0.0], r)]
    } else {
        teardrop(r, if r < 2.5 { Tip::Pointed } else { Tip::Truncated }, ctx.printer.layer / 2.0)
    }
}

/// Level holes along Y at (x, z) `centres`, through a wall from `y` back `depth` towards −Y.
#[allow(clippy::too_many_arguments)]
fn holes_along_y(run: &mut Run, name: &str, what: &str, ctx: &Ctx, centres: &[P], d: f64, y: f64, depth: f64) -> Result<(), Failure> {
    let section = level(d, ctx);
    let pieces: Vec<Piece> = centres.iter().flat_map(|&c| moved(&section, Move::at(0.0, c))).collect();
    // Plane::Front(−y) lies at y, extruding towards −Y.
    extrude(run, name, what, Hand::DRAWN, Plane::Front(round(-y)), &pieces, 0.0, depth, Op::Cut, json!({}))
}

/// The point to mark a part's print face at: deepest on the segment from `a` to `b` in `face`,
/// its bed face (its foot's outline, holes and mouths); refused, naming `field`, when none lies
/// the margin deep.
fn face_point(face: &[Piece], a: P, b: P, field: &'static str) -> Result<P, Failure> {
    print_point(face, a, b).map(|(p, _)| p).ok_or_else(|| Failure::Input(field, "leaves the bracket no flat face on the bed beside its holes to print on".into()))
}

pub fn build(host: &mut dyn Host, p: &Params, ctx: &Ctx) -> Result<Value, Failure> {
    let plan = plan(p, ctx)?;
    let pr = &ctx.printer;
    let name0 = stem(&plan, p);
    let show = p.flag("reference") && !ctx.preview;
    let servo = match &plan.shape {
        Shape::Servo(m) if show => Some(m.servo),
        _ => None,
    };
    let standoff = match &plan.shape {
        Shape::L(l) => l.standoff.clone(),
        _ => None,
    };
    let mut stems = vec![name0.clone()];
    stems.extend(servo.iter().map(servo_stem));
    stems.extend(standoff.iter().map(standoff_stem));
    let mut out = json!({"made": plan.kind, "settings": ctx.describe(), "grid": plan.grid.describe(&plan.grid_name, pr.hole_comp)});
    let mut notes: Vec<String> = Vec::new();
    let mut hardware: Vec<String> = Vec::new();
    let mut run = ctx.start(host, &stems)?;
    match &plan.shape {
        Shape::Steering { boss } => {
            build_post(&mut run, ctx, Some(plan.grid), *boss, &name0)?;
            let holes = post_holes(&plan.grid, plan.grid.drawn(pr.hole_comp), pr.min_wall());
            out["post_mm"] = json!({"boss_radius": POST_BOSS, "boss_height": round(*boss), "base": 3.0, "pivot_pilot": round(shock_pilot(ctx)), "holes_apart": round(2.0 * holes)});
            hardware.push("1 × M3 × 20 screw, partly threaded or a shoulder screw: the bellcrank turns on its plain shank, into the post's pilot".into());
        }
        shape => {
            let (_, name) = run.part(&name0)?;
            let flat = |p: P| [round(p[0]), round(p[1]), 0.0];
            let at = match shape {
                Shape::L(l) if l.on_end => build_tower(&mut run, &name, ctx, &plan, l, &mut out, &mut hardware)?,
                Shape::L(l) => flat(build_l(&mut run, &name, ctx, &plan, l, &mut out, &mut hardware)?),
                Shape::Channel(ch) => flat(build_channel(&mut run, &name, ctx, &plan, ch, &mut out)?),
                Shape::Gusset { legs, centres } => flat(build_gusset(&mut run, &name, ctx, &plan, *legs, centres, &mut out)?),
                Shape::Clamp(cl) => flat(build_clamp(&mut run, &name, ctx, &plan, cl, &mut out, &mut hardware)?),
                Shape::Post(post) => flat(build_body_post(&mut run, &name, ctx, &plan, post, &mut out, &mut notes)?),
                Shape::Servo(m) => flat(build_mount(&mut run, &name, ctx, &plan, m, &mut out, &mut hardware)?),
                Shape::Bumper { length, radius } => flat(build_bumper(&mut run, &name, ctx, &plan, *length, *radius, &mut out, &mut notes)?),
                Shape::Steering { .. } => unreachable!("built above"),
            };
            run.print_face(at)?;
            run.layers(bracket_grain(ctx, &plan));
        }
    }
    if let Some(s) = servo {
        let index = build_servo(&mut run, &s)?;
        // Its case centred between the posts, on the base, its ears on the posts.
        run.place(index, Place::shift([round(s.output[0]), 0.0, round(plan.thickness)]));
    }
    if let (Some(so), Shape::L(l)) = (&standoff, &plan.shape) {
        // On the top row's outer pilots, out from the plate's face at y = t, where the shocks go.
        let index = build_standoff(&mut run, ctx, so, &standoff_stem(so))?;
        let top = l.upright.iter().map(|q| q[1]).fold(f64::NEG_INFINITY, f64::max);
        let row: Vec<P> = l.upright.iter().copied().filter(|q| (q[1] - top).abs() < 1e-9).collect();
        let (first, last) = (row[0], row[row.len() - 1]);
        let on = |q: P| Place::about_x(-FRAC_PI_2).then(&Place::shift([round(q[0]), round(plan.thickness), round(q[1])]));
        run.place(index, on(first));
        if row.len() > 1 {
            run.again(index, on(last))?;
        }
    }
    match (plan.fixing.as_str(), plan.holes.screw) {
        ("screw", Some(s)) => hardware.push(format!("{} screws and nuts through its holes", s.name())),
        ("pilot", Some(s)) => hardware.push(format!("{} screws cutting their thread in its pilots, or ball studs on {}", s.name(), s.name())),
        ("grid", _) if plan.kind != "steering" => notes.push("pin it to the grid's beams and plates with the grid's pins (Grid block, Pin)".into()),
        _ => {}
    }
    if let Some(s) = plan.holes.screw {
        if plan.thickness < 1.5 * s.diameter() - 1e-9 && plan.kind != "bumper" {
            notes.push(format!("{} mm under 1.5 × the {} screw is light duty: thicker for a bracket that carries a load", mm(plan.thickness), s.name()));
        }
    }
    out["holes"] = json!({"kind": plan.fixing, "diameter_drawn_mm": round(plan.holes.diameter), "pitch_mm": plan.grid.pitch, "screw": plan.holes.screw.map(Size::name), "edge_mm": round(plan.edge)});
    out["thickness_mm"] = json!(round(plan.thickness));
    out["print"] = json!({
        "orientation": match plan.kind.as_str() {
            "tower" if matches!(&plan.shape, Shape::L(l) if l.on_end) => "on its end, its L on the bed, its holes teardrops pointing up (round under 3 mm)",
            "angle" | "tower" => "on its lying leg, the standing leg's holes teardrops (round under 3 mm)",
            "channel" => "on its base, opening upward, the walls' holes teardrops",
            "gusset" | "bumper" => "flat",
            _ => "standing on its base",
        },
        "material": if plan.kind == "bumper" { "TPU 95A".to_string() } else { pr.material.clone() },
    });
    if !hardware.is_empty() {
        out["hardware"] = json!(hardware);
    }
    run.finish(&mut out)?;
    note(&mut out, "notes", &notes);
    Ok(out)
}

/// A bracket's grain, as it prints (the steering's post is the steering's own).
fn bracket_grain(ctx: &Ctx, plan: &Plan) -> grain::Grain {
    match &plan.shape {
        Shape::L(l) if l.on_end => {
            let (pilots, foot) = tower_walls(l, plan.thickness, plan.holes.diameter);
            let line = ctx.printer.line;
            ctx.grain("on its end")
                .up(grain::X)
                .load(grain::bend("the tower's plate", grain::Z))
                .load(grain::bend("the foot", grain::Y))
                .load(grain::hoop("the shock screws' pilots, the shocks pushing their screws", grain::Y).walled(pilots, line))
                .load(grain::hoop("the foot's holes, the chassis pushing their pins or screws", grain::Z).walled(foot, line))
        }
        Shape::L(l) => {
            let what = if plan.kind == "tower" { "the tower's plate" } else { "the standing leg" };
            let leg = grain::bend(what, grain::Z);
            let leg = match l.gusset {
                Some((gw, g)) if plan.kind != "tower" => {
                    let how = format!(
                        "a {} mm fillet inside the corner and two {} mm gussets {} mm along the lying leg and {} mm up, it carries across its layers {:.2} times what the plain leg carries along them, where that is least, pushed at its top holes, {} mm up",
                        mm(plan.fillet),
                        mm(gw),
                        mm(g),
                        mm(l.gusset_up),
                        (l.times * 100.0).floor() / 100.0,
                        mm(l.lever)
                    );
                    if l.times >= 1.0 { leg.sized(how) } else { leg.short(how) }
                }
                _ => leg,
            };
            ctx.grain("on its lying leg").load(leg).load(grain::bend("the lying leg", grain::X))
        }
        Shape::Channel(_) => ctx.grain("on its base, opening upward").load(grain::bend("the walls", grain::Z)).load(grain::bend("the base", grain::X)),
        Shape::Gusset { .. } | Shape::Steering { .. } => ctx.grain("flat").load(grain::bend("the plate", grain::X)),
        Shape::Clamp(_) => ctx.grain("standing on its base").load(grain::hoop("the ring round the tube", grain::Z)).load(grain::press("the ears under the screw", grain::Y)).load(grain::bend("the tab", grain::X)),
        Shape::Post(post) => {
            let how = format!(
                "{} mm across on its base, narrowing to {} mm {} mm up, it carries across its layers {:.2} times what the plain post carries along them, where that is least, pushed at its top clip's hole, {} mm up",
                mm(post.root),
                mm(post.diameter),
                mm(post.taper),
                (post.times * 100.0).floor() / 100.0,
                mm(post.lever)
            );
            let load = grain::bend("the post", grain::Z);
            ctx.grain("standing on its base").load(if post.flare.is_empty() { load } else if post.times >= 1.0 { load.sized(how) } else { load.short(how) })
        }
        Shape::Servo(m) => {
            let how = format!(
                "gusseted {} mm out at the base and {} mm up, each carries across its layers {:.2} times what the plain post ({} mm thick) carries along them, where that is least, pushed at the servo's ears, {} mm up",
                mm(m.gusset[0]),
                mm(m.gusset[1]),
                (m.times * 100.0).floor() / 100.0,
                mm(m.outer - m.inner),
                mm(m.servo.ear_height)
            );
            let posts = grain::bend("the posts", grain::Z);
            ctx.grain("standing on its base").load(if m.gusset[0] <= 0.0 { posts } else if m.times >= 1.0 { posts.sized(how) } else { posts.short(how) }).load(grain::thread("the servo screws' pilots", grain::Z))
        }
        Shape::Bumper { .. } => grain::Grain::new("TPU 95A", "flat").load(grain::bend("the bumper", grain::X)),
    }
}

/// The least wall round a tower's holes printed on its end, its pilots' (along Y, in the plate)
/// and its foot's holes' (along Z), `d` across: to the L's sides, the plate's top and the foot's
/// end, and between neighbours, each hole a teardrop pointing +X, its tip √2 times its radius out
/// (round under 3 mm).
pub fn tower_walls(l: &L, t: f64, d: f64) -> (f64, f64) {
    let w = l.width / 2.0;
    let walls = |holes: &[P], d: f64, low: f64, high: f64| {
        let r = d / 2.0;
        let tip = if d < 3.0 { r } else { r * std::f64::consts::SQRT_2 };
        let mut least = f64::INFINITY;
        for (i, q) in holes.iter().enumerate() {
            least = least.min(w - q[0] - tip).min(q[0] + w - r).min(high - q[1] - r).min(q[1] - low - r);
            for o in &holes[i + 1..] {
                let (a, b) = if q[0] <= o[0] { (q, o) } else { (o, q) };
                // Side by side along X, the one's tip points at the other.
                let gap = if (a[1] - b[1]).abs() < r { b[0] - a[0] - tip - r } else { (b[0] - a[0]).hypot(b[1] - a[1]) - 2.0 * tip };
                least = least.min(gap);
            }
        }
        least
    };
    (walls(&l.upright, l.upright_d, t, l.standing + t), walls(&l.lying, d, -l.lying_len, t))
}

/// A tower's L seen from its −X end, inset `i`: its foot along −Y, its plate up Z at y ∈ [0, t] to
/// `top`, the inside corner filleted `f` (a quarter round), or cut at 45° `web` from it where a
/// gusset stands.
fn tower_section(l: &L, t: f64, f: f64, top: f64, i: f64, web: Option<f64>) -> Vec<Piece> {
    let p = |y: f64, z: f64| [round(y), round(z)];
    let outer = [p(-l.lying_len + i, i), p(t - i, i), p(t - i, top - i), p(i, top - i)];
    match web {
        Some(g) => {
            // The 45° side z − y = t + g, moved in i: its ends on the plate's face and the foot's top.
            let s = std::f64::consts::SQRT_2 * i;
            let mut pts = outer.to_vec();
            pts.extend([p(i, t + g + i - s), p(-g - i + s, t - i), p(-l.lying_len + i, t - i)]);
            vec![polygon(&pts)]
        }
        None => {
            let (a, b) = (p(-f, t - i), p(i, t + f));
            let mut pts = vec![a, p(-l.lying_len + i, t - i)];
            pts.extend(outer);
            pts.push(b);
            vec![Piece::Line(pts), Piece::Arc { c: p(-f, t + f), a, b }]
        }
    }
}

/// How far a tower's gussets reach into its L at their end (mm) and how far past its corner their
/// smallest section's 45° side starts: each grows at 45° from a small triangle in the corner to
/// the full gusset at the tower's end, its legs going into the plate and the foot as it grows.
const WEDGE_IN: f64 = 0.3;
const WEDGE_START: f64 = 0.05;

/// A tower's gussets' 45° legs, as large as the wedge they print as lets them be: grown at 45°
/// from the corner, its legs stay inside the plate and the foot, `t` thick, and its sharp ends,
/// which go (1 + 1 / √2) times as far as the 45° side along them, a fifth of a millimetre short of
/// the foot's end and the plate's top.
pub fn tower_gusset(l: &L, t: f64) -> Option<f64> {
    let (q, h) = (WEDGE_IN, WEDGE_START);
    let along = 1.0 + std::f64::consts::FRAC_1_SQRT_2;
    let most = (h + (t - 0.05 - q) * std::f64::consts::SQRT_2).min(h + (l.lying_len - q - h - 0.2) / along).min(h + (l.standing - q - h - 0.2) / along);
    l.gusset.map(|(_, g)| g.min(most)).filter(|g| *g > 1.0)
}

/// A tower printed on its end (see [`L`]): its L section, from its −X end, on the bed, so its plate
/// and its foot bend along their layers; its holes lie, teardrops pointing +X, up. Its gussets are
/// wedges, the full gusset at each end, the one on the bed at its foot. Returns its print point.
fn build_tower(run: &mut Run, name: &str, ctx: &Ctx, plan: &Plan, l: &L, out: &mut Value, hardware: &mut Vec<String>) -> Result<V3, Failure> {
    let (t, c, f) = (plan.thickness, ctx.bed_chamfer(), plan.fillet);
    let w = l.width / 2.0;
    let top = l.standing + t;
    let section = |i: f64| tower_section(l, t, f, top, i, None);
    extrude(run, name, "end", Hand::DRAWN, side(-w), &section(c), 0.0, c, Op::New, json!({"taper": "45 deg"}))?;
    extrude(run, name, "L", Hand::DRAWN, side(-w + c), &section(0.0), 0.0, l.width - c, Op::Join, json!({}))?;
    let gusset = tower_gusset(l, t);
    if let Some(g) = gusset {
        let grow = (g - WEDGE_START) / std::f64::consts::SQRT_2;
        let (q, h) = (WEDGE_IN, WEDGE_START);
        let small = |flip: f64| vec![polygon(&[[round(flip * q), round(t - q)], [round(flip * q), round(t + h + q)], [round(flip * (-q - h)), round(t - q)]])];
        // The top one on a plane square to X, growing towards +X to the tower's top end; the one on
        // the bed on a plane facing −X (its sketch x the part's −Y), growing down to the bed.
        extrude(run, name, "top gusset", Hand::DRAWN, side(w - grow), &small(1.0), 0.0, grow, Op::Join, json!({"taper": "45 deg"}))?;
        let down = Plane::Custom { origin: [round(-w + grow), 0.0, 0.0], x: [0.0, -1.0, 0.0], y: [0.0, 0.0, 1.0] };
        extrude(run, name, "bed gusset", Hand::DRAWN, down, &small(-1.0), 0.0, grow, Op::Join, json!({"taper": "45 deg"}))?;
    }
    // The foot's holes along Z and the shock pilots along Y: lying, so teardrops pointing +X.
    let up_x = |d: f64, centres: &[P]| -> Vec<Piece> {
        let section = level(d, ctx);
        centres.iter().flat_map(|&q| moved(&section, Move::at(-FRAC_PI_2, q))).collect()
    };
    extrude(run, name, "foot holes", Hand::DRAWN, Plane::Across(-0.5), &up_x(plan.holes.diameter, &l.lying), 0.0, t + 1.0, Op::Cut, json!({}))?;
    extrude(run, name, "standing holes", Hand::DRAWN, Plane::Front(round(-(t + 0.5))), &up_x(l.upright_d, &l.upright), 0.0, t + 1.0, Op::Cut, json!({}))?;
    out["gussets_mm"] = gusset.map_or(Value::Null, |g| json!({"legs": round(g), "wedge": round((g - WEDGE_START) / std::f64::consts::SQRT_2)}));
    tower_out(ctx, plan, l, out, hardware);
    // On its −X end, in the corner block where the plate stands on the foot.
    Ok([round(-w), round(t / 2.0), round(t / 2.0)])
}

/// A tower's sizes and screws, for the reply.
fn tower_out(ctx: &Ctx, plan: &Plan, l: &L, out: &mut Value, hardware: &mut Vec<String>) {
    let t = plan.thickness;
    let eye = Eye::for_m3(ctx);
    let reach = eye.width + WASHER + l.standoff.as_ref().map_or(0.0, |so| so.length) + t;
    let length = [8.0, 10.0, 12.0, 16.0, 20.0, 25.0, 30.0, 35.0, 40.0, 45.0, 50.0].into_iter().find(|&s| s >= reach - 1e-9).unwrap_or((reach / 5.0).ceil() * 5.0);
    out["tower_mm"] = json!({"width": round(l.width), "height": round(l.standing + t), "shock_holes": l.upright.len(), "shock_pilot": round(l.upright_d), "foot": round(l.lying_len + t)});
    match &l.standoff {
        Some(so) => {
            hardware.push(format!("M3 × {} screws, one through each shock's eye, a washer and its printed standoff into a pilot", mm(length)));
            out["tower_mm"]["standoff"] = json!({"length": round(so.length), "outside": round(2.0 * so.outside), "bore": round(so.bore), "shock_axis_from_plate": round(so.axis), "clears_shock": round(so.clears)});
        }
        None => hardware.push(format!("M3 × {} screws, one through each shock's eye and a washer into a pilot", mm(length))),
    }
    out["fillet_mm"] = json!(round(plan.fillet));
}

/// An angle bracket or a tower (see [`L`]). Returns its print point.
fn build_l(run: &mut Run, name: &str, ctx: &Ctx, plan: &Plan, l: &L, out: &mut Value, hardware: &mut Vec<String>) -> Result<P, Failure> {
    let (t, c, f) = (plan.thickness, ctx.bed_chamfer(), plan.fillet);
    let w = l.width / 2.0;
    let r = plan.holes.diameter / 2.0;
    let lying = |i: f64| -> Vec<Piece> {
        let mut o = vec![rect([-w + i, -l.lying_len + i], [w - i, t - i])];
        o.extend(l.lying.iter().map(|&q| circle(q, r + i)));
        o
    };
    let first = l.lying[0];
    let at = face_point(&lying(c), first, [first[0], t - c], "thickness")?;
    slab(run, name, "lying leg", Hand::DRAWN, &lying, t, c, Op::New)?;
    extrude(run, name, "standing leg", Hand::DRAWN, Plane::Across(t - 0.01), &[rect([-w, 0.0], [w, t])], 0.0, l.standing + 0.01, Op::Join, json!({}))?;
    // The fillet inside the corner, along the bend: a quarter round's room filled.
    let fillet = vec![Piece::Line(vec![[0.01, t + f], [0.01, t - 0.01], [-f, t - 0.01]]), Piece::Arc { c: [-f, t + f], a: [-f, t - 0.01], b: [0.01, t + f] }];
    extrude(run, name, "fillet", Hand::DRAWN, side(-w), &fillet, 0.0, l.width, Op::Join, json!({}))?;
    if let Some((gw, g)) = l.gusset {
        // Webs at the ends, their 45° sides facing up.
        let web = vec![polygon(&[[0.01, t - 0.01], [0.01, round(t + l.gusset_up)], [-g, t - 0.01]])];
        extrude(run, name, "gusset a", Hand::DRAWN, side(-w), &web, 0.0, gw, Op::Join, json!({}))?;
        extrude(run, name, "gusset b", Hand::DRAWN, side(w - gw), &web, 0.0, gw, Op::Join, json!({}))?;
    }
    holes_along_y(run, name, "standing holes", ctx, &l.upright, l.upright_d, t + 0.5, t + 1.0)?;
    out["gussets_mm"] = l.gusset.map_or(Value::Null, |(gw, g)| json!({"thickness": round(gw), "legs": round(g), "up": round(l.gusset_up)}));
    if plan.kind == "tower" {
        // The shocks' screws: through an eye, a washer and a standoff, then the plate's pilot.
        tower_out(ctx, plan, l, out, hardware);
    } else {
        out["legs_mm"] = json!({"width": round(l.width), "lying": round(l.lying_len + t), "standing": round(l.standing + t)});
        out["fillet_mm"] = json!(round(f));
    }
    Ok(at)
}

/// A tower's standoff standing on its end as it prints: a sleeve round the screw's clearance
/// bore, its foot and its bore's mouth on the bed chamfered. Returns its index.
fn build_standoff(run: &mut Run, ctx: &Ctx, so: &Standoff, stem: &str) -> Result<usize, Failure> {
    let (index, name) = run.part(stem)?;
    let c = ctx.bed_chamfer();
    let rb = so.bore / 2.0;
    slab(run, &name, "sleeve", Hand::DRAWN, &|i: f64| vec![circle([0.0, 0.0], so.outside - i), circle([0.0, 0.0], rb + i)], so.length, c, Op::New)?;
    // On its ring, between the bore's mouth and the foot's chamfer.
    run.print_face([round((rb + c + so.outside - c) / 2.0), 0.0, 0.0])?;
    run.layers(ctx.grain("standing on its end").load(grain::bend("the standoff", grain::Z).steel("the shock's M3 screw through its bore")).load(grain::press("the standoff", grain::Z)));
    Ok(index)
}

/// A U channel on its base along X, its walls either side. Returns its print point.
fn build_channel(run: &mut Run, name: &str, ctx: &Ctx, plan: &Plan, ch: &Channel, out: &mut Value) -> Result<P, Failure> {
    let (t, c) = (plan.thickness, ctx.bed_chamfer());
    let (w, half) = (ch.width / 2.0, ch.inside / 2.0 + t);
    let r = plan.holes.diameter / 2.0;
    let base: Vec<P> = ch.xs.iter().map(|&x| [x, 0.0]).collect();
    let outline = |i: f64| -> Vec<Piece> {
        let mut o = vec![rect([-w + i, -half + i], [w - i, half - i])];
        o.extend(base.iter().map(|&q| circle(q, r + i)));
        o
    };
    let at = face_point(&outline(c), base[0], [base[0][0], -half + c], "inside")?;
    slab(run, name, "base", Hand::DRAWN, &outline, t, c, Op::New)?;
    for (what, y0) in [("wall a", ch.inside / 2.0), ("wall b", -half)] {
        extrude(run, name, what, Hand::DRAWN, Plane::Across(t - 0.01), &[rect([-w, y0], [w, y0 + t])], 0.0, ch.height + 0.01, Op::Join, json!({}))?;
    }
    let level_holes: Vec<P> = ch.xs.iter().map(|&x| [x, t + ch.level]).collect();
    holes_along_y(run, name, "wall holes", ctx, &level_holes, plan.holes.diameter, half + 0.5, 2.0 * half + 1.0)?;
    out["channel_mm"] = json!({"length": round(ch.width), "inside": round(ch.inside), "walls": round(ch.height), "outside": round(2.0 * half)});
    Ok(at)
}

/// A flat gusset plate, its corner hole at the origin, its legs along +X and +Y. Returns its print
/// point.
#[allow(clippy::too_many_arguments)]
fn build_gusset(run: &mut Run, name: &str, ctx: &Ctx, plan: &Plan, legs: [u32; 2], centres: &[P], out: &mut Value) -> Result<P, Failure> {
    let (t, p, c, e) = (plan.thickness, plan.grid.pitch, ctx.bed_chamfer(), plan.edge);
    let a = [f64::from(legs[0] - 1) * p, 0.0];
    let b = [0.0, f64::from(legs[1] - 1) * p];
    let r = plan.holes.diameter / 2.0;
    let outline = |i: f64| -> Vec<Piece> {
        let mut o = hull(&[[0.0, 0.0], a, b], e - i);
        o.extend(centres.iter().map(|&q| circle(q, r + i)));
        o
    };
    let at = face_point(&outline(c), [0.0, 0.0], [a[0] / 2.0, b[1] / 2.0], "thickness")?;
    slab(run, name, "plate", Hand::DRAWN, &outline, t, c, Op::New)?;
    out["gusset"] = json!({"legs": legs, "holes": centres.len()});
    Ok(at)
}

/// A tube clamp (see [`Clamp`]). Returns its print point.
#[allow(clippy::too_many_arguments)]
fn build_clamp(run: &mut Run, name: &str, ctx: &Ctx, plan: &Plan, cl: &Clamp, out: &mut Value, hardware: &mut Vec<String>) -> Result<P, Failure> {
    let (c, e) = (ctx.bed_chamfer(), plan.edge);
    let hand = Hand::DRAWN;
    let r = plan.holes.diameter / 2.0;
    let tab = |i: f64| -> Vec<Piece> {
        let mut o = hull(&cl.tab, e - i);
        o.extend(cl.tab.iter().map(|&q| circle(q, r + i)));
        o
    };
    let at = face_point(&tab(c), cl.tab[0], cl.tab[1], "tube")?;
    let h = cl.height;
    slab(run, name, "ring", hand, &|i: f64| vec![circle([0.0, 0.0], cl.ring - i), circle([0.0, 0.0], cl.bore / 2.0 + i)], h, c, Op::New)?;
    slab(run, name, "tab", hand, &tab, plan.thickness, c, Op::Join)?;
    let [half, reach] = cl.ears;
    slab(run, name, "ears", hand, &|i: f64| vec![rect([-half + i, 0.0], [half - i, reach - i])], h, c, Op::Join)?;
    // The bore again through the ears, its mouth chamfered, then the split through ring and ears.
    extrude(run, name, "bore", hand, Plane::Across(-0.5), &[circle([0.0, 0.0], cl.bore / 2.0)], 0.0, h + 1.0, Op::Cut, json!({}))?;
    if c > 0.0 {
        extrude(run, name, "bore mouth", hand, Plane::Across(0.0), &[circle([0.0, 0.0], cl.bore / 2.0 + c)], 0.0, c, Op::Cut, json!({"taper": "-45 deg"}))?;
    }
    extrude(run, name, "split", hand, Plane::Across(-0.5), &[rect([-cl.slot / 2.0, cl.bore / 2.0 - 1.0], [cl.slot / 2.0, reach + 0.5])], 0.0, h + 1.0, Op::Cut, json!({}))?;
    let drop = moved(&level(cl.screw, ctx), Move::at(0.0, [round(cl.at[0]), round(cl.at[1])]));
    extrude(run, name, "screw hole", hand, side(-half - 0.5), &drop, 0.0, 2.0 * half + 1.0, Op::Cut, json!({}))?;
    let hex = moved(&flat_top_hex(cl.nut), Move::at(0.0, [round(cl.at[0]), round(cl.at[1])]));
    extrude(run, name, "nut pocket", hand, side(half - cl.nut_depth), &hex, 0.0, cl.nut_depth + 0.5, Op::Cut, json!({}))?;
    // The screw from under its head through the nut, which sits at its pocket's floor.
    let nut = Nut::Iso4032.dims(Size::M3).map_or(2.4, |n| n.height);
    let length = [8.0, 10.0, 12.0, 16.0].into_iter().find(|&s| s >= 2.0 * half - (cl.nut_depth - nut) - 1e-9).unwrap_or(20.0);
    hardware.push(format!("1 × M3 × {} screw and nut across the split", mm(length)));
    out["clamp_mm"] = json!({"tube": round(cl.tube), "bore": round(cl.bore), "height": round(h), "split": round(cl.slot)});
    Ok(at)
}

/// A body post standing on a bar of two holes. Returns its print point.
#[allow(clippy::too_many_arguments)]
fn build_body_post(run: &mut Run, name: &str, ctx: &Ctx, plan: &Plan, post: &Post, out: &mut Value, notes: &mut Vec<String>) -> Result<P, Failure> {
    let (t, c, pitch) = (plan.thickness, ctx.bed_chamfer(), plan.grid.pitch);
    let holes = [[-pitch, 0.0], [pitch, 0.0]];
    let r = plan.holes.diameter / 2.0;
    let base = |i: f64| -> Vec<Piece> {
        let mut o = hull(&holes, post.bar - i);
        o.extend(holes.iter().map(|&q| circle(q, r + i)));
        o
    };
    let at = face_point(&base(c), holes[0], [0.0, 0.0], "post_diameter")?;
    slab(run, name, "base", Hand::DRAWN, &base, t, c, Op::New)?;
    let (rp, top, r0) = (post.diameter / 2.0, t + post.height, post.root / 2.0);
    // A 45° foot from the base up to the root, the flare narrowing to the post, then the post.
    let mut profile = vec![[0.0, t - 0.01], [round(r0 + post.foot), t - 0.01], [round(r0), round(t + post.foot)]];
    profile.extend(post.flare.iter().filter(|q| q[0] > post.foot + 1e-9).map(|q| [round(q[1] / 2.0), round(t + q[0])]));
    if post.taper <= post.foot {
        profile.push([round(rp), round(t + post.foot)]);
    }
    profile.extend([[round(rp), top], [0.0, top]]);
    revolve(run, name, "post", Hand::DRAWN, [0.0, 0.0], &[polygon(&profile)], Op::Join)?;
    let centres: Vec<P> = post.clips.iter().map(|&z| [0.0, z]).collect();
    holes_along_y(run, name, "clip holes", ctx, &centres, post.clip, round(r0 + 0.5), round(post.root + 1.0))?;
    if post.times < 1.0 {
        notes.push("a post printed standing is weakest across its layers at its foot and its clips' holes: print it in PETG or nylon with four walls".into());
    }
    // The clips' holes in the taper: the body's shell takes the post wider there.
    if let Some(&low) = post.clips.iter().filter(|&&z| z - post.clip / 2.0 < t + post.taper).min_by(|a, b| a.total_cmp(b)) {
        let wide = flared(&post.flare, post.diameter, low - t);
        notes.push(format!("the post narrows to {} mm {} mm over its base, through its lower clips' holes: a body sitting on those needs its hole opened to the post there, {} mm at the lowest", mm(post.diameter), mm(post.taper), mm(round(wide))));
    }
    out["post_mm"] = json!({"diameter": round(post.diameter), "height": round(post.height), "clip_holes": post.clips.len(), "clip_hole_drawn": round(post.clip), "root": round(post.root), "taper": round(post.taper)});
    Ok(at)
}

/// A servo mount (see [`Mount`]). Returns its print point.
#[allow(clippy::too_many_arguments)]
fn build_mount(run: &mut Run, name: &str, ctx: &Ctx, plan: &Plan, m: &Mount, out: &mut Value, hardware: &mut Vec<String>) -> Result<P, Failure> {
    let (t, c) = (plan.thickness, ctx.bed_chamfer());
    let r = plan.holes.diameter / 2.0;
    let [hx, hy] = m.half;
    let base = |i: f64| -> Vec<Piece> {
        let mut o = vec![rect([-hx + i, -hy + i], [hx - i, hy - i])];
        o.extend(m.holes.iter().map(|&q| circle(q, r + i)));
        o
    };
    let at = face_point(&base(c), [0.0, 0.0], [0.0, -m.holes[0][1].abs()], "servo")?;
    slab(run, name, "base", Hand::DRAWN, &base, t, c, Op::New)?;
    let w = m.servo.body[1] / 2.0;
    for (what, x0, x1) in [("post a", m.inner, m.outer), ("post b", -m.outer, -m.inner)] {
        extrude(run, name, what, Hand::DRAWN, Plane::Across(t - 0.01), &[rect([x0, -w], [x1, w])], 0.0, m.servo.ear_height + 0.01, Op::Join, json!({}))?;
    }
    // The gussets on the posts' outer faces, both in one sketch across the posts' width.
    let [reach, up] = m.gusset;
    if reach > 0.0 {
        let gusset = |side: f64| polygon(&[[round(side * (m.outer - 0.01)), round(t - 0.01)], [round(side * (m.outer + reach)), round(t - 0.01)], [round(side * (m.outer - 0.01)), round(t + up)]]);
        let front = Plane::Front(round(-w));
        extrude(run, name, "gussets", Hand::DRAWN, front, &[gusset(1.0), gusset(-1.0)], 0.0, 2.0 * w, Op::Join, json!({}))?;
    }
    let top = t + m.servo.ear_height;
    let pilots: Vec<Piece> = m.servo.ear_holes().iter().map(|&q| circle(q, m.pilot / 2.0)).collect();
    extrude(run, name, "screw pilots", Hand::DRAWN, Plane::Across(top - m.depth), &pilots, 0.0, m.depth + 0.5, Op::Cut, json!({}))?;
    hardware.push(format!("the servo's own {} screws, Ø{} self-tapping, into the posts' pilots", m.servo.ear_holes().len(), mm(m.servo.screw)));
    out["servo"] = json!({"servo": m.servo.name, "posts_apart_mm": round(2.0 * m.inner), "post_height_mm": m.servo.ear_height, "pilot_drawn_mm": round(m.pilot), "base_mm": [round(2.0 * hx), round(2.0 * hy)]});
    Ok(at)
}

/// A bumper: a flat bar with round ends, two holes on its middle. Returns its print point.
#[allow(clippy::too_many_arguments)]
fn build_bumper(run: &mut Run, name: &str, ctx: &Ctx, plan: &Plan, length: f64, radius: f64, out: &mut Value, notes: &mut Vec<String>) -> Result<P, Failure> {
    let (t, p, c) = (plan.thickness, plan.grid.pitch, ctx.bed_chamfer());
    let ends = [[-length / 2.0 + radius, 0.0], [length / 2.0 - radius, 0.0]];
    let holes = [[-p / 2.0, 0.0], [p / 2.0, 0.0]];
    let r = plan.holes.diameter / 2.0;
    let bar = |i: f64| -> Vec<Piece> {
        let mut o = hull(&ends, radius - i);
        o.extend(holes.iter().map(|&q| circle(q, r + i)));
        o
    };
    let at = face_point(&bar(c), holes[0], holes[1], "holes")?;
    slab(run, name, "bar", Hand::DRAWN, &bar, t, c, Op::New)?;
    notes.push("print it in TPU 95A, three walls and 20 % gyroid: it gives when the car hits".into());
    out["bumper_mm"] = json!({"length": round(length), "depth": round(2.0 * radius), "thickness": round(t)});
    Ok(at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::PRINT_FACE_MARGIN;
    use crate::settings::Scale;

    fn ctx_at(n: f64) -> Ctx {
        Ctx { scale: Scale { n }, ..Ctx::defaults() }
    }

    fn plan_at(values: Value, n: f64) -> Result<Plan, Failure> {
        let e = entry();
        let p = Params::check(&e, &values)?;
        plan(&p, &ctx_at(n))
    }

    #[test]
    fn a_bracket_s_holes_are_the_grid_s_a_screw_s_a_pilot_or_the_ones_given() {
        let grid = plan_at(json!({}), 10.0).unwrap();
        assert_eq!((grid.holes.diameter, grid.grid.pitch, grid.thickness, grid.edge), (5.0, 10.0, 3.0, 5.0));
        // M3 clearance, ISO 273 medium, and the compensation: a 4.6 plate, 1.5 × the screw.
        let screws = plan_at(json!({"fixing": "screw"}), 10.0).unwrap();
        assert!((screws.holes.diameter - 3.6).abs() < 1e-9 && (screws.thickness - 4.6).abs() < 1e-9, "{screws:?}");
        let pilots = plan_at(json!({"fixing": "pilot", "screw": "M2"}), 10.0).unwrap();
        assert!((pilots.holes.diameter - pilot(Size::M2, 0.2)).abs() < 1e-9 && pilots.thickness == 3.0);
        let custom = plan_at(json!({"fixing": "custom", "hole": 4}), 10.0).unwrap();
        assert!((custom.holes.diameter - 4.2).abs() < 1e-9);
        // The toy grid at any scale, the Omi grid's 12.5 at 1/8 and a pitch typed.
        assert_eq!(plan_at(json!({"grid": "toy"}), 24.0).unwrap().grid.pitch, 8.0);
        assert_eq!(plan_at(json!({}), 8.0).unwrap().grid.pitch, 12.5);
        assert_eq!(plan_at(json!({"pitch": 15}), 10.0).unwrap().grid.pitch, 15.0);
        // A tower 50 tall at 1/10 for the shocks' M3 screws; a TPU bumper 6 thick.
        let tower = plan_at(json!({"kind": "tower"}), 10.0).unwrap();
        let Shape::L(l) = &tower.shape else { panic!() };
        assert!((l.standing + tower.thickness - 50.0).abs() < 1e-9 && (tower.thickness - 4.6).abs() < 1e-9);
        assert!((l.upright_d - pilot(Size::M3, 0.2)).abs() < 1e-9);
        assert_eq!(plan_at(json!({"kind": "bumper"}), 10.0).unwrap().thickness, 6.0);
    }

    #[test]
    fn holes_keep_their_edge_distance_and_clear_the_fillet_at_every_scale() {
        for n in [8.0, 10.0, 16.0, 28.0] {
            for grid in ["omi", "toy"] {
                for fixing in ["grid", "screw", "pilot"] {
                    // M2, which every grid's pitch takes.
                    let values = json!({"grid": grid, "fixing": fixing, "screw": "M2", "holes": 2, "holes_b": 3, "across": 2});
                    let plan = plan_at(values.clone(), n).unwrap();
                    let Shape::L(l) = &plan.shape else { panic!() };
                    let (r, t) = (plan.holes.diameter / 2.0, plan.thickness);
                    let least = r + EDGE - 1e-9;
                    assert!(plan.fillet >= (t / 2.0).max(1.0) - 1e-12);
                    for q in &l.lying {
                        // From the sides, the far end, and clear of the fillet at the bend.
                        assert!(l.width / 2.0 - q[0].abs() >= least && l.lying_len + q[1] >= least, "1/{n} {values}: {q:?}");
                        assert!(-q[1] - r >= plan.fillet + 0.3 - 1e-9, "1/{n} {values}: {q:?}");
                    }
                    for q in &l.upright {
                        assert!(t + l.standing - q[1] >= least && q[1] - r - t >= plan.fillet + 0.3 - 1e-9, "1/{n} {values}: {q:?}");
                    }
                    // Gussets at the ends, clear of the holes by the edge distance.
                    let (gw, _) = l.gusset.unwrap();
                    assert!(l.lying.iter().all(|q| l.width / 2.0 - gw - q[0].abs() >= least));
                }
            }
        }
    }

    #[test]
    fn a_channel_holds_a_grid_beam_as_it_prints() {
        // The beam's thickness raised to whole layers, as the block command builds it (8.8 at 1/8,
        // 7.2 on 0.3 mm layers), and the profile's sliding fit with the hole compensation.
        for (n, layer) in [(8.0, 0.2), (10.0, 0.3), (12.0, 0.2), (28.0, 0.3)] {
            for grid in ["omi", "toy"] {
                let mut ctx = ctx_at(n);
                ctx.printer.layer = layer;
                let block = super::super::block::entry();
                let beam = super::super::block::plan(&Params::check(&block, &json!({"grid": grid})).unwrap(), &ctx).unwrap().thickness;
                let e = entry();
                let plan = plan(&Params::check(&e, &json!({"kind": "channel", "grid": grid})).unwrap(), &ctx).unwrap();
                let Shape::Channel(ch) = &plan.shape else { panic!() };
                assert!((ch.inside - beam - 0.2 - 0.35).abs() < 1e-9, "1/{n} {layer} {grid}: {} for a {beam} mm beam", ch.inside);
            }
        }
    }

    #[test]
    fn a_channel_s_wall_holes_line_up_with_a_beam_on_edge_however_tall_its_walls() {
        // A grid beam standing on edge on the base has its holes half its width up: 4.5 at 1/10,
        // 3.6 on the toy grid (whose walls grow to 7.45 for their holes' edge), 2.475 at 1/18,
        // 2.25 at 1/24 and 1/28; the walls' holes are there, whatever height the walls are.
        for n in [10.0, 18.0, 24.0, 28.0] {
            for grid in ["omi", "toy"] {
                for height in [0.0, 25.0] {
                    let values = json!({"kind": "channel", "grid": grid, "height": height});
                    let plan = plan_at(values.clone(), n).unwrap();
                    let Shape::Channel(ch) = &plan.shape else { panic!() };
                    let block = super::super::block::entry();
                    let beam = super::super::block::plan(&Params::check(&block, &json!({"grid": grid})).unwrap(), &ctx_at(n)).unwrap();
                    assert!((ch.level - beam.width / 2.0).abs() < 1e-9, "1/{n} {values}: {} for {}", ch.level, beam.width);
                    assert!(ch.height - ch.level >= plan.holes.diameter / 2.0 + EDGE - 1e-9 && ch.height >= beam.width - 1e-9, "1/{n} {values}: {ch:?}");
                    // As the run draws them: the holes' centres that high over the base's top.
                    let mut h = crate::tests::Fake::default();
                    h.set_param("omi_scale", &n.to_string(), "");
                    let out = super::super::execute(&mut h, "bracket", &values).unwrap();
                    let name = out["components"][0].as_str().unwrap().to_string();
                    let pieces = h.sketch(&format!("{name} wall holes profile")).unwrap();
                    let centres: Vec<P> = pieces.iter().filter_map(|p| match p {
                        Piece::Circle { c, .. } | Piece::Arc { c, .. } => Some(*c),
                        _ => None,
                    }).collect();
                    assert!(!centres.is_empty() && centres.iter().all(|c| (c[1] - plan.thickness - beam.width / 2.0).abs() < 1e-6), "1/{n} {values}: {centres:?}");
                }
            }
        }
        // Walls too low for holes there are refused.
        assert!(matches!(plan_at(json!({"kind": "channel", "grid": "toy", "height": 7.2}), 10.0), Err(Failure::Input("height", _))));
    }

    #[test]
    fn a_channel_s_walls_stand_clear_of_its_base_s_holes() {
        // Between the walls a line of the base's top at least beside each hole: a beam's room
        // from the scale leaves that with every fixing, on both grids, from 1/8 to 1/28.
        for n in [8.0, 10.0, 16.0, 28.0] {
            for grid in ["omi", "toy"] {
                for fixing in ["grid", "screw", "pilot"] {
                    let values = json!({"kind": "channel", "grid": grid, "fixing": fixing, "screw": "M2"});
                    let plan = plan_at(values.clone(), n).unwrap_or_else(|e| panic!("1/{n} {values}: {e:?}"));
                    let Shape::Channel(ch) = &plan.shape else { panic!() };
                    assert!(ch.inside / 2.0 - plan.holes.diameter / 2.0 >= 0.42 - 1e-9, "1/{n} {values}: {ch:?}");
                }
            }
        }
        // 3 mm between the walls over 5 mm grid holes: refused, before anything is made; 5.84
        // leaves a line beside each.
        let mut h = crate::tests::Fake::default();
        assert!(matches!(super::super::execute(&mut h, "bracket", &json!({"kind": "channel", "inside": 3})), Err(Failure::Input("inside", _))));
        assert!(h.names().iter().all(|c| ["parameters.list", "plugin.preview"].contains(c)), "{:?}", h.names());
        assert!(matches!(plan_at(json!({"kind": "channel", "inside": 5.8}), 10.0), Err(Failure::Input("inside", _))));
        assert!(plan_at(json!({"kind": "channel", "inside": 5.84}), 10.0).is_ok());
    }

    #[test]
    fn a_body_post_and_its_foot_stand_clear_of_its_base_s_holes() {
        // Its holes a pitch either side: the post and its 45° foot a millimetre clear of them,
        // up to 13 mm across at 1/10 and 9 on the toy grid.
        for n in [8.0, 10.0, 28.0] {
            for grid in ["omi", "toy"] {
                for d in [0.0, 6.0, 9.0, 13.0] {
                    let values = json!({"kind": "post", "grid": grid, "post_diameter": d});
                    let plan = match plan_at(values.clone(), n) {
                        Ok(plan) => plan,
                        // Refused for its diameter only where it would come within a millimetre of
                        // the holes (6 mm at 1/28, 2.7 mm holes 5 apart).
                        Err(Failure::Input("post_diameter", _)) => {
                            let base = plan_at(json!({"kind": "post", "grid": grid}), n).unwrap();
                            assert!(d / 2.0 > base.grid.pitch - base.holes.diameter / 2.0 - 1.0, "1/{n} {values}");
                            continue;
                        }
                        other => panic!("1/{n} {values}: {other:?}"),
                    };
                    let Shape::Post(post) = &plan.shape else { panic!() };
                    let gap = plan.grid.pitch - plan.holes.diameter / 2.0 - (post.root.max(post.diameter) / 2.0 + post.foot);
                    assert!(gap >= 1.0 - 1e-9, "1/{n} {values}: {gap}");
                }
            }
        }
        let refused = |values: Value| matches!(plan_at(values, 10.0), Err(Failure::Input("post_diameter", _)));
        assert!(refused(json!({"kind": "post", "post_diameter": 16})) && refused(json!({"kind": "post", "post_diameter": 13.5})));
        assert!(refused(json!({"kind": "post", "grid": "toy", "post_diameter": 10})));
        assert!(plan_at(json!({"kind": "post", "post_diameter": 13}), 10.0).is_ok() && plan_at(json!({"kind": "post", "grid": "toy", "post_diameter": 9}), 10.0).is_ok());
        // Refused before anything is made.
        let mut h = crate::tests::Fake::default();
        assert!(matches!(super::super::execute(&mut h, "bracket", &json!({"kind": "post", "post_diameter": 16})), Err(Failure::Input("post_diameter", _))));
        assert!(h.names().iter().all(|c| ["parameters.list", "plugin.preview"].contains(c)), "{:?}", h.names());
    }

    #[test]
    fn a_tower_s_standoffs_hold_its_shocks_clear_of_its_plate() {
        // A shock's eye is 6.75 wide, its axis 3.375 off the plate bolted flat, and the default
        // 1/10 shock reaches 16 mm from its axis (its collar and perch): the standoff, the washer
        // and half the eye set its axis 17 mm out, the widest a millimetre clear, at every scale.
        for n in [8.0, 10.0, 16.0, 28.0] {
            for grid in ["omi", "toy"] {
                let ctx = ctx_at(n);
                let plan = plan_at(json!({"kind": "tower", "grid": grid}), n).unwrap();
                let Shape::L(l) = &plan.shape else { panic!() };
                let so = l.standoff.as_ref().unwrap();
                let widest = shock::default_widest(&ctx).unwrap();
                let eye = Eye::for_m3(&ctx);
                assert!((so.axis - so.length - WASHER - eye.width / 2.0).abs() < 1e-9 && so.axis - widest >= SHOCK_CLEARANCE - 1e-9, "1/{n} {grid}: {so:?} for {widest}");
                assert!((so.clears - 2.0 * widest).abs() < 1e-9 && (so.length / 0.2 - (so.length / 0.2).round()).abs() < 1e-9, "1/{n} {grid}: {so:?}");
                // Its bore the screw's clearance, and a face on the bed round it.
                assert!((so.bore - 3.6).abs() < 1e-9 && (so.outside - ctx.bed_chamfer() - so.bore / 2.0 - ctx.bed_chamfer()) / 2.0 >= crate::kit::PRINT_FACE_MARGIN, "{so:?}");
            }
        }
        // The default shock's widest at 1/10 is 32 across: a 13.2 mm standoff.
        let plan = plan_at(json!({"kind": "tower"}), 10.0).unwrap();
        let Shape::L(l) = &plan.shape else { panic!() };
        assert_eq!(l.standoff.as_ref().map(|so| (so.length, so.clears)), Some((13.2, 32.0)));
        // A wider shock given takes a longer one; a shock thin enough clears the plate on its eye.
        let wide = plan_at(json!({"kind": "tower", "shock_diameter": 40}), 10.0).unwrap();
        let Shape::L(w) = &wide.shape else { panic!() };
        assert!(w.standoff.as_ref().unwrap().axis >= 21.0 - 1e-9, "{w:?}");
        let thin = plan_at(json!({"kind": "tower", "shock_diameter": 5}), 10.0).unwrap();
        let Shape::L(t) = &thin.shape else { panic!() };
        assert!(t.standoff.is_none());
        // Just over that, a millimetre's sleeve rather than a ring.
        let six = plan_at(json!({"kind": "tower", "shock_diameter": 6}), 10.0).unwrap();
        let Shape::L(s) = &six.shape else { panic!() };
        assert_eq!(s.standoff.as_ref().map(|so| so.length), Some(1.0));
        // As the run places them: on the top row's outer pilots, out along +Y from the plate's
        // face; the screw reaches through the eye, the washer, the standoff and the plate.
        let mut h = crate::tests::Fake::default();
        let out = super::super::execute(&mut h, "bracket", &json!({"kind": "tower"})).unwrap();
        let standoff = h.comps.iter().find(|c| c.name == "Shock standoff 13.2").unwrap();
        let mut at: Vec<[f64; 6]> = standoff.placed.iter().map(|(_, m)| {
            let m = m.clone().unwrap();
            [m[3], m[7], m[11], m[2], m[6], m[10]]
        }).collect();
        at.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let top = l.upright.iter().map(|q| q[1]).fold(f64::NEG_INFINITY, f64::max);
        assert_eq!(at, vec![[-10.0, plan.thickness, top, 0.0, 1.0, 0.0], [10.0, plan.thickness, top, 0.0, 1.0, 0.0]]);
        assert_eq!(out["tower_mm"]["standoff"], json!({"length": 13.2, "outside": 6.8, "bore": 3.6, "shock_axis_from_plate": 17.075, "clears_shock": 32.0}));
        let screw = 6.75 + WASHER + 13.2 + plan.thickness;
        assert!(screw > 25.0 && screw <= 30.0 && out["hardware"][0].as_str().unwrap().starts_with("M3 × 30 screws"), "{}", out["hardware"]);
    }

    #[test]
    fn a_tower_grows_to_hold_its_rows_and_refuses_too_many_for_its_height() {
        // At 1/28 a 50 mm tower is 18; its three rows of shock holes need more.
        let plan = plan_at(json!({"kind": "tower"}), 28.0).unwrap();
        let Shape::L(l) = &plan.shape else { panic!() };
        // Three rows of three across.
        assert_eq!(l.upright.len(), 9);
        let low = l.upright.iter().map(|q| q[1]).fold(f64::INFINITY, f64::min);
        assert!(low - l.upright_d / 2.0 - plan.thickness >= plan.fillet + 0.3 - 1e-9, "{l:?}");
        assert!(matches!(plan_at(json!({"kind": "tower", "height": 30, "holes_b": 4}), 10.0), Err(Failure::Input("holes_b", _))));
    }

    #[test]
    fn a_servo_mount_holds_the_case_between_its_posts_and_its_holes_clear_of_it() {
        for key in ["standard", "micro"] {
            for grid in ["omi", "toy"] {
                let plan = plan_at(json!({"kind": "servo", "servo": key, "grid": grid}), 10.0).unwrap();
                let Shape::Servo(m) = &plan.shape else { panic!() };
                let s = m.servo;
                // The case's length, the compensation and the loose fit between the posts.
                assert!((2.0 * m.inner - s.body[0] - 0.75).abs() < 1e-9);
                for q in s.ear_holes() {
                    assert!(q[0].abs() - m.pilot / 2.0 - m.inner >= 1.0 - 1e-9 && m.outer - q[0].abs() - m.pilot / 2.0 >= EDGE - 1e-9, "{key}: {q:?}");
                }
                let r = plan.holes.diameter / 2.0;
                for q in &m.holes {
                    assert!(q[1].abs() - r >= s.body[1] / 2.0 + 1.0 - 1e-9, "{key} {grid}: {q:?}");
                    // On the grid: a whole number of pitches from each other.
                    let k = (q[1] - m.holes[0][1]) / plan.grid.pitch;
                    assert!((k - k.round()).abs() < 1e-9);
                }
            }
        }
    }

    #[test]
    fn a_tube_clamp_is_snug_on_its_tube_and_its_ears_hold_the_nut() {
        let plan = plan_at(json!({"kind": "clamp"}), 10.0).unwrap();
        let Shape::Clamp(cl) = &plan.shape else { panic!() };
        // 8 at 1/10, the snug fit and the compensation.
        assert!((cl.bore - 8.35).abs() < 1e-9, "{cl:?}");
        // 1.2 of wall between the bore and the screw, the nut's pocket inside the ears.
        assert!((cl.at[0] - cl.screw / 2.0 - cl.bore / 2.0 - 1.2).abs() < 1e-9);
        assert!(cl.at[0] + hex_bridge(cl.nut) + 1.2 <= cl.ears[1] + 1e-9 && cl.at[1] + cl.nut / 2.0 + 1.0 <= cl.height);
        // The tab's holes behind the ring, clear of its bore.
        assert!(cl.tab.iter().all(|q| q[0].hypot(q[1]) - plan.holes.diameter / 2.0 > cl.bore / 2.0 + 1.0));
    }

    #[test]
    fn every_kind_leaves_a_face_on_the_bed_with_a_wide_chamfer_and_at_1_28() {
        for n in [10.0, 28.0] {
            for foot in [0.2, 0.3] {
                let mut ctx = ctx_at(n);
                ctx.printer.elephant_foot = foot;
                let c = ctx.bed_chamfer();
                for kind in ["angle", "channel", "gusset", "clamp", "post", "tower", "servo", "bumper"] {
                    for grid in ["omi", "toy"] {
                        let e = entry();
                        let values = json!({"kind": kind, "grid": grid});
                        let p = Params::check(&e, &values).unwrap();
                        let plan = plan(&p, &ctx).unwrap();
                        let r = plan.holes.diameter / 2.0;
                        // The face the builder marks, as it draws it.
                        let (face, a, b): (Vec<Piece>, P, P) = match &plan.shape {
                            Shape::L(l) => {
                                let w = l.width / 2.0;
                                let mut f = vec![rect([-w + c, -l.lying_len + c], [w - c, plan.thickness - c])];
                                f.extend(l.lying.iter().map(|&q| circle(q, r + c)));
                                (f, l.lying[0], [l.lying[0][0], plan.thickness - c])
                            }
                            Shape::Channel(ch) => {
                                let half = ch.inside / 2.0 + plan.thickness;
                                let mut f = vec![rect([-ch.width / 2.0 + c, -half + c], [ch.width / 2.0 - c, half - c])];
                                f.extend(ch.xs.iter().map(|&x| circle([x, 0.0], r + c)));
                                (f, [ch.xs[0], 0.0], [ch.xs[0], -half + c])
                            }
                            Shape::Gusset { legs, centres } => {
                                let (pa, pb) = ([f64::from(legs[0] - 1) * plan.grid.pitch, 0.0], [0.0, f64::from(legs[1] - 1) * plan.grid.pitch]);
                                let mut f = hull(&[[0.0, 0.0], pa, pb], plan.edge - c);
                                f.extend(centres.iter().map(|&q| circle(q, r + c)));
                                (f, [0.0, 0.0], [pa[0] / 2.0, pb[1] / 2.0])
                            }
                            Shape::Clamp(cl) => {
                                let mut f = hull(&cl.tab, plan.edge - c);
                                f.extend(cl.tab.iter().map(|&q| circle(q, r + c)));
                                (f, cl.tab[0], cl.tab[1])
                            }
                            Shape::Post(post) => {
                                let holes = [[-plan.grid.pitch, 0.0], [plan.grid.pitch, 0.0]];
                                let mut f = hull(&holes, post.bar - c);
                                f.extend(holes.iter().map(|&q| circle(q, r + c)));
                                (f, holes[0], [0.0, 0.0])
                            }
                            Shape::Servo(m) => {
                                let mut f = vec![rect([-m.half[0] + c, -m.half[1] + c], [m.half[0] - c, m.half[1] - c])];
                                f.extend(m.holes.iter().map(|&q| circle(q, r + c)));
                                (f, [0.0, 0.0], [0.0, -m.holes[0][1].abs()])
                            }
                            Shape::Bumper { length, radius } => {
                                let p = plan.grid.pitch;
                                let mut f = hull(&[[-length / 2.0 + radius, 0.0], [length / 2.0 - radius, 0.0]], radius - c);
                                f.extend([[-p / 2.0, 0.0], [p / 2.0, 0.0]].iter().map(|&q| circle(q, r + c)));
                                (f, [-p / 2.0, 0.0], [p / 2.0, 0.0])
                            }
                            Shape::Steering { .. } => unreachable!(),
                        };
                        let at = face_point(&face, a, b, "thickness").unwrap_or_else(|_| panic!("1/{n} foot {foot}: {kind} {grid} has no face"));
                        assert!(crate::outline::clearance(&face, at) >= PRINT_FACE_MARGIN - 1e-9, "1/{n} {kind} {grid}");
                    }
                }
            }
        }
    }

    #[test]
    fn brackets_refuse_what_cannot_be_built() {
        let refused = |values: Value, n: f64| match plan_at(values.clone(), n) {
            Err(Failure::Input(field, _)) => field,
            other => panic!("{values}: {other:?}"),
        };
        assert_eq!(refused(json!({"across": 20, "holes": 1}), 8.0), "across");
        assert_eq!(refused(json!({"kind": "channel", "holes": 20, "pitch": 15}), 10.0), "holes");
        assert_eq!(refused(json!({"kind": "gusset", "holes": 1}), 10.0), "holes");
        assert_eq!(refused(json!({"fixing": "screw", "screw": "M4"}), 28.0), "screw");
        assert_eq!(refused(json!({"fixing": "custom", "hole": 9}), 10.0), "hole");
        assert_eq!(refused(json!({"thickness": 1}), 10.0), "thickness");
        assert_eq!(refused(json!({"pitch": 4}), 10.0), "pitch");
        assert_eq!(refused(json!({"kind": "post", "post_diameter": 3}), 10.0), "post_diameter");
        assert_eq!(refused(json!({"kind": "channel", "height": 5}), 10.0), "height");
    }
}
