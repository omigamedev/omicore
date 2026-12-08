//! O-ring glands, apart from SolidCraft: the groove that makes a ring of a given inside diameter and
//! cord seal a bore round a plug (a piston gland: the ring in a groove round the plug, sealing on the
//! bore) or a shaft through a hole (a rod gland: the ring in a groove in the hole, sealing on the
//! shaft), and the squeeze, stretch and fill it gives, or why the ring cannot seal there and which
//! ring would.
//!
//! The rules are the O-ring makers' (Parker's O-Ring Handbook ORD 5700, sections III to V; ERIKS'
//! technical handbook; ISO 3601-2 gives alike ranges):
//!
//! - **Squeeze**, the share of the cord the gland presses flat: 15 to 30 % for a static radial seal
//!   (aimed at 22 %), 10 to 20 % for a dynamic, reciprocating one (aimed at 15 %), whose ring must
//!   slide without wearing or twisting.
//! - **Stretch**: a ring is stretched onto what it seals round by at most 5 % of its inside
//!   diameter (Parker: 2 % is best, 5 % the most), or pressed round by at most 3 % where it is the
//!   larger, so that it neither thins and loosens nor buckles.
//! - A stretched ring's cord thins: its section keeps its area, so the cord is w / √(1 + stretch).
//!   Parker sizes the squeeze on this thinner cord past 2 to 3 % of stretch; here it always is.
//! - **Fill**, the ring's section over the groove's: at most 85 %, so that the ring can swell in the
//!   oil and grow warm without filling the groove; the groove is drawn for 75 % in its rectangle,
//!   and its 45° roof (so that it prints without support) leaves the ring more room still.
//! - **Lead-in**: an edge the ring slides over on assembly is chamfered 15 to 20° (Parker) so that
//!   it does not cut the ring: the printed parts' mouths have 45° chamfers, and the reply asks for
//!   the pipe's and the rod's cut ends to be chamfered.
//!
//! Pure math, tested natively.

/// What a gland does: holds still (a cap in its pipe) or slides (a shaft through its seal).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    Static,
    Dynamic,
}

impl Motion {
    /// The squeeze it allows, least and most, and the one a groove is drawn for.
    pub fn squeeze(self) -> (f64, f64, f64) {
        match self {
            Motion::Static => (0.15, 0.30, 0.22),
            Motion::Dynamic => (0.10, 0.20, 0.15),
        }
    }
}

/// The most a ring is stretched onto what it seals round, and the most it is pressed round.
pub const MAX_STRETCH: f64 = 0.05;
pub const MAX_PRESSED: f64 = 0.03;
/// The most of its groove a ring may fill, and what a groove's rectangle is drawn for.
pub const MAX_FILL: f64 = 0.85;
pub const FILL: f64 = 0.75;

/// The common cords: metric 1, 1.5, 2, 2.5, 3 and AS568's 1.78 (-0xx) and 2.62 (-1xx).
pub const CORDS: [f64; 7] = [1.0, 1.5, 1.78, 2.0, 2.5, 2.62, 3.0];

/// An O-ring: its inside diameter and its cord (cross-section), in mm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    pub id: f64,
    pub cord: f64,
}

impl Ring {
    /// As a shop lists it, inside × cord: "11 × 1.5".
    pub fn name(&self) -> String {
        format!("{} × {}", tidy(self.id), tidy(self.cord))
    }
}

fn tidy(x: f64) -> String {
    format!("{}", (x * 100.0).round() / 100.0)
}

/// A gland worked out: the ring, how far it is stretched (negative: pressed round), the squeeze
/// and fill it has, and the groove: `seat`, the diameter of the groove's bottom (round a plug) or
/// of its outside (in a hole), its radial `depth` and its `width` along the axis, before the
/// printer's compensation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gland {
    pub ring: Ring,
    pub motion: Motion,
    pub stretch: f64,
    pub squeeze: f64,
    pub fill: f64,
    pub seat: f64,
    pub depth: f64,
    pub width: f64,
}

impl Gland {
    /// The cord as fitted, thinned by the stretch.
    pub fn cord(&self) -> f64 {
        self.ring.cord / (1.0 + self.stretch).sqrt()
    }

