//! `RuffNotRead`: the ruff settings files a check's ruff runs leave unread, and those they pass. Plain data with no
//! behaviour of its own, so it has no test file: `not_read_line`'s tests prove what is made of it.

/// What `cctao check`'s not-read line names (SPEC-engine-settings, "The settings file passed"), each path relative to
/// the repository's top.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RuffNotRead {
    /// The ruff settings files under the rule file's folder that no ruff run reads.
    pub unread: Vec<String>,
    /// The settings files the check's ruff runs pass by `--config`, each once, in first-use order.
    pub passed: Vec<String>,
}
