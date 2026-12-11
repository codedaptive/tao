use crate::host::Host;
use crate::Skipped;
use std::cell::Cell;

pub(crate) fn check_host<'a>(base: Option<&'a str>, raw_chars: &'a Cell<Option<usize>>, skipped: &'a Cell<Vec<Skipped>>) -> Host<'a> {
    Host { run: &procio::run, on_path: &on_path, raw_chars, skipped, base, only: &[] }
}

fn on_path(program: &str) -> bool {
    procio::which(program).is_some()
}
