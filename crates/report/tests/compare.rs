// codechi:test zit
#[allow(dead_code)]
mod common;

use common::git_repo::{git, write, GitRepo};
use report::{
    build_report_compared_checked, ApprovalCheck, ApprovalsReport, BaseMode, ReportError, Unverified,
};
use rules::{ApprovalsBy, Date, Engine, Exception, Finding, Kind, RelPath, RuleFile, RuleOutcome, Severity};

fn finding(line: u32) -> Finding {
    Finding::new(
        "r",
        (Engine::Clippy, Kind::Quality, Severity::Error),
        RelPath::new("a.rs"),
        line,
        None,
        "violation",
        "fix",
    )
}

#[test]
fn new_report_compared_errors() {
    for (name, outside) in [("outside_folder", true), ("missing_commit", false)] {
        let repo = GitRepo::new(name, b"base\n");
        let folder = if outside { std::env::temp_dir() } else { repo.dir.clone() };
        let rules = RuleFile::new(folder);
        let missing = report::Oid::parse("ffffffffffffffffffffffffffffffffffffffff").unwrap();
        let base = if outside { &repo.base } else { &missing };
        let result = build_report_compared_checked(
            &rules,
            vec![("r".into(), RuleOutcome::Findings(vec![finding(1)]))],
            (&repo.dir, base),
            vec![finding(1)],
            vec![],
            &ApprovalCheck::default(),
        );
        assert!(
            if outside {
                matches!(result, Err(ReportError::Folder { .. }))
            } else {
                matches!(result, Err(ReportError::Vcs(_)))
            },
            "{name}"
        );
    }
}

#[test]
fn new_report_compared_renames() {
    for (name, restore_old, expected) in [
        ("old_path_gone", false, vec![]),
        ("old_path_restored", true, vec!["b.rs"]),
    ] {
        let repo = GitRepo::new(name, b"base\n");
        git(&repo.dir, &["mv", "a.rs", "b.rs"]);
        if restore_old {
            write(&repo.dir, "a.rs", b"base\n");
        }
        assert_eq!(git(&repo.dir, &["diff", "--cached", "--name-status", "-M"]), b"R100\ta.rs\tb.rs\n", "{name}");
        let mut head = finding(1);
        head.path = RelPath::new("b.rs");
        let report = build_report_compared_checked(
            &RuleFile::new(repo.dir.clone()),
            vec![("r".into(), RuleOutcome::Findings(vec![head]))],
            (&repo.dir, &repo.base),
            vec![finding(1)],
            vec![],
            &ApprovalCheck::default(),
        ).unwrap();
        let paths: Vec<_> = report.findings.iter().map(|finding| finding.path.as_str()).collect();
        assert_eq!(paths, expected, "{name}");
    }
}

#[test]
fn compared_report_carries_the_given_approval_check() {
    let repo = GitRepo::new("checked", b"base\n");
    let mut exception = Exception::new("r", "a.rs", "reason", "approver");
    exception.expires = Some(Date::new(9999, 12, 31).unwrap());
    let mut rules = RuleFile::new(repo.dir.clone());
    rules.exceptions = vec![exception.clone()];
    let check = ApprovalCheck {
        by: Some(ApprovalsBy::Author),
        checked: true,
        unverified: vec![(exception, "author mismatch".into())],
    };
    let report =
        build_report_compared_checked(&rules, vec![], (&repo.dir, &repo.base), vec![], vec![], &check).unwrap();
    assert_eq!(report.approvals, ApprovalsReport { by: Some(ApprovalsBy::Author), checked: true });
    assert_eq!(report.unverified, vec![Unverified {
        rule: "r".into(), path: RelPath::new("a.rs"), what: None, expires: "9999-12-31".into(),
        reason: "reason".into(), approved: "approver".into(), why: "author mismatch".into(),
    }]);
}

#[test]
fn compares_base_commit_and_working_tree_lines() {
    for (name, base_text, head_text) in [
        ("lf", b"different\nsame\n".as_slice(), b"insert\ndifferent\nsame\n".as_slice()),
        ("crlf", b"different\r\nsame\r\n".as_slice(), b"insert\r\ndifferent\r\nsame\r\n".as_slice()),
        ("crlf_base_lf_head", b"different\r\nsame\r\n".as_slice(), b"insert\ndifferent\nsame\n".as_slice()),
    ] {
        let repo = GitRepo::new(name, base_text);
        write(&repo.dir, "a.rs", head_text);
        let rules = RuleFile::new(repo.dir.clone());
        let report = build_report_compared_checked(
            &rules,
            vec![("r".into(), RuleOutcome::Findings(vec![finding(3), finding(2)]))],
            (&repo.dir, &repo.base),
            vec![finding(2)],
            vec![],
            &ApprovalCheck::default(),
        ).unwrap();
        assert_eq!(report.base_mode, Some(BaseMode::Compare), "{name}");
        assert_eq!(report.findings, vec![finding(2)], "{name}");
    }
}
