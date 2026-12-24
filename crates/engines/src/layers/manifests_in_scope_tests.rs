// codechi:test zut
use super::manifests_in_scope;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::types::Stop;
use crate::EnginePorts;
use ports::RepoError;
use ports_fakes::{FakeFiles, RepoCall};
use rules::RuleFile;
use std::path::{Path, PathBuf};

#[test]
fn manifests_in_scope_cases() {
    let top = Path::new(FAKE_TOP);
    let text = "version = 1\n[[rule]]\nid = 'r'\nengine = 'cargo-metadata'\ncheck = 'layers'\nfix = 'f'\n\
                params = { layers = ['libs', 'apps'] }\npaths = ['libs/**']\n";
    let file = RuleFile::parse(text, top).unwrap();
    let files = FakeFiles::new().with_folder(top).with_folder(top.join("libs"))
        .with_folder(top.join("libs/z")).with_folder(top.join("libs/a"))
        .with_file(top.join("libs/readme.md"), "").with_file(top.join("Cargo.toml"), "")
        .with_file(top.join("libs/z/Cargo.toml"), "").with_file(top.join("libs/a/Cargo.toml"), "");
    let cases = [
        ("no matching manifest", fake_copy(&["libs/readme.md"]), Ok(vec![])),
        ("outside scope", fake_copy(&["Cargo.toml", "libs/a/Cargo.toml"]), Ok(vec![PathBuf::from("libs/a/Cargo.toml")])),
        (
            "sorted paths",
            fake_copy(&["libs/z/Cargo.toml", "libs/a/Cargo.toml"]),
            Ok(vec![PathBuf::from("libs/a/Cargo.toml"), PathBuf::from("libs/z/Cargo.toml")]),
        ),
        (
            "listing failed",
            fake_copy(&["libs/a/Cargo.toml"]).with_failure(
                RepoCall::TrackedEntries, RepoError::Failed { message: "bad index".into(), exit_status: Some(128) },
            ),
            Err(Stop::Failed { code: Some(128), stderr: "bad index".into() }),
        ),
    ];
    for (label, repo, expected) in cases {
        let ports = EnginePorts { files: &files, repo: &repo, ..fake_ports() };
        let got = manifests_in_scope(&file.rules[0], top, |path| path.ends_with("Cargo.toml"), ports);
        assert_eq!(got, expected, "{label}");
    }
}
