//! `reopen_followed`: whether a Windows entry opened as its reparse point is read by opening it again, followed.

/// `FILE_ATTRIBUTE_REPARSE_POINT`.
const REPARSE_POINT: u32 = 0x400;

/// True when `attributes` (an entry's file attributes, opened with `FILE_FLAG_OPEN_REPARSE_POINT`) carry a reparse
/// point and `is_symlink` (std's `file_type().is_symlink()`, a name surrogate: a symbolic link or a junction) is
/// false: a OneDrive placeholder, a compressed or a deduplicated file, which is read as the file it is only through a
/// second open without that flag. A link is refused by the caller before this, and a plain entry is read as opened.
/// Pure.
pub(crate) fn reopen_followed(attributes: u32, is_symlink: bool) -> bool {
    attributes & REPARSE_POINT != 0 && !is_symlink
}
