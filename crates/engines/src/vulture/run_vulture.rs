use super::{ignored_python, run_vulture_with};
use crate::entry::Entry;
use crate::host::Host;
use crate::types::{Hit, Stop};
use rules::Rule;
use std::path::Path;

pub(crate) fn run_vulture(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    run_vulture_with(&|dir| ignored_python(dir, host.ports), entry, rule, folder, host)
}
