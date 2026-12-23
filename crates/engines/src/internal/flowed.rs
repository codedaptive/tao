use crate::host::Host;
use crate::rule_host::rule_host;
use crate::types::{Hit, HitsFn, Stop};
use ports::{Cmd, Output, ProcError};
use rules::Rule;
use std::cell::Cell;
use std::path::Path;

pub(crate) type Flowed = (Result<Vec<Hit>, Stop>, Option<usize>);

pub(crate) fn flowed(
    rule: &Rule,
    folder: Result<&Path, &Stop>,
    host: &Host,
    run: &dyn Fn(&Cmd) -> Result<Output, ProcError>,
    hits: &HitsFn<'_>,
) -> Flowed {
    let raw_chars = Cell::new(None);
    let got = hits(rule, folder, &rule_host(host, run, &raw_chars));
    (got, raw_chars.get())
}
