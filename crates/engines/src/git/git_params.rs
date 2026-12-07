//! `git_params`: the git entry's check of a rule's params, before anything runs.

use super::{read_co_change, read_test_ratio};
use crate::ParamError;
use serde_json::{Map, Value};

/// The git entry's `Params::Flow` check. For `test_ratio`: the first key, in the map's order, that is not
/// `max_ratio`, `floor` or `test_paths` is `Bad`, then `read_test_ratio` reads the values. For `co_change`: the first
/// key that is not `changed` or `with` is `Bad`, then `read_co_change` reads them. `Ok(())` for any other check, which
/// `git_refusal` has refused before this is asked.
pub(crate) fn git_params(check: &str, params: &Map<String, Value>) -> Result<(), ParamError> {
    match check {
        "test_ratio" => {
            only(params, check, &["max_ratio", "floor", "test_paths"])?;
            read_test_ratio(params).map(drop)
        }
        "co_change" => {
            only(params, check, &["changed", "with"])?;
            read_co_change(params).map(drop)
        }
        _ => Ok(()),
    }
}

/// `Bad` for the first key not in `names`: "a git <check> rule reads only the <names, each in backticks> param".
fn only(params: &Map<String, Value>, check: &str, names: &[&str]) -> Result<(), ParamError> {
    let Some(key) = params.keys().find(|key| !names.contains(&key.as_str())) else { return Ok(()) };
    let names = names.iter().map(|name| format!("`{name}`")).collect::<Vec<_>>().join(", ");
    Err(ParamError::Bad { name: key.clone(), why: format!("a git {check} rule reads only the {names} param") })
}
