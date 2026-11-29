//! OmiWheels, a SolidCraft plugin: RC wheel rims, TPU tires and hex hubs to 3D print.
//!
//! Each entry works out its parts' sections and builds them with native sketches and features,
//! every part a component of its own, so the result is ordinary, editable CAD that prints without
//! supports in the orientation it marks. The forms, components and support-free rules come from
//! [`omicore`]; OmiWheels adds:
//!
//! - [`section`]: the wheel classes, the rim's and the tire's sections, the treads and the hexes.
//! - [`entries`]: the commands, `rim`, `tire` and `hub`.

pub use omicore::{manifest, model, outline, schema, sketch, Failure, Host};

pub mod entries;
pub mod section;

/// The host commands the plugin may call: the manifest's `runtime.commands`.
pub const COMMANDS: [&str; 14] = [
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
    "solid.extrude",
    "solid.pattern.circular",
    "solid.revolve",
    "timeline.add",
];

pub const DESCRIPTION: &str = "RC wheels to 3D print, each part a component: rims by class from 1/28 to 1/8 with spokes, dishes and beadlocks, TPU tires with tread and inserts that fit them, and hex hubs and wheel adaptors.";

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

/// Edit part: omicore's record and Edit flow ([`omicore::edit`]) for every entry.
pub const EDIT: omicore::edit::Edit = omicore::edit::Edit::new(&META, &EDITABLE, entries::all, entries::build);

/// `plugin.json`, written from the entries' declarations.
pub fn plugin_json() -> String {
    EDIT.manifest(&COMMANDS, false)
}

omicore::command_plugin!(edit = crate::EDIT);

#[cfg(test)]
mod tests;
