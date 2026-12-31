// codechi:test zut

use crate::check_host::check_host;
use crate::host::Host;
use crate::worker_launch::worker_launch;
use crate::{run_rules_versioned_at, EnginePorts, WorkerBound};
use ports::{Cmd, Output, ProcError};
use std::cell::Cell;
use rules::{Engine, RuleFile, RuleOutcome};
use std::path::Path;
use std::sync::Mutex;

#[test]
fn unavailable_engines_do_not_record_worker_launches() {
    let rules = RuleFile::parse(
        "version = 1\n[[rule]]\nid = 'missing'\nengine = 'ting'\ncheck = 'slop'\nfix = 'f'\n",
        Path::new("missing"),
    ).unwrap();
    let recorded = Mutex::new(vec![(Engine::Ripgrep, WorkerBound::Limit(2))]);
    let ports = EnginePorts {
        jobs: Some(3),
        worker_runs: Some(&recorded),
        ..crate::fake_ports::fake_ports()
    };
    let checked = run_rules_versioned_at(&rules, Path::new("/engines-zut-missing"), &[], None, ports);
    assert!(matches!(checked.runs[0].outcome, RuleOutcome::NotAvailable { .. }));
    assert_eq!(*recorded.lock().unwrap(), vec![(Engine::Ripgrep, WorkerBound::Limit(2))]);
}

#[test]
fn direct_manifest_checks_report_their_own_engine_on_failure() {
    let top = Path::new(crate::fake_top::FAKE_TOP);
    for (engine, manifest) in [(Engine::CargoMetadata, "Cargo.toml"), (Engine::SwiftPackage, "Package.swift")] {
        let repo = crate::fake_copy::fake_copy(&[manifest]);
        let files = ports_fakes::FakeFiles::new().with_file(top.join(manifest), "");
        let runs = Mutex::default();
        let ports = EnginePorts {
            repo: &repo, files: &files, jobs: Some(2), worker_runs: Some(&runs), ..crate::fake_ports::fake_ports()
        };
        let mut rule = rules::Rule::new("r", engine, "layers");
        rule.params = toml::from_str("layers = ['low', 'high']").unwrap();
        let entry = crate::entry_of(engine);
        let result = check_host(ports, None, |host| {
            let run = |_: &Cmd| Ok(Output { code: Some(1), stdout: vec![], stderr: b"failure".to_vec() });
            (entry.run)(entry, &rule, top, &Host { run: &run, ..*host })
        });
        assert!(matches!(result, Err(crate::types::Stop::Failed { code: Some(1), .. })), "{engine:?}");
        assert!(matches!(runs.into_inner().unwrap().as_slice(), [(actual, WorkerBound::Unbounded(_))] if *actual == engine));
    }
}

#[test]
fn worker_launch_counts_failed_checks_but_not_failed_spawns() {
    for (case, launched) in [("exit", true), ("timeout", true), ("missing", false), ("spawn", false)] {
        let calls = Cell::new(0);
        let recorded = Mutex::default();
        let ports = EnginePorts { jobs: Some(3), worker_runs: Some(&recorded), ..crate::fake_ports::fake_ports() };
        check_host(ports, None, |host| {
            let run = |cmd: &Cmd| {
                calls.set(calls.get() + 1);
                let program = cmd.program.clone();
                match case {
                    "exit" => Ok(Output { code: Some(2), stdout: vec![], stderr: vec![] }),
                    "timeout" => Err(ProcError::TimedOut { program, after: std::time::Duration::from_secs(1) }),
                    "missing" => Err(ProcError::NotFound { program }),
                    _ => Err(ProcError::Spawn { program, io: std::io::Error::other("denied") }),
                }
            };
            let host = Host { run: &run, ..*host };
            let mut cmd = Cmd { args: vec!["clippy".into(), "--".into()], ..Cmd::new("cargo") };
            let launch = worker_launch(&host, Engine::Clippy, &mut cmd);
            let result = launch(&cmd);
            assert_eq!(result.is_ok(), case == "exit", "{case}");
        });
        assert_eq!(calls.get(), 1, "{case}");
        let expected = if launched { vec![(Engine::Clippy, WorkerBound::Limit(3))] } else { vec![] };
        assert_eq!(recorded.into_inner().unwrap(), expected, "{case}");
    }
}
