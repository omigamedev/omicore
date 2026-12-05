//! OmiLaser's commands: each entry's form, and how it builds what the form asks for.

pub mod boxes;
pub mod engrave_jig;
pub mod gear_plate;
pub mod laser;
pub mod layout;
pub mod plate;

use omicore::laser::{self as lz, font, Profile, Sheet};
use omicore::schema::{choice, num, opt, text, Entry, Field, Opt, Params, When};
use omicore::settings::{self, Settings};
use omicore::{Failure, Host};
use serde_json::{json, Value};

/// Every entry, in the Laser menu's order.
pub fn all() -> Vec<Entry> {
    vec![laser::entry(), plate::entry(), boxes::entry(), gear_plate::entry(), engrave_jig::entry(), layout::entry()]
}

pub fn find(name: &str) -> Option<Entry> {
    all().into_iter().find(|e| e.name == name)
}

/// Runs `entry` with `params`. Every input is checked against its form before the first command,
/// and every combination before the first command that changes the design.
pub fn execute(host: &mut dyn Host, entry: &str, params: &Value) -> Result<Value, Failure> {
    let declared = find(entry).ok_or_else(|| Failure::Input("entry", format!("OmiLaser has no entry `{entry}`")))?;
    let p = Params::check(&declared, params)?;
    match entry {
        "laser" => laser::build(host, &p),
        "plate" => plate::build(host, &p),
        "box" => boxes::build(host, &p),
        "gear-plate" => gear_plate::build(host, &p),
        "engrave-jig" => engrave_jig::build(host, &p),
        "layout" => layout::build(host, &p),
        _ => Err(Failure::Input("entry", format!("OmiLaser has no entry `{entry}`"))),
    }
}

/// The dialog hook (`dialog@0.1`): the laser form opens filled with the design's profile. Other
/// entries have no hook and get no patches.
pub fn update_fields(host: &mut dyn Host, entry: &str, values: &Value) -> Result<Value, Failure> {
    match entry {
        "laser" => Ok(laser::hook(host, values)),
        _ => Ok(json!({})),
    }
}

/// The sections of OmiLaser's README on GitHub that the forms' "More about this field" links open.
pub(crate) mod readme {
    macro_rules! section {
        ($anchor:literal) => {
            concat!("https://github.com/omigamedev/omilaser#", $anchor)
        };
    }
    pub const PROFILE: &str = section!("the-laser-profile");
    pub const KERF: &str = section!("kerf");
    pub const MATERIALS: &str = section!("materials");
    pub const SETTINGS: &str = section!("power-and-speed");
    pub const LAYERS: &str = section!("lightburn-layers");
    pub const PIECES: &str = section!("test-pieces");
    pub const GRID: &str = section!("grid-plates-and-decks");
    pub const GASKET: &str = section!("gaskets-and-pads");
    pub const TEMPLATE: &str = section!("trim-templates-for-lexan-bodies");
    pub const BOXES: &str = section!("boxes");
    pub const LIDS: &str = section!("lids");
    pub const FITS: &str = section!("holes-and-fits");
    pub const LABELS: &str = section!("labels");
    pub const GEARS: &str = section!("gears-from-sheet");
    pub const STACKS: &str = section!("laminated-and-stepped-gears");
    pub const GEAR_FITS: &str = section!("bores-and-pins");
    pub const JIG: &str = section!("engraving-jigs");
    pub const ARTWORK: &str = section!("the-artwork");
    pub const REGISTRATION: &str = section!("registration");
    pub const LAYOUT: &str = section!("laying-parts-out-on-a-sheet");
}

/// An entry of the Laser group, its icon named after it.
pub(crate) fn form(name: &'static str, title: &'static str, ribbon: &'static str, hook: bool, fields: Vec<Field>) -> Entry {
    let icon = match name {
        "laser" => "icons/laser.svg",
        "plate" => "icons/plate.svg",
        "gear-plate" => "icons/gear-plate.svg",
        "engrave-jig" => "icons/engrave-jig.svg",
        "layout" => "icons/layout.svg",
        _ => "icons/box.svg",
    };
    Entry { name, title, ribbon, group: "Laser", icon, job: false, read: false, hook, fields }
}

/// The sheet field: the laser profile's, or a thickness of its own.
pub(crate) fn sheet_field() -> Field {
    num("sheet", "Sheet (mm, 0 = the laser profile's)", 0.0, 0.0, 20.0)
        .help("The sheet's thickness, in mm. 0 takes the laser profile's (3 for birch plywood, unless you measured yours): set the profile with Laser profile, so every part and its joints agree")
        .section("Sheet")
        .link(readme::KERF)
}

const LABELS: [Opt; 3] = [
    opt("name", "Its name").tip("The part's name and size, scored in OmiLaser's single-stroke font"),
    opt("text", "Text of my own").tip("Whatever you type, scored in the same font: capitals, digits and a few signs"),
    opt("none", "No label").tip("Nothing marked"),
];

/// The label's fields: what is scored on the part, and how tall.
pub(crate) fn label_fields() -> Vec<Field> {
    vec![
        choice("label", "Label", "name", &LABELS).help("What is scored on the part: its name, your own text, or nothing. Score lines are marked, not cut, before the cuts").section("Label").link(readme::LABELS),
        text("label_text", "Label text", "", 32).help("Up to 32 characters, scored in capitals: letters, digits and . , - + / : % ( ) Ø °").when(When::Is("label", "text")),
        num("label_size", "Label height (mm)", 5.0, 2.0, 20.0).help("The capitals' height, in mm. 5 reads from arm's length; it shrinks where the part has no room").when(When::NoneOf("label", &["none"])),
    ]
}

