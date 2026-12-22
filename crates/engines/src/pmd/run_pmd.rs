use super::{java_files, run_pmd_with};
use crate::entry::Entry;
use crate::host::Host;
use crate::types::{Hit, Stop};
use rules::Rule;
use std::path::Path;

pub(crate) fn run_pmd(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    run_pmd_with(&|dir| java_files(dir, host.ports), entry, rule, folder, host)
}
