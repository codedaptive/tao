//! `windows_names_folder`: whether a PATH entry names a folder as Windows compares folder names.

use std::ffi::OsStr;

/// Whether `entry` names `folder` the way Windows compares folder names (SPEC-platforms, "The PATH note"): equal with
/// ASCII case ignored, after one trailing `\` or `/` is dropped from each. Letters outside ASCII must match exactly.
/// Pure, and built on every platform so its tests run everywhere.
pub(crate) fn windows_names_folder(entry: &OsStr, folder: &OsStr) -> bool {
    trimmed(entry.as_encoded_bytes()).eq_ignore_ascii_case(trimmed(folder.as_encoded_bytes()))
}

/// `name` with one trailing `\` or `/` dropped.
fn trimmed(name: &[u8]) -> &[u8] {
    name.strip_suffix(b"\\").or_else(|| name.strip_suffix(b"/")).unwrap_or(name)
}
