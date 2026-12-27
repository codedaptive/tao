#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LookWhy {
    ReparsePoint,
    SymbolicLink,
    NotAFolder,
    NotAFile,
    ReachesNothing,
}
