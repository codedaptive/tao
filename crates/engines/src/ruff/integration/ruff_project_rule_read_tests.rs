// codechi:test zit
use crate::entry::TempDir;
use crate::ruff::ruff_project_rule_read;
use rules::RuleFile;
use std::path::Path;

#[test]
fn ruff_project_rule_read_reports_a_missing_rule_folder() {
    let root = TempDir::write(&host::Disk, "ruff-missing-folder", "tao.toml", "version = 1\n").unwrap();
    let file = RuleFile::parse("version = 1\n", Path::new("missing")).unwrap();
    let error = ruff_project_rule_read(&file, &root.path, crate::disk_ports::disk_ports()).unwrap_err();
    let path = root.path.join("missing");
    assert_eq!(error, format!("cannot resolve the rule file's folder {}: no such file or folder", path.display()));
}

#[test]
fn ruff_project_rule_read_rows() {
    use ports::FileError;
    use ports_fakes::{FakeFiles, FilesOp};

    let mut failed = Vec::new();
    let root = Path::new(if cfg!(windows) { "C:\\" } else { "/" }).join("w");
    let repo = root.join("r");
    let app = root.join("app");
    let nested = RuleFile::parse("version = 1\n", Path::new("app")).unwrap();
    let linked = || FakeFiles::new().with_folder(&app).with_link(&repo, ".")
        .with_file(root.join("ruff.toml"), "select = ['E']");
    let plain = || FakeFiles::new().with_folder(&repo).with_folder(repo.join("app"));
    for (name, unresolved, mut files, expected) in [
        ("root resolved", false, linked(), Some("E")),
        ("root unresolved", true, linked(), None),
        ("root unresolved, settings in the folder", true, linked().with_file(app.join("ruff.toml"), "select = ['F']"), Some("F")),
        ("unresolved, settings above the supplied path", true,
            plain().with_file(root.join("ruff.toml"), "[lint]\nselect = ['E']\n"), None),
        ("unresolved, settings at the supplied path", true,
            plain().with_file(repo.join("ruff.toml"), "[lint]\nselect = ['F']\n"), Some("F")),
    ] {
        let row = std::panic::catch_unwind(|| {
            if unresolved { files = files.with_failing_call(FilesOp::ResolveDir, 2, FileError::NotFound); }
            let ports = crate::EnginePorts { files: &files, ..crate::fake_ports::fake_ports() };
            let got = ruff_project_rule_read(&nested, &repo, ports).unwrap();
            assert_eq!(got.as_ref().map(|rule| rule.check.as_str()), expected, "{name}");
        });
        if row.is_err() { failed.push(name); }
    }
    let file = RuleFile::parse("version = 1\n", Path::new(".")).unwrap();
    let rows = [
        ("ruff.toml", "[lint]\nselect = ['E', 'F']\n", Ok(Some("E,F"))),
        ("ruff.toml", "line-length = 88\n", Ok(None)),
        ("tao.toml", "version = 1\n", Ok(None)),
        ("ruff.toml", "extend = 'missing.toml'\n", Err("missing.toml")),
    ];
    for (name, text, expected) in rows {
        let row = std::panic::catch_unwind(|| {
            let root = TempDir::write(&host::Disk, "ruff-project-rule-read", name, text).unwrap();
            let got = ruff_project_rule_read(&file, &root.path, crate::disk_ports::disk_ports());
            match expected {
                Ok(check) => assert_eq!(got.unwrap().as_ref().map(|rule| rule.check.as_str()), check, "{name}: {text}"),
                Err(missing) => {
                    let path = root.path.canonicalize().unwrap().join(missing);
                    let error = got.unwrap_err();
                    assert!(error.starts_with(&format!("cannot read the ruff settings {}: ", path.display())), "{error}");
                }
            }
        });
        if row.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