    /// The fill of a groove drawn `width` wide with a 45° roof across its depth: the ring's section
    /// over the rectangle and the roof's triangle.
    pub fn fill_drawn(&self, width: f64) -> f64 {
        let w = self.cord();
        std::f64::consts::PI * w * w / 4.0 / (width * self.depth + self.depth * self.depth / 2.0)
    }
}

/// Why a ring cannot seal, and the inside diameters a ring of the same cord would need.
#[derive(Clone, Debug, PartialEq)]
pub struct Unfit {
    pub why: String,
    pub ids: (f64, f64),
}

impl Unfit {
    /// The ring of this cord that would seal, and the range: its inside diameter the half millimetre
    /// (as metric rings are sold) nearest the middle of the range when one lies in it, else the
    /// middle to a tenth.
    pub fn suggest(&self, cord: f64) -> String {
        let middle = (self.ids.0 + self.ids.1) / 2.0;
        let half = (middle * 2.0).round() / 2.0;
        let stock = [half, half - 0.5, half + 0.5].into_iter().filter(|h| (self.ids.0 - 1e-9..=self.ids.1 + 1e-9).contains(h)).min_by(|a, b| (a - middle).abs().total_cmp(&(b - middle).abs()));
        let mid = stock.unwrap_or((middle * 10.0).round() / 10.0);
        format!("{}: a {} ring (inside {} to {} mm) would", self.why, Ring { id: mid, cord }.name(), tidy(self.ids.0), tidy(self.ids.1))
    }
}

/// The groove's width for a `fill` of its rectangle, at least the cord and a tenth.
fn width_for(w: f64, depth: f64) -> f64 {
    (std::f64::consts::PI * w * w / (4.0 * FILL * depth)).max(1.1 * w)
}

/// A piston gland: `ring` in a groove round a plug, sealing on a `bore`. The groove's bottom is
/// drawn where it squeezes the ring as aimed, within what its stretch allows.
pub fn piston(ring: Ring, bore: f64, motion: Motion) -> Result<Gland, Unfit> {
    let (least, most, aim) = motion.squeeze();
    // The groove's bottom for the aimed squeeze, on the cord as stretched there; the stretch kept
    // within its limits. A few rounds settle the cord's thinning.
    let mut stretch: f64 = 0.0;
    for _ in 0..6 {
        let w = ring.cord / (1.0 + stretch).sqrt();
        let seat = bore - 2.0 * w * (1.0 - aim);
        stretch = (seat / ring.id - 1.0).clamp(-MAX_PRESSED, MAX_STRETCH);
    }
    let seat = ring.id * (1.0 + stretch);
    let w = ring.cord / (1.0 + stretch).sqrt();
    let depth = (bore - seat) / 2.0;
    let squeeze = 1.0 - depth / w;
    // The inside diameters that would seal: from the groove's bottom for the most squeeze to the
    // one for the least, each within the stretch allowed.
    let ids = |w: f64| {
        let low = (bore - 2.0 * w / (1.0 + MAX_STRETCH).sqrt() * (1.0 - least)) / (1.0 + MAX_STRETCH);
        let high = (bore - 2.0 * w / (1.0 - MAX_PRESSED).sqrt() * (1.0 - most)) / (1.0 - MAX_PRESSED);
        (((low * 10.0).ceil() / 10.0), ((high * 10.0).floor() / 10.0))
    };
    if squeeze < least - 1e-9 || squeeze > most + 1e-9 || depth <= 0.0 {
        let how = if squeeze <= 0.0 {
            "is too small: stretched 5 % onto its groove it does not reach the bore".to_string()
        } else if squeeze < least {
            format!("is too small: stretched 5 % it is squeezed {:.0} %, under {:.0} %", 100.0 * squeeze, 100.0 * least)
        } else {
            format!("is too large: pressed 3 % it is squeezed {:.0} %, over {:.0} %", 100.0 * squeeze, 100.0 * most)
        };
        return Err(Unfit { why: format!("a {} ring in a {} mm bore {how}", ring.name(), tidy(bore)), ids: ids(ring.cord) });
    }
    let width = width_for(w, depth);
    let mut g = Gland { ring, motion, stretch, squeeze, fill: 0.0, seat, depth, width };
    g.fill = g.fill_drawn(width);
    Ok(g)
}

