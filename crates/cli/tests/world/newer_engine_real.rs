// codechi:test rit
//! Unix RIT: the real CLI joins engines' version probe/ruff adapter and report serialization. run_check reports a
//! newer ruff as untested, and run_rules reaches version_at -> engines::version_in; both warn once per engine.
//! The external ruff is a child-PATH stub; git, rule files, source files and the cctao binary are real.

#![cfg(unix)]

use procio::{Cmd, Output};
use serde_json::{json, Value};
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);
const WARNING: &str = concat!(
    "cctao: warning: ruff 0.18.0 is newer than cctao ", env!("CARGO_PKG_VERSION"),
    " was tested with (0.17); its findings may differ\n"
);

/// A repository and isolated child home/PATH, all made here and removed on drop.
struct Repo(PathBuf);

impl Repo {
    fn new() -> Self {
        let repo = loop {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("cctao-newer-engine-{}-{n}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => break Self(fs::canonicalize(path).unwrap()),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("cannot make {}: {e}", path.display()),
            }
        };
        fs::create_dir(repo.0.join("home")).unwrap();
        fs::create_dir(repo.0.join("stubs")).unwrap();
        let ruff = repo.0.join("stubs/ruff");
        let log = repo.0.join("probes").display().to_string().replace('\'', "'\\''");
        fs::write(&ruff, format!("#!/bin/sh\ncase \"$1\" in\n--version) printf 'probe\\n' >> '{log}'; printf 'ruff 0.18.0\\n' ;;\ncheck) printf '[]\\n' ;;\n*) exit 2 ;;\nesac\n")).unwrap();
        fs::set_permissions(ruff, fs::Permissions::from_mode(0o755)).unwrap();
        let git = procio::which("git").expect("PATH must contain git");
        symlink(fs::canonicalize(git).unwrap(), repo.0.join("stubs/git")).unwrap();
        fs::write(repo.0.join("tao.toml"), r#"version = 1
[[rule]]
id = "unused-import"
engine = "ruff"
check = "F401"
paths = ["**/*.py"]
fix = "Remove the unused import."
[[rule]]
id = "none-comparison"
engine = "ruff"
check = "E711"
paths = ["**/*.py"]
fix = "Use is for None."
"#).unwrap();
        fs::write(repo.0.join("a.py"), "answer = 42\n").unwrap();
        for args in [&["init", "-q"][..], &["add", "a.py"][..]] {
            let output = repo.run("git", args);
            assert_eq!(output.code, Some(0), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
        }
        repo
    }

    fn run(&self, program: &str, args: &[&str]) -> Output {
        let path = std::env::join_paths([self.0.join("stubs"), PathBuf::from("/usr/bin"), PathBuf::from("/bin")]).unwrap();
        procio::run(&Cmd {
            args: args.iter().map(OsString::from).collect(),
            cwd: Some(self.0.clone()),
            env_remove: std::env::vars_os().map(|(name, _)| name).collect(),
            env: vec![
                ("PATH".into(), path),
                ("HOME".into(), self.0.join("home").into_os_string()),
                ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
                ("GIT_CONFIG_GLOBAL".into(), "/dev/null".into()),
                ("GIT_CEILING_DIRECTORIES".into(), self.0.parent().unwrap().into()),
            ],
            ..Cmd::new(program)
        }).unwrap()
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn check_runs_newer_ruff_and_reports_untested_with_one_warning() {
    let repo = Repo::new();
    let output = repo.run(env!("CARGO_BIN_EXE_cctao"), &["check", "--json"]);
    assert_eq!(output.code, Some(0), "stdout: {}; stderr: {}",
        String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report.get("engines"), Some(&json!([{"engine": "ruff", "version": "0.18.0", "tested": false}])), "{report}");
    assert_eq!(report.get("not_available"), Some(&json!([])), "{report}");
    assert_eq!(String::from_utf8(output.stderr).unwrap(), WARNING);
}

#[test]
fn rules_warns_once_for_newer_ruff_named_by_two_rules() {
    let repo = Repo::new();
    let output = repo.run(env!("CARGO_BIN_EXE_cctao"), &["rules"]);
    assert_eq!(output.code, Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8(output.stderr).unwrap(), WARNING);
}

#[test]
fn rules_probes_each_engine_once_across_world_seams() {
    let repo = Repo::new();
    let output = repo.run(env!("CARGO_BIN_EXE_cctao"), &["rules"]);
    assert_eq!(output.code, Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(fs::read_to_string(repo.0.join("probes")).unwrap().lines().count(), 1);
}

#[test]
fn check_probes_each_engine_once_across_world_seams() {
    let repo = Repo::new();
    let output = repo.run(env!("CARGO_BIN_EXE_cctao"), &["check", "--json"]);
    assert_eq!(output.code, Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(fs::read_to_string(repo.0.join("probes")).unwrap().lines().count(), 1);
}

#[test]
fn baseline_probes_each_engine_once_across_its_cases() {
    let repo = Repo::new();
    let output = repo.run(env!("CARGO_BIN_EXE_cctao"), &["baseline", "test", "--set", "house@1", "--json"]);
    assert!(output.code.is_some(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(fs::read_to_string(repo.0.join("probes")).unwrap().lines().count(), 1);
}
