//! `flow_check`: whether an entry's own flow can use a rule's params.

use super::{Entry, Params};
use crate::ParamError;
use serde::Serialize;
use serde_json::Value;

/// For `Params::Flow { check }`: `params` must serialize to an object (else `Bad` named `params`), then `check` is
/// given the rule's `check` and that object, and its error is returned as it is. `Ok(())` for every other `Params`
/// kind, which this does not check.
pub(crate) fn flow_check<P: Serialize>(entry: &Entry, check: &str, params: &P) -> Result<(), ParamError> {
    let Params::Flow { check: flow } = entry.params else { return Ok(()) };
    let Ok(Value::Object(params)) = serde_json::to_value(params) else {
        return Err(ParamError::Bad { name: "params".to_string(), why: "not a table of named params".to_string() });
    };
    flow(check, &params)
}
