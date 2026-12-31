use super::ripgrep_cmd;
use crate::entry::Entry;
use crate::host::Host;
use crate::parse_failed::parse_failed;
use crate::process_stop::process_stop;
use crate::types::{ParseError, Stop};
use crate::with_paths::with_paths;
use crate::worker_launch::worker_launch;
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
    let mut base = ripgrep_cmd(entry, pattern, ignore_case, &[], folder, host.ports);
    let launch = worker_launch(host, entry.engine, &mut base);
    let paths: Vec<_> = files.iter().map(|file| file.as_os_str().to_owned()).collect();
    path_batches(command_line_units(&base.program, &base.args), &paths).into_iter().map(|range| {
        let out = launch(&with_paths(&base, &paths[range])).map_err(process_stop)?;
        read(&out).map_err(|err| parse_failed(&out, err))
    }).collect()
}
