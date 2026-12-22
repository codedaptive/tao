use crate::temp_entry::TempEntry;
use crate::temp_file::TempFile;
use crate::write_new::write_new;
use std::io;
use std::path::Path;

impl TempEntry for TempFile<'_> {
    fn create(&self, path: &Path) -> io::Result<()> {
        write_new(path, self.0, None)
    }
}
