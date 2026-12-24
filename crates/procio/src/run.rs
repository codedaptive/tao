use crate::process_path_env::process_path_env;
use crate::real::Real;
use crate::run_with::run_with;
use crate::{Cmd, Output, ProcError};
use ports::Clock;

pub fn run(cmd: &Cmd, clock: &impl Clock) -> Result<Output, ProcError> {
    run_with(cmd, &process_path_env(), clock, &Real, &Real)
}
