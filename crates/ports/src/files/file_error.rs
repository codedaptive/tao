use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileError {
    NotFound,
    NotText,
    NotAFile,
    NotAFolder,
    Link,
    Outside,
    Exists,
    Changed,
    HardLinked,
    FolderUnreadable(PathBuf),
    Other(String),
}
