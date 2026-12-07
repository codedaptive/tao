//! `write_head_into`'s 00-lines.txt and the head lines it agrees with (SPEC-accept, "The report"): one
//! `engine|lines|version|line` row per engine, each row's version and line matching its head line. Validation: it runs
//! the built `cctao` and the real engine version probes, into a throwaway folder.

use std::fs;

use rules::Engine;

use crate::probe_failure::ProbeFailure;
use crate::temp_home::TempHome;
use crate::write_head_into::write_head_into;

#[test]
fn write_head_into_writes_one_tested_lines_row_per_engine_matching_the_head() {
    let parts = TempHome::new();
    write_head_into(parts.path());
    let rows = fs::read_to_string(parts.path().join("00-lines.txt")).expect("00-lines.txt is written");
    let head = fs::read_to_string(parts.path().join("00-head.md")).expect("00-head.md is written");
    assert!(rows.ends_with('\n'), "00-lines.txt ends in a newline: {rows:?}");
    assert!(rows.lines().any(|row| row == "tessera||none|untested"), "Tessera is never available: {rows}");

    let mut names: Vec<&str> = Vec::new();
    for row in rows.lines() {
        let fields: Vec<&str> = row.split('|').collect();
        let [name, lines, word, line] = fields[..] else { panic!("row {row:?} has not 4 fields") };
        let engine = Engine::from_name(name).unwrap_or_else(|| panic!("row {row:?} names no engine"));
        names.push(name);
        assert_eq!(lines, engines::entry_of(engine).lines.join(","), "row {row:?}: tested lines");
        let is_word = word.starts_with(|c: char| c.is_ascii_digit());
        assert!(is_word || word == "none" || word == "unreadable", "row {row:?}: version field");
        assert!(line == "untested" || lines.split(',').any(|l| l == line), "row {row:?}: line field");
        if !is_word {
            assert_eq!(line, "untested", "row {row:?}: no version, no line");
        }
        let exact = |want: String| (head.lines().any(|l| l == want), want);
        let (found, want) = match (word, line) {
            ("none", _) => {
                let want = format!("- {name}: not available (cctao: ");
                (head.lines().any(|l| l.starts_with(&want)), want)
            }
            ("unreadable", _) => {
                let want = format!("- {name}: <probe failure text> (untested), or a word holding |, \\n or \\r");
                (has_unreadable_head(&head, name), want)
            }
            (_, "untested") => exact(format!("- {name}: {word} (untested)")),
            _ => exact(format!("- {name}: {word} (tested line {line})")),
        };
        assert!(found, "row {row:?}: no head line {want:?} in\n{head}");
    }
    let mut want: Vec<&str> = Engine::ALL.iter().map(|engine| engine.name()).collect();
    want.sort_unstable();
    names.sort_unstable();
    assert_eq!(names, want, "one row per engine");
}

/// Whether `head` holds a line an `unreadable` row's engine can get: `- NAME: <text> (untested)` with `text` a
/// `ProbeFailure` text, or `accept_head_line`'s `- NAME: <word> (untested)` or `(tested line L)` for a version word
/// holding `|`, `\n` or `\r`, which `accept_row` writes as `unreadable`. Such a word may run over several of the
/// head's lines, so it is read from the head text up to the first ` (untested)` or ` (tested line `, and may not reach
/// the next `- ` head line.
fn has_unreadable_head(head: &str, name: &str) -> bool {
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
