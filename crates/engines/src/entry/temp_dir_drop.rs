use super::TempDir;

impl Drop for TempDir<'_> {
    fn drop(&mut self) {
        let _ = self.files.remove_temp_dir(&self.path);
    }
}
