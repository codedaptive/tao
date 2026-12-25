// codechi:test zit

use crate::base_copy_guard::BaseCopyGuard;
use crate::integration::link_folder::link_folder;
use std::fs;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;

struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

#[test]
fn base_copy_guard_removes_the_copy_and_never_follows_a_link() {
    let mut failed = Vec::new();
    for (name, armed, panics) in [("unwind", true, true), ("return", true, false), ("unarmed", false, false)] {
        let result = catch_unwind(AssertUnwindSafe(|| {
            let root =
                TempDir(std::env::temp_dir().join(format!("engines-zit-{}-base-guard-{name}", std::process::id())));
            fs::create_dir(&root.0).unwrap();
            let copy = root.0.join("copy");
            let outside = root.0.join("outside");
            fs::create_dir(&copy).unwrap();
            fs::create_dir(&outside).unwrap();
            let outside = fs::canonicalize(outside).unwrap();
            fs::write(outside.join("marker"), b"outside intact\n").unwrap();
            let result = catch_unwind(AssertUnwindSafe(|| {
                let mut sink = std::io::sink();
                let mut guard = BaseCopyGuard::new(crate::disk_ports::disk_ports().files, &mut sink);
                if armed {
                    let link = copy.join("linked");
                    link_folder(&outside, &link);
                    guard.links.push(link);
                    guard.copy = Some(copy.clone());
                }
                if panics { panic!("after arming"); }
            }));
            assert_eq!(result.is_err(), panics, "{name}");
            assert_eq!(copy.exists(), !armed, "{name}");
            assert_eq!(fs::read(outside.join("marker")).unwrap(), b"outside intact\n", "{name}");
        }));
        if result.is_err() { eprintln!("{name}: FAILED"); failed.push(name); }
        else { eprintln!("{name}: passed"); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn a_failed_link_removal_still_removes_the_copy_on_disk() {
    let root = TempDir(std::env::temp_dir().join(format!("engines-zit-{}-base-guard-failed-link", std::process::id())));
    fs::create_dir(&root.0).unwrap();
    let copy = root.0.join("copy");
    let outside = root.0.join("outside");
    fs::create_dir(&copy).unwrap();
    fs::create_dir(&outside).unwrap();
    let outside = fs::canonicalize(outside).unwrap();
    fs::write(outside.join("marker"), b"outside intact\n").unwrap();
    let linked = copy.join("linked");
    link_folder(&outside, &linked);
    let mut sink = Vec::new();
    let mut guard = BaseCopyGuard::new(crate::disk_ports::disk_ports().files, &mut sink);
    guard.links = vec![copy.join("missing"), linked];
    guard.copy = Some(copy.clone());
    drop(guard);
    assert!(fs::symlink_metadata(&copy).is_err());
    assert_eq!(fs::read(outside.join("marker")).unwrap(), b"outside intact\n");
    assert_eq!(sink, format!("cctao: cannot remove the base copy {}: no such file or folder\n", copy.display()).as_bytes());
}

#[test]
fn a_missing_copy_leaves_the_registered_link_alone() {
    let target = crate::entry::TempDir::write(&host::Disk, "missing-copy", "marker", "intact").unwrap();
    let root = TempDir(std::env::temp_dir().join(format!("engines-missing-copy-{}", std::process::id())));
    fs::create_dir(&root.0).unwrap();
    let link = root.0.join("link");
    link_folder(&target.path.canonicalize().unwrap(), &link);
    drop(BaseCopyGuard { copy: Some(root.0.join("missing")), links: vec![link.clone()], files: crate::disk_ports::disk_ports().files, sink: &mut std::io::sink() });
    assert_eq!(fs::read(link.join("marker")).unwrap(), b"intact");
}
