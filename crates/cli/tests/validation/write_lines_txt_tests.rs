// codechi:test zit
//! Unit tests for write_lines_txt.rs: rows written, a stale file removed, no file left alone; each in a throwaway folder.

use std::fs;

use crate::temp_home::TempHome;
use crate::write_lines_txt::write_lines_txt;

#[test]
fn write_lines_txt_writes_rows_or_removes_a_stale_file() {
    let rows = ["ruff|0.9|0.9.1|0.9".to_string(), "ting||none|untested".to_string()];
    let cases: [(&str, Option<&str>, Option<&[String]>, Option<&str>); 3] = [
        ("rows given", None, Some(&rows), Some("ruff|0.9|0.9.1|0.9\nting||none|untested\n")),
        ("none, stale file", Some("clippy|1.80|1.80.0|1.80\n"), None, None),
        ("none, no file", None, None, None),
    ];
    for (case, stale, given, want) in cases {
        let parts = TempHome::new();
        let lines_txt = parts.path().join("00-lines.txt");
        if let Some(stale) = stale {
            fs::write(&lines_txt, stale).expect("write the stale 00-lines.txt");
        }
        write_lines_txt(parts.path(), given);
        assert_eq!(fs::read_to_string(&lines_txt).ok().as_deref(), want, "{case}");
    }
}
