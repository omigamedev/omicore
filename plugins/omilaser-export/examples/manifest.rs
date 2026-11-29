//! Prints OmiLaser Export's `plugin.json`, written from its slots' declarations:
//! `cargo run --quiet -p omilaser-export --example omilaser-export-manifest` (build.sh does it).

fn main() {
    print!("{}", omilaser_export::plugin_json());
}
