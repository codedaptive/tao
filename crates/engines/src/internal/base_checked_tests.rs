// codechi:test zut
use crate::base_checked::base_checked;
use crate::types::CheckedRules;
use rules::RuleFile;
use std::path::{Path, PathBuf};

#[test]
fn no_rules_need_no_base_copy() {
    let file = RuleFile::new(PathBuf::new());
    assert_eq!(base_checked(&file, Path::new(""), &[], ""), CheckedRules { runs: vec![], engines: vec![] });
}
