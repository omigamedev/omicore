//! Hardware tables: the screws, nuts, washers, heat-set inserts and ball bearings that Omi parts
//! are put together with, the threads printed in them, and the holes, recesses and pockets a print
//! needs for each. Pure data and functions, no host calls, so it is tested natively.
//!
//! Lengths are in mm. A standard's sizes are its largest (dk max, m max), so a recess sized from
//! them takes any part made to it. Holes, recesses and pockets are sized before hole compensation
//! unless a function says otherwise; [`compensated`] adds the printer's, which the printer profile
//! sets (0.2 mm by default, 0 when the slicer compensates).
//!
//! Each number's source is named beside it. "The fastener notes" are
//! `docs/research/notes/Fasteners splitting molds and laser/fasteners_inserts_holes.md`; "the RC
//! notes" are the files in `docs/research/notes/Printable RC vehicle mechanics/`. A value checked
//! on a page the notes don't cite names that page; a value no page confirmed is marked
//! `// unverified`.

/// A metric screw size, M2 to M6: the sizes the Omi parts take.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Size {
    M2,
    M2_5,
    M3,
    M4,
    M5,
    M6,
}

impl Size {
    pub const ALL: [Size; 6] = [Size::M2, Size::M2_5, Size::M3, Size::M4, Size::M5, Size::M6];

    /// The size's row in the tables below.
    fn row(self) -> usize {
        self as usize
    }

    /// Its name: `M2.5`.
    pub fn name(self) -> &'static str {
        ["M2", "M2.5", "M3", "M4", "M5", "M6"][self.row()]
    }

    /// The size a name stands for, in either case: `M3`, `m2.5`.
    pub fn from_name(name: &str) -> Option<Size> {
        let name = name.trim();
        Size::ALL.into_iter().find(|s| s.name().eq_ignore_ascii_case(name))
    }

    /// The nominal (major) diameter d.
    pub fn diameter(self) -> f64 {
        [2.0, 2.5, 3.0, 4.0, 5.0, 6.0][self.row()]
    }

    /// The coarse pitch P, as ISO 7045's table (the fastener notes, section 2) and fasteners.eu's
    /// DIN 7985 page list it.
    pub fn pitch(self) -> f64 {
        [0.4, 0.45, 0.5, 0.7, 0.8, 1.0][self.row()]
    }

    /// The ISO 273 clearance hole of the series `fit`.
    pub fn clearance(self, fit: Clearance) -> f64 {
        CLEARANCE[self.row()][fit as usize]
    }
}

/// ISO 273's three series of clearance holes, which SolidCraft's `solid.hole` calls close, normal
/// and loose.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Clearance {
    Fine,
    Medium,
    Coarse,
}

/// ISO 273 clearance holes: fine, medium, coarse. The RC notes (structure_printing.md, section 3)
/// have M2, M3 and M4, and M5's fine and medium; isocnc's chart has all six sizes
/// (isocnc.com/resources/clearance-hole-chart), and SolidCraft's `solid.hole` the same table.
const CLEARANCE: [[f64; 3]; 6] = [
    [2.2, 2.4, 2.6], // M2
    [2.7, 2.9, 3.1], // M2.5
    [3.2, 3.4, 3.6], // M3
    [4.3, 4.5, 4.8], // M4
    [5.3, 5.5, 5.8], // M5
    [6.4, 6.6, 7.0], // M6
];

/// A screw head, by its standard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Head {
    /// ISO 4762: hexagon socket head cap screw.
    Iso4762,
    /// ISO 7380-1: hexagon socket button head.
    Iso7380,
    /// ISO 7045: pan head, cross recess.
    Iso7045,
    /// DIN 7985: the older pan head ISO 7045 replaced, wider at M3 and M5 and taller at every size.
    Din7985,
    /// ISO 10642: hexagon socket countersunk head, 90°.
    Iso10642,
    /// ISO 7046-1: countersunk flat head, cross recess, 90°.
    Iso7046,
}

/// A head's diameter dk and height k, the largest its standard allows. A countersunk head's
/// diameter is the theoretical one, where its 90° cone meets the top face, and its height is the
/// cone's: (dk − d) / 2.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeadDims {
    pub diameter: f64,
    pub height: f64,
}

impl Head {
    pub const ALL: [Head; 6] = [Head::Iso4762, Head::Iso7380, Head::Iso7045, Head::Din7985, Head::Iso10642, Head::Iso7046];

    /// Its standard: `ISO 7380-1`.
    pub fn name(self) -> &'static str {
        match self {
            Head::Iso4762 => "ISO 4762",
            Head::Iso7380 => "ISO 7380-1",
            Head::Iso7045 => "ISO 7045",
            Head::Din7985 => "DIN 7985",
            Head::Iso10642 => "ISO 10642",
            Head::Iso7046 => "ISO 7046-1",
        }
    }

    /// A countersunk head sits in a [`countersink`], the others in a [`counterbore`].
    pub fn is_countersunk(self) -> bool {
        matches!(self, Head::Iso10642 | Head::Iso7046)
    }

    /// The head of a screw of `size`.
    pub fn dims(self, size: Size) -> HeadDims {
        let table = match self {
            Head::Iso4762 => &ISO_4762,
            Head::Iso7380 => &ISO_7380,
            Head::Iso7045 => &ISO_7045,
            Head::Din7985 => &DIN_7985,
            Head::Iso10642 => &ISO_10642,
            Head::Iso7046 => &ISO_7046,
        };
        let (diameter, height) = table[size.row()];
        HeadDims { diameter, height }
    }
}

/// ISO 4762 socket heads: (dk max, k max). The fastener notes, section 2 (fasteners.eu); the RC
/// notes and SolidCraft's parts library have the same.
const ISO_4762: [(f64, f64); 6] = [(3.8, 2.0), (4.5, 2.5), (5.5, 3.0), (7.0, 4.0), (8.5, 5.0), (10.0, 6.0)];

/// ISO 7380-1 button heads: (dk max, k max). The notes leave ISO 7380 to `solid.hole`; M3 to M6
/// are checked on fasteners.eu's and Westfield Fasteners' ISO 7380-1 tables. The standard starts
/// at M3: M2 and M2.5 are suppliers' sizes, sold everywhere as "ISO 7380", whose heads vary (M2
/// 3.4 to 3.8 across). M2.5 is Westfield's row; M2 is SolidCraft's parts library's.
const ISO_7380: [(f64, f64); 6] = [
    (3.5, 1.3), // unverified: not in ISO 7380-1, and no supplier's table read
    (4.5, 1.5),
    (5.7, 1.65),
    (7.6, 2.2),
    (9.5, 2.75),
    (10.5, 3.3),
];

/// ISO 7045 pan heads: (dk max, k max). The fastener notes, section 2, from the standard's own
/// sample pages.
const ISO_7045: [(f64, f64); 6] = [(4.0, 1.6), (5.0, 2.1), (5.6, 2.4), (8.0, 3.1), (9.5, 3.7), (12.0, 4.6)];

/// DIN 7985 pan heads: (dk max, k max), from fasteners.eu's DIN 7985 page. The fastener notes have
/// M4 to M6 one column off (7, 8 and 10 across: the dk of M3.5, M4 and M5, M3.5 being in the
/// table); their heights are right.
const DIN_7985: [(f64, f64); 6] = [(4.0, 1.72), (5.0, 2.12), (6.0, 2.52), (8.0, 3.25), (10.0, 3.95), (12.0, 4.75)];

/// ISO 10642 countersunk socket heads: (theoretical dk, k max). M3 to M6's dk and M3 to M5's k
/// are the fastener notes' (section 2: Fuller Fasteners, Roymech). The standard has had M2 and
/// M2.5 since its 2019 edition: those rows and M6's k are from Westfield Fasteners' ISO 10642
/// table, and SolidCraft's parts library has the same.
const ISO_10642: [(f64, f64); 6] = [(4.7, 1.35), (5.88, 1.69), (6.72, 1.86), (8.96, 2.48), (11.2, 3.1), (13.44, 3.72)];

