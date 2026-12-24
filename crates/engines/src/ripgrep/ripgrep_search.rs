use super::ripgrep_cmd;
use crate::entry::Entry;
use crate::host::Host;
use crate::parse_failed::parse_failed;
use crate::ran::ran;
use crate::types::{ParseError, Stop};
use crate::{command_line_units, path_batches};
use ports::Output;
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
    let build = |batch: &[PathBuf]| ripgrep_cmd(entry, pattern, ignore_case, batch, folder, host.ports);
    let base = build(&[]);
    let paths: Vec<_> = files.iter().map(|file| file.as_os_str().to_owned()).collect();
    path_batches(command_line_units(&base.program, &base.args), &paths).into_iter().map(|range| {
        let out = ran(&build(&files[range]), host)?;
        read(&out).map_err(|err| parse_failed(&out, err))
    }).collect()
}
