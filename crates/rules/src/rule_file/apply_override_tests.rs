// codechi:test zut

use super::apply_override::apply_override;
use super::override_entry::OverrideEntry;
use crate::{Engine, Problem, RelPath, Rule, Scope, Severity};

/// The override's `rule` string starts at byte 7 of this text: line 1, column 8.
const TEXT: &str = "rule = \"tm-a\"\n";

fn rule() -> Rule {
    let mut rule = Rule::new("tm-a", Engine::Clippy, "clippy::a");
    rule.paths = vec!["**/*.rs".to_string()];
    rule.params.insert("keep".to_string(), toml::Value::Integer(1));
    rule.params.insert("change".to_string(), toml::Value::Integer(2));
    rule
}

fn nothing() -> OverrideEntry {
    OverrideEntry {
        rule: "tm-a".to_string(),
        at: 7,
        severity: None,
        off: false,
        paths: None,
        exclude: None,
        params: None,
        library: None,
        sample: None,
    }
}

fn apply(o: &OverrideEntry) -> (Option<Rule>, Vec<Problem>) {
    let mut out = Vec::new();
    let applied = apply_override(TEXT, rule(), o, &mut out);
    (applied, out)
}

#[test]
fn off_gives_no_rule_and_no_problem() {
    let (applied, out) = apply(&OverrideEntry { off: true, severity: Some(Severity::Warning), ..nothing() });
    assert!(applied.is_none(), "{applied:?}");
    assert_eq!(out, vec![]);
}

#[test]
fn an_override_with_no_change_keeps_the_rule_as_it_is() {
    let mut original = rule();
    original.exclude = vec!["src/gen/**".to_string()];
    original.scope = Scope::build(&original.paths, &original.exclude, None).unwrap();
    let mut out = Vec::new();
    let applied = apply_override(TEXT, original, &nothing(), &mut out).expect("not off");
    assert_eq!(out, vec![]);
    assert_eq!(applied.severity, Severity::Error);
    assert_eq!(applied.paths, vec!["**/*.rs".to_string()]);
    assert_eq!(applied.exclude, ["src/gen/**"]);
    assert!(applied.applies(&RelPath::new("src/a.rs")));
    assert!(!applied.applies(&RelPath::new("src/gen/a.rs")));
    assert_eq!(applied.params, rule().params);
}

#[test]
fn a_given_severity_replaces_the_rules() {
    let (applied, _) = apply(&OverrideEntry { severity: Some(Severity::Warning), ..nothing() });
    assert_eq!(applied.expect("not off").severity, Severity::Warning);
}

#[test]
fn given_paths_and_exclude_replace_the_rules_and_rebuild_its_scope() {
    let o = OverrideEntry {
        paths: Some(vec!["src/**".to_string()]),
        exclude: Some(vec!["src/gen/**".to_string()]),
        ..nothing()
    };
    let (applied, out) = apply(&o);
    let applied = applied.expect("not off");
    assert_eq!(out, vec![]);
    assert_eq!(applied.paths, vec!["src/**".to_string()]);
    assert_eq!(applied.exclude, vec!["src/gen/**".to_string()]);
    assert!(applied.applies(&RelPath::new("src/a.py")), "in the new paths");
    assert!(!applied.applies(&RelPath::new("lib/a.rs")), "in the old paths only");
    assert!(!applied.applies(&RelPath::new("src/gen/a.py")), "excluded");
}

#[test]
fn given_params_are_merged_key_by_key_with_the_override_winning() {
    let mut params = toml::Table::new();
    params.insert("change".to_string(), toml::Value::Integer(20));
    params.insert("add".to_string(), toml::Value::String("x".to_string()));
    let (applied, _) = apply(&OverrideEntry { params: Some(params), ..nothing() });
    let mut expected = toml::Table::new();
    expected.insert("keep".to_string(), toml::Value::Integer(1));
    expected.insert("change".to_string(), toml::Value::Integer(20));
    expected.insert("add".to_string(), toml::Value::String("x".to_string()));
    assert_eq!(applied.expect("not off").params, expected);
}

#[test]
fn a_bad_glob_is_a_problem_at_the_override_and_no_rule() {
    let (applied, out) = apply(&OverrideEntry { paths: Some(vec!["src/[a.rs".to_string()]), ..nothing() });
    assert!(applied.is_none(), "{applied:?}");
    let what = "[[override]] for \"tm-a\": bad glob \"src/[a.rs\": error parsing glob 'src/[a.rs': unclosed \
                character class; missing ']'";
    let expected = Problem { line: 1, col: 8, what: what.to_string(), fix: "Correct the override's globs.".to_string() };
    assert_eq!(out, vec![expected]);
}

#[test]
fn combined_override_paths_that_are_too_big_are_a_problem_and_leave_no_rule() {
    let globs: Vec<String> = (0..3).map(|i| format!("d{i}/*/{}*", "a".repeat(120_000))).collect();
    let (applied, out) = apply(&OverrideEntry { paths: Some(globs), ..nothing() });
    assert!(applied.is_none(), "{applied:?}");
    assert_eq!(out.len(), 1, "{out:?}");
    assert_eq!((out[0].line, out[0].col), (1, 8), "{out:?}");
    assert!(out[0].what.starts_with("[[override]] for \"tm-a\": bad glob set: "), "{out:?}");
    assert_eq!(out[0].fix, "Correct the override's globs.");
}

#[test]
fn changing_only_paths_or_only_exclude_keeps_the_other() {
    let mut with_exclusion = rule();
    with_exclusion.exclude = vec!["src/gen/**".to_string()];
    let rows = [
        (
            "only paths",
            with_exclusion,
            OverrideEntry { paths: Some(vec!["src/**".to_string()]), ..nothing() },
            vec!["src/**"],
            vec![("src/a.py", true), ("src/gen/a.py", false)],
        ),
        (
            "only exclude",
            rule(),
            OverrideEntry { exclude: Some(vec!["src/gen/**".to_string()]), ..nothing() },
            vec!["**/*.rs"],
            vec![("src/a.rs", true), ("src/a.py", false), ("src/gen/a.rs", false)],
        ),
    ];
    for (label, original, override_entry, paths, cases) in rows {
        let mut out = Vec::new();
        let applied = apply_override(TEXT, original, &override_entry, &mut out).unwrap();
        assert!(out.is_empty(), "{label}: {out:?}");
        assert_eq!(applied.paths, paths, "{label}");
        assert_eq!(applied.exclude, ["src/gen/**"], "{label}");
        for (path, expected) in cases {
            assert_eq!(applied.applies(&RelPath::new(path)), expected, "{label}: {path}");
        }
    }
}

#[test]
fn library_and_sample_replace_set_or_keep_values() {
    for (base, change, expected) in [
        (Some("Base"), Some("Local"), "Local"),
        (None, Some("Local"), "Local"),
        (Some("Base"), None, "Base"),
    ] {
        let mut original = rule();
        original.library = base.map(String::from);
        original.sample = base.map(|s| format!("{s}.rs"));
        let mut o = nothing();
        o.library = change.map(String::from);
        o.sample = change.map(|s| format!("{s}.rs"));
        let applied = apply_override(TEXT, original, &o, &mut vec![]).unwrap();
        assert_eq!(applied.library.as_deref(), Some(expected), "{base:?} {change:?}");
        assert_eq!(applied.sample, Some(format!("{expected}.rs")), "{base:?} {change:?}");
    }
}
