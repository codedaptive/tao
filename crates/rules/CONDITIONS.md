# Rules conditions

## Exception::holds_on

- Hold before expiry: `src/scope/exception_holds_on_tests.rs::an_exception_holds_through_its_expires_day` (`2026-12-30`)
- Hold on expiry: `src/scope/exception_holds_on_tests.rs::an_exception_holds_through_its_expires_day` (`2026-12-31`)
- Stop the next day: `src/scope/exception_holds_on_tests.rs::an_exception_holds_through_its_expires_day` (`2027-01-01`)
- Hold indefinitely without an expiry: `src/scope/exception_holds_on_tests.rs::an_exception_holds_through_its_expires_day` (`None, 2099-12-31`)

## Exception::covers_finding

- Match the rule and path without a message filter: `src/scope/exception_covers_finding_tests.rs::an_exception_covers_a_finding_of_its_rule_and_path_whose_what_contains_its_own` (`match`)
- Reject a different rule: `src/scope/exception_covers_finding_tests.rs::an_exception_covers_a_finding_of_its_rule_and_path_whose_what_contains_its_own` (`other rule`)
- Reject a different path: `src/scope/exception_covers_finding_tests.rs::an_exception_covers_a_finding_of_its_rule_and_path_whose_what_contains_its_own` (`other path`)
- Reject a path with different case: `src/scope/exception_covers_finding_tests.rs::an_exception_covers_a_finding_of_its_rule_and_path_whose_what_contains_its_own` (`other case path`)
- Accept a message containing the filter: `src/scope/exception_covers_finding_tests.rs::an_exception_covers_a_finding_of_its_rule_and_path_whose_what_contains_its_own` (`what contained`)
- Reject a message missing the filter: `src/scope/exception_covers_finding_tests.rs::an_exception_covers_a_finding_of_its_rule_and_path_whose_what_contains_its_own` (`what not contained`)
- An empty message filter matches every message: `src/scope/exception_covers_finding_tests.rs::an_exception_covers_a_finding_of_its_rule_and_path_whose_what_contains_its_own` (`empty what`)

## covers_exception

- An unrestricted message covers a narrower one: `src/loosened/covers_exception_tests.rs::earlier_covers_later_only_on_same_rule_path_and_what` (`earlier what None`)
- Equal filters match: `src/loosened/covers_exception_tests.rs::earlier_covers_later_only_on_same_rule_path_and_what` (`what equal`)
- Different filters do not match: `src/loosened/covers_exception_tests.rs::earlier_covers_later_only_on_same_rule_path_and_what` (`what differs`)
- Require the same rule: `src/loosened/covers_exception_tests.rs::earlier_covers_later_only_on_same_rule_path_and_what` (`rule mismatch`)
- Require the same path: `src/loosened/covers_exception_tests.rs::earlier_covers_later_only_on_same_rule_path_and_what` (`path mismatch`)
- A restricted message cannot cover an unrestricted one: `src/loosened/exception_loosenings_tests.rs::exceptions_no_base_exception_covers_are_found` (`what dropped`)

## new_approver

- No covering exceptions give no new approver: `src/loosened/new_approver_tests.rs::an_approver_no_coverer_names_is_new` (`no coverers`)
- Ignore a later approval without an email: `src/loosened/new_approver_tests.rs::an_approver_no_coverer_names_is_new` (`later names no email`)
- Recognize a different address: `src/loosened/new_approver_tests.rs::an_approver_no_coverer_names_is_new` (`coverer names another email`)
- Free text does not establish a previous email: `src/loosened/new_approver_tests.rs::an_approver_no_coverer_names_is_new` (`coverer is free text`)
- Ignore ASCII case: `src/loosened/new_approver_tests.rs::an_approver_no_coverer_names_is_new` (`same email, other case`)
- An address on any covering exception suffices: `src/loosened/new_approver_tests.rs::an_approver_no_coverer_names_is_new` (`one of two coverers names it`)

## Loosening (serialized form)

- Write `before` and `after` only when present: `src/loosened/loosening_tests.rs::before_and_after_serialize_only_when_present` (`both present`, `neither present`)
- Write `before` without `after`: `src/loosened/loosening_tests.rs::before_and_after_serialize_only_when_present` (`before only`)
- Write `after` without `before`: `src/loosened/loosening_tests.rs::before_and_after_serialize_only_when_present` (`after only`)

## LooseningKind (serialized form)

- Serialize every kind using its snake_case report name: `src/loosened/loosening_kind_tests.rs::every_variant_serializes_to_its_name`

## exception_loosenings

- Identify a new path: `src/loosened/exception_loosenings_tests.rs::exceptions_no_base_exception_covers_are_found` (`added`)
- Include the new message filter in the description: `src/loosened/exception_loosenings_tests.rs::exceptions_no_base_exception_covers_are_found` (`added with what`)
- Removing a filter widens coverage: `src/loosened/exception_loosenings_tests.rs::exceptions_no_base_exception_covers_are_found` (`what dropped`)
- Adding a filter narrows coverage: `src/loosened/exception_loosenings_tests.rs::exceptions_no_base_exception_covers_are_found` (`narrowed`)
- Report an extension with both dates: `src/loosened/exception_loosenings_tests.rs::exceptions_no_base_exception_covers_are_found` (`later`)
- An undated replacement is not a later date: `src/loosened/exception_loosenings_tests.rs::exceptions_no_base_exception_covers_are_found` (`base dated, now undated`)
- Ignore earlier expiry: `src/loosened/exception_loosenings_tests.rs::exceptions_no_base_exception_covers_are_found` (`earlier`)
- Ignore equal expiry: `src/loosened/exception_loosenings_tests.rs::exceptions_no_base_exception_covers_are_found` (`same date`)
- A covering exception without expiry sets no limit: `src/loosened/exception_loosenings_tests.rs::exceptions_no_base_exception_covers_are_found` (`base undated (no end), now dated`)
- Ignore a date within the latest expiry: `src/loosened/exception_loosenings_tests.rs::exceptions_no_base_exception_covers_are_found` (`within the latest coverer`)
- Compare an extension against the latest expiry: `src/loosened/exception_loosenings_tests.rs::exceptions_no_base_exception_covers_are_found` (`past the latest coverer`)
- Preserve file order across multiple changes: `src/loosened/exception_loosenings_tests.rs::exceptions_no_base_exception_covers_are_found` (`file order`)
- An undated covering exception among dated ones sets no limit: `src/loosened/exception_loosenings_tests.rs::exceptions_no_base_exception_covers_are_found` (`one coverer undated`)

## approvals_loosenings

- Report removal of author approval: `src/loosened/approvals_loosenings_tests.rs::approvals_removed_or_softened_are_found` (`author removed`)
- Report removal of signature approval: `src/loosened/approvals_loosenings_tests.rs::approvals_removed_or_softened_are_found` (`signature removed`)
- Report weaker approval: `src/loosened/approvals_loosenings_tests.rs::approvals_removed_or_softened_are_found` (`signature to author`)
- Ignore stronger approval: `src/loosened/approvals_loosenings_tests.rs::approvals_removed_or_softened_are_found` (`author to signature`)
- Ignore newly required approval: `src/loosened/approvals_loosenings_tests.rs::approvals_removed_or_softened_are_found` (`added`)
- Ignore absence on both sides: `src/loosened/approvals_loosenings_tests.rs::approvals_removed_or_softened_are_found` (`both absent`)
- Ignore unchanged approval: `src/loosened/approvals_loosenings_tests.rs::approvals_removed_or_softened_are_found` (`unchanged`)
- Ignore unchanged author approval: `src/loosened/approvals_loosenings_tests.rs::approvals_removed_or_softened_are_found` (`author kept`)

## field_loosenings

- Record old and new checks: `src/loosened/field_loosenings_tests.rs::fields_changed_are_found` (`check changed`)
- Use engine names for an engine change: `src/loosened/field_loosenings_tests.rs::fields_changed_are_found` (`engine changed`)
- Keep the absent old configuration: `src/loosened/field_loosenings_tests.rs::fields_changed_are_found` (`config added`)
- Report both configurations: `src/loosened/field_loosenings_tests.rs::fields_changed_are_found` (`config changed`)
- Keep the absent new configuration: `src/loosened/field_loosenings_tests.rs::fields_changed_are_found` (`config removed`)
- Report a move to security: `src/loosened/field_loosenings_tests.rs::fields_changed_are_found` (`quality to security`)
- Ignore a move to quality: `src/loosened/field_loosenings_tests.rs::fields_changed_are_found` (`security to quality`)
- Report a new base requirement: `src/loosened/field_loosenings_tests.rs::fields_changed_are_found` (`only_with_base added`)
- Ignore removal of a base requirement: `src/loosened/field_loosenings_tests.rs::fields_changed_are_found` (`only_with_base removed`)
- Ignore identical fields: `src/loosened/field_loosenings_tests.rs::fields_changed_are_found` (`unchanged`)
- Order changes by check, engine, configuration, kind and base requirement: `src/loosened/field_loosenings_tests.rs::fields_changed_are_found` (`every field, in order`)

## kit_loosenings

- Report narrowed paths: `src/loosened/kit_loosenings_tests.rs::kits_whose_paths_differ_are_found` (`narrowed and widened`)
- Report widened paths in base kit order: `src/loosened/kit_loosenings_tests.rs::kits_whose_paths_differ_are_found` (`narrowed and widened`)
- Ignore path order alone: `src/loosened/kit_loosenings_tests.rs::kits_whose_paths_differ_are_found` (`reordered only`)
- Ignore identical kits: `src/loosened/kit_loosenings_tests.rs::kits_whose_paths_differ_are_found` (`unchanged`)
- Ignore new kits: `src/loosened/kit_loosenings_tests.rs::kits_whose_paths_differ_are_found` (`kit added`)
- Ignore deleted kits: `src/loosened/kit_loosenings_tests.rs::kits_whose_paths_differ_are_found` (`kit deleted`)

## param_loosenings

- Report a higher complexity limit: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`max_complexity raised`)
- Report a higher line limit: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`max_lines raised`)
- Report a higher nesting limit: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`max_nesting raised`)
- Compare fractional ratio limits: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`max_ratio raised (float)`)
- Compare fractional floors: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`floor raised (float)`)
- Compare an integer with a higher float: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`integer raised to float`)
- Ignore a lower threshold: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`lowered`)
- Ignore equal numbers of different types: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`equal as integer and float`)
- Report a removed threshold as a parameter change: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`threshold removed`)
- Report a new threshold as a parameter change: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`threshold added`)
- Treat nonnumeric thresholds as ordinary values: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`threshold not a number`)
- Show a new key and value: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`key added`)
- Show a removed key and value: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`key removed`)
- Show both values for an ordinary change: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`value changed`)
- List new Clippy allowances in their new order: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`allow added on clippy`)
- Treat an absent Clippy allowance list as empty: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`allow given on clippy`)
- Ignore removed Clippy allowances: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`allow removed on clippy`)
- Treat a malformed Clippy allowance as an ordinary change: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`clippy allow not a list`)
- Treat other engines' allowances as ordinary values: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`allow added on ruff`)
- Empty parameter tables give nothing: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`no params`)
- Compare keys in name order: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`keys in name order`)
- Treat a mixed-type Clippy allowance list as an ordinary value: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`mixed clippy allow`)
- Ignore an unchanged value: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`identical value kept`)
- Ignore a Clippy allowance list removed entirely: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`allow removed entirely`)
- Treat a malformed earlier Clippy allowance as an ordinary change: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`malformed clippy allow before`)
- Report a threshold raised to infinity: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`threshold raised to inf`)
- Report a NaN earlier threshold as a parameter change: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`threshold NaN before`)
- Report a NaN later threshold as a parameter change: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`threshold NaN after`)
- Ignore a NaN threshold unchanged on both sides: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`threshold NaN kept`)

## rule_loosening

- Use the rule id as the subject and keep the kind and both values: `src/loosened/rule_loosening_tests.rs::the_rule_id_is_about` (`severity lowered`)
- Keep absent values for a removed rule: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`rule gone`)

## rule_loosenings

- Report a missing active rule: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`rule gone`)
- Include the reason for a newly inactive rule: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`rule now not applicable`)
- Report error lowered to warning: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`severity lowered`)
- Report error lowered to watch: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`error lowered to watch`)
- Report warning lowered to watch: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`warning lowered to watch`)
- Ignore raised severity: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`watch raised to warning`)
- Identify each removed path when paths remain: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`path removed`)
- List the first restrictions on paths: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`paths limited`)
- Report newly excluded paths: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`exclude added`)
- Compare patterns as written: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`rewritten pattern`)
- Report removed kits while others remain: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`kit removed`)
- List the first restrictions on kits: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`kits limited`)
- Clearing kit restrictions is not a loosening: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`kits emptied`)
- Ignore wider kit coverage: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`kit added to kits`)
- Report a newly excluded kit: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`outside kit added`)
- Ignore removal of a kit exclusion: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`outside kit removed`)
- Report scope changes before parameters and fields: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`scope, then params, then fields`)
- Follow base positions: `src/loosened/loosened_tests.rs::rules_then_exceptions_then_sets_with_rules_by_position`
- Ignore newly added rules: `src/loosened/loosened_tests.rs::tightened_or_unchanged_files_give_nothing` (`tightened`)
- Ignore rules already set aside in the base: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`base not applicable`)
- Do not report removal of all path restrictions: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`paths cleared`)

## set_loosenings

- Report a dropped set with its previous version: `src/loosened/set_loosenings_tests.rs::sets_dropped_or_older_are_found` (`set dropped`)
- Report an older set with both versions: `src/loosened/set_loosenings_tests.rs::sets_dropped_or_older_are_found` (`set older`)
- Ignore an upgrade: `src/loosened/loosened_tests.rs::tightened_or_unchanged_files_give_nothing` (`tightened`)
- Ignore unchanged versions: `src/loosened/loosened_tests.rs::tightened_or_unchanged_files_give_nothing` (`unchanged`)
- Skip entries missing the separator: `src/loosened/set_loosenings_tests.rs::sets_dropped_or_older_are_found` (`missing separator`)
- Split the name at the last at sign: `src/loosened/set_loosenings_tests.rs::sets_dropped_or_older_are_found` (`last at sign`)
- Skip version comparisons outside unsigned 32-bit numbers: `src/loosened/set_loosenings_tests.rs::sets_dropped_or_older_are_found` (`overflow in base`, `negative now`)
- Preserve base order for multiple changed sets: `src/loosened/set_loosenings_tests.rs::sets_dropped_or_older_are_found` (`base order`)

## settings_win_loosening

- Report the move to Tao settings: `src/loosened/settings_win_loosening_tests.rs::settings_win_changes_are_listed_in_both_directions_after_approvals` (`project to tao`)
- Report the move to project settings: `src/loosened/settings_win_loosening_tests.rs::settings_win_changes_are_listed_in_both_directions_after_approvals` (`tao to project`)
- Ignore unchanged project priority: `src/loosened/settings_win_loosening_tests.rs::settings_win_changes_are_listed_in_both_directions_after_approvals` (`project unchanged`)
- Ignore unchanged Tao priority: `src/loosened/settings_win_loosening_tests.rs::settings_win_changes_are_listed_in_both_directions_after_approvals` (`tao unchanged`)

## problem_at

- Offset zero starts at line 1 column 1: `src/rule_file/problem_at_tests.rs::offset_zero_is_line_1_col_1`
- Count later lines and columns from one: `src/rule_file/problem_at_tests.rs::offset_on_a_later_line_counts_lines_and_columns_from_1`
- Count characters rather than bytes in columns: `src/rule_file/problem_at_tests.rs::column_counts_chars_not_bytes`
- Locate an offset beyond the text at its end: `src/rule_file/problem_at_tests.rs::invalid_offsets_point_to_the_end_of_the_text` (`beyond end`)
- Locate a split UTF-8 character at the end of the text: `src/rule_file/problem_at_tests.rs::invalid_offsets_point_to_the_end_of_the_text` (`split character`)

## syntax_problem

- A TOML error with no span is a problem at line 1 column 1: `src/rule_file/syntax_problem_tests.rs::a_toml_error_with_no_span_is_a_problem_at_1_1`
- Use the start of the TOML error span: `src/rule_file/syntax_problem_tests.rs::a_syntax_error_is_a_problem_at_its_span_with_the_toml_message`
- Include the TOML error message: `src/rule_file/syntax_problem_tests.rs::a_syntax_error_is_a_problem_at_its_span_with_the_toml_message`

## wrong_type

- Name the key and both expected and actual types: `src/rule_file/wrong_type_tests.rs::names_the_key_the_expected_and_the_found_type_at_the_value`
- Locate the error at the value: `src/rule_file/wrong_type_tests.rs::names_the_key_the_expected_and_the_found_type_at_the_value`

## check_keys

- Report each unknown key at its position: `src/rule_file/check_keys_tests.rs::each_key_not_allowed_is_a_problem_at_the_key`
- Leave allowed keys alone: `src/rule_file/check_keys_tests.rs::allowed_keys_are_no_problem`

## check_version

- Accept decimal one: `src/rule_file/check_version_tests.rs::integer_one_is_no_problem_in_any_radix`
- Accept hexadecimal one: `src/rule_file/check_version_tests.rs::integer_one_is_no_problem_in_any_radix`
- Locate an absent version at line 1 column 1: `src/rule_file/check_version_tests.rs::absent_is_a_problem_at_1_1`
- Reject another integer at its value: `src/rule_file/check_version_tests.rs::not_the_integer_one_is_a_problem_at_the_value` (`version = 2`)
- Reject a string: `src/rule_file/check_version_tests.rs::not_the_integer_one_is_a_problem_at_the_value` (`version = "1"`)
- Reject a float: `src/rule_file/check_version_tests.rs::not_the_integer_one_is_a_problem_at_the_value` (`version = 1.0`)

## bool_value

- An absent key gives None without an error: `src/rule_file/bool_value_tests.rs::absent_is_none_and_no_problem`
- Return true and the byte offset: `src/rule_file/bool_value_tests.rs::true_comes_back_with_its_byte_offset`
- Preserve false: `src/rule_file/bool_value_tests.rs::false_comes_back_as_false`
- Reject a string at its value: `src/rule_file/bool_value_tests.rs::a_string_is_none_and_one_problem_at_the_value`
- Identify an integer as the wrong type: `src/rule_file/bool_value_tests.rs::an_integer_is_named_as_an_integer`

## string_value

- Return text and its byte offset: `src/rule_file/string_value_tests.rs::a_string_comes_back_with_its_byte_offset`
- An absent key gives None without an error: `src/rule_file/string_value_tests.rs::absent_is_none_and_no_problem`
- A non-string gives None and an error at the value: `src/rule_file/string_value_tests.rs::not_a_string_is_none_and_a_problem_at_the_value`

## required_string

- Locate a missing key at the table start: `src/rule_file/required_string_tests.rs::absent_is_a_problem_at_the_given_table_start`
- Return the supplied string: `src/rule_file/required_string_tests.rs::present_string_comes_back`
- Report the wrong type at the value without a missing-key error: `src/rule_file/required_string_tests.rs::wrong_type_is_a_problem_at_the_value_not_missing`

## string_list

- Keep strings and offsets in order: `src/rule_file/string_list_tests.rs::strings_come_back_with_offsets_and_each_non_string_is_a_problem`
- Report each non-string element separately: `src/rule_file/string_list_tests.rs::strings_come_back_with_offsets_and_each_non_string_is_a_problem`
- An absent list gives no strings or problems: `src/rule_file/string_list_tests.rs::absent_is_empty_and_no_problem`
- A non-array gives an empty list and a problem at its value: `src/rule_file/string_list_tests.rs::not_an_array_is_empty_and_a_problem_at_the_value`

## date_value

- An absent date gives None without an error: `src/rule_file/date_value_tests.rs::absent_is_none_and_no_problem`
- Return a real day: `src/rule_file/date_value_tests.rs::a_real_date_comes_back`
- Reject an integer at the value: `src/rule_file/date_value_tests.rs::an_integer_is_one_wrong_type_problem_at_the_value`
- Locate an impossible date at the opening quote: `src/rule_file/date_value_tests.rs::an_impossible_date_is_one_problem_at_the_opening_quote`
- Reject a date missing leading zeroes: `src/rule_file/date_value_tests.rs::a_date_without_leading_zeros_is_one_problem_at_the_opening_quote`

## engine_value

- Locate a missing engine at the rule header: `src/rule_file/engine_value_tests.rs::an_absent_engine_is_none_with_a_problem_at_the_header`
- Accept ast-grep: `src/rule_file/engine_value_tests.rs::a_known_engine_is_read` (`ast-grep`)
- Accept shellcheck: `src/rule_file/engine_value_tests.rs::a_known_engine_is_read` (`shellcheck`)
- Accept sqlfluff: `src/rule_file/engine_value_tests.rs::a_known_engine_is_read` (`sqlfluff`)
- Accept cargo-metadata: `src/rule_file/engine_value_tests.rs::a_known_engine_is_read` (`cargo-metadata`)
- Accept swift-package: `src/rule_file/engine_value_tests.rs::a_known_engine_is_read` (`swift-package`)
- Accept ripgrep: `src/rule_file/engine_value_tests.rs::a_known_engine_is_read` (`ripgrep`)
- Accept ting: `src/rule_file/engine_value_tests.rs::a_known_engine_is_read` (`ting`)
- Reject an unknown engine and list valid names: `src/rule_file/engine_value_tests.rs::an_unknown_engine_is_none_with_a_problem_at_the_value` (`unknown name`)
- Reject tessera as an unknown engine at its value: `src/rule_file/engine_value_tests.rs::an_unknown_engine_is_none_with_a_problem_at_the_value` (`tessera is unknown`)
- Reject a non-string engine: `src/rule_file/engine_value_tests.rs::an_unknown_engine_is_none_with_a_problem_at_the_value` (`non-string`)

## kind_value

- Default to quality: `src/rule_file/kind_value_tests.rs::an_absent_kind_is_quality`
- Read security: `src/rule_file/kind_value_tests.rs::security_is_read`
- Locate an unknown kind at its value: `src/rule_file/kind_value_tests.rs::an_unknown_kind_is_none_with_a_problem_at_the_value`
- Read explicit quality: `src/rule_file/read_rule_tests.rs::kind_quality_written_out_is_read`
- Reject a non-string kind: `src/rule_file/read_rule_tests.rs::a_kind_that_is_not_a_string_is_a_wrong_type_problem_at_the_value`

## severity_value

- Default to error: `src/rule_file/severity_value_tests.rs::an_absent_severity_is_error`
- Read explicit error: `src/rule_file/severity_value_tests.rs::a_named_severity_is_read` (`error`)
- Read warning: `src/rule_file/severity_value_tests.rs::a_named_severity_is_read` (`warning`)
- Read watch: `src/rule_file/severity_value_tests.rs::a_named_severity_is_read` (`watch`)
- Locate an unknown severity at its value: `src/rule_file/severity_value_tests.rs::an_unknown_severity_is_none_with_a_problem_at_the_value` (`unknown name`)
- Reject a non-string severity: `src/rule_file/severity_value_tests.rs::an_unknown_severity_is_none_with_a_problem_at_the_value` (`non-string`)

## settings_win_value

- Default to project priority: `src/rule_file/settings_win_value_tests.rs::settings_win_value_is_read_and_checked` (`absent`)
- Read explicit project priority: `src/rule_file/settings_win_value_tests.rs::settings_win_value_is_read_and_checked` (`project`)
- Read Tao priority: `src/rule_file/settings_win_value_tests.rs::settings_win_value_is_read_and_checked` (`tao`)
- Report an unknown priority: `src/rule_file/settings_win_value_tests.rs::settings_win_value_is_read_and_checked` (`unknown`)
- Reject a non-string priority: `src/rule_file/settings_win_value_tests.rs::settings_win_value_is_read_and_checked` (`integer`)
- Return project priority after a malformed setting: `src/rule_file/settings_win_value_tests.rs::malformed_settings_keep_project_priority` (`unknown`, `integer`)

## check_globs

- Keep good patterns in their original order: `src/rule_file/check_globs_tests.rs::good_globs_are_kept_and_a_bad_one_is_a_problem_at_its_string`
- Omit a bad pattern and report its owner and position: `src/rule_file/check_globs_tests.rs::good_globs_are_kept_and_a_bad_one_is_a_problem_at_its_string`
- Report each of several invalid patterns: `src/rule_file/check_globs_tests.rs::each_invalid_glob_is_reported_at_its_string`

## scope_or_problem

- Turn a build failure into one problem at the supplied offset and no scope: `src/rule_file/scope_or_problem_tests.rs::a_failed_build_is_one_problem_at_the_offset_and_no_scope`
- Keep a successful scope without a problem: `src/rule_file/scope_or_problem_tests.rs::a_built_scope_comes_back_with_no_problem`

## kit_union

- Return None when no kits are named: `src/rule_file/kit_union_tests.rs::no_kit_named_is_none`
- Combine paths from named kits: `src/rule_file/kit_union_tests.rs::named_kits_give_the_union_of_their_paths`
- Locate an undefined kit at its name: `src/rule_file/kit_union_tests.rs::an_undefined_kit_is_a_problem_at_its_string`
- Name the originating key in the fix: `src/rule_file/kit_union_tests.rs::an_undefined_kit_fix_names_the_key_it_came_from`
- Give Some(empty), not None, for a named kit without paths: `src/rule_file/kit_union_tests.rs::a_named_kit_without_paths_gives_some_empty_union_not_none`

## check_kits_declare_paths

