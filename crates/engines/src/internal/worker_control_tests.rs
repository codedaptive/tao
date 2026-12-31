// codechi:test zut

use crate::check_host::check_host;
use crate::host::Host;
use crate::worker_control::worker_control;
use crate::{EnginePorts, EnvVars, WorkerBound};
use ports::{Cmd, Output};
use ports_fakes::FakeFiles;
use rules::Engine;
use std::cell::RefCell;
use std::ffi::OsString;

const HELP: &str = "--threads N --concurrency N --jobs N --num-workers N --processes N";

fn allowance() -> EnginePorts<'static> {
    EnginePorts { jobs: Some(3), ..crate::fake_ports::fake_ports() }
}

fn args(list: &[&str]) -> Vec<OsString> {
    list.iter().map(OsString::from).collect()
}

fn env(cmd: &Cmd, name: &str) -> Option<String> {
    cmd.env.iter().rev().find(|(key, _)| key == name).map(|(_, value)| value.to_string_lossy().into_owned())
}

fn controlled(ports: EnginePorts, engine: Engine, base: &mut Cmd, help: &str) -> (Option<WorkerBound>, Vec<Vec<OsString>>) {
    let probes = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| {
        probes.borrow_mut().push(cmd.args.clone());
        Ok(Output { code: Some(0), stdout: help.into(), stderr: vec![] })
    };
    let bound = check_host(ports, None, |host| worker_control(&Host { run: &run, ..*host }, engine, base));
    (bound, probes.into_inner())
}

fn assert_bound(bound: Option<WorkerBound>, limit: Option<usize>) {
    match limit {
        Some(limit) => assert_eq!(bound, Some(WorkerBound::Limit(limit))),
        None => assert!(matches!(bound, Some(WorkerBound::Unbounded(_))), "{bound:?}"),
    }
}

#[test]
fn no_allowance_leaves_the_command_alone_and_probes_nothing() {
    for engine in [Engine::Clippy, Engine::Mypy, Engine::Eslint] {
        let mut base = Cmd { args: args(&["check"]), ..Cmd::new("tool") };
        let (bound, probes) = controlled(crate::fake_ports::fake_ports(), engine, &mut base, HELP);
        assert_eq!((bound, probes.len()), (None, 0), "{engine:?}");
        assert_eq!(base.args, args(&["check"]), "{engine:?}");
        assert!(base.env.is_empty(), "{engine:?}");
    }
}

#[test]
fn flag_engines_get_the_allowance_before_the_separator() {
    let engines = [
        (Engine::AstGrep, "--threads", 1, None),
        (Engine::Ripgrep, "--threads", 0, Some(3)),
        (Engine::GolangciLint, "--concurrency", 1, Some(3)),
        (Engine::Pylint, "--jobs", 1, Some(3)),
        (Engine::Mypy, "--num-workers", 1, Some(3)),
        (Engine::Pmd, "--threads", 1, Some(3)),
        (Engine::Eslint, "--concurrency", 1, Some(3)),
        (Engine::Sqlfluff, "--processes", 1, Some(3)),
    ];
    for (engine, flag, probed, limit) in engines {
        let mut base = Cmd { args: args(&["check", "--", "file"]), ..Cmd::new("tool") };
        let (bound, probes) = controlled(allowance(), engine, &mut base, HELP);
        assert_eq!(base.args, args(&["check", flag, "3", "--", "file"]), "{engine:?}");
        assert_eq!(probes.len(), probed, "{engine:?}");
        for probe in probes {
            assert!(probe.iter().any(|arg| arg == "--help"), "{engine:?}: {probe:?}");
            assert!(probe.iter().all(|arg| arg != flag), "{engine:?}: {probe:?}");
        }
        assert_bound(bound, limit);
    }
}

#[test]
fn environment_engines_keep_a_caller_count_and_report_its_bound() {
    for (engine, name) in [(Engine::Clippy, "CARGO_BUILD_JOBS"), (Engine::Rubocop, "PARALLEL_PROCESSOR_COUNT")] {
        for (caller, child, limit) in [(None, "3", Some(3)), (Some("1"), "1", Some(1)), (Some("8"), "8", None)] {
            let vars = EnvVars(caller.map(|value: &str| (name.into(), value.into())).into_iter().collect());
            let mut base = Cmd { args: args(&["check"]), ..Cmd::new("tool") };
            let (bound, probes) = controlled(EnginePorts { vars: &vars, ..allowance() }, engine, &mut base, HELP);
            assert_eq!(env(&base, name).as_deref(), Some(child), "{engine:?}");
            assert_eq!((base.args, probes.len()), (args(&["check"]), 0), "{engine:?}");
            assert_bound(bound, limit);
        }
    }
}

