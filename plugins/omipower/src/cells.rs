//! Cells and the contacts that hold them: each cell's largest and smallest envelope, and the spring
//! check, which makes sure a holder's compliant contact covers the cells' length spread (plan,
//! section 6.2: travel ≥ L_max − L_min + preload).
//!
//! Pockets are sized from a cell's **largest** envelope, and the springs from the spread between
//! its longest and shortest. Sources are the battery notes
//! (`docs/research/notes/Printable RC vehicle mechanics/battery_electronics.md`, section 1); a
//! value no page confirmed is marked `// unverified`, and one chosen where none was found
//! `// proposal`.

/// How a cell is shaped, which sets the holder drawn round it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// A cylinder with its terminals at its ends: AA to 21700. Held lying along X.
    Cylinder,
    /// A 9V block: its terminals, two snaps, on one end. Held lying on its wide face.
    NineVolt,
    /// A coin cell, held lying flat, stacked in series.
    Coin,
}

/// What a cell is made of: whether a printed spring suits it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chemistry {
    /// Alkaline or NiMH, 1.2 to 1.5 V a cell.
    Alkaline,
    /// Lithium-ion, 3.6 to 3.7 V a cell.
    LithiumIon,
    /// Primary lithium (CR123A, CR2032), 3 V a cell.
    Lithium,
}

/// A cell: its envelope in mm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub key: &'static str,
    /// What it is called: `AA`.
    pub name: &'static str,
    pub form: Form,
    /// The largest diameter; a 9V's width (its wide face).
    pub diameter: f64,
    /// The largest length, button included; a 9V's height to its snaps; a coin's thickness.
    pub length: f64,
    /// The smallest length.
    pub length_min: f64,
    /// A 9V's thickness; 0 for the others.
    pub depth: f64,
    /// The positive button, (largest diameter, smallest height); none for a flat top.
    pub button: Option<(f64, f64)>,
    pub chemistry: Chemistry,
    /// Nominal volts.
    pub volts: f64,
}

#[allow(clippy::too_many_arguments)]
const fn cylinder(key: &'static str, name: &'static str, diameter: f64, length: f64, length_min: f64, button: Option<(f64, f64)>, chemistry: Chemistry, volts: f64) -> Cell {
    Cell { key, name, form: Form::Cylinder, diameter, length, length_min, depth: 0.0, button, chemistry, volts }
}

/// The cells a holder is drawn for, in the form's order (the custom cell is made from its fields).
pub const CELLS: [Cell; 13] = [
    // Energizer E91: Ø14.50 max, 50.50 max / 49.50 min, button Ø5.50 max, 1.00 min high.
    cylinder("aa", "AA", 14.5, 50.5, 49.5, Some((5.5, 1.0)), Chemistry::Alkaline, 1.5),
    // Energizer E92: Ø10.50 max, 44.50 max / 43.30 min; button as NopSCADlib's AAA, Ø3.8 × 0.8.
    cylinder("aaa", "AAA", 10.5, 44.5, 43.3, Some((3.8, 0.8)), Chemistry::Alkaline, 1.5),
    // LR14 datasheet (search summary): Ø26.2 max, 50.0 max / 48.5 min; button NopSCADlib's.
    cylinder("c", "C", 26.2, 50.0, 48.5, Some((7.5, 1.5)), Chemistry::Alkaline, 1.5),
    // Panasonic LR20XW (search summary): Ø34.2 × 61.5; button NopSCADlib's.
    cylinder("d", "D", 34.2, 61.5, 59.5, Some((8.2, 2.4)), Chemistry::Alkaline, 1.5), // unverified: the 59.5 minimum is IEC 60086-2's, not read
    // Energizer 522: 26.50 × 17.50 × 48.50 max, 46.50 min; snaps 12.45 to 12.95 apart.
    Cell { key: "9v", name: "9V", form: Form::NineVolt, diameter: 26.5, length: 48.5, length_min: 46.5, depth: 17.5, button: None, chemistry: Chemistry::Alkaline, volts: 9.0 },
    // 14 × 50 nominal, AA-sized: the AA envelope, flat or button top, unprotected.
    cylinder("14500", "14500", 14.5, 50.5, 49.0, None, Chemistry::LithiumIon, 3.7), // unverified: no datasheet tolerances were found
    // CR123A Ø17 × 34.5; 16340 16 × 34, NopSCADlib's 35.2 long with a Ø6 × 1.0 button.
    cylinder("16340", "16340 / CR123A", 17.0, 35.2, 34.0, Some((6.0, 1.0)), Chemistry::LithiumIon, 3.7), // unverified: no tolerances were found
    // Samsung INR18650-25R: Ø18.33 ± 0.07, 64.85 ± 0.15; a distributor's envelope 18.40 × 65.00.
    cylinder("18650-flat", "18650 flat top", 18.4, 65.0, 64.7, None, Chemistry::LithiumIon, 3.6),
    // Unprotected button tops are about 67 long; NopSCADlib's button Ø5 × 1.
    cylinder("18650-button", "18650 button top", 18.4, 67.5, 66.5, Some((5.0, 1.0)), Chemistry::LithiumIon, 3.6), // unverified: 67 typical, no tolerance found
    // Protected button tops: 69 typical, 70 to 71 measured; a circuit may widen the cell instead.
    cylinder("18650-protected", "18650 protected", 18.6, 71.0, 69.0, Some((5.0, 1.0)), Chemistry::LithiumIon, 3.6), // unverified: the diameter
    // One slot for any 18650, flat top to protected: the spread a printed spring cannot cover.
    cylinder("18650-any", "18650, any (flat to protected)", 18.6, 71.0, 64.7, None, Chemistry::LithiumIon, 3.6),
    // Molicel INR-21700-P42A: Ø21.7 max, 70.2 max; others give 70.00 ± 0.15.
    cylinder("21700", "21700", 21.7, 70.2, 69.85, None, Chemistry::LithiumIon, 3.6),
    // Panasonic CR2032: Ø20.0 max, 3.2 max.
    Cell { key: "cr2032", name: "CR2032", form: Form::Coin, diameter: 20.0, length: 3.2, length_min: 3.0, depth: 0.0, button: None, chemistry: Chemistry::Lithium, volts: 3.0 }, // unverified: the 3.0 minimum
];

