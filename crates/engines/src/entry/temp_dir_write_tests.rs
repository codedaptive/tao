// codechi:test zut
use super::TempDir;
use ports::{DirEntry, FileError, FileKind, Files};
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn write_creates_one_named_file_and_cleans_up_invalid_names() {
    let files = FakeFiles::new();
    let temp = TempDir::write(&files, "config", "settings.toml", "the text").ok().unwrap();
    assert_eq!(files.list(&temp.path), Ok(vec![DirEntry { name: "settings.toml".into(), kind: FileKind::File }]));
    assert_eq!(files.read_text(&temp.path.join("settings.toml")).as_deref(), Ok("the text"));
    drop(temp);

    #[cfg(windows)]
    let root = Path::new(r"C:\fake-temp");
    #[cfg(not(windows))]
    let root = Path::new("/fake-temp");
    #[cfg(windows)]
    let absolute = r"C:\outside";
    #[cfg(not(windows))]
    let absolute = "/outside";
    let mut failed = Vec::new();
    for name in [".", "", "a/b", "../x", absolute] {
        let error = TempDir::write(&files, "config", name, "the text").err();
        let entries = files.list(root);
        if error != Some(FileError::Outside) || entries != Ok(vec![]) {
            failed.push((name, error, entries));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
