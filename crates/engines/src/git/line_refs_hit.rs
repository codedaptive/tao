use super::LineRef;
use crate::types::Hit;
use rules::RelPath;

pub(crate) fn line_refs_hit(
    citing: &RelPath,
    line: u32,
    reference: &LineRef,
    candidates: &[(RelPath, u32)],
) -> Option<Hit> {
    let end = reference.last.unwrap_or(reference.first);
    let why = match candidates {
        [] => format!("no file matches {}", reference.path),
        _ if reference.first == 0 => "line 0 names no line".to_owned(),
        _ if end < reference.first => "the range runs backwards".to_owned(),
        _ if candidates.iter().any(|(_, count)| u64::from(*count) >= end) => return None,
        [(path, count)] => format!("past the end of {} ({count} lines)", path.as_str()),
        _ => format!("past the end of every file it can mean ({} files)", candidates.len()),
    };
    Some(Hit { path: citing.clone(), line: Some(line), col: None, what: format!("{}: {why}", reference.text) })
}
