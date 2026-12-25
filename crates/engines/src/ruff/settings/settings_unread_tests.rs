// codechi:test zut
use super::settings_unread;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use std::path::Path;

#[test]
fn settings_unread_names_the_first_unreadable_file_of_the_chain() {
    let start = |text: &str| FakeFiles::new().with_file("ruff.toml", text);
    let mut failed = Vec::new();
    for (name, files, want) in [
        ("readable", start("[lint]\nselect = ['E']"), None),
        ("absent", FakeFiles::new(), None),
        ("read error", start("").with_failing_call(FilesOp::ReadText, 1, FileError::Other("permission denied".into())),
            Some("ruff.toml: cctao cannot read it: permission denied; exceptions go in the rule file")),
        ("not UTF-8", FakeFiles::new().with_file("ruff.toml", [0xff, 0xfe, b'x']),
            Some("ruff.toml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file")),
        ("extended file not UTF-8", start("extend = 'base.toml'").with_file("base.toml", [0xff, 0xfe, b'x']),
            Some("base.toml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file")),
        ("extended file missing", start("extend = 'missing.toml'"), None),
        ("malformed", start("not = [valid"), None),
    ] {
        let got = settings_unread(Path::new("ruff.toml"), &files);
        if got.as_deref() != want {
            eprintln!("{name}: got {got:?}, expected {want:?}");
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
