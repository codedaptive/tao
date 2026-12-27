use crate::EnginePorts;
use super::co_change_of;
use crate::change_of::change_of;
use crate::failed::failed;
use crate::is_regular_file::is_regular_file;
use crate::repo_top::repo_top;
use crate::types::Stop;
use ports::ChangeKind;
use program_path::joined_parts;
use rules::RelPath;
use std::collections::BTreeMap;
use std::ops::Range;
use std::path::Path;

pub(crate) fn change_adds_of(
    folder: &Path,
    base: &str,
    keep: &dyn Fn(&RelPath) -> bool,
    ports: EnginePorts<'_>,
) -> Result<(Vec<(RelPath, Vec<(u32, String)>)>, Vec<RelPath>), Stop> {
    let changed = co_change_of(folder, base, keep, ports)?;
    let mut added: BTreeMap<_, _> = change_of(folder, base, keep, ports)?.into_iter().collect();
    let top = repo_top(folder, ports)?;
    let mut files = Vec::new();
    let mut uncertain = Vec::new();
    for (rel, _, kind) in changed {
        if !keep(&rel) {
            continue;
        }
        let path = joined_parts(folder, rel.as_str());
        if !is_regular_file(&top, &path, ports.files) {
            continue;
        }
        let lines = match added.remove(&rel) {
            Some(ranges) if !ranges.is_empty() => added_lines(&top, &path, ranges, ports.files)?,
            _ => {
                if matches!(kind, Some(ChangeKind::Changed | ChangeKind::Renamed { .. })) {
                    uncertain.push(rel.clone());
                }
                Vec::new()
            }
        };
        files.push((rel, lines));
    }
    Ok((files, uncertain))
}

fn added_lines(top: &Path, path: &Path, ranges: Vec<Range<u32>>, files: &dyn ports::Files) -> Result<Vec<(u32, String)>, Stop> {
    let bytes = files.read_no_follow(top, path).map_err(|err| failed(format!("cannot read {}: {err}", path.display())))?;
    let text = String::from_utf8_lossy(&bytes);
    let lines: Vec<_> = text.split_terminator('\n').collect();
    Ok(ranges.into_iter().flatten().filter_map(|n| {
        let line = *lines.get(usize::try_from(n - 1).ok()?)?;
        Some((n, line.strip_suffix('\r').unwrap_or(line).to_string()))
    }).collect())
}
