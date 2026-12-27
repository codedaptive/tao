use crate::host::Host;
use crate::rule_host::rule_host;
use crate::types::{Hit, HitsFn, Stop, Uncertain};
use ports::{Cmd, Output, ProcError};
use rules::Rule;
use std::cell::Cell;
use std::path::Path;

pub(crate) type Flowed = (Result<Vec<Hit>, Stop>, Option<usize>, Vec<Uncertain>);

pub(crate) fn flowed(
    rule: &Rule,
    folder: Result<&Path, &Stop>,
    host: &Host,
    run: &dyn Fn(&Cmd) -> Result<Output, ProcError>,
    hits: &HitsFn<'_>,
) -> Flowed {
    let raw_chars = Cell::new(None);
    let uncertain = Cell::new(Vec::new());
    let got = hits(rule, folder, &rule_host(host, run, &raw_chars, &uncertain));
    (got, raw_chars.get(), uncertain.take())
}
