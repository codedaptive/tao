// codechi:test zut
use super::revision_entry_kind::revision_entry_kind;
use ccvcslib::RevisionEntryKind as Git;
use ports::RevisionEntryKind;

#[test]
fn maps_revision_entry_kind() {
    for (input, expected) in [
        (Git::File, RevisionEntryKind::File),
        (Git::ExecutableFile, RevisionEntryKind::ExecutableFile),
        (Git::Link, RevisionEntryKind::Link),
        (Git::NestedRepository, RevisionEntryKind::NestedRepository),
    ] {
        assert_eq!(revision_entry_kind(input), Ok(expected));
    }
    assert!(matches!(revision_entry_kind(Git::Folder), Err(ports::RepoError::Failed { exit_status: None, .. })));
}
