//! The laser profile the design holds: OmiLaser keeps it as design parameters (`laser_*`, plan
//! R3.4), as `omicore::laser` writes and reads them, so the exporter reads the same numbers. It
//! takes what the design has and nothing else: a setting the design lacks is left to LightBurn,
//! which then uses its own for the layer, and a value out of its range is left out with a warning.
//! The names, units and ranges are OmiLaser's (`docs/plugin-guide.md`, "Laser parts and their
//! role names").

use crate::roles::{plain, Role};
use serde_json::Value;

/// What a role runs at, as far as the design says.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RoleSetting {
    /// %, 1 to 100.
    pub power: Option<f64>,
    /// mm/s, 0.1 to 2000.
    pub speed: Option<f64>,
    /// 1 to 50.
    pub passes: Option<u32>,
}

/// Where the kerf is made up: in the parts' outlines, or by LightBurn's kerf offset on the cut
/// layer. Never both (R3.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KerfIn {
    Geometry,
    Layer,
}

/// A LightBurn layer: C00 to C29, or the tool layers T1 and T2, which are never cut.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Layer(pub u32);

impl Layer {
    pub const T1: Layer = Layer(30);
    pub const T2: Layer = Layer(31);

    /// The layer a name gives: `C02`, `c2`, `T1`.
    pub fn parse(name: &str) -> Option<Layer> {
        let n = name.trim().to_ascii_uppercase();
        match n.as_str() {
            "T1" => return Some(Layer::T1),
            "T2" => return Some(Layer::T2),
            _ => {}
        }
        let digits = n.strip_prefix('C')?;
        if digits.is_empty() || digits.len() > 2 || !digits.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        digits.parse::<u32>().ok().filter(|k| *k <= 29).map(Layer)
    }

    pub fn is_tool(self) -> bool {
        self.0 >= 30
    }

    /// Its name as LightBurn shows it: C02, T1.
    pub fn name(self) -> String {
        match self.0 {
            30 => "T1".into(),
            31 => "T2".into(),
            k => format!("C{k:02}"),
        }
    }

    /// Its colour in LightBurn's palette (docs.lightburnsoftware.com, Layer Colors), which an SVG
    /// colour must match exactly to land on it.
    pub fn colour(self) -> &'static str {
        const PALETTE: [&str; 30] = [
            "#000000", "#0000FF", "#FF0000", "#00E000", "#D0D000", "#FF8000", "#00E0E0", "#FF00FF", "#B4B4B4", "#0000A0", "#A00000", "#00A000", "#A0A000", "#C08000", "#00A0FF",
            "#A000A0", "#808080", "#7D87B9", "#BB7784", "#4A6FE3", "#D33F6A", "#8CD78C", "#F0B98D", "#F6C4E1", "#FA9ED4", "#500A78", "#B45A00", "#004754", "#86FA88", "#FFDB66",
        ];
        match self.0 {
            30 => "#F36926",
            31 => "#0C96D9",
            k => PALETTE[k as usize],
        }
    }
}

/// The laser profile, as far as the design holds it.
#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    /// `diode`, `co2` or `fiber`.
    pub machine: Option<String>,
    pub watts: Option<f64>,
    /// The width the beam burns away, mm.
    pub kerf: Option<f64>,
    pub kerf_in: KerfIn,
    pub material: Option<String>,
    /// The sheet's thickness, mm.
    pub sheet: Option<f64>,
    pub cut: RoleSetting,
    pub score: RoleSetting,
    pub engrave: RoleSetting,
    /// The fill's line interval, mm.
    pub interval: Option<f64>,
    /// LightBurn's layer for cuts, scoring, engraving and notes.
    pub layers: [Layer; 4],
    /// How many `laser_*` parameters the design holds, usable or not.
    pub found: usize,
}

impl Default for Profile {
    /// No profile: LightBurn's own settings, the kerf in the geometry (nothing on the layer, so
    /// nothing is made up twice), and R3.4's layers.
    fn default() -> Self {
        Profile {
            machine: None,
            watts: None,
            kerf: None,
            kerf_in: KerfIn::Geometry,
            material: None,
            sheet: None,
            cut: RoleSetting::default(),
            score: RoleSetting::default(),
            engrave: RoleSetting::default(),
            interval: None,
            layers: [Layer(2), Layer(1), Layer(0), Layer::T1],
            found: 0,
        }
    }
}

impl Profile {
    /// The settings the profile gives a role (none for notes).
    pub fn setting(&self, role: Role) -> RoleSetting {
        match role {
            Role::Cut | Role::CutLines => self.cut,
            Role::Score => self.score,
            Role::Engrave => self.engrave,
            Role::Note => RoleSetting::default(),
        }
    }