/// ISO 7046-1 countersunk heads: (theoretical dk max, k max). The fastener notes, section 2, from
/// the standard's own sample pages.
const ISO_7046: [(f64, f64); 6] = [(4.4, 1.2), (5.5, 1.5), (6.3, 1.65), (9.4, 2.7), (10.4, 2.7), (12.6, 3.3)];

/// Room a cap head gets in its counterbore, on the diameter: 0.5 each side.
pub const HEAD_ROOM: f64 = 1.0;
/// How far a cap head sits below the face in its counterbore: the plan's default head sink.
pub const HEAD_SINK: f64 = 0.5;
/// Added to a countersunk head's theoretical diameter: the head sits about 0.15 below the face.
pub const COUNTERSINK_ROOM: f64 = 0.3;
/// The included angle of a countersunk head's cone, and so of its countersink.
pub const COUNTERSINK_ANGLE: f64 = 90.0;

/// A counterbore: its diameter and depth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Counterbore {
    pub diameter: f64,
    pub depth: f64,
}

/// The counterbore a cap head sits in, before hole compensation: [`HEAD_ROOM`] wider than the head
/// and [`HEAD_SINK`] deeper (the fastener notes, section 2). A pan head's is sized to the larger of
/// the ISO 7045 and DIN 7985 heads, so either fits. `None` for a countersunk head.
pub fn counterbore(size: Size, head: Head) -> Option<Counterbore> {
    if head.is_countersunk() {
        return None;
    }
    let HeadDims { diameter, height } = match head {
        Head::Iso7045 | Head::Din7985 => {
            let (iso, din) = (Head::Iso7045.dims(size), Head::Din7985.dims(size));
            HeadDims { diameter: iso.diameter.max(din.diameter), height: iso.height.max(din.height) }
        }
        _ => head.dims(size),
    };
    // The RC notes keep an M5 socket head's counterbore at 10.0, the size the counterbore tables
    // give, where the rule gives 9.5 (structure_printing.md, section 3).
    let diameter = if (head, size) == (Head::Iso4762, Size::M5) { 10.0 } else { diameter + HEAD_ROOM };
    Some(Counterbore { diameter, depth: height + HEAD_SINK })
}

/// The diameter at the face of the 90° countersink a countersunk head sits in, before hole
/// compensation: the head's theoretical diameter + [`COUNTERSINK_ROOM`] (the fastener notes,
/// section 2). `None` for a cap head.
pub fn countersink(size: Size, head: Head) -> Option<f64> {
    head.is_countersunk().then(|| head.dims(size).diameter + COUNTERSINK_ROOM)
}

/// A diameter as drawn: the size a hole should print at, plus the printer's hole compensation
/// (0 to 0.3 mm, 0.2 by default; 0 when the slicer compensates). Printed holes come out 0.1 to
/// 0.3 mm small: CNC Kitchen measured 0.25 (the fastener notes, section 2).
pub fn compensated(diameter: f64, hole_comp: f64) -> f64 {
    diameter + hole_comp
}

/// A heat-set insert, as its maker gives it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Insert {
    /// What it is sold as: `M3 × 5.7`.
    pub name: &'static str,
    /// The screw it takes.
    pub thread: Size,
    /// Length L.
    pub length: f64,
    /// Outer (knurl) diameter D1.
    pub outer: f64,
    /// The hole its maker gives, D3 (D2 in CNC Kitchen's own datasheet): a drilled hole's size.
    pub hole: f64,
    /// The thinnest wall its maker allows round it, W.
    pub wall: f64,
}

const fn insert(name: &'static str, thread: Size, length: f64, outer: f64, hole: f64, wall: f64) -> Insert {
    Insert { name, thread, length, outer, hole, wall }
}

/// CNC Kitchen's inserts, which Ruthex and Prusa sell too (the fastener notes, section 1), as CNC
/// Kitchen's datasheet gives them (cnckitchen.com, "Heat-Set Insert Dimensions and Design
/// Guidelines"): the M4, M5 and M6 holes 5.7, 6.5 and 8.1, and a 1.6 wall round the Voron insert.
/// Older retailer copies of CNC Kitchen's table give those holes as 5.6, 6.4 and 8.0, and so does
/// the notes' table, from 3DJake's listing, which also has a 1.3 Voron wall:
/// <https://www.3djake.com/cnc-kitchen/threaded-inserts-m4-standard>,
/// <https://www.3djake.com/cnc-kitchen/threaded-insert-set-xxl> and
/// <https://accu-components.com/us/p/488-threaded-insert-hole-size-charts-for-3d-printing-pla-petg-resin>.
pub const INSERTS: [Insert; 10] = [
    insert("M2 × 3", Size::M2, 3.0, 3.6, 3.2, 1.3),
    insert("M2.5 × 4", Size::M2_5, 4.0, 4.6, 4.0, 1.6),
    insert("M3 × 5.7", Size::M3, 5.7, 4.6, 4.0, 1.6),
    insert("M3 × 3 (short)", Size::M3, 3.0, 4.6, 4.0, 1.6),
    insert("M3 × 5 × 4 (Voron)", Size::M3, 4.0, 5.0, 4.4, 1.6), // the notes' table: wall 1.3
    insert("M4 × 8.1", Size::M4, 8.1, 6.3, 5.7, 2.1), // older retailer copies: hole 5.6
    insert("M4 × 4 (short)", Size::M4, 4.0, 6.3, 5.7, 2.1), // older retailer copies: hole 5.6
    insert("M5 × 9.5", Size::M5, 9.5, 7.1, 6.5, 2.6), // older retailer copies: hole 6.4
    insert("M5 × 5.8 (short)", Size::M5, 5.8, 7.1, 6.5, 2.6), // older retailer copies: hole 6.4
    insert("M6 × 12.7", Size::M6, 12.7, 8.7, 8.1, 3.3), // older retailer copies: hole 8.0
];

impl Insert {
    /// An insert not in [`INSERTS`], from its datasheet. When the datasheet gives no hole: the
    /// outer diameter less 0.3 to 0.4 (University of Wisconsin, in the fastener notes, section 1).
    /// `None` unless the hole is smaller than the outer diameter and every size is a positive
    /// number.
    pub fn custom(thread: Size, length: f64, outer: f64, hole: f64, wall: f64) -> Option<Insert> {
        let positive = |x: f64| x > 0.0 && x.is_finite();
        let usable = positive(length) && positive(outer) && positive(hole) && positive(wall) && hole < outer;
        usable.then(|| insert("custom", thread, length, outer, hole, wall))
    }

    /// The hole as drawn: D3 + hole compensation. CNC Kitchen's test of about 50 M3 inserts found
    /// 4.2 best in CAD, on a printer that printed holes 0.25 small (the fastener notes, section 1).
    pub fn cad_hole(&self, hole_comp: f64) -> f64 {
        compensated(self.hole, hole_comp)
    }

    /// A blind hole's depth: L + 1 (CNC Kitchen), and deep enough that a screw reaching
    /// `protrusion` past the insert's end stops 0.5 short of the bottom (University of Wisconsin;
    /// the fastener notes, section 1). A through hole is L long.
    pub fn blind_depth(&self, protrusion: f64) -> f64 {
        (self.length + 1.0).max(self.length + protrusion + 0.5)
    }

    /// The boss round the insert, its outer diameter: D1 + 2 W. On the safe side: the notes could
    /// not tell whether W is measured from D1 or from the hole.
    pub fn boss(&self) -> f64 {
        self.outer + 2.0 * self.wall
    }
}

