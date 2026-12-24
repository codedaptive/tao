// codechi:test zut
//! ZUT for is_sql_source.rs: a file named with one of sqlfluff's stock SQL suffixes, in any case, is a source; any
//! other name is not.

use super::is_sql_source;
use std::ffi::OsStr;
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

#[test]
fn is_sql_source_cases() {
    let rows: &[(&str, &OsStr, bool)] = &[
        ("sql", OsStr::new("q.sql"), true),
        ("sql in a folder", OsStr::new("db/q.sql"), true),
        ("jinja sql", OsStr::new("models/q.sql.j2"), true),
        ("dml", OsStr::new("q.dml"), true),
        ("ddl", OsStr::new("q.ddl"), true),
        ("pkb", OsStr::new("q.pkb"), true),
        ("upper case", OsStr::new("Q.SQL"), true),
        ("mixed case jinja", OsStr::new("q.Sql.J2"), true),
        ("plain jinja", OsStr::new("q.j2"), false),
        ("sql in the middle", OsStr::new("q.sql.bak"), false),
        ("no extension", OsStr::new("sql"), false),
        ("another language", OsStr::new("q.py"), false),
        ("missing filename", OsStr::new(".."), false),
        #[cfg(unix)]
        ("non-UTF-8 filename", OsStr::from_bytes(b"bad\xff.sql"), false),
    ];
    for &(label, path, expected) in rows {
        assert_eq!(is_sql_source(Path::new(path)), expected, "{label}");
    }
}
