use rules::RelPath;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RipgrepMatch {
    pub path: RelPath,
    pub line: u32,
    pub text: String,
    pub submatches: Vec<String>,
}
