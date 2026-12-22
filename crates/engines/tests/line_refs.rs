// codechi:test zit
#[path = "support/disk_ports.rs"]
mod disk_ports;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::RwLock;

use engines::run_rules_versioned_at;
use rules::{Engine, Kind, RelPath, RuleOutcome, Severity};

#[path = "support/git.rs"]
mod git_support;
#[path = "support/git_only_path.rs"]
mod git_only_path;
#[path = "support/read_rule_file.rs"]
mod read_rule_file;

static NEXT_FOLDER: AtomicUsize = AtomicUsize::new(0);
static PATH_LOCK: RwLock<()> = RwLock::new(());

struct PathGuard(Option<OsString>);

impl Drop for PathGuard {
    fn drop(&mut self) {
        match &self.0 {
            Some(path) => std::env::set_var("PATH", path),
            None => std::env::remove_var("PATH"),
        }
    }
}

struct TempFolder(PathBuf);

impl TempFolder {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "engines-line-refs-{}-{}",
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
[[rule]]
id = "line-references"
engine = "git"
check = "line_refs"
kind = "security"
severity = "warning"
paths = ["docs/**"]
only_with_base = ONLY
fix = "Correct the reference."
params = { extensions = ["rs"] }
"#;

fn write_files(repo: &Path, files: &[(&str, &str)]) {
    for &(path, text) in files {
        let path = repo.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
}

fn check_case(
    initial: &[(&str, &str)],
    changed: &[(&str, &str)],
    only_with_base: bool,
    with_base: bool,
    expected: &[(&str, u32, &str)],
) {
    let _path_lock = PATH_LOCK.read().unwrap_or_else(|err| err.into_inner());
    let repo = TempFolder::new();
    git_support::git(&repo.0, &["init", "-q"], b"");
    fs::write(repo.0.join("tao.toml"), RULE_FILE.replace("ONLY", &only_with_base.to_string())).unwrap();
    write_files(&repo.0, initial);
    git_support::git(&repo.0, &["add", "-A"], b"");
    git_support::git(&repo.0, &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-q", "-m", "base"], b"");
    let commit = String::from_utf8(git_support::git(&repo.0, &["rev-parse", "HEAD"], b"")).unwrap();
    write_files(&repo.0, changed);
    let file = read_rule_file::read_rule_file(&repo.0.join("tao.toml")).unwrap();
    let mut runs = run_rules_versioned_at(&file, &repo.0, &[], with_base.then_some(commit.trim()), disk_ports::disk_ports()).runs;
    assert_eq!(runs.len(), 1, "{runs:?}");
    let run = runs.remove(0);
    assert_eq!(run.rule, "line-references");
    assert_eq!(run.engine, Engine::Git);
    let RuleOutcome::Findings(findings) = run.outcome else { panic!("expected findings, got {:?}", run.outcome) };
    assert_eq!(findings.len(), expected.len(), "{findings:?}");
    for (finding, &(path, line, what)) in findings.iter().zip(expected) {
        assert_eq!(finding.path, RelPath::new(path));
        assert_eq!(finding.line(), Some(line));
        assert_eq!(finding.what, what);
        assert_eq!(finding.kind, Kind::Security);
        assert_eq!(finding.severity, Severity::Warning);
        assert_eq!(finding.fix, "Correct the reference.");
    }
}

fn report_rows<T>(rows: &[T], name: impl Fn(&T) -> &str, check: impl Fn(&T) + std::panic::RefUnwindSafe) {
    let mut failed = Vec::new();
    for row in rows {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| check(row)));
        if result.is_err() {
            eprintln!("{}: FAILED", name(row));
            failed.push(name(row));
        } else {
            eprintln!("{}: passed", name(row));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn document_line_references() {
    let rows: &[(&str, &str, &[(&str, u32, &str)])] = &[
        ("existing", "docs/x.rs:3\n", &[]),
        ("past_end", "docs/x.rs:9\n", &[("docs/cite.md", 1, "docs/x.rs:9: past the end of docs/x.rs (3 lines)")]),
    ];
    report_rows(rows, |row| row.0, |row| {
        check_case(&[("docs/x.rs", "one\ntwo\nthree")], &[("docs/cite.md", row.1)], false, false, row.2);
    });
}

#[test]
fn line_counts_come_from_ripgrep() {
    let rows: &[(&str, &str, &str, &[(&str, u32, &str)])] = &[
        ("empty_file_has_none", "", "docs/x.rs:1\n", &[("docs/cite.md", 1, "docs/x.rs:1: past the end of docs/x.rs (0 lines)")]),
        ("last_line_without_ending_counts", "one\ntwo", "docs/x.rs:2\n", &[]),
        ("no_line_past_it", "one\ntwo", "docs/x.rs:3\n", &[("docs/cite.md", 1, "docs/x.rs:3: past the end of docs/x.rs (2 lines)")]),
    ];
    report_rows(rows, |row| row.0, |row| {
        check_case(&[("docs/x.rs", row.1)], &[("docs/cite.md", row.2)], false, false, row.3);
    });
}

#[test]
fn worked_example() {
    let guide = format!("{}see crates/rules/src/scope/scope.rs:4-12 for the fields\n", "filler\n".repeat(11));
    let rows: &[(&str, usize, &[(&str, u32, &str)])] = &[
        ("nine_lines", 9, &[("docs/guide.md", 12, "crates/rules/src/scope/scope.rs:4-12: past the end of crates/rules/src/scope/scope.rs (9 lines)")]),
        ("twelve_lines", 12, &[]),
    ];
    report_rows(rows, |row| row.0, |row| {
        let target = "line\n".repeat(row.1);
        check_case(&[("crates/rules/src/scope/scope.rs", &target)], &[("docs/guide.md", &guide)], false, false, row.2);
    });
}

#[test]
fn binary_files_are_skipped() {
    let late_nul = format!("docs/x.rs:9\n{}\0", "text\n".repeat(2000));
    let rows: &[(&str, &[(&str, &str)], &[(&str, &str)])] = &[
        ("late_nul_in_citing_file", &[("docs/x.rs", "one\ntwo\nthree\n")], &[("docs/cite.md", &late_nul)]),
        ("binary_target", &[("bin.rs", "one\0\ntwo\n")], &[("docs/cite.md", "bin.rs:3\n")]),
        ("binary_target_first_byte_nul", &[("bin.rs", "\0one\ntwo\n")], &[("docs/cite.md", "bin.rs:3\n")]),
    ];
    report_rows(rows, |row| row.0, |row| {
        check_case(row.1, row.2, false, false, &[]);
    });
}

#[test]
fn ripgrep_absent_is_not_available() {
    const CHILD: &str = "ENGINES_LINE_REFS_NO_RG_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let out = procio::run(&procio::Cmd {
            args: vec!["--exact".into(), "ripgrep_absent_is_not_available".into(), "--nocapture".into()],
            env: vec![(CHILD.into(), "1".into())],
            ..procio::Cmd::new(std::env::current_exe().unwrap())
        }, &host::SystemClock::default()).unwrap();
        assert_eq!(out.code, Some(0), "{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        return;
    }
    let _path_lock = PATH_LOCK.write().unwrap_or_else(|err| err.into_inner());
    let repo = TempFolder::new();
    git_support::git(&repo.0, &["init", "-q"], b"");
    fs::write(repo.0.join("tao.toml"), RULE_FILE.replace("ONLY", "false")).unwrap();
    write_files(&repo.0, &[("docs/cite.md", "docs/x.rs:9\n"), ("docs/x.rs", "one\n")]);
    let file = read_rule_file::read_rule_file(&repo.0.join("tao.toml")).unwrap();
    let bin = repo.0.join("bin");
    fs::create_dir(&bin).unwrap();
    let path = git_only_path::git_only_path(&bin);
    let _path_guard = PathGuard(std::env::var_os("PATH"));
    std::env::set_var("PATH", path);
    let mut runs = run_rules_versioned_at(&file, &repo.0, &[], None, disk_ports::disk_ports()).runs;
    assert_eq!(runs.len(), 1, "{runs:?}");
    let run = runs.remove(0);
    assert_eq!(run.rule, "line-references");
    assert_eq!(run.engine, Engine::Git);
    assert_eq!(run.outcome, RuleOutcome::NotAvailable {
        rule: "line-references".into(), engine: Engine::Git, why: "rg not found on PATH".into(),
    });
}

#[test]
fn git_failure_wins_when_ripgrep_is_absent() {
    const CHILD: &str = "ENGINES_LINE_REFS_GIT_FAILURE_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let out = procio::run(&procio::Cmd {
            args: vec!["--exact".into(), "git_failure_wins_when_ripgrep_is_absent".into(), "--nocapture".into()],
            env: vec![(CHILD.into(), "1".into())],
            ..procio::Cmd::new(std::env::current_exe().unwrap())
        }, &host::SystemClock::default()).unwrap();
        assert_eq!(out.code, Some(0), "{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        return;
    }
    let _path_lock = PATH_LOCK.write().unwrap_or_else(|err| err.into_inner());
    let rows = [("broken_head", false), ("corrupt_index", true)];
    report_rows(&rows, |row| row.0, |&(name, commit)| {
        let repo = TempFolder::new();
        git_support::git(&repo.0, &["init", "-q"], b"");
        fs::write(repo.0.join("tao.toml"), RULE_FILE.replace("ONLY", "false")).unwrap();
        write_files(&repo.0, &[("docs/cite.md", "docs/x.rs:9\n"), ("docs/x.rs", "one\n")]);
        if commit {
            git_support::git(&repo.0, &["add", "-A"], b"");
            git_support::git(&repo.0, &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-q", "-m", "base"], b"");
        }
        let file = read_rule_file::read_rule_file(&repo.0.join("tao.toml")).unwrap();
        let bin = repo.0.join("bin");
        fs::create_dir(&bin).unwrap();
        let path = git_only_path::git_only_path(&bin);
        fs::write(repo.0.join(if commit { ".git/index" } else { ".git/HEAD" }), "garbage\n").unwrap();
        let _path_guard = PathGuard(std::env::var_os("PATH"));
        std::env::set_var("PATH", path);
        let mut runs = run_rules_versioned_at(&file, &repo.0, &[], None, disk_ports::disk_ports()).runs;
        assert_eq!(runs.len(), 1, "{name}: {runs:?}");
        let outcome = runs.remove(0).outcome;
        assert!(matches!(outcome, RuleOutcome::Failed { .. }), "{name}: {outcome:?}");
        if commit {
            let RuleOutcome::Failed { stderr, .. } = outcome else { unreachable!() };
            assert!(stderr.to_lowercase().contains("index"), "{name}: {stderr}");
        }
    });
}

#[test]
fn bare_name_can_mean_multiple_files() {
    let rows: &[(&str, &str, &[(&str, u32, &str)])] = &[
        ("one_file_covers", "lib.rs:3\n", &[]),
        ("neither_file_covers", "lib.rs:50\n", &[("docs/cite.md", 1, "lib.rs:50: past the end of every file it can mean (2 files)")]),
    ];
    report_rows(rows, |row| row.0, |row| {
        check_case(&[("a/lib.rs", "one\n"), ("b/lib.rs", "one\ntwo\nthree\n")], &[("docs/cite.md", row.1)], false, false, row.2);
    });
}

#[test]
fn dot_path_is_relative_to_the_citing_document() {
    let rows: &[(&str, &str, &[(&str, u32, &str)])] = &[
        ("beside_document", "./local.rs:2\n", &[]),
        ("only_at_rule_folder", "./top.rs:1\n", &[("docs/cite.md", 1, "./top.rs:1: no file matches ./top.rs")]),
    ];
    report_rows(rows, |row| row.0, |row| {
        check_case(&[("top.rs", "one\n"), ("docs/local.rs", "one\ntwo\n")], &[("docs/cite.md", row.1)], false, false, row.2);
    });
}

#[test]
fn a_base_narrows_only_a_rule_marked_only_with_base() {
    let initial = &[("docs/x.rs", "one\ntwo\nthree\n"), ("docs/cite.md", "docs/x.rs:9\n")];
    let changed = "docs/x.rs:9\ndocs/x.rs:8\n";
    let rows: &[(&str, &str, bool, &[(&str, u32, &str)])] = &[
        ("unchanged", "docs/x.rs:9\n", true, &[]),
        ("added", changed, true, &[("docs/cite.md", 2, "docs/x.rs:8: past the end of docs/x.rs (3 lines)")]),
        ("base alone does not narrow the scan", changed, false, &[
            ("docs/cite.md", 1, "docs/x.rs:9: past the end of docs/x.rs (3 lines)"),
            ("docs/cite.md", 2, "docs/x.rs:8: past the end of docs/x.rs (3 lines)"),
        ]),
    ];
    report_rows(rows, |row| row.0, |&(_, text, only_with_base, expected)| {
        check_case(initial, &[("docs/cite.md", text)], only_with_base, true, expected);
    });
}
