//! `metadata_refusal`: `look_refusal` applied to what `fs::symlink_metadata` found at a path, with the Windows reparse
//! point attribute read from it. No sibling unit test: a Metadata comes only from the disk. The decision is
//! look_refusal, unit test-ed in look_refusal_tests.rs; this is proven on disk by home_files/integration
//! (reparse_look_tests.rs on Windows, the link tests everywhere) and by tests/install/record.rs and
//! tests/install/state_folders.rs.

use crate::look_refusal::look_refusal;

/// Why the path `looked` (from `fs::symlink_metadata`) describes is refused, or None when it may be used as a folder
/// (`want_folder`) or a file.
pub(crate) fn metadata_refusal(looked: &std::fs::Metadata, want_folder: bool) -> Option<&'static str> {
    #[cfg(windows)]
    let reparse = crate::is_reparse_point::is_reparse_point(std::os::windows::fs::MetadataExt::file_attributes(looked));
    #[cfg(not(windows))]
    let reparse = false;
    look_refusal(want_folder, looked.file_type().is_symlink(), looked.is_dir(), looked.is_file(), reparse)
}
