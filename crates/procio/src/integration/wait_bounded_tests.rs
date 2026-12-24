// codechi:test zit
use crate::wait_bounded::wait_bounded;
use ports_fakes::FakeClock;
use crate::integration::stop_tests::Script;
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

#[cfg(windows)]
#[test]
fn a_failed_terminate_still_times_out() {
    use crate::integration::stand_in_os::StandInOs;
    use crate::os_process::OsProcess;
    use crate::tree::Tree;

    let os = StandInOs { fail: Some("terminate"), ..StandInOs::default() };
    let tree = Tree::start(&os, 1, OsProcess(0)).unwrap();
    let mut child = Script::default();
    let result = wait_bounded(
        &mut child, &Cmd::new("tool"), Some(&tree), Duration::from_secs(3), Duration::ZERO,
        || true, &FakeClock::new(0),
    );
    assert!(matches!(result, Err(ProcError::TimedOut { program, after })
        if program == "tool" && after == Duration::from_secs(3)));
    assert_eq!(child.calls, ["try_wait", "kill", "wait"]);
    assert_eq!(os.calls.borrow().as_slice(), ["create_job", "assign", "resume_threads_of", "terminate"]);
}
