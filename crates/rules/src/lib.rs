//! rules: the rule file: read it, check it, scope a rule by path and kit, exceptions; the rule and finding types; what
//! a change loosened and which exceptions it brought; the `[approvals]` table and the approver's email. Depends on no workspace crate (serde, toml and globset only, S-1). See the Tao mission (Layout).

mod loosened;
mod rule_file;
mod scope;
mod types;

pub use loosened::{Loosening, LooseningKind, brought_exceptions, brought_with_approvers, governing_approvals, loosened};
pub use rule_file::{Approvals, ApprovalsBy, Kit, RuleFile, approver_email, baseline_rules, baseline_sets, missing_param_names};
pub use scope::{Date, Exception, Rule, Scope, glob_capture};
pub use types::{CaseFile, Engine, ExpectedFinding, Finding, HomeSetting, Kind, NO_FILE_UNDER_PATHS_WHY, ONLY_WITH_BASE_WHY, Problem, RelPath, RuleCases, RuleOutcome, RuleSetting, SETUP_VS_TESTS, SettingsWin, Severity};
