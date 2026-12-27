use super::is_change;
use rules::Finding;
use std::collections::BTreeMap;
use std::ops::Range;

/// A finding's key: its rule, its path, its line's text (None for a finding with no line, so such a key never equals
/// one with a line) and its `what`, with each run of digits read as one `#` when it has a line, exact when not.
type Key = (String, String, Option<Vec<u8>>, String);

pub(crate) fn pick_caused(
    head: Vec<(Finding, Vec<u8>)>,
    base: Vec<(Finding, Vec<u8>)>,
    renamed: &BTreeMap<String, String>,
    added: &BTreeMap<String, Vec<Range<u32>>>,
    change_rules: &[&str],
) -> Vec<Finding> {
    let mut at_base: BTreeMap<Key, usize> = BTreeMap::new();
    for (finding, text) in base.iter().filter(|(finding, _)| !is_change(finding, change_rules)) {
        let path = renamed.get(finding.path.as_str()).map_or(finding.path.as_str(), String::as_str);
        *at_base.entry(key(finding, path, text)).or_default() += 1;
    }
    let mut keep: Vec<bool> = head.iter().map(|(finding, _)| is_change(finding, change_rules)).collect();
    let mut groups: BTreeMap<Key, Vec<usize>> = BTreeMap::new();
    for (i, (finding, text)) in head.iter().enumerate().filter(|(i, _)| !keep[*i]) {
        groups.entry(key(finding, finding.path.as_str(), text)).or_default().push(i);
    }
    for (group_key, mut group) in groups {
        let new = group.len().saturating_sub(at_base.get(&group_key).copied().unwrap_or(0));
        group.sort_by(|a, b| place(&head[*a].0).cmp(&place(&head[*b].0)));
        for i in pick(&group, new, |i| on_added(&head[i].0, added)) {
            keep[i] = true;
        }
    }
    head.into_iter().zip(keep).filter_map(|((finding, _), kept)| kept.then_some(finding)).collect()
}

/// `new` of `ordered`: those `on_added` first, in order, then, if still short, the last of the others.
fn pick(ordered: &[usize], new: usize, on_added: impl Fn(usize) -> bool) -> Vec<usize> {
    let mut picked: Vec<usize> = ordered.iter().copied().filter(|&i| on_added(i)).take(new).collect();
    let rest: Vec<usize> =
        ordered.iter().rev().copied().filter(|i| !picked.contains(i)).take(new - picked.len()).collect();
    picked.extend(rest);
    picked
}

/// True when the finding has a line and `added` holds it for the finding's path.
fn on_added(finding: &Finding, added: &BTreeMap<String, Vec<Range<u32>>>) -> bool {
    finding.line().is_some_and(|line| {
        added.get(finding.path.as_str()).is_some_and(|ranges| ranges.iter().any(|range| range.contains(&line)))
    })
}

/// The finding's key under `path`. The line's text is trimmed of ASCII white space at both ends, so a changed indent
/// does not tell two findings apart (`line_text` already drops a `\r` before the `\n`).
fn key(finding: &Finding, path: &str, text: &[u8]) -> Key {
    let (rule, path) = (finding.rule.clone(), path.to_string());
    match finding.line() {
        Some(_) => (rule, path, Some(text.trim_ascii().to_vec()), digits_as_hash(&finding.what)),
        None => (rule, path, None, finding.what.clone()),
    }
}

/// `what` with each run of the digits 0-9 written as one `#`: a measure in a message moves with edits near it, while
/// the problem it names is the same.
fn digits_as_hash(what: &str) -> String {
    let mut out = String::with_capacity(what.len());
    let mut in_run = false;
    for c in what.chars() {
        let digit = c.is_ascii_digit();
        if !digit {
            out.push(c);
        } else if !in_run {
            out.push('#');
        }
        in_run = digit;
    }
    out
}

/// The report's order of a finding: path, line, column (none first), rule.
fn place(finding: &Finding) -> (&str, Option<u32>, Option<u32>, &str) {
    (finding.path.as_str(), finding.line(), finding.col, &finding.rule)
}
