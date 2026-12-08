//! OmiGears, a SolidCraft plugin: gears, gear pairs and gearboxes.
//!
//! Each entry computes its parts' outlines and builds them with native sketches and features, every
//! part in a component of its own, so the result is ordinary, editable CAD. The geometry, the
//! sketches, the forms and the components come from [`omicore`]; OmiGears adds:
//!
//! - [`entries`]: the commands.
//! - [`edit`]: what OmiGears' oldest records mean; omicore keeps the records and runs Edit gear.

// The shared modules, under the names the entries have always used.
pub use omicore::{bore, gear, manifest, mech, model, outline, schema, settings, sketch, tooth, Failure, Host};

pub mod edit;
pub mod entries;

/// The host commands the plugin may call: the manifest's `runtime.commands`.
pub const COMMANDS: [&str; 34] = [
    "body.print_face",
    "body.rename",
    "browser.visibility",
    "component.activate",
    "component.create",
    "component.delete",
    "component.list",
    "component.rename",
    "document.inspect",
    "joint.as_built",
    "joint.delete",
    "joint.drive",
    "joint.gear",
    "joint.list",
    "joint.rack_pinion",
    "occurrence.copy",
    "occurrence.move",
    "parameters.list",
    "plugin.preview",
    "sketch.redefine",
    "sketch.replace",
    "solid.coil",
    "solid.extrude",
    "solid.loft",
    "solid.revolve",
    "solid.sweep",
    "storage.get",
    "storage.patch",
    "timeline.add",
    "timeline.delete",
    "timeline.redefine",
    "timeline.rename",
    "timeline.roll_to",
    "timeline.roll_to_end",
];

pub const DESCRIPTION: &str = "Gears, gear pairs and gearboxes, each part a component: involute, bevel, worm, planetary and cycloidal gears, timing pulleys, sprockets, ratchets and Geneva drives, with bores, hubs and fits for 3D printing.";

/// What `plugin.json` says about OmiGears itself.
pub const META: manifest::Meta = manifest::Meta {
    id: "omigears",
    name: "OmiGears",
    version: env!("CARGO_PKG_VERSION"),
    description: DESCRIPTION,
    min_host_version: "0.51.0",
    updates: "omigamedev/omigears",
    group_icon,
};

/// The ribbon button of each group of entries.
fn group_icon(label: &str) -> &'static str {
    if label == "Gears" {
        "icons/gears.svg"
    } else {
        "icons/drives.svg"
    }
}

/// Every gear entry is editable.
pub const EDITABLE: [&str; 19] = [
    "spur",
    "helical",
    "herringbone",
    "internal",
    "rack",
    "bevel",
    "hypoid",
    "worm",
    "worm-wheel",
    "cycloidal",
    "planetary",
    "planetary-gearbox",
    "gear-train",
    "cycloidal-drive",
    "cycloidal-reducer",
    "pulley",
    "sprocket",
    "ratchet",
    "geneva",
];

/// Edit gear: omicore's record and Edit flow for every gear entry.
pub const EDIT: omicore::edit::Edit = omicore::edit::Edit::new(&META, &EDITABLE, entries::all, entries::build)
    .naming("gear", "Edit gear", "gear", "Gear", edit::HELP, "editing-a-gear")
    .older(edit::older)
    // A gearbox of many planets in many stages is held by a hundred joints: an edit deletes them
    // in one call, so that it stays within a run's 256 host calls.
    .joints_at_once();

/// `plugin.json`, written from the entries' declarations.
pub fn plugin_json() -> String {
    EDIT.manifest(&COMMANDS, false)
}

omicore::command_plugin!(edit = crate::EDIT);

#[cfg(test)]
mod tests;
