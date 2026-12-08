//! The geometry of OmiWheels' parts, apart from SolidCraft: the wheel classes and their sizes, the
//! wheel hexes, the rim's section where the tire sits, the tire's section that fits it, and the
//! tread's lugs. Pure math, tested natively.
//!
//! Lengths are in mm. A part is drawn in its own frame: its axis along +Z and z = 0 the face it is
//! printed on. A rim's z = 0 is its outer face (the side you see on the car), a tire's its outer
//! side. A section is drawn as (r, z): the distance from the axis, and the height along it.
//!
//! Every face that looks down leans at most [`Section::lean`] from vertical: 45°, or the printer's
//! overhang limit when that is less. That is what makes a rim printed face down, and a tire printed
//! on its side, need no support.
//!
//! Each number's source is named beside it. "The RC notes" are
//! `docs/research/notes/Printable RC vehicle mechanics/wheels_tracks_motors.md` (section 1, rims;
//! section 2, tires) and `hobby_rc_projects.md`; "the plan" is `docs/vehicle-parts-plan.md`. A size
//! no source gave is marked `// unverified`: an estimate from the class's look, to be checked
//! against a real wheel.

use omicore::outline::P;
use omicore::settings::{Printer, Scale};
use std::f64::consts::PI;

/// The bought wheel hexes and what goes with each, shared through omicore with the parts that
/// carry wheels: OmiChassis' knuckles and arms take the same hubs.
pub use omicore::wheel::{Hex, HEXES};

/// A class of wheel: the sizes a rim and its tire take when the form leaves them at 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Class {
    pub key: &'static str,
    pub title: &'static str,
    /// Bead seat diameter: what the class is named by (2.2 in is 55.9 mm).
    pub bead: f64,
    /// The rim's width.
    pub width: f64,
    /// The lips' height over the bead seat, and their thickness.
    pub lip: f64,
    pub lip_t: f64,
    /// The flat of the bead seat, between a lip's slope and the ridge.
    pub channel: f64,
    /// The ridge inside each bead seat that keeps the bead out at its lip.
    pub ridge: f64,
    /// The barrel's wall.
    pub wall: f64,
    /// The bought hex the class's wheels take, across flats.
    pub hex: f64,
    /// The tire's outside diameter and width.
    pub tire: f64,
    pub tire_width: f64,
    /// The tread's lug height.
    pub lug: f64,
}

/// The real classes, at their real sizes, so that bought tires and hexes fit.
pub const CLASSES: [Class; 7] = [
    // HPI and Topline 26 mm touring rims are 52 across: 49 on the seat under 1.5 mm lips; tires 64
    // to 65 across and 26 wide (the RC notes, section 1). The printed tire wraps the lips, so the
    // rim is a little narrower than it: 23.5. Lips, seat, ridge and wall unverified.
    Class { key: "touring", title: "Touring 26 mm (1/10)", bead: 49.0, width: 23.5, lip: 1.5, lip_t: 1.2, channel: 4.0, ridge: 1.0, wall: 1.2, hex: 12.0, tire: 64.0, tire_width: 26.0, lug: 1.0 },
    // Axial SCX10 1.9: 48.5 on a 4.0 seat, lips 2.0 × 1.7, ridge 1.0, wall 1.75, 26.5 wide (the RC
    // notes' wheel_studio presets); 1.9 × 25.4 = 48.26. The tire's size is unverified.
    Class { key: "crawler", title: "Crawler 1.9 in (1/10)", bead: 48.3, width: 26.5, lip: 2.0, lip_t: 1.7, channel: 4.0, ridge: 1.0, wall: 1.75, hex: 12.0, tire: 108.0, tire_width: 42.0, lug: 2.4 },
    // Team Associated B64 and B74, TLR 22: 55.9, lips 2.3 × 1.0 to 1.2, seat 5.5 to 5.9, ridge
    // 1.5 (the RC notes' presets); 30 wide and an 85 × 35 tire (the plan's card). Wall 1.4, for print.
    Class { key: "buggy", title: "Buggy 2.2 in (1/10)", bead: 55.9, width: 30.0, lip: 2.3, lip_t: 1.2, channel: 5.5, ridge: 1.5, wall: 1.4, hex: 12.0, tire: 85.0, tire_width: 35.0, lug: 2.0 },
    // 2.8 × 25.4 (AMain, in the RC notes). Width, lips, seat and tire unverified.
    Class { key: "truck", title: "Truck 2.8 in (1/10)", bead: 71.1, width: 42.0, lip: 2.5, lip_t: 1.5, channel: 6.0, ridge: 1.5, wall: 1.6, hex: 12.0, tire: 112.0, tire_width: 50.0, lug: 2.6 },
    // 1/8 buggies: 3.3 in, 17 mm hexes (AMain). Width, lips, seat and tire unverified.
    Class { key: "buggy8", title: "Buggy 3.3 in (1/8)", bead: 83.8, width: 42.0, lip: 2.5, lip_t: 1.5, channel: 6.0, ridge: 2.0, wall: 1.6, hex: 17.0, tire: 115.0, tire_width: 46.0, lug: 2.6 },
    // 1/8 monster trucks and truggies: 3.8 in, 17 mm hexes (AMain). The rest unverified.
    Class { key: "monster", title: "Monster 3.8 in (1/8)", bead: 96.5, width: 50.0, lip: 3.0, lip_t: 2.0, channel: 7.0, ridge: 2.0, wall: 2.0, hex: 17.0, tire: 165.0, tire_width: 70.0, lug: 4.0 },
    // 1/24 micro crawlers: 1.0 in beads (the beadlock insert sizes in hobby_rc_projects.md), 7 mm
    // hexes (the plan). Width, lips, seat and tire unverified.
    Class { key: "micro", title: "Micro crawler 1.0 in (1/24)", bead: 25.4, width: 12.0, lip: 1.0, lip_t: 0.9, channel: 2.5, ridge: 0.6, wall: 1.0, hex: 7.0, tire: 57.0, tire_width: 20.0, lug: 1.4 },
];

/// The 1/10 wheel the scale's class is drawn from: the 2.2 in buggy's.
const REFERENCE: Class = CLASSES[2];

impl Class {
    /// The class a form's `class` names: one of [`CLASSES`], or for `scale` (and any other) the
    /// 1/10 buggy wheel at this scale. Its walls and lips' thickness stay as they are; its sizes
    /// follow the scale, each kept above what still prints and rounded; its hex is the bought one
    /// for the scale ([`Hex::for_scale`]).
    pub fn of(key: &str, scale: Scale) -> Class {
        if let Some(c) = CLASSES.iter().find(|c| c.key == key) {
            return *c;
        }
        let r = REFERENCE;
        Class {
            key: "scale",
            title: "From the scale",
            bead: scale.size(r.bead, 15.0, 0.1),
            width: scale.size(r.width, 6.0, 0.5),
            lip: scale.size(r.lip, 0.8, 0.1),
            lip_t: r.lip_t,
            channel: scale.size(r.channel, 1.5, 0.1),
            ridge: scale.size(r.ridge, 0.4, 0.1),
            wall: r.wall,
            hex: Hex::for_scale(scale).af,
            tire: scale.size(r.tire, 20.0, 1.0),
            tire_width: scale.size(r.tire_width, 8.0, 0.5),
            lug: scale.size(r.lug, 0.4, 0.1),
        }
    }

    /// The rim's section this class makes on `printer`, on a bead seat `bead` mm across, `width`
    /// wide: the class's lips, seats and ridges, the lips at least two lines thick and the slopes
    /// leaning as the printer's overhang limit lets them ([`lean_for`]). A width of 0 is the
    /// class's, made wider, to the half millimetre, when this printer needs more room for the
    /// lips, seats and ridges than the class has: a low overhang limit steepens the slopes, a wide
    /// nozzle thickens the lips. A width given is kept, for [`Section::check`] to judge.
    pub fn section(&self, bead: f64, width: f64, beadlock: bool, printer: &Printer) -> Section {
        let mut sec = Section { bead, width, lip: self.lip, lip_t: self.lip_t.max(printer.min_wall()), channel: self.channel, ridge: self.ridge, beadlock, lean: lean_for(printer.overhang) };
        if width <= 0.0 {
            sec.width = self.width.max((2.0 * sec.least_width() - 1e-9).ceil() / 2.0);
        }
        sec
    }

    /// The barrel's wall on `printer`: the class's, or two lines when that is thicker.
    pub fn wall_on(&self, printer: &Printer) -> f64 {
        self.wall.max(printer.min_wall())
    }
}

/// The part of a rim the tire sits on: its two bead seats, each between a lip and a ridge, and the
/// barrel between them. The same numbers draw the rim and the tire that fits it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Section {
    /// Bead seat diameter.
    pub bead: f64,
    /// The rim's width, from its outer face to its inner face (a beadlock ring adds to it).
    pub width: f64,
    pub lip: f64,
    pub lip_t: f64,
    pub channel: f64,
    pub ridge: f64,
    /// The outer lip is a ring screwed on (a beadlock), so the outer seat runs to the outer face.
    pub beadlock: bool,
    /// How far the slopes lean from vertical, radians: the lips' sides that face the seat, and the
    /// ridges'. 45°, or the overhang limit when that is less.
    pub lean: f64,
}

