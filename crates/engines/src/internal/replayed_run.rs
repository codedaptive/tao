use crate::proc_error_copy::proc_error_copy;
use ports::{Cmd, Output, ProcError};
use std::cell::RefCell;

pub(crate) type Seen = RefCell<Vec<(Cmd, Result<Output, ProcError>)>>;

pub(crate) fn replayed_run(
    seen: &Seen,
    key: &Cmd,
    cmd: &Cmd,
    run: &dyn Fn(&Cmd) -> Result<Output, ProcError>,
) -> Result<Output, ProcError> {
    if let Some((_, got)) = seen.borrow().iter().find(|(stored, _)| stored == key) {
        return copied(got);
    }
    let got = run(cmd);
    let copy = copied(&got);
    seen.borrow_mut().push((key.clone(), got));
    copy
}

fn copied(got: &Result<Output, ProcError>) -> Result<Output, ProcError> {
    got.as_ref().map(Output::clone).map_err(proc_error_copy)
}
