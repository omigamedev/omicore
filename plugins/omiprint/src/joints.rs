//! The joints `split` makes across a seam, sized from the printer profile (plan R3.2's table):
//! what each one needs of the cuts, and the shapes it cuts and adds. Pure geometry, in mm.
//!
//! | Joint | What it makes |
//! |---|---|
//! | printed dowel | a hole square to the cut in each piece, its end a 90° cone, its mouth chamfered; a pin printed lying on a flat, 2 × the engagement − 0.4 long, its ends chamfered |
//! | steel dowel | the same holes, pressed or glued, for a dowel pin of a standard length |
//! | filament pin | the same holes, for a piece of 1.75 mm filament |
//! | magnet | a pocket for a disc magnet in each cut face, its end a 90° cone |
//! | key | a square key with 45° sides on one cut face, in a pocket in the other |
//! | sliding dovetail | a tongue on one piece, wider at its end (1:6), in a groove in the other, sliding along the most upright way in the cut |
//! | jigsaw edge | dovetail tabs along a plate's cut, alternately into either piece |
//! | screwed lap | the plate halved in thickness over an overlap, screwed through |
//! | glue | nothing: a butt joint |

use crate::cutting::{Needs, Points, Stand};
use omicore::hardware::{self, Clearance, Size};
use omicore::outline::{Piece, P};
use omicore::settings::Printer;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Dowel,
    Steel,
    Filament,
    Key,
    Dovetail,
    Jigsaw,
    Lap,
    Magnet,
    Glue,
}

impl Kind {
    pub fn from_name(name: &str) -> Kind {
        match name {
            "steel" => Kind::Steel,
            "filament" => Kind::Filament,
            "key" => Kind::Key,
            "dovetail" => Kind::Dovetail,
            "jigsaw" => Kind::Jigsaw,
            "lap" => Kind::Lap,
            "magnet" => Kind::Magnet,
            "glue" => Kind::Glue,
            _ => Kind::Dowel,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::Dowel => "printed dowels",
            Kind::Steel => "steel dowels",
            Kind::Filament => "filament pins",
            Kind::Key => "keys",
            Kind::Dovetail => "a sliding dovetail",
            Kind::Jigsaw => "a jigsaw edge",
            Kind::Lap => "a screwed lap",
            Kind::Magnet => "magnets",
            Kind::Glue => "glue",
        }
    }

    /// Connectors at points of the section, two or more to each part of it.
    pub fn at_points(self) -> bool {
        matches!(self, Kind::Dowel | Kind::Steel | Kind::Filament | Kind::Key | Kind::Magnet)
    }

    /// Round holes, turned about an axis square to the cut.
    pub fn round_holes(self) -> bool {
        matches!(self, Kind::Dowel | Kind::Steel | Kind::Filament | Kind::Magnet)
    }

    /// For plates printed flat, on their face.
    pub fn for_plates(self) -> bool {
        matches!(self, Kind::Jigsaw | Kind::Lap)
    }
}

/// A fit class of the printer profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fit {
    Press,
    Snug,
    Sliding,
    Loose,
}

impl Fit {
    pub fn from_name(name: &str) -> Option<Fit> {
        match name {
            "press" => Some(Fit::Press),
            "snug" => Some(Fit::Snug),
            "sliding" => Some(Fit::Sliding),
            "loose" => Some(Fit::Loose),
            _ => None,
        }
    }

    /// What the profile adds to a hole's diameter for this fit, on top of the hole compensation.
    pub fn allowance(self, p: &Printer) -> f64 {
        match self {
            Fit::Press => p.fit_press,
            Fit::Snug => p.fit_snug,
            Fit::Sliding => p.fit_sliding,
            Fit::Loose => p.fit_loose,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Fit::Press => "press",
            Fit::Snug => "snug",
            Fit::Sliding => "sliding",
            Fit::Loose => "loose",
        }
    }
}

