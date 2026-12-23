use super::{is_css_source, run_stylelint_with};
use crate::entry::Entry;
use crate::host::Host;
use crate::source_files::source_files;
use crate::types::{Hit, Stop};
use rules::Rule;
use std::path::Path;

pub(crate) fn run_stylelint(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    run_stylelint_with(&|folder: &Path| source_files(folder, is_css_source, host.ports), entry, rule, folder, host)
}
