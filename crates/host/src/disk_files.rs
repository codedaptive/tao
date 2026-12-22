use crate::checked_path::checked_path;
use crate::create_temp::create_temp;
use crate::file_error::file_error;
use crate::is_plain_name::is_plain_name;
use crate::open_in_folder::open_in_folder;
use crate::open_regular::open_regular;
use crate::temp_file::TempFile;
use crate::temp_folder::TempFolder;
use crate::write_new::write_new;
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
        fs::read(path).map_err(file_error)
    }

    fn read_info(&self, path: &Path) -> Result<FileInfo, FileError> {
        Ok(crate::file_info_of::file_info_of(&path.metadata().map_err(file_error)?))
    }

    fn read_link_info(&self, path: &Path) -> Result<FileInfo, FileError> {
        Ok(crate::file_info_of::file_info_of(&path.symlink_metadata().map_err(file_error)?))
    }

    fn read_head(&self, path: &Path, max: u64) -> Option<Vec<u8>> {
        let mut bytes = Vec::new();
        open_regular(path)?.take(max).read_to_end(&mut bytes).ok()?;
        Some(bytes)
    }

    fn read_no_follow(&self, folder: &Path, path: &Path) -> Result<Vec<u8>, FileError> {
        checked_path(folder, path)?;
        if program_path::folder_marked(path) {
            self.read_info(path)?;
        }
        let mut file = open_in_folder(folder, path)?;
        if !file.metadata().map_err(file_error)?.is_file() {
            return Err(FileError::NotAFile);
        }
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).map_err(file_error)?;
        Ok(bytes)
    }

    fn list(&self, dir: &Path) -> Result<Vec<DirEntry>, FileError> {
        let mut entries = Vec::new();
        for entry in fs::read_dir(self.resolve_dir(dir)?).map_err(file_error)? {
            let entry = entry.map_err(file_error)?;
            let kind = crate::file_kind_of::file_kind_of(entry.file_type().map_err(file_error)?);
            entries.push(DirEntry { name: entry.file_name(), kind });
        }
        entries.sort_unstable_by(|a, b| a.name.cmp(&b.name));
        Ok(entries)
    }

    fn resolve_dir(&self, dir: &Path) -> Result<PathBuf, FileError> {
        let path = dir.canonicalize().map_err(file_error)?;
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
        match fs::create_dir(dir).map_err(file_error) {
            Err(FileError::NotFound) if dir.parent().is_some_and(Path::is_file) => Err(FileError::NotAFolder),
            result => result,
        }
    }

    fn make_dir_all(&self, dir: &Path) -> Result<(), FileError> {
        crate::make_folders::make_folders(dir)
    }

    fn make_link(&self, target: &Path, link: &Path) -> Result<(), FileError> {
        crate::link_to::link_to(target, link)
    }

    fn copy_file(&self, from: &Path, to: &Path) -> Result<(), FileError> {
        crate::copy_new::copy_new(from, to)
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

    fn write_new_file(&self, dir: &Path, name: &str, bytes: &[u8]) -> Result<PathBuf, FileError> {
        if !is_plain_name(name) {
            return Err(FileError::Outside);
        }
        if !dir.metadata().map_err(file_error)?.is_dir() {
            return Err(FileError::NotAFolder);
        }
        let path = dir.join(name);
        write_new(&path, bytes).map_err(file_error)?;
        Ok(path)
    }

    fn remove_temp_dir(&self, dir: &Path) -> Result<(), FileError> {
        if !dir.symlink_metadata().map_err(file_error)?.is_dir() {
            return Err(FileError::NotAFolder);
        }
        fs::remove_dir_all(dir).map_err(file_error)
    }

    fn remove_temp_file(&self, file: &Path) -> Result<(), FileError> {
        if !file.symlink_metadata().map_err(file_error)?.is_file() {
            return Err(FileError::NotAFile);
        }
        fs::remove_file(file).map_err(file_error)
    }
}
