use super::{run_shellcheck_with, shell_files};
use crate::entry::Entry;
use crate::host::Host;
use crate::types::{Hit, Stop};
use rules::Rule;
use std::path::Path;

pub(crate) fn run_shellcheck(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    run_shellcheck_with(include_str!("shellcheck_codes.txt"), &|dir| shell_files(dir, host.ports), entry, rule, folder, host)
}
