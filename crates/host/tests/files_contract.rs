// codechi:test zit
use host::Disk;
use ports::{FileError, Files};
use ports_fakes::{files_contract, ScenarioEntry};
use std::fs;
use std::path::{Path, PathBuf};

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn link(target: &Path, path: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, path).unwrap();
    #[cfg(windows)]
    if target.is_dir() {
        std::os::windows::fs::symlink_dir(target, path).unwrap();
    } else {
        std::os::windows::fs::symlink_file(target, path).unwrap();
    }
}

#[test]
fn disk_obeys_contract() {
    let fixture = Fixture(Disk.make_temp_dir("host-files").unwrap());
    files_contract(|scenario| {
        let root = fixture.0.canonicalize().unwrap();
        for (name, entry) in &scenario.entries {
            let path = root.join(name);
            match entry {
                ScenarioEntry::File(bytes) => fs::write(path, bytes).unwrap(),
                ScenarioEntry::Folder => fs::create_dir(path).unwrap(),
                ScenarioEntry::Link(target) => link(&root.join(target), &path),
            }
        }
        (Disk, root)
    });
}

#[test]
fn removal_leaves_link_targets_intact() {
    let fixture = Fixture(Disk.make_temp_dir("host-links").unwrap());
    let target = fixture.0.join("target");
    let tree = fixture.0.join("tree");
    fs::create_dir(&target).unwrap();
    fs::create_dir(&tree).unwrap();
    let file = target.join("sentinel");
    fs::write(&file, b"keep").unwrap();
    let alias = tree.join("alias");
    link(&target, &alias);
    link(&file, &tree.join("file"));
    assert_eq!(Disk.remove_temp_dir(&alias), Err(FileError::NotAFolder));
    assert_eq!(Disk.remove_temp_file(&target), Err(FileError::NotAFile));
    assert_eq!(Disk.remove_temp_dir(&tree), Ok(()));
    assert!(!tree.try_exists().unwrap());
    assert_eq!(fs::read(file).unwrap(), b"keep");
}
