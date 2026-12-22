// codechi:test rit
//! Unit tests for package_cmd.rs: clippy's check run with and without paths given, through a host that answers `cargo
//! metadata` with a hand-built answer and records what it is asked to run. Nothing runs; the folder does not exist,
//! so each manifest is read as printed.

use super::package_cmd;
use crate::host::Host;
use crate::types::Stop;
use procio::{Cmd, Output, ProcError};
use rules::RelPath;
use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// An absolute folder on this platform: `/w` is not absolute on Windows.
const W: &str = if cfg!(windows) { "C:/w" } else { "/w" };

const CHECK: [&str; 6] = ["clippy", "--all-targets", "--message-format=json", "--quiet", "--", "--warn=clippy::bool_comparison"];

fn os(args: &[&str]) -> Vec<OsString> {
    args.iter().map(OsString::from).collect()
}

/// `cargo metadata`'s answer for a virtual workspace at `W` with members one, two, one/inner and two/extra, every one a
/// default member but extra.
fn metadata() -> Vec<u8> {
    let package = |name: &str, dir: &str| {
        format!(r#"{{"name":"{name}","id":"{name}#0.1.0","manifest_path":"{W}/{dir}/Cargo.toml","dependencies":[]}}"#)
    };
    let packages = [package("one", "one"), package("two", "two"), package("inner", "one/inner"), package("extra", "two/extra")].join(",");
    let defaults = r#"["one#0.1.0","two#0.1.0","inner#0.1.0"]"#;
    format!(r#"{{"packages":[{packages}],"workspace_default_members":{defaults}}}"#).into_bytes()
}

#[test]
fn package_cmd_cases() {
    let probe = os(&["metadata", "--no-deps", "--format-version", "1", "--offline"]);
    let with = |packages: &[&str]| {
        let mut args = os(&CHECK[..4]);
        args.extend(packages.iter().flat_map(|name| os(&["-p", name])));
        args.extend(os(&CHECK[4..]));
        Ok(args)
    };
    let none = Err(Stop::NoFiles { why: rules::NO_FILE_UNDER_PATHS_WHY.to_string() });
    // (case, only, the command's arguments or the stop, whether cargo metadata ran)
    let rows: [(&str, &[&str], Result<Vec<OsString>, Stop>, bool); 9] = [
        ("no paths: the command as built", &[], Ok(os(&CHECK)), false),
        ("a file: its package", &["one/src/lib.rs"], with(&["one"]), true),
        ("two files of one package: it once", &["one/src/lib.rs", "one/src/other.rs"], with(&["one"]), true),
        ("a nested package's file: the nearest package", &["one/inner/src/lib.rs"], with(&["inner"]), true),
        ("a folder: its package and those under it, in path order", &["two/src/lib.rs", "one"], with(&["two", "one", "inner"]), true),
        ("a path in no package beside one that is", &["build.rs", "two/src"], with(&["two"]), true),
        ("no path in a package: not run", &["build.rs"], none.clone(), true),
        ("a path only in a member that is not a default: not run", &["two/extra/src/lib.rs"], none, true),
        ("a folder holding a default and a non-default member: the default alone", &["two"], with(&["two"]), true),
    ];
    for (case, only, want, probed) in rows {
        let seen = RefCell::new(Vec::new());
        let run = |cmd: &Cmd| -> Result<Output, ProcError> {
            seen.borrow_mut().push(cmd.clone());
            Ok(Output { code: Some(0), stdout: metadata(), stderr: Vec::new() })
        };
        let on_path = |_: &str| -> bool { panic!("package_cmd looks nothing up on PATH") };
        let only: Vec<RelPath> = only.iter().map(|path| RelPath::new(path)).collect();
        let raw_chars = Cell::new(None);
        let host = Host { run: &run, on_path: &on_path, raw_chars: &raw_chars, skipped: &Default::default(), base: None, only: &only };
        let cmd = Cmd { args: os(&CHECK), cwd: Some(PathBuf::from(W)), ..Cmd::new("cargo") };
        let got = package_cmd(cmd, Path::new(W), Path::new(W), &host);
        assert_eq!(got.map(|cmd| cmd.args), want, "{case}");
        let ran: Vec<(OsString, Vec<OsString>, Option<PathBuf>)> =
            seen.into_inner().into_iter().map(|cmd| (cmd.program, cmd.args, cmd.cwd)).collect();
        let want_ran = if probed { vec![(OsString::from("cargo"), probe.clone(), Some(PathBuf::from(W)))] } else { vec![] };
        assert_eq!(ran, want_ran, "{case}: runs");
        assert_eq!(raw_chars.get(), None, "{case}: the probe is not counted");
    }
}
