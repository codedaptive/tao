use super::{is_markdown_source, run_markdownlint_with};
use crate::entry::Entry;
use crate::host::Host;
use crate::source_files::source_files;
use crate::types::{Hit, Stop};
use ports::FileKind;
use rules::Rule;
use std::path::Path;

pub(crate) fn run_markdownlint(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    run_markdownlint_with(
        &|folder: &Path| source_files(folder, is_markdown_source, host.ports),
        &|path: &Path| host.ports.files.read_info(path).is_ok_and(|info| info.kind == FileKind::File),
        &|path: &Path| host.ports.files.read_text(path),
        entry,
        rule,
        folder,
        host,
    )
}
