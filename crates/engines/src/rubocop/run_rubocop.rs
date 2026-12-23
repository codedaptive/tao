use super::run_rubocop_with;
use crate::entry::Entry;
use crate::host::Host;
use crate::types::{Hit, Stop};
use rules::Rule;
use std::path::Path;

pub(crate) fn run_rubocop(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    run_rubocop_with(&|path| host.ports.files.read_text(path).ok(), entry, rule, folder, host)
}
