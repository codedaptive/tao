// codechi:test zut
use super::import_world::ImportWorld;
use super::run_import::run_import;
use crate::{ImportArgs, ImportMode};
use ccvcslib::VcsError;
use engines::ruff::SettingsVerdict;
use ports_fakes::FakeFiles;
use std::cell::RefCell;
use std::path::{Path, PathBuf};

#[test]
fn restore_asks_for_the_repository_from_the_rule_file_folder() {
    let no_home = if cfg!(windows) {
        "cctao: USERPROFILE is not set: the import record cannot be written\n\
         next: Set USERPROFILE to your home folder, then run the command again.\n"
    } else {
        "cctao: HOME is not set: the import record cannot be written\n\
         next: Set HOME to your home folder, then run the command again.\n"
    };
    for (name, rules, cwd, top, folder, expected) in [
        ("bare", "tao.toml", "", Some("/repo"), ".", no_home),
        ("outside git", "tao.toml", "", None, ".", "cctao: git could not find the repository top of .: "),
        ("nested", "a/tao.toml", "/w", Some("/repo"), "/w/a", no_home),
    ] {
        let asked = RefCell::new(Vec::new());
        let world = ImportWorld {
            files: &FakeFiles::new(),
            home: None,
            now: &|| 0,
            settings_verdict: &|_| SettingsVerdict::Accepted,
            toplevel: &|at| {
                asked.borrow_mut().push(at.to_path_buf());
                top.map(PathBuf::from).ok_or(VcsError::NotAWorkingCopy)
            },
        };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = run_import(
            &ImportArgs { mode: ImportMode::Restore, rules: Some(rules.into()) },
            Path::new(cwd),
            &world,
            &mut out,
            &mut err,
        );
        assert_eq!(asked.into_inner(), [Path::new(folder)], "{name}");
        assert_eq!(exit, 2, "{name}");
        assert!(out.is_empty(), "{name}");
        let err = String::from_utf8(err).unwrap();
        if top.is_some() {
            assert_eq!(err, expected, "{name}");
        } else {
            assert!(err.starts_with(expected), "{name}: {err}");
        }
    }
}
