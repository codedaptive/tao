// codechi:test zut
use super::check_batched;
use crate::host::Host;
use crate::types::Stop;
use procio::{Cmd, Output, ProcError};
use rules::{Engine, Rule};
use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::io;

#[test]
fn worker_arguments_reduce_each_batch_budget() {
    let paths = [OsString::from("a".repeat(16_378)), OsString::from("b".repeat(16_378))];
    for (jobs, batches) in [(None, 1), (Some(3), 2)] {
        let recorded = std::sync::Mutex::default();
        let ports = crate::EnginePorts { jobs, worker_runs: Some(&recorded), ..crate::fake_ports::fake_ports() };
        let calls = RefCell::new(Vec::new());
        let run = |cmd: &Cmd| {
            calls.borrow_mut().push(cmd.args.clone());
            Ok(Output { code: Some(0), stdout: vec![], stderr: vec![] })
        };
        let build = |_, batch: &[OsString]| {
            let mut args = vec![OsString::from("--")];
            args.extend_from_slice(batch);
            Cmd { args, ..Cmd::new("rg") }
        };
        let rule = Rule::new("r", Engine::Ripgrep, "x");
        crate::check_host::check_host(ports, None, |host| {
            let host = Host { run: &run, ..*host };
            check_batched(&paths, &build, &host, &rule, &|_, _| Ok(())).unwrap();
        });
        let calls = calls.into_inner();
        assert_eq!(calls.len(), batches, "{jobs:?}");
        if jobs.is_some() {
            for (args, path) in calls.iter().zip(&paths) {
                assert_eq!(&args[..3], ["--threads", "3", "--"]);
                assert_eq!(args.last(), Some(path));
            }
            assert_eq!(recorded.into_inner().unwrap(), vec![(Engine::Ripgrep, crate::WorkerBound::Limit(3)); 2]);
        } else {
            assert_eq!(&calls[0][1..], &paths);
            assert!(recorded.into_inner().unwrap().is_empty());
        }
    }
}

#[test]
fn pmd_file_list_and_threads_must_fit_together_before_launch() {
    let recorded = std::sync::Mutex::default();
    let ports = crate::EnginePorts { jobs: Some(3), worker_runs: Some(&recorded), ..crate::fake_ports::fake_ports() };
    let run = |cmd: &Cmd| {
        assert!(cmd.args.iter().any(|arg| arg == "--help"));
        Ok(Output { code: Some(0), stdout: b"--threads N\n".to_vec(), stderr: vec![] })
    };
    let build = |_, _: &[OsString]| Cmd {
        args: vec!["check".into(), "--rulesets=r".into(), format!("--file-list={}", "a".repeat(32_724)).into()],
        ..Cmd::new("pmd")
    };
    crate::check_host::check_host(ports, None, |host| {
        let host = Host { run: &run, ..*host };
        let rule = Rule::new("p", Engine::Pmd, "r");
        let result = check_batched(&[], &build, &host, &rule, &|_, _| Ok(()));
        assert!(matches!(result, Err(Stop::Failed { stderr, .. }) if stderr.contains("32,767")));
    });
    assert!(recorded.into_inner().unwrap().is_empty());
}

#[test]
fn batches_run_in_order_sum_counts_and_stop_on_failure() {
    let long = OsString::from("a".repeat(20_000));
    let second = OsString::from("c".repeat(20_000));
    let huge = OsString::from("b".repeat(32_767));
    let cases = [
        ("ordered batches and sum", vec![long.clone(), second.clone()], "ok", Ok(vec!["one".to_string(), "twó!".to_string()]), Some(7), vec![vec![long.clone()], vec![second]]),
        ("first read failure stops later batches", vec![long.clone(), long.clone()], "read", Err(Stop::Failed { code: None, stderr: "bad output".into() }), Some(3), vec![vec![long.clone()]]),
        ("oversized spawn failure stops later batches", vec![huge.clone(), "later".into()], "spawn", Err(Stop::Failed { code: None, stderr: "lint: could not run: too long".into() }), None, vec![vec![huge.clone()]]),
        ("no paths still runs once", vec![], "ok", Ok(vec!["one".to_string()]), Some(3), vec![vec![]]),
    ];
    for (name, paths, mode, expected, count, batches) in cases {
        let built = RefCell::new(Vec::new());
        let calls = RefCell::new(Vec::new());
        let chars = Cell::new(None);
        let build = |index: usize, batch: &[OsString]| {
            built.borrow_mut().push((index, batch.to_vec()));
            Cmd { args: batch.to_vec(), ..Cmd::new("lint") }
        };
        let run = |cmd: &Cmd| {
            let index = calls.borrow().len();
            calls.borrow_mut().push(cmd.args.clone());
            if mode == "spawn" {
                return Err(ProcError::Spawn { program: "lint".into(), io: io::Error::other("too long") });
            }
            Ok(Output { code: Some(0), stdout: if index == 0 { "one" } else { "twó!" }.as_bytes().to_vec(), stderr: vec![] })
        };
        let host = Host {
            ports: crate::fake_ports::fake_ports(),
            run: &run, on_path: &|_| true, raw_chars: &chars,
            skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
        };
        let rule = Rule::new("r", Engine::Vale, "check");
        let read = |batch: &[OsString], out: &Output| {
            assert_eq!(batch, batches[calls.borrow().len() - 1], "{name}: read paths");
            if mode == "read" {
                Err(Stop::Failed { code: None, stderr: "bad output".into() })
            } else {
                Ok(String::from_utf8(out.stdout.clone()).unwrap())
            }
        };
        assert_eq!(check_batched(&paths, &build, &host, &rule, &read), expected, "{name}: result");
        assert_eq!(chars.get(), count, "{name}: total chars");
        assert_eq!(calls.into_inner(), batches, "{name}: run order");
        let mut expected_builds = vec![(0, vec![])];
        expected_builds.extend(batches.into_iter().enumerate());
        assert_eq!(built.into_inner(), expected_builds, "{name}: build indices and batches");
    }
}
