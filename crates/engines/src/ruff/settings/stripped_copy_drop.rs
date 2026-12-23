use super::StrippedCopy;

impl Drop for StrippedCopy<'_> {
    fn drop(&mut self) {
        let _ = self.files.remove_temp_dir(&self.folder);
    }
}
