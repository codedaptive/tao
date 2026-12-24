// codechi:test zit
use crate::append_file::append_file;
use crate::Disk;
use ports::{FileError, Files};
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = Disk.remove_temp_dir(&self.0);
    }
}

#[test]
fn append_file_refuses_a_swap_after_the_look() {
    for (name, expected) in [
        ("unchanged", Ok(())),
        ("link", Err(FileError::Link)),
        #[cfg(unix)]
        ("file", Err(FileError::Changed)),
        ("folder", Err(FileError::NotAFile)),
        ("removed", Err(FileError::NotFound)),
        ("appeared", Err(FileError::Exists)),
        ("folder appeared", Err(FileError::Exists)),
        #[cfg(unix)]
        ("link appeared", Err(FileError::Exists)),
    ] {
        let root = Fixture(Disk.make_temp_dir("host-append-look").unwrap());
        let path = root.0.join("t");
        let sub = root.0.join("sub");
        if !matches!(name, "appeared" | "folder appeared" | "link appeared") {
            fs::write(&path, b"a").unwrap();
        }
        fs::create_dir(&sub).unwrap();
        if name == "file" {
            fs::write(root.0.join("other"), b"x").unwrap();
        }
        let calls = RefCell::new(Vec::new());
        let result = append_file(&path, b"b", |p| {
            calls.borrow_mut().push(p.to_path_buf());
            let metadata = p.symlink_metadata();
            match name {
                "link" => {
                    fs::remove_file(p).unwrap();
                    Disk.make_link(&sub, p).unwrap();
                }
                "file" => fs::rename(root.0.join("other"), p).unwrap(),
                "folder" => {
                    fs::remove_file(p).unwrap();
                    fs::create_dir(p).unwrap();
                }
                "removed" => fs::remove_file(p).unwrap(),
                "appeared" => fs::write(p, b"x").unwrap(),
                "folder appeared" => fs::create_dir(p).unwrap(),
                #[cfg(unix)]
                "link appeared" => std::os::unix::fs::symlink(&sub, p).unwrap(),
                _ => {}
            }
            metadata
        });
        assert_eq!(result, expected, "{name}");
        assert_eq!(calls.into_inner(), vec![path.clone()], "{name}");
        match name {
            "unchanged" => assert_eq!(fs::read(&path).unwrap(), b"ab", "{name}"),
            "link" => assert_eq!(fs::read_dir(&sub).unwrap().count(), 0, "{name}"),
            "file" | "appeared" => assert_eq!(fs::read(&path).unwrap(), b"x", "{name}"),
            "removed" => assert!(!path.try_exists().unwrap(), "{name}"),
            "folder" => assert!(path.is_dir(), "{name}"),
            "folder appeared" => {
                assert!(path.symlink_metadata().unwrap().is_dir(), "{name}");
                assert_eq!(fs::read_dir(&path).unwrap().count(), 0, "{name}");
            }
            #[cfg(unix)]
            "link appeared" => {
                assert!(path.is_symlink(), "{name}");
                assert_eq!(fs::read_dir(&sub).unwrap().count(), 0, "{name}");
            }
            _ => unreachable!(),
        }
    }
}
