use super::co_change_of;
use crate::change_of::change_of;
use crate::failed::failed;
use crate::is_regular_file::is_regular_file;
use crate::repo_top::repo_top;
use crate::types::Stop;
use rules::RelPath;
use std::collections::BTreeMap;
use std::ops::Range;
use std::path::Path;

pub(crate) fn change_adds_of(
    folder: &Path,
    base: &str,
    keep: &dyn Fn(&RelPath) -> bool,
) -> Result<Vec<(RelPath, Vec<(u32, String)>)>, Stop> {
    let changed = co_change_of(folder, base, keep)?;
    let mut added: BTreeMap<_, _> = change_of(folder, base, keep)?.into_iter().collect();
    let top = repo_top(folder)?;
    let mut files = Vec::new();
    for (rel, _) in changed {
        if !keep(&rel) {
            continue;
        }
        let path = folder.join(rel.as_str());
        if std::fs::symlink_metadata(&path).is_err() {
            continue;
        }
        let lines = match added.remove(&rel) {
            Some(ranges) if !ranges.is_empty() && is_regular_file(&top, &path) => added_lines(&path, ranges)?,
            _ => Vec::new(),
        };
        files.push((rel, lines));
    }
    Ok(files)
}

fn added_lines(path: &Path, ranges: Vec<Range<u32>>) -> Result<Vec<(u32, String)>, Stop> {
    let bytes = std::fs::read(path).map_err(|err| failed(format!("cannot read {}: {err}", path.display())))?;
    let text = String::from_utf8_lossy(&bytes);
    let lines: Vec<_> = text.split_terminator('\n').collect();
    Ok(ranges.into_iter().flatten().filter_map(|n| {
        let line = *lines.get(usize::try_from(n - 1).ok()?)?;
        Some((n, line.strip_suffix('\r').unwrap_or(line).to_string()))
    }).collect())
}