- Reject a named kit without a paths key: `src/rule_file/check_kits_declare_paths_tests.rs::named_kits_must_declare_paths` (`no paths key`)
- Reject a named kit with an empty paths array: `src/rule_file/check_kits_declare_paths_tests.rs::named_kits_must_declare_paths` (`empty paths`)
- Accept a named kit with paths alongside an empty kit: `src/rule_file/check_kits_declare_paths_tests.rs::named_kits_must_declare_paths` (`one kit has paths`)
- Accept an unnamed placeholder kit: `src/rule_file/check_kits_declare_paths_tests.rs::named_kits_must_declare_paths` (`unnamed placeholder`)
- Accept an empty kit named only in outside_kits: `src/rule_file/check_kits_declare_paths_tests.rs::named_kits_must_declare_paths` (`outside kits`)
- Treat a refused glob as a declared path: `src/rule_file/check_kits_declare_paths_tests.rs::named_kits_must_declare_paths` (`refused glob`)
- Leave an undefined kit to its own problem: `src/rule_file/check_kits_declare_paths_tests.rs::named_kits_must_declare_paths` (`undefined kit`)
- Name a rule without a string id by its header: `src/rule_file/check_kits_declare_paths_tests.rs::named_kits_must_declare_paths` (`no string id`)
- Leave a non-table kit to its own problem: `src/rule_file/check_kits_declare_paths_tests.rs::named_kits_must_declare_paths` (`non-table kit`)

## check_security_owner

- Locate a missing owner at the first security kind: `src/rule_file/check_security_owner_tests.rs::no_owner_is_one_problem_at_the_first_security_kind`
- Suggest a kit owner rather than a zone: `src/rule_file/check_security_owner_tests.rs::missing_owner_fix_names_a_kit_not_a_zone`
- Accept an owner for a local security rule: `src/rule_file/check_security_owner_tests.rs::an_owner_is_no_problem`
- No security rules require no owner: `src/rule_file/check_security_owner_tests.rs::no_security_rule_needs_no_owner`
- Locate a missing baseline security owner at the set entry: `src/rule_file/check_security_owner_tests.rs::a_baseline_security_rule_with_no_owner_is_the_problem_at_its_entry`
- Prefer the local rule location to the baseline entry: `src/rule_file/check_security_owner_tests.rs::an_own_security_rule_comes_before_a_baseline_one`
- An owner covers baseline security rules: `src/rule_file/check_security_owner_tests.rs::an_owner_covers_a_baseline_security_rule`

## check_not_option

- Reject a leading dash in a check: `src/rule_file/check_not_option_tests.rs::a_dashed_check_is_flagged_at_its_string`
- Reject a leading dash in configuration: `src/rule_file/check_not_option_tests.rs::a_dashed_config_is_flagged_at_its_string`
- Reject a leading dash in an allowance: `src/rule_file/check_not_option_tests.rs::a_dashed_allow_value_is_flagged_at_its_string`
- Report each dashed allowance: `src/rule_file/check_not_option_tests.rs::two_dashed_allow_values_are_two_problems`
- Accept internal dashes: `src/rule_file/check_not_option_tests.rs::inner_dashes_are_clean`
- Accept an empty string: `src/rule_file/check_not_option_tests.rs::an_empty_string_is_clean`
- Leave non-string checks and configurations to type validation: `src/rule_file/check_not_option_tests.rs::a_check_or_config_that_is_not_a_string_is_left_to_the_type_checks`
- Ignore a non-table parameter value: `src/rule_file/check_not_option_tests.rs::params_that_is_not_a_table_is_left_to_the_type_checks`
- Ignore a scalar allowance: `src/rule_file/check_not_option_tests.rs::allow_that_is_not_an_array_is_ignored`
- Skip non-string allowance items: `src/rule_file/check_not_option_tests.rs::allow_elements_that_are_not_strings_are_ignored`
- Leave unrelated parameter keys to their engines: `src/rule_file/check_not_option_tests.rs::other_params_keys_are_the_engines`

## check_ruff_params

- Reject an integer ignore list: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`ignore integer`)
- Reject a table as an ignore list: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`ignore table`)
- Locate a non-string ignore item: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`ignore item`)
- Require a table for per-file ignores: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`per-file array`)
- Require a list for each glob: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`per-file value`)
- Locate a non-string per-file selector: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`per-file item`)
- Accept both ignore forms together: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`valid`)
- Reject a dashed ignore selector: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`dashed ignore`)
- Reject a dashed glob: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`dashed glob`)
- Reject a dashed per-file selector: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`dashed per-file selector`)
- Leave glob compilation to Ruff: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`uncompiled glob`)
- Skip type checks for another engine: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`clippy wrong type`)
- Skip dash checks for another engine: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`clippy dash`)

## check_param_types

- Accept a list of strings: `src/rule_file/check_param_types_tests.rs::a_typed_param_of_the_wrong_type_is_its_problem` (`p = ["a", "b"] as Strings`)
- Accept a single string: `src/rule_file/check_param_types_tests.rs::a_typed_param_of_the_wrong_type_is_its_problem` (`p = "a" as String`)
- Reject a scalar for a list: `src/rule_file/check_param_types_tests.rs::a_typed_param_of_the_wrong_type_is_its_problem` (`p = "a" as Strings`)
- Locate a non-string element by item number: `src/rule_file/check_param_types_tests.rs::a_typed_param_of_the_wrong_type_is_its_problem` (`p = ["a", 3]`)
- Reject an array for a scalar: `src/rule_file/check_param_types_tests.rs::a_typed_param_of_the_wrong_type_is_its_problem` (`p = ["a"] as String`)
- Skip an untyped parameter: `src/rule_file/check_param_types_tests.rs::a_typed_param_of_the_wrong_type_is_its_problem` (`p = 3`)
- Ignore a missing typed parameter: `src/rule_file/check_param_types_tests.rs::a_typed_param_of_the_wrong_type_is_its_problem` (`q = 3`)

## read_required_params

- Keep untyped names in order: `src/rule_file/read_required_params_tests.rs::required_params_are_read_with_their_types_and_each_bad_one_is_its_problem` (`["a", "b"]`)
- Read a list type: `src/rule_file/read_required_params_tests.rs::required_params_are_read_with_their_types_and_each_bad_one_is_its_problem` (`own_package, strings`)
- Read a string type: `src/rule_file/read_required_params_tests.rs::required_params_are_read_with_their_types_and_each_bad_one_is_its_problem` (`x, string`)
- Reject an unknown type at its value: `src/rule_file/read_required_params_tests.rs::required_params_are_read_with_their_types_and_each_bad_one_is_its_problem` (`p, int`)
- Keep valid entries beside an invalid item: `src/rule_file/read_required_params_tests.rs::required_params_are_read_with_their_types_and_each_bad_one_is_its_problem` (`["a", 3]`)
- Reject a scalar instead of an array: `src/rule_file/read_required_params_tests.rs::required_params_are_read_with_their_types_and_each_bad_one_is_its_problem` (`required_params = "a"`)
- Missing requirements give an empty list: `src/rule_file/read_required_params_tests.rs::required_params_are_read_with_their_types_and_each_bad_one_is_its_problem` (`x = 1`)
- Reject a table missing its name: `src/rule_file/read_required_params_tests.rs::required_params_are_read_with_their_types_and_each_bad_one_is_its_problem` (`[{ type = "strings" }]`)
- Reject a table missing its type: `src/rule_file/read_required_params_tests.rs::required_params_are_read_with_their_types_and_each_bad_one_is_its_problem` (`[{ name = "p" }]`)
- Reject an extra table key and leave the item out: `src/rule_file/read_required_params_tests.rs::required_params_are_read_with_their_types_and_each_bad_one_is_its_problem` (`zz = 1`)
- Reject a non-string name or type: `src/rule_file/read_required_params_tests.rs::required_params_are_read_with_their_types_and_each_bad_one_is_its_problem` (`name = 1`, `type = 1`)

## check_override_params

- Accept a correctly typed override: `src/rule_file/integration/check_override_params_tests.rs::override_params_are_checked_against_the_types_the_set_declares` (`["drawer"]`)
- Reject a scalar for a required list: `src/rule_file/integration/check_override_params_tests.rs::override_params_are_checked_against_the_types_the_set_declares` (`"drawer"`)
- Locate the wrong list item: `src/rule_file/integration/check_override_params_tests.rs::override_params_are_checked_against_the_types_the_set_declares` (`["drawer", 3]`)
- Use the set rule engine for valid Ruff settings: `src/rule_file/integration/check_override_params_tests.rs::ruff_override_params_are_checked_using_the_set_rule_engine` (`valid`)
- Reject an integer ignore list: `src/rule_file/integration/check_override_params_tests.rs::ruff_override_params_are_checked_using_the_set_rule_engine` (`ignore integer`)
- Reject a dashed ignore selector: `src/rule_file/integration/check_override_params_tests.rs::ruff_override_params_are_checked_using_the_set_rule_engine` (`ignore dash`)
- Reject a scalar per-file selector list: `src/rule_file/integration/check_override_params_tests.rs::ruff_override_params_are_checked_using_the_set_rule_engine` (`per-file value`)
- Use the first selected set defining the rule: `src/rule_file/integration/check_override_params_tests.rs::override_checks_use_the_first_matching_set_and_skip_malformed_inputs` (`untyped first`, `typed first`)
- Skip unparseable sets without duplicating their errors: `src/rule_file/integration/check_override_params_tests.rs::override_checks_use_the_first_matching_set_and_skip_malformed_inputs` (`broken set first`)
- Skip malformed overrides without duplicating their errors: `src/rule_file/integration/check_override_params_tests.rs::override_checks_use_the_first_matching_set_and_skip_malformed_inputs` (`malformed overrides`)

## override_owner

- Include the supplied rule id: `src/rule_file/override_owner_tests.rs::names_the_override_by_its_rule_when_it_has_one` (`Some("tm-x")`)
- Use only the override header when unnamed: `src/rule_file/override_owner_tests.rs::names_the_override_by_its_rule_when_it_has_one` (`None`)

## missing_params

- No requirements give no reason: `src/rule_file/missing_params_tests.rs::no_required_params_is_none`
- Fully supplied requirements give no reason: `src/rule_file/missing_params_tests.rs::every_required_param_given_is_none`
- Name one missing parameter with its rule: `src/rule_file/missing_params_tests.rs::one_missing_param_is_named_with_the_rule`
- List only missing names in declaration order: `src/rule_file/missing_params_tests.rs::only_the_missing_ones_are_named_in_required_order`
- Do not count a rule default as supplied: `src/rule_file/missing_params_tests.rs::a_default_in_the_rules_own_params_is_not_given`
- Accept an explicit override over a default: `src/rule_file/missing_params_tests.rs::the_override_giving_it_over_a_default_is_none`

## read_approvals

- Read author approval: `src/rule_file/read_approvals_tests.rs::each_by_word_is_read` (`author`)
- Read signature approval: `src/rule_file/read_approvals_tests.rs::each_by_word_is_read` (`signature`)
- Return None without a table: `src/rule_file/read_approvals_tests.rs::an_absent_table_is_none_without_a_problem`
- Reject an unknown method at its value: `src/rule_file/read_approvals_tests.rs::another_by_word_is_a_problem_at_the_value`
- Reject an unknown table key: `src/rule_file/read_approvals_tests.rs::a_problem_in_the_table_gives_none` (`who`)
- Locate a missing method at the header: `src/rule_file/read_approvals_tests.rs::a_problem_in_the_table_gives_none` (`"[approvals]\n"`)
- Reject a non-table approval setting: `src/rule_file/read_approvals_tests.rs::a_problem_in_the_table_gives_none` (`approvals = 1`)
- Reject a non-string method: `src/rule_file/read_approvals_tests.rs::a_problem_in_the_table_gives_none` (`[approvals]\nby = 7\n`)

## read_kits

- Keep kit names and paths: `src/rule_file/read_kits_tests.rs::kits_are_read_with_their_paths`
- Follow file order rather than name order: `src/rule_file/read_kits_tests.rs::kits_come_back_in_file_order_not_name_order`
- Preserve the owner as written: `src/rule_file/read_kits_tests.rs::a_kit_owner_is_accepted_and_kept_as_written`
- Leave a missing owner unset: `src/rule_file/read_kits_tests.rs::a_kit_with_no_owner_has_none`
- Treat a blank owner as absent: `src/rule_file/read_kits_tests.rs::a_blank_kit_owner_counts_as_none`
- Locate a non-string owner at its value: `src/rule_file/read_kits_tests.rs::a_kit_owner_that_is_not_a_string_is_a_problem_at_the_value`
- A kit without paths has no scope: `src/rule_file/read_kits_tests.rs::a_kit_with_no_paths_has_no_scope`
- Report paths that compile alone but not together at the kit's key, and give the kit no scope: `src/rule_file/read_kits_tests.rs::paths_that_compile_alone_but_not_together_are_a_problem_at_the_kit_key_and_no_scope`
- An absent section gives no kits: `src/rule_file/read_kits_tests.rs::absent_is_no_kits`
- Keep the kit and valid patterns after a bad glob: `src/rule_file/read_kits_tests.rs::a_kit_with_problems_stays_defined_with_its_good_globs`
- Reject a non-table kits section: `src/rule_file/rule_file_parse_tests.rs::a_value_of_the_wrong_type_is_a_problem_at_the_value`
- Keep a malformed individual kit defined without paths or owner: `src/rule_file/read_kits_tests.rs::a_non_table_kit_stays_defined_without_paths_or_owner`

## read_rule

- Reject a non-string config: `src/rule_file/read_rule_tests.rs::invalid_local_rule_fields_are_rejected` (`config`)
- Read library and sample as strings on local and set rules, and reject other types: `src/rule_file/read_rule_tests.rs::library_and_sample_on_own_and_set_rules`
- Report rule globs that compile alone but not together at the rule header and leave the rule out: `src/rule_file/read_rule_tests.rs::globs_that_compile_alone_but_not_together_are_a_problem_at_the_rule_header_and_leave_the_rule_out`
- Report an oversized outside-kit glob set at the rule header and leave the rule out: `src/rule_file/read_rule_tests.rs::outside_kit_globs_that_are_too_big_are_a_problem_and_leave_the_rule_out`
- Reject a dashed check at its string: `src/rule_file/read_rule_tests.rs::a_check_starting_with_a_dash_is_rejected_at_its_string`
- Reject dashed configuration: `src/rule_file/read_rule_tests.rs::a_config_starting_with_a_dash_is_rejected_at_its_string`
- Reject a dashed allowance: `src/rule_file/read_rule_tests.rs::an_allow_value_starting_with_a_dash_is_rejected_at_its_string`
- Permit internal dashes: `src/rule_file/read_rule_tests.rs::dashes_inside_check_config_and_allow_values_are_accepted`
- Keep the supplied fields and parameters: `src/rule_file/read_rule_tests.rs::a_full_rule_is_read_with_its_scope`
- Build the scope from paths, exclusions and kits: `src/rule_file/read_rule_tests.rs::a_full_rule_is_read_with_its_scope`
- Default to quality and error severity: `src/rule_file/read_rule_tests.rs::defaults_are_error_severity_no_config_and_every_file`
- Default to no configuration and all files: `src/rule_file/read_rule_tests.rs::defaults_are_error_severity_no_config_and_every_file`
- Start without required parameters or an inactivity reason: `src/rule_file/read_rule_tests.rs::defaults_are_error_severity_no_config_and_every_file`
- Preserve enforces, leaves and the base requirement on local rules: `src/rule_file/read_rule_tests.rs::enforces_leaves_and_only_with_base_are_stored_on_an_own_rule`
- Reject non-string enforces: `src/rule_file/read_rule_tests.rs::enforces_that_is_not_a_string_is_a_wrong_type_problem`
- Reject a non-boolean base requirement: `src/rule_file/read_rule_tests.rs::only_with_base_that_is_not_a_boolean_is_a_wrong_type_problem`
- Read untyped set requirements: `src/rule_file/read_rule_tests.rs::required_params_are_read_on_a_set_rule`
- Keep the names of typed requirements: `src/rule_file/read_rule_tests.rs::typed_required_params_give_their_names_on_a_set_rule`
- Reject required parameters on local rules: `src/rule_file/read_rule_tests.rs::required_params_in_an_own_rule_is_an_unknown_key`
- Allow both case keys on set rules without loading cases here: `src/rule_file/read_rule_tests.rs::failing_and_passing_cases_are_accepted_on_a_set_rule`
- Reject a failing case on a local rule: `src/rule_file/read_rule_tests.rs::failing_in_an_own_rule_is_an_unknown_key`
- Reserve tm- for set rules: `src/rule_file/read_rule_tests.rs::an_own_id_starting_tm_is_a_problem_at_the_id`
- Require tm- on a set rule: `src/rule_file/read_rule_tests.rs::a_set_id_not_starting_tm_is_a_problem_at_the_id`
- Accept a prefixed set id: `src/rule_file/read_rule_tests.rs::a_set_id_starting_tm_is_accepted`
- Permit a similar unreserved prefix: `src/rule_file/read_rule_tests.rs::an_own_id_starting_tmx_is_accepted`
- Report malformed ids before checking the prefix: `src/rule_file/read_rule_tests.rs::a_malformed_tm_id_has_only_the_malformed_problem`
- Read a security rule with the ting engine: `src/rule_file/read_rule_tests.rs::kind_security_is_read`
- Accept explicit quality: `src/rule_file/read_rule_tests.rs::kind_quality_written_out_is_read`
- Omit a rule with an unknown kind: `src/rule_file/read_rule_tests.rs::an_unknown_kind_leaves_the_rule_out_with_a_problem_at_the_value`
- Reject a non-string kind: `src/rule_file/read_rule_tests.rs::a_kind_that_is_not_a_string_is_a_wrong_type_problem_at_the_value`
- Collect all problems before discarding the rule: `src/rule_file/read_rule_tests.rs::a_rule_with_a_problem_is_left_out_and_every_problem_is_reported`
- Require a parameter table: `src/rule_file/read_rule_tests.rs::params_that_is_not_a_table_is_a_problem`
- Exclude outside kits without a path restriction: `src/rule_file/read_rule_tests.rs::outside_kits_alone_leaves_out_the_files_of_those_kits`
- An excluded kit wins over a matching path: `src/rule_file/read_rule_tests.rs::outside_kits_with_paths_leaves_out_a_matching_file_in_an_outside_kit`
- An excluded kit wins over an included kit: `src/rule_file/read_rule_tests.rs::outside_kits_with_kits_leaves_out_a_file_in_both`
- Reject an undefined outside kit at its name: `src/rule_file/read_rule_tests.rs::an_undefined_outside_kit_leaves_the_rule_out_with_a_problem_at_its_string`
- Reject a missing id: `src/rule_file/rule_file_parse_tests.rs::a_rule_missing_id_or_engine_is_a_problem_at_its_header`
- Reject a missing engine: `src/rule_file/rule_file_parse_tests.rs::a_rule_missing_id_or_engine_is_a_problem_at_its_header`
- Reject a missing check: `src/rule_file/rule_file_parse_tests.rs::check_6_missing_check_at_the_rule_header`
- Reject a missing fix: `src/rule_file/rule_file_parse_tests.rs::check_5_missing_fix_at_the_rule_header`
- Reject an empty id: `src/rule_file/rule_file_parse_tests.rs::check_4_malformed_id_at_the_value`
- Reject a non-string leaves field: `src/rule_file/read_rule_tests.rs::invalid_local_rule_fields_are_rejected` (`leaves`)
- Reject a passing case on a local rule: `src/rule_file/read_rule_tests.rs::invalid_local_rule_fields_are_rejected` (`passing`)
- Fall back to the rule header for glob errors without a string id: `src/rule_file/read_rule_tests.rs::a_glob_problem_without_a_string_id_names_the_rule_header`

## read_rules

- Read rules and their parameters in file order: `src/rule_file/read_rules_tests.rs::rules_are_read_in_file_order_with_their_params`
- Report and omit a repeated id at the second value: `src/rule_file/read_rules_tests.rs::a_repeated_id_is_a_problem_at_its_second_value_and_that_rule_is_left_out`
- Keep the ids of invalid rules: `src/rule_file/read_rules_tests.rs::ids_include_rules_that_have_problems`
- Omit a rule limited to empty kits while keeping its id and reporting its problem: `src/rule_file/read_rules_tests.rs::rule_limited_to_empty_kits_is_left_out_but_its_id_is_kept`
- Apply baseline id checks to every set rule: `src/rule_file/read_rules_tests.rs::a_set_is_read_as_a_set_each_rule_checked_for_its_tm_id`
- Apply local id checks to a local file: `src/rule_file/read_rules_tests.rs::an_own_file_is_read_as_an_own_file`
- Return no rules when the section is missing: `src/rule_file/rule_file_parse_tests.rs::a_file_with_only_the_version_is_valid_and_empty`
- Reject a non-array rule section: `src/rule_file/read_rules_tests.rs::malformed_rule_sections_keep_only_valid_entries` (`non-array`)
- Report a non-table entry and continue reading: `src/rule_file/read_rules_tests.rs::malformed_rule_sections_keep_only_valid_entries` (`non-table`)

## read_exceptions

- Normalize the exception path: `src/rule_file/read_exceptions_tests.rs::an_exception_is_read_with_its_path_made_relative`
- Omit an unknown rule and locate its id: `src/rule_file/read_exceptions_tests.rs::an_exception_for_an_unknown_rule_is_a_problem_at_the_value_and_left_out`
- Locate missing expiry at the header: `src/rule_file/read_exceptions_tests.rs::an_exception_missing_expires_is_one_problem_at_its_header_and_left_out`
- No section gives no exceptions: `src/rule_file/read_exceptions_tests.rs::absent_is_no_exceptions`
- Reject an empty message filter: `src/rule_file/read_exceptions_tests.rs::an_empty_what_is_a_problem_at_the_value_and_the_exception_is_left_out`
- Reject a whitespace-only filter: `src/rule_file/read_exceptions_tests.rs::a_whitespace_only_what_is_a_problem_and_the_exception_is_left_out`
- Keep an absent filter unset: `src/rule_file/read_exceptions_tests.rs::an_absent_what_is_read_as_none_without_a_problem`
- Report both an empty filter and an unknown rule: `src/rule_file/read_exceptions_tests.rs::an_empty_what_and_an_unknown_rule_are_both_reported`
- Reject a non-string expiry: `src/rule_file/read_exceptions_tests.rs::an_expires_that_is_not_a_string_is_one_problem_at_the_value_and_left_out`
- Reject malformed expiry text: `src/rule_file/read_exceptions_tests.rs::a_malformed_expires_is_one_problem_at_the_value_and_left_out`
- Reject an impossible date: `src/rule_file/read_exceptions_tests.rs::an_impossible_expires_date_is_one_problem_at_the_value_and_left_out`
- Require an email under approvals: `src/rule_file/read_exceptions_tests.rs::under_approvals_an_approved_naming_no_email_is_a_problem_at_its_value` (`bob 2026-11-17, true`)
- Accept a named address: `src/rule_file/read_exceptions_tests.rs::under_approvals_an_approved_naming_no_email_is_a_problem_at_its_value` (`Ana Lima <ana@example.com>, true`)
- Accept a bare address: `src/rule_file/read_exceptions_tests.rs::under_approvals_an_approved_naming_no_email_is_a_problem_at_its_value` (`ana@example.com, true`)
- Accept free text without approvals: `src/rule_file/read_exceptions_tests.rs::under_approvals_an_approved_naming_no_email_is_a_problem_at_its_value` (`bob 2026-11-17, false`)
- Locate a missing reason at the header: `src/rule_file/rule_file_parse_tests.rs::check_10_exception_missing_reason_at_its_header`
- Locate a missing approval at the header: `src/rule_file/rule_file_parse_tests.rs::check_11_exception_missing_approved_at_its_header`
- Locate a missing rule at the header: `src/rule_file/rule_file_parse_tests.rs::an_exception_missing_rule_or_path_is_a_problem_at_its_header`
- Locate a missing path at the header: `src/rule_file/rule_file_parse_tests.rs::an_exception_missing_rule_or_path_is_a_problem_at_its_header`
- Reject a non-array exception section: `src/rule_file/read_exceptions_tests.rs::malformed_exception_sections_keep_only_valid_entries` (`non-array`)
- Reject a non-table entry and continue reading: `src/rule_file/read_exceptions_tests.rs::malformed_exception_sections_keep_only_valid_entries` (`non-table`)
- Reject a non-string message filter: `src/rule_file/read_exceptions_tests.rs::malformed_exception_sections_keep_only_valid_entries` (`non-string what`)

## read_overrides

