//! Prints OmiWheels' `plugin.json`, written from the entries' declarations:
//! `cargo run --quiet -p omiwheels --example omiwheels-manifest` (build.sh does it).

fn main() {
    print!("{}", omiwheels::plugin_json());
}
