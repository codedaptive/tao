// codechi:test zut
use std::path::PathBuf;

use super::{
    parse_args, BaselineArgs, CheckArgs, Command, ImportArgs, ImportMode, InstallArgs, RulesArgs, Since, StateArgs,
    StatsArgs, UsageError,
};
use crate::Harness;

fn parse(args: &[&str]) -> Result<Command, UsageError> {
    parse_args(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>())
}

fn error(what: &str, fix: &str) -> UsageError {
    UsageError { what: what.to_string(), fix: fix.to_string() }
}

#[test]
fn no_arguments_is_help() {
    assert_eq!(parse(&[]), Ok(Command::Help));
}

#[test]
fn each_help_form_is_help() {
    assert_eq!(parse(&["help"]), Ok(Command::Help));
    assert_eq!(parse(&["--help"]), Ok(Command::Help));
    assert_eq!(parse(&["-h"]), Ok(Command::Help));
}

#[test]
fn command_help_precedes_argument_validation() {
    let cases: &[(&str, &[&str])] = &[
        ("check", &["check", "--rules", "--help"]),
        ("check", &["check", "-h", "--json"]),
        ("check", &["check", "--help", "--help"]),
        ("rules", &["rules", "--loosened", "--help"]),
        ("rules", &["rules", "-h", "--base"]),
        ("baseline", &["baseline", "--help", "--json"]),
        ("baseline", &["baseline", "-h"]),
        ("baseline", &["baseline", "test", "--set", "-h"]),
        ("install", &["install", "--help", "--target"]),
        ("install", &["install", "--mode", "mcp", "-h"]),
        ("uninstall", &["uninstall", "now", "--help"]),
        ("uninstall", &["uninstall", "-h", "-y"]),
        ("state", &["state", "off", "--help"]),
        ("state", &["state", "-h", "--json"]),
        ("config", &["config", "--help"]),
        ("config", &["config", "relocate", "--json", "-h"]),
        ("stats", &["stats", "--help", "--json"]),
        ("stats", &["stats", "--since", "x", "-h"]),
        ("import", &["import", "--help", "--dry-run"]),
        ("import", &["import", "ruff", "--restore", "-h"]),
        ("help", &["help", "--json", "--help"]),
        ("help", &["help", "-h", "--bad"]),
        ("help", &["help", "-h"]),
        ("--version", &["--version", "--help"]),
        ("--version", &["--version", "-h", "x"]),
    ];
    for &(word, args) in cases {
        assert_eq!(parse(args), Ok(Command::HelpFor(word)), "{args:?}");
    }
    for args in [["--help", "x"], ["-h", "x"]] {
        assert!(parse(&args).is_err(), "{args:?}");
    }
}

#[test]
fn version() {
    assert_eq!(parse(&["--version"]), Ok(Command::Version));
}

#[test]
fn an_argument_after_help_is_refused() {
    assert_eq!(
        parse(&["help", "rules"]),
        Err(error("unexpected argument 'rules' after help", "Run cctao help with nothing after it."))
    );
    assert_eq!(
        parse(&["-h", "x"]),
        Err(error("unexpected argument 'x' after -h", "Run cctao -h with nothing after it."))
    );
}

#[test]
fn an_argument_after_version_is_refused() {
    assert_eq!(
        parse(&["--version", "--json"]),
        Err(error("unexpected argument '--json' after --version", "Run cctao --version with nothing after it."))
    );
}

#[test]
fn rules_command() {
    assert_eq!(
        parse(&["rules", "--rules", "t.toml", "--json"]),
        Ok(Command::Rules(RulesArgs { rules: Some(PathBuf::from("t.toml")), json: true, ..RulesArgs::default() }))
    );
}

#[test]
fn check_command() {
    assert_eq!(
        parse(&["check", "--kind", "quality", "src"]),
        Ok(Command::Check(CheckArgs {
            kind: Some(rules::Kind::Quality),
            paths: vec![PathBuf::from("src")],
            ..CheckArgs::default()
        }))
    );
}

#[test]
fn baseline_command() {
    assert_eq!(
        parse(&["baseline", "test", "--set", "house@1", "--json"]),
        Ok(Command::Baseline(BaselineArgs { set: Some("house@1".to_string()), json: true }))
    );
    assert_eq!(parse(&["baseline"]), Err(error("cctao baseline needs a subcommand", "Run cctao baseline test.")));
    assert_eq!(
        parse(&["baseline", "test", "--json", "--json"]),
        Err(error("--json given twice", "Give --json once."))
    );
}

