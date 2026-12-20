// codechi:test zit
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use engines::run_rules_versioned_at;
use rules::{Engine, Kind, RelPath, RuleOutcome, Severity};

#[path = "support/git.rs"]
mod git_support;
#[path = "support/read_rule_file.rs"]
mod read_rule_file;

static NEXT_FOLDER: AtomicUsize = AtomicUsize::new(0);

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
    let repo = TempFolder::new();
    git_support::git(&repo.0, &["init", "-q"], b"");
    fs::write(repo.0.join("tao.toml"), RULE_FILE.replace("ONLY", &only_with_base.to_string())).unwrap();
    write_files(&repo.0, initial);
    git_support::git(&repo.0, &["add", "-A"], b"");
    git_support::git(&repo.0, &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-q", "-m", "base"], b"");
    let commit = String::from_utf8(git_support::git(&repo.0, &["rev-parse", "HEAD"], b"")).unwrap();
    write_files(&repo.0, changed);
    let file = read_rule_file::read_rule_file(&repo.0.join("tao.toml")).unwrap();
    let mut runs = run_rules_versioned_at(&file, &repo.0, &[], with_base.then_some(commit.trim())).runs;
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
fn binary_files() {
    let initial = &[("docs/x.rs", "one\ntwo\nthree"), ("bin.rs", "one\0\ntwo\n")];
    let rows: &[(&str, &[(&str, &str)], &[(&str, u32, &str)])] = &[
        ("binary_document", &[("docs/bin.md", "\0docs/x.rs:9\n")], &[]),
        ("binary_target_last_line", &[("docs/cite.md", "bin.rs:2\n")], &[]),
        (
            "binary_target_past_end",
            &[("docs/cite.md", "bin.rs:3\n")],
            &[("docs/cite.md", 1, "bin.rs:3: past the end of bin.rs (2 lines)")],
        ),
    ];
    report_rows(rows, |row| row.0, |row| {
        check_case(initial, row.1, false, false, row.2);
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
