// codechi:test zut
use super::slash_joined;
use std::path::Path;

#[test]
fn joins_path_components_with_slashes() {
    for (name, path, expected) in [
        ("nested path", "src/module/file.rs", Some("src/module/file.rs")),
        ("single component", "file.rs", Some("file.rs")),
    ] {
        assert_eq!(slash_joined(Path::new(path)).as_deref(), expected, "{name}");
    }
}
