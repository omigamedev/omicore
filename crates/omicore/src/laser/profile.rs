//! The laser profile: the machine, its kerf, the sheet, and the power and speed each role is cut,
//! scored and engraved with. It lives in the design as parameters (`laser_*`), as the printer
//! profile does (`print_*`, [`crate::settings`]), so every plugin and OmiLaser Export read the same
//! numbers, and a design without them takes the defaults: a 10 W blue diode cutting 3 mm birch
//! plywood. OmiLaser's `laser` command writes them.
//!
//! The material table's settings are xTool's for its D1 at 10 W ("xTool D1 (10W) Materials
//! parameters for reference", the spreadsheet attached to support.xtool.com/article/318): power in
//! %, speed in mm/s, as LightBurn keeps them in its files. For another power the cutting speeds
//! scale with it and the scoring and engraving powers against it ([`Material::at`]): a rule of
//! thumb that Creality's Falcon2 22 W and 40 W tables bear out within about 15 %
//! (crealityfalcon.com, "Creality Falcon2 laser engraving cutting parameter settings"). They are
//! starting values: the test pieces tell what your machine and your sheet want.
//!
//! The materials and the blocked list are R3.4's, from the laser notes
//! (`docs/research/notes/Fasteners splitting molds and laser/laser_cutting_engraving.md`, section 4).

use crate::{Failure, Host};
use serde_json::{json, Value};

/// What a laser runs at for one role: power in %, speed in mm/s, and how many passes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Setting {
    pub power: f64,
    pub speed: f64,
    pub passes: u32,
}

const fn set(speed: f64, power: f64, passes: u32) -> Setting {
    Setting { power, speed, passes }
}

/// A sheet the laser cuts, with the settings xTool gives for it at 10 W.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    /// What `laser_material` holds: `plywood`.
    pub key: &'static str,
    pub name: &'static str,
    /// Its usual thickness, mm.
    pub sheet: f64,
    pub cut: Setting,
    pub score: Setting,
    pub engrave: Setting,
    /// The row of xTool's table the settings are, and what to watch.
    pub source: &'static str,
    pub note: &'static str,
}

/// The reference power of the table's settings, W.
pub const REFERENCE_WATTS: f64 = 10.0;

