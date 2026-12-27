// codechi:test zut
use super::hits_clippy_tests::output;
use crate::host::Host;
use crate::EnginePorts;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use procio::Cmd;
use std::cell::Cell;
use std::path::Path;

#[test]
fn clippy_conf_free_failed_looks() {
    let mut wrong = Vec::new();
    for (name, failing_call, want_runs) in [("cargo toml", 1, 0), ("config", 2, 1)] {
        let folder = Path::new(crate::fake_top::FAKE_TOP);
        let files = FakeFiles::new().with_file(folder.join("Cargo.toml"), "")
            .with_failing_call(FilesOp::ReadInfo, failing_call, FileError::Other("permission denied".into()));
        let calls = Cell::new(0);
        let run = |_: &Cmd| {
            calls.set(calls.get() + 1);
            let json = if cfg!(windows) {
                r#"{"packages":[{"manifest_path":"C:/work/Cargo.toml"}]}"#
            } else {
                r#"{"packages":[{"manifest_path":"/work/Cargo.toml"}]}"#
            };
            Ok(output(0, json.as_bytes(), b""))
        };
        let host = Host {
            ports: EnginePorts { files: &files, ..crate::fake_ports::fake_ports() },
            run: &run, on_path: &|_| true, raw_chars: &Cell::new(None),
            skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
        };
        let got = super::clippy_conf_free(folder, &host);
        if got || calls.get() != want_runs {
            wrong.push(format!("{name}: got {got} with {} runs, want false with {want_runs}", calls.get()));
        }
        eprintln!("{name}: {}", if !got && calls.get() == want_runs { "passed" } else { "FAILED" });
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
