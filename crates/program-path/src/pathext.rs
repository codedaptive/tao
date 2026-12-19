use std::ffi::OsStr;

pub fn pathext(pathext: Option<&OsStr>) -> Option<&OsStr> {
    cfg!(windows).then(|| pathext.unwrap_or_default())
}