/// The sheets a blue diode cuts (R3.4), in the order the form lists them. Every setting is xTool's
/// D1 10 W row named in its `source`.
pub const MATERIALS: [Material; 9] = [
    Material {
        key: "plywood",
        name: "Birch plywood",
        sheet: 3.0,
        cut: set(3.0, 100.0, 2),
        score: set(30.0, 80.0, 1),
        engrave: set(60.0, 90.0, 1),
        source: "xTool D1 10 W, birch plywood",
        note: "Glue layers vary between sheets: run the kerf comb on the sheet you cut. Air assist keeps the edges clean",
    },
    Material {
        key: "mdf",
        name: "MDF",
        sheet: 3.0,
        cut: set(1.0, 100.0, 4),
        score: set(50.0, 70.0, 1),
        engrave: set(100.0, 100.0, 1),
        source: "xTool D1 10 W, density board 3 mm",
        note: "Some labs ban MDF: most is bonded with formaldehyde resin. Cut it with good extraction",
    },
    Material {
        key: "acrylic",
        name: "Dark opaque acrylic",
        sheet: 3.0,
        cut: set(3.0, 100.0, 2),
        score: set(50.0, 50.0, 1),
        engrave: set(50.0, 50.0, 1),
        source: "xTool D1 10 W, black acrylic 3 mm",
        note: "Black or dark opaque cast acrylic only: a blue diode's beam passes through clear acrylic and bounces off blue and white",
    },
    Material {
        key: "card",
        name: "Card or chipboard",
        sheet: 1.0,
        cut: set(15.0, 80.0, 2),
        score: set(80.0, 70.0, 1),
        engrave: set(80.0, 50.0, 1),
        source: "xTool D1 10 W, grey-back board 1 mm",
        note: "Card can catch fire: never leave the laser running unwatched",
    },
    Material {
        key: "felt",
        name: "Wool felt",
        sheet: 3.0,
        cut: set(3.0, 50.0, 1),
        score: set(80.0, 50.0, 1),
        engrave: set(100.0, 20.0, 1),
        source: "xTool D1 10 W, felt 3 mm",
        note: "Wool felt, not plastic coated or impregnated: synthetic felt melts",
    },
    Material {
        key: "cork",
        name: "Cork sheet",
        sheet: 3.0,
        cut: set(20.0, 50.0, 1),
        score: set(60.0, 30.0, 1),
        engrave: set(60.0, 20.0, 1),
        source: "xTool D1 10 W, cork with nonwoven fabric (its thickness not given)",
        note: "The table's cork has a fabric backing: plain cork sheet may want a second pass",
    },
    Material {
        key: "leather",
        name: "Vegetable-tanned leather",
        sheet: 2.0,
        cut: set(10.0, 100.0, 3),
        score: set(80.0, 50.0, 1),
        engrave: set(100.0, 50.0, 1),
        source: "xTool D1 10 W, cow leather (its tanning not given)",
        note: "Real vegetable-tanned leather only: chrome-tanned and artificial leather are on the blocked list",
    },
    Material {
        key: "paper",
        name: "Paper (100 to 150 g/m²)",
        sheet: 0.2,
        cut: set(20.0, 40.0, 1),
        score: set(60.0, 40.0, 1),
        engrave: set(120.0, 50.0, 1),
        source: "xTool D1 10 W, kraft paper 100 and 150 g",
        note: "Hold it flat, with pins or tape at its edges: it lifts in the air assist",
    },
    Material {
        key: "pet",
        name: "PET film (Mylar)",
        sheet: 0.2,
        cut: set(12.0, 80.0, 1),
        score: set(80.0, 50.0, 1),
        engrave: set(100.0, 30.0, 1),
        source: "xTool D1 10 W, PET heat transfer film (cut) and its 0.2 mm Mylar sheet (score, engrave)",
        note: "Dark or black film: clear PET lets a blue beam through",
    },
];

/// A material by its key.
pub fn material(key: &str) -> Option<&'static Material> {
    MATERIALS.iter().find(|m| m.key == key)
}

/// Sheets never to put on a laser, and why (R3.4, from the fab labs' lists in the laser notes).
/// A word of a material's name finds its row ([`blocked`]).
pub const BLOCKED: [(&[&str], &str); 13] = [
    (&["pvc", "vinyl"], "PVC and vinyl give off chlorine gas when cut"),
    (&["artificial leather", "pleather", "faux leather"], "artificial leather is PVC: it gives off chlorine gas"),
    (&["chrome", "chrome-tanned"], "chrome-tanned leather is banned by fab labs: cut vegetable-tanned leather"),
    (&["abs"], "ABS gives off cyanide gas and melts"),
    (&["polycarbonate", "lexan", "pc"], "polycarbonate (Lexan) cuts badly, discolours and can catch fire: make a trim template instead"),
    (&["hdpe", "polyethylene"], "HDPE catches fire and melts"),
    (&["ptfe", "teflon"], "PTFE (Teflon) gives off toxic fumes"),
    (&["polystyrene", "styrofoam", "foam board"], "polystyrene foam is the most common cause of laser fires"),
    (&["polypropylene", "pp foam"], "polypropylene foam catches fire"),
    (&["fibreglass", "fiberglass", "g10", "fr4", "fr-4"], "fibreglass (G10, FR4) gives off fumes and dulls nothing but your lungs"),
    (&["carbon fibre", "carbon fiber", "cfrp"], "coated carbon fibre gives off noxious fumes"),
    (&["neoprene"], "neoprene is a chlorinated rubber: it gives off chlorine"),
    (&["self-adhesive", "adhesive-backed", "flame-retardant", "flame retardant"], "self-adhesive and flame-retardant sheets give off fumes from their glue and their additives"),
];

