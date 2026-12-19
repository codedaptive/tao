use super::{DirEntry, FileError};
use std::path::{Path, PathBuf};

pub trait Files {
    fn read_text(&self, path: &Path) -> Result<String, FileError>;
    fn read_head(&self, path: &Path, max: u64) -> Option<Vec<u8>>;
    fn read_no_follow(&self, folder: &Path, path: &Path) -> Result<Vec<u8>, FileError>;
    fn list(&self, dir: &Path) -> Result<Vec<DirEntry>, FileError>;
    fn resolve_dir(&self, dir: &Path) -> Result<PathBuf, FileError>;
    fn make_temp_dir(&self, stem: &str) -> Result<PathBuf, FileError>;
    fn make_temp_file(&self, stem: &str, ext: &str, bytes: &[u8]) -> Result<PathBuf, FileError>;
    fn write_new_file(&self, dir: &Path, name: &str, bytes: &[u8]) -> Result<PathBuf, FileError>;
    fn remove_temp_dir(&self, dir: &Path) -> Result<(), FileError>;
    fn remove_temp_file(&self, file: &Path) -> Result<(), FileError>;
}
