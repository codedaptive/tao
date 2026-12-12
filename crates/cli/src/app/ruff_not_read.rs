#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RuffNotRead {
    pub completed: bool,
    pub unread: Vec<String>,
    pub passed: Vec<String>,
}
