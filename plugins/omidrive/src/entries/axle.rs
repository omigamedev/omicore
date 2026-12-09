//! The axle: a live beam with the differential inside and its half-shafts in the tubes, a portal
//! beam whose ends drop the wheels on a gear pair, a dead beam whose stubs carry free-turning
//! hubs, or a driven stub axle for an independent corner. The plan, section 6.2, `axle`; the
//! visual plan's `p-axle` card.
//!
//! The beam's housing splits on the plane through the axle and the pinion, in an upper and a lower
//! half that each print on that face: their domes rise from the bed, and every hollow inside (the
//! differential's chamber, the bearings' seats, the half-shafts' bore, the pinion's) is drawn with
//! a pointed roof, 45° each side, as a teardrop's, so nothing bridges. Four M3 screws join the
//! halves through bosses beside the tubes, so the housing opens to service the differential. The
//! differential is the differential command's, its bevel ring at the side; its pinion runs on a
//! shaft in two bearings back to back in the neck. The half-shafts are D shafts lying on their
//! flat, on the wheel hex's axle (5 mm on a 12 mm hex): OmiWheels' pinned hex goes on their ends,
//! its pin through their cross hole and a screw and washer in their end; at the wheel end they run
//! in two bearings, the largest the table has for their bore, as OmiChassis' knuckle takes them.
//! Link mounts stand on the halves: lugs for 3- and 4-link suspensions and a panhard bar.
//!
//! A portal's half-shaft ends in a gear box at each end: the box (its floor outboard, the wheel's
//! stub through it) and its cover (inboard), screwed together, each shaft in a bearing in each.
//! The cover's spigot, pointed above and below as the housing's hollows are, sits in the
//! housing's end, so the box cannot turn about the axle.
//!
//! The axle's frame: the axle along Z, the pinion forward along +X, down along +Y; on the XZ plane
//! (its default) the axle runs along the design's Y, its pinion forward along X, up along Z.

use super::differential::{self, bearing_for, largest_bearing_for, spin_for, Diff, Layout, Outdrive};
use omicore::hardware::BEARINGS;
use super::gears::Spur;
use super::{circle, extrude, extrude_again, extrude_kept, readme, round, screw_between, short, warn, Ctx, Held, Op};
use crate::drive;
use crate::{Failure, Host};
use omicore::bore::print_backlash;
use omicore::grain::{self, Grain};
use omicore::hardware::{self, Bearing, Clearance, Size};
use omicore::kit::{teardrop, Tip};
use omicore::model::{Place, Run};
use omicore::outline::{moved, Move, Piece, P};
use omicore::schema::{choice, flag, int, num, opt, Entry, Opt, Params, When};
use omicore::shaft::{Profile, Section};
use omicore::sketch::{Plane, Sketch};
use omicore::wheel::{Hex, HEXES};
use serde_json::{json, Value};
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI, SQRT_2};

const KINDS: [Opt; 4] = [
    opt("beam", "Live beam").tip("The differential inside, half-shafts out to the wheels").image("pictures/axle-beam.png"),
    opt("portal", "Portal beam").tip("Ends that drop the wheels on gears: more clearance, more reduction").image("pictures/axle-portal.png"),
    opt("dead", "Dead beam").tip("Stubs at its ends for free-turning hubs: an undriven axle").image("pictures/axle-dead.png"),
    opt("stub", "Stub axle").tip("A driven stub in a knuckle's bearings, a dogbone cup inboard").image("pictures/axle-stub.png"),
];

const LINKS: [Opt; 4] = [
    opt("none", "None").tip("No mounts").image("pictures/links-none.png"),
    opt("3link", "3-link").tip("Two lower lugs and one upper").image("pictures/links-3link.png"),
    opt("4link", "4-link").tip("Two lower lugs and an upper fin, a link screwed into each end").image("pictures/links-4link.png"),
    opt("panhard", "Panhard").tip("Two lower lugs and a panhard bar's").image("pictures/links-panhard.png"),
];

/// The planes the other commands' parts lie on, whose choices the axle shares.
const PLANES: [Opt; 3] = [opt("XY", "XY (axis along Z)"), opt("XZ", "XZ (axis along Y)"), opt("YZ", "YZ (axis along X)")];

const HEX: [Opt; 6] = [
    opt("auto", "From the scale").tip("The hex nearest 12 mm at 1/10"),
    opt("7", "7 mm (Ø4 axle)").tip("1/24"),
    opt("12", "12 mm (Ø5 axle)").tip("1/10"),
    opt("14", "14 mm (Ø5 axle)").tip("1/10 monster trucks"),
    opt("17", "17 mm (Ø8 axle)").tip("1/8"),
    opt("24", "24 mm (Ø12 axle)").tip("1/5 and large monster trucks"),
];

pub fn entry() -> Entry {
    let beam = || When::NoneOf("kind", &["stub"]);
    let live = || When::NoneOf("kind", &["dead", "stub"]);
    let portal = || When::Is("kind", "portal");
    let mut f = vec![
        choice("kind", "Axle", "beam", &KINDS).help("A live, portal or dead beam, or a driven stub for a knuckle").link(readme::AXLES).section("Axle"),
        num("track", "Track (mm, 0 = from the scale)", 0.0, 0.0, 400.0).help("Hex face to hex face, in mm. 0: 190 at 1/10, scaled").when(beam()),
        num("tube", "Tube Ø (mm, 0 = from the scale)", 0.0, 0.0, 40.0).help("The tubes' outside, in mm. 0: 16 at 1/10, scaled").when(beam()),
        choice("hex", "Wheel hex", "auto", &HEX).help("OmiWheels' hex on the ends: the shafts follow it, 5 mm on a 12 mm hex").link(readme::AXLES),
        choice("links", "Link mounts", "4link", &LINKS).help("What the suspension's links mount to, on M3").when(beam()),
        num("knuckle", "Knuckle (mm, 0 = its bearings')", 0.0, 0.0, 40.0).help("OmiChassis' knuckle's thickness, in mm, that the stub runs through. 0: its two bearings and 2.4").when(When::Is("kind", "stub")),
        int("portal_in", "Portal gear on the half-shaft", 12, 8, 40).help("The half-shaft's gear: 12 to 24 makes 2:1").link(readme::PORTALS).when(portal()).section("Portal"),
        int("portal_out", "Portal gear on the wheel", 24, 8, 60).help("The wheel's gear, m (z₁ + z₂) / 2 below").when(portal()),
        num("portal_module", "Portal module (mm, 0 = from the scale)", 0.0, 0.0, 3.0).help("In mm. 0: 1 at 1/10, scaled").when(portal()),
    ];
    f.extend(differential::ring_fields(Some(live())));
    f.extend(differential::inside_fields(Some(live())).into_iter().enumerate().map(|(i, x)| if i == 0 { x.section("Differential") } else { x }));
    f.extend([
        flag("bushings", "Printed bushings", false).help("Printed bushings instead of ball bearings: for slow axles").link(readme::AXLES).section("Build").when(beam()),
        flag("steel_shafts", "Steel shafts", false).help("Bought steel D shafts instead of printed ones"),
        choice("plane", "Plane", "XZ", &PLANES).help("XZ runs the axle along Y, its pinion along X, up along Z").section("Placement"),
        flag("joints", "Joints: the wheels turn", true).help("Drive the pinion and the wheels turn; drive side gear A on its case to differentiate"),
    ]);
    super::entry("axle", "Axle", "Axle", f)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Beam,
    Portal,
    Dead,
    Stub,
}

/// A lug the links bolt to: where its middle is along the axle, which way it points (+1 down, −1
/// up), and whether its bolt runs fore and aft (a panhard bar's) or across.
///
/// A lug stands from the split as its half prints, across the layers, and the links bend it at
/// its root: its sides flare out at 45° from its hole's round down to `foot` either side of its
/// middle, then run straight down to the split, into the bosses beside the tube where they are
/// (the flare widens it towards the bed, so it prints as before); and the plate is thickened
/// ([`lug_plate`]) until its root carries across the layers what the plain plate carried along
/// them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lug {
    pub z: f64,
    pub dir: f64,
    pub fore_aft: bool,
    /// From the axle's axis to the lug's root: the tube's radius, or the pumpkin's peak.
    pub root: f64,
    /// Along the axle: a plate's thickness, or a fin's length, whose ends the 4-link's upper links
    /// bolt to.
    pub length: f64,
    /// A fin: an M3 bolt runs through it along the axle, the upper links' rod ends on its ends.
    pub fin: bool,
    /// From the axis to the hole's middle, and the half width at the split the flare reaches.
    pub top: f64,
    pub foot: f64,
}

/// A lug's width at its hole: 8 mm at 1/10, and wide enough for three printed lines of wall each
/// side of its bolt's hole (`clear`), which lies in the layers and is pushed open.
fn lug_width(ctx: &Ctx, clear: f64) -> f64 {
    let least = clear + 2.0 * grain::WALL_LINES * ctx.printer.line;
    ctx.scale.size(8.0, 6.0, 0.5).max((least * 2.0 - 1e-9).ceil() / 2.0)
}

/// A lug's width at its root: its flare's, or its foot's where that stops short.
fn lug_root(lug: &Lug, w: f64) -> f64 {
    2.0 * lug.foot.min(w / 2.0 + lug.top - lug.root)
}

/// The plate a lug's flare lets it be: the least thickness, from `plain` up in tenths, whose root
/// `width` wide carries across the layers, at the profile's share, what a plain plate `w` wide and
/// `plain` thick carried along them: bent in its plane (t W² against t₀ w²) and across it (W t²
/// against w t₀²). With no share across the layers (TPU), the plain plate.
pub fn lug_plate(material: &str, w: f64, width: f64, plain: f64) -> f64 {
    let Some((share, _)) = grain::across(material) else { return plain };
    let ratio = width / w;
    let need = plain * (1.0 / (share * ratio * ratio)).max((1.0 / (share * ratio)).sqrt()).max(1.0);
    (need * 10.0 - 1e-6).ceil() / 10.0
}

/// A portal's gear drop, the +Z end's (the −Z end's is turned half round about the vertical).
#[derive(Clone, Debug)]
pub struct Portal {
    pub upper: Spur,
    pub lower: Spur,
    /// How far below the half-shaft (along +Y) the wheel's axis is.
    pub drop: f64,
    /// The outline of the box and its cover: its radii round the half-shaft's axis and the wheel's,
    /// and the box's wall.
    pub r_up: f64,
    pub r_down: f64,
    pub wall: f64,
    /// Along the axle: the box's floor (outboard), the gears' chamber, the cover's plate (inboard).
    pub floor: f64,
    pub depth: f64,
    pub cover: f64,
    /// The cover's face to the chamber; the housing ends a cover's thickness inboard of it.
    pub z_c: f64,
    /// The cover's spigot in the housing's end: its radius (pointed above and below) and length,
    /// and the socket's radius.
    pub spigot_r: f64,
    pub spigot_l: f64,
    pub socket_r: f64,
    pub bearing: Bearing,
    /// The bearings' seats, and the lips they stop at.
    pub seat: f64,
    pub lip: f64,
    /// The M2 screws that join the box and its cover, round the wheel's axis: where, the box's
    /// pilot and the cover's clearance.
    pub screws: Vec<P>,
    pub pilot: f64,
    pub clear: f64,
}

#[derive(Clone, Debug)]
pub struct Neck {
    /// The pinion's chamber: its radius, from just inside the pinion's toe to just past its heel,
    /// so the housing round the carrier bearing's seat beside it stays whole.
    pub chamber_r: f64,
    pub chamber_from: f64,
    pub chamber_end: f64,
    /// The pocket its two bearings sit in back to back, and its radius.
    pub pocket: (f64, f64),
    pub seat: f64,
    pub end: f64,
    /// The neck's radius: a wall over the chamber's and the pocket's pointed roofs.
    pub r: f64,
    pub shaft: Section,
    pub shaft_from: f64,
    pub shaft_to: f64,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub kind: Kind,
    pub hex: Hex,
    pub track: f64,
    pub tube: f64,
    pub shaft: Section,
    pub steel: bool,
    pub bushings: bool,
    pub diff: Option<Diff>,
    /// Where the hex's inner face is, less half a millimetre: the housing's end, or a portal box's
    /// floor's outer face.
    pub end: f64,
    /// The housing's ends along the axle, and its end housings' radius and length.
    pub house: f64,
    pub end_r: f64,
    pub end_l: f64,
    pub wheel_bearing: Bearing,
    pub diff_bearing: Bearing,
    /// The half-shafts' bore through the housing, before its roof.
    pub bore: f64,
    /// The differential's chamber along the axle, the radius the ring and the case's flange need
    /// with their clearance, and the pumpkin's outside.
    pub chamber: (f64, f64),
    pub chamber_r: f64,
    pub pumpkin: (f64, f64),
    pub pumpkin_r: f64,
    /// The chamber's teardrop along the axle round the case's body: its radius.
    pub case_r: f64,
    /// The chamber's bands round the ring and the case's flange, turned about the axle, their roofs
    /// tents along it: each tent's top and middle, (r, z), and the flat it stops at, as long as the
    /// printer bridges.
    pub tents: Vec<(f64, f64)>,
    pub flat: f64,
    /// How far the chamber's roofs may reach from the axis in the lower half and in the upper: a
    /// wall under the pumpkin's round, and under the upper half's, which stands `grow` higher
    /// where the roofs need more (none at the defaults; the lower half is kept to the ground's
    /// clearance).
    pub room: [f64; 2],
    pub grow: f64,
    /// How much higher the chamber's roofs needed the round to stand: the upper half's `grow`,
    /// but where a link mount stands on its round, which keeps main's height (then both halves
    /// bridge further, said in a warning).
    pub need: f64,
    /// Where the pinion's axis crosses the axle.
    pub z_apex: f64,
    pub pinion_bearing: Option<Bearing>,
    pub neck: Option<Neck>,
    pub lugs: Vec<Lug>,
    /// The bosses beside the tubes the M3 screws join the halves through: where, their radius, the
    /// upper half's clearance, the lower's pilot, and the screws' length.
    pub bosses: Vec<P>,
    pub boss_r: f64,
    pub boss_clear: f64,
    pub boss_pilot: f64,
    pub screw: f64,
    /// The half-shafts (or the dead axle's stubs): from `inner` out to `outer` along the axle.
    pub inner: f64,
    pub outer: f64,
    /// A stub axle's knuckle's thickness, and the Coupling command's dogbone cup on its inner end.
    pub knuckle: f64,
    pub cup: Option<(super::coupling::Plan, super::coupling::Bone)>,
    pub portal: Option<Portal>,
    pub warnings: Vec<String>,
}

/// The hex the form asks for.
fn hex_of(p: &Params, ctx: &Ctx) -> Hex {
    match p.choice("hex") {
        "auto" => Hex::for_scale(ctx.scale),
        s => Hex::find(s.parse().unwrap_or(12.0)).unwrap_or(HEXES[1]),
    }
}

/// A teardrop's half on one side of the split, pointing away from it: `up` +Y, else −Y. A
/// pointed roof at 45° each side, as the halves print on the split face.
fn half_tear(r: f64, up: bool) -> Vec<Piece> {
    let c = r * FRAC_1_SQRT_2;
    let pieces = vec![
        Piece::Arc { c: [0.0, 0.0], a: [round(r), 0.0], b: [round(c), round(c)] },
        Piece::Line(vec![[round(c), round(c)], [0.0, round(SQRT_2 * r)], [round(-c), round(c)]]),
        Piece::Arc { c: [0.0, 0.0], a: [round(-c), round(c)], b: [round(-r), 0.0] },
        Piece::Line(vec![[round(-r), 0.0], [round(r), 0.0]]),
    ];
    if up {
        pieces
    } else {
        pieces.iter().map(Piece::mirrored).collect()
    }
}

/// A teardrop's half as [`half_tear`], its point cut flat at `cap` from the split where it would
/// reach further: a short bridge, where a round housing leaves no room for the whole point.
fn half_tear_capped(r: f64, cap: f64, up: bool) -> Vec<Piece> {
    let apex = SQRT_2 * r;
    let c = r * FRAC_1_SQRT_2;
    if cap >= apex - 1e-9 || cap <= c {
        return half_tear(r, up);
    }
    let x = round(apex - cap);
    let pieces = vec![
        Piece::Arc { c: [0.0, 0.0], a: [round(r), 0.0], b: [round(c), round(c)] },
        Piece::Line(vec![[round(c), round(c)], [x, round(cap)], [-x, round(cap)], [round(-c), round(c)]]),
        Piece::Arc { c: [0.0, 0.0], a: [round(-c), round(c)], b: [round(-r), 0.0] },
        Piece::Line(vec![[round(-r), 0.0], [round(r), 0.0]]),
    ];
    if up {
        pieces
    } else {
        pieces.iter().map(Piece::mirrored).collect()
    }
}

/// The radius of the pinion shaft's bore through the neck's outer wall: loose round the shaft.
fn neck_bore(n: &Neck, ctx: &Ctx) -> f64 {
    let pr = &ctx.printer;
    (n.shaft.size + pr.fit_loose + pr.hole_comp) / 2.0 + 0.3
}

/// Where a joining screw's boss can stand, the housing seen from above its split, in the
/// bosses' (x, along the axle) frame. Each outline is `[x from, x to, z from, z to]`.
struct ScrewRoom {
    /// Along the axle, each stretch of the housing round it and its radius: the tubes, the end
    /// housings and the pumpkin, the lower's and the upper's (grown).
    lower: Vec<(f64, f64, f64)>,
    upper: Vec<(f64, f64, f64)>,
    /// The hollows the screws' holes keep two lines of wall from: the bore, the seats and the
    /// differential's chamber round the axle, and the neck's (the pinion's chamber, its bearings'
    /// pocket, its shaft's bore).
    hollows: Vec<[f64; 4]>,
    neck_hollows: Vec<[f64; 4]>,
    /// The neck at the split, a boss stands against, and at the bosses' tops, over a head's seat.
    neck_foot: Option<[f64; 4]>,
    neck_top: Option<[f64; 4]>,
    /// The lugs' plates, from the split out.
    lugs: Vec<[f64; 4]>,
    /// The housing's outline, which a boss stays inside.
    outline: [f64; 4],
    boss: f64,
    hole: f64,
    head: f64,
    top: f64,
    wall: f64,
}

/// From `c` to the outline `r`, nought inside it.
fn to_outline(c: P, r: &[f64; 4]) -> f64 {
    let dx = (r[0] - c[0]).max(c[0] - r[1]).max(0.0);
    let dz = (r[2] - c[1]).max(c[1] - r[3]).max(0.0);
    dx.hypot(dz)
}

/// The least |x| of the circle round `c` of radius `r` between `z0` and `z1` along the axle, if it
/// reaches there.
fn least_x(c: P, r: f64, z0: f64, z1: f64) -> Option<f64> {
    let dz = (z0 - c[1]).max(c[1] - z1).max(0.0);
    (dz < r).then(|| (c[0].abs() - (r * r - dz * dz).sqrt()).max(0.0))
}

