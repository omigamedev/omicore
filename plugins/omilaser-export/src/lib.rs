//! OmiLaser Export, a SolidCraft exporter plugin (`formats@0.2`): File › Export › *LightBurn
//! project (.lbrn2)* and *Laser SVG (.svg)*. It writes every laser part of the design in one file,
//! each role on its LightBurn layer: cut C02 red, score C01 blue, engrave C00 black (a fill), notes
//! on the tool layer T1, never cut (plan R3.4), and an engraving jig's artwork on C06 cyan, its
//! output off. The `.lbrn2` carries each layer's cut settings from the design's laser profile; the
//! SVG is in millimetres, its size matching its viewBox. A design laid out on OmiLaser's layout
//! sheets is written from its sheets.
//!
//! SolidCraft allows one kind of entry per plugin, so the exporter is a plugin of its own, apart
//! from OmiLaser, whose commands make the laser parts. An exporter can't read a plugin's own data
//! yet, so the parts are found by their sketches' names:
//!
//! - [`roles`]: the role names, `<part> laser cut` and so on, and their qualifiers;
//! - [`profile`]: the laser profile, OmiLaser's `laser_*` parameters, and LightBurn's layers;
//! - [`read`]: the design's laser parts, their sketches' curves and where the parts lie, its
//!   layout sheets and its jigs' artwork;
//! - [`geom`]: paths, circles and ellipses in mm, and SolidCraft's sketch curves made into them;
//! - [`layout`]: the layout sheets, and the other parts in rows on sheets, or where the design lays
//!   them flat;
//! - [`plan`]: the LightBurn layers a file uses, and which sketch goes on which;
//! - [`lbrn2`] and [`svg`]: the two files;
//! - [`export`]: the export slots and what they run.

pub use omicore::{Failure, Host};

pub mod export;
pub mod geom;
pub mod layout;
pub mod lbrn2;
pub mod plan;
pub mod profile;
pub mod read;
pub mod roles;
pub mod svg;

use omicore::manifest;

/// The host commands the exporter reads the design with: the manifest's `runtime.commands`, all
/// read-only, as SolidCraft requires of an exporter.
pub const COMMANDS: [&str; 4] = ["component.list", "document.inspect", "parameters.list", "sketch.inspect"];

pub const DESCRIPTION: &str = "Exports the design's laser parts as a LightBurn project, each role on its layer with the laser profile's speed and power, or as a laser SVG in millimetres.";

/// What `plugin.json` says about OmiLaser Export itself.
pub const META: manifest::Meta = manifest::Meta {
    id: "omilaser-export",
    name: "OmiLaser Export",
    version: env!("CARGO_PKG_VERSION"),
    description: DESCRIPTION,
    min_host_version: "0.51.0",
    updates: "omigamedev/omilaser-export",
    group_icon: |_| "",
};

/// `plugin.json`, written from the slots' declarations.
pub fn plugin_json() -> String {
    manifest::exporter(&META, &export::slots(), &COMMANDS)
}

omicore::exporter_plugin!(crate::export::export);

#[cfg(test)]
mod tests;
