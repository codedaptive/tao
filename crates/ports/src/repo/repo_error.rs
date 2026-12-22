#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepoError {
    NotAWorkingCopy,
    Unavailable,
    Stopped { message: String },
    Failed { message: String, exit_status: Option<i32> },
}
