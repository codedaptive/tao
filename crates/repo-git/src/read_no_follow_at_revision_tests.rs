// codechi:test zut
use crate::read_no_follow_at_revision::read_no_follow_at_revision;
use ccvcslib::{Revision, RevisionEntryKind::*, TreeEntry, VcsError};
use ports::RepoError;

#[test]
fn read_no_follow_at_revision_reads_only_file_blobs() {
    let id = "0123456789abcdef0123456789abcdef01234567";
    let entry = |kind| Ok(Some(TreeEntry { id: Revision(id.into()), kind }));
    let blobs = || Ok(vec![vec![0, 255], vec![1]]);
    for (input, contents, fallback, expected, calls, expected_id, fallback_calls) in [
        (entry(File), blobs(), Ok(None), Ok(Some(vec![0, 255])), 1, Some(id), 0),
        (entry(ExecutableFile), blobs(), Ok(None), Ok(Some(vec![0, 255])), 1, Some(id), 0),
        (entry(Link), blobs(), Ok(None), Ok(None), 0, None, 0),
        (entry(Folder), blobs(), Ok(None), Ok(None), 0, None, 0),
        (entry(NestedRepository), blobs(), Ok(None), Ok(None), 0, None, 0),
        (Ok(None), blobs(), Ok(None), Ok(None), 0, None, 0),
        (Err(VcsError::Unavailable), blobs(), Err(VcsError::Unavailable), Err(RepoError::Unavailable), 0, None, 1),
        (Err(VcsError::Unavailable), blobs(), Ok(Some(vec![1])), Ok(None), 0, None, 1),
        (Err(VcsError::Unavailable), blobs(), Ok(None), Ok(None), 0, None, 1),
        (entry(File), Err(VcsError::Unavailable), Ok(None), Err(RepoError::Unavailable), 1, Some(id), 0),
    ] {
        let mut requested = Vec::new();
        let mut fallbacks = 0;
        let result = read_no_follow_at_revision(
            input.clone(),
            |blob| {
                requested.push(blob.0);
                contents
            },
            || {
                fallbacks += 1;
                fallback
            },
        );
        assert_eq!(result, expected, "{input:?}");
        assert_eq!(requested.len(), calls, "{input:?}");
        assert_eq!(requested.first().map(String::as_str), expected_id, "{input:?}");
        assert_eq!(fallbacks, fallback_calls, "{input:?}");
    }
}
