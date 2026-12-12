use super::{read_globs, ChangeAdds};
use crate::ParamError;
use regex::Regex;
use serde_json::{Map, Value};

pub(crate) fn read_change_adds(params: &Map<String, Value>) -> Result<ChangeAdds, ParamError> {
    let (_, changed) = read_globs(params, "changed")?;
    let patterns = params
        .get("adds")
        .ok_or_else(|| bad("a git rule needs it"))?
        .as_array()
        .filter(|list| !list.is_empty())
        .and_then(|list| list.iter().map(Value::as_str).collect::<Option<Vec<_>>>())
        .ok_or_else(|| bad("must be a list of pattern strings"))?;
    let adds = patterns
        .into_iter()
        .map(Regex::new)
        .collect::<Result<_, _>>()
        .map_err(|err| bad(&format!("bad pattern: {err}")))?;
    Ok(ChangeAdds { changed, adds })
}

fn bad(why: &str) -> ParamError {
    ParamError::Bad { name: "adds".into(), why: why.into() }
}
