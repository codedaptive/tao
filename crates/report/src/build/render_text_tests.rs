// codechi:test zut
use crate::{
    render_text, Counts, CoversNothing, EngineVersion, Expired, Failed, NotApplicable, NotAvailable, Report, Silenced,
};
use rules::{Engine, Exception, Finding, Kind, RelPath, Severity};

const ZERO_COUNTS: &str = "0 findings (0 errors, 0 warnings; 0 security), 0 silenced, 0 exceptions in force, \
    0 not available, 0 failed, 0 not applicable, 0 covers nothing, 0 expired, 0 unverified\n";

fn empty() -> Report {
    Report::default()
}

fn finding(severity: Severity, kind: Kind, owner: Option<&str>, col: Option<u32>) -> Finding {
    finding_at(12, severity, kind, owner, col)
}

fn finding_at(
    line: impl Into<Option<u32>>,
    severity: Severity,
    kind: Kind,
    owner: Option<&str>,
    col: Option<u32>,
) -> Finding {
    let mut finding = Finding::new(
        "no-unwrap",
        (Engine::Clippy, kind, severity),
        RelPath::new("src/main.rs"),
        line,
        col,
        "used unwrap",
        "return an error",
    );
    finding.owner = owner.map(str::to_string);
    finding
}

fn not_available(engine: Engine) -> NotAvailable {
    NotAvailable { rule: "r1".to_string(), engine, why: "not installed".to_string() }
}

fn failed(code: Option<i32>) -> Failed {
    Failed { rule: "r2".to_string(), engine: Engine::Ruff, code, stderr_tail: "boom".to_string() }
}

#[test]
fn an_empty_report_is_only_the_zero_counts_line() {
    assert_eq!(render_text(&empty()), ZERO_COUNTS);
}

#[test]
fn settings_silencers_are_counted_in_the_summary() {
    let mut rules = rules::RuleFile::new(std::path::PathBuf::from("."));
    rules.rules = vec![rules::Rule::new("r", Engine::Ruff, "S")];
    let entry = |n| crate::SettingsSilencer {
        source: crate::SettingsSource::Project, file: "pyproject.toml".into(),
        setting: "ignore".into(), entry: "S".into(), rule: "r".into(), silenced: n,
    };
    assert_eq!(
        render_text(&empty().with_settings_silenced(&rules, vec![entry(3), entry(1)])),
        "0 findings (0 errors, 0 warnings; 0 security), 4 silenced, 2 exceptions in force, 0 not available, \
         0 failed, 0 not applicable, 0 covers nothing, 0 expired, 0 unverified\n"
    );
}

#[test]
fn a_finding_with_col_and_owner_shows_both() {
    let report = Report {
        findings: vec![finding(Severity::Error, Kind::Security, Some("cli"), Some(5))],
        ..empty()
    };
    let expected = "src/main.rs:12:5  error security no-unwrap  owner cli\n  used unwrap\n  fix: return an error\n\n"
        .to_string()
        + ZERO_COUNTS;
    assert_eq!(render_text(&report), expected);
}

#[test]
fn a_finding_with_no_line_prints_its_path_alone() {
    let report = Report {
        findings: vec![
            finding_at(None, Severity::Error, Kind::Quality, None, Some(5)),
            finding_at(None, Severity::Warning, Kind::Quality, None, None),
        ],
        ..empty()
    };
    let expected = "src/main.rs  error quality no-unwrap\n  used unwrap\n  fix: return an error\n\n\
src/main.rs  warning quality no-unwrap\n  used unwrap\n  fix: return an error\n\n"
        .to_string()
        + ZERO_COUNTS;
    assert_eq!(render_text(&report), expected);
}

