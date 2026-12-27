use super::untracked_range_end::untracked_range_end;
use crate::EnginePorts;
use crate::failed::failed;
use crate::git_listing::untracked_listed;
use crate::git_stop::git_stop;
use crate::text_line_count::text_line_count;
use crate::is_regular_file::is_regular_file;
use crate::rel_to_folder::rel_to_folder;
use crate::repo_top::repo_top;
use crate::too_many_lines::too_many_lines;
use crate::types::Stop;
use program_path::joined_parts;
use rules::RelPath;
use std::ops::Range;
use std::path::Path;

pub(crate) fn change_of(
    folder: &Path,
    base: &str,
    keep: &dyn Fn(&RelPath) -> bool,
    ports: EnginePorts<'_>,
) -> Result<Vec<(RelPath, Vec<Range<u32>>)>, Stop> {
    let top = repo_top(folder, ports)?;
    let vcs = ports.repo;
    let revision = vcs
        .resolve_revision(folder, base)
        .map_err(|err| git_stop(err, ports))?
        .ok_or_else(|| failed(format!("{base}: not a revision in this repository")))?;
    let mut change: Vec<(RelPath, Vec<Range<u32>>)> = vcs
        .added_lines(folder, &revision, &[])
        .map_err(|err| git_stop(err, ports))?
        .into_iter()
        .filter_map(|added| {
            let rel = rel_to_folder(&top, folder, &added.path.to_string_lossy())?;
            Some((rel, added.lines.iter().map(|line| line.start..line.end).collect()))
        })
        .filter(|(rel, _)| keep(rel))
        .collect();
    for path in untracked_listed(&top, ports)? {
        let Some(rel) = rel_to_folder(&top, folder, &path.to_string_lossy()).filter(|rel| keep(rel)) else { continue };
        let full = path.to_str().map_or_else(|| top.join(&path), |text| joined_parts(&top, text));
        if !is_regular_file(&top, &full, ports.files) {
            continue;
        }
        if let Some(ranges) = untracked_ranges(&top, &full, ports.files)? {
            change.push((rel, ranges));
        }
    }
    change.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(change)
}

fn untracked_ranges(top: &Path, full: &Path, files: &dyn ports::Files) -> Result<Option<Vec<Range<u32>>>, Stop> {
    let bytes = files.read_no_follow(top, full).map_err(|err| failed(format!("cannot read {}: {err}", full.display())))?;
    let Some(lines) = text_line_count(&bytes) else { return Ok(None) };
    let end = untracked_range_end(lines).ok_or_else(|| too_many_lines(full))?;
    Ok(Some(if lines == 0 { Vec::new() } else { vec![1..end] }))
}
