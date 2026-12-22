// codechi:test zit
//! Unit tests for new_approver.rs: a covered exception's approver is new when no coverer names its email, compared with
//! ASCII case ignored; free text names no email.

use super::new_approver::new_approver;
use crate::Exception;

fn approved_by(approved: &str) -> Exception {
    Exception::new("r1", "src/a.py", "legacy", approved)
}

#[test]
fn an_approver_no_coverer_names_is_new() {
    let ana = approved_by("Ana <ana@example.com>");
    let bo = approved_by("Bo <bo@example.com>");
    let free = approved_by("ana");
    let shouting = approved_by("Ana <ANA@Example.com>");
    let rows: [(&str, Vec<&Exception>, &Exception, bool); 6] = [
        ("no coverers", vec![], &ana, false),
        ("later names no email", vec![&bo], &free, false),
        ("coverer names another email", vec![&bo], &ana, true),
        ("coverer is free text", vec![&free], &ana, true),
        ("same email, other case", vec![&shouting], &ana, false),
        ("one of two coverers names it", vec![&bo, &shouting], &ana, false),
    ];
    for (case, coverers, later, expected) in rows {
        assert_eq!(new_approver(&coverers, later), expected, "{case}");
    }
}
