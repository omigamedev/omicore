//! OmiPrint, a SolidCraft plugin: the printer profile every Omi plugin reads, the test pieces that
//! tune it, and fastener holes that print without support.
//!
//! The geometry, the sketches, the forms, the hardware tables, the support-free shapes and the
//! profile's parameters come from [`omicore`]; OmiPrint adds:
//!
//! - [`entries`]: the commands, `printer` and `fastener`, and the printer form's dialog hook.
//! - [`geom`]: a picked face's frame and how it lies when the part is printed.
//! - [`holes`]: what each kind of fastener hole cuts, in each print orientation.
//! - [`pieces`]: the calibration test pieces.

pub use omicore::{Failure, Host};

pub mod analysis;
pub mod cutting;
pub mod entries;
pub mod geom;
pub mod holes;
pub mod joints;
pub mod mesh;
pub mod neck;
pub mod pieces;

use omicore::manifest;

/// The host commands the plugin may call: the manifest's `runtime.commands`.
pub const COMMANDS: [&str; 36] = [
    "appearance.assign",
    "body.print_face",
    "body.print_faces",
    "body.rename",
    "browser.visibility",
    "component.activate",
    "component.copy_bodies",
    "component.create",
    "component.from_bodies",
    "component.list",
    "document.inspect",
    "inspect.classify_points",
    "inspect.measure",
    "model.edges",
    "model.faces",
    "model.mesh",
    "occurrence.copy",
    "occurrence.ground",
    "occurrence.move",
    "parameters.add",
    "parameters.change",
    "parameters.list",
    "plugin.preview",
    "sketch.inspect",
    "solid.chamfer",
    "solid.combine",
    "solid.extrude",
    "solid.hole",
    "solid.pattern.circular",
    "solid.pattern.rectangular",
    "solid.revolve",
    "solid.sphere",
    "solid.split_body",
    "timeline.add",
    "timeline.delete",
    "timeline.inspect",
];

pub const DESCRIPTION: &str = "3D-printing tools: the printer profile every Omi plugin reads, with test pieces to tune it, and screw holes, insert pockets and nut traps on any face that print without support.";

/// What `plugin.json` says about OmiPrint itself.
pub const META: manifest::Meta = manifest::Meta {
    id: "omiprint",
    name: "OmiPrint",
    version: env!("CARGO_PKG_VERSION"),
    description: DESCRIPTION,
    min_host_version: "0.51.0",
    updates: "omigamedev/omiprint",
    group_icon,
};

/// The ribbon button of the plugin's one group.
fn group_icon(_label: &str) -> &'static str {
    "icons/print.svg"
}

/// The entries whose parts Edit part changes: the printer's test pieces (its profile makes no part),
/// fastener holes, and split pieces. The print check makes nothing to edit.
pub const EDITABLE: [&str; 3] = ["printer", "fastener", "split"];

/// Edit part: omicore's record and Edit flow ([`omicore::edit`]).
pub const EDIT: omicore::edit::Edit = omicore::edit::Edit::new(&META, &EDITABLE, entries::all, entries::execute);

/// `plugin.json`, written from the entries' declarations.
pub fn plugin_json() -> String {
    EDIT.manifest(&COMMANDS, false)
}

omicore::command_plugin!(edit = crate::EDIT, hook = crate::entries::update_fields);

#[cfg(test)]
mod tests;
