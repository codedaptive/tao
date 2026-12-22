use super::ProbeDir;

impl Drop for ProbeDir<'_> {
    fn drop(&mut self) {
        let _ = self.files.remove_temp_dir(&self.path);
    }
}
