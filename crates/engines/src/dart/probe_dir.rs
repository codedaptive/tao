use ports::{FileError, Files};
use std::path::PathBuf;

pub(crate) struct ProbeDir<'a> {
    pub(crate) path: PathBuf,
    pub(super) files: &'a dyn Files,
}

impl<'a> ProbeDir<'a> {
    pub(crate) fn new(written: &[(&str, String)], files: &'a dyn Files) -> Result<ProbeDir<'a>, FileError> {
        let dir = ProbeDir { path: files.make_temp_dir("dart-probe")?, files };
        for (name, text) in written {
            files.write_new_file(&dir.path, name, text.as_bytes(), None)?;
        }
        Ok(dir)
    }
}
