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
fn ruff_project_rule_read_distinguishes_absent_selectors_from_unreadable_settings() {
    let file = RuleFile::parse("version = 1\n", Path::new(".")).unwrap();
    let rows = [
        ("ruff.toml", "[lint]\nselect = ['E', 'F']\n", Ok(Some("E,F"))),
        ("ruff.toml", "line-length = 88\n", Ok(None)),
        ("tao.toml", "version = 1\n", Ok(None)),
        ("ruff.toml", "extend = 'missing.toml'\n", Err("missing.toml")),
    ];
    for (name, text, expected) in rows {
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
    }
}
