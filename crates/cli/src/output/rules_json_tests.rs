// codechi:test zut
use super::rules_json;
use engines::Availability;
use rules::{Date, Engine};
use serde_json::json;
use std::path::Path;

fn all_available(_: &rules::Rule) -> Availability {
    Availability::Available
}

fn day() -> Date {
    Date::new(2026, 11, 21).unwrap()
}

fn parse(text: &str) -> rules::RuleFile {
    rules::RuleFile::parse(text, Path::new(".")).unwrap()
}

const FULL: &str = r#"version = 1
owner = "cli"

[kits.core]
paths = ["crates/core/**"]

[[rule]]
id = "lint-all"
engine = "clippy"
check = "clippy::all"
fix = "Do what clippy says."

[[rule]]
id = "no-unwrap"
engine = "clippy"
kind = "security"
check = "clippy::unwrap_used"
paths = ["src/**"]
exclude = ["**/tests/**"]
kits = ["core"]
severity = "warning"
fix = "Return a typed error."

[[exception]]
rule = "no-unwrap"
path = "src/a.rs"
what = "unwrap"
reason = "Legacy."
approved = "bob 2026-11-17"
expires = "2099-12-31"

[[exception]]
rule = "lint-all"
path = "src/b.rs"
reason = "Generated."
approved = "bob 2026-11-16"
expires = "2099-12-31"
"#;

#[test]
fn rules_json_escapes_control_characters() {
    for (control, input, raw, escaped) in [
        ("esc", "a\u{1b}b", '\u{1b}', r"\u001b"),
        ("nul", "a\0b", '\0', r"\u0000"),
        ("cr", "a\rb", '\r', r"\r"),
    ] {
        for field in ["rule file", "id", "check", "paths", "exclude", "kits", "outside_kits", "exception rule", "exception path", "what", "reason", "approved", "availability why", "not applicable rule", "not applicable why"] {
            let case = format!("{control} in {field}");
            let mut rf = rules::RuleFile::new(".".into());
            let mut rule = rules::Rule::new("rule", Engine::Ruff, "check");
            let mut exception = rules::Exception::new("rule", "path", "reason", "approved");
            let mut entry = report::NotApplicable { rule: "rule".into(), engine: Engine::Ruff, why: "why".into() };
            let pointer = match field {
                "rule file" => "/rule_file",
                "id" => { rule.id = input.into(); "/rules/0/id" }
                "check" => { rule.check = input.into(); "/rules/0/check" }
                "paths" => { rule.paths = vec![input.into()]; "/rules/0/paths/0" }
                "exclude" => { rule.exclude = vec![input.into()]; "/rules/0/exclude/0" }
                "kits" => { rule.kits = vec![input.into()]; "/rules/0/kits/0" }
                "outside_kits" => { rule.outside_kits = vec![input.into()]; "/rules/0/outside_kits/0" }
                "exception rule" => { exception.rule = input.into(); "/exceptions/0/rule" }
                "exception path" => { exception.path = rules::RelPath::new(input); "/exceptions/0/path" }
                "what" => { exception.what = Some(input.into()); "/exceptions/0/what" }
                "reason" => { exception.reason = input.into(); "/exceptions/0/reason" }
                "approved" => { exception.approved = input.into(); "/exceptions/0/approved" }
                "availability why" => "/rules/0/why",
                "not applicable rule" => { entry.rule = input.into(); "/not_applicable/0/rule" }
                "not applicable why" => { entry.why = input.into(); "/not_applicable/0/why" }
                _ => unreachable!(),
            };
            rf.rules.push(rule);
            rf.exceptions.push(exception);
            let availability = |_: &rules::Rule| {
                if field == "availability why" {
                    Availability::NotAvailable { why: input.into() }
                } else {
                    Availability::Available
                }
            };
            let path = if field == "rule file" { input } else { "tao.toml" };
            let text = rules_json(Path::new(path), &rf, &availability, day(), &[entry]).to_string();
            assert!(text.contains(escaped), "{case}: {text:?}");
            assert!(!text.contains(raw), "{case}: {text:?}");
            let parsed: serde_json::Value = serde_json::from_str(&text).unwrap_or_else(|error| panic!("{case}: {error}"));
            assert_eq!(parsed.pointer(pointer).unwrap(), input, "{case}");
        }
    }
}

