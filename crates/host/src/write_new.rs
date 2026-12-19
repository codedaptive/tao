use crate::must_remove::must_remove;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

pub(crate) fn write_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = File::create_new(path)?;
    let written = file.write_all(bytes);
    if must_remove(&written) {
        drop(file);
        let _ = fs::remove_file(path);
    }
    written
}