/// The disc magnets the form offers: diameter and thickness (mm).
pub const MAGNETS: [(f64, f64); 6] = [(5.0, 2.0), (6.0, 2.0), (6.0, 3.0), (8.0, 3.0), (10.0, 3.0), (12.0, 3.0)];

/// Dowel pins' standard lengths (ISO 8734, ISO 2338), mm.
pub const PIN_LENGTHS: [f64; 20] = [4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 14.0, 16.0, 18.0, 20.0, 22.0, 24.0, 26.0, 28.0, 30.0, 32.0, 35.0, 40.0, 45.0, 50.0];

/// The filament a filament pin is cut from (mm).
pub const FILAMENT: f64 = 1.75;

/// What the form asks of the joint.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Asked {
    pub kind: Kind,
    /// The printed dowel's diameter (mm).
    pub dowel: f64,
    /// The steel dowel's diameter (mm) and whether it is pressed in (else glued).
    pub steel: f64,
    pub pressed: bool,
    /// How far a pin reaches into each piece, × its diameter.
    pub engage: f64,
    /// The key's width, the dovetail's depth and the jigsaw's pitch (mm).
    pub key: f64,
    pub tongue: f64,
    pub pitch: f64,
    pub magnet: (f64, f64),
    pub screw: Size,
    /// The fit asked for; none: the joint's own.
    pub fit: Option<Fit>,
    /// How many connectors to a part of a section; 0: about ten diameters apart.
    pub count: u32,
}

/// A joint, sized.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Joint {
    pub kind: Kind,
    /// The fit its holes, pockets and tabs take.
    pub fit: Fit,
    /// The connector's own diameter (mm): the dowel, the steel pin, the filament, the magnet; the
    /// key's width; the tongue's depth; the jigsaw's pitch; the screw's.
    pub size: f64,
    /// The hole's diameter as drawn (mm): the connector's, the fit and the hole compensation.
    pub hole: f64,
    /// How deep each hole goes into each piece from the cut, to where its cone starts (mm).
    pub depth: f64,
    /// The chamfer round a hole's mouth (mm).
    pub mouth: f64,
    /// A printed dowel's length and the depth of its flats (mm); a steel dowel's length.
    pub pin: f64,
    pub flat: f64,
    /// The clearance each side of a key, a tongue or a tab (mm).
    pub side: f64,
    /// A magnet's thickness (mm).
    pub thickness: f64,
    /// How many connectors to a part of a section; 0: about ten diameters apart.
    pub count: u32,
}

fn r3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0 + 0.0
}

