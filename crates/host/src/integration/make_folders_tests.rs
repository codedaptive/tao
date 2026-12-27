// codechi:test zit
use crate::make_folders::make_folders;
use crate::Disk;
use ports::{FileError, FileInfo, FileKind, Files};
use std::cell::RefCell;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = Disk.remove_temp_dir(&self.0);
    }
}

#[test]
fn make_folders_looks_at_ancestors_only_to_name_not_found() {
    for (name, suffix, look, expected) in [
        ("missing-real", "new/.", "real", Err(FileError::NotFound)),
        ("missing-root-file", "new/.", "root-file", Err(FileError::NotAFolder)),
        ("missing-all-folders", "new/.", "folders", Err(FileError::NotFound)),
        ("existing-folder", "sub/.", "real", Ok(())),
        ("existing-file", "notes.txt/.", "real", Err(FileError::NotAFolder)),
        ("create-nested", "a/b", "real", Ok(())),
    ] {
        let root = Fixture(Disk.make_temp_dir("host-mkdirs-look").unwrap());
        fs::write(root.0.join("notes.txt"), b"hello\n").unwrap();
        fs::create_dir(root.0.join("sub")).unwrap();
        let path = PathBuf::from(format!("{}/{suffix}", root.0.display()));
        let calls = RefCell::new(Vec::new());
        let result = make_folders(&path, |p: &Path| {
            calls.borrow_mut().push(p.to_path_buf());
            let kind = match look {
                "real" => return Disk.read_info(p),
                "root-file" if p == root.0.as_path() => FileKind::File,
                "root-file" => return Err(FileError::NotFound),
                _ => FileKind::Folder,
            };
            Ok(FileInfo { kind, len: 0, identity: None, mode: None, reparse_point: false })
        });
        assert_eq!(result, expected, "{name}");
        let calls = calls.into_inner();
        match name {
            "missing-real" | "missing-all-folders" => {
                let new = root.0.join("new");
                assert_eq!(calls.first(), Some(&new), "{name}");
                assert!(calls.iter().all(|p| new.starts_with(p)), "{name}");
                assert_eq!(calls.iter().collect::<HashSet<_>>().len(), calls.len(), "{name}");
            }
            "missing-root-file" => assert_eq!(calls, vec![root.0.join("new"), root.0.clone()], "{name}"),
            _ => assert!(calls.is_empty(), "{name}"),
        }
        if suffix == "new/." {
            assert!(!root.0.join("new").exists(), "{name}");
        }
        if name == "create-nested" {
            assert!(root.0.join("a/b").is_dir(), "{name}");
        }
    }
}
