use super::LineRange;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddedLines {
    pub path: PathBuf,
    pub lines: Vec<LineRange>,
}
