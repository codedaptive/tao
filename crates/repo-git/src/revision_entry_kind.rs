use ccvcslib::RevisionEntryKind as Git;
use ports::RevisionEntryKind;

pub(super) fn revision_entry_kind(value: Git) -> Result<RevisionEntryKind, ports::RepoError> {
    Ok(match value {
        Git::File => RevisionEntryKind::File,
        Git::ExecutableFile => RevisionEntryKind::ExecutableFile,
        Git::Link => RevisionEntryKind::Link,
        Git::NestedRepository => RevisionEntryKind::NestedRepository,
        Git::Folder => return Err(ports::RepoError::Failed {
            message: "unexpected folder in tracked entries".into(),
            exit_status: None,
        }),
    })
}
