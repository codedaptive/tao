// codechi:test zut
use crate::{Counts, Failed, Report, Uncertain};
use rules::{Engine, RelPath};

fn entry(rule: &str, path: &str) -> Uncertain {
    Uncertain { rule: rule.into(), engine: Engine::Clippy, path: RelPath::new(path), why: "no lines".into() }
}

#[test]
fn with_uncertain_appends_sorts_and_counts_without_changing_other_fields() {
    let populated = Report {
        date: "2026-12-11".into(),
        failed: vec![Failed { rule: "r".into(), engine: Engine::Ruff, code: Some(2), stderr_tail: "bad".into() }],
        counts: Counts { failed: 1, ..Counts::default() },
        ..Report::default()
    };
    let cases = [
        ("empty", Report::default(), vec![], vec![], 0),
        ("sort by path then rule", Report::default(), vec![entry("z", "b.rs"), entry("z", "a.rs"), entry("a", "a.rs")],
            vec![entry("a", "a.rs"), entry("z", "a.rs"), entry("z", "b.rs")], 3),
        ("append", Report { uncertain: vec![entry("z", "a.rs")], counts: Counts { uncertain: 1, ..Counts::default() }, ..Report::default() },
            vec![entry("a", "a.rs"), entry("b", "b.rs")], vec![entry("a", "a.rs"), entry("z", "a.rs"), entry("b", "b.rs")], 3),
        ("preserve other fields", populated, vec![entry("a", "a.rs")], vec![entry("a", "a.rs")], 1),
    ];
    let mut failures = Vec::new();
    for (name, original, entries, entries_expected, count) in cases {
        let actual = original.clone().with_uncertain(entries);
        let expected = Report {
            uncertain: entries_expected,
            counts: Counts { uncertain: count, ..original.counts.clone() },
            ..original
        };
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