#[test]
fn sub_parser_errors_come_through() {
    let rows: &[(&str, &[&str], UsageError)] = &[
        (
            "base without loosened",
            &["rules", "--base", "main"],
            error("--base is only for cctao rules --loosened", "Add --loosened, or leave --base out."),
        ),
        (
            "unknown command before help",
            &["frobnicate", "--help"],
            error("unknown command 'frobnicate'", "Run cctao help to see the commands."),
        ),
        (
            "stats error before duplicate flag",
            &["stats", "--json", "--json", "--bogus"],
            error("unknown argument '--bogus' for cctao stats", "Run cctao stats [--since <period>] [--json]."),
        ),
        (
            "first occurrence among repeated flags",
            &["stats", "--since", "1h", "--json", "--json", "--since", "2h"],
            error("--since given twice", "Give --since once."),
        ),
    ];
    for (case, args, expected) in rows {
        assert_eq!(parse(args).as_ref(), Err(expected), "{case}");
    }
}

#[test]
fn a_flag_given_twice() {
    assert_eq!(
        parse(&["rules", "--rules", "a.toml", "--rules", "b.toml"]),
        Err(error("--rules given twice", "Give --rules once."))
    );
    assert_eq!(
        parse(&["rules", "--loosened", "--base", "a", "--base", "b"]),
        Err(error("--base given twice", "Give --base once."))
    );
    assert_eq!(
        parse(&["check", "--json", "src", "--json"]),
        Err(error("--json given twice", "Give --json once."))
    );
    assert_eq!(
        parse(&["check", "--base", "main", "--added-lines", "--added-lines"]),
        Err(error("--added-lines given twice", "Give --added-lines once."))
    );
}

#[test]
fn the_same_path_twice_is_not_a_repeated_flag() {
    assert_eq!(
        parse(&["check", "src", "src"]),
        Ok(Command::Check(CheckArgs {
            paths: vec![PathBuf::from("src"), PathBuf::from("src")],
            ..CheckArgs::default()
        }))
    );
}

#[test]
fn an_unknown_command() {
    assert_eq!(
        parse(&["frobnicate"]),
        Err(error("unknown command 'frobnicate'", "Run cctao help to see the commands."))
    );
}

#[test]
fn a_flag_before_the_command_is_an_unknown_command() {
    assert_eq!(
        parse(&["--json", "rules"]),
        Err(error("unknown command '--json'", "Run cctao help to see the commands."))
    );
}

#[test]
fn install_command() {
    assert_eq!(
        parse(&["install", "--no-place", "--target", "grok,claude", "--mode", "skill", "-y"]),
        Ok(Command::Install(InstallArgs {
            no_place: true,
            targets: Some(vec![Harness::Grok, Harness::Claude]),
            yes: true,
            ..InstallArgs::default()
        }))
    );
}

#[test]
fn install_alone_is_install_with_no_flags() {
    assert_eq!(parse(&["install"]), Ok(Command::Install(InstallArgs::default())));
}

#[test]
fn install_errors_come_through() {
    assert_eq!(
        parse(&["install", "--mode", "mcp"]),
        Err(error("--mode mcp is not supported", "Write --mode skill: cctao wires a skill only, no MCP."))
    );
}

#[test]
fn an_install_flag_given_twice() {
    assert_eq!(parse(&["install", "-y", "-y"]), Err(error("-y given twice", "Give -y once.")));
}

#[test]
fn uninstall_command() {
    assert_eq!(parse(&["uninstall"]), Ok(Command::Uninstall));
}

#[test]
fn an_argument_after_uninstall_is_refused() {
    assert_eq!(
        parse(&["uninstall", "-y"]),
        Err(error("unexpected argument '-y' after uninstall", "Run cctao uninstall with nothing after it."))
    );
}

#[test]
fn state_command() {
    assert_eq!(parse(&["state"]), Ok(Command::State(StateArgs::Show { json: false })));
    assert_eq!(parse(&["state", "--json"]), Ok(Command::State(StateArgs::Show { json: true })));
    assert_eq!(parse(&["state", "off"]), Ok(Command::State(StateArgs::Set { on: false })));
}

#[test]
fn config_requires_the_relocate_subcommand() {
    assert_eq!(parse(&["config", "relocate"]), Ok(Command::ConfigRelocate));
    for args in [&["config"][..], &["config", "move"], &["config", "--rules", "relocate"]] {
        let error = parse(args).unwrap_err();
        assert!(!error.what.is_empty(), "{args:?}");
        assert!(error.fix.contains("cctao config relocate"), "{args:?}");
    }
}

#[test]
fn stats_command() {
    assert_eq!(
        parse(&["stats", "--json", "--since", "12h"]),
        Ok(Command::Stats(StatsArgs { since: Since::Hours(12), json: true }))
    );
    assert_eq!(
        parse(&["stats", "--since", "3d", "--since", "4d"]),
        Err(error("--since given twice", "Give --since once."))
    );
}

#[test]
fn import_command() {
    assert_eq!(
        parse(&["import", "ruff", "--rules", "sub/tao.toml", "--restore"]),
        Ok(Command::Import(ImportArgs { rules: Some(PathBuf::from("sub/tao.toml")), mode: ImportMode::Restore }))
    );
    assert_eq!(
        parse(&["import", "ruff", "--dry-run", "--dry-run"]),
        Err(error("--dry-run given twice", "Give --dry-run once."))
    );
}
