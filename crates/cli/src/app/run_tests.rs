// codechi:test zut
use super::{run, ProcessValues};
use crate::USAGE;
use ports_fakes::FakeClock;
use std::io;
use std::path::Path;

fn process(clock: &FakeClock) -> ProcessValues<'_> {
    ProcessValues {
        home: None,
        vars: engines::EnvVars::default(),
        exe: Err(io::Error::other("no exe")),
        interactive: false,
        clock,
    }
}

fn run_with(args: &[&str]) -> (u8, String, String) {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&args, Path::new("/nowhere"), process(&FakeClock::new(0)), &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn help_prints_the_usage_and_exits_0() {
    let (code, out, err) = run_with(&["help"]);
    assert_eq!(code, 0);
    assert_eq!(out, USAGE);
    assert!(out.contains("cctao rules [--rules <path>] [--json]\n"), "{out}");
    assert_eq!(err, "");
}

#[test]
fn command_help_prints_only_its_usage_and_exits_0() {
    let lines: Vec<_> = USAGE.lines().collect();
    let cases: &[(&[&str], usize)] = &[
        (&["install", "--mode", "mcp", "--help"], 5),
        (&["check", "-h"], 1),
        (&["--version", "--help"], 12),
    ];
    for &(args, index) in cases {
        let (code, out, err) = run_with(args);
        assert_eq!((code, out, err.as_str()), (0, format!("{}\n", lines[index]), ""), "{args:?}");
    }
}

#[test]
fn no_arguments_is_help() {
    let (code, out, _) = run_with(&[]);
    assert_eq!(code, 0);
    assert!(out.contains("cctao --version\n"), "{out}");
}

#[test]
fn version_prints_cctao_the_workspace_version_and_the_commit() {
    let (code, out, err) = run_with(&["--version"]);
    assert_eq!(code, 0);
    let commit = env!("CCTAO_COMMIT");
    assert_eq!(out, format!("cctao {} ({commit})\n", env!("CARGO_PKG_VERSION")));
    if env!("CCTAO_CHECKOUT") == "yes" {
        assert_eq!(commit.len(), 12, "{commit}");
        assert!(commit.chars().all(|ch| matches!(ch, '0'..='9' | 'a'..='f')), "{commit}");
    }
    assert_eq!(err, "");
}

#[test]
fn control_escape_parse_failure_on_stderr() {
    let (code, out, err) = run_with(&["bad\u{1b}command"]);
    assert_eq!(code, 2);
    assert_eq!(out, "");
    assert!(err.contains("bad\\u{1b}command"), "{err:?}");
    assert!(!err.contains('\u{1b}'), "{err:?}");
}

#[test]
fn control_escape_real_host_error_on_stderr() {
    let clock = FakeClock::new(0);
    let process = ProcessValues {
        home: Some(std::path::PathBuf::from("rel\u{1b}home")),
        ..process(&clock)
    };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&["install".to_string()], Path::new("/nowhere"), process, &mut out, &mut err);
    let err = String::from_utf8(err).unwrap();
    assert_eq!(code, 2);
    assert!(out.is_empty());
    assert!(err.contains("rel\\u{1b}home"), "{err:?}");
    assert!(!err.contains('\u{1b}'), "{err:?}");
}

#[test]
fn a_usage_error_goes_to_stderr_with_exit_2() {
    let (code, out, err) = run_with(&["frobnicate"]);
    assert_eq!(code, 2);
    assert_eq!(out, "");
    assert_eq!(err, "cctao: unknown command 'frobnicate'\nnext: Run cctao help to see the commands.\n");
}

#[test]
fn an_install_usage_error_exits_2_on_stderr_before_any_disk_step() {
    let (code, out, err) = run_with(&["install", "--mode", "mcp"]);
    assert_eq!(code, 2);
    assert_eq!(out, "");
    assert_eq!(
        err,
        "cctao: --mode mcp is not supported\nnext: Write --mode skill: cctao wires a skill only, no MCP.\n"
    );
}

#[test]
fn an_argument_after_uninstall_exits_2_on_stderr_before_any_disk_step() {
    let (code, out, err) = run_with(&["uninstall", "now"]);
    assert_eq!(code, 2);
    assert_eq!(out, "");
    assert_eq!(err, "cctao: unexpected argument 'now' after uninstall\nnext: Run cctao uninstall with nothing after it.\n");
}

#[test]
fn help_and_version_report_output_failures() {
    for args in [&["help"][..], &["check", "-h"][..], &["--version"][..]] {
        let args: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
        let mut out = super::failing_out::FailingOut::after(0);
        let mut err = Vec::new();
        assert_eq!(run(&args, Path::new("/nowhere"), process(&FakeClock::new(0)), &mut out, &mut err), 2, "{args:?}");
        assert_eq!(err, b"cctao: cannot write the report: disk full\n", "{args:?}");
    }
}

#[test]
fn a_command_needing_the_home_folder_exits_2_when_none_is_passed() {
    let rows: &[&[&str]] = &[&["install"], &["uninstall"], &["state", "off"]];
    for args in rows {
        let (code, out, err) = run_with(args);
        assert_eq!(code, 2, "{args:?}");
        assert_eq!(out, "", "{args:?}");
        assert_eq!(err, format!("cctao: {} is not set\nnext: Set {} to your home folder, then run the command again.\n", engines::HOME_VAR, engines::HOME_VAR), "{args:?}");
    }
}