/// A nut, by its standard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Nut {
    /// ISO 4032: hexagon nut.
    Iso4032,
    /// ISO 4035: thin hexagon nut.
    Iso4035,
    /// DIN 985: nylon-insert lock nut.
    Din985,
    /// DIN 562: thin square nut.
    Din562,
    /// DIN 557: square nut, from M5.
    Din557,
}

/// A nut's width across flats s and its height: m, or a nylon-insert nut's overall height h.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NutDims {
    pub across_flats: f64,
    pub height: f64,
}

impl Nut {
    pub const ALL: [Nut; 5] = [Nut::Iso4032, Nut::Iso4035, Nut::Din985, Nut::Din562, Nut::Din557];

    /// Its standard: `DIN 985`.
    pub fn name(self) -> &'static str {
        match self {
            Nut::Iso4032 => "ISO 4032",
            Nut::Iso4035 => "ISO 4035",
            Nut::Din985 => "DIN 985",
            Nut::Din562 => "DIN 562",
            Nut::Din557 => "DIN 557",
        }
    }

    /// A square nut's pocket is a square, the others' a hexagon.
    pub fn is_square(self) -> bool {
        matches!(self, Nut::Din562 | Nut::Din557)
    }

    /// The nut for a screw of `size`; `None` for a DIN 557 nut under M5, which the standard lacks.
    pub fn dims(self, size: Size) -> Option<NutDims> {
        let (across_flats, height) = match self {
            Nut::Iso4032 => ISO_4032[size.row()],
            Nut::Iso4035 => ISO_4035[size.row()],
            Nut::Din985 => DIN_985[size.row()],
            Nut::Din562 => DIN_562[size.row()],
            Nut::Din557 => DIN_557[size.row()]?,
        };
        Some(NutDims { across_flats, height })
    }
}

/// ISO 4032 hexagon nuts: (s, m max). The fastener notes, section 3 (fasteners.eu).
const ISO_4032: [(f64, f64); 6] = [(4.0, 1.6), (5.0, 2.0), (5.5, 2.4), (7.0, 3.2), (8.0, 4.7), (10.0, 5.2)];

/// ISO 4035 thin hexagon nuts: (s, m max). The fastener notes, section 3 (fasteners.eu).
const ISO_4035: [(f64, f64); 6] = [(4.0, 1.2), (5.0, 1.6), (5.5, 1.8), (7.0, 2.2), (8.0, 2.7), (10.0, 3.2)];

/// DIN 985 nylon-insert nuts: (s, h max). The fastener notes, section 3: fasteners.eu for M3 to
/// M6, where its table starts. M2 and M2.5 are suppliers' figures, two agreeing at each size:
/// McMaster and Accu give M2 2.8 tall, McMaster and Aspen M2.5 3.8.
const DIN_985: [(f64, f64); 6] = [(4.0, 2.8), (5.0, 3.8), (5.5, 4.0), (7.0, 5.0), (8.0, 5.0), (10.0, 6.0)];

/// DIN 562 thin square nuts: (s, m). The fastener notes have s, and only the least m (from
/// fasteners.eu); m here is nominal, the most, from fasten.it's DIN 562 table (2013 edition).
const DIN_562: [(f64, f64); 6] = [(4.0, 1.2), (5.0, 1.6), (5.5, 1.8), (7.0, 2.2), (8.0, 2.7), (10.0, 3.2)];

/// DIN 557 square nuts: (s, m). The standard starts at M5. The fastener notes, section 3
/// (fasteners.eu).
const DIN_557: [Option<(f64, f64)>; 6] = [None, None, None, None, Some((8.0, 4.0)), Some((10.0, 5.0))];

/// How a nut goes into its pocket.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NutEntry {
    /// Pressed in from the face the pocket opens on.
    Face,
    /// Slid in from a side face, through a slot.
    Slot,
}

/// A nut's pocket, before hole compensation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NutPocket {
    /// Width across flats.
    pub across_flats: f64,
    /// Width across corners: the hexagon's circle, or the square's diagonal.
    pub across_corners: f64,
    /// Depth: the nut's height + 0.3, in whole layers.
    pub depth: f64,
}

/// The pocket for `nut` on a screw of `size`, going in by `entry`, printed in layers
/// `layer_height` thick (0.2 mm by default). `None` where the nut's standard lacks the size. A
/// hexagonal pocket whose axis lies flat is drawn with a flat on top
/// ([`crate::kit::flat_top_hex`]), which a bridge [`crate::kit::hex_bridge`] long spans.
pub fn nut_pocket(size: Size, nut: Nut, entry: NutEntry, layer_height: f64) -> Option<NutPocket> {
    let n = nut.dims(size)?;
    let across_flats = pocket_width(n.across_flats, entry);
    let across_corners = if nut.is_square() { across_flats * 2f64.sqrt() } else { hex_corners(across_flats) };
    Some(NutPocket { across_flats, across_corners, depth: pocket_depth(n.height, layer_height) })
}

/// A pocket's width across flats for a nut `s` across flats: s + 0.2 for a snug press-in from the
/// face, s + 0.3 for a nut slid in through a slot (the fastener notes, section 3; OpenFlexure's M3
/// traps are 5.7 across).
pub fn pocket_width(s: f64, entry: NutEntry) -> f64 {
    s + match entry {
        NutEntry::Face => 0.2,
        NutEntry::Slot => 0.3,
    }
}

/// A hexagon's width across corners, the diameter of its circle: across flats / cos 30°.
pub fn hex_corners(across_flats: f64) -> f64 {
    across_flats / 30f64.to_radians().cos()
}

/// A pocket's depth for a nut `height` tall: the height + 0.3, raised to whole layers of
/// `layer_height` as [`crate::kit::snap_up`] raises a z, so a pause to drop the nut in, or a
/// bridge over it, starts on a layer (the fastener notes, section 3). A depth already on a layer
/// stays there: 4.7 + 0.3 is 25 layers of 0.2. A `layer_height` that is 0, or not a positive
/// finite number, leaves it unrounded.
pub fn pocket_depth(height: f64, layer_height: f64) -> f64 {
    crate::kit::snap_up(height + 0.3, layer_height)
}

/// A plastic a part is printed in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Material {
    Pla,
    Abs,
    Asa,
    Petg,
    /// Nylon, unfilled: PA 6, PA 12.
    Pa,
    /// Fibre-filled nylon: PA-CF, PA-GF.
    PaFilled,
}

impl Material {
    pub const ALL: [Material; 6] = [Material::Pla, Material::Abs, Material::Asa, Material::Petg, Material::Pa, Material::PaFilled];

    /// The material a name stands for, in either case and with or without spaces, hyphens or
    /// dots: `PLA`, `PETG`, `ABS`, `ASA`, `PA` or `nylon` (with its grade or without: `PA6`,
    /// `PA 12`, `Nylon 6.6`), and a fibre-filled nylon (`PA-CF`, `PA6-GF30`, `Nylon-CF`). `None` for
    /// any other: TPU, PC, or a filled grade of another plastic, such as PETG-CF, whose pilot no
    /// table gives.
    pub fn from_name(name: &str) -> Option<Material> {
        let name = name.chars().filter(|c| !matches!(c, ' ' | '-' | '_' | '.')).collect::<String>().to_ascii_uppercase();
        match name.as_str() {
            "PLA" => return Some(Material::Pla),
            "PETG" => return Some(Material::Petg),
            "ABS" => return Some(Material::Abs),
            "ASA" => return Some(Material::Asa),
            _ => {}
        }
        // Nylon: PA or NYLON, the digits of its grade, then CF or GF and the share of fibre.
        let rest = name.strip_prefix("NYLON").or_else(|| name.strip_prefix("PA"))?;
        let rest = rest.trim_start_matches(|c: char| c.is_ascii_digit());
        if rest.is_empty() {
            return Some(Material::Pa);
        }
        let share = rest.strip_prefix("CF").or_else(|| rest.strip_prefix("GF"))?;
        share.chars().all(|c| c.is_ascii_digit()).then_some(Material::PaFilled)
    }