#[test]
fn rules_exceptions_and_count_in_file_order() {
    assert_eq!(
        rules_json(Path::new("repo/tao.toml"), &parse(FULL), &all_available, day(), &[]),
        json!({
            "rule_file": "repo/tao.toml",
            "rules": [
                {"id": "lint-all", "engine": "clippy", "kind": "quality", "severity": "error",
                 "check": "clippy::all", "paths": [], "exclude": [], "kits": [], "outside_kits": [],
                 "available": true, "why": null, "from_project_settings": false},
                {"id": "no-unwrap", "engine": "clippy", "kind": "security", "severity": "warning",
                 "check": "clippy::unwrap_used", "paths": ["src/**"], "exclude": ["**/tests/**"], "kits": ["core"],
                 "outside_kits": [], "available": true, "why": null, "from_project_settings": false},
            ],
            "exceptions": [
                {"rule": "no-unwrap", "path": "src/a.rs", "what": "unwrap", "reason": "Legacy.",
                 "approved": "bob 2026-11-17"},
                {"rule": "lint-all", "path": "src/b.rs", "reason": "Generated.",
                 "approved": "bob 2026-11-16"},
            ],
            "exceptions_in_force": 2,
            "expired": [],
            "exceptions_expired": 0,
            "not_applicable": [],
            "rules_not_applicable": 0,
        })
    );
}

#[test]
fn rules_project_settings_marker_rows() {
    for (id, expected) in [("ruff-project", true), ("py-lint", false)] {
        let rule = rules::Rule::new(id, Engine::Ruff, "F401");
        let rf = rules::RuleFile { rules: vec![rule], ..rules::RuleFile::new(".".into()) };
        let value = rules_json(Path::new("t.toml"), &rf, &all_available, day(), &[]);
        assert_eq!(value["rules"][0]["from_project_settings"], json!(expected), "{id}");
    }
}

#[test]
fn an_empty_file_has_empty_lists_and_zero_in_force() {
    assert_eq!(
        rules_json(Path::new("t.toml"), &parse("version = 1\n"), &all_available, day(), &[]),
        json!({
            "rule_file": "t.toml", "rules": [], "exceptions": [], "exceptions_in_force": 0, "expired": [],
            "exceptions_expired": 0, "not_applicable": [], "rules_not_applicable": 0,
        })
    );
}

#[test]
fn engine_takes_its_rule_file_name() {
    let text = r#"version = 1

[[rule]]
id = "lint"
engine = "swiftlint"
check = "force_cast"
fix = "Cast safely."
"#;
    let value = rules_json(Path::new("t.toml"), &parse(text), &all_available, day(), &[]);
    assert_eq!(value["rules"][0]["engine"], json!("swiftlint"));
}

#[test]
fn each_rule_carries_whether_its_engine_is_available_and_why_not() {
    let text = r#"version = 1

[[rule]]
id = "py-lint"
engine = "ruff"
check = "E501"
fix = "Shorten the line."

[[rule]]
id = "py-new"
engine = "ruff"
check = "F401"
fix = "Remove the import."

[[rule]]
id = "no-force-cast"
engine = "swiftlint"
check = "force_cast"
fix = "Cast safely."
"#;
    let availability = |rule: &rules::Rule| match rule.id.as_str() {
        "py-lint" => Availability::Available,
        "py-new" => Availability::NotAvailable { why: "needs newer ruff".to_string() },
        "no-force-cast" => Availability::NotAvailable { why: "swiftlint not found on PATH".to_string() },
        other => panic!("availability asked for {other:?}"),
    };
    assert_eq!(
        rules_json(Path::new("t.toml"), &parse(text), &availability, day(), &[])["rules"],
        json!([
            {"id": "py-lint", "engine": "ruff", "kind": "quality", "severity": "error", "check": "E501",
             "paths": [], "exclude": [], "kits": [], "outside_kits": [], "available": true, "why": null, "from_project_settings": false},
            {"id": "py-new", "engine": "ruff", "kind": "quality", "severity": "error", "check": "F401",
             "paths": [], "exclude": [], "kits": [], "outside_kits": [], "available": false,
             "why": "needs newer ruff", "from_project_settings": false},
            {"id": "no-force-cast", "engine": "swiftlint", "kind": "quality", "severity": "error",
             "check": "force_cast", "paths": [], "exclude": [], "kits": [], "outside_kits": [],
             "available": false, "why": "swiftlint not found on PATH", "from_project_settings": false},
        ])
    );
}

