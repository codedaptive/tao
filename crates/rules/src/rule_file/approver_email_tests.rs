// codechi:test zut
//! ZUT for approver_email.rs: the approver from `Name <email>`, from a bare email, and none from free text
//! (SPEC-rules WO-rules-10, the approver).

use super::approver_email::approver_email;

#[test]
fn the_approver_email_of_each_approved_text() {
    let rows: [(&str, Option<&str>); 14] = [
        ("ana@example.com>", Some("ana@example.com>")),
        ("Ana Lima <ana@example.com>", Some("ana@example.com")),
        ("ana@example.com", Some("ana@example.com")),
        ("Ana Lima", None),
        ("Ana <a> Lima <ana@example.com>", Some("ana@example.com")),
        ("Ana <ana@example.com", None),
        ("Ana <>", None),
        ("a@b@c", None),
        ("@example.com", None),
        ("ana@", None),
        ("Ana <ana@example.com> extra", Some("ana@example.com")),
        ("ana @example.com", None),
        ("", None),
        ("Ana <ana lima@x.com>", None),
    ];
    for (approved, expected) in rows {
        assert_eq!(approver_email(approved), expected, "approved = {approved:?}");
    }
}