impl ScrewRoom {
    fn of(a: &Plan, ctx: &Ctx) -> ScrewRoom {
        let (h, el, er, t) = (a.house, a.end_l, a.end_r, a.tube);
        let ends = [(-h, -h + el, er), (-h, h, t), (h - el, h, er)];
        let mut lower = ends.to_vec();
        let mut upper = ends.to_vec();
        let (seat, length) = end_seat(a, ctx);
        let mut hollows = vec![[-a.bore, a.bore, -h, h], [-seat, seat, -h, -h + length], [-seat, seat, h - length, h]];
        if let Some(d) = &a.diff {
            lower.push((a.pumpkin.0, a.pumpkin.1, a.pumpkin_r));
            upper.push((a.pumpkin.0, a.pumpkin.1, a.pumpkin_r + a.grow));
            let (cs, pb, room) = (carrier_seat(a, ctx), d.bearing.width_shielded, a.room[0].max(a.room[1]));
            hollows.push([-cs, cs, a.chamber.0 - pb, a.chamber.1 + pb]);
            hollows.push([-room, room, a.chamber.0, a.chamber.1]);
        }
        let (mut neck_hollows, mut neck_foot, mut neck_top, mut reach) = (Vec::new(), None, None, 0.0);
        if let Some(n) = &a.neck {
            let za = a.z_apex;
            let nb = neck_bore(n, ctx);
            let mid = (n.chamber_from + n.chamber_end) / 2.0;
            neck_hollows = vec![
                [n.chamber_from, n.chamber_end, za - n.chamber_r, za + n.chamber_r],
                [mid, n.pocket.1, za - n.seat, za + n.seat],
                [n.pocket.1, n.end + 1.0, za - nb, za + nb],
            ];
            neck_foot = Some([0.0, n.end, za - n.r, za + n.r]);
            neck_top = (n.r > t).then(|| {
                let half = (n.r * n.r - t * t).sqrt();
                [0.0, n.end, za - half, za + half]
            });
            reach = n.end;
        }
        let w = lug_width(ctx, a.boss_clear);
        let lugs = a
            .lugs
            .iter()
            .map(|l| match (l.fore_aft, l.fin) {
                (true, _) => [-l.length / 2.0, l.length / 2.0, l.z - l.foot, l.z + l.foot],
                (_, true) => [-w / 2.0, w / 2.0, l.z - l.length / 2.0, l.z + l.length / 2.0],
                _ => [-l.foot, l.foot, l.z - l.length / 2.0, l.z + l.length / 2.0],
            })
            .collect();
        let widest = upper.iter().map(|s| s.2).fold(0.0, f64::max);
        let head = hardware::Head::Iso4762.dims(Size::M3).diameter / 2.0 + 0.25;
        ScrewRoom {
            lower,
            upper,
            hollows,
            neck_hollows,
            neck_foot,
            neck_top,
            lugs,
            outline: [-widest, widest.max(reach), -h, h],
            boss: a.boss_r,
            hole: a.boss_clear.max(a.boss_pilot) / 2.0,
            head,
            top: t,
            wall: ctx.printer.min_wall(),
        }
    }

    /// The neck stands over the boss at `c`: its hole comes within two lines of the neck's
    /// hollows, or runs up into the neck over the boss's top (main's was closed there).
    fn under_neck(&self, c: P) -> bool {
        self.neck_hollows.iter().any(|r| to_outline(c, r) - self.hole < self.wall - 1e-9) || self.neck_top.is_some_and(|r| to_outline(c, &r) < self.hole - 1e-9)
    }

    /// A boss at `c` stands free: inside the housing's outline and joined to it by half a
    /// millimetre at the split, its hole two lines of wall from every hollow and from the lugs'
    /// plates, nothing of the upper half over its screw head's seat, nor another's head there.
    fn free(&self, c: P, others: &[P]) -> bool {
        let o = &self.outline;
        let inside = c[0] - self.boss >= o[0] - 1e-9 && c[0] + self.boss <= o[1] + 1e-9 && c[1] - self.boss >= o[2] - 1e-9 && c[1] + self.boss <= o[3] + 1e-9;
        let joined = self.lower.iter().any(|&(z0, z1, r)| least_x(c, self.boss - 0.5, z0, z1).is_some_and(|x| x <= r + 1e-9))
            || self.neck_foot.is_some_and(|r| to_outline(c, &r) <= self.boss - 0.5 + 1e-9);
        let walled = self.hollows.iter().chain(&self.neck_hollows).chain(&self.lugs).all(|r| to_outline(c, r) - self.hole >= self.wall - 1e-9);
        let seat = self.upper.iter().all(|&(z0, z1, r)| r <= self.top || least_x(c, self.head, z0, z1).is_none_or(|x| x * x + self.top * self.top >= r * r - 1e-9))
            && self.neck_top.is_none_or(|r| to_outline(c, &r) >= self.head - 1e-9);
        let apart = others.iter().all(|b| (b[0] - c[0]).hypot(b[1] - c[1]) >= 2.0 * self.head - 1e-9);
        inside && joined && walled && seat && apart
    }

    /// The free place nearest `from`: on a half-millimetre grid, then to a twentieth round the
    /// nearest found.
    fn nearest(&self, from: P, others: &[P]) -> Option<P> {
        let near = |best: &mut Option<(f64, P)>, c: P| {
            let d = (c[0] - from[0]).hypot(c[1] - from[1]);
            if self.free(c, others) && best.is_none_or(|b| d < b.0 - 1e-12) {
                *best = Some((d, c));
            }
        };
        let o = &self.outline;
        let mut best = None;
        let (nx, nz) = (((o[1] - o[0]) / 0.5).ceil() as i32, ((o[3] - o[2]) / 0.5).ceil() as i32);
        for i in 0..=nx {
            for j in 0..=nz {
                near(&mut best, [round(o[0] + 0.5 * f64::from(i)), round(o[2] + 0.5 * f64::from(j))]);
            }
        }
        let (_, c) = best?;
        for i in -10..=10 {
            for j in -10..=10 {
                near(&mut best, [round(c[0] + 0.05 * f64::from(i)), round(c[1] + 0.05 * f64::from(j))]);
            }
        }
        best.map(|b| b.1)
    }
}

/// The differential chamber's flat roofs, as a share of the printer's bridge: short of it by enough
/// that the slicer's and the check's measures of them stay under it.
const CHAMBER_FLAT: f64 = 0.9;

/// The clearance round the differential's case and ring in its chamber, mm.
const CHAMBER_CLEAR: f64 = 1.5;

/// The lowest tent along the axle over the corners `pts`, (r, z), each with `clear` round it: a
/// flat `flat` long, its sides 45° down from its ends. Its top and its middle, (T, z).
///
/// A corner under the flat needs T ≥ r + clear; one beside it, under a side, T ≥ r + clear·√2 +
/// its distance past the flat's end. The tent over a segment between two corners is highest at one
/// of them, so the corners are enough. T is convex in the middle: found by golden section.
fn tent(pts: &[P], clear: f64, flat: f64) -> (f64, f64) {
    let top = |zc: f64| pts.iter().map(|p| (p[0] + clear).max(p[0] + clear * SQRT_2 + (p[1] - zc).abs() - flat / 2.0)).fold(f64::MIN, f64::max);
    let (mut a, mut b) = pts.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p[1]), b.max(p[1])));
    let g = (5f64.sqrt() - 1.0) / 2.0;
    for _ in 0..100 {
        let (c, d) = (b - g * (b - a), a + g * (b - a));
        if top(c) <= top(d) {
            b = d;
        } else {
            a = c;
        }
    }
    let zc = (a + b) / 2.0;
    (top(zc), zc)
}

/// Where the falling side of the tent `l` meets the rising side of `r`, along the axle.
fn meet(l: (f64, f64), r: (f64, f64), flat: f64) -> f64 {
    (l.0 + l.1 + flat / 2.0 - r.0 + r.1 - flat / 2.0) / 2.0
}

/// The tents over the ring (`ring`, its section's corners) and the case's flange (`flange`),
/// [`tent`]. Where their sides meet no lower than half a millimetre under the lower one's top,
/// the printer would find no wall to bridge that one's flat to: one tent over both.
fn tents(ring: &[P], flange: &[P], clear: f64, flat: f64) -> Vec<(f64, f64)> {
    let (a, b) = (tent(ring, clear, flat), tent(flange, clear, flat));
    let (l, r) = if a.1 <= b.1 { (a, b) } else { (b, a) };
    let valley = l.0 - (meet(l, r, flat) - l.1 - flat / 2.0).max(0.0);
    if valley > l.0.min(r.0) - 0.5 { vec![tent(&[ring, flange].concat(), clear, flat)] } else { vec![a, b] }
}

/// The half section, (r, z), of the chamber's bands, turned about the axle between `z0` and `z1`:
/// under the `tents`, from `foot` (inside the teardrop round the case) up, and no further out than
/// `room`, where a tent too high for it has a longer flat.
fn band_section(tents: &[(f64, f64)], flat: f64, z0: f64, z1: f64, foot: f64, room: f64) -> Vec<P> {
    let r_at = |z: f64| tents.iter().map(|&(t, zc)| t - ((z - zc).abs() - flat / 2.0).max(0.0)).fold(foot, f64::max).min(room);
    // Each tent's corners, where it meets the foot and the room, and where one tent's side meets
    // the next's.
    let mut zs = vec![z0, z1];
    for &(t, zc) in tents {
        let (s, e) = (zc - flat / 2.0, zc + flat / 2.0);
        zs.extend([s, e, s - (t - foot), e + (t - foot)]);
        if t > room {
            zs.extend([s - (t - room), e + (t - room)]);
        }
        for &other in tents {
            zs.push(meet((t, zc), other, flat));
        }
    }
    let mut zs: Vec<f64> = zs.into_iter().filter(|z| (z0..=z1).contains(z)).collect();
    zs.sort_by(f64::total_cmp);
    zs.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    let mut pts = vec![[round(foot - 1.0), round(z0)]];
    pts.extend(zs.iter().map(|&z| [round(r_at(z)), round(z)]));
    pts.push([round(foot - 1.0), round(z1)]);
    // Drop the corners on a straight line.
    let mut out: Vec<P> = Vec::new();
    for p in pts {
        if out.len() >= 2 {
            let (a, b) = (out[out.len() - 2], out[out.len() - 1]);
            if ((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])).abs() < 1e-4 {
                out.pop();
            }
        }
        if out.last().is_none_or(|q| (q[0] - p[0]).abs() > 1e-9 || (q[1] - p[1]).abs() > 1e-9) {
            out.push(p);
        }
    }
    out
}

/// The flat the teardrop of radius `r` round the case stops at, from the split: its point where a
/// wall under it is within `room`, else a flat `flat` across whose corners are; else the highest
/// whose corners are, a longer flat.
fn case_cap(r: f64, flat: f64, room: f64) -> f64 {
    let apex = SQRT_2 * r;
    if apex <= room + 1e-5 {
        apex
    } else if (flat / 2.0).hypot(apex - flat / 2.0) <= room + 1e-9 {
        apex - flat / 2.0
    } else {
        // A corner h up the roof x + y = √2 r is √((√2 r − h)² + h²) out: room at
        // h = r / √2 ± √((room² − r²) / 2).
        r * FRAC_1_SQRT_2 + ((room * room - r * r).max(0.0) / 2.0).sqrt()
    }
}

/// How far beyond the split, in degrees, the chamber's bands are turned either side, through the
/// air outside the half.
const BANDS_PAST: f64 = 10.0;

/// How far under the teardrop's point or flat the bands' roofs stop: so far that the teardrop
/// takes the top off each band's round, which would otherwise be a round hole's roof lying down.
const UNDER_POINT: f64 = 0.2;

/// A half's chamber, its roofs inside `room` from the axis: the teardrop round the case, as wide as
/// its point under a wall lets it and no narrower than the case with its clearance needs (`case`),
/// its radius and the flat it stops at; and the bands' half section, their tents stopped under it.
fn chamber_in(a: &Plan, room: f64) -> (f64, f64, Vec<P>) {
    let r = round(a.case_r.max(room * FRAC_1_SQRT_2));
    let cap = round(case_cap(r, a.flat, room));
    (r, cap, band_section(&a.tents, a.flat, a.chamber.0, a.chamber.1, a.case_r - 1.0, cap - UNDER_POINT))
}

/// Whether a half's chamber inside `room` prints: the teardrop's flat across no longer than the
/// printer bridges, and every tent under its point.
fn chamber_fits(a: &Plan, room: f64) -> bool {
    let r = a.case_r.max(room * FRAC_1_SQRT_2);
    let cap = case_cap(r, a.flat, room);
    2.0 * (SQRT_2 * r - cap) <= a.flat + 1e-6 && a.tents.iter().all(|t| t.0 <= cap - UNDER_POINT + 1e-9)
}

/// A half's chamber, the lower's (`upper` false) or the upper's: [`chamber_in`] its room.
fn roofs(a: &Plan, upper: bool) -> (f64, f64, Vec<P>) {
    chamber_in(a, a.room[usize::from(upper)])
}

/// The longest flat along the axle on the roofs of the chamber's bands, [`bands`]: none at their
/// foot, inside the teardrop round the case, a millimetre out from their inner side.
fn band_flat(bands: &[P]) -> f64 {
    let foot = bands.iter().map(|p| p[0]).fold(f64::MAX, f64::min) + 1.0;
    bands.windows(2).filter(|w| (w[0][0] - w[1][0]).abs() < 1e-9 && w[0][0] > foot + 1e-6).map(|w| (w[1][1] - w[0][1]).abs()).fold(0.0, f64::max)
}

/// Both halves' teardrops together: a circle pointed at 45° above and below, the shape a portal
/// cover's spigot has to sit in the housing's end without turning.
fn lemon(r: f64) -> Vec<Piece> {
    let c = round(r * FRAC_1_SQRT_2);
    let apex = round(SQRT_2 * r);
    vec![
        Piece::Arc { c: [0.0, 0.0], a: [c, -c], b: [c, c] },
        Piece::Line(vec![[c, c], [0.0, apex], [-c, c]]),
        Piece::Arc { c: [0.0, 0.0], a: [-c, c], b: [-c, -c] },
        Piece::Line(vec![[-c, -c], [0.0, -apex], [c, -c]]),
    ]
}

/// The turn of the wheel's gear (`z2` teeth), its axis along +Y from the half-shaft's (`z1`), at
/// which its teeth go between the half-shaft gear's, that gear turned by `upper`: where one has a
/// tooth's middle at their contact the other has a gap's. Both turns are of a tooth's middle,
/// about +Z from +X.
pub fn mesh_turn(z1: u32, z2: u32, upper: f64) -> f64 {
    let (z1, z2) = (f64::from(z1), f64::from(z2));
    let pitch = 2.0 * PI / z2;
    (pitch * (z1 / 4.0 - upper * z1 / (2.0 * PI) - 0.5 - z2 / 4.0)).rem_euclid(pitch)
}

/// The axle the form asks for. A track from the scale grows, a scale's step at a time, until the
/// differential and the ends fit; one typed is refused when they do not.
pub fn plan(p: &Params, ctx: &Ctx) -> Result<Plan, Failure> {
    if p.num("track") > 0.0 {
        return plan_on(p, ctx, p.num("track"));
    }
    let mut track = ctx.scale.size(190.0, 40.0, 1.0);
    loop {
        match plan_on(p, ctx, track) {
            Err(Failure::Input("track", _)) if track < 400.0 => track = round(track + ctx.scale.size(10.0, 4.0, 1.0)),
            other => return other,
        }
    }
}

