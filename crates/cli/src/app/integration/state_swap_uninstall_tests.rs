// codechi:test zit
use super::{home::Home, run_install_tests::host};
use super::super::run_uninstall::run_uninstall_with;
use crate::install::{look_folder, FolderLook};
use crate::InstallPaths;
use std::cell::Cell;
use std::fs;
use std::io;
use std::path::Path;

#[cfg(unix)]
#[test]
fn linked_state_folder_swapped_before_uninstall_removal_is_refused() {
    let home = Home::new();
    let paths = InstallPaths::under(&home.0);
    let config = home.0.join(".config/cctao/config.toml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(config, "[refusal_overrides]\ninstall_record_through_links = true\n").unwrap();
    fs::create_dir_all(paths.state_dir.parent().unwrap()).unwrap();
    let first = home.0.join("first-state");
    let second = home.0.join("second-state");
    fs::create_dir(&first).unwrap();
    fs::create_dir(&second).unwrap();
    let placed = home.0.join("placed.txt");
    fs::write(&placed, b"keep").unwrap();
    let record = format!("file {}\n", placed.display());
    fs::write(first.join("installed"), &record).unwrap();
    std::os::unix::fs::symlink(&first, &paths.state_dir).unwrap();
    let calls = Cell::new(0);
    let look = |folder: &Path| -> io::Result<FolderLook> {
        calls.set(calls.get() + 1);
        if calls.get() == 6 {
            assert_eq!(folder, paths.state_dir);
            fs::remove_file(folder)?;
            std::os::unix::fs::symlink(&second, folder)?;
        }
        crate::install::look_folder_through_links(folder)
    };
    let mut err = Vec::new();
    let code = run_uninstall_with(&host(&home.0), &ports_fakes::FakeClock::new(0), &host::Disk, &look, &mut Vec::new(), &mut err);
    let error = String::from_utf8(err).unwrap();
    assert_eq!(code, 1, "{error}");
    let refusal = format!("cctao: cannot uninstall: {} changed while cctao was using it, not a folder cctao keeps its install record under", paths.state_dir.display());
    assert!(error.lines().any(|line| line == refusal), "{error}");
    assert_eq!(fs::read(&placed).unwrap(), b"keep");
    assert_eq!(fs::read_to_string(first.join("installed")).unwrap(), record);
}

#[test]
fn conditions_state_changes_between_reading_record_and_first_removal() {
    let home = Home::new();
    let paths = InstallPaths::under(&home.0);
    fs::create_dir_all(&paths.state_dir).unwrap();
    let placed = home.0.join("placed.txt");
    fs::write(&placed, b"keep these bytes").unwrap();
    let record = format!("file {}\n", placed.display());
    fs::write(&paths.record, &record).unwrap();
    let saved = home.0.join("saved");
    let calls = Cell::new(0);
    let fired = Cell::new(false);
    let look = |folder: &Path| -> io::Result<FolderLook> {
        calls.set(calls.get() + 1);
        if calls.get() == 6 {
            assert_eq!(folder, paths.state_dir);
            fs::rename(folder, &saved)?;
            fs::write(folder, b"blocked")?;
            fired.set(true);
        }
        look_folder(folder)
    };
    let mut err = Vec::new();
    let code = run_uninstall_with(&host(&home.0), &ports_fakes::FakeClock::new(0), &host::Disk, &look,&mut Vec::new(), &mut err);
    let error = String::from_utf8(err).unwrap();
    assert!(fired.get());
    assert_eq!(code, 1, "{error}");
    let refusal = format!(
        "cctao: cannot uninstall: {} is not a folder, not a folder cctao keeps its install record under",
        paths.state_dir.display()
    );
    assert!(error.lines().any(|line| line == refusal), "{error}");
    assert!(error.lines().any(|line| line == "next: Fix the cause above and run cctao uninstall again."), "{error}");
    assert_eq!(fs::read(&placed).unwrap(), b"keep these bytes");
    assert_eq!(fs::read_to_string(saved.join("installed")).unwrap(), record);
}
