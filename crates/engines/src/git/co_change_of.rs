use crate::EnginePorts;
use super::{changed_files, first_added_lines};
use crate::failed::failed;
use crate::git_listing::untracked_listed;
use crate::git_stop::git_stop;
use crate::text_line_count::text_line_count;
use crate::is_regular_file::is_regular_file;
use crate::rel_to_folder::rel_to_folder;
use crate::repo_top::repo_top;
use crate::types::Stop;
use ports::{ChangeKind, Changes, ChangesSince};
use program_path::joined_parts;
use rules::RelPath;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub(crate) fn co_change_of(
    folder: &Path,
    base: &str,
    keep: &dyn Fn(&RelPath) -> bool,
    ports: EnginePorts<'_>,
) -> Result<Vec<(RelPath, Option<u32>, Option<ChangeKind>)>, Stop> {
    let top = repo_top(folder, ports)?;
    let vcs = ports.repo;
    let revision = vcs
        .resolve_revision(folder, base)
        .map_err(|err| git_stop(err, ports))?
        .ok_or_else(|| failed(format!("{base}: not a revision in this repository")))?;
    let changes = vcs
        .changes(folder, &ChangesSince::Revision(revision))
        .map_err(|err| git_stop(err, ports))?
        .unwrap_or(Changes { paths: Vec::new(), patch: Some(String::new()) });
    let patch = changes.patch.ok_or_else(|| failed(format!("{base}: git's patch since the base could not be read")))?;
    let first: BTreeMap<RelPath, u32> = first_added_lines(&patch)
        .ok_or_else(|| failed(format!("{base}: git's patch since the base could not be parsed")))?
        .into_iter()
        .map(|(path, line)| (RelPath::new(&path), line))
        .collect();
    let untracked = untracked_listed(&top, ports)?;
    let untracked_rel: BTreeSet<RelPath> =
        untracked.iter().filter_map(|path| rel_to_folder(&top, folder, &path.to_string_lossy())).collect();
    let gone = |from: &str| ports.files.read_link_info(&folder.join(from)).is_err();
    changed_files(&changes.paths, &untracked, &top, folder, &gone)
        .into_iter()
        .map(|(rel, kind)| {
            let line = match first.get(&rel) {
                Some(line) => Some(*line),
                None if untracked_rel.contains(&rel) && keep(&rel) => untracked_line(&top, &joined_parts(folder, rel.as_str()), ports.files)?,
                None => None,
            };
            Ok((rel, line, kind))
        })
        .collect()
}

fn untracked_line(top: &Path, full: &Path, files: &dyn ports::Files) -> Result<Option<u32>, Stop> {
    if !is_regular_file(top, full, files) {
        return Ok(None);
    }
    let bytes = files.read_no_follow(top, full).map_err(|err| failed(format!("cannot read {}: {err}", full.display())))?;
    Ok(text_line_count(&bytes).is_some_and(|n| n > 0).then_some(1))
}
