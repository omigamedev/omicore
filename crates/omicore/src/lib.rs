//! omicore: the shared code of the Omi plugins for SolidCraft.
//!
//! Every Omi plugin is a crate under `plugins/` that compiles this one in. A plugin's entries
//! compute their parts' outlines and build them with native sketches and features, every part in a
//! component of its own, so the result is ordinary, editable CAD.
//!
//! - [`outline`], [`gear`], [`tooth`], [`mech`]: the geometry. Pure math, no host calls, tested
//!   natively.
//! - [`kit`]: support-free shapes: teardrops, hanging holes, flat-topped hexes and their rules.
//! - [`grain`]: layer lines: each printed body's loads against the way its layers run, judged
//!   strong, mitigated or weak.
//! - [`grid`]: the building-block grid every mount and holder carries: the Omi grid and the toy grid.
//! - [`sketch`]: a whole sketch as one `timeline.add` command.
//! - [`schema`], [`manifest`]: the forms, declared once; a plugin's `plugin.json` is written from
//!   them.
//! - [`model`]: one run's components, placements and joints.
//! - [`bore`]: bores, hubs and fits.
//! - [`shaft`]: shafts: the standard ones, their sections and bores printed lying down, E-clips.
//! - [`battery`]: cells, each with its largest and smallest envelope, and the packs and
//!   electronics a tray holds.
//! - [`balljoint`]: the bought pivot balls, the threads of the rod ends and turnbuckles that link
//!   them, and the hinge pins arms swing on.
//! - [`hardware`]: screws, nuts, heat-set inserts and bearings, and the holes printed for them.
//! - [`wheel`], [`servo`] and [`motor`]: the bought wheel hexes, the servo classes and their
//!   splines, and the motors' faces, which parts made by different plugins fit together by.
//! - [`mesh`]: a body's triangle mesh (`model.mesh`) and what checks measure on it: undercuts and
//!   overhangs, the volume either side of a plane, local high and low places, thicknesses.
//! - [`settings`]: the scale and the printer profile every plugin reads from the design.
//! - [`edit`]: the record every run leaves in the design, and the `edit` entry that reopens a
//!   part's form and changes the part in place.
//! - [`command_plugin!`]: the WebAssembly component a command plugin exports;
//!   [`exporter_plugin!`]: an exporter's (File › Export), whose manifest
//!   [`manifest::exporter`] writes.
//! - `fake`: a fake SolidCraft host for the plugins' native tests, with the `fake` feature.

pub mod balljoint;
pub mod battery;
pub mod bore;
pub mod edit;
#[cfg(any(test, feature = "fake"))]
pub mod fake;
pub mod gear;
pub mod grain;
pub mod grid;
pub mod hardware;
pub mod kit;
pub mod laser;
pub mod manifest;
pub mod mech;
pub mod mesh;
pub mod model;
pub mod motor;
pub mod outline;
pub mod schema;
pub mod servo;
pub mod settings;
pub mod shaft;
pub mod sketch;
pub mod tooth;
pub mod wheel;

use serde_json::Value;

/// A failure reported back to the host, mirroring the WIT `plugin-error` cases we use.
#[derive(Debug)]
pub enum Failure {
    Input(&'static str, String),
    Command(String, String),
    Cancelled,
    /// The input is valid, but the plugin does not handle it: a design with nothing it can write,
    /// say. The text says what, in the user's words; SolidCraft shows it with the plugin's name.
    Unsupported(String),
}

/// How much a message logged with [`Host::log`] matters: SolidCraft's Messages panel shows each,
/// and an edit's status line ends with the last warning or error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Info,
    Warn,
    Error,
}

