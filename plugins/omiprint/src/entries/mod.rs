//! OmiPrint's commands: each entry's form, and how it builds what the form asks for.

pub mod check;
pub mod fastener;
pub mod printer;
pub mod split;

use omicore::schema::{Entry, Field, Params};
use omicore::{Failure, Host};
use serde_json::{json, Value};

/// Every entry, in the Print menu's order.
pub fn all() -> Vec<Entry> {
    vec![printer::entry(), check::entry(), fastener::entry(), split::entry()]
}

pub fn find(name: &str) -> Option<Entry> {
    all().into_iter().find(|e| e.name == name)
}

/// Runs `entry` with `params`. Every input is checked against its form before the first command,
/// and every combination before the first command that changes the design.
pub fn execute(host: &mut dyn Host, entry: &str, params: &Value) -> Result<Value, Failure> {
    let declared = find(entry).ok_or_else(|| Failure::Input("entry", format!("OmiPrint has no entry `{entry}`")))?;
    let p = Params::check(&declared, params)?;
    match entry {
        "printer" => printer::build(host, &p),
        "print-check" => check::build(host, &p),
        "fastener" => fastener::build(host, &p),
        "split" => split::build(host, &p),
        _ => Err(Failure::Input("entry", format!("OmiPrint has no entry `{entry}`"))),
    }
}

/// The dialog hook (`dialog@0.1`): the printer's form opens filled with the design's profile. Other
/// entries have no hook and get no patches.
pub fn update_fields(host: &mut dyn Host, entry: &str, values: &Value) -> Result<Value, Failure> {
    match entry {
        "printer" => Ok(printer::hook(host, values)),
        _ => Ok(json!({})),
    }
}

/// The sections of OmiPrint's README on GitHub that the forms' "More about this field" links open.
pub(crate) mod readme {
    macro_rules! section {
        ($anchor:literal) => {
            concat!("https://github.com/omigamedev/omiprint#", $anchor)
        };
    }
    pub const PROFILE: &str = section!("the-printer-profile");
    pub const DERIVED: &str = section!("values-worked-out-from-the-nozzle-and-the-layer");
    pub const FITS: &str = section!("holes-and-fits");
    pub const PIECES: &str = section!("test-pieces");
    pub const FASTENER: &str = section!("fastener-holes");
    pub const TYPES: &str = section!("hole-types");
    pub const PATTERNS: &str = section!("picking-faces-and-patterns");
    pub const INSERTS: &str = section!("heat-set-inserts");
    pub const NUTS: &str = section!("nut-traps");
    pub const PILOTS: &str = section!("self-tapping-screws");
    pub const THREADS: &str = section!("printed-threads");
    pub const SUPPORT_FREE: &str = section!("printing-without-supports");
    pub const CHECK: &str = section!("print-check");
    pub const CHECK_UP: &str = section!("which-way-up");
    pub const CHECK_PASSES: &str = section!("what-the-check-looks-for");
    pub const SPLIT: &str = section!("split");
    pub const SPLIT_MODES: &str = section!("where-to-cut");
    pub const SPLIT_JOINTS: &str = section!("joints");
    pub const SPLIT_PRINT: &str = section!("printing-the-pieces");
}

/// An entry of the Print group, its icon named after it.
pub(crate) fn form(name: &'static str, title: &'static str, ribbon: &'static str, hook: bool, fields: Vec<Field>) -> Entry {
    let icon = match name {
        "printer" => "icons/printer.svg",
        "print-check" => "icons/print-check.svg",
        "split" => "icons/split.svg",
        _ => "icons/fastener.svg",
    };
    Entry { name, title, ribbon, group: "Print", icon, job: false, read: false, hook, fields }
}

/// Adds `notes` to a reply's list `key`, once each.
pub(crate) fn note(out: &mut Value, key: &str, notes: impl IntoIterator<Item = String>) {
    let mut all: Vec<Value> = out.get(key).and_then(Value::as_array).cloned().unwrap_or_default();
    for n in notes {
        if !all.iter().any(|w| w.as_str() == Some(n.as_str())) {
            all.push(json!(n));
        }
    }
    if !all.is_empty() {
        out[key] = json!(all);
    }
}
