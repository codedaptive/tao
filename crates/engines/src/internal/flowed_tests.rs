// codechi:test zut

use crate::check_run::check_run;
use crate::flowed::flowed;
use crate::host::Host;
use crate::types::{Hit, Stop, Uncertain};
use procio::{Cmd, Output, ProcError};
use rules::{Engine, RelPath, Rule};
use std::cell::Cell;
use std::path::Path;

#[test]
fn flowed_gives_the_hits_and_the_count_of_the_rules_own_check_run() {
    let hit = Hit { path: RelPath::new("a.py"), line: Some(1), col: None, what: "w".into() };
    for (reads, fails, count) in [(true, false, Some(6)), (false, false, None), (true, true, Some(6))] {
        let given = hit.clone();
        let flow = move |rule: &Rule, _: Result<&Path, &Stop>, host: &Host| -> Result<Vec<Hit>, Stop> {
            assert!(host.uncertain.take().is_empty());
            host.uncertain.set(vec![Uncertain { rule: "r".into(), engine: Engine::Ruff, path: RelPath::new("nested.yml"), why: "uncertain".into() }]);
            if reads {
                check_run(&Cmd::new("ruff"), host, rule)?;
            }
            if fails {
                return Err(Stop::Failed { code: Some(1), stderr: "ef".into() });
            }
            Ok(vec![given.clone()])
        };
        let run = |_: &Cmd| -> Result<Output, ProcError> {
            Ok(Output { code: Some(1), stdout: b"abcd".to_vec(), stderr: b"ef".to_vec() })
        };
        let unused = |_: &Cmd| -> Result<Output, ProcError> { panic!("the rule's own run is used, not the check's") };
        let outer = Cell::new(Some(999));
        let outer_uncertain = Cell::new(vec![Uncertain { rule: "outer".into(), engine: Engine::Git, path: RelPath::new("outer"), why: "outer".into() }]);
        let host = Host {
            ports: crate::fake_ports::fake_ports(),
            run: &unused, on_path: &|_| true, raw_chars: &outer,
            skipped: &Default::default(), uncertain: &outer_uncertain, base: None, only: &[], settings: &[],
        };
        let got = flowed(&Rule::new("r", Engine::Ruff, "E711"), Ok(Path::new("/engines-zut-flowed")), &host, &run, &flow);
        let expected = if fails { Err(Stop::Failed { code: Some(1), stderr: "ef".into() }) } else { Ok(vec![hit.clone()]) };
        assert_eq!(got, (expected, count, vec![Uncertain { rule: "r".into(), engine: Engine::Ruff, path: RelPath::new("nested.yml"), why: "uncertain".into() }]), "reads: {reads}, fails: {fails}");
        assert_eq!(outer_uncertain.into_inner(), vec![Uncertain { rule: "outer".into(), engine: Engine::Git, path: RelPath::new("outer"), why: "outer".into() }]);
        assert_eq!(outer.get(), Some(999), "the check's own count is left alone");
    }
}
