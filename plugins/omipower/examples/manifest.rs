//! Prints OmiPower's `plugin.json`, written from the entries' declarations:
//! `cargo run --quiet -p omipower --example manifest` (build.sh does it).

fn main() {
    print!("{}", omipower::plugin_json());
}
