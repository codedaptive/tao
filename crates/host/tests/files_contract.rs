// codechi:test zit
use host::Disk;
use ports::{FileError, Files};
use ports_fakes::{files_contract, ScenarioEntry};
use std::fs;
use std::path::{Path, PathBuf};

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

struct Fixture {
    root: PathBuf,
    #[cfg(unix)]
    locked: Vec<PathBuf>,
}

impl Fixture {
    fn new(prefix: &str) -> Self {
        Self {
            root: Disk.make_temp_dir(prefix).unwrap(),
            #[cfg(unix)]
            locked: Vec::new(),
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        #[cfg(unix)]
        for path in &self.locked {
            let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o755));
        }
        let _ = fs::remove_dir_all(&self.root);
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
    let fixture = &mut Fixture::new("host-files");
    #[cfg(unix)]
    let mut made_root = None;
    files_contract(cfg!(windows), |scenario| {
        let root = fixture.root.canonicalize().unwrap();
        #[cfg(unix)]
        { made_root = Some(root.clone()); }
        for (name, entry) in &scenario.entries {
            let path = root.join(name);
            match entry {
                ScenarioEntry::File(bytes) => fs::write(path, bytes).unwrap(),
                ScenarioEntry::Folder => fs::create_dir(path).unwrap(),
                ScenarioEntry::Link(target) if scenario.junctions.contains(name) => {
                    Disk.make_link(&root.join(target), &path).unwrap();
                }
                ScenarioEntry::Link(target) => link(&root.join(target), &path),
            }
        }
        for (name, existing) in &scenario.hard_links {
            fs::hard_link(root.join(existing), root.join(name)).unwrap();
        }
        #[cfg(unix)]
        {
            use std::ffi::CString;
            use std::os::unix::ffi::OsStrExt;

            for name in &scenario.fifos {
                let path = CString::new(root.join(name).as_os_str().as_bytes()).unwrap();
                // SAFETY: path owns a NUL-terminated string for the duration of mkfifo.
                assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o600) }, 0);
                fs::set_permissions(root.join(name), fs::Permissions::from_mode(0o600)).unwrap();
            }
            fixture.locked = scenario.unreadable_folders.iter().map(|name| root.join(name)).collect();
            fixture.locked.sort();
            for path in fixture.locked.iter().rev() {
                fs::set_permissions(path, fs::Permissions::from_mode(0o000)).unwrap();
            }
        }
        (Disk, root)
    });
    #[cfg(unix)]
    {
        for path in &fixture.locked {
            fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let locked = made_root.unwrap().join("hard/locked");
        let mut names: Vec<_> = fs::read_dir(&locked).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        names.sort();
        assert_eq!(names, ["deep", "in.txt"]);
        assert_eq!(fs::read(locked.join("in.txt")).unwrap(), b"in\n");
        use std::os::unix::fs::MetadataExt;
        let meta = fs::metadata(locked.join("in.txt")).unwrap();
        assert_eq!(Disk.read_info(&locked.join("in.txt")).unwrap().identity, Some((meta.dev(), meta.ino())));
    }
}

#[cfg(unix)]
#[test]
fn disk_default_mode_matches_file_create() {
    let fixture = Fixture::new("host-mode");
    let reference = fixture.root.join("reference");
    fs::File::create(&reference).unwrap();
    let file = Disk.write_new_file(&fixture.root, "default", b"data", None).unwrap();
    assert_eq!(Disk.read_info(&file).unwrap().mode, Some(fs::metadata(reference).unwrap().permissions().mode() & 0o777));
}

#[cfg(not(unix))]
#[test]
fn disk_ignores_mode() {
    let fixture = Fixture::new("host-mode");
    for (name, mode) in [("explicit", Some(0o600)), ("default", None)] {
        let file = Disk.write_new_file(&fixture.root, name, b"data", mode).unwrap();
        assert_eq!(Disk.read_bytes(&file).unwrap(), b"data", "{name}");
        assert_eq!(Disk.read_info(&file).unwrap().mode, None, "{name}");
        assert_eq!(Disk.read_info(&file).unwrap().identity, None, "{name}");
    }
}

#[test]
fn removal_leaves_link_targets_intact() {
    let fixture = Fixture::new("host-links");
    let target = fixture.root.join("target");
    let tree = fixture.root.join("tree");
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