pub fn cell(key: &str) -> Option<Cell> {
    CELLS.iter().find(|c| c.key == key).copied()
}

/// A custom cylinder: its largest diameter and length and its smallest length.
pub fn custom(diameter: f64, length: f64, length_min: f64) -> Cell {
    cylinder("custom", "custom cell", diameter, length, length_min, None, Chemistry::Alkaline, 1.5)
}

impl Cell {
    /// Its name in a part's name: `18650`, `CR2032`, `16340`.
    pub fn tag(&self) -> &'static str {
        self.name.split([' ', ',']).next().unwrap_or(self.name)
    }

    /// How much longer the longest cell is than the shortest.
    pub fn spread(&self) -> f64 {
        self.length - self.length_min
    }

    /// The contact plate's default width and height (mm) for this cell, when the form leaves them
    /// at 0: 0.7 × its diameter in half millimetres, 6 to 20. An AA's is 10, as the visual plan's
    /// default plate is; Keystone's AA plates are 9.2 to 10.4. // proposal
    pub fn plate(&self) -> f64 {
        ((0.7 * self.diameter * 2.0).round() / 2.0).clamp(6.0, 20.0)
    }
}

/// How hard a contact still presses the shortest cell: what the spring is compressed beyond
/// touching it, mm. // proposal: no source gave one
pub const PRELOAD: f64 = 0.5;

/// The most a printed flexure flexes: 1 to 2 mm, as the flexing holder of Thingiverse 456900 does
/// (the battery notes, section 3).
pub const FLEXURE_TRAVEL: (f64, f64) = (0.5, 2.0);

/// The compliant contact at a cell's end: what takes up its length spread.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Contact {
    /// A spring printed with the holder: a zig-zag flexure pushing a plate, flexing `travel` mm.
    Flexure { travel: f64 },
    /// A bought coil spring on its plate: outside diameter, free and solid length.
    Spring { od: f64, free: f64, solid: f64 },
    /// A bought leaf contact: how far it stands out from its plate, and how far it may be pressed.
    Leaf { free: f64, travel: f64 },
}

impl Contact {
    /// How far the contact can be pressed.
    pub fn travel(&self) -> f64 {
        match *self {
            Contact::Flexure { travel } | Contact::Leaf { travel, .. } => travel,
            Contact::Spring { free, solid, .. } => free - solid,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Contact::Flexure { .. } => "printed flexure",
            Contact::Spring { .. } => "coil spring",
            Contact::Leaf { .. } => "leaf spring",
        }
    }
}

/// The spring check of one row of cells: what its compliant contact must take up, and how it is
/// set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Travel {
    /// The cells' length spread in the row: cells in line add theirs up.
    pub spread: f64,
    /// What the contact must travel: the spread + [`PRELOAD`].
    pub needed: f64,
    /// What it can travel.
    pub travel: f64,
    /// The travel left over, shared out before the shortest cells and after the longest.
    pub slack: f64,
    /// How far the contact is pressed by the shortest cells, and by the longest.
    pub pressed: (f64, f64),
}

