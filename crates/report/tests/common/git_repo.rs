use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

pub struct GitRepo {
    pub dir: PathBuf,
    pub base: report::Oid,
}

impl GitRepo {
    pub fn new(name: &str, contents: &[u8]) -> Self {
        let dir = std::env::temp_dir().join(format!("report-compare-{}-{name}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        git(&dir, &["init", "-q", "-b", "main"]);
        git(&dir, &["config", "user.name", "report zit"]);
        git(&dir, &["config", "user.email", "zit@report.invalid"]);
        git(&dir, &["config", "commit.gpgsign", "false"]);
        write(&dir, "a.rs", contents);
        git(&dir, &["add", "-A"]);
        git(&dir, &["commit", "-q", "-m", "base"]);
        let output = git(&dir, &["rev-parse", "HEAD"]);
        let base = report::Oid::parse(std::str::from_utf8(&output).unwrap().trim()).unwrap();
        Self { dir, base }
    }
}

impl Drop for GitRepo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

pub fn git(dir: &Path, args: &[&str]) -> Vec<u8> {
    let output = procio::run(&procio::Cmd {
        args: args.iter().map(OsString::from).collect(),
        cwd: Some(dir.to_path_buf()),
        env: vec![
            (OsString::from("GIT_CONFIG_GLOBAL"), OsString::from("/dev/null")),
            (OsString::from("GIT_CONFIG_NOSYSTEM"), OsString::from("1")),
        ],
        env_remove: std::env::vars_os().map(|(key, _)| key)
            .filter(|key| key.to_string_lossy().starts_with("GIT_")).collect(),
        ..procio::Cmd::new("git")
    }, &host::SystemClock::new()).unwrap();
    assert_eq!(output.code, Some(0), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    output.stdout
}

pub fn write(dir: &Path, path: &str, contents: &[u8]) {
    let file = dir.join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, contents).unwrap();
}
