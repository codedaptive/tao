// codechi:test zut
use crate::{Counts, OverrideInForce, Report, Uncertain};
use rules::{Engine, RelPath};

fn entry(setting: &str, file: &str) -> OverrideInForce {
    OverrideInForce { setting: setting.into(), file: file.into() }
}

#[test]
fn with_overrides_replaces_sorts_and_preserves_other_fields() {
    let populated = Report {
        date: "2026-12-11".into(),
        exceptions_in_force: 3,
        uncertain: vec![Uncertain {
            rule: "lint".into(), engine: Engine::Ruff, path: RelPath::new("src/a.py"), why: "no lines".into(),
        }],
        counts: Counts { findings: 4, errors: 2, uncertain: 1, ..Counts::default() },
        ..Report::default()
    };
    let cases = [
        ("empty", Report::default(), vec![], vec![], r#""overrides_in_force":[]"#),
        (
            "sort by setting then file",
            Report::default(),
            vec![entry("z", "b.toml"), entry("a", "z.toml"), entry("z", "a.toml")],
            vec![entry("a", "z.toml"), entry("z", "a.toml"), entry("z", "b.toml")],
            r#""overrides_in_force":[{"setting":"a","file":"z.toml"},{"setting":"z","file":"a.toml"},{"setting":"z","file":"b.toml"}]"#,
        ),
        (
            "replace existing",
            Report { overrides_in_force: vec![entry("old", "old.toml")], ..Report::default() },
            vec![entry("new", "new.toml")],
            vec![entry("new", "new.toml")],
            r#""overrides_in_force":[{"setting":"new","file":"new.toml"}]"#,
        ),
        (
            "preserve other fields",
            populated,
            vec![entry("a", "a.toml")],
            vec![entry("a", "a.toml")],
            r#""overrides_in_force":[{"setting":"a","file":"a.toml"}]"#,
        ),
    ];
    let mut failures = Vec::new();
    for (name, original, entries, expected_entries, expected_json) in cases {
        let actual = original.clone().with_overrides(entries);
        let expected = Report { overrides_in_force: expected_entries, ..original };
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
        if !crate::test_json::to_json(&actual).contains(expected_json) {
            failures.push(format!("{name}: missing {expected_json} in serialized report"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
