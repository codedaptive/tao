// codechi:test zut
//! Unit tests for operand.rs: option-like, plain, folder and absolute paths as engine operands.

use super::operand::operand;
use std::ffi::OsString;
use std::path::Path;

#[test]
fn operand_cases() {
    let rows: &[(&str, &str)] = &[
        ("--fix", "./--fix"),
        ("-x.py", "./-x.py"),
        ("--config=evil", "./--config=evil"),
        ("src/a.py", "./src/a.py"),
        ("--fix/inside.py", "./--fix/inside.py"),
        (".", "."),
        #[cfg(not(windows))]
        ("/w/a.py", "/w/a.py"),
        #[cfg(windows)]
        (r"C:\w\a.py", r"C:\w\a.py"),
    ];
    for (path, want) in rows {
        assert_eq!(operand(Path::new(path)), OsString::from(want), "{path}");
    }
}
