// codechi:test zit
use crate::support::{binary, skill, snapshot, Fixture};
use cli::{run_uninstall, InstallArgs};
use std::fs;
use crate::support::RemovalHook;
use std::io;

#[cfg(windows)]
fn hold(path: &std::path::Path, folder: bool) -> io::Result<fs::File> {
    use std::os::windows::fs::OpenOptionsExt;

    let mut options = fs::OpenOptions::new();
    options.read(true).share_mode(0x1 | 0x2);
    if folder {
        options.custom_flags(host::BACKUP_SEMANTICS);
    }
    options.open(path)
}

#[cfg(unix)]
struct RestoreMode {
    path: std::path::PathBuf,
    original: fs::Permissions,
}

// Unix file mode: RestoreMode exists on unix only.
#[cfg(unix)]
impl Drop for RestoreMode {
    fn drop(&mut self) {
        let _ = fs::set_permissions(&self.path, self.original.clone());
    }
}

// The home is never made: Windows cannot make a folder whose name holds a newline, and install refuses before it
// writes anything, so nothing appears under f.root.
#[test]
fn a_newline_in_home_refuses_install() {
    let mut f = Fixture::new();
    let injected_prefix = f.root.join("victim");
    let victim = binary(&injected_prefix);
    fs::create_dir_all(victim.parent().unwrap()).unwrap();
    fs::write(&victim, b"victim").unwrap();
    f.host.home = f.root.join(format!("h\nfile {}", injected_prefix.display()));
    let before = snapshot(&f.root);
    let (status, _, err) = f.install(&InstallArgs::default());
    assert_eq!(status, 1);
    assert!(err.contains("newline"), "{err}");
    assert_eq!(snapshot(&f.root), before);
    // Its exit code is not asserted: unix finds no record at that home, while Windows refuses to look up a name
    // holding a newline at all. Either way uninstall removes nothing.
    f.uninstall();
    assert_eq!(snapshot(&f.root), before);
    assert_eq!(fs::read(&victim).unwrap(), b"victim");
}

#[test]
fn a_failed_file_removal_before_the_running_binary_keeps_it_and_the_record() {
    let mut f = Fixture::new();
    fs::create_dir(f.host.home.join(".claude")).unwrap();
    assert_eq!(f.install(&InstallArgs { yes: true, ..Default::default() }).0, 0);
    f.host.exe = binary(&f.host.home);
    // Unix: a file where a folder should be fails the removal with ENOTDIR.
    #[cfg(unix)]
    {
        let parent = f.host.home.join(".claude").join("skills");
        fs::rename(&parent, f.root.join("saved-skills")).unwrap();
        fs::write(&parent, b"block").unwrap();
    }
    // Windows maps paths through files to NotFound; a handle without delete sharing blocks removal instead.
    #[cfg(windows)]
    let _held = hold(&f.host.home.join(".claude").join("skills").join("cctao").join("SKILL.md"), false).unwrap();

    let (status, _, err) = f.uninstall();
    assert_eq!(status, 1);
    assert!(f.host.exe.is_file(), "running binary was removed before the failed file: {err}");
    assert!(f.host.home.join(".local").join("state").join("cctao").join("installed").is_file());
    assert!(err.lines().any(|line| line == "next: Fix the cause above and run cctao uninstall again."), "{err}");
}

