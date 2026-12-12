use rules::RelPath;
use std::path::Path;

pub(crate) struct ReadsAt<'a> {
    pub folder: &'a Path,
    pub top: &'a Path,
    pub files: &'a [RelPath],
    pub given: &'a [RelPath],
    pub read: &'a dyn Fn(&Path) -> Option<String>,
    pub env: &'a dyn Fn(&str) -> Option<String>,
}
