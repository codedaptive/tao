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
