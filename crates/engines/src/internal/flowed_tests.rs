// codechi:test rit
//! Unit test for flowed.rs: a fake host and a fake flow, so no engine runs and nothing is read from disk.

use crate::check_run::check_run;
use crate::flowed::flowed;
use crate::host::Host;
use crate::types::{Hit, Stop};
use procio::{Cmd, Output, ProcError};
use rules::{Engine, RelPath, Rule};
use std::cell::Cell;
use std::path::Path;

#[test]
fn flowed_gives_the_hits_and_the_count_of_the_rules_own_check_run() {
    let hit = Hit { path: RelPath::new("a.py"), line: Some(1), col: None, what: "w".into() };
    // (reads a check run, expected count): the run's output is "abcd" on stdout and "ef" on stderr, 6 characters.
    for (reads, count) in [(true, Some(6)), (false, None)] {
        let given = hit.clone();
        let flow = move |rule: &Rule, _: Result<&Path, &Stop>, host: &Host| -> Result<Vec<Hit>, Stop> {
            if reads {
                check_run(&Cmd::new("ruff"), host, rule)?;
            }
            Ok(vec![given.clone()])
        };
        let run = |_: &Cmd| -> Result<Output, ProcError> {
            Ok(Output { code: Some(1), stdout: b"abcd".to_vec(), stderr: b"ef".to_vec() })
        };
        let unused = |_: &Cmd| -> Result<Output, ProcError> { panic!("the rule's own run is used, not the check's") };
        let outer = Cell::new(Some(999));
        let host = Host { run: &unused, on_path: &|_| true, raw_chars: &outer, skipped: &Default::default(), base: None, only: &[] };
        let got = flowed(&Rule::new("r", Engine::Ruff, "E711"), Ok(Path::new("/engines-zut-flowed")), &host, &run, &flow);
        assert_eq!(got, (Ok(vec![hit.clone()]), count), "reads a check run: {reads}");
        assert_eq!(outer.get(), Some(999), "the check's own count is left alone");
    }
}