/// A rod gland: `ring` round a `shaft`, in a groove in the hole it passes through. The ring hugs the
/// shaft, stretched onto it (or pressed round it), and the groove's outside is drawn where it
/// squeezes the ring as aimed.
pub fn rod(ring: Ring, shaft: f64, motion: Motion) -> Result<Gland, Unfit> {
    let (_, _, aim) = motion.squeeze();
    let stretch = shaft / ring.id - 1.0;
    let ids = ((shaft / (1.0 + MAX_STRETCH) * 10.0).ceil() / 10.0, (shaft / (1.0 - MAX_PRESSED) * 10.0).floor() / 10.0);
    if stretch > MAX_STRETCH + 1e-9 {
        return Err(Unfit { why: format!("a {} ring on a {} mm shaft is stretched {:.0} %, over 5 %", ring.name(), tidy(shaft), 100.0 * stretch), ids });
    }
    if stretch < -MAX_PRESSED - 1e-9 {
        return Err(Unfit { why: format!("a {} ring is {:.0} % larger than the {} mm shaft, over 3 %: it would buckle round it", ring.name(), -100.0 * stretch, tidy(shaft)), ids });
    }
    let w = ring.cord / (1.0 + stretch).sqrt();
    let depth = w * (1.0 - aim);
    let seat = shaft + 2.0 * depth;
    let width = width_for(w, depth);
    let mut g = Gland { ring, motion, stretch, squeeze: aim, fill: 0.0, seat, depth, width };
    g.fill = g.fill_drawn(width);
    Ok(g)
}

/// The cord a seal takes when none is given: from what it seals (a bore or a shaft, in mm).
pub fn cord_for_bore(bore: f64) -> f64 {
    if bore < 10.0 {
        1.0
    } else if bore < 15.0 {
        1.5
    } else if bore < 22.0 {
        2.0
    } else {
        2.5
    }
}

/// The ring a piston gland in `bore` takes when none is given, of `cord`: the inside diameter that
/// stretches it 2 % onto the groove for the aimed squeeze, to the half millimetre.
pub fn ring_for_bore(bore: f64, cord: f64, motion: Motion) -> Ring {
    let (_, _, aim) = motion.squeeze();
    let w = cord / 1.02f64.sqrt();
    let seat = bore - 2.0 * w * (1.0 - aim);
    Ring { id: (seat / 1.02 * 2.0).round() / 2.0, cord }
}

