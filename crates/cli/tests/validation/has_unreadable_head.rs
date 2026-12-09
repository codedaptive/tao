//! `has_unreadable_head`: the check write_head_once_lines.rs uses for an `unreadable` row's head line. Its unit tests are
//! in has_unreadable_head_tests.rs.

use crate::probe_failure::ProbeFailure;

/// Whether `head` holds a line an `unreadable` row's engine can get: `- NAME: <text> (untested)` with `text` a
/// `ProbeFailure` text, or `accept_head_line`'s `- NAME: <word> (untested)` or `(tested line L)` for a version word
/// holding `|`, `\n` or `\r`, which `accept_row` writes as `unreadable`. Such a word may run over several of the
/// head's lines, so it is read from the head text up to the first ` (untested)` or ` (tested line `, and may not reach
/// the next `- ` head line.
pub fn has_unreadable_head(head: &str, name: &str) -> bool {
    let start = format!("- {name}: ");
    head.match_indices(&start)
        .filter(|(at, _)| *at == 0 || head[..*at].ends_with('\n'))
        .map(|(at, _)| &head[at + start.len()..])
        .any(|rest| {
            let text = rest.lines().next().and_then(|line| line.strip_suffix(" (untested)"));
            let end = [" (untested)", " (tested line "].iter().filter_map(|tail| rest.find(tail)).min();
            let word = end.map(|end| &rest[..end]);
            text.is_some_and(ProbeFailure::matches)
                || word.is_some_and(|word| word.contains(['|', '\n', '\r']) && !word.contains("\n- "))
        })
}