/// Checks the travel of a contact pressing `in_line` cells end to end: it must cover their whole
/// length spread and still press the shortest by [`PRELOAD`]. Its slack is shared out evenly, so
/// the shortest cells are pressed by the preload and half the slack, and the longest leave half the
/// slack in hand. Refused when the contact travels less than that, with what it lacks.
pub fn check(cell: &Cell, in_line: u32, travel: f64) -> Result<Travel, String> {
    let spread = f64::from(in_line.max(1)) * cell.spread();
    let needed = spread + PRELOAD;
    if travel + 1e-9 < needed {
        let cells = if in_line > 1 { format!("{in_line} {} cells in line", cell.tag()) } else { format!("{} cells", cell.tag()) };
        return Err(format!(
            "travels {travel:.2} mm, but {cells} vary {spread:.2} mm in length, and it must press {PRELOAD} mm more: {needed:.2} mm in all"
        ));
    }
    let slack = (travel - needed).max(0.0);
    let short = PRELOAD + slack / 2.0;
    Ok(Travel { spread, needed, travel, slack, pressed: (short, short + spread) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cells_spreads_are_the_plans() {
        // The plan, section 6.2: 1.0 mm for AA, 1.2 for AAA and 1.5 for C.
        for (key, spread) in [("aa", 1.0), ("aaa", 1.2), ("c", 1.5)] {
            assert!((cell(key).unwrap().spread() - spread).abs() < 1e-9, "{key}");
        }
        // An 18650 slot for flat to protected cells needs 5 to 6 mm (the plan says), ours 6.3.
        let any = cell("18650-any").unwrap();
        assert!(any.spread() > 5.0 && any.spread() < 6.5);
        // Pockets are sized from the largest envelope: AA Ø14.5 × 50.5.
        let aa = cell("aa").unwrap();
        assert_eq!((aa.diameter, aa.length), (14.5, 50.5));
        // Every cell's envelope is a range; the 9V has its thickness.
        for c in CELLS {
            assert!(c.length >= c.length_min && c.length_min > 0.0 && c.diameter > 0.0, "{}", c.key);
            assert_eq!(c.depth > 0.0, c.form == Form::NineVolt, "{}", c.key);
        }
        let keys: Vec<&str> = CELLS.iter().map(|c| c.key).collect();
        assert_eq!(keys.len(), 13);
        assert!(keys.windows(2).all(|w| w[0] != w[1]));
    }

    #[test]
    fn a_spring_must_cover_the_spread_and_keep_pressing() {
        let aa = cell("aa").unwrap();
        // 1.0 of spread and 0.5 of preload: 1.5 is just enough, 1.4 is not.
        let t = check(&aa, 1, 1.5).unwrap();
        assert_eq!((t.spread, t.needed, t.slack), (1.0, 1.5, 0.0));
        assert_eq!(t.pressed, (0.5, 1.5));
        assert!(check(&aa, 1, 1.4).is_err());
        // Two AA in line add their spreads: 2.0 + 0.5.
        assert!(check(&aa, 2, 2.4).is_err());
        let t = check(&aa, 2, 3.5).unwrap();
        assert_eq!((t.needed, t.slack, t.pressed), (2.5, 1.0, (1.0, 3.0)));
        // A printed flexure (2 mm at most) cannot take 18650s from flat to protected; a coil
        // spring 12 long and 2 solid can.
        let any = cell("18650-any").unwrap();
        let why = check(&any, 1, FLEXURE_TRAVEL.1).unwrap_err();
        assert!(why.contains("18650 cells vary 6.30 mm in length") && why.contains("6.80 mm in all"), "{why}");
        assert_eq!(cell("16340").unwrap().tag(), "16340");
        let spring = Contact::Spring { od: 9.0, free: 12.0, solid: 2.0 };
        assert_eq!(spring.travel(), 10.0);
        assert!(check(&any, 1, spring.travel()).is_ok());
        // The visual plan's default spring, 7 free and 2 solid, covers an AA.
        assert!(check(&aa, 1, Contact::Spring { od: 7.0, free: 7.0, solid: 2.0 }.travel()).is_ok());
    }

    #[test]
    fn default_plates_follow_the_cell() {
        assert_eq!(cell("aa").unwrap().plate(), 10.0);
        assert_eq!(cell("aaa").unwrap().plate(), 7.5);
        assert_eq!(cell("d").unwrap().plate(), 20.0);
        assert_eq!(cell("18650-flat").unwrap().plate(), 13.0);
    }
}
