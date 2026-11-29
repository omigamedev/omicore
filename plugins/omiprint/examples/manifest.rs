//! Prints OmiPrint's `plugin.json`, written from the entries' declarations:
//! `cargo run --quiet -p omiprint --example manifest` (build.sh does it).

fn main() {
    print!("{}", omiprint::plugin_json());
}
