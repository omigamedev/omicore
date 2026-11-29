//! OmiDrive, a SolidCraft plugin: the driveline of a printed RC model or robot. Shafts, universal
//! joints, couplings, bearings and adaptors, each part a component of its own that prints without
//! supports in the orientation it marks, joined so that SolidCraft's motion turns and slides it.
//!
//! The forms, components, fits and support-free rules come from [`omicore`]; OmiDrive adds:
//!
//! - [`cardan`]: the universal joint's motion: its output angle and speed at a bend, and the
//!   largest bend its parts clear.
//! - [`entries`]: the commands, `shaft`, `ujoint`, `coupling`, `bearing`, `adaptor`,
//!   `differential`, `gearbox` and `axle`, each editable through Edit part ([`EDIT`]).

pub use omicore::{bore, grid, hardware, kit, manifest, model, outline, schema, settings, shaft, sketch, Failure, Host};

pub mod cardan;
pub mod drive;
pub mod entries;

/// The host commands the plugin may call: the manifest's `runtime.commands`.
pub const COMMANDS: [&str; 19] = [
    "body.print_face",
    "browser.visibility",
    "component.activate",
    "component.create",
    "component.list",
    "document.inspect",
    "joint.as_built",
    "joint.gear",
    "joint.rigid_group",
    "occurrence.copy",
    "occurrence.move",
    "parameters.list",
    "plugin.preview",
    "shaft_spline.insert",
    "solid.coil",
    "solid.extrude",
    "solid.loft",
    "solid.revolve",
    "timeline.add",
];

pub const DESCRIPTION: &str = "The driveline of a printed RC model or robot, each part a component that prints without supports: shafts of seven profiles and telescoping pairs, universal joints, couplings, bearings and adaptors, joined so they turn.";

/// What `plugin.json` says about OmiDrive itself.
pub const META: manifest::Meta = manifest::Meta {
    id: "omidrive",
    name: "OmiDrive",
    version: env!("CARGO_PKG_VERSION"),
    description: DESCRIPTION,
    min_host_version: "0.51.0",
    updates: "omigamedev/omidrive",
    group_icon,
};

/// The ribbon button of the plugin's one group of entries.
fn group_icon(_: &str) -> &'static str {
    "icons/drive.svg"
}

/// The entries whose parts Edit part changes: all of them.
pub const EDITABLE: [&str; 8] = ["shaft", "ujoint", "coupling", "bearing", "adaptor", "differential", "gearbox", "axle"];

/// Edit part: omicore's record and Edit flow ([`omicore::edit`]) for every entry. Its joints go in
/// one call: a gearbox's or an axle's rigid groups hold many parts. A gear drawn with other teeth
/// (its bore in the same sketch) has its extrude redefined, so that SolidCraft finds its profile.
pub const EDIT: omicore::edit::Edit = omicore::edit::Edit::new(&META, &EDITABLE, entries::all, entries::execute).joints_at_once().redefine_reshaped();

/// `plugin.json`, written from the entries' declarations.
pub fn plugin_json() -> String {
    EDIT.manifest(&COMMANDS, false)
}

omicore::command_plugin!(edit = crate::EDIT);

#[cfg(test)]
mod tests;
