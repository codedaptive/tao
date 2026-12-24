// codechi:test zut
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::git_stop::git_stop;
use crate::types::Stop;
use crate::EnginePorts;
use ports::{PathEnv, RepoError};
use ports_fakes::FakeProcesses;
use std::path::Path;

#[test]
fn git_stop_reads_each_error_as_its_stop() {
    let env = PathEnv { path: Some(FAKE_TOP.into()), pathext: None };
    let present = FakeProcesses::new().with_program(Path::new(FAKE_TOP).join(if cfg!(windows) { "git.exe" } else { "git" }), |_| unreachable!());
    let absent = FakeProcesses::new();
    let failed = |code, text: &str| Stop::Failed { code, stderr: text.into() };
    for (error, processes, expected) in [
        (RepoError::Unavailable, &absent, Stop::NotOnPath { program: "git".into() }),
        (RepoError::Unavailable, &present, failed(None, "version control unavailable")),
        (RepoError::NotAWorkingCopy, &absent, failed(None, "not a working copy")),
        (RepoError::Failed { message: "fatal: x".into(), exit_status: Some(128) }, &present, failed(Some(128), "fatal: x")),
        (RepoError::Failed { message: "bad output".into(), exit_status: None }, &present, failed(None, "bad output")),
        (RepoError::Failed { message: "fatal: y".into(), exit_status: Some(1) }, &absent, failed(Some(1), "fatal: y")),
        (RepoError::Failed { message: "git terminated by signal 9\n".into(), exit_status: None }, &absent,
            failed(None, "git terminated by signal 9\n")),
        (RepoError::Stopped { message: "stopped: deadline passed".into() }, &absent, failed(None, "stopped: deadline passed")),
    ] {
        let ports = EnginePorts { processes, env: &env, ..fake_ports() };
        assert_eq!(git_stop(error.clone(), ports), expected, "{error:?}");
    }
}
