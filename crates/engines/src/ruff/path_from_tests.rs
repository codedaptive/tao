// codechi:test zut
use super::path_from;
use std::path::{Path, PathBuf};

#[test]
fn path_from_rebases_normalized_folders() {
    for (cwd, folder, expected) in [
        ("/repo", "/repo/sub", PathBuf::from("sub")),
        ("/repo", "/repo/sub/src", Path::new("sub").join("src")),
        ("/repo/sub/cfg", "/repo/sub", PathBuf::from("..")),
        ("/repo/b", "/repo/a", Path::new("..").join("a")),
        ("/repo/sub", "/repo/sub", PathBuf::new()),
        ("/repo/sub/cfg/..", "/repo/sub", PathBuf::new()),
    ] {
        assert_eq!(path_from(Path::new(cwd), Path::new(folder)), expected, "{folder} from {cwd}");
    }
}
