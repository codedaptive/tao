use super::parse_baseline_args::parse_baseline_args;
use super::parse_check_args::parse_check_args;
use super::parse_import_args::parse_import_args;
use super::parse_install_args::parse_install_args;
use super::parse_rules_args::parse_rules_args;
use super::parse_state_args::parse_state_args;
use super::parse_stats_args::parse_stats_args;
use super::{Command, UsageError};

const COMMANDS: &[(&str, fn(&[String]) -> Result<Command, UsageError>)] = &[
    ("check", |rest| parse_check_args(rest).map(Command::Check)),
    ("rules", |rest| parse_rules_args(rest).map(Command::Rules)),
    ("baseline", |rest| parse_baseline_args(rest).map(Command::Baseline)),
    ("install", |rest| parse_install_args(rest).map(Command::Install)),
    ("uninstall", |rest| alone("uninstall", Command::Uninstall, rest)),
    ("state", |rest| parse_state_args(rest).map(Command::State)),
    ("config", parse_config),
    ("stats", |rest| parse_stats_args(rest).map(Command::Stats)),
    ("import", |rest| parse_import_args(rest).map(Command::Import)),
    ("help", |rest| alone("help", Command::Help, rest)),
    ("--version", |rest| alone("--version", Command::Version, rest)),
];

pub fn parse_args(args: &[String]) -> Result<Command, UsageError> {
    let Some((first, rest)) = args.split_first() else {
        return Ok(Command::Help);
    };
    if matches!(first.as_str(), "--help" | "-h") {
        return alone(first, Command::Help, rest);
    }
    let Some(row) = COMMANDS.iter().find(|row| row.0 == first.as_str()) else {
        return Err(UsageError {
            what: format!("unknown command '{first}'"),
            fix: "Run cctao help to see the commands.".to_string(),
        });
    };
    if rest.iter().any(|arg| matches!(arg.as_str(), "--help" | "-h")) {
        return Ok(Command::HelpFor(row.0));
    }
    let command = (row.1)(rest)?;
    match repeated_flag(rest) {
        Some(flag) => Err(UsageError {
            what: format!("{flag} given twice"),
            fix: format!("Give {flag} once."),
        }),
        None => Ok(command),
    }
}

fn parse_config(rest: &[String]) -> Result<Command, UsageError> {
    let what = match rest {
        [word, tail @ ..] if word == "relocate" => return alone("config relocate", Command::ConfigRelocate, tail),
        [word, ..] => format!("unknown config subcommand '{word}'"),
        [] => "cctao config needs a subcommand".to_string(),
    };
    Err(UsageError { what, fix: "Run cctao config relocate.".to_string() })
}

fn alone(word: &str, command: Command, rest: &[String]) -> Result<Command, UsageError> {
    match rest.first() {
        None => Ok(command),
        Some(extra) => Err(UsageError {
            what: format!("unexpected argument '{extra}' after {word}"),
            fix: format!("Run cctao {word} with nothing after it."),
        }),
    }
}

fn repeated_flag(rest: &[String]) -> Option<&String> {
    rest.iter()
        .enumerate()
        .filter(|(_, arg)| arg.starts_with('-'))
        .find(|(i, arg)| rest[i + 1..].contains(arg))
        .map(|(_, arg)| arg)
}
