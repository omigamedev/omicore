//! The role names of laser parts' sketches, which is how the exporter finds them: an exporter
//! can't read a plugin's own data yet (plan R3.4), so OmiLaser names each sketch of a part after
//! the part and the role the laser gives it. The scheme is OmiLaser's, documented in
//! `docs/plugin-guide.md` ("Laser parts and their role names"), and `omicore::laser` writes the
//! names (`role_name`, `parse_role_name`). Every rule the exporter matches by is in this module,
//! so the two stay in line in one place.
//!
//! A sketch is named `<part> laser <role>`, then its qualifiers, each one space apart:
//!
//! - `as drawn`: its closed contours are cut as drawn, never offset for the kerf;
//! - `<power>% <speed> mm/s`, and ` <n> passes` when more than one: the sketch's own settings, in
//!   place of the profile's for its role. Numbers are plain decimals, power in %, speed in mm/s.
//!
//! A name is read from its end: the passes, the settings, `as drawn`, then the role (`laser cut
//! lines` before `laser cut`); what is left is the part.

/// What the laser does with a sketch's curves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Role {
    /// Closed contours cut through the sheet: the outline and its holes.
    Cut,
    /// Single cut strokes that take away only the kerf: lines between pieces, a living hinge's
    /// slits. Never offset for the kerf.
    CutLines,
    /// Lines marked, not cut: labels, scales, fold and centre lines.
    Score,
    /// Closed regions filled (raster engraving).
    Engrave,
    /// Guides never sent to the laser: registration marks, notes.
    Note,
}

impl Role {
    /// Every role, longest name first, as a name is matched.
    const MATCH_ORDER: [Role; 5] = [Role::CutLines, Role::Cut, Role::Score, Role::Engrave, Role::Note];

    /// The words that name the role in a sketch's name.
    pub fn words(self) -> &'static str {
        match self {
            Role::Cut => "laser cut",
            Role::CutLines => "laser cut lines",
            Role::Score => "laser score",
            Role::Engrave => "laser engrave",
            Role::Note => "laser note",
        }
    }

    /// The role in a few words, for notes and layer names.
    pub fn title(self) -> &'static str {
        match self {
            Role::Cut => "Cut",
            Role::CutLines => "Cut lines",
            Role::Score => "Score",
            Role::Engrave => "Engrave",
            Role::Note => "Notes",
        }
    }

    /// Whether the laser cuts with it, so it goes on a cut layer: cut and cut lines.
    pub fn cuts(self) -> bool {
        matches!(self, Role::Cut | Role::CutLines)
    }
}

/// A sketch's own power, speed and passes, which replace the profile's for its role.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Setting {
    /// %, more than 0 and at most 100.
    pub power: f64,
    /// mm/s, more than 0.
    pub speed: f64,
    /// At least 1.
    pub passes: u32,
}

/// A role sketch's name, read.
#[derive(Clone, Debug, PartialEq)]
pub struct RoleName {
    /// The part it belongs to.
    pub part: String,
    pub role: Role,
    /// Cut as drawn: no kerf offset on any layer.
    pub as_drawn: bool,
    /// Its own settings, when it has them.
    pub setting: Option<Setting>,
}

/// A number as role names write them: a plain decimal, no exponent, no sign.
fn decimal(text: &str) -> Option<f64> {
    let plain = !text.is_empty() && text.chars().all(|c| c.is_ascii_digit() || c == '.') && text.chars().filter(|&c| c == '.').count() <= 1;
    plain.then(|| text.parse::<f64>().ok()).flatten().filter(|x| x.is_finite())
}

/// `text` without the suffix `tail`, compared ignoring ASCII case.
fn strip_suffix_ignoring_case<'a>(text: &'a str, tail: &str) -> Option<&'a str> {
    let cut = text.len().checked_sub(tail.len())?;
    (text.is_char_boundary(cut) && text[cut..].eq_ignore_ascii_case(tail)).then(|| &text[..cut])
}

/// The last space-separated word of `text`, and what comes before it.
fn last_word(text: &str) -> Option<(&str, &str)> {
    let (rest, word) = text.rsplit_once(' ')?;
    Some((rest, word))
}

/// Reads a sketch's name: `None` when it names no laser role.
pub fn parse(name: &str) -> Option<RoleName> {
    match read(name) {
        Read::Role(r) => Some(r),
        Read::NotARole | Read::Malformed(_) => None,
    }
}

