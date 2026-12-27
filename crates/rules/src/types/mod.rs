//! The shared value types: engine, kind, severity, relative path, finding, rule outcome, rule-file problem, a
//! baseline rule's cases (case file, expected finding, rule cases), the why for a rule with no file under the paths
//! given, the why for a base-only rule with no base, who wins over the project's own ruff settings, and the value of an ast-grep rule's `count` param that turns count
//! mode on.

mod case_file;
mod engine;
mod engine_all;
mod engine_from_name;
mod engine_name;
mod expected_finding;
mod finding;
mod finding_line;
mod finding_new;
mod home_setting;
mod home_setting_all;
mod home_setting_from_name;
mod home_setting_name;
mod kind;
mod kind_from_name;
mod no_file_under_paths_why;
mod only_with_base_why;
mod problem;
mod rel_path;
mod rel_path_as_str;
mod rel_path_from_path;
mod rel_path_new;
mod rule_cases;
mod rule_outcome;
mod rule_setting;
mod rule_setting_all;
mod rule_setting_from_name;
mod rule_setting_name;
mod settings_win;
mod setup_vs_tests;
mod severity;
mod severity_from_name;
mod severity_name;

#[cfg(test)]
mod engine_all_tests;
#[cfg(test)]
mod engine_from_name_tests;
#[cfg(test)]
mod engine_name_tests;
#[cfg(test)]
mod engine_tests;
#[cfg(test)]
mod finding_line_tests;
#[cfg(test)]
mod finding_new_tests;
#[cfg(test)]
mod finding_tests;
#[cfg(test)]
mod home_setting_all_tests;
#[cfg(test)]
mod home_setting_from_name_tests;
#[cfg(test)]
mod home_setting_name_tests;
#[cfg(test)]
mod kind_from_name_tests;
#[cfg(test)]
mod kind_tests;
#[cfg(test)]
mod no_file_under_paths_why_tests;
#[cfg(test)]
mod only_with_base_why_tests;
#[cfg(test)]
mod rel_path_as_str_tests;
#[cfg(test)]
mod rel_path_from_path_tests;
#[cfg(test)]
mod rel_path_new_tests;
#[cfg(test)]
mod rel_path_tests;
#[cfg(test)]
mod rule_setting_all_tests;
#[cfg(test)]
mod rule_setting_from_name_tests;
#[cfg(test)]
mod rule_setting_name_tests;
#[cfg(test)]
mod setup_vs_tests_tests;
#[cfg(test)]
mod severity_from_name_tests;
#[cfg(test)]
mod severity_name_tests;
#[cfg(test)]
mod severity_tests;
#[cfg(test)]
mod test_json;
#[cfg(test)]
mod test_json_tests;

pub use case_file::CaseFile;
pub use engine::Engine;
pub use expected_finding::ExpectedFinding;
pub use finding::Finding;
pub use home_setting::HomeSetting;
pub use kind::Kind;
pub use no_file_under_paths_why::NO_FILE_UNDER_PATHS_WHY;
pub use only_with_base_why::ONLY_WITH_BASE_WHY;
pub use problem::Problem;
pub use rel_path::RelPath;
pub use rule_cases::RuleCases;
pub use rule_outcome::RuleOutcome;
pub use rule_setting::RuleSetting;
pub use settings_win::SettingsWin;
pub use setup_vs_tests::SETUP_VS_TESTS;
pub use severity::Severity;
