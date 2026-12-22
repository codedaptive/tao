use super::{ripgrep_batches, ripgrep_cmd, BUDGET};
use crate::entry::Entry;
use crate::host::Host;
use crate::parse_failed::parse_failed;
use crate::ran::ran;
use crate::types::{ParseError, Stop};
use procio::Output;
use std::path::{Path, PathBuf};

pub(crate) fn ripgrep_search<T>(
    entry: &Entry,
    pattern: &str,
    ignore_case: bool,
    files: &[PathBuf],
    folder: &Path,
    host: &Host,
    read: &dyn Fn(&Output) -> Result<T, ParseError>,
) -> Result<Vec<T>, Stop> {
    ripgrep_batches(files, BUDGET).into_iter().map(|batch| {
        let out = ran(&ripgrep_cmd(entry, pattern, ignore_case, batch, folder, host.ports), host)?;
        read(&out).map_err(|err| parse_failed(&out, err))
    }).collect()
}
