// codechi:test zut
//! Unit tests for rewritten_compile_flags.rs: each line a flag, paths from the file's folder moved (slash flags only
//! when `windows`), line endings kept.

use crate::rewritten_compile_flags::rewritten_compile_flags;
use std::path::{Path, PathBuf};

#[test]
fn flags_under_the_head_are_moved_line_by_line() {
    let cases: [(bool, &[u8], Result<&str, &str>); 7] = [
        (false, b"-I../inc\n-std=c11\n", Ok("-I/c/copy/inc\n-std=c11\n")),
        (false, b"-I\ninc", Ok("-I\n/c/copy/src/inc")),
        (false, b"-I../inc\r\n-std=c11\r\n", Ok("-I/c/copy/inc\r\n-std=c11\r\n")),
        (false, b"-I/usr/include\n-xc", Ok("-I/usr/include\n-xc")),
        (false, b"-I\xff\n", Err("not UTF-8 text")),
        (true, b"/I../inc\n", Ok("/I/c/copy/inc\n")),
        (false, b"/I../inc\n", Ok("/I../inc\n")),
    ];
    let heads = [PathBuf::from("/h/top")];
    for (windows, bytes, want) in cases {
        let got = rewritten_compile_flags(bytes, Path::new("/h/top/src"), &heads, Path::new("/c/copy"), windows);
        assert_eq!(got, want.map(|text| text.as_bytes().to_vec()).map_err(str::to_string), "{windows} {bytes:?}");
    }
}
