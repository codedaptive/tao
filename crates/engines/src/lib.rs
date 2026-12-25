//! engines: one adapter per engine: run it, read its output into findings; "not available" when it is absent. See the Code Chi Tao mission (Layout).

pub mod actionlint;
pub mod ast_grep;
pub mod cargo_audit;
pub mod cargo_metadata;
pub mod clang_tidy;
pub mod clippy;
pub mod dart;
pub mod detekt;
pub mod entry;
pub mod eslint;
pub mod git;
pub mod gitleaks;
pub mod golangci_lint;
pub mod hadolint;
pub mod markdownlint_cli2;
pub mod mypy;
pub mod periphery;
pub mod phpstan;
pub mod pmd;
pub mod pylint;
pub mod ripgrep;
pub mod rubocop;
pub mod ruff;
pub mod sarif;
pub mod shellcheck;
pub mod sqlfluff;
pub mod stylelint;
pub mod swift_package;
pub mod swiftlint;
pub mod tessera;
pub mod vale;
pub mod vulture;
pub mod yamllint;

mod home_var;
mod read_names;
mod read_prefixes;
mod internal;
mod layers;

#[cfg(test)]
mod home_var_tests;
#[cfg(test)]
mod read_names_tests;

pub use availability_in::availability_in;
pub use rule_availability_in::rule_availability_in;
pub use entry::{
    entry_cmd, newer_warning, older_warning, tested_line, unreadable_warning, Entry, Narrow, ParamArg, Params, Pick,
    ReadFn, Since, TempFile, Uses, VersionProbe,
};
pub use entry_of::entry_of;
pub use home_var::HOME_VAR;
pub use read_names::READ_NAMES;
pub use read_prefixes::READ_PREFIXES;
pub use no_file_rules::no_file_rules;
pub use run_rules_at_base::run_rules_at_base;
pub use run_rules_versioned_at::run_rules_versioned_at;
pub use types::{Availability, CheckedRules, EnginePorts, EngineVersion, EnvVars, Hit, NoFileRule, NotAvailableCause, ParamError, ParseError, ProbeMemo, RuleRun, Skipped, env_name_eq, env_name_starts_with};
pub use version_in::version_in;
pub(crate) use internal::*;
