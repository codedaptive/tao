use super::{line_refs_files_of, LineRefsFiles};
use crate::host::Host;
use crate::ripgrep::{read_ripgrep_lines, ripgrep_search, RIPGREP};
use crate::types::Stop;
use rules::RelPath;
use std::path::{Path, PathBuf};

const MATCH_EVERY_LINE: &str = "^";

pub(crate) fn line_refs_of(
    folder: &Path,
    paths: Vec<RelPath>,
    keep: &dyn Fn(&RelPath) -> bool,
    extensions: &[String],
    pattern: &str,
    host: &Host,
) -> Result<LineRefsFiles, Stop> {
    let suffixes: Vec<_> = extensions.iter().map(|ext| format!(".{ext}")).collect();
    let mut citing = Vec::new();
    let mut targets = Vec::new();
    for path in paths {
        if keep(&path) {
            citing.push(PathBuf::from(path.as_str()));
        }
        if suffixes.iter().any(|suffix| path.as_str().ends_with(suffix)) {
            targets.push(path);
        }
    }
    let files: Vec<_> = targets.iter().map(|path| PathBuf::from(path.as_str())).collect();
    let found = ripgrep_search(&RIPGREP, pattern, false, &citing, folder, host, &read_ripgrep_lines)?;
    let counted = ripgrep_search(&RIPGREP, MATCH_EVERY_LINE, false, &files, folder, host, &read_ripgrep_lines)?;
    Ok(line_refs_files_of(found, counted, targets))
}
