use rules::RelPath;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct LineRefsFiles {
    pub cited: Vec<(RelPath, String)>,
    pub counts: Vec<(RelPath, u32)>,
}