/// What a sketch's name says.
#[derive(Clone, Debug, PartialEq)]
pub enum Read {
    Role(RoleName),
    /// It names no laser role.
    NotARole,
    /// It names a laser role, but what follows it does not read: why, in a few words.
    Malformed(&'static str),
}

/// Reads a sketch's name, telling a name that names no role from one whose qualifiers are wrong
/// (`Plate laser cut 3 passes`, a setting without its power and speed), which the exporter warns
/// about rather than leave out without a word.
pub fn read(name: &str) -> Read {
    let mut rest = name.trim();
    // Passes, then the settings they belong to.
    let mut passes = None;
    if let Some(before) = strip_suffix_ignoring_case(rest, " passes").or_else(|| strip_suffix_ignoring_case(rest, " pass")) {
        let Some((before, n)) = last_word(before) else { return Read::NotARole };
        match decimal(n).filter(|x| x.fract() == 0.0 && *x >= 1.0 && *x <= 1000.0) {
            Some(x) => passes = Some(x as u32),
            None => return looks_like_a_role(before, "the passes must be a whole number, 1 or more"),
        }
        rest = before;
    }
    let mut setting = None;
    if let Some(before) = strip_suffix_ignoring_case(rest, " mm/s") {
        let parsed = last_word(before).and_then(|(before, speed)| {
            let (before, power) = last_word(before)?;
            Some((before, power, speed))
        });
        let Some((before, power, speed)) = parsed else { return Read::NotARole };
        let power = power.strip_suffix('%').and_then(decimal).filter(|p| *p > 0.0 && *p <= 100.0);
        let speed = decimal(speed).filter(|s| *s > 0.0);
        match (power, speed) {
            (Some(power), Some(speed)) => setting = Some(Setting { power, speed, passes: passes.unwrap_or(1) }),
            _ => return looks_like_a_role(before, "the settings must read <power>% <speed> mm/s, power from 0 to 100 %"),
        }
        rest = before;
    } else if passes.is_some() {
        return looks_like_a_role(rest, "passes need the power and speed before them: <power>% <speed> mm/s <n> passes");
    }
    let mut as_drawn = false;
    if let Some(before) = strip_suffix_ignoring_case(rest, " as drawn") {
        as_drawn = true;
        rest = before;
    }
    for role in Role::MATCH_ORDER {
        if let Some(part) = strip_suffix_ignoring_case(rest, &format!(" {}", role.words())) {
            let part = part.trim();
            if part.is_empty() {
                return Read::NotARole;
            }
            return Read::Role(RoleName { part: part.to_owned(), role, as_drawn, setting });
        }
    }
    if as_drawn || setting.is_some() {
        return looks_like_a_role(rest, "the qualifiers must follow the role: <part> laser <role> as drawn <power>% <speed> mm/s");
    }
    // Words after the role that are no qualifier: a copy's number, a setting written together.
    looks_like_a_role(rest, "its name goes on after the role, where only as drawn, <power>% <speed> mm/s and <n> passes may follow")
}

/// `Malformed(why)` when `rest` still holds a laser role's words after a part's name, else
/// `NotARole`: a sketch named "Gear 50% 30 mm/s" or "Laser cutter bed" is no laser part's, one named
/// "Plate laser cut 3 passes" or "Plate laser cut 2" is, written wrong. The words must be whole:
/// no letter runs on after them ("laser cutter", "laser engraved").
fn looks_like_a_role(rest: &str, why: &'static str) -> Read {
    let lower = rest.to_ascii_lowercase();
    let named = Role::MATCH_ORDER.iter().any(|r| {
        let words = format!(" {}", r.words());
        lower.match_indices(&words).any(|(i, w)| !lower[..i].trim().is_empty() && !lower[i + w.len()..].starts_with(|c: char| c.is_ascii_alphabetic()))
    });
    if named {
        Read::Malformed(why)
    } else {
        Read::NotARole
    }
}

/// A number as role names write it: a plain decimal, without a needless fraction.
pub fn plain(x: f64) -> String {
    let rounded = (x * 1e4).round() / 1e4;
    let text = format!("{rounded:.4}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".into()
    } else {
        text.into()
    }
}

/// The name OmiLaser gives a sketch of this role: [`parse`] reads it back.
pub fn name(r: &RoleName) -> String {
    let mut out = format!("{} {}", r.part, r.role.words());
    if r.as_drawn {
        out.push_str(" as drawn");
    }
    if let Some(s) = r.setting {
        out.push_str(&format!(" {}% {} mm/s", plain(s.power), plain(s.speed)));
        if s.passes > 1 {
            out.push_str(&format!(" {} passes", s.passes));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn role(part: &str, role: Role) -> RoleName {
        RoleName { part: part.into(), role, as_drawn: false, setting: None }
    }

    #[test]
    fn every_role_reads_with_its_part() {
        assert_eq!(parse("Deck laser cut"), Some(role("Deck", Role::Cut)));
        assert_eq!(parse("Deck laser cut lines"), Some(role("Deck", Role::CutLines)));
        assert_eq!(parse("Deck laser score"), Some(role("Deck", Role::Score)));
        assert_eq!(parse("Deck laser engrave"), Some(role("Deck", Role::Engrave)));
        assert_eq!(parse("Deck laser note"), Some(role("Deck", Role::Note)));
        // A part's name can hold spaces, digits and the words of another role.
        assert_eq!(parse("Box side 2 laser cut"), Some(role("Box side 2", Role::Cut)));
        assert_eq!(parse("Cut guide laser score"), Some(role("Cut guide", Role::Score)));
        assert_eq!(parse("Laser cut plate laser engrave"), Some(role("Laser cut plate", Role::Engrave)));
        // The role's words in any case, as a user may type them.
        assert_eq!(parse("Deck Laser Cut"), Some(role("Deck", Role::Cut)));
    }

    #[test]
    fn qualifiers_read_from_the_end() {
        assert_eq!(parse("Kerf comb laser cut as drawn"), Some(RoleName { as_drawn: true, ..role("Kerf comb", Role::Cut) }));
        let grid = parse("Engrave grid laser engrave 40% 30 mm/s").unwrap();
        assert_eq!((grid.part.as_str(), grid.role, grid.setting), ("Engrave grid", Role::Engrave, Some(Setting { power: 40.0, speed: 30.0, passes: 1 })));
        let all = parse("Hinge laser cut lines as drawn 7.5% 12.25 mm/s 3 passes").unwrap();
        assert_eq!(all, RoleName { part: "Hinge".into(), role: Role::CutLines, as_drawn: true, setting: Some(Setting { power: 7.5, speed: 12.25, passes: 3 }) });
    }

    #[test]
    fn names_that_name_no_role_are_not_parts() {
        for name in [
            "Deck",
            "Deck outline",
            "laser cut",
            "Deck laser",
            "Deck laser cutter",
            "Gear 50% 30 mm/s",
            "Deck laser engraved",
            // The words of a role that start the name, or run on into a longer word, name none.
            "Laser cut plate outline",
            "Laser cutter bed 40% 30 mm/s",
            "Deck laser cuts",
        ] {
            assert_eq!(parse(name), None, "{name}");
            assert_eq!(read(name), Read::NotARole, "{name}");
        }
    }

    #[test]
    fn a_role_with_words_after_it_is_told_apart() {
        // A copy's number, a setting written together, a note after the role: each names a part's
        // role, so the exporter warns rather than leave the sketch out without a word.
        for name in ["Deck laser cut 2", "Deck laser cut (1)", "Deck laser engrave 40% 30mm/s", "Deck laser score old", "Deck laser cut lines v2", "Deck laser cut-2"] {
            assert_eq!(parse(name), None, "{name}");
            assert!(matches!(read(name), Read::Malformed(why) if why.starts_with("its name goes on after the role")), "{name}: {:?}", read(name));
        }
    }

    #[test]
    fn a_role_with_qualifiers_written_wrong_is_told_apart() {
        for name in [
            "Plate laser cut 3 passes",
            "Plate laser cut 150% 30 mm/s",
            "Plate laser cut 40 30 mm/s",
            "Plate laser cut 40% fast mm/s",
            "Plate laser cut 40% 30 mm/s 0 passes",
            "Plate laser cut 40% 30 mm/s 2.5 passes",
            "Plate laser cut -5% 30 mm/s",
            "Plate 40% 30 mm/s laser cut extra 40% 30 mm/s",
        ] {
            assert!(matches!(read(name), Read::Malformed(_)), "{name}: {:?}", read(name));
        }
    }

    #[test]
    fn names_read_back_as_written() {
        for r in [
            role("Deck", Role::Cut),
            RoleName { as_drawn: true, ..role("Kerf comb", Role::Cut) },
            RoleName { setting: Some(Setting { power: 40.0, speed: 30.0, passes: 1 }), ..role("Engrave grid", Role::Engrave) },
            RoleName { as_drawn: true, setting: Some(Setting { power: 100.0, speed: 2.5, passes: 4 }), ..role("Gear plate 1", Role::CutLines) },
        ] {
            let n = name(&r);
            assert_eq!(parse(&n), Some(r), "{n}");
        }
        assert_eq!(name(&RoleName { setting: Some(Setting { power: 40.0, speed: 30.0, passes: 1 }), ..role("Engrave grid", Role::Engrave) }), "Engrave grid laser engrave 40% 30 mm/s");
        assert_eq!((plain(7.5), plain(30.0), plain(0.1 + 0.2), plain(-0.0)), ("7.5".into(), "30".into(), "0.3".into(), "0".into()));
    }
}
