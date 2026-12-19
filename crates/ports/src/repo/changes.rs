use super::ChangedPath;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changes {
    pub paths: Vec<ChangedPath>,
    pub patch: Option<String>,
}