#[test]
fn a_failed_folder_removal_after_the_running_binary_names_the_record_and_remaining_folders() {
    let mut f = Fixture::new();
    fs::create_dir(f.host.home.join(".claude")).unwrap();
    assert_eq!(f.install(&InstallArgs { yes: true, ..Default::default() }).0, 0);
    f.host.exe = binary(&f.host.home);
    let parent = f.host.home.join(".claude").join("skills");
    #[cfg(windows)]
    let mut _held: Option<fs::File> = None;
    let mut out = RemovalHook {
        trigger: format!("removed {}", f.host.exe.display()),
        pending: Vec::new(),
        action: || {
            #[cfg(unix)]
            {
                fs::rename(&parent, f.root.join("saved-skills"))?;
                fs::write(&parent, b"block")
            }
            #[cfg(windows)]
            {
                _held = Some(hold(&parent.join("cctao"), true)?);
                Ok(())
            }
        },
        result: None,
    };
    let mut err = Vec::new();
    let status = run_uninstall(&f.host, &ports_fakes::FakeClock::new(0), &host::Disk, &mut out, &mut err);
    assert!(matches!(out.result, Some(Ok(()))), "hook did not succeed: {:?}", out.result);
    let err = String::from_utf8(err).unwrap();
    let record = f.host.home.join(".local").join("state").join("cctao").join("installed");
    assert_eq!(status, 1);
    assert!(!f.host.exe.exists());
    assert!(record.is_file());
    let expected = format!(
        "next: Fix the cause above, then remove {} by hand, and each of these folders only if it is empty: {}, {}, {}, {}, {}, {}.",
        record.display(),
        f.host.home.join(".claude").join("skills").join("cctao").display(),
        f.host.home.join(".local").join("bin").display(),
        f.host.home.join(".claude").join("skills").display(),
        f.host.home.join(".local").join("state").join("cctao").display(),
        f.host.home.join(".local").join("state").display(),
        f.host.home.join(".local").display(),
    );
    assert!(err.lines().any(|line| line == expected), "{err}");
    assert!(!err.lines().any(|line| line.contains("run cctao uninstall")), "{err}");
}

#[test]
fn a_failed_state_folder_removal_names_the_state_folder() {
    let f = Fixture::new();
    assert_eq!(f.install(&InstallArgs::default()).0, 0);
    let parent = f.host.home.join(".local").join("state");
    let state = parent.join("cctao");
    #[cfg(windows)]
    let mut _held: Option<fs::File> = None;
    let mut out = RemovalHook {
        trigger: format!("removed {}", state.join("installed").display()),
        pending: Vec::new(),
        action: || {
            #[cfg(unix)]
            {
                fs::rename(&parent, f.root.join("saved-state"))?;
                fs::write(&parent, b"block")
            }
            #[cfg(windows)]
            {
                _held = Some(hold(&state, true)?);
                Ok(())
            }
        },
        result: None,
    };
    let mut err = Vec::new();
    let status = run_uninstall(&f.host, &ports_fakes::FakeClock::new(0), &host::Disk, &mut out, &mut err);
    assert!(matches!(out.result, Some(Ok(()))), "hook did not succeed: {:?}", out.result);
    let err = String::from_utf8(err).unwrap();
    let record_exists = state.join("installed").exists();
    assert_eq!(status, 1);
    assert!(!record_exists);
    let expected = format!(
        "next: The record is removed; remove each of these folders by hand only if it is empty: {}, {}, {}.",
        f.host.home.join(".local").join("state").join("cctao").display(),
        f.host.home.join(".local").join("state").display(),
        f.host.home.join(".local").display(),
    );
    assert!(err.lines().any(|line| line == expected), "{err}");
}

#[cfg(unix)]
#[test]
fn a_failed_local_folder_removal_names_the_remaining_folder() {
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new();
    assert_eq!(f.install(&InstallArgs::default()).0, 0);
    let _restore = RestoreMode {
        path: f.host.home.clone(),
        original: fs::metadata(&f.host.home).unwrap().permissions(),
    };
    let mut out = RemovalHook {
        trigger: format!("removed {}", f.host.home.join(".local").join("state").display()),
        pending: Vec::new(),
        action: || fs::set_permissions(&f.host.home, fs::Permissions::from_mode(0o555)),
        result: None,
    };
    let mut err = Vec::new();
    let status = run_uninstall(&f.host, &ports_fakes::FakeClock::new(0), &host::Disk, &mut out, &mut err);
    assert!(matches!(out.result, Some(Ok(()))), "hook did not succeed: {:?}", out.result);
    let err = String::from_utf8(err).unwrap();
    assert_eq!(status, 1);
    assert!(!f.host.home.join(".local").join("state").exists());
    assert!(f.host.home.join(".local").is_dir());
    let expected = format!(
        "next: The record is removed; remove each of these folders by hand only if it is empty: {}.",
        f.host.home.join(".local").display(),
    );
    assert!(err.lines().any(|line| line == expected), "{err}");
}

