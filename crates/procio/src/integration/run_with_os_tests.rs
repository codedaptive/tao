// codechi:test zit
use super::stand_in_os::StandInOs;
use crate::run_with::run_with;
use crate::{Cmd, ProcError};
use std::time::Duration;

#[test]
fn run_with_os_failure_cases() {
    let cmd = Cmd {
        args: vec!["/c".into(), "exit 0".into()],
        timeout: Some(Duration::from_secs(30)),
        ..Cmd::new("cmd")
    };
    let mut failed = Vec::new();
    for (name, fail, code, calls) in [
        ("create_job", "create_job", Some(8), &["create_job"][..]),
        ("assign", "assign", Some(5), &["create_job", "assign"][..]),
        ("resume", "resume_threads_of", Some(87), &["create_job", "assign", "resume_threads_of"][..]),
        ("no thread", "no_thread", None, &["create_job", "assign", "resume_threads_of"][..]),
    ] {
        let os = StandInOs { fail: Some(fail), ..StandInOs::default() };
        let result = run_with(
            &cmd,
            &crate::process_path_env::process_path_env(),
            &host::SystemClock::default(),
            &os,
            &crate::real::Real,
        );
        let correct = match result {
            Err(ProcError::Spawn { program, io }) if program == "cmd" => match code {
                Some(code) => io.raw_os_error() == Some(code),
                None => io.to_string() == "no thread of the child process was found to resume",
            },
            _ => false,
        };
        if !correct || os.calls.borrow().as_slice() != calls {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
