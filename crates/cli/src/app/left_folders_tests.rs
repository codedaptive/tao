// codechi:test zut
use super::left_folders::left_folders;
use crate::RecordEntry::{Dir, File};
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use std::path::Path;

#[test]
fn left_folders_rows() {
    let root = Path::new(if cfg!(windows) { r"C:\" } else { "/" });
    let bin = root.join("bin");
    let app = root.join("app");
    let state = root.join("state");
    let entries = [Dir(bin.clone()), File(bin.join("cctao")), Dir(app.clone())];
    let fallback = Some(state.as_path());
    for (case, files, default, expected) in [
        ("present", FakeFiles::new().with_folder(&app).with_folder(&bin), fallback, vec![&bin, &app]),
        ("missing", FakeFiles::new().with_folder(&app), None, vec![&app]),
        (
            "present file skipped",
            FakeFiles::new().with_folder(&bin).with_file(bin.join("cctao"), "binary"),
            None,
            vec![&bin],
        ),
        (
            "unreadable",
            FakeFiles::new().with_failing_call(FilesOp::ReadLinkInfo, 1, FileError::Other("denied".into())),
            None,
            vec![&bin],
        ),
        ("none left, state folder", FakeFiles::new(), fallback, vec![&state]),
        ("none left, no fallback", FakeFiles::new(), None, vec![]),
    ] {
        assert_eq!(left_folders(&files, &entries, default), expected, "{case}");
    }
}