- Read library and sample as given: `src/rule_file/read_overrides_tests.rs::every_key_given_is_read_back_exactly`
- Reject a non-string library or sample: `src/rule_file/read_overrides_tests.rs::override_library_and_sample_require_strings`
- An absent section gives no overrides: `src/rule_file/read_overrides_tests.rs::no_override_key_is_no_entry_and_no_problem`
- Preserve every supplied field: `src/rule_file/read_overrides_tests.rs::every_key_given_is_read_back_exactly`
- Default absent fields to None or false: `src/rule_file/read_overrides_tests.rs::only_rule_given_leaves_every_other_field_none_or_false`
- Accept watch severity: `src/rule_file/read_overrides_tests.rs::a_watch_severity_is_read`
- Preserve file order: `src/rule_file/read_overrides_tests.rs::two_overrides_come_back_in_file_order`
- Locate an unknown key: `src/rule_file/read_overrides_tests.rs::an_unknown_key_is_a_problem_at_the_key`
- Locate a missing rule at the header: `src/rule_file/read_overrides_tests.rs::a_missing_rule_is_a_problem_at_the_header`
- Reject a non-string rule: `src/rule_file/read_overrides_tests.rs::a_rule_that_is_not_a_string_is_a_problem_at_the_value`
- Reject an unknown severity: `src/rule_file/read_overrides_tests.rs::an_unknown_severity_is_a_problem_at_its_string`
- Reject a string off switch: `src/rule_file/read_overrides_tests.rs::off_as_a_string_is_a_problem`
- Reject an integer off switch: `src/rule_file/read_overrides_tests.rs::off_as_an_integer_is_a_problem`
- Reject scalar paths: `src/rule_file/read_overrides_tests.rs::paths_not_an_array_is_a_problem`
- Locate an invalid exclusion glob: `src/rule_file/read_overrides_tests.rs::a_bad_exclude_glob_is_a_problem_at_its_string`
- Locate an invalid override paths glob: `src/rule_file/read_overrides_tests.rs::a_bad_paths_glob_is_a_problem_at_its_string`
- Reject non-table parameters: `src/rule_file/read_overrides_tests.rs::params_not_a_table_is_a_problem`
- Omit the second override of a rule: `src/rule_file/read_overrides_tests.rs::a_second_override_for_one_rule_is_a_problem_and_left_out`
- Reject a non-array override section: `src/rule_file/read_overrides_tests.rs::override_not_an_array_is_a_problem`
- Skip a non-table element and continue: `src/rule_file/read_overrides_tests.rs::an_element_that_is_not_a_table_is_a_problem_and_the_rest_are_read`
- Keep the override without its invalid severity: `src/rule_file/read_overrides_tests.rs::a_bad_severity_keeps_the_override_with_severity_not_given`
- Check other fields even on a discarded duplicate: `src/rule_file/read_overrides_tests.rs::a_bad_field_in_a_second_override_still_leaves_it_out`
- Reject a dashed allowance: `src/rule_file/read_overrides_tests.rs::a_dashed_allow_value_is_a_problem_at_its_string`
- Reject an integer severity: `src/rule_file/read_overrides_tests.rs::severity_as_an_integer_is_a_problem`
- Reject scalar exclusions: `src/rule_file/read_overrides_tests.rs::exclude_not_an_array_is_a_problem`
- Keep valid strings alongside an invalid path item: `src/rule_file/read_overrides_tests.rs::a_paths_element_that_is_not_a_string_is_a_problem_and_the_strings_are_kept`
- Reject leaves as an override key: `src/rule_file/read_overrides_tests.rs::leaves_is_not_an_override_key`
- Discard parameters when their validation fails: `src/rule_file/read_overrides_tests.rs::an_invalid_allow_discards_even_unrelated_params`

## read_refusal_overrides

- Accept and carry ast_grep_rule_hard_linked set to true: `src/rule_file/read_refusal_overrides_tests.rs::read_refusal_overrides_cases`
- Accept and carry ast_grep_rule_outside_folder set to true: `src/rule_file/read_refusal_overrides_tests.rs::read_refusal_overrides_cases`
- Accept and carry ast_grep_rule_through_links set to true: `src/rule_file/read_refusal_overrides_tests.rs::read_refusal_overrides_cases`
- Carry all three enabled rule settings in name order: `src/rule_file/read_refusal_overrides_tests.rs::read_refusal_overrides_cases`
- Accept ast_grep_rule_hard_linked set to false without carrying it: `src/rule_file/read_refusal_overrides_tests.rs::read_refusal_overrides_cases`
- Report one problem at the value of a non-boolean rule setting: `src/rule_file/read_refusal_overrides_tests.rs::read_refusal_overrides_cases`
- Reject records_through_links at its key: `src/rule_file/read_refusal_overrides_tests.rs::read_refusal_overrides_cases`
- Reject install_record_through_links at its key: `src/rule_file/read_refusal_overrides_tests.rs::read_refusal_overrides_cases`
- Reject config_through_link at its key: `src/rule_file/read_refusal_overrides_tests.rs::read_refusal_overrides_cases`
- Reject an unknown key at its key: `src/rule_file/read_refusal_overrides_tests.rs::read_refusal_overrides_cases`
- Report a non-boolean user setting at both its key and value: `src/rule_file/read_refusal_overrides_tests.rs::read_refusal_overrides_cases`
- An absent table gives no settings or problems: `src/rule_file/read_refusal_overrides_tests.rs::read_refusal_overrides_cases`
- An empty table gives no settings or problems: `src/rule_file/read_refusal_overrides_tests.rs::read_refusal_overrides_cases`
- Reject a non-table section at its value: `src/rule_file/read_refusal_overrides_tests.rs::read_refusal_overrides_cases`

## apply_override

- A disabled rule gives no rule or problem: `src/rule_file/apply_override_tests.rs::off_gives_no_rule_and_no_problem`
- Preserve an unchanged rule: `src/rule_file/apply_override_tests.rs::an_override_with_no_change_keeps_the_rule_as_it_is`
- Replace severity when supplied: `src/rule_file/apply_override_tests.rs::a_given_severity_replaces_the_rules`
- Replace paths and exclusions and rebuild the scope: `src/rule_file/apply_override_tests.rs::given_paths_and_exclude_replace_the_rules_and_rebuild_its_scope`
- Merge parameters by key with the override winning: `src/rule_file/apply_override_tests.rs::given_params_are_merged_key_by_key_with_the_override_winning`
- Report a failed glob build at the override and omit the rule: `src/rule_file/apply_override_tests.rs::a_bad_glob_is_a_problem_at_the_override_and_no_rule`
- Report an oversized override glob set and omit the rule: `src/rule_file/apply_override_tests.rs::combined_override_paths_that_are_too_big_are_a_problem_and_leave_no_rule`
- Keep exclusions when only paths change: `src/rule_file/apply_override_tests.rs::changing_only_paths_or_only_exclude_keeps_the_other` (`only paths`)
- Keep paths when only exclusions change: `src/rule_file/apply_override_tests.rs::changing_only_paths_or_only_exclude_keeps_the_other` (`only exclude`)
- Replace library and sample when given and keep them otherwise: `src/rule_file/apply_override_tests.rs::library_and_sample_replace_set_or_keep_values`

## read_baseline

- An absent key selects nothing: `src/rule_file/read_baseline_tests.rs::absent_key_takes_nothing_and_is_no_problem`
- Keep selection order and offsets: `src/rule_file/read_baseline_tests.rs::good_entries_come_back_in_file_order_with_their_offsets`
- Read leading zeroes numerically: `src/rule_file/read_baseline_tests.rs::a_version_with_a_leading_zero_is_that_version`
- Reject a non-array baseline: `src/rule_file/read_baseline_tests.rs::a_baseline_that_is_not_an_array_is_the_wrong_type`
- Reject a missing separator: `src/rule_file/read_baseline_tests.rs::malformed_entries_are_problems_and_left_out`
- Reject an empty name: `src/rule_file/read_baseline_tests.rs::malformed_entries_are_problems_and_left_out`
- Reject an empty version: `src/rule_file/read_baseline_tests.rs::malformed_entries_are_problems_and_left_out`
- Reject nonnumeric version characters: `src/rule_file/read_baseline_tests.rs::malformed_entries_are_problems_and_left_out`
- Reject a second separator: `src/rule_file/read_baseline_tests.rs::malformed_entries_are_problems_and_left_out`
- Reject versions above the u32 limit: `src/rule_file/read_baseline_tests.rs::malformed_entries_are_problems_and_left_out`
- Reject signed versions: `src/rule_file/read_baseline_tests.rs::malformed_entries_are_problems_and_left_out`
- Suggest all ready choices for an unknown set: `src/rule_file/read_baseline_tests.rs::an_unknown_set_is_a_problem_naming_only_the_ready_sets` (`every ready version is listed`)
- Omit sets without a ready version: `src/rule_file/read_baseline_tests.rs::an_unknown_set_is_a_problem_naming_only_the_ready_sets` (`a set with no ready version is not listed`)
- Sort suggested versions numerically: `src/rule_file/read_baseline_tests.rs::an_unknown_set_is_a_problem_naming_only_the_ready_sets` (`versions sort as numbers`)
- Suggest removal when no sets are ready: `src/rule_file/read_baseline_tests.rs::an_unknown_set_is_a_problem_naming_only_the_ready_sets` (`no ready set`)
- Suggest the named set's available versions: `src/rule_file/read_baseline_tests.rs::an_unknown_version_is_a_problem_naming_the_ready_versions_and_takes_nothing` (`every version ready`)
- Omit unready versions from the fix: `src/rule_file/read_baseline_tests.rs::an_unknown_version_is_a_problem_naming_the_ready_versions_and_takes_nothing` (`an unready version is not listed`)
- Suggest removal if that set has no ready version: `src/rule_file/read_baseline_tests.rs::an_unknown_version_is_a_problem_naming_the_ready_versions_and_takes_nothing` (`no version ready`)
- Report a repeated set at its second entry: `src/rule_file/read_baseline_tests.rs::a_set_taken_twice_is_a_problem_at_the_second_entry`
- Reject an unready set but keep the other selections: `src/rule_file/read_baseline_tests.rs::a_set_not_ready_is_a_problem_naming_it_and_keeps_the_others`

## resolve_baseline

- Keep selected set order, retired ids and inactive rules: `src/rule_file/resolve_baseline_tests.rs::sets_resolve_in_taken_order_with_retired_ids_and_not_applicable_rules`
- Activate a rule when an override supplies the required parameter: `src/rule_file/resolve_baseline_tests.rs::a_required_param_given_by_the_override_makes_the_rule_apply`
- Keep a disabled rule id but omit the rule: `src/rule_file/resolve_baseline_tests.rs::an_override_turning_a_rule_off_removes_it_but_keeps_its_id`
- Locate an unknown override at its rule id: `src/rule_file/resolve_baseline_tests.rs::an_override_of_an_id_no_taken_set_holds_is_a_problem_at_its_rule_string`
- Keep the first copy and report the duplicate at the later set: `src/rule_file/resolve_baseline_tests.rs::an_id_in_two_sets_is_a_problem_at_the_later_entry_and_the_first_copy_stays`
- Report a broken set at its entry and skip it: `src/rule_file/resolve_baseline_tests.rs::a_set_with_its_own_problem_is_a_problem_at_its_entry_and_gives_nothing`
- Leave the security location unset without active security rules: `src/rule_file/resolve_baseline_tests.rs::no_security_rule_in_force_is_no_security_entry`
- Locate a security rule in the second set at its entry: `src/rule_file/resolve_baseline_tests.rs::a_security_rule_in_the_second_set_is_at_the_second_entry`
- Ignore disabled security rules: `src/rule_file/resolve_baseline_tests.rs::a_security_rule_turned_off_is_not_in_force`
- Use the next security set after a disabled rule: `src/rule_file/resolve_baseline_tests.rs::a_security_rule_turned_off_leaves_the_next_sets_security_rule`
- Ignore inactive security rules: `src/rule_file/resolve_baseline_tests.rs::a_security_rule_not_applicable_is_not_in_force`
- Keep the first active security entry: `src/rule_file/resolve_baseline_tests.rs::two_sets_with_security_rules_give_the_first_entry`
- A default does not supply a required parameter: `src/rule_file/resolve_baseline_tests.rs::a_set_default_does_not_give_a_required_param`
- Report an earlier retirement conflicting with a later definition: `src/rule_file/resolve_baseline_tests.rs::an_id_retired_by_the_first_set_and_given_by_the_second_is_a_problem_at_the_first_entry`
- Report a later retirement conflicting with an earlier definition: `src/rule_file/resolve_baseline_tests.rs::an_id_given_by_the_first_set_and_retired_by_the_second_is_a_problem_at_the_second_entry`
- A discarded security duplicate is not active: `src/rule_file/resolve_baseline_tests.rs::a_security_copy_dropped_as_a_duplicate_is_not_in_force`
- Number rules in selection order including inactive ones: `src/rule_file/resolve_baseline_tests.rs::set_rules_are_numbered_in_taken_order_with_not_applicable_rules_in_their_place`
- Disabled rules occupy no position: `src/rule_file/resolve_baseline_tests.rs::a_rule_turned_off_takes_no_number`

## parse_with_sets

- Preserve the supplied folder: `src/rule_file/rule_file_tests.rs::folder_is_kept_and_resolves_a_rules_check_file`
- Return one problem for invalid TOML: `src/rule_file/rule_file_parse_tests.rs::a_toml_syntax_error_is_one_problem_at_its_position`
- Reject a repeated kit table as one TOML syntax problem: `src/rule_file/rule_file_parse_tests.rs::a_repeated_kit_table_is_one_toml_syntax_problem`
- Locate an invalid override paths glob with its owner: `src/rule_file/rule_file_parse_globs_tests.rs::invalid_glob_reports_its_location_and_owner` (`override paths`)
- Match literal metacharacters in override paths literally: `src/rule_file/rule_file_parse_globs_tests.rs::literal_metacharacter_matches_only_literal_paths` (`override paths`)
- Sort all validation errors by line and column: `src/rule_file/rule_file_parse_tests.rs::every_problem_in_a_file_comes_back_in_line_and_column_order`
- Without a baseline keep the new lists empty: `src/rule_file/rule_file_parse_tests.rs::baseline_absent_reads_as_before_with_the_new_fields_empty`
- Put baseline rules before local rules: `src/rule_file/rule_file_parse_tests.rs::baseline_sets_rules_come_first_then_the_files_own`
- Keep retired ids in selection order: `src/rule_file/rule_file_parse_tests.rs::baseline_sets_rules_come_first_then_the_files_own`
- Change only the named rule severity: `src/rule_file/rule_file_parse_tests.rs::baseline_override_severity_changes_only_its_rule`
- Rebuild scope for path and exclusion overrides: `src/rule_file/rule_file_parse_tests.rs::baseline_override_paths_and_exclude_rescope_the_rule`
- Merge overridden parameters: `src/rule_file/rule_file_parse_tests.rs::baseline_override_params_merge_into_the_sets`
- Allow an exception to name a disabled rule: `src/rule_file/rule_file_parse_tests.rs::baseline_override_off_removes_the_rule_and_an_exception_may_still_name_it`
- Apply rules with requirements supplied by overrides: `src/rule_file/rule_file_parse_tests.rs::baseline_required_param_given_by_an_override_makes_the_rule_apply`
- Resolve exceptions against set ids: `src/rule_file/rule_file_parse_tests.rs::baseline_exception_naming_a_baseline_rule_is_accepted`
- Reject unknown sets: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_unknown_set`
- Reject unknown versions: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_unknown_version`
- Reject malformed entries: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_malformed_entry`
- Reject repeated sets: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_set_taken_twice`
- Reject local rules using a reserved prefix: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_own_id_with_the_baseline_prefix`
- Reject overrides outside the selected sets: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_override_of_an_id_not_in_the_taken_sets`
- Reject overrides without a baseline: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_override_with_no_baseline_key`
- Reject unknown override keys: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_override_with_an_unknown_key`
- Reject scalar override paths: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_override_with_a_wrong_type`
- Require a boolean off switch: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_override_off_not_a_boolean`
- Locate a broken set at its entry: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_a_set_files_own_problem`
- Report shared ids at the later set: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_the_same_id_in_two_sets`
- Require a baseline security owner: `src/rule_file/rule_file_parse_tests.rs::baseline_security_rule_without_an_owner_is_a_problem_at_its_entry`
- Accept a baseline security owner: `src/rule_file/rule_file_parse_tests.rs::baseline_security_rule_with_an_owner_is_no_problem`
- Ignore disabled security rules for ownership: `src/rule_file/rule_file_parse_tests.rs::baseline_security_rule_turned_off_needs_no_owner`
- Ignore inactive security rules for ownership: `src/rule_file/rule_file_parse_tests.rs::baseline_security_rule_not_applicable_needs_no_owner`
- Order override id and severity errors: `src/rule_file/rule_file_parse_tests.rs::baseline_override_with_a_bad_severity_and_an_unknown_rule_is_both_problems_in_order`
- Set aside a rule whose only required value is a default: `src/rule_file/rule_file_parse_tests.rs::baseline_set_default_for_a_required_param_leaves_the_rule_not_applicable`
- Discard duplicate security rules before requiring ownership: `src/rule_file/rule_file_parse_tests.rs::baseline_security_copy_dropped_as_a_duplicate_needs_no_owner`
- Carry both cases on a set rule: `src/rule_file/rule_file_parse_cases_tests.rs::a_set_rule_gives_its_whole_cases`
- Leave local rules without cases: `src/rule_file/rule_file_parse_cases_tests.rs::the_files_own_rule_has_no_cases`
- Preserve cases through overrides: `src/rule_file/rule_file_parse_cases_tests.rs::an_override_keeps_the_cases`
- Locate missing failing cases at the set entry: `src/rule_file/rule_file_parse_cases_tests.rs::a_set_rule_with_no_failing_case_is_a_problem_at_its_baseline_entry`
- Locate missing case files at the set entry: `src/rule_file/rule_file_parse_cases_tests.rs::a_case_file_the_set_does_not_carry_is_a_problem_at_its_baseline_entry`
- Report all case problems: `src/rule_file/rule_file_parse_cases_tests.rs::every_case_problem_of_a_set_is_reported`
- Keep literal metacharacters in override exclusions: `src/rule_file/rule_file_parse_globs_tests.rs::literal_metacharacter_matches_only_literal_paths` (`override exclude`)
- Locate malformed override exclusions: `src/rule_file/rule_file_parse_globs_tests.rs::invalid_glob_reports_its_location_and_owner` (`override exclude`)
- Keep an inactive rule between its active neighbors: `src/rule_file/rule_file_parse_order_tests.rs::a_not_applicable_rule_falls_between_the_rules_in_force_around_it`
- Number local rules after the last baseline position: `src/rule_file/rule_file_parse_order_tests.rs::the_files_own_rules_come_after_the_baseline_rules`
- Honor the order of multiple sets: `src/rule_file/rule_file_parse_order_tests.rs::two_sets_follow_the_files_baseline_order`
- Keep positions through overrides: `src/rule_file/rule_file_parse_order_tests.rs::an_override_does_not_move_a_rule`
- Close gaps after disabling a rule: `src/rule_file/rule_file_parse_order_tests.rs::a_rule_turned_off_is_left_out_and_the_next_ones_close_up`
- Attach YAML without changing the check: `src/rule_file/rule_file_parse_yaml_tests.rs::a_set_ast_grep_rule_gives_the_carried_yaml_and_keeps_its_check`
- Preserve YAML through overrides: `src/rule_file/rule_file_parse_yaml_tests.rs::an_override_changes_neither_check_nor_the_yaml`
- Do not attach YAML to local rules at matching paths: `src/rule_file/rule_file_parse_yaml_tests.rs::the_files_own_ast_grep_rule_has_no_yaml_even_at_a_carried_path`
- Report missing YAML at its baseline entry: `src/rule_file/rule_file_parse_yaml_tests.rs::a_set_rule_naming_yaml_the_set_does_not_carry_is_a_problem_at_its_baseline_entry`

## BaselineSet::case_for

- Return the text at a carried path: `src/rule_file/baseline_set_case_for_tests.rs::a_carried_path_gives_its_text`
- Return the second file's own text: `src/rule_file/baseline_set_case_for_tests.rs::the_second_entry_gives_its_own_text`
- Return None for an unknown path: `src/rule_file/baseline_set_case_for_tests.rs::a_path_the_set_does_not_carry_gives_none`
- Do not remove a leading dot segment: `src/rule_file/baseline_set_case_for_tests.rs::a_near_miss_path_is_not_found` (`./cases/tm-a/failing/src/a.rs`)
- Do not remove an internal dot segment: `src/rule_file/baseline_set_case_for_tests.rs::a_near_miss_path_is_not_found` (`cases/tm-a/failing/./src/a.rs`)
- Do not trim trailing whitespace: `src/rule_file/baseline_set_case_for_tests.rs::a_near_miss_path_is_not_found` (`cases/tm-a/failing/src/a.rs with trailing space`)
- Distinguish passing and failing folders: `src/rule_file/baseline_set_case_for_tests.rs::a_near_miss_path_is_not_found` (`cases/tm-a/passing/src/a.rs`)
- Require the entire path: `src/rule_file/baseline_set_case_for_tests.rs::a_near_miss_path_is_not_found` (`src/a.rs`)
- Match the case of the path: `src/rule_file/baseline_set_case_for_tests.rs::a_near_miss_path_is_not_found` (`CASES/tm-a/failing/src/a.rs`)
- Do not look in YAML files: `src/rule_file/baseline_set_case_for_tests.rs::a_yaml_file_at_the_path_is_not_a_case_file`
- Use the first duplicate: `src/rule_file/baseline_set_case_for_tests.rs::a_path_listed_twice_gives_the_first_entrys_text`
- Return None for an empty set: `src/rule_file/baseline_set_case_for_tests.rs::a_set_carrying_nothing_gives_none`

## BaselineSet::yaml_for

- Return the exact YAML at the check path: `src/rule_file/baseline_set_yaml_for_tests.rs::a_carried_path_gives_its_text`
- Find the second file independently: `src/rule_file/baseline_set_yaml_for_tests.rs::the_second_entry_gives_its_own_text`
- Return None for a missing path: `src/rule_file/baseline_set_yaml_for_tests.rs::a_path_the_set_does_not_carry_gives_none`
- Do not strip a leading dot segment: `src/rule_file/baseline_set_yaml_for_tests.rs::a_near_miss_path_is_not_found` (`./no-unwrap.yml`)
- Require the extension: `src/rule_file/baseline_set_yaml_for_tests.rs::a_near_miss_path_is_not_found` (`no-unwrap`)
- Do not trim whitespace: `src/rule_file/baseline_set_yaml_for_tests.rs::a_near_miss_path_is_not_found` (`no-unwrap.yml with trailing space`)
- Match path case: `src/rule_file/baseline_set_yaml_for_tests.rs::a_near_miss_path_is_not_found` (`NO-UNWRAP.yml`)
- Reject another file name: `src/rule_file/baseline_set_yaml_for_tests.rs::a_near_miss_path_is_not_found` (`no-force.yml`)
- Return the first duplicate: `src/rule_file/baseline_set_yaml_for_tests.rs::a_path_listed_twice_gives_the_first_entrys_text`
- Return None without YAML: `src/rule_file/baseline_set_yaml_for_tests.rs::a_set_carrying_nothing_gives_none`

## baseline_set_digest

- Include field boundaries even for empty content: `src/rule_file/baseline_set_digest_tests.rs::baseline_set_digest_gives_the_fnv_1a_value_of_each_set` (`empty`)
- Hash rule text, YAML and cases in order: `src/rule_file/baseline_set_digest_tests.rs::baseline_set_digest_gives_the_fnv_1a_value_of_each_set` (`base`)
- Distinguish YAML from case files: `src/rule_file/baseline_set_digest_tests.rs::baseline_set_digest_gives_the_fnv_1a_value_of_each_set` (`moved`)
- Include file names: `src/rule_file/baseline_set_digest_tests.rs::baseline_set_digest_gives_the_fnv_1a_value_of_each_set` (`renamed`)
- Distinguish file names from contents: `src/rule_file/baseline_set_digest_tests.rs::baseline_set_digest_gives_the_fnv_1a_value_of_each_set` (`swapped`)
- Preserve the released house@1 digest: `src/rule_file/house_1_tests.rs::house_1_is_frozen_as_released`
- Preserve the released house@2 digest: `src/rule_file/house_2_tests.rs::house_2_is_frozen_as_released`
- Preserve the released standard@1 digest: `src/rule_file/standard_1_tests.rs::standard_1_is_frozen_as_released`
- Preserve the released standard@2 digest: `src/rule_file/standard_2_tests.rs::standard_2_is_frozen_as_released`
- Preserve the released standard@3 digest: `src/rule_file/standard_3_tests.rs::standard_3_is_frozen_as_released`
- Preserve the released comments@1 digest: `src/rule_file/comments_1_tests.rs::comments_1_is_frozen_as_released`
- Preserve the released comments@2 digest: `src/rule_file/comments_2_tests.rs::comments_2_is_frozen_as_released`
- Ignore set name, version and readiness: `src/rule_file/baseline_set_digest_tests.rs::baseline_set_digest_gives_the_fnv_1a_value_of_each_set` (`other metadata`)

## EMBEDDED_SETS

- List `comments@1`, `comments@2`, `comments@3`, `comments@4`, `comments@5`, `house@1`, `house@2`, `paths@1`, `standard@1`, `standard@2`, `standard@3`, `standard@4`, `standard@5`, `standard@6` in that order, all ready: `src/rule_file/embedded_sets_tests.rs::the_built_in_sets_are_listed_in_name_order_all_ready`

## baseline_sets_in

- Format each name with its version: `src/rule_file/baseline_sets_tests.rs::baseline_sets_lists_each_set_in_held_order_with_its_ready_mark` (`built into cctao`)
- Preserve the supplied order rather than sorting: `src/rule_file/baseline_sets_tests.rs::baseline_sets_lists_each_set_in_held_order_with_its_ready_mark` (`fixture`)
- Keep both ready and unready flags: `src/rule_file/baseline_sets_tests.rs::baseline_sets_lists_each_set_in_held_order_with_its_ready_mark` (`fixture`)
- An empty input gives no entries: `src/rule_file/baseline_sets_tests.rs::baseline_sets_lists_each_set_in_held_order_with_its_ready_mark` (`empty`)

## baseline_rules_in

