use std::ffi::{OsStr, OsString};

pub(crate) fn beside_top(mut names: Vec<OsString>, top: &OsStr) -> Vec<OsString> {
    names.retain(|name| name != top && name != "base");
    names.sort_unstable();
    names
}
