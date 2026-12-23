// codechi:test zut
use crate::found;
use std::io::{Error, ErrorKind::{NotADirectory, NotFound, Other, PermissionDenied}};

#[test]
fn only_absence_errors_mean_not_found() {
    for (read, expected) in [
        (Ok(()), Ok(true)),
        (Err(NotFound), Ok(false)),
        (Err(NotADirectory), Ok(false)),
        (Err(PermissionDenied), Err(PermissionDenied)),
        (Err(Other), Err(Other)),
    ] {
        assert_eq!(found(read.map_err(Error::from)).map_err(|e| e.kind()), expected, "read={read:?}");
    }
}
