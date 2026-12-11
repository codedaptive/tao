//! `ImportFailure`: why `write_import` stopped, every write it had made undone.

/// The rule file it wrote does not read back (`Problems`, as `RuleFile::read` gives them), or a write failed
/// (`Failed`, one line naming the file and why).
#[derive(Debug)]
pub(crate) enum ImportFailure {
    Problems(Vec<rules::Problem>),
    Failed(String),
}
