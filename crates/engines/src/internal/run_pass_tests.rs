// codechi:test zut
//! ZUT for run_pass.rs: a fake host and a fake flow, so no engine runs and nothing is read from disk.

use crate::host::Host;
use crate::check_run::check_run;
use crate::replayed_run::Seen;
use crate::run_pass::run_pass;
use crate::types::{Hit, Stop};
use procio::{Cmd, Output, ProcError};
use rules::{Engine, RelPath, Rule, Severity};
use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::path::Path;

/// The command as one line, each variable of its environment first as `NAME=value`.
fn line(cmd: &Cmd) -> String {
    let env = cmd.env.iter().map(|(name, value)| format!("{}={}", name.to_string_lossy(), value.to_string_lossy()));
    let args = cmd.args.iter().map(|arg| arg.to_string_lossy().into_owned());
    let words: Vec<String> = env.chain([cmd.program.to_string_lossy().into_owned()]).chain(args).collect();
    words.join(" ")
}

/// A flow that runs the helper `helper`, then its ruff check run, and gives one hit whose message is the arguments
/// that run answered with, so each rule shows the run it was given. The rule with id `own` carries
/// `CLIPPY_CONF_DIR=/own` in its check run's environment, as a rule with a threshold folder of its own does.
fn flow(rule: &Rule, _: Result<&Path, &Stop>, host: &Host) -> Result<Vec<Hit>, Stop> {
    (host.run)(&Cmd::new("helper")).map_err(|_| Stop::Failed { code: None, stderr: "helper".into() })?;
    let mut check = Cmd { args: vec![format!("--select={}", rule.check).into()], ..Cmd::new("ruff") };
    if rule.id == "own" {
        check.env.push(("CLIPPY_CONF_DIR".into(), "/own".into()));
    }
    let out = (host.run)(&check).map_err(|_| Stop::Failed { code: None, stderr: "check".into() })?;
    let what = String::from_utf8_lossy(&out.stdout).into_owned();
    Ok(vec![Hit { path: RelPath::new("a.py"), line: None, col: None, what }])
}

