// codechi:test zit
use crate::child_process::ChildProcess;
use crate::stop::stop;
use ports_fakes::FakeClock;
use std::io::{self, ErrorKind};
use std::process::ExitStatus;

#[derive(Default)]
pub(crate) struct Script {
    pub calls: Vec<&'static str>,
    pub kill_error: bool,
    pub status: Option<ExitStatus>,
    pub error: Option<ErrorKind>,
}

impl ChildProcess for Script {
    type Stdin = io::Sink;
    type Stdout = io::Empty;
    type Stderr = io::Empty;

    fn id(&self) -> u32 {
        123
    }

    #[cfg(windows)]
    fn raw_handle(&self) -> usize {
        0
    }

    fn take_pipes(&mut self) -> Option<(Self::Stdin, Self::Stdout, Self::Stderr)> {
        None
    }

    fn kill(&mut self) -> io::Result<()> {
        self.calls.push("kill");
        if self.kill_error {
            return Err(ErrorKind::PermissionDenied.into());
        }
        Ok(())
    }

    fn wait(&mut self) -> io::Result<ExitStatus> {
        self.calls.push("wait");
        self.status.ok_or_else(|| self.error.take().unwrap_or(ErrorKind::Other).into())
    }

    fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        self.calls.push("try_wait");
        match self.error.take() {
            Some(kind) => Err(kind.into()),
            None => Ok(self.status),
        }
    }
}

#[test]
fn stop_cases() {
    let mut failed = Vec::new();
    for (name, kill_error) in [("kill succeeds", false), ("kill fails", true)] {
        let mut child = Script { kill_error, ..Script::default() };
        stop(&mut child, None, &FakeClock::new(0));
        if child.calls != ["kill", "wait"] {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
