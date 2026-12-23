#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepoCall {
    Top,
    ResolveRevision,
    CommitsBetween,
    CommitDetails,
    CommitSignature,
    FileBytesAtRevision,
    Changes,
    AddedLines,
    TrackedEntries,
    UntrackedEntries,
    IgnoredFolders,
    NestedRepositoryPins,
    MakeWorkingCopyAt,
    Init,
    ReadNoFollowAtRevision,
}