#[test]
fn outside_kits_lists_the_rules_outside_kits_in_file_order() {
    let text = r#"version = 1

[kits.a]
paths = ["a/**"]

[kits.b]
paths = ["b/**"]

[[rule]]
id = "lint"
engine = "clippy"
check = "clippy::all"
outside_kits = ["a", "b"]
fix = "Do what clippy says."
"#;
    let value = rules_json(Path::new("t.toml"), &parse(text), &all_available, day(), &[]);
    assert_eq!(value["rules"][0]["outside_kits"], json!(["a", "b"]));
    assert_eq!(value["rules"][0]["kits"], json!([]));
}

#[test]
fn an_exception_without_what_has_no_what_key_and_one_with_what_keeps_it() {
    let value = rules_json(Path::new("t.toml"), &parse(FULL), &all_available, day(), &[]);
    assert_eq!(value["exceptions"][0]["what"], json!("unwrap"));
    let without = value["exceptions"][1].as_object().unwrap();
    assert!(without.get("what").is_none(), "{without:?}");
    assert_eq!(without.len(), 4, "{without:?}");
}

#[test]
fn an_expired_exception_moves_to_expired_with_its_expires_date() {
    let text = r#"version = 1

[[rule]]
id = "lint-all"
engine = "clippy"
check = "clippy::all"
fix = "Do what clippy says."

[[exception]]
rule = "lint-all"
path = "src/old.rs"
what = "dead_code"
reason = "Old."
approved = "bob 2026-01-02"
expires = "2026-01-31"

[[exception]]
rule = "lint-all"
path = "src/new.rs"
reason = "New."
approved = "bob 2026-11-17"
expires = "2099-12-31"
"#;
    let value = rules_json(Path::new("t.toml"), &parse(text), &all_available, day(), &[]);
    assert_eq!(
        (&value["exceptions"], &value["exceptions_in_force"], &value["expired"], &value["exceptions_expired"]),
        (
            &json!([{"rule": "lint-all", "path": "src/new.rs", "reason": "New.", "approved": "bob 2026-11-17"}]),
            &json!(1),
            &json!([{"rule": "lint-all", "path": "src/old.rs", "what": "dead_code", "reason": "Old.",
                     "approved": "bob 2026-01-02", "expires": "2026-01-31"}]),
            &json!(1),
        )
    );
}

#[test]
fn not_applicable_lists_the_entries_in_the_given_order_with_their_count() {
    let entries = [
        report::NotApplicable { rule: "tm-z".to_string(), engine: Engine::AstGrep, why: "param x not given".to_string() },
        report::NotApplicable {
            rule: "tm-a".to_string(),
            engine: Engine::Clippy,
            why: "its paths match no file in the rule file's folder".to_string(),
        },
    ];
    let value = rules_json(Path::new("t.toml"), &parse("version = 1\n"), &all_available, day(), &entries);
    assert_eq!(
        (&value["not_applicable"], &value["rules_not_applicable"]),
        (
            &json!([
                {"rule": "tm-z", "engine": "ast-grep", "why": "param x not given"},
                {"rule": "tm-a", "engine": "clippy", "why": "its paths match no file in the rule file's folder"},
            ]),
            &json!(2),
        )
    );
}
