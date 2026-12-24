// codechi:test zit
use super::resolve_base::resolve_base;
use super::CheckWorld;
use crate::UsageError;
use ports::RepoError;
use report::Oid;
use std::cell::RefCell;
use std::path::{Path, PathBuf};

const HEX: &str = "0123456789abcdef0123456789abcdef01234567";

const RULE_FILE: &str = "/repo/app/tao.toml";

fn world<'a>(
    toplevel: &'a dyn Fn(&Path) -> Result<PathBuf, RepoError>,
    rev_parse: &'a dyn Fn(&Path, &str) -> Result<Option<Oid>, RepoError>,
) -> CheckWorld<'a> {
    CheckWorld {
        files: Box::leak(Box::new(ports_fakes::FakeFiles::new())),
        toplevel,
        exists: &|_| unreachable!("exists"),
        read: &|_| unreachable!("read"),
        rev_parse,
        run_rules: &|_, _, _, _| unreachable!("run_rules"),
        run_rules_at_base: &|_, _, _, _, _, _| unreachable!("run_rules_at_base"),
        availability: &|_, _| unreachable!("availability"),
        ruff_project_rule: &|_, _| Ok(None),
        ruff_not_read: &|_, _, _| super::RuffNotRead::default(),
        silenced_by_settings: &|_, _, _, _, _| Ok(vec![]),
        build_report: &|_, _, _, _, _| unreachable!("build_report"),
        build_report_compared: &|_, _, _, _, _, _| unreachable!("build_report_compared"),
        approvals: &|_, _, _, _| unreachable!("approvals"),
        home: &|| unreachable!("home"),
        now: &|| unreachable!("now"),
        env: &|_| None,
        bound: crate::StateBound::DEFAULT,
    }
}

#[test]
fn no_base_calls_nothing_and_is_none() {
    let w = world(&|_| unreachable!("toplevel"), &|_, _| unreachable!("rev_parse"));
    assert_eq!(resolve_base(None, Path::new(RULE_FILE), &w), Ok(None));
}

#[test]
fn a_resolved_base_is_the_top_and_the_commit() {
    let asked = RefCell::new(Vec::new());
    let toplevel = |folder: &Path| {
        asked.borrow_mut().push(format!("toplevel {}", folder.display()));
        Ok(PathBuf::from("/repo"))
    };
    let rev_parse = |top: &Path, rev: &str| {
        asked.borrow_mut().push(format!("rev_parse {} {rev}", top.display()));
        Ok(Oid::parse(HEX))
    };
    let got = resolve_base(Some("main"), Path::new(RULE_FILE), &world(&toplevel, &rev_parse));
    assert_eq!(got, Ok(Some((PathBuf::from("/repo"), Oid::parse(HEX).unwrap()))));
    assert_eq!(*asked.borrow(), vec!["toplevel /repo/app", "rev_parse /repo main"]);
}

#[test]
fn no_repository_names_the_rule_file() {
    let w = world(&|_| Err(RepoError::NotAWorkingCopy), &|_, _| unreachable!("rev_parse"));
    assert_eq!(
        resolve_base(Some("main"), Path::new("/tmp/tao.toml"), &w),
        Err(UsageError {
            what: "the rule file /tmp/tao.toml is not inside a git repository; --base compares commits of the \
                   repository the rule file is in"
                .to_string(),
            fix: "Put the rule file inside the repository, or run without --base.".to_string(),
        })
    );
}

#[test]
fn a_git_failure_finding_the_top_keeps_the_git_error() {
    let toplevel = |folder: &Path| {
        assert_eq!(folder, Path::new("."));
        Err(RepoError::Failed { message: "fatal: broken".into(), exit_status: Some(128) })
    };
    let w = world(&toplevel, &|_, _| unreachable!("rev_parse"));
    assert_eq!(
        resolve_base(Some("main"), Path::new("tao.toml"), &w),
        Err(UsageError {
            what: "git could not find the repository top for --base: fatal: broken".to_string(),
            fix: "Run cctao check inside a git repository to use --base, or leave --base out.".to_string(),
        })
    );
}

#[test]
fn a_rev_naming_no_commit_is_a_usage_error() {
    let got = resolve_base(
        Some("nosuchrev"),
        Path::new(RULE_FILE),
        &world(&|_| Ok(PathBuf::from("/repo")), &|_, _| Ok(None)),
    );
    assert_eq!(
        got,
        Err(UsageError {
            what: "base 'nosuchrev' does not name a commit".to_string(),
            fix: "Pass a commit, branch or tag that exists, e.g. --base main.".to_string(),
        })
    );
}

#[test]
fn a_git_failure_resolving_the_rev_is_a_usage_error() {
    let rev_parse = |_: &Path, _: &str| {
        Err(RepoError::Failed { message: "fatal: broken".into(), exit_status: Some(128) })
    };
    let got = resolve_base(Some("main"), Path::new(RULE_FILE), &world(&|_| Ok(PathBuf::from("/repo")), &rev_parse));
    assert_eq!(
        got,
        Err(UsageError {
            what: "git could not resolve base 'main': fatal: broken".to_string(),
            fix: "Check that git runs here and that main exists.".to_string(),
        })
    );
}
