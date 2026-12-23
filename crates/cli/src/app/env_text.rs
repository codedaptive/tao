use std::ffi::OsString;

pub(crate) fn env_text(value: Option<OsString>) -> Option<String> {
    value.map(|v| v.to_string_lossy().into_owned())
}
