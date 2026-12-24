use super::FakeProcesses;
use ports::ProcError;
use std::path::PathBuf;

impl FakeProcesses {
    pub fn with_hang(self, path: impl Into<PathBuf>) -> Self {
        self.with_program(path, |cmd| match cmd.timeout {
            Some(after) => Err(ProcError::TimedOut { program: cmd.program.clone(), after }),
            None => panic!("a hang with no timeout never returns"),
        })
    }
}
