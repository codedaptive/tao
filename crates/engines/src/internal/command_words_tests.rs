// codechi:test zut
//! Unit tests for command_words.rs: a `command` split by clang's unix rules and by its MSVC rules.

use crate::command_words::command_words;

#[test]
fn a_command_is_split_as_clang_splits_it() {
    let cases: [(&str, bool, &[&str]); 14] = [
        ("clang  -c\ta.c", false, &["clang", "-c", "a.c"]),
        (r#"-I"a b" x"#, false, &["-Ia b", "x"]),
        (r"a\ b \c", false, &["a b", "c"]),
        (r#"'a\b "c' d"#, false, &[r#"a\b "c"#, "d"]),
        (r#""a\"b\\c""#, false, &[r#"a"b\c"#]),
        (r#"x "" y"#, false, &["x", "", "y"]),
        (r#"x''y"#, false, &["xy"]),
        (r#"cl /c "a b.c""#, true, &["cl", "/c", "a b.c"]),
        (r#"a\\"b c""#, true, &[r"a\b c"]),
        (r#"a\"b c"#, true, &[r#"a"b"#, "c"]),
        (r#"a\\\"b"#, true, &[r#"a\"b"#]),
        (r"C:\dir\x.c \\srv\s", true, &[r"C:\dir\x.c", r"\\srv\s"]),
        (r#""a""b" c"#, true, &[r#"a"b"#, "c"]),
        (r#"x "" y"#, true, &["x", "", "y"]),
    ];
    for (command, windows, want) in cases {
        assert_eq!(command_words(command, windows), want, "{command} (windows: {windows})");
    }
}