/// Why `name` must never be lasered, when it names a blocked material.
pub fn blocked(name: &str) -> Option<&'static str> {
    let lower = name.trim().to_lowercase();
    let words: Vec<&str> = lower.split(|c: char| !c.is_alphanumeric() && c != '-').filter(|w| !w.is_empty()).collect();
    BLOCKED.iter().find(|(names, _)| names.iter().any(|n| if n.contains(' ') || n.contains('-') { lower.contains(n) } else { words.contains(n) })).map(|(_, why)| *why)
}

/// What a diode can't cut or mark, whatever its power (R3.4).
pub const DIODE_WARNING: &str = "A blue diode's beam passes through clear acrylic and bounces off blue and white acrylic, and white or clear filament: it won't cut or engrave them";

impl Material {
    /// Its settings for a laser of `watts`: the table's at 10 W, the cutting speed scaled by
    /// watts / 10 and the scoring and engraving powers by 10 / watts, so each puts about the same
    /// energy into the sheet. A power that would pass 100 % (under 10 W) is held there and the speed
    /// slowed by as much, and one under 5 % (a powerful laser's light marks) held at 5 % and the
    /// speed raised, so the energy each puts into a millimetre stays the table's.
    pub fn at(&self, watts: f64) -> [Setting; 3] {
        let k = if watts > 0.0 && watts.is_finite() { watts / REFERENCE_WATTS } else { 1.0 };
        let tidy = |v: f64| (v * 10.0).round() / 10.0;
        let cut = Setting { speed: tidy(self.cut.speed * k), ..self.cut };
        let mark = |s: Setting| {
            let (wanted, power) = (s.power / k, (s.power / k).clamp(5.0, 100.0));
            Setting { power: tidy(power), speed: tidy(s.speed * power / wanted), ..s }
        };
        [cut, mark(self.score), mark(self.engrave)]
    }
}

/// The kind of laser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Machine {
    /// A blue (450 nm) diode, 5 to 40 W: the defaults' machine.
    Diode,
    /// A CO2 tube (10.6 µm).
    Co2,
    /// A fibre laser (1064 nm), for marking metal.
    Fiber,
}

impl Machine {
    pub fn key(self) -> &'static str {
        match self {
            Machine::Diode => "diode",
            Machine::Co2 => "co2",
            Machine::Fiber => "fiber",
        }
    }

    pub fn from_key(key: &str) -> Option<Machine> {
        match key.trim().to_lowercase().as_str() {
            "diode" => Some(Machine::Diode),
            "co2" => Some(Machine::Co2),
            "fiber" | "fibre" => Some(Machine::Fiber),
            _ => None,
        }
    }

    /// The kerf to start from until the kerf comb says otherwise, mm: 0.10 on a diode (R3.4), 0.20
    /// on a CO2 laser (Stanford's Epilog table in the laser notes, section 3: 0.2 to 0.254 in 3 to
    /// 6 mm sheet). No source gave a fibre laser's.
    pub fn kerf(self) -> f64 {
        match self {
            Machine::Diode => 0.10,
            Machine::Co2 => 0.20,
            Machine::Fiber => 0.05, // unverified: no source
        }
    }
}

/// Where the kerf is made up: in the parts' outlines, or by LightBurn's kerf offset on each
/// layer. Never both (R3.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KerfIn {
    Geometry,
    Layer,
}

impl KerfIn {
    pub fn key(self) -> &'static str {
        match self {
            KerfIn::Geometry => "geometry",
            KerfIn::Layer => "layer",
        }
    }

    pub fn from_key(key: &str) -> Option<KerfIn> {
        match key.trim().to_lowercase().as_str() {
            "geometry" => Some(KerfIn::Geometry),
            "layer" => Some(KerfIn::Layer),
            _ => None,
        }
    }
}

/// LightBurn's layers: C00 to C29, and the tool layers T1 and T2, which are never cut.
pub fn is_layer(name: &str) -> bool {
    let n = name.trim();
    if n == "T1" || n == "T2" {
        return true;
    }
    n.len() == 3 && n.starts_with('C') && n[1..].parse::<u32>().is_ok_and(|k| k <= 29)
}

