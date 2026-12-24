// codechi:test zut
use super::{FakeFiles, FilesOp, ScenarioEntry};
use ports::{FileError, Files};
use std::path::PathBuf;

#[test]
fn append_checks_the_entry_after_the_look() {
    #[cfg(windows)]
    let root = PathBuf::from(r"C:\fake\root");
    #[cfg(not(windows))]
    let root = PathBuf::from("/fake/root");
    let path = root.join("file");
    let replacement = Some(Some(ScenarioEntry::File(b"new".to_vec())));
    let link = Some(Some(ScenarioEntry::Link("target".into())));
    let file = Some(ScenarioEntry::File(b"old".to_vec()));
    let folder = Some(ScenarioEntry::Folder);
    for (name, initial, change, result, contents) in [
        ("file replaced", file.clone(), replacement.clone(), Err(FileError::Changed), Ok(b"new".to_vec())),
        ("link replaced file", file.clone(), link.clone(), Err(FileError::Link), Ok(b"target".to_vec())),
        ("folder replaced file", file.clone(), Some(folder.clone()), Err(FileError::NotAFile), Err(FileError::NotAFile)),
        ("file replaced folder", folder, replacement.clone(), Err(FileError::NotAFile), Ok(b"new".to_vec())),
        ("file removed", file.clone(), Some(None), Err(FileError::NotFound), Err(FileError::NotFound)),
        ("file appeared", None, replacement, Err(FileError::Exists), Ok(b"new".to_vec())),
        ("link appeared", None, link, Err(FileError::Exists), Ok(b"target".to_vec())),
        ("folder appeared", None, Some(Some(ScenarioEntry::Folder)), Err(FileError::Exists), Err(FileError::NotAFile)),
        ("unchanged", file, None, Ok(()), Ok(b"old+".to_vec())),
    ] {
        let files = FakeFiles::new().with_file(root.join("target"), b"target");
        let mut files = match initial {
            Some(ScenarioEntry::File(bytes)) => files.with_file(&path, bytes),
            Some(ScenarioEntry::Folder) => files.with_folder(&path),
            Some(ScenarioEntry::Link(target)) => files.with_link(&path, target),
            None => files,
        };
        if let Some(entry) = change {
            files = files.with_change_after(FilesOp::Append, 1, &path, entry);
        }
        assert_eq!(files.append(&path, b"+"), result, "{name}");
        assert_eq!(files.read_bytes(&path), contents, "{name}");
    }
}
