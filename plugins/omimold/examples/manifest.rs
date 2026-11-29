//! Prints OmiMold's `plugin.json`, written from the entries' declarations:
//! `cargo run --quiet -p omimold --example omimold-manifest` (build.sh does it).

fn main() {
    print!("{}", omimold::plugin_json());
}
