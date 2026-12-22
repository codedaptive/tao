// codechi:test rit
use procio::{Cmd, Output};
use serde_json::{json, Value};
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);
const RULE: &str = "shell-quote";

struct Repo(PathBuf);

impl Repo {
    fn new(shellcheck: Option<PathBuf>) -> Self {
        let dir = loop {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("cctao-shellcheck-skipped-{}-{n}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => break fs::canonicalize(path).unwrap(),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("cannot make {}: {e}", path.display()),
            }
        };
        let repo = Self(dir);
        fs::create_dir(repo.0.join("stubs")).unwrap();
        fs::create_dir(repo.0.join("home")).unwrap();
        fs::write(repo.0.join("tao.toml"), r#"version = 1
[[rule]]
id = "shell-quote"
engine = "shellcheck"
check = "SC2086"
paths = ["**/*.sh"]
severity = "error"
fix = "Quote the expansion."
"#).unwrap();
        fs::write(repo.0.join("clean.sh"), "#!/bin/sh\necho \"$1\"\n").unwrap();
        fs::write(repo.0.join("bad.sh"), "#!/bin/sh\nif then fi\n").unwrap();
        let git = procio::run(
            &Cmd { args: vec!["--exec-path".into()], ..Cmd::new("git") },
            &host::SystemClock::new(),
        )
        .unwrap();
        assert_eq!(git.code, Some(0), "{}", String::from_utf8_lossy(&git.stderr));
        symlink(PathBuf::from(String::from_utf8(git.stdout).unwrap().trim()).join("git"), repo.0.join("stubs/git")).unwrap();
        if let Some(shellcheck) = shellcheck {
            symlink(shellcheck, repo.0.join("stubs/shellcheck")).unwrap();
        }
        for args in [
            &["init", "-q"][..],
            &["add", "tao.toml", "clean.sh", "bad.sh"][..],
            &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "scripts"][..],
        ] {
            let output = repo.run("git", args);
            assert_eq!(output.code, Some(0), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
        }
        repo
    }

    fn run(&self, program: &str, args: &[&str]) -> Output {
        procio::run(
            &Cmd {
                args: args.iter().map(OsString::from).collect(),
                cwd: Some(self.0.clone()),
                env_remove: std::env::vars_os().map(|(name, _)| name).collect(),
                env: vec![
                    ("PATH".into(), std::env::join_paths([self.0.join("stubs"), "/usr/bin".into(), "/bin".into()]).unwrap()),
                    ("HOME".into(), self.0.join("home").into_os_string()),
                    ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
                    ("GIT_CONFIG_GLOBAL".into(), "/dev/null".into()),
                    ("GIT_CEILING_DIRECTORIES".into(), self.0.parent().unwrap().into()),
                ],
                ..Cmd::new(program)
            },
            &host::SystemClock::new(),
        )
        .unwrap()
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn assert_unavailable(output: &Output, report: &Value) {
    assert_eq!(output.code, Some(3), "{report}");
    assert!(report["not_available"].as_array().unwrap().iter().any(|entry| entry["rule"] == RULE && entry["engine"] == "shellcheck"), "{report}");
    assert_eq!(report["findings"], json!([]), "{report}");
}

#[test]
fn shellcheck_skipped_present() {
    let shellcheck = procio::which("shellcheck");
    let repo = Repo::new(shellcheck.clone());
    let output = repo.run(env!("CARGO_BIN_EXE_cctao"), &["check", "--json"]);
    let report: Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&output.stderr)));
    if shellcheck.is_none() {
        assert_unavailable(&output, &report);
        return;
    }
    assert_eq!(output.code, Some(0), "{report}");
    let skipped = report["skipped"].as_array().unwrap();
    assert_eq!(skipped.len(), 1, "{report}");
    assert_eq!(skipped[0].as_object().unwrap().len(), 4, "{report}");
    assert_eq!(skipped[0]["rule"], RULE);
    assert_eq!(skipped[0]["engine"], "shellcheck");
    assert_eq!(skipped[0]["path"], "bad.sh");
    assert!(!skipped[0]["why"].as_str().unwrap().is_empty());
    assert_eq!(report["counts"]["skipped"], 1);
    assert_eq!(report["findings"], json!([]), "{report}");
    assert_eq!(report["not_available"], json!([]), "{report}");
    assert_eq!(report["failed"], json!([]), "{report}");
    let text = repo.run(env!("CARGO_BIN_EXE_cctao"), &["check"]);
    assert_eq!(text.code, Some(0), "{}", String::from_utf8_lossy(&text.stderr));
    let text = String::from_utf8(text.stdout).unwrap();
    assert!(text.lines().any(|line| line.starts_with("skipped: bad.sh (shell-quote): ")), "{text}");
}

#[test]
fn shellcheck_skipped_absent() {
    let repo = Repo::new(None);
    let output = repo.run(env!("CARGO_BIN_EXE_cctao"), &["check", "--json"]);
    let report: Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&output.stderr)));
    assert_unavailable(&output, &report);
}
