// codechi:test zut
use crate::must_remove::must_remove;
use std::io::{self, ErrorKind};

#[test]
fn must_remove_cases() {
    let mut failed = Vec::new();
    for (name, written, expected) in [
        ("success", Ok(()), false),
        ("write zero", Err(io::Error::from(ErrorKind::WriteZero)), true),
        ("other error", Err(io::Error::from(ErrorKind::Other)), true),
    ] {
        if must_remove(&written) != expected {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