/// The joint the form asks for, sized for the printer.
pub fn size(a: &Asked, p: &Printer) -> Joint {
    let own = match a.kind {
        Kind::Steel if a.pressed => Fit::Press,
        Kind::Dovetail => Fit::Sliding,
        _ => Fit::Snug,
    };
    let fit = a.fit.unwrap_or(own);
    let allowance = fit.allowance(p);
    let mut j = Joint { kind: a.kind, fit, size: 0.0, hole: 0.0, depth: 0.0, mouth: 0.4, pin: 0.0, flat: 0.0, side: r3((p.hole_comp + allowance) / 2.0), thickness: 0.0, count: a.count };
    match a.kind {
        Kind::Dowel => {
            let d = a.dowel;
            let e = a.engage * d;
            j.size = d;
            j.hole = r3(d + p.hole_comp + allowance);
            j.depth = r3(e + 0.3);
            j.pin = r3(2.0 * e - 0.4);
            // Flats deep enough that the round between them leans no more than the overhang
            // limit lying on one: at least 0.15 × d.
            j.flat = r3((0.15 * d).max(d / 2.0 * (1.0 - p.overhang.to_radians().sin())));
        }
        Kind::Steel => {
            let d = a.steel;
            j.size = d;
            j.hole = r3(d + p.hole_comp + allowance);
            // The shortest standard length that reaches the engagement into each piece.
            let want = 2.0 * a.engage * d;
            j.pin = PIN_LENGTHS.iter().copied().find(|l| *l >= want - 1e-9).unwrap_or(PIN_LENGTHS[PIN_LENGTHS.len() - 1]);
            j.depth = r3(j.pin / 2.0 + 0.3);
            // A pressed pin is led in.
            j.mouth = if fit == Fit::Press { 0.5 } else { 0.4 };
        }
        Kind::Filament => {
            j.size = FILAMENT;
            j.hole = r3(FILAMENT + p.hole_comp + allowance);
            let e = (a.engage * FILAMENT).max(4.0);
            j.pin = r3(2.0 * e);
            j.depth = r3(e + 0.3);
            j.mouth = 0.3;
        }
        Kind::Magnet => {
            let (d, t) = a.magnet;
            j.size = d;
            j.thickness = t;
            j.hole = r3(d + p.hole_comp + allowance);
            // The magnet's thickness and a tenth, in whole layers.
            j.depth = r3(p.snap_up(t + 0.1));
            j.mouth = 0.3;
        }
        Kind::Key => {
            j.size = a.key;
            // Its sides lean 45°: as tall as leaves a 1 mm top.
            j.depth = r3(((a.key - 1.0) / 2.0).max(0.5));
        }
        Kind::Dovetail => {
            j.size = a.tongue;
            j.depth = a.tongue;
        }
        Kind::Jigsaw => {
            j.size = a.pitch;
            j.depth = r3(0.4 * a.pitch);
        }
        Kind::Lap => {
            j.size = a.screw.diameter();
            j.hole = r3(a.screw.clearance(Clearance::Medium) + p.hole_comp);
        }
        Kind::Glue => {}
    }
    j
}

/// What the joint asks of the cuts: connectors at points, how thin a piece may be, and how the
/// pieces stand. `plate` is a plate's normal, for joints that print plates flat; `slide` the way a
/// dovetail slides.
pub fn needs(j: &Joint, p: &Printer, plate: Option<crate::geom::V3>, slide: Option<crate::geom::V3>) -> Needs {
    let wall = 2.0 * p.line + 1.0;
    let points = j.kind.at_points().then(|| {
        // A key stands out of the piece below, its pocket in the one above as deep as it is tall
        // and its clearance; a pin's or a magnet's hole goes into both, ending in its 90° cone.
        let key = j.kind == Kind::Key;
        let d = if key { j.size * std::f64::consts::SQRT_2 } else { j.hole };
        let depth = if key { j.depth + j.side } else { j.depth + d / 2.0 };
        Points { d, depth, cone: !key, above_only: key, margin: j.size.max(wall), wall, spacing: 10.0 * j.size, count: j.count }
    });
    let reach = match j.kind {
        Kind::Dowel | Kind::Steel | Kind::Filament | Kind::Magnet => j.depth + j.hole / 2.0 + wall,
        Kind::Key | Kind::Dovetail | Kind::Jigsaw => j.depth + wall,
        Kind::Lap => 3.0 * j.size + wall,
        Kind::Glue => 3.0,
    };
    let stand = match (j.kind, plate, slide) {
        (Kind::Jigsaw | Kind::Lap, Some(up), _) => Stand::Fixed(up),
        (Kind::Dovetail, _, Some(s)) => Stand::Fixed(s),
        _ => Stand::CutFace,
    };
    Needs { points, min_piece: reach.max(3.0), stand }
}

/// How far the joint makes a piece reach past its cut (mm): a key's height, a tongue, a jigsaw's
/// tabs. A lap's reach is half its overlap, which the plate's thickness sets. Pins, magnets and glue
/// add nothing.
pub fn grows(j: &Joint) -> f64 {
    match j.kind {
        Kind::Key | Kind::Dovetail | Kind::Jigsaw => j.depth,
        _ => 0.0,
    }
}

