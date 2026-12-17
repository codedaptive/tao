// codechi:test zut

use super::{Loosening, LooseningKind, brought_with_approvers};
use crate::{Date, Exception, RuleFile};
use std::path::PathBuf;

fn exception(path: &str, approved: &str, expires: Option<Date>) -> Exception {
    Exception { expires, ..Exception::new("r1", path, "legacy", approved) }
}

fn about(what: &str, approved: &str) -> Exception {
    Exception { what: Some(what.to_string()), ..exception("src/a.py", approved, None) }
}

fn file(exceptions: Vec<Exception>) -> RuleFile {
    let mut file = RuleFile::new(PathBuf::from("."));
    file.exceptions = exceptions;
    file
}

fn found(kind: LooseningKind, before: Option<&str>, after: &str) -> Option<Loosening> {
    Some(Loosening { kind, about: "r1".to_string(), before: before.map(String::from), after: Some(after.to_string()) })
}

#[test]
fn added_later_or_newly_approved_exceptions_are_brought() {
    let jan = Date::new(2027, 1, 1);
    let jun = Date::new(2027, 6, 1);
    let ana = "Ana <ana@example.com>";
    let bo = "Bo <bo@example.com>";
    let held = exception("src/a.py", ana, jan);
    let later = || found(LooseningKind::ExpiryLater, Some("2027-01-01"), "2027-06-01");
    let filtered = Exception { what: Some("eval".into()), ..held.clone() };
    let undated = exception("src/a.py", ana, None);
    let added = || found(LooseningKind::ExceptionAdded, None, "src/a.py");
    let rows = [
        (
            "file order",
            vec![held.clone()],
            vec![exception("src/z.py", ana, jan), exception("src/a.py", bo, jan)],
            vec![(0, found(LooseningKind::ExceptionAdded, None, "src/z.py")), (1, None)],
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
            vec![held.clone(), exception("src/b.py", ana, jan)],
            vec![(1, found(LooseningKind::ExceptionAdded, None, "src/b.py"))],
        ),
        ("later expiry", vec![held.clone()], vec![exception("src/a.py", ana, jun)], vec![(0, later())]),
        ("another email", vec![held.clone()], vec![exception("src/a.py", bo, jan)], vec![(0, None)]),
        ("from free text", vec![exception("src/a.py", "ana", jan)], vec![held.clone()], vec![(0, None)]),
        ("other name", vec![held.clone()], vec![exception("src/a.py", "Ana L. <ana@example.com>", jan)], vec![]),
        ("other case", vec![held.clone()], vec![exception("src/a.py", "Ana <ANA@Example.com>", jan)], vec![]),
        ("later and new", vec![held.clone()], vec![exception("src/a.py", bo, jun)], vec![(0, later())]),
        ("no email now", vec![held.clone()], vec![exception("src/a.py", "ana", jan)], vec![]),
        (
            "one of two coverers",
            vec![exception("src/a.py", bo, jan), held.clone()],
            vec![held.clone()],
            vec![],
        ),
        (
            "other what",
            vec![about("x", bo)],
            vec![about("y", ana)],
            vec![(0, found(LooseningKind::ExceptionAdded, None, "src/a.py (y)"))],
        ),
        (
            "other what, now's approver new against a coverer approved by another",
            vec![about("x", ana), exception("src/a.py", bo, None)],
            vec![about("y", ana)],
            vec![(0, None)],
        ),
    ];
    for (case, base, now, expected) in rows {
        let now = file(now);
        let got = brought_with_approvers(&file(base), &now);
        assert_eq!(got.len(), expected.len(), "{case}");
        for ((exception, loosening), (at, want)) in got.iter().zip(&expected) {
            assert!(std::ptr::eq(*exception, &now.exceptions[*at]), "{case}: which exception");
            assert_eq!(loosening, want, "{case}");
        }
    }
}