// The home is never made: Windows cannot make a folder whose name holds a carriage return, and install refuses before
// it writes anything, so nothing appears under f.root.
#[test]
fn a_carriage_return_in_home_refuses_install() {
    let mut f = Fixture::new();
    f.host.home = f.root.join("h\rx");
    let before = snapshot(&f.root);
    let (status, _, err) = f.install(&InstallArgs::default());
    assert_eq!(status, 1);
    assert!(err.contains("carriage return"), "{err}");
    assert_eq!(snapshot(&f.root), before);
}

#[test]
fn uninstall_restores_home_snapshot_and_preserves_preexisting_bin() {
    let f = Fixture::new();
    let bin = f.host.home.join(".local").join("bin");
    fs::create_dir_all(&bin).unwrap();
    fs::write(bin.join("unrelated"), b"other binary").unwrap();
    let other = f.host.home.join(".claude").join("skills").join("other").join("SKILL.md");
    fs::create_dir_all(other.parent().unwrap()).unwrap();
    fs::write(&other, b"other skill").unwrap();
    let before = snapshot(&f.host.home);
    let args = InstallArgs { yes: true, ..Default::default() };
    assert_eq!(f.install(&args).0, 0);
    assert!(skill(&f.host.home, ".claude").exists());
    assert_eq!(f.uninstall().0, 0);
    assert!(bin.is_dir());
    assert_eq!(snapshot(&f.host.home), before);
}

#[test]
fn uninstall_removes_recorded_legacy_cursor_skill() {
    let f = Fixture::new();
    fs::create_dir(f.host.home.join(".claude")).unwrap();
    assert_eq!(f.install(&InstallArgs { yes: true, ..Default::default() }).0, 0);
    let cursor = skill(&f.host.home, ".cursor");
    fs::create_dir_all(cursor.parent().unwrap()).unwrap();
    fs::copy(skill(&f.host.home, ".claude"), &cursor).unwrap();
    let record = f.host.home.join(".local").join("state").join("cctao").join("installed");
    let contents = fs::read_to_string(&record).unwrap();
    fs::write(&record, format!("{contents}file {}\n", cursor.display())).unwrap();

    let (status, out, err) = f.uninstall();
    assert_eq!(status, 0, "{out}{err}");
    assert!(!cursor.exists());
    assert!(!record.exists());
}

#[test]
fn uninstall_removes_bin_directory_created_by_install() {
    let f = Fixture::new();
    let bin = f.host.home.join(".local").join("bin");
    assert!(!bin.exists());
    assert_eq!(f.install(&InstallArgs::default()).0, 0);
    assert!(binary(&f.host.home).is_file());
    assert_eq!(f.uninstall().0, 0);
    assert!(!bin.exists());
}

#[test]
fn uninstall_without_record_succeeds_without_removing_anything() {
    let f = Fixture::new();
    let file = f.host.home.join(".local").join("bin").join("tm");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, b"user's tm").unwrap();
    let before = snapshot(&f.host.home);
    let (status, out, _) = f.uninstall();
    assert_eq!(status, 0);
    assert!(out.contains("nothing to remove"), "{out}");
    assert_eq!(snapshot(&f.host.home), before);
}

