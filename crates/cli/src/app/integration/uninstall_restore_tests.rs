// codechi:test rit
//! Uninstall restores imports before removing installed files.

use super::import_restore_tests::{Fixture, PYPROJECT, SETTINGS};
use crate::args::ImportMode;
use crate::{run_uninstall, InstallHost};
use std::fs;

#[test]
fn uninstall_restores_or_reports_each_import() {
    for case in ["restore", "restore with pyproject", "refused", "project gone"] {
        let f = Fixture::new();
        f.write("ruff.toml", SETTINGS);
        let (code, _, err) = f.call(ImportMode::Import, None);
        assert_eq!(code, 0, "{case}: {err}");
        if case == "restore with pyproject" { f.write("pyproject.toml", PYPROJECT); }
        let installed = f.home.join("installed-file");
        let record = f.home.join(".local/state/cctao/installed");
        if case == "refused" {
            fs::remove_file(f.project.join("ruff.toml.old")).unwrap();
            fs::write(&installed, "keep this\n").unwrap();
            fs::write(&record, format!("file {}\n", installed.display())).unwrap();
        } else if case == "project gone" {
            fs::remove_dir_all(&f.project).unwrap();
        }
        let host = InstallHost {
            home: f.home.clone(), path_var: None, exe: f.home.join("not-placed"),
            cwd: f.home.clone(), prefixes: vec![], interactive: false,
        };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run_uninstall(&host, &mut out, &mut err);
        let out = String::from_utf8(out).unwrap();
        let err = String::from_utf8(err).unwrap();
        match case {
            "restore" | "restore with pyproject" => {
                assert_eq!(code, 0, "{case}: {err}");
                assert_eq!(fs::read(f.project.join("ruff.toml")).unwrap(), SETTINGS.as_bytes());
                if case == "restore with pyproject" {
                    assert_eq!(fs::read(f.project.join("pyproject.toml")).unwrap(), PYPROJECT.as_bytes());
                }
                assert!(!f.project.join("ruff.toml.old").exists());
            }
            "refused" => {
                assert_eq!(code, 1, "{out} {err}");
                assert!(err.contains(f.project.to_str().unwrap()), "{err}");
                assert!(err.contains("Fix the cause above and run cctao uninstall again."), "{err}");
                assert_eq!(fs::read_to_string(installed).unwrap(), "keep this\n");
                assert!(record.exists());
            }
            _ => {
                assert_eq!(code, 0, "{err}");
                assert!(out.contains(f.project.to_str().unwrap()), "{out}");
            }
        }
    }
}
