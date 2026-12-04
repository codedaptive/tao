use crate::types::{Hit, Stop};

pub(super) struct Row {
    pub(super) name: &'static str,
    pub(super) rule: &'static str,
    pub(super) dot_rubocop: Option<&'static str>,
    /// An exit code, stdout and stderr, for the check run, the --debug probe, the stock probe and the target list.
    pub(super) answers: [(i32, &'static [u8], &'static [u8]); 4],
    pub(super) want: Result<Vec<Hit>, Stop>,
    pub(super) commands: Vec<Vec<String>>,
    pub(super) chars: Option<usize>,
}