- Refuse a malformed entry: `src/rule_file/baseline_rules_tests.rs::baseline_rules_in_refuses_a_malformed_entry_an_unknown_version_and_a_broken_set` (`malformed`)
- Refuse an unknown version: `src/rule_file/baseline_rules_tests.rs::baseline_rules_in_refuses_a_malformed_entry_an_unknown_version_and_a_broken_set` (`unknown version`)
- Refuse a set with its own problem: `src/rule_file/baseline_rules_tests.rs::baseline_rules_in_refuses_a_malformed_entry_an_unknown_version_and_a_broken_set` (`broken set`)
- Load unready sets for inspection: `src/rule_file/integration/baseline_rules_tests.rs::a_set_not_ready_loads_its_rules_in_order`
- Keep inactive rules at their original positions: `src/rule_file/integration/baseline_rules_tests.rs::a_set_not_ready_loads_its_rules_in_order`
- Return embedded YAML and case files: `src/rule_file/integration/baseline_rules_tests.rs::a_set_not_ready_loads_its_rules_in_order`
- Keep passing and failing parameters separate: `src/rule_file/integration/baseline_rules_tests.rs::a_set_not_ready_loads_its_rules_in_order`
- Propagate the unknown-set problem: `src/rule_file/integration/baseline_rules_tests.rs::an_unknown_set_is_its_problem`
- Treat a quoted set name as data rather than additional TOML: `src/rule_file/integration/baseline_rules_tests.rs::quotes_in_a_set_name_do_not_add_entries`

## check_case_file_name

- Allow a bare name: `src/rule_file/check_case_file_name_tests.rs::a_relative_name_inside_the_case_folder_is_good` (`a.rs`)
- Allow a nested relative path: `src/rule_file/check_case_file_name_tests.rs::a_relative_name_inside_the_case_folder_is_good` (`src/lib.rs`)
- Allow a leading dot segment: `src/rule_file/check_case_file_name_tests.rs::a_relative_name_inside_the_case_folder_is_good` (`./src/lib.rs`)
- Allow a name starting with two dots: `src/rule_file/check_case_file_name_tests.rs::a_relative_name_inside_the_case_folder_is_good` (`src/..lib.rs`)
- Allow two dots within a name: `src/rule_file/check_case_file_name_tests.rs::a_relative_name_inside_the_case_folder_is_good` (`a..b/c.rs`)
- Allow a colon outside a drive prefix: `src/rule_file/check_case_file_name_tests.rs::a_relative_name_inside_the_case_folder_is_good` (`ab:c.rs`)
- Reject a slash root: `src/rule_file/check_case_file_name_tests.rs::an_absolute_name_or_one_with_a_parent_part_is_a_problem_at_its_entry` (`/etc/passwd`)
- Reject a backslash root: `src/rule_file/check_case_file_name_tests.rs::an_absolute_name_or_one_with_a_parent_part_is_a_problem_at_its_entry` (`\src\lib.rs`)
- Reject a leading parent component: `src/rule_file/check_case_file_name_tests.rs::an_absolute_name_or_one_with_a_parent_part_is_a_problem_at_its_entry` (`../lib.rs`)
- Reject repeated parent components: `src/rule_file/check_case_file_name_tests.rs::an_absolute_name_or_one_with_a_parent_part_is_a_problem_at_its_entry` (`src/../../lib.rs`)
- Reject a final parent component: `src/rule_file/check_case_file_name_tests.rs::an_absolute_name_or_one_with_a_parent_part_is_a_problem_at_its_entry` (`src/..`)
- Reject a parent followed by a backslash: `src/rule_file/check_case_file_name_tests.rs::a_parent_part_after_a_backslash_is_a_problem_on_every_host`
- Reject a parent between backslashes: `src/rule_file/check_case_file_name_tests.rs::a_parent_part_between_backslashes_is_a_problem_on_every_host`
- Reject a drive prefix with a slash: `src/rule_file/check_case_file_name_tests.rs::a_drive_letter_with_a_slash_is_a_problem_on_every_host`
- Reject a drive prefix with a backslash: `src/rule_file/check_case_file_name_tests.rs::a_drive_letter_with_a_backslash_is_a_problem_on_every_host`
- Reject drive-relative paths: `src/rule_file/check_case_file_name_tests.rs::a_drive_letter_with_no_separator_after_it_is_a_problem_on_every_host`

## check_duplicate_case_file

- Accept a new path: `src/rule_file/check_duplicate_case_file_tests.rs::a_name_not_listed_before_is_new`
- Locate a duplicate at the repeated entry: `src/rule_file/check_duplicate_case_file_tests.rs::a_name_listed_before_is_a_problem_at_the_repeat`
- Ignore dot segments when comparing but report the supplied spelling: `src/rule_file/check_duplicate_case_file_tests.rs::a_name_that_repeats_an_earlier_one_after_a_dot_part_is_a_problem_named_as_written`
- Treat backslashes as separators: `src/rule_file/check_duplicate_case_file_tests.rs::a_name_that_repeats_an_earlier_one_with_backslashes_is_a_problem_named_as_written`
- Ignore empty segments: `src/rule_file/check_duplicate_case_file_tests.rs::a_name_that_repeats_an_earlier_one_with_an_empty_part_is_a_problem_named_as_written`
- Distinguish rooted and relative paths: `src/rule_file/check_duplicate_case_file_tests.rs::a_rooted_name_does_not_repeat_the_same_relative_name`

## check_failing_line

- Accept line one: `src/rule_file/check_failing_line_tests.rs::a_line_of_the_file_is_fine` (`src/lib.rs:1`)
- Accept the last line: `src/rule_file/check_failing_line_tests.rs::a_line_of_the_file_is_fine` (`src/lib.rs:3`)
- Accept the last line without a final newline: `src/rule_file/check_failing_line_tests.rs::a_line_of_the_file_is_fine` (`two.rs:2`)
- Report the line immediately after the file: `src/rule_file/check_failing_line_tests.rs::a_line_past_the_last_line_is_a_problem_at_the_line`
- Do not count a missing final newline as another line: `src/rule_file/check_failing_line_tests.rs::a_file_with_no_final_newline_ends_at_its_last_line`
- Reject even line one in an empty file: `src/rule_file/check_failing_line_tests.rs::every_line_is_past_an_empty_file`
- Skip an unknown path: `src/rule_file/check_failing_line_tests.rs::a_path_that_is_not_among_the_files_gives_nothing_here`

## check_failing_path

- Accept a listed file: `src/rule_file/check_failing_path_tests.rs::a_path_that_is_one_of_the_listed_files_is_fine`
- Report an unlisted path at its value: `src/rule_file/check_failing_path_tests.rs::a_path_that_is_not_listed_is_a_problem_at_it`
- Suppress a second error when no files are listed: `src/rule_file/check_failing_path_tests.rs::no_listed_files_gives_nothing_here`

## read_case_params

- Allow absent parameters: `src/rule_file/read_case_params_tests.rs::a_cases_params_must_be_a_table_with_no_dashed_allow_and_typed_params_of_their_type` (`empty text`)
- Accept typed values alongside other settings: `src/rule_file/read_case_params_tests.rs::a_cases_params_must_be_a_table_with_no_dashed_allow_and_typed_params_of_their_type` (`entity_types = ["Drawer"]`)
- Require a table: `src/rule_file/read_case_params_tests.rs::a_cases_params_must_be_a_table_with_no_dashed_allow_and_typed_params_of_their_type` (`params = "entity_types"`)
- Enforce declared parameter types: `src/rule_file/read_case_params_tests.rs::a_cases_params_must_be_a_table_with_no_dashed_allow_and_typed_params_of_their_type` (`entity_types = "Drawer"`)
- Reject dashed allowances: `src/rule_file/read_case_params_tests.rs::a_cases_params_must_be_a_table_with_no_dashed_allow_and_typed_params_of_their_type` (`allow = ["-W"]`)

## read_case

- Read a hexadecimal, octal or binary line as its number: `src/rule_file/read_case_tests.rs::a_line_in_another_toml_integer_form_is_that_number` (`0x3`, `0o3`, `0b11`)
- Read a line written with underscores as its number: `src/rule_file/read_case_tests.rs::a_line_in_another_toml_integer_form_is_that_number` (`1_0`)
- Return failing files in order and the expected finding: `src/rule_file/read_case_tests.rs::a_failing_case_gives_its_carried_files_in_order_and_its_finding`
- Return passing files without a finding: `src/rule_file/read_case_tests.rs::a_passing_case_gives_the_files_carried_under_passing_and_no_finding`
- Reject a non-table case: `src/rule_file/read_case_tests.rs::a_case_that_is_not_a_table_is_the_wrong_type`
- Locate an unknown failing key: `src/rule_file/read_case_tests.rs::an_unknown_key_in_a_failing_case_is_a_problem_at_it`
- Reject a finding path on a passing case: `src/rule_file/read_case_tests.rs::a_path_in_a_passing_case_is_an_unknown_key` (`path`)
- Require a file list: `src/rule_file/read_case_tests.rs::a_case_with_files_absent_or_empty_lists_no_files_at_the_case` (`passing = {}`)
- Reject an empty file list: `src/rule_file/read_case_tests.rs::a_case_with_files_absent_or_empty_lists_no_files_at_the_case` (`passing = { files = [] }`)
- Report only the type error for scalar files: `src/rule_file/read_case_tests.rs::files_that_is_not_an_array_is_only_the_wrong_type`
- Locate a non-string file item: `src/rule_file/read_case_tests.rs::a_file_entry_that_is_not_a_string_is_the_wrong_type_at_it`
- Report each missing file at its entry: `src/rule_file/read_case_tests.rs::every_file_the_set_does_not_carry_is_a_problem_at_its_entry`
- Keep passing files separate from failing files: `src/rule_file/read_case_tests.rs::a_passing_file_carried_only_under_failing_is_not_carried`
- Report a missing path and line independently: `src/rule_file/read_case_tests.rs::a_failing_case_missing_path_and_line_is_both_problems_at_the_case`
- Require a string path: `src/rule_file/read_case_tests.rs::a_path_that_is_not_a_string_is_the_wrong_type`
- Reject line zero: `src/rule_file/read_case_tests.rs::a_line_that_is_not_a_line_number_is_a_problem_at_it` (`0`)
- Reject a negative line: `src/rule_file/read_case_tests.rs::a_line_that_is_not_a_line_number_is_a_problem_at_it` (`-1`)
- Reject a quoted number: `src/rule_file/read_case_tests.rs::a_line_that_is_not_a_line_number_is_a_problem_at_it` (`"3"`)
- Reject a fractional line: `src/rule_file/read_case_tests.rs::a_line_that_is_not_a_line_number_is_a_problem_at_it` (`1.5`)
- Collect all problems in a case: `src/rule_file/read_case_tests.rs::every_problem_of_a_case_is_reported`
- Report a parent component once at its entry: `src/rule_file/read_case_tests.rs::a_case_file_name_with_a_parent_part_is_one_problem_at_its_entry`
- Report each path escaping its folder: `src/rule_file/read_case_tests.rs::every_case_file_name_outside_the_case_folder_is_its_own_problem`
- Require the finding path to appear in the file list: `src/rule_file/read_case_tests.rs::a_failing_path_that_is_not_one_of_its_files_is_a_problem_at_the_path`
- Do not repeat an error for a listed but missing file: `src/rule_file/read_case_tests.rs::a_failing_path_listed_but_not_carried_is_only_the_not_carried_problem`
- Locate a line past the end of the file: `src/rule_file/read_case_tests.rs::a_failing_line_past_the_end_of_its_file_is_a_problem_at_the_line`
- Report each duplicate but look up only its first occurrence: `src/rule_file/read_case_tests.rs::every_repeated_file_is_a_problem_at_the_repeat_and_only_the_first_is_looked_up`
- Reject a finding line on a passing case: `src/rule_file/read_case_tests.rs::a_path_in_a_passing_case_is_an_unknown_key` (`line`)

## read_set_cases

- Return ids and cases in file order: `src/rule_file/read_set_cases_tests.rs::every_rule_gives_its_id_and_cases_in_file_order`
- Keep passing and failing parameters separate: `src/rule_file/read_set_cases_tests.rs::each_case_gives_the_params_it_carries_and_a_case_without_params_none`
- Give an unconfigured case empty parameters: `src/rule_file/read_set_cases_tests.rs::each_case_gives_the_params_it_carries_and_a_case_without_params_none`
- Omit a rule with invalid failing parameters: `src/rule_file/read_set_cases_tests.rs::a_case_whose_params_have_a_problem_leaves_its_rule_out` (`types = "Drawer"`)
- Omit a rule with invalid passing parameters: `src/rule_file/read_set_cases_tests.rs::a_case_whose_params_have_a_problem_leaves_its_rule_out` (`params = 1`)
- Report both absent cases at the rule header: `src/rule_file/read_set_cases_tests.rs::a_rule_with_no_cases_is_two_problems_at_its_header_and_is_left_out`
- Report a missing failing case alone: `src/rule_file/read_set_cases_tests.rs::a_rule_with_no_failing_case_is_that_problem`
- Report each rule lacking a passing case: `src/rule_file/read_set_cases_tests.rs::every_rule_without_a_case_is_its_own_problem`
- Omit a rule with a faulty case: `src/rule_file/read_set_cases_tests.rs::a_problem_in_a_case_leaves_its_rule_out`
- Skip a non-string id: `src/rule_file/read_set_cases_tests.rs::rules_read_rules_reports_give_nothing_here` (`id = 1`)
- Skip a missing id: `src/rule_file/read_set_cases_tests.rs::rules_read_rules_reports_give_nothing_here` (`[[rule]]\nengine = \"ruff\"`)
- Leave a malformed rule section to rule validation: `src/rule_file/read_set_cases_tests.rs::rules_read_rules_reports_give_nothing_here` (`rule = "tm-a"`)
- Skip non-table rules: `src/rule_file/read_set_cases_tests.rs::rules_read_rules_reports_give_nothing_here` (`rule = [1]`)
- Return no cases without rules: `src/rule_file/read_set_cases_tests.rs::rules_read_rules_reports_give_nothing_here` (`"version = 1\n"`)

## check_set_carried

- Count files named by a case even if the case has another error: `src/rule_file/check_set_carried_tests.rs::a_set_whose_rules_name_every_carried_file_gives_nothing_even_with_a_bad_case`
- Locate unused files at line 1 column 1: `src/rule_file/check_set_carried_tests.rs::every_unnamed_file_is_a_problem_at_1_1_cases_then_yaml_in_the_sets_order`
- List unused cases before unused YAML in set order: `src/rule_file/check_set_carried_tests.rs::every_unnamed_file_is_a_problem_at_1_1_cases_then_yaml_in_the_sets_order`
- Report all carried files when there are no rules: `src/rule_file/check_set_carried_tests.rs::a_set_with_no_rules_names_nothing_it_carries`

## check_set_yaml

- Locate missing YAML at the ast-grep check: `src/rule_file/check_set_yaml_tests.rs::an_ast_grep_rule_naming_a_file_the_set_does_not_carry_is_a_problem_at_its_check`
- Report each missing file separately: `src/rule_file/check_set_yaml_tests.rs::every_missing_file_is_its_own_problem`
- Accept a carried file: `src/rule_file/check_set_yaml_tests.rs::a_carried_file_is_no_problem`
- Report only missing files in a mixed set: `src/rule_file/check_set_yaml_tests.rs::only_the_rule_naming_an_uncarried_file_is_a_problem`
- Clippy needs no YAML: `src/rule_file/check_set_yaml_tests.rs::a_rule_of_another_engine_needs_no_carried_file` (`clippy`)
- Ruff needs no YAML: `src/rule_file/check_set_yaml_tests.rs::a_rule_of_another_engine_needs_no_carried_file` (`ruff`)
- SwiftLint needs no YAML: `src/rule_file/check_set_yaml_tests.rs::a_rule_of_another_engine_needs_no_carried_file` (`swiftlint`)
- Ting needs no YAML: `src/rule_file/check_set_yaml_tests.rs::a_rule_of_another_engine_needs_no_carried_file` (`ting`)
- Skip a non-string engine: `src/rule_file/check_set_yaml_tests.rs::values_of_the_wrong_type_or_an_unknown_engine_give_no_problem_here` (`engine = 1`)
- Skip an unknown engine: `src/rule_file/check_set_yaml_tests.rs::values_of_the_wrong_type_or_an_unknown_engine_give_no_problem_here` (`astgrep`)
- Skip an integer check: `src/rule_file/check_set_yaml_tests.rs::values_of_the_wrong_type_or_an_unknown_engine_give_no_problem_here` (`check = 1`)
- Skip an array check: `src/rule_file/check_set_yaml_tests.rs::values_of_the_wrong_type_or_an_unknown_engine_give_no_problem_here` (`check = ["a.yml"]`)
- Skip a scalar rule section: `src/rule_file/check_set_yaml_tests.rs::values_of_the_wrong_type_or_an_unknown_engine_give_no_problem_here` (`rule = "a.yml"`)
- Skip non-table entries: `src/rule_file/check_set_yaml_tests.rs::values_of_the_wrong_type_or_an_unknown_engine_give_no_problem_here` (`rule = ["a.yml", 1]`)
- Skip a missing check: `src/rule_file/check_set_yaml_tests.rs::values_of_the_wrong_type_or_an_unknown_engine_give_no_problem_here` (`ast-grep without check`)

## load_set

- Load every embedded set without retired ids: `src/rule_file/load_set_tests.rs::every_embedded_set_loads_clean_with_no_retired_ids`
- Preserve rule and retirement order: `src/rule_file/load_set_tests.rs::the_rules_and_retired_ids_come_back_in_file_order`
- Reject an unknown top-level key: `src/rule_file/load_set_tests.rs::an_unknown_top_level_key_is_a_problem`
- Require a version: `src/rule_file/load_set_tests.rs::a_missing_version_is_a_problem`
- Require the reserved prefix on retired ids: `src/rule_file/load_set_tests.rs::a_retired_id_without_the_prefix_is_a_problem_at_it`
- Reject retirement of an active id: `src/rule_file/load_set_tests.rs::a_retired_id_that_is_also_a_rule_is_a_problem_at_it`
- Require an array for retired ids: `src/rule_file/load_set_tests.rs::retired_not_an_array_is_a_problem`
- Require the reserved prefix on rules: `src/rule_file/load_set_tests.rs::a_set_rule_id_without_the_prefix_is_a_problem`
- Sort problems by line and column: `src/rule_file/load_set_tests.rs::problems_come_back_sorted_by_line_and_column`
- Sort missing YAML with other problems: `src/rule_file/load_set_tests.rs::an_ast_grep_rule_whose_yaml_the_set_does_not_carry_is_a_problem_sorted_with_the_others`
- Attach YAML only to ast-grep rules: `src/rule_file/load_set_tests.rs::an_ast_grep_rule_comes_back_with_the_carried_yaml_and_a_clippy_rule_with_none`
- Give each rule its own cases: `src/rule_file/load_set_tests.rs::every_rule_comes_back_with_its_own_cases`
- Sort case problems with the rest: `src/rule_file/load_set_tests.rs::case_problems_come_back_sorted_with_the_others`
- Return one syntax problem at its position: `src/rule_file/load_set_tests.rs::a_syntax_error_is_one_problem_at_its_position`
- Report all unreferenced files first: `src/rule_file/load_set_tests.rs::every_carried_file_no_rule_names_is_a_problem_at_1_1_sorted_first`
- Preserve all ten comments@1 rules from standard@2: `src/rule_file/comments_1_tests.rs::comments_1_holds_only_the_ten_comment_rules_unchanged_from_standard_2`
- Load house@1 fields in order: `src/rule_file/house_1_tests.rs::house_1_rules_come_back_in_set_order_as_written`
- Keep both cases tied to each house@1 id: `src/rule_file/house_1_tests.rs::every_house_1_rule_carries_both_cases_for_itself`
- Attach YAML to exactly the house@1 ast-grep rules: `src/rule_file/house_1_tests.rs::every_house_1_ast_grep_rule_and_only_those_carry_yaml`
- Load house@2 fields in order: `src/rule_file/house_2_tests.rs::house_2_rules_come_back_in_set_order_as_written`
- Keep both cases tied to each house@2 id: `src/rule_file/house_2_tests.rs::every_house_2_rule_carries_both_cases_for_itself`
- Attach YAML to exactly the house@2 ast-grep rules: `src/rule_file/house_2_tests.rs::every_house_2_ast_grep_rule_and_only_those_carry_yaml`
- Load standard@1 fields in order: `src/rule_file/standard_1_tests.rs::standard_1_rules_come_back_in_set_order_as_written`
- Keep both cases tied to each standard@1 id: `src/rule_file/standard_1_tests.rs::every_standard_1_rule_carries_both_cases_for_itself`
- Attach YAML to exactly the standard@1 ast-grep rules: `src/rule_file/standard_1_tests.rs::every_standard_1_ast_grep_rule_and_only_those_carry_yaml`
- Load standard@2 fields in order: `src/rule_file/standard_2_tests.rs::standard_2_rules_come_back_in_set_order_as_written`
- Keep both cases tied to each standard@2 id: `src/rule_file/standard_2_tests.rs::every_standard_2_rule_carries_both_cases_for_itself`
- Attach YAML to exactly the standard@2 ast-grep rules: `src/rule_file/standard_2_tests.rs::every_standard_2_ast_grep_rule_and_only_those_carry_yaml`
- Load standard@3 fields in order: `src/rule_file/standard_3_tests.rs::standard_3_rules_come_back_in_set_order_as_written`
- Keep both cases tied to each standard@3 id: `src/rule_file/standard_3_tests.rs::every_standard_3_rule_carries_both_cases_for_itself`
- Attach YAML to exactly the standard@3 ast-grep rules: `src/rule_file/standard_3_tests.rs::every_standard_3_ast_grep_rule_and_only_those_carry_yaml`
- Pass each standard@3 `tm-change-adds-comment-*` rule's level line on line one: `src/rule_file/standard_3_tests.rs::each_comment_rule_passes_its_level_line_on_line_one`
- Preserve all ten comments@2 rules from standard@3: `src/rule_file/comments_2_tests.rs::comments_2_holds_only_the_ten_comment_rules_unchanged_from_standard_3`
- Load standard@4 fields in order, the ten comment rules at warning: `src/rule_file/standard_4_tests.rs::standard_4_rules_come_back_in_set_order_as_written`
- Keep both cases tied to each standard@4 id: `src/rule_file/standard_4_tests.rs::every_standard_4_rule_carries_both_cases_for_itself`
- Attach YAML to exactly the standard@4 ast-grep rules: `src/rule_file/standard_4_tests.rs::every_standard_4_ast_grep_rule_and_only_those_carry_yaml`
- Give each standard@4 comment rule's ast-grep YAML severity warning: `src/rule_file/standard_4_tests.rs::standard_4_ast_grep_yaml_gives_the_comment_rules_as_warnings`
- Preserve all ten comments@3 rules from standard@4: `src/rule_file/comments_3_tests.rs::comments_3_holds_only_the_ten_comment_rules_unchanged_from_standard_4`
- Load standard@5 fields in order, the ten comment rules at error: `src/rule_file/standard_5_tests.rs::standard_5_rules_come_back_in_set_order_as_written`
- Keep both cases tied to each standard@5 id: `src/rule_file/standard_5_tests.rs::every_standard_5_rule_carries_both_cases_for_itself`
- Attach YAML to exactly the standard@5 ast-grep rules: `src/rule_file/standard_5_tests.rs::every_standard_5_ast_grep_rule_and_only_those_carry_yaml`
- Pass each standard@5 `tm-change-adds-comment-*` rule's level lines: `src/rule_file/standard_5_tests.rs::standard_5_comment_rules_pass_their_level_lines`
- Differ from standard@3 only in tm-change-adds-comment-swift: its YAML regex gains swift-tools-version: and swift-format-ignore, its enforces names both, and it gains the Package.swift passing case: `src/rule_file/standard_5_tests.rs::standard_5_adds_only_the_swift_directives_to_standard_3`
- Load standard@6 fields in order, the ten comment rules at warning: `src/rule_file/standard_6_tests.rs::standard_6_rules_come_back_in_set_order_as_written`
- Keep both cases tied to each standard@6 id: `src/rule_file/standard_6_tests.rs::every_standard_6_rule_carries_both_cases_for_itself`
- Attach YAML to exactly the standard@6 ast-grep rules: `src/rule_file/standard_6_tests.rs::every_standard_6_ast_grep_rule_and_only_those_carry_yaml`
- Give each standard@6 comment rule's ast-grep YAML severity warning: `src/rule_file/standard_6_tests.rs::standard_6_ast_grep_yaml_gives_the_comment_rules_as_warnings`
- Differ from standard@4 only in tm-change-adds-comment-swift: its YAML regex gains swift-tools-version: and swift-format-ignore, its enforces names both, and it gains the Package.swift passing case: `src/rule_file/standard_6_tests.rs::standard_6_adds_only_the_swift_directives_to_standard_4`
- Preserve all ten comments@4 rules from standard@5: `src/rule_file/comments_4_tests.rs::comments_4_holds_only_the_ten_comment_rules_unchanged_from_standard_5`
- Preserve all ten comments@5 rules from standard@6: `src/rule_file/comments_5_tests.rs::comments_5_holds_only_the_ten_comment_rules_unchanged_from_standard_6`
- Read each of standard@5, standard@6, comments@4 and comments@5 alone with no Problem, its comment rules at its severity and the Swift rule allowing both directives: `src/rule_file/integration/swift_directives_rule_file_tests.rs::swift_directives_sets_parse_with_comment_severity_and_both_directives`
- Give the Problem for each of the ten ids when standard@5 or standard@6 is taken with comments@4 or comments@5: `src/rule_file/integration/swift_directives_rule_file_tests.rs::swift_directives_standard_and_comments_pairs_report_each_duplicate`
- Hold the Swift directives on the real ast-grep, with and without a space after `//`, while a plain comment is still found: `tests/swift_directives_cases.rs::swift_directives_cases_match_real_ast_grep`
- Load paths@1's eight rules in order with their paths, excludes, warning severity and failing case: `src/rule_file/paths_1_tests.rs::paths_1_loads_the_eight_rules_in_order_with_their_scopes_and_cases`
- Give every paths@1 ast-grep YAML severity warning: `src/rule_file/paths_1_tests.rs::paths_1_yaml_warns_for_every_language`
- Mark each paths@1 rule only_with_base, reporting only what a change adds: `src/rule_file/paths_1_tests.rs::paths_1_loads_the_eight_rules_in_order_with_their_scopes_and_cases`
- Hold paths@1's cases on the real ast-grep, one hit per failing case at its line and none on the passing files in scope (Swift comment and string interpolation, Python docstring): `tests/paths_1_cases.rs::paths_1_cases_match_real_ast_grep`
- Read paths@1 alone as eight warnings in order with no Problem: `src/rule_file/integration/paths_1_rule_file_tests.rs::paths_1_reads_with_the_eight_warning_rules_in_order`
- Read standard@3 with paths@1 as 71 rules, paths last, with no Problem: `src/rule_file/integration/paths_1_rule_file_tests.rs::standard_3_with_paths_1_reads_with_71_rules`

