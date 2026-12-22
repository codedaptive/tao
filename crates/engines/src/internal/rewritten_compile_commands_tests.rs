// codechi:test zut
//! Unit tests for rewritten_compile_commands.rs: entries' paths under the head moved to the copy; malformed input refused.

use crate::rewritten_compile_commands::rewritten_compile_commands;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

fn rewritten(input: &[u8]) -> Result<Vec<u8>, String> {
    rewritten_compile_commands(input, Path::new("/h/top"), &[PathBuf::from("/h/top")], Path::new("/c/copy"), false)
}

#[test]
fn entry_paths_under_the_head_are_moved_to_the_copy() {
    let cases = [
        (
            json!([{"directory": "/h/top/build", "file": "../src/a.c", "output": "/h/top/build/a.o", "arguments":
                ["clang", "-I../inc", "-isystem/h/top/sys", "-c", "../src/a.c", "-o", "/h/top/build/a.o"]}]),
            json!([{"directory": "/c/copy/build", "file": "/c/copy/src/a.c", "output": "/c/copy/build/a.o",
                "arguments":
                ["clang", "-I/c/copy/inc", "-isystem/c/copy/sys", "-c", "/c/copy/src/a.c", "-o", "/c/copy/build/a.o"]}]),
        ),
        (
            json!([{"directory": "build", "file": "a.c", "command": "clang -I\"../my inc\" -c a.c", "extra": 7}]),
            json!([{"directory": "/c/copy/build", "file": "/c/copy/build/a.c", "extra": 7, "arguments":
                ["clang", "-I/c/copy/my inc", "-c", "/c/copy/build/a.c"]}]),
        ),
        (
            json!([{"directory": "/h/top", "file": "a.c", "arguments": ["cc", "-I/h/top/inc", "-c", "a.c"],
                "command": "cc -I/h/top/inc -c a.c"}]),
            json!([{"directory": "/c/copy", "file": "/c/copy/a.c", "arguments":
                ["cc", "-I/c/copy/inc", "-c", "/c/copy/a.c"]}]),
        ),
        (
            json!([{"directory": "/elsewhere", "file": "a.c", "arguments": ["cc", "-I/usr/include", "-c", "a.c"]}]),
            json!([{"directory": "/elsewhere", "file": "a.c", "arguments": ["cc", "-I/usr/include", "-c", "a.c"]}]),
        ),
    ];
    for (input, want) in cases {
        let got = rewritten(&serde_json::to_vec(&input).unwrap()).unwrap();
        assert_eq!(serde_json::from_slice::<Value>(&got).unwrap(), want, "{input}");
    }
}

#[test]
fn a_malformed_database_is_refused_by_name() {
    let cases: [(&[u8], &str); 5] = [
        (b"not json", "expected ident at line 1 column 2"),
        (b"{}", "not a JSON array"),
        (b"[1]", "entry 0 is not an object"),
        (br#"[{"directory": 1, "file": "a.c"}]"#, "entry 0: directory is not a string"),
        (br#"[{"directory": "/h", "file": "a.c", "arguments": [1]}]"#, "entry 0: arguments is not a list of strings"),
    ];
    for (input, want) in cases {
        let got = rewritten(input).unwrap_err();
        assert!(got.starts_with(want), "{}: {got}", String::from_utf8_lossy(input));
    }
}
