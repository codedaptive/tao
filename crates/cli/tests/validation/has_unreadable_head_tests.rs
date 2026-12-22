// codechi:test zut
//! Unit tests for has_unreadable_head.rs: which heads hold a head line an `unreadable` row's engine can get.

use crate::has_unreadable_head::has_unreadable_head;

#[test]
fn has_unreadable_head_finds_only_a_probe_failure_or_a_word_holding_a_pipe_or_newline() {
    let rows = [
        ("- ruff: not installed (untested)\n", "ruff", true, "a probe failure text"),
        ("- ruff: `ruff --version` failed with exit Some(2) (untested)\n", "ruff", true, "a Failed text"),
        ("- ruff: 0.1|2 (untested)\n", "ruff", true, "a word holding a pipe"),
        ("- ruff: 0.1|2 (tested line 0.1)\n", "ruff", true, "a word holding a pipe, on a tested line"),
        ("- ruff: 0.1\nbeta (untested)\n", "ruff", true, "a word running over a newline"),
        ("- ruff: 0.1\nbeta (tested line 0.1)\n", "ruff", true, "a word running over a newline, on a tested line"),
        ("- mypy: 1.0 (untested)\n- ruff: not installed (untested)\n", "ruff", true, "the line not first in the head"),
        ("- ruff: 0.17.4 (untested)\n", "ruff", false, "a plain version"),
        ("- ruff: 0.17.4 (tested line 0.17)\n", "ruff", false, "a plain version on a tested line"),
        ("- mypy: not installed (untested)\n", "ruff", false, "another engine's probe failure"),
        ("- ruff: 0.1\n- mypy: 1.0 (untested)\n", "ruff", false, "a word that would reach the next head line"),
    ];
    for (head, name, want, why) in rows {
        assert_eq!(has_unreadable_head(head, name), want, "{why}: {head:?} for {name}");
    }
}
