// codechi:test zit

#![cfg(unix)]

#[path = "../../../tests/support/git.rs"]
mod git_support;

use crate::{run_rules_versioned_at, EnginePorts, EnvVars, WorkerBound};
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
    flag: &'static str,
    jobs: Option<usize>,
    caller: Option<&'static str>,
    count: &'static str,
    bounded: Option<usize>,
    fail: bool,
    unsupported: bool,
}

fn check_launch(case: Case) {
    if case.engine == Engine::Mypy && case.jobs.is_none() && case.caller.is_some()
        && std::env::var_os("CCTAO_WORKER_CONTROLS_CHILD").is_none()
    {
        let module = module_path!().split_once("::").unwrap().1;
        let mut child = std::process::Command::new(std::env::current_exe().unwrap());
        child.args(["--exact", &format!("{module}::{}", case.name), "--nocapture"])
            .env("CCTAO_WORKER_CONTROLS_CHILD", "1")
            .env("MYPY_NUM_WORKERS", case.caller.unwrap());
        let output = child.output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(stdout.contains("running 1 test"), "{}: {stdout}", case.name);
        assert!(output.status.success(), "{}: {stdout}\n{}", case.name, String::from_utf8_lossy(&output.stderr));
        return;
    }
    let path = std::env::temp_dir().join(format!("engines-worker-{}-{}", case.name, std::process::id()));
    fs::create_dir(&path).unwrap();
    let fixture = Fixture(fs::canonicalize(path).unwrap());
    let root = &fixture.0;
    git_support::git(root, &["init", "-q"], b"");
    fs::write(root.join("input.py"), "value = 1\n").unwrap();
    fs::write(root.join("input.sql"), "select 1;\n").unwrap();
    fs::write(root.join("input.go"), "package fixture\n").unwrap();
    fs::write(root.join("go.mod"), "module fixture\n\ngo 1.22\n").unwrap();
    git_support::git(root, &["add", "input.py", "input.sql", "input.go", "go.mod"], b"");
    git_support::git(root, &["-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-qm", "base"], b"");
    fs::create_dir(root.join("bin")).unwrap();
    fs::write(root.join("bin/go"), "#!/bin/sh\nexit 0\n").unwrap();
    fs::set_permissions(root.join("bin/go"), fs::Permissions::from_mode(0o755)).unwrap();
    let program = root.join("bin").join(case.program);
    fs::write(&program, r#"#!/bin/sh
for arg in "$@"; do
    case "$arg" in
        --version)
            case "$0" in
                */mypy) printf 'mypy 2.4.1\n' ;;
                */pylint) printf 'pylint 4.1.4\n' ;;
                */golangci-lint) printf 'golangci-lint 2.15.0\n' ;;
                *) printf 'sqlfluff 4.5.0\n' ;;
            esac
            exit 0 ;;
        --help)
            printf '%s\n' "$@" >> "$0.help"
            if [ ! -f "$0.unsupported" ]; then
                printf '%s\n' '--num-workers N' '--processes N' '--jobs N' '--concurrency N'
            fi
            exit 0 ;;
    esac
done
printf '%s\n' BEGIN "$@" END >> "$0.args"
pwd >> "$0.cwd"
printf '%s\n' "${MYPY_NUM_WORKERS-unset}" "${RAYON_NUM_THREADS-unset}" "${GOMAXPROCS-unset}" >> "$0.env"
count=1
case "$0" in */mypy) count=${MYPY_NUM_WORKERS:-1} ;; esac
previous=
for arg in "$@"; do
    case "$previous" in --num-workers|--processes|--jobs|--concurrency) count=$arg ;; esac
    previous=$arg
done
i=0
while [ "$i" -lt "$count" ]; do
    (:) &
    i=$((i + 1))
done
wait
printf '%s\n' "$i" >> "$0.count"
if [ -f "$0.fail" ]; then printf 'fixture failure\n' >&2; exit 2; fi
case "$0" in
    */pylint) printf '{"messages":[]}\n' ;;
    */golangci-lint) printf '{"Issues":null}\n' ;;
    */sqlfluff) printf '[{"filepath":"input.sql","violations":[]}]\n' ;;
