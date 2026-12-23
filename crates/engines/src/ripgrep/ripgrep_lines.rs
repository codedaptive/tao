use super::RipgrepMatch;
use rules::RelPath;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct RipgrepLines {
    pub matched: Vec<RipgrepMatch>,
    pub binary: Vec<RelPath>,
}