#[test]
fn finding_library_and_sample_references_render_in_each_combination() {
    let cases = [
        ("library and sample", Some("serde_json"), Some("docs/x.rs"),
         "src/main.rs:12  warning quality no-unwrap\n  used unwrap\n  fix: return an error\n  use: serde_json; see docs/x.rs\n\n"),
        ("library only", Some("serde_json"), None,
         "src/main.rs:12  warning quality no-unwrap\n  used unwrap\n  fix: return an error\n  use: serde_json\n\n"),
        ("sample only", None, Some("docs/x.rs"),
         "src/main.rs:12  warning quality no-unwrap\n  used unwrap\n  fix: return an error\n  see: docs/x.rs\n\n"),
        ("neither", None, None,
         "src/main.rs:12  warning quality no-unwrap\n  used unwrap\n  fix: return an error\n\n"),
    ];
    for (label, library, sample, expected) in cases {
        let mut finding = finding(Severity::Warning, Kind::Quality, None, None);
        finding.library = library.map(str::to_string);
        finding.sample = sample.map(str::to_string);
        let report = Report { findings: vec![finding], ..empty() };
        assert_eq!(render_text(&report), expected.to_string() + ZERO_COUNTS, "{label}");
    }
}

#[test]
fn findings_keep_report_order() {
    let report = Report {
        findings: vec![
            finding(Severity::Warning, Kind::Quality, None, None),
            finding(Severity::Error, Kind::Security, None, Some(1)),
        ],
        ..empty()
    };
    let expected = "src/main.rs:12  warning quality no-unwrap\n  used unwrap\n  fix: return an error\n\n\
src/main.rs:12:1  error security no-unwrap\n  used unwrap\n  fix: return an error\n\n"
        .to_string()
        + ZERO_COUNTS;
    assert_eq!(render_text(&report), expected);
}

#[test]
fn a_silenced_finding_is_not_listed() {
    let exception = Exception::new("no-unwrap", "src/main.rs", "startup only", "maintainer, 2026-11-17");
    let silenced = Silenced { finding: finding(Severity::Error, Kind::Quality, None, None), exception };
    let report = Report { silenced: vec![silenced], ..empty() };
    assert_eq!(render_text(&report), ZERO_COUNTS);
}

#[test]
fn a_not_available_rule_gets_its_line() {
    let report = Report { not_available: vec![not_available(Engine::SwiftLint)], ..empty() };
    assert_eq!(render_text(&report), "not available: r1 (swiftlint): not installed\n".to_string() + ZERO_COUNTS);
}

#[test]
fn a_failed_rule_with_a_code_shows_the_exit_code_and_no_stderr() {
    let report = Report { failed: vec![failed(Some(2))], ..empty() };
    assert_eq!(render_text(&report), "failed: r2 (ruff), exit 2\n".to_string() + ZERO_COUNTS);
}

#[test]
fn a_failed_rule_without_a_code_says_no_exit_code() {
    let report = Report { failed: vec![failed(None)], ..empty() };
    assert_eq!(render_text(&report), "failed: r2 (ruff), no exit code\n".to_string() + ZERO_COUNTS);
}

#[test]
fn not_available_lines_come_before_failed_lines() {
    let report = Report { failed: vec![failed(None)], not_available: vec![not_available(Engine::Ruff)], ..empty() };
    let expected =
        "not available: r1 (ruff): not installed\nfailed: r2 (ruff), no exit code\n".to_string() + ZERO_COUNTS;
    assert_eq!(render_text(&report), expected);
    let mixed = Report {
        findings: vec![finding(Severity::Watch, Kind::Quality, Some("cli"), None)],
        failed: vec![failed(Some(2)), failed(Some(1))],
        ..report
    };
    assert_eq!(render_text(&mixed), "src/main.rs:12  watch quality no-unwrap  owner cli\n  used unwrap\n  fix: return an error\n\n\
        not available: r1 (ruff): not installed\nfailed: r2 (ruff), exit 2\nfailed: r2 (ruff), exit 1\n".to_string() + ZERO_COUNTS);
}

#[test]
fn the_counts_line_carries_each_count_in_its_place() {
    let report = Report {
        exceptions_in_force: 6,
        counts: Counts {
            findings: 9,
            errors: 4,
            warnings: 5,
            quality: 11,
            security: 3,
            silenced: 2,
            not_available: 7,
            failed: 8,
            skipped: 0,
            not_applicable: 10,
            covers_nothing: 12,
            expired: 13,
            unverified: 0,
        },
        ..empty()
    };
    assert_eq!(
        render_text(&report),
        "9 findings (4 errors, 5 warnings; 3 security), 2 silenced, 6 exceptions in force, 7 not available, \
         8 failed, 10 not applicable, 12 covers nothing, 13 expired, 0 unverified\n"
    );
}