    /// The layer the profile gives a role.
    pub fn layer(&self, role: Role) -> Layer {
        match role {
            Role::Cut | Role::CutLines => self.layers[0],
            Role::Score => self.layers[1],
            Role::Engrave => self.layers[2],
            Role::Note => self.layers[3],
        }
    }

    /// The kerf offset LightBurn's cut layer takes, mm: half the design's kerf when the layer makes
    /// it up, else none (the outlines already follow the laser's path). A design that has the
    /// layer make it up but gives no kerf it can use gets none either, and a warning ([`parse`]).
    pub fn layer_kerf(&self) -> f64 {
        match (self.kerf_in, self.kerf) {
            (KerfIn::Layer, Some(kerf)) => kerf / 2.0,
            _ => 0.0,
        }
    }

    /// The profile in a line, for the notes a file carries.
    pub fn describe(&self) -> String {
        if self.found == 0 {
            return "none in the design (OmiLaser's laser_* parameters): the layers take LightBurn's own speed and power".into();
        }
        let mut words = Vec::new();
        if let Some(m) = &self.machine {
            words.push(m.clone());
        }
        if let Some(w) = self.watts {
            words.push(format!("{} W", plain(w)));
        }
        if let Some(m) = &self.material {
            words.push(m.clone());
        }
        if let Some(s) = self.sheet {
            words.push(format!("{} mm sheet", plain(s)));
        }
        words.push(match (self.kerf_in, self.kerf) {
            (KerfIn::Geometry, Some(kerf)) => format!("kerf {} mm made up in the geometry", plain(kerf)),
            (KerfIn::Geometry, None) => "the kerf made up in the geometry".into(),
            (KerfIn::Layer, Some(kerf)) => format!("kerf {} mm made up by the cut layer's kerf offset of {} mm", plain(kerf), plain(kerf / 2.0)),
            (KerfIn::Layer, None) => "the kerf to be made up on the cut layer, but none given: no kerf offset".into(),
        });
        words.join(", ")
    }
}

/// A parameter's text, as SolidCraft gives a text parameter: unquoted, or its expression quoted.
fn text_of(p: &Value) -> String {
    let t = p.get("text").or_else(|| p.get("expression")).and_then(Value::as_str).unwrap_or("");
    t.trim().trim_matches('"').trim().to_owned()
}

