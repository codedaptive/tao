// codechi:test zut
//! Unit tests for own_copy.rs: only an entry whose last part is exactly `Cargo.lock` is copied.

use crate::own_copy::own_copy;

#[test]
fn a_cargo_lock_entry_is_copied() {
    let cases =
        [("Cargo.lock", true), ("crates/a/Cargo.lock", true), ("Cargo.lock.bak", false), ("xCargo.lock", false), ("target", false)];
    for (entry, want) in cases {
        assert_eq!(own_copy(entry), want, "{entry}");
    }
}
