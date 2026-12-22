// codechi:test rit
use super::rules_text;
use engines::Availability;
use rules::{Date, Engine};
use std::path::Path;

fn all_available(_: &rules::Rule) -> Availability {
    Availability::Available
}

/// The day every listing here is taken on, 2026-11-21; the FULL exceptions expire long after it.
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
paths = ["src/**", "lib/**"]
exclude = ["**/tests/**", "**/gen/**"]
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
fn rules_and_exceptions_in_file_order_with_scope_and_optional_what() {
    let expected = "rule file: repo/tao.toml\n\
                    rules (2):\n  \
                    lint-all  clippy  quality  error  paths: all files  available\n  \
                    no-unwrap  clippy  security  warning  paths: src/**, lib/**  exclude: **/tests/**, **/gen/**  kits: core  available\n\
                    not applicable (0):\n\
                    exceptions in force (2):\n  \
                    no-unwrap  src/a.rs  what: unwrap  approved: bob 2026-11-17  reason: Legacy.\n  \
                    lint-all  src/b.rs  approved: bob 2026-11-16  reason: Generated.\n\
                    exceptions expired (0):\n\
                    approvals: not checked (no [approvals])\n";
    assert_eq!(rules_text(Path::new("repo/tao.toml"), &parse(FULL), &all_available, day(), &[]), expected);
}

#[test]
fn an_empty_file_prints_every_header_with_zero() {
    assert_eq!(
        rules_text(Path::new("t.toml"), &parse("version = 1\n"), &all_available, day(), &[]),
        "rule file: t.toml\nrules (0):\nnot applicable (0):\n\
         exceptions in force (0):\nexceptions expired (0):\napprovals: not checked (no [approvals])\n"
    );
}

#[test]
fn engine_names_are_the_rule_file_names() {
    let text = r#"version = 1

[[rule]]
id = "lint"
engine = "ruff"
check = "E501"
paths = ["**/*.py"]
fix = "Shorten the line."
"#;
    assert_eq!(
        rules_text(Path::new("t.toml"), &parse(text), &all_available, day(), &[]),
        "rule file: t.toml\nrules (1):\n  lint  ruff  quality  error  paths: **/*.py  available\nnot applicable (0):\n\
         exceptions in force (0):\n\
         exceptions expired (0):\n\
         approvals: not checked (no [approvals])\n"
    );
}

#[test]
fn each_rule_ends_with_its_engines_availability_after_the_scope() {
    let text = r#"version = 1

[kits.app]
paths = ["App/**"]

[[rule]]
id = "py-lint"
engine = "ruff"
check = "E501"
paths = ["**/*.py"]
exclude = ["gen/**"]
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
kits = ["app"]
fix = "Cast safely."
"#;
    let availability = |rule: &rules::Rule| match rule.id.as_str() {
        "py-lint" => Availability::Available,
        "py-new" => Availability::NotAvailable { why: "needs newer ruff".to_string() },
        "no-force-cast" => Availability::NotAvailable { why: "swiftlint not found on PATH".to_string() },
        other => panic!("availability asked for {other:?}"),
    };
    assert_eq!(
        rules_text(Path::new("t.toml"), &parse(text), &availability, day(), &[]),
        "rule file: t.toml\n\
         rules (3):\n  \
         py-lint  ruff  quality  error  paths: **/*.py  exclude: gen/**  available\n  \
         py-new  ruff  quality  error  paths: all files  not available: needs newer ruff\n  \
         no-force-cast  swiftlint  quality  error  paths: all files  kits: app  not available: swiftlint not found on PATH\n\
         not applicable (0):\n\
         exceptions in force (0):\n\
         exceptions expired (0):\n\
         approvals: not checked (no [approvals])\n"
    );
}

const OUTSIDE: &str = r#"version = 1

[kits.a]
paths = ["a/**"]

[kits.b]
paths = ["b/**"]

[kits.core]
paths = ["core/**"]

[[rule]]
id = "no-unwrap"
engine = "clippy"
check = "clippy::unwrap_used"
kits = ["core"]
outside_kits = ["a", "b"]
fix = "Return a typed error."

[[rule]]
id = "lint-all"
engine = "clippy"
check = "clippy::all"
outside_kits = ["a"]
fix = "Do what clippy says."
"#;

#[test]
fn outside_kits_follow_the_kits_and_show_alone_when_there_are_no_kits() {
    assert_eq!(
        rules_text(Path::new("t.toml"), &parse(OUTSIDE), &all_available, day(), &[]),
        "rule file: t.toml\n\
         rules (2):\n  \
         no-unwrap  clippy  quality  error  paths: all files  kits: core  outside kits: a, b  available\n  \
         lint-all  clippy  quality  error  paths: all files  outside kits: a  available\n\
         not applicable (0):\n\
         exceptions in force (0):\n\
         exceptions expired (0):\n\
         approvals: not checked (no [approvals])\n"
    );
}

