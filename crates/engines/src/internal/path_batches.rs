use super::{arg_units, COMMAND_LINE_LIMIT};
use std::ffi::OsString;
use std::ops::Range;

pub(crate) fn path_batches(base: usize, paths: &[OsString]) -> Vec<Range<usize>> {
    let mut batches = Vec::new();
    let mut start = 0;
    let mut units = base;
    for (index, path) in paths.iter().enumerate() {
        let cost = 1 + arg_units(path);
        if index > start && units + cost >= COMMAND_LINE_LIMIT {
            batches.push(start..index);
            start = index;
            units = base;
        }
        units += cost;
    }
    if start < paths.len() {
        batches.push(start..paths.len());
    }
    batches
}
