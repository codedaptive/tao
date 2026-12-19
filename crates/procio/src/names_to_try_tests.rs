// codechi:test zut
use std::ffi::{OsStr, OsString};

use crate::names_to_try::names_to_try;

#[test]
fn names_to_try_cases() {
    let cases: &[(&str, &str, Option<&str>, &[&str])] = &[
        ("no extension rules", "tool", None, &["tool"]),
        ("colon without extension rules", "C:tool", None, &["C:tool"]),
        ("PATHEXT order", "tool", Some(".CMD;.EXE"), &["tool.CMD", "tool.EXE"]),
        ("lowercase extension", "git.exe", Some(".COM;.EXE"), &["git.exe"]),
        ("mixed-case extension", "GIT.Exe", Some(".COM;.EXE"), &["GIT.Exe"]),
        ("empty items", "tool", Some(";;.EXE;"), &["tool.EXE"]),
        ("dotless and lone dot", "tool", Some("EXE;.;.BAT"), &["tool.BAT"]),
        (
            "empty PATHEXT",
            "tool",
            Some(""),
            &["tool.COM", "tool.EXE", "tool.BAT", "tool.CMD"],
        ),
        (
            "all items skipped",
            "tool",
            Some("EXE;BAT"),
            &["tool.COM", "tool.EXE", "tool.BAT", "tool.CMD"],
        ),
        ("colon with extension rules", "C:tool", Some(".EXE"), &[]),
    ];

    for (case, name, pathext, expected) in cases {
        let actual = names_to_try(OsStr::new(name), pathext.map(OsStr::new));
        let expected: Vec<OsString> = expected.iter().map(|s| OsString::from(*s)).collect();
        assert_eq!(actual, expected, "{case}");
    }
}

#[cfg(any(unix, windows))]
#[test]
fn a_non_utf8_pathext_item_is_skipped() {
    #[cfg(unix)]
    let (mixed, invalid) = {
        use std::os::unix::ffi::OsStrExt;
        (
            OsStr::from_bytes(b"\xff.BAT;.EXE").to_owned(),
            OsStr::from_bytes(b"\xff.BAT").to_owned(),
        )
    };
    #[cfg(windows)]
    let (mixed, invalid) = {
        use std::os::windows::ffi::OsStringExt;
        (
            OsString::from_wide(&[0xD800, 46, 66, 65, 84, 59, 46, 69, 88, 69]),
            OsString::from_wide(&[0xD800, 46, 66, 65, 84]),
        )
    };
    let cases: &[(&str, &OsStr, &[&str])] = &[
        ("valid item after invalid item", &mixed, &["tool.EXE"]),
        ("only invalid item", &invalid, &["tool.COM", "tool.EXE", "tool.BAT", "tool.CMD"]),
    ];
    for (case, pathext, expected) in cases {
        let actual = names_to_try(OsStr::new("tool"), Some(pathext));
        let expected: Vec<OsString> = expected.iter().map(|s| OsString::from(*s)).collect();
        assert_eq!(actual, expected, "{case}");
    }
}
