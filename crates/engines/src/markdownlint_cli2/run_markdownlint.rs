use super::{is_markdown_source, run_markdownlint_with};
use crate::entry::Entry;
use crate::host::Host;
use crate::source_files::source_files;
use crate::types::{Hit, Stop};
use rules::Rule;
use std::path::Path;

pub(crate) fn run_markdownlint(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    run_markdownlint_with(
        &|folder: &Path| source_files(folder, is_markdown_source, host.ports),
        &|path: &Path| path.is_file(),
        &|path: &Path| std::fs::read_to_string(path),
        entry,
        rule,
        folder,
        host,
    )
}
