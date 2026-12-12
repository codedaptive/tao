use super::{read_change_adds, read_co_change, read_line_refs, read_test_ratio};
use crate::ParamError;
use serde_json::{Map, Value};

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
        "change_adds" => {
            only(params, check, &["changed", "adds"])?;
            read_change_adds(params).map(drop)
        }
        "line_refs" => {
            only(params, check, &["extensions"])?;
            read_line_refs(params).map(drop)
        }
        _ => Ok(()),
    }
}

fn only(params: &Map<String, Value>, check: &str, names: &[&str]) -> Result<(), ParamError> {
    let Some(key) = params.keys().find(|key| !names.contains(&key.as_str())) else { return Ok(()) };
    let names = names.iter().map(|name| format!("`{name}`")).collect::<Vec<_>>().join(", ");
    Err(ParamError::Bad { name: key.clone(), why: format!("a git {check} rule reads only the {names} param") })
}
