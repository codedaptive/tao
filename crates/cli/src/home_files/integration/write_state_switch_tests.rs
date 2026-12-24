// codechi:test zit

use crate::home_files::write_state_switch;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

struct Home(PathBuf);
impl Home {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!("cctao-write-switch-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn config(&self) -> PathBuf {
        self.0.join(".config/cctao/config.toml")
    }
}
impl Drop for Home {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

#[test]
fn write_state_switch_refuses_folder_and_invalid_utf8() {
    for (name, folder) in [("folder", true), ("invalid UTF-8", false)] {
        let home = Home::new();
        let path = home.config();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        if folder {
            fs::create_dir(&path).unwrap();
            fs::write(path.join("kept"), b"unchanged").unwrap();
        } else {
            fs::write(&path, b"\xff").unwrap();
        }
        let (failed_path, _) = write_state_switch(&host::Disk, &home.0, true).unwrap_err();
        assert_eq!(failed_path, path, "{name}");
        if folder {
            assert!(path.is_dir(), "{name}");
            assert_eq!(fs::read(path.join("kept")).unwrap(), b"unchanged", "{name}");
        } else {
            assert_eq!(fs::read(path).unwrap(), b"\xff", "{name}");
        }
    }
}

#[cfg(unix)]
#[test]
fn write_state_switch_sets_new_mode_and_keeps_existing_mode() {
    use std::os::unix::fs::PermissionsExt;
    for (name, existing, expected_mode) in [("new config", false, 0o644), ("existing config", true, 0o600)] {
        let home = Home::new();
        let path = home.config();
        if existing {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, b"state = false\n").unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        }
        assert_eq!(write_state_switch(&host::Disk, &home.0, true).unwrap(), path, "{name}");
        assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o7777, expected_mode, "{name}");
        assert_eq!(fs::read(&path).unwrap(), b"state = true\n", "{name}");
    }
}

#[cfg(unix)]
#[test]
fn write_state_switch_reports_temporary_write_failure_at_config_path() {
    use std::os::unix::fs::PermissionsExt;
    let home = Home::new();
    let path = home.config();
    let folder = path.parent().unwrap();
    fs::create_dir_all(folder).unwrap();
    fs::write(&path, b"state = false\n").unwrap();
    fs::set_permissions(folder, fs::Permissions::from_mode(0o555)).unwrap();
    let probe = folder.join("probe");
    if fs::write(&probe, b"probe").is_ok() {
        fs::remove_file(probe).unwrap();
        fs::set_permissions(folder, fs::Permissions::from_mode(0o755)).unwrap();
        panic!("the folder's mode bits did not refuse a write (root?), so this case cannot run");
    }
    let result = write_state_switch(&host::Disk, &home.0, true);
    fs::set_permissions(folder, fs::Permissions::from_mode(0o755)).unwrap();
    let (failed_path, _) = result.unwrap_err();
    assert_eq!(failed_path, path);
    assert_eq!(fs::read(path).unwrap(), b"state = false\n");
}
