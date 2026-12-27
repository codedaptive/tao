#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Uncertain {
    pub rule: String,
    pub engine: rules::Engine,
    pub path: rules::RelPath,
    pub why: String,
}
