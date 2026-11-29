//! Prints OmiGears' `plugin.json`, written from the entries' declarations:
//! `cargo run --quiet -p omigears --example omigears-manifest` (build.sh does it).

fn main() {
    print!("{}", omigears::plugin_json());
}
