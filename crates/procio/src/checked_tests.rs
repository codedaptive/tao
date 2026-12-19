// codechi:test zut
use crate::checked::checked;
use std::io;

#[test]
fn checked_cases() {
    let mut failed = Vec::new();
    for (name, value, ok) in [("zero", 0, false), ("one", 1, true), ("negative", -1, true), ("maximum", i32::MAX, true)] {
        let last_error = io::Error::last_os_error().raw_os_error();
        let result = checked(value);
        if result.is_ok() != ok || (!ok && result.err().and_then(|error| error.raw_os_error()) != last_error) {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
