use super::{changed_files, first_added_lines};
use crate::failed::failed;
use crate::git_stop::git_stop;
use crate::is_binary_span::is_binary_span;
use crate::is_regular_file::is_regular_file;
use crate::rel_to_folder::rel_to_folder;
use crate::repo_top::repo_top;
use crate::types::Stop;
use ccvcslib::{Changes, ChangesSince, GitVcs, Vcs};
use rules::RelPath;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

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

fn untracked_line(top: &Path, full: &Path) -> Result<Option<u32>, Stop> {
    if !is_regular_file(top, full) {
        return Ok(None);
    }
    let bytes = std::fs::read(full).map_err(|err| failed(format!("cannot read {}: {err}", full.display())))?;
    Ok((!bytes.is_empty() && !is_binary_span(&bytes)).then_some(1))
}
