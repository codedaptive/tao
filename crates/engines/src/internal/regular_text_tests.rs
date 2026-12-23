// codechi:test zut
use crate::regular_text::regular_text;
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn regular_text_cases() {
    let files = FakeFiles::new().with_file("src/file", b"a\xffb").with_link("src/alias", "file");
    for (path, text) in [("src/alias", Some("a\u{fffd}b")), ("src", None), ("missing", None)] {
        assert_eq!(regular_text(Path::new(path), &files).as_deref(), text, "{path}");
    }
}
