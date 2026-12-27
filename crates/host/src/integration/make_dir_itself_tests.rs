// codechi:test zit
use crate::make_dir_itself::make_dir_itself;
use crate::Disk;
use ports::{FileError, FileInfo, FileKind, Files};
use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = Disk.remove_temp_dir(&self.0);
    }
}

#[test]
fn make_dir_itself_looks_again_only_to_name_a_refusal() {
    let info = |kind| FileInfo { kind, len: 0, identity: None, mode: None, reparse_point: false };
    for (name, suffix, answer, expected, looked) in [
        ("marked-file-real", "notes.txt/", None, Err(FileError::NotAFolder), Some("notes.txt")),
        ("marked-file-folder", "notes.txt/", Some(info(FileKind::Folder)), Err(FileError::Exists), Some("notes.txt")),
        ("marked-folder-real", "sub/", None, Err(FileError::Exists), Some("sub")),
        ("marked-folder-file", "sub/", Some(info(FileKind::File)), Err(FileError::NotAFolder), Some("sub")),
        ("missing-parent-real", "missing/new", None, Err(FileError::NotFound), Some("missing")),
        ("missing-parent-file", "missing/new", Some(info(FileKind::File)), Err(FileError::NotAFolder), Some("missing")),
        ("unmarked-folder", "sub", None, Err(FileError::Exists), None),
        ("fresh", "fresh", None, Ok(()), None),
    ] {
        let root = Fixture(Disk.make_temp_dir("host-mkdir-look").unwrap());
        fs::write(root.0.join("notes.txt"), b"hello\n").unwrap();
        fs::create_dir(root.0.join("sub")).unwrap();
        let path = PathBuf::from(format!("{}{}{suffix}", root.0.display(), std::path::MAIN_SEPARATOR));
        let calls = RefCell::new(Vec::new());
        let result = make_dir_itself(&path, |p: &Path| {
            calls.borrow_mut().push(p.to_path_buf());
            answer.map_or_else(|| Disk.read_info(p), Ok)
        });
        assert_eq!(result, expected, "{name}");
        let calls = calls.into_inner();
        assert_eq!(calls.len(), usize::from(looked.is_some()), "{name}");
        if let Some(expected_path) = looked {
            assert_eq!(calls[0].as_os_str(), root.0.join(expected_path).as_os_str(), "{name}");
        }
        if suffix == "missing/new" {
            assert!(!root.0.join("missing/new").exists(), "{name}");
        }
        if name == "fresh" {
            assert!(root.0.join("fresh").is_dir(), "{name}");
        }
    }
}
