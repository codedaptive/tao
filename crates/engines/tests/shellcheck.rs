// codechi:test zit
#[path = "support/disk_ports.rs"]
mod disk_ports;
#[path = "support/env_guard.rs"]
mod env_guard;
use std::fs;
use std::path::Path;
use std::sync::Mutex;

static PATH_LOCK: Mutex<()> = Mutex::new(());

use engines::{availability_in, entry_of, run_rules_versioned_at, Availability};
use rules::{Engine, RuleOutcome};

#[path = "support/git.rs"]
mod git_support;
#[path = "support/path_without.rs"]
mod path_without;
#[path = "support/read_rule_file.rs"]
mod read_rule_file;
#[path = "support/temp_folder.rs"]
mod temp_folder;
use temp_folder::TempFolder;

fn git(repo: &Path, args: &[&str]) {
    git_support::git(repo, args, b"");
}

#[test]
fn shellcheck_entry_reports_sc2086_finding_and_missing_program() {
    let _path_lock = PATH_LOCK.lock().unwrap_or_else(|err| err.into_inner());
    assert_eq!(entry_of(Engine::ShellCheck).name, "shellcheck");

    let repo = TempFolder::new("shellcheck-entry");
    assert_eq!(availability_in(Engine::ShellCheck, &repo.0, disk_ports::disk_ports()), Availability::Available);
    git(&repo.0, &["init", "-q"]);
    fs::write(repo.0.join("quote.sh"), "#!/bin/sh\nname=$1\necho $name\n").unwrap();
    fs::write(repo.0.join("tao.toml"), r#"version = 1
[[rule]]
id = "quote"
engine = "shellcheck"
check = "SC2086"
kind = "quality"
severity = "warning"
fix = "Quote the variable."
"#).unwrap();
    git(&repo.0, &["add", "quote.sh", "tao.toml"]);
    let file = read_rule_file::read_rule_file(&repo.0.join("tao.toml")).unwrap();
    let runs = run_rules_versioned_at(&file, &repo.0, &[], None, disk_ports::disk_ports()).runs;
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].rule, "quote");
    assert_eq!(runs[0].engine, Engine::ShellCheck);
    assert!(matches!(&runs[0].outcome, RuleOutcome::Findings(_)), "expected Findings: {:?}", runs[0].outcome);
    let RuleOutcome::Findings(findings) = &runs[0].outcome else { unreachable!() };
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule, "quote");
    assert_eq!(findings[0].path, rules::RelPath::new("quote.sh"));
    assert_eq!(findings[0].line(), Some(3));
    assert_eq!(findings[0].what, "Double quote to prevent globbing and word splitting.");
    assert_eq!(findings[0].fix, "Quote the variable.");
    assert!(runs[0].raw_chars.is_some());

    let path = env_guard::EnvGuard::set(
        "PATH",
        path_without::path_without(&std::env::var_os("PATH").unwrap(), "shellcheck"),
    );
    let runs = run_rules_versioned_at(&file, &repo.0, &[], None, disk_ports::disk_ports()).runs;
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].rule, "quote");
    assert_eq!(runs[0].engine, Engine::ShellCheck);
    assert_eq!(runs[0].outcome, RuleOutcome::NotAvailable {
        rule: "quote".into(),
        engine: Engine::ShellCheck,
        why: "shellcheck not found on PATH".into(),
    });
    assert_eq!(runs[0].raw_chars, None);
    drop(path);
}

#[test]
fn shellcheck_failed_listing_and_outside_repository() {
    let _path_lock = PATH_LOCK.lock().unwrap_or_else(|err| err.into_inner());
    let mut failed = Vec::new();
    for (name, in_repository, stderr) in [
        ("git cannot list inside repository, shellcheck absent", true, "not a working copy"),
        ("shellcheck absent outside repository", false, "not a working copy"),
    ] {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let repo = TempFolder::new("shellcheck-entry");
            if in_repository {
                git(&repo.0, &["init", "-q"]);
            } else {
                assert!(!repo.0.ancestors().any(|dir| dir.join(".git").exists()),
                    "{name}: .git exists at or above temporary folder");
            }
            fs::write(repo.0.join("quote.sh"), "#!/bin/sh\nname=$1\necho $name\n").unwrap();
            fs::write(repo.0.join("tao.toml"), r#"version = 1
[[rule]]
id = "quote"
engine = "shellcheck"
check = "SC2086"
kind = "quality"
severity = "warning"
fix = "Quote the variable."
"#).unwrap();
            if in_repository {
                git(&repo.0, &["add", "quote.sh", "tao.toml"]);
                fs::write(repo.0.join(".git/HEAD"), "garbage\n").unwrap();
            }
            let file = read_rule_file::read_rule_file(&repo.0.join("tao.toml")).unwrap();
            let _path = env_guard::EnvGuard::set(
                "PATH",
                path_without::path_without(&std::env::var_os("PATH").unwrap(), "shellcheck"),
            );
            let runs = run_rules_versioned_at(&file, &repo.0, &[], None, disk_ports::disk_ports()).runs;
            assert_eq!(runs.len(), 1, "{name}");
            assert_eq!(runs[0].outcome, RuleOutcome::Failed {
                rule: "quote".into(), engine: Engine::ShellCheck, code: None, stderr: stderr.into(),
                errors: Vec::new(),
            }, "{name}");
        }));
        if result.is_err() {
            eprintln!("{name}: FAILED");
            failed.push(name);
        } else {
            eprintln!("{name}: passed");
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
