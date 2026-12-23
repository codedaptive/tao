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
fn markdownlint_replaces_files_after_the_config() {
    let log = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| {
        log.borrow_mut().push(line(cmd));
        Ok(Output { code: Some(0), stdout: Vec::new(), stderr: Vec::new() })
    };
    let host = Host { ports: crate::fake_ports::fake_ports(), run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), base: None, only: &[] };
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
        let host = Host { ports: crate::fake_ports::fake_ports(), run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), base: None, only: &[] };
        let helpers: Seen = RefCell::new(Vec::new());
        if seeded {
            helpers.borrow_mut().push((Cmd::new("helper"), Ok(Output { code: Some(0), stdout: Vec::new(), stderr: Vec::new() })));
        }
        let got = run_pass(&rules, pending, Ok(Path::new("/engines-zut-run-pass")), &host, &helpers, &flow, env, None);
        let got: Vec<String> = got.into_iter().map(|(hits, _)| hits.unwrap().remove(0).what).collect();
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
    let host = Host { ports: crate::fake_ports::fake_ports(), run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), base: None, only: &[] };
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
        assert_eq!(flows, vec![(Ok(vec![]), Some(expected)); 2], "{severity:?}");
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
    let host = Host { ports: crate::fake_ports::fake_ports(), run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), base: None, only: &[] };
    let hits = |rule: &Rule, _: Result<&Path, &Stop>, host: &Host| {
        let mut cmd = Cmd { args: vec![format!("--warn={}", rule.check).into()], ..Cmd::new("cargo") };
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
        let want: Vec<_> = expected.iter().map(|chars| (Ok(vec![]), Some(*chars))).collect();
        assert_eq!(flows, want, "{id}");
    }
}
