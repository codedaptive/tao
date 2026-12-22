// codechi:test rit
//! ZIT: the built cctao checks and imports real ruff settings in a disposable git repository.

use crate::windows_home_env::windows_home_env;
use procio::{Cmd, Output};
use serde_json::Value;
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Repo { root: PathBuf, project: PathBuf, home: PathBuf }

impl Repo {
    fn new() -> Self {
        let root = loop {
            let path = std::env::temp_dir().join(format!("cctao-ruff-proof-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
            match fs::create_dir(&path) {
                Ok(()) => break fs::canonicalize(path).unwrap(),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("{}: {e}", path.display()),
            }
        };
        let project = root.join("project");
        let home = root.join("home");
        fs::create_dir(&project).unwrap();
        fs::create_dir(&home).unwrap();
        let repo = Self { root, project, home };
        let version = repo.run("ruff", &["--version"]);
        let version_text = String::from_utf8_lossy(&version.stdout);
        assert_eq!(version.code, Some(0), "real ruff 0.17 required: {version_text}");
        assert!(version_text.starts_with("ruff 0.17."), "real ruff 0.17 required: {version_text}");
        repo.write("tao.toml", "version = 1\n[[rule]]\nid = \"own-f401\"\nengine = \"ruff\"\ncheck = \"F401\"\nfix = \"Remove unused imports.\"\n");
        repo.write("a.py", "import os\nx = None\nif x == None:\n    pass\n# This deliberately long comment is longer than the short line length configured for this project.\n");
        let init = repo.run("git", &["init", "-q"]);
        assert_eq!(init.code, Some(0), "{}", String::from_utf8_lossy(&init.stderr));
        let add = repo.run("git", &["add", "a.py", "tao.toml"]);
        assert_eq!(add.code, Some(0), "{}", String::from_utf8_lossy(&add.stderr));
        repo
    }

    fn write(&self, path: &str, contents: &str) {
        let path = self.project.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    /// Runs with only PATH, the test home, temp folder and git config switches (on Windows also the session and
    /// per-user home variables).
    fn run(&self, program: &str, args: &[&str]) -> Output {
        let mut env: Vec<(OsString, OsString)> = vec![
            ("PATH".into(), std::env::var_os("PATH").unwrap_or_else(|| "/usr/bin:/bin".into())),
            ("HOME".into(), self.home.as_os_str().into()),
            ("TMPDIR".into(), self.root.as_os_str().into()),
            ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
            ("GIT_CONFIG_GLOBAL".into(), self.home.join("no-gitconfig").into_os_string()),
        ];
        env.extend(windows_home_env(&self.home));
        procio::run(&Cmd {
            args: args.iter().map(OsString::from).collect(),
            cwd: Some(self.project.clone()),
            env_remove: std::env::vars_os().map(|(name, _)| name).collect(),
            env,
            ..Cmd::new(program)
        }).unwrap()
    }

    fn check(&self, args: &[&str]) -> Output { self.run(env!("CARGO_BIN_EXE_cctao"), args) }
}

impl Drop for Repo {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.root); }
}

const SETTINGS: &str = "line-length = 30\n[lint]\nselect = [\"F401\", \"E711\", \"E501\"]\nignore = [\"E501\"]\n";

// Rule ids and fixes change on import; path, location and engine message identify the same finding.
fn findings(report: &Value) -> BTreeSet<(String, u64, u64, String)> {
    report["findings"].as_array().unwrap().iter().map(|f| (
        f["path"].as_str().unwrap().to_owned(), f["line"].as_u64().unwrap(),
        f["col"].as_u64().unwrap(), f["what"].as_str().unwrap().to_owned(),
    )).collect()
}

#[test]
fn ruff_settings_proof_import_preserves_findings() {
    let repo = Repo::new();
    repo.write("ruff.toml", SETTINGS);
    let before = repo.check(&["check", "--json"]);
    let before_json: Value = serde_json::from_slice(&before.stdout).unwrap();
    let import = repo.check(&["import", "ruff"]);
    assert_eq!(import.code, Some(0), "{}", String::from_utf8_lossy(&import.stderr));
    let after = repo.check(&["check", "--json"]);
    let after_json: Value = serde_json::from_slice(&after.stdout).unwrap();
    assert_eq!(before.code, Some(1), "{before_json}");
    assert_eq!(after.code, Some(1), "{after_json}");
    let expected = BTreeSet::from([
        ("a.py".to_owned(), 1, 8, "`os` imported but unused".to_owned()),
        ("a.py".to_owned(), 3, 9, "Comparison to `None` should be `cond is None`".to_owned()),
    ]);
    assert_eq!(findings(&before_json), expected, "before: {before_json}");
    assert_eq!(findings(&after_json), expected, "after: {after_json}");
    for (report, source) in [(&before_json, "project"), (&after_json, "tao")] {
        assert!(report["settings_silenced"].as_array().unwrap().iter().any(|entry| entry["source"] == source && entry["silenced"].as_u64().is_some_and(|n| n > 0)), "{source}: {report}");
    }
}

fn not_read(project_settings: bool, suffix: &str) {
    let repo = Repo::new();
    if project_settings { repo.write("ruff.toml", SETTINGS); }
    let before = repo.check(&["check"]);
    repo.write("sub/ruff.toml", "[lint]\nselect = [\"F401\"]\n");
    let after = repo.check(&["check"]);
    assert_eq!(after.code, before.code);
    let stderr = String::from_utf8(after.stderr).unwrap();
    let warnings: Vec<_> = stderr.lines().filter(|line| line.contains("ruff settings not read:")).collect();
    assert_eq!(warnings, vec![format!("cctao: warning: ruff settings not read: sub/ruff.toml ({suffix})")], "{stderr}");
}

macro_rules! not_read_case {
    ($name:ident, $settings:expr, $suffix:expr) => {
        #[test]
        fn $name() { not_read($settings, $suffix); }
    };
}

not_read_case!(ruff_settings_proof_warns_with_config, true, "ruff reads only ruff.toml under --config");
not_read_case!(ruff_settings_proof_warns_when_isolated, false, "ruff runs with --isolated");

#[test]
fn ruff_settings_proof_warns_nested_rule_folder() {
    let repo = Repo::new();
    repo.write("a/b/tao.toml", &fs::read_to_string(repo.project.join("tao.toml")).unwrap());
    repo.write("a/b/m.py", "import os\n");
    let add = repo.run("git", &["add", "a/b/tao.toml", "a/b/m.py"]);
    assert_eq!(add.code, Some(0), "{}", String::from_utf8_lossy(&add.stderr));
    repo.write("a/b/sub/ruff.toml", "[lint]\nselect = [\"F401\"]\n");
    let output = repo.check(&["check", "--rules", "a/b/tao.toml"]);
    let stderr = String::from_utf8(output.stderr).unwrap();
    let warnings: Vec<_> = stderr.lines().filter(|line| line.contains("ruff settings not read:")).collect();
    assert_eq!(warnings, ["cctao: warning: ruff settings not read: a/b/sub/ruff.toml (ruff runs with --isolated)"], "{stderr}");
}

#[test]
fn ruff_settings_proof_no_line_when_no_run_completed() {
    let repo = Repo::new();
    repo.write("tao.toml", "version = 1\n[[rule]]\nid = \"own-f401\"\nengine = \"ruff\"\ncheck = \"F401\"\npaths = [\"missing/**/*.py\"]\nfix = \"Remove unused imports.\"\n");
    repo.write("ruff.toml", "line-length = 30\n");
    repo.write("sub/ruff.toml", "[lint]\nselect = [\"F401\"]\n");
    let output = repo.check(&["check"]);
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!stderr.lines().any(|line| line.contains("ruff settings not read:")), "{stderr}");
}
