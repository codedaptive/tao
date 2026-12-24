// codechi:test zut
use crate::resume_outcome::resume_outcome;
use std::io;

#[test]
fn resume_outcome_cases() {
    let mut failed = Vec::new();
    for (previous, code, expected) in [
        (u32::MAX, 6, Err(Some(6))),
        (u32::MAX, 87, Err(Some(87))),
        (0, 6, Ok(())),
        (1, 6, Ok(())),
        (u32::MAX - 1, 6, Ok(())),
    ] {
        if resume_outcome(previous, || io::Error::from_raw_os_error(code)).map_err(|e| e.raw_os_error()) != expected {
            failed.push((previous, code));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