#[test]
fn a_user_tm_in_the_bin_folder_survives_install_and_uninstall() {
    let f = Fixture::new();
    let file = f.host.home.join(".local").join("bin").join("tm");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, b"user's tm").unwrap();
    assert_eq!(f.install(&InstallArgs::default()).0, 0);
    assert!(fs::symlink_metadata(&file).unwrap().file_type().is_file());
    assert_eq!(fs::read(&file).unwrap(), b"user's tm");
    assert_eq!(f.uninstall().0, 0);
    assert!(fs::symlink_metadata(&file).unwrap().file_type().is_file());
    assert_eq!(fs::read(&file).unwrap(), b"user's tm");
}

#[test]
fn uninstall_run_by_the_placed_binary_removes_it_once() {
    let mut f = Fixture::new();
    assert_eq!(f.install(&InstallArgs::default()).0, 0);
    let binary = binary(&f.host.home);
    // As InstallHost::real names a running placed binary: by its placed path.
    f.host.exe = binary.clone();
    let (status, out, err) = f.uninstall();
    assert_eq!(status, 0, "{out}{err}");
    let removed = format!("removed {}", binary.display());
    assert_eq!(out.lines().filter(|line| *line == removed).count(), 1, "{out}");
    assert!(fs::symlink_metadata(&binary).is_err_and(|e| e.kind() == io::ErrorKind::NotFound));
    let record = f.host.home.join(".local").join("state").join("cctao").join("installed");
    assert!(fs::symlink_metadata(&record).is_err_and(|e| e.kind() == io::ErrorKind::NotFound));
}

fn record_entry(f: &Fixture, kind: &str, path: &std::path::Path) {
    let record = f.host.home.join(".local").join("state").join("cctao").join("installed");
    let contents = fs::read_to_string(&record).unwrap();
    fs::write(record, format!("{contents}{kind} {}\n", path.display())).unwrap();
}

#[test]
fn uninstall_skips_recorded_paths_that_do_not_match_or_are_not_empty() {
    for (row, kind) in [
        ("missing file", "file"),
        ("directory at file", "file"),
        ("missing folder", "dir"),
        ("file at folder", "dir"),
        ("nonempty folder", "dir"),
    ] {
        let f = Fixture::new();
        assert_eq!(f.install(&InstallArgs::default()).0, 0);
        let parent = f.host.home.join("entries");
        fs::create_dir(&parent).unwrap();
        let path = parent.join(row);
        record_entry(&f, kind, &path);
        match row {
            "directory at file" => fs::create_dir(&path).unwrap(),
            "file at folder" => fs::write(&path, b"keep").unwrap(),
            "nonempty folder" => {
                fs::create_dir(&path).unwrap();
                fs::write(path.join("unrelated"), b"keep").unwrap();
            }
            _ => {}
        }
        let before = snapshot(&parent);
        let (status, out, err) = f.uninstall();
        assert_eq!(status, 0, "{row}: {out}{err}");
        let removed = format!("removed {}", path.display());
        assert!(!out.lines().any(|line| line == removed), "{row}: {out}");
        assert_eq!(snapshot(&parent), before, "{row}");
    }
}

#[test]
fn uninstall_skips_a_missing_running_binary_or_directory() {
    for row in ["missing", "directory"] {
        let mut f = Fixture::new();
        assert_eq!(f.install(&InstallArgs::default()).0, 0);
        f.host.exe = binary(&f.host.home);
        fs::remove_file(&f.host.exe).unwrap();
        if row == "directory" {
            fs::create_dir(&f.host.exe).unwrap();
        }
        let (status, out, err) = f.uninstall();
        assert_eq!(status, 0, "{row}: {out}{err}");
        let removed = format!("removed {}", f.host.exe.display());
        assert!(!out.lines().any(|line| line == removed), "{row}: {out}");
        assert_eq!(f.host.exe.is_dir(), row == "directory", "{row}");
    }
}

