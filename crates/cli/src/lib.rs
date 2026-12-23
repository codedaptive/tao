//! cctao's library: argument parsing, the rule-file listing and what it loosened since a base, cctao check and its
//! savings estimate and cctao stats' totals of it, the files under the home folder (the user's config, the savings
//! log, the telemetry file and the bound on them), cctao baseline test, install, cctao import ruff and its restore, the
//! accept report's head line and tested-lines row, and the run; the binary in main.rs is a thin shell.

mod accept_head_line;
mod accept_row;
mod app;
mod args;
mod file_error_io;
mod home_files;
mod home_from;
mod install;
// Unix has no FILE_ATTRIBUTE_REPARSE_POINT, so only Windows code calls it (metadata_refusal at the look, and the
// handle checks); test builds compile it so its ZUT runs on every platform.
#[cfg(any(windows, test))]
mod is_reparse_point;
mod look_refusal;
mod metadata_refusal;
mod output;
mod rfc3339_secs;
mod ruff_import;
mod write_through_temp;

#[cfg(test)]
mod accept_head_line_tests;
#[cfg(test)]
mod accept_row_tests;
#[cfg(test)]
mod file_error_io_tests;
#[cfg(test)]
mod home_from_tests;
#[cfg(test)]
mod is_reparse_point_tests;
#[cfg(test)]
mod look_refusal_tests;
#[cfg(test)]
mod native_absolute;
#[cfg(test)]
mod native_absolute_tests;
#[cfg(test)]
mod rfc3339_secs_tests;
#[cfg(test)]
mod write_through_temp_tests;

pub use accept_head_line::accept_head_line;
pub use accept_row::accept_row;
pub use app::{
    discover_rule_file, ports_of, run, run_baseline_test, run_check, run_install, run_rules, run_uninstall, BaseError,
    BaselineWorld, CheckWorld, ProcessValues, RuffNotRead, RulesWorld,
};
pub use args::{
    parse_args, BaselineArgs, CheckArgs, Command, ImportArgs, ImportMode, InstallArgs, RulesArgs, Since, StateArgs,
    StatsArgs, UsageError, USAGE,
};
pub use home_files::{append_savings_log, savings_log_line, StateBound};
pub use home_from::home_from;
pub use install::{Harness, InstallHost, InstallPaths, InstallPlan, RecordEntry, PACKAGE_PREFIXES, SKILL_TEXT};
pub use output::{
    check_json, exit_code, failed_tails, loosened_json, loosened_text, next_step, problem_line, problems_json,
    rules_json, rules_text, saved_json, savings_from, tokens_saved_line, version_text, LooseningEntry, RuleCount,
    Savings, Who,
};