#[test]
fn each_engine_has_its_rule_file_name() {
    let report = Report {
        not_available: vec![
            not_available(Engine::Clippy),
            not_available(Engine::SwiftLint),
            not_available(Engine::Ruff),
            not_available(Engine::AstGrep),
            not_available(Engine::Tessera),
        ],
        ..empty()
    };
    let expected = "not available: r1 (clippy): not installed\n\
not available: r1 (swiftlint): not installed\n\
not available: r1 (ruff): not installed\n\
not available: r1 (ast-grep): not installed\n\
not available: r1 (ting): not installed\n".to_string() + ZERO_COUNTS;
    assert_eq!(render_text(&report), expected);
}

fn ran(engine: Engine, version: Option<&str>) -> EngineVersion {
    EngineVersion::new(engine, version.map(str::to_string))
}

#[test]
fn the_engines_line_lists_each_engine_and_version_in_report_order() {
    let engines = vec![ran(Engine::AstGrep, Some("0.39.1")), ran(Engine::Ruff, Some("0.6.0"))];
    let report = Report { engines, ..empty() };
    assert_eq!(render_text(&report), "engines: ast-grep 0.39.1, ruff 0.6.0\n".to_string() + ZERO_COUNTS);
}

#[test]
fn the_engines_line_is_not_sorted() {
    let engines = vec![ran(Engine::Ruff, Some("0.6.0")), ran(Engine::AstGrep, Some("0.39.1"))];
    let report = Report { engines, ..empty() };
    assert_eq!(render_text(&report), "engines: ruff 0.6.0, ast-grep 0.39.1\n".to_string() + ZERO_COUNTS);
}

#[test]
fn an_engine_without_a_version_says_version_unknown() {
    let report = Report { engines: vec![ran(Engine::Clippy, None)], ..empty() };
    assert_eq!(render_text(&report), "engines: clippy (version unknown)\n".to_string() + ZERO_COUNTS);
}

#[test]
fn an_untested_engine_says_untested_after_its_version_text() {
    let engines = vec![
        ran(Engine::AstGrep, Some("0.39.1")),
        EngineVersion::new(Engine::Ruff, Some("0.7.0".to_string())).with_tested(false),
        EngineVersion::new(Engine::Clippy, None).with_tested(false),
    ];
    let report = Report { engines, ..empty() };
    let expected = "engines: ast-grep 0.39.1, ruff 0.7.0 (untested), clippy (version unknown) (untested)\n";
    assert_eq!(render_text(&report), expected.to_string() + ZERO_COUNTS);
}

#[test]
fn the_engines_line_comes_after_failed_lines_and_before_counts() {
    let report = Report {
        failed: vec![failed(Some(2))],
        engines: vec![ran(Engine::Ruff, Some("0.6.0")), ran(Engine::Clippy, None)],
        ..empty()
    };
    let expected =
        "failed: r2 (ruff), exit 2\nengines: ruff 0.6.0, clippy (version unknown)\n".to_string() + ZERO_COUNTS;
    assert_eq!(render_text(&report), expected);
}

fn not_applicable(rule: &str, engine: Engine) -> NotApplicable {
    NotApplicable { rule: rule.to_string(), engine, why: "no swift files".to_string() }
}

#[test]
fn a_not_applicable_rule_is_only_counted() {
    let report = Report {
        not_applicable: vec![not_applicable("r3", Engine::SwiftLint)],
        counts: Counts { not_applicable: 1, ..Counts::default() },
        ..empty()
    };
    assert_eq!(
        render_text(&report),
        "0 findings (0 errors, 0 warnings; 0 security), 0 silenced, 0 exceptions in force, 0 not available, \
         0 failed, 1 not applicable, 0 covers nothing, 0 expired, 0 unverified\n"
    );
}

