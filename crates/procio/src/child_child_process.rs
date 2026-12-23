use crate::child_process::ChildProcess;
use std::io;
use std::process::{Child, ExitStatus};

impl ChildProcess for Child {
    fn wait(&mut self) -> io::Result<ExitStatus> {
        Child::wait(self)
    }

    fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        Child::try_wait(self)
    }

    fn kill(&mut self) -> io::Result<()> {
        Child::kill(self)
    }
}
