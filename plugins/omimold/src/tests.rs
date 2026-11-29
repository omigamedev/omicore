//! The commands each entry sends, checked against omicore's fake host, which keeps a small model
//! of a SolidCraft design and answers from it where the plugin reads the answer.

use super::*;
use omicore::fake::Plugin;
use serde_json::{json, Value};

/// OmiMold, as the fake host sees it.
pub(crate) struct Mold;

impl Plugin for Mold {
    const COMMANDS: &'static [&'static str] = &COMMANDS;
}

/// The fake host, holding OmiMold to the commands its manifest lists.
pub(crate) type Fake = omicore::fake::Fake<Mold>;

fn run(h: &mut Fake, entry: &str, params: Value) -> Result<Value, Failure> {
    entries::execute(h, entry, &params)
}

/// A body pick, as the form sends it.
fn body(name: &str) -> Value {
    json!([{"type": "body", "name": name}])
}

/// A design with a part 40 × 30 × 20 at the origin.
fn with_part() -> Fake {
    let mut h = Fake::default();
    h.add_block("Part", 0, [0.0, 0.0, 0.0], [40.0, 30.0, 20.0]);
    h
}

#[test]
fn a_mold_round_a_part_is_two_pieces_each_on_its_print_face() {
    let mut h = with_part();
    let out = run(&mut h, "mold", json!({"part": body("Part")})).unwrap();
    assert_eq!(out["pieces"], json!(["Part mold top", "Part mold bottom"]));
    assert_eq!(out["print_faces"], json!(["Part mold top", "Part mold bottom"]));
    assert_eq!(out["components"], json!(["Part mold top", "Part mold bottom"]));
}
