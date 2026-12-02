//! `read_globs`: one glob-list param of a git rule, checked and compiled.

use crate::ParamError;
use rules::Scope;
use serde_json::{Map, Value};

/// The param `name` as written and compiled: it must be given (else `Bad`, "a git rule needs it") and be a non-empty
/// list of strings (else `Bad`, "must be a list of glob strings"). The globs compile as a rule's own `paths` do
/// (`Scope::build`, literal outside glob syntax); one that does not is `Bad`, "bad glob: <its text>".
pub(crate) fn read_globs(params: &Map<String, Value>, name: &str) -> Result<(Vec<String>, Scope), ParamError> {
    let globs = params
        .get(name)
        .ok_or_else(|| bad(name, "a git rule needs it"))?
        .as_array()
        .filter(|list| !list.is_empty())
        .and_then(|list| list.iter().map(|g| g.as_str().map(str::to_string)).collect::<Option<Vec<_>>>())
        .ok_or_else(|| bad(name, "must be a list of glob strings"))?;
    let scope = Scope::build(&globs, &[], None).map_err(|text| bad(name, &format!("bad glob: {text}")))?;
    Ok((globs, scope))
}

fn bad(name: &str, why: &str) -> ParamError {
    ParamError::Bad { name: name.to_string(), why: why.to_string() }
}
