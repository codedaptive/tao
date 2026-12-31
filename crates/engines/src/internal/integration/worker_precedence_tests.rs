// codechi:test zit

#![cfg(unix)]

#[path = "../../../tests/support/git.rs"]
mod git_support;

use crate::{run_rules_at_base, run_rules_versioned_at, EnginePorts, EnvVars, WorkerBound};
use rules::{Engine, RuleFile, RuleOutcome};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

fn check_launch(name: &str, engine: Engine, configured: usize, at_base: bool) {
    if std::env::var_os("CCTAO_PRECEDENCE_CHILD").is_none() {
        let path = std::env::temp_dir().join(format!("engines-precedence-{name}-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let fixture = Fixture(fs::canonicalize(path).unwrap());
        fs::create_dir(fixture.0.join("home")).unwrap();
        fs::create_dir(fixture.0.join("cargo-home")).unwrap();
        let module = module_path!().split_once("::").unwrap().1;
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &format!("{module}::{name}"), "--nocapture"])
            .env("CCTAO_PRECEDENCE_CHILD", &fixture.0)
            .env("HOME", fixture.0.join("home"))
            .env("CARGO_HOME", fixture.0.join("cargo-home"))
            .env_remove("CARGO_BUILD_JOBS")
            .output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(stdout.contains("running 1 test"), "{name}: {stdout}");
        assert!(output.status.success(), "{name}: {stdout}\n{}", String::from_utf8_lossy(&output.stderr));
        return;
    }

    let root = PathBuf::from(std::env::var_os("CCTAO_PRECEDENCE_CHILD").unwrap()).join("repo");
    fs::create_dir(&root).unwrap();
    git_support::git(&root, &["init", "-q"], b"");
    let (program_name, check, config) = match engine {
        Engine::Clippy => {
            fs::create_dir(root.join(".cargo")).unwrap();
            fs::write(root.join(".cargo/config.toml"), format!("[build]\njobs = {configured}\n")).unwrap();
            fs::write(root.join("Cargo.toml"), "[package]\nname = 'fixture'\nversion = '0.1.0'\n").unwrap();
            fs::write(root.join("input.rs"), "fn main() {}\n").unwrap();
            ("cargo", "clippy::bool_comparison", "")
        }
        Engine::Pylint => {
            fs::write(root.join("worker.ini"), format!("[MAIN]\njobs = {configured}\n")).unwrap();
            fs::write(root.join("input.py"), "value = 1\n").unwrap();
            ("pylint", "C0121", "config = 'worker.ini'\n")
        }
        _ => unreachable!(),
    };
    git_support::git(&root, &["add", "."], b"");
    let (config_path, section) = if engine == Engine::Clippy { (".cargo/config.toml", "build") } else { ("worker.ini", "MAIN") };
    let live_jobs = if at_base { if configured == 2 { 8 } else { 2 } } else { configured };
    if at_base {
        git_support::git(&root, &["-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-qm", "base"], b"");
        fs::write(root.join(config_path), format!("[{section}]\njobs = {live_jobs}\n")).unwrap();
    }
    fs::create_dir(root.join("bin")).unwrap();
    let program = root.join("bin").join(program_name);
    fs::write(&program, r##"#!/bin/sh
for arg in "$@"; do
    case "$arg" in
        --version)
            case "$0" in */cargo) printf 'clippy 0.1.90\n' ;; *) printf 'pylint 4.1.4\n' ;; esac
            exit 0 ;;
        --help) printf '%s\n' '--jobs N'; exit 0 ;;
    esac
done
if [ "$1" = locate-project ]; then printf '%s\n' "$PWD/Cargo.toml"; exit 0; fi
printf '%s\n' BEGIN "$@" END >> "$0.args"
pwd >> "$0.cwd"
printf '%s\n' "${CARGO_BUILD_JOBS-unset}" "${HOME-unset}" "${CARGO_HOME-unset}" >> "$0.env"
config=
case "$0" in */cargo) config=.cargo/config.toml ;; esac
for arg in "$@"; do
    case "$arg" in --rcfile=*) config=${arg#--rcfile=} ;; esac
done
count=1
while IFS= read -r line; do
    case "$line" in 'jobs = 2') count=2 ;; 'jobs = 8') count=8 ;; esac
done < "$config"
case "$0" in */cargo) count=${CARGO_BUILD_JOBS:-$count} ;; esac
previous=
for arg in "$@"; do
    case "$previous" in --jobs) count=$arg ;; esac
    case "$arg" in --jobs=*) count=${arg#--jobs=} ;; esac
    previous=$arg
done
i=0
while [ "$i" -lt "$count" ]; do (:) & i=$((i + 1)); done
wait
printf '%s\n' "$i" >> "$0.count"
case "$0" in
    */cargo) printf '%s\n' '{"reason":"build-finished","success":true}' ;;
    *) printf '%s\n' '{"messages":[]}' ;;