/// A pin's or a magnet's hole across the cut, as a profile to turn about its axis: (distance from
/// the axis, distance along it from the cut, positive into the piece above). Each side a round hole
/// `depth` deep, ending in a 90° cone, its mouth chamfered.
pub fn hole_profile(j: &Joint) -> Vec<P> {
    let (r, h, m) = (j.hole / 2.0, j.depth, j.mouth);
    vec![[0.0, -h - r], [r, -h], [r, -m], [r + m, 0.0], [r, m], [r, h], [0.0, h + r]].into_iter().map(|q| q.map(r3)).collect()
}

/// A printed dowel's outline across its axis, about the origin: a circle of its diameter with two
/// flats square to Y, `flat` deep, so it prints lying on one.
pub fn dowel_outline(j: &Joint) -> Vec<Piece> {
    let r = j.size / 2.0;
    let f = r - j.flat;
    let a = (r * r - f * f).sqrt();
    vec![
        Piece::Arc { c: [0.0, 0.0], a: [a, -f], b: [a, f] },
        Piece::Line(vec![[a, f], [-a, f]]),
        Piece::Arc { c: [0.0, 0.0], a: [-a, f], b: [-a, -f] },
        Piece::Line(vec![[-a, -f], [a, -f]]),
    ]
}

/// A key's square, `w` wide, about a point of the plane.
pub fn key_square(c: P, w: f64) -> Vec<P> {
    let h = w / 2.0;
    vec![[c[0] - h, c[1] - h], [c[0] + h, c[1] - h], [c[0] + h, c[1] + h], [c[0] - h, c[1] + h]]
}

/// A dovetail tongue across its slide, about the cut's line: 2 × its depth wide at its root on the
/// cut, wider by its depth / 3 at its end (flanks of 1:6), `depth` into the other piece.
pub fn tongue(depth: f64) -> Vec<P> {
    let a = 2.0 * depth;
    let b = a + 2.0 * depth / 6.0;
    vec![[-a / 2.0, 0.0], [a / 2.0, 0.0], [b / 2.0, depth], [-b / 2.0, depth]]
}

/// Jigsaw tabs along a cut: for each run of the cut (from, to along it, mm), tabs `pitch` apart
/// from its middle out, leaving `pitch` / 2 at each end, each a dovetail 0.35 × pitch wide at its
/// neck, 0.55 × pitch at its end, 0.4 × pitch deep, alternately into the piece above (true) and
/// below. Returns each tab's centre along the cut and its way.
pub fn tabs(runs: &[(f64, f64)], pitch: f64) -> Vec<(f64, bool)> {
    let mut out = Vec::new();
    let mut k = 0;
    for &(from, to) in runs {
        let room = to - from - pitch;
        if room < 0.0 {
            continue;
        }
        let n = (room / pitch).floor() as usize + 1;
        let start = (from + to) / 2.0 - (n - 1) as f64 * pitch / 2.0;
        for i in 0..n {
            out.push((start + i as f64 * pitch, k % 2 == 0));
            k += 1;
        }
    }
    out
}

/// A jigsaw tab's outline, centred at `x` along the cut, reaching `way` (±1) across it.
pub fn tab(x: f64, pitch: f64, way: f64) -> Vec<P> {
    let (neck, end, depth) = (0.35 * pitch / 2.0, 0.55 * pitch / 2.0, 0.4 * pitch);
    let mut pts = vec![[x - neck, 0.0], [x + neck, 0.0], [x + end, way * depth], [x - end, way * depth]];
    if way < 0.0 {
        pts.reverse();
    }
    pts
}

