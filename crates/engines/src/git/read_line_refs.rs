use crate::ParamError;
use serde_json::{Map, Value};

pub(crate) fn read_line_refs(params: &Map<String, Value>) -> Result<Vec<String>, ParamError> {
    let extensions = params.get("extensions")
        .ok_or_else(|| bad("a git rule needs it"))?
        .as_array()
        .filter(|list| !list.is_empty())
        .and_then(|list| list.iter().map(|v| v.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>())
        .ok_or_else(|| bad("must be a non-empty list of file extensions without the dot"))?;
    for ext in &extensions {
        if ext.is_empty() {
            return Err(bad("an extension is empty"));
        }
        if let Some(ch) = ext.chars().find(|c| !c.is_ascii_alphanumeric() && !"_+-.".contains(*c)) {
            return Err(bad(format!("extension `{ext}` holds `{ch}`, which is not a letter, a digit, _, +, - or .")));
        }
        if ext.starts_with('.') || ext.ends_with('.') {
            return Err(bad(format!("extension `{ext}` starts or ends with .")));
        }
    }
    Ok(extensions)
}

fn bad(why: impl Into<String>) -> ParamError {
    ParamError::Bad { name: "extensions".into(), why: why.into() }
}
