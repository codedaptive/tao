// codechi:test zit
use super::{home::Home, run_install_tests::host};
use crate::{run_uninstall, InstallPaths};
use std::fs;

#[test]
fn conditions_running_binary_error() {
    let home = Home::new();
    let paths = InstallPaths::under(&home.0);
    fs::create_dir_all(&paths.state_dir).unwrap();
    fs::write(&paths.bin_dir, "blocked").unwrap();
    let mut machine = host(&home.0);
    machine.exe = paths.binary;
    fs::write(&paths.record, format!("file {}\n", machine.exe.display())).unwrap();
    let mut err = Vec::new();
    assert_eq!(run_uninstall(&machine, &mut vec![], &mut err), 1);
    let error = String::from_utf8(err).unwrap();
    assert!(error.contains("cctao uninstall"), "{error}");
    assert!(paths.record.is_file());
}