#[test]
fn a_rule_with_kits_but_no_outside_kits_prints_no_outside_kits_part() {
    let text = r#"version = 1

[kits.core]
paths = ["core/**"]

[[rule]]
id = "lint"
engine = "clippy"
check = "clippy::all"
kits = ["core"]
fix = "Do what clippy says."
"#;
    assert_eq!(
        rules_text(Path::new("t.toml"), &parse(text), &all_available, day(), &[]),
        "rule file: t.toml\nrules (1):\n  lint  clippy  quality  error  paths: all files  kits: core  available\n\
         not applicable (0):\n\
         exceptions in force (0):\n\
         exceptions expired (0):\n\
         approvals: not checked (no [approvals])\n"
    );
}

const EXPIRING: &str = r#"version = 1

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

#[test]
fn an_expired_exception_is_listed_after_the_ones_in_force_with_its_expires_date() {
    assert_eq!(
        rules_text(Path::new("t.toml"), &parse(EXPIRING), &all_available, day(), &[]),
        "rule file: t.toml\n\
         rules (1):\n  \
         lint-all  clippy  quality  error  paths: all files  available\n\
         not applicable (0):\n\
         exceptions in force (1):\n  \
         lint-all  src/new.rs  approved: bob 2026-11-17  reason: New.\n\
         exceptions expired (1):\n  \
         lint-all  src/old.rs  what: dead_code  expires: 2026-01-31  approved: bob 2026-01-02  reason: Old.\n\
         approvals: not checked (no [approvals])\n"
    );
}

#[test]
fn not_applicable_prints_its_count_then_each_entry_in_the_given_order_between_the_rules_and_the_exceptions() {
    let entries = [
        report::NotApplicable { rule: "tm-z".to_string(), engine: Engine::AstGrep, why: "param x not given".to_string() },
        report::NotApplicable {
            rule: "tm-a".to_string(),
            engine: Engine::Clippy,
            why: "its paths match no file in the rule file's folder".to_string(),
        },
    ];
    // Kills: entries reversed or sorted by rule; engine by its Debug name (AstGrep); count as rules.len(); header
    // after the exceptions.
    assert_eq!(
        rules_text(Path::new("t.toml"), &parse(EXPIRING), &all_available, day(), &entries),
        "rule file: t.toml\n\
         rules (1):\n  \
         lint-all  clippy  quality  error  paths: all files  available\n\
         not applicable (2):\n  \
         tm-z  ast-grep  param x not given\n  \
         tm-a  clippy  its paths match no file in the rule file's folder\n\
         exceptions in force (1):\n  \
         lint-all  src/new.rs  approved: bob 2026-11-17  reason: New.\n\
         exceptions expired (1):\n  \
         lint-all  src/old.rs  what: dead_code  expires: 2026-01-31  approved: bob 2026-01-02  reason: Old.\n\
         approvals: not checked (no [approvals])\n"
    );
}

#[test]
fn the_approvals_line_comes_last_and_names_the_by_word_or_says_not_checked() {
    // Kills: the line missing, printed before the exceptions, `by` printed by its Debug name (Author), or the
    // not-checked line printed when [approvals] is there.
    let rows = [
        ("version = 1\n[approvals]\nby = \"author\"\n", "approvals: by author\n"),
        ("version = 1\n[approvals]\nby = \"signature\"\n", "approvals: by signature\n"),
        ("version = 1\n", "approvals: not checked (no [approvals])\n"),
    ];
    for (text, last) in rows {
        let expected = format!(
            "rule file: t.toml\nrules (0):\nnot applicable (0):\nexceptions in force (0):\nexceptions expired (0):\n{last}"
        );
        assert_eq!(rules_text(Path::new("t.toml"), &parse(text), &all_available, day(), &[]), expected, "{text:?}");
    }
}

#[test]
fn the_project_ruff_rule_line_ends_with_its_mark_and_no_other_line_does() {
    let mut rf = parse(
        "version = 1\n\n[[rule]]\nid = \"lint-all\"\nengine = \"clippy\"\ncheck = \"clippy::all\"\nfix = \"Fix it.\"\n",
    );
    rf.rules.push(rules::Rule {
        severity: rules::Severity::Warning,
        ..rules::Rule::new("ruff-project", Engine::Ruff, "E,F")
    });
    let expected = "rule file: t.toml\n\
                    rules (2):\n  \
                    lint-all  clippy  quality  error  paths: all files  available\n  \
                    ruff-project  ruff  quality  warning  paths: all files  available  (from the project's ruff settings)\n\
                    not applicable (0):\n\
                    exceptions in force (0):\n\
                    exceptions expired (0):\n\
                    approvals: not checked (no [approvals])\n";
    assert_eq!(rules_text(Path::new("t.toml"), &rf, &all_available, day(), &[]), expected);
}
