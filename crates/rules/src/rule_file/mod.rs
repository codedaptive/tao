//! The rule file: reading and checking it, the baseline sets it takes with its overrides of them, and the exceptions it grants.
//!
//! Past 150 lines on purpose: as a bridge file (small-files rule 4) it holds one `mod` line for each file in the
//! folder and one for its `integration` sub-folder (`#[cfg(test)]` on the tests), and the `pub use` lines; splitting
//! it would mean more sub-folders, churn with no gain.

mod apply_override;
mod approvals;
mod approvals_by;
mod approvals_by_name;
mod approver_email;
mod baseline_rules;
mod baseline_set;
mod baseline_sets;
mod baseline_set_case_for;
mod baseline_set_yaml_for;
mod bool_value;
mod check_case_file_name;
mod check_duplicate_case_file;
mod check_failing_line;
mod check_failing_path;
mod check_globs;
mod check_keys;
mod check_kits_declare_paths;
mod check_not_option;
mod check_override_params;
mod check_param_types;
mod check_ruff_params;
mod check_security_owner;
mod check_set_carried;
mod check_set_yaml;
mod check_version;
mod comments_1;
mod comments_2;
mod comments_3;
mod comments_4;
mod comments_5;
mod date_value;
mod embedded_sets;
mod engine_value;
mod house_1;
mod house_2;
mod kind_value;
mod kit;
mod kit_holds;
mod kit_union;
mod load_set;
mod missing_param_names;
mod missing_params;
mod override_entry;
mod override_owner;
mod param_type;
mod paths_1;
mod problem_at;
mod read_approvals;
mod read_baseline;
mod read_case;
mod read_case_params;
mod read_exceptions;
mod read_kits;
mod read_overrides;
mod read_refusal_overrides;
mod read_required_params;
mod read_rule;
mod read_rules;
mod read_set_cases;
mod required_string;
mod resolve_baseline;
mod resolved_baseline;
mod rule_file;
mod rule_file_all_rules_of_engine;
mod rule_file_cut_to_ids;
mod rule_file_cut_to_kind;
mod rule_file_engines;
mod rule_file_exception_on;
mod rule_file_exceptions_expired;
mod rule_file_exceptions_in_force;
mod rule_file_folder_in;
mod rule_file_folder_of;
mod rule_file_has_engine;
mod rule_file_has_exception;
mod rule_file_has_rule;
mod rule_file_is_set_aside;
mod rule_file_is_watch;
mod rule_file_new;
mod rule_file_owner_for;
mod rule_file_parse;
mod rule_file_parse_at;
mod rule_file_refusal_overrides;
mod rule_file_rule;
mod rule_file_rule_with_check;
mod rule_file_rules_in_order;
mod rule_file_rules_of_engine;
mod rule_file_rules_of_kind;
mod rule_file_split_exceptions;
mod rule_file_without_exceptions;
mod scope_or_problem;
mod settings_win_value;
mod severity_value;
mod standard_1;
mod standard_2;
mod standard_3;
mod standard_4;
mod standard_5;
mod standard_6;
mod string_list;
mod string_value;
mod syntax_problem;
mod wrong_type;

