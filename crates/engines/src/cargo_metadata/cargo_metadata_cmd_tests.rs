// codechi:test rit
//! Unit test for cargo_metadata_cmd.rs: the program, the exact argument list and the working folder, with and without a
//! manifest. Nothing runs.

use super::cargo_metadata_cmd;
use procio::Cmd;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[test]
fn cargo_metadata_cmd_cases() {
    let base = ["metadata", "--no-deps", "--format-version", "1", "--offline"];
    let rows: [(&str, Option<&str>, Vec<&str>); 2] = [
        ("no manifest", None, base.to_vec()),
        ("a manifest", Some("/w/a/Cargo.toml"), [&base[..], &["--manifest-path", "/w/a/Cargo.toml"]].concat()),
    ];
    for (label, manifest, args) in rows {
        let expected = Cmd {
            args: args.into_iter().map(OsString::from).collect(),
            cwd: Some(PathBuf::from("/w")),
            ..Cmd::new("cargo")
        };
        assert_eq!(cargo_metadata_cmd(Path::new("/w"), manifest.map(Path::new)), expected, "{label}");
    }
}
