use super::FakeFiles;
use ports::FileError;

impl FakeFiles {
    pub(super) fn permission_denied() -> FileError {
        FileError::Other("permission denied".into())
    }
}
