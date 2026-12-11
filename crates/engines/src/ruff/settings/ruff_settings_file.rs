//! `ruff_settings_file`: the ruff settings file ruff uses for a folder, read from the disk.

use super::ruff_settings_file_in;
use std::path::{Path, PathBuf};

/// The settings file ruff uses for `folder`, looking no higher than `top`, the absolute repository top, as
/// `ruff_settings_file_in` finds it with the disk as the reader: a file that does not exist or does not read is not
/// there. The one discovery of the engines crate, public so a caller outside it names the same file as the runs do.
pub fn ruff_settings_file(folder: &Path, top: &Path) -> Option<PathBuf> {
    ruff_settings_file_in(folder, top, &|path: &Path| std::fs::read_to_string(path).ok())
}
