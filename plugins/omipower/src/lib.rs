//! OmiPower, a SolidCraft plugin: printed parts round bought electrical parts. Battery holders with
//! contacts sized to your metal parts, motor and servo mounts sized from the makers' drawings, and
//! trays and boxes for packs and electronics. Every part is a component, prints without supports
//! in its marked orientation, and carries holes on the building-block grid.
//!
//! - [`cells`], [`motors`], [`servos`], [`packs`]: the bought parts, from their drawings, and the
//!   checks against them (spring travel, screw depth). Pure data and math, tested natively. The
//!   servos and the motors are omicore's tables: OmiChassis' servo savers share the servos, and
//!   OmiDrive's gearboxes the motors.
//! - [`shapes`]: the 2-D outlines the parts are drawn from.
//! - [`layers`]: the loads the parts carry against their layers, worked out (plan 5.3).
//! - [`entries`]: the commands, each with its form and how it builds what the form asks for.

pub use omicore::{grid, hardware, kit, manifest, model, motor as motors, outline, schema, servo as servos, settings, sketch, Failure, Host};

pub mod cells;
pub mod entries;
pub mod layers;
pub mod packs;
pub mod shapes;

/// The host commands the plugin may call: the manifest's `runtime.commands`.
pub const COMMANDS: [&str; 15] = [
    "body.print_face",
    "browser.visibility",
    "component.activate",
    "component.create",
    "component.list",
    "document.inspect",
    "joint.as_built",
    "occurrence.move",
    "parameters.list",
    "plugin.preview",
    "solid.box",
    "solid.chamfer",
    "solid.cylinder",
    "solid.extrude",
    "timeline.add",
];

pub const DESCRIPTION: &str = "Battery holders with contacts sized to your metal parts and a spring check, motor mounts with mesh slots and a screw-depth check, servo mounts and horns, and LiPo trays: printed without supports, on the building-block grid.";

/// What `plugin.json` says about OmiPower itself.
pub const META: manifest::Meta = manifest::Meta {
    id: "omipower",
    name: "OmiPower",
    version: env!("CARGO_PKG_VERSION"),
    description: DESCRIPTION,
    min_host_version: "0.51.0",
    updates: "omigamedev/omipower",
    group_icon,
};

/// The ribbon button of each group of entries.
fn group_icon(label: &str) -> &'static str {
    match label {
        "Mounts" => "icons/mounts.svg",
        _ => "icons/power.svg",
    }
}

/// The entries whose parts Edit part changes: all of them.
pub const EDITABLE: [&str; 4] = ["battery", "tray", "motor-mount", "servo-mount"];

/// Edit part: omicore's record and Edit flow ([`omicore::edit`]) for every entry, reading older
/// records as they were made ([`older`]).
pub const EDIT: omicore::edit::Edit = omicore::edit::Edit::new(&META, &EDITABLE, entries::all, entries::execute).older(older);

/// What a record of an older format meant ([`omicore::edit::Older`]). Format 5 or less: a motor
/// clamp whose lips a script left out had 20° lips, the default then; it keeps them, and the edit
/// says how to have the steepest its walls take. A TT's cradle, which has no lips, is left as it is.
pub fn older(entry: &str, format: u64, map: &mut serde_json::Map<String, serde_json::Value>, _: &omicore::schema::Entry) -> Option<String> {
    let motor = map.get("motor").and_then(serde_json::Value::as_str).unwrap_or("540");
    let lipped = motors::motor(motor).is_none_or(|m| !matches!(m.kind, motors::Kind::Tt | motors::Kind::Outrunner));
    let clamp = entry == "motor-mount" && map.get("style").and_then(serde_json::Value::as_str) == Some("clamp") && lipped;
    if format >= 6 || !clamp || map.contains_key("lips") {
        return None;
    }
    map.insert("lips".into(), serde_json::json!(20.0));
    Some("the clamp keeps its 20° lips, the default when it was made: set Snap lips to -1 for the steepest its walls take with the motor's knock, shallower in PLA, ABS, ASA and PC".into())
}

/// `plugin.json`, written from the entries' declarations.
pub fn plugin_json() -> String {
    EDIT.manifest(&COMMANDS, false)
}

omicore::command_plugin!(edit = crate::EDIT);

#[cfg(test)]
mod tests;
