use super::ProcessesScenario;
use ports::{Cmd, Output, PathEnv, ProcError, Processes};
use std::time::Duration;

pub(super) fn outcome_rows(processes: &impl Processes, scenario: &ProcessesScenario, env: &PathEnv) {
    let timeout = Duration::from_millis(200);
    let cmd = Cmd { timeout: Some(timeout), ..Cmd::new(&scenario.hang) };
    match processes.run(&cmd, env) {
        Err(ProcError::TimedOut { program, after }) => {
            assert_eq!(program, scenario.hang.as_str(), "run: hang must name the program");
            assert_eq!(after, timeout, "run: hang must report the requested timeout");
        }
        other => panic!("run: hang expected TimedOut, got {other:?}"),
    }

    #[cfg(unix)]
    assert_eq!(
        processes.run(&Cmd::new(&scenario.killed), env).ok().map(|out| out.code),
        Some(None),
        "run: killed child must return output without an exit code"
    );

    let cmd = Cmd { stdin: b"first line\nsecond line\n".to_vec(), ..Cmd::new(&scenario.to_stderr) };
    assert_eq!(
        processes.run(&cmd, env).ok(),
        Some(Output { code: Some(0), stdout: Vec::new(), stderr: b"first line\nsecond line\n".to_vec() }),
        "run: to-stderr must copy all stdin to stderr only"
    );
}
