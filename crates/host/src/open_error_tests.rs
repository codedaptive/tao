// codechi:test zut
use crate::open_error::open_error;
use ports::FileError;
use std::io::Error;

#[test]
fn maps_no_follow_failures() {
    for (code, expected) in [
        (libc::ELOOP, FileError::Link),
        (libc::ENOTDIR, FileError::Link),
        (libc::ENOENT, FileError::NotFound),
    ] {
        assert_eq!(open_error(Error::from_raw_os_error(code)), expected, "{code}");
    }
}
