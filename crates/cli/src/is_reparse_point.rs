//! `is_reparse_point`: whether a file's attribute bits mark it a Windows reparse point (a symlink, a junction, or any
//! other kind, such as a cloud placeholder or an app execution alias). Pure; compiled on Windows and in
//! test builds, so its unit test (is_reparse_point_tests.rs) runs on every platform.

/// Win32 `FILE_ATTRIBUTE_REPARSE_POINT`: the file or folder is a reparse point.
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;

/// True when `attributes` (Windows `file_attributes()`) carries `FILE_ATTRIBUTE_REPARSE_POINT`, whatever else is set.
pub(crate) fn is_reparse_point(attributes: u32) -> bool {
    attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
}
