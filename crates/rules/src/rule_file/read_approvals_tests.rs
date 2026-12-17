// codechi:test zit
//! ZUT for read_approvals.rs: `[approvals]` read with each `by`, and refused with another word or key
//! (SPEC-rules WO-rules-10, the switch).

use super::read_approvals::read_approvals;
use crate::{Approvals, ApprovalsBy, Problem};
use toml::de::DeTable;

/// What read_approvals gives for `text`, and the Problems it pushed.
fn read(text: &str) -> (Option<Approvals>, Vec<Problem>) {
    let doc = DeTable::parse(text).unwrap();
    let mut out = Vec::new();
    (read_approvals(text, doc.get_ref(), &mut out), out)
}

#[test]
fn each_by_word_is_read() {
    let rows = [
        ("[approvals]\nby = \"author\"\n", ApprovalsBy::Author),
        ("[approvals]\nby = \"signature\"\n", ApprovalsBy::Signature),
    ];
    for (text, by) in rows {
        assert_eq!(read(text), (Some(Approvals { by }), vec![]), "{text:?}");
    }
}

#[test]
fn an_absent_table_is_none_without_a_problem() {
    assert_eq!(read("version = 1\n"), (None, vec![]));
}

#[test]
fn another_by_word_is_a_problem_at_the_value() {
    let (approvals, out) = read("[approvals]\nby = \"maintainer\"\n");
    assert_eq!(approvals, None);
    let expected = Problem {
        line: 2,
        col: 6,
        what: "[approvals] by \"maintainer\" is neither \"author\" nor \"signature\"".to_string(),
        fix: "Write by = \"author\" or by = \"signature\".".to_string(),
    };
    assert_eq!(out, vec![expected]);
}

#[test]
fn a_problem_in_the_table_gives_none() {
    let rows = [
        ("[approvals]\nby = \"author\"\nwho = \"x\"\n", 3, 1, "unknown key `who` in [approvals]"),
        ("[approvals]\n", 1, 1, "[approvals] is missing `by`"),
        ("approvals = 1\n", 1, 13, "`approvals` must be a table with `by`, not integer"),
    ];
    for (text, line, col, what) in rows {
        let (approvals, out) = read(text);
        assert_eq!(approvals, None, "{text:?}");
        assert_eq!(out.len(), 1, "{text:?}: {out:?}");
        assert_eq!((out[0].line, out[0].col, out[0].what.as_str()), (line, col, what), "{text:?}");
    }
}
