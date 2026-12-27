use crate::host::Host;
use crate::types::Uncertain;
use ports::{Cmd, Output, ProcError};
use std::cell::Cell;

pub(crate) fn rule_host<'a>(
    host: &Host<'a>,
    run: &'a dyn Fn(&Cmd) -> Result<Output, ProcError>,
    raw_chars: &'a Cell<Option<usize>>,
    uncertain: &'a Cell<Vec<Uncertain>>,
) -> Host<'a> {
    Host { ports: host.ports, run, on_path: host.on_path, raw_chars, skipped: host.skipped, uncertain, base: host.base, only: host.only, settings: host.settings }
}
