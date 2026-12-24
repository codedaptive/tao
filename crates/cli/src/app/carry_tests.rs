// codechi:test zut
//! ZUT for carry: apply the continuation to a read, or carry absence and refusal unchanged.

use super::carry::carry;
use crate::output::Seen;
use std::cell::Cell;

#[test]
fn carry_rows() {
    let rows = [
        ("read", Seen::Read(2), Seen::Read(20), 1),
        ("missing", Seen::Missing, Seen::Missing, 0),
        ("not read", Seen::NotRead("refused".to_string()), Seen::NotRead("refused".to_string()), 0),
    ];
    for (name, seen, want, expected_calls) in rows {
        let calls = Cell::new(0_u32);
        let got = carry(seen, |n| {
            calls.set(calls.get() + 1);
            Seen::Read(n * 10)
        });
        assert_eq!(calls.get(), expected_calls, "{name}: continuation calls");
        assert_eq!(got, want, "{name}");
    }
}
