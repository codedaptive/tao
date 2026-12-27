// codechi:test zit
mod common;

use common::git_repo::{git, write, GitRepo};
use ports_fakes::FakeClock;
use report::{
    build_report_compared_checked, ApprovalCheck, ApprovalsReport, BaseMode, ReportError, ReportPorts, Unverified,
};
use rules::{ApprovalsBy, Date, Engine, Exception, Finding, Kind, RelPath, RuleFile, RuleOutcome, Severity};

fn finding(path: &str, line: u32) -> Finding {
    Finding::new(
        "r",
        (Engine::Clippy, Kind::Quality, Severity::Error),
        RelPath::new(path),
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
            vec![("r".into(), RuleOutcome::Findings(vec![finding("a.rs", 1)]))],
            (&repo.dir, base),
            vec![finding("a.rs", 1)],
            vec![],
            &ApprovalCheck::default(),
            &ReportPorts {
                repo: &repo_git::GitRepo::default(),
                files: &host::Disk,
                clock: &FakeClock::new(0),
            },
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
        let report = build_report_compared_checked(
            &RuleFile::new(repo.dir.clone()),
            vec![("r".into(), RuleOutcome::Findings(vec![finding("b.rs", 1)]))],
            (&repo.dir, &repo.base),
            vec![finding("a.rs", 1)],
            vec![],
            &ApprovalCheck::default(),
            &ReportPorts {
                repo: &repo_git::GitRepo::default(),
                files: &host::Disk,
                clock: &FakeClock::new(0),
            },
        ).unwrap();
        let paths: Vec<_> = report.findings.iter().map(|finding| finding.path.as_str()).collect();
        assert_eq!(paths, expected, "{name}");
    }
}

#[test]
fn rename_out_of_rule_folder_does_not_match_an_unrelated_file_inside() {
    let repo = GitRepo::new("rename_out", b"initial\n");
    write(&repo.dir, "sub/a.rs", b"base\n");
    git(&repo.dir, &["add", "sub/a.rs"]);
    git(&repo.dir, &["commit", "-q", "-m", "subfolder base"]);
    let output = git(&repo.dir, &["rev-parse", "HEAD"]);
    let base = report::Oid::parse(std::str::from_utf8(&output).unwrap().trim()).unwrap();
    git(&repo.dir, &["mv", "sub/a.rs", "b.rs"]);
    write(&repo.dir, "sub/b.rs", b"base\n");
    assert_eq!(git(&repo.dir, &["diff", "--cached", "--name-status", "-M"]), b"R100\tsub/a.rs\tb.rs\n");
    let report = build_report_compared_checked(
        &RuleFile::new(repo.dir.join("sub")),
        vec![("r".into(), RuleOutcome::Findings(vec![finding("b.rs", 1)]))],
        (&repo.dir, &base),
        vec![finding("a.rs", 1)],
        vec![],
        &ApprovalCheck::default(),
        &ReportPorts {
            repo: &repo_git::GitRepo::default(),
            files: &host::Disk,
            clock: &FakeClock::new(0),
        },
    ).unwrap();
    assert_eq!(report.findings, vec![finding("b.rs", 1)]);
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
    let report = build_report_compared_checked(
        &rules,
        vec![],
        (&repo.dir, &repo.base),
        vec![],
        vec![],
        &check,
        &ReportPorts {
            repo: &repo_git::GitRepo::default(),
            files: &host::Disk,
            clock: &FakeClock::new(0),
        },
    ).unwrap();
    assert_eq!(report.approvals, ApprovalsReport { by: Some(ApprovalsBy::Author), checked: true });
    assert_eq!(report.unverified, vec![Unverified {
        rule: "r".into(), path: RelPath::new("a.rs"), what: None, expires: "9999-12-31".into(),
        reason: "reason".into(), approved: "approver".into(), why: "author mismatch".into(),
    }]);
}

#[test]
fn an_unchanged_ident_file_gives_no_new_finding() {
    let mut repo = GitRepo::new("ident", b"$Id$\n");
    write(&repo.dir, ".gitattributes", b"a.rs ident\n");
    git(&repo.dir, &["add", "-A"]);
    git(&repo.dir, &["commit", "-q", "-m", "attrs"]);
    let output = git(&repo.dir, &["rev-parse", "HEAD"]);
    repo.base = report::Oid::parse(std::str::from_utf8(&output).unwrap().trim()).unwrap();

    std::fs::remove_file(repo.dir.join("a.rs")).unwrap();
    git(&repo.dir, &["checkout", "--", "a.rs"]);
    assert!(std::fs::read(repo.dir.join("a.rs")).unwrap().starts_with(b"$Id: "));
    assert!(git(&repo.dir, &["status", "--porcelain"]).is_empty());

    let report = build_report_compared_checked(
        &RuleFile::new(repo.dir.clone()),
        vec![("r".into(), RuleOutcome::Findings(vec![finding("a.rs", 1)]))],
        (&repo.dir, &repo.base),
        vec![finding("a.rs", 1)],
        vec![],
        &ApprovalCheck::default(),
        &ReportPorts {
            repo: &repo_git::GitRepo::default(),
            files: &host::Disk,
            clock: &FakeClock::new(0),
        },
    ).unwrap();
    assert_eq!(report.base_mode, Some(BaseMode::Compare));
    assert!(report.findings.is_empty());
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
            vec![("r".into(), RuleOutcome::Findings(vec![finding("a.rs", 3), finding("a.rs", 2)]))],
            (&repo.dir, &repo.base),
            vec![finding("a.rs", 2)],
            vec![],
            &ApprovalCheck::default(),
            &ReportPorts {
                repo: &repo_git::GitRepo::default(),
                files: &host::Disk,
                clock: &FakeClock::new(0),
            },
        ).unwrap();
        assert_eq!(report.base_mode, Some(BaseMode::Compare), "{name}");
        assert_eq!(report.findings, vec![finding("a.rs", 2)], "{name}");
    }
}
