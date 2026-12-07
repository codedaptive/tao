//! `FILE_FLAG_OPEN_REPARSE_POINT`: the Windows open flag of home_files' opens and of the install record's
//! read. No test: a constant with no behaviour.

/// Win32 `FILE_FLAG_OPEN_REPARSE_POINT`: open a reparse point (a symlink, a junction, or any other kind) itself
/// instead of its target.
#[cfg(windows)]
pub(crate) const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
