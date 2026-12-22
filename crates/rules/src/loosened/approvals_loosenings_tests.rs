// codechi:test zit
//! Unit tests for approvals_loosenings.rs, on rule files built here: `[approvals]` removed or softened, and the changes that
//! give nothing.

use super::approvals_loosenings::approvals_loosenings;
use super::{Loosening, LooseningKind};
use crate::{Approvals, ApprovalsBy, RuleFile};
use std::path::PathBuf;

fn file(by: Option<ApprovalsBy>) -> RuleFile {
    let mut file = RuleFile::new(PathBuf::from("."));
    file.approvals = by.map(|by| Approvals { by });
    file
}

fn weakened(before: &str, after: Option<&str>) -> Loosening {
    Loosening {
        kind: LooseningKind::ApprovalsWeakened,
        about: "approvals".to_string(),
        before: Some(before.to_string()),
        after: after.map(String::from),
    }
}

#[test]
fn approvals_removed_or_softened_are_found() {
    use ApprovalsBy::{Author, Signature};
    let rows = [
        ("author removed", Some(Author), None, vec![weakened("author", None)]),
        ("signature removed", Some(Signature), None, vec![weakened("signature", None)]),
        ("signature to author", Some(Signature), Some(Author), vec![weakened("signature", Some("author"))]),
        ("author to signature", Some(Author), Some(Signature), vec![]),
        ("added", None, Some(Author), vec![]),
        ("both absent", None, None, vec![]),
        ("unchanged", Some(Signature), Some(Signature), vec![]),
    ];
    for (case, base, now, expected) in rows {
        assert_eq!(approvals_loosenings(&file(base), &file(now)), expected, "{case}");
    }
}
