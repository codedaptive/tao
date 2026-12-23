use std::collections::BTreeMap;
use std::path::Path;

use crate::change_of::change_of;
use crate::types::Stop;
use rules::RelPath;

pub(crate) fn added_in_folder(
    folder: &Path,
    base: &str,
    keep: &dyn Fn(&RelPath) -> bool,
    ports: crate::EnginePorts<'_>,
) -> Result<BTreeMap<RelPath, u32>, Stop> {
    Ok(change_of(folder, base, keep, ports)?
        .into_iter()
        .filter_map(|(path, ranges)| Some((path, ranges.iter().map(|range| range.start).min()?)))
        .collect())
}
