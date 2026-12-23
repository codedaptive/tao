// codechi:test zut
use crate::joined_parts;
use std::path::Path;

#[test]
fn joins_non_empty_parts_onto_the_base() {
    let base = Path::new("base");
    for (slashed, expected) in [
        ("a//b", base.join("a").join("b")),
        ("/a", base.join("a")),
        ("a/", base.join("a")),
        ("a", base.join("a")),
        ("", base.to_path_buf()),
        ("///", base.to_path_buf()),
    ] {
        assert_eq!(
            joined_parts(base, slashed).as_os_str(),
            expected.as_os_str(),
            "slashed={slashed:?}"
        );
    }
}