/// The slopes' lean for a printer whose overhang limit is `limit` degrees: 45°, or the limit when
/// that is less. Radians.
pub fn lean_for(limit: f64) -> f64 {
    limit.min(45.0).to_radians()
}

impl Section {
    /// The bead seat's radius.
    pub fn seat(&self) -> f64 {
        self.bead / 2.0
    }

    /// The lips' outer radius.
    pub fn tip(&self) -> f64 {
        self.seat() + self.lip
    }

    /// How far up the axis a slope `dr` wide rises.
    pub fn rise(&self, dr: f64) -> f64 {
        dr / self.lean.tan()
    }

    /// Heights from the outer face, on the outer side: where the lip's slope reaches the seat, where
    /// the seat ends at the ridge, the ridge's top, and where the ridge comes back down to the
    /// barrel. The inner side is the same from the inner face. With a beadlock the seat runs from
    /// the outer face, and the heights are the same.
    pub fn marks(&self) -> [f64; 4] {
        let c = self.lip_t + self.rise(self.lip);
        let d = c + self.channel;
        let e = d + self.rise(self.ridge);
        [c, d, e, e + self.rise(self.ridge)]
    }

    /// The barrel between the two ridges: its length along the axis.
    pub fn middle(&self) -> f64 {
        self.width - 2.0 * self.marks()[3]
    }

    /// The rim's outside where the tire touches it, (r, z) from the outer face (z = 0) to the inner
    /// face (z = width): the outer lip's tip and slope, the seat, the ridge, the barrel, and the
    /// same again on the inner side. With a beadlock, the outer side starts on the seat at the
    /// outer face, the ring being the lip.
    pub fn contour(&self) -> Vec<P> {
        let (s, t, w) = (self.seat(), self.tip(), self.width);
        let [c, d, e, f] = self.marks();
        let r = s + self.ridge;
        let mut pts = if self.beadlock { vec![[s, 0.0]] } else { vec![[t, 0.0], [t, self.lip_t], [s, c]] };
        pts.extend([[s, d], [r, e], [s, f], [s, w - f], [r, w - e], [s, w - d], [s, w - c], [t, w - self.lip_t], [t, w]]);
        pts
    }

    /// The narrowest rim whose bead seats fit: both sides need `marks()[3]` from their face, and
    /// 0.4 mm of barrel between them.
    pub fn least_width(&self) -> f64 {
        2.0 * self.marks()[3] + 0.4
    }

    /// Why the bead seats don't fit the width, if they don't (but for the arithmetic's last digits).
    pub fn check(&self) -> Result<(), String> {
        let need = self.least_width();
        if self.width < need - 1e-9 {
            return Err(format!("is {} mm, and the lips, bead seats and ridges of this rim need at least {need:.1} mm", self.width));
        }
        Ok(())
    }
}

/// A tire's shape, round the rim's section it fits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TireShape {
    /// Outside radius, over the lugs (or the ribs).
    pub outside: f64,
    /// The tread band's radius, where the lugs stand.
    pub band: f64,
    /// The tire's width.
    pub width: f64,
    /// How far the tire reaches past the rim's outer face. With a beadlock, the little it is
    /// squeezed by the ring.
    pub below: f64,
    /// The chamfers at the tread's shoulders, how far in they reach: the inner side's at 45°,
    /// the outer side's, which looks down, leaning as the slopes do ([`TireShape::shoulder_rise`]).
    pub shoulder: f64,
    /// The solid tread under the lugs, and how deep the lugs' roots reach into it.
    pub tread_layer: f64,
    pub roots: f64,
    /// The sidewall's thickness, beside the bead and under the cavity.
    pub side: f64,
    /// Ribs round the tread: their height and count; none when 0.
    pub ribs: (f64, u32),
    /// The tire is hollow, for an insert.
    pub cavity: bool,
    /// Added to every radius of the tire's inside where it touches the rim: negative, so the bead
    /// grips its seat.
    pub grip: f64,
    /// The tire is closed round the rim and hollow inside, its chambers' walls these
    /// ([`TireShape::chambers`]); none when it is solid or hollow for an insert.
    pub chambered: Option<Walls>,
}

/// The thin walls of a chambered tire, each a whole number of the printer's lines (or layers, for
/// the sidewalls, which lie flat).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Walls {
    /// The rings between chambers and the liner on the barrel: two lines.
    pub wall: f64,
    /// The sidewalls, the floor on the bed and the ceiling under the inner side: whole layers.
    pub sidewall: f64,
    /// The 45° gussets in the chambers' bottom corners, where the walls meet the floor.
    pub gusset: f64,
}

/// A tire's section, (r, z) in its own frame (z = 0 its outer side, which it prints on).
#[derive(Clone, Debug, PartialEq)]
pub struct TireSection {
    pub outline: Vec<P>,
    /// The hollow inside, open to the rim's barrel: what an insert fills.
    pub cavity: Option<Cavity>,
    /// The closed hollow of a chambered tire.
    pub chambers: Option<Chambers>,
}

/// The hollow of a chambered tire, inside its section: annular chambers side by side from the
/// bead walls out to the tread band, each one's roof a pointed arch whose two legs lean as the
/// slopes do and meet under the ceiling, the rings between them standing on the floor. The first
/// reaches in over the barrel between the beads, where the tire is a liner two lines thick.
#[derive(Clone, Debug, PartialEq)]
pub struct Chambers {
    /// Each chamber's section, counter-clockwise.
    pub cells: Vec<Vec<P>>,
    /// The bead walls' outer face and the tread band's inner face: where the spokes run between.
    pub inner: f64,
    pub outer: f64,
    /// The floor's top and the ceiling's underside.
    pub floor: f64,
    pub ceiling: f64,
    /// The spokes' sections, one across each chamber: the chamber grown [`SPOKE_PAST`] into every
    /// wall round it, so a spoke joins the floor, the ceiling, the bead wall, the rings and the
    /// tread band, and never reaches the tire's outside (every wall is thicker).
    pub spans: Vec<Vec<P>>,
}

/// How far a chambered tire's spokes reach past its chambers into the walls round them, at most:
/// and no more than 0.35 of a wall, so the spokes either side of a ring stay apart.
pub const SPOKE_PAST: f64 = 0.3;

/// The polygon `pts` less what lies where `f`, a linear function of the point, is negative.
fn clip(pts: &[P], f: impl Fn(P) -> f64) -> Vec<P> {
    let mut out = Vec::with_capacity(pts.len() + 2);
    for (i, &a) in pts.iter().enumerate() {
        let b = pts[(i + 1) % pts.len()];
        let (fa, fb) = (f(a), f(b));
        if fa >= 0.0 {
            out.push(a);
        }
        if (fa >= 0.0) != (fb >= 0.0) {
            let u = fa / (fa - fb);
            out.push([a[0] + u * (b[0] - a[0]), a[1] + u * (b[1] - a[1])]);
        }
    }
    dedup(&mut out);
    if out.len() > 1 && (out[0][0] - out[out.len() - 1][0]).abs() < 1e-9 && (out[0][1] - out[out.len() - 1][1]).abs() < 1e-9 {
        out.pop();
    }
    out
}

/// The tire's hollow: a floor, an outer wall and a roof that leans in at the slopes' lean, so the
/// tire prints without support; it is open to the barrel above the outer bead. Where the corner of
/// the floor and the outer wall would come within a wall of the tread's shoulder, it is cut off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cavity {
    /// The outer bead's wall, where the floor starts.
    pub inner: f64,
    /// The outer wall.
    pub outer: f64,
    /// The floor's height.
    pub floor: f64,
    /// Where the floor ends: `outer`, or short of it where the corner is cut off. The cut rises
    /// from there to the outer wall leaning `lean` from the axis, so the insert's face on it looks
    /// down no steeper than the roof does.
    pub corner: f64,
    /// The roof's line: it reaches the barrel (`seat`) at height `top` and falls `1 / tan(lean)`
    /// for each mm outwards.
    pub seat: f64,
    pub top: f64,
    pub lean: f64,
}

impl Cavity {
    /// The roof's height at radius `r`.
    pub fn roof(&self, r: f64) -> f64 {
        self.top - (r - self.seat) / self.lean.tan()
    }

    /// The cavity's section: floor, the cut across its corner, outer wall, roof, and the outer
    /// bead's wall and top; open to the barrel between the bead's top and where the roof meets it.
    /// A cavity whose roof meets the floor (or the cut) before the outer wall ends there.
    pub fn outline(&self, bead_top: f64) -> Vec<P> {
        let wall_top = self.roof(self.outer);
        let mut pts = vec![[self.inner, bead_top], [self.inner, self.floor]];
        if wall_top > self.floor {
            pts.extend([[self.outer, self.floor], [self.outer, wall_top]]);
        } else {
            pts.push([self.seat + (self.top - self.floor) * self.lean.tan(), self.floor]);
        }
        pts.extend([[self.seat, self.top], [self.seat, bead_top]]);
        self.cut(pts, 0.0)
    }

