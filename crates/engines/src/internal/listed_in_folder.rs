//! `listed_in_folder`: the entries git lists for a rule file's folder, tracked plus untracked entries git does not
//! ignore, relative to it, with the repository's top. It runs git, so its tests are the zone integration tests
//! integration/files_in_folder_tests.rs and ruff/integration/settings_not_read_tests.rs and it has no unit-test
//! sibling; `folder_files`, which shapes the listing, has its own.

use crate::checked_out::checked_out;
use crate::folder_files::folder_files;
use crate::repo_top::repo_top;
use ccvcslib::{GitVcs, Vcs};
use rules::RelPath;
use std::path::{Path, PathBuf};

/// The repository's top (`repo_top`) and the entries under `folder` (canonical), relative to it: ccvcslib's
/// `tracked_entries` as `checked_out` keeps them (a file deleted from the work tree and every skip-worktree entry left
/// out), then its `untracked_entries`, the untracked entries git does not ignore. The untracked ones count because an
/// agent runs cctao check before `git add`, and a violation in a new untracked file counts as new (Done 2). An ignored
/// entry is in neither listing, and an untracked nested repository's entries are not listed: git gives it as one
/// folder entry, which `folder_files` drops. Symlinks are listed as git lists them, whatever they point at. Both
/// listings are asked at the top and are relative to it, which `folder_files` cuts off. None when git cannot list
/// them (the folder is in no repository, git is missing or fails). The listing runs git through ccvcslib, not the
/// host, so it is not counted.
pub(crate) fn listed_in_folder(folder: &Path) -> Option<(PathBuf, Vec<RelPath>)> {
    let top = repo_top(folder).ok()?;
    let vcs = GitVcs::default();
    let tracked = checked_out(vcs.tracked_entries(&top).ok()?);
    let entries = folder_files(&top, folder, &tracked, &vcs.untracked_entries(&top).ok()?);
    Some((top, entries))
}
