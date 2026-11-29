//! The `mold-check` entry: a read-only check of a part against its mould. (Being written.)

use super::{form, part_field};
use omicore::schema::{Entry, Params};
use omicore::{Failure, Host};
use serde_json::Value;

pub fn entry() -> Entry {
    form("mold-check", "Mold check", "Mold check", true, vec![part_field("Part", "The part")])
}

pub fn build(_host: &mut dyn Host, _p: &Params) -> Result<Value, Failure> {
    Err(Failure::Input("part", "not yet".into()))
}
