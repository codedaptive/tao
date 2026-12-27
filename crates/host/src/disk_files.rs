use crate::create_temp::create_temp;
use crate::file_error::file_error;
use crate::file_info_of::file_info_of;
use crate::open_regular::open_regular;
use crate::temp_file::TempFile;
use crate::temp_folder::TempFolder;
use crate::unmarked::unmarked;
use crate::Disk;
use ports::{DirEntry, FileError, FileInfo, FileKind, Files};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

impl Files for Disk {
    fn read_text(&self, path: &Path) -> Result<String, FileError> {
        String::from_utf8(self.read_bytes(path)?).map_err(|_| FileError::NotText)
    }

    fn read_bytes(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        if self.read_info(path)?.kind != FileKind::File {
            return Err(FileError::NotAFile);
        }
        fs::read(unmarked(path)).map_err(file_error)
    }

    fn read_info(&self, path: &Path) -> Result<FileInfo, FileError> {
        let meta = unmarked(path).metadata().map_err(file_error)?;
        crate::require_folder_if_marked::require_folder_if_marked(path, meta.is_dir())?;
        Ok(file_info_of(&meta))
    }

    fn read_link_info(&self, path: &Path) -> Result<FileInfo, FileError> {
        if program_path::folder_marked(path) {
            return self.read_info(path);
        }
        Ok(file_info_of(&path.symlink_metadata().map_err(file_error)?))
    }

    fn read_head(&self, path: &Path, max: u64) -> Option<Vec<u8>> {
        if program_path::folder_marked(path) {
            return None;
        }
        let mut bytes = Vec::new();
        open_regular(path)?.take(max).read_to_end(&mut bytes).ok()?;
        Some(bytes)
    }

    fn read_no_follow(&self, folder: &Path, path: &Path) -> Result<Vec<u8>, FileError> {
        crate::read_no_follow_in::read_no_follow_in(folder, path, |p| self.read_info(p))
    }

    fn read_single_link(&self, folder: &Path, path: &Path) -> Result<Vec<u8>, FileError> {
        crate::single_link_bytes::single_link_bytes(crate::open_no_follow::open_no_follow(
            folder,
            path,
            |p| self.read_info(p),
        )?)
    }

    fn read_still_linked(&self, folder: &Path, path: &Path) -> Result<Vec<u8>, FileError> {
        crate::still_linked_bytes::still_linked_bytes(crate::open_no_follow::open_no_follow(
            folder,
            path,
            |p| self.read_info(p),
        )?)
    }

    fn list(&self, dir: &Path) -> Result<Vec<DirEntry>, FileError> {
        crate::list_entries::list_entries(self.resolve_dir(dir)?)
    }

    fn resolve_dir(&self, dir: &Path) -> Result<PathBuf, FileError> {
        let itself = if program_path::folder_marked(dir) { unmarked(dir) } else { dir.to_path_buf() };
        let path = itself.canonicalize().map_err(file_error)?;
        if !path.metadata().map_err(file_error)?.is_dir() {
            return Err(FileError::NotAFolder);
        }
        Ok(path)
    }

    fn resolve_file(&self, path: &Path) -> Result<PathBuf, FileError> {
        if self.read_info(path)?.kind != FileKind::File {
            return Err(FileError::NotAFile);
        }
        path.canonicalize().map_err(file_error)
    }

    fn make_dir(&self, dir: &Path) -> Result<(), FileError> {
        crate::make_dir_itself::make_dir_itself(dir, |p| self.read_info(p))
    }

    fn make_dir_all(&self, dir: &Path) -> Result<(), FileError> {
        crate::make_folders::make_folders(dir, |p| self.read_info(p))
    }

    fn make_link(&self, target: &Path, link: &Path) -> Result<(), FileError> {
        crate::link_to::link_to(target, link)
    }

    fn copy_file(&self, from: &Path, to: &Path) -> Result<(), FileError> {
        crate::copy_new::copy_new(from, to)
    }

    fn rename(&self, from: &Path, to: &Path) -> Result<(), FileError> {
        crate::rename_file::rename_file(from, to)
    }

    fn append(&self, path: &Path, bytes: &[u8]) -> Result<(), FileError> {
        crate::append_file::append_file(path, bytes, Path::symlink_metadata)
    }

    fn remove_entry(&self, path: &Path) -> Result<(), FileError> {
        crate::remove_entry_itself::remove_entry_itself(path)
    }

    fn make_temp_dir(&self, stem: &str) -> Result<PathBuf, FileError> {
        create_temp(stem, None, &TempFolder)
    }

    fn make_temp_file(&self, stem: &str, ext: &str, bytes: &[u8]) -> Result<PathBuf, FileError> {
        create_temp(stem, Some(ext), &TempFile(bytes))
    }

    fn write_new_file(&self, dir: &Path, name: &str, bytes: &[u8], mode: Option<u32>) -> Result<PathBuf, FileError> {
        crate::write_new_in::write_new_in(dir, name, bytes, mode)
    }

    fn remove_temp_dir(&self, dir: &Path) -> Result<(), FileError> {
        crate::remove_temp_dir_itself::remove_temp_dir_itself(dir)
    }

    fn remove_temp_file(&self, file: &Path) -> Result<(), FileError> {
        crate::remove_temp_file_itself::remove_temp_file_itself(file)
    }
}
