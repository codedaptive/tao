use super::FileError;
use std::fmt;

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotFound => "no such file or folder",
            Self::NotText => "not UTF-8 text",
            Self::NotAFile => "not a regular file",
            Self::NotAFolder => "not a folder",
            Self::Link => "a link, not followed",
            Self::Outside => "outside the folder",
            Self::Exists => "already exists",
            Self::Changed => "changed while it was opened",
            Self::HardLinked => "more than one hard link",
            Self::FolderUnreadable(folder) => return write!(f, "cannot open folder {}", folder.display()),
            Self::Other(message) => message,
        })
    }
}
