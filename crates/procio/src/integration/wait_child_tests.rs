// codechi:test zit
use crate::wait_child::wait_child;
use crate::integration::stop_tests::Script;
use crate::{Cmd, ProcError};
use ports_fakes::FakeClock;
use std::io::ErrorKind;
#[cfg(unix)]
use std::os::unix::process::ExitStatusExt;
#[cfg(windows)]
use std::os::windows::process::ExitStatusExt;
use std::process::ExitStatus;

#[test]
fn wait_child_cases() {
    let mut failed = Vec::new();
    for (name, status, calls) in [
        ("ready", Some(ExitStatus::from_raw(0)), &["wait"][..]),
        ("failed", None, &["wait", "kill", "wait"][..]),
    ] {
        let mut child = Script { status, error: Some(ErrorKind::InvalidData), ..Script::default() };
        let correct = match wait_child(&mut child, &Cmd::new("tool"), None, &FakeClock::new(0)) {
            Ok(exit) => status.is_some() && exit.success(),
            Err(ProcError::Spawn { program, io }) => {
                status.is_none() && program == "tool" && io.kind() == ErrorKind::InvalidData
            }
            _ => false,
        };
        if !correct || child.calls != calls {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
