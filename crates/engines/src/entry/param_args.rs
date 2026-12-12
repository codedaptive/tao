use super::{Entry, ParamArg, Params, Threshold};
use crate::ParamError;
use rules::Engine;
use serde::Serialize;
use serde_json::{Map, Value};
use std::ffi::OsString;

pub(crate) fn param_args<P: Serialize>(entry: &Entry, params: &P) -> Result<Vec<OsString>, ParamError> {
    let (list, names) = match entry.params {
        Params::Args(list) => (list, Some(names_of(list, &[]))),
        Params::Thresholds { args, thresholds, .. } => (args, Some(names_of(args, thresholds))),
        Params::Flow { .. } => (&[][..], None),
        Params::Template => return Ok(Vec::new()),
    };
    let Ok(Value::Object(params)) = serde_json::to_value(params) else {
        return Err(bad("params", "not a table of named params"));
    };
    if let Some(mut names) = names {
        if entry.engine == Engine::Ruff {
            names.extend(RUFF_SILENCERS);
        }
        if let Some(key) = params.keys().find(|key| !names.contains(&key.as_str())) {
            return Err(bad(key, &unlisted_why(entry.name, &names)));
        }
    }
    let mut args = Vec::new();
    for arg in list {
        args.extend(items(&params, arg)?);
    }
    Ok(args)
}

const RUFF_SILENCERS: [&str; 2] = ["ignore", "per_file_ignores"];

fn names_of(args: &[ParamArg], thresholds: &[Threshold]) -> Vec<&'static str> {
    args.iter().map(|arg| arg.name).chain(thresholds.iter().map(|threshold| threshold.name)).collect()
}

fn items(params: &Map<String, Value>, arg: &ParamArg) -> Result<Vec<OsString>, ParamError> {
    let Some(value) = params.get(arg.name) else { return Ok(Vec::new()) };
    let not_strings = || bad(arg.name, "must be a list of strings");
    let Value::Array(items) = value else { return Err(not_strings()) };
    items
        .iter()
        .map(|item| item.as_str().map(|item| format!("{}{item}", arg.flag).into()).ok_or_else(not_strings))
        .collect()
}

fn unlisted_why(name: &str, names: &[&str]) -> String {
    let article = if name.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
    if names.is_empty() {
        return format!("{article} {name} rule takes no params");
    }
    let names = names.iter().map(|param| format!("`{param}`")).collect::<Vec<_>>().join(", ");
    format!("{article} {name} rule reads only the {names} param")
}

fn bad(name: &str, why: &str) -> ParamError {
    ParamError::Bad { name: name.to_string(), why: why.to_string() }
}
