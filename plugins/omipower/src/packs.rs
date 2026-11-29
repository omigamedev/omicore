//! Battery packs and electronics a tray or a box holds: their largest size, mm. From the battery
//! notes (`docs/research/notes/Printable RC vehicle mechanics/battery_electronics.md`, sections 2
//! and 6): racing rules hold a 2S hard case to 139 × 47 × 25.1, so a tray of that size takes every
//! legal pack.

/// What a pack is, for the notes its reply carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chemistry {
    LiPo,
    NiMh,
    /// Not a battery: an ESC or a receiver.
    Electronics,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pack {
    pub key: &'static str,
    pub name: &'static str,
    /// Length, width and height.
    pub size: [f64; 3],
    pub chemistry: Chemistry,
}

pub const PACKS: [Pack; 6] = [
    // ROAR's limit for a 2S hard case (139 × 47 × 25.1); real packs are 138–139 × 46–47.5 × 25–25.5.
    Pack { key: "2s", name: "2S LiPo, standard hard case", size: [139.0, 47.0, 25.1], chemistry: Chemistry::LiPo },
    // The largest shorty found: LRP's 97 × 47 × 25.1; Reedy's is 93 × 47 × 24.8.
    Pack { key: "2s-shorty", name: "2S LiPo, shorty", size: [97.0, 47.0, 25.1], chemistry: Chemistry::LiPo },
    // Gens Ace Redline 2.0: 139 × 47 × 18.5.
    Pack { key: "2s-low", name: "2S LiPo, low profile", size: [139.0, 47.0, 18.5], chemistry: Chemistry::LiPo },
    // Six sub-C cells: 130–140 × 45–48 × 23–25; the largest.
    Pack { key: "nimh", name: "NiMH 6-cell stick", size: [140.0, 48.0, 25.0], chemistry: Chemistry::NiMh },
    // Hobbywing QuicRun WP 1060: 36.5 × 32.0 × 18.0 (AMain: 35.5 × 32.18 × 18).
    Pack { key: "esc", name: "ESC (QuicRun 1060 class)", size: [36.5, 32.2, 18.0], chemistry: Chemistry::Electronics },
    // FlySky FS-GR3E: 35 × 22 × 12, or 37.6 × 22.3 × 13 in other listings.
    Pack { key: "receiver", name: "Receiver (3-channel)", size: [37.6, 22.3, 13.0], chemistry: Chemistry::Electronics },
];

pub fn pack(key: &str) -> Option<Pack> {
    PACKS.iter().find(|p| p.key == key).copied()
}

/// What a LiPo's reply says (HobbyKing's battery safety guidelines; the battery notes, section 5).
pub const LIPO_NOTES: [&str; 3] = [
    "store LiPo packs at 3.80 V a cell (± 0.05 V), never full or flat",
    "charge to 4.20 V a cell at most (4.35 V for HV packs)",
    "charge and store them in a non-conductive, fireproof container or bag",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_are_the_rules_and_the_listings() {
        assert_eq!(pack("2s").unwrap().size, [139.0, 47.0, 25.1]);
        assert_eq!(pack("2s-low").unwrap().size[2], 18.5);
        // A shorty is a shorter standard pack; a low profile a lower one.
        assert!(pack("2s-shorty").unwrap().size[0] < pack("2s").unwrap().size[0]);
        for p in PACKS {
            assert!(p.size.iter().all(|&s| s > 0.0) && p.size[0] >= p.size[1] && p.size[1] >= p.size[2], "{}", p.key);
        }
    }
}