/// The axle on a track of `track` mm.
fn plan_on(p: &Params, ctx: &Ctx, track: f64) -> Result<Plan, Failure> {
    let pr = &ctx.printer;
    let mut warnings = Vec::new();
    let kind = match p.choice("kind") {
        "portal" => Kind::Portal,
        "dead" => Kind::Dead,
        "stub" => Kind::Stub,
        _ => Kind::Beam,
    };
    let hex = hex_of(p, ctx);
    let s = hex.axle;
    let shaft = Section::new(Profile::D, s, 0.0);
    // A stub axle's bearings are OmiChassis' knuckle's, the largest for the axle; a beam's own, at
    // its ends, are the ones nearest 2.2 times the axle across (MR115 on 5 mm, 684 on 4).
    let wheel_bearing = if kind == Kind::Stub {
        largest_bearing_for(s)
    } else {
        BEARINGS.iter().filter(|b| (b.bore - s).abs() < 1e-9).min_by(|a, b| (a.outer - 2.2 * s).abs().total_cmp(&(b.outer - 2.2 * s).abs())).copied()
    }
    .ok_or_else(|| Failure::Input("hex", format!("finds no bearing for its {s} mm axle in the table")))?;
    let diff_bearing = bearing_for(s).unwrap_or(wheel_bearing);
    let steel = p.flag("steel_shafts");
    let bushings = p.flag("bushings") && kind != Kind::Stub;
    let bore = round((s + pr.fit_loose + pr.hole_comp) / 2.0 + 0.5);
    // A tube from the scale is at least the bore and a 2 mm wall; one typed is checked below.
    let given_tube = p.num("tube");
    let tube = round(if given_tube > 0.0 { given_tube / 2.0 } else { (ctx.scale.size(16.0, 8.0, 0.5) / 2.0).max(bore + 2.0) });
    if kind != Kind::Stub && tube < bore + 2.0 {
        return Err(Failure::Input("tube", format!("is {} mm: the half-shafts' {} mm bore needs a tube of {} at least", short(2.0 * tube), short(2.0 * bore), short(2.0 * (bore + 2.0)))));
    }
    // The wheel end: the hex's outer face at half the track; the housing (or the portal box's
    // floor) ends half a millimetre inside its inner face.
    let end = round(track / 2.0 - hex.thickness - 0.5);
    let b_w = wheel_bearing.width_shielded;
    let wall = 2.4f64.max(5.0 * pr.line);
    let knuckle = if p.num("knuckle") > 0.0 { p.num("knuckle") } else { round(2.0 * b_w + 2.4) };
    let m3_clear = hardware::compensated(Size::M3.clearance(Clearance::Medium), pr.hole_comp);
    let m3_pilot = hardware::machine_screw_cad_hole(Size::M3, hardware::ENGAGEMENT, pr.hole_comp).unwrap_or(2.6);
    let mut plan = Plan {
        kind,
        hex,
        track,
        tube,
        shaft,
        steel,
        bushings,
        diff: None,
        end,
        house: end,
        end_r: round((SQRT_2 * ctx.press(if kind == Kind::Dead { s } else { wheel_bearing.outer }) / 2.0 + wall).max(tube)),
        end_l: ctx.layers(2.0 * b_w + 1.2),
        wheel_bearing,
        diff_bearing,
        bore,
        chamber: (0.0, 0.0),
        chamber_r: 0.0,
        pumpkin: (0.0, 0.0),
        pumpkin_r: 0.0,
        case_r: 0.0,
        tents: Vec::new(),
        flat: 0.0,
        room: [0.0; 2],
        grow: 0.0,
        need: 0.0,
        z_apex: 0.0,
        pinion_bearing: None,
        neck: None,
        lugs: Vec::new(),
        bosses: Vec::new(),
        boss_r: round(m3_clear / 2.0 + 2.0),
        boss_clear: round(m3_clear),
        boss_pilot: round(m3_pilot),
        screw: 0.0,
        inner: 0.0,
        outer: round(track / 2.0 - 0.3),
        knuckle,
        cup: None,
        portal: None,
        warnings: Vec::new(),
    };
    if pr.material.as_str() == "PLA" {
        warnings.push("an axle carries the car's weight and its gears heat as they work: PETG, nylon or PC, not PLA".into());
    }
    if kind == Kind::Stub {
        let entry = super::coupling::entry();
        let values = json!({"kind": "dogbone", "bore_a": s, "bore_a_shape": "d", "bore_b": s, "bore_b_shape": "d", "fix": "set_screw"});
        let cp = Params::check(&entry, &values)?;
        let cup = super::coupling::plan(&cp, ctx)?;
        let bone = cup.bone.ok_or_else(|| Failure::Input("hex", "makes no dogbone cup".into()))?;
        warnings.extend(cup.warnings.iter().cloned());
        plan.cup = Some((cup, bone));
        plan.warnings = warnings;
        return Ok(plan);
    }
    // A portal's box and cover at each end: the box's floor half a millimetre inside the hex, the
    // gears' chamber, the cover, then the housing's end with the cover's spigot in it.
    if kind == Kind::Portal {
        let (z1, z2) = (p.int("portal_in"), p.int("portal_out"));
        let m = differential::module_of(p.num("portal_module"), ctx, 1.0);
        let face = ctx.layers(6.0 * m);
        let key = shaft.bore(pr.fit_snug + pr.hole_comp);
        let upper = Spur::new(format!("Axle portal gear z{z1} m{}", short(m)), z1, m, 20.0, print_backlash(m), face, key);
        let lower = Spur::new(format!("Axle portal gear z{z2} m{}", short(m)), z2, m, 20.0, print_backlash(m), face, key);
        // Each gear drawable, and a wall of 0.9 mm between its D bore and its roots.
        for (gear, field, z) in [(&upper, "portal_in", z1), (&lower, "portal_out", z2)] {
            gear.check(field, field, 0.0)?;
            if key.reach() + 0.9 > gear.root() {
                return Err(Failure::Input(field, format!("is {z}: at module {} its roots are {} mm from its axis, too close round the {} mm shaft; more teeth or a coarser module", short(m), short(round(gear.root())), short(s))));
            }
        }
        let drop = round(drive::portal_drop(m, z1, z2));
        let bearing = diff_bearing;
        let bw = bearing.width_shielded;
        let seat = round(if bushings { (s + pr.fit_sliding + pr.hole_comp) / 2.0 } else { ctx.press(bearing.outer) / 2.0 });
        let lip = round(if bushings { seat } else { (bearing.outer - 1.5) / 2.0 });
        if drop < 2.0 * seat + 1.6 {
            return Err(Failure::Input("portal_in", format!("and portal_out drop the wheel {} mm: its bearing's seat and the half-shaft's need {} between their axes; more teeth or a coarser module", short(drop), short(2.0 * seat + 1.6))));
        }
        let floor = ctx.layers(bw + 1.2);
        let cover = ctx.layers(bw + 1.2);
        let depth = round(face + 1.0);
        let z_c = round(end - floor - depth);
        let house = round(z_c - cover);
        let spigot_r = round((lip + 2.0).max(bore + 2.4));
        let spigot_l = round((2.0 * bw).max(6.0));
        let socket_r = round(spigot_r + (pr.fit_snug + pr.hole_comp) / 2.0);
        let end_r = round(socket_r * SQRT_2 + wall);
        let end_l = ctx.layers(spigot_l + 1.5);
        let pilot = hardware::machine_screw_cad_hole(Size::M2, hardware::ENGAGEMENT, pr.hole_comp).unwrap_or(1.8);
        let clear = hardware::compensated(Size::M2.clearance(Clearance::Medium), pr.hole_comp);
        let wall_p = round((pilot + 2.4).max(wall));
        let r_up = round((upper.tip() + 1.0 + wall_p).max(end_r).max(seat + wall_p));
        let r_down = round((lower.tip() + 1.0 + wall_p).max(seat + wall_p));
        let at = round(r_down - wall_p / 2.0);
        let screws = vec![[at, drop], [-at, drop], [0.0, round(drop + at)]];
        plan.house = house;
        plan.end_r = end_r;
        plan.end_l = end_l;
        plan.portal = Some(Portal { upper, lower, drop, r_up, r_down, wall: wall_p, floor, depth, cover, z_c, spigot_r, spigot_l, socket_r, bearing, seat, lip, screws, pilot: round(pilot), clear: round(clear) });
    }
    let (house, end_l) = (plan.house, plan.end_l);
    if matches!(kind, Kind::Beam | Kind::Portal) {
        let mut spec = differential::inside_spec(p, ctx);
        spec.layout = Layout::Side;
        spec.ring_teeth = p.int("ring_teeth");
        spec.ring_module = p.num("ring_module");
        spec.pinion_teeth = Some(p.int("pinion_teeth"));
        spec.outdrive = Outdrive::Shafts;
        spec.shaft = s;
        spec.outboard = 0.0;
        spec.tag = "Axle diff";
        spec.pinion_bearings = true;
        let d = differential::plan(&spec, ctx)?;
        let differential::Ring::Bevel(ring) = &d.ring else { unreachable!() };
        let Some(differential::Ring::Bevel(pinion)) = &d.pinion else { unreachable!() };
        let c = &d.case;
        // The chamber round the case and the ring, its ends at the carrier bearings on the
        // half-shafts, which the case's ends bear on.
        let z0 = -(c.h[0] + ring.height() + 0.5);
        let z1 = c.h[1] + 0.5;
        let chamber_r = round(ring.outside().max(c.flange.0) + CHAMBER_CLEAR);
        let pb = d.bearing.width_shielded;
        plan.diff_bearing = d.bearing;
        plan.chamber = (round(z0), round(z1));
        plan.chamber_r = chamber_r;
        plan.pumpkin = (round(z0 - pb - 1.2), round(z1 + pb + 1.2));
        // A round pumpkin, low under the differential. Inside it a teardrop along the axle round
        // the case's body, pointed where the wall under the pumpkin's top allows, else stopped at a
        // flat the printer bridges across it. The ring and the case's flange reach further out, so
        // far that a teardrop round them would rise through the pumpkin's top (#82: main's flat
        // across it was a 12 mm bridge): round them the chamber is turned about the axle instead,
        // as wide as they need, its roof a tent along the axle, 45° down either side of a flat the
        // printer bridges along it, from wall to wall. All of it under the pumpkin's round by a
        // wall, as on main; where a large case or a long flange need more, the upper half's round
        // stands higher by the least that lets them, and the lower half, kept to the ground's
        // clearance, bridges further under its roof (said in a warning).
        plan.pumpkin_r = round(chamber_r + wall + 3.0);
        plan.flat = CHAMBER_FLAT * pr.bridge;
        // The teardrop no narrower than the case with its clearance needs (as wide as its point
        // under a wall lets it, [`chamber_in`]: the same whatever the case, while the case is small
        // enough, so an edit to the case leaves its sketch alone).
        plan.case_r = round(c.r_out + CHAMBER_CLEAR);
        // The ring stands on the case's end at −Z, its back face on it; the flange round the split.
        let ring_pts: Vec<P> = ring.corners.iter().map(|p| [p[0].min(ring.outside()), -c.h[0] - p[1]]).collect();
        let (r_fl, t_fl) = c.flange;
        let (g, cone) = (c.ring_gap / 2.0, r_fl - c.r_out);
        let flange_pts = [[c.r_out, -g - t_fl - cone], [r_fl, -g - t_fl], [r_fl, g + t_fl], [c.r_out, g + t_fl + cone]];
        plan.tents = tents(&ring_pts, &flange_pts, CHAMBER_CLEAR, plan.flat);
        let low = plan.pumpkin_r - wall;
        if !chamber_fits(&plan, low) {
            // The least growth that fits, to a hundredth.
            let (mut lo, mut hi) = (0.0, 1.0);
            while !chamber_fits(&plan, low + hi) {
                hi *= 2.0;
            }
            for _ in 0..40 {
                let mid = (lo + hi) / 2.0;
                if chamber_fits(&plan, low + mid) {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            plan.grow = (hi * 100.0).ceil() / 100.0;
        }
        // A 3-link's or a 4-link's upper mount stands on the upper half's round, its bolt where
        // main has it for every input: the round keeps main's height there, and bridges as the
        // lower half does. A link's eye beside that bolt reaches about to main's round already
        // (the mount's top round, w / 2 about the bolt, meets it), so a round standing higher
        // would take the eye's swing (#82).
        let need = plan.grow;
        plan.need = need;
        let upper_mount = kind != Kind::Dead && matches!(p.choice("links"), "3link" | "4link");
        if upper_mount {
            plan.grow = 0.0;
        }
        plan.room = [low, round(low + plan.grow)];
        if need > 0.0 {
            let (r, cap, b) = roofs(&plan, false);
            let across = 2.0 * (SQRT_2 * r - cap);
            let along = band_flat(&b);
            let worst = if across > along { format!("{} mm across it round the case", short(round(across))) } else { format!("{} mm along it round the ring or the flange", short(round(along))) };
            warnings.push(if upper_mount {
                format!("The differential's chamber needs {} mm more than the pumpkin's wall leaves over it: the round stays where main has it, under the upper link mount, and both halves bridge {worst} under their roofs, more than the printer's {} mm", short(need), short(pr.bridge))
            } else {
                format!("The differential's chamber needs {} mm more than the pumpkin's wall leaves over it: the upper half's round stands that much higher, and the lower half, kept to the ground's clearance, bridges {worst} under its roof, more than the printer's {} mm", short(need), short(pr.bridge))
            });
        }
        let tube_from = |z: f64| z.abs() + ctx.scale.size(5.0, 2.0, 0.5) <= house - end_l;
        if !tube_from(plan.pumpkin.0) || !tube_from(plan.pumpkin.1) {
            return Err(Failure::Input("track", format!("is {} mm: the differential's housing alone is {} long and the ends need {} each; a wider track", short(track), short(plan.pumpkin.1 - plan.pumpkin.0), short(end - house + end_l + 5.0))));
        }
        // The pinion's neck at the ring's apex, along +X: its chamber round the pinion, then its
        // shaft's two bearings back to back in one pocket against the neck's outer wall. The
        // pinion's thrust, which a straight bevel's always is, away from its apex, holds them
        // there through a shim washer behind it.
        let shaft_d = d.pinion_bore.size;
        let pinion_bearing = largest_bearing_for(shaft_d).ok_or_else(|| Failure::Input("pinion_teeth", format!("gives the pinion a {} mm shaft that no bearing of the table takes", short(shaft_d))))?;
        let pbw = pinion_bearing.width_shielded;
        let chamber_end = round(pinion.apex() + 0.5);
        let pocket = (chamber_end, round(chamber_end + 2.0 * pbw));
        let neck_end = round(pocket.1 + 1.2);
        let neck_chamber = round(pinion.outside() + 1.0);
        let seat = round(if bushings { (shaft_d + pr.fit_sliding + pr.hole_comp) / 2.0 } else { ctx.press(pinion_bearing.outer) / 2.0 });
        let neck = Neck {
            chamber_r: neck_chamber,
            chamber_from: round(pinion.apex() - pinion.height() - 0.5),
            chamber_end,
            pocket,
            seat,
            end: neck_end,
            r: round(SQRT_2 * neck_chamber.max(seat) + wall),
            shaft: Section::new(Profile::D, shaft_d, 0.0),
            shaft_from: round(pinion.apex() - pinion.height() + 0.5),
            shaft_to: round(neck_end + (2.0 * shaft_d).max(10.0)),
        };
        if neck.pocket.1 < plan.pumpkin_r + 0.5 {
            return Err(Failure::Input("pinion_teeth", format!("puts the pinion's bearings inside the pumpkin: its {} mm reach is less than the housing's {} mm; a larger pinion", short(neck.pocket.1), short(plan.pumpkin_r))));
        }
        plan.z_apex = round(-c.h[0] - ring.apex());
        plan.pinion_bearing = Some(pinion_bearing);
        plan.neck = Some(neck);
        plan.inner = d.stubs.first().map_or_else(|| inner_of(&d), |st| st.inner);
        plan.diff = Some(d);
    } else {
        // A dead beam's stubs are pressed into its ends, the tube between them long enough for the
        // bosses that join the halves to stand apart.
        let least = 2.0 * (plan.boss_r + 1.0);
        if house - end_l < least {
            return Err(Failure::Input("track", format!("is {} mm: a dead beam's ends need {} each, and the tube between them {} at least; a wider track", short(track), short(end_l), short(round(least)))));
        }
        plan.inner = round(house - end_l);
    }
    // Lugs for the links: the lower ones on the tubes, the upper on the pumpkin; and the bosses
    // the screws join the halves through, beside the tubes outboard of the lower lugs.
    // The lower lugs and the bosses beside them midway along the tubes, outside the pumpkin's
    // longer side, the same either side.
    let tube_end = house - end_l;
    let pumpkin_reach = plan.pumpkin.1.max(-plan.pumpkin.0).max(0.0);
    let z_l = round((pumpkin_reach + tube_end) / 2.0);
    // The upper lug on the upper half's round, where main has it unless that round stands higher.
    let (root_low, root_up) = (tube, (plan.pumpkin_r + plan.grow).max(tube));
    let thick = ctx.layers(ctx.scale.size(3.0, 2.4, 0.2));
    let lug = |z: f64, dir: f64, fore_aft: bool, root: f64| Lug { z, dir, fore_aft, root, length: thick, fin: false, top: 0.0, foot: 0.0 };
    let lower_pair = [lug(-z_l, 1.0, false, root_low), lug(z_l, 1.0, false, root_low)];
    plan.lugs = match (p.choice("links"), kind) {
        ("none", _) => Vec::new(),
        ("3link" | "4link", Kind::Dead) => vec![lower_pair[0], lower_pair[1], lug(-z_l, -1.0, false, root_low), lug(z_l, -1.0, false, root_low)],
        ("3link", _) => vec![lower_pair[0], lower_pair[1], lug(round((plan.pumpkin.0 + plan.pumpkin.1) / 2.0), -1.0, false, root_up)],
        ("4link", _) => {
            // One fin along the pumpkin's peak, the two upper links screwed into its ends.
            let fin = Lug { length: round(plan.pumpkin.1 - plan.pumpkin.0 - 8.0), fin: true, ..lug(round((plan.pumpkin.0 + plan.pumpkin.1) / 2.0), -1.0, false, root_up) };
            vec![lower_pair[0], lower_pair[1], fin]
        }
        _ => {
            // A panhard bar's at the −Z tube's end, by its end housing.
            let w = ctx.scale.size(8.0, 6.0, 0.5);
            let z = round(-tube_end + w / 2.0 + 0.5);
            if z + w / 2.0 > -pumpkin_reach {
                return Err(Failure::Input("links", format!("is a panhard, whose lug finds no room on a {} mm tube between the pumpkin and the end: a wider track", short(round(tube_end - pumpkin_reach)))));
            }
            vec![lower_pair[0], lower_pair[1], lug(z, -1.0, true, root_low)]
        }
    };
    // Beside the tubes, their round clear of the lugs' plates under them.
    let bx = round((tube + plan.boss_r - 0.5).max(ctx.scale.size(8.0, 6.0, 0.5) / 2.0 + plan.boss_r + 0.5));
    plan.bosses = vec![[bx, -z_l], [-bx, -z_l], [bx, z_l], [-bx, z_l]];
    plan.screw = screw_between(tube + (tube - 1.0).min(9.0), 2.0 * tube - 0.5);
    // Each lug's flare and plate: its sides 45° out from the hole's round, w / 2 beside its middle at
    // its top, to the root's height; beside a boss on to just short of the boss's screw hole, two
    // lines of wall left round it.
    let w0 = ctx.scale.size(8.0, 6.0, 0.5);
    let w = lug_width(ctx, plan.boss_clear);
    for lug in &mut plan.lugs {
        lug.top = round(lug.root + ctx.scale.size(7.0, 5.0, 0.5) - w0 / 2.0);
        let flare = w / 2.0 + lug.top - lug.root;
        let by_boss = !lug.fore_aft && !lug.fin && plan.bosses.iter().any(|b| (b[1] - lug.z).abs() < 1e-9);
        lug.foot = if by_boss { round((bx - plan.boss_clear.max(plan.boss_pilot) / 2.0 - pr.min_wall()).max(flare)) } else { round(flare) };
        // On the upper half the screws' heads sit on the bosses: where the flank would rise over a
        // boss's top under one, the lug stops half a millimetre short of the head.
        let head = bx - hardware::Head::Iso4762.dims(Size::M3).diameter / 2.0 - 0.5;
        if by_boss && lug.dir < 0.0 && lug.top - (head - w / 2.0) > tube + 1e-9 {
            lug.foot = round(lug.foot.min(head));
        }
        if !lug.fin {
            lug.length = lug_plate(&pr.material, w0, lug_root(lug, w), thick);
        }
    }
    // A boss the pinion's neck stands over (on short tubes, portals from 1/14, beams from 1/18: its
    // hole within two lines of the neck's hollows, or running up into the neck; main's was closed
    // there) moves, both halves' together, to the nearest place where it is free.
    let room = ScrewRoom::of(&plan, ctx);
    for k in 0..plan.bosses.len() {
        if room.under_neck(plan.bosses[k]) {
            let others: Vec<P> = plan.bosses.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, b)| *b).collect();
            if let Some(at) = room.nearest(plan.bosses[k], &others) {
                plan.bosses[k] = at;
            }
        }
    }
    plan.warnings = warnings;
    Ok(plan)
}

/// Where a live axle's half-shafts start: in the side gears' hubs.
fn inner_of(d: &Diff) -> f64 {
    match (&d.side_hub, &d.cross, &d.side) {
        (Some(_), Some(c), _) => round(c.pin / 2.0 + 1.1),
        (None, _, Some(side)) => round(side.apex() - side.front_z() + 0.3),
        _ => 0.5,
    }
}

pub fn stems(a: &Plan) -> Vec<String> {
    let steel = if a.steel { " (steel)" } else { "" };
    let mut out = Vec::new();
    if a.kind == Kind::Stub {
        out.push(format!("Stub axle d {} x {}{steel}", short(a.shaft.size), short(stub_length(a))));
        out.push(format!("Stub axle cup {}", short(a.shaft.size)));
        return out;
    }
    out.push("Axle housing upper".to_string());
    out.push("Axle housing lower".to_string());
    if let Some(d) = &a.diff {
        out.extend(differential::stems(d));
    }
    let what = if a.kind == Kind::Dead { "Axle stub" } else { "Half-shaft" };
    out.push(format!("{what} d {} x {}{steel}", short(a.shaft.size), short(half_shaft_length(a))));
    if let Some(n) = &a.neck {
        out.push(format!("Axle pinion shaft d {} x {}{steel}", short(n.shaft.size), short(n.shaft_to - n.shaft_from)));
    }
    if let Some(po) = &a.portal {
        out.push(format!("Axle portal cover {}", short(po.drop)));
        out.push(format!("Axle portal box {}", short(po.drop)));
        out.push(po.upper.stem.clone());
        if po.lower.gear.teeth != po.upper.gear.teeth {
            out.push(po.lower.stem.clone());
        }
        out.push(format!("Axle wheel stub d {} x {}{steel}", short(a.shaft.size), short(wheel_stub_length(a, po))));
    }
    out
}

/// A half-shaft: from its side gear's hub out to the hex's outer face, or to its bearing in the
/// portal box's floor; a dead axle's stub from the bottom of its seat in the housing's end out.
fn half_shaft_length(a: &Plan) -> f64 {
    match &a.portal {
        Some(po) => round(a.end - po.floor + po.bearing.width_shielded - 0.3 - a.inner),
        None => round(a.outer - a.inner),
    }
}

/// Where a portal's wheel stub starts: in its bearing in the cover.
fn wheel_stub_from(po: &Portal) -> f64 {
    round(po.z_c - po.bearing.width_shielded + 0.3)
}

/// A portal's wheel stub: from its bearing in the cover out through the box's floor and the hex.
fn wheel_stub_length(a: &Plan, po: &Portal) -> f64 {
    round(a.outer - wheel_stub_from(po))
}

/// A driven stub axle: in the cup's bore, through the knuckle with a gap either side, and through
/// the hex but for 0.3 mm.
fn stub_length(a: &Plan) -> f64 {
    round(stub_cup_depth(a) + 0.5 + a.knuckle + 0.3 + a.hex.thickness - 0.3)
}

/// How far the stub goes into its cup: the dogbone cup's bore, as the Coupling command bores it,
/// but for half a millimetre.
fn stub_cup_depth(a: &Plan) -> f64 {
    a.cup.as_ref().map_or(6.0, |(c, _)| round(c.depths[0] - 0.5))
}

/// What a portal's build made at each end, the −Z end's first.
struct PortalParts {
    covers: [usize; 2],
    boxes: [usize; 2],
    uppers: [usize; 2],
    lowers: [usize; 2],
    stubs: [usize; 2],
}

