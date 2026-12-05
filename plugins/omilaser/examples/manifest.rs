//! Prints OmiLaser's `plugin.json`, written from the entries' declarations:
//! `cargo run --quiet -p omilaser --example omilaser-manifest` (build.sh does it).

fn main() {
    print!("{}", omilaser::plugin_json());
}
