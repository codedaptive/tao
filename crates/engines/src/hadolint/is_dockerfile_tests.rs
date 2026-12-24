// codechi:test zut

use super::is_dockerfile;
use std::path::Path;

#[test]
fn is_dockerfile_cases() {
    let rows = [
        ("Dockerfile", "Dockerfile", true),
        ("in a folder", "sub/Dockerfile", true),
        ("a named variant", "web.Dockerfile", true),
        ("a named variant in a folder", "deploy/api.Dockerfile", true),
        ("Containerfile", "Containerfile", true),
        ("no name before the suffix", ".Dockerfile", false),
        ("a suffix after the name", "Dockerfile.dev", false),
        ("lower case", "dockerfile", false),
        ("lower case suffix", "web.dockerfile", false),
        ("a folder named Dockerfile", "Dockerfile/a.txt", false),
        ("no file name", "/", false),
        ("another file", "Makefile", false),
    ];
    let rows = rows.into_iter().map(|(label, path, expected)| (label, Path::new(path), expected));
    #[cfg(unix)]
    let rows = {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        rows.chain([("non-UTF-8 name", Path::new(OsStr::from_bytes(b"\xff.Dockerfile")), false)])
    };
    for (label, path, expected) in rows {
        assert_eq!(is_dockerfile(path), expected, "{label}");
    }
}
