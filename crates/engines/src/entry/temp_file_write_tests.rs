// codechi:test zut
use super::TempFile;
use ports::Files;
use ports_fakes::FakeFiles;

#[test]
fn write_creates_distinct_files_with_the_given_text() {
    let files = FakeFiles::new();
    let first = TempFile::write(&files, "config", "txt", "first text").ok().unwrap();
    let second = TempFile::write(&files, "config", "txt", "second text").ok().unwrap();

    assert_ne!(first.path, second.path);
    for (path, text) in [(&first.path, "first text"), (&second.path, "second text")] {
        assert_eq!(files.read_text(path).as_deref(), Ok(text), "{path:?}");
    }
}