## Engine::ALL

- List all 31 engines once each in declaration order: `src/types/engine_all_tests.rs::all_contains_each_variant_once_in_declaration_order`

## Engine (serialized form)

- Serialize and read each rule-file name, using `ting` for Tessera: `src/types/engine_tests.rs::each_engine_serializes_to_its_rule_file_name`
- Reject `tessera` during deserialization: `src/types/engine_tests.rs::tessera_is_not_an_engine_name`

## Engine::name

- A constant can use the engine name: `src/types/engine_name_tests.rs::name_is_usable_in_const_context`
- Clippy is written `clippy`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Clippy`)
- SwiftLint is written `swiftlint`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`SwiftLint`)
- Ruff is written `ruff`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Ruff`)
- AstGrep is written `ast-grep`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`AstGrep`)
- Tessera is written `ting`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Tessera`)
- GolangciLint is written `golangci-lint`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`GolangciLint`)
- Pylint is written `pylint`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Pylint`)
- ClangTidy is written `clang-tidy`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`ClangTidy`)
- ShellCheck is written `shellcheck`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`ShellCheck`)
- Git is written `git`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Git`)
- Vulture is written `vulture`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Vulture`)
- Periphery is written `periphery`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Periphery`)
- Gitleaks is written `gitleaks`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Gitleaks`)
- CargoAudit is written `cargo-audit`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`CargoAudit`)
- Eslint is written `eslint`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Eslint`)
- Mypy is written `mypy`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Mypy`)
- Pmd is written `pmd`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Pmd`)
- Detekt is written `detekt`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Detekt`)
- Rubocop is written `rubocop`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Rubocop`)
- Phpstan is written `phpstan`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Phpstan`)
- Dart is written `dart`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Dart`)
- Markdownlint is written `markdownlint`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Markdownlint`)
- Yamllint is written `yamllint`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Yamllint`)
- Actionlint is written `actionlint`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Actionlint`)
- Hadolint is written `hadolint`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Hadolint`)
- Vale is written `vale`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Vale`)
- Stylelint is written `stylelint`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Stylelint`)
- Sqlfluff is written `sqlfluff`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Sqlfluff`)
- CargoMetadata is written `cargo-metadata`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`CargoMetadata`)
- SwiftPackage is written `swift-package`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`SwiftPackage`)
- Ripgrep is written `ripgrep`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Ripgrep`)

## Engine::from_name

- `clippy` selects Clippy: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`clippy`)
- `swiftlint` selects SwiftLint: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`swiftlint`)
- `ruff` selects Ruff: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`ruff`)
- `ast-grep` selects AstGrep: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`ast-grep`)
- `ting` selects Tessera: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`ting`)
- `golangci-lint` selects GolangciLint: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`golangci-lint`)
- `pylint` selects Pylint: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`pylint`)
- `clang-tidy` selects ClangTidy: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`clang-tidy`)
- `shellcheck` selects ShellCheck: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`shellcheck`)
- `git` selects Git: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`git`)
- `vulture` selects Vulture: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`vulture`)
- `periphery` selects Periphery: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`periphery`)
- `gitleaks` selects Gitleaks: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`gitleaks`)
- `cargo-audit` selects CargoAudit: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`cargo-audit`)
- `eslint` selects Eslint: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`eslint`)
- `mypy` selects Mypy: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`mypy`)
- `pmd` selects Pmd: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`pmd`)
- `detekt` selects Detekt: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`detekt`)
- `rubocop` selects Rubocop: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`rubocop`)
- `phpstan` selects Phpstan: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`phpstan`)
- `dart` selects Dart: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`dart`)
- `markdownlint` selects Markdownlint: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`markdownlint`)
- `yamllint` selects Yamllint: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`yamllint`)
- `actionlint` selects Actionlint: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`actionlint`)
- `hadolint` selects Hadolint: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`hadolint`)
- `vale` selects Vale: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`vale`)
- `stylelint` selects Stylelint: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`stylelint`)
- `sqlfluff` selects Sqlfluff: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`sqlfluff`)
- `cargo-metadata` selects CargoMetadata: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`cargo-metadata`)
- `swift-package` selects SwiftPackage: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`swift-package`)
- `ripgrep` selects Ripgrep: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`ripgrep`)
- tessera is an unknown engine name: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`tessera`)
- Reject the empty name: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`""`)
- Reject `Clippy`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`Clippy`)
- Reject `ast_grep`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`ast_grep`)
- Reject `SwiftLint`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`SwiftLint`)
- Reject ` ruff`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (` ruff`)
- Reject `golangci_lint`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`golangci_lint`)
- Reject `golangci`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`golangci`)
- Reject `clang_tidy`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`clang_tidy`)
- Reject `ClangTidy`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`ClangTidy`)
- Reject `ShellCheck`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`ShellCheck`)
- Reject `shell-check`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`shell-check`)
- Reject `PyLint`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`PyLint`)
- Reject `Git`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`Git`)
- Reject `GIT`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`GIT`)
- Reject `git `: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`git `)
- Reject `Vulture`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`Vulture`)
- Reject `Periphery`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`Periphery`)
- Reject `VULTURE`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`VULTURE`)
- Reject `Gitleaks`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`Gitleaks`)
- Reject `cargo_audit`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`cargo_audit`)
- Reject `cargo audit`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`cargo audit`)
- Reject `ESLint`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`ESLint`)
- Reject `markdownlint-cli2`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`markdownlint-cli2`)
- Reject `sql-fluff`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`sql-fluff`)
- Reject `MyPy`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`MyPy`)
- Reject `php-stan`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`php-stan`)
- Reject `Dart`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`Dart`)
- Reject `Ting`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`Ting`)
- Reject `TING`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`TING`)

## HomeSetting::ALL

- List the three home settings in name order, their names sorted: `src/types/home_setting_all_tests.rs::home_setting_all_is_in_name_order`

## HomeSetting::name

- ConfigThroughLink is written `config_through_link`: `src/types/home_setting_name_tests.rs::home_setting_name_gives_each_spelling` (`ConfigThroughLink`)
- InstallRecordThroughLinks is written `install_record_through_links`: `src/types/home_setting_name_tests.rs::home_setting_name_gives_each_spelling` (`InstallRecordThroughLinks`)
- RecordsThroughLinks is written `records_through_links`: `src/types/home_setting_name_tests.rs::home_setting_name_gives_each_spelling` (`RecordsThroughLinks`)

## HomeSetting::from_name

- `config_through_link` selects ConfigThroughLink: `src/types/home_setting_from_name_tests.rs::home_setting_from_name_reads_only_listed_names` (`config_through_link`)
- `install_record_through_links` selects InstallRecordThroughLinks: `src/types/home_setting_from_name_tests.rs::home_setting_from_name_reads_only_listed_names` (`install_record_through_links`)
- `records_through_links` selects RecordsThroughLinks: `src/types/home_setting_from_name_tests.rs::home_setting_from_name_reads_only_listed_names` (`records_through_links`)
- Reject the unknown name `nope`: `src/types/home_setting_from_name_tests.rs::home_setting_from_name_reads_only_listed_names` (`nope`)
- Reject the wrongly cased `Config_Through_Link`: `src/types/home_setting_from_name_tests.rs::home_setting_from_name_reads_only_listed_names` (`Config_Through_Link`)

## RuleSetting::ALL

- List the three rule settings in name order, their names sorted: `src/types/rule_setting_all_tests.rs::rule_setting_all_is_in_name_order`

## RuleSetting::name

- AstGrepRuleHardLinked is written `ast_grep_rule_hard_linked`: `src/types/rule_setting_name_tests.rs::rule_setting_name_gives_each_spelling` (`AstGrepRuleHardLinked`)
- AstGrepRuleOutsideFolder is written `ast_grep_rule_outside_folder`: `src/types/rule_setting_name_tests.rs::rule_setting_name_gives_each_spelling` (`AstGrepRuleOutsideFolder`)
- AstGrepRuleThroughLinks is written `ast_grep_rule_through_links`: `src/types/rule_setting_name_tests.rs::rule_setting_name_gives_each_spelling` (`AstGrepRuleThroughLinks`)

## RuleSetting::from_name

- `ast_grep_rule_hard_linked` selects AstGrepRuleHardLinked: `src/types/rule_setting_from_name_tests.rs::rule_setting_from_name_reads_only_listed_names` (`ast_grep_rule_hard_linked`)
- `ast_grep_rule_outside_folder` selects AstGrepRuleOutsideFolder: `src/types/rule_setting_from_name_tests.rs::rule_setting_from_name_reads_only_listed_names` (`ast_grep_rule_outside_folder`)
- `ast_grep_rule_through_links` selects AstGrepRuleThroughLinks: `src/types/rule_setting_from_name_tests.rs::rule_setting_from_name_reads_only_listed_names` (`ast_grep_rule_through_links`)
- Reject the unknown name `nope`: `src/types/rule_setting_from_name_tests.rs::rule_setting_from_name_reads_only_listed_names` (`nope`)
- Reject the wrongly cased `Ast_Grep_Rule_Hard_Linked`: `src/types/rule_setting_from_name_tests.rs::rule_setting_from_name_reads_only_listed_names` (`Ast_Grep_Rule_Hard_Linked`)

## Kind (serialized form)

- Serialize quality as `kind = "quality"`: `src/types/kind_tests.rs::quality_serializes_as_quality`
- Serialize security as `kind = "security"`: `src/types/kind_tests.rs::security_serializes_as_security`
- Read both `quality` and `security`: `src/types/kind_tests.rs::both_names_read_back`
- Reject the capitalized spelling `Security`: `src/types/kind_tests.rs::another_name_does_not_read`

## Kind::from_name

- quality selects Quality: `src/types/kind_from_name_tests.rs::quality`
- security selects Security: `src/types/kind_from_name_tests.rs::security`
- Reject `rule`: `src/types/kind_from_name_tests.rs::unknown_names_are_none` (`rule`)
- Reject the empty name: `src/types/kind_from_name_tests.rs::unknown_names_are_none` (`""`)
- Reject `Security`: `src/types/kind_from_name_tests.rs::unknown_names_are_none` (`Security`)
- Reject `QUALITY`: `src/types/kind_from_name_tests.rs::unknown_names_are_none` (`QUALITY`)
- Reject `sec`: `src/types/kind_from_name_tests.rs::unknown_names_are_none` (`sec`)
- Reject `style`: `src/types/kind_from_name_tests.rs::unknown_names_are_none` (`style`)

## Severity (serialized form)

- Write and read `error`, `warning` and `watch` in TOML: `src/types/severity_tests.rs::each_variant_round_trips_through_its_rule_file_name`

## Severity::name

- Error is written error: `src/types/severity_name_tests.rs::each_severity_has_its_rule_file_name` (`Error`)
- Warning is written warning: `src/types/severity_name_tests.rs::each_severity_has_its_rule_file_name` (`Warning`)
- Watch is written watch: `src/types/severity_name_tests.rs::each_severity_has_its_rule_file_name` (`Watch`)

## Severity::from_name

- error selects Error: `src/types/severity_from_name_tests.rs::each_rule_file_name_is_its_severity` (`error`)
- warning selects Warning: `src/types/severity_from_name_tests.rs::each_rule_file_name_is_its_severity` (`warning`)
- watch selects Watch: `src/types/severity_from_name_tests.rs::each_rule_file_name_is_its_severity` (`watch`)
- Reject `info`: `src/types/severity_from_name_tests.rs::unknown_names_are_none` (`info`)
- Reject the empty name: `src/types/severity_from_name_tests.rs::unknown_names_are_none` (`""`)
- Reject `Error`: `src/types/severity_from_name_tests.rs::unknown_names_are_none` (`Error`)
- Reject `WARNING`: `src/types/severity_from_name_tests.rs::unknown_names_are_none` (`WARNING`)
- Reject `warn`: `src/types/severity_from_name_tests.rs::unknown_names_are_none` (`warn`)
- Reject `Watch`: `src/types/severity_from_name_tests.rs::unknown_names_are_none` (`Watch`)
- Reject `watching`: `src/types/severity_from_name_tests.rs::unknown_names_are_none` (`watching`)

## RelPath (serialized form)

- Serialize a path as plain text, such as `path = "src/a.rs"`: `src/types/rel_path_tests.rs::serializes_as_plain_text`

## RelPath::new

- Convert backslashes to slashes: `src/types/rel_path_new_tests.rs::backslashes_and_leading_dot_slash_are_normalised`
- Remove a leading dot and slash after conversion: `src/types/rel_path_new_tests.rs::backslashes_and_leading_dot_slash_are_normalised`
- Strip repeated leading dot and slash pairs: `src/types/rel_path_new_tests.rs::every_leading_dot_slash_is_removed`
- Keep a clean path: `src/types/rel_path_new_tests.rs::a_clean_path_is_unchanged`
- Keep internal dot segments: `src/types/rel_path_new_tests.rs::inner_dot_segments_and_dotfiles_are_kept`
- Keep a leading dot in a file or directory name: `src/types/rel_path_new_tests.rs::inner_dot_segments_and_dotfiles_are_kept`
- Normalized paths compare equal: `src/types/rel_path_new_tests.rs::both_spellings_compare_equal`
- An empty path stays empty: `src/types/rel_path_new_tests.rs::a_clean_path_is_unchanged` (`empty path`)
- A lone `./` becomes empty: `src/types/rel_path_new_tests.rs::every_leading_dot_slash_is_removed` (`lone dot slash`)

## RelPath::from_path

- Give the path's text as `RelPath::new` would, keeping a plain path and turning a '\'-separated path '/'-separated on every OS: `src/types/rel_path_from_path_tests.rs::from_path_normalises_path_text`
- On unix, put U+FFFD in place of a byte that is not UTF-8, equal to `RelPath::new` of the path's lossy text: `src/types/rel_path_from_path_tests.rs::from_path_replaces_invalid_utf8`

## RelPath::as_str

- Return the stored path text: `src/types/rel_path_as_str_tests.rs::returns_the_path_text`

## Finding (serialized form)

- Write TOML fields in order: `rule`, `engine`, `kind`, `severity`, `owner`, `path`, `line`, `col`, `what`, `fix`: `src/types/finding_tests.rs::serializes_every_field_by_name`
- Omit an absent owner between severity and path: `src/types/finding_tests.rs::owner_is_left_out_when_none`
- Omit an absent column while retaining the line: `src/types/finding_tests.rs::col_is_left_out_when_none`
- Write a TOML line only when present and read both forms back unchanged: `src/types/finding_tests.rs::optional_line_round_trips_through_toml`
- Read missing owner and column as absent: `src/types/finding_tests.rs::reads_back_without_owner_or_col`
- Preserve the security owner for `ting`: `src/types/finding_tests.rs::reads_back_a_security_finding_with_its_owner`
- Write `library` and `sample` as JSON strings, or null when absent, and leave them out of TOML when absent, reading TOML back unchanged: `src/types/finding_tests.rs::library_and_sample_in_json_and_toml`

## Finding::new

- A number becomes a present line: `src/types/finding_new_tests.rs::line_is_stored_as_given` (`number`)
- Keep an optional line number: `src/types/finding_new_tests.rs::line_is_stored_as_given` (`some`)
- Keep an absent line: `src/types/finding_new_tests.rs::line_is_stored_as_given` (`none`)
- Keep the rule, engine, kind, severity, path, message and fix: `src/types/finding_new_tests.rs::every_field_lands_where_it_should_with_owner_none`
- Start without an owner: `src/types/finding_new_tests.rs::every_field_lands_where_it_should_with_owner_none`
- Keep a supplied column: `src/types/finding_new_tests.rs::col_passes_through`
- Keep an absent column: `src/types/finding_new_tests.rs::col_passes_through`

## Finding::line

- Return the stored line: `src/types/finding_line_tests.rs::line_reads_back_as_stored` (`Some(7)`)
- Keep the first line: `src/types/finding_line_tests.rs::line_reads_back_as_stored` (`Some(1)`)
- Keep zero: `src/types/finding_line_tests.rs::line_reads_back_as_stored` (`Some(0)`)
- Return None for an absent line: `src/types/finding_line_tests.rs::line_reads_back_as_stored` (`None`)

## to_json (test-only)

- A struct is an object of its fields in declaration order: `src/types/finding_tests.rs::library_and_sample_in_json_and_toml`
- `None` is `null`: `src/types/finding_tests.rs::library_and_sample_in_json_and_toml`
- A `u32` is a number: `src/types/finding_tests.rs::library_and_sample_in_json_and_toml`
- A unit variant is its name as a string: `src/types/finding_tests.rs::library_and_sample_in_json_and_toml`
- A `"` in a string is written with a backslash: `src/types/test_json_tests.rs::a_string_escapes_quote_backslash_and_control_characters`
- A `\` in a string is written as `\\`: `src/types/test_json_tests.rs::a_string_escapes_quote_backslash_and_control_characters`
- A newline, carriage return and tab in a string are written as `\n`, `\r` and `\t`: `src/types/test_json_tests.rs::a_string_escapes_quote_backslash_and_control_characters`
- Any other character below U+0020 in a string is written as `\u00XX` in lowercase hex: `src/types/test_json_tests.rs::a_string_escapes_quote_backslash_and_control_characters`

## ONLY_WITH_BASE_WHY

- Report `reports only what a change adds; run with --base`: `src/types/only_with_base_why_tests.rs::the_why_names_what_the_rule_reports_and_the_base_flag`

## NO_FILE_UNDER_PATHS_WHY

- Report `no file of the rule under the paths given`: `src/types/no_file_under_paths_why_tests.rs::the_why_says_no_file_of_the_rule_lies_under_the_paths`

## SETUP_VS_TESTS

- The value is `setup-vs-tests`: `src/types/setup_vs_tests_tests.rs::the_count_param_value_turns_on_setup_vs_tests_mode`

## Date::new

- Accept February 29 in a leap year: `src/scope/date_new_tests.rs::february_29_exists_only_in_a_leap_year`
- Reject February 29 in a common year: `src/scope/date_new_tests.rs::february_29_exists_only_in_a_leap_year`
- Accept February 29 in 2000: `src/scope/date_new_tests.rs::a_century_is_a_leap_year_only_when_divisible_by_400`
- Reject February 29 in 1900: `src/scope/date_new_tests.rs::a_century_is_a_leap_year_only_when_divisible_by_400`
- Reject February 30: `src/scope/date_new_tests.rs::a_day_past_the_months_length_is_refused`
- Accept April 30: `src/scope/date_new_tests.rs::a_day_past_the_months_length_is_refused`
- Reject April 31: `src/scope/date_new_tests.rs::a_day_past_the_months_length_is_refused`
- Reject month zero: `src/scope/date_new_tests.rs::month_and_day_out_of_range_are_refused`
- Reject month 13: `src/scope/date_new_tests.rs::month_and_day_out_of_range_are_refused`
- Reject day zero: `src/scope/date_new_tests.rs::month_and_day_out_of_range_are_refused`
- Reject year zero: `src/scope/date_new_tests.rs::year_out_of_range_is_refused`
- Reject year 10000: `src/scope/date_new_tests.rs::year_out_of_range_is_refused`
- Accept 9999-12-31: `src/scope/date_new_tests.rs::the_last_day_of_year_9999_exists`
- Keep the supplied calendar fields: `src/scope/date_new_tests.rs::the_fields_come_out_as_given`
- Reject day 32 in a 31-day month: `src/scope/date_new_tests.rs::a_day_past_the_months_length_is_refused` (`2026-01-32`)
- Accept 0001-01-01: `src/scope/date_unix_secs_tests.rs::unix_secs` (`first date`)

## Display for Date

- Write YYYY-MM-DD: `src/scope/date_display_tests.rs::a_date_is_written_yyyy_mm_dd_zero_padded_and_parses_back` (`2026-12-31`)
- Zero pad the year: `src/scope/date_display_tests.rs::a_date_is_written_yyyy_mm_dd_zero_padded_and_parses_back` (`0001-02-03`)
- Write a leap day: `src/scope/date_display_tests.rs::a_date_is_written_yyyy_mm_dd_zero_padded_and_parses_back` (`2024-02-29`)

## Date::parse

- Read a real day in YYYY-MM-DD form: `src/scope/date_parse_tests.rs::a_well_formed_real_day_parses_to_that_day`
- Reject an impossible day: `src/scope/date_parse_tests.rs::an_impossible_day_is_refused`
- Reject a short month: `src/scope/date_parse_tests.rs::a_short_field_is_refused`
- Reject a short year: `src/scope/date_parse_tests.rs::a_short_field_is_refused`
- Reject slash separators: `src/scope/date_parse_tests.rs::another_separator_is_refused`
- Reject leading text: `src/scope/date_parse_tests.rs::anything_before_or_after_is_refused`
- Reject trailing spaces: `src/scope/date_parse_tests.rs::anything_before_or_after_is_refused`
- Reject a time suffix: `src/scope/date_parse_tests.rs::anything_before_or_after_is_refused`
- Reject empty text: `src/scope/date_parse_tests.rs::empty_text_is_refused`
- Reject non-ASCII digits: `src/scope/date_parse_tests.rs::non_ascii_digits_are_refused`
- Reject punctuation in a number: `src/scope/date_parse_tests.rs::an_ascii_non_digit_in_a_field_is_refused`
- Reject a signed year: `src/scope/date_parse_tests.rs::a_sign_in_place_of_a_digit_is_refused`
- Reject a short day: `src/scope/date_parse_tests.rs::a_short_field_is_refused` (`2026-12-1`)
- Reject year 0000: `src/scope/date_parse_tests.rs::an_impossible_day_is_refused` (`year zero`)

## Date::from_unix_secs

- Second 0 gives 1970-01-01: `src/scope/date_from_unix_secs_tests.rs::from_unix_secs` (`epoch`)
- 86399 still gives January 1: `src/scope/date_from_unix_secs_tests.rs::from_unix_secs` (`last second of day`)
- 86400 gives January 2: `src/scope/date_from_unix_secs_tests.rs::from_unix_secs` (`next midnight`)
- 951782400 gives 2000-02-29: `src/scope/date_from_unix_secs_tests.rs::from_unix_secs` (`leap century`)
- 1700000000 gives 2023-11-14: `src/scope/date_from_unix_secs_tests.rs::from_unix_secs` (`within day`)
- 253402300799 gives 9999-12-31: `src/scope/date_from_unix_secs_tests.rs::from_unix_secs` (`last second held`)
- 253402300800 stays at 9999-12-31: `src/scope/date_from_unix_secs_tests.rs::from_unix_secs` (`first clamped second`)
- u64::MAX stays at 9999-12-31: `src/scope/date_from_unix_secs_tests.rs::from_unix_secs` (`maximum input`)
- Converting back with unix_secs gives midnight of the same day: `src/scope/date_from_unix_secs_tests.rs::from_unix_secs` (`midnight for {s}`)

## Date::unix_secs

- 1970-01-01 gives 0: `src/scope/date_unix_secs_tests.rs::unix_secs` (`epoch`)
- 1969-12-31 gives None: `src/scope/date_unix_secs_tests.rs::unix_secs` (`before epoch`)
- 0001-01-01 gives None: `src/scope/date_unix_secs_tests.rs::unix_secs` (`first date`)
- 2000-02-29 gives 951782400: `src/scope/date_unix_secs_tests.rs::unix_secs` (`leap century`)
- 2100-03-01 gives 4107542400: `src/scope/date_unix_secs_tests.rs::unix_secs` (`common century`)
- 9999-12-31 gives 253402214400: `src/scope/date_unix_secs_tests.rs::unix_secs` (`last date`)
- Converting back with from_unix_secs restores the date: `src/scope/date_unix_secs_tests.rs::unix_secs` (`round trip {date}`)

## Date::year

- Return the supplied year on a leap day: `src/scope/date_year_tests.rs::year` (`leap day`)
- Return 1 for the year of the first date: `src/scope/date_year_tests.rs::year` (`first date`)

## Date::month

- Return the supplied month on a leap day: `src/scope/date_month_tests.rs::month` (`leap day`)
- Return 1 for the month of the first date: `src/scope/date_month_tests.rs::month` (`first date`)

## Date::day

- Return the supplied day on a leap day: `src/scope/date_day_tests.rs::day` (`leap day`)
- Return 1 for the day of the first date: `src/scope/date_day_tests.rs::day` (`first date`)

## Exception::new

- Keep the rule, reason and approval: `src/scope/exception_new_tests.rs::the_fields_come_out_as_given_with_no_what_and_no_expires`
- Normalize the path: `src/scope/exception_new_tests.rs::the_fields_come_out_as_given_with_no_what_and_no_expires`
- Start without a message filter: `src/scope/exception_new_tests.rs::the_fields_come_out_as_given_with_no_what_and_no_expires`
- Start without an expiry: `src/scope/exception_new_tests.rs::the_fields_come_out_as_given_with_no_what_and_no_expires`

## Scope::build

- Compile valid path, exclusion and kit globs: `src/scope/scope_build_tests.rs::good_globs_build`
- Accept no globs: `src/scope/scope_build_tests.rs::no_globs_at_all_build`
- Name the invalid path glob: `src/scope/scope_build_tests.rs::bad_glob_in_paths_is_an_error_naming_it`
- Name the invalid exclusion glob: `src/scope/scope_build_tests.rs::bad_glob_in_exclude_is_an_error_naming_it`
- Name the invalid kit glob: `src/scope/scope_build_tests.rs::bad_glob_in_kit_paths_is_an_error_naming_it`
- Accept a supplied but empty kit list: `src/scope/scope_build_tests.rs::no_globs_at_all_build` (`empty kits`)

## Scope::matches

- A double star matches at the root: `src/scope/scope_matches_tests.rs::double_star_matches_root_and_nested_files`
- A double star matches nested files: `src/scope/scope_matches_tests.rs::double_star_matches_root_and_nested_files`
- Reject a nonmatching extension: `src/scope/scope_matches_tests.rs::double_star_matches_root_and_nested_files`
- A single star matches one component: `src/scope/scope_matches_tests.rs::single_star_does_not_cross_a_separator`
- A single star cannot cross a slash: `src/scope/scope_matches_tests.rs::single_star_does_not_cross_a_separator`
- Exclusions win over includes: `src/scope/scope_matches_tests.rs::exclude_beats_include`
- Allow either named kit: `src/scope/scope_matches_tests.rs::kits_limit_the_paths`
- Reject paths outside all named kits: `src/scope/scope_matches_tests.rs::kits_limit_the_paths`
- Without paths the kits alone limit the match: `src/scope/scope_matches_tests.rs::kits_alone_are_the_scope_when_paths_are_empty`
- Without paths or kits include every file: `src/scope/scope_matches_tests.rs::empty_paths_cover_every_file`
- Apply exclusions even without paths: `src/scope/scope_matches_tests.rs::exclude_applies_when_paths_are_empty`
- Ignore a leading `./`: `src/scope/scope_matches_tests.rs::leading_dot_slash_in_the_file_is_ignored`
- Match paths with their case as written: `src/scope/scope_matches_tests.rs::matching_keeps_case`
- A supplied empty kit list matches nothing: `src/scope/scope_matches_tests.rs::kits_alone_are_the_scope_when_paths_are_empty` (`empty kits`)
- Exclusions and kits limit the paths together: `src/scope/scope_matches_tests.rs::exclude_and_kits_limit_the_paths_together`

## Scope::excludes_every_path

- `**` excludes every path: `src/scope/scope_excludes_every_path_tests.rs::excludes_every_path_cases` (`["**"]`)
- `**/**` excludes every path: `src/scope/scope_excludes_every_path_tests.rs::excludes_every_path_cases` (`["**/**"]`)
- `**/*` excludes every path: `src/scope/scope_excludes_every_path_tests.rs::excludes_every_path_cases` (`["**/*"]`)
- `**` among other globs excludes every path: `src/scope/scope_excludes_every_path_tests.rs::excludes_every_path_cases` (`["src/**", "**", "*.rs"]`)
- `**/**` among other globs excludes every path: `src/scope/scope_excludes_every_path_tests.rs::excludes_every_path_cases` (`["src/**", "**/**", "*.rs"]`)
- `**/*` among other globs excludes every path: `src/scope/scope_excludes_every_path_tests.rs::excludes_every_path_cases` (`["src/**", "**/*", "*.rs"]`)
- `*` does not exclude every path: `src/scope/scope_excludes_every_path_tests.rs::excludes_every_path_cases` (`["*"]`)
- `**/*.rs` does not exclude every path: `src/scope/scope_excludes_every_path_tests.rs::excludes_every_path_cases` (`["**/*.rs"]`)
- `src/**` does not exclude every path: `src/scope/scope_excludes_every_path_tests.rs::excludes_every_path_cases` (`["src/**"]`)
- An empty glob does not exclude every path: `src/scope/scope_excludes_every_path_tests.rs::excludes_every_path_cases` (`[""]`)
- Empty paths and no exclusions exclude nothing: `src/scope/scope_excludes_every_path_tests.rs::excludes_every_path_cases` (`[]`)
- An outside kit at `**` excludes every path: `src/scope/scope_excludes_every_path_tests.rs::an_outside_kit_path_counts_as_an_exclude` (`**`)
- An outside kit at `src/**` does not exclude every path: `src/scope/scope_excludes_every_path_tests.rs::an_outside_kit_path_counts_as_an_exclude` (`src/**`)
- The scope from `Rule::new` excludes nothing: `src/scope/scope_excludes_every_path_tests.rs::rule_new_scope_excludes_nothing`

