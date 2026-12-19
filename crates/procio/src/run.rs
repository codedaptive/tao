use crate::process_path_env::process_path_env;
use crate::run_with::run_with;
use crate::system_clock::SystemClock;
use crate::{Cmd, Output, ProcError};

pub fn run(cmd: &Cmd) -> Result<Output, ProcError> {
    run_with(cmd, &process_path_env(), &SystemClock::default())
}
