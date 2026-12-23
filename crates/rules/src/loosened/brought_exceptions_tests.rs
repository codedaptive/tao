// codechi:test zut

use super::{Loosening, LooseningKind, brought_exceptions};
use crate::{Date, Exception, RuleFile};
use std::path::PathBuf;

fn exception(path: &str, approved: &str, expires: Option<Date>) -> Exception {
    Exception { expires, ..Exception::new("r1", path, "legacy", approved) }
}

fn file(exceptions: Vec<Exception>) -> RuleFile {
    let mut file = RuleFile::new(PathBuf::from("."));
    file.exceptions = exceptions;
    file
}

fn found(kind: LooseningKind, before: Option<&str>, after: &str) -> Loosening {
    Loosening { kind, about: "r1".to_string(), before: before.map(String::from), after: Some(after.to_string()) }
}

#[test]
fn added_or_later_exceptions_are_brought() {
    let jan = Date::new(2027, 1, 1);
    let jun = Date::new(2027, 6, 1);
    let held = exception("src/a.py", "Ana <ana@example.com>", jan);
    let ana = "Ana <ana@example.com>";
    let filtered = Exception { what: Some("eval".into()), ..held.clone() };
    let undated = exception("src/a.py", ana, None);
    let added = || found(LooseningKind::ExceptionAdded, None, "src/a.py");
    let rows = [
        (
            "file order",
            vec![held.clone()],
            vec![exception("src/z.py", ana, jan), exception("src/a.py", ana, jun)],
            vec![
                (0, found(LooseningKind::ExceptionAdded, None, "src/z.py")),
                (1, found(LooseningKind::ExpiryLater, Some("2027-01-01"), "2027-06-01")),
            ],
        ),
        (
            "different rule",
            vec![Exception { rule: "r2".into(), ..held.clone() }],
            vec![held.clone()],
            vec![(0, added())],
        ),
        ("filter removed", vec![filtered.clone()], vec![held.clone()], vec![(0, added())]),
        ("filter added", vec![held.clone()], vec![filtered], vec![]),
        (
            "reason alone",
            vec![held.clone()],
            vec![Exception { reason: "generated".into(), ..held.clone() }],
            vec![],
        ),
        ("undated coverer", vec![undated.clone()], vec![held.clone()], vec![]),
        ("undated now", vec![held.clone()], vec![undated], vec![]),
        (
            "latest covering expiry",
            vec![held.clone(), exception("src/a.py", ana, jun), exception("src/a.py", ana, Date::new(2027, 3, 1))],
            vec![exception("src/a.py", ana, Date::new(2027, 9, 1))],
            vec![(0, found(LooseningKind::ExpiryLater, Some("2027-06-01"), "2027-09-01"))],
        ),
        (
            "added",
            vec![held.clone()],
            vec![held.clone(), exception("src/b.py", "Ana <ana@example.com>", jan)],
            vec![(1, found(LooseningKind::ExceptionAdded, None, "src/b.py"))],
        ),
        (
            "later expiry",
            vec![held.clone()],
            vec![exception("src/a.py", "Ana <ana@example.com>", jun)],
            vec![(0, found(LooseningKind::ExpiryLater, Some("2027-01-01"), "2027-06-01"))],
        ),
        ("unchanged", vec![held.clone()], vec![held.clone()], vec![]),
        ("approved alone changed", vec![held.clone()], vec![exception("src/a.py", "Bo <bo@example.com>", jan)], vec![]),
        ("earlier expiry", vec![exception("src/a.py", "Ana <ana@example.com>", jun)], vec![held], vec![]),
    ];
    for (case, base, now, expected) in rows {
        let now = file(now);
        let got = brought_exceptions(&file(base), &now);
        let wanted: Vec<(&Exception, Loosening)> =
            expected.into_iter().map(|(at, loosening)| (&now.exceptions[at], loosening)).collect();
        assert_eq!(got.len(), wanted.len(), "{case}");
        for ((exception, loosening), (want_exception, want_loosening)) in got.iter().zip(&wanted) {
            assert!(std::ptr::eq(*exception, *want_exception), "{case}: which exception");
            assert_eq!(loosening, want_loosening, "{case}");
        }
    }
}
