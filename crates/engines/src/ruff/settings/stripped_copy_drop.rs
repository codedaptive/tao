//! `Drop for StrippedCopy`: removes the copies and their folder. It has no unit test of its own:
//! ruff/integration/stripped_copy_write_tests.rs proves it, with real files.

use super::StrippedCopy;

impl Drop for StrippedCopy {
    /// Removes each copy this value created, then the folder, which is removed only when empty, so nothing else put
    /// there is lost. What is already gone, or cannot be removed, is left as it is: a drop cannot report.
    fn drop(&mut self) {
        for file in &self.files {
            let _ = std::fs::remove_file(file);
        }
        let _ = std::fs::remove_dir(&self.folder);
    }
}
