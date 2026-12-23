// codechi:test zit
use crate::InstallHost;
use std::path::Path;

pub(super) fn host(home: &Path) -> InstallHost {
    InstallHost {
        home: home.into(), cwd: home.into(), exe: home.join("missing"), path_var: None,
        prefixes: vec![], interactive: false,
    }
}

#[cfg(unix)]
pub(super) fn read_only<T>(dir: &Path, action: impl FnOnce() -> T) -> Option<T> {
    use std::{fs, os::unix::fs::PermissionsExt};
    let permissions = fs::metadata(dir).unwrap().permissions();
    fs::set_permissions(dir, fs::Permissions::from_mode(0o500)).unwrap();
    let result = match fs::File::create_new(dir.join("probe")) {
        Ok(_) => None,
        Err(_) => Some(action()),
    };
    fs::set_permissions(dir, permissions).unwrap();
    result
}

#[test]
fn install_reports_output_failure() {
    let home = super::home::Home::new();
    let machine = host(&home.0);
    std::fs::write(&machine.exe, b"binary").unwrap();
    let mut out = super::super::failing_out::FailingOut::after(5);
    let mut err = Vec::new();
    let code = crate::run_install(&crate::InstallArgs::default(), &machine, &host::Disk, &mut |_| Ok(vec![]), &mut out, &mut err);
    assert_eq!(code, 2);
    assert!(err.ends_with(b"cctao: cannot write the report: disk full\n"));
    assert_eq!(out.written.len(), 5);

    let home = super::home::Home::new();
    let mut machine = host(&home.0);
    let paths = crate::InstallPaths::under(&home.0);
    machine.path_var = Some(paths.bin_dir.clone().into_os_string());
    std::fs::write(&machine.exe, b"binary").unwrap();
    std::fs::create_dir(home.0.join(".claude")).unwrap();
    std::fs::write(home.0.join(".claude/skills"), b"blocked").unwrap();
    let mut out = super::super::failing_out::FailingOut::after(0);
    let mut err = Vec::new();
    let args = crate::InstallArgs { yes: true, ..Default::default() };
    let code = crate::run_install(&args, &machine, &host::Disk, &mut |_| Ok(vec![]), &mut out, &mut err);
    assert_eq!(code, 2);
    assert!(String::from_utf8_lossy(&err).contains("cctao: cannot install:"));
    assert!(err.ends_with(b"cctao: cannot write the report: disk full\n"));
    assert_eq!(std::fs::read(&paths.binary).unwrap(), b"binary");
    assert_eq!(std::fs::read(home.0.join(".claude/skills")).unwrap(), b"blocked");
}

#[test]
fn picker_failure_stops_install_before_disk_changes() {
    let home = super::home::Home::new();
    let mut machine = host(&home.0);
    machine.interactive = true;
    std::fs::write(&machine.exe, b"binary").unwrap();
    std::fs::create_dir(home.0.join(".claude")).unwrap();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = crate::run_install(&crate::InstallArgs::default(), &machine, &host::Disk,
        &mut |_| Err(std::io::Error::other("disk full")), &mut out, &mut err);
    assert_eq!(code, 2);
    assert!(out.is_empty());
    assert!(err.ends_with(b"cctao: cannot write the report: disk full\n"));
    assert!(!home.0.join(".local").exists());
    assert!(!home.0.join(".claude/skills").exists());
    assert_eq!(std::fs::read(&machine.exe).unwrap(), b"binary");
}

#[cfg(unix)]
#[test]
fn conditions_application_error_first() {
    use crate::{run_install, InstallArgs, InstallPaths};
    let home = super::home::Home::new();
    let paths = InstallPaths::under(&home.0);
    std::fs::create_dir_all(&paths.state_dir).unwrap();
    let mut err = Vec::new();
    let code = read_only(&paths.state_dir, || {
        run_install(&InstallArgs::default(), &host(&home.0), &host::Disk, &mut |_| Ok(vec![]), &mut vec![], &mut err)
    });
    if let Some(code) = code {
        let error = String::from_utf8(err).unwrap();
        assert_eq!(code, 1);
        let exe = home.0.join("missing");
        let first = format!("cctao: cannot install: {}: no such file or folder\n", exe.display());
        assert!(error.starts_with(&first), "{error}");
        assert!(error.contains(paths.bin_dir.to_str().unwrap()), "{error}");
        assert!(!paths.record.exists());
    }
}
