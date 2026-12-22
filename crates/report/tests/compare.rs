// codechi:test rit
#[allow(dead_code)]
mod common;

use common::git_repo::{write, GitRepo};
use report::{
    build_report_compared, build_report_compared_checked, ApprovalCheck, ApprovalsReport, BaseMode, Unverified,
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
        let report = build_report_compared(
            &rules,
            vec![("r".into(), RuleOutcome::Findings(vec![finding(3), finding(2)]))],
            (&repo.dir, &repo.base),
            vec![finding(2)],
            vec![],
        ).unwrap();
        assert_eq!(report.base_mode, Some(BaseMode::Compare), "{name}");
        assert_eq!(report.findings, vec![finding(2)], "{name}");
    }
}
