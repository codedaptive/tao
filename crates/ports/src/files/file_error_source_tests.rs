// codechi:test zut
use super::FileError::*;

#[test]
fn file_error_has_no_source() {
    for error in [
        NotFound,
        NotText,
        NotAFile,
        NotAFolder,
        Link,
        Outside,
        Exists,
        Changed,
        HardLinked,
        FolderUnreadable("/locked".into()),
        Other("disk error".into()),
    ] {
        assert!(std::error::Error::source(&error).is_none(), "{error:?}");
    }
}
