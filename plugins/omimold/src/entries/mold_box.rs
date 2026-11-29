//! The `mold-box` entry: a box to pour silicone round a printed master. (Being written.)

use super::{form, part_field};
use omicore::schema::{Entry, Params};
use omicore::{Failure, Host};
use serde_json::Value;

pub fn entry() -> Entry {
    form("mold-box", "Mold box", "Mold box", false, vec![part_field("Master", "The printed master")])
}

pub fn build(_host: &mut dyn Host, _p: &Params) -> Result<Value, Failure> {
    Err(Failure::Input("part", "not yet".into()))
}
