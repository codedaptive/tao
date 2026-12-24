// codechi:test zut
use super::across_drives;
use std::path::Path;

#[test]
fn across_drives_without_prefixes() {
    assert!(!across_drives(Path::new("/repo"), Path::new("/other")));
}

#[cfg(windows)]
#[test]
fn across_drives_compares_windows_prefixes() {
    let rows = [
        (r"C:\repo", r"\repo", false),
        ("repo", r"D:\repo", false),
        (r"\\.\pipe\repo", r"\\.\other\repo", true),
        (r"\\?\volume\repo", r"\\?\VOLUME\other", false),
        (r"C:\repo", r"D:\x", true),
        (r"\\?\C:\repo", r"c:\x", false),
        (r"C:\repo", r"\\server\share\x", true),
        (r"\\server\one\repo", r"\\server\two\x", true),
        (r"\\SERVER\share\repo", r"\\?\UNC\server\share\x", false),
    ];
    for (cwd, folder, expected) in rows {
        assert_eq!(across_drives(Path::new(cwd), Path::new(folder)), expected, "{cwd} vs {folder}");
    }
}
