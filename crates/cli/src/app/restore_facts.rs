#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RestoreFacts {
    pub(crate) old_there: bool,
    pub(crate) settings_there: bool,
    pub(crate) ruff_files_there: Vec<String>,
    pub(crate) between_files: Vec<String>,
    pub(crate) pyproject_not_file: Option<String>,
    pub(crate) pyproject: Result<Option<String>, String>,
}
