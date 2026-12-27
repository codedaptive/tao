// codechi:test zut
use crate::engine_version::engine_version;
use crate::host::Host;
use crate::version_with::version_with;
use procio::{Cmd, Output, ProcError};
use rules::Engine;
use std::cell::Cell;
use std::path::Path;

const FOLDER: &str = "/no/such/engines-zut-folder";

#[test]
fn version_with_rows() {
    let cases = [
        ("tested", Engine::Ruff, true, Some(0), "ruff 0.17.4\n", Some("0.17.4"), 1),
        ("older", Engine::Ruff, true, Some(0), "ruff 0.16.0\n", Some("0.16.0"), 1),
        ("not on PATH", Engine::Ruff, false, Some(0), "ruff 0.17.4\n", None, 0),
        ("probe exit 2", Engine::Ruff, true, Some(2), "ruff 0.17.4\n", None, 1),
        ("empty output", Engine::Ruff, true, Some(0), "", None, 1),
        ("Tessera", Engine::Tessera, true, Some(0), "", None, 0),
    ];
    let mut wrong = Vec::new();
    for (name, engine, found, code, stdout, expected, probes) in cases {
        let runs = Cell::new(0);
        let run = |_: &Cmd| -> Result<Output, ProcError> {
            runs.set(runs.get() + 1);
            Ok(Output { code, stdout: stdout.as_bytes().to_vec(), stderr: vec![] })
        };
        let host = Host {
            ports: crate::fake_ports::fake_ports(),
            run: &run, on_path: &|_| found, raw_chars: &Cell::new(None),
            skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
        };
        let got = version_with(engine, Path::new(FOLDER), &host, engine_version);
        if got.as_deref() != expected || runs.get() != probes {
            wrong.push(format!("{name}: got {got:?} after {} runs, expected {expected:?} after {probes}", runs.get()));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
