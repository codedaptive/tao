use super::FakeProcesses;
use ports::{Cmd, Output, ProcError};
use std::path::PathBuf;

impl FakeProcesses {
    pub fn with_program(
        mut self,
        path: impl Into<PathBuf>,
        answer: impl Fn(&Cmd) -> Result<Output, ProcError> + 'static,
    ) -> Self {
        self.files.insert(path.into(), Some(Box::new(answer)));
        self
    }
}
