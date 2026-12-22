// codechi:test zut
//! ZUT for dart_entry.rs: the entry's names, its check run's command (no pick, no config) with and without paths given
//! (`narrow_cmd`) and its version read from dart 3.14.1's real `--version` line (fixtures/commands.txt).

use super::DART;
use crate::entry::{entry_cmd, narrow_cmd, Params};
use procio::Output;
use rules::{Engine, RelPath};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

#[test]
fn dart_entry_builds_the_command_and_reads_the_version() {
    let cmd = entry_cmd(&DART, OsStr::new("unused_local_variable"), &[], Some("x.yaml"), Path::new("/w/pkg"), crate::fake_ports::fake_ports());
    assert_eq!((DART.name, DART.engine, DART.program), ("dart", Engine::Dart, "dart"));
    assert_eq!((DART.needs, DART.never), (&["dart"][..], None));
    assert!(matches!(DART.params, Params::Args(&[])));
    assert_eq!(cmd.program, OsString::from("dart"));
    let args = ["--suppress-analytics", "analyze", "--format", "machine", "."];
    assert_eq!(cmd.args, args.map(OsString::from));
    assert_eq!(cmd.cwd, Some(PathBuf::from("/w/pkg")));
    let probe = DART.version.unwrap();
    assert_eq!(probe.args, ["--suppress-analytics", "--version"]);
    let line = b"Dart SDK version: 3.14.1 (stable) (Tue Nov 17 00:01:24 2026 -0800) on \"macos_arm64\"\n";
    let out = Output { code: Some(0), stdout: line.to_vec(), stderr: vec![] };
    assert_eq!((probe.read)(&out), Some("3.14.1".to_string()));
    assert_eq!((DART.unknown)(&out, "unused_local_variable"), None);
}

/// The check run with and without paths given: the `.dart` files of `only` replace `.` (`/w/pkg` does not exist, so no
/// entry is a folder on disk).
#[test]
fn the_command_is_narrowed_to_the_paths_given() {
    let fixed = ["--suppress-analytics", "analyze", "--format", "machine"];
    let rows: [(&str, &[&str], &[&str]); 3] = [
        ("no paths: the folder", &[], &["."]),
        ("paths in place of the folder", &["lib/a.dart", "bin/main.dart"], &["./lib/a.dart", "./bin/main.dart"]),
        ("no Dart file among the paths: the folder", &["README.md"], &["."]),
    ];
    for (name, only, tail) in rows {
        let only: Vec<RelPath> = only.iter().map(|path| RelPath::new(path)).collect();
        let cmd = entry_cmd(&DART, OsStr::new("unused_local_variable"), &[], None, Path::new("/w/pkg"), crate::fake_ports::fake_ports());
        let cmd = narrow_cmd(&DART, cmd, Path::new("/w/pkg"), &only);
        assert_eq!(cmd.args, [&fixed[..], tail].concat().iter().map(OsString::from).collect::<Vec<_>>(), "{name}");
    }
}
