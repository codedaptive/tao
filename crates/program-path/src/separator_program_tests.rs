// codechi:test zut
use crate::separator_program;
use std::io::{Error, ErrorKind::NotFound};
use std::path::{Path, PathBuf};

#[test]
fn only_relative_bases_need_the_current_folder() {
    #[cfg(unix)]
    let rows = [
        ("bin/x", Some("/work"), Err(NotFound), Ok("/work/bin/x")),
        ("/bin/x", None, Err(NotFound), Ok("/bin/x")),
        ("bin/x", None, Err(NotFound), Err(NotFound)),
        ("bin/x", Some("repo"), Err(NotFound), Err(NotFound)),
        ("../bin/x", Some("repo"), Ok("/cur"), Ok("/cur/repo/../bin/x")),
    ];
    #[cfg(windows)]
    let rows = [
        (r"bin\x", Some(r"C:\work"), Err(NotFound), Ok(r"C:\work\bin\x")),
        (r"E:\bin\x", None, Err(NotFound), Ok(r"E:\bin\x")),
        (r"bin\x", None, Err(NotFound), Err(NotFound)),
        (r"bin\x", Some("repo"), Err(NotFound), Err(NotFound)),
        (r"..\bin\x", Some("repo"), Ok(r"D:\cur"), Ok(r"D:\cur\repo\..\bin\x")),
    ];
    for (program, cwd, current, expected) in rows {
        assert_eq!(
            separator_program(Path::new(program), cwd.map(Path::new), current.map(PathBuf::from).map_err(Error::from))
                .map_err(|e| e.kind()),
            expected.map(PathBuf::from),
            "program={program:?}, cwd={cwd:?}, current={current:?}"
        );
    }
}
