// codechi:test zut

use super::moved_path_tests::copy;
use crate::rewritten_compile_flags::rewritten_compile_flags;
use std::path::{Path, PathBuf};

#[test]
fn flags_under_the_head_are_moved_line_by_line() {
    let inc = copy("inc");
    let cases: [(bool, &[u8], Result<String, &str>); 9] = [
        (false, b"", Ok(String::new())),
        (false, b"\n-I../inc\r\n\n-xc", Ok(format!("\n-I{inc}\r\n\n-xc"))),
        (false, b"-I../inc\n-std=c11\n", Ok(format!("-I{inc}\n-std=c11\n"))),
        (false, b"-I\ninc", Ok(format!("-I\n{}", copy("src/inc")))),
        (false, b"-I../inc\r\n-std=c11\r\n", Ok(format!("-I{inc}\r\n-std=c11\r\n"))),
        (false, b"-I/usr/include\n-xc", Ok("-I/usr/include\n-xc".into())),
        (false, b"-I\xff\n", Err("not UTF-8 text")),
        (true, b"/I../inc\n", Ok(format!("/I{inc}\n"))),
        (false, b"/I../inc\n", Ok("/I../inc\n".into())),
    ];
    let heads = [PathBuf::from("/h/top")];
    for (windows, bytes, want) in cases {
        let got = rewritten_compile_flags(bytes, Path::new("/h/top/src"), &heads, Path::new("/c/copy"), windows);
        assert_eq!(got, want.map(String::into_bytes).map_err(str::to_string), "{windows} {bytes:?}");
    }
}