    /// An insert that fills the cavity, `gap` short of every wall: the part of the cavity outside
    /// the outer bead's wall, so that it stands on a flat floor and its top is the roof's slope.
    /// None when nothing is left, or too little of a floor to stand on.
    pub fn insert(&self, gap: f64) -> Option<Vec<P>> {
        let (r0, r1, z0) = (self.inner + gap, self.outer - gap, self.floor + gap);
        // The roof's line moved down so it stands `gap` off the roof, square to it.
        let down = gap / self.lean.sin();
        let roof = |r: f64| self.roof(r) - down;
        if r1 <= r0 + 0.5 || roof(r0) <= z0 + 0.5 {
            return None;
        }
        let mut pts = vec![[r0, z0]];
        if roof(r1) > z0 {
            pts.extend([[r1, z0], [r1, roof(r1)]]);
        } else {
            pts.push([r0 + (roof(r0) - z0) * self.lean.tan(), z0]);
        }
        pts.push([r0, roof(r0)]);
        let pts = self.cut(pts, gap);
        let foot = pts.iter().filter(|p| (p[1] - z0).abs() < 1e-9).map(|p| p[0]).fold(f64::MIN, f64::max);
        (foot > r0 + 0.5).then_some(pts)
    }

    /// The polygon `pts` less what lies past the cut across the corner moved `inset` into the
    /// cavity, square to it: past r = corner + (z − floor) tan(lean) − inset / cos(lean). As it is
    /// when the corner is not cut.
    fn cut(&self, pts: Vec<P>, inset: f64) -> Vec<P> {
        if self.corner >= self.outer - 1e-9 {
            return pts;
        }
        let t = self.lean.tan();
        let k = self.corner - self.floor * t - inset / self.lean.cos();
        // How far inside the cut a point lies, along r.
        let within = |p: P| k + p[1] * t - p[0];
        let mut out = Vec::with_capacity(pts.len() + 1);
        for (i, &a) in pts.iter().enumerate() {
            let b = pts[(i + 1) % pts.len()];
            let (da, db) = (within(a), within(b));
            if da >= 0.0 {
                out.push(a);
            }
            if (da >= 0.0) != (db >= 0.0) {
                let u = da / (da - db);
                out.push([a[0] + u * (b[0] - a[0]), a[1] + u * (b[1] - a[1])]);
            }
        }
        dedup(&mut out);
        out
    }
}

/// A refusal: the input it blames (a field of the tire's form), and why.
pub type Refusal = (&'static str, String);

impl TireShape {
    /// How far up the axis the shoulder's chamfer on the outer side rises, `shoulder` wide: it
    /// looks down, so it leans as the rim's slopes do ([`Section::rise`]), 45° or steeper.
    pub fn shoulder_rise(&self, sec: &Section) -> f64 {
        sec.rise(self.shoulder)
    }

    /// The tire's section round the rim's `sec`, in the tire's frame (the rim's outer face is at
    /// z = `below`), and its cavity when it is hollow. A refusal names the tire's input to change.
    pub fn section(&self, sec: &Section) -> Result<TireSection, Refusal> {
        let g = self.grip;
        let dz = self.below;
        let (s, t) = (sec.seat() + g, sec.tip() + g);
        let w = self.width;
        let z = |rim_z: f64| rim_z + dz;
        // Inside, from the inner side down, following the rim's contour (shifted by the grip).
        let contour: Vec<P> = sec.contour().into_iter().map(|[r, h]| [r + g, z(h)]).collect();
        let (band, ch) = (self.band, self.shoulder);
        if band - ch <= t + self.side {
            let least = 2.0 * (t + self.side + ch + (self.outside - band)) + 0.1;
            return Err(("diameter", format!("is {:.1} mm, which leaves no room for the tire over the rim's lips: at least {least:.1}", 2.0 * self.outside)));
        }
        let top = w;
        if top < z(sec.width) + self.side - 1e-9 || dz < -1e-9 {
            let least = if sec.beadlock { sec.width + dz + self.side } else { sec.width + 2.0 * self.side };
            return Err(("tire_width", format!("is {w:.1} mm, which leaves the rim's lips uncovered: at least {least:.1} on a {} mm rim", sec.width)));
        }
        let mut out: Vec<P> = Vec::new();
        // The outer side, on the bed: from the bead (or the lip's tip) out to the shoulder, whose
        // chamfer looks down and leans as the slopes do (45°, or the overhang limit when less).
        let bottom_inner = if sec.beadlock { s } else { t };
        let ch_rise = self.shoulder_rise(sec);
        out.push([bottom_inner, 0.0]);
        out.push([band - ch, 0.0]);
        out.push([band, ch_rise]);
        // The tread: ribs, or a plain band the lugs stand on.
        let (rib_h, ribs) = self.ribs;
        if ribs > 0 && rib_h > 0.0 {
            let rise = sec.rise(rib_h);
            let span = top - ch - ch_rise;
            let pitch = span / f64::from(ribs);
            // Each rib: a slope out, a flat as long as the rib is high, a slope back.
            let flat = (pitch - 2.0 * rise - rib_h).max(pitch * 0.2);
            let groove = pitch - 2.0 * rise - flat;
            if groove < 0.2 {
                return Err(("lug_height", format!("is {rib_h} mm: {ribs} ribs that tall need {:.1} mm of tread across", f64::from(ribs) * (2.0 * rise + rib_h + 0.4) + ch + ch_rise)));
            }
            for k in 0..ribs {
                let z0 = ch_rise + groove / 2.0 + f64::from(k) * pitch;
                out.extend([[band, z0], [band + rib_h, z0 + rise], [band + rib_h, z0 + rise + flat], [band, z0 + 2.0 * rise + flat]]);
            }
        }
        out.push([band, top - ch]);
        out.push([band - ch, top]);
        // The inner side's face, in to the lip's tip, then down the rim's contour.
        out.push([t, top]);
        let n = contour.len();
        // The contour from the inner lip down to the inner ridge's foot: its last 6 points,
        // reversed (tip at the face, tip under the lip, the lip's slope, the seat's end, the ridge's
        // top, the ridge's foot).
        let inner_side: Vec<P> = contour[n - 6..].iter().rev().copied().collect();
        out.extend(inner_side.iter().skip(1).copied());
        let roof_foot = inner_side[5];
        // The outer side's contour, from the ridge's foot down to the face.
        let outer_side: Vec<P> = contour[..n - 6].iter().rev().copied().collect();
        let bead_top = outer_side[0][1];
        let cavity = if self.cavity {
            let inner = t + self.side;
            let outer = band - self.tread_layer - self.roots;
            // The shoulder's chamfer runs r = band − ch + z tan(lean). The floor ends a wall short
            // of it, square to it (the thinner of the sidewall and the tread layer, which meet
            // there), and the corner is cut off from there up to the outer wall: leaning as the
            // chamfer does, the cut keeps that wall from it as it rises.
            let wall = self.side.min(self.tread_layer);
            let corner = outer.min(band - ch + self.side * sec.lean.tan() - wall / sec.lean.cos());
            let c = Cavity { inner, outer, floor: self.side, corner, seat: s, top: roof_foot[1], lean: sec.lean };
            if corner <= inner + 1.0 || c.roof(inner) <= bead_top + 0.5 || c.roof(inner) <= c.floor + 1.0 {
                return Err(("insert", "leaves no room inside this tire: a larger tire, or a solid one".into()));
            }
            let hollow = c.outline(bead_top);
            // From the roof's foot at the barrel, round the hollow: the roof, the outer wall, the
            // floor and the bead's wall, to the bead's top beside the hollow.
            out.extend(hollow.iter().rev().skip(1).copied());
            Some(c)
        } else {
            None
        };
        // The outer bead from its top at the barrel, down to the face (the ring's face with a
        // beadlock, else past the lip).
        out.extend(outer_side.iter().copied());
        if !sec.beadlock {
            // Down the lip's outside to the tire's own outer face.
            out.push([t, 0.0]);
        } else {
            out.push([s, 0.0]);
        }
        // The first point closes the loop; drop a repeat of it.
        if out.last() == out.first() {
            out.pop();
        }
        dedup(&mut out);
        let chambers = match self.chambered {
            Some(walls) if !self.cavity => Some(self.chambers(sec, walls)?),
            _ => None,
        };
        Ok(TireSection { outline: out, cavity, chambers })
    }

    /// The hollow of a chambered tire round the rim's `sec`, inside the solid tire's outline.
    ///
    /// From the bead walls (the lip's tip and a sidewall out) to the tread band (the tread layer
    /// and the lugs' roots in), between the floor and the ceiling, it is split into chambers by
    /// rings `walls.wall` thick: as many as make the least TPU, the rings' against the haunches
    /// over the arches (a cell `c` wide holds about c² / 4 tan(lean) of haunch for each mm round
    /// the tire, a ring `wall` by its height: c = 2 √(wall · height · tan(lean)) balances them),
    /// and more when the arch would not fit under the ceiling. Each chamber's roof is a pointed
    /// arch: its legs lean `lean` from the axis and meet at the ceiling's underside, so every layer
    /// of the haunches over them rests on half a line of the one below and the tire prints with its
    /// axis vertical and no support. Their bottom corners have 45° gussets, so no wall meets the
    /// floor in a notch. The first chamber reaches in over the barrel between the beads, the liner
    /// there two lines thick, the beads' faces over it chamfered at the lean `walls.wall` from the
    /// ridges. The corner by the shoulder's chamfer on the bed keeps a wall from it, as a hollow
    /// tire's does.
    pub fn chambers(&self, sec: &Section, walls: Walls) -> Result<Chambers, Refusal> {
        let g = self.grip;
        let (s, t) = (sec.seat() + g, sec.tip() + g);
        let (lean, k) = (sec.lean, sec.lean.tan());
        let (floor, ceiling) = (walls.sidewall, self.width - walls.sidewall);
        let inner = t + self.side;
        let outer = self.band - self.tread_layer - self.roots;
        let (span, height, gs, wall) = (outer - inner, ceiling - floor, walls.gusset, walls.wall);
        let none = || ("insert", "leaves no room for chambers inside this tire: a larger tire, or a solid one".to_string());
        let width = |n: u32| (span - f64::from(n - 1) * wall) / f64::from(n);
        let best = 2.0 * (wall * height * k).sqrt();
        let mut n = ((span / best).round() as u32).max(1);
        // An arch over a chamber `c` wide stands c / 2 tan(lean) under the ceiling: its legs start
        // on walls a millimetre over the gussets.
        while width(n) / (2.0 * k) > height - gs - 1.0 && width(n) > 2.0 * gs + 1.0 {
            n += 1;
        }
        let c = width(n);
        if c < 2.0 * gs + 1.0 || c / (2.0 * k) > height - gs - 1.0 {
            return Err(none());
        }
        // The liner over the barrel, between the beads: their faces over it run a wall from the
        // ridges' slopes, which lean as the arches do, so they look down no steeper.
        let [.., f] = sec.marks();
        let (bead_top, top) = (f + self.below, sec.width - f + self.below);
        let rise = wall * (1.0 - lean.cos()) / lean.sin();
        let liner = s + wall;
        let (z_ob, z_ib) = (bead_top + rise, top - rise);
        let gap = liner < inner - 0.2 && z_ib - z_ob >= 1.0;
        let above = self.width + 10.0;
        let keep = self.side.min(self.tread_layer) / lean.cos();
        // Chamber `i`, grown `grow` into every wall round it: each edge moved out square to itself.
        let cell = |i: u32, grow: f64| {
            let a = inner + f64::from(i) * (c + wall);
            let b = a + c;
            let mid = (a + b) / 2.0;
            // The arches' apexes rise into the ceiling at most half its thickness.
            let (up, out) = ((grow / lean.sin()).min(0.5 * walls.sidewall), grow / lean.cos());
            let mut pts = vec![[a - grow, floor - grow], [b + grow, floor - grow], [b + grow, above], [a - grow, above]];
            if i == 0 && gap {
                // The reach in over the barrel grows less: its corners face the ridges' slopes,
                // which a corner moved `g` along both axes comes up to √2 `g` closer to.
                let g = grow / 2f64.sqrt();
                let (l, r, up) = (liner - g, a - grow, g / lean.sin());
                pts.extend([[r, z_ib + up + (r - liner) / k], [l, z_ib + up + (l - liner) / k], [l, z_ob - g], [r, z_ob - g]]);
            }
            let mut pts = clip(&pts, |p| ceiling + up - (mid - p[0]) / k - p[1]);
            pts = clip(&pts, |p| ceiling + up - (p[0] - mid) / k - p[1]);
            pts = clip(&pts, |p| (p[0] - a) + (p[1] - floor) - gs + grow * 2f64.sqrt());
            pts = clip(&pts, |p| (b - p[0]) + (p[1] - floor) - gs + grow * 2f64.sqrt());
            if i == n - 1 {
                // A wall (the thinner of the sidewall and the tread layer, which meet there) from
                // the shoulders' chamfers: on the bed, r = band − shoulder + z tan(lean); on the
                // inner side, at 45°, r + z = band + width − shoulder. Under that one the chamber's
                // roof leans `lean`, from a wall inside it at the ceiling down and out, so it looks
                // down no steeper than the arches and keeps more than the wall below.
                pts = clip(&pts, |p| self.band - self.shoulder + p[1] * k - keep + out - p[0]);
                let at_ceiling = self.band + self.width - self.shoulder - self.side.min(self.tread_layer) * 2f64.sqrt() - ceiling;
                pts = clip(&pts, |p| at_ceiling + (ceiling - p[1]) * k + out - p[0]);
            }
            pts
        };
        let mut cells = Vec::new();
        let mut spans = Vec::new();
        for i in 0..n {
            let pts = cell(i, 0.0);
            if pts.len() < 3 {
                return Err(none());
            }
            cells.push(pts);
            spans.push(cell(i, SPOKE_PAST.min(0.35 * wall)));
        }
        Ok(Chambers { cells, inner, outer, floor, ceiling, spans })
    }
}

/// Removes points that repeat the one before them.
fn dedup(pts: &mut Vec<P>) {
    pts.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9);
}

