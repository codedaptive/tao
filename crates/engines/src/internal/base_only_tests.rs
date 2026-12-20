// codechi:test zut
use crate::base_only::base_only;
use ccvcslib::Revision;
use std::path::Path;

#[test]
fn unrestricted_base_needs_no_rename_lookup() {
    assert_eq!(base_only(Path::new(""), &Revision("missing".into()), &[]), Ok(vec![]));
}
