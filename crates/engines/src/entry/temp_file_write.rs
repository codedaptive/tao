use super::TempFile;
use ports::{FileError, Files};

impl<'a> TempFile<'a> {
    pub fn write(files: &'a dyn Files, stem: &str, ext: &str, text: &str) -> Result<TempFile<'a>, FileError> {
        Ok(Self {
            path: files.make_temp_file(stem, ext, text.as_bytes())?,
            files,
        })
    }
}
