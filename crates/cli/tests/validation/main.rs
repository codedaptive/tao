// codechi:test rit
//! Validation: tests that run the built `cctao` binary, the command of Code Chi Tao.
//!
//! `cli_check` and `cli_cctao` run `cctao` with engines stubbed on PATH, except cli_check's `real_ruff_` cases;
//! `savings_real_engine`, `done_10_shared_run` and those cases run the real ruff; `check_text_na_count_real_engines`
//! runs the real ruff and ast-grep.
//! `house_2_old_citation_not_reported`, the `house_2_*_test_string_citation_reported` cases and
//! `standard_2_old_comment_not_reported` run the real ast-grep.
//! `baseline_test_real_ruff` runs `run_baseline_test` with a const test set in a child of this test binary, with the
//! home folder's variable (HOME; USERPROFILE on Windows) a folder the test made.
//!
//! Acceptance: the mission's Done list (MISSION-temperare-2026-11-16, Done 1-8, SPEC-engines-common's Done 9 for
//! golangci-lint, pylint, clang-tidy, vulture, Periphery, gitleaks, cargo-audit, eslint, mypy, PMD, detekt, RuboCop,
//! PHPStan, dart analyze, markdownlint-cli2, yamllint, actionlint, hadolint, Vale, stylelint, SQLFluff, ShellCheck and
//! git's test_ratio, and Done 10's shared run and baseline test), and SPEC-scripted-checks' make accept cases
//! (WO-cli-scripted-accept) for cargo-metadata, swift-package and git's co_change, run against the built `cctao` with
//! the real engines, each case in a throwaway folder it makes and removes.
//! Validation, not a unit or integration test: a run of the shipped binary, written by the cli lane to the
//! orchestrator's measures (rule 11).
//! `make accept` runs it.
//! Done 6's case (done_6_alone.rs) gives cctao only PATH and the home folder's variable; CODETEAM_SESSION reaches
//! cctao only in the cases that read the tokens-saved line or count once per session and in cli_check.rs's runs given
//! a home folder, CCTAO_SESSION and CCTAO_TOKENS_SAVED in none, and no other codeteam variable does. Each case passes only the variables it sets (`cctao_env.rs` and `env_with.rs` for the acceptance
//! cases, `install_temp_home.rs` its own).
//!
//! The report (SPEC-accept): each acceptance case records what it set up and saw in a `Check`, which writes the
//! case's part when ACCEPT_PARTS names a folder; `scripts/accept.sh` sets it and assembles the parts into the report,
//! one entry for every case checks.txt lists.

mod baseline_test_cmd;
mod baseline_test_real_ruff;
#[cfg(unix)]
mod baseline_probes_once_per_run;
mod check_base_compare;
mod check_text_na_count_real_engines;
mod cli_cctao;
// Unix only: its engine stubs are sh scripts and its PATH is the stubs folder alone.
#[cfg(unix)]
mod cli_check;
mod house_2_old_citation_not_reported;
mod house_2_python_test_string_citation_reported;
mod house_2_rust_test_string_citation_reported;
mod house_2_swift_test_string_citation_reported;
mod perf_measure;
mod savings_real_engine;
mod standard_2_old_comment_not_reported;

mod absent_engine_reason;
mod cctao;
mod cctao_env;
mod cctao_lines;
mod cctao_path_folder;
mod cctao_path_for;
mod cctao_with_env;
mod check;
mod check_drop;
mod check_new;
mod check_not_run;
mod check_off;
mod check_saw_cctao;
mod citation_rules;
mod clean_cmd;
mod clean_env;
mod engine_fields;
mod engine_free_path;
mod env_with;
mod has_unreadable_head;
#[cfg(test)] mod has_unreadable_head_tests;
mod not_available_pairs;
mod on_cctao_path;
mod probed_version;
mod probed_version_with;
mod probe_failure;
mod probe_failure_display;
#[cfg(test)] mod probe_failure_display_tests;
mod probe_failure_matches;
#[cfg(test)] mod probe_failure_matches_tests;
mod read_version;
#[cfg(test)] mod read_version_tests;
mod repo;
mod run_clean;
mod swift_install;
mod swift_install_find;
mod temp_home;
mod versions;
mod write_head_into;
mod write_head_once;
mod write_head_once_lines;
mod write_lines_txt;
#[cfg(test)] mod write_lines_txt_tests;
#[path = "../support/windows_session.rs"]
mod windows_session;
#[cfg(unix)]
#[path = "../support/newer_ruff_repo.rs"]
mod newer_ruff_repo;
#[path = "../support/real_clock.rs"]
mod real_clock;
#[path = "../support/real_ports.rs"]
mod real_ports;
#[path = "../support/real_report_ports.rs"]
mod real_report_ports;

mod done_1_clippy;
mod done_1_swiftlint;
mod done_2_new_only;
mod done_3_house_rule;
mod done_4_absent_engine;
mod done_5_exception;
mod done_6_alone;
mod done_7_security;
mod done_8_named_inside;
mod done_9_golangci_lint;
mod done_9_pylint;
mod done_9_clang_tidy;
mod done_9_vulture;
mod done_9_periphery;
mod done_9_gitleaks;
mod done_9_cargo_audit;
mod done_9_eslint;
mod done_9_mypy;
mod done_9_pmd;
mod done_9_detekt;
mod done_9_rubocop;
mod done_9_phpstan;
mod done_9_dart;
mod done_9_markdownlint;
mod done_9_yamllint;
mod done_9_actionlint;
mod done_9_hadolint;
mod done_9_vale;
mod done_9_stylelint;
mod done_9_sqlfluff;
mod done_9_shellcheck;
mod done_9_git;
mod done_9_cargo_metadata;
mod done_9_swift_package;
mod done_9_git_co_change;
mod done_9_git_line_refs;
mod done_9_git_change_adds;
mod done_9_ast_grep_resolve;
mod done_9_ripgrep;
mod done_10_shared_run;
mod done_10_baseline_test;
mod rule_library_sample;

// The install on the built binary, into a throwaway home folder.
mod install_temp_home;

// A clippy check line with allowed lints, on the built cctao.
mod clippy_line_reports_test_code_not_allowed_lints;

use cli::ports_of;
