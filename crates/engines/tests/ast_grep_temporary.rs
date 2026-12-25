// codechi:test zit
#![cfg(unix)]

#[path = "support/disk_ports.rs"]
mod disk_ports;
use engines::run_rules_versioned_at;
use env_guard::EnvGuard;
use rules::{Engine, RuleFile, RuleOutcome};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

#[path = "support/env_guard.rs"]
mod env_guard;
#[path = "support/fake_program.rs"]
mod fake_program;
#[path = "support/git.rs"]
mod git_support;

static LOCK: Mutex<()> = Mutex::new(());

struct Repo(PathBuf);

impl Drop for Repo {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn ast_grep_modes_report_rule_write_and_change_failures() {
    let _lock = LOCK.lock().unwrap();
    let path = env::temp_dir().join(format!("engines-ast-grep-temporary-{}", std::process::id()));
    fs::create_dir(&path).unwrap();
    let repo = Repo(fs::canonicalize(path).unwrap());
    git_support::git(&repo.0, &["init", "-q"], b"");
    fs::write(repo.0.join("scan.yml"), "id: scan\nlanguage: Python\nrule:\n  kind: module\n").unwrap();
    fs::write(repo.0.join("run.py"), "def run(): pass\n").unwrap();
    fs::write(repo.0.join("ccting.json"),
        r#"{"resolve":[{"language":"python","call":"host.<name>","to":["<name>.py"]}]}"#).unwrap();
    git_support::git(&repo.0, &["add", "."], b"");
    git_support::git(&repo.0, &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "base"], b"");
    fake_program::fake_program(&repo.0, "ast-grep", &[], 0);
    let path = env::var_os("PATH").unwrap();
    let paths = std::iter::once(repo.0.clone()).chain(env::split_paths(&path));
    let _path = EnvGuard::set("PATH", env::join_paths(paths).unwrap());
    for (mode, params) in [
        ("plain", ""),
        ("count", r#"params = { count = "setup-vs-tests" }"#),
        ("resolve", r#"params = { resolve = "ccting.json" }"#),
    ] {
        let text = format!(r#"version = 1
[[rule]]
id = "scan"
engine = "ast-grep"
check = "scan.yml"
fix = "Fix the match."
{params}
"#);
        let file = RuleFile::parse(&text, &repo.0).unwrap();
        if mode == "count" {
            let runs = run_rules_versioned_at(&file, &repo.0, &[], Some("no-such-base"), disk_ports::disk_ports()).runs;
            assert_eq!(runs[0].outcome, RuleOutcome::Failed {
                rule: "scan".into(), engine: Engine::AstGrep, code: None,
                stderr: "no-such-base: not a revision in this repository".into(),
                errors: Vec::new(),
            });
        }
        let _temp = EnvGuard::set("TMPDIR", repo.0.join("scan.yml"));
        let runs = run_rules_versioned_at(&file, &repo.0, &[], Some("HEAD"), disk_ports::disk_ports()).runs;
        let RuleOutcome::Failed { code: None, stderr, .. } = &runs[0].outcome else {
            panic!("{mode}: {runs:?}");
        };
        assert!(stderr.starts_with("cannot write the filled ast-grep rule scan.yml: "), "{mode}: {stderr}");
    }
}
