//! The `ring-mold` entry: ring moulds for tires. (Being written.)

use super::{form, part_field};
use omicore::schema::{Entry, Params};
use omicore::{Failure, Host};
use serde_json::Value;

pub fn entry() -> Entry {
    form("ring-mold", "Tire ring mold", "Ring mold", false, vec![part_field("Tire", "The tire")])
}

pub fn build(_host: &mut dyn Host, _p: &Params) -> Result<Value, Failure> {
    Err(Failure::Input("part", "not yet".into()))
}
