//! The bearing (being written).

use super::{place_fields, Ctx};
use crate::{Failure, Host};
use omicore::schema::{Entry, Params};
use serde_json::Value;

pub fn entry() -> Entry {
    super::entry("bearing", "Bearing", "Bearing", place_fields(None))
}

pub fn build(_host: &mut dyn Host, _p: &Params, _ctx: &Ctx) -> Result<Value, Failure> {
    Err(Failure::Input("entry", "not yet".into()))
}