/// The glue for the material, and a word on heat (the splitting notes, section 4).
pub fn glue(material: &str) -> String {
    let base = match hardware::Material::from_name(material) {
        Some(hardware::Material::Pla) => "CA (superglue), epoxy, or acetone, which softens PLA enough to weld it",
        Some(hardware::Material::Petg) => "CA or epoxy: no hobby solvent touches PETG",
        Some(hardware::Material::Abs) | Some(hardware::Material::Asa) => "an acetone weld, or CA",
        Some(hardware::Material::Pa) | Some(hardware::Material::PaFilled) => "epoxy, or CA with a primer for nylon",
        None if material.to_uppercase().starts_with("TPU") => "a flexible CA or a contact cement",
        None => "CA or epoxy",
    };
    format!("{base}. Near motors and speed controllers, use heat-resistant CA or epoxy with keys: plain CA keeps about half its strength at 80 °C")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(kind: Kind) -> Asked {
        Asked { kind, dowel: 5.0, steel: 4.0, pressed: true, engage: 1.5, key: 6.0, tongue: 5.0, pitch: 15.0, magnet: (6.0, 3.0), screw: Size::M3, fit: None, count: 0 }
    }

    #[test]
    fn a_printed_dowel_is_sized_as_the_plan_gives_it() {
        let p = Printer::default();
        let j = size(&asked(Kind::Dowel), &p);
        // Ø5, a snug hole with the compensation: 5 + 0.2 + 0.15.
        assert_eq!((j.size, j.hole, j.fit), (5.0, 5.35, Fit::Snug));
        // 1.5 Ø into each piece, the hole 0.3 deeper, the pin 2 × 7.5 - 0.4 long.
        assert_eq!((j.depth, j.pin), (7.8, 14.6));
        // Its flats leave the round between them within the 46.4° limit, lying on one.
        let r = j.size / 2.0;
        let lean = 90.0 - ((r - j.flat) / r).acos().to_degrees();
        assert!(lean <= p.overhang + 1e-6, "{lean}");
        assert!(j.flat >= 0.75 - 1e-9);
        let profile = hole_profile(&j);
        assert_eq!(profile[0], [0.0, -7.8 - 2.675]);
        assert_eq!(profile[3], [3.075, 0.0]);
    }

    #[test]
    fn steel_pins_take_a_standard_length_and_magnets_whole_layers() {
        let p = Printer::default();
        let s = size(&asked(Kind::Steel), &p);
        // Pressed: the press fit, a lead-in, a 12 mm pin for 2 × 1.5 × 4.
        assert_eq!((s.hole, s.pin, s.mouth, s.fit), (4.15, 12.0, 0.5, Fit::Press));
        let glued = size(&Asked { pressed: false, ..asked(Kind::Steel) }, &p);
        assert_eq!(glued.fit, Fit::Snug);
        let m = size(&asked(Kind::Magnet), &p);
        assert_eq!((m.hole, m.depth), (6.35, 3.2));
        let f = size(&asked(Kind::Filament), &p);
        assert_eq!((f.hole, f.depth, f.pin), (2.1, 4.3, 8.0));
        // A fit asked for wins over the joint's own.
        let loose = size(&Asked { fit: Some(Fit::Loose), ..asked(Kind::Dowel) }, &p);
        assert_eq!(loose.hole, 5.75);
    }

    #[test]
    fn tabs_alternate_along_the_cut_with_room_at_the_ends() {
        let t = tabs(&[(0.0, 60.0)], 15.0);
        assert_eq!(t, [(7.5, true), (22.5, false), (37.5, true), (52.5, false)]);
        assert!(tabs(&[(0.0, 10.0)], 15.0).is_empty());
        let outline = tab(10.0, 15.0, 1.0);
        assert!(crate::mesh::signed_area(&outline) > 0.0);
        assert!(crate::mesh::signed_area(&tab(10.0, 15.0, -1.0)) > 0.0, "counter-clockwise either way");
        // Its neck holds three lines at least.
        assert!(0.35 * 10.0 >= 3.0 * 0.42);
    }

    #[test]
    fn glue_follows_the_material() {
        assert!(glue("PETG").starts_with("CA or epoxy: no hobby solvent"));
        assert!(glue("PLA").contains("acetone"));
        assert!(glue("ASA").starts_with("an acetone weld"));
        assert!(glue("PEEK").contains("80 °C"));
    }
}
