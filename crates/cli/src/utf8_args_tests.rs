// codechi:test zut
use super::utf8_args::utf8_args;
#[cfg(unix)]
use crate::UsageError;
use std::ffi::OsString;

#[test]
fn utf8_args_preserves_text_or_reports_first_invalid_argument() {
    #[cfg(unix)]
    let bad = {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        OsStr::from_bytes(b"\xff").to_os_string()
    };
    #[cfg(unix)]
    let error = UsageError {
        what: "argument 2 is not valid UTF-8".to_string(),
        fix: "Give argument 2 as UTF-8 text (rename a file whose name is not UTF-8), then run the command again.".to_string(),
    };
    let rows = [
        ("valid", vec![OsString::from("check"), OsString::from("café"), OsString::from("file")],
            Ok(vec!["check".to_string(), "café".to_string(), "file".to_string()])),
        #[cfg(unix)]
        ("invalid second", vec![OsString::from("check"), bad.clone(), OsString::from("file")], Err(error.clone())),
        #[cfg(unix)]
        ("first of two invalid", vec![OsString::from("check"), bad.clone(), bad], Err(error)),
    ];
    for (case, args, expected) in rows {
        assert_eq!(utf8_args(args), expected, "{case}");
    }
}
