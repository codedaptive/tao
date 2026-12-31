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

struct Case {
    name: &'static str,
    engine: Engine,
    program: &'static str,
    check: &'static str,
    input: &'static str,
    flag: Option<&'static str>,
    variable: Option<&'static str>,
    jobs: Option<usize>,
    caller: Option<&'static str>,
    supported: bool,
    count: &'static str,
    bound: Option<usize>,
    base: bool,
}

fn check_launch(case: Case) {
    if std::env::var_os("CCTAO_WORKER_EXTRA_CHILD").is_none() {
        let module = module_path!().split_once("::").unwrap().1;
        let isolated = if matches!(case.name, "clippy_limit" | "clippy_base_limit") {
            let path = std::env::temp_dir().join(format!("engines-worker-extra-home-{}-{}", case.name, std::process::id()));
            fs::create_dir(&path).unwrap();
            let fixture = Fixture(fs::canonicalize(path).unwrap());
            fs::create_dir(fixture.0.join("home")).unwrap();
            fs::create_dir(fixture.0.join("cargo-home")).unwrap();
            Some(fixture)
        } else { None };
        let mut child = std::process::Command::new(std::env::current_exe().unwrap());
        child.args(["--exact", &format!("{module}::{}", case.name), "--nocapture"])
            .env("CCTAO_WORKER_EXTRA_CHILD", "1")
            .env_remove("CARGO_BUILD_JOBS").env_remove("PARALLEL_PROCESSOR_COUNT")
            .env_remove("RAYON_NUM_THREADS").env_remove("GOMAXPROCS");
        if let (Some(name), Some(value)) = (case.variable, case.caller) { child.env(name, value); }
        if let Some(fixture) = &isolated {
            child.env("CCTAO_WORKER_EXTRA_HOME", &fixture.0)
                .env("HOME", fixture.0.join("home"))
                .env("CARGO_HOME", fixture.0.join("cargo-home"));
        }
        let output = child.output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(stdout.contains("running 1 test"), "{}: {stdout}", case.name);
        assert!(output.status.success(), "{}: {stdout}\n{}", case.name, String::from_utf8_lossy(&output.stderr));
        return;
    }
    let path = std::env::temp_dir().join(format!("engines-worker-extra-{}-{}", case.name, std::process::id()));
    fs::create_dir(&path).unwrap();
    let fixture = Fixture(fs::canonicalize(path).unwrap());
    let root = fixture.0.join("repo");
    fs::create_dir(&root).unwrap();
    let root = &root;
    git_support::git(root, &["init", "-q"], b"");
    fs::write(root.join(case.input), "fixture\n").unwrap();
    if case.engine == Engine::Clippy {
        fs::write(root.join("Cargo.toml"), "[package]\nname = 'fixture'\nversion = '0.1.0'\n").unwrap();
    }
    git_support::git(root, &["add", "."], b"");
    if case.base {
        git_support::git(root, &["-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-qm", "base"], b"");
    }
    fs::create_dir(root.join("bin")).unwrap();
    let program = root.join("bin").join(case.program);
    fs::write(&program, r##"#!/bin/sh
for arg in "$@"; do
    case "$arg" in
        --version)
            printf '%s\n' "VERSION" "$@" >> "$0.probes"
            case "$0" in
                */cargo) printf 'clippy 0.1.90\n' ;;
                */pmd) printf 'PMD 7.29.0\n' ;;
                */eslint) printf 'v10.0.0\n' ;;
                *) printf '1.80.0\n' ;;
            esac
            exit 0 ;;
        --help)
            printf '%s\n' "HELP" "$@" >> "$0.probes"
            if [ ! -f "$0.unsupported" ]; then printf '%s\n' '--threads N' '--concurrency N'; fi
            exit 0 ;;
    esac
done
if [ "$1" = locate-project ]; then
    printf '%s\n' "$PWD/Cargo.toml"
    exit 0
