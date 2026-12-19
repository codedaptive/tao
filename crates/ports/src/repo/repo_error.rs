#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepoError {
    NotAWorkingCopy,
    Unavailable,
    Failed { message: String, exit_status: Option<i32> },
}