/// A tread pattern of lugs: what each one round the tire looks like, unrolled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tread {
    Slick,
    Ribs,
    Blocks,
    Chevrons,
    Crawler,
}

impl Tread {
    pub fn from_key(key: &str) -> Tread {
        match key {
            "slick" => Tread::Slick,
            "ribs" => Tread::Ribs,
            "chevrons" => Tread::Chevrons,
            "crawler" => Tread::Crawler,
            _ => Tread::Blocks,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Tread::Slick => "slick",
            Tread::Ribs => "ribs",
            Tread::Blocks => "blocks",
            Tread::Chevrons => "chevrons",
            Tread::Crawler => "crawler",
        }
    }

    /// Its lugs' height for a class whose lugs are `lug` high: ribs are lower, crawler lugs taller.
    pub fn lug_height(self, lug: f64) -> f64 {
        let k = match self {
            Tread::Slick => 0.0,
            Tread::Ribs => 0.6,
            Tread::Blocks | Tread::Chevrons => 1.0,
            Tread::Crawler => 1.6,
        };
        (k * lug * 10.0).round() / 10.0
    }

    /// The distance between lugs round the tire, for a tire `width` wide: blocks and chevrons
    /// about a third of the width, crawler lugs half of it.
    pub fn pitch(self, width: f64) -> f64 {
        match self {
            Tread::Crawler => 0.5 * width,
            _ => 0.3 * width,
        }
    }

    /// Whether it is lugs (made round the tire by a pattern), not part of the section.
    pub fn has_lugs(self) -> bool {
        matches!(self, Tread::Blocks | Tread::Chevrons | Tread::Crawler)
    }
}

/// The lugs of one step of a tread, unrolled: (u, z), u along the tread's circumference at the band
/// (mm), z across it from the tire's outer side. Each lug is a closed polygon; the step repeats
/// every `pitch` round the tire, and no lug runs into another or into the next step's. Every edge
/// on a lug's underside (facing −z) leans at most `lean` from the axis, so the lugs print without
/// support on a tire printed on its side; a lug's end that faces down is pointed, or lies on the
/// bed.
pub fn lugs(tread: Tread, pitch: f64, width: f64, lean: f64) -> Vec<Vec<P>> {
    match tread {
        Tread::Slick | Tread::Ribs => Vec::new(),
        Tread::Blocks => {
            // Two rows of diamonds, staggered half a step: their sides lean `lean` from the axis.
            let a = (0.38 * pitch).min(0.25 * width * lean.tan());
            let b = a / lean.tan();
            let diamond = |u: f64, z: f64| vec![[u + a, z], [u, z + b], [u - a, z], [u, z - b]];
            vec![diamond(0.0, 0.25 * width), diamond(pitch / 2.0, 0.75 * width)]
        }
        Tread::Chevrons => {
            // A V across the tread, from both sides to the middle, its arms leaning 35° (or the
            // lean, when less) from the axis; the point leads.
            let alpha = lean.min(35f64.to_radians());
            let bar = 0.35 * pitch;
            let d = width / 2.0 * alpha.tan();
            let h = bar / 2.0;
            vec![vec![[-h, 0.0], [d - h, width / 2.0], [-h, width], [h, width], [d + h, width / 2.0], [h, 0.0]]]
        }
        Tread::Crawler => {
            // Long lugs from each side past the middle, half a step apart and leaning 15°, both the
            // same way, so they never meet: the one from the outer side stands on the bed; the one
            // from the inner side ends in a point, its sides leaning `lean`.
            let beta = 15f64.to_radians().min(lean);
            let w = 0.38 * pitch;
            let (za, zb) = (0.58 * width, 0.42 * width);
            let at = |z: f64| z * beta.tan();
            let a = vec![[-w / 2.0, 0.0], [w / 2.0, 0.0], [w / 2.0 + at(za), za], [-w / 2.0 + at(za), za]];
            let (cb, top) = (pitch / 2.0 + at(zb), pitch / 2.0 + at(width));
            let point = (w / 2.0) / lean.tan();
            let b = vec![[top - w / 2.0, width], [cb - w / 2.0, zb + point], [cb, zb], [cb + w / 2.0, zb + point], [top + w / 2.0, width]];
            vec![a, b]
        }
    }
}