/// The laser profile.
#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    pub machine: Machine,
    /// The laser's optical power, W.
    pub watts: f64,
    /// The width the beam burns away, mm; half of it is made up on each side of every cut.
    pub kerf: f64,
    pub kerf_in: KerfIn,
    /// The sheet's material, a key of [`MATERIALS`].
    pub material: String,
    /// The sheet's thickness, mm: measure it, sheets vary.
    pub sheet: f64,
    pub cut: Setting,
    pub score: Setting,
    pub engrave: Setting,
    /// The fill's line interval, mm.
    pub interval: f64,
    /// LightBurn's layer for each role: cut, score, engrave and notes.
    pub layers: [String; 4],
    /// The parameters the design holds, usable or not; the others took their defaults.
    pub found: Vec<String>,
}

impl Default for Profile {
    /// A 10 W blue diode cutting 3 mm birch plywood, the kerf in the geometry.
    fn default() -> Self {
        Profile::for_material(&MATERIALS[0], Machine::Diode, REFERENCE_WATTS)
    }
}

impl Profile {
    /// The profile for `m` on a `machine` of `watts`, with the table's settings and its usual sheet.
    pub fn for_material(m: &Material, machine: Machine, watts: f64) -> Profile {
        let [cut, score, engrave] = m.at(watts);
        Profile {
            machine,
            watts,
            kerf: machine.kerf(),
            kerf_in: KerfIn::Geometry,
            material: m.key.to_owned(),
            sheet: m.sheet,
            cut,
            score,
            engrave,
            interval: 0.1,
            layers: ["C02".into(), "C01".into(), "C00".into(), "T1".into()],
            found: Vec::new(),
        }
    }

    /// The material row the profile names (birch plywood for one the table lacks).
    pub fn material_row(&self) -> &'static Material {
        material(&self.material).unwrap_or(&MATERIALS[0])
    }

    /// What every cut's outline grows by, mm: half the kerf when the geometry makes it up, else
    /// nothing (LightBurn's layer offsets it).
    pub fn half_kerf(&self) -> f64 {
        match self.kerf_in {
            KerfIn::Geometry => self.kerf / 2.0,
            KerfIn::Layer => 0.0,
        }
    }

    /// The profile as a reply gives it.
    pub fn describe(&self) -> Value {
        let s = |x: &Setting| json!({"power_percent": x.power, "speed_mm_s": x.speed, "passes": x.passes});
        json!({
            "machine": self.machine.key(),
            "watts": self.watts,
            "kerf_mm": self.kerf,
            "kerf_in": self.kerf_in.key(),
            "material": self.material,
            "sheet_mm": self.sheet,
            "cut": s(&self.cut),
            "score": s(&self.score),
            "engrave": {"power_percent": self.engrave.power, "speed_mm_s": self.engrave.speed, "interval_mm": self.interval},
            "layers": {"cut": self.layers[0], "score": self.layers[1], "engrave": self.layers[2], "note": self.layers[3]},
        })
    }
}

/// The range each number of the profile is read in, from its floor to its ceiling: [`parse`] takes
/// one outside it for bad. The laser form takes the same, its 0 standing for the table's.
pub const WATTS: [f64; 2] = [1.0, 200.0];
pub const KERF: [f64; 2] = [0.01, 1.0];
pub const SHEET: [f64; 2] = [0.05, 20.0];
pub const INTERVAL: [f64; 2] = [0.01, 1.0];
pub const POWER: [f64; 2] = [1.0, 100.0];
pub const SPEED: [f64; 2] = [0.1, 2000.0];
pub const PASSES: [f64; 2] = [1.0, 50.0];

/// A parameter's text, as SolidCraft gives a text parameter: unquoted, or its expression quoted.
fn text_of(p: &Value) -> String {
    let t = p.get("text").or_else(|| p.get("expression")).and_then(Value::as_str).unwrap_or("");
    t.trim().trim_matches('"').trim().to_owned()
}

