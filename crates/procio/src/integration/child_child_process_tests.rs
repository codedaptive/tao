// codechi:test zit
use crate::child_process::ChildProcess;
use std::process::{Command, Stdio};

#[test]
fn child_kill_ends_the_child() {
    #[cfg(unix)]
    let mut command = {
        let mut command = Command::new("sleep");
        command.arg("30");
        command
    };
    #[cfg(windows)]
    let mut command = {
        let mut command = Command::new("ping");
        command.args(["-n", "30", "127.0.0.1"]);
        command
    };

    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn child");
    ChildProcess::kill(&mut child).expect("kill child");
    let status = ChildProcess::wait(&mut child).expect("wait for child");

    #[cfg(unix)]
    assert_eq!(std::os::unix::process::ExitStatusExt::signal(&status), Some(9));
    #[cfg(windows)]
    assert!(!status.success());
}