/// The host calls a plugin needs. Lets the entries run in native tests with a fake host.
pub trait Host {
    fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure>;
    fn progress(&mut self, fraction: f32, message: &str);
    fn cancelled(&mut self) -> bool;
    /// Asks SolidCraft to open `entry`'s form filled with `params` once this run succeeds.
    fn open_form(&mut self, entry: &str, params: &Value) -> Result<(), Failure>;
    /// A line for SolidCraft's Messages panel: a run started from a form adds each line there,
    /// and a script's reply lists them. A host that keeps no messages drops it.
    fn log(&mut self, _level: Level, _message: &str) {}
    /// Up to `len` bytes (at most 1 MiB) of the plugin's own data in the design, its main
    /// document as saved JSON, from `offset` (`storage.get-document`): fewer at its end, none past
    /// it or when there is none. `storage.get` hands the document over whole, and SolidCraft fails
    /// a run whose command result is over 1 MiB, so [`edit`] reads its records this way. A host
    /// that keeps no data answers none.
    fn read_data(&mut self, _offset: u64, _len: u32) -> Result<Vec<u8>, Failure> {
        Ok(Vec::new())
    }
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
/// A plugin whose forms ask it for their defaults (an entry with `hook`, capability `dialog@0.1`)
/// names its hook too, and is built in the world `command-dialog-plugin`: SolidCraft calls
/// `$hook(&mut host, entry, &values)` with the form's values as they are, and the hook returns its
/// patches, `{field: {default, value, hint, …}}`. The host runs only read commands in it.
///
/// ```ignore
/// omicore::command_plugin!(crate::entries::execute, hook = crate::entries::update_fields);
/// ```
///
/// A plugin whose parts stay editable names its [`edit::Edit`] declaration instead of its
/// dispatcher: the declaration runs the entries, records their runs and answers the `edit` entry,
/// and its hook ([`edit::Edit::hook`]) answers an edit's form and script with the recorded inputs
/// around the plugin's own.
///
/// ```ignore
/// omicore::command_plugin!(edit = crate::EDIT);
/// omicore::command_plugin!(edit = crate::EDIT, hook = crate::entries::update_fields);
/// ```
///
/// The plugin crate depends on `serde_json`, and on `wit-bindgen` for `wasm32`; the WIT files are
/// the workspace's `wit/`, two folders up from the plugin crate (`plugins/<id>/`).
#[macro_export]
macro_rules! command_plugin {
    (edit = $edit:path) => {
        $crate::command_plugin!(@world "command-plugin", (|host: &mut dyn $crate::Host, entry: &str, params: &serde_json::Value| $edit.execute(host, entry, params)),);
    };
    (edit = $edit:path, hook = $hook:path) => {
        $crate::command_plugin!(
            @world "command-dialog-plugin",
            (|host: &mut dyn $crate::Host, entry: &str, params: &serde_json::Value| $edit.execute(host, entry, params)),
            (|host: &mut dyn $crate::Host, entry: &str, values: &serde_json::Value| $edit.hook(host, entry, values, $hook))
        );
    };
    ($execute:path) => {
        $crate::command_plugin!(@world "command-plugin", ($execute),);
    };
    ($execute:path, hook = $hook:path) => {
        $crate::command_plugin!(@world "command-dialog-plugin", ($execute), ($hook));
    };
    (@world $world:literal, ($execute:expr), $(($hook:expr))?) => {
        #[cfg(target_arch = "wasm32")]
        mod component {
            wit_bindgen::generate!({ world: $world, path: "../../wit" });

            use craft::plugin::types::{CommandFailure, FieldFailure, PluginError};
            use craft::plugin::{commands, control, forms, log, storage};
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
                fn log(&mut self, level: $crate::Level, message: &str) {
                    let level = match level {
                        $crate::Level::Info => log::Level::Info,
                        $crate::Level::Warn => log::Level::Warn,
                        $crate::Level::Error => log::Level::Error,
                    };
                    log::log(level, message);
                }
                fn read_data(&mut self, offset: u64, len: u32) -> Result<Vec<u8>, Failure> {
                    storage::get_document(None, offset, len).map_err(|e| Failure::Command("storage.get-document".into(), format!("{e:?}")))
                }
            }

            /// A JSON object the host sent, or the WIT error for one that does not parse.
            fn parse(field: &str, text: &str) -> Result<Value, PluginError> {
                serde_json::from_str(text).map_err(|e| PluginError::InvalidInput(FieldFailure { field: field.into(), reason: e.to_string() }))
            }

            /// A run's result as the WIT gives it.
            fn reply(result: Result<Value, Failure>) -> Result<String, PluginError> {
                match result {
                    Ok(v) => Ok(v.to_string()),
                    Err(Failure::Input(field, reason)) => Err(PluginError::InvalidInput(FieldFailure { field: field.into(), reason })),
                    Err(Failure::Command(command, reason)) => {
                        log::log(log::Level::Error, &format!("{command} failed: {reason}"));
                        Err(PluginError::CommandFailed(CommandFailure { command, reason }))
                    }
                    Err(Failure::Cancelled) => Err(PluginError::Cancelled),
                    Err(Failure::Unsupported(reason)) => Err(PluginError::Unsupported(reason)),
                }
            }

            struct Plugin;
            impl exports::craft::plugin::entry::Guest for Plugin {
                fn execute(entry: String, params: String) -> Result<String, PluginError> {
                    let params = parse("params", &params)?;
                    reply(($execute)(&mut Wasm, &entry, &params))
                }
            }

            $(
                impl exports::craft::plugin::dialog_provider::Guest for Plugin {
                    fn update_fields(entry: String, values: String) -> Result<String, PluginError> {
                        let values = parse("values", &values)?;
                        reply(($hook)(&mut Wasm, &entry, &values))
                    }
                }
            )?

            export!(Plugin);
        }
    };
}

