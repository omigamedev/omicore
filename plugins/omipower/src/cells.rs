//! The contacts that hold cells, and the spring check, which makes sure a holder's compliant
//! contact covers the cells' length spread (plan, section 6.2: travel ≥ L_max − L_min + preload).
//! The cells are omicore's table ([`omicore::battery`]), each with its largest and smallest
//! envelope: pockets are sized from a cell's **largest** envelope, and the springs from the spread
//! between its longest and shortest. A value chosen where no source gave one is marked
//! `// proposal`.

pub use omicore::battery::{cell, custom, Cell, Chemistry, Form, CELLS};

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
}