fi
case "$1" in
    --show-cops=*) exit 0 ;;
    --list-target-files) printf 'input.rb\n'; exit 0 ;;
esac
printf '%s\n' BEGIN "$@" END >> "$0.args"
printf '%s\n' "${CARGO_BUILD_JOBS-unset}" "${PARALLEL_PROCESSOR_COUNT-unset}" "${RAYON_NUM_THREADS-unset}" "${GOMAXPROCS-unset}" >> "$0.env"
if [ -n "${CCTAO_WORKER_EXTRA_HOME-}" ]; then printf '%s\n' "$HOME" "$CARGO_HOME" >> "$0.homes"; fi
count=1
case "$0" in
    */cargo) count=${CARGO_BUILD_JOBS:-1} ;;
    */rubocop) count=${PARALLEL_PROCESSOR_COUNT:-1} ;;
esac
previous=
for arg in "$@"; do
    case "$previous" in --threads|--concurrency) count=$arg ;; esac
    previous=$arg
done
i=0
while [ "$i" -lt "$count" ]; do (:) & i=$((i + 1)); done
wait
printf '%s\n' "$i" >> "$0.count"
case "$0" in
    */cargo) printf '%s\n' '{"reason":"build-finished","success":true}' ;;
    */pmd) /bin/cat "$0.sarif" ;;
    */eslint) printf '[{"filePath":"%s/input.js","messages":[],"suppressedMessages":[]}]\n' "$PWD" ;;
    */rubocop) printf '{"files":[{"path":"input.rb","offenses":[]}]}' ;;
