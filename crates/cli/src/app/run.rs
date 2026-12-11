//! `run`: cctao's whole run, from the command line to the exit code.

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
use super::{BaselineWorld, CheckWorld, RulesWorld, StatsWorld};
use crate::home_folder::home_folder;
use crate::install::pick_harnesses;
use crate::{parse_args, version_text, Command, InstallHost, USAGE};
use std::io::Write;
use std::path::Path;

/// Runs the command `args` names (the program name left out) in `cwd`, printing on `out` and `err`, and returns the
/// exit code: a usage error is 2, help and version are 0, `cctao rules` (also `cctao rules --loosened`) is `run_rules`
/// and `cctao check` is `run_check`, both against the real git, disk, PATH and clock (`cctao check` also reads the
/// config under the home folder and, with recording on, writes the telemetry file there and, when an engine run was
/// counted, the savings log, and with a session (CCTAO_SESSION, else CODETEAM_SESSION) that is a plain file name the session's keys; it never reads
/// the telemetry file). `cctao baseline test` is
/// `run_baseline_test` on the sets built into cctao, its cases in folders under the system temp folder run by the
/// real engines (`BaselineWorld::real`). `install` and `uninstall` are `run_install` and `run_uninstall` on the real
/// host (`InstallHost::real`), the harness picker reading stdin and asking on stderr; a host that cannot be read (the
/// home folder's variable not set or not absolute, the running binary not found) is 2. `cctao state` is `run_state`
/// under the home folder its variable names, and `cctao stats` is `run_stats` on the savings log there and the real
/// clock (`StatsWorld::real`). `cctao import ruff` (also `--dry-run` and `--restore`) is `run_import` on the real git,
/// home folder and clock (`ImportWorld::real`); `uninstall` puts back every open import first. Write errors are
/// ignored: a closed pipe is not cctao's failure.
pub fn run(args: &[String], cwd: &Path, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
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
        Command::Version => {
            let _ = writeln!(out, "{}", version_text(env!("CARGO_PKG_VERSION"), env!("CCTAO_COMMIT")));
            0
        }
        Command::Rules(rules_args) => run_rules(&rules_args, cwd, &RulesWorld::real(), out, err),
        Command::Check(check_args) => run_check(&check_args, cwd, &CheckWorld::real(), out, err),
        Command::Baseline(baseline_args) => run_baseline_test(&baseline_args, &BaselineWorld::real(), out, err),
        Command::Install(install_args) => match real_host(cwd, err) {
            Ok(host) => run_install(
                &install_args,
                &host,
                &mut |detected| pick_harnesses(detected, &mut std::io::stdin().lock(), &mut std::io::stderr()),
                out,
                err,
            ),
            Err(code) => code,
        },
        Command::Uninstall => match real_host(cwd, err) {
            Ok(host) => run_uninstall(&host, out, err),
            Err(code) => code,
        },
        Command::State(state_args) => run_state(&state_args, home_folder().as_deref(), out, err),
        Command::Stats(stats_args) => run_stats(&stats_args, &StatsWorld::real(), out, err),
        Command::Import(import_args) => run_import(&import_args, cwd, &ImportWorld::real(), out, err),
    }
}

/// The real install host, or exit 2 with its error on `err` as `write_usage_error` prints it: `cctao: <what>` and the
/// `next:` line for that cause.
fn real_host(cwd: &Path, err: &mut dyn Write) -> Result<InstallHost, u8> {
    InstallHost::real(cwd).map_err(|e| {
        write_usage_error(err, &e);
        2
    })
}
