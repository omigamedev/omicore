//! OmiMold, a SolidCraft plugin: moulds for casting resin and rubber. Rigid moulds printed in two
//! to four pieces round any body, to cast in directly; boxes to pour silicone round a printed
//! master; ring moulds for tires; and a read-only check of a part against its mould.
//!
//! The forms, components, sketches, meshes, print faces and support-free shapes come from
//! [`omicore`]; OmiMold adds:
//!
//! - [`materials`]: the casting materials (Smooth-On's data, with sources), how much of each to
//!   mix, and how each goes with the mould it is cast in.
//! - [`geom`]: a mould's frame and planes, where it parts, where air gathers and resin goes in,
//!   and a tire's axis and fill.
//! - [`entries`]: the commands, `mold`, `mold-box`, `ring-mold` and `mold-check`.

pub use omicore::{Failure, Host};

pub mod entries;
pub mod geom;
pub mod materials;

use omicore::manifest;

/// The host commands the plugin may call: the manifest's `runtime.commands`.
pub const COMMANDS: [&str; 22] = [
    "body.print_face",
    "body.print_faces",
    "browser.visibility",
    "component.activate",
    "component.create",
    "component.list",
    "document.inspect",
    "inspect.classify_points",
    "inspect.measure",
    "model.faces",
    "model.mesh",
    "parameters.list",
    "plugin.preview",
    "solid.combine",
    "solid.cone",
    "solid.extrude",
    "solid.finger_joint",
    "solid.move",
    "solid.revolve",
    "solid.scale",
    "solid.sphere",
    "timeline.add",
];

pub const DESCRIPTION: &str = "Molds for casting resin and rubber: two-part printed molds round any body, with keys, sprue, vents and clamp screws; silicone mold boxes round a printed master; ring molds for tires; and a mold check.";

/// What `plugin.json` says about OmiMold itself.
pub const META: manifest::Meta = manifest::Meta {
    id: "omimold",
    name: "OmiMold",
    version: env!("CARGO_PKG_VERSION"),
    description: DESCRIPTION,
    min_host_version: "0.51.0",
    updates: "omigamedev/omimold",
    group_icon,
};

/// The ribbon button of the plugin's one group.
fn group_icon(_label: &str) -> &'static str {
    "icons/molds.svg"
}

/// The entries whose parts Edit part changes: the moulds, the mould boxes and the ring moulds. The
/// mould check reads the design and makes nothing to edit.
pub const EDITABLE: [&str; 3] = ["mold", "mold-box", "ring-mold"];

/// Edit part: omicore's record and Edit flow ([`omicore::edit`]).
pub const EDIT: omicore::edit::Edit = omicore::edit::Edit::new(&META, &EDITABLE, entries::all, entries::execute);

/// `plugin.json`, written from the entries' declarations.
pub fn plugin_json() -> String {
    EDIT.manifest(&COMMANDS, false)
}

omicore::command_plugin!(edit = crate::EDIT);

#[cfg(test)]
mod tests;
