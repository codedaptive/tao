use crate::failed::failed;
use crate::git_stop::git_stop;
use crate::is_binary_span::is_binary_span;
use crate::is_regular_file::is_regular_file;
use crate::line_count_of::line_count_of;
use crate::rel_to_folder::rel_to_folder;
use crate::repo_top::repo_top;
use crate::too_many_lines::too_many_lines;
use crate::types::Stop;
use ccvcslib::{GitVcs, Vcs};
use rules::RelPath;
use std::ops::Range;
use std::path::Path;

pub(crate) fn change_of(
    folder: &Path,
    base: &str,
    keep: &dyn Fn(&RelPath) -> bool,
) -> Result<Vec<(RelPath, Vec<Range<u32>>)>, Stop> {
    let top = repo_top(folder)?;
    let vcs = GitVcs::default();
    let revision = vcs
        .resolve_revision(folder, base)
        .map_err(|err| git_stop(err, procio::which))?
        .ok_or_else(|| failed(format!("{base}: not a revision in this repository")))?;
    let mut change: Vec<(RelPath, Vec<Range<u32>>)> = vcs
        .added_lines(folder, &revision, &[])
        .map_err(|err| git_stop(err, procio::which))?
        .into_iter()
        .filter_map(|added| {
            let rel = rel_to_folder(&top, folder, &added.path.to_string_lossy())?;
            Some((rel, added.lines.iter().map(|line| line.start..line.end).collect()))
        })
        .filter(|(rel, _)| keep(rel))
        .collect();
    for path in vcs.untracked_entries(&top).map_err(|err| git_stop(err, procio::which))? {
        let Some(rel) = rel_to_folder(&top, folder, &path.to_string_lossy()).filter(|rel| keep(rel)) else { continue };
        let full = top.join(&path);
        if !is_regular_file(&top, &full) {
            continue;
        }
        if let Some(ranges) = untracked_ranges(&full)? {
            change.push((rel, ranges));
        }
    }
    change.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(change)
}

fn untracked_ranges(full: &Path) -> Result<Option<Vec<Range<u32>>>, Stop> {
    let bytes = std::fs::read(full).map_err(|err| failed(format!("cannot read {}: {err}", full.display())))?;
    if is_binary_span(&bytes) {
        return Ok(None);
    }
    let lines = line_count_of(&bytes);
    let end = u32::try_from(lines + 1).map_err(|_| too_many_lines(full))?;
    Ok(Some(if lines == 0 { Vec::new() } else { vec![1..end] }))
}
