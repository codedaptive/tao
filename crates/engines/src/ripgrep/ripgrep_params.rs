use crate::ParamError;
use serde_json::{Map, Value};

pub(crate) fn ripgrep_params(_: &str, params: &Map<String, Value>) -> Result<(), ParamError> {
    for (name, value) in params {
        let why = match name.as_str() {
            "ignore_case" if value.is_boolean() => continue,
            "ignore_case" => "must be a boolean",
            _ => "a ripgrep rule reads only the `ignore_case` param",
        };
        return Err(ParamError::Bad { name: name.clone(), why: why.to_string() });
    }
    Ok(())
}
