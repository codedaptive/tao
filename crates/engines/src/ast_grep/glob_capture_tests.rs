// codechi:test zut
use super::glob_capture;

#[test]
fn glob_capture_cases() {
    for (glob, path, want) in [
        ("share/<name>.py", "share/die.py", Some("die")),
        ("share/<name>.py", "sub/share/die.py", None),
        ("share/<name>.py", "share/a/die.py", None),
        ("share/<name>.py", "share/.py", None),
        ("share/<name>.py", "share/dieXpy", None),
        ("bin/land_v55/**/<name>.py", "bin/land_v55/die.py", Some("die")),
        ("bin/land_v55/**/<name>.py", "bin/land_v55/a/b/die.py", Some("die")),
        ("*/<name>.py", "a/b/die.py", None),
        ("*/<name>.py", "a/die.py", Some("die")),
        ("?/<name>/**", "a/die/b/c", Some("die")),
        ("?/<name>/**", "ab/die/c", None),
        ("<name>/<name>", "die/die", None),
        ("**", "die", None),
        ("<name>.py", "die.py.bak", None),
        ("x*<name>.py", "xy.py", Some("y")),
        ("<name>/**", "die/", Some("die")),
        ("<name>/**", "die", None),
        ("?/<name>", "//die", None),
    ] {
        assert_eq!(glob_capture(glob, path).as_deref(), want, "{glob} {path}");
    }
}