esac
"##).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    if case.engine == Engine::Eslint {
        let node = root.join("bin/node");
        fs::write(&node, "#!/bin/sh\nexit 0\n").unwrap();
        fs::set_permissions(&node, fs::Permissions::from_mode(0o755)).unwrap();
    }
    fs::write(program.with_extension("sarif"), include_bytes!("../../pmd/fixtures/clean.sarif")).unwrap();
    if !case.supported { fs::write(program.with_extension("unsupported"), "").unwrap(); }
    let driver = root.join("bin/clippy-driver");
    fs::write(&driver, "#!/bin/sh\n/bin/cat \"$0.helpdata\"\n").unwrap();
    fs::write(driver.with_extension("helpdata"), include_bytes!("../../clippy/fixtures/lint_groups_help.txt")).unwrap();
    fs::set_permissions(&driver, fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::join_paths(std::iter::once(root.join("bin"))
        .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()))).unwrap();
    let path_env = ports::PathEnv { path: Some(path), pathext: None };
    let names = ["CARGO_BUILD_JOBS", "PARALLEL_PROCESSOR_COUNT", "RAYON_NUM_THREADS", "GOMAXPROCS"];
    let mut vars: Vec<_> = std::env::vars_os().filter(|(name, _)| !names.iter().any(|n| name == *n)).collect();
    if let (Some(name), Some(value)) = (case.variable, case.caller) { vars.push((name.into(), value.into())); }
    let vars = EnvVars(vars);
    let workers = Mutex::new(Vec::new());
    let ports = EnginePorts { env: &path_env, vars: &vars, jobs: case.jobs,
        worker_runs: case.jobs.map(|_| &workers), ..crate::disk_ports::disk_ports() };
    let rules = RuleFile::parse(&format!("version = 1\n[[rule]]\nid = 'worker'\nengine = '{}'\ncheck = '{}'\nfix = 'f'\n",
        match case.engine { Engine::Clippy => "clippy", Engine::Pmd => "pmd", Engine::Eslint => "eslint", _ => "rubocop" }, case.check), Path::new(".")).unwrap();
    let mut errors = Vec::new();
    let result = if case.base {
        run_rules_at_base(&rules, root, &[], "HEAD", &["worker".into()], ports, &mut errors)
    } else {
        run_rules_versioned_at(&rules, root, &[], None, ports)
    };
    assert!(errors.is_empty(), "{}: {}", case.name, String::from_utf8_lossy(&errors));
    assert_eq!(result.runs.len(), 1, "{}", case.name);
    assert_eq!(result.runs[0].outcome, RuleOutcome::Findings(vec![]), "{}", case.name);
    let args = fs::read_to_string(program.with_extension("args")).unwrap();
    assert_eq!(args.matches("BEGIN\n").count(), 1, "{}: {args}", case.name);
    let args: Vec<_> = args.lines().collect();
    if let Some(flag) = case.flag {
        let at = args.iter().position(|arg| *arg == flag);
        if case.jobs.is_some() && case.supported {
            let at = at.unwrap();
            assert_eq!(args[at + 1], "3");
            if let Some(separator) = args.iter().position(|arg| *arg == "--") { assert!(at + 1 < separator); }
        } else { assert!(at.is_none(), "{}: {args:?}", case.name); }
    }
    if case.engine == Engine::Clippy {
        assert_eq!(args[1], "clippy");
        assert!(!args.iter().any(|arg| arg.contains("CARGO_BUILD_JOBS")));
    }
    if case.flag.is_some() && case.jobs.is_some() {
        let probes = fs::read_to_string(program.with_extension("probes")).unwrap();
        assert!(probes.contains("HELP\n"), "{}: {probes}", case.name);
        assert!(!probes.lines().any(|arg| Some(arg) == case.flag), "{}: {probes}", case.name);
    }
    let env = fs::read_to_string(program.with_extension("env")).unwrap();
    let env: Vec<_> = env.lines().collect();
    let expected = case.caller.unwrap_or(if case.jobs.is_some() { "3" } else { "unset" });
    match case.variable {
        Some("CARGO_BUILD_JOBS") => assert_eq!(env[0], expected, "{}", case.name),
        Some("PARALLEL_PROCESSOR_COUNT") => assert_eq!(env[1], expected, "{}", case.name),
        _ => { assert_eq!(env[0], "unset"); assert_eq!(env[1], "unset"); }
    }
    if case.engine != Engine::Clippy || case.jobs.is_none() {
        assert_eq!(env[2], "unset", "{}", case.name);
    }
    assert_eq!(env[3], "unset", "{}", case.name);
    if matches!(case.name, "clippy_limit" | "clippy_base_limit") {
        let isolated = PathBuf::from(std::env::var_os("CCTAO_WORKER_EXTRA_HOME").unwrap());
        let homes = fs::read_to_string(program.with_extension("homes")).unwrap();
        let homes: Vec<_> = homes.lines().collect();
        assert_eq!(homes.len(), 2, "{}: {homes:?}", case.name);
        assert_eq!(Path::new(homes[0]), isolated.join("home"));
        assert_eq!(Path::new(homes[1]), isolated.join("cargo-home"));
    }
    assert_eq!(fs::read_to_string(program.with_extension("count")).unwrap().trim(), case.count, "{}", case.name);
    let recorded = workers.lock().unwrap();
    if case.jobs.is_none() { assert!(recorded.is_empty()); return; }
    assert_eq!(recorded.len(), 1, "{}: {recorded:?}", case.name);
    assert_eq!(recorded[0].0, case.engine);
    match case.bound {
        Some(n) => assert_eq!(recorded[0].1, WorkerBound::Limit(n), "{}", case.name),
        None => assert!(matches!(&recorded[0].1, WorkerBound::Unbounded(_)), "{}: {recorded:?}", case.name),
    }
}

macro_rules! launch_case {
    ($name:ident, $engine:ident, $program:literal, $check:literal, $input:literal, $flag:expr, $variable:expr, $jobs:expr, $caller:expr, $supported:expr, $count:literal, $bound:expr $(, $base:expr)?) => {
        #[test]
        fn $name() {
            check_launch(Case { name: stringify!($name), engine: Engine::$engine, program: $program, check: $check,
                input: $input, flag: $flag, variable: $variable, jobs: $jobs, caller: $caller,
                supported: $supported, count: $count, bound: $bound, base: false $(|| $base)? });
        }
    };
}

