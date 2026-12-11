//! Version probing returns the read version without judging tested lines, alongside each availability verdict.

use crate::availability_with::availability_with;
use crate::engine_version::engine_version;
use crate::host::Host;
use crate::types::Availability;
use crate::version_with::version_with;
use procio::{Cmd, Output, ProcError};
use rules::Engine;
use std::cell::Cell;
use std::path::Path;

const FOLDER: &str = "/no/such/engines-zut-folder";

/// The why of ruff 0.16.0, outside ruff's tested line 0.17.
fn untested_ruff() -> String {
    format!(
        concat!(
            "ruff 0.16.0 is not a version cctao {} was tested with (0.17); ",
            "install one of those, or a cctao tested with 0.16.0"
        ),
        env!("CARGO_PKG_VERSION")
    )
}

#[test]
fn version_with_rows() {
    let cases = [
        (
            "tested", Engine::Ruff, true, Some(0), "ruff 0.17.4\n", Some("0.17.4"),
            Availability::Available, 1,
        ),
        (
            "untested", Engine::Ruff, true, Some(0), "ruff 0.16.0\n", Some("0.16.0"),
            Availability::NotAvailable { why: untested_ruff() }, 1,
        ),
        (
            "not on PATH", Engine::Ruff, false, Some(0), "ruff 0.17.4\n", None,
            Availability::NotAvailable { why: "ruff not found on PATH".into() }, 0,
        ),
        (
            "probe exit 2", Engine::Ruff, true, Some(2), "ruff 0.17.4\n", None,
            Availability::NotAvailable { why: "cannot read ruff's version, so cctao cannot tell it was tested".into() }, 1,
        ),
        (
            "empty output", Engine::Ruff, true, Some(0), "", None,
            Availability::NotAvailable { why: "cannot read ruff's version, so cctao cannot tell it was tested".into() }, 1,
        ),
        (
            "Tessera", Engine::Tessera, true, Some(0), "", None,
            Availability::NotAvailable { why: format!("no adapter for {} in this build", Engine::Tessera.name()) }, 0,
        ),
    ];
    let mut wrong = Vec::new();
    for (name, engine, found, code, stdout, expected, availability, probes) in cases {
        let runs = Cell::new(0);
        let run = |_: &Cmd| -> Result<Output, ProcError> {
            runs.set(runs.get() + 1);
            Ok(Output { code, stdout: stdout.as_bytes().to_vec(), stderr: vec![] })
        };
        let host = Host { run: &run, on_path: &|_| found, raw_chars: &Cell::new(None), skipped: &Default::default(), base: None, only: &[] };
        let got = version_with(engine, Path::new(FOLDER), &host, engine_version);
        if got.as_deref() != expected || runs.get() != probes {
            wrong.push(format!("{name}: got {got:?} after {} runs, expected {expected:?} after {probes}", runs.get()));
        }
        let runs2 = Cell::new(0);
        let run2 = |_: &Cmd| -> Result<Output, ProcError> {
            runs2.set(runs2.get() + 1);
            Ok(Output { code, stdout: stdout.as_bytes().to_vec(), stderr: vec![] })
        };
        let host2 = Host { run: &run2, on_path: &|_| found, raw_chars: &Cell::new(None), skipped: &Default::default(), base: None, only: &[] };
        let got2 = availability_with(engine, Path::new(FOLDER), &host2, engine_version);
        if got2 != availability || runs2.get() != probes {
            wrong.push(format!("{name}: availability got {got2:?} after {} runs, expected {availability:?} after {probes}", runs2.get()));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
