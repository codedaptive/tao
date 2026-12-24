// codechi:test zut
use super::exclude_arg::exclude_arg;
use std::ffi::OsString;
use std::path::PathBuf;

#[test]
fn exclude_arg_encodes_paths_or_reports_unrepresentable_input() {
    let cases = [
        ("empty", vec![], Ok(None)),
        ("file then folder", vec![(PathBuf::from("/r/gen/out.py"), false), (PathBuf::from("/r/.venv"), true)], Ok(Some(OsString::from("--exclude=/r/gen/out.p[y],/r/.venv/*")))),
        ("multibyte ending", vec![(PathBuf::from("/r/café"), false)], Ok(Some(OsString::from("--exclude=/r/caf[é]")))),
        ("exactly 98304 bytes", vec![(PathBuf::from("a".repeat(98292)), true)], Ok(Some(OsString::from(format!("--exclude={}/*", "a".repeat(98292)))))),
        ("folder", vec![(PathBuf::from("/r/.venv"), true)], Ok(Some(OsString::from("--exclude=/r/.venv/*")))),
        ("folder and file", vec![(PathBuf::from("/r/.venv"), true), (PathBuf::from("/r/gen/out.py"), false)], Ok(Some(OsString::from("--exclude=/r/.venv/*,/r/gen/out.p[y]")))),
        ("metacharacters", vec![(PathBuf::from("/r/a[*?.py"), false)], Ok(Some(OsString::from("--exclude=/r/a[[][*][?].p[y]")))),
        ("windows paths", vec![(PathBuf::from(r"C:\r\.venv"), true), (PathBuf::from(r"C:\r\gen\out.py"), false)], Ok(Some(OsString::from(r"--exclude=C:\r\.venv/*,C:\r\gen\out.p[y]")))),
        ("windows verbatim paths", vec![(PathBuf::from(r"\\?\C:\r\.venv"), true), (PathBuf::from(r"\\?\C:\r\gen\out.py"), false)], Ok(Some(OsString::from(r"--exclude=C:\r\.venv/*,C:\r\gen\out.p[y]")))),
    ];
    let mut failed = Vec::new();
    for (name, entries, expected) in cases {
        if std::panic::catch_unwind(|| assert_eq!(exclude_arg(&entries), expected, "{name}")).is_err() { failed.push(name); }
    }
    for (name, entries, tokens) in [
        ("comma", vec![(PathBuf::from("/r/a,b.py"), false)], vec!["/r/a,b.py"]),
        ("comma, windows verbatim", vec![(PathBuf::from(r"\\?\C:\r\a,b.py"), false)], vec![r"C:\r\a,b.py"]),
        ("too long", vec![(PathBuf::from(format!("/r/{}.py", "a".repeat(98304))), false)], vec!["too many", "git-ignored", "Python", "folder"]),
    ] {
        let result = std::panic::catch_unwind(|| {
            let error = exclude_arg(&entries).unwrap_err();
            for token in tokens { assert!(error.contains(token), "{name}: {error:?} lacks {token:?}"); }
        });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

/// A path that is not Unicode: its bytes go through on Unix; on Windows it is Err naming the path.
#[test]
fn exclude_arg_of_a_path_not_unicode() {
    let got = exclude_arg(&[(crate::not_unicode_path::not_unicode_path("/r/", ".py"), false)]);
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        assert_eq!(got, Ok(Some(OsString::from_vec(b"--exclude=/r/\xff.p[y]".to_vec()))));
    }
    #[cfg(windows)]
    assert_eq!(
        got,
        Err("cannot leave the git-ignored path /r/\u{fffd}.py out of vulture's scan: off unix, cctao builds vulture's --exclude only from UTF-8 paths".to_string())
    );
}
