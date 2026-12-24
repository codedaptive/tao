// codechi:test zut
use super::FakeFiles;
use ports::Files;
use std::path::Path;

#[test]
fn append_through_a_hard_link_updates_both_names() {
    let original = Path::new("original");
    let alias = Path::new("alias");
    let files = FakeFiles::new().with_file(original, b"old").with_hard_link(alias, original);
    assert_eq!(files.append(alias, b"+"), Ok(()));
    for path in [original, alias] {
        assert_eq!(files.read_bytes(path), Ok(b"old+".to_vec()), "{path:?}");
    }
}