esac
"##).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    let driver = root.join("bin/clippy-driver");
    fs::write(&driver, "#!/bin/sh\n/bin/cat \"$0.helpdata\"\n").unwrap();
    fs::write(driver.with_extension("helpdata"), include_bytes!("../../clippy/fixtures/lint_groups_help.txt")).unwrap();
    fs::set_permissions(&driver, fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::join_paths(std::iter::once(root.join("bin"))
        .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()))).unwrap();
    let path_env = ports::PathEnv { path: Some(path), pathext: None };
    let vars = EnvVars(std::env::vars_os().filter(|(name, _)| name != "CARGO_BUILD_JOBS").collect());
    let workers = Mutex::new(Vec::new());
    let ports = EnginePorts { env: &path_env, vars: &vars, jobs: Some(4), worker_runs: Some(&workers),
        ..crate::disk_ports::disk_ports() };
    let grouped = if engine == Engine::Clippy {
        "[[rule]]\nid = 'second'\nengine = 'clippy'\ncheck = 'clippy::needless_bool'\nfix = 'f'\n"
    } else { "" };
    let rules = RuleFile::parse(&format!(
        "version = 1\n[[rule]]\nid = 'worker'\nengine = '{}'\ncheck = '{check}'\nfix = 'f'\n{config}{grouped}",
        if engine == Engine::Clippy { "clippy" } else { "pylint" }
    ), Path::new(".")).unwrap();
    let mut errors = Vec::new();
    let result = if at_base {
        let ids = if engine == Engine::Clippy { vec!["worker".into(), "second".into()] } else { vec!["worker".into()] };
        run_rules_at_base(&rules, &root, &[], "HEAD", &ids, ports, &mut errors)
    } else {
        run_rules_versioned_at(&rules, &root, &[], None, ports)
    };
    assert!(errors.is_empty(), "{name}: {}", String::from_utf8_lossy(&errors));
    assert_eq!(result.runs.len(), if engine == Engine::Clippy { 2 } else { 1 }, "{name}");
    for run in &result.runs { assert_eq!(run.outcome, RuleOutcome::Findings(vec![]), "{name}"); }
    let args = fs::read_to_string(program.with_extension("args")).unwrap();
    assert_eq!(args.matches("BEGIN\n").count(), 1, "{name}: {args}");
    if engine == Engine::Clippy {
        assert!(args.contains("clippy::bool_comparison"), "{name}: {args}");
        assert!(args.contains("clippy::needless_bool"), "{name}: {args}");
    }
    let cwd = fs::read_to_string(program.with_extension("cwd")).unwrap();
    assert_eq!(Path::new(cwd.trim()) == root, !at_base, "{name}: {cwd}");
    assert!(!args.lines().any(|arg| arg == "--jobs" || arg.starts_with("--jobs=")), "{name}: {args}");
    if engine == Engine::Pylint { assert!(args.lines().any(|arg| arg == "--rcfile=worker.ini"), "{args}"); }
    let env = fs::read_to_string(program.with_extension("env")).unwrap();
    let env: Vec<_> = env.lines().collect();
    assert_eq!(env[0], "unset", "{name}");
    assert_eq!(Path::new(env[1]), root.parent().unwrap().join("home"));
    assert_eq!(Path::new(env[2]), root.parent().unwrap().join("cargo-home"));
    assert_eq!(fs::read_to_string(program.with_extension("count")).unwrap().trim(), configured.to_string(), "{name}");
    assert_eq!(fs::read_to_string(root.join(config_path)).unwrap(), format!("[{section}]\njobs = {live_jobs}\n"));
    let recorded = workers.lock().unwrap();
    assert_eq!(recorded.len(), 1, "{name}: {recorded:?}");
    assert_eq!(recorded[0].0, engine);
    if configured == 2 {
        assert_eq!(recorded[0].1, WorkerBound::Limit(2), "{name}");
    } else {
        let WorkerBound::Unbounded(reason) = &recorded[0].1 else { panic!("{name}: {recorded:?}"); };
        assert!(reason.contains('8'), "{name}: {reason}");
    }
}

macro_rules! launch_case {
    ($name:ident, $engine:ident, $configured:literal, $base:literal) => {
        #[test]
        fn $name() { check_launch(stringify!($name), Engine::$engine, $configured, $base); }
    };
}

launch_case!(clippy_config_lower, Clippy, 2, false);
launch_case!(clippy_config_higher, Clippy, 8, false);
launch_case!(clippy_base_config_lower, Clippy, 2, true);
launch_case!(clippy_base_config_higher, Clippy, 8, true);
launch_case!(pylint_config_lower, Pylint, 2, false);
launch_case!(pylint_config_higher, Pylint, 8, false);
launch_case!(pylint_base_config_lower, Pylint, 2, true);
launch_case!(pylint_base_config_higher, Pylint, 8, true);
