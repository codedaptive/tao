// codechi:test rit
use procio::{Cmd, Output};
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

pub(crate) struct Repo(pub(crate) PathBuf);

impl Repo {
    pub(crate) fn new() -> Self {
        let repo = loop {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("cctao-newer-engine-{}-{n}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => {
                    fs::create_dir(path.join("repo")).unwrap();
                    break Self(fs::canonicalize(path.join("repo")).unwrap());
                }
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

    pub(crate) fn run(&self, program: &str, args: &[&str]) -> Output {
        let path = std::env::join_paths([self.0.join("stubs"), PathBuf::from("/usr/bin"), PathBuf::from("/bin")]).unwrap();
        procio::run(
            &Cmd {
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
            },
            &host::SystemClock::new(),
        )
        .unwrap()
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        if let Some(holder) = self.0.parent() {
            let _ = fs::remove_dir_all(holder);
        }
    }
}
