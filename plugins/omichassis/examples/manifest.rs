//! Prints OmiChassis' `plugin.json`, written from the entries' declarations:
//! `cargo run --quiet -p omichassis --example omichassis-manifest` (build.sh does it).

fn main() {
    print!("{}", omichassis::plugin_json());
}
