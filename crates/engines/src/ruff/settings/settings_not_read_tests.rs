// codechi:test zut
use super::settings_not_read;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::EnginePorts;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use rules::{RelPath, RuleFile};
use std::path::Path;

#[test]
fn settings_not_read_file_states() {
    let top = Path::new(FAKE_TOP);
    let empty = "version = 1\n";
    let discovered = "version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E7'\nfix = 'f'\n";
    let configured = format!("{discovered}config = 'cfg/ruff.toml'\n");
    let ruff: &[&str] = &["sub/ruff.toml"];
    let chain: &[&str] = &["cfg/ruff.toml", "sub/ruff.toml"];
    let pkg = &top.join("pkg");
    let missing = &top.join("missing");
    let files = || FakeFiles::new().with_file(top.join("sub/ruff.toml"), b"[lint]\nselect = ['F']\n");
    let inherited = || FakeFiles::new()
        .with_file(top.join("ruff.toml"), b"extend = 'pkg/sub/ruff.toml'\n")
        .with_file(pkg.join("sub/ruff.toml"), b"[lint]\nselect = ['F']\n");
    let mut failed = Vec::new();
    for (name, rules, root, folder, listed, files, expected) in [
        (
            "failed look at settings name", empty, top, top, ruff,
            files().with_failing_call(FilesOp::ReadInfo, 1, FileError::Other("denied".into())),
            Ok(vec![RelPath::new("sub/ruff.toml")]),
        ),
        (
            "unresolved listed path", empty, top, top, ruff,
            files().with_failing_call(FilesOp::ResolveFile, 1, FileError::NotFound),
            Ok(vec![RelPath::new("sub/ruff.toml")]),
        ),
        (
            "pyproject with ruff table", empty, top, top, &["sub/pyproject.toml"],
            FakeFiles::new().with_file(top.join("sub/pyproject.toml"), b"[tool.ruff]\nline-length = 90\n"),
            Ok(vec![RelPath::new("sub/pyproject.toml")]),
        ),
        (
            "linked parent", empty, top, top, ruff,
            FakeFiles::new().with_file(top.join("real/ruff.toml"), b"").with_link(top.join("sub"), "real"),
            Ok(vec![]),
        ),
        (
            "unresolved parent", empty, top, top, ruff,
            files().with_failing_call(FilesOp::ResolveDir, 4, FileError::NotFound),
            Ok(vec![]),
        ),
        (
            "chain through alias", &configured, top, top, chain,
            files().with_file(top.join("cfg/ruff.toml"), b"extend = 'alias.toml'\n")
                .with_link(top.join("cfg/alias.toml"), "../sub/ruff.toml"),
            Ok(vec![]),
        ),
        (
            "broken chain", &configured, top, top, chain,
            FakeFiles::new().with_file(top.join("cfg/ruff.toml"), b"extend = '../sub/ruff.toml'\n")
                .with_file(top.join("sub/ruff.toml"), b"not = [valid"),
            Ok(vec![RelPath::new("sub/ruff.toml")]),
        ),
        (
            "unresolved rule folder", empty, top, top, ruff,
            files().with_failing_call(FilesOp::ResolveDir, 1, FileError::NotFound),
            Err(format!("cannot resolve the rule file's folder {FAKE_TOP}: no such file or folder")),
        ),
        (
            "unresolved root above rule folder", discovered, top, pkg, &["pkg/sub/ruff.toml"],
            inherited().with_failing_call(FilesOp::ResolveDir, 3, FileError::NotFound),
            Ok(vec![]),
        ),
        (
            "missing root outside rule folder", discovered, missing, pkg, &["pkg/sub/ruff.toml"],
            inherited(),
            Ok(vec![RelPath::new("sub/ruff.toml")]),
        ),
    ] {
        let row = std::panic::catch_unwind(move || {
            let repo = fake_copy(listed);
            let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
            let file = RuleFile::parse(rules, folder).unwrap();
            assert_eq!(settings_not_read(&file, root, ports), expected);
        });
        if row.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
