//! OmiChassis, a SolidCraft plugin: the corners of an RC model. Ball joints, rod ends and links,
//! suspension arms with their pivot mounts, steering knuckles and hub carriers that take
//! OmiWheels' hubs, and steering linkages solved for the Ackermann you ask for, driven from a
//! servo through a printed servo saver. Every part is a component that prints without supports
//! on its marked face, and the parts that move are joined so SolidCraft's motion moves them.
//!
//! - [`geometry`]: the steering axis and what follows from it: scrub radius, trail, steered camber.
//! - [`ackermann`]: steering linkages in plan view, their angles and their Ackermann percentage.
//! - [`parts`]: the outlines and profiles the parts are drawn from: balls, cups, pins, arms.
//! - [`entries`]: the commands, each with its form and how it builds what the form asks for.

pub use omicore::{bore, gear, grid, hardware, kit, manifest, model, outline, schema, servo, settings, sketch, wheel, Failure, Host};

pub mod ackermann;
pub mod entries;
pub mod geometry;
pub mod parts;

/// The host commands the plugin may call: the manifest's `runtime.commands`.
pub const COMMANDS: [&str; 17] = [
    "body.print_face",
    "browser.visibility",
    "component.activate",
    "component.create",
    "component.list",
    "document.inspect",
    "joint.as_built",
    "joint.rack_pinion",
    "occurrence.copy",
    "occurrence.move",
    "parameters.list",
    "plugin.preview",
    "solid.cylinder",
    "solid.extrude",
    "solid.revolve",
    "solid.sphere",
    "timeline.add",
];

pub const DESCRIPTION: &str = "The corners of an RC model, printed without supports: ball joints, rod ends and links, suspension arms with pivot mounts, steering knuckles for OmiWheels' hubs, and steering solved for Ackermann.";

/// What `plugin.json` says about OmiChassis itself.
pub const META: manifest::Meta = manifest::Meta {
    id: "omichassis",
    name: "OmiChassis",
    version: env!("CARGO_PKG_VERSION"),
    description: DESCRIPTION,
    min_host_version: "0.51.0",
    updates: "omigamedev/omichassis",
    group_icon,
};

/// The ribbon button of the plugin's one group of entries, Corners.
fn group_icon(_: &str) -> &'static str {
    "icons/corners.svg"
}

/// `plugin.json`, written from the entries' declarations.
pub fn plugin_json() -> String {
    manifest::manifest(&META, &entries::all(), &COMMANDS, false)
}

omicore::command_plugin!(crate::entries::execute);

#[cfg(test)]
mod tests;
