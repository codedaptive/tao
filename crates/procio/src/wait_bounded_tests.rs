// codechi:test zut
use crate::wait_bounded::wait_bounded;
use ports_fakes::FakeClock;
use crate::stop_tests::Script;
use crate::{Cmd, ProcError};
use std::io::ErrorKind;
#[cfg(unix)]
use std::os::unix::process::ExitStatusExt;
#[cfg(windows)]
use std::os::windows::process::ExitStatusExt;
use std::process::ExitStatus;
use std::time::Duration;

#[test]
fn wait_bounded_cases() {
    let mut failed = Vec::new();
    let ready = Some(ExitStatus::from_raw(0));
    let cleanup = &["try_wait", "kill", "wait"][..];
    for (name, status, error, done, expected, calls) in [
        ("failed", None, Some(ErrorKind::InvalidInput), true, "spawn", cleanup),
        ("running", None, None, true, "timeout", cleanup),
        ("pipes open", ready, None, false, "timeout", cleanup),
        ("finished", ready, None, true, "success", &["try_wait"][..]),
    ] {
        let mut child = Script { status, error, ..Script::default() };
        let result = wait_bounded(
            &mut child, &Cmd::new("tool"), None, Duration::from_secs(3), Duration::ZERO,
            || done, &FakeClock::new(0),
        );
        let actual = match result {
            Ok(exit) if exit.success() => "success",
            Err(ProcError::Spawn { program, io })
                if program == "tool" && io.kind() == ErrorKind::InvalidInput => "spawn",
            Err(ProcError::TimedOut { program, after })
                if program == "tool" && after == Duration::from_secs(3) => "timeout",
            _ => "unexpected",
        };
        if actual != expected || child.calls != calls {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
