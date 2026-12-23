use ports::{Cmd, Output, ProcError};
use std::collections::HashMap;
use std::path::PathBuf;

type Answer = Box<dyn Fn(&Cmd) -> Result<Output, ProcError>>;

#[derive(Default)]
pub struct FakeProcesses {
    pub(super) files: HashMap<PathBuf, Option<Answer>>,
    pub(super) unreadable: Vec<PathBuf>,
}