/// How far the chamfer under a lug's tip starts inside it ([`Tip`]): it reaches the band 0.05 mm
/// out from it, 0.05 mm under the tip, so the tip's first layer stands 0.1 mm out from the band,
/// less than half a line.
pub const TIP_START: f64 = 0.05;

/// The lowest point of a lug that does not stand on the bed, and the chamfer under it: drawn flat
/// round the tire, a lug whose end points down (a block's diamond, a crawler lug from the inner
/// side) would start in mid-air as an edge running out from the band, square to the axis, as long
/// as the lug is tall. Under each such tip the lug is cut back, through the axis, to a cone from
/// the band leaning `lean` from the axis, so it grows out of the band as each layer rests on half
/// a line of the one below.
#[derive(Clone, Debug, PartialEq)]
pub struct Tip {
    /// Which lug of the step, and its lowest point (u, z).
    pub lug: usize,
    pub at: P,
    /// The heights the cut spans: from just under the tip to where the cone leaves the lug at its
    /// top, the tire's outside.
    pub from: f64,
    pub to: f64,
    /// The cut, in bands of height one over the other, each as wide round the tire as the lug is
    /// there: a lug that leans round the tire as it rises is taken all along, and the cut stays
    /// clear of the lugs beside it.
    pub bands: Vec<Band>,
}

/// One band of a [`Tip`]'s cut: from `z0` to `z1`, reaching `back` round the tire back from the
/// tip and `on` on from it, along u (as far as the lug does in the band, and 0.3 mm). `held`: kept
/// short of a lug beside it that the lug's own reach would cut into ([`TIP_CLEAR`] from it), when
/// no number of bands keeps clear of it; the cut then leaves that much of its own lug standing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    pub z0: f64,
    pub z1: f64,
    pub back: f64,
    pub on: f64,
    pub held: bool,
}

/// How far a tip's cut held back by a lug beside it stays from that lug.
pub const TIP_CLEAR: f64 = 0.1;

/// The narrowest band of a tip's cut held back by the lugs beside it that is made, round the tire.
pub const TIP_LEAST: f64 = 0.3;

/// The most bands a tip's cut is made of.
pub const TIP_BANDS: u32 = 6;

/// The tips of a step's `lugs`, `height` tall and repeated every `pitch` round the tire, each cut
/// back to a cone leaning `lean`: in as few bands as keep the cut off the other lugs (and its own
/// lug a step on or back).
pub fn tips(lugs: &[Vec<P>], height: f64, lean: f64, pitch: f64) -> Vec<Tip> {
    let k = lean.tan();
    lugs.iter()
        .enumerate()
        .filter_map(|(i, lug)| {
            let at = lug.iter().copied().fold([0.0, f64::MAX], |m, p| if p[1] < m[1] { p } else { m });
            if at[1] < 1e-6 {
                return None;
            }
            let from = at[1] - TIP_START;
            let to = from + (height - TIP_START) / k;
            let high = to.min(lug.iter().map(|p| p[1]).fold(f64::MIN, f64::max));
            // Where the cone still stands inside the lugs' height.
            let under = |z: f64| TIP_START + (z - from) * k < height - 1e-9;
            let bands_of = |m: u32| -> Vec<Band> {
                (0..m)
                    .map(|b| {
                        let z0 = at[1] + (high - at[1]) * f64::from(b) / f64::from(m);
                        let z1 = at[1] + (high - at[1]) * f64::from(b + 1) / f64::from(m);
                        // As far round as the lug reaches in the band: its corners there, and
                        // where it crosses the band's ends.
                        let ends = [lug_span(lug, z0), lug_span(lug, z1)];
                        let (mut lo, mut hi) = (f64::MAX, f64::MIN);
                        for (a, b) in ends.into_iter().flatten() {
                            lo = lo.min(a);
                            hi = hi.max(b);
                        }
                        for p in lug.iter().filter(|p| p[1] >= z0 - 1e-9 && p[1] <= z1 + 1e-9) {
                            lo = lo.min(p[0]);
                            hi = hi.max(p[0]);
                        }
                        Band { z0: if b == 0 { from } else { z0 }, z1, back: at[0] - lo + 0.3, on: hi - at[0] + 0.3, held: false }
                    })
                    .collect()
            };
            let clear = |bands: &[Band]| {
                bands.iter().all(|band| {
                    lugs.iter().enumerate().all(|(j, other)| {
                        [-1.0, 0.0, 1.0].iter().all(|&step: &f64| {
                            if j == i && step == 0.0 {
                                return true;
                            }
                            (0..=20).all(|s| {
                                let z = band.z0 + (band.z1 - band.z0) * f64::from(s) / 20.0;
                                !under(z) || lug_span(other, z).is_none_or(|(lo, hi)| hi + step * pitch < at[0] - band.back || lo + step * pitch > at[0] + band.on)
                            })
                        })
                    })
                })
            };
            // Lugs that lean into one another (given more of them than the size makes) leave no
            // number of bands clear: each band is then held short of the lugs beside it.
            let hold = |mut bands: Vec<Band>| -> Vec<Band> {
                for band in &mut bands {
                    for (j, other) in lugs.iter().enumerate() {
                        for step in [-1.0, 0.0, 1.0] {
                            if j == i && step == 0.0 {
                                continue;
                            }
                            for s in 0..=20 {
                                let z = band.z0 + (band.z1 - band.z0) * f64::from(s) / 20.0;
                                let Some((lo, hi)) = lug_span(other, z).filter(|_| under(z)) else { continue };
                                let (lo, hi) = (lo + step * pitch, hi + step * pitch);
                                if hi >= at[0] - band.back && lo <= at[0] + band.on {
                                    if lo + hi < 2.0 * at[0] {
                                        band.back = band.back.min(at[0] - hi - TIP_CLEAR);
                                    } else {
                                        band.on = band.on.min(lo - at[0] - TIP_CLEAR);
                                    }
                                    band.held = true;
                                }
                            }
                        }
                    }
                }
                bands
            };
            let mut bands = (1..=TIP_BANDS).map(bands_of).find(|b| clear(b)).unwrap_or_else(|| hold(bands_of(TIP_BANDS)));
            // A band held to less than TIP_LEAST across, its lug wedged between others there, is
            // not cut; a tip left with none has no chamfer.
            bands.retain(|b| !b.held || b.back + b.on >= TIP_LEAST);
            (!bands.is_empty()).then_some(Tip { lug: i, at, from, to, bands })
        })
        .collect()
}

