use crate::RecordEntry;
use ports::FileError;
use std::path::Path;

pub(super) fn left_folders<'a>(
    files: &dyn ports::Files,
    entries: impl IntoIterator<Item = &'a RecordEntry>,
    fallback: Option<&'a Path>,
) -> Vec<&'a Path> {
    let mut left: Vec<_> = entries
        .into_iter()
        .filter_map(|entry| match entry {
            RecordEntry::Dir(dir) => Some(dir.as_path()),
            RecordEntry::File(_) => None,
        })
        .filter(|dir| !matches!(files.read_link_info(dir), Err(FileError::NotFound)))
        .collect();
    if left.is_empty() {
        left.extend(fallback);
    }
    left
}
