#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ResolveEntry {
    pub number: usize,
    pub call: String,
    pub to: Vec<String>,
}
