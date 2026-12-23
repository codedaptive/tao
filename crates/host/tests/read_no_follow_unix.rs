// codechi:test zit
#![cfg(unix)]

use host::Disk;
use ports::{FileError, Files};
use std::ffi::{CString, OsStr};
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct RestorePermissions(PathBuf);

impl Drop for RestorePermissions {
    fn drop(&mut self) {
        let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o600));
    }
}

struct Setup {
    folder: PathBuf,
    target: PathBuf,
    writer: Option<fs::File>,
    restore: Option<RestorePermissions>,
}

fn setup(folder: PathBuf, name: &str) -> Setup {
    fs::create_dir_all(&folder).unwrap();
    Setup { target: folder.join(name), folder, writer: None, restore: None }
}

fn ancestor_swap(root: &Path) -> Setup {
    let row = setup(root.join("a/rules"), "names.yml");
    fs::write(&row.target, b"id: names\n").unwrap();
    fs::rename(root.join("a"), root.join("b")).unwrap();
    symlink(root.join("b"), root.join("a")).unwrap();
    row
}

fn folder_swap(root: &Path) -> Setup {
    let row = setup(root.join("rules"), "names.yml");
    fs::write(&row.target, b"id: names\n").unwrap();
    fs::rename(&row.folder, root.join("real")).unwrap();
    symlink(root.join("real"), &row.folder).unwrap();
    row
}

fn fifo_without_writer(root: &Path) -> Setup {
    let row = setup(root.join("rules"), "names.yml");
    let name = CString::new(row.target.as_os_str().as_bytes()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
    row
}

fn fifo_with_writer(root: &Path) -> Setup {
    let mut row = fifo_without_writer(root);
    row.writer = Some(fs::OpenOptions::new().read(true).write(true).open(&row.target).unwrap());
    row
}

fn write_only(root: &Path) -> Setup {
    let mut row = setup(root.join("rules"), "names.yml");
    fs::write(&row.target, b"id: names\n").unwrap();
    row.restore = Some(RestorePermissions(row.target.clone()));
    fs::set_permissions(&row.target, fs::Permissions::from_mode(0o200)).unwrap();
    row
}

fn missing_middle(root: &Path) -> Setup {
    setup(root.join("rules"), "missing/a.yml")
}

#[test]
fn read_no_follow_refuses_what_the_walk_must_not_follow() {
    enum Expected {
        Exact(FileError),
        Other,
    }
    use Expected::{Exact, Other};
    type Row = (&'static str, fn(&Path) -> Setup, Expected);
    let rows: [Row; 6] = [
        ("ancestor swapped for a link", ancestor_swap, Exact(FileError::Link)),
        ("folder swapped for a link", folder_swap, Exact(FileError::Link)),
        ("FIFO with a writer", fifo_with_writer, Exact(FileError::NotAFile)),
        ("FIFO without a writer", fifo_without_writer, Exact(FileError::NotAFile)),
        ("write-only file", write_only, Other),
        ("missing middle part", missing_middle, Exact(FileError::NotFound)),
    ];
    for (name, prepare, expected) in rows {
        let fixture = Fixture(Disk.make_temp_dir("host-no-follow").unwrap());
        let row = prepare(&fixture.0.canonicalize().unwrap());
        let result = Disk.read_no_follow(&row.folder, &row.target);
        match expected {
            Exact(error) => assert_eq!(result, Err(error), "{name}"),
            Other => assert!(matches!(result, Err(FileError::Other(_))), "{name}: {result:?}"),
        }
    }
}

#[test]
fn the_root_itself_is_not_a_file() {
    assert_eq!(Disk.read_no_follow(Path::new("/"), Path::new("/")), Err(FileError::NotAFile));
}

#[test]
fn an_embedded_nul_is_refused_not_truncated() {
    let fixture = Fixture(Disk.make_temp_dir("host-nul").unwrap());
    let folder = fixture.0.canonicalize().unwrap();
    fs::write(folder.join("a"), b"secret").unwrap();
    let path = folder.join(OsStr::from_bytes(b"a\0b"));
    assert!(matches!(Disk.read_no_follow(&folder, &path), Err(FileError::Other(_))));
}
