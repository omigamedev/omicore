//! Gears that stay editable, with omicore's record and Edit flow ([`omicore::edit`]).
//!
//! Every run of a gear entry records what it made in the design's OmiGears data, and **Edit gear**
//! reopens the form of the gear picked, filled with the inputs it was made with; applying the form
//! changes the gear in place. OmiGears adds what records written before gears were parts mean:
//! OmiGears 0.50.2 drew every gear in the design itself, as it was given, unjoined.

use crate::schema::Entry;
use serde_json::{json, Map, Value};

/// The `edit` entry's words: Edit gear, picking a gear.
pub const HELP: &str = "The gear to change: pick its body or one of its faces, and its own form opens with the inputs it was made with";

/// What a record from before parts (OmiGears 0.50.2) meant, spelled out: backlash and bores were
/// drawn as given, roots were sharp, nothing was joined, and a mate was built only where asked.
pub fn older(entry: &str, map: &mut Map<String, Value>, declared: &Entry) {
    let recorded = map.clone();
    let mut default = |key: &str, value: Value| {
        if declared.field(key).is_some() && !map.contains_key(key) {
            map.insert(key.to_owned(), value);
        }
    };
    default("fit", json!("custom"));
    default("backlash", json!(0.0));
    default("clearance", json!(0.0));
    default("root_fillet", json!(0.0));
    default("joints", json!(false));
    match entry {
        "bevel" => default("mate", json!(false)),
        "cycloidal" => {
            let both = recorded.get("build").and_then(Value::as_str) != Some("gear");
            default("mate", json!(both));
        }
        "rack" => {
            if let Some(bore) = recorded.get("pinion_bore").cloned() {
                default("bore", bore);
            }
        }
        // The pinion's teeth were only checked against the ring, and none was built.
        "internal" => {
            map.insert("pinion_teeth".into(), json!(0));
        }
        _ => {}
    }
}

#[cfg(test)]
#[path = "edit_tests.rs"]
mod tests;