#[test]
fn skipped_lines_follow_failures_and_precede_coverage_without_changing_the_summary() {
    let report = Report {
        failed: vec![failed(Some(2))],
        covers_nothing: vec![covers_nothing("r4", Engine::AstGrep)],
        counts: Counts { failed: 1, covers_nothing: 1, ..Counts::default() },
        ..empty()
    };
    let entries = vec![
        crate::Skipped { rule: "z".into(), engine: Engine::Ruff, path: RelPath::new("z.py"), why: "missing".into() },
        crate::Skipped { rule: "a".into(), engine: Engine::Clippy, path: RelPath::new("a.rs"), why: "unreadable".into() },
    ];
    for (files, lines) in [
        (vec![], ""),
        (entries, "skipped: z.py (z): missing\nskipped: a.rs (a): unreadable\n"),
    ] {
        assert_eq!(render_text(&report.clone().with_skipped(files)), format!(
            "failed: r2 (ruff), exit 2\n{lines}covers nothing: r4 (ast-grep)\n\
             0 findings (0 errors, 0 warnings; 0 security), 0 silenced, 0 exceptions in force, 0 not available, \
             1 failed, 0 not applicable, 1 covers nothing, 0 expired, 0 unverified\n"
        ));
    }
}

fn covers_nothing(rule: &str, engine: Engine) -> CoversNothing {
    CoversNothing { rule: rule.to_string(), engine }
}

#[test]
fn a_covers_nothing_rule_gets_its_line() {
    let report = Report { covers_nothing: vec![covers_nothing("r4", Engine::AstGrep)], ..empty() };
    assert_eq!(render_text(&report), "covers nothing: r4 (ast-grep)\n".to_string() + ZERO_COUNTS);
}

#[test]
fn covers_nothing_lines_keep_report_order() {
    let report = Report {
        covers_nothing: vec![covers_nothing("zz", Engine::Ruff), covers_nothing("aa", Engine::Clippy)],
        ..empty()
    };
    let expected = "covers nothing: zz (ruff)\ncovers nothing: aa (clippy)\n".to_string() + ZERO_COUNTS;
    assert_eq!(render_text(&report), expected);
}

#[test]
fn covers_nothing_lines_come_after_failed_lines_and_before_the_engines_line() {
    let report = Report {
        failed: vec![failed(Some(2))],
        covers_nothing: vec![covers_nothing("r4", Engine::AstGrep)],
        not_applicable: vec![not_applicable("r3", Engine::SwiftLint)],
        engines: vec![ran(Engine::Ruff, Some("0.6.0"))],
        counts: Counts { failed: 1, not_applicable: 2, covers_nothing: 3, ..Counts::default() },
        ..empty()
    };
    let expected = "failed: r2 (ruff), exit 2\ncovers nothing: r4 (ast-grep)\n\
engines: ruff 0.6.0\n\
0 findings (0 errors, 0 warnings; 0 security), 0 silenced, 0 exceptions in force, 0 not available, 1 failed, \
2 not applicable, 3 covers nothing, 0 expired, 0 unverified\n";
    assert_eq!(render_text(&report), expected);
}

fn expired(rule: &str, path: &str) -> Expired {
    Expired {
        rule: rule.to_string(),
        path: RelPath::new(path),
        what: None,
        expires: "2026-11-30".to_string(),
        reason: "startup only".to_string(),
        approved: "maintainer, 2026-11-17".to_string(),
    }
}

#[test]
fn an_expired_exception_gets_its_line() {
    let report = Report { expired: vec![expired("no-unwrap", "src/main.rs")], ..empty() };
    assert_eq!(render_text(&report), "expired: no-unwrap src/main.rs (expired 2026-11-30)\n".to_string() + ZERO_COUNTS);
}

#[test]
fn expired_lines_come_after_covers_nothing_lines_and_before_the_engines_line() {
    let report = Report {
        covers_nothing: vec![covers_nothing("r4", Engine::AstGrep)],
        not_applicable: vec![not_applicable("r3", Engine::SwiftLint)],
        expired: vec![expired("zz", "b.rs"), expired("aa", "a.rs")],
        engines: vec![ran(Engine::Ruff, Some("0.6.0"))],
        counts: Counts { not_applicable: 4, covers_nothing: 5, expired: 6, ..Counts::default() },
        ..empty()
    };
    let expected = "covers nothing: r4 (ast-grep)\n\
expired: zz b.rs (expired 2026-11-30)\n\
expired: aa a.rs (expired 2026-11-30)\n\
engines: ruff 0.6.0\n\
0 findings (0 errors, 0 warnings; 0 security), 0 silenced, 0 exceptions in force, 0 not available, 0 failed, \
4 not applicable, 5 covers nothing, 6 expired, 0 unverified\n";
    assert_eq!(render_text(&report), expected);
}

