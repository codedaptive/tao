use std::ffi::OsStr;

pub(crate) fn env_name_starts_with(key: &OsStr, prefix: &str, windows: bool) -> bool {
    key.as_encoded_bytes().get(..prefix.len()).is_some_and(|head| {
        if windows { head.eq_ignore_ascii_case(prefix.as_bytes()) } else { head == prefix.as_bytes() }
    })
}
