use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Home {
    Unset,
    NotAbsolute(PathBuf),
    Absolute(PathBuf),
}