/// The WebAssembly component of an exporter plugin (`craft:plugin@0.2.0`, world
/// `exporter-plugin`, capability `formats@0.2`): `export-file(slot, options)` parses the options
/// the slot's form gave, runs `$export(&mut host, slot, &options)` and hands its bytes to
/// SolidCraft, which writes them where the user chose. Call it once, at the plugin crate's root:
///
/// ```ignore
/// omicore::exporter_plugin!(crate::export::export);
/// ```
///
/// An exporter reads the design through the read-only commands its manifest lists, on a copy of
/// the design that is thrown away; it reaches no file and opens no form, so its host's
/// [`Host::open_form`] fails. Its log lines go to SolidCraft's log only: what the user must read
/// goes in the file it writes. The plugin crate depends on `serde_json`, and on `wit-bindgen` for
/// `wasm32`; the WIT files are the workspace's `wit/`, two folders up from the plugin crate.
#[macro_export]
macro_rules! exporter_plugin {
    ($export:path) => {
        #[cfg(target_arch = "wasm32")]
        mod component {
            wit_bindgen::generate!({ world: "exporter-plugin", path: "../../wit" });

            use craft::plugin::types::{CommandFailure, FieldFailure, PluginError};
            use craft::plugin::{commands, control, log};
            use serde_json::Value;
            use $crate::{Failure, Host};

            struct Wasm;
            impl Host for Wasm {
                fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
                    match commands::run(command, &args.to_string()) {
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
                fn open_form(&mut self, _entry: &str, _params: &Value) -> Result<(), Failure> {
                    Err(Failure::Command("forms.open".into(), "an exporter opens no form".into()))
                }
                fn log(&mut self, level: $crate::Level, message: &str) {
                    let level = match level {
                        $crate::Level::Info => log::Level::Info,
                        $crate::Level::Warn => log::Level::Warn,
                        $crate::Level::Error => log::Level::Error,
                    };
                    log::log(level, message);
                }
            }

            struct Plugin;
            impl exports::craft::plugin::formats_provider::Guest for Plugin {
                fn export_file(slot: String, options: String) -> Result<Vec<u8>, PluginError> {
                    let options: Value = serde_json::from_str(&options)
                        .map_err(|e| PluginError::InvalidInput(FieldFailure { field: "options".into(), reason: e.to_string() }))?;
                    match $export(&mut Wasm, &slot, &options) {
                        Ok(bytes) => Ok(bytes),
                        Err(Failure::Input(field, reason)) => Err(PluginError::InvalidInput(FieldFailure { field: field.into(), reason })),
                        Err(Failure::Command(command, reason)) => {
                            log::log(log::Level::Error, &format!("{command} failed: {reason}"));
                            Err(PluginError::CommandFailed(CommandFailure { command, reason }))
                        }
                        Err(Failure::Cancelled) => Err(PluginError::Cancelled),
                        Err(Failure::Unsupported(reason)) => Err(PluginError::Unsupported(reason)),
                    }
                }
            }

            export!(Plugin);
        }
    };
}
