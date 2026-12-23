use crate::ripgrep::RipgrepMatch;
use rules::RelPath;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct LineRefsFiles {
    pub cited: Vec<RipgrepMatch>,
    pub counts: Vec<(RelPath, Option<u32>)>,
}
