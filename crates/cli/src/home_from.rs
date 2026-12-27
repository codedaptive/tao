use crate::Home;
use std::ffi::OsString;
use std::path::PathBuf;

pub fn home_from(value: Option<OsString>) -> Home {
    match value.filter(|value| !value.is_empty()).map(PathBuf::from) {
        None => Home::Unset,
        Some(path) if path.is_absolute() => Home::Absolute(path),
        Some(path) => Home::NotAbsolute(path),
    }
}
