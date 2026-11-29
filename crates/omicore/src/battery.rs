//! Cells and packs (the plan's standard interfaces, section 4.3): each cell's largest and smallest
//! envelope, and the largest size of the packs and electronics a tray or a box holds, mm. OmiPower's
//! battery holders and trays are drawn from them, and its springs checked against them. Pure data,
//! no host calls.
//!
//! Pockets are sized from a cell's **largest** envelope, and the springs from the spread between
//! its longest and shortest. Racing rules hold a 2S hard case to 139 × 47 × 25.1, so a tray of that
//! size takes every legal pack. Sources are the battery notes
//! (`docs/research/notes/Printable RC vehicle mechanics/battery_electronics.md`: sections 1 for the
//! cells, 2 and 6 for the packs and electronics); a value no page confirmed is marked
//! `// unverified`, and one chosen where none was found `// proposal`.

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

/// What a pack is, for the notes its reply carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackChemistry {
    LiPo,
    NiMh,
    /// Not a battery: an ESC or a receiver.
    Electronics,
}

/// A battery pack, or electronics a tray holds the same way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pack {
    pub key: &'static str,
    pub name: &'static str,
    /// Length, width and height.
    pub size: [f64; 3],
    pub chemistry: PackChemistry,
}

/// The packs and electronics a tray is drawn for, in the form's order (the custom one comes from
/// its fields).
pub const PACKS: [Pack; 6] = [
    // ROAR's limit for a 2S hard case (139 × 47 × 25.1); real packs are 138–139 × 46–47.5 × 25–25.5.
    Pack { key: "2s", name: "2S LiPo, standard hard case", size: [139.0, 47.0, 25.1], chemistry: PackChemistry::LiPo },
    // The largest shorty found: LRP's 97 × 47 × 25.1; Reedy's is 93 × 47 × 24.8.
    Pack { key: "2s-shorty", name: "2S LiPo, shorty", size: [97.0, 47.0, 25.1], chemistry: PackChemistry::LiPo },
    // Gens Ace Redline 2.0: 139 × 47 × 18.5.
    Pack { key: "2s-low", name: "2S LiPo, low profile", size: [139.0, 47.0, 18.5], chemistry: PackChemistry::LiPo },
    // Six sub-C cells: 130–140 × 45–48 × 23–25; the largest.
    Pack { key: "nimh", name: "NiMH 6-cell stick", size: [140.0, 48.0, 25.0], chemistry: PackChemistry::NiMh },
    // Hobbywing QuicRun WP 1060: 36.5 × 32.0 × 18.0 (AMain: 35.5 × 32.18 × 18).
    Pack { key: "esc", name: "ESC (QuicRun 1060 class)", size: [36.5, 32.2, 18.0], chemistry: PackChemistry::Electronics },
    // FlySky FS-GR3E: 35 × 22 × 12, or 37.6 × 22.3 × 13 in other listings.
    Pack { key: "receiver", name: "Receiver (3-channel)", size: [37.6, 22.3, 13.0], chemistry: PackChemistry::Electronics },
];

pub fn pack(key: &str) -> Option<Pack> {
    PACKS.iter().find(|p| p.key == key).copied()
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
    fn cells_are_their_datasheets() {
        // The battery notes, section 1: the largest envelope, the shortest cell and the button.
        // Energizer's E91 (AA) and E92 (AAA), the LR14 sheet (C), Samsung's 25R with a
        // distributor's envelope (18650 flat top), Molicel's P42A (21700) and Panasonic's CR2032.
        for (key, diameter, length, length_min, button) in [
            ("aa", 14.5, 50.5, 49.5, Some((5.5, 1.0))),
            ("aaa", 10.5, 44.5, 43.3, Some((3.8, 0.8))),
            ("c", 26.2, 50.0, 48.5, Some((7.5, 1.5))),
            ("18650-flat", 18.4, 65.0, 64.7, None),
            ("21700", 21.7, 70.2, 69.85, None),
        ] {
            let c = cell(key).unwrap();
            assert_eq!((c.form, c.diameter, c.length, c.length_min, c.button), (Form::Cylinder, diameter, length, length_min, button), "{key}");
        }
        // Energizer's 522: 26.5 × 17.5 × 48.5 at most, 46.5 at least.
        let nine = cell("9v").unwrap();
        assert_eq!((nine.form, nine.diameter, nine.depth, nine.length, nine.length_min, nine.volts), (Form::NineVolt, 26.5, 17.5, 48.5, 46.5, 9.0));
        let coin = cell("cr2032").unwrap();
        assert_eq!((coin.form, coin.diameter, coin.length, coin.chemistry), (Form::Coin, 20.0, 3.2, Chemistry::Lithium));
        // Lithium-ion cells are 3.6 to 3.7 V; alkaline and NiMH 1.5 at most.
        for c in CELLS {
            match c.chemistry {
                Chemistry::LithiumIon => assert!((3.6..=3.7).contains(&c.volts), "{}", c.key),
                Chemistry::Alkaline => assert!(c.volts == 1.5 || c.form == Form::NineVolt, "{}", c.key),
                Chemistry::Lithium => assert_eq!(c.volts, 3.0, "{}", c.key),
            }
        }
        assert_eq!(cell("16340").unwrap().tag(), "16340");
        assert_eq!(custom(14.5, 50.5, 49.5).spread(), 1.0);
    }

    #[test]
    fn default_plates_follow_the_cell() {
        assert_eq!(cell("aa").unwrap().plate(), 10.0);
        assert_eq!(cell("aaa").unwrap().plate(), 7.5);
        assert_eq!(cell("d").unwrap().plate(), 20.0);
        assert_eq!(cell("18650-flat").unwrap().plate(), 13.0);
    }

    #[test]
    fn packs_are_the_rules_and_the_listings() {
        assert_eq!(pack("2s").unwrap().size, [139.0, 47.0, 25.1]);
        assert_eq!(pack("2s-low").unwrap().size[2], 18.5);
        // A shorty is a shorter standard pack; a low profile a lower one.
        assert!(pack("2s-shorty").unwrap().size[0] < pack("2s").unwrap().size[0]);
        for p in PACKS {
            assert!(p.size.iter().all(|&s| s > 0.0) && p.size[0] >= p.size[1] && p.size[1] >= p.size[2], "{}", p.key);
        }
        // The battery notes, sections 2 and 6: LRP's shorty, the largest NiMH stick (Onyx's), the
        // QuicRun 1060's 36.5 long with AMain's 32.18 wide, the largest receiver listing.
        for (key, size, chemistry) in [
            ("2s-shorty", [97.0, 47.0, 25.1], PackChemistry::LiPo),
            ("nimh", [140.0, 48.0, 25.0], PackChemistry::NiMh),
            ("esc", [36.5, 32.2, 18.0], PackChemistry::Electronics),
            ("receiver", [37.6, 22.3, 13.0], PackChemistry::Electronics),
        ] {
            let p = pack(key).unwrap();
            assert_eq!((p.size, p.chemistry), (size, chemistry), "{key}");
        }
    }
}
