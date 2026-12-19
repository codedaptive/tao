#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileError {
    NotFound,
    NotText,
    NotAFile,
    NotAFolder,
    Link,
    Outside,
    Exists,
    Other(String),
}
