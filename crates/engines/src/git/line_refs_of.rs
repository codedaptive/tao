use super::{line_refs_files_of, LineRefsFiles};
use crate::checked_out::checked_out;
use crate::folder_files::folder_files;
use crate::git_stop::git_stop;
use crate::host::Host;
use crate::is_regular_file::is_regular_file;
use crate::parse_failed::parse_failed;
use crate::ran::ran;
use crate::repo_top::repo_top;
use crate::ripgrep::{read_ripgrep_lines, ripgrep_batches, ripgrep_cmd, RipgrepLines, BUDGET, RIPGREP};
use crate::types::Stop;
use ccvcslib::{GitVcs, Vcs};
use rules::RelPath;
use std::path::{Path, PathBuf};

const MATCH_EVERY_LINE: &str = "^";

pub(crate) fn line_refs_of(
    folder: &Path,
    keep: &dyn Fn(&RelPath) -> bool,
    extensions: &[String],
    pattern: &str,
    host: &Host,
) -> Result<LineRefsFiles, Stop> {
    let top = repo_top(folder)?;
    let vcs = GitVcs::default();
    let tracked = checked_out(vcs.tracked_entries(&top).map_err(|err| git_stop(err, procio::which))?);
    let untracked = vcs.untracked_entries(&top).map_err(|err| git_stop(err, procio::which))?;
    let mut paths = folder_files(&top, folder, &tracked, &untracked);
    paths.sort();
    let suffixes: Vec<_> = extensions.iter().map(|ext| format!(".{ext}")).collect();
    let mut citing = Vec::new();
    let mut targets = Vec::new();
    for path in paths {
        let full = folder.join(path.as_str());
        if !is_regular_file(&top, &full) {
            continue;
        }
        if keep(&path) {
            citing.push(path.clone());
        }
        if suffixes.iter().any(|suffix| path.as_str().ends_with(suffix)) {
            targets.push(path);
        }
    }
    let found = search(folder, &citing, pattern, host)?;
    let counted = search(folder, &targets, MATCH_EVERY_LINE, host)?;
    Ok(line_refs_files_of(found, counted, targets))
}

fn search(folder: &Path, paths: &[RelPath], pattern: &str, host: &Host) -> Result<RipgrepLines, Stop> {
    let files: Vec<_> = paths.iter().map(|path| PathBuf::from(path.as_str())).collect();
    let mut lines = RipgrepLines::default();
    for batch in ripgrep_batches(&files, BUDGET) {
        let out = ran(&ripgrep_cmd(&RIPGREP, pattern, false, batch, folder), host)?;
        let batch = read_ripgrep_lines(&out).map_err(|err| parse_failed(&out, err))?;
        lines.matched.extend(batch.matched);
        lines.binary.extend(batch.binary);
    }
    Ok(lines)
}
