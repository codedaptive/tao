// codechi:test zit
use crate::disk_ports::disk_ports;
use crate::integration::link_folder::link_folder;
use std::fs;
use std::path::PathBuf;

fn tree(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("engines-zit-{}-read-head-{name}", std::process::id()));
    fs::create_dir(&root).unwrap();
    root
}

#[cfg(unix)]
#[test]
fn fifo_returns_none_without_blocking() {
    use std::os::unix::ffi::OsStrExt;

    let root = tree("fifo");
    let path = root.join("fifo");
    let c_path = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
    // SAFETY: c_path keeps the NUL-terminated path alive throughout mkfifo.
    assert_eq!(unsafe { libc::mkfifo(c_path.as_ptr(), 0o600) }, 0);
    let got = disk_ports().files.read_head(&path, 257);
    fs::remove_dir_all(root).unwrap();
    assert_eq!(got, None);
}

#[test]
fn folder_link_or_junction_returns_none() {
    let root = tree("folder-link");
    let target = root.join("target");
    let link = root.join("script");
    fs::create_dir(&target).unwrap();
    link_folder(&target, &link);
    let got = disk_ports().files.read_head(&link, 257);
    fs::remove_dir_all(root).unwrap();
    assert_eq!(got, None);
}
