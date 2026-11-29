//! The commands each entry sends, checked against omicore's fake host.

use super::*;
use omicore::fake::Plugin;
use serde_json::{json, Value};

/// OmiDrive, as the fake host sees it.
pub(crate) struct Drive;

impl Plugin for Drive {
    const COMMANDS: &'static [&'static str] = &COMMANDS;
}

/// The fake host, holding OmiDrive to the commands its manifest lists.
pub(crate) type Fake = omicore::fake::Fake<Drive>;

pub(crate) fn build(h: &mut Fake, entry: &str, params: Value) -> Result<Value, Failure> {
    entries::execute(h, entry, &params)
}

#[test]
fn a_default_shaft_builds() {
    let mut h = Fake::default();
    let out = build(&mut h, "shaft", json!({})).unwrap();
    assert_eq!(out["components"], json!(["Shaft hex 6 x 60"]));
}
