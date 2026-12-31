// codechi:test zut
use super::worker_jobs::worker_jobs;
use engines::EnvVars;
use std::ffi::OsString;

#[cfg(unix)]
fn non_unicode() -> OsString {
    std::os::unix::ffi::OsStringExt::from_vec(vec![b'4', 0xff])
}

#[cfg(windows)]
fn non_unicode() -> OsString {
    std::os::windows::ffi::OsStringExt::from_wide(&[0x34, 0xd800])
}

#[test]
fn worker_jobs_reads_a_positive_integer_and_warns_once_on_anything_else() {
    const WARNING: &str = "cctao: warning: CCTAO_JOBS must be a positive integer; using engine defaults\n";
    let valid = |label, value: &str, jobs| (label, Some(OsString::from(value)), Some(jobs), "");
    let invalid = |label, value: &str| (label, Some(OsString::from(value)), None, WARNING);
    let rows = [
        ("unset", None, None, ""),
        valid("one", "1", 1),
        valid("several digits", "128", 128),
        valid("leading zeroes", "007", 7),
        valid("largest", &usize::MAX.to_string(), usize::MAX),
        invalid("empty", ""),
        invalid("zero", "0"),
        invalid("only zeroes", "000"),
        invalid("plus sign", "+4"),
        invalid("minus sign", "-4"),
        invalid("leading space", " 4"),
        invalid("trailing newline", "4\n"),
        invalid("decimal point", "4.0"),
        invalid("letters", "secret-token"),
        invalid("non-ASCII digit", "\u{0664}"),
        invalid("overflow", &format!("{}0", usize::MAX)),
        ("non-Unicode", Some(non_unicode()), None, WARNING),
    ];
    for (label, value, expected, warning) in rows {
        let vars = EnvVars(value.into_iter().map(|value| ("CCTAO_JOBS".into(), value)).collect());
        let mut err = Vec::new();
        assert_eq!(worker_jobs(&vars, &mut err), expected, "{label}");
        assert_eq!(String::from_utf8_lossy(&err), warning, "{label}");
    }
}