#[cfg(test)]
mod apply_override_tests;
#[cfg(test)]
mod approvals_by_name_tests;
#[cfg(test)]
mod approver_email_tests;
#[cfg(test)]
mod baseline_rules_tests;
#[cfg(test)]
mod baseline_sets_tests;
#[cfg(test)]
mod baseline_set_case_for_tests;
#[cfg(test)]
mod baseline_set_digest;
#[cfg(test)]
mod baseline_set_digest_tests;
#[cfg(test)]
mod baseline_set_yaml_for_tests;
#[cfg(test)]
mod bool_value_tests;
#[cfg(test)]
mod check_case_file_name_tests;
#[cfg(test)]
mod check_duplicate_case_file_tests;
#[cfg(test)]
mod check_failing_line_tests;
#[cfg(test)]
mod check_failing_path_tests;
#[cfg(test)]
mod check_globs_tests;
#[cfg(test)]
mod check_keys_tests;
#[cfg(test)]
mod check_kits_declare_paths_tests;
#[cfg(test)]
mod check_not_option_tests;
#[cfg(test)]
mod check_param_types_tests;
#[cfg(test)]
mod check_ruff_params_tests;
#[cfg(test)]
mod check_security_owner_tests;
#[cfg(test)]
mod check_set_carried_tests;
#[cfg(test)]
mod check_set_yaml_tests;
#[cfg(test)]
mod check_version_tests;
#[cfg(test)]
mod comments_1_tests;
#[cfg(test)]
mod comments_2_tests;
#[cfg(test)]
mod comments_3_tests;
#[cfg(test)]
mod comments_4_tests;
#[cfg(test)]
mod comments_5_tests;
#[cfg(test)]
mod date_value_tests;
#[cfg(test)]
mod embedded_sets_tests;
#[cfg(test)]
mod engine_value_tests;
#[cfg(test)]
mod house_1_tests;
#[cfg(test)]
mod house_2_tests;
#[cfg(test)]
mod integration;
#[cfg(test)]
mod kind_value_tests;
#[cfg(test)]
mod kit_holds_tests;
#[cfg(test)]
mod kit_union_tests;
#[cfg(test)]
mod load_set_tests;
#[cfg(test)]
mod missing_param_names_tests;
#[cfg(test)]
mod missing_params_tests;
#[cfg(test)]
mod override_owner_tests;
#[cfg(test)]
mod paths_1_tests;
#[cfg(test)]
mod problem_at_tests;
#[cfg(test)]
mod read_approvals_tests;
#[cfg(test)]
mod read_baseline_tests;
#[cfg(test)]
mod read_case_params_tests;
#[cfg(test)]
mod read_case_tests;
#[cfg(test)]
mod read_exceptions_tests;
#[cfg(test)]
mod read_kits_tests;
#[cfg(test)]
mod read_overrides_tests;
#[cfg(test)]
mod read_refusal_overrides_tests;
#[cfg(test)]
mod read_required_params_tests;
#[cfg(test)]
mod read_rule_tests;
#[cfg(test)]
mod read_rules_tests;
#[cfg(test)]
mod read_set_cases_tests;
#[cfg(test)]
mod required_string_tests;
#[cfg(test)]
mod resolve_baseline_tests;
#[cfg(test)]
mod scope_or_problem_tests;
#[cfg(test)]
mod settings_win_value_tests;
#[cfg(test)]
mod severity_value_tests;
#[cfg(test)]
mod standard_1_tests;
#[cfg(test)]
mod standard_2_tests;
#[cfg(test)]
mod standard_3_tests;
#[cfg(test)]
mod standard_4_tests;
#[cfg(test)]
mod standard_5_tests;
#[cfg(test)]
mod standard_6_tests;
#[cfg(test)]
mod string_list_tests;
#[cfg(test)]
mod string_value_tests;
#[cfg(test)]
mod syntax_problem_tests;
#[cfg(test)]
mod wrong_type_tests;
#[cfg(test)]
mod rule_file_all_rules_of_engine_tests;
#[cfg(test)]
mod rule_file_cut_to_ids_tests;
#[cfg(test)]
mod rule_file_cut_to_kind_tests;
#[cfg(test)]
mod rule_file_engines_tests;
#[cfg(test)]
mod rule_file_exception_on_tests;
#[cfg(test)]
mod rule_file_exceptions_expired_tests;
#[cfg(test)]
mod rule_file_exceptions_in_force_tests;
#[cfg(test)]
mod rule_file_folder_in_tests;
#[cfg(test)]
mod rule_file_folder_of_tests;
#[cfg(test)]
mod rule_file_has_engine_tests;
#[cfg(test)]
mod rule_file_has_exception_tests;
#[cfg(test)]
mod rule_file_has_rule_tests;
#[cfg(test)]
mod rule_file_is_set_aside_tests;
#[cfg(test)]
mod rule_file_is_watch_tests;
#[cfg(test)]
mod rule_file_new_tests;
#[cfg(test)]
mod rule_file_owner_for_tests;
#[cfg(test)]
mod rule_file_parse_at_tests;
#[cfg(test)]
mod rule_file_parse_cases_tests;
#[cfg(test)]
mod rule_file_parse_globs_tests;
#[cfg(test)]
mod rule_file_parse_order_tests;
#[cfg(test)]
mod rule_file_parse_tests;
#[cfg(test)]
mod rule_file_parse_yaml_tests;
#[cfg(test)]
mod rule_file_refusal_overrides_tests;
#[cfg(test)]
mod rule_file_rule_tests;
#[cfg(test)]
mod rule_file_rule_with_check_tests;
#[cfg(test)]
mod rule_file_rules_in_order_tests;
#[cfg(test)]
mod rule_file_rules_of_engine_tests;
#[cfg(test)]
mod rule_file_rules_of_kind_tests;
#[cfg(test)]
mod rule_file_split_exceptions_tests;
#[cfg(test)]
mod rule_file_tests;
#[cfg(test)]
mod rule_file_without_exceptions_tests;

pub use approvals::Approvals;
pub use approvals_by::ApprovalsBy;
pub use approver_email::approver_email;
pub use baseline_rules::baseline_rules;
pub use baseline_sets::baseline_sets;
pub use kit::Kit;
pub use missing_param_names::missing_param_names;
pub use rule_file::RuleFile;
