// codechi:test zit
use super::{home::Home, run_install_tests::host};
use super::super::run_uninstall::run_uninstall_with;
use crate::install::{look_folder, FolderLook};
use crate::InstallPaths;
use std::cell::Cell;
use std::fs;
use std::io;
use std::path::Path;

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
