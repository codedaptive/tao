// codechi:test zit
use super::{stand_in_os::StandInOs, stop_tests::Script};
use crate::timed_tree::timed_tree;
use crate::tree::Tree;
use crate::{Cmd, ProcError};
use ports_fakes::FakeClock;
use std::cell::Cell;
use std::time::Duration;

#[test]
fn timed_tree_cases() {
    #[cfg(unix)]
    let started_calls: &[&str] = &[];
    #[cfg(windows)]
    let started_calls: &[&str] = &["create_job", "assign", "resume_threads_of"];

    let mut failed = Vec::new();
    for (name, timeout, _fail, outcome, code, child_calls, os_calls, start_called) in [
        ("no timeout", None, None::<&str>, "none", None::<i32>, &[] as &[&str], &[] as &[&str], false),
        ("tree started", Some(Duration::from_secs(30)), None, "tree", None, &[][..], started_calls, true),
        #[cfg(windows)]
        ("create_job fails", Some(Duration::from_secs(30)), Some("create_job"), "spawn", Some(8),
            &["kill", "wait"][..], &["create_job"][..], true),
        #[cfg(windows)]
        ("assign fails", Some(Duration::from_secs(30)), Some("assign"), "spawn", Some(5),
            &["kill", "wait"][..], &["create_job", "assign"][..], true),
    ] {
        let cmd = Cmd { timeout, ..Cmd::new("example-tool") };
        let os = StandInOs {
            #[cfg(windows)]
            fail: _fail,
            ..StandInOs::default()
        };
        let mut child = Script::default();
        let called = Cell::new(false);
        let result = timed_tree(&mut child, &cmd, &FakeClock::new(0), |_| {
            called.set(true);
            #[cfg(unix)]
            { Tree::start(&os, 123) }
            #[cfg(windows)]
            { Tree::start(&os, 123, crate::os_process::OsProcess(0)) }
        });
        let correct = match (result, outcome) {
            (Ok(None), "none") | (Ok(Some(_)), "tree") => true,
            (Err(ProcError::Spawn { program, io }), "spawn") => {
                program == cmd.program && io.raw_os_error() == code
            }
            _ => false,
        };
        if !correct || child.calls != child_calls || os.calls.borrow().as_slice() != os_calls
            || called.get() != start_called
        {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
