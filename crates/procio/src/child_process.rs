use std::io;
use std::process::ExitStatus;

pub(crate) trait ChildProcess {
    type Stdin: io::Write + Send + 'static;
    type Stdout: io::Read + Send + 'static;
    type Stderr: io::Read + Send + 'static;

    fn id(&self) -> u32;
    #[cfg(windows)]
    fn raw_handle(&self) -> usize;
    fn take_pipes(&mut self) -> Option<(Self::Stdin, Self::Stdout, Self::Stderr)>;
    fn wait(&mut self) -> io::Result<ExitStatus>;
    fn try_wait(&mut self) -> io::Result<Option<ExitStatus>>;
    fn kill(&mut self) -> io::Result<()>;
}
