use rules::RelPath;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NamedMatch {
    pub path: RelPath,
    pub line: u32,
    pub name: String,
}
