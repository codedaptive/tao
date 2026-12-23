use std::ffi::OsString;
use std::path::PathBuf;

pub fn home_from(value: Option<OsString>) -> Option<PathBuf> {
    value.filter(|value| !value.is_empty()).map(PathBuf::from)
}
