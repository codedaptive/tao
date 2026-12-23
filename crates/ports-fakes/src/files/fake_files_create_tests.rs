// codechi:test zut
use super::FakeFiles;
use ports::{FileError, Files};
use std::path::PathBuf;

#[test]
fn a_taken_temp_name_is_skipped() {
    #[cfg(windows)]
    let temp = PathBuf::from(r"C:\fake-temp");
    #[cfg(not(windows))]
    let temp = PathBuf::from("/fake-temp");
    let taken = temp.join("cctao-probe-0");
    let files = FakeFiles::new().with_file(&taken, "x");
    assert_eq!(files.make_temp_dir("probe"), Ok(temp.join("cctao-probe-1")));
    assert_eq!(files.read_text(&taken), Ok("x".to_owned()));
}

#[test]
fn temp_stems_reject_separators() {
    #[cfg(windows)]
    let parent = PathBuf::from(r"C:\fake-temp\cctao-a");
    #[cfg(not(windows))]
    let parent = PathBuf::from("/fake-temp/cctao-a");
    let mut failed = Vec::new();
    type Maker = fn(&FakeFiles, &str) -> Result<PathBuf, FileError>;
    let dir: Maker = FakeFiles::make_temp_dir;
    let file: Maker = |files, stem| files.make_temp_file(stem, "txt", b"data");
    for (stem, kind, make) in [
        ("a/b", "dir", dir),
        ("a/b", "file", file),
        #[cfg(windows)]
        (r"a\b", "dir", dir),
        #[cfg(windows)]
        (r"a\b", "file", file),
    ] {
        let files = FakeFiles::new().with_folder(&parent);
        let result = make(&files, stem);
        let entries = files.list(&parent);
        if result != Err(FileError::Outside) || entries != Ok(vec![]) {
            failed.push((stem, kind, result, entries));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
