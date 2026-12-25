// codechi:test zut
use crate::held_or_why::held_or_why;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use std::path::Path;

#[test]
fn held_or_why_cases() {
    let files = FakeFiles::new().with_file("src/file", "text").with_file("src/bytes", b"\xff\xfe");
    let denied = FakeFiles::new()
        .with_file("src/file", "text")
        .with_failing_call(FilesOp::ReadText, 1, FileError::Other("permission denied".into()));
    let not_text = "src/bytes: cctao cannot read it: not UTF-8 text; exceptions go in the rule file";
    let refused = "src/file: cctao cannot read it: permission denied; exceptions go in the rule file";
    for (name, path, fs, want) in [
        ("present", "src/file", &files, Ok(Some("text"))),
        ("absent", "src/absent", &files, Ok(None)),
        ("folder", "src", &files, Ok(None)),
        ("not UTF-8", "src/bytes", &files, Err(not_text)),
        ("failing read", "src/file", &denied, Err(refused)),
    ] {
        assert_eq!(held_or_why(Path::new(path), fs), want.map(|text| text.map(String::from)).map_err(String::from), "{name}");
    }
}