## one_glob

- Name a bad glob in its error: `src/scope/one_glob_tests.rs::one_glob_names_bad_globs`
- Build a good glob with `*` kept inside one path component: `src/scope/one_glob_tests.rs::a_good_glob_builds_with_star_kept_inside_one_component`

## glob_capture

- Capture `foo` after a brace alternative: `src/scope/glob_capture_tests.rs::captures_one_name_in_scope_globs` (`{src,lib}/<name>.py`, `lib/foo.py`)
- Capture `main` when the directory matches the character class: `src/scope/glob_capture_tests.rs::captures_one_name_in_scope_globs` (`[st]rc/<name>.rs`, `src/main.rs`)
- Reject a directory outside the character class: `src/scope/glob_capture_tests.rs::captures_one_name_in_scope_globs` (`[st]rc/<name>.rs`, `xrc/main.rs`)
- A leading `**` reaches nested files: `src/scope/glob_capture_tests.rs::captures_one_name_in_scope_globs` (`**/<name>.rs`, `a/b/c.rs`)
- A leading `**` also matches a root file: `src/scope/glob_capture_tests.rs::captures_one_name_in_scope_globs` (`**/<name>.rs`, `c.rs`)
- A `**` below a fixed directory spans multiple levels: `src/scope/glob_capture_tests.rs::captures_one_name_in_scope_globs` (`src/**/<name>.rs`, `src/a/b/c.rs`)
- Capture a whole path component before `**`: `src/scope/glob_capture_tests.rs::captures_one_name_in_scope_globs` (`<name>/**`, `pkg/a/b.rs`)
- Capture `foo` between a fixed prefix and suffix: `src/scope/glob_capture_tests.rs::captures_one_name_in_scope_globs` (`test_<name>.rs`, `test_foo.rs`)
- After a star capture only the final `b` before the suffix: `src/scope/glob_capture_tests.rs::captures_one_name_in_scope_globs` (`test_*<name>.py`, `test_a_b.py`)
- Before a star capture all of `ab` up to the suffix: `src/scope/glob_capture_tests.rs::captures_one_name_in_scope_globs` (`<name>*.py`, `ab.py`)
- Before a trailing star capture the whole name: `src/scope/glob_capture_tests.rs::captures_one_name_in_scope_globs` (`<name>*`, `abc`)
- A capture cannot cross `/`: `src/scope/glob_capture_tests.rs::captures_one_name_in_scope_globs` (`src/<name>.rs`, `src/a/b.rs`)
- An empty capture gives `None`: `src/scope/glob_capture_tests.rs::captures_one_name_in_scope_globs` (`test_<name>.rs`, `test_.rs`)
- Reject a different directory: `src/scope/glob_capture_tests.rs::captures_one_name_in_scope_globs` (`src/<name>.rs`, `lib/a.rs`)
- Reject a different suffix: `src/scope/glob_capture_tests.rs::captures_one_name_in_scope_globs` (`test_<name>.rs`, `test_foo_rs`)
- A glob without a placeholder gives `None`: `src/scope/glob_capture_tests.rs::captures_one_name_in_scope_globs` (`src/*.rs`, `src/a.rs`)
- Two placeholders give `None`: `src/scope/glob_capture_tests.rs::captures_one_name_in_scope_globs` (`<name>/<name>.rs`, `a/b.rs`)
- A placeholder inside a character class gives `None`: `src/scope/glob_capture_tests.rs::captures_one_name_in_scope_globs` (`src/[<name>].rs`, `src/?.rs`)
- An escaped placeholder gives `None`: `src/scope/glob_capture_tests.rs::captures_one_name_in_scope_globs` (`src/\<name>.rs`, `src/?x.rs`)
- Capture the non-ASCII name `héllo` intact: `src/scope/glob_capture_tests.rs::captures_one_name_in_scope_globs` (`src/<name>.rs`, `src/héllo.rs`)
- After a star capture the last complete character `語`: `src/scope/glob_capture_tests.rs::captures_one_name_in_scope_globs` (`*<name>`, `日本語`)
- An unbalanced brace gives `None`: `src/scope/glob_capture_tests.rs::captures_one_name_in_scope_globs` (`src/{a/<name>.rs`, `src/a/b.rs`)
- A path with a NUL gives `None`: `src/scope/glob_capture_tests.rs::captures_one_name_in_scope_globs` (`src/<name>.rs`, `src/a\0.rs`)

## Rule::new

- Keep the id, engine and check: `src/scope/rule_new_tests.rs::the_given_fields_come_out_as_given`
- Default to quality: `src/scope/rule_new_tests.rs::the_rest_take_the_rule_files_defaults`
- Default to error severity: `src/scope/rule_new_tests.rs::the_rest_take_the_rule_files_defaults`
- Start without configuration: `src/scope/rule_new_tests.rs::the_rest_take_the_rule_files_defaults`
- Start with empty path and kit filters: `src/scope/rule_new_tests.rs::the_rest_take_the_rule_files_defaults`
- Start with empty fix and parameters: `src/scope/rule_new_tests.rs::the_rest_take_the_rule_files_defaults`
- Start without baseline metadata: `src/scope/rule_new_tests.rs::the_baseline_fields_take_their_empty_values`
- Do not require a base: `src/scope/rule_new_tests.rs::the_baseline_fields_take_their_empty_values`
- Start without required parameters or a reason to set the rule aside: `src/scope/rule_new_tests.rs::the_baseline_fields_take_their_empty_values`
- Start without YAML or cases: `src/scope/rule_new_tests.rs::the_baseline_fields_take_their_empty_values`
- Start with empty case parameters: `src/scope/rule_new_tests.rs::the_baseline_fields_take_their_empty_values`
- Apply at the root: `src/scope/rule_new_tests.rs::the_rule_applies_to_any_path` (`a.rs`)
- Apply in a subfolder: `src/scope/rule_new_tests.rs::the_rule_applies_to_any_path` (`src/lib.rs`)
- Apply at any depth: `src/scope/rule_new_tests.rs::the_rule_applies_to_any_path` (`crates/core/tests/x/y.txt`)
- Apply in hidden folders: `src/scope/rule_new_tests.rs::the_rule_applies_to_any_path` (`.github/workflows/ci.yml`)
- Start at position zero: `src/scope/rule_new_tests.rs::the_position_is_zero`

## Rule::applies

- Answer as its scope does: `src/scope/rule_applies_tests.rs::applies_answers_as_its_scope_does`

## Rule::cases

- Return the exact embedded cases: `src/scope/rule_cases_tests.rs::a_rule_carrying_cases_gives_those_exact_cases`
- A newly built rule has no cases: `src/scope/rule_cases_tests.rs::a_rule_built_by_new_gives_none`

## Rule::embedded_yaml

- Return the exact embedded YAML: `src/scope/rule_embedded_yaml_tests.rs::a_rule_carrying_yaml_gives_that_exact_text`
- Return None when absent: `src/scope/rule_embedded_yaml_tests.rs::a_rule_carrying_none_gives_none`

## Rule::ruff_ignore

- Missing ignore gives an empty list: `src/scope/rule_ruff_ignore_tests.rs::ruff_ignore_returns_string_items_in_order` (`absent`)
- Keep selectors in order: `src/scope/rule_ruff_ignore_tests.rs::ruff_ignore_returns_string_items_in_order` (`strings`)
- Skip non-string entries: `src/scope/rule_ruff_ignore_tests.rs::ruff_ignore_returns_string_items_in_order` (`mixed`)
- A scalar gives an empty list: `src/scope/rule_ruff_ignore_tests.rs::ruff_ignore_returns_string_items_in_order` (`not an array`)

## Rule::ruff_per_file_ignores

- Missing settings give an empty map: `src/scope/rule_ruff_per_file_ignores_tests.rs::ruff_per_file_ignores_returns_globs_with_string_items` (`absent`)
- A scalar gives an empty map: `src/scope/rule_ruff_per_file_ignores_tests.rs::ruff_per_file_ignores_returns_globs_with_string_items` (`not a table`)
- Keep selectors in order for each glob: `src/scope/rule_ruff_per_file_ignores_tests.rs::ruff_per_file_ignores_returns_globs_with_string_items` (`valid`)
- Skip non-string selectors: `src/scope/rule_ruff_per_file_ignores_tests.rs::ruff_per_file_ignores_returns_globs_with_string_items` (`mixed`)
- Skip globs without a list: `src/scope/rule_ruff_per_file_ignores_tests.rs::ruff_per_file_ignores_returns_globs_with_string_items` (`mixed`)
- Keep a glob with an empty selector list: `src/scope/rule_ruff_per_file_ignores_tests.rs::ruff_per_file_ignores_returns_globs_with_string_items` (`empty selectors`)

## Kit::holds

- Accept a file under any listed path: `src/rule_file/kit_holds_tests.rs::a_file_under_one_of_its_paths_is_held`
- Reject a file outside every path: `src/rule_file/kit_holds_tests.rs::a_file_under_none_of_its_paths_is_not_held`
- A kit without paths holds nothing: `src/rule_file/kit_holds_tests.rs::a_kit_with_no_paths_holds_nothing`

## ApprovalsBy::name

- Author is written author: `src/rule_file/approvals_by_name_tests.rs::each_way_is_named_as_the_rule_file_writes_it` (`Author`)
- Signature is written signature: `src/rule_file/approvals_by_name_tests.rs::each_way_is_named_as_the_rule_file_writes_it` (`Signature`)

## approver_email

- Extract the bracketed address: `src/rule_file/approver_email_tests.rs::the_approver_email_of_each_approved_text` (`Ana Lima <ana@example.com>`)
- Accept a bare address: `src/rule_file/approver_email_tests.rs::the_approver_email_of_each_approved_text` (`ana@example.com`)
- Read a bare address with a stray closing bracket as written: `src/rule_file/approver_email_tests.rs::the_approver_email_of_each_approved_text` (`ana@example.com>`)
- Reject a name alone: `src/rule_file/approver_email_tests.rs::the_approver_email_of_each_approved_text` (`Ana Lima`)
- Use the last opening bracket: `src/rule_file/approver_email_tests.rs::the_approver_email_of_each_approved_text` (`Ana <a> Lima <ana@example.com>`)
- Reject a missing closing bracket: `src/rule_file/approver_email_tests.rs::the_approver_email_of_each_approved_text` (`Ana <ana@example.com`)
- Reject empty brackets: `src/rule_file/approver_email_tests.rs::the_approver_email_of_each_approved_text` (`Ana <>`)
- Reject multiple at signs: `src/rule_file/approver_email_tests.rs::the_approver_email_of_each_approved_text` (`a@b@c`)
- Reject whitespace in a bare address: `src/rule_file/approver_email_tests.rs::the_approver_email_of_each_approved_text` (`ana @example.com`)
- Reject empty text: `src/rule_file/approver_email_tests.rs::the_approver_email_of_each_approved_text` (`""`)
- Reject whitespace inside brackets: `src/rule_file/approver_email_tests.rs::the_approver_email_of_each_approved_text` (`Ana <ana lima@x.com>`)
- Reject an empty local part: `src/rule_file/approver_email_tests.rs::the_approver_email_of_each_approved_text` (`@example.com`)
- Reject an empty domain: `src/rule_file/approver_email_tests.rs::the_approver_email_of_each_approved_text` (`ana@`)
- Ignore text after the closing bracket: `src/rule_file/approver_email_tests.rs::the_approver_email_of_each_approved_text` (`Ana <ana@example.com> extra`)

## missing_param_names

- No requirements give no missing names: `src/rule_file/missing_param_names_tests.rs::names_the_required_params_not_given_in_required_order` (`no required params, given None`)
- Ignore extra names when all requirements are met: `src/rule_file/missing_param_names_tests.rs::names_the_required_params_not_given_in_required_order` (`every required given`)
- Name a single missing parameter: `src/rule_file/missing_param_names_tests.rs::names_the_required_params_not_given_in_required_order` (`one missing`)
- Keep declaration order: `src/rule_file/missing_param_names_tests.rs::names_the_required_params_not_given_in_required_order` (`several missing in declared order`)
- No table leaves every name missing: `src/rule_file/missing_param_names_tests.rs::names_the_required_params_not_given_in_required_order` (`given None names every required`)
- An empty table leaves every name missing: `src/rule_file/missing_param_names_tests.rs::names_the_required_params_not_given_in_required_order` (`given an empty table names every required`)
- Omit supplied names: `src/rule_file/missing_param_names_tests.rs::names_the_required_params_not_given_in_required_order` (`given a table holding a`)
- A rule default does not count as supplied: `src/rule_file/missing_param_names_tests.rs::names_the_required_params_not_given_in_required_order` (`a default in params with given None is still named`)

## baseline_sets

- List the 14 built-in names with versions in held order: `src/rule_file/baseline_sets_tests.rs::baseline_sets_lists_each_set_in_held_order_with_its_ready_mark` (`built into cctao`)
- Mark all 14 ready: `src/rule_file/baseline_sets_tests.rs::baseline_sets_lists_each_set_in_held_order_with_its_ready_mark` (`built into cctao`)
- Keep the ready flag of each set even when false: `src/rule_file/baseline_sets_tests.rs::baseline_sets_lists_each_set_in_held_order_with_its_ready_mark` (`fixture`)

## baseline_rules

- Load an unready set in order: `src/rule_file/integration/baseline_rules_tests.rs::a_set_not_ready_loads_its_rules_in_order`
- Keep case parameters separate for passing and failing examples: `src/rule_file/integration/baseline_rules_tests.rs::a_set_not_ready_loads_its_rules_in_order`
- Load house@1 in order: `src/rule_file/integration/baseline_rules_tests.rs::house_1_loads_every_rule_in_set_order`
- Keep YAML and cases: `src/rule_file/integration/baseline_rules_tests.rs::house_1_loads_every_rule_in_set_order`
- Keep rules with missing parameters in position: `src/rule_file/integration/baseline_rules_tests.rs::house_1_loads_every_rule_in_set_order`
- Load all 39 house@2 rules in order: `src/rule_file/integration/baseline_rules_tests.rs::house_2_loads_every_rule_in_set_order`
- Load all 63 standard@2 rules in order: `src/rule_file/integration/baseline_rules_tests.rs::standard_2_loads_every_rule_in_set_order`
- Report an unknown set with its position and available alternatives: `src/rule_file/integration/baseline_rules_tests.rs::an_unknown_set_is_its_problem`
- Load comments@1 on its own: `src/rule_file/integration/baseline_rules_tests.rs::each_first_version_loads_on_its_own` (`comments@1`)
- Load standard@1 on its own: `src/rule_file/integration/baseline_rules_tests.rs::each_first_version_loads_on_its_own` (`standard@1`)

## RuleFile::new

- Keep the supplied folder: `src/rule_file/rule_file_new_tests.rs::the_folder_is_kept_and_the_rest_is_empty`
- Start with project settings taking priority: `src/rule_file/rule_file_new_tests.rs::the_folder_is_kept_and_the_rest_is_empty`
- Start with no owner: `src/rule_file/rule_file_new_tests.rs::the_folder_is_kept_and_the_rest_is_empty`
- Start without approvals: `src/rule_file/rule_file_new_tests.rs::the_folder_is_kept_and_the_rest_is_empty`
- Start with no kits: `src/rule_file/rule_file_new_tests.rs::the_folder_is_kept_and_the_rest_is_empty`
- Start with no rules in either list: `src/rule_file/rule_file_new_tests.rs::the_folder_is_kept_and_the_rest_is_empty`
- Start with no exceptions: `src/rule_file/rule_file_new_tests.rs::the_folder_is_kept_and_the_rest_is_empty`
- Start without baseline sets or retired ids: `src/rule_file/rule_file_new_tests.rs::the_folder_is_kept_and_the_rest_is_empty`

## RuleFile::refusal_overrides

- A new rule file has no refusal overrides: `src/rule_file/rule_file_refusal_overrides_tests.rs::rule_file_refusal_overrides_cases`
- Return the names of the stored settings, which the field holds in name order: `src/rule_file/rule_file_refusal_overrides_tests.rs::rule_file_refusal_overrides_cases`

## RuleFile::folder_of

- Use the parent folder of a nested file: `src/rule_file/rule_file_folder_of_tests.rs::folder_of` (`nested`)
- Use `.` for a bare file name: `src/rule_file/rule_file_folder_of_tests.rs::folder_of` (`bare`)
- Keep `/` for a file at the root: `src/rule_file/rule_file_folder_of_tests.rs::folder_of` (`at root`)
- Use `.` for the root itself: `src/rule_file/rule_file_folder_of_tests.rs::folder_of` (`root itself`)
- Use `.` for an empty path: `src/rule_file/rule_file_folder_of_tests.rs::folder_of` (`empty`)
- Keep the drive root for a file at a drive root (Windows): `src/rule_file/rule_file_folder_of_tests.rs::folder_of` (`drive root file`)
- Use the parent folder of a nested file on a drive (Windows): `src/rule_file/rule_file_folder_of_tests.rs::folder_of` (`drive nested`)
- Use `.` for a drive root itself (Windows): `src/rule_file/rule_file_folder_of_tests.rs::folder_of` (`drive itself`)

## RuleFile::parse_at

- Use the parent folder of a nested file: `src/rule_file/rule_file_parse_at_tests.rs::parse_at` (`nested`)
- Use `.` for a bare file name: `src/rule_file/rule_file_parse_at_tests.rs::parse_at` (`bare`)
- Return the parse problem at its line: `src/rule_file/rule_file_parse_at_tests.rs::parse_at` (`syntax`)

## RuleFile::parse

