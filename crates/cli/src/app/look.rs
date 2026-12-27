use super::inspect_entry::inspect_entry;
use crate::output::Seen;
use std::fs::Metadata;
use std::path::Path;

pub(super) fn look(path: &Path, want_folder: bool) -> Seen<Metadata> {
    match inspect_entry(path, want_folder) {
        Ok(seen) => seen,
        Err(why) => Seen::NotRead(why.to_string()),
    }
}
