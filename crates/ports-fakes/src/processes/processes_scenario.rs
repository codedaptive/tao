#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessesScenario {
    pub program: String,
    pub exit_code: i32,
    pub plain_file: String,
}
