use super::fake_files_create::create;
use super::{FakeFiles, FilesOp, ScenarioEntry};
use ports::{DirEntry, FileError, FileInfo, Files};
use std::path::{Path, PathBuf};

impl Files for FakeFiles {
    fn read_text(&self, path: &Path) -> Result<String, FileError> {
        self.run(FilesOp::ReadText, || {
            String::from_utf8(self.read_bytes(path)?).map_err(|_| FileError::NotText)
        })
    }

    fn read_bytes(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        self.run(FilesOp::ReadBytes, || self.bytes_at(&self.walk(path, true)?))
    }

    fn read_info(&self, path: &Path) -> Result<FileInfo, FileError> {
        self.run(FilesOp::ReadInfo, || self.info(path, true))
    }

    fn read_link_info(&self, path: &Path) -> Result<FileInfo, FileError> {
        self.run(FilesOp::ReadLinkInfo, || self.info(path, false))
    }

    fn resolve_file(&self, path: &Path) -> Result<PathBuf, FileError> {
        self.run(FilesOp::ResolveFile, || self.file_path(path))
    }

    fn make_dir(&self, dir: &Path) -> Result<(), FileError> {
        self.run(FilesOp::MakeDir, || self.make_dir_in(dir))
    }

    fn make_dir_all(&self, dir: &Path) -> Result<(), FileError> {
        self.run(FilesOp::MakeDirAll, || {
            if program_path::dot_marked(dir) {
                return self.resolve_dir(dir).map(|_| ());
            }
            self.make_parents(dir)
        })
    }

    fn make_link(&self, target: &Path, link: &Path) -> Result<(), FileError> {
        self.run(FilesOp::MakeLink, || self.link(target, link))
    }

    fn copy_file(&self, from: &Path, to: &Path) -> Result<(), FileError> {
        self.run(FilesOp::CopyFile, || self.copy(from, to))
    }

    fn remove_entry(&self, path: &Path) -> Result<(), FileError> {
        self.run(FilesOp::RemoveEntry, || self.remove_one(path))
    }

    fn read_head(&self, path: &Path, max: u64) -> Option<Vec<u8>> {
        self.run(FilesOp::ReadHead, || Ok(self.read_head_in(path, max))).ok().flatten()
    }

    fn read_no_follow(&self, folder: &Path, path: &Path) -> Result<Vec<u8>, FileError> {
        self.run(FilesOp::ReadNoFollow, || self.read_no_follow_in(folder, path))
    }

    fn read_single_link(&self, folder: &Path, path: &Path) -> Result<Vec<u8>, FileError> {
        self.run(FilesOp::ReadSingleLink, || self.read_single_link_in(folder, path))
    }

    fn read_still_linked(&self, folder: &Path, path: &Path) -> Result<Vec<u8>, FileError> {
        self.run(FilesOp::ReadStillLinked, || self.read_still_linked_in(folder, path))
    }

    fn list(&self, dir: &Path) -> Result<Vec<DirEntry>, FileError> {
        self.run(FilesOp::List, || self.list_in(dir))
    }

    fn resolve_dir(&self, dir: &Path) -> Result<PathBuf, FileError> {
        self.run(FilesOp::ResolveDir, || {
            let path = self.walk(dir, true)?;
            match self.tree.borrow().get(&path) {
                Some(ScenarioEntry::Folder) => Ok(path),
                Some(_) => Err(FileError::NotAFolder),
                None => Err(FileError::NotFound),
            }
        })
    }

    fn make_temp_dir(&self, stem: &str) -> Result<PathBuf, FileError> {
        self.run(FilesOp::MakeTempDir, || create(self, stem, "", ScenarioEntry::Folder))
    }

    fn make_temp_file(&self, stem: &str, ext: &str, bytes: &[u8]) -> Result<PathBuf, FileError> {
        self.run(FilesOp::MakeTempFile, || {
            create(self, stem, &format!(".{ext}"), ScenarioEntry::File(bytes.to_vec()))
        })
    }

    fn write_new_file(&self, dir: &Path, name: &str, bytes: &[u8], mode: Option<u32>) -> Result<PathBuf, FileError> {
        self.run(FilesOp::WriteNewFile, || self.write_new_in(dir, name, bytes, mode))
    }

    fn remove_temp_dir(&self, dir: &Path) -> Result<(), FileError> {
        self.run(FilesOp::RemoveTempDir, || self.remove_temp_dir_in(dir))
    }

    fn remove_temp_file(&self, file: &Path) -> Result<(), FileError> {
        self.run(FilesOp::RemoveTempFile, || self.remove_temp_file_in(file))
    }

    fn rename(&self, from: &Path, to: &Path) -> Result<(), FileError> {
        self.run(FilesOp::Rename, || self.rename_in(from, to))
    }

    fn append(&self, path: &Path, bytes: &[u8]) -> Result<(), FileError> {
        self.run(FilesOp::Append, || self.append_in(path, bytes))
    }
}
