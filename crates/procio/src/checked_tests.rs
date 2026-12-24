// codechi:test zut
use crate::checked::checked;
use std::io;

#[test]
fn checked_cases() {
    let mut failed = Vec::new();
    for (value, code, expected) in [
        (0, 5, Err(Some(5))),
        (0, 87, Err(Some(87))),
        (1, 5, Ok(())),
        (-1, 5, Ok(())),
        (i32::MAX, 5, Ok(())),
    ] {
        if checked(value, || io::Error::from_raw_os_error(code)).map_err(|e| e.raw_os_error()) != expected {
            failed.push((value, code));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
