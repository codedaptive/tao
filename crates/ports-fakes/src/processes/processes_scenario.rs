#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessesScenario {
    pub program: String,
    pub hang: String,
    #[cfg(unix)]
    pub killed: String,
    pub to_stderr: String,
    #[cfg(windows)]
    pub extension: String,
    #[cfg(windows)]
    pub exe_only: String,
    pub exit_code: i32,
    pub plain_file: String,
    pub locked_folder: String,
}
