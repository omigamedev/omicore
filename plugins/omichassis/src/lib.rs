//! OmiChassis, a SolidCraft plugin: the corners and the frame of an RC model. Ball joints, rod
//! ends and links, suspension arms with their pivot mounts, steering knuckles and hub carriers
//! that take OmiWheels' hubs, coil-over shock absorbers, steering linkages solved for the
//! Ackermann you ask for, and the blocks and brackets of the building-block grid that hold them.
//! Every part is a component that prints without supports on its marked face, and the parts that
//! move are joined so SolidCraft's motion moves them.
//!
//! - [`geometry`]: the steering axis and what follows from it: scrub radius, trail, steered camber.
//! - [`ackermann`]: steering linkages in plan view, their angles and their Ackermann percentage.
//! - [`spring`]: coil springs' rates, lengths and plastics.
//! - [`oring`]: O-ring glands: the groove a ring needs to seal, its squeeze, stretch and fill.
//! - [`parts`]: the outlines and profiles the parts are drawn from: balls, cups, pins, arms.
//! - [`entries`]: the commands, each with its form and how it builds what the form asks for.

pub use omicore::{bore, gear, grain, grid, hardware, kit, manifest, model, outline, schema, servo, settings, sketch, wheel, Failure, Host};

pub mod ackermann;
pub mod entries;
pub mod geometry;
pub mod oring;
pub mod parts;
pub mod spring;

/// The host commands the plugin may call: the manifest's `runtime.commands`.
pub const COMMANDS: [&str; 19] = [
    "body.print_face",
    "browser.visibility",
    "component.activate",
    "component.create",
    "component.list",
    "document.inspect",
    "joint.as_built",
    "joint.motion_link",
    "joint.rack_pinion",
    "occurrence.copy",
    "occurrence.move",
    "parameters.list",
    "plugin.preview",
    "solid.coil",
    "solid.cylinder",
    "solid.extrude",
    "solid.revolve",
    "solid.sphere",
    "timeline.add",
];

pub const DESCRIPTION: &str = "The corners and frame of an RC model, printed without supports: ball joints, arms, knuckles, coil-over shocks, steering solved for Ackermann, grid blocks and brackets.";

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

/// The ribbon buttons of the plugin's groups of entries: Corners, and Frame for the grid's blocks
/// and brackets.
fn group_icon(label: &str) -> &'static str {
    if label == "Frame" {
        "icons/frame.svg"
    } else {
        "icons/corners.svg"
    }
}

/// The entries whose parts Edit part changes: all of them.
pub const EDITABLE: [&str; 7] = ["balljoint", "arm", "knuckle", "shock", "steering", "block", "bracket"];

/// Edit part: omicore's record and Edit flow ([`omicore::edit`]) for every entry.
pub const EDIT: omicore::edit::Edit = omicore::edit::Edit::new(&META, &EDITABLE, entries::all, entries::execute);

/// `plugin.json`, written from the entries' declarations.
pub fn plugin_json() -> String {
    EDIT.manifest(&COMMANDS, false)
}

omicore::command_plugin!(edit = crate::EDIT);

#[cfg(test)]
mod tests;
