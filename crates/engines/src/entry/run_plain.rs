use super::{run_plain_with, Entry, Plain};
use crate::host::Host;
use crate::types::{Hit, Stop};
use crate::with_paths::with_paths;
use rules::Rule;
use std::path::Path;

pub(crate) fn run_plain(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    run_plain_with(entry, rule, folder, host, &Plain { paths: None, place: &|_, cmd, batch| with_paths(cmd, batch) })
}
