// codechi:test zut
use super::cargo_audit_reads;
use crate::reads_at::ReadsAt;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use rules::RuleFile;
use std::path::{Path, PathBuf};

#[test]
fn cargo_audit_reads_cases() {
    let rows: &[(Option<&str>, &str, &[&str], &[&str])] = &[
        (None, "local", &["/repo/pkg/local/.cargo/audit.toml"], &["/repo/pkg/local/.cargo/audit.toml"]),
        (None, "/home", &[], &[]),
        (
            None, "/home", &["/repo/.cargo/audit.toml", "/home/.cargo/audit.toml"],
            &["/home/.cargo/audit.toml"],
        ),
        (
            Some("/other"), "/home", &["/home/.cargo/audit.toml", "/other/audit.toml"],
            &["/other/audit.toml"],
        ),
        (
            Some(""), "/home", &["/home/.cargo/audit.toml", "/other/audit.toml"],
            &["/home/.cargo/audit.toml"],
        ),
        (
            None, "/home", &["/repo/pkg/.cargo/audit.toml", "/home/.cargo/audit.toml"],
            &["/repo/pkg/.cargo/audit.toml"],
        ),
    ];
    let local = "/repo/pkg/.cargo/audit.toml";
    let unavailable = [
        ("config is a folder", FakeFiles::new().with_folder(local)),
        ("unreadable config", FakeFiles::new().with_file(local, "")
            .with_failing_call(FilesOp::ReadBytes, 1, FileError::Outside)),
    ];
    let cases = rows.iter().map(|&row| ("config", FakeFiles::new(), row));
    let missing = unavailable.map(|(name, files)| (name, files, (None, "/home", &[][..], &[][..])));
    for (name, files, (cargo_home, home, present, want)) in cases.chain(missing) {
        let text = "version = 1\n[[rule]]\nid = \"a\"\nengine = \"cargo-audit\"\ncheck = \"vulnerability\"\nfix = \"f\"\n";
        let rule = &RuleFile::parse(text, Path::new(".")).unwrap().rules[0];
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"),
            top: Path::new("/repo"),
            files: &[],
            fs: &present.iter().fold(files, |fs, path| fs.with_file(path, "")),
            env: &|key| match key {
                crate::HOME_VAR => Some(home.into()),
                "CARGO_HOME" => cargo_home.map(Into::into),
                _ => None,
            },
        };
        assert_eq!(cargo_audit_reads(rule, &at), want.iter().map(PathBuf::from).collect::<Vec<_>>(), "{name}: {cargo_home:?} {home}: {present:?}");
    }
}
