// codechi:test zut
use crate::regular_text::regular_text;
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn regular_text_cases() {
    let files = FakeFiles::new().with_file("src/file", b"a\xffb").with_link("src/alias", "file");
    let unreadable = FakeFiles::new().with_file("src/blocked", b"text")
        .with_failing_call(ports_fakes::FilesOp::ReadBytes, 1, ports::FileError::Other("denied".into()));
    for (path, fs, text) in [
        ("src/alias", &files, Some("a\u{fffd}b")),
        ("src", &files, None),
        ("missing", &files, None),
        ("src/blocked", &unreadable, None),
    ] {
        assert_eq!(regular_text(Path::new(path), fs).as_deref(), text, "{path}");
    }
}