launch_case!(clippy_limit, Clippy, "cargo", "clippy::bool_comparison", "input.rs", None, Some("CARGO_BUILD_JOBS"), Some(3), None, true, "3", Some(3));
launch_case!(clippy_caller_lower, Clippy, "cargo", "clippy::bool_comparison", "input.rs", None, Some("CARGO_BUILD_JOBS"), Some(3), Some("1"), true, "1", Some(1));
launch_case!(clippy_caller_higher, Clippy, "cargo", "clippy::bool_comparison", "input.rs", None, Some("CARGO_BUILD_JOBS"), Some(3), Some("8"), true, "8", None);
launch_case!(clippy_no_allowance, Clippy, "cargo", "clippy::bool_comparison", "input.rs", None, Some("CARGO_BUILD_JOBS"), None, None, true, "1", None);
launch_case!(pmd_limit, Pmd, "pmd", "category/java/bestpractices.xml/UnusedPrivateField", "input.java", Some("--threads"), None, Some(3), None, true, "3", Some(3));
launch_case!(pmd_missing_control, Pmd, "pmd", "category/java/bestpractices.xml/UnusedPrivateField", "input.java", Some("--threads"), None, Some(3), None, false, "1", None);
launch_case!(pmd_no_allowance, Pmd, "pmd", "category/java/bestpractices.xml/UnusedPrivateField", "input.java", Some("--threads"), None, None, None, true, "1", None);
launch_case!(eslint_limit, Eslint, "eslint", "no-var", "input.js", Some("--concurrency"), None, Some(3), None, true, "3", Some(3));
launch_case!(eslint_missing_control, Eslint, "eslint", "no-var", "input.js", Some("--concurrency"), None, Some(3), None, false, "1", None);
launch_case!(eslint_no_allowance, Eslint, "eslint", "no-var", "input.js", Some("--concurrency"), None, None, None, true, "1", None);
launch_case!(rubocop_limit, Rubocop, "rubocop", "Lint/UselessAssignment", "input.rb", None, Some("PARALLEL_PROCESSOR_COUNT"), Some(3), None, true, "3", Some(3));
launch_case!(rubocop_caller_lower, Rubocop, "rubocop", "Lint/UselessAssignment", "input.rb", None, Some("PARALLEL_PROCESSOR_COUNT"), Some(3), Some("1"), true, "1", Some(1));
launch_case!(rubocop_caller_higher, Rubocop, "rubocop", "Lint/UselessAssignment", "input.rb", None, Some("PARALLEL_PROCESSOR_COUNT"), Some(3), Some("8"), true, "8", None);
launch_case!(rubocop_no_allowance, Rubocop, "rubocop", "Lint/UselessAssignment", "input.rb", None, Some("PARALLEL_PROCESSOR_COUNT"), None, None, true, "1", None);
launch_case!(clippy_base_limit, Clippy, "cargo", "clippy::bool_comparison", "input.rs", None, Some("CARGO_BUILD_JOBS"), Some(3), None, true, "3", Some(3), true);
launch_case!(pmd_base_limit, Pmd, "pmd", "category/java/bestpractices.xml/UnusedPrivateField", "input.java", Some("--threads"), None, Some(3), None, true, "3", Some(3), true);
launch_case!(eslint_base_limit, Eslint, "eslint", "no-var", "input.js", Some("--concurrency"), None, Some(3), None, true, "3", Some(3), true);
launch_case!(rubocop_base_limit, Rubocop, "rubocop", "Lint/UselessAssignment", "input.rb", None, Some("PARALLEL_PROCESSOR_COUNT"), Some(3), None, true, "3", Some(3), true);