#[test]
fn a_setting_already_on_the_command_wins_over_the_process_environment() {
    let vars = EnvVars(vec![("CARGO_BUILD_JOBS".into(), "8".into())]);
    let mut base = Cmd { env: vec![("CARGO_BUILD_JOBS".into(), "2".into())], ..Cmd::new("cargo") };
    let (bound, _) = controlled(EnginePorts { vars: &vars, ..allowance() }, Engine::Clippy, &mut base, HELP);
    assert_eq!(env(&base, "CARGO_BUILD_JOBS").as_deref(), Some("2"));
    assert_eq!(base.env.iter().filter(|(key, _)| key == "CARGO_BUILD_JOBS").count(), 1);
    assert_bound(bound, Some(2));
}

#[test]
fn caller_environment_names_match_as_the_platform_matches_them() {
    let vars = EnvVars(vec![("cargo_build_jobs".into(), "1".into())]);
    let mut base = Cmd::new("cargo");
    let (bound, _) = controlled(EnginePorts { vars: &vars, ..allowance() }, Engine::Clippy, &mut base, HELP);
    let expected = if cfg!(windows) { 1 } else { 3 };
    assert_eq!(env(&base, "CARGO_BUILD_JOBS"), Some(expected.to_string()));
    assert_bound(bound, Some(expected));
}

#[test]
fn caller_arguments_win_over_the_allowance_and_the_environment() {
    let vars = EnvVars(vec![("MYPY_NUM_WORKERS".into(), "8".into())]);
    let cases: [(Engine, &[&str], Option<usize>); 5] = [
        (Engine::Mypy, &["--num-workers=2"], Some(2)),
        (Engine::Pmd, &["check", "--threads", "9"], None),
        (Engine::Ripgrep, &["--threads", "1", "--"], Some(1)),
        (Engine::Ripgrep, &["--threads"], None),
        (Engine::Pmd, &["check", "--threads", "--", "file"], None),
    ];
    for (engine, given, limit) in cases {
        let mut base = Cmd { args: args(given), ..Cmd::new("tool") };
        let (bound, probes) = controlled(EnginePorts { vars: &vars, ..allowance() }, engine, &mut base, HELP);
        assert_eq!((base.args, probes.len()), (args(given), 0), "{engine:?}");
        assert_bound(bound, limit);
    }
}

#[test]
fn cargo_jobs_precedence() {
    let setting = |value: &str| (OsString::from("CARGO_BUILD_JOBS"), OsString::from(value));
    for (build, command, supplied, child, limit) in [
        ("jobs = 8", Some("2"), None, Some("2"), Some(2)),
        ("jobs = 8", None, Some("1"), Some("1"), Some(1)),
        ("jobs = -1", None, None, None, None),
        ("incremental = false", None, None, Some("4"), Some(4)),
    ] {
        let files = FakeFiles::new().with_file("/repo/.cargo/config.toml", format!("[build]\n{build}\n"));
        let vars = EnvVars(supplied.map(setting).into_iter().collect());
        let mut base = Cmd {
            args: args(&["clippy", "--"]),
            cwd: Some("/repo".into()),
            env: command.map(setting).into_iter().collect(),
            ..Cmd::new("cargo")
        };
        let ports = EnginePorts { jobs: Some(4), files: &files, vars: &vars, ..crate::fake_ports::fake_ports() };
        let (bound, probes) = controlled(ports, Engine::Clippy, &mut base, HELP);
        assert_eq!(env(&base, "CARGO_BUILD_JOBS").as_deref(), child, "{build}: {command:?} / {supplied:?}");
        assert_eq!((base.args, probes.len()), (args(&["clippy", "--"]), 0), "{build}");
        assert_bound(bound, limit);
    }
}

#[test]
fn pylint_jobs_precedence() {
    let rc = "--rcfile=checks.rc";
    let cases: [(&str, &[&str], &[&str], usize, Option<usize>); 3] = [
        ("jobs = 8", &[rc, "--jobs=2"], &[rc, "--jobs=2"], 0, Some(2)),
        ("jobs = 0", &[rc], &[rc], 0, None),
        ("persistent = no", &[rc], &[rc, "--jobs", "4"], 1, Some(4)),
    ];
    for (setting, given, expected, probed, limit) in cases {
        let files = FakeFiles::new().with_file("/repo/checks.rc", format!("[MAIN]\n{setting}\n"));
        let ports = EnginePorts { jobs: Some(4), files: &files, ..crate::fake_ports::fake_ports() };
        let mut base = Cmd { args: args(given), cwd: Some("/repo".into()), ..Cmd::new("pylint") };
        let (bound, probes) = controlled(ports, Engine::Pylint, &mut base, HELP);
        assert_eq!((base.args, probes.len()), (args(expected), probed), "{setting}");
        assert_bound(bound, limit);
    }
}

