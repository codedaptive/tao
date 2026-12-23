use std::io;
use std::process::ExitStatus;

pub(crate) trait ChildProcess {
    fn wait(&mut self) -> io::Result<ExitStatus>;
    fn try_wait(&mut self) -> io::Result<Option<ExitStatus>>;
    fn kill(&mut self) -> io::Result<()>;
}
