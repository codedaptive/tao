use ccvcslib::AddedLines;
use std::collections::BTreeMap;
use std::ops::Range;
use std::path::PathBuf;

pub(crate) fn ranges_by_path(added: Vec<AddedLines>) -> BTreeMap<PathBuf, Vec<Range<u32>>> {
    added
        .into_iter()
        .map(|file| (file.path, file.lines.into_iter().map(|run| run.start..run.end).collect()))
        .collect()
}
