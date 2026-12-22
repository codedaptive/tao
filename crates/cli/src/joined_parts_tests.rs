// codechi:test zut
use crate::joined_parts::joined_parts;
use std::path::{Path, PathBuf};

#[test]
fn joins_non_empty_parts_onto_the_base() {
    for (base, slashed, want, count) in [
        ("/", "p/a/.ruff.toml", Path::new("/").join("p").join("a").join(".ruff.toml"), 4),
        ("/", "/p/a", Path::new("/").join("p").join("a"), 3),
        ("h", ".local/state/cctao", Path::new("h").join(".local").join("state").join("cctao"), 4),
        ("h", "", PathBuf::from("h"), 1),
    ] {
        let path = joined_parts(Path::new(base), slashed);
        assert_eq!(path, want, "{base}: {slashed}");
        assert_eq!(path.components().count(), count, "{base}: {slashed}");
    }
}
