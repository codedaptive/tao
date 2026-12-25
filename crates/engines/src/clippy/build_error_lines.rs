use super::{error_line, member_of, Record};

const LINES: usize = 18;

pub(crate) fn build_error_lines<'r>(records: impl IntoIterator<Item = &'r Record>) -> Vec<String> {
    let mut members: Vec<(&str, Vec<String>)> = Vec::new();
    for record in records {
        let Some(message) = record.message.as_ref().filter(|message| message.level.starts_with("error")) else {
            continue;
        };
        let member = member_of(record.package_id.as_deref().unwrap_or_default());
        let line = error_line(member, message);
        match members.iter_mut().find(|(name, _)| *name == member) {
            Some((_, lines)) if lines.contains(&line) => {}
            Some((_, lines)) => lines.push(line),
            None => members.push((member, vec![line])),
        }
    }
    let total: usize = members.iter().map(|(_, lines)| lines.len()).sum();
    let rounds = members.iter().map(|(_, lines)| lines.len()).max().unwrap_or_default();
    let mut written: Vec<String> = (0..rounds)
        .flat_map(|round| members.iter().filter_map(move |(_, lines)| lines.get(round)))
        .take(members.len().max(LINES))
        .cloned()
        .collect();
    if total > written.len() {
        written.push(format!("+{} more", total - written.len()));
    }
    written
}