    /// A thread-forming screw's pilot as a share of its diameter, from EJOT's PT table (Böllhoff's
    /// catalogue, p. 8, in the fastener notes, section 2): ABS 0.80, ASA 0.78, PET's 0.75 for
    /// PETG, PA 6's 0.75. PLA has no row: 0.80, as for the stiff amorphous ABS, PS and PVC. Nor has
    /// a fibre-filled nylon: 0.80, as the glass-filled PET-GF30 and POM-GF30 take, where unfilled
    /// PET and POM take 0.75.
    pub fn pilot_factor(self) -> f64 {
        match self {
            Material::Pla | Material::Abs | Material::PaFilled => 0.80,
            Material::Asa => 0.78,
            Material::Petg | Material::Pa => 0.75,
        }
    }
}

/// The thread-forming screws for plastics (EJOT PT and DELTA PT style) the rules are for: their
/// nominal diameters d (Böllhoff's PT table, in the fastener notes, section 2).
pub const PT_SIZES: [f64; 6] = [2.2, 2.5, 3.0, 3.5, 4.0, 5.0];

/// The hole and boss for a thread-forming screw for plastics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PilotHole {
    /// The pilot as drawn: the material's factor × d + hole compensation, so it prints at the size
    /// EJOT gives for a moulded boss.
    pub pilot: f64,
    /// The boss round it, its outer diameter: 2.0 d.
    pub boss: f64,
    /// How deep the screw goes in: 2.0 d (1.7 d is enough in PET).
    pub engagement: f64,
    /// The relief at the hole's mouth, its diameter: 1.05 d. The plastic the thread displaces goes
    /// there, and the head bears evenly.
    pub entry_relief: f64,
    /// How far the hole runs on past the screw's tip: 0.5 d, at least 1 mm.
    pub extra_depth: f64,
}

/// The hole for a thread-forming screw of diameter `d` ([`PT_SIZES`]) driven into `material`, with
/// the printer's `hole_comp`. EJOT's rules for ABS and ASA (Böllhoff's catalogue, pp. 8 and 13, in
/// the fastener notes, section 2): a boss of 2 d, 2 d screwed in, and a DELTA PT's entry relief of
/// 1.05 d. The notes add the room past the tip. `None` for a `d` that is not a positive number.
pub fn pt_hole(d: f64, material: Material, hole_comp: f64) -> Option<PilotHole> {
    if !(d > 0.0 && d.is_finite()) {
        return None;
    }
    Some(PilotHole {
        pilot: compensated(material.pilot_factor() * d, hole_comp),
        boss: 2.0 * d,
        engagement: 2.0 * d,
        entry_relief: 1.05 * d,
        extra_depth: (0.5 * d).max(1.0),
    })
}

/// The thread engagement of a machine screw driven straight into a print: the default, and the
/// range a form offers (the fastener notes, section 2).
pub const ENGAGEMENT: f64 = 0.7;
pub const ENGAGEMENT_RANGE: (f64, f64) = (0.5, 0.85);

/// The hole, as printed, a metric machine screw of `size` cuts its own thread in when driven
/// straight into a print: d − e × 1.0825 P, where 1.0825 P is the thread's whole depth on the
/// diameter (ISO 68-1's basic profile: 5/8 of the fundamental triangle's height, √3/2 P, each
/// side) and e the share of it engaged, [`ENGAGEMENT`] by default. M3 at 0.7: 2.62. It holds about
/// 1 N·m at M3 in PLA, so a joint taken apart often gets a nut or an insert (the fastener notes,
/// section 2). `None` for an engagement outside [`ENGAGEMENT_RANGE`].
pub fn machine_screw_hole(size: Size, engagement: f64) -> Option<f64> {
    let (least, most) = ENGAGEMENT_RANGE;
    (least..=most).contains(&engagement).then(|| size.diameter() - engagement * 5.0 * 3f64.sqrt() / 8.0 * size.pitch())
}

/// [`machine_screw_hole`] as drawn: + hole compensation. M3 at 0.7: 2.82. `None` for an
/// engagement outside [`ENGAGEMENT_RANGE`].
pub fn machine_screw_cad_hole(size: Size, engagement: f64, hole_comp: f64) -> Option<f64> {
    machine_screw_hole(size, engagement).map(|hole| compensated(hole, hole_comp))
}

/// A thread printed in the part, M6 and up, the dependable floor for a printed thread at a 0.4 mm
/// nozzle (the fastener notes, section 5): its nominal diameter, coarse pitch and the tap drill
/// ISO 2306 gives. SolidCraft's `solid.hole` tabulates the same drills to M10 (Yamawa's cutting-tap
/// drills), and 10.3 for M12.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrintedThread {
    pub name: &'static str,
    pub d: f64,
    pub pitch: f64,
    pub drill: f64,
}

/// The threads OmiPrint prints in a part, M6 to M12, coarse.
pub const PRINTED_THREADS: [PrintedThread; 4] = [
    PrintedThread { name: "M6", d: 6.0, pitch: 1.0, drill: 5.0 },
    PrintedThread { name: "M8", d: 8.0, pitch: 1.25, drill: 6.8 },
    PrintedThread { name: "M10", d: 10.0, pitch: 1.5, drill: 8.5 },
    PrintedThread { name: "M12", d: 12.0, pitch: 1.75, drill: 10.2 },
];

/// A flat washer, as it is sold.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Washer {
    /// The screw it is for.
    pub thread: Size,
    /// Inside diameter d1, its least.
    pub inner: f64,
    /// Outside diameter d2, its most.
    pub outer: f64,
    /// What it is sold as: its standard, or `fender washer`.
    pub standard: &'static str,
    /// Its thickness h, nominal: what it adds to the length a screw through it needs.
    pub thickness: f64,
}

const fn washer(thread: Size, inner: f64, outer: f64, standard: &'static str, thickness: f64) -> Washer {
    Washer { thread, inner, outer, standard, thickness }
}

/// Flat washers, smallest first for each size: ISO 7089, the normal series (DIN 125), and
/// ISO 7093-1, the large (DIN 9021), as fasteners.eu's ISO 7089 and DIN 9021 tables give them;
/// fender (penny) washers follow no standard, and these are their usual sizes. The sizes OmiWheels'
/// wheel adaptors take under their wheel screws.
pub const WASHERS: [Washer; 9] = [
    washer(Size::M2, 2.2, 5.0, "ISO 7089", 0.3),
    washer(Size::M4, 4.3, 9.0, "ISO 7089", 0.8),
    washer(Size::M4, 4.3, 12.0, "ISO 7093", 1.0),
    washer(Size::M5, 5.3, 10.0, "ISO 7089", 1.0),
    washer(Size::M5, 5.3, 15.0, "ISO 7093", 1.2),
    washer(Size::M5, 5.3, 20.0, "fender washer", 1.5), // unverified: no standard, a usual size
    washer(Size::M6, 6.4, 12.0, "ISO 7089", 1.6),
    washer(Size::M6, 6.4, 18.0, "ISO 7093", 1.6),
    washer(Size::M6, 6.4, 25.0, "fender washer", 1.6), // unverified: no standard, a usual size
];

