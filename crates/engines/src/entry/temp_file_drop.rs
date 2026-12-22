use super::TempFile;

impl Drop for TempFile<'_> {
    fn drop(&mut self) {
        let _ = self.files.remove_temp_file(&self.path);
    }
}
