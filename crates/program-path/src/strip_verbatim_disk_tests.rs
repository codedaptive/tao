// codechi:test zut
use crate::strip_verbatim_disk;
use std::path::Path;

#[test]
fn strips_verbatim_disk_paths() {
    let rows = [
        ("stripped", r"\\?\C:\x", r"C:\x"),
        ("lowercase drive letter", r"\\?\c:\x", r"c:\x"),
        ("bare drive", r"\\?\C:", r"\\?\C:"),
        ("UNC", r"\\?\UNC\server\share\x", r"\\?\UNC\server\share\x"),
        ("forward slash", r"\\?\C:/x", r"\\?\C:/x"),
        ("non-letter drive", r"\\?\1:\x", r"\\?\1:\x"),
        ("plain drive", r"C:\x", r"C:\x"),
        ("unix absolute", "/private/var/x", "/private/var/x"),
        ("relative", r"a\b", r"a\b"),
    ];
    for (case, input, expected) in rows {
        assert_eq!(strip_verbatim_disk(Path::new(input)), Path::new(expected), "{case}");
    }
}
