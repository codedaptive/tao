// codechi:test zut
use super::cargo_audit_reads;
use crate::reads_at::ReadsAt;
use rules::RuleFile;
use std::path::{Path, PathBuf};

#[test]
fn cargo_audit_reads_cases() {
    let rows: &[(&str, &[&str], &[&str])] = &[
        (
            "", &["/repo/.cargo/audit.toml", "/home/.cargo/audit.toml"],
            &["/home/.cargo/audit.toml"],
        ),
        (
            "CARGO_HOME", &["/home/.cargo/audit.toml", "/other/audit.toml"],
            &["/other/audit.toml"],
        ),
        (
            "", &["/repo/pkg/.cargo/audit.toml", "/home/.cargo/audit.toml"],
            &["/repo/pkg/.cargo/audit.toml"],
        ),
    ];
    for &(variable, present, want) in rows {
        let text = "version = 1\n[[rule]]\nid = \"a\"\nengine = \"cargo-audit\"\ncheck = \"vulnerability\"\nfix = \"f\"\n";
        let rule = &RuleFile::parse(text, Path::new(".")).unwrap().rules[0];
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"),
            top: Path::new("/repo"),
            files: &[],
            read: &|path| present.iter().any(|p| path == Path::new(p)).then(String::new),
            fs: &ports_fakes::FakeFiles::new(),
            env: &|key| match key {
                crate::HOME_VAR => Some("/home".into()),
                _ if key == variable => Some("/other".into()),
                _ => None,
            },
        };
        assert_eq!(cargo_audit_reads(rule, &at), want.iter().map(PathBuf::from).collect::<Vec<_>>(), "{present:?}");
    }
}
