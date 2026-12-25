// codechi:test zut
use crate::held_text::held_text;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use std::path::Path;

#[test]
fn held_text_cases() {
    let files = FakeFiles::new()
        .with_file("src/file", "text")
        .with_link("src/dangling", "gone")
        .with_file("src/bytes", [0xff, 0xfe, b'x']);
    let blocked = FakeFiles::new()
        .with_file("src/blocked", "text")
        .with_failing_call(FilesOp::ReadText, 1, FileError::Other("permission denied".into()));
    let mut failed = Vec::new();
    for (name, path, fs, want) in [
        ("file", "src/file", &files, Ok(Some("text".to_string()))),
        ("absent", "src/absent", &files, Ok(None)),
        ("folder", "src", &files, Ok(None)),
        ("dangling link", "src/dangling", &files, Ok(None)),
        ("not UTF-8", "src/bytes", &files, Err(FileError::NotText)),
        ("read error", "src/blocked", &blocked, Err(FileError::Other("permission denied".into()))),
    ] {
        let got = held_text(Path::new(path), fs);
        if got != want {
            eprintln!("{name}: got {got:?}, expected {want:?}");
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
