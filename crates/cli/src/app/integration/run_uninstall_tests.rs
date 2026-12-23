// codechi:test zit
use super::{home::Home, run_install_tests::host};
use crate::{run_uninstall, InstallPaths};
use std::fs;

#[test]
fn uninstall_reports_output_failure() {
    let home = Home::new();
    let mut out = super::super::failing_out::FailingOut::after(5);
    let mut err = Vec::new();
    let code = run_uninstall(&host(&home.0), &ports_fakes::FakeClock::new(0), &host::Disk, &mut out, &mut err);
    assert_eq!(code, 2);
    assert_eq!(err, b"cctao: cannot write the report: disk full\n");
    assert_eq!(out.written.len(), 5);
}

#[test]
fn conditions_running_binary_error() {
    let home = Home::new();
    let paths = InstallPaths::under(&home.0);
    fs::create_dir_all(&paths.state_dir).unwrap();
    #[cfg(unix)]
    fs::write(&paths.bin_dir, "blocked").unwrap();
    #[cfg(windows)]
    let _held = {
        use std::os::windows::fs::OpenOptionsExt;
        fs::create_dir_all(&paths.bin_dir).unwrap();
        fs::write(&paths.binary, "binary").unwrap();
        fs::OpenOptions::new().read(true).share_mode(0).open(&paths.binary).unwrap()
    };
    let mut machine = host(&home.0);
    machine.exe = paths.binary.clone();
    fs::write(&paths.record, format!("file {}\n", machine.exe.display())).unwrap();
    let mut err = Vec::new();
    assert_eq!(run_uninstall(&machine, &ports_fakes::FakeClock::new(0), &host::Disk, &mut vec![], &mut err), 1);
    let error = String::from_utf8(err).unwrap();
    assert!(error.contains("cctao uninstall"), "{error}");
    if cfg!(windows) {
        let next = format!("next: Run cctao uninstall from a copy of cctao.exe outside {}.", paths.bin_dir.display());
        assert_eq!(error.lines().last(), Some(next.as_str()), "{error}");
        assert!(paths.binary.is_file(), "{error}");
    }
    assert!(paths.record.is_file());
}
