use super::ScratchDir;

impl Drop for ScratchDir<'_> {
    fn drop(&mut self) {
        let _ = self.files.remove_temp_dir(&self.path);
    }
}
