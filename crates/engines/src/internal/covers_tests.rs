// codechi:test rit
//! Unit tests for covers.rs: an entry covers itself and what lies under it, compared by whole path parts.

use crate::covers::covers;
use rules::RelPath;

#[test]
fn an_entry_covers_itself_and_what_lies_under_it() {
    let cases = [
        ("src", "src", true),
        ("src", "src/a.rs", true),
        ("src", "src/a/b.rs", true),
        ("src", "srcx/a.rs", false),
        ("src/a.rs", "src", false),
    ];
    for (entry, path, want) in cases {
        assert_eq!(covers(&RelPath::new(entry), &RelPath::new(path)), want, "{entry} {path}");
    }
}
