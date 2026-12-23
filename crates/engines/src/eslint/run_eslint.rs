use super::run_eslint_with;
use crate::entry::Entry;
use crate::files_in_folder::files_in_folder;
use crate::host::Host;
use crate::types::{Hit, Stop};
use rules::Rule;
use std::path::Path;

pub(crate) fn run_eslint(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    run_eslint_with(&|dir| files_in_folder(dir, host.ports), entry, rule, folder, host)
}