/// The profile from `parameters.list`'s reply, and the parameters it could not use, each with why.
/// A parameter the design lacks takes its default, and so does a bad one: a number out of its
/// range, a machine, a material or a layer the profile doesn't know. Missing settings take the
/// material's at the profile's power. A material on the blocked list is bad, with its reason.
pub fn parse(reply: &Value) -> (Profile, Vec<(&'static str, String)>) {
    let params = reply.get("parameters").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    let find = |name: &str| params.iter().find(|p| p.get("name").and_then(Value::as_str) == Some(name));
    let mut bad: Vec<(&'static str, String)> = Vec::new();
    let mut found: Vec<String> = Vec::new();
    let mut good: Vec<&'static str> = Vec::new();
    // Texts first: the machine and the material set the defaults of the numbers.
    let mut machine = Machine::Diode;
    if let Some(p) = find("laser_machine") {
        found.push("laser_machine".into());
        match Machine::from_key(&text_of(p)) {
            Some(m) => machine = m,
            None => bad.push(("laser_machine", format!("is `{}`; it must be diode, co2 or fiber", text_of(p)))),
        }
    }
    let mut row = &MATERIALS[0];
    if let Some(p) = find("laser_material") {
        found.push("laser_material".into());
        let t = text_of(p);
        match (material(&t.to_lowercase()), blocked(&t)) {
            (Some(m), _) => row = m,
            (None, Some(why)) => bad.push(("laser_material", format!("is {t}, which must never go on a laser: {why}"))),
            (None, None) => bad.push(("laser_material", format!("is `{t}`; it must be one of: {}", MATERIALS.iter().map(|m| m.key).collect::<Vec<_>>().join(", ")))),
        }
    }
    let mut number = |name: &'static str, [lo, hi]: [f64; 2]| -> Option<f64> {
        let p = find(name)?;
        found.push(name.into());
        match p.get("value").and_then(Value::as_f64) {
            Some(v) if (lo..=hi).contains(&v) => {
                good.push(name);
                Some(v)
            }
            Some(v) => {
                bad.push((name, format!("is {v}; it must be from {lo} to {hi}")));
                None
            }
            None => {
                bad.push((name, p.get("error").and_then(Value::as_str).map_or("is not a number".into(), |e| format!("is not a number: {e}"))));
                None
            }
        }
    };
    let watts = number("laser_watts", WATTS).unwrap_or(REFERENCE_WATTS);
    let mut prof = Profile::for_material(row, machine, watts);
    if let Some(k) = number("laser_kerf", KERF) {
        prof.kerf = k;
    }
    if let Some(s) = number("laser_sheet", SHEET) {
        prof.sheet = s;
    }
    if let Some(i) = number("laser_engrave_interval", INTERVAL) {
        prof.interval = i;
    }
    for (role, setting) in [("cut", &mut prof.cut), ("score", &mut prof.score), ("engrave", &mut prof.engrave)] {
        let (pn, sn, nn) = match role {
            "cut" => ("laser_cut_power", "laser_cut_speed", "laser_cut_passes"),
            "score" => ("laser_score_power", "laser_score_speed", "laser_score_passes"),
            _ => ("laser_engrave_power", "laser_engrave_speed", "laser_engrave_passes"),
        };
        if let Some(v) = number(pn, POWER) {
            setting.power = v;
        }
        if let Some(v) = number(sn, SPEED) {
            setting.speed = v;
        }
        if let Some(v) = number(nn, PASSES) {
            setting.passes = v.round() as u32;
        }
    }
    if let Some(p) = find("laser_kerf_in") {
        found.push("laser_kerf_in".into());
        match KerfIn::from_key(&text_of(p)) {
            Some(k) => prof.kerf_in = k,
            None => bad.push(("laser_kerf_in", format!("is `{}`; it must be geometry or layer", text_of(p)))),
        }
    }
    for (i, name) in LAYER_PARAMETERS.iter().enumerate() {
        if let Some(p) = find(name) {
            found.push((*name).into());
            let t = text_of(p).to_uppercase();
            if is_layer(&t) {
                prof.layers[i] = t;
            } else {
                bad.push((name, format!("is `{t}`; it must be a LightBurn layer, C00 to C29, T1 or T2")));
            }
        }
    }
    let _ = good;
    prof.found = found;
    (prof, bad)
}

const LAYER_PARAMETERS: [&str; 4] = ["laser_layer_cut", "laser_layer_score", "laser_layer_engrave", "laser_layer_note"];

/// The profile from `parameters.list`'s reply, refusing any bad parameter ([`parse`] says what is
/// bad). A parameter the design lacks takes its default.
pub fn from_parameters(reply: &Value) -> Result<Profile, Failure> {
    let (p, bad) = parse(reply);
    match bad.into_iter().next() {
        Some((name, why)) => Err(Failure::Input(name, why)),
        None => Ok(p),
    }
}

/// The design's laser profile: one `parameters.list`.
pub fn read<H: Host + ?Sized>(h: &mut H) -> Result<Profile, Failure> {
    from_parameters(&h.run("parameters.list", json!({"filter": "user"}))?)
}

/// Every setting as the parameter that holds it: (name, expression, unit, comment). Lengths carry
/// their unit; power, speed and passes are plain numbers; texts are their text.
pub fn parameters(p: &Profile) -> Vec<(&'static str, String, &'static str, &'static str)> {
    let num = |v: f64| format!("{}", (v * 1e6).round() / 1e6);
    let mut out = vec![
        ("laser_machine", p.machine.key().to_owned(), "text", "Laser: diode, co2 or fiber"),
        ("laser_watts", num(p.watts), "", "Laser: optical power, W"),
        ("laser_kerf", format!("{} mm", num(p.kerf)), "mm", "Laser: the width the beam burns away"),
        ("laser_kerf_in", p.kerf_in.key().to_owned(), "text", "Laser: kerf made up in the geometry or on the LightBurn layer"),
        ("laser_material", p.material.clone(), "text", "Laser: the sheet's material"),
        ("laser_sheet", format!("{} mm", num(p.sheet)), "mm", "Laser: the sheet's thickness"),
    ];
    for (role, s, names) in [
        ("cut", &p.cut, ["laser_cut_power", "laser_cut_speed", "laser_cut_passes"]),
        ("score", &p.score, ["laser_score_power", "laser_score_speed", "laser_score_passes"]),
        ("engrave", &p.engrave, ["laser_engrave_power", "laser_engrave_speed", "laser_engrave_passes"]),
    ] {
        let comment = |k: usize| match (role, k) {
            ("cut", 0) => "Laser: cutting power, %",
            ("cut", 1) => "Laser: cutting speed, mm/s",
            ("cut", _) => "Laser: cutting passes",
            ("score", 0) => "Laser: scoring power, %",
            ("score", 1) => "Laser: scoring speed, mm/s",
            ("score", _) => "Laser: scoring passes",
            (_, 0) => "Laser: engraving power, %",
            (_, 1) => "Laser: engraving speed, mm/s",
            _ => "Laser: engraving passes",
        };
        out.push((names[0], num(s.power), "", comment(0)));
        out.push((names[1], num(s.speed), "", comment(1)));
        out.push((names[2], s.passes.to_string(), "", comment(2)));
    }
    out.push(("laser_engrave_interval", format!("{} mm", num(p.interval)), "mm", "Laser: the fill's line interval"));
    for (i, name) in LAYER_PARAMETERS.iter().enumerate() {
        let comment = ["Laser: LightBurn layer for cuts", "Laser: LightBurn layer for scoring", "Laser: LightBurn layer for engraving", "Laser: LightBurn layer for notes, never cut"][i];
        out.push((name, p.layers[i].clone(), "text", comment));
    }
    out
}

/// Writes `p` into the design: the parameters it lacks (`current.found` doesn't name them) added,
/// the ones it has changed together in one `parameters.change`, unless `only_missing`.
pub fn write<H: Host + ?Sized>(h: &mut H, p: &Profile, current: &Profile, only_missing: bool) -> Result<(), Failure> {
    let mut changes = serde_json::Map::new();
    for (name, expression, unit, comment) in parameters(p) {
        if current.found.iter().any(|f| f == name) {
            if !only_missing {
                changes.insert(name.into(), json!(expression));
            }
        } else {
            h.run("parameters.add", json!({"name": name, "expression": expression, "unit": unit, "comment": comment}))?;
        }
    }
    if !changes.is_empty() {
        h.run("parameters.change", json!({"changes": changes}))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reply(params: &[(&str, Value)]) -> Value {
        json!({"parameters": params.iter().map(|(n, v)| {
            if v.is_string() { json!({"name": n, "expression": v, "unit": "text", "text": v}) } else { json!({"name": n, "value": v}) }
        }).collect::<Vec<_>>()})
    }

    #[test]
    fn the_defaults_are_a_10_watt_diode_cutting_3_mm_birch_plywood() {
        let p = Profile::default();
        assert_eq!((p.machine, p.watts, p.kerf, p.kerf_in, p.material.as_str(), p.sheet), (Machine::Diode, 10.0, 0.10, KerfIn::Geometry, "plywood", 3.0));
        // xTool's D1 10 W birch plywood row: cut at 3 mm/s, 100 %, two passes.
        assert_eq!(p.cut, Setting { power: 100.0, speed: 3.0, passes: 2 });
        assert_eq!(p.score, Setting { power: 80.0, speed: 30.0, passes: 1 });
        assert_eq!(p.engrave, Setting { power: 90.0, speed: 60.0, passes: 1 });
        assert_eq!(p.layers, ["C02", "C01", "C00", "T1"].map(String::from));
        assert!((p.half_kerf() - 0.05).abs() < 1e-12);
        assert_eq!(from_parameters(&json!({"parameters": []})).unwrap(), p);
        assert_eq!(from_parameters(&json!({})).unwrap(), p);
    }

    #[test]
    fn settings_follow_the_power() {
        let ply = material("plywood").unwrap();
        // At 20 W cutting runs twice as fast, and engraving at half the power.
        let [cut, score, engrave] = ply.at(20.0);
        assert_eq!((cut.speed, cut.power, cut.passes), (6.0, 100.0, 2));
        assert_eq!((score.power, score.speed), (40.0, 30.0));
        assert_eq!((engrave.power, engrave.speed), (45.0, 60.0));
        // At 40 W: 22.5 % engraving, where Creality's Falcon2 40 W table has 20 % on 3 mm ply.
        assert_eq!(ply.at(40.0)[2].power, 22.5);
        // At 5 W the power can't pass 100 %: the speed slows instead, engraving at 33.3 mm/s where
        // the table's 90 % at 60 would want 180 %, scoring at 18.8 for its 80 % at 30.
        let [cut, score, engrave] = ply.at(5.0);
        assert_eq!((cut.speed, score.power, score.speed, engrave.power, engrave.speed), (1.5, 100.0, 18.8, 100.0, 33.3));
        // Whatever the power, scoring and engraving put the table's energy into each millimetre,
        // to the rounding of their tenths: power × watts / speed.
        for m in MATERIALS {
            for watts in [1.0, 2.5, 5.0, 7.5, 10.0, 20.0, 40.0, 80.0, 150.0, 200.0] {
                let [_, score, engrave] = m.at(watts);
                for (s, table) in [(score, m.score), (engrave, m.engrave)] {
                    let (energy, wanted) = (s.power * watts / s.speed, table.power * REFERENCE_WATTS / table.speed);
                    assert!((energy / wanted - 1.0).abs() < 0.02, "{} at {watts} W: {s:?} for {table:?}", m.key);
                    assert!((5.0..=100.0).contains(&s.power) && (SPEED[0]..=SPEED[1]).contains(&s.speed), "{} at {watts} W: {s:?}", m.key);
                }
            }
        }
        // Every row has settings in range, and a source.
        for m in MATERIALS {
            for s in [m.cut, m.score, m.engrave] {
                assert!(s.power > 0.0 && s.power <= 100.0 && s.speed > 0.0 && s.passes >= 1, "{}", m.key);
            }
            assert!(m.sheet > 0.0 && m.source.starts_with("xTool") && !m.note.is_empty(), "{}", m.key);
        }
    }

    #[test]
    fn parameters_override_the_defaults_and_missing_settings_follow_the_material() {
        let p = from_parameters(&reply(&[
            ("laser_material", json!("mdf")),
            ("laser_watts", json!(20)),
            ("laser_kerf", json!(0.12)),
            ("laser_cut_passes", json!(3)),
            ("laser_layer_score", json!("c05")),
        ]))
        .unwrap();
        assert_eq!((p.material.as_str(), p.watts, p.kerf), ("mdf", 20.0, 0.12));
        // MDF at 20 W: 2 mm/s, the passes given.
        assert_eq!(p.cut, Setting { power: 100.0, speed: 2.0, passes: 3 });
        assert_eq!(p.layers[1], "C05");
        assert_eq!(p.found, ["laser_material", "laser_watts", "laser_kerf", "laser_cut_passes", "laser_layer_score"]);
    }

    #[test]
    fn bad_values_and_blocked_materials_are_refused_by_name() {
        for (name, v) in [("laser_kerf", json!(2.0)), ("laser_machine", json!("plasma")), ("laser_kerf_in", json!("both")), ("laser_layer_cut", json!("C30")), ("laser_material", json!("oak")), ("laser_cut_power", json!(150))] {
            match from_parameters(&reply(&[(name, v.clone())])) {
                Err(Failure::Input(f, _)) => assert_eq!(f, name, "{v}"),
                other => panic!("{name} = {v}: {other:?}"),
            }
        }
        let Err(Failure::Input(_, why)) = from_parameters(&reply(&[("laser_material", json!("Lexan"))])) else { panic!() };
        assert!(why.contains("must never go on a laser") && why.contains("template"), "{why}");
        // The blocked list finds a material by a word of its name, not inside another word.
        assert!(blocked("3 mm PVC foam board").is_some() && blocked("black G10").is_some() && blocked("polycarbonate sheet").is_some());
        assert!(blocked("cork").is_none() && blocked("birch plywood").is_none() && blocked("capacitor").is_none());
        // Parsing keeps the defaults for what it could not use, and says why.
        let (p, bad) = parse(&reply(&[("laser_kerf", json!(2.0)), ("laser_sheet", json!(4))]));
        assert_eq!((p.kerf, p.sheet, bad.len()), (0.10, 4.0, 1));
    }

    #[test]
    fn layers_are_lightburns() {
        for good in ["C00", "C02", "C29", "T1", "T2"] {
            assert!(is_layer(good), "{good}");
        }
        for bad in ["C30", "C2", "T3", "", "c02x"] {
            assert!(!is_layer(bad), "{bad}");
        }
    }

    /// A design's parameters, as the fake host keeps them.
    struct Reader;
    impl crate::fake::Plugin for Reader {
        const COMMANDS: &'static [&'static str] = &["parameters.add", "parameters.change", "parameters.list"];
    }

    #[test]
    fn every_setting_has_a_parameter_that_reads_back() {
        let mut h = crate::fake::Fake::<Reader>::default();
        let mut p = Profile::for_material(material("leather").unwrap(), Machine::Co2, 40.0);
        p.kerf = 0.18;
        p.kerf_in = KerfIn::Layer;
        p.sheet = 2.5;
        p.cut.passes = 4;
        p.interval = 0.08;
        p.layers = ["C04".into(), "C06".into(), "C00".into(), "T2".into()];
        write(&mut h, &p, &Profile::default(), false).unwrap();
        let back = read(&mut h).unwrap();
        assert_eq!(Profile { found: Vec::new(), ..back.clone() }, p);
        assert_eq!(back.found.len(), parameters(&p).len());
        // Written again, they change together in one call.
        h.forget_calls();
        write(&mut h, &Profile::default(), &back, false).unwrap();
        assert_eq!(h.names(), ["parameters.change"]);
        assert_eq!(read(&mut h).unwrap().material, "plywood");
    }
}
