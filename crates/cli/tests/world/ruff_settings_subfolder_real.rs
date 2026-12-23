// codechi:test rit
//! integration test (cli -> engines -> real ruff): a check (with and without `--base`) or a listing started in a subfolder finds
//! the project's ruff settings at the repository's top, as one started at the top does, in a throwaway git repository
//! the test removes. Nothing reaches the network.

use procio::{Cmd, Output};
use serde_json::Value;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Repo { root: PathBuf, top: PathBuf, home: PathBuf }

impl Repo {
    fn new() -> Self {
        let root = loop {
            let path = std::env::temp_dir().join(format!("cctao-ruff-sub-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
            match fs::create_dir(&path) {
                Ok(()) => break fs::canonicalize(path).unwrap(),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("{}: {e}", path.display()),
            }
        };
        let repo = Self { top: root.join("project"), home: root.join("home"), root };
        fs::create_dir_all(repo.top.join("sub")).unwrap();
        fs::create_dir(&repo.home).unwrap();
        let version = repo.run(&repo.top, "ruff", &["--version"]);
        let version_text = String::from_utf8_lossy(&version.stdout);
        assert_eq!(version.code, Some(0), "real ruff 0.17 required: {version_text}");
        assert!(version_text.starts_with("ruff 0.17."), "real ruff 0.17 required: {version_text}");
        let files = [
            ("tao.toml", "version = 1\n[[rule]]\nid = \"own-e711\"\nengine = \"ruff\"\ncheck = \"E711\"\nfix = \"Compare with is.\"\n"),
            ("ruff.toml", "[lint]\nselect = [\"F401\"]\n"),
            ("sub/a.py", "import os\n"),
        ];
        for (path, contents) in files {
            fs::write(repo.top.join(path), contents).unwrap();
        }
        let commit = ["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "-c", "commit.gpgsign=false", "commit", "-q", "-m", "base"];
        for args in [&["init", "-q"][..], &["add", "tao.toml", "ruff.toml", "sub/a.py"], &commit] {
            let git = repo.run(&repo.top, "git", args);
            assert_eq!(git.code, Some(0), "{}", String::from_utf8_lossy(&git.stderr));
        }
        repo
    }

    fn run(&self, cwd: &Path, program: &str, args: &[&str]) -> Output {
        procio::run(
            &Cmd {
                args: args.iter().map(OsString::from).collect(),
                cwd: Some(cwd.to_path_buf()),
                env_remove: std::env::vars_os().map(|(name, _)| name).collect(),
                env: vec![
                    ("PATH".into(), std::env::var_os("PATH").unwrap_or_else(|| "/usr/bin:/bin".into())),
                    ("HOME".into(), self.home.as_os_str().into()),
                    ("TMPDIR".into(), self.root.as_os_str().into()),
                    ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
                    ("GIT_CONFIG_GLOBAL".into(), self.home.join("no-gitconfig").into_os_string()),
                ],
                ..Cmd::new(program)
            },
            &host::SystemClock::new(),
        )
        .unwrap()
    }

    fn cctao_json(&self, cwd: &Path, args: &[&str]) -> Value {
        let output = self.run(cwd, env!("CARGO_BIN_EXE_cctao"), args);
        serde_json::from_slice(&output.stdout)
            .unwrap_or_else(|e| panic!("{e}: {}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr)))
    }
}

impl Drop for Repo {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.root); }
}

/// (rule, path, line, col) of each finding.
fn findings(report: &Value) -> Vec<(String, String, u64, u64)> {
    report["findings"].as_array().unwrap().iter().map(|f| (
        f["rule"].as_str().unwrap().to_owned(), f["path"].as_str().unwrap().to_owned(),
        f["line"].as_u64().unwrap(), f["col"].as_u64().unwrap(),
    )).collect()
}

#[test]
fn ruff_settings_subfolder_finds_the_top_settings() {
    let repo = Repo::new();
    let sub = repo.top.join("sub");
    let expected = vec![("ruff-project".to_owned(), "sub/a.py".to_owned(), 1, 8)];
    for (name, cwd) in [("top", &repo.top), ("sub", &sub)] {
        let report = repo.cctao_json(cwd, &["check", "--json"]);
        assert_eq!(findings(&report), expected, "{name}: {report}");
    }
    // The base run judges the same folder: only the finding the change adds is new, from either folder.
    fs::write(sub.join("b.py"), "import sys\n").unwrap();
    let added = vec![("ruff-project".to_owned(), "sub/b.py".to_owned(), 1, 8)];
    for (name, cwd) in [("top", &repo.top), ("sub", &sub)] {
        let report = repo.cctao_json(cwd, &["check", "--json", "--base", "HEAD"]);
        assert_eq!(findings(&report), added, "{name} --base: {report}");
    }
    let listing = repo.cctao_json(&sub, &["rules", "--json"]);
    let project = listing["rules"].as_array().unwrap().iter().find(|rule| rule["id"] == "ruff-project");
    assert_eq!(project.map(|rule| &rule["from_project_settings"]), Some(&Value::Bool(true)), "{listing}");
}
