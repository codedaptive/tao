// codechi:test zut
use crate::{Counts, Failed, Report, Skipped};
use rules::{Engine, RelPath};

#[test]
fn with_skipped_replaces_only_the_ordered_list_and_its_count() {
    let original = Report {
        date: "2026-12-11".into(),
        failed: vec![Failed { rule: "r".into(), engine: Engine::Ruff, code: Some(2), stderr_tail: "bad".into() }],
        counts: Counts { failed: 1, ..Counts::default() },
        ..Report::default()
    };
    let entries = vec![
        Skipped { rule: "z".into(), engine: Engine::Ruff, path: RelPath::new("z.py"), why: "missing".into() },
        Skipped { rule: "a".into(), engine: Engine::Clippy, path: RelPath::new("a.rs"), why: "unreadable".into() },
    ];
    let once = original.clone().with_skipped(entries.clone());
    assert_eq!(once, Report {
        skipped: entries.clone(),
        counts: Counts { skipped: 2, ..original.counts.clone() },
        ..original.clone()
    });
    assert_eq!(once.clone().with_skipped(entries), once);
    assert_eq!(once.with_skipped(vec![]), original);
}
