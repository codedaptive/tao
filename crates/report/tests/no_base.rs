// codechi:test zut

use ports_fakes::{FakeClock, FakeFiles, FakeRepo};

use report::{
    build_report_with_no_files_checked, ApprovalCheck, ApprovalsReport, CoversNothing,
    NotApplicable, ReportPorts, Silenced, Unverified,
};
use rules::{ApprovalsBy, Date, Engine, Exception, Finding, Kind, RelPath, Rule, RuleFile, RuleOutcome, Severity};
use std::path::PathBuf;

fn finding(path: &str, line: impl Into<Option<u32>>) -> Finding {
    Finding::new("r", (Engine::Clippy, Kind::Quality, Severity::Warning), RelPath::new(path), line, None, "w", "f")
}

#[test]
fn no_base_report_has_a_parseable_date() {
    let rules = RuleFile::new(PathBuf::from("/no/such/folder/for/report/tests"));
    let report = build_report_with_no_files_checked(
        &rules,
        vec![],
        None,
        Vec::new(),
        &ApprovalCheck::default(),
        &ReportPorts {
            repo: &FakeRepo::new(),
            files: &FakeFiles::new(),
            clock: &FakeClock::new(951_782_400),
        },
    ).unwrap();
    assert_eq!(report.date, "2000-02-29");
}

#[test]
fn no_base_keeps_every_finding_without_touching_the_folder() {
    let rules = RuleFile::new(PathBuf::from("/no/such/folder/for/report/tests"));
    let outcomes = vec![("r".to_string(), RuleOutcome::Findings(vec![finding("b.rs", 1), finding("a.rs", 5)]))];
    let report = build_report_with_no_files_checked(
        &rules,
        outcomes,
        None,
        Vec::new(),
        &ApprovalCheck::default(),
        &ReportPorts {
            repo: &FakeRepo::new(),
            files: &FakeFiles::new(),
            clock: &FakeClock::new(0),
        },
    ).unwrap();
    let places: Vec<_> = report.findings.iter().map(|f| (f.path.as_str(), f.line())).collect();
    assert_eq!(places, vec![("a.rs", Some(5)), ("b.rs", Some(1))]);
    assert_eq!((report.counts.findings, report.counts.warnings), (2, 2));
    assert_eq!(report.base, None);
    assert_eq!(report.base_mode, None);
}

#[test]
fn no_base_carries_the_given_approval_check() {
    let mut a = Exception::new("r", "a.rs", "reason a", "approver a");
    a.expires = Some(Date::new(9999, 12, 31).unwrap());
    let mut b = Exception::new("r", "b.rs", "reason b", "approver b");
    b.expires = Some(Date::new(9999, 12, 31).unwrap());
    let mut rules = RuleFile::new(PathBuf::from("/no/such/folder/for/report/tests"));
    rules.exceptions = vec![a.clone(), b.clone()];
    let check = ApprovalCheck {
        by: Some(ApprovalsBy::Author), checked: true, unverified: vec![(a, "author mismatch".into())],
    };
    let outcomes = vec![("r".into(), RuleOutcome::Findings(vec![finding("a.rs", 1), finding("b.rs", 2)]))];
    let report = build_report_with_no_files_checked(
        &rules,
        outcomes,
        None,
        vec![],
        &check,
        &ReportPorts {
            repo: &FakeRepo::new(),
            files: &FakeFiles::new(),
            clock: &FakeClock::new(0),
        },
    ).unwrap();

    assert_eq!(report.findings, vec![finding("a.rs", 1)]);
    assert_eq!(report.silenced, vec![Silenced { finding: finding("b.rs", 2), exception: b }]);
    assert_eq!(report.unverified, vec![Unverified {
        rule: "r".into(), path: RelPath::new("a.rs"), what: None, expires: "9999-12-31".into(),
        reason: "reason a".into(), approved: "approver a".into(), why: "author mismatch".into(),
    }]);
    assert_eq!(report.counts.unverified, 1);
    assert_eq!(report.approvals, ApprovalsReport { by: Some(ApprovalsBy::Author), checked: true });
    assert_eq!(report.exceptions_in_force, 2);
}

#[test]
fn a_flagged_rule_is_listed_by_whose_it_is() {
    let rows = [
        (
            "own-x",
            Engine::SwiftLint,
            vec![CoversNothing { rule: "own-x".to_string(), engine: Engine::SwiftLint }],
            vec![],
            (1, 0),
        ),
        (
            "tm-y",
            Engine::Ruff,
            vec![],
            vec![NotApplicable {
                rule: "tm-y".to_string(),
                engine: Engine::Ruff,
                why: "its paths match no file in the rule file's folder".to_string(),
            }],
            (0, 1),
        ),
    ];
    for (id, engine, covers_nothing, not_applicable, (covering, applying)) in rows {
        let mut rules = RuleFile::new(PathBuf::from("."));
        rules.rules = vec![Rule::new(id, engine, "lint")];
        let outcomes = vec![(id.to_string(), RuleOutcome::Findings(Vec::new()))];
        let no_files = vec![(id.to_string(), "its paths match no file in the rule file's folder".to_string())];
        let report = build_report_with_no_files_checked(
            &rules,
            outcomes,
            None,
            no_files,
            &ApprovalCheck::default(),
            &ReportPorts {
                repo: &FakeRepo::new(),
                files: &FakeFiles::new(),
                clock: &FakeClock::new(0),
            },
        ).unwrap();
        assert_eq!(report.covers_nothing, covers_nothing, "{id}");
        assert_eq!(report.not_applicable, not_applicable, "{id}");
        let counts = (report.counts.covers_nothing, report.counts.not_applicable, report.counts.findings);
        assert_eq!(counts, (covering, applying, 0), "{id}");
    }
}
