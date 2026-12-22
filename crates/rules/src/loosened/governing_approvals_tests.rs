// codechi:test zit
//! Unit tests for governing_approvals.rs: the base's `[approvals]` when it has one, else now's.

use super::governing_approvals;
use crate::{Approvals, ApprovalsBy, RuleFile};
use std::path::PathBuf;

fn file(by: Option<ApprovalsBy>) -> RuleFile {
    let mut file = RuleFile::new(PathBuf::from("."));
    file.approvals = by.map(|by| Approvals { by });
    file
}

#[test]
fn the_base_governs_when_it_has_approvals() {
    use ApprovalsBy::{Author, Signature};
    let rows = [
        ("base author, now signature", Some(Author), Some(Signature), Some(Author)),
        ("base none, now signature", None, Some(Signature), Some(Signature)),
        ("both none", None, None, None),
        ("base signature, now none", Some(Signature), None, Some(Signature)),
    ];
    for (case, base, now, expected) in rows {
        assert_eq!(governing_approvals(&file(base), &file(now)), expected.map(|by| Approvals { by }), "{case}");
    }
}
