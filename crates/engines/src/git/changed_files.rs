use crate::rel_to_folder::rel_to_folder;
use ports::{ChangeKind, ChangedPath};
use rules::RelPath;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub(crate) fn changed_files(
    changes: &[ChangedPath],
    untracked: &[PathBuf],
    top: &Path,
    folder: &Path,
    gone: &dyn Fn(&str) -> bool,
) -> Vec<(RelPath, Option<ChangeKind>)> {
    let mut files = BTreeMap::new();
    for change in changes {
        files.insert(RelPath::new(&change.path), Some(change.kind.clone()));
        if let ChangeKind::Renamed { from } = &change.kind {
            if gone(from) {
                files.entry(RelPath::new(from)).or_insert(None);
            }
        }
    }
    for rel in untracked.iter().filter_map(|path| rel_to_folder(top, folder, &path.to_string_lossy())) {
        files.entry(rel).or_insert(None);
    }
    files.into_iter().collect()
}
