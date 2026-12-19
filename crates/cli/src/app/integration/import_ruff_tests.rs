// codechi:test zit
use super::import_restore_tests::{Fixture, SETTINGS};
use crate::app::import_ruff::import_ruff;
use engines::ruff::SettingsVerdict;
use std::fs;

#[test]
fn conditions_import_read_back() {
    let f = Fixture::new();
    f.write("ruff.toml", SETTINGS);
    let rules = f.project.join("tao.toml");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let got = import_ruff(&host::Disk, &rules, &f.project, Some((&f.home, 0)), &|_| {
        f.write("tao.toml", "version = 2\n");
        SettingsVerdict::Accepted
    }, &mut out, &mut err);
    assert_eq!(got, 2);
    assert!(out.is_empty());
    assert!(String::from_utf8(err).unwrap().contains("tao.toml"));
    assert_eq!(fs::read(rules).unwrap(), b"version = 2\n");
    assert!(!f.record().exists());
}

#[test]
fn import_channels() {
    for (label, code, stdout, stderr) in [
        ("invalid", 2, "tao.toml", ""), ("blocked", 2, "", "imports.jsonl"),
        ("success", 0, "imports.jsonl", ""),
    ] {
        let f = Fixture::new();
        f.write("ruff.toml", SETTINGS);
        if label == "invalid" { f.write("tao.toml", "["); }
        if label == "blocked" { fs::write(f.home.join(".local"), "block").unwrap(); }
        let rules = f.project.join("tao.toml");
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let got = import_ruff(&host::Disk, &rules, &f.project, Some((&f.home, 0)), &|_| SettingsVerdict::Accepted, &mut out, &mut err);
        assert_eq!(got, code, "{label}");
        for (bytes, token) in [(out, stdout), (err, stderr)] {
            assert_eq!(bytes.is_empty(), token.is_empty(), "{label}");
            assert!(String::from_utf8(bytes).unwrap().contains(token), "{label}");
        }
        if label == "blocked" {
            assert_eq!(fs::read_to_string(rules).unwrap(), "version = 1\n# keep this comment\n");
            assert!(!f.project.join("tao-ruff.toml").exists());
        }
    }
}
