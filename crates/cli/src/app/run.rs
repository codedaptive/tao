use super::run_baseline_test::run_baseline_test;
use super::import_world::ImportWorld;
use super::run_check::run_check;
use super::run_import::run_import;
use super::run_install::run_install;
use super::run_rules::run_rules;
use super::run_state::run_state;
use super::run_stats::run_stats;
use super::run_uninstall::run_uninstall;
use super::write_usage_error::write_usage_error;
use super::{BaselineWorld, CheckWorld, ProcessValues, RulesWorld, StatsWorld};
use crate::args::command_help;
use crate::install::pick_harnesses;
use crate::{parse_args, version_text, Command, InstallHost, USAGE};
use std::io::Write;
use std::path::Path;

pub fn run(
    args: &[String],
    cwd: &Path,
    process: ProcessValues<'_>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let command = match parse_args(args) {
        Ok(command) => command,
        Err(e) => {
            write_usage_error(err, &e);
            return 2;
        }
    };
    match command {
        Command::Help => {
            let _ = out.write_all(USAGE.as_bytes());
            0
        }
        Command::HelpFor(word) => {
            let _ = out.write_all(command_help(word).as_bytes());
            0
        }
        Command::Version => {
            let _ = writeln!(out, "{}", version_text(env!("CARGO_PKG_VERSION"), env!("CCTAO_COMMIT")));
            0
        }
        Command::Rules(rules_args) => run_rules(&rules_args, cwd, &RulesWorld::real(), out, err),
        Command::Check(check_args) => run_check(&check_args, cwd, &CheckWorld::real(), out, err),
        Command::Baseline(baseline_args) => run_baseline_test(&baseline_args, &BaselineWorld::real(), out, err),
        Command::Install(install_args) => match real_host(process, cwd, err) {
            Ok(host) => run_install(
                &install_args,
                &host,
                &mut |detected| pick_harnesses(detected, &mut std::io::stdin().lock(), &mut std::io::stderr()),
                out,
                err,
            ),
            Err(code) => code,
        },
        Command::Uninstall => {
            let clock = process.clock;
            match real_host(process, cwd, err) {
                Ok(host) => run_uninstall(&host, clock, out, err),
                Err(code) => code,
            }
        }
        Command::State(state_args) => run_state(&state_args, process.home.as_deref(), &host::Disk, out, err),
        Command::Stats(stats_args) => {
            run_stats(&stats_args, &StatsWorld::real(process.home, process.clock), out, err)
        }
        Command::Import(import_args) => {
            run_import(&import_args, cwd, &ImportWorld::real(process.home, process.clock), out, err)
        }
    }
}

fn real_host(process: ProcessValues<'_>, cwd: &Path, err: &mut dyn Write) -> Result<InstallHost, u8> {
    InstallHost::real(process.home, process.path_var, process.exe, cwd, process.interactive).map_err(|e| {
        write_usage_error(err, &e);
        2
    })
}
