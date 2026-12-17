use super::LineRefsFiles;
use crate::checked_out::checked_out;
use crate::failed::failed;
use crate::folder_files::folder_files;
use crate::git_stop::git_stop;
use crate::is_binary_span::is_binary_span;
use crate::is_regular_file::is_regular_file;
use crate::line_count_of::line_count_of;
use crate::repo_top::repo_top;
use crate::too_many_lines::too_many_lines;
use crate::types::Stop;
use ccvcslib::{GitVcs, Vcs};
use rules::RelPath;
use std::path::Path;

pub(crate) fn line_refs_of(
    folder: &Path,
    keep: &dyn Fn(&RelPath) -> bool,
    extensions: &[String],
) -> Result<LineRefsFiles, Stop> {
    let top = repo_top(folder)?;
    let vcs = GitVcs::default();
    let tracked = checked_out(vcs.tracked_entries(&top).map_err(|err| git_stop(err, procio::which))?);
    let untracked = vcs.untracked_entries(&top).map_err(|err| git_stop(err, procio::which))?;
    let mut paths = folder_files(&top, folder, &tracked, &untracked);
    paths.sort();
    let suffixes: Vec<_> = extensions.iter().map(|ext| format!(".{ext}")).collect();
    let mut files = LineRefsFiles::default();
    for path in paths {
        let full = folder.join(path.as_str());
        if !is_regular_file(&top, &full) {
            continue;
        }
        let citing = keep(&path);
        let target = suffixes.iter().any(|suffix| path.as_str().ends_with(suffix));
        if !citing && !target {
            continue;
        }
        let bytes = std::fs::read(&full).map_err(|err| failed(format!("cannot read {}: {err}", full.display())))?;
        if target {
            files.counts.push((path.clone(), u32::try_from(line_count_of(&bytes)).map_err(|_| too_many_lines(&full))?));
        }
        if citing && !is_binary_span(&bytes) {
            files.cited.push((path, String::from_utf8_lossy(&bytes).into_owned()));
        }
    }
    Ok(files)
}
