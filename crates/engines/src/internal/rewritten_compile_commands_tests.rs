// codechi:test zut

use super::moved_path_tests::copy;
use crate::rewritten_compile_commands::rewritten_compile_commands;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

fn rewritten(input: &[u8]) -> Result<Vec<u8>, String> {
    rewritten_compile_commands(input, Path::new("/h/top"), &[PathBuf::from("/h/top")], Path::new("/c/copy"), false)
}

#[test]
fn entry_paths_under_the_head_are_moved_to_the_copy() {
    let cases = [
        (json!([]), json!([])),
        (json!([{}, {"file":"a.c"}]), json!([{}, {"file":copy("a.c")}])),
        (json!([{"arguments":["cc"], "command":"ignored"}]), json!([{"arguments":["cc"]}])),
        (
            json!([{"directory": "/h/top/build", "file": "../src/a.c", "output": "/h/top/build/a.o", "arguments":
                ["clang", "-I../inc", "-isystem/h/top/sys", "-c", "../src/a.c", "-o", "/h/top/build/a.o"]}]),
            json!([{"directory": copy("build"), "file": copy("src/a.c"), "output": copy("build/a.o"),
                "arguments":
                ["clang", format!("-I{}", copy("inc")), format!("-isystem{}", copy("sys")), "-c", copy("src/a.c"), "-o", copy("build/a.o")]}]),
        ),
        (
            json!([{"directory": "build", "file": "a.c", "command": "clang -I\"../my inc\" -c a.c", "extra": 7}]),
            json!([{"directory": copy("build"), "file": copy("build/a.c"), "extra": 7, "arguments":
                ["clang", format!("-I{}", copy("my inc")), "-c", copy("build/a.c")]}]),
        ),
        (
            json!([{"directory": "/h/top", "file": "a.c", "arguments": ["cc", "-I/h/top/inc", "-c", "a.c"],
                "command": "cc -I/h/top/inc -c a.c"}]),
            json!([{"directory": "/c/copy", "file": copy("a.c"), "arguments":
                ["cc", format!("-I{}", copy("inc")), "-c", copy("a.c")]}]),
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
    let cases: [(&[u8], &str); 9] = [
        (br#"[{}, {"file":false}]"#, "entry 1: file is not a string"),
        (br#"[{"output":null}]"#, "entry 0: output is not a string"),
        (br#"[{"command":42,"arguments":[]}]"#, "entry 0: command is not a string"),
        (br#"[{"arguments":"cc"}]"#, "entry 0: arguments is not a list of strings"),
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
