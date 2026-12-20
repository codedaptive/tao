// codechi:test zit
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
            "engines-co-change-{}-{}",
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
paths = ["src/**", "docs/**"]
owner = "team"
[[rule]]
id = "interface-doc"
engine = "git"
check = "co_change"
paths = ["src/**"]
fix = "Update docs/INTERFACE.md."
[rule.params]
changed = ["src/*.rs"]
with = ["docs/INTERFACE.md"]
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

/// Commits tao.toml, src/lib.rs, src/util.rs and docs/INTERFACE.md as the base, applies `change` to the working
/// tree, runs the rule against `base` and checks its one run.
fn check_co_change(base: Base, expected: Expected, change: impl FnOnce(&Path)) {
    let repo = TempFolder::new();
    assert_eq!(availability_in(Engine::Git, &repo.0), Availability::Available);
    git(&repo.0, &["init", "-q"]);
    fs::create_dir(repo.0.join("src")).unwrap();
    fs::create_dir(repo.0.join("docs")).unwrap();
    fs::write(repo.0.join("tao.toml"), RULE_FILE).unwrap();
    fs::write(repo.0.join("src/lib.rs"), "one\n").unwrap();
    fs::write(repo.0.join("src/util.rs"), "util\n").unwrap();
    fs::write(repo.0.join("docs/INTERFACE.md"), "doc\n").unwrap();
    git(&repo.0, &["add", "tao.toml", "src/lib.rs", "src/util.rs", "docs/INTERFACE.md"]);
    git(&repo.0, &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-q", "-m", "base"]);
    let commit = String::from_utf8(git(&repo.0, &["rev-parse", "HEAD"])).unwrap().trim().to_owned();
    change(&repo.0);
    let file = read_rule_file::read_rule_file(&repo.0.join("tao.toml")).unwrap();
    let base = match base {
        Base::Commit => Some(commit.as_str()),
        Base::Absent => None,
        Base::Named(name) => Some(name),
    };
    let mut runs = run_rules_versioned_at(&file, &repo.0, &[], base).runs;
    assert_eq!(runs.len(), 1, "{runs:?}");
    let run = runs.remove(0);
    assert_eq!(run.rule, "interface-doc");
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
            rule: "interface-doc".into(), engine: Engine::Git, why: "reports only what a change adds; run with --base".into(),
        }),
        Expected::Failed(text) => {
            let RuleOutcome::Failed { rule, engine, stderr, .. } = run.outcome else { panic!("expected Failed, got {:?}", run.outcome) };
            assert_eq!(rule, "interface-doc");
            assert_eq!(engine, Engine::Git);
            assert!(stderr.contains(text), "{stderr}");
        }
    }
}

/// A without B: two lines added to src/lib.rs and an untracked src/new.rs.
fn change_a(repo: &Path) {
    fs::write(repo.join("src/lib.rs"), "one\ntwo\nthree\n").unwrap();
    fs::write(repo.join("src/new.rs"), "new\n").unwrap();
}

const A_WITHOUT_B: Expected = Expected::Finding {
    path: "src/lib.rs",
    line: Some(2),
    what: "2 file(s) matching changed changed since the base (src/lib.rs and 1 more), and no file matching with did (docs/INTERFACE.md)",
};

#[test]
fn a_without_b_is_reported_on_the_first_file() {
    check_co_change(Base::Commit, A_WITHOUT_B, change_a);
}

#[test]
fn an_untracked_file_the_rule_keeps_is_judged_at_line_one() {
    check_co_change(Base::Commit, Expected::Finding {
        path: "src/new.rs",
        line: Some(1),
        what: "1 file(s) matching changed changed since the base (src/new.rs), and no file matching with did (docs/INTERFACE.md)",
    }, |repo| fs::write(repo.join("src/new.rs"), "new\n").unwrap());
}

#[cfg(unix)]
#[test]
fn unreadable_untracked_files_the_rule_does_not_keep_are_skipped() {
    use std::os::unix::fs::PermissionsExt;

    check_co_change(Base::Commit, A_WITHOUT_B, |repo| {
        change_a(repo);
        fs::create_dir(repo.join("other")).unwrap();
        for path in [repo.join("other/secret.rs"), repo.join("src/notes.md")] {
            fs::write(&path, "secret\n").unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o000)).unwrap();
        }
    });
}

#[test]
fn a_with_b_is_clean() {
    check_co_change(Base::Commit, Expected::Clean, |repo| {
        change_a(repo);
        fs::write(repo.join("docs/INTERFACE.md"), "doc\nmore doc\n").unwrap();
    });
}

#[test]
fn without_base_is_not_available() {
    check_co_change(Base::Absent, Expected::NoBase, change_a);
}

#[test]
fn a_deleted_file_counts_with_no_line() {
    check_co_change(Base::Commit, Expected::Finding {
        path: "src/lib.rs",
        line: None,
        what: "1 file(s) matching changed changed since the base (src/lib.rs), and no file matching with did (docs/INTERFACE.md)",
    }, |repo| fs::remove_file(repo.join("src/lib.rs")).unwrap());
}

#[test]
fn untracked_empty_and_binary_files_count_with_no_line() {
    for bytes in [b"".as_slice(), b"a\0b"] {
        check_co_change(Base::Commit, Expected::Finding {
            path: "src/new.rs",
            line: None,
            what: "1 file(s) matching changed changed since the base (src/new.rs), and no file matching with did (docs/INTERFACE.md)",
        }, |repo| fs::write(repo.join("src/new.rs"), bytes).unwrap());
    }
}

#[test]
fn a_pure_rename_counts_both_paths_with_no_line() {
    check_co_change(Base::Commit, Expected::Finding {
        path: "src/tools.rs",
        line: None,
        what: "2 file(s) matching changed changed since the base (src/tools.rs and 1 more), and no file matching with did (docs/INTERFACE.md)",
    }, |repo| {
        git(repo, &["mv", "src/util.rs", "src/tools.rs"]);
    });
}

#[test]
fn a_copy_counts_only_the_new_path() {
    check_co_change(Base::Commit, Expected::Finding {
        path: "src/copy.rs",
        line: Some(1),
        what: "1 file(s) matching changed changed since the base (src/copy.rs), and no file matching with did (docs/INTERFACE.md)",
    }, |repo| {
        fs::copy(repo.join("src/lib.rs"), repo.join("src/copy.rs")).unwrap();
        git(repo, &["add", "src/copy.rs"]);
    });
}

#[test]
fn a_base_that_names_no_revision_fails() {
    check_co_change(Base::Named("no-such-rev"), Expected::Failed("no-such-rev: not a revision in this repository"), change_a);
}
