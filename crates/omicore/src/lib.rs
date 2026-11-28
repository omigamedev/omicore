//! omicore: the shared code of the Omi plugins for SolidCraft.
//!
//! Every Omi plugin is a crate under `plugins/` that compiles this one in. A plugin's entries
//! compute their parts' outlines and build them with native sketches and features, every part in a
//! component of its own, so the result is ordinary, editable CAD.
//!
//! - [`outline`], [`gear`], [`tooth`], [`mech`]: the geometry. Pure math, no host calls, tested
//!   natively.
//! - [`kit`]: support-free shapes: teardrops, hanging holes, flat-topped hexes and their rules.
//! - [`grid`]: the building-block grid every mount and holder carries: the Omi grid and the toy grid.
//! - [`sketch`]: a whole sketch as one `timeline.add` command.
//! - [`schema`], [`manifest`]: the forms, declared once; a plugin's `plugin.json` is written from
//!   them.
//! - [`model`]: one run's components, placements and joints.
//! - [`bore`]: bores, hubs and fits.
//! - [`hardware`]: screws, nuts, heat-set inserts and bearings, and the holes printed for them.
//! - [`settings`]: the scale and the printer profile every plugin reads from the design.
//! - [`command_plugin!`]: the WebAssembly component a command plugin exports.
//! - `fake`: a fake SolidCraft host for the plugins' native tests, with the `fake` feature.

pub mod bore;
#[cfg(any(test, feature = "fake"))]
pub mod fake;
pub mod gear;
pub mod grid;
pub mod hardware;
pub mod kit;
pub mod manifest;
pub mod mech;
pub mod model;
pub mod outline;
pub mod schema;
pub mod settings;
pub mod sketch;
pub mod tooth;

use serde_json::Value;

/// A failure reported back to the host, mirroring the WIT `plugin-error` cases we use.
#[derive(Debug)]
pub enum Failure {
    Input(&'static str, String),
    Command(String, String),
    Cancelled,
}

/// The host calls a plugin needs. Lets the entries run in native tests with a fake host.
pub trait Host {
    fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure>;
    fn progress(&mut self, fraction: f32, message: &str);
    fn cancelled(&mut self) -> bool;
    /// Asks SolidCraft to open `entry`'s form filled with `params` once this run succeeds.
    fn open_form(&mut self, entry: &str, params: &Value) -> Result<(), Failure>;
}

/// Commands whose replies the plugins never read. An editing command's reply can list thousands
/// of ids: not worth parsing.
pub const UNREAD: [&str; 12] = [
    "browser.visibility",
    "sketch.replace",
    "sketch.redefine",
    "timeline.redefine",
    "timeline.rename",
    "timeline.delete",
    "body.rename",
    "component.rename",
    "component.activate",
    "timeline.roll_to",
    "timeline.roll_to_end",
    "storage.patch",
];

/// The WebAssembly component of a command plugin (`craft:plugin@0.2.0`, world `command-plugin`):
/// `execute(entry, params)` parses the parameters, runs `$execute(&mut host, entry, &params)` and
/// maps its [`Failure`] to the WIT error. Call it once, at the plugin crate's root:
///
/// ```ignore
/// omicore::command_plugin!(crate::edit::execute);
/// ```
///
/// The plugin crate depends on `serde_json`, and on `wit-bindgen` for `wasm32`; the WIT files are
/// the workspace's `wit/`, two folders up from the plugin crate (`plugins/<id>/`).
#[macro_export]
macro_rules! command_plugin {
    ($execute:path) => {
        #[cfg(target_arch = "wasm32")]
        mod component {
            wit_bindgen::generate!({ world: "command-plugin", path: "../../wit" });

            use craft::plugin::types::{CommandFailure, FieldFailure, PluginError};
            use craft::plugin::{commands, control, forms, log};
            use serde_json::Value;
            use $crate::{Failure, Host};

            struct Wasm;
            impl Host for Wasm {
                fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
                    match commands::run(command, &args.to_string()) {
                        Ok(_) if $crate::UNREAD.contains(&command) => Ok(Value::Null),
                        Ok(text) => Ok(serde_json::from_str(&text).unwrap_or(Value::Null)),
                        Err(e) => Err(Failure::Command(command.to_string(), format!("{e:?}"))),
                    }
                }
                fn progress(&mut self, fraction: f32, message: &str) {
                    control::progress(fraction, message);
                }
                fn cancelled(&mut self) -> bool {
                    control::cancelled()
                }
                fn open_form(&mut self, entry: &str, params: &Value) -> Result<(), Failure> {
                    forms::open(entry, &params.to_string()).map_err(|e| Failure::Command("forms.open".into(), format!("{e:?}")))
                }
            }

            struct Plugin;
            impl exports::craft::plugin::entry::Guest for Plugin {
                fn execute(entry: String, params: String) -> Result<String, PluginError> {
                    let params: Value = serde_json::from_str(&params).map_err(|e| {
                        PluginError::InvalidInput(FieldFailure { field: "params".into(), reason: e.to_string() })
                    })?;
                    match $execute(&mut Wasm, &entry, &params) {
                        Ok(v) => Ok(v.to_string()),
                        Err(Failure::Input(field, reason)) => {
                            Err(PluginError::InvalidInput(FieldFailure { field: field.into(), reason }))
                        }
                        Err(Failure::Command(command, reason)) => {
                            log::log(log::Level::Error, &format!("{command} failed: {reason}"));
                            Err(PluginError::CommandFailed(CommandFailure { command, reason }))
                        }
                        Err(Failure::Cancelled) => Err(PluginError::Cancelled),
                    }
                }
            }

            export!(Plugin);
        }
    };
}
