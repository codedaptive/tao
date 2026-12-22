// codechi:test zut
//! Unit tests for detekt_code.rs: on Windows a 1 with detekt's closing `Analysis failed` line and a report is 2; every other
//! code, and every code off Windows, as given. Both platforms' rows run everywhere.

use super::detekt_code;

#[test]
fn detekt_code_cases() {
    let closed = "1 kotlin file was analyzed.\nsrc/Demo.kt:4:20: magic [MagicNumber]\n\r\nAnalysis failed with 1 weighted issues.\r\n";
    let crashed = "java.lang.IllegalArgumentException: Rule 'AbsentOrWrongFileLicense': License template file not found\n";
    let rows: [(&str, Option<i32>, &str, bool, bool, Option<i32>); 9] = [
        ("windows: 1, the closing line and a report is 2", Some(1), closed, true, true, Some(2)),
        ("windows: 1 with the closing line but no report stays 1", Some(1), closed, false, true, Some(1)),
        ("windows: 1 with a report but no closing line stays 1", Some(1), crashed, true, true, Some(1)),
        ("windows: 0 stays 0", Some(0), "1 kotlin file was analyzed.\n", true, true, Some(0)),
        ("windows: 3 stays 3", Some(3), closed, true, true, Some(3)),
        ("windows: no code stays none", None, closed, true, true, None),
        ("windows: a 2 stays 2", Some(2), closed, true, true, Some(2)),
        ("unix: 1 with the closing line and a report stays 1", Some(1), closed, true, false, Some(1)),
        ("unix: 2 stays 2", Some(2), closed, true, false, Some(2)),
    ];
    let mut failed = Vec::new();
    for (name, code, console, report, windows, want) in rows {
        if detekt_code(code, console.as_bytes(), report, windows) != want {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
