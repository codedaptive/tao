use ports::FileError;

pub(super) fn file_error_why(error: &FileError) -> String {
    match error {
        FileError::NotFound => "is not there".into(),
        FileError::NotText => "is not text".into(),
        FileError::NotAFile => "is not a file".into(),
        FileError::NotAFolder => "is not a folder".into(),
        FileError::Link => "is a symbolic link".into(),
        FileError::Outside => "is outside the folder".into(),
        FileError::Exists => "already exists".into(),
        FileError::Changed => "changed while read".into(),
        FileError::HardLinked => "is hard linked".into(),
        FileError::FolderUnreadable(p) => format!("cannot read {}", p.display()),
        FileError::Other(s) => s.clone(),
    }
}
