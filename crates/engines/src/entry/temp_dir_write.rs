use super::TempDir;
use ports::{FileError, Files};

impl<'a> TempDir<'a> {
    pub fn write(files: &'a dyn Files, stem: &str, file: &str, text: &str) -> Result<TempDir<'a>, FileError> {
        let temp = Self {
            path: files.make_temp_dir(stem)?,
            files,
        };
        files.write_new_file(&temp.path, file, text.as_bytes(), None)?;
        Ok(temp)
    }
}
