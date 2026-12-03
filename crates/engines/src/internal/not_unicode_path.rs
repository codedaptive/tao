//! `not_unicode_path`: a path that is not Unicode, for the tests of the refusals that name one.

use std::path::PathBuf;

/// `before`, one character that is not Unicode, then `after`: the byte 0xFF on Unix, an unpaired UTF-16 surrogate on
/// Windows. Either shows as U+FFFD in `Path::display`.
pub(crate) fn not_unicode_path(before: &str, after: &str) -> PathBuf {
    #[cfg(unix)]
    let middle = {
        use std::os::unix::ffi::OsStringExt;
        std::ffi::OsString::from_vec(vec![0xFF])
    };
    #[cfg(windows)]
    let middle = {
        use std::os::windows::ffi::OsStringExt;
        std::ffi::OsString::from_wide(&[0xD800])
    };
    let mut path = std::ffi::OsString::from(before);
    path.push(middle);
    path.push(after);
    path.into()
}
