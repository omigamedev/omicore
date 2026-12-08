//! Gears that stay editable, with omicore's record and Edit flow ([`omicore::edit`]).
//!
//! Every run of a gear entry records what it made in the design's OmiGears data, and **Edit gear**
//! reopens the form of the gear picked, filled with the inputs it was made with; applying the form
//! changes the gear in place. OmiGears adds what records written by its older versions mean:
//! OmiGears 0.50.2 drew every gear in the design itself, as it was given, unjoined; OmiGears 0.50.3
//! made a printed gear's holes a fixed amount larger than their shafts.

use crate::bore::{print_backlash, PRINT_CLEARANCE};
use crate::schema::{Entry, Ty};
use serde_json::{json, Map, Value};

/// The `edit` entry's words: Edit gear, picking a gear.
pub const HELP: &str = "The gear to change: pick its body or one of its faces, and its own form opens with the inputs it was made with";

/// What a record of an older format meant, in this version's inputs.
///
/// - Before parts (OmiGears 0.50.2, no format): backlash and bores were drawn as given, roots were
///   sharp, nothing was joined, and a mate was built only where asked.
/// - Format 2 (OmiGears 0.50.3): a printed part's holes were 0.2 mm larger than their shafts (0.3
///   for a gearbox's planets on their pins, a gear train's compound gears on their shafts and a
///   reducer's disc on its journal, as a Custom fit's are), and its teeth thinner by the printed
///   backlash; 0.51 takes the printer profile's fits. Such a gear keeps its clearance and its
///   backlash, as Made by: Custom, and an edit that keeps them says so.
/// - Formats 2 to 4 (OmiGears 0.50 and 0.51): a planetary gearbox's and a cycloidal reducer's
///   output shaft was printed on the output plate, round unless given another shape, a reducer had
///   no input bore unless given one, round unless given another shape, and a Geneva driver's pin
///   was printed. Such a part is made as it was, and an edit says so.
pub fn older(entry: &str, format: u64, map: &mut Map<String, Value>, declared: &Entry) -> Option<String> {
    if format < 2 {
        before_parts(entry, map, declared);
    }
    let steel = if format < 5 { printed_steel(entry, map) } else { None };
    let printed = format < 3 && declared.field("fit").is_some() && map.get("fit").and_then(Value::as_str).is_none_or(|fit| fit == "print");
    if !printed {
        return steel;
    }
    map.insert("fit".into(), json!("custom"));
    map.insert("clearance".into(), json!(PRINT_CLEARANCE));
    if declared.field("backlash").is_some() {
        // The module 0.50.3's printed backlash followed: the gear's, or 1 for the cycloidal drive's
        // and reducer's discs.
        let module = match entry {
            "cycloidal-drive" | "cycloidal-reducer" => None,
            _ => map.get("module").and_then(Value::as_f64).or_else(|| match declared.field("module").map(|f| &f.ty) {
                Some(Ty::Num { default, .. }) => Some(*default),
                _ => None,
            }),
        };
        map.insert("backlash".into(), json!(print_backlash(module.unwrap_or(1.0))));
    }
    let fits = format!(
        "made by OmiGears 0.50, whose printed holes were {PRINT_CLEARANCE} mm larger than their shafts: this edit keeps that clearance and the teeth's backlash, as Made by: Custom. Choose 3D printing for the fits of the design's printer profile"
    );
    Some(match steel {
        Some(steel) => format!("{fits}. {steel}"),
        None => fits,
    })
}

/// What a planetary gearbox, a cycloidal reducer or a Geneva drive recorded before format 5 made:
/// a printed output shaft, no input bore, a printed pin. Gives the note an edit makes of it.
fn printed_steel(entry: &str, map: &mut Map<String, Value>) -> Option<String> {
    let (key, made, choose) = match entry {
        "planetary-gearbox" => ("output", "printed the output shaft standing on its plate", "Output: Steel shaft in a hub"),
        "cycloidal-reducer" => ("output", "printed the output shaft standing on its plate", "Output: Steel shaft in a hub"),
        "geneva" => ("pin", "printed the driver's pin standing on its base", "Driver's pin: Steel dowel"),
        _ => return None,
    };
    let mut changed = false;
    let mut made = made.to_string();
    // Its output shaft, and a reducer's input bore, were round unless given another shape.
    if entry != "geneva" && !map.contains_key("output_shape") {
        map.insert("output_shape".into(), json!("round"));
    }
    if entry == "cycloidal-reducer" && !map.contains_key("bore_shape") {
        map.insert("bore_shape".into(), json!("round"));
    }
    if entry == "cycloidal-reducer" && !map.contains_key("bore") {
        map.insert("bore".into(), json!(0.0));
        made.push_str(", and gave the eccentric no input bore unless asked");
        changed = true;
    }
    if !map.contains_key(key) {
        map.insert(key.into(), json!("printed"));
        changed = true;
    }
    changed.then(|| format!("made by OmiGears 0.51 or older, which {made}: this edit keeps it so. Choose {choose} to put steel where the layers are weakest"))
}

/// What a record from before parts (OmiGears 0.50.2) meant.
fn before_parts(entry: &str, map: &mut Map<String, Value>, declared: &Entry) {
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
