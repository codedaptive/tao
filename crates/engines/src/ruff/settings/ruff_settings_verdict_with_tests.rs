// codechi:test zut
use super::{ruff_settings_verdict_with, SettingsVerdict};
use crate::host::Host;
use procio::{Cmd, Output, ProcError};
use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

#[test]
fn ruff_settings_verdict_reads_result_and_runs_in_settings_folder() {
    let rows = [
        ("accepted", Some(0), "", "", SettingsVerdict::Accepted),
        ("rejected", Some(2), "", "  ruff failed\n  Cause: Failed to load configuration\n", SettingsVerdict::Rejected("ruff failed\n  Cause: Failed to load configuration".into())),
        ("stdout fallback", Some(2), "  bad settings\n", "", SettingsVerdict::Rejected("bad settings".into())),
        ("spawn", None, "", "", SettingsVerdict::NotRun("ruff: could not run: permission denied".into())),
    ];
    for (name, code, stdout, stderr, expected) in rows {
        let seen = RefCell::new(None);
        let run = |cmd: &Cmd| {
            *seen.borrow_mut() = Some(cmd.clone());
            match code {
                Some(code) => Ok(Output { code: Some(code), stdout: stdout.as_bytes().to_vec(), stderr: stderr.as_bytes().to_vec() }),
                None => Err(ProcError::Spawn { program: "ruff".into(), io: io::Error::other("permission denied") }),
            }
        };
        let on_path = |_: &str| false;
        let host = Host { ports: crate::fake_ports::fake_ports(), run: &run, on_path: &on_path, raw_chars: &Cell::new(None), skipped: &Default::default(), base: None, only: &[] };
        assert_eq!(ruff_settings_verdict_with(Path::new("/p/ruff.toml"), &host), expected, "{name}");
        let cmd = seen.into_inner().unwrap();
        assert_eq!(cmd.program, OsString::from("ruff"), "{name}");
        assert_eq!(cmd.args, ["check", "--show-settings", "--no-cache", "--config=/p/ruff.toml", "."].map(OsString::from), "{name}");
        assert_eq!(cmd.cwd, Some(PathBuf::from("/p")), "{name}");
    }
}
