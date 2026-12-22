// codechi:test zit
//! Unit tests for record_text.rs: one line per entry, in order, each written once; an entry whose path is not UTF-8 or
//! holds a newline, return or tab is left out, so parse_record (pure) reads back no injected entry. The round trip's
//! fixtures are absolute on each platform: on Windows each is under `C:` with `\` between names.

use std::path::PathBuf;

use super::record_text;
use crate::RecordEntry;

fn file(path: &str) -> RecordEntry {
    RecordEntry::File(PathBuf::from(path))
}

fn dir(path: &str) -> RecordEntry {
    RecordEntry::Dir(PathBuf::from(path))
}

#[test]
fn files_and_dirs_one_per_line_in_order() {
    let entries = [dir("/h/.local/bin"), file("/h/.local/bin/cctao"), dir("/h/.local/state")];
    assert_eq!(record_text(&entries), "dir /h/.local/bin\nfile /h/.local/bin/cctao\ndir /h/.local/state\n");
}

#[test]
fn a_repeat_is_written_once_where_it_first_appears() {
    let entries = [file("/h/a"), dir("/h/d"), file("/h/a"), dir("/h/d"), file("/h/b")];
    assert_eq!(record_text(&entries), "file /h/a\ndir /h/d\nfile /h/b\n");
}

#[test]
fn the_same_path_as_file_and_dir_is_two_lines() {
    assert_eq!(record_text(&[file("/h/x"), dir("/h/x")]), "file /h/x\ndir /h/x\n");
}

#[test]
fn nothing_is_empty_text() {
    assert_eq!(record_text(&[]), "");
}

#[test]
fn an_entry_whose_path_holds_a_newline_return_or_tab_is_not_written() {
    let entries = [file("/h/ok"), file("/h/a\nb"), dir("/h/c\rd"), file("/h/e\tf"), dir("/h/d")];
    assert_eq!(record_text(&entries), "file /h/ok\ndir /h/d\n");
}

/// `path`, written with `/`, as this platform's absolute path text.
fn native(path: &str) -> String {
    if cfg!(windows) { format!("C:{}", path.replace('/', "\\")) } else { path.to_string() }
}

/// A path that is not Unicode: `/h/` then a byte that is not UTF-8 on unix, an unpaired surrogate on Windows.
#[cfg(unix)]
fn not_unicode() -> PathBuf {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    PathBuf::from(OsStr::from_bytes(b"/h/\xff"))
}

/// A path that is not Unicode: `/h/` then a byte that is not UTF-8 on unix, an unpaired surrogate on Windows.
#[cfg(windows)]
fn not_unicode() -> PathBuf {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;

    PathBuf::from(OsString::from_wide(&[0x2F, 0x68, 0x2F, 0xD800]))
}

#[test]
fn an_injected_line_does_not_come_back_from_parse_record() {
    use super::parse_record;

    let [a, victim, ok, d] = ["/h/a", "/victim", "/h/ok", "/h/d"].map(native);
    let injected = [
        RecordEntry::File(PathBuf::from(format!("{a}\nfile {victim}"))),
        RecordEntry::Dir(PathBuf::from(format!("{a}\rdir {victim}"))),
        RecordEntry::File(PathBuf::from(format!("{a}\tfile {victim}"))),
    ];
    let (ok, d) = (RecordEntry::File(PathBuf::from(ok)), RecordEntry::Dir(PathBuf::from(d)));
    for entry in injected {
        let entries = [ok.clone(), entry.clone(), d.clone()];
        assert_eq!(parse_record(&record_text(&entries)), vec![ok.clone(), d.clone()], "{entry:?}");
    }
}

#[test]
fn an_entry_whose_path_is_not_utf8_is_not_written() {
    let lossy = not_unicode();
    let entries = [file("/h/ok"), RecordEntry::File(lossy.clone()), RecordEntry::Dir(lossy), dir("/h/d")];
    assert_eq!(record_text(&entries), "file /h/ok\ndir /h/d\n");
}
