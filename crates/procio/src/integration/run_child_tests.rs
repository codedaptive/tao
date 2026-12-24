// codechi:test zit
use super::{stand_in_os::StandInOs, stop_tests::Script};
use crate::run_child::run_child;
use crate::{Cmd, ProcError};
use ports_fakes::FakeClock;
use std::time::Duration;

#[test]
fn run_child_cases() {
    let mut failed = Vec::new();
    for (name, timeout, _fail, code, child_calls, os_calls) in [
        #[cfg(unix)]
        ("no timeout", None::<Duration>, None::<&str>, None::<i32>,
            &["kill", "wait"][..], &[] as &[&str]),
        #[cfg(unix)]
        ("timeout", Some(Duration::from_secs(30)), None::<&str>, None::<i32>,
            &["kill", "wait"][..], &["kill_group 123 0ns"][..]),
        #[cfg(windows)]
        ("create_job fails", Some(Duration::from_secs(30)), Some("create_job"), Some(8),
            &["kill", "wait"][..], &["create_job"][..]),
        #[cfg(windows)]
        ("tree started", Some(Duration::from_secs(30)), None, None,
            &["kill", "wait"][..], &["create_job", "assign", "resume_threads_of", "terminate"][..]),
    ] {
        let cmd = Cmd { timeout, ..Cmd::new("example-tool") };
        let os = StandInOs {
            #[cfg(windows)]
            fail: _fail,
            ..StandInOs::default()
        };
        let mut child = Script::default();
        let result = run_child(&mut child, &cmd, Duration::ZERO, &FakeClock::new(0), &os, &crate::real::Real);
        let correct = match result {
            Err(ProcError::Spawn { program, io }) if program == cmd.program => match code {
                Some(code) => io.raw_os_error() == Some(code),
                None => io.to_string() == "a standard stream was not piped",
            },
            _ => false,
        };
        if !correct || child.calls != child_calls || os.calls.borrow().as_slice() != os_calls {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
