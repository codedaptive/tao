// codechi:test zit
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use engines::run_rules_versioned_at;
use rules::{Engine, RelPath, RuleOutcome};

#[path = "support/git.rs"]
mod git_support;
#[path = "support/git_only_path.rs"]
mod git_only_path;
#[path = "support/link_program.rs"]
mod link_program;
#[path = "support/read_rule_file.rs"]
mod read_rule_file;
#[path = "support/disk_ports.rs"]
mod disk_ports;

struct TempFolder(PathBuf);

impl TempFolder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("engines-zit-{}-listing-dotgit-{name}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(fs::canonicalize(path).unwrap())
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

struct PathGuard(Option<OsString>);

impl PathGuard {
    fn restore(&self) {
        match &self.0 {
            Some(path) => std::env::set_var("PATH", path),
            None => std::env::remove_var("PATH"),
        }
    }
}

impl Drop for PathGuard {
    fn drop(&mut self) {
        self.restore();
    }
}

const TEST_NAME: &str = "listing_dotgit_reports_failed_listing_and_git_absence";
const CHILD_REPO: &str = "ENGINES_LISTING_DOTGIT_CHILD_REPO";
const CHILD_IN_REPOSITORY: &str = "ENGINES_LISTING_DOTGIT_CHILD_IN_REPOSITORY";

fn assert_ruff_finding(name: &str, outcome: &RuleOutcome) {
    let RuleOutcome::Findings(findings) = outcome else {
        panic!("{name}: expected findings, got {outcome:?}");
    };
    assert_eq!(findings.len(), 1, "{name}: {findings:?}");
    assert_eq!(findings[0].rule, "ruff-e711", "{name}");
    assert_eq!(findings[0].path, RelPath::new("example.py"), "{name}");
}

#[test]
fn listing_dotgit_reports_failed_listing_and_git_absence() {
    if let Some(repo) = std::env::var_os(CHILD_REPO) {
        let file = read_rule_file::read_rule_file(&Path::new(&repo).join("tao.toml")).unwrap();
        let runs = run_rules_versioned_at(&file, Path::new(&repo), &[], None, disk_ports::disk_ports()).runs;
        assert_eq!(runs.len(), 1, "{runs:?}");
        if std::env::var(CHILD_IN_REPOSITORY).unwrap().parse::<bool>().unwrap() {
            assert_eq!(runs[0].outcome, RuleOutcome::Failed {
                rule: "ruff-e711".into(), engine: Engine::Ruff, code: None, stderr: "version control unavailable".into(),
                errors: Vec::new(),
            });
        } else {
            assert_ruff_finding("git missing, no repository", &runs[0].outcome);
        }
        return;
    }

    let path_guard = PathGuard(std::env::var_os("PATH"));
    let ruff = procio::which("ruff").unwrap();
    let cases = [
        ("garbage HEAD", true, false),
        ("no repository", false, false),
        ("git missing, in repository", true, true),
        ("git missing, no repository", false, true),
    ];
    let mut failed = Vec::new();
    for (name, in_repository, git_missing) in cases {
        let result = std::panic::catch_unwind(|| {
            path_guard.restore();
            let folder = TempFolder::new(name);
            let bin = folder.0.join("bin");
            fs::create_dir(&bin).unwrap();
            link_program::link_program(&ruff, &bin);
            std::env::set_var("PATH", git_only_path::git_only_path(&bin));
            if in_repository {
                git_support::git(&folder.0, &["init", "-q"], b"");
            }
            if name == "garbage HEAD" {
                fs::write(folder.0.join(".git/HEAD"), "garbage\n").unwrap();
            }
            fs::write(folder.0.join("example.py"), "value = None\nif value == None:\n    pass\n").unwrap();
            fs::write(folder.0.join("tao.toml"), "version = 1\n[[rule]]\nid = \"ruff-e711\"\nengine = \"ruff\"\ncheck = \"E711\"\nfix = \"Use is None.\"\n").unwrap();
            if git_missing {
                let child_bin = folder.0.join("child-bin");
                fs::create_dir(&child_bin).unwrap();
                link_program::link_program(&ruff, &child_bin);
                let out = procio::run(&procio::Cmd {
                    args: vec!["--exact".into(), TEST_NAME.into(), "--test-threads=1".into()],
                    env: vec![
                        ("PATH".into(), child_bin.into()),
                        (CHILD_REPO.into(), folder.0.clone().into()),
                        (CHILD_IN_REPOSITORY.into(), in_repository.to_string().into()),
                    ],
                    ..procio::Cmd::new(std::env::current_exe().unwrap())
                }, &host::SystemClock::default()).unwrap();
                let stdout = String::from_utf8_lossy(&out.stdout);
                assert_eq!(out.code, Some(0), "{name}: {stdout}{}", String::from_utf8_lossy(&out.stderr));
                assert!(stdout.contains("1 passed"), "{name}: {stdout}");
                return;
            }
            let file = read_rule_file::read_rule_file(&folder.0.join("tao.toml")).unwrap();
            let runs = run_rules_versioned_at(&file, &folder.0, &[], None, disk_ports::disk_ports()).runs;
            assert_eq!(runs.len(), 1, "{name}: {runs:?}");
            if name == "garbage HEAD" {
                assert_eq!(runs[0].outcome, RuleOutcome::Failed {
                    rule: "ruff-e711".into(), engine: Engine::Ruff, code: None, stderr: "not a working copy".into(),
                    errors: Vec::new(),
                }, "{name}");
                return;
            }
            assert_ruff_finding(name, &runs[0].outcome);
        });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
