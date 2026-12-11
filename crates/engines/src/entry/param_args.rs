//! `param_args`: a rule's params as the arguments its engine takes them as.

use super::{Entry, ParamArg, Params, Threshold};
use crate::ParamError;
use rules::Engine;
use serde::Serialize;
use serde_json::{Map, Value};
use std::ffi::OsString;

/// For `Params::Args(list)` and the `args` list of `Params::Thresholds`: each listed param's items, in the list's
/// order, each one argument `{flag}{item}`; a listed param the rule does not give adds nothing. A key naming one of
/// a `Thresholds` entry's thresholds gives no argument and is not refused here (`threshold_of` reads it). `params`
/// must serialize to an object (else `Bad` named `params`). A key neither list names is `Bad` rather than ignored,
/// since a misspelt name would otherwise drop what the rule asked for: its why is `a`/`an <name> rule reads only the
/// <names> param` (every arg name, then every threshold name), or `a`/`an <name> rule takes no params` when both lists
/// are empty. A Ruff entry's `ignore` and `per_file_ignores` are neither refused nor arguments (`RUFF_SILENCERS`).
/// A listed param that is not a list of strings is `Bad`. For `Params::Flow`, the params must be an object (else `Bad`
/// named `params`) and give no arguments; their keys and values are left to `flow_check`.
/// `Params::Template` gives no arguments whatever the params.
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
    if let Some(names) = names {
        let skipped: &[&str] = if entry.engine == Engine::Ruff { &RUFF_SILENCERS } else { &[] };
        let unlisted = |key: &&String| !names.contains(&key.as_str()) && !skipped.contains(&key.as_str());
        if let Some(key) = params.keys().find(unlisted) {
            return Err(bad(key, &unlisted_why(entry.name, &names)));
        }
    }
    let mut args = Vec::new();
    for arg in list {
        args.extend(items(&params, arg)?);
    }
    Ok(args)
}

/// A ruff rule's silencer params: the rules crate checks them and the ruff flow passes them as settings, so they give
/// no argument and are not refused, while the refusal's why still names only the listed params.
const RUFF_SILENCERS: [&str; 2] = ["ignore", "per_file_ignores"];

/// Every arg name, then every threshold name.
fn names_of(args: &[ParamArg], thresholds: &[Threshold]) -> Vec<&'static str> {
    args.iter().map(|arg| arg.name).chain(thresholds.iter().map(|threshold| threshold.name)).collect()
}

/// The arguments of one listed param.
fn items(params: &Map<String, Value>, arg: &ParamArg) -> Result<Vec<OsString>, ParamError> {
    let Some(value) = params.get(arg.name) else { return Ok(Vec::new()) };
    let not_strings = || bad(arg.name, "must be a list of strings");
    let Value::Array(items) = value else { return Err(not_strings()) };
    items
        .iter()
        .map(|item| item.as_str().map(|item| format!("{}{item}", arg.flag).into()).ok_or_else(not_strings))
        .collect()
}

/// Why a key no list names is refused: the names, each in backticks, joined by ", "; or that the engine takes none.
/// The article is `an` before a name starting with an ASCII vowel letter: every such engine name (ast-grep, eslint,
/// actionlint) is said with a vowel sound.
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