- Accept an empty refusal overrides table: `src/rule_file/rule_file_parse_tests.rs::parse_refusal_overrides_cases`
- Three rule settings set to true give their names in name order: `src/rule_file/rule_file_parse_tests.rs::parse_refusal_overrides_cases`
- Refuse a user-config refusal override with its key problem: `src/rule_file/rule_file_parse_tests.rs::parse_refusal_overrides_cases`
- Keep the supplied folder for resolving rule checks: `src/rule_file/rule_file_tests.rs::folder_is_kept_and_resolves_a_rules_check_file`
- Without paths a rule applies to every file: `src/rule_file/rule_file_parse_tests.rs::rule_without_paths_applies_to_every_file`
- Keep local rules and exceptions after baseline rules: `src/rule_file/rule_file_parse_tests.rs::baseline_sets_keep_own_rule_and_exception`
- Locate an unknown top-level key: `src/rule_file/rule_file_parse_tests.rs::check_1_unknown_key_at_top_level_in_a_kit_in_a_rule_and_in_an_exception`
- Locate an unknown kit key: `src/rule_file/rule_file_parse_tests.rs::check_1_unknown_key_at_top_level_in_a_kit_in_a_rule_and_in_an_exception`
- Locate an unknown rule key: `src/rule_file/rule_file_parse_tests.rs::check_1_unknown_key_at_top_level_in_a_kit_in_a_rule_and_in_an_exception`
- Locate an unknown exception key: `src/rule_file/rule_file_parse_tests.rs::check_1_unknown_key_at_top_level_in_a_kit_in_a_rule_and_in_an_exception`
- Locate an unknown engine at its value: `src/rule_file/rule_file_parse_tests.rs::check_2_unknown_engine_at_the_value`
- Report a duplicate id at the second value: `src/rule_file/rule_file_parse_tests.rs::check_3_duplicate_id_at_the_second_value`
- Reject an empty id: `src/rule_file/rule_file_parse_tests.rs::check_4_malformed_id_at_the_value`
- Reject characters outside lowercase ASCII letters, digits and dashes: `src/rule_file/rule_file_parse_tests.rs::check_4_malformed_id_at_the_value`
- Report a missing fix at the rule header: `src/rule_file/rule_file_parse_tests.rs::check_5_missing_fix_at_the_rule_header`
- Report a missing check at the rule header: `src/rule_file/rule_file_parse_tests.rs::check_6_missing_check_at_the_rule_header`
- Locate an undefined kit at its name: `src/rule_file/rule_file_parse_tests.rs::check_8_kit_named_but_not_defined_at_that_string`
- Locate an unknown exception rule at its value: `src/rule_file/rule_file_parse_tests.rs::check_9_exception_for_an_unknown_rule_at_the_value`
- Report a missing reason at the exception header: `src/rule_file/rule_file_parse_tests.rs::check_10_exception_missing_reason_at_its_header`
- Report a missing approval at the exception header: `src/rule_file/rule_file_parse_tests.rs::check_11_exception_missing_approved_at_its_header`
- Report a missing version at line 1 column 1: `src/rule_file/rule_file_parse_tests.rs::check_12_version_absent_at_1_1`
- Reject integer versions other than 1: `src/rule_file/rule_file_parse_tests.rs::check_13_version_not_the_integer_1_at_the_value`
- Reject a quoted version: `src/rule_file/rule_file_parse_tests.rs::check_13_version_not_the_integer_1_at_the_value`
- Reject paths outside an array: `src/rule_file/rule_file_parse_tests.rs::a_value_of_the_wrong_type_is_a_problem_at_the_value`
- Reject kits outside a table: `src/rule_file/rule_file_parse_tests.rs::a_value_of_the_wrong_type_is_a_problem_at_the_value`
- Report a missing id at the rule header: `src/rule_file/rule_file_parse_tests.rs::a_rule_missing_id_or_engine_is_a_problem_at_its_header`
- Report a missing engine at the rule header: `src/rule_file/rule_file_parse_tests.rs::a_rule_missing_id_or_engine_is_a_problem_at_its_header`
- Report a missing rule at the exception header: `src/rule_file/rule_file_parse_tests.rs::an_exception_missing_rule_or_path_is_a_problem_at_its_header`
- Report a missing path at the exception header: `src/rule_file/rule_file_parse_tests.rs::an_exception_missing_rule_or_path_is_a_problem_at_its_header`
- Locate an unknown severity: `src/rule_file/rule_file_parse_tests.rs::an_unknown_severity_is_a_problem_at_the_value`
- Suggest quality or security for an unknown kind: `src/rule_file/rule_file_parse_tests.rs::an_unknown_kind_is_a_problem_at_the_value`
- Reject a non-string kind: `src/rule_file/rule_file_parse_tests.rs::a_kind_of_the_wrong_type_is_a_problem_at_the_value`
- Default kind to quality: `src/rule_file/rule_file_parse_tests.rs::a_rule_kind_is_read_and_defaults_to_quality`
- Read security explicitly: `src/rule_file/rule_file_parse_tests.rs::a_rule_kind_is_read_and_defaults_to_quality`
- Require an owner for security rules: `src/rule_file/rule_file_parse_tests.rs::a_security_rule_without_a_top_level_owner_is_a_problem_at_its_kind`
- Reject a blank security owner: `src/rule_file/rule_file_parse_tests.rs::a_security_rule_with_a_blank_top_level_owner_is_a_problem_at_its_kind`
- Accept a nonblank security owner: `src/rule_file/rule_file_parse_tests.rs::a_security_rule_with_a_top_level_owner_is_no_problem`
- Report both the owner type error and missing security owner: `src/rule_file/rule_file_parse_tests.rs::a_top_level_owner_that_is_not_a_string_with_a_security_rule_is_two_problems`
- Keep whitespace around nonblank owners: `src/rule_file/rule_file_parse_tests.rs::owners_are_read_as_written_and_a_blank_one_is_none`
- Treat an empty owner as absent: `src/rule_file/rule_file_parse_tests.rs::owners_are_read_as_written_and_a_blank_one_is_none`
- Report one syntax error at its position: `src/rule_file/rule_file_parse_tests.rs::a_toml_syntax_error_is_one_problem_at_its_position`
- Return all problems sorted by line and column: `src/rule_file/rule_file_parse_tests.rs::every_problem_in_a_file_comes_back_in_line_and_column_order`
- A version alone gives an empty file: `src/rule_file/rule_file_parse_tests.rs::a_file_with_only_the_version_is_valid_and_empty`
- Keep kit names and paths: `src/rule_file/rule_file_parse_tests.rs::the_spec_example_parses_to_its_fields`
- Read the rule id, engine, check and configuration: `src/rule_file/rule_file_parse_tests.rs::the_spec_example_parses_to_its_fields`
- Keep the fix and parameters: `src/rule_file/rule_file_parse_tests.rs::the_spec_example_parses_to_its_fields`
- Limit the rule to its paths and kits: `src/rule_file/rule_file_parse_tests.rs::the_spec_example_parses_to_its_fields`
- Exclude matching generated files: `src/rule_file/rule_file_parse_tests.rs::the_spec_example_parses_to_its_fields`
- Read the exception message filter, reason, approval and expiry: `src/rule_file/rule_file_parse_tests.rs::the_spec_example_parses_to_its_fields`
- Without baseline leave all baseline lists empty: `src/rule_file/rule_file_parse_tests.rs::baseline_absent_reads_as_before_with_the_new_fields_empty`
- Put baseline rules before local rules: `src/rule_file/rule_file_parse_tests.rs::baseline_sets_rules_come_first_then_the_files_own`
- Keep retired ids in set order: `src/rule_file/rule_file_parse_tests.rs::baseline_sets_rules_come_first_then_the_files_own`
- Set aside rules missing required parameters with a reason: `src/rule_file/rule_file_parse_tests.rs::baseline_sets_rules_come_first_then_the_files_own`
- Change only the named severity: `src/rule_file/rule_file_parse_tests.rs::baseline_override_severity_changes_only_its_rule`
- Replace paths and exclusions when overridden: `src/rule_file/rule_file_parse_tests.rs::baseline_override_paths_and_exclude_rescope_the_rule`
- Merge override parameters by key: `src/rule_file/rule_file_parse_tests.rs::baseline_override_params_merge_into_the_sets`
- Remove disabled rules: `src/rule_file/rule_file_parse_tests.rs::baseline_override_off_removes_the_rule_and_an_exception_may_still_name_it`
- Allow an exception to name a disabled rule: `src/rule_file/rule_file_parse_tests.rs::baseline_override_off_removes_the_rule_and_an_exception_may_still_name_it`
- Activate a rule when its override supplies required parameters: `src/rule_file/rule_file_parse_tests.rs::baseline_required_param_given_by_an_override_makes_the_rule_apply`
- Accept an exception for a baseline rule: `src/rule_file/rule_file_parse_tests.rs::baseline_exception_naming_a_baseline_rule_is_accepted`
- Name ready choices for an unknown set: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_unknown_set`
- Name ready versions for an unknown version: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_unknown_version`
- Reject a nonnumeric version: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_malformed_entry`
- Reject a second version of the same set: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_set_taken_twice`
- Reserve the tm- prefix for baseline rules: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_own_id_with_the_baseline_prefix`
- Reject an override outside the selected sets: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_override_of_an_id_not_in_the_taken_sets`
- Reject overrides without a baseline: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_override_with_no_baseline_key`
- Locate an unknown override key: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_override_with_an_unknown_key`
- Reject scalar override paths: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_override_with_a_wrong_type`
- Require a boolean off switch: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_override_off_not_a_boolean`
- Report set problems at the baseline entry: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_a_set_files_own_problem`
- Locate a shared id at the later set: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_the_same_id_in_two_sets`
- Require an owner at the entry of an active security set: `src/rule_file/rule_file_parse_tests.rs::baseline_security_rule_without_an_owner_is_a_problem_at_its_entry`
- Accept a baseline security rule with an owner: `src/rule_file/rule_file_parse_tests.rs::baseline_security_rule_with_an_owner_is_no_problem`
- Disabled security rules need no owner: `src/rule_file/rule_file_parse_tests.rs::baseline_security_rule_turned_off_needs_no_owner`
- Security rules set aside need no owner: `src/rule_file/rule_file_parse_tests.rs::baseline_security_rule_not_applicable_needs_no_owner`
- Report unknown override rule and bad severity in order: `src/rule_file/rule_file_parse_tests.rs::baseline_override_with_a_bad_severity_and_an_unknown_rule_is_both_problems_in_order`
- A set default cannot satisfy a required parameter: `src/rule_file/rule_file_parse_tests.rs::baseline_set_default_for_a_required_param_leaves_the_rule_not_applicable`
- A discarded duplicate security rule needs no owner: `src/rule_file/rule_file_parse_tests.rs::baseline_security_copy_dropped_as_a_duplicate_needs_no_owner`
- Read signature approvals: `src/rule_file/rule_file_parse_tests.rs::the_approvals_table_is_read_and_none_without_it` (`signature`)
- Without an approvals table keep None: `src/rule_file/rule_file_parse_tests.rs::the_approvals_table_is_read_and_none_without_it` (`version only`)
- With an [approvals] table (author or signature) reject free text without an email: `src/rule_file/rule_file_parse_tests.rs::the_approvals_table_is_read_and_none_without_it` (`author`, `signature`)
- Report a missing expiry at the exception header: `src/rule_file/read_exceptions_tests.rs::an_exception_missing_expires_is_one_problem_at_its_header_and_left_out`
- Accept a real expiry date: `src/rule_file/read_exceptions_tests.rs::an_exception_is_read_with_its_path_made_relative`
- Locate an impossible expiry at its value: `src/rule_file/read_exceptions_tests.rs::an_impossible_expires_date_is_one_problem_at_the_value_and_left_out`
- Reject an integer expiry: `src/rule_file/read_exceptions_tests.rs::an_expires_that_is_not_a_string_is_one_problem_at_the_value_and_left_out`
- Default settings priority to project: `src/rule_file/settings_win_value_tests.rs::settings_win_value_is_read_and_checked` (`absent`)
- Accept project priority: `src/rule_file/settings_win_value_tests.rs::settings_win_value_is_read_and_checked` (`project`)
- Accept Tao priority: `src/rule_file/settings_win_value_tests.rs::settings_win_value_is_read_and_checked` (`tao`)
- Reject unknown settings priority: `src/rule_file/settings_win_value_tests.rs::settings_win_value_is_read_and_checked` (`unknown`)
- Reject non-string priority: `src/rule_file/settings_win_value_tests.rs::settings_win_value_is_read_and_checked` (`integer`)
- Reject an integer Ruff ignore list: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`ignore integer`)
- Reject a table as an ignore list: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`ignore table`)
- Locate a non-string ignore item: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`ignore item`)
- Require a table for per-file ignores: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`per-file array`)
- Require a list per glob: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`per-file value`)
- Locate a non-string selector: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`per-file item`)
- Accept both Ruff ignore forms: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`valid`)
- Reject an ignore starting with a dash: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`dashed ignore`)
- Reject a glob starting with a dash: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`dashed glob`)
- Reject a selector starting with a dash: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`dashed per-file selector`)
- Leave Ruff glob compilation to Ruff: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`uncompiled glob`)
- Do not apply Ruff types to Clippy: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`clippy wrong type`)
- Do not apply Ruff dash checks to Clippy: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`clippy dash`)
- Accept a string list for a typed override: `src/rule_file/integration/check_override_params_tests.rs::override_params_are_checked_against_the_types_the_set_declares` (`["drawer"]`)
- Reject a scalar instead of a list: `src/rule_file/integration/check_override_params_tests.rs::override_params_are_checked_against_the_types_the_set_declares` (`"drawer"`)
- Locate the mistyped list element: `src/rule_file/integration/check_override_params_tests.rs::override_params_are_checked_against_the_types_the_set_declares` (`["drawer", 3]`)
- Accept a Ruff ignore override: `src/rule_file/integration/check_override_params_tests.rs::ruff_override_params_are_checked_using_the_set_rule_engine` (`valid`)
- Reject an integer override for Ruff ignore: `src/rule_file/integration/check_override_params_tests.rs::ruff_override_params_are_checked_using_the_set_rule_engine` (`ignore integer`)
- Reject a dashed Ruff ignore override: `src/rule_file/integration/check_override_params_tests.rs::ruff_override_params_are_checked_using_the_set_rule_engine` (`ignore dash`)
- Reject a scalar per-file override: `src/rule_file/integration/check_override_params_tests.rs::ruff_override_params_are_checked_using_the_set_rule_engine` (`per-file value`)
- Load ten comments@1 rules in order: `src/rule_file/integration/comments_1_rule_file_tests.rs::a_rule_file_taking_only_comments_1_reads_clean_with_the_ten_comment_rules_in_order`
- Use ast-grep and error severity for comments@1: `src/rule_file/integration/comments_1_rule_file_tests.rs::a_rule_file_taking_only_comments_1_reads_clean_with_the_ten_comment_rules_in_order`
- Require a base for comments@1: `src/rule_file/integration/comments_1_rule_file_tests.rs::a_rule_file_taking_only_comments_1_reads_clean_with_the_ten_comment_rules_in_order`
- Combine comments@1 with standard@1: `src/rule_file/integration/comments_1_rule_file_tests.rs::comments_1_goes_with_standard_1_and_each_house_version` (`standard@1`)
- Combine comments@1 with house@1: `src/rule_file/integration/comments_1_rule_file_tests.rs::comments_1_goes_with_standard_1_and_each_house_version` (`house@1`)
- Combine comments@1 with house@2: `src/rule_file/integration/comments_1_rule_file_tests.rs::comments_1_goes_with_standard_1_and_each_house_version` (`house@2`)
- Report each duplicated rule shared by standard@2 and comments@1: `src/rule_file/integration/comments_1_rule_file_tests.rs::standard_2_with_comments_1_is_a_problem_for_each_comment_rule`
- Load standard@4's 63 rules with no Problem, the ten comment rules at warning and the rest at standard@3's severities: `src/rule_file/integration/standard_4_rule_file_tests.rs::standard_4_reads_with_comment_warnings_and_other_severities_unchanged`
- Load comments@3's ten rules in order, all at warning: `src/rule_file/integration/standard_4_rule_file_tests.rs::comments_3_reads_with_the_ten_comment_warnings_in_order`
- Report each duplicated rule shared by standard@4 and comments@3: `src/rule_file/integration/standard_4_rule_file_tests.rs::standard_4_with_comments_3_is_a_problem_for_each_comment_rule`
- Keep complete baseline cases: `src/rule_file/rule_file_parse_cases_tests.rs::a_set_rule_gives_its_whole_cases`
- Give local rules no embedded cases: `src/rule_file/rule_file_parse_cases_tests.rs::the_files_own_rule_has_no_cases`
- Preserve cases through overrides: `src/rule_file/rule_file_parse_cases_tests.rs::an_override_keeps_the_cases`
- Locate a missing failing case at its set entry: `src/rule_file/rule_file_parse_cases_tests.rs::a_set_rule_with_no_failing_case_is_a_problem_at_its_baseline_entry`
- Locate a missing case file at its set entry: `src/rule_file/rule_file_parse_cases_tests.rs::a_case_file_the_set_does_not_carry_is_a_problem_at_its_baseline_entry`
- Report all set case errors: `src/rule_file/rule_file_parse_cases_tests.rs::every_case_problem_of_a_set_is_reported`
- Treat a dollar sign literally in rule paths: `src/rule_file/rule_file_parse_globs_tests.rs::literal_metacharacter_matches_only_literal_paths` (`rule paths`)
- Name the owner and location of a bad glob in rule paths: `src/rule_file/rule_file_parse_globs_tests.rs::invalid_glob_reports_its_location_and_owner` (`rule paths`)
- Treat a dollar sign literally in rule exclude: `src/rule_file/rule_file_parse_globs_tests.rs::literal_metacharacter_matches_only_literal_paths` (`rule exclude`)
- Name the owner and location of a bad glob in rule exclude: `src/rule_file/rule_file_parse_globs_tests.rs::invalid_glob_reports_its_location_and_owner` (`rule exclude`)
- Treat a dollar sign literally in override exclude: `src/rule_file/rule_file_parse_globs_tests.rs::literal_metacharacter_matches_only_literal_paths` (`override exclude`)
- Name the owner and location of a bad glob in override exclude: `src/rule_file/rule_file_parse_globs_tests.rs::invalid_glob_reports_its_location_and_owner` (`override exclude`)
- Treat a dollar sign literally in kit paths: `src/rule_file/rule_file_parse_globs_tests.rs::literal_metacharacter_matches_only_literal_paths` (`kit paths`)
- Name the owner and location of a bad glob in kit paths: `src/rule_file/rule_file_parse_globs_tests.rs::invalid_glob_reports_its_location_and_owner` (`kit paths`)
- Keep positions for rules set aside: `src/rule_file/rule_file_parse_order_tests.rs::a_not_applicable_rule_falls_between_the_rules_in_force_around_it`
- Number local rules after all baseline positions: `src/rule_file/rule_file_parse_order_tests.rs::the_files_own_rules_come_after_the_baseline_rules`
- Follow the declared set order: `src/rule_file/rule_file_parse_order_tests.rs::two_sets_follow_the_files_baseline_order`
- Keep positions through overrides: `src/rule_file/rule_file_parse_order_tests.rs::an_override_does_not_move_a_rule`
- Close gaps after disabling a rule: `src/rule_file/rule_file_parse_order_tests.rs::a_rule_turned_off_is_left_out_and_the_next_ones_close_up`
- Keep the check and YAML of a baseline ast-grep rule: `src/rule_file/rule_file_parse_yaml_tests.rs::a_set_ast_grep_rule_gives_the_carried_yaml_and_keeps_its_check`
- Preserve check and YAML through an override: `src/rule_file/rule_file_parse_yaml_tests.rs::an_override_changes_neither_check_nor_the_yaml`
- Do not attach embedded YAML to a local check at the same path: `src/rule_file/rule_file_parse_yaml_tests.rs::the_files_own_ast_grep_rule_has_no_yaml_even_at_a_carried_path`
- Report missing YAML at the set entry: `src/rule_file/rule_file_parse_yaml_tests.rs::a_set_rule_naming_yaml_the_set_does_not_carry_is_a_problem_at_its_baseline_entry`
- Accept version 1 in another TOML radix: `src/rule_file/check_version_tests.rs::integer_one_is_no_problem_in_any_radix`
- Reject non-table kit entries: `src/rule_file/rule_file_parse_tests.rs::a_value_of_the_wrong_type_is_a_problem_at_the_value` (`[kits]\ncore = 3`)
- Reject a non-string kit owner: `src/rule_file/read_kits_tests.rs::a_kit_owner_that_is_not_a_string_is_a_problem_at_the_value`
- Reject non-array rule sections: `src/rule_file/rule_file_parse_tests.rs::a_value_of_the_wrong_type_is_a_problem_at_the_value` (`rule = 3`)
- Reject non-table rule entries: `src/rule_file/rule_file_parse_tests.rs::a_value_of_the_wrong_type_is_a_problem_at_the_value` (`rule = [3]`)
- Reject non-string rule ids: `src/rule_file/rule_file_parse_tests.rs::a_value_of_the_wrong_type_is_a_problem_at_the_value` (`id = 3`)
- Reject non-string engines: `src/rule_file/rule_file_parse_tests.rs::a_value_of_the_wrong_type_is_a_problem_at_the_value` (`engine = 3`)
- Reject non-string checks: `src/rule_file/rule_file_parse_tests.rs::a_value_of_the_wrong_type_is_a_problem_at_the_value` (`check = 3`)
- Reject non-string fixes: `src/rule_file/rule_file_parse_tests.rs::a_value_of_the_wrong_type_is_a_problem_at_the_value` (`fix = 3`)
- Reject non-string configurations: `src/rule_file/rule_file_parse_tests.rs::a_value_of_the_wrong_type_is_a_problem_at_the_value` (`config = 3`)
- Reject non-string severities: `src/rule_file/rule_file_parse_tests.rs::a_value_of_the_wrong_type_is_a_problem_at_the_value` (`severity = 3`)
- Reject non-string path list items: `src/rule_file/rule_file_parse_tests.rs::a_value_of_the_wrong_type_is_a_problem_at_the_value` (`paths = [3]`)
- Reject non-array exclusions: `src/rule_file/rule_file_parse_tests.rs::a_value_of_the_wrong_type_is_a_problem_at_the_value` (`exclude = 3`)
- Reject non-array kit lists: `src/rule_file/rule_file_parse_tests.rs::a_value_of_the_wrong_type_is_a_problem_at_the_value` (`kits = 3`)
- Reject non-array outside kit lists: `src/rule_file/rule_file_parse_tests.rs::a_value_of_the_wrong_type_is_a_problem_at_the_value` (`outside_kits = 3`)
- Reject undefined outside kits: `src/rule_file/read_rule_tests.rs::an_undefined_outside_kit_leaves_the_rule_out_with_a_problem_at_its_string`
- Exclude files in outside kits even when included: `src/rule_file/read_rule_tests.rs::outside_kits_with_kits_leaves_out_a_file_in_both`
- Combine paths from multiple named kits: `src/rule_file/kit_union_tests.rs::named_kits_give_the_union_of_their_paths`
- Reject a check starting with a dash: `src/rule_file/read_rule_tests.rs::a_check_starting_with_a_dash_is_rejected_at_its_string`
- Reject a configuration starting with a dash: `src/rule_file/read_rule_tests.rs::a_config_starting_with_a_dash_is_rejected_at_its_string`
- Reject an allow value starting with a dash: `src/rule_file/read_rule_tests.rs::an_allow_value_starting_with_a_dash_is_rejected_at_its_string`
- Accept internal dashes: `src/rule_file/read_rule_tests.rs::dashes_inside_check_config_and_allow_values_are_accepted`
- Require a parameter table: `src/rule_file/read_rule_tests.rs::params_that_is_not_a_table_is_a_problem`
- Read enforces and leaves as strings: `src/rule_file/read_rule_tests.rs::enforces_leaves_and_only_with_base_are_stored_on_an_own_rule`
- Reject non-string enforces: `src/rule_file/read_rule_tests.rs::enforces_that_is_not_a_string_is_a_wrong_type_problem`
- Reject non-string leaves: `src/rule_file/read_rule_tests.rs::invalid_local_rule_fields_are_rejected` (`leaves`)
- Require a boolean only_with_base: `src/rule_file/read_rule_tests.rs::only_with_base_that_is_not_a_boolean_is_a_wrong_type_problem`
- Reject baseline-only keys on local rules: `src/rule_file/read_rule_tests.rs::invalid_local_rule_fields_are_rejected` (`passing`), `src/rule_file/read_rule_tests.rs::required_params_in_an_own_rule_is_an_unknown_key`, `src/rule_file/read_rule_tests.rs::failing_in_an_own_rule_is_an_unknown_key`
- Reject a non-array exception section: `src/rule_file/rule_file_parse_tests.rs::a_value_of_the_wrong_type_is_a_problem_at_the_value` (`exception = 3`)
- Reject non-table exception entries: `src/rule_file/rule_file_parse_tests.rs::a_value_of_the_wrong_type_is_a_problem_at_the_value` (`exception = [3]`)
- Reject non-string exception fields: `src/rule_file/rule_file_parse_tests.rs::non_string_exception_fields_are_reported_at_their_values`
- Reject an empty message filter: `src/rule_file/read_exceptions_tests.rs::an_empty_what_is_a_problem_at_the_value_and_the_exception_is_left_out`
- Reject a whitespace-only message filter: `src/rule_file/read_exceptions_tests.rs::a_whitespace_only_what_is_a_problem_and_the_exception_is_left_out`
- Reject malformed expiry text: `src/rule_file/read_exceptions_tests.rs::a_malformed_expires_is_one_problem_at_the_value_and_left_out`
- Normalize exception paths: `src/rule_file/read_exceptions_tests.rs::an_exception_is_read_with_its_path_made_relative`
- Require a table for approvals: `src/rule_file/read_approvals_tests.rs::a_problem_in_the_table_gives_none` (`approvals = 1`)
- Reject an unknown approvals key: `src/rule_file/read_approvals_tests.rs::a_problem_in_the_table_gives_none` (`who`)
- Reject a missing approval method: `src/rule_file/read_approvals_tests.rs::a_problem_in_the_table_gives_none` (`"[approvals]\n"`)
- Reject a non-string approval method: `src/rule_file/rule_file_parse_tests.rs::a_value_of_the_wrong_type_is_a_problem_at_the_value` (`[approvals]\nby = 3`)
- Reject unknown approval methods: `src/rule_file/read_approvals_tests.rs::another_by_word_is_a_problem_at_the_value`
- Accept an email under approvals: `src/rule_file/rule_file_parse_tests.rs::the_approvals_table_is_read_and_none_without_it` (`author with ana@example.com`)
- Reject a non-array baseline: `src/rule_file/read_baseline_tests.rs::a_baseline_that_is_not_an_array_is_the_wrong_type`
- Reject non-string set entries: `src/rule_file/read_baseline_tests.rs::a_non_string_entry_is_a_problem_and_left_out`
- Reject a missing set name: `src/rule_file/read_baseline_tests.rs::malformed_entries_are_problems_and_left_out` (`@1`)
- Reject a missing version suffix: `src/rule_file/read_baseline_tests.rs::malformed_entries_are_problems_and_left_out` (`standard@`)
- Reject a version above the u32 limit: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_malformed_entry` (`standard@4294967296`)
- Accept leading zeroes in the version: `src/rule_file/read_baseline_tests.rs::a_version_with_a_leading_zero_is_that_version`
- Reject an unready set: `src/rule_file/read_baseline_tests.rs::a_set_not_ready_is_a_problem_naming_it_and_keeps_the_others`
- Reject a non-array override section: `src/rule_file/read_overrides_tests.rs::override_not_an_array_is_a_problem`
- Reject non-table override entries: `src/rule_file/read_overrides_tests.rs::an_element_that_is_not_a_table_is_a_problem_and_the_rest_are_read`
- Reject a missing override rule: `src/rule_file/read_overrides_tests.rs::a_missing_rule_is_a_problem_at_the_header`
- Reject a non-string override rule: `src/rule_file/read_overrides_tests.rs::a_rule_that_is_not_a_string_is_a_problem_at_the_value`
- Reject repeated overrides: `src/rule_file/read_overrides_tests.rs::a_second_override_for_one_rule_is_a_problem_and_left_out`
- Reject non-string override severities: `src/rule_file/read_overrides_tests.rs::severity_as_an_integer_is_a_problem`
- Reject non-array override exclusions: `src/rule_file/read_overrides_tests.rs::exclude_not_an_array_is_a_problem`
- Reject override parameters outside a table: `src/rule_file/read_overrides_tests.rs::params_not_a_table_is_a_problem`
- Reject dashed allow values in overrides: `src/rule_file/read_overrides_tests.rs::a_dashed_allow_value_is_a_problem_at_its_string`
- Reject a retired id still defined in another set: `src/rule_file/rule_file_parse_tests.rs::a_retired_id_cannot_be_defined_by_a_later_set`

## RuleFile::owner_for

- Use the matching kit owner: `src/rule_file/rule_file_owner_for_tests.rs::a_file_in_an_owned_kit_has_the_kit_owner`
- Use the first matching kit in file order: `src/rule_file/rule_file_owner_for_tests.rs::a_file_in_two_kits_has_the_owner_of_the_first_in_file_order`
- Fall back to the file owner outside all kits: `src/rule_file/rule_file_owner_for_tests.rs::a_file_in_no_kit_has_the_top_level_owner`
- Fall back when the kit has no owner: `src/rule_file/rule_file_owner_for_tests.rs::a_file_in_a_kit_with_no_owner_has_the_top_level_owner`
- Do not search later kits if the first has no owner: `src/rule_file/rule_file_owner_for_tests.rs::the_first_holding_kit_without_an_owner_gives_the_top_level_owner_over_a_later_kits`
- Return None without any owner: `src/rule_file/rule_file_owner_for_tests.rs::no_owner_anywhere_is_none`
- Fall back for a blank kit owner: `src/rule_file/rule_file_owner_for_tests.rs::a_blank_kit_owner_gives_the_top_level_owner`
- Keep surrounding spaces in owner names: `src/rule_file/rule_file_owner_for_tests.rs::owners_are_kept_as_written`

## RuleFile::rules_in_order

- Interleave active and set-aside rules by position: `src/rule_file/rule_file_rules_in_order_tests.rs::rules_and_not_applicable_rules_interleave_by_position`
- Order by position rather than id or storage order: `src/rule_file/rule_file_rules_in_order_tests.rs::the_order_is_by_position_not_by_id_or_list_order`
- Preserve ties with active rules first: `src/rule_file/rule_file_rules_in_order_tests.rs::rules_sharing_a_position_keep_rules_first_then_not_applicable_rules`
- Return an empty list for an empty file: `src/rule_file/rule_file_rules_in_order_tests.rs::an_empty_file_has_no_rules_in_order`

## RuleFile::rules_of_kind

- Return quality rules in file order: `src/rule_file/rule_file_rules_of_kind_tests.rs::quality_rules_in_file_order`
- Return security rules in file order: `src/rule_file/rule_file_rules_of_kind_tests.rs::security_rules_in_file_order`
- Return an empty list if none match: `src/rule_file/rule_file_rules_of_kind_tests.rs::no_rule_of_the_kind_is_empty`
- Skip set-aside rules of the requested kind: `src/rule_file/rule_file_rules_of_kind_tests.rs::set_aside_quality_rules_are_skipped`

## RuleFile::exception_on

- Match before expiry: `src/rule_file/rule_file_exception_on_tests.rs::a_covering_exception_holds_through_its_expires_day` (`day before expires`)
- Match on expiry: `src/rule_file/rule_file_exception_on_tests.rs::a_covering_exception_holds_through_its_expires_day` (`expires day`)
- Reject an expired exception: `src/rule_file/rule_file_exception_on_tests.rs::a_covering_exception_holds_through_its_expires_day` (`day after expires`)
- Keep undated exceptions in force: `src/rule_file/rule_file_exception_on_tests.rs::a_covering_exception_holds_through_its_expires_day` (`no expires`)
- Skip expired matches: `src/rule_file/rule_file_exception_on_tests.rs::an_expired_exception_is_passed_over_for_a_later_one_that_holds` (`later one holds`)
- Return None when no path matches: `src/rule_file/rule_file_exception_on_tests.rs::an_expired_exception_is_passed_over_for_a_later_one_that_holds` (`none covers`)
- Take the first matching exception in force: `src/rule_file/rule_file_exception_on_tests.rs::the_first_of_two_covering_exceptions_that_hold_wins`
- Match a substring in the finding message: `src/rule_file/rule_file_exception_on_tests.rs::an_exception_with_what_covers_only_findings_whose_what_contains_it` (`what contained`)
- Reject a different message: `src/rule_file/rule_file_exception_on_tests.rs::an_exception_with_what_covers_only_findings_whose_what_contains_it` (`what not contained`)
- Reject a different path: `src/rule_file/rule_file_exception_on_tests.rs::an_expired_exception_is_passed_over_for_a_later_one_that_holds` (`none covers`)
- Reject a different rule on the same path: `src/rule_file/rule_file_exception_on_tests.rs::an_expired_exception_is_passed_over_for_a_later_one_that_holds` (`other rule`)
- Return None without exceptions: `src/rule_file/rule_file_exception_on_tests.rs::no_exceptions_give_no_match`

## RuleFile::exceptions_expired

- List expired exceptions in file order: `src/rule_file/rule_file_exceptions_expired_tests.rs::the_exceptions_past_their_date_are_listed_in_file_order` (`mixed file`)
- Omit undated exceptions: `src/rule_file/rule_file_exceptions_expired_tests.rs::the_exceptions_past_their_date_are_listed_in_file_order` (`mixed file`)
- Omit exceptions expiring today: `src/rule_file/rule_file_exceptions_expired_tests.rs::the_exceptions_past_their_date_are_listed_in_file_order` (`mixed file`)
- An empty file has no expired exceptions: `src/rule_file/rule_file_exceptions_expired_tests.rs::the_exceptions_past_their_date_are_listed_in_file_order` (`empty file`)
- Omit exceptions expiring later: `src/rule_file/rule_file_exceptions_expired_tests.rs::the_exceptions_past_their_date_are_listed_in_file_order` (`mixed file`)

## RuleFile::split_exceptions

- Pair each earlier expiry with its date: `src/rule_file/rule_file_split_exceptions_tests.rs::split_exceptions` (`mixed in file order`)
- Keep exceptions expiring today in force: `src/rule_file/rule_file_split_exceptions_tests.rs::split_exceptions` (`mixed in file order`)
- Keep later expiries in force: `src/rule_file/rule_file_split_exceptions_tests.rs::split_exceptions` (`mixed in file order`)
- Keep undated exceptions in force: `src/rule_file/rule_file_split_exceptions_tests.rs::split_exceptions` (`mixed in file order`)
- Preserve file order in both lists: `src/rule_file/rule_file_split_exceptions_tests.rs::split_exceptions` (`mixed in file order`)
- Return two empty lists without exceptions: `src/rule_file/rule_file_split_exceptions_tests.rs::split_exceptions` (`empty`)

## RuleFile::without_exceptions

- Drop every equal exception: `src/rule_file/rule_file_without_exceptions_tests.rs::without_exceptions` (`equal only`)
- Keep exceptions differing only in path: `src/rule_file/rule_file_without_exceptions_tests.rs::without_exceptions` (`equal only`)
- Leave the original unchanged: `src/rule_file/rule_file_without_exceptions_tests.rs::without_exceptions` (`equal only`)
- Preserve the folder and rules: `src/rule_file/rule_file_without_exceptions_tests.rs::without_exceptions` (`equal only`)
- An empty drop list keeps all exceptions: `src/rule_file/rule_file_without_exceptions_tests.rs::without_exceptions` (`empty drop`)

## RuleFile::exceptions_in_force

- Count an exception before expiry: `src/rule_file/rule_file_exceptions_in_force_tests.rs::exceptions_in_force` (`before`)
- Count it on expiry: `src/rule_file/rule_file_exceptions_in_force_tests.rs::exceptions_in_force` (`on`)
- Stop counting after expiry: `src/rule_file/rule_file_exceptions_in_force_tests.rs::exceptions_in_force` (`after, undated remains`)
- Count undated exceptions: `src/rule_file/rule_file_exceptions_in_force_tests.rs::exceptions_in_force` (`after, undated remains`)
- Return zero without exceptions: `src/rule_file/rule_file_exceptions_in_force_tests.rs::exceptions_in_force` (`empty`)

## RuleFile::has_exception

- Find an equal exception: `src/rule_file/rule_file_has_exception_tests.rs::has_exception` (`equal`)
- Reject a difference in reason alone: `src/rule_file/rule_file_has_exception_tests.rs::has_exception` (`different reason`)
- Return false without exceptions: `src/rule_file/rule_file_has_exception_tests.rs::has_exception` (`empty`)

## RuleFile::all_rules_of_engine

- Return matching rules first, then matching set-aside rules, each in file order: `src/rule_file/rule_file_all_rules_of_engine_tests.rs::all_rules_of_engine` (`both in order`)
- Return matches for an engine found only among set-aside rules: `src/rule_file/rule_file_all_rules_of_engine_tests.rs::all_rules_of_engine` (`aside only`)
- Return no rules for an absent engine: `src/rule_file/rule_file_all_rules_of_engine_tests.rs::all_rules_of_engine` (`absent`)

## RuleFile::cut_to_ids

- Keep requested rules in file order rather than request order: `src/rule_file/rule_file_cut_to_ids_tests.rs::cut_to_ids` (`file order`)
- Report unknown ids once each in request order: `src/rule_file/rule_file_cut_to_ids_tests.rs::cut_to_ids` (`unknown once`)
- Report a set-aside-only id as unknown without changing the set-aside rules: `src/rule_file/rule_file_cut_to_ids_tests.rs::cut_to_ids` (`aside only`)
- Return no rules or unknown ids for an empty request: `src/rule_file/rule_file_cut_to_ids_tests.rs::cut_to_ids` (`empty`)
- Preserve the folder, owner and exceptions even when their rules are excluded: `src/rule_file/rule_file_cut_to_ids_tests.rs::cut_to_ids` (`file order`)

## RuleFile::folder_in

- Join a relative folder to the base: `src/rule_file/rule_file_folder_in_tests.rs::folder_in` (`relative`)
- Resolve a dot folder at the base: `src/rule_file/rule_file_folder_in_tests.rs::folder_in` (`dot`)
- Keep an absolute folder unchanged: `src/rule_file/rule_file_folder_in_tests.rs::folder_in` (`absolute`)

## RuleFile::engines

- List repeated engines once: `src/rule_file/rule_file_engines_tests.rs::engines` (`first naming`)
- Keep first occurrence order: `src/rule_file/rule_file_engines_tests.rs::engines` (`first naming`)
- Return no engines for an empty file: `src/rule_file/rule_file_engines_tests.rs::engines` (`empty`)
- Skip engines only named by set-aside rules: `src/rule_file/rule_file_engines_tests.rs::engines` (`aside excluded`)

## RuleFile::has_engine

- Find a named engine: `src/rule_file/rule_file_has_engine_tests.rs::has_engine` (`present`)
- Reject an absent engine: `src/rule_file/rule_file_has_engine_tests.rs::has_engine` (`absent`)
- Ignore engines only named by set-aside rules: `src/rule_file/rule_file_has_engine_tests.rs::has_engine` (`aside only`)

## RuleFile::rules_of_engine

- Return only the requested engine in file order: `src/rule_file/rule_file_rules_of_engine_tests.rs::rules_of_engine` (`file order`)
- Return an empty list without matches: `src/rule_file/rule_file_rules_of_engine_tests.rs::rules_of_engine` (`none`)
- Skip set-aside rules for the requested engine: `src/rule_file/rule_file_rules_of_engine_tests.rs::rules_of_engine` (`file order`, `aside only`)

## RuleFile::rule

- Return the matching rule: `src/rule_file/rule_file_rule_tests.rs::rule` (`found`)
- Return None for a missing id: `src/rule_file/rule_file_rule_tests.rs::rule` (`missing`)
- Ignore a set-aside id: `src/rule_file/rule_file_rule_tests.rs::rule` (`aside only`)
- Return the first matching id: `src/rule_file/rule_file_rule_tests.rs::rule` (`duplicate`)

## RuleFile::is_watch

- Recognize watch severity: `src/rule_file/rule_file_is_watch_tests.rs::is_watch` (`watch`)
- Reject error severity: `src/rule_file/rule_file_is_watch_tests.rs::is_watch` (`error`)
- Reject warning severity: `src/rule_file/rule_file_is_watch_tests.rs::is_watch` (`warning`)
- Return false for an unknown id: `src/rule_file/rule_file_is_watch_tests.rs::is_watch` (`unknown`)

## RuleFile::rule_with_check

- Match both engine and check: `src/rule_file/rule_file_rule_with_check_tests.rs::rule_with_check` (`match`)
- Reject the same check on another engine: `src/rule_file/rule_file_rule_with_check_tests.rs::rule_with_check` (`other engine`)
- Return the first matching pair: `src/rule_file/rule_file_rule_with_check_tests.rs::rule_with_check` (`first match`)

## RuleFile::has_rule

- Find an active id: `src/rule_file/rule_file_has_rule_tests.rs::has_rule` (`applicable`)
- Find a set-aside id: `src/rule_file/rule_file_has_rule_tests.rs::has_rule` (`aside only`)
- Reject an id absent from both lists: `src/rule_file/rule_file_has_rule_tests.rs::has_rule` (`neither`)

## RuleFile::cut_to_kind

- Filter active rules in order: `src/rule_file/rule_file_cut_to_kind_tests.rs::cut_to_kind` (`both in order`)
- Filter set-aside rules in order: `src/rule_file/rule_file_cut_to_kind_tests.rs::cut_to_kind` (`both in order`)
- Keep folder and exceptions: `src/rule_file/rule_file_cut_to_kind_tests.rs::cut_to_kind` (`both in order`)
- Return two empty rule lists without matches: `src/rule_file/rule_file_cut_to_kind_tests.rs::cut_to_kind` (`none`)

## RuleFile::is_set_aside

- Recognize a reference into the set-aside list: `src/rule_file/rule_file_is_set_aside_tests.rs::is_set_aside` (`set aside`)
- Reject a reference into active rules: `src/rule_file/rule_file_is_set_aside_tests.rs::is_set_aside` (`applicable`)
- Reject an equal clone: `src/rule_file/rule_file_is_set_aside_tests.rs::is_set_aside` (`clone`)
- Reject every rule when nothing is set aside: `src/rule_file/rule_file_is_set_aside_tests.rs::is_set_aside` (`none set aside`)

## loosened

- Ignore a stricter severity: `src/loosened/loosened_tests.rs::tightened_or_unchanged_files_give_nothing` (`tightened`)
- Ignore wider paths: `src/loosened/loosened_tests.rs::tightened_or_unchanged_files_give_nothing` (`tightened`)
- Ignore removed exclusions: `src/loosened/loosened_tests.rs::tightened_or_unchanged_files_give_nothing` (`tightened`)
- Ignore new rules: `src/loosened/loosened_tests.rs::tightened_or_unchanged_files_give_nothing` (`tightened`)
- Ignore removed exceptions: `src/loosened/loosened_tests.rs::tightened_or_unchanged_files_give_nothing` (`tightened`)
- Ignore newer set versions: `src/loosened/loosened_tests.rs::tightened_or_unchanged_files_give_nothing` (`tightened`)
- Return nothing for identical files: `src/loosened/loosened_tests.rs::tightened_or_unchanged_files_give_nothing` (`unchanged`)
- Ignore an approval change alone: `src/loosened/loosened_tests.rs::tightened_or_unchanged_files_give_nothing` (`new approver`)
- Report lower severity with old and new values: `src/loosened/loosened_tests.rs::rules_then_exceptions_then_sets_with_rules_by_position`
- Report a removed rule by id: `src/loosened/loosened_tests.rs::rules_then_exceptions_then_sets_with_rules_by_position`
- Order changes by base rule position: `src/loosened/loosened_tests.rs::rules_then_exceptions_then_sets_with_rules_by_position`
- Report added exceptions after rules: `src/loosened/loosened_tests.rs::rules_then_exceptions_then_sets_with_rules_by_position`
- Report dropped sets after exceptions: `src/loosened/loosened_tests.rs::rules_then_exceptions_then_sets_with_rules_by_position`
- Report a new parameter with its value: `src/loosened/loosened_tests.rs::rule_kinds_then_exceptions_then_sets_then_kits_then_approvals`
- Report quality changing to security after parameters: `src/loosened/loosened_tests.rs::rule_kinds_then_exceptions_then_sets_then_kits_then_approvals`
- Report a downgraded set with both versions: `src/loosened/loosened_tests.rs::rule_kinds_then_exceptions_then_sets_then_kits_then_approvals`
- Report changed kit paths after sets: `src/loosened/loosened_tests.rs::rule_kinds_then_exceptions_then_sets_then_kits_then_approvals`
- Report signature changing to author after kits: `src/loosened/loosened_tests.rs::rule_kinds_then_exceptions_then_sets_then_kits_then_approvals`
- Report a switch to Tao settings: `src/loosened/settings_win_loosening_tests.rs::settings_win_changes_are_listed_in_both_directions_after_approvals` (`project to tao`)
- Report a switch to project settings: `src/loosened/settings_win_loosening_tests.rs::settings_win_changes_are_listed_in_both_directions_after_approvals` (`tao to project`)
- Ignore unchanged project priority: `src/loosened/settings_win_loosening_tests.rs::settings_win_changes_are_listed_in_both_directions_after_approvals` (`project unchanged`)
- Ignore unchanged Tao priority: `src/loosened/settings_win_loosening_tests.rs::settings_win_changes_are_listed_in_both_directions_after_approvals` (`tao unchanged`)
- Place settings changes last: `src/loosened/settings_win_loosening_tests.rs::settings_win_changes_are_listed_in_both_directions_after_approvals` (`after approvals`)
- Ignore rules already set aside at the base: `src/loosened/loosened_tests.rs::tightened_or_unchanged_files_give_nothing` (`base not applicable`)
- Report an active rule becoming inapplicable with its reason: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`rule now not applicable`)
- Rank watch below warning: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`warning lowered to watch`)
- Report each removed path when paths remain: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`path removed`)
- Report the first restriction to paths: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`paths limited`)
- Clearing paths removes the restriction: `src/loosened/loosened_tests.rs::tightened_or_unchanged_files_give_nothing` (`paths cleared`)
- Report each added exclusion: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`exclude added`)
- Report each removed kit when kits remain: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`kit removed`)
- Report the first restriction to kits: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`kits limited`)
- Clearing kits removes the restriction: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`kits emptied`)
- Report each added outside kit: `src/loosened/rule_loosenings_tests.rs::each_way_a_rule_loosens_is_found` (`outside kit added`)
- Order parameter changes by key: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`keys in name order`)
- Report raised numeric thresholds: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`max_complexity raised`)
- Ignore equal or lowered numeric thresholds: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`lowered`, `equal as integer and float`)
- Report each new Clippy allow entry in list order: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`allow added on clippy`)
- Ignore removed Clippy allow entries: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`allow removed on clippy`)
- Report unranked parameter changes with both values: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`value changed`)
- Report parameter removal: `src/loosened/param_loosenings_tests.rs::params_loosened_or_changed_are_found` (`key removed`)
- Report a changed check: `src/loosened/field_loosenings_tests.rs::fields_changed_are_found` (`check changed`)
- Report a changed engine: `src/loosened/field_loosenings_tests.rs::fields_changed_are_found` (`engine changed`)
- Report a changed configuration: `src/loosened/field_loosenings_tests.rs::fields_changed_are_found` (`config changed`)
- Report adding a base requirement: `src/loosened/field_loosenings_tests.rs::fields_changed_are_found` (`only_with_base added`)
- Ignore removal of a base requirement: `src/loosened/field_loosenings_tests.rs::fields_changed_are_found` (`only_with_base removed`)
- Ignore security changing to quality: `src/loosened/field_loosenings_tests.rs::fields_changed_are_found` (`security to quality`)
- Report a later expiry: `src/loosened/exception_loosenings_tests.rs::exceptions_no_base_exception_covers_are_found` (`later`)
- Report a widened message filter: `src/loosened/exception_loosenings_tests.rs::exceptions_no_base_exception_covers_are_found` (`what dropped`)
- Ignore a narrowed message filter: `src/loosened/exception_loosenings_tests.rs::exceptions_no_base_exception_covers_are_found` (`narrowed`)
- Ignore a changed exception reason alone: `src/loosened/loosened_tests.rs::tightened_or_unchanged_files_give_nothing` (`reason alone`)
- Use the latest covering expiry: `src/loosened/exception_loosenings_tests.rs::exceptions_no_base_exception_covers_are_found` (`past the latest coverer`)
- Ignore set entries without an at sign: `src/loosened/loosened_tests.rs::tightened_or_unchanged_files_give_nothing` (`missing separator`)
- Do not order nonnumeric versions: `src/loosened/loosened_tests.rs::tightened_or_unchanged_files_give_nothing` (`nonnumeric version`), `src/loosened/set_loosenings_tests.rs::sets_dropped_or_older_are_found` (`negative now`)
- Ignore reordered kit paths: `src/loosened/kit_loosenings_tests.rs::kits_whose_paths_differ_are_found` (`reordered only`)
- Ignore added or removed kits: `src/loosened/kit_loosenings_tests.rs::kits_whose_paths_differ_are_found` (`kit added`, `kit deleted`)
- Report removal of approvals: `src/loosened/approvals_loosenings_tests.rs::approvals_removed_or_softened_are_found` (`author removed`, `signature removed`)
- Ignore stronger approvals: `src/loosened/approvals_loosenings_tests.rs::approvals_removed_or_softened_are_found` (`author to signature`)
- Ignore newly added approvals: `src/loosened/approvals_loosenings_tests.rs::approvals_removed_or_softened_are_found` (`added`)
- Ignore a change to `library` or `sample` alone, on a rule or an override: `tests/loosened_library_sample.rs::library_and_sample_changes_are_not_loosenings`

## brought_exceptions

- Return multiple results in file order: `src/loosened/brought_exceptions_tests.rs::added_or_later_exceptions_are_brought` (`file order`)
- Treat a different rule as uncovered: `src/loosened/brought_exceptions_tests.rs::added_or_later_exceptions_are_brought` (`different rule`)
- Treat a removed message filter as wider: `src/loosened/brought_exceptions_tests.rs::added_or_later_exceptions_are_brought` (`filter removed`)
- Treat a new message filter as narrower: `src/loosened/brought_exceptions_tests.rs::added_or_later_exceptions_are_brought` (`filter added`)
- Ignore changes to reason alone: `src/loosened/brought_exceptions_tests.rs::added_or_later_exceptions_are_brought` (`reason alone`)
- An undated covering exception has no expiry limit: `src/loosened/brought_exceptions_tests.rs::added_or_later_exceptions_are_brought` (`undated coverer`)
- An undated covered exception gives no extension: `src/loosened/brought_exceptions_tests.rs::added_or_later_exceptions_are_brought` (`undated now`)
- Compare against the latest covering expiry: `src/loosened/brought_exceptions_tests.rs::added_or_later_exceptions_are_brought` (`latest covering expiry`)
- Return the new exception by reference with its path: `src/loosened/brought_exceptions_tests.rs::added_or_later_exceptions_are_brought` (`added`)
- Return an extended exception with both dates: `src/loosened/brought_exceptions_tests.rs::added_or_later_exceptions_are_brought` (`later expiry`)
- Skip unchanged exceptions: `src/loosened/brought_exceptions_tests.rs::added_or_later_exceptions_are_brought` (`unchanged`)
- Skip an approval change alone: `src/loosened/brought_exceptions_tests.rs::added_or_later_exceptions_are_brought` (`approved alone changed`)
- Skip a shorter exception: `src/loosened/brought_exceptions_tests.rs::added_or_later_exceptions_are_brought` (`earlier expiry`)

## brought_with_approvers

- Return multiple results in file order: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`file order`)
- Treat a different rule as uncovered: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`different rule`)
- Treat a removed message filter as wider: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`filter removed`)
- Treat a new message filter as narrower: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`filter added`)
- Ignore changes to reason alone: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`reason alone`)
- An undated covering exception has no expiry limit: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`undated coverer`)
- An undated covered exception gives no extension: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`undated now`)
- Compare against the latest covering expiry: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`latest covering expiry`)
- Return a new exception with its loosening: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`added`)
- Return an extension with both dates: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`later expiry`)
- Return a new email without a loosening: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`another email`)
- Count an email replacing free text as new: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`from free text`)
- Ignore display name changes: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`other name`)
- Ignore ASCII email case: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`other case`)
- Return an extension with a new approver only once: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`later and new`)
- Do not count free text as a new email: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`no email now`)
- Ignore an email held by any covering exception: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`one of two coverers`)
- Include the changed filter in the new exception description: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`other what`)
- Only covering exceptions count when comparing email: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`other what, now's approver new against a coverer approved by another`)

## governing_approvals

- Keep the base method when both files specify one: `src/loosened/governing_approvals_tests.rs::the_base_governs_when_it_has_approvals` (`base author, now signature`)
- Use current approvals when the base has none: `src/loosened/governing_approvals_tests.rs::the_base_governs_when_it_has_approvals` (`base none, now signature`)
- Return None when neither file specifies approvals: `src/loosened/governing_approvals_tests.rs::the_base_governs_when_it_has_approvals` (`both none`)
- Keep base approvals after removal: `src/loosened/governing_approvals_tests.rs::the_base_governs_when_it_has_approvals` (`base signature, now none`)
