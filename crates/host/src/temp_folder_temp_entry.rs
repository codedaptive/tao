use crate::temp_entry::TempEntry;
use crate::temp_folder::TempFolder;
use std::fs;
use std::io;
use std::path::Path;

impl TempEntry for TempFolder {
    fn create(&self, path: &Path) -> io::Result<()> {
        fs::create_dir(path)
    }
}