/// The profile from `parameters.list`'s reply, and a warning for each parameter it could not use.
pub fn parse(reply: &Value) -> (Profile, Vec<String>) {
    let params = reply.get("parameters").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    let find = |name: &str| params.iter().find(|p| p.get("name").and_then(Value::as_str) == Some(name));
    let mut warnings = Vec::new();
    let mut prof = Profile { found: params.iter().filter(|p| p.get("name").and_then(Value::as_str).is_some_and(|n| n.starts_with("laser_"))).count(), ..Profile::default() };
    let number = |name: &str, lo: f64, hi: f64, warnings: &mut Vec<String>| -> Option<f64> {
        let p = find(name)?;
        match p.get("value").and_then(Value::as_f64) {
            Some(v) if (lo..=hi).contains(&v) => Some(v),
            Some(v) => {
                warnings.push(format!("The design's {name} is {}; it must be from {} to {}, so it was left out", plain(v), plain(lo), plain(hi)));
                None
            }
            None => {
                warnings.push(format!("The design's {name} is not a number, so it was left out"));
                None
            }
        }
    };
    prof.watts = number("laser_watts", 1.0, 200.0, &mut warnings);
    prof.kerf = number("laser_kerf", 0.01, 1.0, &mut warnings);
    prof.sheet = number("laser_sheet", 0.05, 20.0, &mut warnings);
    prof.interval = number("laser_engrave_interval", 0.01, 1.0, &mut warnings);
    for (role, names) in [
        (Role::Cut, ["laser_cut_power", "laser_cut_speed", "laser_cut_passes"]),
        (Role::Score, ["laser_score_power", "laser_score_speed", "laser_score_passes"]),
        (Role::Engrave, ["laser_engrave_power", "laser_engrave_speed", "laser_engrave_passes"]),
    ] {
        let s = RoleSetting {
            power: number(names[0], 1.0, 100.0, &mut warnings),
            speed: number(names[1], 0.1, 2000.0, &mut warnings),
            passes: number(names[2], 1.0, 50.0, &mut warnings).map(|v| v.round() as u32),
        };
        match role {
            Role::Cut => prof.cut = s,
            Role::Score => prof.score = s,
            _ => prof.engrave = s,
        }
    }
    if let Some(p) = find("laser_machine") {
        let t = text_of(p).to_ascii_lowercase();
        match t.as_str() {
            "diode" | "co2" | "fiber" => prof.machine = Some(t),
            "fibre" => prof.machine = Some("fiber".into()),
            _ => warnings.push(format!("The design's laser_machine is `{t}`; it must be diode, co2 or fiber, so it was left out")),
        }
    }
    if let Some(p) = find("laser_material") {
        let t = text_of(p);
        if !t.is_empty() {
            prof.material = Some(t);
        }
    }
    if let Some(p) = find("laser_kerf_in") {
        match text_of(p).to_ascii_lowercase().as_str() {
            "geometry" => prof.kerf_in = KerfIn::Geometry,
            "layer" => prof.kerf_in = KerfIn::Layer,
            t => warnings.push(format!("The design's laser_kerf_in is `{t}`; it must be geometry or layer, so the kerf is taken as made up in the geometry")),
        }
    }
    // A kerf the layer is to make up, but none to make up: no offset rather than one the design
    // never gave.
    if prof.kerf_in == KerfIn::Layer && prof.kerf.is_none() {
        warnings.push(
            "The design makes up the kerf on the cut layer (laser_kerf_in is layer), but gives no laser_kerf it can use, so the cut layer has no kerf offset: set laser_kerf, or the kerf offset in LightBurn".into(),
        );
    }
    for (i, name) in ["laser_layer_cut", "laser_layer_score", "laser_layer_engrave", "laser_layer_note"].iter().enumerate() {
        // Cutting, scoring and engraving need a layer LightBurn outputs: its tool layers it never does.
        let notes = i == 3;
        if let Some(p) = find(name) {
            let t = text_of(p);
            match Layer::parse(&t) {
                Some(layer) if layer.is_tool() && !notes => warnings.push(format!(
                    "The design's {name} is `{t}`, a tool layer, which LightBurn never cuts or engraves, so {} is used: tool layers are for notes",
                    prof.layers[i].name()
                )),
                Some(layer) => prof.layers[i] = layer,
                None => warnings.push(format!(
                    "The design's {name} is `{t}`; it must be a LightBurn layer, {}, so {} is used",
                    if notes { "C00 to C29, T1 or T2" } else { "C00 to C29" },
                    prof.layers[i].name()
                )),
            }
        }
    }
    // Cutting, scoring and engraving on one layer would merge their settings.
    for i in 0..3 {
        for j in 0..i {
            if prof.layers[i] == prof.layers[j] {
                let names = ["cut", "score", "engrave"];
                warnings.push(format!(
                    "The design puts {} and {} on one LightBurn layer, {}: they share its settings",
                    names[j],
                    names[i],
                    prof.layers[i].name()
                ));
            }
        }
    }
    (prof, warnings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn reply(params: &[(&str, Value)]) -> Value {
        json!({"parameters": params.iter().map(|(n, v)| {
            if v.is_string() { json!({"name": n, "expression": v, "unit": "text", "text": v, "value": null}) } else { json!({"name": n, "value": v}) }
        }).collect::<Vec<_>>()})
    }

    #[test]
    fn a_design_without_a_profile_leaves_the_settings_to_lightburn() {
        let (p, warnings) = parse(&json!({"parameters": [{"name": "width", "value": 3.0}]}));
        assert_eq!((p.clone(), warnings.len()), (Profile::default(), 0));
        assert_eq!(p.setting(Role::Cut), RoleSetting::default());
        assert_eq!(p.layers.map(Layer::name), ["C02", "C01", "C00", "T1"]);
        assert_eq!(p.layer_kerf(), 0.0);
        assert!(p.describe().contains("LightBurn's own"));
    }

    #[test]
    fn the_profile_reads_omilasers_parameters() {
        let (p, warnings) = parse(&reply(&[
            ("laser_machine", json!("diode")),
            ("laser_watts", json!(20)),
            ("laser_kerf", json!(0.12)),
            ("laser_kerf_in", json!("layer")),
            ("laser_material", json!("plywood")),
            ("laser_sheet", json!(3)),
            ("laser_cut_power", json!(100)),
            ("laser_cut_speed", json!(6)),
            ("laser_cut_passes", json!(2)),
            ("laser_score_power", json!(40)),
            ("laser_engrave_speed", json!(60)),
            ("laser_engrave_interval", json!(0.08)),
            ("laser_layer_score", json!("c05")),
        ]));
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!((p.machine.as_deref(), p.watts, p.kerf, p.kerf_in, p.material.as_deref(), p.sheet), (Some("diode"), Some(20.0), Some(0.12), KerfIn::Layer, Some("plywood"), Some(3.0)));
        assert_eq!(p.cut, RoleSetting { power: Some(100.0), speed: Some(6.0), passes: Some(2) });
        assert_eq!(p.score, RoleSetting { power: Some(40.0), speed: None, passes: None });
        assert_eq!(p.engrave, RoleSetting { power: None, speed: Some(60.0), passes: None });
        assert_eq!((p.interval, p.layer(Role::Score).name(), p.found), (Some(0.08), "C05".to_string(), 13));
        // LightBurn's kerf offset is half the kerf.
        assert!((p.layer_kerf() - 0.06).abs() < 1e-12);
        assert_eq!(p.describe(), "diode, 20 W, plywood, 3 mm sheet, kerf 0.12 mm made up by the cut layer's kerf offset of 0.06 mm");
    }

    #[test]
    fn bad_values_are_left_out_with_a_warning() {
        let (p, warnings) = parse(&reply(&[
            ("laser_cut_power", json!(150)),
            ("laser_kerf_in", json!("both")),
            ("laser_layer_cut", json!("C30")),
            ("laser_machine", json!("plasma")),
            ("laser_layer_engrave", json!("C01")),
        ]));
        assert_eq!(p.cut.power, None);
        assert_eq!((p.kerf_in, p.layers[0], p.machine.clone()), (KerfIn::Geometry, Layer(2), None));
        assert_eq!(warnings.len(), 5, "{warnings:?}");
        assert!(warnings.iter().any(|w| w.contains("laser_cut_power is 150")));
        assert!(warnings.iter().any(|w| w.contains("score and engrave on one LightBurn layer, C01")));
    }

    #[test]
    fn the_layers_kerf_offset_is_half_the_designs_kerf_or_none() {
        // A kerf out of its range is left out: the layer then makes up none, as the warning says.
        let (p, warnings) = parse(&reply(&[("laser_kerf_in", json!("layer")), ("laser_kerf", json!(0))]));
        assert_eq!((p.kerf, p.kerf_in, p.layer_kerf()), (None, KerfIn::Layer, 0.0));
        assert_eq!(warnings.len(), 2, "{warnings:?}");
        assert!(warnings[0].contains("laser_kerf is 0; it must be from 0.01 to 1, so it was left out"), "{warnings:?}");
        assert!(warnings[1].contains("gives no laser_kerf it can use, so the cut layer has no kerf offset"), "{warnings:?}");
        assert_eq!(p.describe(), "the kerf to be made up on the cut layer, but none given: no kerf offset");
        // A design without laser_kerf is told the same.
        let (p, warnings) = parse(&reply(&[("laser_kerf_in", json!("layer")), ("laser_watts", json!(10))]));
        assert_eq!((p.layer_kerf(), warnings.len()), (0.0, 1), "{warnings:?}");
        // In the geometry the layer makes up none, and there is nothing to say.
        let (p, warnings) = parse(&reply(&[("laser_kerf_in", json!("geometry"))]));
        assert_eq!((p.layer_kerf(), warnings.len(), p.describe()), (0.0, 0, "the kerf made up in the geometry".to_string()));
    }

    #[test]
    fn cutting_scoring_and_engraving_never_go_on_a_tool_layer() {
        // LightBurn never outputs T1 and T2: a role there would be neither cut nor engraved.
        let (p, warnings) = parse(&reply(&[("laser_layer_cut", json!("T1")), ("laser_layer_score", json!("t2")), ("laser_layer_engrave", json!("C04")), ("laser_layer_note", json!("T2"))]));
        assert_eq!(p.layers.map(Layer::name), ["C02", "C01", "C04", "T2"]);
        assert_eq!(warnings.len(), 2, "{warnings:?}");
        assert!(warnings[0].contains("laser_layer_cut is `T1`, a tool layer, which LightBurn never cuts or engraves, so C02 is used"), "{warnings:?}");
        assert!(warnings[1].contains("laser_layer_score is `t2`, a tool layer"), "{warnings:?}");
        // A layer that is none at all says which a role may take.
        let (_, warnings) = parse(&reply(&[("laser_layer_engrave", json!("T3")), ("laser_layer_note", json!("C31"))]));
        assert!(warnings[0].contains("it must be a LightBurn layer, C00 to C29, so C00 is used"), "{warnings:?}");
        assert!(warnings[1].contains("it must be a LightBurn layer, C00 to C29, T1 or T2, so T1 is used"), "{warnings:?}");
    }

    #[test]
    fn layers_are_lightburns_and_take_its_palette() {
        for (name, k) in [("C00", 0), ("C02", 2), ("c2", 2), ("C29", 29), ("T1", 30), ("t2", 31)] {
            assert_eq!(Layer::parse(name), Some(Layer(k)), "{name}");
        }
        for bad in ["C30", "C", "T3", "", "C02x", "D02", "C123"] {
            assert_eq!(Layer::parse(bad), None, "{bad}");
        }
        assert_eq!((Layer(0).colour(), Layer(1).colour(), Layer(2).colour(), Layer(3).colour(), Layer::T1.colour()), ("#000000", "#0000FF", "#FF0000", "#00E000", "#F36926"));
        assert_eq!((Layer(2).name(), Layer::T1.name(), Layer::T1.is_tool(), Layer(29).is_tool()), ("C02".to_string(), "T1".to_string(), true, false));
    }
}