/// Where a lug crosses the height z: its u from and to.
pub fn lug_span(lug: &[P], z: f64) -> Option<(f64, f64)> {
    let mut us = Vec::new();
    for i in 0..lug.len() {
        let (a, b) = (lug[i], lug[(i + 1) % lug.len()]);
        if (a[1] - z) * (b[1] - z) <= 0.0 && (a[1] - b[1]).abs() > 1e-12 {
            us.push(a[0] + (z - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
        }
    }
    (us.len() >= 2).then(|| (us.iter().copied().fold(f64::MAX, f64::min), us.iter().copied().fold(f64::MIN, f64::max)))
}

/// The section of one `cut` band of the chamfer under a tip, through the axis: (r, z), from the
/// cone out past the lugs' tops to `far`, between the band's heights.
pub fn tip_cut(tip: &Tip, cut: &Band, band: f64, far: f64, lean: f64) -> Vec<P> {
    let r0 = band + TIP_START;
    let triangle = [[r0, tip.from], [far, tip.from], [far, tip.from + (far - r0) / lean.tan()]];
    let pts = clip(&triangle, |p| p[1] - cut.z0);
    clip(&pts, |p| cut.z1 - p[1])
}

/// The middle of a lug along u: where the flat sketch it is drawn on touches the tread.
pub fn centre(lug: &[P]) -> f64 {
    let (lo, hi) = lug.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| (lo.min(p[0]), hi.max(p[0])));
    (lo + hi) / 2.0
}

/// How far a lug reaches along u from its middle.
pub fn reach(lug: &[P]) -> f64 {
    let c = centre(lug);
    lug.iter().map(|p| (p[0] - c).abs()).fold(0.0, f64::max)
}

/// How far a flat plane touching a circle of radius `r` lies from it at `x` along the plane: the
/// sag a lug drawn flat has at its edges.
pub fn sag(r: f64, x: f64) -> f64 {
    r - (r * r - x * x).max(0.0).sqrt()
}

/// A regular hexagon `af` across flats about `c`, its flats facing ±Y (corners on ±X).
pub fn hexagon(af: f64, c: P) -> Vec<P> {
    let corner = af / 3f64.sqrt();
    (0..6).map(|k| {
        let a = PI / 3.0 * f64::from(k);
        [c[0] + corner * a.cos(), c[1] + corner * a.sin()]
    }).collect()
}

/// The windows between `n` spokes `width` wide, straight from the hub to the barrel, in a face
/// between radii `inner` and `outer`, each window's corners rounded to `round`: outlines of lines
/// and arcs, the first spoke along +X. Empty when the spokes leave no window.
pub fn spoke_windows(n: u32, width: f64, inner: f64, outer: f64, round: f64) -> Vec<omicore::outline::Outline> {
    use omicore::outline::Piece;
    let s = width / 2.0;
    let rho = round;
    let mut windows = Vec::new();
    // A fillet's centre beside the side of spoke `phi` (offset `side` from its line: + on its
    // counter-clockwise side) on a circle `big` across: `concave` for the barrel, which the window
    // lies inside, else the hub, which it lies outside.
    let centre = |phi: f64, side: f64, big: f64, concave: bool| -> Option<P> {
        let d = [phi.cos(), phi.sin()];
        let nrm = [-phi.sin(), phi.cos()];
        let off = side.signum() * (s + rho);
        let reach = if concave { big - rho } else { big + rho };
        let along = (reach * reach - off * off).sqrt();
        if !along.is_finite() || along <= 0.0 {
            return None;
        }
        Some([off * nrm[0] + along * d[0], off * nrm[1] + along * d[1]])
    };
    for i in 0..n {
        let (a, b) = (2.0 * PI * f64::from(i) / f64::from(n), 2.0 * PI * f64::from(i + 1) / f64::from(n));
        let (Some(ai), Some(ao), Some(bi), Some(bo)) = (centre(a, 1.0, inner, false), centre(a, 1.0, outer, true), centre(b, -1.0, inner, false), centre(b, -1.0, outer, true)) else {
            return Vec::new();
        };
        // The window exists when its fillets along each side come in order, inner then outer, and
        // the outer ones don't pass each other.
        let along = |c: P, phi: f64| c[0] * phi.cos() + c[1] * phi.sin();
        let angle = |p: P| p[1].atan2(p[0]);
        let gap = |p: P, q: P| (angle(q) - angle(p)).rem_euclid(2.0 * PI);
        let opens = |g: f64| g > 1e-6 && g < PI;
        if along(ao, a) <= along(ai, a) + 1e-6 || along(bo, b) <= along(bi, b) + 1e-6 || !opens(gap(ao, bo)) || !opens(gap(ai, bi)) {
            return Vec::new();
        }
        // Tangent points: on a spoke's side, the centre moved back `rho` square to it; on a
        // circle, the centre scaled out to it.
        let on_side = |c: P, phi: f64, side: f64| [c[0] + side * rho * phi.sin(), c[1] - side * rho * phi.cos()];
        let on_circle = |c: P, big: f64| {
            let k = big / c[0].hypot(c[1]);
            [c[0] * k, c[1] * k]
        };
        let (ai_c, ai_s) = (on_circle(ai, inner), on_side(ai, a, 1.0));
        let (ao_s, ao_c) = (on_side(ao, a, 1.0), on_circle(ao, outer));
        let (bo_c, bo_s) = (on_circle(bo, outer), on_side(bo, b, -1.0));
        let (bi_s, bi_c) = (on_side(bi, b, -1.0), on_circle(bi, inner));
        // Arcs run counter-clockwise from `a` to `b` about `c`; a fillet's short arc is either way.
        let short = |c: P, p: P, q: P| {
            let cross = (p[0] - c[0]) * (q[1] - c[1]) - (p[1] - c[1]) * (q[0] - c[0]);
            if cross >= 0.0 { Piece::Arc { c, a: p, b: q } } else { Piece::Arc { c, a: q, b: p } }
        };
        windows.push(vec![
            short(ai, ai_c, ai_s),
            Piece::Line(vec![ai_s, ao_s]),
            short(ao, ao_s, ao_c),
            Piece::Arc { c: [0.0, 0.0], a: ao_c, b: bo_c },
            short(bo, bo_c, bo_s),
            Piece::Line(vec![bo_s, bi_s]),
            short(bi, bi_s, bi_c),
            Piece::Arc { c: [0.0, 0.0], a: ai_c, b: bi_c },
        ]);
    }
    windows
}

#[cfg(test)]
mod tests {
    use super::*;
    use omicore::outline::{area, enclosed_area, loops};

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn the_scales_class_is_the_buggy_wheel_at_that_scale() {
        let c = Class::of("scale", Scale { n: 10.0 });
        let b = Class::of("buggy", Scale { n: 24.0 });
        // At 1/10 it is the 2.2 in buggy's, whatever its title; a real class is the same at any scale.
        assert_eq!((c.bead, c.width, c.lip, c.channel, c.hex, c.tire, c.tire_width), (55.9, 30.0, 2.3, 5.5, 12.0, 85.0, 35.0));
        assert_eq!(b, CLASSES[2]);
        // 1/24: 23.3 on the seat, 12.5 wide, a 7 mm hex; walls and lip thickness don't scale.
        let small = Class::of("scale", Scale { n: 24.0 });
        assert_eq!((small.bead, small.width, small.hex, small.wall, small.lip_t), (23.3, 12.5, 7.0, 1.4, 1.2));
        // The visual plan's tire: 85 at 1/10, 106 at 1/8, 30 at 1/28.
        assert_eq!([8.0, 10.0, 28.0].map(|n| Class::of("scale", Scale { n }).tire), [106.0, 85.0, 30.0]);
        // Minimums hold at 1/28: the seat 20, lips 0.8.
        let tiny = Class::of("scale", Scale { n: 28.0 });
        assert_eq!((tiny.bead, tiny.lip, tiny.ridge), (20.0, 0.8, 0.5));
    }

    fn buggy() -> Section {
        let c = CLASSES[2];
        Section { bead: c.bead, width: c.width, lip: c.lip, lip_t: c.lip_t, channel: c.channel, ridge: c.ridge, beadlock: false, lean: lean_for(46.4) }
    }

    #[test]
    fn a_rims_bead_seats_are_mirror_images_with_45_degree_slopes() {
        let s = buggy();
        let pts = s.contour();
        assert_eq!(pts.len(), 12);
        // The outer lip's slope: 2.3 out over 2.3 up; the seat 5.5; the ridge 1.5 up and down.
        assert_eq!(s.marks(), [1.2 + 2.3, 1.2 + 2.3 + 5.5, 1.2 + 2.3 + 5.5 + 1.5, 1.2 + 2.3 + 5.5 + 3.0]);
        for (p, q) in pts.iter().zip(pts.iter().rev()) {
            assert!(near(p[0], q[0]) && near(p[1], s.width - q[1]), "{p:?} {q:?}");
        }
        // Every slope leans 45° from the axis: as far out as it rises.
        for w in pts.windows(2) {
            let (dr, dz) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
            assert!(dr.abs() < 1e-9 || dz.abs() < 1e-9 || near(dr.abs(), dz.abs()), "{w:?}");
            assert!(dz >= -1e-12, "it climbs from the outer face to the inner one");
        }
        assert!(near(s.middle(), 30.0 - 24.0));
        assert!(s.check().is_ok());
        // A printer whose limit is 40° leans them 40°: they rise further.
        let steep = Section { lean: lean_for(40.0), ..s };
        assert!(steep.marks()[0] > s.marks()[0]);
        // A beadlock starts the outer seat at the face; the ridges stay where they were.
        let bl = Section { beadlock: true, ..s };
        assert_eq!(bl.contour()[0], [s.seat(), 0.0]);
        assert_eq!(bl.contour()[1..], s.contour()[3..]);
        // Too narrow for both seats.
        assert!(Section { width: 24.0, ..s }.check().is_err());
    }

    /// The printers a class's sizes must fit: nozzles of 0.2 to 1 mm, each on layers from 0.08 mm
    /// to 0.8 of it, with the overhang limit their line and layer give it (35° to 75°) or one set
    /// from 20° to 60°.
    fn printers() -> Vec<Printer> {
        use omicore::settings::{line_width, overhang_limit};
        let mut out = Vec::new();
        for nozzle in [0.2, 0.4, 0.6, 0.8, 1.0] {
            for layer in [0.08, 0.12, 0.2, 0.28, 0.32, 0.4, 0.6, 0.8].into_iter().filter(|l| *l <= 0.8 * nozzle + 1e-9) {
                let line = line_width(nozzle);
                for overhang in [overhang_limit(line, layer), 20.0, 30.0, 40.0, 60.0] {
                    out.push(Printer { nozzle, layer, line, overhang, ..Printer::default() });
                }
            }
        }
        out
    }

    #[test]
    fn every_class_fits_its_seats_at_every_scale() {
        let printers = printers();
        assert!(printers.len() > 100 && printers.iter().any(|p| (p.overhang - 36.87).abs() < 0.01 && (p.line - 0.42).abs() < 1e-9), "{}", printers.len());
        for n in [8.0, 10.0, 12.0, 16.0, 18.0, 24.0, 28.0] {
            for key in ["scale", "touring", "crawler", "buggy", "truck", "buggy8", "monster", "micro"] {
                let c = Class::of(key, Scale { n });
                // On the P2S every class has its own width, as it had before printers mattered.
                let p2s = c.section(c.bead, 0.0, false, &Printer::default());
                assert_eq!(p2s.width, c.width, "{key} at 1/{n}");
                for pr in &printers {
                    // Its width left at 0 fits on every printer: its own, or the half millimetre
                    // over what the lips, seats and ridges need, never less than its own.
                    for beadlock in [false, true] {
                        let s = c.section(c.bead, 0.0, beadlock, pr);
                        assert!(s.check().is_ok(), "{key} at 1/{n}, {} nozzle, {} layers, {:.1}°: {:?}", pr.nozzle, pr.layer, pr.overhang, s.check());
                        assert!(s.width == c.width || (s.width > c.width && s.width < s.least_width() + 0.5), "{key} at 1/{n}: {} for {}", s.width, s.least_width());
                        assert!(s.lip_t >= pr.min_wall() && s.lean <= 45f64.to_radians() + 1e-12 && s.lean <= pr.overhang.to_radians() + 1e-12);
                        assert!(c.tire / 2.0 > s.tip() + 3.0, "{key} at 1/{n}: the tire stands over the lips");
                    }
                    assert!(c.wall_on(pr) >= pr.min_wall() && c.wall_on(pr) >= c.wall);
                }
                // A width given is kept, too narrow or not, for the check to refuse.
                assert_eq!(c.section(c.bead, 5.0, false, &Printer::default()).width, 5.0);
            }
        }
        // The review's cases: a 0.28 mm layer on a 0.42 mm line (36.9°) takes the micro crawler's
        // rim from 12 to 13.5, which its 13.07 mm of seats need, and the scale's at 1/24 from 12.5
        // to 13.5; a 0.6 mm nozzle's 1.26 mm lips take the scale's at 1/28 from 10.5 to 11.
        let layer_28 = Printer { layer: 0.28, overhang: omicore::settings::overhang_limit(0.42, 0.28), ..Printer::default() };
        let micro = Class::of("micro", Scale::DEFAULT).section(25.4, 0.0, false, &layer_28);
        assert!((micro.least_width() - 13.0667).abs() < 1e-3 && micro.width == 13.5, "{micro:?}");
        let small = Class::of("scale", Scale { n: 24.0 });
        assert_eq!(small.section(small.bead, 0.0, false, &layer_28).width, 13.5);
        let nozzle_6 = Printer { nozzle: 0.6, line: omicore::settings::line_width(0.6), ..Printer::default() };
        let tiny = Class::of("scale", Scale { n: 28.0 });
        assert_eq!(tiny.section(tiny.bead, 0.0, false, &nozzle_6).width, 11.0);
    }

    fn shape(cavity: bool) -> TireShape {
        TireShape { outside: 42.5, band: 40.5, width: 35.0, below: 2.5, shoulder: 1.4, tread_layer: 1.2, roots: 0.6, side: 1.2, ribs: (0.0, 0), cavity, grip: -0.05, chambered: None }
    }

    #[test]
    fn a_tire_fills_its_rims_seats_and_wraps_its_lips() {
        let s = buggy();
        let t = shape(false).section(&s).unwrap();
        let o = &t.outline;
        assert!(t.cavity.is_none());
        // One closed loop, which never crosses itself: its area is the section's.
        let section = enclosed_area(&[omicore::outline::polygon(o)], 0.01);
        assert!(section > 200.0 && (area(o).abs() - section).abs() < 1e-6, "{section}");
        // It touches the rim along the rim's whole contour, moved in by the grip: every corner of
        // the contour lies on the tire's outline.
        for [r, z] in s.contour() {
            let p = [r - 0.05, z + 2.5];
            assert!(on_outline(o, p), "{p:?}");
        }
        // No face looks down steeper than 45° from vertical, but the bed: walking the outline
        // counter-clockwise or clockwise, an edge whose solid side is above it may lean at most 45°.
        assert_downward_faces_lean_at_most(o, 45.0);
        // The outer side on the bed, the inner side 35 up.
        assert!(near(o.iter().map(|p| p[1]).fold(f64::MAX, f64::min), 0.0) && near(o.iter().map(|p| p[1]).fold(f64::MIN, f64::max), 35.0));
    }

    /// Whether `p` lies on an edge of the closed polygon `o`.
    fn on_outline(o: &[P], p: P) -> bool {
        (0..o.len()).any(|i| {
            let (a, b) = (o[i], o[(i + 1) % o.len()]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let len = dx.hypot(dy);
            let t = ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (len * len);
            let off = ((p[0] - a[0]) * dy - (p[1] - a[1]) * dx).abs() / len;
            (-1e-9..=1.0 + 1e-9).contains(&t) && off < 1e-9
        })
    }

    /// Asserts that every edge of a closed polygon whose solid lies above it leans at most `limit`
    /// degrees from vertical, but those on the bed (z = 0).
    fn assert_downward_faces_lean_at_most(o: &[P], limit: f64) {
        let ccw = area(o) > 0.0;
        for i in 0..o.len() {
            let (a, b) = (o[i], o[(i + 1) % o.len()]);
            let (dr, dz) = (b[0] - a[0], b[1] - a[1]);
            // The solid is on the left of a counter-clockwise outline: its outward normal is (dz, -dr).
            let normal_z = if ccw { -dr } else { dr };
            if normal_z < -1e-9 && !(a[1].abs() < 1e-9 && b[1].abs() < 1e-9) {
                let lean = dr.abs().atan2(dz.abs()).to_degrees();
                assert!(lean <= limit + 1e-6, "{a:?} to {b:?} leans {lean:.1}°");
            }
        }
    }

    #[test]
    fn a_hollow_tire_prints_its_roof_and_its_insert_stands_on_a_floor() {
        let s = buggy();
        let t = shape(true).section(&s).unwrap();
        let c = t.cavity.unwrap();
        assert_downward_faces_lean_at_most(&t.outline, 45.0);
        assert_eq!(loops(&[omicore::outline::polygon(&t.outline)], 0.01).len(), 1);
        // Hollow: less than the solid tire, by the cavity.
        let solid = shape(false).section(&s).unwrap();
        let hollow_area = area(&solid.outline).abs() - area(&t.outline).abs();
        let bead_top = s.marks()[3] + 2.5;
        assert!((hollow_area - area(&c.outline(bead_top)).abs()).abs() < 1e-6, "{hollow_area}");
        // The insert: a flat floor, and a roof that leans as the cavity's, 0.3 inside it.
        let insert = c.insert(0.3).unwrap();
        assert!(area(&insert).abs() > 20.0);
        assert!(insert.iter().all(|p| p[0] >= c.inner + 0.3 - 1e-9 && p[0] <= c.outer - 0.3 + 1e-9 && p[1] >= c.floor + 0.3 - 1e-9 && p[1] <= c.roof(p[0]) + 1e-9));
        let z0 = insert.iter().map(|p| p[1]).fold(f64::MAX, f64::min);
        assert_eq!(insert.iter().filter(|p| near(p[1], z0)).count(), 2, "standing on its floor");
        // A tire too small to hollow says so.
        let thin = TireShape { outside: 33.5, band: 32.0, ..shape(true) };
        assert!(thin.section(&s).is_err());
    }

    #[test]
    fn a_hollow_tires_corner_is_cut_a_wall_inside_its_shoulder() {
        // The monster's slick tire: its floor's corner (81.3, 1.26) lay 0.28 mm outside the 2.74
        // mm shoulder's chamfer, which crosses z = 1.26 at r = 81.02.
        let c = CLASSES[5];
        let sec = Section { bead: c.bead, width: c.width, lip: c.lip, lip_t: c.lip_t, channel: c.channel, ridge: c.ridge, beadlock: false, lean: lean_for(46.4) };
        let monster = TireShape { outside: 82.5, band: 82.5, width: 70.0, below: 10.0, shoulder: 2.74, tread_layer: 1.2, roots: 0.0, side: 1.26, ribs: (0.0, 0), cavity: true, grip: -0.05, chambered: None };
        let t = monster.section(&sec).unwrap();
        let cavity = t.cavity.unwrap();
        // The floor ends 1.2 (the tread layer, thinner than the sidewall) square to the chamfer:
        // √2 × 1.2 short of 81.02. The cut rises at 45° from there to the outer wall.
        let corner = 81.02 - 2f64.sqrt() * 1.2;
        assert!((cavity.corner - corner).abs() < 1e-9 && cavity.outer == 81.3, "{cavity:?}");
        let hollow = cavity.outline(sec.marks()[3] + 10.0);
        assert!(hollow.iter().any(|p| near(p[0], corner) && near(p[1], 1.26)) && hollow.iter().any(|p| near(p[0], 81.3) && near(p[1], 1.26 + 81.3 - corner)), "{hollow:?}");
        // Every point of the hollow, and of the tire's whole inside, lies at least the wall inside
        // the chamfer (r − z ≤ 79.76).
        assert!(hollow.iter().all(|p| p[0] - p[1] <= 79.76 - 2f64.sqrt() * 1.2 + 1e-9), "{hollow:?}");
        assert_downward_faces_lean_at_most(&t.outline, 45.0);
        // The insert's corner is cut 0.3 further in, square to the cut: its face there looks down
        // at 45°, as the roof's does, and it still stands on its floor.
        let insert = cavity.insert(0.3).unwrap();
        assert!(insert.iter().all(|p| p[0] - p[1] <= corner - 1.26 - 0.3 * 2f64.sqrt() + 1e-9), "{insert:?}");
        assert_eq!(insert.iter().filter(|p| near(p[1], 1.26 + 0.3)).count(), 2, "{insert:?}");
        // A corner a wall from the chamfer already is left as it is: 1.2 + 1 + 1.26 − 1 is more
        // than √2 × 1.2.
        let lugged = TireShape { band: 80.5, roots: 1.0, shoulder: 1.0, ..monster };
        let plain = lugged.section(&sec).unwrap().cavity.unwrap();
        assert_eq!(plain.corner, plain.outer);
    }

    #[test]
    fn a_beadlock_tire_is_flush_with_the_rims_outer_face_and_a_ribbed_one_has_its_ribs() {
        let s = Section { beadlock: true, ..buggy() };
        let t = TireShape { below: 0.3, width: 33.0, ..shape(true) }.section(&s).unwrap();
        assert_downward_faces_lean_at_most(&t.outline, 45.0);
        // Its outer side is flat on the bed from the seat out.
        assert!(t.outline.iter().any(|p| near(p[0], s.seat() - 0.05) && near(p[1], 0.0)));
        // Ribs: four, each as high as asked.
        let ribbed = TireShape { ribs: (1.2, 4), outside: 41.7, ..shape(false) }.section(&buggy()).unwrap();
        assert_downward_faces_lean_at_most(&ribbed.outline, 45.0);
        assert_eq!(ribbed.outline.iter().filter(|p| near(p[0], 40.5 + 1.2)).count(), 8);
        // Too many for the width.
        assert!(TireShape { ribs: (3.0, 12), ..shape(false) }.section(&buggy()).is_err());
    }

    /// The shoulder's chamfer on the bed looks down: on a printer whose overhang limit is 35° it
    /// leans 35° from vertical, as the rim's slopes do, rising 1.4 / tan 35° = 2.0 mm where at 45°
    /// it rose 1.4; the hollow's corner keeps its wall from it, and ribs start above it.
    #[test]
    fn a_tires_shoulder_on_the_bed_leans_as_the_printers_overhang_limit_lets_it() {
        let t35 = 35f64.to_radians();
        let buggy35 = Section { lean: t35, ..buggy() };
        let m = CLASSES[5];
        let monster35 = Section { bead: m.bead, width: m.width, lip: m.lip, lip_t: m.lip_t, channel: m.channel, ridge: m.ridge, beadlock: false, lean: t35 };
        let monster = TireShape { outside: 82.5, band: 82.5, width: 70.0, below: 10.0, shoulder: 1.4, tread_layer: 1.2, roots: 0.0, side: 1.26, ribs: (0.0, 0), cavity: true, grip: -0.05, chambered: None };
        let rise = 1.4 / t35.tan();
        assert!((rise - 1.9994).abs() < 1e-4);
        for (t, sec) in [(shape(false), buggy35), (TireShape { ribs: (1.2, 4), outside: 41.7, ..shape(false) }, buggy35), (monster, monster35), (TireShape { shoulder: 2.74, ..monster }, monster35)] {
            let s = t.section(&sec).unwrap_or_else(|e| panic!("{t:?}: {e:?}"));
            assert_downward_faces_lean_at_most(&s.outline, 35.0);
            assert!((t.shoulder_rise(&sec) - t.shoulder / t35.tan()).abs() < 1e-12);
            // The chamfer: from the bed the shoulder inside the band, up to the band.
            let o = &s.outline;
            let at = o.iter().position(|p| near(p[0], t.band - t.shoulder) && near(p[1], 0.0)).unwrap_or_else(|| panic!("{o:?}"));
            assert!(near(o[at + 1][0], t.band) && near(o[at + 1][1], t.shoulder / t35.tan()), "{:?}", o[at + 1]);
            if let Some(c) = s.cavity {
                // The floor's corner the tread layer, square, from the chamfer r = band − shoulder
                // + z tan 35°, unless it is that far already; the cut over it is parallel to it.
                let off = (t.band - t.shoulder + c.floor * t35.tan() - c.corner) * t35.cos();
                assert!((c.corner == c.outer && off >= 1.2 - 1e-9) || (off - 1.2).abs() < 1e-9, "{c:?}: {off}");
            }
            if t.ribs.1 > 0 {
                assert!(o.iter().filter(|p| near(p[0], 40.5 + 1.2)).all(|p| p[1] > rise), "{o:?}");
            }
        }
        // At 45° it is as it was: 1.4 up.
        assert!(near(shape(false).shoulder_rise(&buggy()), 1.4));
    }

    /// Where a convex lug crosses the height z: its u from and to.
    fn span_at(lug: &[P], z: f64) -> Option<(f64, f64)> {
        let mut us = Vec::new();
        for i in 0..lug.len() {
            let (a, b) = (lug[i], lug[(i + 1) % lug.len()]);
            if (a[1] - z) * (b[1] - z) <= 0.0 && (a[1] - b[1]).abs() > 1e-12 {
                us.push(a[0] + (z - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
            }
        }
        (us.len() >= 2).then(|| (us.iter().copied().fold(f64::MAX, f64::min), us.iter().copied().fold(f64::MIN, f64::max)))
    }

    /// Whether every downward edge of a lug leans at most `lean` from the axis (z), or lies on the bed.
    fn prints(lug: &[P], lean: f64) -> bool {
        let ccw = area(lug) > 0.0;
        (0..lug.len()).all(|i| {
            let (a, b) = (lug[i], lug[(i + 1) % lug.len()]);
            let (du, dz) = (b[0] - a[0], b[1] - a[1]);
            let normal_z = if ccw { -du } else { du };
            normal_z >= -1e-9 || (a[1].abs() < 1e-9 && b[1].abs() < 1e-9) || du.abs().atan2(dz.abs()) <= lean + 1e-9
        })
    }

    #[test]
    fn every_lug_prints_on_a_tire_lying_on_its_side() {
        let lean = lean_for(46.4);
        for tread in [Tread::Blocks, Tread::Chevrons, Tread::Crawler] {
            let pitch = tread.pitch(35.0);
            let lugs = lugs(tread, pitch, 35.0, lean);
            assert!(!lugs.is_empty());
            for lug in &lugs {
                assert!(prints(lug, lean), "{tread:?}: {lug:?}");
                // Within the tread's width, and with an area.
                assert!(lug.iter().all(|p| p[1] >= -1e-9 && p[1] <= 35.0 + 1e-9) && area(lug).abs() > 1.0, "{tread:?}");
                // Drawn flat about its middle, it stays within half a step of it.
                assert!(reach(lug) < pitch, "{tread:?}: {}", reach(lug));
            }
            // No two lugs of the tread meet: the step's lugs, and the next step's, sampled across.
            let mut all: Vec<Vec<P>> = lugs.clone();
            all.extend(lugs.iter().map(|l| l.iter().map(|p| [p[0] + pitch, p[1]]).collect::<Vec<P>>()));
            for z in (1..70).map(|k| f64::from(k) * 0.5) {
                let mut spans: Vec<(f64, f64)> = all.iter().filter_map(|l| span_at(l, z)).collect();
                spans.sort_by(|a, b| a.0.total_cmp(&b.0));
                assert!(spans.windows(2).all(|w| w[0].1 < w[1].0), "{tread:?} at z = {z}: {spans:?}");
            }
        }
        assert!(lugs(Tread::Slick, 10.0, 35.0, lean).is_empty() && lugs(Tread::Ribs, 10.0, 35.0, lean).is_empty());
        // A rectangle across the tread with a flat underside would not print.
        assert!(!prints(&[[0.0, 5.0], [4.0, 5.0], [4.0, 9.0], [0.0, 9.0]], lean));
        assert!((sag(40.0, 6.0) - (40.0 - (1600.0f64 - 36.0).sqrt())).abs() < 1e-12);
    }

    #[test]
    fn spoke_windows_leave_spokes_as_wide_as_asked() {
        let (n, w, inner, outer, rho) = (6, 5.0, 10.0, 25.0, 1.5);
        let windows = spoke_windows(n, w, inner, outer, rho);
        assert_eq!(windows.len(), 6);
        for (i, win) in windows.iter().enumerate() {
            assert_eq!(loops(win, 0.01).len(), 1, "window {i} is one loop");
            // Every point of the window stays between the circles, and at least half a spoke's
            // width from each spoke's centreline.
            for p in win.iter().flat_map(|piece| piece.sample(0.01)) {
                let r = p[0].hypot(p[1]);
                assert!(r >= inner - 1e-6 && r <= outer + 1e-6, "{p:?}");
                for j in [i, i + 1] {
                    let phi = 2.0 * PI * j as f64 / n as f64;
                    let across = (p[1] * phi.cos() - p[0] * phi.sin()).abs();
                    let along = p[0] * phi.cos() + p[1] * phi.sin();
                    assert!(along < 0.0 || across >= w / 2.0 - 1e-6, "window {i} {p:?} is in spoke {j}");
                }
            }
        }
        // The area: the ring less the spokes and the corners the fillets keep.
        let total: f64 = windows.iter().map(|w| enclosed_area(w, 0.001)).sum();
        let ring = PI * (outer * outer - inner * inner);
        assert!(total < ring - 6.0 * w * (outer - inner) * 0.9 && total > 0.5 * ring, "{total}");
        // Spokes too wide for the hub leave no window.
        assert!(spoke_windows(12, 9.0, 10.0, 25.0, 1.5).is_empty());
        assert!(hexagon(12.0, [0.0, 0.0]).iter().all(|p| p[1].abs() <= 6.0 + 1e-9));
    }
}
