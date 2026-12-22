// codechi:test zut
use crate::base_only::base_only;
use ports::Oid;
use std::path::Path;

#[test]
fn unrestricted_base_needs_no_rename_lookup() {
    assert_eq!(base_only(Path::new(""), &Oid("missing".into()), &[], crate::fake_ports::fake_ports()), Ok(vec![]));
}
