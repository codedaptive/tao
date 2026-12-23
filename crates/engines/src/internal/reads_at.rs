use rules::RelPath;
use std::path::Path;

pub(crate) struct ReadsAt<'a> {
    pub folder: &'a Path,
    pub top: &'a Path,
    pub files: &'a [RelPath],
    pub fs: &'a dyn ports::Files,
    pub env: &'a dyn Fn(&str) -> Option<String>,
}