/// The label the form asks for, `name` standing for the part's own; none for no label. Refuses
/// characters the font lacks.
pub(crate) fn label(p: &Params, name: &str) -> Result<Option<(String, f64)>, Failure> {
    let text = match p.choice("label") {
        "none" => return Ok(None),
        "text" => p.text("label_text").trim().to_uppercase(),
        _ => name.to_uppercase(),
    };
    if text.is_empty() {
        return Ok(None);
    }
    let missing = font::missing(&text);
    if !missing.is_empty() {
        let field = if p.choice("label") == "text" { "label_text" } else { "label" };
        return Err(Failure::Input(field, format!("has {} the label's font can't draw: use capitals, digits and . , - + / : % ( ) Ø °", missing.iter().map(|c| format!("`{c}`")).collect::<Vec<_>>().join(", "))));
    }
    Ok(Some((text, p.num("label_size"))))
}

/// What every entry reads before it plans: the laser profile, the scale and the printer, and
/// whether the run is a dialog's preview.
pub struct Ctx {
    pub profile: Profile,
    pub settings: Settings,
    pub preview: bool,
    /// The design's printer parameters that could not be used, and why: their defaults were.
    pub printer_warnings: Vec<String>,
}

impl Ctx {
    /// One `parameters.list` and one `plugin.preview`. A bad laser parameter is refused, since it
    /// would spoil every part; a bad printer parameter takes its default, with a warning.
    pub fn read(host: &mut dyn Host) -> Result<Ctx, Failure> {
        let reply = host.run("parameters.list", json!({"filter": "user"}))?;
        let profile = lz::profile::from_parameters(&reply).map_err(|e| match e {
            Failure::Input(name, why) => Failure::Input("sheet", format!("the design's {name} {why}: set the profile with Laser profile")),
            other => other,
        })?;
        let (settings, bad) = settings::parse(&reply);
        let preview = host.run("plugin.preview", json!({}))?.get("preview").and_then(Value::as_bool).unwrap_or(false);
        let printer_warnings = bad.iter().map(|(name, why)| format!("the design's {name} {why}: its default was used")).collect();
        Ok(Ctx { profile, settings, preview, printer_warnings })
    }

    /// The sheet the form's parts are cut from.
    pub fn sheet(&self, p: &Params) -> Sheet {
        let t = p.entry().field("sheet").map(|_| p.num("sheet"));
        Sheet::of(&self.profile, t, self.preview)
    }

    /// What every reply says about the laser and the sheet it was made for.
    pub fn describe(&self, sheet: &Sheet) -> Value {
        json!({
            "machine": self.profile.machine.key(),
            "material": self.profile.material_row().name,
            "sheet_mm": round(sheet.t),
            "kerf_mm": self.profile.kerf,
            "kerf_in": self.profile.kerf_in.key(),
            "outlines_grown_mm": round(sheet.grow),
        })
    }
}

/// Adds `notes` to a reply's list `key`, once each.
pub(crate) fn note(out: &mut Value, key: &str, notes: impl IntoIterator<Item = String>) {
    let mut all: Vec<Value> = out.get(key).and_then(Value::as_array).cloned().unwrap_or_default();
    for n in notes {
        if !all.iter().any(|w| w.as_str() == Some(n.as_str())) {
            all.push(json!(n));
        }
    }
    if !all.is_empty() {
        out[key] = json!(all);
    }
}

/// Micrometre precision keeps the commands short.
pub(crate) fn round(x: f64) -> f64 {
    (x * 1e6).round() / 1e6 + 0.0
}

/// Two decimals, for the reply.
pub(crate) fn round2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0 + 0.0
}

/// A number in a name: `55.9`, `30`.
pub(crate) fn short(x: f64) -> String {
    format!("{}", (x * 100.0).round() / 100.0)
}

/// Where parts of `sizes` lie, in order, in rows no wider than `width` (a part wider than that has
/// a row of its own): each row centred on x = 0 as [`row`] lays it, the first along y = 0 and each
/// next one `gap` below the one before. The corners of their boxes.
pub(crate) fn rows(sizes: &[[f64; 2]], gap: f64, width: f64) -> Vec<[f64; 2]> {
    let mut lines: Vec<Vec<usize>> = Vec::new();
    let mut used = 0.0;
    for (k, s) in sizes.iter().enumerate() {
        match lines.last_mut() {
            Some(line) if used + gap + s[0] <= width => {
                line.push(k);
                used += gap + s[0];
            }
            _ => {
                lines.push(vec![k]);
                used = s[0];
            }
        }
    }
    let mut at = vec![[0.0; 2]; sizes.len()];
    let mut y = 0.0;
    for (r, line) in lines.iter().enumerate() {
        let these: Vec<[f64; 2]> = line.iter().map(|&k| sizes[k]).collect();
        if r > 0 {
            y -= gap + these.iter().map(|s| s[1]).fold(0.0, f64::max);
        }
        for (&k, corner) in line.iter().zip(row(&these, gap, y)) {
            at[k] = corner;
        }
    }
    at
}

/// Where parts of these sizes go side by side, `gap` apart, left to right and centred on x = 0,
/// their lower edges on `y`: each one's lower left corner.
pub(crate) fn row(sizes: &[[f64; 2]], gap: f64, y: f64) -> Vec<[f64; 2]> {
    let total: f64 = sizes.iter().map(|s| s[0]).sum::<f64>() + gap * sizes.len().saturating_sub(1) as f64;
    let mut x = -total / 2.0;
    sizes
        .iter()
        .map(|s| {
            let at = [x, y];
            x += s[0] + gap;
            at
        })
        .collect()
}
