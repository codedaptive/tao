//! `ImportFailure`: why `write_import` stopped, every write it had made undone.

#[derive(Debug)]
pub(crate) enum ImportFailure {
    Problems(Vec<rules::Problem>),
    Failed(String),
}
