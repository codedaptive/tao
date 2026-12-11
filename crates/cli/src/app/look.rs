//! `look`: what `symlink_metadata` finds at a path, refused as `metadata_refusal` refuses it.
//! It looks at the disk, so it has no unit test; gather_state's integration test covers it, in
//! app/integration/state_show_tests.rs (state_show_reads_home_without_writing, its `link` row).

use crate::metadata_refusal::metadata_refusal;
use crate::output::Seen;
use std::fs::{self, Metadata};
use std::io::ErrorKind;
use std::path::Path;

/// What `symlink_metadata` finds at `path`, refused as `metadata_refusal` refuses a folder or a file.
pub(super) fn look(path: &Path, want_folder: bool) -> Seen<Metadata> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => Seen::Missing,
        Err(e) => Seen::NotRead(e.to_string()),
        Ok(looked) => match metadata_refusal(&looked, want_folder) {
            Some(why) => Seen::NotRead(why.to_string()),
            None => Seen::Read(looked),
        },
    }
}
