use crate::host::Host;
use procio::{Cmd, Output, ProcError};
use std::cell::Cell;

pub(crate) fn rule_host<'a>(
    host: &Host<'a>,
    run: &'a dyn Fn(&Cmd) -> Result<Output, ProcError>,
    raw_chars: &'a Cell<Option<usize>>,
) -> Host<'a> {
    Host { run, on_path: host.on_path, raw_chars, skipped: host.skipped, base: host.base, only: host.only }
}
