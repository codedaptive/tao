use std::fs;
use std::path::PathBuf;

pub(crate) struct Fixture(pub(crate) PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
