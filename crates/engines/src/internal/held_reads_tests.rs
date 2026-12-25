// codechi:test zut
use crate::held_reads::held_reads;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use std::path::PathBuf;

#[test]
fn held_reads_cases() {
    let files = FakeFiles::new()
        .with_file("src/b", "text")
        .with_file("src/a", "")
        .with_file("src/bytes", b"\xff\xfe")
        .with_file("src/more", b"\xff\xfe");
    let denied = FakeFiles::new()
        .with_file("src/b", "text")
        .with_file("src/a", "")
        .with_failing_call(FilesOp::ReadText, 2, FileError::Other("permission denied".into()));
    let rows: [(&str, &[&str], &FakeFiles, Result<&[&str], &str>); 5] = [
        ("in the order given", &["src/b", "src/a"], &files, Ok(&["src/b", "src/a"])),
        ("absent and a folder are dropped", &["src/absent", "src/b", "src"], &files, Ok(&["src/b"])),
        ("no paths", &[], &files, Ok(&[])),
        ("the first unreadable file", &["src/b", "src/bytes", "src/more"], &files,
            Err("src/bytes: cctao cannot read it: not UTF-8 text; exceptions go in the rule file")),
        ("failing read", &["src/b", "src/a"], &denied,
            Err("src/a: cctao cannot read it: permission denied; exceptions go in the rule file")),
    ];
    for (name, paths, fs, want) in rows {
        let want = want.map(|held| held.iter().map(PathBuf::from).collect::<Vec<_>>()).map_err(String::from);
        assert_eq!(held_reads(paths.iter().map(PathBuf::from), fs), want, "{name}");
    }
}
