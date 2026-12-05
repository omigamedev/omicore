//! Battery packs and electronics a tray or a box holds, and what a LiPo's reply says. The packs are
//! omicore's table ([`omicore::battery`]), at their largest size, mm: racing rules hold a 2S hard
//! case to 139 × 47 × 25.1, so a tray of that size takes every legal pack.

pub use omicore::battery::{pack, Pack, PackChemistry as Chemistry, PACKS};

/// What a LiPo's reply says (HobbyKing's battery safety guidelines; the battery notes, section 5).
pub const LIPO_NOTES: [&str; 3] = [
    "store LiPo packs at 3.80 V a cell (± 0.05 V), never full or flat",
    "charge to 4.20 V a cell at most (4.35 V for HV packs)",
    "charge and store them in a non-conductive, fireproof container or bag",
];