#[test]
fn oversized_operand_union_keeps_the_files_and_shares_across_configs() {
    let log = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| {
        log.borrow_mut().push(line(cmd));
        Ok(Output { code: Some(0), stdout: b"[]".to_vec(), stderr: vec![] })
    };
    let host = Host {
        ports: crate::fake_ports::fake_ports(),
        run: &run, on_path: &|_| true, raw_chars: &Cell::new(None),
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let hits = |rule: &Rule, _: Result<&Path, &Stop>, host: &Host| {
        let args = ["--config", rule.id.as_str(), ":a.md"].map(OsString::from).to_vec();
        check_run(&Cmd { args, ..Cmd::new("markdownlint-cli2") }, host, rule)?;
        Ok(Vec::new())
    };
    let first = Rule::new("one.cjs", Engine::Markdownlint, "MD013");
    let second = Rule::new("two.cjs", Engine::Markdownlint, "MD014");
    let union = [":a.md".into(), "b".repeat(33_000).into()];
    let flows = run_pass(&[&first, &second], &[0, 1], Ok(Path::new(".")), &host, &Seen::default(), &hits, &[], Some(&union));
    assert!(flows.iter().all(|(result, _, _)| result.is_ok()));
    assert_eq!(log.into_inner(), ["markdownlint-cli2 --config one.cjs :a.md"]);
}

#[test]
fn markdownlint_replaces_files_after_the_config() {
    let log = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| {
        log.borrow_mut().push(line(cmd));
        Ok(Output { code: Some(0), stdout: Vec::new(), stderr: Vec::new() })
    };
    let host = Host {
        ports: crate::fake_ports::fake_ports(),
        run: &run, on_path: &|_| true, raw_chars: &Cell::new(None),
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let check = |_: &Rule, _: Result<&Path, &Stop>, host: &Host| {
        let args = ["--no-globs", "--config", "one.cjs", ":b.md"].map(OsString::from).to_vec();
        (host.run)(&Cmd { args, ..Cmd::new("markdownlint-cli2") }).unwrap();
        Ok(Vec::new())
    };
    let rule = Rule::new("a", Engine::Markdownlint, "MD013");
    let files = [":a.md".into(), ":b.md".into()];
    run_pass(&[&rule], &[0], Ok(Path::new(".")), &host, &Seen::default(), &check, &[], Some(&files));
    assert_eq!(log.into_inner(), ["markdownlint-cli2 --no-globs --config one.cjs :a.md :b.md"]);
}

#[test]
fn pending_rules_share_one_real_run_and_a_helper_runs_once() {
    let group: &[(OsString, OsString)] = &[("CLIPPY_CONF_DIR".into(), "/group".into())];
    let rows: [(&[&str], Option<usize>, &[usize], &[(OsString, OsString)], bool, &[&str], &[&str]); 4] = [
        (&["E711", "F401"], None, &[0, 1], &[], false, &["helper", "ruff --select=E711,F401"], &["--select=E711,F401"; 2]),
        (&["B006", "F401", "E711"], None, &[1, 2], &[], true, &["ruff --select=F401,E711"], &["--select=F401,E711"; 2]),
        (
            &["E711", "F401"],
            Some(0),
            &[0, 1],
            group,
            true,
            &["CLIPPY_CONF_DIR=/group ruff --select=E711,F401"],
            &["--select=E711,F401"; 2],
        ),
        (
            &["E711", "F401"],
            Some(0),
            &[0, 1],
            &[],
            true,
            &["CLIPPY_CONF_DIR=/own ruff --select=E711,F401", "ruff --select=E711,F401"],
            &["--select=E711,F401"; 2],
        ),
    ];
    for (checks, own, pending, env, seeded, runs, whats) in rows {
        let id = |at: usize, check: &str| if own == Some(at) { "own".to_string() } else { check.to_string() };
        let rules: Vec<Rule> =
            checks.iter().enumerate().map(|(at, check)| Rule::new(&id(at, check), Engine::Ruff, check)).collect();
        let rules: Vec<&Rule> = rules.iter().collect();
        let log = RefCell::new(Vec::new());
        let run = |cmd: &Cmd| -> Result<Output, ProcError> {
            log.borrow_mut().push(line(cmd));
            let stdout = cmd.args.iter().map(|arg| arg.to_string_lossy()).collect::<Vec<_>>().join(" ");
            Ok(Output { code: Some(0), stdout: stdout.into_bytes(), stderr: Vec::new() })
        };
        let host = Host {
            ports: crate::fake_ports::fake_ports(),
            run: &run, on_path: &|_| true, raw_chars: &Cell::new(None),
            skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
        };
        let helpers: Seen = RefCell::new(Vec::new());
        if seeded {
            helpers.borrow_mut().push((Cmd::new("helper"), Ok(Output { code: Some(0), stdout: Vec::new(), stderr: Vec::new() })));
        }
        let got = run_pass(&rules, pending, Ok(Path::new("/engines-zut-run-pass")), &host, &helpers, &flow, env, None);
        let got: Vec<String> = got.into_iter().map(|(hits, _, _)| hits.unwrap().remove(0).what).collect();
        assert_eq!(got, whats, "hits for {checks:?} at {pending:?}");
        assert_eq!(log.into_inner(), runs, "real runs for {checks:?} at {pending:?}");
        assert_eq!(helpers.borrow().len(), 1, "helpers for {checks:?} at {pending:?}");
    }
}

#[test]
fn shared_select_counts_both_streams_even_with_watch() {
    let run = |_: &Cmd| Ok(Output {
        code: Some(1),
        stdout: br#"[{"code":"E711"},{"code":"F401"},{"code":"B006"}]"#.to_vec(),
        stderr: b"!".to_vec(),
    });
    let host = Host {
        ports: crate::fake_ports::fake_ports(),
        run: &run, on_path: &|_| true, raw_chars: &Cell::new(None),
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let hits = |rule: &Rule, _: Result<&Path, &Stop>, host: &Host| {
        let cmd = Cmd { args: vec![format!("--select={}", rule.check).into()], ..Cmd::new("ruff") };
        check_run(&cmd, host, rule)?;
        Ok(Vec::new())
    };
    let first = Rule::new("none", Engine::Ruff, "E711");
    for (severity, expected) in [(Severity::Error, 50), (Severity::Watch, 50)] {
        let mut second = Rule::new("unused", Engine::Ruff, "F401");
        second.severity = severity;
        let flows = run_pass(&[&first, &second], &[0, 1], Ok(Path::new(".")), &host, &Seen::default(), &hits, &[], None);
        assert_eq!(flows, vec![(Ok(vec![]), Some(expected), vec![]); 2], "{severity:?}");
    }
}

#[test]
fn shared_clippy_counts_non_watch_checks_only_for_one_key() {
    let run = |cmd: &Cmd| {
        let mut stdout: String = ["a", "bb", "other", "watch"].iter().map(|code| {
            format!("{{\"reason\":\"compiler-message\",\"message\":{{\"message\":\"x\",\"level\":\"warning\",\"code\":{{\"code\":\"{code}\"}},\"spans\":[{{\"file_name\":\"a.rs\",\"line_start\":1,\"column_start\":1,\"is_primary\":true}}]}}}}\n")
        }).collect();
        stdout.push_str("{\"reason\":\"build-finished\",\"success\":true}\n");
        let stderr = if cmd.env.is_empty() { b"!".to_vec() } else { b"!!".to_vec() };
        Ok(Output { code: Some(0), stdout: stdout.into_bytes(), stderr })
    };
    let host = Host {
        ports: crate::fake_ports::fake_ports(),
        run: &run, on_path: &|_| true, raw_chars: &Cell::new(None),
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let hits = |rule: &Rule, _: Result<&Path, &Stop>, host: &Host| {
        let mut cmd = Cmd { args: vec![format!("--force-warn={}", rule.check).into()], ..Cmd::new("cargo") };
        if rule.id == "own" {
            cmd.env.push(("CLIPPY_CONF_DIR".into(), "/own".into()));
        }
        check_run(&cmd, host, rule)?;
        Ok(Vec::new())
    };
    let first = Rule::new("first", Engine::Clippy, "a");
    let mut watch = Rule::new("watch", Engine::Clippy, "watch");
    watch.severity = Severity::Watch;
    for (id, pending, expected) in [
        ("shared", &[0, 1, 2][..], &[352, 352, 352][..]),
        ("own", &[0, 1], &[176, 178]),
    ] {
        let second = Rule::new(id, Engine::Clippy, "bb");
        let rules = [&first, &second, &watch];
        let flows = run_pass(&rules, pending, Ok(Path::new(".")), &host, &Seen::default(), &hits, &[], None);
        let want: Vec<_> = expected.iter().map(|chars| (Ok(vec![]), Some(*chars), vec![])).collect();
        assert_eq!(flows, want, "{id}");
    }
}

#[test]
fn only_actual_grouped_checks_report_worker_limits() {
    let recorded = std::sync::Mutex::default();
    let ports = crate::EnginePorts { jobs: Some(2), worker_runs: Some(&recorded), ..crate::fake_ports::fake_ports() };
    let calls = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| {
        calls.borrow_mut().push(cmd.clone());
        Ok(Output { code: Some(0), stdout: vec![], stderr: vec![] })
    };
    let hits = |rule: &Rule, _: Result<&Path, &Stop>, host: &Host| {
        let args = vec!["clippy".into(), "--".into(), format!("--force-warn={}", rule.check).into()];
        check_run(&Cmd { args, ..Cmd::new("cargo") }, host, rule)?;
        Ok(Vec::new())
    };
    let first = Rule::new("a", Engine::Clippy, "clippy::one");
    let second = Rule::new("b", Engine::Clippy, "clippy::two");
    crate::check_host::check_host(ports, None, |host| {
        let host = Host { run: &run, ..*host };
        let flows = run_pass(&[&first, &second], &[0, 1], Ok(Path::new(".")), &host, &Seen::default(), &hits, &[], None);
        assert!(flows.iter().all(|(got, _, _)| got.is_ok()));
    });
    let calls = calls.into_inner();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].args, ["clippy", "--", "--force-warn=clippy::one", "--force-warn=clippy::two"]);
    assert!(calls[0].env.contains(&("CARGO_BUILD_JOBS".into(), "2".into())));
    assert_eq!(recorded.into_inner().unwrap(), [(Engine::Clippy, crate::WorkerBound::Limit(2))]);
}

#[test]
fn mixed_replayed_and_fresh_batches_report_only_real_launches() {
    let reports = std::sync::Mutex::default();
    let ports = crate::EnginePorts { jobs: Some(2), worker_runs: Some(&reports), ..crate::fake_ports::fake_ports() };
    let calls = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| {
        calls.borrow_mut().push(cmd.args.last().unwrap().clone());
        Ok(Output { code: Some(0), stdout: b"[]".to_vec(), stderr: vec![] })
    };
    let hits = |rule: &Rule, _: Result<&Path, &Stop>, host: &Host| {
        for path in ["common.py", &rule.id] {
            let args = vec!["check".into(), format!("--select={}", rule.check).into(), path.into()];
            check_run(&Cmd { args, ..Cmd::new("ruff") }, host, rule)?;
        }
        Ok(Vec::new())
    };
    let first = Rule::new("a.py", Engine::Ruff, "F401");
    let second = Rule::new("b.py", Engine::Ruff, "E711");
    crate::check_host::check_host(ports, None, |host| {
        let host = Host { run: &run, ..*host };
        let flows = run_pass(&[&first, &second], &[0, 1], Ok(Path::new(".")), &host, &Seen::default(), &hits, &[], None);
        assert!(flows.iter().all(|(result, _, _)| result.is_ok()));
    });
    assert_eq!(calls.into_inner(), ["common.py", "a.py", "b.py"]);
    let runs = reports.into_inner().unwrap();
    assert_eq!(runs.len(), 3);
    assert!(runs.iter().all(|run| matches!(run, (Engine::Ruff, crate::WorkerBound::Unbounded(_)))));
}

#[test]
fn grouped_spawn_failures_do_not_shift_later_launch_reports() {
    let first = Rule::new("first", Engine::Clippy, "clippy::one");
    let second = Rule::new("second", Engine::Clippy, "clippy::two");
    let reports = std::sync::Mutex::default();
    let ports = crate::EnginePorts { jobs: Some(4), worker_runs: Some(&reports), ..crate::fake_ports::fake_ports() };
    let calls = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| {
        let jobs = &cmd.env.iter().find(|(key, _)| key == "CARGO_BUILD_JOBS").unwrap().1;
        calls.borrow_mut().push(jobs.clone());
        if jobs == "3" || jobs == "4" {
            return Err(ProcError::Spawn { program: "cargo".into(), io: std::io::Error::other("denied") });
        }
        Ok(Output { code: Some(0), stdout: vec![], stderr: vec![] })
    };
    let hits = |rule: &Rule, _: Result<&Path, &Stop>, host: &Host| {
        let check = |jobs: &str| {
            let args = vec!["clippy".into(), "--".into(), format!("--force-warn={}", rule.check).into()];
            let env = vec![("CARGO_BUILD_JOBS".into(), jobs.into())];
            check_run(&Cmd { args, env, ..Cmd::new("cargo") }, host, rule)
        };
        if rule.id == "first" {
            check("1")?;
        } else {
            for jobs in ["3", "4"] {
                assert!(matches!(check(jobs), Err(Stop::Failed { .. })));
            }
            check("1")?;
            check("2")?;
        }
        Ok(Vec::new())
    };
    crate::check_host::check_host(ports, None, |host| {
        let host = Host { run: &run, ..*host };
        let flows = run_pass(&[&first, &second], &[0, 1], Ok(Path::new(".")), &host, &Seen::default(), &hits, &[], None);
        assert!(flows.iter().all(|(result, _, _)| result.is_ok()));
    });
    assert_eq!(calls.into_inner(), ["1", "3", "4", "2"]);
    let reports = reports.into_inner().unwrap();
    let (seed, fresh) = reports.split_first().unwrap();
    assert_eq!(*seed, (Engine::Clippy, crate::WorkerBound::Limit(1)));
    assert_eq!(fresh, [(Engine::Clippy, crate::WorkerBound::Limit(2))]);
}

#[test]
fn batched_flow_has_one_summed_count() {
    let calls = Cell::new(0);
    let run = |_: &Cmd| {
        let index = calls.get();
        calls.set(index + 1);
        Ok(Output { code: Some(0), stdout: if index == 0 { b"one".to_vec() } else { b"four".to_vec() }, stderr: vec![] })
    };
    let host = Host {
        ports: crate::fake_ports::fake_ports(),
        run: &run, on_path: &|_| true, raw_chars: &Cell::new(None),
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let paths: Vec<OsString> = vec!["a".repeat(20_000).into(), "b".repeat(20_000).into()];
    let hits = |rule: &Rule, _: Result<&Path, &Stop>, host: &Host| {
        super::check_batched(&paths, &|_, batch| {
            let mut args = vec![format!("--enable={}", rule.check).into()];
            args.extend_from_slice(batch);
            Cmd { args, ..Cmd::new("pylint") }
        }, host, rule, &|_, _| Ok(()))?;
        Ok(Vec::new())
    };
    let rule = Rule::new("r", Engine::Pylint, "X");
    let got = run_pass(&[&rule], &[0], Ok(Path::new(".")), &host, &Seen::default(), &hits, &[], None);
    assert_eq!(got, vec![(Ok(vec![]), Some(7), vec![])]);
    assert_eq!(calls.get(), 2);
}

#[test]
fn oversized_pick_union_runs_each_rules_own_command() {
    let checks = ["a".repeat(12_000), "b".repeat(12_000), "c".repeat(12_000)];
    let rules: Vec<Rule> = checks.iter().map(|check| Rule::new(check, Engine::Ruff, check)).collect();
    let rules: Vec<&Rule> = rules.iter().collect();
    let log = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| {
        log.borrow_mut().push(cmd.args.clone());
        Ok(Output { code: Some(0), stdout: vec![], stderr: vec![] })
    };
    let host = Host {
        ports: crate::fake_ports::fake_ports(),
        run: &run, on_path: &|_| true, raw_chars: &Cell::new(None),
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let padding = "p".repeat(10_000);
    let hits = |rule: &Rule, _: Result<&Path, &Stop>, host: &Host| {
        let cmd = Cmd { args: vec![format!("--select={}", rule.check).into(), padding.clone().into()], ..Cmd::new("ruff") };
        check_run(&cmd, host, rule)?;
        Ok(Vec::new())
    };
    let got = run_pass(&rules, &[0, 1, 2], Ok(Path::new(".")), &host, &Seen::default(), &hits, &[], None);
    assert_eq!(got.len(), 3);
    assert!(got.iter().all(|(result, _, _)| result.is_ok()));
    let expected: Vec<Vec<OsString>> = checks.iter().map(|check| vec![format!("--select={check}").into(), padding.clone().into()]).collect();
    assert_eq!(log.into_inner(), expected);
}

#[test]
fn markdownlint_second_pick_reruns_without_operand_union() {
    let log = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| {
        log.borrow_mut().push(cmd.args.clone());
        Ok(Output { code: Some(0), stdout: b"[]".to_vec(), stderr: vec![] })
    };
    let host = Host {
        ports: crate::fake_ports::fake_ports(),
        run: &run, on_path: &|_| true, raw_chars: &Cell::new(None),
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let hits = |rule: &Rule, _: Result<&Path, &Stop>, host: &Host| {
        for path in [":first.md", ":second.md"] {
            let args = ["--config", "one.cjs", path].map(OsString::from).to_vec();
            check_run(&Cmd { args, ..Cmd::new("markdownlint-cli2") }, host, rule)?;
        }
        Ok(Vec::new())
    };
    let rule = Rule::new("r", Engine::Markdownlint, "MD013");
    let union = [OsString::from(":first.md"), OsString::from(":second.md")];
    let got = run_pass(&[&rule], &[0], Ok(Path::new(".")), &host, &Seen::default(), &hits, &[], Some(&union));
    assert!(got[0].0.is_ok());
    let args = |items: &[&str]| items.iter().map(OsString::from).collect::<Vec<_>>();
    assert_eq!(log.into_inner(), vec![
        args(&["--config", "one.cjs", ":first.md", ":second.md"]),
        args(&["--config", "one.cjs", ":first.md"]),
        args(&["--config", "one.cjs", ":second.md"]),
    ]);
}