/// A deep-groove ball bearing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bearing {
    /// Its designation: `MR105`. A shielded one adds ZZ (2RS when sealed), a flanged one an F in
    /// front (MF105, F623).
    pub name: &'static str,
    /// Bore d.
    pub bore: f64,
    /// Outer diameter D.
    pub outer: f64,
    /// Width B of the open bearing.
    pub width: f64,
    /// Width B of the shielded or sealed bearing: wider than the open one in most small sizes.
    pub width_shielded: f64,
    /// The flange of the open flanged bearing (MF105, F623), where a maker lists one.
    pub flange: Option<Flange>,
    /// The flange of the shielded flanged bearing (MF105ZZ): thicker than the open one's in some
    /// sizes, and larger across in two (MF105ZZ, MF128ZZ).
    pub flange_shielded: Option<Flange>,
}

/// A flanged bearing's flange: its outer diameter and its width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flange {
    pub outer: f64,
    pub width: f64,
}

const fn bearing(name: &'static str, bore: f64, outer: f64, width: f64, width_shielded: f64, flange: Option<Flange>, flange_shielded: Option<Flange>) -> Bearing {
    Bearing { name, bore, outer, width, width_shielded, flange, flange_shielded }
}

const fn flange(outer: f64, width: f64) -> Option<Flange> {
    Some(Flange { outer, width })
}

/// The ball bearings RC models take (the plan, section 4.3), as the makers' catalogues give them:
/// NMB's (MinebeaMitsumi, 2019), NSK's online metric tables and SKF's stainless (W) catalogue,
/// which agree wherever they overlap. A row is in all three unless its comment says otherwise. The
/// RC notes (drivetrain.md, section 8) give one width for most; a shielded bearing is often wider
/// than the open one, so both are kept, with the flanged bearings' flanges.
pub const BEARINGS: [Bearing; 18] = [
    bearing("MR63", 3.0, 6.0, 2.0, 2.5, flange(7.2, 0.6), flange(7.2, 0.6)),
    bearing("683", 3.0, 7.0, 2.0, 3.0, flange(8.1, 0.5), flange(8.1, 0.8)),
    bearing("MR74", 4.0, 7.0, 2.0, 2.5, flange(8.2, 0.6), flange(8.2, 0.6)),
    bearing("MR85", 5.0, 8.0, 2.0, 2.5, flange(9.2, 0.6), flange(9.2, 0.6)),
    bearing("MR105", 5.0, 10.0, 3.0, 4.0, flange(11.2, 0.6), flange(11.6, 0.8)),
    // MR115ZZ is in all three. No maker sells an open MR115: the open 5 × 11 is the 685, 3 wide,
    // and NMB's open DDL-1150W04 is 4 wide like the shielded one. No open MF115 was found;
    // MF115ZZ's flange is SKF's, and EZO's (from Wych Bearings).
    bearing("MR115", 5.0, 11.0, 4.0, 4.0, None, flange(12.6, 0.8)), // unverified: the open width
    bearing("MR128", 8.0, 12.0, 2.5, 3.5, flange(13.2, 0.6), flange(13.6, 0.8)),
    bearing("623", 3.0, 10.0, 4.0, 4.0, flange(11.5, 1.0), flange(11.5, 1.0)), // open flanged: NSK, SKF
    bearing("624", 4.0, 13.0, 5.0, 5.0, flange(15.0, 1.0), flange(15.0, 1.0)),
    bearing("684", 4.0, 9.0, 2.5, 4.0, flange(10.3, 0.6), flange(10.3, 1.0)),
    bearing("686", 6.0, 13.0, 3.5, 5.0, flange(15.0, 1.0), flange(15.0, 1.1)),
    bearing("688", 8.0, 16.0, 4.0, 5.0, flange(18.0, 1.0), flange(18.0, 1.1)),
    bearing("608", 8.0, 22.0, 7.0, 7.0, flange(25.0, 1.5), flange(25.0, 1.5)),
    // Open: NMB, SKF, Koyo, NTN; shielded: NMB, SKF; flanged: SKF. The RC notes' 3 and 4 wide are
    // the open and the shielded bearing.
    bearing("6700", 10.0, 15.0, 3.0, 4.0, flange(16.5, 0.8), flange(16.5, 0.8)),
    // Open: SKF, Koyo, NTN; shielded and flanged: SKF, and miniaturebearings.com.au.
    bearing("6701", 12.0, 18.0, 4.0, 4.0, flange(19.5, 0.8), flange(19.5, 0.8)),
    bearing("6800", 10.0, 19.0, 5.0, 5.0, flange(21.0, 1.0), flange(21.0, 1.0)), // flanged: SKF
    bearing("6802", 15.0, 24.0, 5.0, 5.0, flange(26.0, 1.1), flange(26.0, 1.1)), // NSK, SKF; flanged: SKF
    bearing("6900", 10.0, 22.0, 6.0, 6.0, flange(25.0, 1.5), flange(25.0, 1.5)), // flanged: SKF, NMB shielded
];

#[cfg(test)]
mod tests {
    use super::*;

    /// The printer profile's defaults: 0.2 mm of hole compensation, 0.2 mm layers.
    const HOLE_COMP: f64 = 0.2;
    const LAYER: f64 = 0.2;

    /// `a` is `b` to within `tolerance`. The notes give one or two decimals.
    fn near(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance
    }

