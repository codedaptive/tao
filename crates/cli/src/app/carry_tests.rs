// codechi:test zit
//! Tests for carry: apply the continuation to a read, or carry absence and refusal unchanged.

use super::carry::carry;
use crate::output::Seen;
use std::cell::Cell;

#[test]
fn carry_rows() {
    let rows = [
        ("read", Seen::Read(2), Seen::Read(20), true),
        ("missing", Seen::Missing, Seen::Missing, false),
        ("not read", Seen::NotRead("refused".to_string()), Seen::NotRead("refused".to_string()), false),
    ];
    for (name, seen, want, should_call) in rows {
        let called = Cell::new(false);
        let got = carry(seen, |n| {
            called.set(true);
            Seen::Read(n * 10)
        });
        assert_eq!(got, want, "{name}");
        assert_eq!(called.get(), should_call, "{name}: continuation called");
    }
}
