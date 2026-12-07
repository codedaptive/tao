//! `changed_files`: the files a change touches under a rule file's folder, from ccvcslib's listings.

use crate::rel_to_folder::rel_to_folder;
use ccvcslib::{ChangeKind, ChangedPath};
use rules::RelPath;
use std::path::{Path, PathBuf};

/// Every file the change touches, relative to `folder`, sorted in `RelPath` order, each once. Pure: `gone` is the only
/// look at the filesystem, and the caller supplies it.
/// - each of `changes` (ccvcslib's `changes`, run with `--relative`, so already relative to `folder`) under its path;
///   a `Renamed { from }` also under `from` when `gone(from)` says nothing is left there. A rename whose old path
///   holds a file again leaves `from` out, since that file is still there. A copy comes back as `Added` (git runs
///   without `-C`), so only its new path is listed.
/// - each of `untracked` (ccvcslib's `untracked_entries(top)`, relative to `top`) made relative to `folder` with
///   `rel_to_folder`; one outside `folder` is dropped.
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
