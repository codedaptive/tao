#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LineRef {
    pub text: String,
    pub path: String,
    pub first: u64,
    pub last: Option<u64>,
}