/// The ring a rod gland on `shaft` takes when none is given: as the shaft, to a tenth.
pub fn ring_for_shaft(shaft: f64, cord: f64) -> Ring {
    Ring { id: (shaft * 10.0).round() / 10.0, cord }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64, t: f64) -> bool {
        (a - b).abs() <= t
    }

    #[test]
    fn a_piston_gland_squeezes_as_aimed_within_its_stretch_and_fill() {
        // An 11 × 1.5 ring in a 13 mm bore: aimed at 22 %, the groove's bottom would be 10.62,
        // which would press the ring round it 3.4 %: held to 3 %, it is squeezed 23.5 %.
        let g = piston(Ring { id: 11.0, cord: 1.5 }, 13.0, Motion::Static).unwrap();
        assert!(near(g.squeeze, 0.235, 0.002) && near(g.stretch, -MAX_PRESSED, 1e-12), "{g:?}");
        // The groove is drawn for 75 % of its rectangle; with the roof the ring fills less.
        assert!(g.fill < FILL && g.width >= 1.1 * g.cord(), "{g:?}");
        // The squeeze is of the cord as fitted: depth = w'(1 − squeeze).
        assert!(near(g.depth, g.cord() * (1.0 - g.squeeze), 1e-9) && near(g.seat + 2.0 * g.depth, 13.0, 1e-9));
        // A ring that fits the groove for the aimed squeeze outright is stretched as it needs.
        let g = piston(Ring { id: 10.5, cord: 1.5 }, 13.0, Motion::Static).unwrap();
        assert!(near(g.squeeze, 0.22, 1e-6) && g.stretch > 0.0 && g.stretch <= MAX_STRETCH, "{g:?}");
    }

    #[test]
    fn a_ring_too_small_or_too_large_for_its_bore_is_refused_with_the_size_that_would_seal() {
        // 9 × 1.5 in a 13 mm bore: stretched 5 % onto 9.45 it stands 0.9 mm proud of a 1.5 cord's
        // 1.46: squeezed far under 15 %.
        let e = piston(Ring { id: 9.0, cord: 1.5 }, 13.0, Motion::Static).unwrap_err();
        assert!(e.why.contains("too small"), "{e:?}");
        // The rings of 1.5 that would: stretched 5 % (the cord 1.5/√1.05) and squeezed 15 %, or
        // pressed 3 % and squeezed 30 %: their inside from 10.1 to 11.2.
        assert!(near(e.ids.0, 10.1, 1e-9) && near(e.ids.1, 11.2, 1e-9), "{e:?}");
        // Named at the stock half millimetre nearest the middle, 10.65: 10.5.
        assert!(e.suggest(1.5).contains("a 10.5 × 1.5 ring (inside 10.1 to 11.2 mm) would"), "{}", e.suggest(1.5));
        // On a 3 mm rod, 2.9 to 3: the 3. On a 3.3 mm one, 3.2 to 3.4, no half millimetre: its
        // middle, 3.3.
        let e = rod(Ring { id: 2.5, cord: 1.0 }, 3.0, Motion::Dynamic).unwrap_err();
        assert!(e.suggest(1.0).contains("a 3 × 1 ring"), "{}", e.suggest(1.0));
        let e = rod(Ring { id: 2.8, cord: 1.0 }, 3.3, Motion::Dynamic).unwrap_err();
        assert!(e.suggest(1.0).contains("a 3.3 × 1 ring (inside 3.2 to 3.4 mm)"), "{}", e.suggest(1.0));
        let e = piston(Ring { id: 12.0, cord: 1.5 }, 13.0, Motion::Static).unwrap_err();
        // 12 × 1.5: pressed 3 % it still squeezes over 30 %.
        assert!(e.why.contains("too large"), "{e:?}");
        // Every suggested ring seals.
        for id in [e.ids.0, e.ids.1] {
            piston(Ring { id, cord: 1.5 }, 13.0, Motion::Static).unwrap();
        }
    }

    #[test]
    fn a_rod_gland_hugs_its_shaft_and_slides_squeezed_15_percent() {
        let g = rod(Ring { id: 3.0, cord: 1.0 }, 3.0, Motion::Dynamic).unwrap();
        assert!(near(g.squeeze, 0.15, 1e-12) && g.stretch == 0.0 && near(g.seat, 4.7, 1e-9), "{g:?}");
        assert!(g.fill <= MAX_FILL, "{g:?}");
        // 2.9 on 3: stretched 3.4 %, its cord thinner, the groove shallower to match.
        let g = rod(Ring { id: 2.9, cord: 1.0 }, 3.0, Motion::Dynamic).unwrap();
        assert!(g.stretch > 0.03 && g.cord() < 1.0 && near(g.depth, g.cord() * 0.85, 1e-12));
        // 2.5 on 3 stretches 20 %; 3.2 is 6 % larger: both refused, naming 2.9 to 3 as the rings.
        let e = rod(Ring { id: 2.5, cord: 1.0 }, 3.0, Motion::Dynamic).unwrap_err();
        assert!(e.why.contains("stretched 20 %") && e.ids == (2.9, 3.0), "{e:?}");
        let e = rod(Ring { id: 3.2, cord: 1.0 }, 3.0, Motion::Dynamic).unwrap_err();
        assert!(e.why.contains("larger"), "{e:?}");
    }

    #[test]
    fn the_rings_left_to_suit_seal() {
        for bore in [8.0, 10.0, 13.0, 13.6, 15.3, 16.9, 17.0, 21.4] {
            let cord = cord_for_bore(bore);
            let ring = ring_for_bore(bore, cord, Motion::Static);
            let g = piston(ring, bore, Motion::Static).unwrap_or_else(|e| panic!("{bore}: {e:?}"));
            assert!(g.stretch.abs() <= 0.05 && g.fill <= MAX_FILL, "{bore}: {g:?}");
        }
        for shaft in [2.0, 3.0, 3.175, 4.0] {
            let g = rod(ring_for_shaft(shaft, 1.0), shaft, Motion::Dynamic).unwrap();
            assert!(g.stretch.abs() <= 0.03, "{shaft}: {g:?}");
        }
        // Every common cord seals a 13 mm bore with a ring of its own size.
        for cord in CORDS {
            piston(ring_for_bore(13.0, cord, Motion::Static), 13.0, Motion::Static).unwrap_or_else(|e| panic!("{cord}: {e:?}"));
        }
    }
}
