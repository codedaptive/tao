use rules::RelPath;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct RipgrepLines {
    pub matched: Vec<(RelPath, u32, String)>,
    pub binary: Vec<RelPath>,
}
