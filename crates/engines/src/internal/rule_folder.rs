use rules::RuleFile;
use ports::{FileError, Files};
use std::path::{Path, PathBuf};

pub(crate) fn rule_folder(file: &RuleFile, repo: &Path, files: &dyn Files) -> Result<PathBuf, FileError> {
    files.resolve_dir(&repo.join(&file.folder))
}
