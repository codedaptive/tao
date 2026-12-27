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
        ("no exit code", None, "", "killed", SettingsVerdict::Rejected("killed".into())),
        ("spawn", None, "", "", SettingsVerdict::NotRun("ruff: could not run: permission denied".into())),
    ];
    let mut failed = Vec::new();
    for (name, code, stdout, stderr, expected) in rows {
        let row = std::panic::catch_unwind(|| {
            let seen = RefCell::new(None);
            let run = |cmd: &Cmd| {
                *seen.borrow_mut() = Some(cmd.clone());
                if name == "spawn" {
                    Err(ProcError::Spawn { program: "ruff".into(), io: io::Error::other("permission denied") })
                } else {
                    Ok(Output { code, stdout: stdout.as_bytes().to_vec(), stderr: stderr.as_bytes().to_vec() })
                }
            };
            let on_path = |_: &str| false;
            let host = Host { ports: crate::fake_ports::fake_ports(), run: &run, on_path: &on_path, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
            assert_eq!(ruff_settings_verdict_with(Path::new("/p/ruff.toml"), &host), expected, "{name}");
            let cmd = seen.into_inner().unwrap();
            assert_eq!(cmd.program, OsString::from("ruff"), "{name}");
            assert_eq!(cmd.args, ["check", "--show-settings", "--no-cache", "--config=/p/ruff.toml", "."].map(OsString::from), "{name}");
            assert_eq!(cmd.cwd, Some(PathBuf::from("/p")), "{name}");
        });
        if row.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[cfg(windows)]
#[test]
fn ruff_settings_verdict_with_strips_verbatim_disk_from_config() {
    let seen = RefCell::new(None);
    let run = |cmd: &Cmd| {
        *seen.borrow_mut() = Some(cmd.clone());
        Ok(Output { code: Some(0), stdout: vec![], stderr: vec![] })
    };
    let host = Host { ports: crate::fake_ports::fake_ports(), run: &run, on_path: &|_| false, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[] };
    ruff_settings_verdict_with(Path::new(r"\\?\C:\p\ruff.toml"), &host);
    let cmd = seen.into_inner().unwrap();
    assert!(cmd.args.contains(&OsString::from(r"--config=C:\p\ruff.toml")), "{:?}", cmd.args);
}
