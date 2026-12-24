// codechi:test zut
use crate::glob_capture;

#[test]
fn captures_one_name_in_scope_globs() {
    for (glob, path, expected) in [
        ("{src,lib}/<name>.py", "lib/foo.py", Some("foo")),
        ("[st]rc/<name>.rs", "src/main.rs", Some("main")),
        ("[st]rc/<name>.rs", "xrc/main.rs", None),
        ("**/<name>.rs", "a/b/c.rs", Some("c")),
        ("**/<name>.rs", "c.rs", Some("c")),
        ("src/**/<name>.rs", "src/a/b/c.rs", Some("c")),
        ("<name>/**", "pkg/a/b.rs", Some("pkg")),
        ("test_<name>.rs", "test_foo.rs", Some("foo")),
        ("test_*<name>.py", "test_a_b.py", Some("b")),
        ("<name>*.py", "ab.py", Some("ab")),
        ("<name>*", "abc", Some("abc")),
        ("src/<name>.rs", "src/a/b.rs", None),
        ("src/<name>.rs", "src/a\0.rs", None),
        ("test_<name>.rs", "test_.rs", None),
        ("src/<name>.rs", "lib/a.rs", None),
        ("test_<name>.rs", "test_foo_rs", None),
        ("src/*.rs", "src/a.rs", None),
        ("<name>/<name>.rs", "a/b.rs", None),
        ("src/[<name>].rs", "src/?.rs", None),
        ("src/\\<name>.rs", "src/?x.rs", None),
        ("src/<name>.rs", "src/héllo.rs", Some("héllo")),
        ("*<name>", "日本語", Some("語")),
        ("src/{a/<name>.rs", "src/a/b.rs", None),
    ] {
        assert_eq!(glob_capture(glob, path).as_deref(), expected, "glob={glob:?}, path={path:?}");
    }
}
