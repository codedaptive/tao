use super::{DirEntry, FileError, FileInfo};
use std::path::{Path, PathBuf};

pub trait Files {
    fn read_text(&self, path: &Path) -> Result<String, FileError>;
    fn read_head(&self, path: &Path, max: u64) -> Option<Vec<u8>>;
    fn read_no_follow(&self, folder: &Path, path: &Path) -> Result<Vec<u8>, FileError>;
    fn read_single_link(&self, folder: &Path, path: &Path) -> Result<Vec<u8>, FileError>;
    fn read_still_linked(&self, folder: &Path, path: &Path) -> Result<Vec<u8>, FileError>;
    fn list(&self, dir: &Path) -> Result<Vec<DirEntry>, FileError>;
    fn resolve_dir(&self, dir: &Path) -> Result<PathBuf, FileError>;
    fn make_temp_dir(&self, stem: &str) -> Result<PathBuf, FileError>;
    fn make_temp_file(&self, stem: &str, ext: &str, bytes: &[u8]) -> Result<PathBuf, FileError>;
    fn write_new_file(&self, dir: &Path, name: &str, bytes: &[u8], mode: Option<u32>) -> Result<PathBuf, FileError>;
    fn remove_temp_dir(&self, dir: &Path) -> Result<(), FileError>;
    fn remove_temp_file(&self, file: &Path) -> Result<(), FileError>;
    fn read_bytes(&self, path: &Path) -> Result<Vec<u8>, FileError>;
    fn read_info(&self, path: &Path) -> Result<FileInfo, FileError>;
    fn read_link_info(&self, path: &Path) -> Result<FileInfo, FileError>;
    fn resolve_file(&self, path: &Path) -> Result<PathBuf, FileError>;
    fn make_dir(&self, dir: &Path) -> Result<(), FileError>;
    fn make_dir_all(&self, dir: &Path) -> Result<(), FileError>;
    fn make_link(&self, target: &Path, link: &Path) -> Result<(), FileError>;
    fn copy_file(&self, from: &Path, to: &Path) -> Result<(), FileError>;
    fn remove_entry(&self, path: &Path) -> Result<(), FileError>;
    fn rename(&self, from: &Path, to: &Path) -> Result<(), FileError>;
    fn append(&self, path: &Path, bytes: &[u8]) -> Result<(), FileError>;
}
