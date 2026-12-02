//! `co_change_of`: the files a change touches under a rule file's folder, against a base commit, each with its first
//! added line. It runs git and reads the real filesystem, so it has no unit-test sibling: its tests are the zone
//! integration tests in tests/co_change.rs.

use super::{changed_files, first_added_lines};
use crate::failed::failed;
use crate::git_stop::git_stop;
use crate::is_regular_file::is_regular_file;
use crate::rel_to_folder::rel_to_folder;
use crate::repo_top::repo_top;
use crate::types::Stop;
use ccvcslib::{Changes, ChangesSince, GitVcs, Vcs};
use rules::RelPath;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// How far into an untracked file a NUL byte marks it binary: the span git itself looks at to call a file binary.
const BINARY_SPAN: usize = 8000;

/// Every file changed under `folder` (canonical) since the revision `base` names, relative to `folder`, sorted, each
/// once (`changed_files`), with its first added line:
/// - changed: in ccvcslib's `changes` from the base to the working tree (staged and unstaged: modified, added,
///   deleted, renamed, type-changed; a renamed file under its new path, and under its old path too when nothing is
///   left there, read with `symlink_metadata` so a dangling symlink counts as something), or an untracked file git
///   does not ignore (ccvcslib's `untracked_entries`). Binary files count like any other.
/// - the line of a tracked file: the first added line `first_added_lines` reads from the `changes` patch; None when
///   the file has no added line (deleted, only lines removed, binary, renamed with no edit).
/// - the line of an untracked file: `Some(1)` when it is non-empty and has no NUL byte in its first 8000 bytes, else
///   None. It is read only when `keep` says yes to its path and `is_regular_file` accepts it (a regular file reached
///   with no symlink below the repository's top); otherwise its line is None and it is never opened.
///
/// `changes` runs with `--relative`, so its paths are already relative to `folder`; `untracked_entries` is keyed from
/// the repository's top (`repo_top`), which `rel_to_folder` cuts off, dropping a file outside `folder`. git runs
/// through ccvcslib, not the host, so nothing is counted. A git error is `git_stop`'s `Stop`. `Failed` with no exit
/// code: a `base` that names no revision (`<base>: not a revision in this repository`), a patch git could not give
/// (`<base>: git's patch since the base could not be read`) or that does not parse (`<base>: git's patch since the
/// base could not be parsed`), and a kept regular untracked file that cannot be read (`cannot read <path>: <error>`).
pub(crate) fn co_change_of(
    folder: &Path,
    base: &str,
    keep: &dyn Fn(&RelPath) -> bool,
) -> Result<Vec<(RelPath, Option<u32>)>, Stop> {
    let top = repo_top(folder)?;
    let vcs = GitVcs::default();
    let revision = vcs
        .resolve_revision(folder, base)
        .map_err(|err| git_stop(err, procio::which))?
        .ok_or_else(|| failed(format!("{base}: not a revision in this repository")))?;
    // `changes` answers None only for `LastRevision`; for a revision, None would mean no paths.
    let changes = vcs
        .changes(folder, &ChangesSince::Revision(revision))
        .map_err(|err| git_stop(err, procio::which))?
        .unwrap_or(Changes { paths: Vec::new(), patch: Some(String::new()) });
    let patch = changes.patch.ok_or_else(|| failed(format!("{base}: git's patch since the base could not be read")))?;
    let first: BTreeMap<RelPath, u32> = first_added_lines(&patch)
        .ok_or_else(|| failed(format!("{base}: git's patch since the base could not be parsed")))?
        .into_iter()
        .map(|(path, line)| (RelPath::new(&path), line))
        .collect();
    let untracked = vcs.untracked_entries(&top).map_err(|err| git_stop(err, procio::which))?;
    let untracked_rel: BTreeSet<RelPath> =
        untracked.iter().filter_map(|path| rel_to_folder(&top, folder, &path.to_string_lossy())).collect();
    let gone = |from: &str| std::fs::symlink_metadata(folder.join(from)).is_err();
    changed_files(&changes.paths, &untracked, &top, folder, &gone)
        .into_iter()
        .map(|rel| {
            let line = match first.get(&rel) {
                Some(line) => Some(*line),
                None if untracked_rel.contains(&rel) && keep(&rel) => untracked_line(&top, &folder.join(rel.as_str()))?,
                None => None,
            };
            Ok((rel, line))
        })
        .collect()
}

/// The first added line of the untracked file at `full`: 1 when it is a regular file reached with no symlink below
/// `top`, non-empty and not binary (no NUL byte in its first 8000 bytes); None otherwise.
fn untracked_line(top: &Path, full: &Path) -> Result<Option<u32>, Stop> {
    if !is_regular_file(top, full) {
        return Ok(None);
    }
    let bytes = std::fs::read(full).map_err(|err| failed(format!("cannot read {}: {err}", full.display())))?;
    Ok((!bytes.is_empty() && !bytes[..bytes.len().min(BINARY_SPAN)].contains(&0)).then_some(1))
}
