//! Unit tests for rewritten_compile_flags.rs: each line a flag, paths from the file's folder moved, line endings kept.

use crate::rewritten_compile_flags::rewritten_compile_flags;
use std::path::{Path, PathBuf};

#[test]
fn flags_under_the_head_are_moved_line_by_line() {
    let cases: [(&[u8], Result<&str, &str>); 5] = [
        (b"-I../inc\n-std=c11\n", Ok("-I/c/copy/inc\n-std=c11\n")),
        (b"-I\ninc", Ok("-I\n/c/copy/src/inc")),
        (b"-I../inc\r\n-std=c11\r\n", Ok("-I/c/copy/inc\r\n-std=c11\r\n")),
        (b"-I/usr/include\n-xc", Ok("-I/usr/include\n-xc")),
        (b"-I\xff\n", Err("not UTF-8 text")),
    ];
    let heads = [PathBuf::from("/h/top")];
    for (bytes, want) in cases {
        let got = rewritten_compile_flags(bytes, Path::new("/h/top/src"), &heads, Path::new("/c/copy"));
        assert_eq!(got, want.map(|text| text.as_bytes().to_vec()).map_err(str::to_string), "{bytes:?}");
    }
}