esac
"#).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    if case.fail { fs::write(program.with_extension("fail"), "").unwrap(); }
    if case.unsupported { fs::write(program.with_extension("unsupported"), "").unwrap(); }
    let path = std::env::join_paths(std::iter::once(root.join("bin"))
        .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()))).unwrap();
    let path_env = ports::PathEnv { path: Some(path), pathext: None };
    let mut vars: Vec<_> = std::env::vars_os().filter(|(name, _)| name != "MYPY_NUM_WORKERS").collect();
    if let Some(value) = case.caller { vars.push(("MYPY_NUM_WORKERS".into(), value.into())); }
    let vars = EnvVars(vars);
    let workers = Mutex::new(Vec::new());
    let ports = EnginePorts {
        env: &path_env, vars: &vars, jobs: case.jobs,
        worker_runs: case.jobs.map(|_| &workers), ..crate::disk_ports::disk_ports()
    };
    let rules = RuleFile::parse(&format!(
        "version = 1\n[[rule]]\nid = 'worker'\nengine = '{}'\ncheck = '{}'\nfix = 'f'\n", case.program, case.check
    ), Path::new(".")).unwrap();
    for at_base in [false, true] {
    if at_base {
        for extension in ["args", "count", "cwd", "env"] { fs::remove_file(program.with_extension(extension)).unwrap(); }
        workers.lock().unwrap().clear();
    }
    let result = if at_base {
        crate::run_rules_at_base(&rules, root, &[], "HEAD", &["worker".to_string()], ports, &mut Vec::new())
    } else {
        run_rules_versioned_at(&rules, root, &[], None, ports)
    };
    assert_eq!(result.runs.len(), 1, "{}", case.name);
    if case.fail {
        assert!(matches!(result.runs[0].outcome, RuleOutcome::Failed { .. }), "{:?}", result.runs[0].outcome);
    } else {
        assert_eq!(result.runs[0].outcome, RuleOutcome::Findings(vec![]), "{}", case.name);
    }
    let args = fs::read_to_string(program.with_extension("args")).unwrap();
    assert_eq!(args.matches("BEGIN\n").count(), 1, "{args}");
    let args: Vec<_> = args.lines().collect();
    let at = args.iter().position(|arg| *arg == case.flag);
    if case.jobs.is_some() && case.caller.is_none() && !case.unsupported {
        let at = at.unwrap();
        assert_eq!(args[at + 1], "3");
        if let Some(separator) = args.iter().position(|arg| *arg == "--") { assert!(at + 1 < separator); }
    } else {
        assert!(at.is_none(), "{args:?}");
    }
    if case.unsupported {
        assert_eq!(fs::read_to_string(program.with_extension("help")).unwrap(), "--help\n");
    }
    assert_eq!(fs::read_to_string(program.with_extension("count")).unwrap().trim(), case.count);
    let cwd = fs::read_to_string(program.with_extension("cwd")).unwrap();
    assert_eq!(cwd.trim() == root.to_str().unwrap(), !at_base, "{cwd}");
    let env = fs::read_to_string(program.with_extension("env")).unwrap();
    let env: Vec<_> = env.lines().collect();
    if let Some(value) = case.caller { assert_eq!(env[0], value); }
    assert_eq!(env[1], std::env::var("RAYON_NUM_THREADS").unwrap_or_else(|_| "unset".into()));
    let go_default = if case.engine == Engine::GolangciLint && case.jobs.is_some() { "3" } else { "unset" };
    assert_eq!(env[2], std::env::var("GOMAXPROCS").unwrap_or_else(|_| go_default.into()));
    let recorded = workers.lock().unwrap();
    if case.jobs.is_none() {
        assert!(recorded.is_empty());
    } else {
        assert_eq!(recorded.len(), 1, "{recorded:?}");
        assert_eq!(recorded[0].0, case.engine);
        match case.bounded {
            Some(n) => assert_eq!(recorded[0].1, WorkerBound::Limit(n)),
            None => {
                let WorkerBound::Unbounded(reason) = &recorded[0].1 else { panic!("{:?}", recorded[0]); };
                if let Some(caller) = case.caller { assert!(reason.contains(caller), "{reason}"); }
            },
        }
    }
    }
}

