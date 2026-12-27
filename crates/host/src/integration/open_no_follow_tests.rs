// codechi:test zit
use crate::open_no_follow::open_no_follow;
use crate::Disk;
use ports::{FileError, FileInfo, FileKind, Files};
use std::cell::RefCell;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = Disk.remove_temp_dir(&self.0);
    }
}

#[test]
fn open_no_follow_looks_again_only_to_name_a_marked_refusal() {
    let fixture = Fixture(Disk.make_temp_dir("host-open-look").unwrap());
    let root = fixture.0.canonicalize().unwrap();
    fs::write(root.join("notes.txt"), b"hello\n").unwrap();
    fs::create_dir(root.join("sub")).unwrap();
    Disk.make_link(&root.join("sub"), &root.join("sub-link")).unwrap();
    let info = |kind| FileInfo { kind, len: 0, identity: None, mode: None, reparse_point: false };
    for (name, suffix, answer, expected, looks) in [
        ("marked-link-real", "sub-link/", None, Err(FileError::Link), 1),
        ("marked-link-not-folder", "sub-link/", Some(Err(FileError::NotAFolder)), Err(FileError::NotAFolder), 1),
        ("marked-link-folder", "sub-link/", Some(Ok(info(FileKind::Folder))), Err(FileError::Link), 1),
        ("marked-link-file", "sub-link/", Some(Ok(info(FileKind::File))), Err(FileError::Link), 1),
        ("link", "sub-link", None, Err(FileError::Link), 0),
        ("file", "notes.txt", None, Ok(b"hello\n".to_vec()), 0),
        ("marked-file", "notes.txt/", None, Err(FileError::NotAFolder), 0),
    ] {
        let path = PathBuf::from(format!("{}{}{suffix}", root.display(), std::path::MAIN_SEPARATOR));
        let calls = RefCell::new(Vec::new());
        let result = open_no_follow(&root, &path, |p: &Path| {
            calls.borrow_mut().push(p.to_path_buf());
            answer.clone().unwrap_or_else(|| Disk.read_info(p))
        })
        .map(|mut file| {
            let mut bytes = Vec::new();
            file.read_to_end(&mut bytes).unwrap();
            bytes
        });
        assert_eq!(result, expected, "{name}");
        let calls = calls.into_inner();
        assert_eq!(calls.len(), looks, "{name}");
        if looks == 1 {
            assert_eq!(calls[0].as_os_str(), path.as_os_str(), "{name}");
        }
    }
}
