// codechi:test zut
use crate::program_at;
use std::path::{Path, PathBuf};

#[test]
fn program_starts_from_the_child_folder() {
    #[cfg(unix)]
    let (current, rows) = ("/cur", [
        ("./x", Some("/work"), "/work/./x"),
        ("sub/x", Some("/work"), "/work/sub/x"),
        ("sub/x", Some("repo"), "/cur/repo/sub/x"),
        ("./x", None, "/cur/./x"),
        ("/bin/x", Some("/work"), "/bin/x"),
        ("x", Some(".."), "/cur/../x"),
    ]);
    #[cfg(windows)]
    let (current, rows) = (r"D:\cur", [
        (r".\x", Some(r"C:\work"), r"C:\work\.\x"),
        (r"sub\x", Some(r"C:\work"), r"C:\work\sub\x"),
        (r"sub\x", Some("repo"), r"D:\cur\repo\sub\x"),
        (r".\x", None, r"D:\cur\.\x"),
        (r"E:\bin\x", Some(r"C:\work"), r"E:\bin\x"),
        ("x", Some(".."), r"D:\cur\..\x"),
        (r"\tools\x", Some(r"C:\work"), r"C:\tools\x"),
    ]);
    for (program, cwd, expected) in rows {
        assert_eq!(
            program_at(Path::new(program), cwd.map(Path::new), Path::new(current)),
            PathBuf::from(expected),
            "program={program:?}, cwd={cwd:?}, current={current:?}"
        );
    }
}
