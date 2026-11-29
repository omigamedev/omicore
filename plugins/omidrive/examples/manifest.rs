//! Prints OmiDrive's `plugin.json`, written from the entries' declarations:
//! `cargo run --quiet -p omidrive --example omidrive-manifest` (build.sh does it).

fn main() {
    print!("{}", omidrive::plugin_json());
}
