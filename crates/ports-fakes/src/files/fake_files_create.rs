use super::{FakeFiles, ScenarioEntry};
use ports::FileError;
use std::collections::btree_map::Entry;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

pub(super) fn create(
    files: &FakeFiles,
    stem: &str,
    suffix: &str,
    entry: ScenarioEntry,
) -> Result<PathBuf, FileError> {
    loop {
        let id = files.counter.get();
        let name = format!("cctao-{stem}-{id}{suffix}");
        if Path::new(&name).file_name() != Some(OsStr::new(&name)) {
            return Err(FileError::Outside);
        }
        files.counter.set(id + 1);
        let path = files.temp.join(name);
        if let Entry::Vacant(slot) = files.tree.borrow_mut().entry(path.clone()) {
            slot.insert(entry);
            return Ok(path);
        }
    }
}
