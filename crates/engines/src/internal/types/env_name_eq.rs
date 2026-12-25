use std::ffi::OsStr;

pub(crate) fn env_name_eq(key: &OsStr, name: &str, windows: bool) -> bool {
    if windows { key.eq_ignore_ascii_case(name) } else { key == name }
}
