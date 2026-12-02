//! `flowed`: one rule's flow of a shared group, through a host of its own, with the characters its check run counted.

use crate::host::Host;
use crate::rule_host::rule_host;
use crate::types::{Hit, HitsFn, Stop};
use procio::{Cmd, Output, ProcError};
use rules::Rule;
use std::cell::Cell;
use std::path::Path;

/// One rule's flow: what `hits` gave, and the characters its check run counted (`check_run`), if it read one.
pub(crate) type Flowed = (Result<Vec<Hit>, Stop>, Option<usize>);

/// `hits` for `rule` through a host of its own (`rule_host` of the check's `host`, with `run`), with a fresh count.
pub(crate) fn flowed(
    rule: &Rule,
    folder: Result<&Path, &Stop>,
    host: &Host,
    run: &dyn Fn(&Cmd) -> Result<Output, ProcError>,
    hits: &HitsFn,
) -> Flowed {
    let raw_chars = Cell::new(None);
    let got = hits(rule, folder, &rule_host(host, run, &raw_chars));
    (got, raw_chars.get())
}