#[cfg(unix)]
#[test]
fn uninstall_removes_only_the_link_at_the_binary_path() {
    for row in ["recorded file", "running binary"] {
        let mut f = Fixture::new();
        assert_eq!(f.install(&InstallArgs::default()).0, 0);
        let placed = binary(&f.host.home);
        let target = f.host.home.join("target");
        fs::write(&target, b"keep").unwrap();
        fs::remove_file(&placed).unwrap();
        std::os::unix::fs::symlink(&target, &placed).unwrap();
        if row == "running binary" {
            f.host.exe = placed.clone();
        }
        let (status, out, err) = f.uninstall();
        assert_eq!(status, 0, "{row}: {out}{err}");
        let removed = format!("removed {}", placed.display());
        assert_eq!(out.lines().filter(|line| *line == removed).count(), 1, "{row}: {out}");
        assert!(fs::symlink_metadata(&placed).is_err_and(|e| e.kind() == io::ErrorKind::NotFound), "{row}");
        assert_eq!(fs::read(target).unwrap(), b"keep", "{row}");
    }
}

#[cfg(unix)]
#[test]
fn uninstall_reports_permission_errors_and_keeps_the_record() {
    use std::os::unix::fs::PermissionsExt;

    for (row, mode) in [("unreadable folder", 0o000), ("running binary", 0o555)] {
        let mut f = Fixture::new();
        assert_eq!(f.install(&InstallArgs::default()).0, 0);
        let path = if row == "running binary" {
            f.host.exe = binary(&f.host.home);
            f.host.exe.parent().unwrap().to_owned()
        } else {
            let dir = f.host.home.join("unreadable");
            fs::create_dir(&dir).unwrap();
            record_entry(&f, "dir", &dir);
            dir
        };
        let _restore = RestoreMode { original: fs::metadata(&path).unwrap().permissions(), path: path.clone() };
        fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
        let (status, out, err) = f.uninstall();
        assert_eq!(status, 1, "{row}: {out}{err}");
        let denied = format!("cctao: cannot uninstall: {}", io::Error::from_raw_os_error(13));
        assert!(err.lines().any(|line| line == denied), "{row}: {err}");
        assert!(f.host.home.join(".local").join("state").join("cctao").join("installed").is_file(), "{row}");
        if row == "running binary" {
            assert!(f.host.exe.is_file());
        }
    }
}

#[cfg(windows)]
#[test]
fn uninstall_moves_the_running_image_to_the_first_free_temp_name() {
    use std::process::{id, Command, Stdio};

    let temp = std::env::temp_dir();
    let first = temp.join(format!("cctao-uninstalled-{}-0.exe", id()));
    let second = temp.join(format!("cctao-uninstalled-{}-1.exe", id()));
    for (row, destination) in [("free", &first), ("occupied", &second)] {
        let mut f = Fixture::new();
        assert_eq!(f.install(&InstallArgs::default()).0, 0);
        f.host.exe = binary(&f.host.home);
        let system = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32");
        fs::copy(system.join("sort.exe"), &f.host.exe).unwrap();
        assert!(!destination.try_exists().unwrap(), "{row}: {destination:?}");
        if row == "occupied" {
            fs::File::create_new(&first).unwrap();
        }
        let mut child = Command::new(&f.host.exe).stdin(Stdio::piped()).spawn().unwrap();
        let (status, out, err) = f.uninstall();
        let moved = destination.is_file();
        let gone = !f.host.exe.try_exists().unwrap();
        child.kill().unwrap();
        child.wait().unwrap();
        if moved {
            fs::remove_file(destination).unwrap();
        }
        if row == "occupied" {
            let contents = fs::read(&first).unwrap();
            fs::remove_file(&first).unwrap();
            assert!(contents.is_empty(), "{row}: {out}{err}");
        }
        assert_eq!(status, 0, "{row}: {out}{err}");
        assert!(gone && moved, "{row}: {out}");
        let expected = format!(
            "moved {} to {}: Windows does not delete a running program; delete it once this run ends",
            f.host.exe.display(),
            destination.display()
        );
        assert!(out.lines().any(|line| line == expected), "{row}: {out}");
    }
}
