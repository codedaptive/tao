// codechi:test zit
use super::{home::Home, run_install_tests::host};
use super::super::run_install::run_install_with;
use crate::install::{look_folder, FolderLook};
use crate::{InstallArgs, InstallPaths};
use std::cell::{Cell, RefCell};
use std::fs;
use std::io;
use std::path::Path;

#[test]
fn conditions_state_changes_before_directory_creation() {
    let home = Home::new();
    let paths = InstallPaths::under(&home.0);
    fs::create_dir_all(&paths.state_dir).unwrap();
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
    let code = run_install_with(
        &InstallArgs::default(), &host(&home.0), &host::Disk, &mut |_| panic!("unexpected picker"),
        &look, &mut Vec::new(), &mut err,
    );
    let error = String::from_utf8(err).unwrap();
    assert!(fired.get());
    assert_eq!(code, 1, "{error}");
    let refusal = format!(
        "cctao: cannot install: {} is not a folder, not a folder cctao keeps its install record under",
        paths.state_dir.display()
    );
    assert!(error.lines().any(|line| line == refusal), "{error}");
    assert!(error.lines().any(|line| line == "next: Fix the cause above and run cctao install again; nothing was placed."), "{error}");
    assert!(!paths.bin_dir.exists());
    assert!(!paths.record.exists());
    assert!(!saved.join("installed").exists());
    assert_eq!(fs::read_dir(&home.0).unwrap().count(), 2);
    assert_eq!(fs::read_dir(home.0.join(".local")).unwrap().count(), 1);
    assert_eq!(fs::read_dir(home.0.join(".local/state")).unwrap().count(), 1);
    assert_eq!(fs::read_dir(&saved).unwrap().count(), 0);
    assert_eq!(fs::read(&paths.state_dir).unwrap(), b"blocked");
}

#[test]
fn conditions_state_changes_immediately_after_directory_creation() {
    let home = Home::new();
    let paths = InstallPaths::under(&home.0);
    let local = home.0.join(".local");
    let saved = home.0.join("saved");
    let calls = RefCell::new(Vec::new());
    let fired = Cell::new(false);
    let look = |folder: &Path| -> io::Result<FolderLook> {
        calls.borrow_mut().push(folder.to_path_buf());
        if calls.borrow().len() == 5 {
            assert_eq!(folder, local);
            fs::rename(folder, &saved)?;
            fs::write(folder, b"blocked")?;
            fired.set(true);
        }
        look_folder(folder)
    };
    let mut err = Vec::new();
    let code = run_install_with(
        &InstallArgs::default(), &host(&home.0), &host::Disk, &mut |_| panic!("unexpected picker"),
        &look, &mut Vec::new(), &mut err,
    );
    let error = String::from_utf8(err).unwrap();
    assert_eq!(*calls.borrow(), vec![local.clone(), local.clone(), home.0.join(".local/state"), paths.state_dir.clone(), local.clone()]);
    assert!(fired.get());
    assert_eq!(code, 1, "{error}");
    let refusal = format!(
        "cctao: cannot install: {} is not a folder, not a folder cctao keeps its install record under",
        local.display()
    );
    assert!(error.lines().any(|line| line == refusal), "{error}");
    assert!(error.lines().any(|line| line.starts_with("next: The install record was not written")), "{error}");
    assert!(!paths.binary.exists());
    assert!(!paths.record.exists());
    assert!(!saved.join("state/cctao/installed").exists());
    assert!(!saved.join("bin").exists());
    for folder in [".claude", ".codex", ".grok"] {
        assert!(!home.0.join(folder).join("skills/cctao/SKILL.md").exists());
    }
}
