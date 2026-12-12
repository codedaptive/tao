//! Tests of cctao's real worlds: `CheckWorld::real()` (git, disk, engines, report), `RulesWorld::real()` (git, disk,
//! engines), and `BaselineWorld::real()` (git, disk, rules, engines), on folders the tests make under the system temp
//! folder and remove, or on paths under it that do not exist. This target holds both kinds beside their caller,
//! because there is no separate group for tests between crates: integration tests (cli→procio/rules/engines/report) and integration tests. Each
//! file and case says which. `approvals_real` checks approvals and provenance on real git histories through the built
//! cctao; `approvals_new_approver` checks approver changes (both use `approvals_repo`); `baseline_git_env` checks
//! isolation from inherited git settings; `check_base_real` runs the binary against a git rule with and without a
//! base; `baseline_change_real` runs a change-only baseline rule against real bases. `rules_loosened_real` compares
//! rule files against real git bases; `rules_not_applicable_real` compares the rules listing with a check in a
//! throwaway repository. `telemetry_real` checks telemetry on real git histories; `ruff_settings_proof_real` checks
//! real ruff settings and import on a throwaway project; `ruff_settings_subfolder_real` checks a check or listing
//! started in a subfolder finds the ruff settings at the repository's top.

mod approvals_new_approver;
mod approvals_real;
mod approvals_repo;
mod baseline_change_real;
mod baseline_git_env;
mod baseline_world_real;
mod check_base_real;
mod check_world_real;
mod local_eslint_real;
mod newer_engine_real;
mod rule_availability_real;
mod ruff_settings_merge_real;
mod ruff_settings_proof_real;
mod ruff_settings_subfolder_real;
mod rules_loosened_real;
mod rules_not_applicable_real;
mod rules_world_real;
#[cfg(unix)]
mod shellcheck_skipped_real;
mod telemetry_real;
// The report's engines cut to `engine` and `version`, shared with the validation target.
#[path = "../validation/engine_fields.rs"]
mod engine_fields;
// The Windows session and home variables of a child's env.
#[path = "../support/windows_home_env.rs"]
mod windows_home_env;
// The Windows session variables, shared with the validation target.
#[path = "../support/windows_session.rs"]
mod windows_session;
