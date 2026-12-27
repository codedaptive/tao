// codechi:test zut
use super::as_head_path;
use std::collections::BTreeMap;

#[test]
fn as_head_path_follows_a_rename_and_keeps_other_paths() {
    let renamed = BTreeMap::from([("old.rs".to_string(), "new.rs".to_string())]);
    for (name, path, expected) in [
        ("renamed path", "old.rs", "new.rs"),
        ("path not in the map", "other.rs", "other.rs"),
        ("a renamed-to path is not followed again", "new.rs", "new.rs"),
    ] {
        assert_eq!(as_head_path(&renamed, path), expected, "{name}");
    }
}
