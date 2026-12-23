// codechi:test zit
#[path = "support/disk_ports.rs"]
mod disk_ports;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use engines::{availability_in, run_rules_versioned_at, Availability};
use rules::{Engine, RelPath, RuleOutcome};

#[path = "support/git.rs"]
mod git_support;
#[path = "support/read_rule_file.rs"]
mod read_rule_file;

static NEXT_FOLDER: AtomicUsize = AtomicUsize::new(0);

struct TempFolder(PathBuf);

impl TempFolder {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "engines-change-adds-{}-{}",
            std::process::id(),
            NEXT_FOLDER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(fs::canonicalize(path).unwrap())
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

const RULE_FILE: &str = r#"version = 1
owner = "team"
[kits.project]
paths = ["docs/**"]
owner = "team"
[[rule]]
id = "governed-doc-bumped"
engine = "git"
check = "change_adds"
paths = ["docs/**/*.md"]
fix = "f"
params = { changed = ["docs/**/*.md"], adds = ["^version: "] }
"#;

enum Base {
    Commit,
    Absent,
    Named(&'static str),
}

enum Expected {
    Finding { path: &'static str, line: Option<u32>, what: &'static str },
    Clean,
    NoBase,
    Failed(&'static str),
}

fn git(repo: &Path, args: &[&str]) -> Vec<u8> {
    git_support::git(repo, args, b"")
}

fn check_change_adds(base: Base, expected: Expected, change: impl FnOnce(&Path)) {
    let repo = TempFolder::new();
    assert_eq!(availability_in(Engine::Git, &repo.0, disk_ports::disk_ports()), Availability::Available);
    git(&repo.0, &["init", "-q"]);
    fs::create_dir(repo.0.join("docs")).unwrap();
    fs::write(repo.0.join("tao.toml"), RULE_FILE).unwrap();
    fs::write(repo.0.join("docs/A.md"), "---\nversion: 1\n---\nbody\n").unwrap();
    git(&repo.0, &["add", "tao.toml", "docs/A.md"]);
    git(&repo.0, &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-q", "-m", "base"]);
    let commit = String::from_utf8(git(&repo.0, &["rev-parse", "HEAD"])).unwrap().trim().to_owned();
    change(&repo.0);
    let file = read_rule_file::read_rule_file(&repo.0.join("tao.toml")).unwrap();
    let base = match base {
        Base::Commit => Some(commit.as_str()),
        Base::Absent => None,
        Base::Named(name) => Some(name),
    };
    let mut runs = run_rules_versioned_at(&file, &repo.0, &[], base, disk_ports::disk_ports()).runs;
    assert_eq!(runs.len(), 1, "{runs:?}");
    let run = runs.remove(0);
    assert_eq!(run.rule, "governed-doc-bumped");
    assert_eq!(run.engine, Engine::Git);
    assert_eq!(run.raw_chars, None);
    match expected {
        Expected::Finding { path, line, what } => {
            let RuleOutcome::Findings(findings) = run.outcome else { panic!("expected findings, got {:?}", run.outcome) };
            assert_eq!(findings.len(), 1, "{findings:?}");
            assert_eq!(findings[0].path, RelPath::new(path));
            assert_eq!(findings[0].line(), line);
            assert_eq!(findings[0].what, what);
        }
        Expected::Clean => assert_eq!(run.outcome, RuleOutcome::Findings(vec![])),
        Expected::NoBase => assert_eq!(run.outcome, RuleOutcome::NotAvailable {
            rule: "governed-doc-bumped".into(), engine: Engine::Git, why: "reports only what a change adds; run with --base".into(),
        }),
        Expected::Failed(text) => {
            let RuleOutcome::Failed { rule, engine, stderr, .. } = run.outcome else { panic!("expected Failed, got {:?}", run.outcome) };
            assert_eq!(rule, "governed-doc-bumped");
            assert_eq!(engine, Engine::Git);
            assert!(stderr.contains(text), "{stderr}");
        }
    }
}

#[test]
fn changed_document_with_added_version_is_clean() {
    check_change_adds(Base::Commit, Expected::Clean, |repo| {
        fs::write(repo.join("docs/A.md"), "---\nversion: 2\n---\nbody\n").unwrap();
    });
}

#[test]
fn changed_document_without_added_version_is_reported() {
    check_change_adds(Base::Commit, Expected::Finding {
        path: "docs/A.md",
        line: Some(4),
        what: "changed since the base without adding a line matching ^version: ",
    }, |repo| {
        fs::write(repo.join("docs/A.md"), "---\nversion: 1\n---\nnew body\nbody\n").unwrap();
    });
}

#[cfg(unix)]
#[test]
fn symlink_to_changed_document_is_excluded_but_target_is_reported() {
    check_change_adds(Base::Commit, Expected::Finding {
        path: "docs/A.md",
        line: Some(4),
        what: "changed since the base without adding a line matching ^version: ",
    }, |repo| {
        fs::write(repo.join("docs/A.md"), "---\nversion: 1\n---\nnew body\nbody\n").unwrap();
        std::os::unix::fs::symlink("A.md", repo.join("docs/L.md")).unwrap();
    });
}

#[cfg(unix)]
#[test]
fn symlink_to_unchanged_out_of_scope_file_is_excluded() {
    check_change_adds(Base::Commit, Expected::Clean, |repo| {
        std::os::unix::fs::symlink("../tao.toml", repo.join("docs/L.md")).unwrap();
    });
}

#[test]
fn untracked_document_without_version_is_reported() {
    check_change_adds(Base::Commit, Expected::Finding {
        path: "docs/B.md",
        line: Some(1),
        what: "changed since the base without adding a line matching ^version: ",
    }, |repo| {
        fs::write(repo.join("docs/B.md"), "new document\n").unwrap();
    });
}

#[test]
fn untracked_document_with_version_is_clean() {
    check_change_adds(Base::Commit, Expected::Clean, |repo| {
        fs::write(repo.join("docs/B.md"), "---\nversion: 1\n---\nbody\n").unwrap();
    });
}

#[test]
fn deleted_document_is_clean() {
    check_change_adds(Base::Commit, Expected::Clean, |repo| {
        fs::remove_file(repo.join("docs/A.md")).unwrap();
    });
}

#[test]
fn without_base_is_not_available() {
    check_change_adds(Base::Absent, Expected::NoBase, |repo| {
        fs::write(repo.join("docs/A.md"), "---\nversion: 1\n---\nnew body\nbody\n").unwrap();
    });
}

#[test]
fn a_base_that_names_no_revision_fails() {
    check_change_adds(Base::Named("no-such-rev"), Expected::Failed("no-such-rev: not a revision in this repository"), |repo| {
        fs::write(repo.join("docs/A.md"), "---\nversion: 1\n---\nnew body\nbody\n").unwrap();
    });
}
