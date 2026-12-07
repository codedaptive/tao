//! `rule_params`: a git rule's params table as one JSON object, for the params' readers.

use crate::entry::{param_why, Entry};
use crate::types::Stop;
use crate::ParamError;
use rules::Rule;
use serde_json::{Map, Value};

/// `rule.params` turned into one JSON object, key by key. A value with no JSON form is `Failed` with no exit code and
/// `param_why`'s text for the param `params`: "not a table of named params".
pub(crate) fn rule_params(entry: &Entry, rule: &Rule) -> Result<Map<String, Value>, Stop> {
    rule.params
        .iter()
        .map(|(name, value)| Ok((name.clone(), serde_json::to_value(value)?)))
        .collect::<Result<Map<String, Value>, serde_json::Error>>()
        .map_err(|_| Stop::Failed {
            code: None,
            stderr: param_why(
                entry.name,
                ParamError::Bad { name: "params".to_string(), why: "not a table of named params".to_string() },
            ),
        })
}