pub fn build(host: &mut dyn Host, p: &Params, ctx: &Ctx) -> Result<Value, Failure> {
    let a = plan(p, ctx)?;
    let joints = p.flag("joints") && !ctx.preview;
    let stems = stems(&a);
    let mut out = json!({"settings": ctx.describe()});
    let mut held = Held::default();
    let mut run = ctx.start(host, &stems, p.choice("plane"))?;
    let mut names = stems.iter();
    let mut next = || names.next().cloned().unwrap_or_default();
    if a.kind == Kind::Stub {
        build_stub_axle(&mut run, ctx, &a, joints, &mut held, &mut next, &mut out)?;
        run.finish(&mut out)?;
        held.make(host, &mut out)?;
        return Ok(out);
    }
    // The housing's halves, each built in the axle's own frame, its split face on the bed.
    let (upper, _) = run.part(&next())?;
    build_half(&mut run, ctx, &a, false)?;
    let (lower, _) = run.part(&next())?;
    build_half(&mut run, ctx, &a, true)?;
    // The differential in the middle, turning on the lower half.
    let parts = match &a.diff {
        Some(d) => {
            let parts = differential::build(&mut run, ctx, d, Place::HOME, Some(lower), joints, &mut out)?;
            for _ in differential::stems(d) {
                next();
            }
            Some(parts)
        }
        None => None,
    };
    // The half-shafts (or the dead axle's stubs), their flats where the side gears' keys are.
    let (shaft, _) = run.part(&next())?;
    build_half_shaft(&mut run, ctx, &a)?;
    let flats = match &a.diff {
        Some(d) => differential::outdrive_flats(d),
        None => [[0.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
    };
    let orient = [Place::about_x(PI), Place::HOME];
    let mut shafts = Vec::new();
    for k in 0..2 {
        let z = if k == 0 { -a.inner } else { a.inner };
        let place = Place::about_z(spin_for(&orient[k], flats[k])).then(&orient[k]).then(&Place::shift([0.0, 0.0, z]));
        if k == 0 {
            run.place(shaft, place);
            shafts.push(shaft);
        } else {
            shafts.push(run.again(shaft, place)?);
        }
    }
    // The pinion's shaft, along +X through the pinion and its two bearings.
    let mut pinion_shaft = None;
    if let (Some(n), Some(d)) = (&a.neck, &a.diff) {
        let (ps, name) = run.part(&next())?;
        let bed = n.shaft.bed(ctx.lean());
        let length = round(n.shaft_to - n.shaft_from);
        if a.steel {
            extrude(&mut run, &name, "shaft", Plane::Across(0.0), &n.shaft.bore(0.0).outline([0.0, 0.0], 0.0), length, Op::New, json!({}))?;
        } else {
            extrude(&mut run, &name, "shaft", Plane::Across(0.0), &n.shaft.outline(bed), length, Op::New, json!({}))?;
            run.print_face([0.0, round(bed), round(length / 2.0)])?;
            run.layers(ctx.grain("lying on its flat").up(grain::Y).load(grain::twist("the shaft", grain::Z)));
        }
        // Its own Z along +X, its flat where the pinion's bore has it.
        let Some(differential::Ring::Bevel(pin)) = &d.pinion else { unreachable!() };
        let zp = f64::from(pin.gear.teeth);
        let pinion_place = Place::about_z(PI / zp).then(&Place::about_y(-FRAC_PI_2)).then(&Place::shift([pin.apex(), 0.0, a.z_apex]));
        let flat = pinion_place.direction([0.0, 1.0, 0.0]);
        let orient = Place::about_y(FRAC_PI_2);
        run.place(ps, Place::about_z(spin_for(&orient, flat)).then(&orient).then(&Place::shift([n.shaft_from, 0.0, a.z_apex])));
        pinion_shaft = Some(ps);
    }
    // The portals' covers, boxes, gears and the wheels' stubs.
    let mut portal = None;
    if let Some(po) = &a.portal {
        portal = Some(build_portal(&mut run, ctx, &a, po, &flats, &mut next)?);
    }
    if joints {
        // The housing stays where it is, and with it the portals' covers and boxes, and a dead
        // axle's stubs pressed in its ends.
        run.fixed(lower);
        let mut on_housing = vec![upper];
        if let Some(pp) = &portal {
            on_housing.extend(pp.covers);
            on_housing.extend(pp.boxes);
        }
        match &parts {
            Some(parts) => {
                held.hold(&run, parts.case, &parts.held);
                // Each half-shaft (and its portal gear) turns with its side gear, or the case.
                for k in 0..2 {
                    let mut with = vec![shafts[k]];
                    if let Some(pp) = &portal {
                        with.push(pp.uppers[k]);
                    }
                    held.hold(&run, parts.sides[k], &with);
                }
                if let (Some(ps), Some(pinion)) = (pinion_shaft, parts.pinion) {
                    held.hold(&run, pinion, &[ps]);
                }
            }
            None => on_housing.extend(&shafts),
        }
        held.hold(&run, lower, &on_housing);
        if let (Some(po), Some(pp)) = (&a.portal, &portal) {
            for k in 0..2 {
                // The half-shaft turns in its housing as well as with its side gear, a loop
                // through the case that SolidCraft moves as a whole: its joint's value is the
                // wheel end's own turn, the case's and the differential's together, and the wheel's
                // stub follows it the other way, z₁ / z₂ as far.
                let own = run.turns_about_own(shafts[k], Some(lower), [0.0; 3], [0.0, 0.0, 1.0]);
                run.name_joint(own, &format!("{} turn {}", run.parts()[shafts[k]].name, if k == 0 { "A" } else { "B" }));
                run.turns_on(pp.stubs[k], lower);
                held.hold(&run, pp.stubs[k], &[pp.lowers[k]]);
                run.geared(shafts[k], pp.stubs[k], f64::from(po.upper.gear.teeth), f64::from(po.lower.gear.teeth), false, false);
            }
        }
    }
    describe(&a, &mut out);
    run.finish(&mut out)?;
    held.make(host, &mut out)?;
    if out.get("joints").is_some() {
        out["motion_note"] = json!(match a.kind {
            Kind::Dead => "the housing stays where it is: OmiWheels' free-turning hubs turn on the stubs",
            Kind::Portal => "drive the pinion's joint: the case, both half-shafts and both wheel stubs turn; drive side gear A's joint on its case and the wheel ends turn opposite ways",
            _ => "drive the pinion's joint: the case and both half-shafts turn; drive side gear A's joint on its case and the wheel ends turn opposite ways",
        });
    }
    Ok(out)
}

/// A housing half, in the axle's frame, on one side of the split (`down`: +Y, the lower): the
/// tubes and end housings and the pumpkin, the neck half round its axis, the bosses with their
/// screws' holes (the upper's clearance, the lower's pilot), the lugs on its side, and the hollows
/// with their pointed roofs.
fn build_half(run: &mut Run, ctx: &Ctx, a: &Plan, down: bool) -> Result<(), Failure> {
    let pr = &ctx.printer;
    let name = run.body();
    let sign = if down { 1.0 } else { -1.0 };
    let tear = |r: f64| half_tear(r, down);
    // The tubes, the end housings and the pumpkin: half round the axle, through the half's side.
    let (h, el, er, t) = (a.house, a.end_l, a.end_r, a.tube);
    let mut profile = vec![[0.0, -h], [er, -h], [er, -h + el], [t, -h + el]];
    if a.diff.is_some() {
        let r = if down { a.pumpkin_r } else { a.pumpkin_r + a.grow };
        profile.extend([[t, a.pumpkin.0], [r, a.pumpkin.0], [r, a.pumpkin.1], [t, a.pumpkin.1]]);
    }
    profile.extend([[t, h - el], [er, h - el], [er, h], [0.0, h]]);
    let profile: Vec<P> = profile.into_iter().map(|p| [round(p[0]), round(p[1])]).collect();
    // SolidCraft's revolve turns its profile from the sketch's x towards −Y about +Z: from −X it
    // sweeps the lower half (+Y), from +X the upper.
    let plane = if down { Plane::AxialAt(PI) } else { Plane::Axial };
    let sketch = run.sketch(&Sketch::of(format!("{name} body profile"), plane, &[omicore::outline::polygon(&profile)]))?;
    run.feature("solid.revolve", json!({"sketch": sketch, "axis": "y", "angle": "180 deg", "operation": "new", "name": format!("{name} body"), "body_name": name}))?;
    let mut neck_sketch = None;
    if let Some(n) = &a.neck {
        // The neck, half round its axis along +X: round the pinion's chamber, then its bearings,
        // its outer wall; a wall over the pointed roofs of both. Drawn across its axis and pushed
        // along it, solid: its chamber, its pocket and the shaft's bore through its outer wall are
        // cut below, the bore pointed as the pocket is (revolved, it lay flat with a round roof,
        // #82), and only from the pocket out, as main's revolve left it: the pumpkin, its length
        // as on main, stays whole round the joining screws' holes beside it. The sketch draws the
        // bore's outline inside the neck's, which the bore's cut takes again.
        let nb = neck_bore(n, ctx);
        let (r, c, apex) = (round(n.r), round(nb * FRAC_1_SQRT_2), round(SQRT_2 * nb));
        let nb = round(nb);
        let neck = [
            Piece::Arc { c: [0.0, 0.0], a: [r, 0.0], b: [-r, 0.0] },
            Piece::Line(vec![[-r, 0.0], [-nb, 0.0]]),
            Piece::Arc { c: [0.0, 0.0], a: [-c, c], b: [-nb, 0.0] },
            Piece::Line(vec![[-c, c], [0.0, apex], [c, c]]),
            Piece::Arc { c: [0.0, 0.0], a: [nb, 0.0], b: [c, c] },
            Piece::Line(vec![[nb, 0.0], [r, 0.0]]),
            Piece::Line(vec![[-nb, 0.0], [nb, 0.0]]),
        ];
        let radial = if down { [0.0, 0.0, -1.0] } else { [0.0, 0.0, 1.0] };
        let plane = Plane::Custom { origin: [0.0, 0.0, a.z_apex], x: radial, y: [0.0, sign, 0.0] };
        neck_sketch = extrude_kept(run, &name, "neck", plane, &neck, round(n.end), Op::Join, json!({}))?.map(|s| (s, [0.0, round(apex / 2.0)]));
    }
    // The bosses beside the tubes, from the split out to the tubes' height, the screws' holes
    // through them: the upper half's for their clearance, the lower's for their thread.
    let split = Plane::Custom { origin: [0.0, 0.0, 0.0], x: [1.0, 0.0, 0.0], y: [0.0, 0.0, -sign] };
    let hole = if down { a.boss_pilot } else { a.boss_clear };
    let mut bosses = Vec::new();
    let mut holes = Vec::new();
    for b in &a.bosses {
        let at = [b[0], -sign * b[1]];
        bosses.push(circle(at, a.boss_r));
        bosses.push(circle(at, hole / 2.0));
        holes.push(json!({"point": at}));
    }
    let bosses = extrude_kept(run, &name, "bosses", split, &bosses, a.tube, Op::Join, json!({}))?;
    // The lugs for the links on this half's side.
    let w = lug_width(ctx, a.boss_clear);
    for (k, lug) in a.lugs.iter().filter(|l| (l.dir > 0.0) == down).enumerate() {
        let (top, half, foot) = (lug.top, round(w / 2.0), lug.foot);
        // Where the 45° flank meets the foot's straight side; a fin keeps its straight sides.
        let knee = if lug.fin { 0.0 } else { round(top - (foot - half)) };
        let (side, knee) = if lug.fin { (half, top) } else { (foot, knee) };
        let mut flank = vec![[-side, 0.0], [side, 0.0], [side, knee]];
        if knee < top - 1e-9 {
            flank.push([half, top]);
        }
        let mut back = vec![[-half, top]];
        if knee < top - 1e-9 {
            back.push([-side, knee]);
        }
        back.push([-side, 0.0]);
        let mut pieces = vec![Piece::Line(flank), Piece::Arc { c: [0.0, top], a: [half, top], b: [-half, top] }, Piece::Line(back)];
        // The bolt's hole, pointed upwards as the half prints, whichever way the lug points.
        pieces.extend(moved(&teardrop(a.boss_clear / 2.0, Tip::Pointed, pr.layer / 2.0), Move::at(0.0, [0.0, top])));
        if lug.fore_aft {
            // A panhard bar's: the lug's plate along the axle, its bolt fore and aft.
            let t = lug.length;
            let plane = Plane::Custom { origin: [round(-t / 2.0), 0.0, lug.z], x: [0.0, 0.0, 1.0], y: [0.0, sign, 0.0] };
            let dir = if down { json!({"direction": "negative"}) } else { json!({}) };
            extrude(run, &name, &format!("lug {}", k + 1), plane, &pieces, t, Op::Join, dir)?;
        } else {
            let pieces = if down { pieces } else { pieces.iter().map(Piece::mirrored).collect() };
            extrude(run, &name, &format!("lug {}", k + 1), Plane::Across(round(lug.z - lug.length / 2.0)), &pieces, lug.length, Op::Join, json!({}))?;
        }
    }
    // The hollows along the axle: the ends' seats (a portal's: the socket its cover's spigot sits
    // in), the half-shafts' bore between them, and round the differential its chamber and its
    // carrier bearings' seats. The bore stops where a seat starts: a pressed stub's seat or a
    // bushing is narrower than it.
    let (seat, length) = end_seat(a, ctx);
    // Each span of the bore from the first's sketch.
    let spans = bore_spans(a, length);
    let z0 = round(spans[0].0);
    let bore = extrude_kept(run, &name, "bore", Plane::Across(z0), &tear(a.bore), round(spans[0].1 - spans[0].0), Op::Cut, json!({}))?;
    if let Some(sketch) = bore {
        for (k, (from, to)) in spans.iter().enumerate().skip(1) {
            extrude_again(run, &name, &format!("bore {}", k + 1), &sketch, round(to - from), Op::Cut, json!({"start_offset": round(round(*from) - z0)}))?;
        }
    }
    // The two ends' seats from one sketch, the second started along the axle from the first's.
    let (z1, z2) = (round(-h - 1.0), round(h - length));
    let first = extrude_kept(run, &name, "end seat 1", Plane::Across(z1), &tear(seat), length + 1.0, Op::Cut, json!({}))?;
    if let Some(sketch) = first {
        extrude_again(run, &name, "end seat 2", &sketch, length + 1.0, Op::Cut, json!({"start_offset": round(z2 - z1)}))?;
    }
    if let Some(d) = &a.diff {
        // The teardrop round the case, drawn across the axle's middle and started at the
        // chamber's end: an edit to the case leaves its sketch alone.
        let (r, cap, _) = roofs(a, !down);
        extrude(run, &name, "chamber", Plane::Across(0.0), &half_tear_capped(r, cap, down), a.chamber.1 - a.chamber.0, Op::Cut, json!({"start_offset": a.chamber.0}))?;
        // The carrier bearings' seats either side, in one cut through the chamber: each bearing
        // stops at the pumpkin's end, the case's end bearing on its inner ring. Printed bushings:
        // the half-shafts slide in the housing there.
        let pb = d.bearing.width_shielded;
        extrude(run, &name, "carrier seats", Plane::Across(round(a.chamber.0 - pb)), &tear(carrier_seat(a, ctx)), round(a.chamber.1 - a.chamber.0 + 2.0 * pb), Op::Cut, json!({}))?;
    }
    if let Some(n) = &a.neck {
        // Along +X: the pinion's chamber and its bearings' pocket. The sketches' y is the side away
        // from the split. The pocket's cut starts midway along the chamber, which holds its
        // section, in the hollow.
        let radial = if down { [0.0, 0.0, -1.0] } else { [0.0, 0.0, 1.0] };
        let at = |x: f64| Plane::Custom { origin: [round(x), 0.0, a.z_apex], x: radial, y: [0.0, sign, 0.0] };
        let up = |r: f64| half_tear(r, true);
        extrude(run, &name, "pinion chamber", at(n.chamber_from), &up(n.chamber_r), round(n.chamber_end - n.chamber_from), Op::Cut, json!({}))?;
        let from = round((n.chamber_from + n.chamber_end) / 2.0);
        extrude(run, &name, "pinion bearings", at(from), &up(n.seat), round(n.pocket.1 - from), Op::Cut, json!({}))?;
        // The shaft's bore through the neck's outer wall, from the pocket's floor out past the
        // neck's end: the neck's sketch's bore.
        if let Some((sketch, inside)) = &neck_sketch {
            let from = round(n.pocket.1 - 0.01);
            extrude_again(run, &name, "pinion shaft bore", sketch, round(n.end - from + 1.0), Op::Cut, json!({"start_offset": from, "profiles": [{"point": inside}]}))?;
        }
    }
    if a.diff.is_some() {
        // Last, the chamber's bands round the ring and the flange, turned about the axle from
        // BANDS_PAST beyond the split to as far beyond it on the other side, through the air
        // outside the half: turned from the split itself, or before the pinion's pocket, whose
        // mouth a 100-tooth ring's bands reach, they left SolidCraft's boolean an intersection it
        // missed.
        let (_, _, bands) = roofs(a, !down);
        let beyond = BANDS_PAST.to_radians();
        let plane = if down { Plane::AxialAt(PI + beyond) } else { Plane::AxialAt(beyond) };
        let sketch = run.sketch(&Sketch::of(format!("{name} chamber bands profile"), plane, &[omicore::outline::polygon(&bands)]))?;
        run.feature("solid.revolve", json!({"sketch": sketch, "axis": "y", "angle": format!("{} deg", short(180.0 + 2.0 * BANDS_PAST)), "operation": "cut", "targets": [name], "name": format!("{name} chamber bands")}))?;
    }
    // Then the joining screws' holes again, from the bosses' sketch, through all the half has over
    // them: the pumpkin, its length main's, stands over a boss's hole on short tubes (1/24 portal,
    // 1/28), and joined after the bosses it closed part of the hole.
    if let Some(sketch) = &bosses {
        extrude_again(run, &name, "screw holes", sketch, 0.0, Op::Cut, json!({"through_all": true, "profiles": holes}))?;
    }
    // It prints on its split face: a point there on a tube's wall, between the bore and the
    // outside, midway along the tube, beside the lug there.
    let thick = a.lugs.iter().filter(|l| !l.fin).map(|l| l.length).fold(ctx.layers(ctx.scale.size(3.0, 2.4, 0.2)), f64::max);
    let z = round((a.pumpkin.1.max(0.0) + h - el) / 2.0 + thick / 2.0 + 1.5);
    run.print_face([round((a.bore + t) / 2.0), 0.0, z])?;
    run.layers(half_grain(ctx, a, down));
    Ok(())
}

/// A housing half's grain, on its split face, +Y or −Y up: its tubes and pumpkin lie along the axle;
/// the joining screws' bosses stand, squeezed by the screws, their threads standing in the lower's;
/// the bearings' seats lie along the axle and the pinion's neck, held by their walls; the lugs stand,
/// bent by the links, sized by their flare and plate, a fin by its length; their bolts lie.
fn half_grain(ctx: &Ctx, a: &Plan, down: bool) -> Grain {
    let pr = &ctx.printer;
    let up = if down { grain::Y } else { [0.0, -1.0, 0.0] };
    let mut g = ctx
        .grain("on its split face")
        .up(up)
        .load(grain::bend("the tubes", grain::Z))
        .load(grain::press("the bosses, squeezed by the joining screws", grain::Y));
    if down {
        g = g.load(grain::thread("the joining screws' pilots", grain::Y));
    }
    let (seat, length) = end_seat(a, ctx);
    if length > 0.0 {
        g = g.load(ctx.walled(grain::hoop("the ends' seats", grain::Z), a.end_r - seat));
    }
    if let Some(n) = &a.neck {
        g = g.load(ctx.walled(grain::hoop("the pinion's bearings' seat", grain::X), n.r - n.seat));
    }
    let w0 = ctx.scale.size(8.0, 6.0, 0.5);
    let w = lug_width(ctx, a.boss_clear);
    let plain = ctx.layers(ctx.scale.size(3.0, 2.4, 0.2));
    for lug in a.lugs.iter().filter(|l| (l.dir > 0.0) == down) {
        let (what, hole) = match (lug.fin, lug.fore_aft) {
            (true, _) => ("the upper fin", "the fin's bolt hole"),
            (_, true) => ("the panhard lug", "the panhard lug's bolt hole"),
            _ => ("the link lugs", "the link lugs' bolt holes"),
        };
        let bend = grain::bend(what, up);
        let width = lug_root(lug, w);
        let bend = if lug.fin {
            // A fin as long as the pumpkin: its root, its length by its width, far more than the
            // plate's.
            let ratio = (lug.length * w * w / (plain * w0 * w0)).min(w * lug.length * lug.length / (w0 * plain * plain));
            match grain::across(&pr.material) {
                Some((share, _)) if share * ratio >= 1.0 => bend.sized(format!("{} mm long, its root carries {:.0} times what a plain {} mm plate carried along the layers", short(lug.length), (share * ratio).floor(), short(plain))),
                _ => bend,
            }
        } else if lug.length >= lug_plate(&pr.material, w0, width, plain) - 1e-9 {
            bend.sized(format!("its sides flare at 45° to {} mm at its root and it is {} mm thick: across the layers it carries what the plain {} × {} mm lug carried along them", short(round(width)), short(lug.length), short(w0), short(plain)))
        } else {
            bend
        };
        let axis = if lug.fore_aft { grain::X } else { grain::Z };
        g = g.load(bend).load(ctx.walled(grain::hoop(hole, axis), w / 2.0 - a.boss_clear / 2.0));
    }
    g
}

/// The seat in each end of the housing, its radius and how far in it goes: a portal cover's
/// spigot's socket, a dead beam's pressed stub, a printed bushing, or two wheel bearings.
fn end_seat(a: &Plan, ctx: &Ctx) -> (f64, f64) {
    let pr = &ctx.printer;
    match (a.kind, &a.portal) {
        (_, Some(po)) => (po.socket_r, round(po.spigot_l + 0.3)),
        (Kind::Dead, _) => (round(ctx.press(a.shaft.size) / 2.0), a.end_l),
        _ if a.bushings => (round((a.shaft.size + pr.fit_sliding + pr.hole_comp) / 2.0), round(2.0 * a.wheel_bearing.width_shielded)),
        _ => (round(ctx.press(a.wheel_bearing.outer) / 2.0), round(2.0 * a.wheel_bearing.width_shielded)),
    }
}

/// Where along the axle the half-shafts' bore runs, the end seats `length` long: between them,
/// and with printed bushings out of the carrier seats too, which are narrower than it.
fn bore_spans(a: &Plan, length: f64) -> Vec<(f64, f64)> {
    let to = round(a.house - length);
    match (&a.diff, a.bushings) {
        (Some(d), true) => {
            let pb = d.bearing.width_shielded;
            vec![(-to, round(a.chamber.0 - pb)), (round(a.chamber.1 + pb), to)]
        }
        _ => vec![(-to, to)],
    }
}

/// The carrier seats' radius beside the differential: a bearing's, pressed in, or with printed
/// bushings the half-shafts' sliding hole.
fn carrier_seat(a: &Plan, ctx: &Ctx) -> f64 {
    let pr = &ctx.printer;
    match &a.diff {
        Some(_) if a.bushings => round((a.shaft.size + pr.fit_sliding + pr.hole_comp) / 2.0),
        Some(d) => round(ctx.press(d.bearing.outer) / 2.0),
        None => 0.0,
    }
}

/// A D shaft lying on its flat as it prints, `length` long from its inner end out, or a bought
/// steel one: with `pin`, the cross hole at that distance for the wheel hex's drive pin; with
/// `pilot`, the hole in its outer end for the screw that holds the hex.
fn build_d(run: &mut Run, ctx: &Ctx, a: &Plan, length: f64, pin: Option<f64>, pilot: bool) -> Result<(), Failure> {
    let pr = &ctx.printer;
    let name = run.body();
    let s = a.shaft;
    let bed = s.bed(ctx.lean());
    if a.steel {
        extrude(run, &name, "shaft", Plane::Across(0.0), &s.bore(0.0).outline([0.0, 0.0], 0.0), length, Op::New, json!({}))?;
    } else {
        extrude(run, &name, "shaft", Plane::Across(0.0), &s.outline(bed), length, Op::New, json!({}))?;
    }
    if let Some(z) = pin {
        // Across the shaft along Y, upright as it prints.
        let hole = ctx.press(a.hex.pin.0);
        extrude(run, &name, "pin hole", Plane::Facing(FRAC_PI_2, s.size), &[circle([0.0, round(z)], round(hole / 2.0))], 2.0 * s.size, Op::Cut, json!({"direction": "negative"}))?;
    }
    if pilot {
        let screw = if s.size >= 5.0 { Size::M3 } else { Size::M2 };
        let pilot = hardware::machine_screw_cad_hole(screw, hardware::ENGAGEMENT, pr.hole_comp).unwrap_or(2.5);
        let depth = round(8.0f64.min(length / 2.0));
        extrude(run, &name, "end pilot", Plane::Across(round(length + 0.5)), &[circle([0.0, 0.0], round(pilot / 2.0))], depth + 0.5, Op::Cut, json!({"direction": "negative"}))?;
    }
    if !a.steel {
        run.print_face([0.0, round(bed), round(length / 4.0)])?;
        let mut g = ctx.grain("lying on its flat").up(grain::Y).load(grain::twist("the shaft", grain::Z));
        if pin.is_some() {
            g = g.load(grain::hoop("the hex's pin hole", grain::Y));
        }
        if pilot {
            g = g.load(grain::thread("the hex screw's pilot in its end", grain::Z));
        }
        run.layers(g);
    }
    Ok(())
}

/// Where the hex's drive pin's middle is along the axle: its slot in the hex's inner face is a
/// pin deep, so half a pin inside that face.
fn hex_pin_at(a: &Plan) -> f64 {
    a.track / 2.0 - a.hex.thickness + a.hex.pin.0 / 2.0
}

/// A half-shaft (or a dead axle's stub): a live beam's with the hex's pin hole and the end screw's
/// pilot, a dead beam's with the pilot (its free hub turns on it), a portal's plain.
fn build_half_shaft(run: &mut Run, ctx: &Ctx, a: &Plan) -> Result<(), Failure> {
    let length = half_shaft_length(a);
    match a.kind {
        Kind::Portal => build_d(run, ctx, a, length, None, false),
        Kind::Dead => build_d(run, ctx, a, length, None, true),
        _ => build_d(run, ctx, a, length, Some(hex_pin_at(a) - a.inner), true),
    }
}

/// The outline of a portal's box and cover round the half-shaft's axis (the origin) and the
/// wheel's below it (+Y), `grow` out from it: the hull of their two circles.
fn hull(po: &Portal, grow: f64) -> Vec<Piece> {
    let (r1, r2, d) = (po.r_up + grow, po.r_down + grow, po.drop);
    // The tangents meet the circles where their radius leans past ±X by asin((r2 − r1) / d).
    let lean = ((r2 - r1) / d).clamp(-0.999, 0.999).asin();
    let at = |c: P, r: f64, angle: f64| [round(c[0] + r * angle.cos()), round(c[1] + r * angle.sin())];
    let (c1, c2) = ([0.0, 0.0], [0.0, d]);
    vec![
        Piece::Arc { c: c2, a: at(c2, r2, -lean), b: at(c2, r2, PI + lean) },
        Piece::Line(vec![at(c2, r2, PI + lean), at(c1, r1, PI + lean)]),
        Piece::Arc { c: c1, a: at(c1, r1, PI + lean), b: at(c1, r1, -lean) },
        Piece::Line(vec![at(c1, r1, -lean), at(c2, r2, -lean)]),
    ]
}

/// A portal's parts, built once and placed at both ends: the cover (inboard, its spigot in the
/// housing's end), the box (outboard, the wheel's stub through its floor), the half-shaft's gear
/// on its D, the wheel's gear meshing with it, and the wheel's stub.
fn build_portal(run: &mut Run, ctx: &Ctx, a: &Plan, po: &Portal, flats: &[[f64; 3]; 2], next: &mut dyn FnMut() -> String) -> Result<PortalParts, Failure> {
    let bw = po.bearing.width_shielded;
    let axes = |r: f64| vec![circle([0.0, 0.0], r), circle([0.0, po.drop], r)];
    let top = [0.0, round(-po.r_up + po.wall / 2.0), 0.0];
    // The cover, printed on its face to the chamber, its spigot up: the bearings' seats from that
    // face, stopping at their lips, the screws' clearance through.
    let (cover, name) = run.part(&next())?;
    let mut plate = hull(po, 0.0);
    plate.extend(axes(po.lip));
    plate.extend(po.screws.iter().map(|s| circle(*s, po.clear / 2.0)));
    extrude(run, &name, "plate", Plane::Across(0.0), &plate, po.cover, Op::New, json!({}))?;
    let mut spigot = lemon(po.spigot_r);
    spigot.push(circle([0.0, 0.0], po.lip));
    extrude(run, &name, "spigot", Plane::Across(po.cover), &spigot, po.spigot_l, Op::Join, json!({}))?;
    if !a.bushings {
        extrude(run, &name, "seats", Plane::Across(0.0), &axes(po.seat), bw, Op::Cut, json!({}))?;
    }
    run.print_face(top)?;
    // The spigot stands on the plate and keys the box to the housing: the drop's reaction twists
    // it about the half-shaft, across its layers.
    run.layers(
        ctx.grain("on its face to the chamber, the spigot up")
            .load(ctx.hub_twist(grain::twist("the spigot", grain::Z), po.lip, po.spigot_r, a.shaft.size / 2.0))
            .load(grain::hoop("the bearings' seats", grain::Z))
            .load(grain::press("the plate under the box's screws", grain::Z)),
    );
    // The box, printed on its floor: the bearings' seats from the chamber's side down to their
    // lips, the screws' pilots through.
    let (bx, name) = run.part(&next())?;
    let mut body = hull(po, 0.0);
    body.extend(axes(po.lip));
    body.extend(po.screws.iter().map(|s| circle(*s, po.pilot / 2.0)));
    extrude(run, &name, "body", Plane::Across(0.0), &body, po.floor + po.depth, Op::New, json!({}))?;
    extrude(run, &name, "chamber", Plane::Across(po.floor), &hull(po, -po.wall), po.depth + 0.5, Op::Cut, json!({}))?;
    if !a.bushings {
        extrude(run, &name, "seats", Plane::Across(po.floor), &axes(po.seat), bw, Op::Cut, json!({"direction": "negative"}))?;
    }
    run.print_face(top)?;
    run.layers(ctx.grain("on its floor").load(grain::hoop("the bearings' seats", grain::Z)).load(grain::thread("the cover's screws' pilots", grain::Z)).load(grain::bend("the walls round the gears", grain::X)));
    // The gears: built with a tooth on +X, each placed turned so the half-shaft's gear's D lies on
    // its shaft's flat and the wheel's gear meshes with it.
    let (up, _) = po.upper.build(run, 0.0)?;
    next();
    run.print_face(po.upper.print_point(PI))?;
    run.layers(ctx.grain("flat").load(po.upper.teeth()).load(grain::hoop("the bore", grain::Z)));
    let lo = if po.lower.gear.teeth == po.upper.gear.teeth {
        up
    } else {
        let (lo, _) = po.lower.build(run, 0.0)?;
        next();
        run.print_face(po.lower.print_point(PI))?;
        run.layers(ctx.grain("flat").load(po.lower.teeth()).load(grain::hoop("the bore", grain::Z)));
        lo
    };
    // The wheel's stub: in its bearing in the cover, out through the box's floor and the hex.
    let (st, _) = run.part(&next())?;
    let from = wheel_stub_from(po);
    build_d(run, ctx, a, wheel_stub_length(a, po), Some(hex_pin_at(a) - from), true)?;
    let mid = round(po.z_c + po.depth / 2.0 - po.upper.face / 2.0);
    let mut made = PortalParts { covers: [0; 2], boxes: [0; 2], uppers: [0; 2], lowers: [0; 2], stubs: [0; 2] };
    let mut placed: Vec<usize> = Vec::new();
    for k in 0..2 {
        let side = if k == 0 { Place::about_y(PI) } else { Place::HOME };
        // The half-shaft's gear: its D's flat (its own +Y) on the shaft's; its tooth's turn as seen
        // from +Z, the far end turned over.
        let spin = spin_for(&side, flats[k]);
        let tooth = if k == 0 { PI - spin } else { spin };
        let mesh = mesh_turn(po.upper.gear.teeth, po.lower.gear.teeth, tooth);
        let turn = if k == 0 { PI - mesh } else { mesh };
        let lower_flat = side.direction(Place::about_z(turn).direction([0.0, 1.0, 0.0]));
        let places = [
            (cover, Place::about_y(PI).then(&Place::shift([0.0, 0.0, po.z_c]))),
            (bx, Place::about_y(PI).then(&Place::shift([0.0, 0.0, a.end]))),
            (up, Place::about_z(spin).then(&Place::shift([0.0, 0.0, mid]))),
            (lo, Place::about_z(turn).then(&Place::shift([0.0, po.drop, mid]))),
            (st, Place::about_z(spin_for(&side, lower_flat)).then(&Place::shift([0.0, po.drop, from]))),
        ];
        let mut each = [0; 5];
        for (j, (part, place)) in places.into_iter().enumerate() {
            let place = place.then(&side);
            each[j] = if placed.contains(&part) {
                run.again(part, place)?
            } else {
                run.place(part, place);
                placed.push(part);
                part
            };
        }
        made.covers[k] = each[0];
        made.boxes[k] = each[1];
        made.uppers[k] = each[2];
        made.lowers[k] = each[3];
        made.stubs[k] = each[4];
    }
    Ok(made)
}

/// A driven stub for an independent corner: a D lying on its flat, its inner end in the
/// coupling's dogbone cup, through the knuckle's two bearings, the hex's pin hole and the end
/// screw's pilot outboard.
fn build_stub_axle(run: &mut Run, ctx: &Ctx, a: &Plan, joints: bool, held: &mut Held, next: &mut dyn FnMut() -> String, out: &mut Value) -> Result<(), Failure> {
    let s = a.shaft;
    let length = stub_length(a);
    let (stub, _) = run.part(&next())?;
    let in_cup = stub_cup_depth(a);
    let pin = in_cup + 0.5 + a.knuckle + 0.3 + a.hex.pin.0 / 2.0;
    build_d(run, ctx, a, length, Some(pin), true)?;
    // The cup, bored for the stub's D, on its inner end, its mouth inboard: its bore, `depths[0]`
    // deep from its bottom, takes the stub's first `in_cup`.
    let Some((plan, bone)) = &a.cup else { unreachable!() };
    let (cup, _) = run.part(&next())?;
    super::coupling::build_cup(run, ctx, plan, bone, 0, false)?;
    run.place(cup, Place::about_x(PI).then(&Place::shift([0.0, 0.0, in_cup])));
    if joints {
        run.turns(stub);
        held.hold(run, stub, &[cup]);
    }
    let b = a.wheel_bearing;
    let screw = if s.size >= 5.0 { "M3" } else { "M2" };
    let mut hw = vec![format!("1 × {screw} × 6 screw and washer into the stub's end, holding the hex"), format!("1 × Ø{} × {} steel pin for the hex", short(a.hex.pin.0), short(a.hex.pin.1)), format!("2 × bearing {}ZZ in the knuckle", b.name)];
    if let Some(sc) = plan.screw {
        hw.push(format!("1 × {} × {} set screw in the cup, onto the stub's flat", sc.size.name(), short(super::screw_length(plan.radius - plan.bores[0].reach() - 0.5))));
    }
    if let Some(o) = out.as_object_mut() {
        o.insert("axle".into(), json!({
            "kind": "stub axle",
            "shaft": format!("D {}", short(s.size)), "length_mm": length,
            "knuckle_mm": a.knuckle,
            "bearings": format!("2 × {}ZZ ({} × {} × {}) in the knuckle: OmiChassis' knuckle with Bearing seats takes them", b.name, b.bore, b.outer, b.width_shielded),
            "wheel_hex": format!("{} mm: OmiWheels' pinned hex, its {} × {} pin through the cross hole", short(a.hex.af), short(a.hex.pin.0), short(a.hex.pin.1)),
            "cup": {"what": format!("the Coupling command's dogbone cup, bored D {}", short(s.size)), "outside_diameter_mm": round(2.0 * bone.cup_out), "angle_room_deg": round(bone.angle_room)},
            "hardware": hw,
        }));
    }
    warn(out, &a.warnings);
    Ok(())
}

fn describe(a: &Plan, out: &mut Value) {
    let mut v = json!({
        "kind": match a.kind { Kind::Beam => "live beam", Kind::Portal => "portal beam", Kind::Dead => "dead beam", Kind::Stub => "stub axle" },
        "track_mm": a.track,
        "tube_mm": round(2.0 * a.tube),
        "housing_length_mm": round(2.0 * a.house),
        "wheel_hex": {"across_flats_mm": a.hex.af, "axle_mm": a.hex.axle, "pin": format!("{} × {}", short(a.hex.pin.0), short(a.hex.pin.1)), "held_by": format!("a {} screw and washer into the shaft's end (the hex's {} nut thread is not printed)", if a.shaft.size >= 5.0 { "M3" } else { "M2" }, a.hex.nut)},
    });
    let mut ratio = 1.0;
    if let Some(d) = &a.diff {
        let zp = d.spec.pinion_teeth.unwrap_or(1);
        ratio = f64::from(d.spec.ring_teeth) / f64::from(zp);
        v["ring_and_pinion"] = json!(format!("{} / {} = {}", d.spec.ring_teeth, zp, short(round(ratio))));
        v["pinion_shaft"] = a.neck.as_ref().map_or(Value::Null, |n| json!({"shaft": format!("D {}", short(n.shaft.size)), "bearings": "two back to back in the neck", "input_beyond_neck_mm": round(n.shaft_to - n.end)}));
    }
    if let Some(po) = &a.portal {
        let pr = drive::train_ratio(&[(po.upper.gear.teeth, po.lower.gear.teeth)]);
        v["portal"] = json!({
            "gears": format!("{} → {}", po.upper.gear.teeth, po.lower.gear.teeth), "ratio": round(pr), "module_mm": po.upper.gear.module,
            "drop_mm": po.drop, "ground_clearance_gained_mm": po.drop,
            "box": "the box outboard and its cover inboard, three M2 screws through the cover; the cover's spigot, pointed above and below, sits in the housing's end and keeps the box from turning",
        });
        ratio *= pr;
    }
    if a.diff.is_some() {
        v["overall_ratio"] = json!(round(ratio));
        v["overall_note"] = json!("the ring and pinion times the portals: the axle's whole reduction, which the gearbox's multiplies");
    }
    let mut hw = Vec::new();
    match a.kind {
        Kind::Dead => hw.push(format!("the stubs press into the housing's ends: OmiWheels' free-turning {} mm hex turns on each, held by a screw and washer in its end", short(a.hex.af))),
        _ => {
            if !a.bushings {
                match &a.portal {
                    Some(po) => hw.push(format!("8 × bearing {}ZZ ({} × {} × {}) in the portals, one in each box and one in each cover for each shaft", po.bearing.name, po.bearing.bore, po.bearing.outer, po.bearing.width_shielded)),
                    None => hw.push(format!("4 × bearing {}ZZ ({} × {} × {}) at the wheel ends, two back to back each", a.wheel_bearing.name, a.wheel_bearing.bore, a.wheel_bearing.outer, a.wheel_bearing.width_shielded)),
                }
                hw.push(format!("2 × bearing {}ZZ on the half-shafts beside the differential's case", a.diff_bearing.name));
                if let Some(pb) = a.pinion_bearing {
                    hw.push(format!("2 × bearing {}ZZ ({} × {} × {}) on the pinion's shaft", pb.name, pb.bore, pb.outer, pb.width_shielded));
                }
            }
            hw.push(format!("2 × Ø{} × {} steel pins for the wheel hexes", short(a.hex.pin.0), short(a.hex.pin.1)));
            hw.push(format!("2 × {} × 6 screws and washers holding the hexes", if a.shaft.size >= 5.0 { "M3" } else { "M2" }));
        }
    }
    hw.push(format!("4 × M3 × {} screws joining the halves, through the upper's bosses into the lower's", short(a.screw)));
    if let Some(po) = &a.portal {
        let need = po.cover + (po.floor + po.depth - 1.0).min(8.0);
        hw.push(format!("6 × M2 × {} screws joining each box to its cover", short(screw_between(need, po.cover + po.floor + po.depth - 0.5))));
    }
    let bolted = a.lugs.iter().filter(|l| !l.fin).count();
    if bolted > 0 {
        hw.push(format!("{bolted} × M3 bolts and nylock nuts for the links' rod ends"));
    }
    if let Some(fin) = a.lugs.iter().find(|l| l.fin) {
        // Through the fin, a rod end (up to 6 mm wide) at each end, a nylock nut and a thread past
        // it.
        let need = fin.length + 2.0 * 6.0 + 4.0 + 1.0;
        if need <= 50.0 {
            hw.push(format!("1 × M3 × {} bolt and a nylock nut through the upper fin and the upper links' rod ends, one at each of its ends", short(super::screw_length(need))));
        } else {
            hw.push(format!("1 × M3 threaded rod, {} long, and 2 × M3 nylock nuts through the upper fin and the upper links' rod ends, one at each of its ends", short((need / 5.0).ceil() * 5.0)));
        }
    }
    if let (Some(n), false) = (&a.neck, a.bushings) {
        hw.push(format!("1 × shim washer {} × {} × 0.5 between the pinion and its inner bearing, which turns with it", short(n.shaft.size), short(n.shaft.size + 3.0)));
    }
    v["hardware"] = json!(hw);
    v["print"] = json!({
        "housing": if a.diff.is_some() {
            let (r, cap, bands) = roofs(a, true);
            let across = 2.0 * (SQRT_2 * r - cap);
            let case = if across > 1e-6 { format!("up to a {} mm flat across it", short(round(across))) } else { "pointed".to_string() };
            format!("each half on its split face: its domes rise from the bed and every hollow inside is roofed at 45°, the differential's chamber along the axle round the case {case}, and round the ring and the flange turned about the axle, up to flats {} mm long along it: its bridges{}", short(round(band_flat(&bands))), if a.grow > 0.0 { ", in the upper half; the lower half's longer, as the warnings say" } else { "" })
        } else { "each half on its split face: its domes rise from the bed, every hollow inside roofed at 45°, so nothing bridges".to_string() },
        "shafts": "lying on their flats, the pin holes upright",
        "portals": "the boxes on their floors, the covers on their faces to the gears with the spigots up, the gears flat",
        "differential": "as the Differential command prints its parts",
    });
    v["interfaces"] = json!(match a.kind {
        Kind::Dead => format!("the stubs take OmiWheels' free-turning {} mm hex", short(a.hex.af)),
        _ => format!("the ends take OmiWheels' pinned {} mm hex: its pin through the shaft's cross hole, a screw in the shaft's end", short(a.hex.af)),
    });
    if let Some(o) = out.as_object_mut() {
        o.insert("axle".into(), v);
    }
    warn(out, &a.warnings);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan_of(v: Value) -> Result<Plan, Failure> {
        let e = entry();
        let p = Params::check(&e, &v).unwrap();
        plan(&p, &Ctx::defaults())
    }

    #[test]
    fn the_joining_screws_holes_are_cut_open_after_everything_each_half_joins() {
        use crate::tests::{build, Fake};
        let mut covered = Vec::new();
        for n in [5, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28] {
            for v in [json!({}), json!({"kind": "portal"}), json!({"kind": "dead"}), json!({"bushings": true, "links": "panhard"}), json!({"kind": "portal", "links": "3link", "ring_teeth": 100})] {
                let ctx = Ctx { scale: omicore::settings::Scale { n: f64::from(n) }, ..Ctx::defaults() };
                let Ok(a) = plan(&Params::check(&entry(), &v).unwrap(), &ctx) else { continue };
                let mut h = Fake::default();
                h.set_param("omi_scale", &n.to_string(), "");
                build(&mut h, "axle", v.clone()).unwrap_or_else(|e| panic!("1/{n} {v}: {e:?}"));
                for (half, down) in [("Axle housing upper", false), ("Axle housing lower", true)] {
                    let on: Vec<&Value> = h.calls.iter().filter(|(c, a)| c.starts_with("solid.") && a["targets"] == json!([half]) || a["body_name"] == json!(half)).map(|(_, a)| a).collect();
                    let at = on.iter().position(|a| a["name"] == json!(format!("{half} screw holes"))).unwrap_or_else(|| panic!("1/{n} {v} {half}"));
                    let holes = on[at];
                    // Last of all the half's features, so nothing joined after it closes a hole.
                    assert_eq!(at, on.len() - 1, "1/{n} {v} {half}: {:?}", on.iter().map(|a| &a["name"]).collect::<Vec<_>>());
                    assert_eq!(holes["operation"], json!("cut"));
                    assert_eq!(holes["through_all"], json!(true));
                    // The bosses' own sketch, its holes picked at each boss's centre.
                    let bosses = on.iter().find(|a| a["name"] == json!(format!("{half} bosses"))).unwrap();
                    assert_eq!(holes["sketch"], bosses["sketch"]);
                    let sign = if down { 1.0 } else { -1.0 };
                    let picks: Vec<[f64; 2]> = holes["profiles"].as_array().unwrap().iter().map(|p| [p["point"][0].as_f64().unwrap(), p["point"][1].as_f64().unwrap()]).collect();
                    let want: Vec<[f64; 2]> = a.bosses.iter().map(|b| [b[0], -sign * b[1]]).collect();
                    assert_eq!(picks, want, "1/{n} {v} {half}");
                    // How far into each hole the pumpkin's end reaches: the cut opens it.
                    if a.diff.is_some() {
                        let hole = if down { a.boss_pilot } else { a.boss_clear } / 2.0;
                        let end = a.pumpkin.1.max(-a.pumpkin.0);
                        // The −X boss on the pumpkin's longer side, which the neck never moves.
                        let into = end - (a.bosses[1][1].abs() - hole);
                        if into > 1e-9 && a.bosses[1][0].abs() - hole < a.pumpkin_r + if down { 0.0 } else { a.grow } {
                            covered.push(format!("1/{n} {v} {half} {into:.2}"));
                        }
                    }
                }
            }
        }
        // Where main's pumpkin stood over the holes: the cut is what opens them.
        assert!(covered.iter().any(|c| c.starts_with("1/24 {\"kind\":\"portal\"}")), "{covered:?}");
        assert!(covered.iter().any(|c| c.starts_with("1/28 {}")), "{covered:?}");
    }

    #[test]
    fn a_portals_gears_mesh_tooth_to_gap() {
        // Equal gears, the upper's tooth at the contact: the lower's gap is there.
        for z in [12u32, 13, 24] {
            let t = mesh_turn(z, z, FRAC_PI_2);
            let gap = (-FRAC_PI_2 - t) * f64::from(z) / (2.0 * PI);
            assert!(((gap - 0.5).rem_euclid(1.0)).min((0.5 - gap).rem_euclid(1.0)) < 1e-9, "z{z}: {gap}");
        }
        // Turning the upper by a turns the lower back by a z1 / z2.
        let (z1, z2) = (12u32, 24u32);
        let d = mesh_turn(z1, z2, 0.3) - mesh_turn(z1, z2, 0.0);
        let pitch = 2.0 * PI / f64::from(z2);
        assert!(((d + 0.3 * 12.0 / 24.0).rem_euclid(pitch)).min((-(d + 0.15)).rem_euclid(pitch)) < 1e-9);
    }

    #[test]
    fn the_housing_follows_the_track_and_the_portal_its_gears() {
        let beam = plan_of(json!({})).unwrap();
        assert_eq!(beam.track, 190.0);
        // 12 mm hexes 6 thick: the housing ends half a millimetre inside them.
        assert_eq!(beam.house, 95.0 - 6.0 - 0.5);
        let portal = plan_of(json!({"kind": "portal"})).unwrap();
        let po = portal.portal.as_ref().unwrap();
        // m1, 12 and 24 teeth: 18 mm of drop.
        assert_eq!(po.drop, 18.0);
        assert!(portal.house < beam.house - po.depth);
        assert!(plan_of(json!({"kind": "portal", "track": 100})).is_err());
    }

    /// The axles the form makes at each scale with these inputs, those it does not refuse.
    fn axles(scales: &[f64], values: &[Value]) -> Vec<(f64, Value, Plan)> {
        let mut out = Vec::new();
        let e = entry();
        for &n in scales {
            let ctx = Ctx { scale: omicore::settings::Scale { n }, ..Ctx::defaults() };
            for v in values {
                let p = Params::check(&e, v).unwrap();
                match plan(&p, &ctx) {
                    Ok(a) => out.push((n, v.clone(), a)),
                    Err(Failure::Input(..)) => {}
                    Err(e) => panic!("1/{n} {v}: {e:?}"),
                }
            }
        }
        out
    }

    const SCALES: [f64; 7] = [5.0, 8.0, 10.0, 12.0, 16.0, 24.0, 28.0];

    /// Main's joining screws' bosses: at (±x, ±z) beside the tubes, x and z here.
    const MAIN_BOSSES: &[(f64, &str, f64, f64)] = &[
        (5.0, r#"{"kind":"beam","links":"3link"}"#, 19.3, 109.79155),
        (5.0, r#"{"kind":"beam","links":"4link"}"#, 19.3, 109.79155),
        (5.0, r#"{"kind":"beam","links":"panhard"}"#, 19.3, 109.79155),
        (5.0, r#"{"kind":"portal","links":"3link"}"#, 19.3, 96.89155),
        (5.0, r#"{"kind":"portal","links":"4link"}"#, 19.3, 96.89155),
        (5.0, r#"{"kind":"portal","links":"panhard"}"#, 19.3, 96.89155),
        (5.0, r#"{"kind":"dead","links":"3link"}"#, 19.3, 85.15),
        (5.0, r#"{"kind":"dead","links":"4link"}"#, 19.3, 85.15),
        (5.0, r#"{"kind":"dead","links":"panhard"}"#, 19.3, 85.15),
        (5.0, r#"{"links":"3link","ring_teeth":100}"#, 19.3, 110.307013),
        (5.0, r#"{"bushings":true}"#, 19.3, 109.79155),
        (5.0, r#"{"kind":"portal","links":"3link","ring_teeth":100}"#, 19.3, 97.407013),
        (6.0, r#"{"kind":"beam","links":"3link"}"#, 16.55, 90.410529),
        (6.0, r#"{"kind":"beam","links":"4link"}"#, 16.55, 90.410529),
        (6.0, r#"{"kind":"beam","links":"panhard"}"#, 16.55, 90.410529),
        (6.0, r#"{"kind":"portal","links":"3link"}"#, 16.55, 78.510529),
        (6.0, r#"{"kind":"portal","links":"4link"}"#, 16.55, 78.510529),
        (6.0, r#"{"kind":"portal","links":"panhard"}"#, 16.55, 78.510529),
        (6.0, r#"{"kind":"dead","links":"3link"}"#, 16.55, 69.4),
        (6.0, r#"{"kind":"dead","links":"4link"}"#, 16.55, 69.4),
        (6.0, r#"{"kind":"dead","links":"panhard"}"#, 16.55, 69.4),
        (6.0, r#"{"links":"3link","ring_teeth":100}"#, 16.55, 90.728286),
        (6.0, r#"{"bushings":true}"#, 16.55, 90.410529),
        (6.0, r#"{"kind":"portal","links":"3link","ring_teeth":100}"#, 16.55, 78.828286),
        (8.0, r#"{"kind":"beam","links":"3link"}"#, 13.3, 66.482219),
        (8.0, r#"{"kind":"beam","links":"4link"}"#, 13.3, 66.482219),
        (8.0, r#"{"kind":"beam","links":"panhard"}"#, 13.3, 66.482219),
        (8.0, r#"{"kind":"portal","links":"3link"}"#, 13.3, 55.782219),
        (8.0, r#"{"kind":"portal","links":"4link"}"#, 13.3, 55.782219),
        (8.0, r#"{"kind":"portal","links":"panhard"}"#, 13.3, 55.782219),
        (8.0, r#"{"kind":"dead","links":"3link"}"#, 13.3, 49.65),
        (8.0, r#"{"kind":"dead","links":"4link"}"#, 13.3, 49.65),
        (8.0, r#"{"kind":"dead","links":"panhard"}"#, 13.3, 49.65),
        (8.0, r#"{"links":"3link","ring_teeth":100}"#, 13.3, 66.716883),
        (8.0, r#"{"bushings":true}"#, 13.3, 66.482219),
        (8.0, r#"{"kind":"portal","links":"3link","ring_teeth":100}"#, 13.3, 56.016883),
        (10.0, r#"{"kind":"beam","links":"3link"}"#, 11.3, 53.645775),
        (10.0, r#"{"kind":"beam","links":"4link"}"#, 11.3, 53.645775),
        (10.0, r#"{"kind":"beam","links":"panhard"}"#, 11.3, 53.645775),
        (10.0, r#"{"kind":"portal","links":"3link"}"#, 11.3, 44.745775),
        (10.0, r#"{"kind":"portal","links":"4link"}"#, 11.3, 44.745775),
        (10.0, r#"{"kind":"portal","links":"panhard"}"#, 11.3, 44.745775),
        (10.0, r#"{"kind":"dead","links":"3link"}"#, 11.3, 39.65),
        (10.0, r#"{"kind":"dead","links":"4link"}"#, 11.3, 39.65),
        (10.0, r#"{"kind":"dead","links":"panhard"}"#, 11.3, 39.65),
        (10.0, r#"{"links":"3link","ring_teeth":100}"#, 11.3, 53.953506),
        (10.0, r#"{"bushings":true}"#, 11.3, 53.645775),
        (10.0, r#"{"kind":"portal","links":"3link","ring_teeth":100}"#, 11.3, 45.053507),
        (12.0, r#"{"kind":"beam","links":"3link"}"#, 10.05, 44.003909),
        (12.0, r#"{"kind":"beam","links":"4link"}"#, 10.05, 44.003909),
        (12.0, r#"{"kind":"beam","links":"panhard"}"#, 10.05, 44.003909),
        (12.0, r#"{"kind":"portal","links":"3link"}"#, 10.05, 35.503909),
        (12.0, r#"{"kind":"portal","links":"4link"}"#, 10.05, 35.503909),
        (12.0, r#"{"kind":"portal","links":"panhard"}"#, 10.05, 35.503909),
        (12.0, r#"{"kind":"dead","links":"3link"}"#, 10.05, 31.65),
        (12.0, r#"{"kind":"dead","links":"4link"}"#, 10.05, 31.65),
        (12.0, r#"{"kind":"dead","links":"panhard"}"#, 10.05, 31.65),
        (12.0, r#"{"links":"3link","ring_teeth":100}"#, 10.05, 44.055481),
        (12.0, r#"{"links":"4link","ring_teeth":20}"#, 10.05, 44.906607),
        (12.0, r#"{"bushings":true}"#, 10.05, 44.003909),
        (12.0, r#"{"kind":"portal","links":"3link","ring_teeth":100}"#, 10.05, 35.555481),
        (14.0, r#"{"kind":"beam","links":"3link"}"#, 9.05, 38.50662),
        (14.0, r#"{"kind":"beam","links":"4link"}"#, 9.05, 38.50662),
        (14.0, r#"{"kind":"beam","links":"panhard"}"#, 9.05, 38.50662),
        (14.0, r#"{"kind":"portal","links":"3link"}"#, 9.05, 32.60662),
        (14.0, r#"{"kind":"portal","links":"4link"}"#, 9.05, 32.60662),
        (14.0, r#"{"kind":"portal","links":"panhard"}"#, 9.05, 32.60662),
        (14.0, r#"{"kind":"dead","links":"3link"}"#, 9.05, 27.65),
        (14.0, r#"{"kind":"dead","links":"4link"}"#, 9.05, 27.65),
        (14.0, r#"{"kind":"dead","links":"panhard"}"#, 9.05, 27.65),
        (14.0, r#"{"links":"3link","ring_teeth":100}"#, 9.05, 38.672805),
        (14.0, r#"{"bushings":true}"#, 9.05, 38.50662),
        (14.0, r#"{"kind":"portal","links":"3link","ring_teeth":100}"#, 9.05, 32.772805),
        (16.0, r#"{"kind":"beam","links":"3link"}"#, 8.3, 33.85662),
        (16.0, r#"{"kind":"beam","links":"4link"}"#, 8.3, 33.85662),
        (16.0, r#"{"kind":"beam","links":"panhard"}"#, 8.3, 33.85662),
        (16.0, r#"{"kind":"portal","links":"3link"}"#, 8.3, 27.95662),
        (16.0, r#"{"kind":"portal","links":"4link"}"#, 8.3, 27.95662),
        (16.0, r#"{"kind":"portal","links":"panhard"}"#, 8.3, 27.95662),
        (16.0, r#"{"kind":"dead","links":"3link"}"#, 8.3, 23.4),
        (16.0, r#"{"kind":"dead","links":"4link"}"#, 8.3, 23.4),
        (16.0, r#"{"kind":"dead","links":"panhard"}"#, 8.3, 23.4),
        (16.0, r#"{"links":"3link","ring_teeth":100}"#, 8.3, 34.022805),
        (16.0, r#"{"bushings":true}"#, 8.3, 33.85662),
        (16.0, r#"{"kind":"portal","links":"3link","ring_teeth":100}"#, 8.3, 28.122805),
        (18.0, r#"{"kind":"beam","links":"3link"}"#, 8.175, 30.60662),
        (18.0, r#"{"kind":"beam","links":"4link"}"#, 8.175, 30.60662),
        (18.0, r#"{"kind":"beam","links":"panhard"}"#, 8.175, 30.60662),
        (18.0, r#"{"kind":"portal","links":"3link"}"#, 8.175, 24.70662),
        (18.0, r#"{"kind":"portal","links":"4link"}"#, 8.175, 24.70662),
        (18.0, r#"{"kind":"portal","links":"panhard"}"#, 8.175, 24.70662),
        (18.0, r#"{"kind":"dead","links":"3link"}"#, 8.175, 20.15),
        (18.0, r#"{"kind":"dead","links":"4link"}"#, 8.175, 20.15),
        (18.0, r#"{"kind":"dead","links":"panhard"}"#, 8.175, 20.15),
        (18.0, r#"{"links":"3link","ring_teeth":100}"#, 8.175, 30.772805),
        (18.0, r#"{"bushings":true}"#, 8.175, 30.60662),
        (18.0, r#"{"kind":"portal","links":"3link","ring_teeth":100}"#, 8.175, 24.872805),
        (20.0, r#"{"kind":"beam","links":"3link"}"#, 8.175, 27.85662),
        (20.0, r#"{"kind":"beam","links":"4link"}"#, 8.175, 27.85662),
        (20.0, r#"{"kind":"beam","links":"panhard"}"#, 8.175, 27.85662),
        (20.0, r#"{"kind":"portal","links":"3link"}"#, 8.175, 23.20662),
        (20.0, r#"{"kind":"portal","links":"4link"}"#, 8.175, 23.20662),
        (20.0, r#"{"kind":"dead","links":"3link"}"#, 8.175, 17.4),
        (20.0, r#"{"kind":"dead","links":"4link"}"#, 8.175, 17.4),
        (20.0, r#"{"kind":"dead","links":"panhard"}"#, 8.175, 17.4),
        (20.0, r#"{"links":"3link","ring_teeth":100}"#, 8.175, 28.022805),
        (20.0, r#"{"bushings":true}"#, 8.175, 27.85662),
        (20.0, r#"{"kind":"portal","links":"3link","ring_teeth":100}"#, 8.175, 23.372805),
        (22.0, r#"{"kind":"beam","links":"3link"}"#, 8.175, 25.60662),
        (22.0, r#"{"kind":"beam","links":"4link"}"#, 8.175, 25.60662),
        (22.0, r#"{"kind":"beam","links":"panhard"}"#, 8.175, 25.60662),
        (22.0, r#"{"kind":"portal","links":"3link"}"#, 8.175, 22.20662),
        (22.0, r#"{"kind":"portal","links":"4link"}"#, 8.175, 22.20662),
        (22.0, r#"{"kind":"dead","links":"3link"}"#, 8.175, 15.15),
        (22.0, r#"{"kind":"dead","links":"4link"}"#, 8.175, 15.15),
        (22.0, r#"{"kind":"dead","links":"panhard"}"#, 8.175, 15.15),
        (22.0, r#"{"links":"3link","ring_teeth":100}"#, 8.175, 25.772805),
        (22.0, r#"{"bushings":true}"#, 8.175, 25.60662),
        (22.0, r#"{"kind":"portal","links":"3link","ring_teeth":100}"#, 8.175, 23.622805),
        (24.0, r#"{"kind":"beam","links":"3link"}"#, 8.175, 23.85662),
        (24.0, r#"{"kind":"beam","links":"4link"}"#, 8.175, 23.85662),
        (24.0, r#"{"kind":"portal","links":"3link"}"#, 8.175, 21.95662),
        (24.0, r#"{"kind":"portal","links":"4link"}"#, 8.175, 21.95662),
        (24.0, r#"{"kind":"dead","links":"3link"}"#, 8.175, 13.4),
        (24.0, r#"{"kind":"dead","links":"4link"}"#, 8.175, 13.4),
        (24.0, r#"{"kind":"dead","links":"panhard"}"#, 8.175, 13.4),
        (24.0, r#"{"links":"3link","ring_teeth":100}"#, 8.175, 24.022805),
        (24.0, r#"{"bushings":true}"#, 8.175, 23.85662),
        (24.0, r#"{"kind":"portal","links":"3link","ring_teeth":100}"#, 8.175, 23.122805),
        (26.0, r#"{"kind":"beam","links":"3link"}"#, 8.175, 22.35662),
        (26.0, r#"{"kind":"beam","links":"4link"}"#, 8.175, 22.35662),
        (26.0, r#"{"kind":"portal","links":"3link"}"#, 8.175, 22.45662),
        (26.0, r#"{"kind":"portal","links":"4link"}"#, 8.175, 22.45662),
        (26.0, r#"{"kind":"dead","links":"3link"}"#, 8.175, 11.9),
        (26.0, r#"{"kind":"dead","links":"4link"}"#, 8.175, 11.9),
        (26.0, r#"{"kind":"dead","links":"panhard"}"#, 8.175, 11.9),
        (26.0, r#"{"links":"3link","ring_teeth":100}"#, 8.175, 22.522805),
        (26.0, r#"{"bushings":true}"#, 8.175, 22.35662),
        (26.0, r#"{"kind":"portal","links":"3link","ring_teeth":100}"#, 8.175, 22.622805),
        (28.0, r#"{"kind":"beam","links":"3link"}"#, 8.175, 22.10662),
        (28.0, r#"{"kind":"beam","links":"4link"}"#, 8.175, 22.10662),
        (28.0, r#"{"kind":"portal","links":"3link"}"#, 8.175, 22.20662),
        (28.0, r#"{"kind":"portal","links":"4link"}"#, 8.175, 22.20662),
        (28.0, r#"{"kind":"dead","links":"3link"}"#, 8.175, 10.65),
        (28.0, r#"{"kind":"dead","links":"4link"}"#, 8.175, 10.65),
        (28.0, r#"{"kind":"dead","links":"panhard"}"#, 8.175, 10.65),
        (28.0, r#"{"links":"3link","ring_teeth":100}"#, 8.175, 22.272805),
        (28.0, r#"{"bushings":true}"#, 8.175, 22.10662),
        (28.0, r#"{"kind":"portal","links":"3link","ring_teeth":100}"#, 8.175, 22.372805),
    ];

    #[test]
    fn the_joining_screws_stay_where_main_has_them_unless_the_neck_stands_over_one() {
        let mut moved = Vec::new();
        for &(n, v, x, z) in MAIN_BOSSES {
            let v: Value = serde_json::from_str(v).unwrap();
            let made = axles(&[n], std::slice::from_ref(&v));
            let (_, _, a) = made.first().unwrap_or_else(|| panic!("1/{n} {v}"));
            let ctx = Ctx { scale: omicore::settings::Scale { n }, ..Ctx::defaults() };
            let room = ScrewRoom::of(a, &ctx);
            let main = [[x, -z], [-x, -z], [x, z], [-x, z]];
            assert_eq!(a.bosses.len(), 4, "1/{n} {v}");
            for (k, (now, was)) in a.bosses.iter().zip(main).enumerate() {
                // Every boss the neck stands over moves, and only those: the +X one on the
                // neck's side.
                assert_eq!(*now != was, room.under_neck(was), "1/{n} {v}: {k} {was:?} → {now:?}");
                if *now != was {
                    assert_eq!(k, 0, "1/{n} {v}");
                    moved.push(format!("1/{n} {v} {now:?}"));
                }
            }
        }
        // Small scales only: portals from 1/14, beams from 1/18, where the tubes grow short.
        assert!(moved.len() >= 15, "{moved:#?}");
        assert!(moved.iter().all(|m| ["1/14 {\"kind\":\"portal\"", "1/16 {\"kind\":\"portal\"", "1/18 ", "1/20 ", "1/22 ", "1/24 ", "1/26 ", "1/28 "].iter().any(|s| m.starts_with(s))), "{moved:#?}");
        for (n, v, at) in [(24.0, json!({}), [-10.447269, -29.45]), (24.0, json!({"kind": "portal"}), [-11.897269, -26.7]), (28.0, json!({}), [-10.447269, -27.7]), (16.0, json!({"kind": "portal"}), [11.402731, -33.5])] {
            let a = &axles(&[n], std::slice::from_ref(&v))[0].2;
            assert_eq!(a.bosses[0], at, "1/{n} {v}");
        }
    }

    /// The housing round the axle at `z` along it: the end housings, the tube, the pumpkin (the
    /// upper's grown).
    fn housing_r(a: &Plan, z: f64) -> f64 {
        let mut r = if z.abs() >= a.house - a.end_l { a.end_r } else { a.tube };
        if a.diff.is_some() && z >= a.pumpkin.0 && z <= a.pumpkin.1 {
            r = r.max(a.pumpkin_r + a.grow);
        }
        r
    }

    #[test]
    fn a_moved_boss_has_its_head_room_and_two_lines_round_its_hole() {
        let values = [json!({}), json!({"kind": "portal"}), json!({"links": "3link", "ring_teeth": 100}), json!({"kind": "portal", "links": "3link"}), json!({"bushings": true})];
        let mut seen = 0;
        for (n, v, a) in axles(&[14.0, 16.0, 18.0, 20.0, 22.0, 24.0, 26.0, 28.0], &values) {
            let ctx = Ctx { scale: omicore::settings::Scale { n }, ..Ctx::defaults() };
            let main_x = round((a.tube + a.boss_r - 0.5).max(ctx.scale.size(8.0, 6.0, 0.5) / 2.0 + a.boss_r + 0.5));
            let c = a.bosses[0];
            if c[0] == main_x {
                continue;
            }
            seen += 1;
            let n_ = a.neck.as_ref().unwrap();
            let t = a.tube;
            // The screw head's seat on the upper's boss, M3's 5.5 mm: nothing of the housing over
            // it at the boss's top, the tube's height, nor its neck.
            for i in 0..=20 {
                for j in 0..=20 {
                    let (dx, dz) = (-2.75 + 0.275 * f64::from(i), -2.75 + 0.275 * f64::from(j));
                    if dx.hypot(dz) > 2.75 {
                        continue;
                    }
                    let (x, z) = (c[0] + dx, c[1] + dz);
                    let r = housing_r(&a, z);
                    assert!(x * x + t * t >= r * r - 1e-6, "1/{n} {v}: the housing over the head at {x}, {z}");
                    let in_neck = (0.0..=n_.end).contains(&x) && (z - a.z_apex).powi(2) + t * t < n_.r * n_.r;
                    assert!(!in_neck, "1/{n} {v}: the neck over the head at {x}, {z}");
                }
            }
            // Round the hole, the clearance's (the larger), two lines out: no hollow there.
            let (seat, length) = end_seat(&a, &ctx);
            let r = a.boss_clear / 2.0 + ctx.printer.min_wall() - 1e-6;
            for k in 0..360 {
                let th = f64::from(k).to_radians();
                let (x, z) = (c[0] + r * th.cos(), c[1] + r * th.sin());
                let mut hollow = x.abs() <= a.bore || (z.abs() >= a.house - length && x.abs() <= seat);
                if let Some(d) = &a.diff {
                    let pb = d.bearing.width_shielded;
                    hollow |= z >= a.chamber.0 - pb && z <= a.chamber.1 + pb && x.abs() <= carrier_seat(&a, &ctx);
                    hollow |= z >= a.chamber.0 && z <= a.chamber.1 && x.abs() <= a.room[0].max(a.room[1]);
                }
                hollow |= x >= n_.chamber_from && x <= n_.end && (z - a.z_apex).abs() <= n_.chamber_r.max(n_.seat);
                assert!(!hollow, "1/{n} {v}: a hollow {} from the hole at {x}, {z}", ctx.printer.min_wall());
            }
            // Joined to the housing at the split (the tube, an end housing, the neck), half a
            // millimetre in; inside its outline.
            let mut nearest = (0..=360).map(|k| f64::from(k).to_radians()).map(|th| (c[0] + (a.boss_r - 0.5) * th.cos(), c[1] + (a.boss_r - 0.5) * th.sin()));
            assert!(nearest.any(|(x, z)| (x.abs() <= housing_r(&a, z) && z.abs() <= a.house) || ((0.0..=n_.end).contains(&x) && (z - a.z_apex).abs() <= n_.r)), "1/{n} {v}");
            assert!(c[1].abs() + a.boss_r <= a.house + 1e-9, "1/{n} {v}");
        }
        assert!(seen >= 10, "{seen}");
    }

    #[test]
    fn a_lugs_flare_and_plate_carry_across_the_layers_what_the_plain_lug_did_along_them() {
        let ctx = Ctx::defaults();
        let pr = &ctx.printer;
        let values: Vec<Value> = ["3link", "4link", "panhard"].iter().flat_map(|l| [json!({"links": l}), json!({"kind": "dead", "links": l}), json!({"kind": "portal", "links": l})]).collect();
        let head = hardware::Head::Iso4762.dims(Size::M3).diameter;
        for (n, v, a) in axles(&SCALES, &values) {
            let ctx = Ctx { scale: omicore::settings::Scale { n }, ..Ctx::defaults() };
            let w0 = ctx.scale.size(8.0, 6.0, 0.5);
            let w = lug_width(&ctx, a.boss_clear);
            let plain = ctx.layers(ctx.scale.size(3.0, 2.4, 0.2));
            // Three lines of wall each side of the bolt's hole.
            assert!((w - a.boss_clear) / 2.0 >= grain::WALL_LINES * pr.line - 1e-9, "1/{n} {v}: {w}");
            for lug in &a.lugs {
                let flare = w / 2.0 + lug.top - lug.root;
                assert!(lug.foot >= flare - 1e-9 || lug.dir < 0.0, "1/{n} {v}: {lug:?}");
                if lug.fin {
                    assert!(lug.length >= 3.0 * plain, "1/{n} {v}: {lug:?}");
                    continue;
                }
                assert!(lug.length >= plain && lug.length >= lug_plate(&pr.material, w0, lug_root(lug, w), plain) - 1e-9, "1/{n} {v}: {lug:?}");
                // Beside a boss, the foot stops two lines short of its screw's hole, and the flank is
                // below the boss's top where the upper half's screw head sits on it (the lower's has the pilot).
                if let Some(b) = a.bosses.iter().map(|b| [b[0].abs(), b[1]]).find(|b| (b[1] - lug.z).abs() < 1e-9 && !lug.fore_aft) {
                    assert!(lug.foot <= b[0] - a.boss_clear.max(a.boss_pilot) / 2.0 - pr.min_wall() + 1e-9 || lug.foot <= flare + 1e-9, "1/{n} {v}: {lug:?}");
                    let under_head = lug.top - (b[0] - head / 2.0 - 0.5 - w / 2.0);
                    assert!(lug.dir > 0.0 || under_head <= a.tube + 1e-9 || lug.foot <= b[0] - head / 2.0 - 0.5 + 1e-9, "1/{n} {v}: the flank is {under_head} up under the screw head, the boss {}", a.tube);
                }
            }
        }
    }

    #[test]
    fn a_seat_is_never_inside_a_bore_cut_before_it() {
        // A pressed stub's seat and a printed bushing are narrower than the half-shafts' bore: the
        // bore stops where they start, or they would hold nothing.
        let ctx = Ctx::defaults();
        let values = [json!({"kind": "dead"}), json!({"kind": "dead", "links": "3link"}), json!({"bushings": true}), json!({"kind": "portal", "bushings": true}), json!({}), json!({"kind": "portal"}), json!({"diff": "spool", "bushings": true})];
        let made = axles(&SCALES, &values);
        assert!(made.len() >= 40, "{}", made.len());
        for (n, v, a) in &made {
            let (seat, length) = end_seat(a, &ctx);
            let spans = bore_spans(a, length);
            let ends = [(-a.house - 1.0, -a.house + length), (a.house - length, a.house + 1.0)];
            let carriers = a.diff.as_ref().map(|d| {
                let pb = d.bearing.width_shielded;
                [(a.chamber.0 - pb, a.chamber.0), (a.chamber.1, a.chamber.1 + pb)]
            });
            let mut seats: Vec<((f64, f64), f64)> = ends.iter().map(|z| (*z, seat)).collect();
            if let Some(c) = carriers {
                seats.extend(c.iter().map(|z| (*z, carrier_seat(a, &ctx))));
            }
            for (z, r) in seats.iter().filter(|(_, r)| *r < a.bore) {
                for s in &spans {
                    assert!(s.1 <= z.0 + 1e-9 || s.0 >= z.1 - 1e-9, "1/{n} {v}: the bore {s:?} runs through a seat r {r} at {z:?}");
                }
            }
            // The bore still runs the length of the tubes, seat to seat.
            assert!(spans.iter().all(|s| s.1 > s.0), "1/{n} {v}: {spans:?}");
        }
        // The defaults: the dead beam's stubs pressed into Ø5.15 seats 9.2 deep, the bore stopping
        // at them; with bushings the half-shafts slide in Ø5.55 holes at both ends of the tubes.
        let dead = plan_of(json!({"kind": "dead"})).unwrap();
        assert_eq!(end_seat(&dead, &ctx), (2.575, 9.2));
        assert_eq!(bore_spans(&dead, 9.2), vec![(-79.3, 79.3)]);
        let bushed = plan_of(json!({"bushings": true})).unwrap();
        assert_eq!((end_seat(&bushed, &ctx).0, carrier_seat(&bushed, &ctx)), (2.775, 2.775));
        assert_eq!(bushed.bore, 3.375);
    }

    #[test]
    fn the_pinions_neck_walls_its_pointed_roofs() {
        // The chamber round the pinion and the pocket for its bearings are teardrops whose roofs
        // peak at √2 their radius: the neck keeps a wall over both, at every pinion and scale.
        let wall = 2.4f64.max(5.0 * Ctx::defaults().printer.line);
        let values: Vec<Value> = [8, 10, 13, 16, 20, 25, 30].iter().map(|z| json!({"pinion_teeth": z})).chain([json!({"tube": 11}), json!({"ring_teeth": 100}), json!({"bushings": true}), json!({"kind": "portal"})]).collect();
        let made = axles(&SCALES, &values);
        assert!(made.len() >= 50, "{}", made.len());
        let ctx = Ctx::defaults();
        for (n, v, a) in &made {
            let nk = a.neck.as_ref().unwrap();
            assert!(nk.r - SQRT_2 * nk.chamber_r >= wall - 0.01, "1/{n} {v}: neck {} over the chamber's roof {}", nk.r, SQRT_2 * nk.chamber_r);
            assert!(nk.r - SQRT_2 * nk.seat >= wall - 0.01, "1/{n} {v}: neck {} over the pocket's roof {}", nk.r, SQRT_2 * nk.seat);
            // The pocket's teardrop inside the chamber's, so its cut, started inside the chamber,
            // takes nothing there.
            assert!(nk.seat < nk.chamber_r, "1/{n} {v}: pocket {} chamber {}", nk.seat, nk.chamber_r);
            // The chamber starts at the pinion's toe, clear of carrier bearing A's seat and the
            // half-shaft's bore beside the axle, and reaches past its heel.
            let Some(differential::Ring::Bevel(pin)) = &a.diff.as_ref().unwrap().pinion else { unreachable!() };
            assert!(nk.chamber_from <= pin.apex() - pin.height() && nk.chamber_end >= pin.apex(), "1/{n} {v}");
            let carrier = Ctx { scale: omicore::settings::Scale { n: *n }, ..ctx.clone() };
            assert!(nk.chamber_from >= carrier_seat(a, &carrier).max(a.bore) + 1.0, "1/{n} {v}: chamber from {}", nk.chamber_from);
        }
        // The defaults' neck: a 13-tooth pinion's 8.45 chamber under a 14.35 neck, from x 12.47.
        let a = plan_of(json!({})).unwrap();
        let nk = a.neck.unwrap();
        assert_eq!((nk.chamber_r, nk.r, nk.chamber_from), (8.451034, 14.351567, 12.472733));
    }

    #[test]
    fn the_chambers_roofs_are_short_bridges_inside_the_pumpkins_round() {
        let mut values: Vec<Value> = [20, 30, 40, 60, 80, 90, 100].iter().map(|z| json!({"ring_teeth": z})).chain([json!({"kind": "portal"}), json!({"bushings": true}), json!({"diff": "spool", "bushings": true})]).collect();
        // Large spiders and rings, where the case's flange or the ring reach far along the axle.
        values.extend([json!({"ring_teeth": 20, "diff_module": 3, "ring_module": 3}), json!({"ring_teeth": 24, "diff_module": 3}), json!({"ring_teeth": 30, "diff_module": 1.5}), json!({"ring_teeth": 100, "ring_module": 3})]);
        // The same with a panhard's mount, off the round: the upper half's round grows.
        values.extend([json!({"ring_teeth": 24, "diff_module": 3, "links": "panhard"}), json!({"ring_teeth": 30, "diff_module": 1.5, "links": "panhard"}), json!({"ring_teeth": 30, "links": "panhard"})]);
        let made = axles(&SCALES, &values);
        assert!(made.len() >= 60, "{}", made.len());
        let mut grown = 0;
        for (n, v, a) in &made {
            let ctx = Ctx { scale: omicore::settings::Scale { n: *n }, ..Ctx::defaults() };
            let pr = &ctx.printer;
            let flat = CHAMBER_FLAT * pr.bridge;
            let wall = 2.4f64.max(5.0 * pr.line);
            assert!((a.room[0] - (a.pumpkin_r - wall)).abs() < 1e-6 && (a.room[1] - (a.pumpkin_r + a.grow - wall)).abs() < 1e-6, "{:?}", a.room);
            grown += usize::from(a.need > 0.0);
            // The round grows only where no link mount stands on it.
            assert!(a.grow == 0.0 || a.grow == a.need && !a.lugs.iter().any(|l| l.dir < 0.0 && !l.fore_aft), "1/{n} {v}: {} of {}", a.grow, a.need);
            for upper in [false, true] {
                let room = a.room[usize::from(upper)];
                let (r, cap, b) = roofs(a, upper);
                // Every roof printable but where the round main has stays under what it needs:
                // the lower half's then, and the upper's under a link mount.
                let short = if upper { a.grow >= a.need } else { a.need == 0.0 };
                let w = format!("1/{n} {v} {}", if upper { "upper" } else { "lower" });
                // The teardrop round the case: pointed under a wall, or a flat across it the
                // printer bridges, its corners under a wall.
                assert!(r >= a.case_r && (r - a.case_r).min((r - room * FRAC_1_SQRT_2).abs()) < 1e-5, "{w}: {r}");
                let apex = SQRT_2 * r;
                let across = 2.0 * (apex - cap);
                assert!((across / 2.0).hypot(cap).min(apex) <= room + 1e-5, "{w}: {across} at {cap}");
                assert!(!short || across <= flat + 1e-5, "{w}: {across} across");
                // The bands: inside the round by a wall, their roofs 45° or steeper along the
                // axle but for flats the printer bridges, each between two walls lower than it.
                let foot = a.case_r - 1.0;
                // Each under the teardrop's point or flat, which takes the top off its round.
                assert!(b.iter().all(|p| p[0] <= cap - UNDER_POINT + 1e-6 && p[0] <= room), "{w}: {b:?} in {room}");
                assert!(b.iter().all(|p| (a.chamber.0 - 1e-9..=a.chamber.1 + 1e-9).contains(&p[1])));
                for k in 1..b.len() - 2 {
                    let (p, q) = (b[k], b[k + 1]);
                    if p[0].min(q[0]) <= foot + 1e-6 {
                        continue;
                    }
                    if (p[0] - q[0]).abs() < 1e-9 {
                        assert!(!short || q[1] - p[1] <= flat + 1e-5, "{w}: a {} mm flat", q[1] - p[1]);
                        assert!(b[k - 1][0] < p[0] && b[k + 2][0] < q[0], "{w}: a flat not between walls, {b:?}");
                    } else {
                        assert!((q[0] - p[0]).abs() >= (q[1] - p[1]).abs() - 1e-5, "{w}: {p:?} to {q:?}");
                    }
                }
                // Round the ring and the flange their clearance at least, beside them and over
                // them; round the case's body, the teardrop's round.
                let d = a.diff.as_ref().unwrap();
                let differential::Ring::Bevel(ring) = &d.ring else { unreachable!() };
                let c = &d.case;
                assert!(a.case_r >= c.r_out + CHAMBER_CLEAR - 1e-6);
                let r_at = |z: f64| {
                    let k = b.windows(2).position(|s| s[0][1] <= z && z <= s[1][1] && s[1][1] > s[0][1]).unwrap();
                    let (p, q) = (b[k], b[k + 1]);
                    p[0] + (q[0] - p[0]) * (z - p[1]) / (q[1] - p[1])
                };
                let mut pts: Vec<P> = ring.corners.iter().map(|p| [p[0].min(ring.outside()), -c.h[0] - p[1]]).collect();
                pts.extend([[c.flange.0, -c.ring_gap / 2.0 - c.flange.1], [c.flange.0, c.ring_gap / 2.0 + c.flange.1]]);
                for p in pts {
                    for i in 0..=20 {
                        let dz = CHAMBER_CLEAR * (f64::from(i) / 10.0 - 1.0);
                        let z = p[1] + dz;
                        if (a.chamber.0..=a.chamber.1).contains(&z) {
                            assert!(r_at(z) >= p[0] + (CHAMBER_CLEAR * CHAMBER_CLEAR - dz * dz).sqrt() - 1e-5, "{w}: {p:?} at {z}: {}", r_at(z));
                        }
                    }
                }
            }
        }
        // Only the large spiders and rings grow the upper half's round.
        assert!(grown > 0 && grown < made.len() / 4, "{grown} of {}", made.len());
        // The defaults: the case's teardrop pointed; the ring's and the flange's bands 4.5 mm flats
        // along the axle, the ring's 3 mm inside the wall under the round, the flange's 0.3.
        let a = plan_of(json!({})).unwrap();
        assert_eq!(a.grow, 0.0);
        let (r, cap, b) = roofs(&a, false);
        assert_eq!(roofs(&a, true), (r, cap, b.clone()));
        assert_eq!((r, cap), (round(a.room[0] * FRAC_1_SQRT_2), round(SQRT_2 * r)));
        assert!((band_flat(&b) - 4.5).abs() < 1e-5);
        let tops: Vec<f64> = a.tents.iter().map(|t| round(a.room[0] - t.0)).collect();
        assert!(tops.len() == 2 && (tops[0] - 3.0).abs() < 1e-3 && (tops[1] - 0.3).abs() < 0.01, "{tops:?}");
    }

    /// Main's link mounts and pumpkins (before #82's roofs): each axle's pumpkin's radius and each
    /// lug's place along the axle, its side and its bolt's height from the axis.
    const MAIN_LUGS: &[(f64, &str, f64, &[[f64; 3]])] = &[
            (5.0, r#"{"kind":"beam","links":"3link"}"#, 47.518172, &[[-109.79155, 1.0, 22.0], [109.79155, 1.0, 22.0], [-10.19155, -1.0, 53.518172]]),
            (5.0, r#"{"kind":"beam","links":"4link"}"#, 47.518172, &[[-109.79155, 1.0, 22.0], [109.79155, 1.0, 22.0], [-10.19155, -1.0, 53.518172]]),
            (5.0, r#"{"kind":"beam","links":"panhard"}"#, 47.518172, &[[-109.79155, 1.0, 22.0], [109.79155, 1.0, 22.0], [-161.8, -1.0, 22.0]]),
            (5.0, r#"{"kind":"portal","links":"3link"}"#, 47.518172, &[[-96.89155, 1.0, 22.0], [96.89155, 1.0, 22.0], [-10.19155, -1.0, 53.518172]]),
            (5.0, r#"{"kind":"portal","links":"4link"}"#, 47.518172, &[[-96.89155, 1.0, 22.0], [96.89155, 1.0, 22.0], [-10.19155, -1.0, 53.518172]]),
            (5.0, r#"{"kind":"portal","links":"panhard"}"#, 47.518172, &[[-96.89155, 1.0, 22.0], [96.89155, 1.0, 22.0], [-136.0, -1.0, 22.0]]),
            (5.0, r#"{"kind":"dead","links":"3link"}"#, 0.0, &[[-85.15, 1.0, 22.0], [85.15, 1.0, 22.0], [-85.15, -1.0, 22.0], [85.15, -1.0, 22.0]]),
            (5.0, r#"{"kind":"dead","links":"4link"}"#, 0.0, &[[-85.15, 1.0, 22.0], [85.15, 1.0, 22.0], [-85.15, -1.0, 22.0], [85.15, -1.0, 22.0]]),
            (5.0, r#"{"kind":"dead","links":"panhard"}"#, 0.0, &[[-85.15, 1.0, 22.0], [85.15, 1.0, 22.0], [-161.8, -1.0, 22.0]]),
            (5.0, r#"{"links":"3link","ring_teeth":100}"#, 107.15783, &[[-110.307013, 1.0, 22.0], [110.307013, 1.0, 22.0], [-10.707013, -1.0, 113.15783]]),
            (8.0, r#"{"kind":"beam","links":"3link"}"#, 32.286358, &[[-66.482219, 1.0, 14.0], [66.482219, 1.0, 14.0], [-5.882219, -1.0, 36.286358]]),
            (8.0, r#"{"kind":"beam","links":"4link"}"#, 32.286358, &[[-66.482219, 1.0, 14.0], [66.482219, 1.0, 14.0], [-5.882219, -1.0, 36.286358]]),
            (8.0, r#"{"kind":"beam","links":"panhard"}"#, 32.286358, &[[-66.482219, 1.0, 14.0], [66.482219, 1.0, 14.0], [-93.8, -1.0, 14.0]]),
            (8.0, r#"{"kind":"portal","links":"3link"}"#, 32.286358, &[[-55.782219, 1.0, 14.0], [55.782219, 1.0, 14.0], [-5.882219, -1.0, 36.286358]]),
            (8.0, r#"{"kind":"portal","links":"4link"}"#, 32.286358, &[[-55.782219, 1.0, 14.0], [55.782219, 1.0, 14.0], [-5.882219, -1.0, 36.286358]]),
            (8.0, r#"{"kind":"portal","links":"panhard"}"#, 32.286358, &[[-55.782219, 1.0, 14.0], [55.782219, 1.0, 14.0], [-72.4, -1.0, 14.0]]),
            (8.0, r#"{"kind":"dead","links":"3link"}"#, 0.0, &[[-49.65, 1.0, 14.0], [49.65, 1.0, 14.0], [-49.65, -1.0, 14.0], [49.65, -1.0, 14.0]]),
            (8.0, r#"{"kind":"dead","links":"4link"}"#, 0.0, &[[-49.65, 1.0, 14.0], [49.65, 1.0, 14.0], [-49.65, -1.0, 14.0], [49.65, -1.0, 14.0]]),
            (8.0, r#"{"kind":"dead","links":"panhard"}"#, 0.0, &[[-49.65, 1.0, 14.0], [49.65, 1.0, 14.0], [-93.8, -1.0, 14.0]]),
            (8.0, r#"{"links":"3link","ring_teeth":100}"#, 69.561144, &[[-66.716883, 1.0, 14.0], [66.716883, 1.0, 14.0], [-6.116883, -1.0, 73.561144]]),
            (10.0, r#"{"kind":"beam","links":"3link"}"#, 27.209086, &[[-53.645775, 1.0, 11.0], [53.645775, 1.0, 11.0], [-4.645775, -1.0, 30.209086]]),
            (10.0, r#"{"kind":"beam","links":"4link"}"#, 27.209086, &[[-53.645775, 1.0, 11.0], [53.645775, 1.0, 11.0], [-4.645775, -1.0, 30.209086]]),
            (10.0, r#"{"kind":"beam","links":"panhard"}"#, 27.209086, &[[-53.645775, 1.0, 11.0], [53.645775, 1.0, 11.0], [-74.8, -1.0, 11.0]]),
            (10.0, r#"{"kind":"portal","links":"3link"}"#, 27.209086, &[[-44.745775, 1.0, 11.0], [44.745775, 1.0, 11.0], [-4.645775, -1.0, 30.209086]]),
            (10.0, r#"{"kind":"portal","links":"4link"}"#, 27.209086, &[[-44.745775, 1.0, 11.0], [44.745775, 1.0, 11.0], [-4.645775, -1.0, 30.209086]]),
            (10.0, r#"{"kind":"portal","links":"panhard"}"#, 27.209086, &[[-44.745775, 1.0, 11.0], [44.745775, 1.0, 11.0], [-57.0, -1.0, 11.0]]),
            (10.0, r#"{"kind":"dead","links":"3link"}"#, 0.0, &[[-39.65, 1.0, 11.0], [39.65, 1.0, 11.0], [-39.65, -1.0, 11.0], [39.65, -1.0, 11.0]]),
            (10.0, r#"{"kind":"dead","links":"4link"}"#, 0.0, &[[-39.65, 1.0, 11.0], [39.65, 1.0, 11.0], [-39.65, -1.0, 11.0], [39.65, -1.0, 11.0]]),
            (10.0, r#"{"kind":"dead","links":"panhard"}"#, 0.0, &[[-39.65, 1.0, 11.0], [39.65, 1.0, 11.0], [-74.8, -1.0, 11.0]]),
            (10.0, r#"{"links":"3link","ring_teeth":100}"#, 57.028915, &[[-53.953506, 1.0, 11.0], [53.953506, 1.0, 11.0], [-4.953507, -1.0, 60.028915]]),
            (12.0, r#"{"kind":"beam","links":"3link"}"#, 24.162723, &[[-44.003909, 1.0, 9.5], [44.003909, 1.0, 9.5], [-3.703909, -1.0, 26.912723]]),
            (12.0, r#"{"kind":"beam","links":"4link"}"#, 24.162723, &[[-44.003909, 1.0, 9.5], [44.003909, 1.0, 9.5], [-3.703909, -1.0, 26.912723]]),
            (12.0, r#"{"kind":"beam","links":"panhard"}"#, 24.162723, &[[-44.003909, 1.0, 9.5], [44.003909, 1.0, 9.5], [-59.55, -1.0, 9.5]]),
            (12.0, r#"{"kind":"portal","links":"3link"}"#, 24.162723, &[[-35.503909, 1.0, 9.5], [35.503909, 1.0, 9.5], [-3.703909, -1.0, 26.912723]]),
            (12.0, r#"{"kind":"portal","links":"4link"}"#, 24.162723, &[[-35.503909, 1.0, 9.5], [35.503909, 1.0, 9.5], [-3.703909, -1.0, 26.912723]]),
            (12.0, r#"{"kind":"portal","links":"panhard"}"#, 24.162723, &[[-35.503909, 1.0, 9.5], [35.503909, 1.0, 9.5], [-42.55, -1.0, 9.5]]),
            (12.0, r#"{"kind":"dead","links":"3link"}"#, 0.0, &[[-31.65, 1.0, 9.5], [31.65, 1.0, 9.5], [-31.65, -1.0, 9.5], [31.65, -1.0, 9.5]]),
            (12.0, r#"{"kind":"dead","links":"4link"}"#, 0.0, &[[-31.65, 1.0, 9.5], [31.65, 1.0, 9.5], [-31.65, -1.0, 9.5], [31.65, -1.0, 9.5]]),
            (12.0, r#"{"kind":"dead","links":"panhard"}"#, 0.0, &[[-31.65, 1.0, 9.5], [31.65, 1.0, 9.5], [-59.55, -1.0, 9.5]]),
            (12.0, r#"{"links":"3link","ring_teeth":100}"#, 49.509578, &[[-44.055481, 1.0, 9.5], [44.055481, 1.0, 9.5], [-3.75548, -1.0, 52.259578]]),
            (12.0, r#"{"links":"4link","ring_teeth":20}"#, 24.067953, &[[-44.906607, 1.0, 9.5], [44.906607, 1.0, 9.5], [-4.606607, -1.0, 26.817953]]),
            (16.0, r#"{"kind":"beam","links":"3link"}"#, 23.147269, &[[-33.85662, 1.0, 7.0], [33.85662, 1.0, 7.0], [-3.45662, -1.0, 25.147269]]),
            (16.0, r#"{"kind":"beam","links":"4link"}"#, 23.147269, &[[-33.85662, 1.0, 7.0], [33.85662, 1.0, 7.0], [-3.45662, -1.0, 25.147269]]),
            (16.0, r#"{"kind":"beam","links":"panhard"}"#, 23.147269, &[[-33.85662, 1.0, 7.0], [33.85662, 1.0, 7.0], [-43.3, -1.0, 7.0]]),
            (16.0, r#"{"kind":"portal","links":"3link"}"#, 23.147269, &[[-27.95662, 1.0, 7.0], [27.95662, 1.0, 7.0], [-3.45662, -1.0, 25.147269]]),
            (16.0, r#"{"kind":"portal","links":"4link"}"#, 23.147269, &[[-27.95662, 1.0, 7.0], [27.95662, 1.0, 7.0], [-3.45662, -1.0, 25.147269]]),
            (16.0, r#"{"kind":"portal","links":"panhard"}"#, 23.147269, &[[-27.95662, 1.0, 7.0], [27.95662, 1.0, 7.0], [-31.5, -1.0, 7.0]]),
            (16.0, r#"{"kind":"dead","links":"3link"}"#, 0.0, &[[-23.4, 1.0, 7.0], [23.4, 1.0, 7.0], [-23.4, -1.0, 7.0], [23.4, -1.0, 7.0]]),
            (16.0, r#"{"kind":"dead","links":"4link"}"#, 0.0, &[[-23.4, 1.0, 7.0], [23.4, 1.0, 7.0], [-23.4, -1.0, 7.0], [23.4, -1.0, 7.0]]),
            (16.0, r#"{"kind":"dead","links":"panhard"}"#, 0.0, &[[-23.4, 1.0, 7.0], [23.4, 1.0, 7.0], [-43.3, -1.0, 7.0]]),
            (16.0, r#"{"links":"3link","ring_teeth":100}"#, 47.003132, &[[-34.022805, 1.0, 7.0], [34.022805, 1.0, 7.0], [-3.622805, -1.0, 49.003132]]),
            (24.0, r#"{"kind":"beam","links":"3link"}"#, 23.147269, &[[-23.85662, 1.0, 6.875], [23.85662, 1.0, 6.875], [-3.45662, -1.0, 25.147269]]),
            (24.0, r#"{"kind":"beam","links":"4link"}"#, 23.147269, &[[-23.85662, 1.0, 6.875], [23.85662, 1.0, 6.875], [-3.45662, -1.0, 25.147269]]),
            (24.0, r#"{"kind":"portal","links":"3link"}"#, 23.147269, &[[-21.95662, 1.0, 6.875], [21.95662, 1.0, 6.875], [-3.45662, -1.0, 25.147269]]),
            (24.0, r#"{"kind":"portal","links":"4link"}"#, 23.147269, &[[-21.95662, 1.0, 6.875], [21.95662, 1.0, 6.875], [-3.45662, -1.0, 25.147269]]),
            (24.0, r#"{"kind":"dead","links":"3link"}"#, 0.0, &[[-13.4, 1.0, 6.875], [13.4, 1.0, 6.875], [-13.4, -1.0, 6.875], [13.4, -1.0, 6.875]]),
            (24.0, r#"{"kind":"dead","links":"4link"}"#, 0.0, &[[-13.4, 1.0, 6.875], [13.4, 1.0, 6.875], [-13.4, -1.0, 6.875], [13.4, -1.0, 6.875]]),
            (24.0, r#"{"kind":"dead","links":"panhard"}"#, 0.0, &[[-13.4, 1.0, 6.875], [13.4, 1.0, 6.875], [-23.3, -1.0, 6.875]]),
            (24.0, r#"{"links":"3link","ring_teeth":100}"#, 47.003132, &[[-24.022805, 1.0, 6.875], [24.022805, 1.0, 6.875], [-3.622805, -1.0, 49.003132]]),
            (28.0, r#"{"kind":"beam","links":"3link"}"#, 23.147269, &[[-22.10662, 1.0, 6.875], [22.10662, 1.0, 6.875], [-3.45662, -1.0, 25.147269]]),
            (28.0, r#"{"kind":"beam","links":"4link"}"#, 23.147269, &[[-22.10662, 1.0, 6.875], [22.10662, 1.0, 6.875], [-3.45662, -1.0, 25.147269]]),
            (28.0, r#"{"kind":"portal","links":"3link"}"#, 23.147269, &[[-22.20662, 1.0, 6.875], [22.20662, 1.0, 6.875], [-3.45662, -1.0, 25.147269]]),
            (28.0, r#"{"kind":"portal","links":"4link"}"#, 23.147269, &[[-22.20662, 1.0, 6.875], [22.20662, 1.0, 6.875], [-3.45662, -1.0, 25.147269]]),
            (28.0, r#"{"kind":"dead","links":"3link"}"#, 0.0, &[[-10.65, 1.0, 6.875], [10.65, 1.0, 6.875], [-10.65, -1.0, 6.875], [10.65, -1.0, 6.875]]),
            (28.0, r#"{"kind":"dead","links":"4link"}"#, 0.0, &[[-10.65, 1.0, 6.875], [10.65, 1.0, 6.875], [-10.65, -1.0, 6.875], [10.65, -1.0, 6.875]]),
            (28.0, r#"{"kind":"dead","links":"panhard"}"#, 0.0, &[[-10.65, 1.0, 6.875], [10.65, 1.0, 6.875], [-17.8, -1.0, 6.875]]),
            (28.0, r#"{"links":"3link","ring_teeth":100}"#, 47.003132, &[[-22.272805, 1.0, 6.875], [22.272805, 1.0, 6.875], [-3.622805, -1.0, 49.003132]]),
            // Small rings and large modules, whose chamber needs more than the round's wall leaves:
            // the round, and the upper mount on it, stay main's.
            (5.0, r#"{"kind":"beam","links":"3link","ring_teeth":30}"#, 41.316555, &[[-109.760426, 1.0, 22.0], [109.760426, 1.0, 22.0], [-10.160426, -1.0, 47.316555]]),
            (5.0, r#"{"kind":"beam","links":"4link","ring_teeth":30}"#, 41.316555, &[[-109.760426, 1.0, 22.0], [109.760426, 1.0, 22.0], [-10.160426, -1.0, 47.316555]]),
            (6.0, r#"{"kind":"beam","links":"3link","ring_teeth":30}"#, 36.385906, &[[-90.302352, 1.0, 18.0], [90.302352, 1.0, 18.0], [-7.952352, -1.0, 41.135906]]),
            (6.0, r#"{"kind":"beam","links":"4link","ring_teeth":30}"#, 36.385906, &[[-90.302352, 1.0, 18.0], [90.302352, 1.0, 18.0], [-7.952352, -1.0, 41.135906]]),
            (8.0, r#"{"kind":"beam","links":"3link","ring_teeth":30}"#, 29.981264, &[[-66.400267, 1.0, 14.0], [66.400267, 1.0, 14.0], [-5.800266, -1.0, 33.981264]]),
            (8.0, r#"{"kind":"beam","links":"4link","ring_teeth":30}"#, 29.981264, &[[-66.400267, 1.0, 14.0], [66.400267, 1.0, 14.0], [-5.800266, -1.0, 33.981264]]),
            (8.0, r#"{"diff_module":2.0,"kind":"beam","links":"3link"}"#, 34.403244, &[[-68.182219, 1.0, 14.0], [68.182219, 1.0, 14.0], [-5.882219, -1.0, 38.403244]]),
            (8.0, r#"{"diff_module":2.0,"kind":"beam","links":"4link"}"#, 34.403244, &[[-68.182219, 1.0, 14.0], [68.182219, 1.0, 14.0], [-5.882219, -1.0, 38.403244]]),
            (10.0, r#"{"diff_module":1.5,"kind":"beam","links":"3link"}"#, 28.989933, &[[-54.545775, 1.0, 11.0], [54.545775, 1.0, 11.0], [-4.645775, -1.0, 31.989933]]),
            (10.0, r#"{"diff_module":1.5,"kind":"beam","links":"4link"}"#, 28.989933, &[[-54.545775, 1.0, 11.0], [54.545775, 1.0, 11.0], [-4.645775, -1.0, 31.989933]]),
    ];

    #[test]
    fn the_link_mounts_and_the_lower_halfs_round_stay_where_main_has_them() {
        for &(n, v, pumpkin_r, lugs) in MAIN_LUGS {
            let v: Value = serde_json::from_str(v).unwrap();
            let made = axles(&[n], std::slice::from_ref(&v));
            let (_, _, a) = made.first().unwrap_or_else(|| panic!("1/{n} {v}"));
            assert_eq!(a.pumpkin_r, pumpkin_r, "1/{n} {v}");
            assert_eq!(a.grow, 0.0, "1/{n} {v}");
            let now: Vec<[f64; 3]> = a.lugs.iter().map(|l| [l.z, l.dir, l.top]).collect();
            assert_eq!(now, lugs, "1/{n} {v}");
            // The bands and the teardrop inside the round by a wall.
            if a.diff.is_some() {
                let (_, cap, b) = roofs(a, false);
                assert!(b.iter().all(|p| p[0] <= a.room[0] + 1e-6) && cap <= a.room[0] + 1e-6, "1/{n} {v}");
            }
        }
    }

    #[test]
    fn a_dead_beam_needs_a_tube_between_its_ends() {
        // 30 mm would put the stubs' seats past each other: refused, naming the track; one from
        // the scale grows until the tube fits.
        assert!(matches!(plan_of(json!({"kind": "dead", "track": 30})), Err(Failure::Input("track", _))));
        for (n, v, a) in axles(&SCALES, &[json!({"kind": "dead"}), json!({"kind": "dead", "links": "3link"})]) {
            assert!(a.house - a.end_l >= 2.0 * (a.boss_r + 1.0) - 1e-9, "1/{n} {v}");
            assert!(a.inner > 0.0 && a.outer > a.inner);
        }
    }

    #[test]
    fn a_stub_axle_reaches_from_its_cup_through_the_knuckle_and_the_hex() {
        let a = plan_of(json!({"kind": "stub", "knuckle": 12})).unwrap();
        assert_eq!(stub_length(&a), round(stub_cup_depth(&a) + 0.5 + 12.0 + 6.0));
    }
}
