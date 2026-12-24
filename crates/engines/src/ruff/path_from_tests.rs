// codechi:test zut
use super::path_from;
use std::path::{Path, PathBuf};

#[test]
fn path_from_rebases_normalized_folders() {
    for (cwd, folder, expected) in [
        ("/repo", "/../repo/tmp/../src", PathBuf::from("src")),
        ("/repo", "/repo/sub", PathBuf::from("sub")),
        ("/repo", "/repo/sub/src", Path::new("sub").join("src")),
        ("/repo/sub/cfg", "/repo/sub", PathBuf::from("..")),
        ("/repo/b", "/repo/a", Path::new("..").join("a")),
        ("/repo/sub", "/repo/sub", PathBuf::new()),
        ("/repo/sub/cfg/..", "/repo/sub", PathBuf::new()),
        ("/repo", "/repo/sub/../../repo/a/b/..", PathBuf::from("a")),
        ("/repo/./sub", "/repo/sub/./x", PathBuf::from("x")),
        ("/", "/..", PathBuf::new()),
        ("/repo", "/../../repo", PathBuf::new()),
        ("repo", "../x/../repo/src", PathBuf::from("src")),
        ("a/../../b", "b/c", PathBuf::from("c")),
    ] {
        assert_eq!(path_from(Path::new(cwd), Path::new(folder)), expected, "{folder} from {cwd}");
    }
}

#[cfg(windows)]
#[test]
fn path_from_across_drives_is_the_folder_itself() {
    for (cwd, folder, expected) in [
        (r"C:\repo", r"D:\repo\sub", PathBuf::from(r"D:\repo\sub")),
        (r"\\?\C:\repo", r"D:\x", PathBuf::from(r"D:\x")),
        (r"C:\repo", r"\\?\c:\repo\sub", PathBuf::from("sub")),
        (r"c:\repo\b", r"C:\repo\a", Path::new("..").join("a")),
        (r"C:\repo", r"\\server\share\x", PathBuf::from(r"\\server\share\x")),
        (r"\\server\one\repo", r"\\server\two\x", PathBuf::from(r"\\server\two\x")),
        (r"\\SERVER\share\repo", r"\\?\UNC\server\share\x", Path::new("..").join("x")),
    ] {
        assert_eq!(path_from(Path::new(cwd), Path::new(folder)), expected, "{folder} from {cwd}");
    }
}
