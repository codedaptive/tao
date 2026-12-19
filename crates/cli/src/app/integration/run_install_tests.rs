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

#[cfg(unix)]
#[test]
fn conditions_application_error_first() {
    use crate::{run_install, InstallArgs, InstallPaths};
    let home = super::home::Home::new();
    let paths = InstallPaths::under(&home.0);
    std::fs::create_dir_all(&paths.state_dir).unwrap();
    let mut err = Vec::new();
    let code = read_only(&paths.state_dir, || {
        run_install(&InstallArgs::default(), &host(&home.0), &mut |_| vec![], &mut vec![], &mut err)
    });
    if let Some(code) = code {
        let error = String::from_utf8(err).unwrap();
        assert_eq!(code, 1);
        assert!(error.contains("os error 2") && error.contains(paths.bin_dir.to_str().unwrap()), "{error}");
        assert!(!paths.record.exists());
    }
}
