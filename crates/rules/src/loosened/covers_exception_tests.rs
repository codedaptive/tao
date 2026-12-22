// codechi:test zit
//! Unit tests for covers_exception.rs, on exceptions built here: an earlier exception with no `what`, the same `what`, a
//! different `what`, a different rule and a different path.

use super::covers_exception::covers_exception;
use crate::Exception;

fn exception(rule: &str, path: &str, what: Option<&str>) -> Exception {
    Exception { what: what.map(String::from), ..Exception::new(rule, path, "legacy", "bob") }
}

#[test]
fn earlier_covers_later_only_on_same_rule_path_and_what() {
    let cases = [
        ("earlier what None", exception("r1", "src/a.py", None), exception("r1", "src/a.py", Some("eval")), true),
        ("what equal", exception("r1", "src/a.py", Some("eval")), exception("r1", "src/a.py", Some("eval")), true),
        ("what differs", exception("r1", "src/a.py", Some("eval")), exception("r1", "src/a.py", Some("exec")), false),
        ("rule mismatch", exception("r1", "src/a.py", None), exception("r2", "src/a.py", None), false),
        ("path mismatch", exception("r1", "src/a.py", None), exception("r1", "src/b.py", None), false),
    ];
    for (case, earlier, later, expected) in cases {
        assert_eq!(covers_exception(&earlier, &later), expected, "{case}");
    }
}