    fn named(name: &str) -> &'static Insert {
        INSERTS.iter().find(|i| i.name == name).unwrap()
    }

    #[test]
    fn rows_match_the_notes() {
        // An M3 insert: a 4.2 hole, 6.7 deep.
        let m3 = named("M3 × 5.7");
        assert!(near(m3.cad_hole(HOLE_COMP), 4.2, 1e-9));
        assert!(near(m3.blind_depth(0.0), 6.7, 1e-9));
        // An M3 nut: 5.7 across flats pressed in, 6.58 across corners; an ISO 4032 nut's pocket is
        // 2.7 deep, 2.8 in 0.2 mm layers.
        let p = nut_pocket(Size::M3, Nut::Iso4032, NutEntry::Face, LAYER).unwrap();
        assert!(near(p.across_flats, 5.7, 1e-9));
        assert!(near(p.across_corners, 6.58, 0.005));
        assert!(near(p.depth, 2.8, 1e-9));
        // An M3 pan head's counterbore: 7.0 × 3.0 (DIN 7985's 2.52 head + 0.5, to the notes' 0.1).
        let c = counterbore(Size::M3, Head::Iso7045).unwrap();
        assert!(near(c.diameter, 7.0, 1e-9) && near(c.depth, 3.0, 0.05), "{c:?}");
        assert_eq!(counterbore(Size::M3, Head::Din7985), Some(c));
        // An M3 ISO 7046-1 countersink: 6.6.
        assert!(near(countersink(Size::M3, Head::Iso7046).unwrap(), 6.6, 1e-9));
        // A PT 3.0 pilot in PETG: 2.25 + 0.2.
        assert!(near(pt_hole(3.0, Material::Petg, HOLE_COMP).unwrap().pilot, 2.25 + 0.2, 1e-9));
        // An M3 machine screw straight into plastic: 2.62 as printed, 2.82 in CAD.
        assert!(near(machine_screw_hole(Size::M3, ENGAGEMENT).unwrap(), 2.62, 0.005));
        assert!(near(machine_screw_cad_hole(Size::M3, ENGAGEMENT, HOLE_COMP).unwrap(), 2.82, 0.005));
        // A 608: 8 × 22 × 7, shielded or not.
        let b = BEARINGS.iter().find(|b| b.name == "608").unwrap();
        assert_eq!((b.bore, b.outer, b.width, b.width_shielded), (8.0, 22.0, 7.0, 7.0));
    }

    #[test]
    fn every_bearing_is_a_ring() {
        for b in BEARINGS {
            assert!(0.0 < b.bore && b.bore < b.outer, "{}", b.name);
            // Shields never make a bearing narrower.
            assert!(0.0 < b.width && b.width <= b.width_shielded, "{}", b.name);
            // A flange stands out round the ring, and is thinner than the bearing.
            for (flange, width) in [(b.flange, b.width), (b.flange_shielded, b.width_shielded)] {
                if let Some(f) = flange {
                    assert!(f.outer > b.outer && 0.0 < f.width && f.width < width, "{}: {f:?}", b.name);
                }
            }
        }
        // MR105: 5 × 10 × 3, 4 shielded; MF105's flange 11.2 × 0.6, MF105ZZ's 11.6 × 0.8.
        let b = BEARINGS.iter().find(|b| b.name == "MR105").unwrap();
        assert_eq!((b.bore, b.outer, b.width, b.width_shielded), (5.0, 10.0, 3.0, 4.0));
        assert_eq!((b.flange, b.flange_shielded), (Some(Flange { outer: 11.2, width: 0.6 }), Some(Flange { outer: 11.6, width: 0.8 })));
        // Every bearing the plan names, once, in its order.
        let names = BEARINGS.map(|b| b.name);
        let plan = ["MR63", "683", "MR74", "MR85", "MR105", "MR115", "MR128", "623", "624", "684", "686", "688", "608", "6700", "6701", "6800", "6802", "6900"];
        assert_eq!(names, plan);
    }

    #[test]
    fn sizes_and_clearance_holes() {
        for size in Size::ALL {
            assert_eq!(Size::from_name(size.name()), Some(size));
            // ISO 273's series widen in turn, all clear of the screw.
            let [fine, medium, coarse] = [Clearance::Fine, Clearance::Medium, Clearance::Coarse].map(|fit| size.clearance(fit));
            assert!(size.diameter() < fine && fine < medium && medium < coarse, "{size:?}");
        }
        assert_eq!(Size::from_name(" m2.5 "), Some(Size::M2_5));
        assert_eq!(Size::from_name("M7"), None);
        assert_eq!(Size::M3.clearance(Clearance::Medium), 3.4);
        assert_eq!(Size::M6.clearance(Clearance::Coarse), 7.0);
    }

    #[test]
    fn recesses_follow_the_rules() {
        // Pan heads take the larger of ISO 7045 and DIN 7985, + 1.0 across and + 0.5 deep. The
        // fastener notes round these to 5.0 × 2.2, 6.0 × 2.6, 7.0 × 3.0, 9.0 × 3.8, 10.5 × 4.5 and
        // 13.0 × 5.3: their M5 is 10.5 because they read DIN 7985's M5 head as 8 across, not 10.
        let pans = [(5.0, 2.22), (6.0, 2.62), (7.0, 3.02), (9.0, 3.75), (11.0, 4.45), (13.0, 5.25)];
        // Socket heads: the RC notes' 4.8 × 2.5 to 10.0 × 5.5 for M2 to M5, M5's 10.0 being the
        // counterbore tables' size; M6 by the rule.
        let sockets = [(4.8, 2.5), (5.5, 3.0), (6.5, 3.5), (8.0, 4.5), (10.0, 5.5), (11.0, 6.5)];
        // Button heads by the rule.
        let buttons = [(4.5, 1.8), (5.5, 2.0), (6.7, 2.15), (8.6, 2.7), (10.5, 3.25), (11.5, 3.8)];
        for (i, size) in Size::ALL.into_iter().enumerate() {
            for (head, (diameter, depth)) in [(Head::Iso7045, pans[i]), (Head::Din7985, pans[i]), (Head::Iso4762, sockets[i]), (Head::Iso7380, buttons[i])] {
                let c = counterbore(size, head).unwrap();
                assert!(near(c.diameter, diameter, 1e-9) && near(c.depth, depth, 1e-9), "{head:?} {size:?}: {c:?}");
                // Every head fits its counterbore with room round it and below the face.
                let h = head.dims(size);
                assert!(c.diameter >= h.diameter + 1.0 - 1e-9 && c.depth >= h.height + 0.5 - 1e-9, "{head:?} {size:?}");
            }
        }
        // 90° countersinks, theoretical dk + 0.3: ISO 7046-1 4.7 to 12.9, ISO 10642 M3 to M5 7.0,
        // 9.3 and 11.5 (to the notes' 0.1).
        let iso_7046 = [4.7, 5.8, 6.6, 9.7, 10.7, 12.9];
        for (size, diameter) in Size::ALL.into_iter().zip(iso_7046) {
            assert!(near(countersink(size, Head::Iso7046).unwrap(), diameter, 1e-9), "{size:?}");
        }
        for (size, diameter) in [(Size::M3, 7.0), (Size::M4, 9.3), (Size::M5, 11.5)] {
            assert!(near(countersink(size, Head::Iso10642).unwrap(), diameter, 0.05), "{size:?}");
        }
        // A countersunk head takes no counterbore, a cap head no countersink.
        for head in Head::ALL {
            assert_eq!(counterbore(Size::M3, head).is_none(), head.is_countersunk(), "{head:?}");
            assert_eq!(countersink(Size::M3, head).is_some(), head.is_countersunk(), "{head:?}");
        }
        // A 90° countersunk head is as tall as its cone, (dk − d) / 2, at every size: a check on the
        // tables.
        for head in [Head::Iso10642, Head::Iso7046] {
            for size in Size::ALL {
                let h = head.dims(size);
                assert!(near(h.height, (h.diameter - size.diameter()) / 2.0, 1e-9), "{head:?} {size:?}: {h:?}");
            }
        }
        assert_eq!(compensated(3.4, HOLE_COMP), 3.4 + 0.2);
    }

    #[test]
    fn inserts_follow_the_rules() {
        // CAD hole (D3 + 0.2), blind depth (L + 1) and boss (D1 + 2 W), as the notes' table has
        // them but for the maker's M4 to M6 holes (0.1 larger) and Voron wall (1.6, not 1.3).
        let rows = [
            ("M2 × 3", 3.4, 4.0, 6.2),
            ("M2.5 × 4", 4.2, 5.0, 7.8),
            ("M3 × 5.7", 4.2, 6.7, 7.8),
            ("M3 × 3 (short)", 4.2, 4.0, 7.8),
            ("M3 × 5 × 4 (Voron)", 4.6, 5.0, 8.2),
            ("M4 × 8.1", 5.9, 9.1, 10.5),
            ("M4 × 4 (short)", 5.9, 5.0, 10.5),
            ("M5 × 9.5", 6.7, 10.5, 12.3),
            ("M5 × 5.8 (short)", 6.7, 6.8, 12.3),
            ("M6 × 12.7", 8.3, 13.7, 15.3),
        ];
        assert_eq!(rows.len(), INSERTS.len());
        for (name, hole, depth, boss) in rows {
            let i = named(name);
            assert!(near(i.cad_hole(HOLE_COMP), hole, 1e-9) && near(i.blind_depth(0.0), depth, 1e-9) && near(i.boss(), boss, 1e-9), "{name}");
        }
        // A screw that reaches 2 past an M3 × 5.7 needs 8.2, not 6.7.
        assert!(near(named("M3 × 5.7").blind_depth(2.0), 8.2, 1e-9));
        let custom = Insert::custom(Size::M3, 4.0, 4.2, 3.85, 1.6).unwrap();
        assert_eq!((custom.name, custom.thread), ("custom", Size::M3));
        assert!(near(custom.cad_hole(HOLE_COMP), 4.05, 1e-9) && near(custom.blind_depth(0.0), 5.0, 1e-9) && near(custom.boss(), 7.4, 1e-9));
    }

    #[test]
    fn a_custom_insert_must_be_a_ring_round_its_hole() {
        // The hole as wide as the knurl, or wider, or no hole at all.
        for (length, outer, hole, wall) in [
            (4.0, 4.2, 4.2, 1.6),
            (4.0, 4.2, 4.5, 1.6),
            (4.0, 4.2, 0.0, 1.6),
            (4.0, 4.2, -3.85, 1.6),
            // No length or wall, or one that is not a number.
            (0.0, 4.2, 3.85, 1.6),
            (-4.0, 4.2, 3.85, 1.6),
            (4.0, 4.2, 3.85, 0.0),
            (f64::NAN, 4.2, 3.85, 1.6),
            (4.0, f64::INFINITY, 3.85, 1.6),
            (4.0, 4.2, 3.85, f64::NAN),
        ] {
            assert_eq!(Insert::custom(Size::M3, length, outer, hole, wall), None, "{length} {outer} {hole} {wall}");
        }
        assert!(Insert::custom(Size::M3, 4.0, 4.2, 4.19, 0.1).is_some());
    }

    #[test]
    fn the_cnc_kitchen_holes_are_the_datasheets() {
        // M4, M5 and M6 holes 5.7, 6.5 and 8.1, not the 5.6, 6.4 and 8.0 of older copies, and the
        // Voron insert's wall 1.6, not 1.3.
        for (name, hole) in [("M4 × 8.1", 5.7), ("M4 × 4 (short)", 5.7), ("M5 × 9.5", 6.5), ("M5 × 5.8 (short)", 6.5), ("M6 × 12.7", 8.1)] {
            assert_eq!(named(name).hole, hole, "{name}");
        }
        assert_eq!(named("M3 × 5 × 4 (Voron)").wall, 1.6);
    }

    #[test]
    fn every_insert_hole_is_smaller_than_the_insert() {
        for i in INSERTS {
            // Even with the most hole compensation a printer profile takes, 0.3, the knurl bites.
            assert!(i.hole < i.outer && i.cad_hole(0.3) < i.outer, "{}", i.name);
            assert!(i.hole > i.thread.diameter() && i.boss() > i.outer, "{}", i.name);
        }
    }

    #[test]
    fn nut_pockets_follow_the_rules() {
        // Across flats pressed in and slid in, across corners pressed in, and the depths before
        // rounding to layers: the fastener notes' pocket table, M2 to M6.
        let rows = [
            (4.2, 4.3, 4.85, 1.9, 1.5, 3.1),
            (5.2, 5.3, 6.00, 2.3, 1.9, 4.1),
            (5.7, 5.8, 6.58, 2.7, 2.1, 4.3),
            (7.2, 7.3, 8.31, 3.5, 2.5, 5.3),
            (8.2, 8.3, 9.47, 5.0, 3.0, 5.3),
            (10.2, 10.3, 11.78, 5.5, 3.5, 6.3),
        ];
        for (size, (face, slot, corners, iso_4032, iso_4035, din_985)) in Size::ALL.into_iter().zip(rows) {
            let s = Nut::Iso4032.dims(size).unwrap().across_flats;
            assert!(near(pocket_width(s, NutEntry::Face), face, 1e-9) && near(pocket_width(s, NutEntry::Slot), slot, 1e-9), "{size:?}");
            assert!(near(hex_corners(face), corners, 0.005), "{size:?}");
            for (nut, depth) in [(Nut::Iso4032, iso_4032), (Nut::Iso4035, iso_4035), (Nut::Din985, din_985)] {
                assert!(near(pocket_depth(nut.dims(size).unwrap().height, 0.0), depth, 1e-9), "{nut:?} {size:?}");
            }
        }
        // Square nuts slide in: DIN 562 s + 0.3 by m + 0.3 (4.3 × 1.5 to 10.3 × 3.5), DIN 557
        // 8.3 × 4.3 and 10.3 × 5.3; a square's corners are its diagonal.
        let din_562 = [(4.3, 1.5), (5.3, 1.9), (5.8, 2.1), (7.3, 2.5), (8.3, 3.0), (10.3, 3.5)];
        for (size, (width, depth)) in Size::ALL.into_iter().zip(din_562) {
            let p = nut_pocket(size, Nut::Din562, NutEntry::Slot, 0.0).unwrap();
            assert!(near(p.across_flats, width, 1e-9) && near(p.depth, depth, 1e-9) && near(p.across_corners, width * 2f64.sqrt(), 1e-9), "{size:?}");
        }
        for (size, width, depth) in [(Size::M5, 8.3, 4.3), (Size::M6, 10.3, 5.3)] {
            let p = nut_pocket(size, Nut::Din557, NutEntry::Slot, 0.0).unwrap();
            assert!(near(p.across_flats, width, 1e-9) && near(p.depth, depth, 1e-9), "{size:?}");
        }
        assert_eq!(nut_pocket(Size::M4, Nut::Din557, NutEntry::Slot, LAYER), None);
        // In 0.2 mm layers a depth rounds up, unless it is whole already: M5's 5.0 stays. In 0.3 mm
        // layers M3's 2.7 is whole, and M4's 3.5 becomes 3.6.
        assert!(near(pocket_depth(2.4, LAYER), 2.8, 1e-9));
        assert!(near(pocket_depth(4.7, LAYER), 5.0, 1e-9));
        assert!(near(pocket_depth(2.4, 0.3), 2.7, 1e-9));
        assert!(near(pocket_depth(3.2, 0.3), 3.6, 1e-9));
        // A hexagon lying down, flat on top: bridges of 3.3, 4.2 and 4.7 for M3, M4 and M5 pockets.
        for (across_flats, bridge) in [(5.7, 3.3), (7.2, 4.2), (8.2, 4.7)] {
            assert!(near(crate::kit::hex_bridge(across_flats), bridge, 0.05), "{across_flats}");
        }
    }

    #[test]
    fn pocket_depths_land_on_the_layer_grid_exactly() {
        // As the kit snaps a z: 14 layers of 0.2 are 2.8, not 2.8000000000000003.
        assert_eq!(pocket_depth(2.5, LAYER), 2.8);
        assert_eq!(pocket_depth(2.4, LAYER), 2.8);
        assert_eq!(pocket_depth(4.7, LAYER), 5.0);
        assert_eq!(pocket_depth(2.4, 0.3), 2.7);
        for size in Size::ALL {
            let p = nut_pocket(size, Nut::Iso4032, NutEntry::Face, LAYER).unwrap();
            assert_eq!(p.depth, crate::kit::snap_up(p.depth, LAYER), "{size:?}");
        }
        // A layer that is not a positive finite number leaves the depth unrounded.
        for layer in [0.0, -0.2, f64::NAN, f64::INFINITY] {
            assert!(near(pocket_depth(2.4, layer), 2.7, 1e-9), "{layer}");
        }
    }

    #[test]
    fn every_nut_pocket_is_larger_than_its_nut() {
        let mut pockets = 0;
        for nut in Nut::ALL {
            for size in Size::ALL {
                let Some(n) = nut.dims(size) else {
                    assert!(nut == Nut::Din557 && size.diameter() < 5.0, "{nut:?} {size:?}");
                    continue;
                };
                let corners = if nut.is_square() { n.across_flats * 2f64.sqrt() } else { hex_corners(n.across_flats) };
                for entry in [NutEntry::Face, NutEntry::Slot] {
                    let p = nut_pocket(size, nut, entry, LAYER).unwrap();
                    assert!(p.across_flats > n.across_flats && p.across_corners > corners && p.depth > n.height, "{nut:?} {size:?} {entry:?}: {p:?}");
                    // Whole layers.
                    assert!(near((p.depth / LAYER).round() * LAYER, p.depth, 1e-9), "{nut:?} {size:?}: {p:?}");
                    pockets += 1;
                }
            }
        }
        // Four standards at six sizes and DIN 557 at two, each pressed in or slid in.
        assert_eq!(pockets, 2 * (4 * 6 + 2));
    }

    #[test]
    fn screws_into_plastic_follow_the_rules() {
        // Pilots as printed, factor × d: the fastener notes' table, to its two decimals.
        let rows = [
            (Material::Pla, [1.76, 2.00, 2.40, 2.80, 3.20, 4.00]),
            (Material::Abs, [1.76, 2.00, 2.40, 2.80, 3.20, 4.00]),
            (Material::Petg, [1.65, 1.88, 2.25, 2.63, 3.00, 3.75]),
            (Material::Asa, [1.72, 1.95, 2.34, 2.73, 3.12, 3.90]),
            (Material::Pa, [1.65, 1.88, 2.25, 2.63, 3.00, 3.75]),
            // Filled nylon as the glass-filled rows: 0.80 d.
            (Material::PaFilled, [1.76, 2.00, 2.40, 2.80, 3.20, 4.00]),
        ];
        assert_eq!(rows.len(), Material::ALL.len());
        for (material, pilots) in rows {
            for (d, pilot) in PT_SIZES.into_iter().zip(pilots) {
                assert!(near(pt_hole(d, material, 0.0).unwrap().pilot, pilot, 0.006), "{material:?} {d}");
            }
        }
        // Boss 2 d, engagement 2 d, entry relief 1.05 d, and the hole 0.5 d past the tip, at least
        // 1 mm: PT 2.2 and 5.0.
        let small = pt_hole(2.2, Material::Pla, HOLE_COMP).unwrap();
        assert!(near(small.pilot, 1.76 + 0.2, 1e-9) && near(small.boss, 4.4, 1e-9) && near(small.engagement, 4.4, 1e-9));
        assert!(near(small.entry_relief, 2.31, 1e-9) && near(small.extra_depth, 1.1, 1e-9));
        let large = pt_hole(5.0, Material::Asa, HOLE_COMP).unwrap();
        assert!(near(large.pilot, 3.9 + 0.2, 1e-9) && near(large.boss, 10.0, 1e-9) && near(large.entry_relief, 5.25, 1e-9) && near(large.extra_depth, 2.5, 1e-9));
        assert!(near(pt_hole(1.6, Material::Pla, 0.0).unwrap().extra_depth, 1.0, 1e-9));
        // Machine screws at 0.7 engagement, as printed: the notes' 1.70 to 5.24.
        for (size, hole) in Size::ALL.into_iter().zip([1.70, 2.16, 2.62, 3.47, 4.39, 5.24]) {
            assert!(near(machine_screw_hole(size, ENGAGEMENT).unwrap(), hole, 0.005), "{size:?}");
            assert!(near(machine_screw_cad_hole(size, ENGAGEMENT, HOLE_COMP).unwrap(), hole + 0.2, 0.005), "{size:?}");
        }
        // Less engagement, a larger hole. Carried on to whole engagement, the line through the
        // range's ends reaches the thread's minor diameter, M3's 2.459.
        let (least, most) = ENGAGEMENT_RANGE;
        let hole = |e: f64| machine_screw_hole(Size::M3, e).unwrap();
        assert!(hole(least) > hole(ENGAGEMENT) && hole(most) < hole(ENGAGEMENT));
        assert!(near(hole(most) + (hole(most) - hole(least)) / (most - least) * (1.0 - most), 2.459, 0.001));
    }

    #[test]
    fn printed_threads_are_coarse_with_their_tap_drills() {
        // Coarse pitches, and the tap drills: SolidCraft's (Yamawa's) for M6 to M10, ISO 2306's
        // 10.2 for M12; each the diameter less the pitch, to the drills' 0.1 mm steps.
        let rows = [("M6", 6.0, 1.0, 5.0), ("M8", 8.0, 1.25, 6.8), ("M10", 10.0, 1.5, 8.5), ("M12", 12.0, 1.75, 10.2)];
        assert_eq!(PRINTED_THREADS.map(|t| (t.name, t.d, t.pitch, t.drill)), rows);
        for t in PRINTED_THREADS {
            assert!(near(t.drill, t.d - t.pitch, 0.05 + 1e-9), "{}", t.name);
        }
        // The smallest is the screws' M6, coarse.
        let m6 = PRINTED_THREADS[0];
        assert_eq!((m6.name, m6.d, m6.pitch), (Size::M6.name(), Size::M6.diameter(), Size::M6.pitch()));
    }

    #[test]
    fn washers_are_the_standards() {
        // fasteners.eu's tables, d1 min × d2 max: ISO 7089 M2 2.2 × 5, M4 4.3 × 9, M6 6.4 × 12;
        // DIN 9021 (ISO 7093-1) M4 4.3 × 12, M5 5.3 × 15.
        let find = |thread: Size, standard: &str| WASHERS.iter().find(|w| w.thread == thread && w.standard == standard).map(|w| (w.inner, w.outer));
        assert_eq!(find(Size::M2, "ISO 7089"), Some((2.2, 5.0)));
        assert_eq!(find(Size::M4, "ISO 7089"), Some((4.3, 9.0)));
        assert_eq!(find(Size::M6, "ISO 7089"), Some((6.4, 12.0)));
        assert_eq!(find(Size::M4, "ISO 7093"), Some((4.3, 12.0)));
        assert_eq!(find(Size::M5, "ISO 7093"), Some((5.3, 15.0)));
        for w in WASHERS {
            // A washer's hole is ISO 273's fine clearance hole for its screw.
            assert_eq!(w.inner, w.thread.clearance(Clearance::Fine), "{w:?}");
            assert!(w.outer > w.inner + 2.0, "{w:?}");
        }
        // Smallest first for each size.
        for pair in WASHERS.windows(2) {
            assert!(pair[0].thread != pair[1].thread || pair[0].outer < pair[1].outer, "{pair:?}");
        }
    }

    #[test]
    fn holes_for_screws_into_plastic_refuse_what_the_rules_dont_cover() {
        // An engagement outside 0.5 to 0.85.
        for e in [0.0, 0.49, 0.86, 1.0, f64::NAN] {
            assert_eq!(machine_screw_hole(Size::M3, e), None, "{e}");
            assert_eq!(machine_screw_cad_hole(Size::M3, e, HOLE_COMP), None, "{e}");
        }
        let (least, most) = ENGAGEMENT_RANGE;
        assert!(machine_screw_hole(Size::M3, least).is_some() && machine_screw_hole(Size::M3, most).is_some());
        // A screw diameter that is not a positive number.
        for d in [0.0, -3.0, f64::NAN, f64::INFINITY] {
            assert_eq!(pt_hole(d, Material::Pla, HOLE_COMP), None, "{d}");
        }
    }

    #[test]
    fn materials_by_name() {
        for (name, material) in [
            ("PLA", Material::Pla),
            ("pla", Material::Pla),
            (" PETG ", Material::Petg),
            ("PET-G", Material::Petg),
            ("abs", Material::Abs),
            ("Asa", Material::Asa),
            ("PA", Material::Pa),
            ("nylon", Material::Pa),
            ("PA6", Material::Pa),
            ("PA 12", Material::Pa),
            ("Nylon 6.6", Material::Pa),
            ("PA-CF", Material::PaFilled),
            ("pa-gf", Material::PaFilled),
            ("PA6-CF", Material::PaFilled),
            ("PA12-GF30", Material::PaFilled),
            ("Nylon-CF", Material::PaFilled),
            ("PA CF15", Material::PaFilled),
        ] {
            assert_eq!(Material::from_name(name), Some(material), "{name}");
        }
        for name in ["", "TPU", "PC", "PETG-CF", "PLA-CF", "PLA+", "PAHT-CF", "PA-XF", "PA-CF-X", "paper"] {
            assert_eq!(Material::from_name(name), None, "{name}");
        }
        // A filled nylon's pilot is the glass-filled rows' 0.80 d, not unfilled nylon's 0.75 d.
        assert_eq!((Material::PaFilled.pilot_factor(), Material::Pa.pilot_factor()), (0.80, 0.75));
    }
}
