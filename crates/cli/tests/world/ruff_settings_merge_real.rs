//! RIT: real `run_check`/`CheckWorld` -> engines' ruff merge, `ruff_project_rule`, `silenced_by_settings` and
//! `settings_not_read` -> report's findings and settings counts (SPEC-engine-settings section 1, Orc #7400).
//! Four cases only; the separate import proof already covers import. Every program runs on this test's files.

use procio::{Cmd, Output};
use serde_json::Value;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);
type Finding = (String, u64, u64, String);

struct Repo { root: PathBuf, project: PathBuf, home: PathBuf }

impl Repo {
    fn new() -> Self {
        let root = loop {
            let path = std::env::temp_dir().join(format!(
                "cctao-ruff-merge-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)
            ));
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
        assert_eq!(version.code, Some(0), "real ruff is required: {version:?}");
        assert!(String::from_utf8_lossy(&version.stdout).starts_with("ruff 0.17."), "{version:?}");
        let init = repo.run("git", &["init", "-q"]);
        assert_eq!(init.code, Some(0), "{init:?}");
        repo
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.project.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn rules(&self, preference: &str, check: &str, params: &str) {
        self.write("tao.toml", &format!(
            "version = 1\nsettings_win = \"{preference}\"\n[[rule]]\nid = \"tao-rule\"\nengine = \"ruff\"\ncheck = \"{check}\"\nfix = \"Fix the finding.\"\n{params}"
        ));
    }

    fn run(&self, program: &str, args: &[&str]) -> Output {
        let mut env: Vec<(OsString, OsString)> = vec![
            ("PATH".into(), std::env::var_os("PATH").expect("PATH for the real programs")),
            ("HOME".into(), self.home.clone().into_os_string()),
            ("USERPROFILE".into(), self.home.clone().into_os_string()),
            ("XDG_CONFIG_HOME".into(), self.home.join(".config").into_os_string()),
            ("APPDATA".into(), self.home.join("AppData/Roaming").into_os_string()),
            ("LOCALAPPDATA".into(), self.home.join("AppData/Local").into_os_string()),
            ("TMPDIR".into(), self.root.clone().into_os_string()),
            ("TEMP".into(), self.root.clone().into_os_string()),
            ("TMP".into(), self.root.clone().into_os_string()),
            ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
            ("GIT_CONFIG_GLOBAL".into(), self.home.join("no-gitconfig").into_os_string()),
        ];
        for name in ["SystemRoot", "WINDIR", "COMSPEC", "PATHEXT"] {
            if let Some(value) = std::env::var_os(name) { env.push((name.into(), value)); }
        }
        procio::run(&Cmd {
            args: args.iter().map(OsString::from).collect(),
            cwd: Some(self.project.clone()),
            env_remove: std::env::vars_os().map(|(name, _)| name).collect(),
            env,
            ..Cmd::new(program)
        }).unwrap()
    }

    fn check(&self, code: i32) -> (Value, String) {
        let out = self.run(env!("CARGO_BIN_EXE_cctao"), &["check", "--json"]);
        assert_eq!(out.code, Some(code), "{out:?}");
        (serde_json::from_slice(&out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap())
    }

    fn ruff(&self, code: i32) -> Value {
        let out = self.run("ruff", &["check", "--no-cache", "--output-format=json", "."]);
        assert_eq!(out.code, Some(code), "{out:?}");
        serde_json::from_slice(&out.stdout).unwrap()
    }
}

impl Drop for Repo {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.root); }
}

fn findings(report: &Value) -> Vec<Finding> {
    let mut found: Vec<_> = report["findings"].as_array().unwrap().iter().map(|f| (
        f["path"].as_str().unwrap().to_owned(), f["line"].as_u64().unwrap(),
        f["col"].as_u64().unwrap(), f["what"].as_str().unwrap().to_owned(),
    )).collect();
    found.sort();
    found
}

fn ruff_findings(raw: &Value, project: &Path) -> Vec<Finding> {
    let mut found: Vec<_> = raw.as_array().unwrap().iter().map(|f| (
        Path::new(f["filename"].as_str().unwrap()).strip_prefix(project).unwrap()
            .to_string_lossy().replace('\\', "/"),
        f["location"]["row"].as_u64().unwrap(), f["location"]["column"].as_u64().unwrap(),
        f["message"].as_str().unwrap().to_owned(),
    )).collect();
    found.sort();
    found
}

#[test]
fn project_merge_matches_ruff_and_reports_project_only_codes_and_silenced_ignore() {
    let repo = Repo::new();
    repo.rules("project", "E711", "");
    repo.write("a.py", "import os\nx = None\nif x == None:\n    pass\n# A deliberately long comment exceeds the forty-column project line length by a comfortable margin.\n");
    repo.write("ruff.toml", "line-length = 40\n[lint]\nselect = [\"F401\", \"E711\", \"E501\"]\nignore = [\"E501\"]\n");
    let raw = repo.ruff(1);
    let mut codes: Vec<_> = raw.as_array().unwrap().iter().map(|f| f["code"].as_str().unwrap()).collect();
    codes.sort();
    assert_eq!(codes, vec!["E711", "F401"]);
    let (report, stderr) = repo.check(1);
    assert_eq!(stderr, "");
    assert_eq!(findings(&report), ruff_findings(&raw, &repo.project), "{report}");
    assert_eq!(report["counts"]["findings"], 2);
    let project = report["findings"].as_array().unwrap().iter()
        .find(|f| f["what"] == "`os` imported but unused").unwrap();
    assert_eq!(project["rule"], "ruff-project");
    let entries = report["settings_silenced"].as_array().unwrap();
    assert_eq!(entries.len(), 1, "{report}");
    let entry = &entries[0];
    assert_eq!(entry["source"], "project");
    assert_eq!(Path::new(entry["file"].as_str().unwrap()), repo.project.join("ruff.toml"));
    assert_eq!(entry["setting"], "lint.ignore");
    assert_eq!(entry["entry"], "E501");
    assert_eq!(entry["rule"], "ruff-project");
    assert_eq!(entry["silenced"], 1);
    assert_eq!(report["counts"]["silenced"], 1);
    assert_eq!(report["exceptions_in_force"], 1);
}

#[test]
fn tao_preference_ignores_project_silencer_but_keeps_taos_ignore_on_shared_codes() {
    let repo = Repo::new();
    repo.rules("tao", "E7", "[rule.params]\nignore = [\"E711\"]\n");
    repo.write("a.py", "l = None\nif l == None:\n    pass\n");
    repo.write("ruff.toml", "[lint]\nselect = [\"E7\"]\nignore = [\"E741\"]\n");
    let (report, stderr) = repo.check(1);
    assert_eq!(stderr, "");
    assert_eq!(findings(&report), vec![("a.py".into(), 1, 1, "Ambiguous variable name: `l`".into())]);
    assert_eq!(report["findings"][0]["rule"], "tao-rule");
    let entries = report["settings_silenced"].as_array().unwrap();
    assert_eq!(entries.len(), 1, "{report}");
    assert_eq!(entries[0]["source"], "tao");
    assert_eq!(entries[0]["setting"], "ignore");
    assert_eq!(entries[0]["entry"], "E711");
    assert_eq!(entries[0]["rule"], "tao-rule");
    assert_eq!(entries[0]["silenced"], 1);
    assert_eq!(report["counts"]["silenced"], 1);
    assert_eq!(report["exceptions_in_force"], 1);
}

#[test]
fn deeper_settings_produce_one_warning_without_changing_findings_or_exit() {
    let repo = Repo::new();
    repo.rules("project", "F401", "");
    repo.write("ruff.toml", "[lint]\nselect = [\"F401\"]\n");
    repo.write("a.py", "import os\n");
    repo.write("sub/b.py", "import sys\n");
    let (before, stderr) = repo.check(1);
    assert_eq!(stderr, "");
    assert_eq!(findings(&before), vec![
        ("a.py".into(), 1, 8, "`os` imported but unused".into()),
        ("sub/b.py".into(), 1, 8, "`sys` imported but unused".into()),
    ]);
    repo.write("sub/ruff.toml", "[lint]\nignore = [\"F401\"]\n");
    let (after, stderr) = repo.check(1);
    assert_eq!(findings(&after), findings(&before));
    assert_eq!(stderr, "cctao: warning: ruff settings not read: sub/ruff.toml (ruff reads only ruff.toml under --config)\n");
}

#[test]
fn no_repository_settings_isolate_ruff_from_settings_above_the_git_top() {
    let repo = Repo::new();
    repo.rules("project", "F401", "");
    repo.write("a.py", "import os\n");
    fs::write(repo.root.join("ruff.toml"), "[lint]\nselect = [\"F401\"]\nignore = [\"F401\"]\n").unwrap();
    // Control: ordinary ruff finds these outside-repository settings and suppresses the finding.
    assert_eq!(repo.ruff(0), serde_json::json!([]));
    let (report, stderr) = repo.check(1);
    assert_eq!(stderr, "");
    assert_eq!(findings(&report), vec![("a.py".into(), 1, 8, "`os` imported but unused".into())]);
    assert_eq!(report["findings"][0]["rule"], "tao-rule");
    assert_eq!(report["settings_silenced"], serde_json::json!([]));
    assert_eq!(report["counts"]["silenced"], 0);
}
