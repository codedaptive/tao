// codechi:test zit

#[path = "support/disk_ports.rs"]
mod disk_ports;
use engines::{rule_availability_in, version_in, Availability, EnginePorts, ProbeMemo};
use env_guard::EnvGuard;
use fake_program::fake_program;
use rules::{Engine, Rule};
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[path = "support/env_guard.rs"]
mod env_guard;
#[path = "support/fake_program.rs"]
mod fake_program;
#[path = "support/git.rs"]
mod git_support;

static LOCK: Mutex<()> = Mutex::new(());

struct Repo(PathBuf);

impl Repo {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("engines-probe-{name}-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        git_support::git(&root, &["init", "-q"], b"");
        Self(root.canonicalize().unwrap())
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn counting_program(dir: &Path, name: &str, banner: &str, code: i32) {
    fake_program(dir, name, &[banner], code);
    let path = if cfg!(windows) { dir.join(format!("{name}.cmd")) } else { dir.join(name) };
    let script = fs::read_to_string(&path).unwrap();
    let (first, inserted) = if cfg!(windows) {
        ("\r\n", "\r\necho probe >> calls\r\n")
    } else {
        ("\n", "\necho probe >> calls\n")
    };
    fs::write(path, script.replacen(first, inserted, 1)).unwrap();
}

#[cfg(unix)]
#[test]
fn probes_cache_versions_and_failures_by_canonical_executable() {
    let _lock = LOCK.lock().unwrap();
    let Repo(root) = &Repo::new("cache");
    let alias = root.join("alias");
    symlink(root, &alias).unwrap();
    let other = root.join("other");
    fs::create_dir(&other).unwrap();
    counting_program(root, "ruff", "ruff 0.17.4", 0);
    counting_program(&other, "ruff", "ruff 0.17.5", 0);
    counting_program(root, "mypy", "mypy 1.9.0", 1);
    let memo = ProbeMemo::default();
    for (path, engine, version, calls) in [
        (root, Engine::Ruff, Some("0.17.4"), 1),
        (&alias, Engine::Ruff, Some("0.17.4"), 1),
        (&other, Engine::Ruff, Some("0.17.5"), 2),
        (root, Engine::Mypy, None, 3),
        (&alias, Engine::Mypy, None, 3),
    ] {
        let _path = EnvGuard::set("PATH", path);
        assert_eq!(
            version_in(engine, root, EnginePorts { memo: &memo, ..disk_ports::disk_ports() }).as_deref(),
            version,
            "{engine:?} {path:?}"
        );
        assert_eq!(fs::read_to_string(root.join("calls")).unwrap().lines().count(), calls);
    }
}

#[test]
fn unresolved_cargo_does_not_mask_a_later_resolved_probe() {
    let _lock = LOCK.lock().unwrap();
    let Repo(root) = &Repo::new("missing");
    let _path = EnvGuard::set("PATH", root);
    for name in ["cargo-clippy", "clippy-driver"] {
        fake_program(root, name, &[], 0);
    }
    let memo = ProbeMemo::default();
    assert_eq!(version_in(Engine::Clippy, root, EnginePorts { memo: &memo, ..disk_ports::disk_ports() }), None);
    fake_program(root, "cargo", &["clippy 0.1.95"], 0);
    assert_eq!(version_in(Engine::Clippy, root, EnginePorts { memo: &memo, ..disk_ports::disk_ports() }).as_deref(), Some("0.1.95"));
}

#[test]
fn rule_availability_checks_version_and_skips_missing_dependencies() {
    let _lock = LOCK.lock().unwrap();
    let Repo(root) = &Repo::new("availability");
    let _path = EnvGuard::set("PATH", root);
    counting_program(root, "eslint", "v10.15.0", 0);
    let eslint = Rule::new("lint", Engine::Eslint, "no-var");
    assert_eq!(rule_availability_in(&eslint, root, disk_ports::disk_ports()), Availability::NotAvailable { why: "node not found on PATH".into() });
    assert_eq!(version_in(Engine::Eslint, root, disk_ports::disk_ports()), None);
    assert!(!root.join("calls").exists());
    fake_program(root, "shellcheck", &["version: 0.7.2"], 0);
    assert_eq!(rule_availability_in(&Rule::new("ok", Engine::ShellCheck, "SC2086"), root, disk_ports::disk_ports()), Availability::Available);
    let newer = Rule::new("new", Engine::ShellCheck, "SC2286");
    assert!(matches!(rule_availability_in(&newer, root, disk_ports::disk_ports()), Availability::NotAvailable { why }
        if why.contains("SC2286") && why.contains("0.8.0")));
}
