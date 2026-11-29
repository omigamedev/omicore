//! OmiLaser, a SolidCraft plugin: parts cut and engraved from sheet on a laser, a blue diode by
//! default. The laser profile and the test pieces that tune it; grid plates that bolt to the
//! printed Omi parts, decks with servo and strap slots, gaskets and pads from a face, and trim
//! templates for Lexan bodies; and boxes with finger, tab-and-slot or T-slot joints.
//!
//! Every part is a sheet body with its cut, score and engrave lines kept in role sketches that
//! OmiLaser Export finds by their names ([`omicore::laser`]); the profile, the kerf, the boxes'
//! panels and the font are omicore's. OmiLaser adds:
//!
//! - [`pieces`]: the test pieces: the kerf comb, the fit ladder, the hole gauge, the finger-joint
//!   pair and the engraving grid.
//! - [`plates`]: grid plates and decks, and outlines read from a face, a sketch or a body's
//!   silhouette.
//! - [`gearing`]: gears cut from sheet, each layer of a laminated or stepped stack on its pins.
//! - [`pockets`]: an engraving jig's pockets, the footprint of a printed part, and their grid.
//! - [`nest`]: parts laid out on sheets, on shelves by their boxes.
//! - [`sketches`]: sketches read back as `sketch.inspect` gives them.
//! - [`dxf`]: the LightBurn DXF profile for SolidCraft's own flat-pattern export.
//! - [`entries`]: the commands, `laser`, `plate`, `box`, `gear-plate`, `engrave-jig` and
//!   `layout`, and the laser form's dialog hook.

pub use omicore::{Failure, Host};

pub mod dxf;
pub mod entries;
pub mod gearing;
pub mod nest;
pub mod pieces;
pub mod plates;
pub mod pockets;
pub mod sketches;

use omicore::manifest;

/// The host commands the plugin may call: the manifest's `runtime.commands`.
pub const COMMANDS: [&str; 27] = [
    "body.print_face",
    "browser.visibility",
    "component.activate",
    "component.create",
    "component.list",
    "document.inspect",
    "inspect.measure",
    "joint.as_built",
    "model.edges",
    "model.faces",
    "model.mesh",
    "occurrence.copy",
    "occurrence.move",
    "parameters.add",
    "parameters.change",
    "parameters.list",
    "plugin.preview",
    "sheet.manage_rules",
    "sheet.recognize",
    "sketch.create",
    "sketch.finish",
    "sketch.inspect",
    "sketch.project",
    "solid.combine",
    "solid.extrude",
    "timeline.add",
    "timeline.delete",
];

pub const DESCRIPTION: &str = "Parts cut and engraved from sheet on a diode laser: the laser profile and its test pieces, grid plates, decks, gaskets and Lexan trim templates, and finger-jointed, tab-and-slot and T-slot boxes, the kerf made up.";

/// What `plugin.json` says about OmiLaser itself.
pub const META: manifest::Meta = manifest::Meta {
    id: "omilaser",
    name: "OmiLaser",
    version: env!("CARGO_PKG_VERSION"),
    description: DESCRIPTION,
    min_host_version: "0.51.0",
    updates: "omigamedev/omilaser",
    group_icon,
};

/// The ribbon button of the plugin's one group.
fn group_icon(_label: &str) -> &'static str {
    "icons/laser-group.svg"
}

/// `plugin.json`, written from the entries' declarations.
pub fn plugin_json() -> String {
    manifest::manifest(&META, &entries::all(), &COMMANDS, false)
}

omicore::command_plugin!(crate::entries::execute, hook = crate::entries::update_fields);

#[cfg(test)]
mod tests;
