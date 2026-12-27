// codechi:test zut
use super::cargo_audit_reads;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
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
    let cases = rows.iter().map(|&(cargo_home, home, present, paths)| {
        ("config", FakeFiles::new(), cargo_home, home, present, Ok(paths))
    });
    for (name, files, cargo_home, home, present, want) in cases.chain([
        ("config is a folder", FakeFiles::new().with_folder(local), None, "/home", &[][..], Ok(&[][..])),
        ("unreadable config", FakeFiles::new().with_file(local, b"\xff\xfe"), None, "/home", &[][..],
            Err("/repo/pkg/.cargo/audit.toml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file")),
    ]) {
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
        let want = want.map(|paths| paths.iter().map(PathBuf::from).collect::<Vec<_>>()).map_err(String::from);
        let got = cargo_audit_reads(rule, &at).map_err(|why| why.replace('\\', "/"));
        assert_eq!(got, want, "{name}: {cargo_home:?} {home}: {present:?}");
    }
}

#[test]
fn cargo_audit_reads_cargo_home_nested_unreadable() {
    let rule = rules::Rule::new("r", rules::Engine::CargoAudit, "vulnerability");
    let at = ReadsAt {
        folder: Path::new("/repo/pkg"), top: Path::new("/repo"), files: &[],
        fs: &FakeFiles::new().with_file("/repo/pkg/u/h/audit.toml", b"\xff\xfe"),
        env: &|key| (key == "CARGO_HOME").then(|| "u/h".into()),
    };
    let expected = if cfg!(windows) {
        r"/repo/pkg\u\h\audit.toml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/repo/pkg/u/h/audit.toml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(cargo_audit_reads(&rule, &at), Err(expected.into()));
}
