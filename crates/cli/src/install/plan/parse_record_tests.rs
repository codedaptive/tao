// codechi:test zit
//! Unit tests for parse_record.rs: the record's lines back to entries; other lines skipped; repeats once. The fixtures are
//! absolute on each platform: on Windows each is under `C:` with `\` between names.

use std::path::PathBuf;

use super::{parse_record, record_text};
use crate::RecordEntry;

/// `path`, written with `/`, as this platform's absolute path text.
fn native(path: &str) -> String {
    if cfg!(windows) { format!("C:{}", path.replace('/', "\\")) } else { path.to_string() }
}

fn file(path: &str) -> RecordEntry {
    RecordEntry::File(PathBuf::from(native(path)))
}

fn dir(path: &str) -> RecordEntry {
    RecordEntry::Dir(PathBuf::from(native(path)))
}

#[test]
fn reads_files_and_dirs_in_order() {
    let [bin, cctao, state] = ["/h/.local/bin", "/h/.local/bin/cctao", "/h/.local/state"].map(native);
    let text = format!("dir {bin}\nfile {cctao}\ndir {state}\n");
    assert_eq!(parse_record(&text), vec![dir("/h/.local/bin"), file("/h/.local/bin/cctao"), dir("/h/.local/state")]);
}

#[test]
fn a_path_with_spaces_is_kept_whole() {
    let text = format!("file {}\n", native("/h/My Files/SKILL.md"));
    assert_eq!(parse_record(&text), vec![file("/h/My Files/SKILL.md")]);
}

#[test]
fn unknown_empty_and_relative_lines_are_skipped() {
    let [cctao, a, b] = ["/h/cctao", "/h/a", "/h/b"].map(native);
    let text = format!("\nlnk {cctao}\nfile\nfile \nfile relative/x\ndir ../up\nFILE {a}\nfile {b}\n");
    assert_eq!(parse_record(&text), vec![file("/h/b")]);
    let [tm, bin] = ["/h/tm", "/h/bin"].map(native);
    assert_eq!(
        parse_record(&format!("file {cctao}\nlink {tm}\t{cctao}\ndir {bin}\n")),
        vec![file("/h/cctao"), dir("/h/bin")]
    );
}

#[test]
fn a_repeat_is_read_once() {
    let [a, d] = ["/h/a", "/h/d"].map(native);
    assert_eq!(parse_record(&format!("file {a}\nfile {a}\ndir {d}\nfile {a}\n")), vec![file("/h/a"), dir("/h/d")]);
}

#[test]
fn a_last_line_without_newline_is_read() {
    assert_eq!(parse_record(&format!("dir {}", native("/h/d"))), vec![dir("/h/d")]);
}

#[test]
fn record_text_reads_back_unchanged() {
    let cases = [
        vec![],
        vec![file("/a")],
        vec![dir("/h/.local/state/cctao"), file("/h/.local/state/cctao/installed")],
        vec![file("/x y/z"), dir("/x y"), file("/q")],
    ];
    for entries in cases {
        assert_eq!(parse_record(&record_text(&entries)), entries);
    }
}