#[test]
fn unverified_lines_follow_expired_and_precede_engines() {
    let entry = |rule: &str, path: &str, why: &str| crate::Unverified {
        rule: rule.into(), path: RelPath::new(path), what: None, expires: "2026-12-31".into(),
        reason: "reason".into(), approved: "maintainer".into(), why: why.into(),
    };
    let report = Report {
        expired: vec![expired("old", "old.rs")],
        unverified: vec![entry("first", "a.rs", "no signature"), entry("second", "b.rs", "unknown author")],
        engines: vec![ran(Engine::Ruff, Some("0.6.0"))],
        counts: Counts { expired: 1, unverified: 2, ..Counts::default() },
        ..empty()
    };
    assert_eq!(
        render_text(&report),
        "expired: old old.rs (expired 2026-11-30)\nunverified: first a.rs (no signature)\n\
         unverified: second b.rs (unknown author)\nengines: ruff 0.6.0\n\
         0 findings (0 errors, 0 warnings; 0 security), 0 silenced, 0 exceptions in force, 0 not available, \
         0 failed, 0 not applicable, 0 covers nothing, 1 expired, 2 unverified\n"
    );
}

#[test]
fn counts_line_nouns_agree_with_each_count() {
    let cases = [
        ("findings 0", [0, 1, 1, 2],
         "0 findings (1 error, 1 warning; 0 security), 0 silenced, 2 exceptions in force, 0 not available, \
          0 failed, 0 not applicable, 0 covers nothing, 0 expired, 0 unverified\n"),
        ("findings 1", [1, 1, 1, 2],
         "1 finding (1 error, 1 warning; 0 security), 0 silenced, 2 exceptions in force, 0 not available, \
          0 failed, 0 not applicable, 0 covers nothing, 0 expired, 0 unverified\n"),
        ("findings 2", [2, 1, 1, 2],
         "2 findings (1 error, 1 warning; 0 security), 0 silenced, 2 exceptions in force, 0 not available, \
          0 failed, 0 not applicable, 0 covers nothing, 0 expired, 0 unverified\n"),
        ("errors 0", [2, 0, 1, 2],
         "2 findings (0 errors, 1 warning; 0 security), 0 silenced, 2 exceptions in force, 0 not available, \
          0 failed, 0 not applicable, 0 covers nothing, 0 expired, 0 unverified\n"),
        ("errors 2", [2, 2, 1, 2],
         "2 findings (2 errors, 1 warning; 0 security), 0 silenced, 2 exceptions in force, 0 not available, \
          0 failed, 0 not applicable, 0 covers nothing, 0 expired, 0 unverified\n"),
        ("warnings 0", [2, 1, 0, 2],
         "2 findings (1 error, 0 warnings; 0 security), 0 silenced, 2 exceptions in force, 0 not available, \
          0 failed, 0 not applicable, 0 covers nothing, 0 expired, 0 unverified\n"),
        ("warnings 2", [2, 1, 2, 2],
         "2 findings (1 error, 2 warnings; 0 security), 0 silenced, 2 exceptions in force, 0 not available, \
          0 failed, 0 not applicable, 0 covers nothing, 0 expired, 0 unverified\n"),
        ("exceptions 0", [2, 1, 1, 0],
         "2 findings (1 error, 1 warning; 0 security), 0 silenced, 0 exceptions in force, 0 not available, \
          0 failed, 0 not applicable, 0 covers nothing, 0 expired, 0 unverified\n"),
        ("exceptions 1", [2, 1, 1, 1],
         "2 findings (1 error, 1 warning; 0 security), 0 silenced, 1 exception in force, 0 not available, \
          0 failed, 0 not applicable, 0 covers nothing, 0 expired, 0 unverified\n"),
    ];
    let mut failures = Vec::new();
    for (name, [findings, errors, warnings, exceptions], expected) in cases {
        let mut report = Report::default();
        report.counts.findings = findings;
        report.counts.errors = errors;
        report.counts.warnings = warnings;
        report.exceptions_in_force = exceptions;
        let actual = render_text(&report);
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