macro_rules! launch_case {
    ($name:ident, $engine:ident, $program:literal, $check:literal, $flag:literal, $jobs:expr, $caller:expr, $count:literal, $bounded:expr, $fail:expr, $unsupported:expr) => {
        #[test]
        fn $name() {
            check_launch(Case { name: stringify!($name), engine: Engine::$engine, program: $program,
                check: $check, flag: $flag, jobs: $jobs, caller: $caller, count: $count, bounded: $bounded, fail: $fail, unsupported: $unsupported });
        }
    };
    ($name:ident, $engine:ident, $program:literal, $check:literal, $flag:literal, $jobs:expr, $caller:expr, $count:literal, $bounded:expr, $fail:expr) => {
        launch_case!($name, $engine, $program, $check, $flag, $jobs, $caller, $count, $bounded, $fail, false);
    };
}

launch_case!(mypy_no_allowance, Mypy, "mypy", "attr-defined", "--num-workers", None, Some("1"), "1", None, false);
launch_case!(mypy_limit, Mypy, "mypy", "attr-defined", "--num-workers", Some(3), None, "3", Some(3), false);
launch_case!(mypy_caller_lower, Mypy, "mypy", "attr-defined", "--num-workers", Some(3), Some("1"), "1", Some(1), false);
launch_case!(mypy_caller_higher, Mypy, "mypy", "attr-defined", "--num-workers", Some(3), Some("8"), "8", None, false);
launch_case!(mypy_failed_check_is_not_retried, Mypy, "mypy", "attr-defined", "--num-workers", Some(3), None, "3", Some(3), true);
launch_case!(mypy_missing_control, Mypy, "mypy", "attr-defined", "--num-workers", Some(3), None, "1", None, false, true);
launch_case!(golangci_limit, GolangciLint, "golangci-lint", "staticcheck", "--concurrency", Some(3), None, "3", Some(3), false);
launch_case!(golangci_no_allowance, GolangciLint, "golangci-lint", "staticcheck", "--concurrency", None, None, "1", None, false);
launch_case!(pylint_limit, Pylint, "pylint", "C0121", "--jobs", Some(3), None, "3", Some(3), false);
launch_case!(pylint_no_allowance, Pylint, "pylint", "C0121", "--jobs", None, None, "1", None, false);
launch_case!(sqlfluff_limit, Sqlfluff, "sqlfluff", "LT01", "--processes", Some(3), None, "3", Some(3), false);
launch_case!(sqlfluff_no_allowance, Sqlfluff, "sqlfluff", "LT01", "--processes", None, None, "1", None, false);

#[test]
fn unavailable_engine_has_no_worker_launch() {
    let path = std::env::temp_dir().join(format!("engines-worker-unavailable-{}", std::process::id()));
    fs::create_dir(&path).unwrap();
    let fixture = Fixture(fs::canonicalize(path).unwrap());
    let root = &fixture.0;
    git_support::git(root, &["init", "-q"], b"");
    fs::write(root.join("input.py"), "value = 1\n").unwrap();
    git_support::git(root, &["add", "input.py"], b"");
    fs::create_dir(root.join("bin")).unwrap();
    let path_env = ports::PathEnv { path: Some(root.join("bin").into_os_string()), pathext: None };
    let vars = EnvVars(Vec::new());
    let workers = Mutex::new(Vec::new());
    let ports = EnginePorts { env: &path_env, vars: &vars, jobs: Some(3), worker_runs: Some(&workers),
        ..crate::disk_ports::disk_ports() };
    let rules = RuleFile::parse(
        "version = 1\n[[rule]]\nid = 'worker'\nengine = 'pylint'\ncheck = 'C0121'\nfix = 'f'\n", Path::new("."),
    ).unwrap();
    let result = run_rules_versioned_at(&rules, root, &[], None, ports);
    assert_eq!(result.runs.len(), 1);
    assert!(matches!(result.runs[0].outcome, RuleOutcome::NotAvailable { .. }));
    assert!(workers.lock().unwrap().is_empty());
}
