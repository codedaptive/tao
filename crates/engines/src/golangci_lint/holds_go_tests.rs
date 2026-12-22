// codechi:test zut
use super::holds_go;
use crate::fake_top::FAKE_TOP;
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn holds_go_cases() {
    let top = Path::new(FAKE_TOP);
    let files = FakeFiles::new()
        .with_file(top.join("plain/a.go"), b"")
        .with_file(top.join("hidden/_a.go"), b"")
        .with_file(top.join("hidden/.a.go"), b"")
        .with_file(top.join("tree/sub/pkg/a.go"), b"")
        .with_file(top.join("skipped/testdata/a.go"), b"")
        .with_file(top.join("skipped/vendor/a.go"), b"")
        .with_file(top.join("skipped/_x/a.go"), b"")
        .with_file(top.join("skipped/.x/a.go"), b"")
        .with_file(top.join("links/target/a.go"), b"")
        .with_link(top.join("links/sub/pkg"), "../target")
        .with_link(top.join("links/source.go"), "target/a.go");
    for (case, pattern, expected) in [
        ("plain", ".", true),
        ("hidden", ".", false),
        ("tree", "./sub/...", true),
        ("tree", "./sub", false),
        ("skipped", "./...", false),
        ("links", "./sub/...", false),
        ("links", ".", true),
    ] {
        assert_eq!(holds_go(&top.join(case), pattern, &files), expected, "{case}: {pattern}");
    }
}
