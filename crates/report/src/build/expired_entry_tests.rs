// codechi:test rit
//! Unit tests for expired_entry.rs: an exception with `expires` gives its Expired with each field carried; one without
//! gives None.

use super::expired_entry;
use crate::Expired;
use rules::{Date, Exception, RelPath};

#[test]
fn an_exception_gives_its_expired_entry_only_with_expires() {
    let mut dated = Exception::new("no-unwrap", "src/lib.rs", "startup only", "lead, 2026-10-02");
    dated.what = Some("unwrap".into());
    dated.expires = Some(Date::new(2026, 10, 31).unwrap());
    let undated = Exception::new("no-print", "src/main.rs", "cli output", "lead, 2026-09-14");
    let rows = [
        (
            "with expires",
            dated,
            Some(Expired {
                rule: "no-unwrap".into(),
                path: RelPath::new("src/lib.rs"),
                what: Some("unwrap".into()),
                expires: "2026-10-31".into(),
                reason: "startup only".into(),
                approved: "lead, 2026-10-02".into(),
            }),
        ),
        ("without expires", undated, None),
    ];
    for (case, exception, expected) in rows {
        assert_eq!(expired_entry(&exception), expected, "{case}");
    }
}
