//! OmiWheels, a SolidCraft plugin: RC wheel rims, TPU tires, hex hubs and track systems to 3D
//! print.
//!
//! Each entry works out its parts' sections and builds them with native sketches and features,
//! every part a component of its own, so the result is ordinary, editable CAD that prints without
//! supports in the orientation it marks. The forms, components and support-free rules come from
//! [`omicore`]; OmiWheels adds:
//!
//! - [`section`]: the wheel classes, the rim's and the tire's sections, the treads and the hexes.
//! - [`track`]: the track's links, sprocket teeth, loop, wheels and tensioner.
//! - [`entries`]: the commands, `rim`, `tire`, `hub` and `track`.

pub use omicore::{manifest, model, outline, schema, sketch, Failure, Host};

pub mod entries;
pub mod section;
pub mod track;

/// The host commands the plugin may call: the manifest's `runtime.commands`.
pub const COMMANDS: [&str; 17] = [
    "body.print_face",
    "browser.visibility",
    "component.activate",
    "component.create",
    "component.list",
    "document.inspect",
    "joint.as_built",
    "joint.gear",
    "occurrence.copy",
    "occurrence.move",
    "parameters.list",
    "plugin.preview",
    "solid.extrude",
    "solid.pattern.circular",
    "solid.pattern.rectangular",
    "solid.revolve",
    "timeline.add",
];

/// The manifest's one-line description: SolidCraft takes at most 240 characters.
pub const DESCRIPTION: &str = "RC wheels and tracks to 3D print, each part a component: rims from 1/28 to 1/8 with spokes, dishes and beadlocks, TPU tires that fit them, hex hubs and wheel adaptors, and track systems with sprockets, idlers and road wheels.";

/// What `plugin.json` says about OmiWheels itself.
pub const META: manifest::Meta = manifest::Meta {
    id: "omiwheels",
    name: "OmiWheels",
    version: env!("CARGO_PKG_VERSION"),
    description: DESCRIPTION,
    min_host_version: "0.51.0",
    updates: "omigamedev/omiwheels",
    group_icon,
};

/// The ribbon button of the plugin's one group of entries.
fn group_icon(_: &str) -> &'static str {
    "icons/wheels.svg"
}

/// The entries whose parts Edit part changes: all of them.
pub const EDITABLE: [&str; 3] = ["rim", "tire", "hub"];

/// Edit part: omicore's record and Edit flow ([`omicore::edit`]) for every entry, reading older
/// records as they were made ([`older`]).
pub const EDIT: omicore::edit::Edit = omicore::edit::Edit::new(&META, &EDITABLE, entries::all, entries::build).older(older);

/// What a record of an older format meant ([`omicore::edit::Older`]). Format 3 or less: a tire (or
/// a rim that built its tire) whose insert a script left out had a printed one, the default then;
/// it keeps it, and the edit says how to make it chambered.
pub fn older(entry: &str, format: u64, map: &mut serde_json::Map<String, serde_json::Value>, _: &omicore::schema::Entry) -> Option<String> {
    let tire = entry == "tire" || (entry == "rim" && map.get("tire").and_then(serde_json::Value::as_bool) == Some(true));
    if format >= 4 || !tire || map.contains_key("insert") {
        return None;
    }
    map.insert("insert".into(), serde_json::json!("printed"));
    Some("the tire keeps its printed insert, the default when it was made (printed solid when too small for one): choose Insert: None, chambers and spokes, for the lighter chambered tire".into())
}

/// `plugin.json`, written from the entries' declarations.
pub fn plugin_json() -> String {
    EDIT.manifest(&COMMANDS, false)
}

omicore::command_plugin!(edit = crate::EDIT);

#[cfg(test)]
mod tests;
