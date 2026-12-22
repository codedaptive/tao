// codechi:test zut
//! Tests for cut_pyproject_facts: a refusal prevents the read; otherwise its result is carried through.

use super::cut_pyproject_facts::cut_pyproject_facts;
use std::cell::Cell;

#[test]
fn cut_pyproject_facts_rows() {
    let rows = [
        (
            "refused link",
            Some("/p/pyproject.toml is a symbolic link".to_string()),
            Ok(None),
            (Some("/p/pyproject.toml is a symbolic link".to_string()), Ok(None)),
            false,
        ),
        ("read text", None, Ok(Some("[project]\n".to_string())), (None, Ok(Some("[project]\n".to_string()))), true),
        ("missing", None, Ok(None), (None, Ok(None)), true),
        ("read error", None, Err("permission denied".to_string()), (None, Err("permission denied".to_string())), true),
    ];
    for (name, refusal, read_result, want, should_read) in rows {
        let called = Cell::new(false);
        let got = cut_pyproject_facts(refusal, || {
            assert!(should_read, "{name}: read called after a refusal");
            called.set(true);
            read_result
        });
        assert_eq!(got, want, "{name}");
        assert_eq!(called.get(), should_read, "{name}: read called");
    }
}
