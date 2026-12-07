//! `reopen_followed`: whether a Windows entry opened as its reparse point is read by opening it again, followed.

/// `FILE_ATTRIBUTE_REPARSE_POINT`.
const REPARSE_POINT: u32 = 0x400;

/// True when `attributes` (an entry's file attributes, opened with `FILE_FLAG_OPEN_REPARSE_POINT`) carry a reparse
/// point. The caller, `open_entry_itself`, has already refused a name surrogate (a symbolic link or a junction), so
/// such an entry is a OneDrive placeholder, a compressed or a deduplicated entry, which is read as what it is only
/// through a second open without that flag. A plain entry is read as opened. Pure.
pub(crate) fn reopen_followed(attributes: u32) -> bool {
    attributes & REPARSE_POINT != 0
}
