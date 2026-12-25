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
fn clippy_conf_free_failed_look_at_config() {
    let folder = Path::new(crate::fake_top::FAKE_TOP);
    let files = FakeFiles::new().with_file(folder.join("Cargo.toml"), "")
        .with_failing_call(FilesOp::ReadInfo, 2, FileError::Other("permission denied".into()));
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
        run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), base: None, only: &[],
    };
    assert!(!super::clippy_conf_free(folder, &host));
    assert_eq!(calls.get(), 1);
}
