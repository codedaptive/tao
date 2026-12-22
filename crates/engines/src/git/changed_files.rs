use crate::rel_to_folder::rel_to_folder;
use ports::{ChangeKind, ChangedPath};
use rules::RelPath;
use std::path::{Path, PathBuf};

pub(crate) fn changed_files(
    changes: &[ChangedPath],
    untracked: &[PathBuf],
    top: &Path,
    folder: &Path,
    gone: &dyn Fn(&str) -> bool,
) -> Vec<RelPath> {
    let mut files: Vec<RelPath> = Vec::new();
    for change in changes {
        files.push(RelPath::new(&change.path));
        if let ChangeKind::Renamed { from } = &change.kind {
            if gone(from) {
                files.push(RelPath::new(from));
            }
        }
    }
    files.extend(untracked.iter().filter_map(|path| rel_to_folder(top, folder, &path.to_string_lossy())));
    files.sort();
    files.dedup();
    files
}
