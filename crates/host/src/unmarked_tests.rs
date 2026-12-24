// codechi:test zut
use crate::unmarked::unmarked;
use std::ffi::OsStr;
use std::path::Path;

#[test]
fn strips_folder_markers_without_changing_roots_or_unmarked_paths() {
    #[cfg(unix)]
    let rows: [(&str, &str); 11] = [
        ("/r/notes.txt/.", "/r/notes.txt"),
        ("/r/notes.txt/", "/r/notes.txt"),
        ("/r/new/./", "/r/new"),
        ("/r/x//", "/r/x"),
        ("/r/notes.txt", "/r/notes.txt"),
        ("/r/a/..", "/r/a/.."),
        ("/", "/"),
        ("/.", "/"),
        ("/r/dir/./sub/.", "/r/dir/sub"),
        ("/r/dir/./sub/", "/r/dir/sub"),
        ("./a/.", "./a"),
    ];
    #[cfg(windows)]
    let rows = [
        (r"\\?\C:\r\notes.txt/.", r"\\?\C:\r\notes.txt"),
        (r"\\?\C:\r\sub/", r"\\?\C:\r\sub"),
        (r"C:\r\sub\.", r"C:\r\sub"),
        (r"C:\", r"C:\"),
        (r"\\?\C:\r\dir\.\sub\.", r"\\?\C:\r\dir\sub"),
        (r"\\.\C:\r\dir\.\sub\.", r"\\.\C:\r\dir\sub"),
        (r"\\server\share\r\dir\.\sub\.", r"\\server\share\r\dir\sub"),
    ];
    for (input, expected) in rows {
        assert_eq!(unmarked(Path::new(input)).as_os_str(), OsStr::new(expected), "{input}");
    }
}
