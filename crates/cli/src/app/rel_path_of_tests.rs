// codechi:test zut
use super::rel_path_of::rel_path_of;
use std::path::Path;

#[test]
fn rel_path_of_normalizes_native_paths() {
    for (path, expected) in [
        (Path::new("ruff.toml").to_path_buf(), "ruff.toml"),
        (Path::new("a").join("b").join("ruff.toml"), "a/b/ruff.toml"),
        (Path::new(".").join("x").join("y.toml"), "x/y.toml"),
    ] {
        assert_eq!(rel_path_of(&path).as_str(), expected, "{path:?}");
    }
}
