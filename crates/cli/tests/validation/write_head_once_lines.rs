//! `write_head_into`'s 00-lines.txt and the head lines it agrees with (SPEC-accept, "The report"): one
//! `engine|lines|version|line` row per engine, each row's version and line matching its head line. Validation: it runs
//! the built `cctao` and the real engine version probes, into a throwaway folder.

use std::fs;

use rules::Engine;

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
        let want = match (word, line) {
            ("none", _) => format!("- {name}: not available (cctao: "),
            ("unreadable", _) => continue,
            (_, "untested") => format!("- {name}: {word} (untested)"),
            _ => format!("- {name}: {word} (tested line {line})"),
        };
        let found = if word == "none" {
            head.lines().any(|l| l.starts_with(&want))
        } else {
            head.lines().any(|l| l == want)
        };
        assert!(found, "row {row:?}: no head line {want:?} in\n{head}");
    }
    let mut want: Vec<&str> = Engine::ALL.iter().map(|engine| engine.name()).collect();
    want.sort_unstable();
    names.sort_unstable();
    assert_eq!(names, want, "one row per engine");
}
