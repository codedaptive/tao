// codechi:test zit
use host::Disk;
use ports::Files;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

struct Place(PathBuf);

impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn taken_temp_names_are_skipped_on_disk() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let pid = std::process::id();
    let temp_dir = std::env::temp_dir();
    for (kind, taken_number, created_number) in [("folder", 0, 1), ("file", 2, 3)] {
        let stem = format!("host-collision-{nonce}-{kind}");
        let suffix = if kind == "file" { ".txt" } else { "" };
        let taken_path = temp_dir.join(format!("cctao-{stem}-{pid}-{taken_number}{suffix}"));
        if kind == "folder" {
            fs::create_dir(&taken_path).unwrap();
        } else {
            fs::OpenOptions::new().write(true).create_new(true).open(&taken_path).unwrap().write_all(b"old").unwrap();
        }
        let taken = Place(taken_path);
        let created = Place(if kind == "folder" {
            Disk.make_temp_dir(&stem).unwrap()
        } else {
            Disk.make_temp_file(&stem, "txt", b"new").unwrap()
        });
        assert_eq!(created.0, temp_dir.join(format!("cctao-{stem}-{pid}-{created_number}{suffix}")), "{kind}");
        if kind == "folder" {
            assert!(taken.0.is_dir());
            assert!(fs::read_dir(&taken.0).unwrap().next().is_none());
        } else {
            assert_eq!(fs::read(&taken.0).unwrap(), b"old");
            assert_eq!(fs::read(&created.0).unwrap(), b"new");
        }
    }
    #[cfg(unix)]
    for (kind, taken_number, created_number) in [("folder", 4, 5), ("file", 6, 7)] {
        let stem = format!("host-collision-{nonce}-link-{kind}");
        let suffix = if kind == "file" { ".txt" } else { "" };
        let target = temp_dir.join(format!("cctao-{stem}-target"));
        let taken_path = temp_dir.join(format!("cctao-{stem}-{pid}-{taken_number}{suffix}"));
        std::os::unix::fs::symlink(&target, &taken_path).unwrap();
        let taken = Place(taken_path);
        let created = Place(if kind == "folder" {
            Disk.make_temp_dir(&stem).unwrap()
        } else {
            Disk.make_temp_file(&stem, "txt", b"new").unwrap()
        });
        assert_eq!(created.0, temp_dir.join(format!("cctao-{stem}-{pid}-{created_number}{suffix}")), "link {kind}");
        assert_eq!(fs::read_link(&taken.0).unwrap(), target, "link {kind} target");
        assert!(!target.exists(), "link {kind} target still missing");
    }
}
