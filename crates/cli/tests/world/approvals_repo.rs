//! `Repo`: approvals_real's disposable git repository, with a test home, and the runs of git, ssh-keygen and the built
//! cctao in it, each in the same environment built from nothing.

use std::ffi::OsString;
use std::fs;
use std::path::{Component, Path, PathBuf, Prefix};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::Value;

use crate::windows_session::WINDOWS_SESSION;

static NEXT: AtomicU64 = AtomicU64::new(0);

/// `path` with a verbatim disk prefix in its plain form (`\\?\C:\x` is `C:\x`), which Windows OpenSSH and Git's
/// ssh-keygen take; any other path as given.
fn plain(path: &Path) -> PathBuf {
    let mut parts = path.components();
    match parts.next() {
        Some(Component::Prefix(prefix)) => match prefix.kind() {
            Prefix::VerbatimDisk(letter) => Path::new(&format!("{}:", char::from(letter))).join(parts.as_path()),
            _ => path.into(),
        },
        _ => path.into(),
    }
}

pub(super) struct TempFolder(pub(super) PathBuf);

impl TempFolder {
    fn new() -> Self {
        loop {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("cctao-approvals-{}-{n}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Self(plain(&fs::canonicalize(path).unwrap())),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("cannot make {}: {e}", path.display()),
            }
        }
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

pub(super) struct Repo {
    pub(super) temp: TempFolder,
    repo: PathBuf,
    pub(super) home: PathBuf,
}

impl Repo {
    pub(super) fn new() -> Self {
        let temp = TempFolder::new();
        let repo = temp.0.join("repo");
        let home = temp.0.join("home");
        fs::create_dir(&repo).unwrap();
        fs::create_dir(&home).unwrap();
        if cfg!(windows) {
            fs::create_dir_all(home.join("AppData").join("Roaming")).unwrap();
            fs::create_dir_all(home.join("AppData").join("Local")).unwrap();
        }
        let result = Self { temp, repo, home };
        result.git(&["init", "-q"]);
        result
    }

    /// `program` with `args`, run in the repository with only PATH, the test home and temp folder, and no system git
    /// config, so neither git nor cctao reads the real home.
    fn output(&self, program: impl Into<OsString>, args: &[&str]) -> procio::Output {
        let mut cmd = procio::Cmd::new(program);
        cmd.cwd = Some(self.repo.clone());
        cmd.env_remove = std::env::vars_os().map(|(name, _)| name).collect();
        cmd.env = vec![
            ("PATH".into(), std::env::var_os("PATH").unwrap_or_else(|| "/usr/bin:/bin".into())),
            ("HOME".into(), self.home.as_os_str().into()),
            ("TMPDIR".into(), self.temp.0.as_os_str().into()),
            ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
        ];
        // Windows programs build their folders from these; the test home keeps the run off the real profile (the
        // pattern of tests/validation/clean_env.rs and cctao_env.rs).
        if cfg!(windows) {
            let session = WINDOWS_SESSION.iter();
            cmd.env.extend(session.filter_map(|var| std::env::var_os(var).map(|value| (var.into(), value))));
            cmd.env.push(("USERPROFILE".into(), self.home.as_os_str().into()));
            cmd.env.push(("APPDATA".into(), self.home.join("AppData").join("Roaming").into()));
            cmd.env.push(("LOCALAPPDATA".into(), self.home.join("AppData").join("Local").into()));
        }
        cmd.args = args.iter().map(OsString::from).collect();
        procio::run(&cmd).unwrap_or_else(|e| panic!("{} {args:?}: {e}", cmd.program.to_string_lossy()))
    }

    pub(super) fn command(&self, program: &str, args: &[&str]) -> String {
        let output = self.output(program, args);
        assert_eq!(output.code, Some(0), "{program} {args:?}: {}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    pub(super) fn git(&self, args: &[&str]) -> String {
        let mut all = vec![
            "-c", "core.hooksPath=/dev/null", "-c", "user.name=Test", "-c", "user.email=test@example.invalid",
            "-c", "commit.gpgsign=false",
        ];
        all.extend_from_slice(args);
        self.command("git", &all)
    }

    pub(super) fn write(&self, path: &str, text: &str) {
        let path = self.repo.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    pub(super) fn commit(&self, name: &str, email: &str, signed: bool) -> String {
        self.git(&["add", "-A"]);
        let author = format!("{name} <{email}>");
        let mut args = vec!["commit", "-q", "--allow-empty", "--author", &author, "-m", "change"];
        if signed { args.push("-S"); }
        self.git(&args);
        self.git(&["rev-parse", "HEAD"])
    }

    /// The built cctao with `args`: its exit code, stdout and stderr.
    pub(super) fn run(&self, args: &[&str]) -> (u8, String, String) {
        let output = self.output(env!("CARGO_BIN_EXE_cctao"), args);
        let err = String::from_utf8(output.stderr).unwrap();
        let code = output.code.unwrap_or_else(|| panic!("cctao {args:?} ended by a signal: {err}"));
        let code = u8::try_from(code).unwrap_or_else(|_| panic!("cctao {args:?} exited {code}: {err}"));
        (code, String::from_utf8(output.stdout).unwrap(), err)
    }

    pub(super) fn json(&self, args: &[&str]) -> Value {
        let (code, out, err) = self.run(args);
        assert!(code <= 1, "exit {code}, stdout: {out}, stderr: {err}");
        serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: stdout: {out}, stderr: {err}"))
    }

    pub(super) fn path(&self) -> String {
        PathBuf::from(self.git(&["rev-parse", "--show-toplevel"]))
            .components()
            .collect::<PathBuf>()
            .join("tao.toml")
            .display()
            .to_string()
    }
}
