// codechi:test zit
use super::super::{read_imports::read_imports, restore_import::restore_import, restore_open_imports::restore_open_imports};
use super::import_restore_tests::Fixture;
use crate::home_files::ImportRecord;
use std::fs;

#[cfg(unix)]
#[test]
fn conditions_restore_read_only() {
    use crate::app::import_hash::import_hash;
    use crate::home_files::WrittenFile;
    use super::run_install_tests::read_only;
    for (case, token) in [("rename", "ruff.toml.old"), ("replace", "pyproject.toml"), ("remove", "tao-ruff.toml")] {
        let f = Fixture::new();
        let name = if case == "replace" { "pyproject.toml" } else { "ruff.toml" };
        let old = format!("{name}.old");
        f.write(&old, "saved");
        if case == "replace" { f.write(name, "[project]\n"); }
        f.write("sub/tao-ruff.toml", "unchanged");
        let show = |file: &str| f.project.join(file).display().to_string();
        let record = ImportRecord {
            time: "2026-01-01T00:00:00Z".into(), folder: f.project.display().to_string(), rules: show("sub/tao.toml"),
            settings: show(name), renamed: (case != "replace").then(|| show(&old)),
            cut_to: (case == "replace").then(|| show(&old)), cut: vec![],
            written: vec![WrittenFile { path: show("sub/tao-ruff.toml"), hash: import_hash(b"unchanged") }],
        };
        let dir = if case == "remove" { f.project.join("sub") } else { f.project.clone() };
        let error = read_only(&dir, || restore_import(&host::Disk, &record, &f.home, 0, &mut vec![]))
            .expect("restore directory did not become read-only")
            .unwrap_err();
        assert!(error.what.contains(token), "{case}: {}", error.what);
        assert_eq!(f.project.join(&old).exists(), case != "remove", "{case}");
        assert!(!f.record().exists(), "{case}");
    }
}

#[test]
fn restore_handles_cut_read_and_cleanup_errors() {
    for case in ["missing", "invalid bytes", "old directory", "blocked close", "unrecorded config"] {
        let f = Fixture::new();
        let settings = f.project.join("pyproject.toml");
        let old = f.project.join("pyproject.toml.ruff.old");
        let show = |path: &std::path::Path| path.display().to_string();
        let record = ImportRecord {
            time: "2026-01-01T00:00:00Z".into(), folder: show(&f.project), rules: show(&f.project.join("tao.toml")),
            settings: show(&settings), renamed: None, cut_to: Some(show(&old)), cut: vec![], written: vec![],
        };
        f.write("tao-ruff.toml", "keep");
        if case == "old directory" { fs::create_dir(&old).unwrap(); } else { fs::write(&old, "").unwrap(); }
        match case {
            "missing" => (),
            "invalid bytes" => fs::write(&settings, [255]).unwrap(),
            _ => f.write("pyproject.toml", "[project]\n"),
        }
        if case == "blocked close" { fs::create_dir_all(f.record()).unwrap(); }
        let result = restore_import(&host::Disk, &record, &f.home, 0, &mut Vec::new());
        match case {
            "unrecorded config" => {
                result.unwrap();
                assert_eq!(fs::read(f.project.join("tao-ruff.toml")).unwrap(), b"keep");
            }
            "blocked close" => {
                assert!(result.unwrap_err().fix.contains("imports.jsonl"));
                assert!(!old.exists());
            }
            "old directory" => assert!(result.unwrap_err().what.contains("pyproject.toml.ruff.old")),
            _ => {
                assert!(result.unwrap_err().what.contains("pyproject.toml"), "{case}");
                assert!(old.exists(), "{case}");
            }
        }
    }
}

#[test]
fn restore_is_silent_for_a_gone_ruff_config_and_names_an_unreadable_one() {
    for (case, expected_error) in [("deleted", None), ("directory", Some("not a regular file"))] {
        let f = Fixture::new();
        let settings = "line-length = 88\n";
        f.write("ruff.toml", settings);
        let (code, _, err) = f.call(crate::args::ImportMode::Import, None);
        assert_eq!(code, 0, "{case}: {err}");
        let config = f.project.join("tao-ruff.toml");
        assert!(config.is_file(), "{case}");
        fs::remove_file(&config).unwrap();
        if case == "directory" { fs::create_dir(&config).unwrap(); }
        let (code, out, err) = f.call(crate::args::ImportMode::Restore, None);
        assert_eq!(code, 0, "{case}: {err}");
        let kept: Vec<_> = out.lines().filter(|line| line.starts_with("kept ") && line.contains("tao-ruff.toml")).collect();
        let expected = expected_error.map(|why| format!("kept {}: {why}", config.display()));
        assert_eq!(kept, expected.iter().map(String::as_str).collect::<Vec<_>>(), "{case}: {out}");
        if case == "deleted" { assert!(!out.lines().any(|line| line.contains("tao-ruff.toml")), "{out}"); }
        assert_eq!(fs::read(f.project.join("ruff.toml")).unwrap(), settings.as_bytes(), "{case}");
        if case == "directory" { assert!(config.is_dir()); } else { assert!(!config.exists()); }
        assert!(read_imports(&f.home).unwrap().is_empty(), "{case}");
    }
}

#[test]
fn unreadable_record_stops_restore() {
    for case in ["missing", "invalid bytes", "directory", #[cfg(unix)] "symbolic link"] {
        let f = Fixture::new();
        fs::create_dir_all(f.record().parent().unwrap()).unwrap();
        match case {
            "invalid bytes" => fs::write(f.record(), [255]).unwrap(),
            "directory" => fs::create_dir(f.record()).unwrap(),
            #[cfg(unix)]
            "symbolic link" => {
                let target = f.home.join("record-target");
                fs::write(&target, "").unwrap();
                std::os::unix::fs::symlink(target, f.record()).unwrap();
            }
            _ => (),
        }
        let result = restore_open_imports(&host::Disk, &f.home, 0, &mut Vec::new());
        if case == "missing" {
            result.unwrap();
            assert!(read_imports(&f.home).unwrap().is_empty());
        } else {
            assert!(result.unwrap_err().contains("imports.jsonl"), "{case}");
            assert!(read_imports(&f.home).unwrap_err().contains("imports.jsonl"), "{case}");
        }
    }
}
