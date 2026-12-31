use super::absolute_home::absolute_home;
use super::check_home::check_home;
use super::escaped_writer::EscapedWriter;
use super::import_home::import_home;
use super::import_world::ImportWorld;
use super::pick_escaped::pick_escaped;
use super::report_to::report_to;
use super::run_baseline_test::run_baseline_test;
use super::run_check::run_check;
use super::run_config_relocate::run_config_relocate;
use super::run_import::run_import;
use super::run_install::run_install;
use super::run_rules::run_rules;
use super::run_state::run_state;
use super::run_stats::run_stats;
use super::run_uninstall::run_uninstall;
use super::write_usage_error::write_usage_error;
use super::{ports_of, BaselineWorld, CheckWorld, ProcessValues, RulesWorld, StatsWorld};
use crate::args::command_help;
use crate::{parse_args, version_text, Command, InstallHost, UsageError, USAGE};
use std::io::Write;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

pub fn run(
    args: &[String],
    cwd: &Path,
    process: ProcessValues<'_>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let command = match parse_args(args) {
        Ok(command) => command,
        Err(e) => return usage_exit(err, &e),
    };
    let jobs = match command {
        Command::Check(_) | Command::Baseline(_) => {
            super::worker_jobs::worker_jobs(&process.vars, &mut EscapedWriter { inner: err })
        }
        _ => None,
    };
    let worker_runs = jobs.map(|_| Mutex::new(Vec::new()));
    let git = repo_git::GitRepo::default();
    let ports = engines::EnginePorts {
        jobs,
        worker_runs: worker_runs.as_ref(),
        ..ports_of(process.vars.clone(), process.clock, &git)
    };
    let report_ports = report::ReportPorts { repo: ports.repo, files: ports.files, clock: process.clock };
    let code = match command {
        Command::Help => report_to(out, err, |out, _| {
            let _ = out.write_all(USAGE.as_bytes());
            0
        }),
        Command::HelpFor(word) => report_to(out, err, |out, _| {
            let _ = out.write_all(command_help(word).as_bytes());
            0
        }),
        Command::Version => report_to(out, err, |out, _| {
            let _ = writeln!(out, "{}", version_text(env!("CARGO_PKG_VERSION"), env!("CCTAO_COMMIT")));
            0
        }),
        Command::Rules(rules_args) => run_rules(&rules_args, cwd, &RulesWorld::real(ports, process.clock), out, err),
        Command::Check(check_args) => {
            run_check(&check_args, cwd, &CheckWorld::real(ports, check_home(process.home, err), &report_ports), out, err)
        }
        Command::Baseline(baseline_args) => run_baseline_test(&baseline_args, &BaselineWorld::real(ports, &report_ports), out, err),
        Command::Install(install_args) => match real_host(process, cwd, err) {
            Ok(host) => run_install(
                &install_args,
                &host,
                &host::Disk,
                &mut |detected| pick_escaped(detected, &mut std::io::stdin().lock(), &mut std::io::stderr()),
                out,
                err,
            ),
            Err(code) => code,
        },
        Command::Uninstall => {
            let clock = process.clock;
            match real_host(process, cwd, err) {
                Ok(host) => run_uninstall(&host, clock, &host::Disk, out, err),
                Err(code) => code,
            }
        }
        Command::ConfigRelocate => run_config_relocate(process.home, out, err),
        Command::State(state_args) => match absolute_home(process.home) {
            Ok(home) => run_state(&state_args, home.as_deref(), &host::Disk, out, err),
            Err(e) => usage_exit(err, &e),
        },
        Command::Stats(stats_args) => match absolute_home(process.home) {
            Ok(home) => run_stats(&stats_args, &StatsWorld::real(home, process.clock), out, err),
            Err(e) => usage_exit(err, &e),
        },
        Command::Import(import_args) => match import_home(import_args.mode, process.home) {
            Ok(home) => run_import(&import_args, cwd, &ImportWorld::real(ports, home, process.clock), out, err),
            Err(e) => usage_exit(err, &e),
        },
    };
    if let Some(runs) = worker_runs {
        super::worker_lines::worker_lines(
            &runs.into_inner().unwrap_or_else(PoisonError::into_inner),
            &mut EscapedWriter { inner: err },
        );
    }
    code
}

fn real_host(process: ProcessValues<'_>, cwd: &Path, err: &mut dyn Write) -> Result<InstallHost, u8> {
    InstallHost::real(
        process.home, process.vars.get("PATH").map(Into::into), process.exe, cwd, process.interactive,
    ).map_err(|e| usage_exit(err, &e))
}

fn usage_exit(err: &mut dyn Write, error: &UsageError) -> u8 {
    write_usage_error(&mut EscapedWriter { inner: err }, error);
    2
}
