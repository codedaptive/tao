// codechi:test rit
//! Tests for approval_check_of.rs, with the approvals seam as a closure: no base checks nothing; a base asks the seam.

use super::approval_check_of::approval_check_of;
use super::{BaseError, CheckWorld};
use report::{ApprovalCheck, Oid};
use rules::{ApprovalsBy, RuleFile};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

const HEX: &str = "0123456789abcdef0123456789abcdef01234567";

#[test]
fn approval_check_of_rows() {
    let rf = RuleFile::parse("version = 1\n[approvals]\nby = \"signature\"\n", Path::new("/repo")).unwrap();
    let answer = ApprovalCheck { by: Some(ApprovalsBy::Author), checked: true, unverified: vec![] };
    let asked = RefCell::new(Vec::new());
    let approvals = |path: &Path, _: &RuleFile, oid: &Oid, rev: &str| -> Result<ApprovalCheck, BaseError> {
        asked.borrow_mut().push((path.to_path_buf(), oid.as_str().to_string(), rev.to_string()));
        Ok(ApprovalCheck { by: Some(ApprovalsBy::Author), checked: true, unverified: vec![] })
    };
    // The seam's answer differs from the rule file's (`by = "signature"`, not checked), so a base that skipped the
    // seam would fail its row.
    let world = CheckWorld { approvals: &approvals, ..super::run_check_savings_tests::world() };
    let oid = Oid::parse(HEX).unwrap();
    let not_checked = ApprovalCheck { by: Some(ApprovalsBy::Signature), checked: false, unverified: vec![] };
    let rows: [(&str, Option<&str>, Option<&Oid>, ApprovalCheck, Vec<(PathBuf, String, String)>); 2] = [
        ("no base: by from the rule file, nothing checked", None, None, not_checked, vec![]),
        (
            "a base: the seam's answer",
            Some("main"),
            Some(&oid),
            answer,
            vec![(PathBuf::from("/repo/tao.toml"), HEX.to_string(), "main".to_string())],
        ),
    ];
    for (name, rev, base, expected, expected_asked) in rows {
        asked.borrow_mut().clear();
        let got = approval_check_of(rev, Path::new("/repo/tao.toml"), &rf, base, &world);
        assert_eq!(got, Ok(expected), "{name}");
        assert_eq!(*asked.borrow(), expected_asked, "{name}");
    }
}