#[test]
fn a_searched_pattern_that_looks_like_the_flag_is_not_a_caller_control() {
    let mut base = Cmd { args: args(&["-e", "--threads", "--", "file"]), ..Cmd::new("rg") };
    let (bound, _) = controlled(allowance(), Engine::Ripgrep, &mut base, HELP);
    assert_eq!(base.args, args(&["-e", "--threads", "--threads", "3", "--", "file"]));
    assert_bound(bound, Some(3));
}

#[test]
fn mypy_environment_is_forwarded_without_a_competing_flag() {
    let vars = EnvVars(vec![("MYPY_NUM_WORKERS".into(), "1".into())]);
    let mut base = Cmd { args: args(&["check"]), ..Cmd::new("mypy") };
    let (bound, probes) = controlled(EnginePorts { vars: &vars, ..allowance() }, Engine::Mypy, &mut base, HELP);
    assert_eq!(env(&base, "MYPY_NUM_WORKERS").as_deref(), Some("1"));
    assert_eq!((base.args, probes.len()), (args(&["check"]), 0));
    assert_bound(bound, Some(1));
}

#[test]
fn an_optional_control_is_probed_once_and_omitted_when_missing() {
    let cases: [(&str, &[&str], Option<usize>); 4] = [
        ("usage", &["check"], None),
        ("--threads-other N", &["check"], None),
        ("-t,--threads=<n>", &["check", "--threads", "3"], Some(3)),
        (HELP, &["check", "--threads", "3"], Some(3)),
    ];
    for (help, expected, limit) in cases {
        let ports = allowance();
        for probed in [1, 0] {
            let mut base = Cmd { args: args(&["check"]), ..Cmd::new("pmd") };
            let (bound, probes) = controlled(ports, Engine::Pmd, &mut base, help);
            assert_eq!((base.args, probes.len()), (args(expected), probed), "{help}");
            assert_bound(bound, limit);
        }
    }
}

#[test]
fn a_probe_is_remembered_by_program_and_by_folder_only_for_a_relative_path() {
    for (program, expected) in [("pmd", [1, 0]), ("bin/pmd", [1, 1])] {
        let ports = allowance();
        for (folder, probed) in ["one", "two"].into_iter().zip(expected) {
            let mut base = Cmd { args: args(&["check"]), cwd: Some(folder.into()), ..Cmd::new(program) };
            let (_, probes) = controlled(ports, Engine::Pmd, &mut base, HELP);
            assert_eq!(probes.len(), probed, "{program} in {folder}");
        }
    }
}

#[test]
fn engines_without_a_numeric_control_are_unbounded() {
    for engine in [Engine::Git, Engine::SwiftLint, Engine::Ruff, Engine::CargoMetadata, Engine::Detekt, Engine::Ting] {
        let mut base = Cmd { args: args(&["check"]), ..Cmd::new("tool") };
        let (bound, probes) = controlled(allowance(), engine, &mut base, HELP);
        assert_eq!((base.args, probes.len()), (args(&["check"]), 0), "{engine:?}");
        assert_bound(bound, None);
    }
}

#[test]
fn runtime_pools_are_set_only_where_they_apply_and_are_unset() {
    let cases = [
        (Engine::Clippy, None, Some("3"), None),
        (Engine::Clippy, Some("9"), Some("9"), None),
        (Engine::Ripgrep, None, Some("3"), None),
        (Engine::GolangciLint, None, None, Some("3")),
        (Engine::Eslint, None, None, None),
        (Engine::Pmd, None, None, None),
        (Engine::Rubocop, None, None, None),
        (Engine::Mypy, None, None, None),
    ];
    for (engine, caller, rayon, go) in cases {
        let set = caller.map(|value: &str| ("RAYON_NUM_THREADS".into(), value.into()));
        let vars = EnvVars(set.into_iter().collect());
        let mut base = Cmd::new("tool");
        controlled(EnginePorts { vars: &vars, ..allowance() }, engine, &mut base, HELP);
        assert_eq!(env(&base, "RAYON_NUM_THREADS").as_deref(), rayon, "{engine:?}");
        assert_eq!(env(&base, "GOMAXPROCS").as_deref(), go, "{engine:?}");
    }
}
