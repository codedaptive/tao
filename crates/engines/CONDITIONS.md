# engines

Each function or method visible outside its own file, with one line per condition and the tests that check it. A condition no test can reach yet keeps its line, marked `(no test: refactor candidate, <the seam it needs>)`.

## added_in_folder

- Several added ranges give the earliest added line — `the_change_gives_each_file_its_first_added_line`.
- An untracked nonempty file starts at line one — `the_change_gives_each_file_its_first_added_line`.
- Unchanged, deletion-only and empty new files contribute nothing — `the_change_gives_each_file_its_first_added_line`.
- A subfolder excludes outside files and gives relative paths — `a_subfolder_keys_its_files_relative_to_itself_and_drops_the_rest`.
- A rejected path contributes no line — `added_lines_respect_the_filter_and_require_a_valid_base`.
- A failed change lookup stops the count — `added_lines_respect_the_filter_and_require_a_valid_base`.

## AST_GREP

- The ast-grep engine requires the ast-grep program — `the_entry_is_ast_grep_needing_ast_grep`.
- The scan uses the rule file and stream JSON from the rule folder — `the_command_scans_with_the_rule_file_in_stream_json_from_the_folder`.
- Supplied paths narrow the scan after its options — `the_command_is_narrowed_to_the_paths_given`.
- The scan passes no config and leaves the process settings alone — `the_command_sets_nothing_else_and_passes_no_config`.
- The reader converts match lines to hits with one-based positions — `the_reader_reads_match_lines_whatever_the_check`.
- The version probe reads the version from `ast-grep --version` — `the_version_is_read_from_ast_grep_dash_dash_version`.

## ast_grep_keeps

- Known languages keep their own extensions and reject unrelated ones — `ast_grep_keeps_cases`.
- Quoted names, mixed case and aliases select the same language — `ast_grep_keeps_cases`.
- A missing or differently cased extension fails a known language — `ast_grep_keeps_cases`.
- Any matching document keeps the path — `ast_grep_keeps_cases`.
- Blank and comment-only documents do not widen a rule — `ast_grep_keeps_cases`.
- A marker can carry a comment but not a key suffix — `ast_grep_keeps_cases`.
- No rule documents keep every path — `ast_grep_keeps_cases`.
- An unknown, missing, nested-only or non-scalar language keeps every path — `ast_grep_keeps_cases`.
- An unreadable document keeps every path — `ast_grep_keeps_cases`.

## ast_grep_parse_error

- The error names ast-grep and its exit code and prefers stderr — `the_error_names_the_exit_and_quotes_stderr`.
- A missing exit code appears as None — `output_that_is_not_an_answer_is_an_error`.
- Empty stderr falls back to stdout — `a_line_that_is_not_json_is_a_parse_error_quoting_stdout`.
- The quote stops at 200 bytes — `the_quote_is_cut_at_two_hundred_bytes`.

## ast_grep_reads

- The nearest readable ancestor config wins even above the repository — `ast_grep_reads_cases`.
- In one directory sgconfig.yml wins over sgconfig.yaml — `ast_grep_reads_cases`.
- A readable resolve file relative to the folder follows any engine config — `ast_grep_reads_cases`.
- Missing files and non-string resolve values add no paths — `ast_grep_reads_cases`.

## count_ast_grep

- Without a base the rule is unavailable and nothing runs — `count_mode_without_a_base_is_not_available_and_nothing_runs`.
- Failure to write the filled rule stops the scan — `ast_grep_modes_report_rule_write_and_change_failures`.
- An absent engine leaves no temporary copy — `ast_grep_absent_in_count_mode_is_not_available_and_the_copy_is_gone`.
- Bad output preserves the exit code and stderr and leaves no copy — `output_that_is_not_an_answer_fails_with_its_exit_code_after_a_run_of_the_filled_yaml`.
- Failure to read the change stops the rule — `ast_grep_modes_report_rule_write_and_change_failures`.
- Only changed heavy test files outside shared setup produce hits — `base_reports_only_changed_non_shared_heavy_test_file`.
- A new untracked heavy file reports at line one — `base_reports_untracked_heavy_test_file_at_line_one`.

## count_file

- No matches or a root alone give no count — `a_files_lines_are_setup_or_tests`, `count_edges_per_file`.
- The earliest match is the root even when printed last — `a_files_lines_are_setup_or_tests`.
- Equal starts favor the widest span — `count_edges_per_file`.
- Identical spans leave one root and one test — `count_edges_per_file`.
- Overlapping tests count each line once — `count_edges_per_file`.
- Blank lines count on neither side and non-test comments count as setup — `a_files_lines_are_setup_or_tests`.
- A later end line at column zero is excluded — `a_files_lines_are_setup_or_tests`.
- Column zero on the start line still covers that line — `count_edges_per_file`.
- A nonzero end column includes the last line with or without a final newline — `a_files_lines_are_setup_or_tests`, `count_edges_per_file`.

## declared_name_hits

- Unmatched paths and invalid names contribute nothing — `declared_name_cases`.
- Exactly one matching function passes even with overlapping globs — `declared_name_cases`.
- No function gives a file hit without a line — `declared_name_cases`.
- A wrong name reports the function line — `declared_name_cases`.
- Multiple functions report every name in line order at the first line — `declared_name_cases`.
- Two files declaring one name each report the other in file order — `declared_name_cases`.
- A definition error precedes the same file's duplicate hit — `declared_name_cases`.

## declared_name_of

- No globs or no capture gives no name — `declared_name_of_cases`.
- The first capture supplies the identifier after any misses — `declared_name_of_cases`.
- An invalid first capture prevents a later match — `declared_name_of_cases`.

## fill_count_rule

- The count param is split off before the YAML is filled; any other param fills it — `splits_count_before_filling_yaml`.
- A count value other than setup-vs-tests fails with the param and rule name — `splits_count_before_filling_yaml`.
- An unknown placeholder, or a param the YAML has no placeholder for, fails with the rule name — `splits_count_before_filling_yaml`.

## fill_params

- Non-table or unserializable params fail — `params_that_are_not_an_object_are_bad`.
- Text without placeholders stays unchanged — `text_with_no_braces_comes_back_unchanged`.
- An unclosed placeholder stays literal — `an_unclosed_open_brace_pair_stays_as_written`.
- Names are trimmed and strings inserted literally — `a_string_param_fills_as_written`.
- List strings are regex-escaped and joined with bars — `a_list_param_is_escaped_and_joined_by_bars`.
- An empty list inserts nothing — `an_empty_list_fills_with_nothing`.
- Repeated placeholders expand across documents — `every_document_of_a_multi_document_rule_is_filled`.
- A missing value reports the trimmed name — `a_name_not_in_params_is_unknown`.
- An unknown name takes priority over unused params — `an_unknown_placeholder_is_reported_before_an_unused_param`.
- Numbers and tables cannot fill a placeholder — `a_number_param_is_bad`, `a_table_param_is_bad`.
- A non-string list item fails — `a_list_with_a_non_string_item_is_bad`.
- An unused param lists placeholders once in encounter order — `a_param_the_yaml_never_names_is_bad_listing_its_placeholders_in_order_once`.
- A param with no placeholders reports that none exist — `a_param_given_to_a_yaml_with_no_placeholders_is_bad`.

## glob_capture

- Missing or repeated name markers give no capture — `glob_capture_cases`.
- The whole path must match and punctuation is literal — `glob_capture_cases`.
- The capture takes one nonempty part without slashes — `glob_capture_cases`.
- A star takes zero or more non-slash characters — `glob_capture_cases`.
- A question mark takes exactly one non-slash character — `glob_capture_cases`.
- A double star before another part takes zero or more directories — `glob_capture_cases`.
- A final double star accepts an empty or nested suffix after the slash — `glob_capture_cases`.

## hits_ast_grep

- Without embedded text the repository rule is filled — `no_embedded_text_runs_the_repository_file`.
- Embedded text works alone and overrides a repository copy — `embedded_text_reaches_ast_grep_through_a_temporary_file_with_no_repository_file`, `embedded_text_beats_a_repository_file_of_the_same_name`.
- Embedded placeholders receive the rule params — `params_are_filled_into_the_embedded_text`.
- An unreadable rule stops before launch — `a_rule_yaml_that_cannot_be_read_is_failed_and_nothing_runs`.
- Parent and symlink escapes fail — `refuses_parent_check_outside_folder`, `refuses_symlink_check_outside_folder`.
- A second hard link anywhere prevents launch — `hard_link_to_outside_yaml_is_refused_without_running`, `hard_link_with_both_names_inside_is_refused_without_running`.
- A second hard link or a FIFO makes the rule YAML read fail before launch — `repository_yaml_open_errors`.
- A folder on the walk that cannot be opened is named in the failure before launch — `repository_yaml_open_errors`.
- A link leading out or an absolute check fails before launch — `repository_yaml_open_errors`.
- A middle part that is a file counts as changed and fails before launch — `repository_yaml_open_errors`.
- The folder itself, non-UTF-8 text or a missing file gives Failed before launch — `repository_yaml_open_errors`.
- A single-link rule runs once — `plain_yaml_inside_folder_still_runs`.
- Invalid resolve or count params fail before filling — `embedded_mode_errors_precede_io`.
- Resolve supplies no template params — `embedded_mode_errors_precede_io`.
- Resolve checks declared names — `declared_resolutions_report_duplicate_names_and_extra_module_functions`.
- Count mode removes its options before filling — `output_that_is_not_an_answer_fails_with_its_exit_code_after_a_run_of_the_filled_yaml`.
- Unknown placeholders prevent launch for either source — `a_param_the_rule_does_not_give_is_failed_and_nothing_runs`, `an_embedded_param_the_rule_does_not_give_is_failed_and_nothing_runs`.
- Bad values fail with the param and check name — `a_param_that_cannot_fill_is_failed_and_nothing_runs`.
- A temporary rule write failure stops the run — `ast_grep_modes_report_rule_write_and_change_failures`.
- Narrowing keeps directories and matching files — `ast_grep_narrow`, `the_scan_is_narrowed_to_the_paths_given`.
- Findings survive removal of the filled copy — `findings_come_through_from_a_filled_copy_that_is_gone_after`, `the_temporary_file_is_gone_after_findings`.
- A missing engine leaves no copy — `ast_grep_not_found_is_not_available_and_the_copy_is_gone`, `the_temporary_file_is_gone_after_a_run_error`.
- Rejected output preserves the exit code and removes the copy — `garbage_output_is_failed_with_the_exit_code_and_the_copy_is_gone`, `the_temporary_file_is_gone_after_rejected_output`.
- A run counts both output streams with lossy decoding — `counted_ast_grep_includes_both_streams_with_lossy_utf8`.
- Rejection or a missing executable leaves no count — `counted_ast_grep_unknown_param_leaves_no_count`, `counted_ast_grep_not_found_counts_nothing`.

## is_python_identifier

- Empty words and leading digits fail — `python_identifier_cases`.
- An underscore or Unicode letter can start a name — `python_identifier_cases`.
- Letters, digits and underscores can follow but punctuation cannot — `python_identifier_cases`.

## param_why

- An unknown param names its placeholder and the rule — `formats_rule_param_errors`.
- A bad param names the param, the rule and why — `formats_rule_param_errors`.

## parse_ast_grep

- Valid rows keep output order and use one-based lines and columns — `every_match_is_a_hit_in_output_order_with_one_based_positions`.
- A nonempty message wins over the rule id — `the_reader_reads_match_lines_whatever_the_check`.
- Empty or missing messages fall back to the rule id or empty text — `stream_boundaries_and_message_fallbacks`, `every_match_is_a_hit_in_output_order_with_one_based_positions`.
- Paths are relative to the rule folder — `paths_are_made_relative_to_the_folder_not_the_working_folder`.
- Outside matches are skipped — `matches_outside_the_folder_are_skipped`.
- Successful empty output gives no hits — `parse_ast_grep_tests::a_clean_run_has_no_hits`.
- Blank lines are ignored — `stream_boundaries_and_message_fallbacks`.
- Valid matches count on nonzero exit — `matches_count_whatever_the_exit_code`.
- Empty output on failure or termination is an error — `a_rule_ast_grep_cannot_read_is_a_parse_error_quoting_stderr`, `empty_stdout_from_a_killed_run_is_a_parse_error`.
- Non-UTF-8 or missing fields fail — `stream_boundaries_and_message_fallbacks`.
- Invalid JSON fails with quoted output — `a_line_that_is_not_json_is_a_parse_error_quoting_stdout`.

## parse_count_matches

- Rows retain file, text, byte offsets and zero-based ranges in output order — `every_match_is_read_in_output_order`.
- Blank lines are ignored and nonzero exit permits valid matches — `every_match_is_read_in_output_order`.
- Empty output succeeds only on exit zero — `output_that_is_not_an_answer_is_an_error`.
- Invalid UTF-8, malformed JSON and missing fields fail — `output_that_is_not_an_answer_is_an_error`.

## parse_named_matches

- A match gives a folder-relative path, one-based line and NAME text — `named_match_stream_cases`.
- Outside paths are skipped — `named_match_stream_cases`.
- Blank rows are ignored and repeated matches survive nonzero exit — `named_match_stream_cases`.
- Empty output succeeds only on exit zero — `named_match_stream_cases`.
- Invalid UTF-8 or JSON fails — `named_match_stream_cases`.
- Missing file, start line or NAME text fails — `named_match_stream_cases`.
- Negative lines fail and 4294967294 is the largest valid zero-based line — `named_match_stream_cases`.

## read_rule_yaml

- An inside file returns its text — `file_inside_folder_is_read`.
- A file in a real subfolder is read — `file_in_subfolder_is_read_through_disk`.
- Windows: a compressed rule YAML (a reparse point that is not a link) is read as the file it is — `compressed_file_is_read_through_disk`.
- A missing rule fails — `read_rule_yaml_tests::missing_file_reports_read_failure`.
- A parent escape is refused — `read_rule_yaml_tests::parent_file_outside_folder_is_refused`.
- A hard link outside the folder is refused — `hard_link_to_file_outside_folder_is_refused`.
- A resolved file that cannot open fails — `a_resolved_directory_cannot_open_as_a_rule`.
- An unreadable folder above the rule fails — `hits_ast_grep_tests::repository_yaml_open_errors`.
- Non-UTF-8 contents fail — `hits_ast_grep_tests::repository_yaml_open_errors`.

## resolve_ast_grep

- A missing config gives no files — `resolve_checks_the_config_and_file_list_before_scanning`.
- An unreadable config fails with its name — `resolve_checks_the_config_and_file_list_before_scanning`.
- Invalid config structure stops resolution — `resolve_checks_the_config_and_file_list_before_scanning`.
- File enumeration failure stops resolution — `resolve_checks_the_config_and_file_list_before_scanning`.
- Only in-scope declarations reach the scan — `resolve_scans_only_scoped_declarations_and_propagates_scan_errors`.
- No declared paths skip the scan — `resolve_checks_the_config_and_file_list_before_scanning`.
- Invalid entries report on the config without a line — `resolve_checks_the_config_and_file_list_before_scanning`.
- Hidden and ignored tracked declarations are scanned — `declared_resolutions_report_duplicate_names_and_extra_module_functions`.
- Duplicate declarations and extra functions report on their files — `declared_resolutions_report_duplicate_names_and_extra_module_functions`.
- A temporary rule write failure stops resolution — `ast_grep_modes_report_rule_write_and_change_failures`.
- A failed scan stops resolution — `resolve_scans_only_scoped_declarations_and_propagates_scan_errors`.
- Unreadable match output fails resolution — `resolve_scans_only_scoped_declarations_and_propagates_scan_errors`.

## resolve_entries

- Missing config, absent resolve or an empty list gives no files — `resolve_entries_cases`.
- Invalid JSON, a non-object root or a non-list resolve fails — `resolve_entries_cases`.
- Missing, non-string or non-python languages skip the entry — `resolve_entries_cases`.
- A missing or non-string call is skipped — `resolve_entries_cases`.
- A call needs an identifier followed by the literal `.<name>` suffix — `resolve_entries_cases`.
- Missing, non-list or empty targets skip the entry — `resolve_entries_cases`.
- Each target must be a string with exactly one name marker — `resolve_entries_cases`.
- Valid entries keep their one-based position and glob order among errors — `resolve_entries_cases`.

## rule_yaml_path

- An inside file returns its canonical path — `file_inside_folder_resolves_to_canonical_path`.
- A parent step can resolve inside — `subdirectory_parent_component_can_resolve_inside_folder`.
- A parent escape fails — `rule_yaml_path_tests::parent_file_outside_folder_is_refused`.
- An inside symlink resolves to its target — `symlink_to_file_inside_folder_resolves_to_canonical_path`.
- An outside symlink fails — `symlink_to_file_outside_folder_is_refused`.
- A missing file gives a read error — `rule_yaml_path_tests::missing_file_reports_read_failure`.
- A missing folder gives a read error — `a_check_under_a_missing_folder_cannot_be_read`.
- A symlinked subfolder leading outside is outside the folder — `symlinked_subfolder_to_outside_is_refused`.

## rule_yaml_why

- Outside means outside the rule file's folder — `rule_yaml_why_cases`.
- A link, a change while open or a part that is not a folder gives `changed while it was opened` — `rule_yaml_why_cases`.
- More than one hard link is refused — `rule_yaml_why_cases`.
- A file that is not a regular file is named — `rule_yaml_why_cases`.
- Any other read failure gives `cannot read` with the port's reason — `rule_yaml_why_cases`.

## setup_heavier_hits

- Only added files with more setup than tests report at the first added line — `files_the_change_adds_to_with_more_setup_than_tests_are_hits`.
- Ties and test-heavy files give no hit — `files_the_change_adds_to_with_more_setup_than_tests_are_hits`.
- Empty files and roots without tests give no hit — `count_edges_without_tests_are_not_hits`, `files_the_change_adds_to_with_more_setup_than_tests_are_hits`.
- Shared setup paths are exempt — `files_the_change_adds_to_with_more_setup_than_tests_are_hits`.
- Outside matches are skipped and inside paths are relative to the folder — `files_the_change_adds_to_with_more_setup_than_tests_are_hits`.
- Hits appear in path order with both counts and no column — `files_the_change_adds_to_with_more_setup_than_tests_are_hits`.

## split_count_params

- Non-table or unserializable params fail — `bad_params_are_refused_with_the_first_check_that_fails`.
- Only setup-vs-tests is accepted and count errors come first — `bad_params_are_refused_with_the_first_check_that_fails`.
- Shared setup requires count mode — `bad_params_are_refused_with_the_first_check_that_fails`.
- Shared setup must be a list of strings — `bad_params_are_refused_with_the_first_check_that_fails`.
- A bad glob is named in the error — `a_bad_glob_is_refused_naming_the_glob`.
- No mode options leave params unchanged — `no_count_and_no_shared_setup_is_no_count_mode_and_the_params_unchanged`.
- Missing or empty shared setup exempts nothing — `count_without_shared_setup_or_with_an_empty_list_exempts_nothing`.
- Nonempty shared setup exempts only matching paths — `count_with_shared_setup_exempts_only_its_globs`.
- Count options are removed and other params survive — `count_mode_keeps_the_other_params_for_the_fill`.

## split_resolve_param

- Non-table or unserializable params and a missing resolve select no mode — `resolve_is_the_only_param`.
- A lone string resolve returns the config name — `resolve_is_the_only_param`.
- A non-string resolve fails before checking extra keys — `resolve_is_the_only_param`.
- Any extra param fails with its name — `resolve_is_the_only_param`.

## absent_at_base

- No rules give no runs or engines — `every_rule_is_findings_none`.
- Each rule keeps its place with empty findings and files, no count and no probed version — `every_rule_is_findings_none`.

## availability_from

- Present programs make the engine available — `each_present_engine_is_available`.
- A missing program stops lookup and the reason names it — `each_absent_engine_says_why`, `each_engine_looks_up_its_program`.
- Node engines need their own program before node — `node_engines_name_node_or_their_program`.
- Cargo alone does not supply cargo-clippy — `clippy_with_cargo_but_no_cargo_clippy_is_not_available`.
- Clippy needs cargo-clippy then clippy-driver — `clippy_without_driver_is_not_available`, `clippy_looks_up_both_programs_in_order_when_present`.
- Tessera keeps its no-adapter reason regardless of PATH — `tessera_is_not_available_whatever_is_on_path`.

## availability_in

- The supplied host checks availability in a folder that can supply a local program — `availability_in_finds_local_eslint`.
- An installed engine with a usable version is available — `shellcheck_entry_reports_sc2086_finding_and_missing_program`.
- An engine without an adapter is unavailable — `tessera_is_not_available_regardless_of_ts_on_path`.

## availability_with

- An absent program or adapter skips the probe — `availability_with_rows`.
- A tested version needs one probe — `availability_with_rows`.
- Older or newer versions without a known limitation remain available — `availability_and_a_check_agree_on_runnable_versions`.
- A failed or empty probe alone does not prevent a run — `availability_with_rows`.
- A version missing a required feature blocks both availability and the check — `availability_and_a_check_agree_on_missing_json1`.
- Missing programs return unavailable without probing — `a_missing_program_prevents_the_rule_version_probe`
- An insufficient version identifies the missing rule capability — `rule_availability_and_check_agree`
- A sufficient version allows the rule — `rule_availability_and_check_agree`

## base_checked

- No selected rules give no runs or engines — `no_rules_need_no_base_copy`.
- An unresolved rule folder fails every rule — `base_lookup_failures_stop_every_selected_rule`.
- An unresolved repository fails every rule — `base_lookup_failures_stop_every_selected_rule`.
- A rule folder outside the repository fails every rule — `base_lookup_failures_stop_every_selected_rule`.
- Failure to find the git top stops all rules — `base_lookup_failures_stop_every_selected_rule`.
- The folder must be under both resolved roots; the same relative-path check rejects an outside folder — `base_place_failures_stop_each_rule`.
- Revision lookup errors stop all rules — `base_place_failures_stop_each_rule`.
- An unknown base fails every rule without an exit code — `base_lookup_failures_stop_every_selected_rule`.
- Rename lookup errors stop all rules — `base_place_failures_stop_each_rule`.
- A checkout error cleans up the new copy and fails every rule — `base_copy_checkout_failure_and_existing_folder`.
- A pre-existing copy folder survives a failed check — `base_copy_checkout_failure_and_existing_folder`.
- A successful run uses the base contents and removes the copy — `base_copy_links_environment_runs_eslint_and_cleans_up`.
- A narrowed run includes the old name of a renamed file — `renamed_file_is_kept_under_its_base_path_when_only_covers_its_new_path`.

## BaseCopyGuard::new

- The guard starts with no owned folder and no links and writes to the sink it is given — `cleanup_stops_at_the_first_failed_link`, `guard_writes_a_failed_cleanup_as_one_line`.

## BaseCopyGuard::drop

- An unarmed guard leaves the folder alone — `base_copy_guard_removes_the_copy_and_never_follows_a_link`.
- Return and unwind remove the owned copy without following links — `base_copy_guard_removes_the_copy_and_never_follows_a_link`.
- Inaccessible copy metadata skips cleanup — `a_missing_copy_leaves_the_registered_link_alone`.
- A failed cleanup writes one line to the guard's sink (stderr in a run), and the guard ignores a failed write — `guard_writes_a_failed_cleanup_as_one_line`.

## base_only

- Empty selection stays unrestricted without a git lookup — `unrestricted_base_needs_no_rename_lookup`.
- A selected new path adds the old name — `renamed_file_is_kept_under_its_base_path_when_only_covers_its_new_path`.
- A selection without renames keeps its original paths — `base_run_lists_only_base_files_under_the_path`.
- A changes error stops narrowing — `a_changes_error_stops_narrowing`.

## change_of

- A repository lookup failure stops the change — `change_outside_a_repository_fails_before_revision_lookup`.
- A revision lookup error stops the change — `change_of_repo_errors`.
- An unknown revision fails without an exit code — `a_base_that_names_no_commit_is_failed_with_no_code`.
- A diff error stops the change — `a_diff_error_stops_the_change`.
- Tracked additions keep separate half-open ranges — `the_change_under_the_folder_is_its_added_lines_and_its_whole_untracked_files`.
- A listing error stops the change — `change_of_repo_errors`.
- Paths outside the folder drop out and results sort by relative path — `the_change_under_the_folder_is_its_added_lines_and_its_whole_untracked_files`.
- Rejected tracked and untracked paths drop out before reading — `a_path_keep_rejects_is_absent_and_its_contents_are_never_read`.
- Untracked links and files below links drop out — `an_untracked_symlink_and_what_lies_under_one_are_skipped`.
- An unreadable accepted file fails the check — `a_path_keep_rejects_is_absent_and_its_contents_are_never_read`.
- Untracked binary files drop out — `the_change_under_the_folder_is_its_added_lines_and_its_whole_untracked_files`.
- Empty untracked files have no ranges — `the_change_under_the_folder_is_its_added_lines_and_its_whole_untracked_files`.
- Untracked text covers every line including an unterminated last line — `the_change_under_the_folder_is_its_added_lines_and_its_whole_untracked_files`.
- An exclusive end above u32 fails the check — `untracked_range_end_cases`.

## check_host

- The callback receives fresh counters, no restriction and the supplied base; lookup and execution use the supplied processes and search path — `check_host_uses_supplied_processes_and_environment`.
- Production lookup and execution use the installed programs — `shellcheck_entry_reports_sc2086_finding_and_missing_program`.

## check_run

- A completed run returns unchanged output and counts answering records plus stderr — `only_answering_records_and_stderr_count_and_output_comes_back_unchanged`.
- Other checks' records do not count — `an_unanswered_record_is_not_counted`.
- Unicode characters count once — `a_non_ascii_character_counts_once`.
- An invalid byte counts as one replacement character — `an_invalid_utf8_byte_counts_once`.
- Empty output sets the count to zero — `empty_output_counts_zero`.
- A missing program leaves the count unset — `a_program_not_found_leaves_the_count_and_is_not_available`.
- A spawn failure preserves the previous count — `a_program_that_could_not_run_leaves_the_count_and_failed`.

## checked_files

- A no-files run reports an empty list — `checked_files_cases`.
- An unavailable engine reports an empty list — `checked_files_cases`.
- ShellCheck uses only the scoped script listing — `checked_files_cases`, `shellcheck_checked_files_are_scoped_per_rule`.
- Cargo audit uses Cargo.lock even without a listing — `checked_files_cases`.
- A missing required listing stays unknown even when narrowed — `checked_files_cases`.
- The rule scope and engine filter both apply — `checked_files_cases`.
- Results sort and drop duplicates — `checked_files_cases`.
- Ruff widens eligible files to their folder but not prefix siblings — `checked_files_cases`.
- Clippy widens a source to its package — `checked_files_cases`.

## checked_out

- The repository port supplies tracked states — `checked_out_cases`.
- Empty listings stay empty — `checked_out_cases`.
- Checked-out paths keep listing order regardless of kind — `checked_out_cases`.
- Missing and left-out paths drop out — `checked_out_cases`.

## clippy_conf_free

- Files detects `clippy.toml` in a package folder or an ancestor — `true_only_when_metadata_reads_and_no_package_folder_or_ancestor_holds_a_conf_file`.

## command_words

- Empty or whitespace-only commands give no words — `a_command_is_split_as_clang_splits_it`.
- Whitespace outside quotes separates words — `a_command_is_split_as_clang_splits_it`.
- Quoted parts join adjacent text and empty quoted words survive — `a_command_is_split_as_clang_splits_it`.
- Unclosed quotes keep the remaining text — `a_command_is_split_as_clang_splits_it`.
- Unix single quotes preserve literal text — `a_command_is_split_as_clang_splits_it`.
- Unix backslashes escape the next character outside single quotes — `a_command_is_split_as_clang_splits_it`.
- A final Unix escape without a character disappears — `a_command_is_split_as_clang_splits_it`.
- Windows treats single quotes and ordinary backslashes literally — `a_command_is_split_as_clang_splits_it`.
- Paired backslashes before a Windows quote halve and let the quote act — `a_command_is_split_as_clang_splits_it`.
- An odd remaining backslash makes the Windows quote literal — `a_command_is_split_as_clang_splits_it`.
- Doubled quotes inside Windows quotes give one literal quote — `a_command_is_split_as_clang_splits_it`.

## compile_database

- Only compile_commands.json and compile_flags.txt match at any depth — `a_compile_database_entry_is_written_in`.
- Prefixes, suffixes and matching parent names do not count — `a_compile_database_entry_is_written_in`.

## counted_chars

- Whole-output engines count stdout and stderr characters — `counted_chars_by_engine_and_command`.
- Ordinary Ruff selection counts all stdout — `counted_chars_by_engine_and_command`.
- Project Ruff and extended selection count only answering records — `counted_chars_by_engine_and_command`.
- Record-filtering engines add all stderr to the answering stdout count — `counted_chars_by_engine_and_command`.
- Stylelint counts its stderr report and ignores stdout — `counted_chars_by_engine_and_command`.
- Invalid UTF-8 counts through replacement characters — `an_invalid_utf8_byte_counts_once`.

## covers

- A path covers itself — `an_entry_covers_itself_and_what_lies_under_it`.
- A folder covers direct and nested children — `an_entry_covers_itself_and_what_lies_under_it`.
- A prefix sibling or ancestor is outside the entry — `an_entry_covers_itself_and_what_lies_under_it`.

## engine_hits

- A folder error stops an otherwise available engine — `an_unresolved_folder_fails_an_available_engine`.
- Unavailability takes precedence over the folder error — `an_unresolved_folder_leaves_absent_engines_and_tessera_not_available`.
- Missing programs stop before execution — `an_absent_engine_is_not_on_path_naming_unavailables_program_and_nothing_runs`.
- Tessera never runs even with programs present — `tessera_is_not_available_even_with_everything_on_path_and_runs_nothing`.
- ShellCheck uses the repository script listing — `shellcheck_entry_reports_sc2086_finding_and_missing_program`.
- Adapter failures propagate — `ruff_and_swiftlint_go_to_their_flows`, `clippy_goes_to_its_adapter_which_finds_no_cargo_toml`, `ast_grep_goes_to_its_adapter_which_cannot_read_the_rule_yaml`.

## engine_hits_with

- A ready rule returns the adapter result — `base_contract_engine_hits`, `ruff_and_swiftlint_go_to_their_flows`.
- Only ShellCheck consults the supplied script lister — `scripts_settle_before_shellcheck_availability_and_other_engines_skip_the_lister`.
- A missing required base stops before lookup — `base_contract_engine_hits`.
- A missing dependency stops before the folder error — `eslint_without_node_is_not_on_path_naming_node`.
- Version checks follow file selection, base and lookup — `a_probed_version_settles_after_no_file_base_and_lookup`.

## engine_keep

- Clang-tidy selects C-family sources — `engine_keep_cases`.
- PMD selects Java — `engine_keep_cases`.
- Mypy selects Python including stubs — `engine_keep_cases`.
- Detekt selects Kotlin — `engine_keep_cases`.
- Dart selects Dart sources — `engine_keep_cases`.
- PHPStan selects PHP — `engine_keep_cases`.
- Actionlint selects workflows — `engine_keep_cases`.
- SQLFluff selects SQL sources — `engine_keep_cases`.
- Hadolint selects Dockerfiles — `engine_keep_cases`.
- Yamllint selects YAML — `engine_keep_cases`.
- Vale selects supported prose formats — `engine_keep_cases`.
- Stylelint selects CSS — `engine_keep_cases`.
- Markdownlint selects Markdown — `engine_keep_cases`.
- Cargo metadata selects Cargo.toml — `engine_keep_cases`.
- Swift package selects Package.swift — `engine_keep_cases`.
- Other engines have no selector here — `engine_keep_cases`.

## engine_listed

- No folder skips listing — `engine_listed_cases`.
- A different engine skips listing — `engine_listed_cases`.
- A listing error leaves the rule undecided — `engine_listed_cases`.
- An in-scope file lets the run proceed — `engine_listed_cases`.
- Empty or out-of-scope listings give NoFiles — `engine_listed_cases`.

## engine_reads

- Actionlint reads workflow settings — `each_reader_returns_its_own_inputs`.
- Ast-grep reads its project config — `each_reader_returns_its_own_inputs`.
- Cargo audit reads audit settings — `each_reader_returns_its_own_inputs`.
- Cargo metadata reads Cargo inputs — `each_reader_returns_its_own_inputs`.
- Clippy reads package manifests — `each_reader_returns_its_own_inputs`.
- Dart discovers package and analysis files — `dart_reads_the_package_and_analysis_options`.
- ESLint reads its config — `each_reader_returns_its_own_inputs`.
- Git reads repository settings — `each_reader_returns_its_own_inputs`.
- Gitleaks reads its ignore file — `each_reader_returns_its_own_inputs`.
- Golangci-lint reads project settings — `each_reader_returns_its_own_inputs`.
- Hadolint reads Docker lint settings — `rule_reads_discovers_engine_configs_without_explicit_config`.
- Markdownlint reads applicable configs — `each_reader_returns_its_own_inputs`.
- Mypy reads Python type-checker settings — `rule_reads_discovers_engine_configs_without_explicit_config`.
- PHPStan reads its project config — `each_reader_returns_its_own_inputs`.
- Pylint reads its rc file — `each_reader_returns_its_own_inputs`.
- RuboCop reads its config — `each_reader_returns_its_own_inputs`.
- Ruff reads its settings — `each_reader_returns_its_own_inputs`.
- SQLFluff reads its config — `each_reader_returns_its_own_inputs`.
- Stylelint reads its config — `each_reader_returns_its_own_inputs`.
- SwiftLint reads its config — `each_reader_returns_its_own_inputs`.
- Vale reads its config — `each_reader_returns_its_own_inputs`.
- Yamllint reads its config — `each_reader_returns_its_own_inputs`.
- Engines without a reader add no paths — `rule_reads_shellcheck_ignores_local_rc_and_sourced_files`.

## EnginePorts

- `memo` holds one command's probe results; two port bundles with separate memos each probe their own version — `independent_ports_probe_their_own_versions`.
- Environment reads come from `EnginePorts.vars` — `run_cargo_audit_uses_the_supplied_home_and_database`, `run_hadolint_uses_the_supplied_variables_and_config`.

## engine_version

- An entry without a probe runs nothing — `an_entry_with_no_probe_gives_none_and_runs_nothing`.
- The probe uses the program, folder and engine arguments — `the_probe_is_the_program_and_its_args_in_the_folder_and_its_word_is_the_version`, `swiftlint_is_probed_with_its_own_args`.
- A wrapper modifies the probe command — `the_probe_command_is_wrapped_when_the_probe_has_a_wrap`.
- Failure to run gives no version — `a_probe_that_cannot_run_gives_none`.
- A failed or unreadable response gives no version — `a_probe_that_fails_or_prints_no_version_gives_none`.
- Probing preserves the check count — `the_probe_leaves_the_count_as_it_was`.

## engine_versions

- An empty rule file lists no engines — `each_engine_once_in_first_appearance_order_with_one_probe_each`.
- Distinct engines appear once in first-use order — `each_engine_once_in_first_appearance_order_with_one_probe_each`.
- Missing programs and adapters have no version or probe — `an_absent_engine_and_tessera_are_none_with_no_probe_run`.
- An unresolved folder skips every probe — `an_unresolved_folder_gives_every_engine_none_with_no_probe_run`.
- A failed probe loses only that engine's version — `a_probe_that_fails_gives_none_for_its_engine_only`.
- Probes leave the check count alone — `the_probes_leave_the_count_untouched`.

## entry_of

- Each engine maps to its own entry and serialized name — `entry_of_maps_every_engine_to_its_named_entry`.

## EnvVars::get

- The first value whose name matches is returned — `get_finds_the_first_value_by_name`.
- A missing name gives None — `get_finds_the_first_value_by_name`.
- Name matching ignores ASCII case on Windows only — `get_finds_the_first_value_by_name`.

## EnvVars::iter

- Every pair is given in stored order — `iter_gives_every_pair_in_order`.
- An empty snapshot gives nothing — `iter_gives_every_pair_in_order`.

## failed

- The supplied text becomes stderr with no exit code — `the_text_is_the_failure_with_no_exit_code`.

## files_in_folder

- A listing failure remains distinct from no repository — `files_in_folder_distinguishes_listing_failure_from_no_repository`.
- A missing listing stays unknown — `no_file_rules_outside_a_repository_settles_nothing`.
- Regular tracked and untracked files in the folder remain — `no_file_rules_lists_the_rule_folder_without_running_engines`.
- A symlinked folder cannot supply a regular file — `files_in_folder_excludes_files_under_a_symlinked_folder`.

## findings_from

- Scoped hits keep order, rule fields, location and message — `with_no_only_every_hit_the_rule_applies_to_is_a_filled_finding_in_hit_order`.
- Kit ownership overrides the repository owner — `with_no_only_every_hit_the_rule_applies_to_is_a_filled_finding_in_hit_order`.
- Missing ownership stays absent — `a_file_with_no_owner_anywhere_has_none`.
- A file selection keeps only named paths — `only_keeps_just_the_listed_paths`.
- A folder selection includes descendants — `a_folder_entry_keeps_direct_and_nested_hits`.
- A prefix sibling is not a descendant — `a_folder_entry_does_not_keep_a_prefix_sibling`.
- Neither file nor folder selection overrides rule scope — `a_folder_entry_still_respects_rule_exclusions`, `a_path_in_only_that_the_rule_does_not_apply_to_is_still_dropped`.
- Line zero becomes absent — `a_hit_on_line_zero_gives_a_finding_with_no_line`.
- An absent line stays absent — `a_hit_with_no_line_gives_a_finding_with_no_line`.

## flow_ready

- No matching file stops before the base requirement — `base_contract_engine_hits`.
- A required base must be present before lookup — `base_contract_engine_hits`.
- A missing program or dependency stops before version checks — `a_probed_version_settles_after_no_file_base_and_lookup`, `eslint_without_node_is_not_on_path_naming_node`.
- A missing adapter wins over a folder error — `an_unresolved_folder_leaves_absent_engines_and_tessera_not_available`.
- A folder error bypasses version restrictions — `flow_ready_returns_the_folder_or_its_stop`.
- A known missing feature blocks the rule — `flow_ready_returns_the_folder_or_its_stop`.
- Older or unread versions without a known limitation return the folder — `flow_ready_returns_the_folder_or_its_stop`.
- No probe record permits a ready rule — `base_contract_engine_hits`.

## flowed

- A rule uses its own runner and count without changing the outer count — `flowed_gives_the_hits_and_the_count_of_the_rules_own_check_run`.
- A flow with no check returns hits with no count — `flowed_gives_the_hits_and_the_count_of_the_rules_own_check_run`.
- A stop after a check retains its count — `flowed_gives_the_hits_and_the_count_of_the_rules_own_check_run`.

## folder_files

- Empty listings give no files — `nothing_listed_gives_nothing`.
- Untracked paths become folder relative — `an_untracked_file_in_the_folder_is_kept`.
- Tracked paths precede untracked paths — `tracked_files_come_first_then_untracked`.
- Outside paths and prefix siblings drop out — `an_untracked_path_outside_the_folder_is_dropped`.
- Repeated paths appear only once — `a_path_in_both_listings_appears_once`.
- Trailing slashes mark directories, not files — `a_directory_entry_is_dropped_and_a_file_under_that_folder_is_kept`.

## git_stop

- Unavailable git missing from PATH gives NotOnPath — `git_stop_reads_each_error_as_its_stop`.
- Unavailable git found on PATH fails without a code — `git_stop_reads_each_error_as_its_stop`.
- Command failures preserve the message and optional status without lookup — `git_stop_reads_each_error_as_its_stop`.
- A non-working copy fails without a code — `git_stop_reads_each_error_as_its_stop`.
- RepoError::Stopped is Failed with no exit code and its message — `git_stop_reads_each_error_as_its_stop`.
- Failed's stderr is RepoError's message whole, signal text included; nothing is cut or reworded — `git_stop_reads_each_error_as_its_stop`.

## group_threshold

- An unresolved folder gives no config — `the_first_pending_threshold_setter_gives_the_pass_its_folder`.
- No pending threshold setter gives no config — `the_first_pending_threshold_setter_gives_the_pass_its_folder`.
- The first pending setter supplies the group config — `the_first_pending_threshold_setter_gives_the_pass_its_folder`.
- An invalid threshold gives no config — `a_bad_pending_threshold_gives_no_group_config`.
- On a config write failure, `hits_clippy` returns `Failed` with the reason before any command runs — `a_config_write_failure_is_failed_with_the_reason_and_nothing_runs`.

## groups_of

- No rules give no groups — `groups_of_cases`.
- Compatible rules share across an intervening separate rule — `groups_of_cases`.
- A lone threshold rule stays alone — `groups_of_cases`.
- An unresolved folder separates a shared threshold rule — `groups_of_cases`.
- Without shared thresholds no metadata is needed — `a_threshold_rule_shares_clippys_pass_only_when_the_repository_has_no_clippy_conf`.
- A config-free repository permits threshold sharing — `a_threshold_rule_shares_clippys_pass_only_when_the_repository_has_no_clippy_conf`.
- Failed metadata separates the threshold rule — `a_threshold_rule_shares_clippys_pass_only_when_the_repository_has_no_clippy_conf`.

## has_lock

- Files checks `Cargo.lock` without following links — `has_lock_cases`.

## head_top_forms

- The original path comes first without duplicates — `a_top_is_named_by_each_form_a_tool_may_write`.
- A verbatim Windows disk path also has a plain form — `a_top_is_named_by_each_form_a_tool_may_write`.
- Only macOS adds an alias below /private — `a_top_is_named_by_each_form_a_tool_may_write`.
- /private itself has no alias — `a_top_is_named_by_each_form_a_tool_may_write`.

## hits_clippy

- The workspace root is canonicalized with `resolve_dir` — `clippy_workspace_member_finding_is_relative_to_rule_folder`.

## holds_go

- The walk uses `Files::list` — `holds_go_cases`.
- The walk never follows a link into a folder — `holds_go_cases`.

## in_scope

- Empty selection accepts any path the rule covers — `rule_and_only_must_both_cover_the_path`.
- Any covering selection entry suffices — `rule_and_only_must_both_cover_the_path`.
- A nonmatching selection rejects an applicable path — `rule_and_only_must_both_cover_the_path`.
- Selection cannot override rule scope — `rule_and_only_must_both_cover_the_path`.

## is_binary_span

- Empty input and text without NUL are not binary — `only_a_nul_in_the_first_8000_bytes_marks_binary`.
- NUL at the first or 8000th byte marks binary — `only_a_nul_in_the_first_8000_bytes_marks_binary`.
- NUL at byte 8001 does not count — `only_a_nul_in_the_first_8000_bytes_marks_binary`.

## is_regular_file

- A linked ancestor cannot supply a file — `the_top_and_parent_steps_are_not_files_below_the_top`.
- A path outside the top is rejected — `regular_file_outside_top_returns_false`.
- The top itself and parent steps are rejected — `the_top_and_parent_steps_are_not_files_below_the_top`.
- A regular file directly or deeper below the top qualifies — `regular_file_returns_true`, `regular_file_in_real_subfolder_returns_true`.
- A directory does not qualify — `directory_returns_false`.
- Missing metadata rejects the path — `missing_path_returns_false`.
- A file link or dangling link is rejected — `symlink_to_file_returns_false`, `dangling_symlink_returns_false`.
- An intermediate link rejects the path — `regular_file_below_symlinked_folder_returns_false`.

## kept_by

- An engine selector takes priority — `kept_by_cases`.
- Clippy keeps Rust sources — `kept_by_cases`.
- Ruff keeps Ruff inputs including pyproject.toml — `kept_by_cases`.
- Pylint keeps Python and stubs but not notebooks — `kept_by_cases`.
- Vulture keeps Python but not stubs — `kept_by_cases`.
- Remaining engines keep every path — `kept_by_cases`.

## known_advisory

- Files lists the `crates` and `rust` collections — `known_advisory_cases`.

## line_count_of

- Empty input has zero lines — `counts_newlines_and_an_unterminated_last_line`.
- Each newline counts even on a blank line — `counts_newlines_and_an_unterminated_last_line`.
- CRLF counts once — `counts_newlines_and_an_unterminated_last_line`.
- Only a nonempty unterminated tail adds one line — `counts_newlines_and_an_unterminated_last_line`.

## link_beside_top

- A top without a parent or file name needs no links — `a_top_without_a_parent_needs_no_links`.
- A copy without a parent needs no links — `sibling_listing_cases`.
- An unlistable parent stops linking before any link is made — `an_unlistable_parent_stops_linking`.
- Any Files listing error fails the run with the parent and reason, without partial links — `sibling_listing_cases`.
- Siblings are linked except the top, `base` and missing targets — `siblings_beside_the_top_are_linked_but_not_the_top_base_or_missing`.
- Clippy can reach a path dependency beside the top — `clippy_base_run_reaches_a_path_dependency_beside_the_top`.
- A blocked sibling stops linking and keeps prior links for cleanup — `a_blocked_sibling_keeps_prior_links`.
- An unlistable parent fails every base rule without an exit code and the copy is cleaned up — `an_unlistable_sibling_parent_fails_every_base_rule_and_cleans_up`.

## link_head_entries

- An ignored-list error stops linking — `an_ignored_listing_failure_stops_linking`.
- A nested-repository lookup error stops linking — `pin_lookup_stops_before_linking`.
- A populated base entry survives unchanged — `base_copy_links_environment_runs_eslint_and_cleans_up`.
- An empty checkout folder can receive a nested repository link — `base_copy_links_environment_runs_eslint_and_cleans_up`.
- An unreadable directory counts as occupied — `an_unreadable_base_directory_is_occupied`.
- Missing head targets are skipped — `missing_nested_repository_is_not_linked_in_the_base_copy`, `windows_missing_nested_repository_is_not_linked_in_the_base_copy`.
- Compile databases are rewritten into the copy — `compile_database_is_rewritten_so_the_base_run_reads_the_base_header`.
- A rewrite failure stops the run — `an_unreadable_compile_database_fails_every_rule`.
- A regular Cargo.lock gets its own copy — `an_ignored_lockfile_is_independent_of_the_head`.
- A copy error stops linking — `a_blocked_destination_stops_copying_or_linking`.
- Other entries link to the head and cleanup preserves their targets — `base_copy_links_environment_runs_eslint_and_cleans_up`, `windows_base_links_are_a_junction_and_a_hard_link_and_the_copy_is_removed`.
- A link error stops the run — `a_blocked_destination_stops_copying_or_linking`.

## link_into

- Missing parents are made and the link reads through to its target — `link_into_cases`.
- An empty checkout folder gives way to a link — `link_into_cases`.
- Nonempty folders, existing files and blocked parents prevent linking without losing contents — `link_into_cases`.

## link_plan

- Ignored entries precede nested repositories in input order — `the_plan_keeps_each_entry_nothing_holds_or_shadows`.
- A trailing slash drops out and an empty result is skipped — `the_plan_keeps_each_entry_nothing_holds_or_shadows`.
- Held entries drop out without shadowing their children — `the_plan_keeps_each_entry_nothing_holds_or_shadows`.
- Earlier entries suppress duplicates and descendants — `the_plan_keeps_each_entry_nothing_holds_or_shadows`.
- Prefix siblings remain separate — `the_plan_keeps_each_entry_nothing_holds_or_shadows`.

## listed_in_folder

- A failed repository top lookup gives no listing when Files finds no `.git` entry here or above — `listed_in_folder_states`, `stop_unless_outside_repository_requires_git_and_no_dotgit_above_or_here`.
- With a `.git` entry here or above, the top failure propagates even for NotAWorkingCopy — `listed_in_folder_states`, `stop_unless_outside_repository_requires_git_and_no_dotgit_above_or_here`.
- A tracked listing failure propagates — `listed_in_folder_states`.
- An untracked listing failure propagates — `listed_in_folder_states`.
- The repository top anchors checked-out and untracked paths in the requested folder — `no_file_rules_lists_the_rule_folder_without_running_engines`.

## make_base_copy

- A checkout lives under `base` in a new temp folder that Files makes as `cctao-base-<pid>-<n>` — `base_copy_links_environment_runs_eslint_and_cleans_up`, `base_copy_checkout_failure_and_existing_folder`.
- Cleanup is armed before checkout — `make_base_copy_arms_cleanup_before_checkout`.
- An existing folder with the next name is skipped and left whole; the copy takes the following number — `base_copy_checkout_failure_and_existing_folder`.
- A temp-folder failure reads `cannot make the base copy: <Files error>` — `base_copy_checkout_failure_and_existing_folder`.
- A checkout failure names the owned folder and leaves it guarded for cleanup — `make_base_copy_arms_cleanup_before_checkout`, `base_copy_checkout_failure_and_existing_folder`.

## manifest_walk

- Each local package is read once, breadth-first — `manifest_walk_tests::periphery_tidy_self_dependency`, `manifest_walk_tests::periphery_tidy_top_local_remote`, `local_deps_cycle_builds_cleanly`.
- A remote dependency is NotAvailable — `manifest_walk_tests::periphery_tidy_top_local_remote`, `local_deps_nested_remote_is_not_available`.
- A local path that resolves outside the top is NotAvailable — `local_deps_outside_repo_is_not_available`.

## moved_args

- Attached path flags keep their longest matching prefix — `paths_under_the_head_are_moved_and_the_rest_kept`
- A separate flag consumes its next value even for flags spelled with equals — `paths_under_the_head_are_moved_and_the_rest_kept`
- A trailing flag remains unchanged — `paths_under_the_head_are_moved_and_the_rest_kept`
- Absolute operands and the named relative source move under the copy — `paths_under_the_head_are_moved_and_the_rest_kept`
- External paths, unrelated relative operands and ordinary options stay put — `paths_under_the_head_are_moved_and_the_rest_kept`
- Slash flags apply only in Windows mode — `paths_under_the_head_are_moved_and_the_rest_kept`
- Windows output flags move attached paths but do not consume separate values — `paths_under_the_head_are_moved_and_the_rest_kept`

## moved_path

- An empty path has no replacement — `a_path_under_a_head_is_named_under_the_copy`
- A head root becomes the copy root — `a_path_under_a_head_is_named_under_the_copy`
- Any listed head contributes its relative suffix — `a_path_under_a_head_is_named_under_the_copy`
- Relative paths start at the folder and parent steps stop at root — `a_path_under_a_head_is_named_under_the_copy`
- Outside paths and prefix lookalikes have no replacement — `a_path_under_a_head_is_named_under_the_copy`

## narrow_keep

- SwiftLint and Periphery keep Swift files — `narrow_keep_cases`
- Golangci-lint keeps Go files — `narrow_keep_cases`
- RuboCop and ESLint use their own file predicates — `narrow_keep_cases`
- Cargo Audit keeps only Cargo.lock at any depth — `narrow_keep_cases`
- Other engines use their ordinary file filter — `narrow_keep_cases`

## narrow_paths

- Files identifies a folder entry by kind `Folder` — `narrow_paths_cases`.
- A failed read is not a folder — `narrow_paths_cases`.

## narrows

- A capable engine normally narrows — `narrows_cases`
- Engines without narrowing support never narrow — `narrows_cases`
- Pylint checks that run apart do not narrow — `narrows_cases`
- Ast-grep count mode does not narrow — `narrows_cases`
- Gitleaks keeps the full scope when selected paths hold settings — `gitleaks_subfolder_ignore_does_not_hide_findings`

## no_file_listed

- Ruff does not request a script list — `no_file_listed_cases`
- No in-scope script supplies a no-files reason — `no_file_rules_listed_cases`
- A matching script, failed listing or absent folder gives no reason — `no_file_rules_listed_cases`
- An engine with a source filter reports missing matching sources — `no_file_rules_lists_the_rule_folder_without_running_engines`
- Cargo Audit reports a missing lock file — `missing_lock_precedes_missing_engine`

## no_file_match

- One matching file suffices — `paths_matching_one_file_match`
- Untracked files count — `a_rule_matching_only_an_untracked_file_is_not_flagged`
- Ignored files absent from the listing do not count — `a_rule_matching_only_an_ignored_file_is_flagged`
- No matching path flags the rule — `paths_matching_no_file_match_nothing`
- Excluded files do not count — `a_file_its_exclude_removes_is_not_a_match`
- Outside-kit rules omit the named kits — `a_file_only_in_an_outside_kit_is_not_a_match`
- Included kits restrict matches — `a_kit_limits_the_files_that_match`
- An unrestricted rule matches any file — `a_rule_with_no_paths_matches_any_file`
- No rule matches an empty listing — `no_files_match_nothing`

## no_file_rules

- The check accepts the caller’s ports and uses the rule folder for path and engine-specific listings — `no_file_rules_lists_the_rule_folder_without_running_engines`
- A failed repository listing does not establish missing files — `no_file_rules_outside_a_repository_settles_nothing`
- An unresolved rule folder supplies no listing — `unresolved_rule_folder_settles_nothing`

## no_file_rules_listed

- Refused rules are omitted before listing scripts — `no_file_rules_listed_cases`
- A rule whose outside kit sits at `**` gets the no-match reason without a listing — `outside_kit_excluding_every_path_needs_no_listing`
- Missing path matches take precedence over engine-specific reasons — `no_file_rules_listed_cases`
- Matching paths can still lack a file the engine checks — `no_file_rules_listed_cases`
- A matching engine file leaves the rule out — `no_file_rules_listed_cases`
- An unknown listing or failed script lookup proves no absence — `no_file_rules_listed_cases`
- Base-only rules participate in rule-file order — `no_file_rules_listed_cases`

## no_file_under

- Empty selection never rules out the folder — `no_file_under_cases`
- A selected file or descendant must also match the rule — `no_file_under_cases`
- Missing paths and partial component matches do not count — `no_file_under_cases`
- Ordinary engines require a file their filter keeps — `no_file_under_cases`
- A known script list limits ShellCheck candidates — `no_file_under_cases`
- Unknown scripts leave all scoped candidates eligible — `no_file_under_cases`
- Embedded and filled ast-grep languages filter the candidates — `no_file_under_cases`
- Missing folders, invalid count parameters and failed substitution leave candidates eligible — `no_file_under_cases`
- Repository YAML read through Files filters the candidates — `no_file_under_cases`, `repository_yaml_limits_selected_files`
- A hard-linked repository YAML leaves candidates eligible — `no_file_under_cases`
- Unreadable YAML leaves candidates eligible — `unreadable_yaml_keeps_candidates_eligible`

## no_script

- An in-scope script allows the rule — `scripts_in_scope_are_not_stopped`
- Empty and out-of-scope script lists give NoFiles — `scripts_in_scope_are_not_stopped`

## not_available_cause_of

- Missing required programs and missing helpers have different causes — `each_stop_maps_to_its_cause`
- Unknown checks and absent Cargo projects retain their own causes — `each_stop_maps_to_its_cause`
- Unlisted checks and generic unavailability map to Other — `each_stop_maps_to_its_cause`
- Failure and NoFiles have no availability cause — `each_stop_maps_to_its_cause`

## not_on_path_why

- The reason names the program missing from PATH — `the_why_names_the_missing_program`

## not_unicode_path

- A non-Unicode unit separates the supplied prefix and suffix — `phpstan_config_refuses_a_path_not_utf8`

## operand

- Absolute paths and a single dot pass through — `operand_cases`
- Other relative paths get a dot-slash prefix even when option-shaped — `operand_cases`

## options_files

- The nearest `analysis_options.yaml` at or above the rule's folder governs it — `options_files_cases` (nearest governing file).
- Each governing file gets its own chain, the nearest first, then nested files in path order — `options_files_cases` (nested path order and hidden folder).
- The walk skips folders whose names start with a dot — `options_files_cases` (nested path order and hidden folder).
- The walk visits each resolved folder once, even through a link — `options_files_cases` (linked folder walked once).
- Each chain lists includes depth first and the governing file last — `options_files_cases` (relative include first).
- An include cycle adds each file only once per chain — `options_files_cases` (include cycle).
- A relative include outside the repository top gives `Failed` naming the file — `options_files_cases` (outside top).
- An include that resolves to a folder outside the repository top gives `Failed` naming the folder — `options_files_cases` (folder include outside top).
- On Unix, a linked folder whose options file resolves outside the repository top gives `Failed` with the resolved path in `(read as …)` — `dart_symlinked_folder_outside`.
- A declared `package:` include may resolve outside the repository top — `options_files_cases` (declared package outside top).
- A missing package config gives `NotAvailable` with the `dart pub get` remedy — `options_files_cases` (missing package config).
- An include that cannot be resolved gives `NotAvailable` naming the include and the reason — `options_files_cases` (unreadable include).
- A permission error looking up `analysis_options.yaml` gives `NotAvailable` before the walk starts — `options_files_cases` (unreadable folder).
- If `resolve_dir` fails on the rule's folder after the ancestor lookup, `NotAvailable` reports `cannot list the folder` with the path and reason — `options_files_cases` (resolve top folder fails).
- If `resolve_dir` fails on a nested folder, `NotAvailable` reports `cannot list the folder` with the nested folder that failed (not its parent) and the reason — `options_files_cases` (resolve nested folder fails).
- On Unix, a folder that resolves but cannot be listed gives `NotAvailable` with `cannot list the folder` and its path — `dart_unlistable_folder`.

## outside

- The outside-folder refusal identifies the check — `the_refusal_names_the_check`

## own_copy

- A root or nested Cargo.lock needs its own copy — `a_cargo_lock_entry_is_copied`
- Other names including near matches do not — `a_cargo_lock_entry_is_copied`

## package_cmd

- Manifests are canonicalized with `resolve_file` — `package_cmd_cases`.

## package_cut

- No selection preserves all files — `package_cut_cases`
- Clippy uses the nearest listed manifest including nested packages — `package_cut_cases`
- Without a manifest Clippy groups files together — `package_cut_cases`
- A folder or several selections can cover multiple packages in file order — `package_cut_cases`
- A Go file selects its direct folder including the root but not subfolders — `package_cut_cases`
- A Go folder includes descendants and an unmatched path keeps nothing — `package_cut_cases`
- Ruff widens a source to its folder tree and a root source to everything — `package_cut_cases`
- A named non-source does not widen Ruff's selection — `package_cut_cases`
- Other engines keep only selected paths — `package_cut_cases`

## package_root

- The nearest folder at or below the top holding a regular `Package.swift` wins — `package_root_tests::nearest`, `package_root_tests::at_top`.
- The search never goes above the top — `package_root_tests::above_top`, `package_root_tests::absent`.
- A `Package.swift` folder does not count — `package_root_tests::skips_folder`.

## parse_failed

- Engine stderr takes priority and preserves the exit code — `the_engines_stderr_is_the_failure_text_when_it_wrote_any`
- Empty stderr falls back to the parser error — `with_no_stderr_the_parsers_why_is_the_failure_text`
- Invalid stderr bytes are replaced — `stderr_that_is_not_utf8_is_read_lossily`

## paths_given

- Without a listing all requested paths remain — `paths_given_cases`
- Listed files and containing folders stay in request order — `paths_given_cases`
- Missing files and prefix lookalikes drop out — `paths_given_cases`
- Empty selections or empty known listings give no paths — `paths_given_cases`

## pick_at

- The first exact selector wins including Ruff extend-select — `an_arg_pick_is_the_first_argument_joining_flag_and_check`
- Other checks and partial selectors do not match — `an_arg_pick_does_not_match_another_check_or_a_prefix_of_it`
- A helper command has no selector — `a_helper_command_has_no_pick`
- Clippy selects its warning even after package options — `clippy_picks_its_warn_argument`, `a_narrowed_clippy_run_keeps_its_packages_ahead_of_the_union`
- A file selector points just after its option — `a_file_pick_is_the_argument_after_the_option_whatever_the_check`
- A missing or trailing file option gives no index — `a_file_pick_without_the_option_is_none`, `a_file_pick_with_nothing_after_the_option_is_none`
- Engines without a selector never pick — `no_pick_never_has_an_index`

## printed_start

- Nonempty stderr wins — `stderr_is_quoted_when_it_is_not_empty`
- Otherwise stdout supplies the quote — `stdout_is_quoted_when_stderr_is_empty`
- Two empty streams give empty text — `both_empty_quote_nothing`
- At most the first 200 bytes are decoded — `the_quote_is_cut_at_200_bytes`
- Byte 200 is included and a split character becomes a replacement character — `the_byte_limit_can_split_a_character`

## probed_version

- A PATH program supplies its reported version — `run_rules_versioned_at_reports_engines`
- A folder-local executable can supply the probe — `availability_in_finds_local_eslint`
- Within one command's memo, an engine and canonical executable reuse the first version or absence — `probes_cache_versions_and_failures_by_canonical_executable`
- Two port bundles with separate memos each probe their own version, even when the first probe gave none — `independent_ports_probe_their_own_versions`
- Different resolved executables get distinct probes — `probes_cache_versions_and_failures_by_canonical_executable`
- Failed lookup or canonicalization uses the unresolved path — `unresolved_cargo_does_not_mask_a_later_resolved_probe`

## proc_error_copy

- NotFound retains the program — `not_found_keeps_its_program`
- Spawn retains program, error kind and message — `spawn_keeps_its_program_and_the_io_errors_kind_and_message`
- OS errors preserve their text — `spawn_from_an_os_error_keeps_its_words`
- Timeouts retain the program and duration — `timed_out_keeps_its_program_and_after`

## program_for

- Only an executable local eslint overrides the bare program — `program_for_cases`.
- An executable local ESLint wins including a Unix symlink — `program_for_prefers_a_local_eslint`
- A missing folder, missing program or non-executable file uses the bare name — `program_for_prefers_a_local_eslint`
- Other engines ignore local programs — `program_for_prefers_a_local_eslint`

## ran

- The host receives the given command — `the_host_runs_the_cmd_it_is_given`
- Any exit status returns the output — `any_exit_code_passes_the_output_through`
- NotFound names the missing program — `a_program_not_found_is_not_on_path_naming_it`
- Spawn and timeout errors fail without a code — `a_program_that_could_not_run_failed_with_no_code_naming_it`, `a_program_that_timed_out_failed_with_no_code_naming_it`

## read_code_list

- Trimmed headers and codes retain code order — `a_full_list_gives_its_source_version_and_codes_in_order`
- The first source and version win even with empty text — `the_first_headers_win_even_when_empty`
- Blank lines and comments are skipped — `comment_lines_and_blank_lines_are_not_codes`
- Headers alone give an empty list — `a_list_with_no_codes_is_read_with_none`
- Missing source is an error — `a_list_with_no_source_line_is_an_error`
- Missing version is an error — `a_list_with_no_version_line_is_an_error`

## ReadsAt

- Config reads go through `fs` (the Files port), not a separate `read` field — `each_reader_returns_its_own_inputs`, `rule_reads_discovers_engine_configs_without_explicit_config`.

## refused

- Engines without config support reject even empty config — `a_refused_check_or_param_is_failed_with_its_flows_stderr_and_any_other_rule_is_not_refused`
- Unsupported checks fail before running — `a_refused_check_or_param_is_failed_with_its_flows_stderr_and_any_other_rule_is_not_refused`
- Absolute or escaping repository YAML paths fail — `a_refused_check_or_param_is_failed_with_its_flows_stderr_and_any_other_rule_is_not_refused`
- Parent steps reaching but not crossing the folder are allowed — `a_refused_check_or_param_is_failed_with_its_flows_stderr_and_any_other_rule_is_not_refused`
- Embedded YAML bypasses the path restriction — `an_ast_grep_rule_carrying_its_yaml_is_not_refused_for_a_check_outside_the_folder`
- Invalid arguments and missing flow parameters fail — `a_refused_check_or_param_is_failed_with_its_flows_stderr_and_any_other_rule_is_not_refused`
- Resolve conflicts and invalid count settings fail — `a_refused_check_or_param_is_failed_with_its_flows_stderr_and_any_other_rule_is_not_refused`
- Thresholds must suit the selected check — `a_refused_check_or_param_is_failed_with_its_flows_stderr_and_any_other_rule_is_not_refused`
- Valid checks and parameters pass — `a_refused_check_or_param_is_failed_with_its_flows_stderr_and_any_other_rule_is_not_refused`

## regular_text

- Reads follow links and decode bytes lossily — `regular_text_cases`.
- A readable regular file yields text with invalid bytes replaced — `regular_text_reads_lossily_or_returns_none`
- Non-files and failed reads give no text — `regular_text_reads_lossily_or_returns_none`

## rel_to_folder

- Absolute descendants lose the folder prefix — `an_absolute_path_inside_the_folder`
- Relative paths start at cwd and drop dot components — `a_relative_path_with_dot_components`, `a_cwd_above_the_folder_drops_the_folder_part`
- Outside paths and sibling prefixes give no path — `a_relative_path_outside_the_folder_is_none`, `an_absolute_path_outside_the_folder_is_none`, `a_sibling_folder_sharing_the_name_prefix_is_outside`
- Parent steps fold before containment and stop at root — `dot_dot_is_folded_before_the_folder_check`
- The folder itself has an empty relative suffix — `dot_dot_is_folded_before_the_folder_check`
- Windows accepts plain and verbatim disk spellings together — `a_plain_disk_path_is_placed_under_a_verbatim_folder`
- Unix treats verbatim prefixes literally — `a_verbatim_folder_is_not_stripped_on_unix`

## remove_base_copy

- Cleanup removes the copy without following its links — `base_copy_guard_removes_the_copy_and_never_follows_a_link`
- Windows cleanup removes junctions and file links without removing targets — `windows_base_links_are_a_junction_and_a_hard_link_and_the_copy_is_removed`
- Link removal failure leaves subsequent links and the owned tree untouched — `cleanup_stops_at_the_first_failed_link`
- Link removal failure reports the folder — `failure_names_the_copy_folder`
- Tree removal failure reports the folder — `failure_names_the_copy_folder`

## replayed_run

- Repeated keys reuse output — `a_key_runs_once_and_its_output_is_replayed`
- A new key runs again — `another_key_runs_again`
- The command executed may differ from the cache key — `the_command_run_is_cmd_and_it_is_stored_under_key`
- Errors are cached too — `a_failed_run_is_replayed_as_the_same_error`

## repo_top

- A nested folder resolves to its repository root — `a_subfolder_keys_its_files_relative_to_itself_and_drops_the_rest`
- Git lookup errors stop listing — `no_file_rules_outside_a_repository_settles_nothing`
- Canonicalization failure names the top without an exit code — `repo_top_resolution_failure`.

## rewritten_compile_commands

- Empty arrays and entries without commands are valid — `entry_paths_under_the_head_are_moved_to_the_copy`
- Relative directories start at the database folder — `entry_paths_under_the_head_are_moved_to_the_copy`
- File, output and argument paths move from the command directory — `entry_paths_under_the_head_are_moved_to_the_copy`
- External paths and unrelated fields stay intact — `entry_paths_under_the_head_are_moved_to_the_copy`
- A command becomes arguments with quoted words preserved — `entry_paths_under_the_head_are_moved_to_the_copy`
- Explicit arguments override and remove the command — `entry_paths_under_the_head_are_moved_to_the_copy`
- Invalid JSON and non-array roots fail — `a_malformed_database_is_refused_by_name`
- Every entry must be an object — `a_malformed_database_is_refused_by_name`
- Non-string path or command fields fail with field and entry number — `a_malformed_database_is_refused_by_name`
- Arguments must be an array of strings — `a_malformed_database_is_refused_by_name`

## rewritten_compile_flags

- Each line supplies one argument including separate flag values — `flags_under_the_head_are_moved_line_by_line`
- Empty input, blank lines, mixed endings and final newline presence survive — `flags_under_the_head_are_moved_line_by_line`
- External paths remain unchanged — `flags_under_the_head_are_moved_line_by_line`
- Slash options move only in Windows mode — `flags_under_the_head_are_moved_line_by_line`
- Invalid UTF-8 fails — `flags_under_the_head_are_moved_line_by_line`

## rule_availability_in

- An engine without an adapter is unavailable — `an_engine_without_an_adapter_cannot_run_its_rule`
- Programs found by the supplied host are judged against the rule's version needs — `rule_availability_checks_version_and_skips_missing_dependencies`
- Missing programs prevent the real version probe — `rule_availability_checks_version_and_skips_missing_dependencies`

## rule_folder

- Resolving a file as the rule folder fails with NotAFolder — `rule_folder_cases`.
- Relative folders resolve canonically against the repository — `a_relative_folder_is_joined_to_the_repo_and_made_canonical`
- An absolute folder overrides the repository — `an_absolute_folder_ignores_the_repo`
- A missing folder fails — `a_folder_that_does_not_exist_is_an_error`

## rule_folder_or_why

- A folder that resolves comes back as rule_folder gives it — `rule_folder_or_why_cases`.
- A file or a missing folder fails with "cannot resolve the rule file's folder", the joined path and the error — `rule_folder_or_why_cases`.

## rule_host

- The rule retains lookup, optional base, path selection and skipped-file storage — `rule_host_copies_on_path_and_base_and_takes_run_and_raw_chars`
- The supplied runner and counter replace the originals — `rule_host_copies_on_path_and_base_and_takes_run_and_raw_chars`

## rule_reads

- Existing explicit configs count unless already checked — `only_existing_configs_outside_the_checked_set_are_listed`
- Missing or absent configs add nothing — `only_existing_configs_outside_the_checked_set_are_listed`
- Local reads are relative and outside reads retain the full path — `rule_reads_discovers_engine_configs_without_explicit_config`
- Engine discovery works without an explicit config — `rule_reads_discovers_engine_configs_without_explicit_config`
- Explicit and discovered paths are sorted and deduplicated — `explicit_and_discovered_reads_are_sorted_and_unique`
- ShellCheck ignores implicit rc and sourced files — `rule_reads_shellcheck_ignores_local_rc_and_sourced_files`

## rule_run_of

- Hits become scoped findings without a no-files flag — `hits_are_its_findings_inside_its_paths_with_no_flag`
- NoFiles gives empty findings with the reason — `no_files_is_no_findings_with_its_why_as_the_flag`
- Unavailability carries a cause — `another_stop_is_its_outcome_with_its_cause_and_no_flag`
- Missing helpers have a distinct cause — `a_program_the_engine_does_not_need_missing_is_a_helper_not_on_path`
- Failure retains status and stderr without a cause — `a_failed_stop_keeps_its_code_and_stderr`

## run_actionlint

- Actionlint config reads go through Files — `actionlint_rule_reports_workflows_suppressions_and_availability`.

## run_cargo_audit

- The advisory database comes from `CARGO_HOME`, else the home variable, both read from `ports.vars` — `run_cargo_audit_uses_the_supplied_home_and_database`, `advisory_db_cases`.
- With neither set, the result is NotAvailable — `run_cargo_audit_uses_the_supplied_home_and_database`.
- A database with no `crates` folder is NotAvailable and names the database — `run_cargo_audit_uses_the_supplied_home_and_database`.
- Otherwise the check runs with `--db <db>` — `run_cargo_audit_uses_the_supplied_home_and_database`.

## run_cargo_metadata

- Manifests are canonicalized with `resolve_file` — `cargo_lower_depends_on_higher`.
- Dependency folders are canonicalized with `resolve_dir` — `cargo_lower_depends_on_higher`.

## run_detekt

- Detekt config lookup goes through Files — `repo_config_cannot_switch_off_or_exclude_picked_rule`, `invalid_other_rule_in_repo_config_fails`.
- Detekt report reads go through Files — `run_detekt_counts_the_matching_report_and_stderr_without_console`.

## run_group

- One shared run answers each rule within its scope and counts once — `one_run_answers_each_rule_with_its_own_codes_and_paths_and_counts_once`
- A leading watch rule yields the count to the first non-watch rule — `watch_first_shared_run_counts_on_the_non_watch_rule`
- An all-watch group carries no count — `all_watch_shared_run_is_not_counted`
- Missing programs leave all members unavailable and uncounted — `a_run_not_found_makes_every_rule_not_available_uncounted`
- Unreadable output fails all members — `output_no_reader_can_read_fails_every_rule`
- Unknown checks settle first and remaining checks retry without them — `an_unknown_check_falls_on_its_rule_and_the_rest_run_again_without_it`
- Early stops keep their position without joining the pass — `a_rule_stopped_before_its_run_stays_out_of_it_and_the_count_goes_on_the_first_rule_run`
- Unavailable engines run nothing — `an_engine_not_available_runs_nothing`
- Base-only checks stay out when there is no base — `a_rule_marked_only_with_base_with_no_base_stays_out_of_the_shared_run`

## run_hadolint

- The engine's environment drops every `HADOLINT_*` name in `ports.vars` and keeps the others — `run_hadolint_uses_the_supplied_variables_and_config`.
- A discovered or explicit config that lists the check under `ignored` gives Failed without running the engine — `run_hadolint_uses_the_supplied_variables_and_config`.

## run_in_copy

- An absent rule folder settles without running — `absent_base_folder_settles_known_rules_before_unknown_failures`
- A failed head-entry rewrite stops every rule — `an_unreadable_compile_database_fails_every_rule`
- A sibling that cannot be listed or linked stops every rule — `an_unlistable_sibling_parent_fails_every_base_rule_and_cleans_up`
- A present folder runs against base content and selected paths — `base_copy_links_environment_runs_eslint_and_cleans_up`, `base_run_lists_only_base_files_under_the_path`
- Missing nested repositories stay unlinked — `missing_nested_repository_is_not_linked_in_the_base_copy`, `windows_missing_nested_repository_is_not_linked_in_the_base_copy`

## run_markdownlint

- Markdownlint config reads go through Files — `markdownlint_rule_reports_findings_configs_and_availability`.
- The read-error suffix is `FileError`'s text — `markdownlint_cli2::config_stop_tests::config_stop_cases`.

## run_mypy

- Mypy config reads go through Files — `config_ignore_errors_fails_the_rule`.

## run_pass

- Only pending selectors enter the shared command — `pending_rules_share_one_real_run_and_a_helper_runs_once`
- Helpers run once or reuse earlier answers — `pending_rules_share_one_real_run_and_a_helper_runs_once`
- Group environment overrides matching variables and distinct environments run separately — `pending_rules_share_one_real_run_and_a_helper_runs_once`
- Supplied operands replace everything after the pick — `markdownlint_replaces_files_after_the_config`
- A shared Ruff selection counts both streams even with watch rules — `shared_select_counts_both_streams_even_with_watch`
- One Clippy key counts non-watch checks together and multiple keys retain separate counts — `shared_clippy_counts_non_watch_checks_only_for_one_key`
- All-watch groups produce no group charge — `all_watch_shared_run_is_not_counted`

## run_phpstan

- PHPStan config lookup goes through Files — `phpstan_rule_reports_levels_suppressions_and_availability`.

## run_rubocop

- RuboCop config reads go through Files — `rubocop_rule_reports_findings_clean_todo_and_absence`.

## run_rules_at_base

- No selected rules give no probes and only distinct unknown-id failures — `no_selected_rules_leave_only_distinct_unknown_ids`
- Selected rules run with the supplied ports on the checkout — `base_copy_links_environment_runs_eslint_and_cleans_up`
- Selection follows renamed files back to their old paths — `renamed_file_is_kept_under_its_base_path_when_only_covers_its_new_path`
- Checkout failure reaches every selected rule — `base_copy_checkout_failure_and_existing_folder`
- Unknown failures follow known results — `absent_base_folder_settles_known_rules_before_unknown_failures`

## run_rules_counted_with

- Scoped findings, unavailable rules and failures retain rule-file order — `every_rule_has_its_outcome_in_rule_file_order`
- Only listed paths retain findings without dropping stopped rules — `only_cuts_the_findings_to_the_listed_paths`

- Results retain rule order and distinguish empty from unrun — `counted_runs_keep_order_outcomes_and_distinguish_empty_from_not_run`
- A missing Cargo project prevents execution — `counted_clippy_without_cargo_project_is_not_available_without_running`
- Shared checks count once around independent checks — `sharing_rules_make_one_counted_run_and_a_rule_between_them_keeps_its_own`
- An unresolved folder fails available rules — `a_folder_that_cannot_be_resolved_fails_the_available_rules_and_runs_nothing`
- Shell scripts are scoped per rule — `shellcheck_checked_files_are_scoped_per_rule`
- Ruff uses merged settings and adjusts project findings — `ruff_settings_passed_rows`, `project_ignore_counts_only_with_project_rule`
- A failed script listing leaves the script set unknown — `failed_script_listing_does_not_claim_no_files`.
- A failed repository canonicalization falls back to the supplied top — `unresolved_top_keeps_the_absolute_rule_folder_usable`

## run_rules_listed

- Markdownlint rules share one counted command and receive their own findings — `run_rules_listed_markdownlint_shares_one_counted_run`
- Scoped and unscoped Markdownlint rules share inputs but keep separate scopes — `run_rules_listed_markdownlint_shares_scoped_and_unscoped_rules`
- Refusal precedes file checks and engine lookup — `a_refused_rule_is_failed_before_the_no_file_flag_with_nothing_run_or_looked_up`, `the_central_settle_runs_before_every_flow`
- Invalid count and escaping YAML fail even without ast-grep — `a_bad_count_param_with_ast_grep_absent_is_failed_not_not_available`, `a_check_climbing_above_the_folder_with_ast_grep_absent_is_failed_not_not_available`
- A rule whose outside kit sits at `**` gets the no-match reason without running Clippy — `outside_kit_excluding_every_path_never_runs_clippy`
- A path miss settles without lookup or execution — `a_rule_matching_no_file_is_flagged_with_nothing_run_or_looked_up`
- A matching file allows execution — `a_rule_matching_a_file_runs_with_no_flag`
- Unknown listings do not flag rules — `no_listing_flags_nothing_and_every_rule_runs`
- Empty listings flag every eligible rule — `an_empty_listing_flags_every_rule`
- A selection with no eligible file gets its own reason — `a_rule_with_no_file_under_only_is_settled_with_the_why_and_runs_nothing`
- A flagged middle rule stays out of the shared run without changing order — `a_flagged_rule_between_two_sharing_rules_stays_out_of_their_shared_run`
- Availability causes attach only to unavailable outcomes — `each_not_available_cause_and_no_cause_on_another_outcome`
- Single runs collect only their own skipped files — `skipped_files_are_scoped_to_each_single_rule_run`
- Base reaches single runs and both shared passes — `the_base_reaches_each_rules_run_alone_and_both_passes_of_a_shared_group`, `base_contract_run_rules_listed`
- The counted member carries the file and read unions while others retain their own — `the_carrier_of_a_shared_group_carries_the_union_and_the_others_their_own_files`
- Apart rules receive the folder rather than the narrowed paths — `an_apart_rule_runs_alone_over_the_folder_while_the_others_get_the_paths`
- Only eligible runs with known files collect reads — `reads_are_collected_only_for_a_run_with_known_files`
- Folder failure leaves empty checked files and reads — `no_base_and_a_base_give_the_same_check_on_rules_that_do_not_read_the_base`

## run_rules_versioned_at

- The supplied host runs the check and reports engines and versions — `run_rules_versioned_at_reports_engines`
- Rules indifferent to base give identical results with or without one — `no_base_and_a_base_give_the_same_check_on_rules_that_do_not_read_the_base`
- Base-dependent rules receive the supplied revision — `base_reports_only_changed_non_shared_heavy_test_file`

## run_rules_versioned_with

- Version probes count once per engine outside check output — `versions_are_probed_once_uncounted_and_name_the_too_old_check`
- ShellCheck uses the probed version for unlisted codes — `shellcheck_unlisted_code_uses_one_version_probe`
- An unresolved folder skips probes and fails runs — `an_unresolved_folder_probes_nothing_and_fails_the_runs`
- A base-only rule without a base still probes its engine — `a_marked_rule_with_no_base_still_probes_its_engine_and_runs_nothing_else`
- Local ESLint supplies both the version and check — `local_eslint_runs_rule_and_supplies_version`

## run_swift_package

- Manifests are canonicalized with `resolve_file` — `swift_lower_depends_on_higher`.
- Dependency folders are canonicalized with `resolve_dir` — `swift_lower_depends_on_higher`.

## run_vale

- Config files are canonicalized with `resolve_file` — `vale_rule_reports_findings_config_and_availability`.

## run_yamllint

- Yamllint config lookup goes through Files — `yamllint_rule_reports_findings_failures_and_availability`.

## runs_apart

- Pylint duplicate-code and cyclic-import run apart by code or name — `runs_apart_cases`
- Other checks and engines do not run apart — `runs_apart_cases`

## ScratchDir

- `new` makes a temp folder `cctao-periphery-…` through Files — `creates_periphery_folder`.
- Drop removes the folder and everything in it through Files — `removes_scratch_folder_and_contents`.
- Drop is quiet when the folder is already gone — `tolerates_already_removed_folder`.

## sets_dir_threshold

- A named directory threshold counts — `sets_dir_threshold_is_true_only_for_a_dir_reach_threshold_the_rule_names`
- Missing thresholds, unrelated parameters and other reaches do not — `sets_dir_threshold_is_true_only_for_a_dir_reach_threshold_the_rule_names`

## settings_held

- Files detects a path that holds `.gitleaks.toml` or `.gitleaksignore` — `settings_held_cases`.

## shared_cmd

- Ruff keeps select or extend-select spelling in command and key — `ruff_runs_with_the_union_in_place_of_its_select`
- Clippy replaces one warning with the union — `clippy_runs_with_each_warn_of_the_union_where_its_own_was`
- Narrowed package options precede the warning union — `a_narrowed_clippy_run_keeps_its_packages_ahead_of_the_union`
- File picks blank the key slot but run the original command — `ast_grep_runs_its_own_command_keyed_without_the_copy_path`
- Distinct temporary paths share a key — `two_ast_grep_copies_share_one_key`
- A missing file slot leaves both commands intact — `a_missing_file_slot_leaves_the_key_unchanged`

## shared_groups

- No rules yield no groups — `no_rules_make_no_groups`
- Groups and members retain first-seen order — `groups_follow_their_first_index_and_indices_ascend`
- The earliest compatible group wins — `a_rule_joins_the_earliest_group_it_shares_with`
- A rule must share with every member — `a_rule_sharing_with_only_some_members_starts_its_own_group`, `a_rule_sharing_with_every_member_joins`
- An isolated rule neither joins nor accepts others — `a_rule_alone_is_a_group_no_other_rule_joins`

## shares_with

- Engines and configs must agree — `different_engines_do_not_share`, `different_configs_do_not_share`
- Ordinary parameters must agree — `different_params_do_not_share`, `clippy_different_allow_does_not_share`, `clippy_same_allow_shares`
- Directory thresholds must agree for affected checks — `clippy_max_nesting_shares_only_when_both_rules_are_judged_at_one_threshold`
- Temporary threshold files prevent sharing even at equal values — `swiftlint_same_max_lines_does_not_share`
- Equal Ruff complexity parameters allow sharing — `ruff_same_max_complexity_shares`
- The Ruff project rule runs alone — `ruff_project_runs_alone`
- Clippy warnings shares only with itself — `clippy_warnings_does_not_share_either_way`, `clippy_equal_warnings_checks_share`
- Ordinary Clippy lints share — `clippy_two_lints_share`
- Equal Ruff selectors share even for special codes — `ruff_equal_checks_share`, `ruff_equal_ruf100_checks_share`, `ruff_equal_pair_halves_share`
- Different Ruff selectors cannot include RUF100 — `ruff_check_selecting_ruf100_does_not_share_either_way`, `ruff_all_does_not_share_either_way`
- Overlapping Ruff prefixes block sharing even inside lists — `ruff_prefix_overlap_does_not_share_either_way`, `ruff_prefix_overlap_inside_a_comma_list_does_not_share`
- Disjoint Ruff checks normally share — `ruff_disjoint_checks_share`
- Splitting D203 and D211 blocks sharing — `ruff_d203_and_d211_do_not_share_either_way`
- Splitting D212 and D213 blocks sharing — `ruff_d212_and_d213_do_not_share_either_way`
- Comma lists cannot split an incompatible pair — `ruff_split_pair_inside_a_comma_list_does_not_share`
- Whole pairs or halves of different pairs can coexist — `ruff_check_selecting_a_whole_pair_shares_with_a_disjoint_check`, `ruff_halves_of_different_pairs_share`
- SwiftLint's superfluous disable check shares only with itself — `swiftlint_superfluous_disable_command_does_not_share_either_way`, `swiftlint_superfluous_disable_command_shares_with_itself`
- Ordinary SwiftLint checks share — `swiftlint_two_ordinary_rules_share`
- Ast-grep requires the same YAML check — `ast_grep_same_yaml_without_params_shares`, `ast_grep_different_yamls_do_not_share`
- Ast-grep parameters prevent sharing — `ast_grep_same_yaml_with_params_does_not_share`
- Repository and embedded rules cannot share a check — `ast_grep_repository_rule_and_set_rule_with_the_same_check_do_not_share_either_way`
- Embedded text must agree — `ast_grep_set_rules_with_the_same_check_and_text_share`, `ast_grep_set_rules_with_the_same_check_and_different_texts_do_not_share`
- Markdownlint scope differences allow sharing — `markdownlint_rules_share_whatever_their_scope`
- ShellCheck, Git and Tessera never share — `shellcheck_never_shares_even_with_the_same_check_config_and_params`, `git_never_shares_even_with_the_same_check_and_params`, `tessera_never_shares`
- Engines without a sharing policy run separately — `an_engine_with_no_arm_of_its_own_never_shares`

## skipped_from

- Only skipped paths within both scopes survive in input order — `skipped_paths_keep_input_order_within_rule_and_only`

## source_files

- Tracked regular files survive but paths under symlinked folders do not — `source_files_excludes_files_under_a_symlinked_folder`
- Untracked sources count while ignored sources do not — `git_ignored_kotlin_is_not_checked`, `violation_is_found`
- A file outside the engine filter does not count — `no_c_file_precedes_missing_engine`
- Repository lookup failure stops listing — `source_files_stops_outside_a_repository`
- A tracked listing failure propagates — `source_files_propagates_a_tracked_listing_failure`
- An untracked listing failure propagates — `source_files_listing_errors`.

## stopped

- Generic unavailability and failure retain their kind — `not_available_and_failed_keep_their_kind`
- A missing Cargo project preserves the reason — `no_cargo_project_is_not_available_with_its_why_as_given`
- A missing program names the PATH failure — `a_program_the_engine_does_not_need_missing_is_a_helper_not_on_path`
- NoFiles becomes empty findings — `no_files_is_no_findings`
- Unknown checks identify the engine and check — `a_swiftlint_rule_swiftlint_does_not_know_is_not_available_naming_engine_and_check`, `an_unknown_check_names_the_engine_by_its_rule_file_name`
- Unknown checks use only the matching engine version — `an_unknown_check_names_its_engines_version_and_no_other_engines`, `an_engine_listed_with_no_version_is_version_unknown`
- Unlisted checks prefix the engine version to its message — `a_check_not_listed_names_its_engines_version_before_what_it_said`
- A missing version never borrows another engine's version — `a_check_not_listed_with_no_version_read_is_version_unknown`, `a_check_not_listed_never_takes_another_engines_version`

## strip_verbatim_disk

- Only verbatim drive roots with an ASCII letter and backslash lose their prefix — `verbatim_disk_prefix_is_stripped_only_from_disk_roots`
- UNC, partial roots and plain paths remain unchanged — `verbatim_disk_prefix_is_stripped_only_from_disk_roots`

## too_many_lines

- The failure names the path and has no exit code — `names_the_path_without_an_exit_code`

## unavailable

- An unsupported engine stops without lookup — `unavailable_reports_engines_and_programs`
- The first missing requirement is named in lookup order — `unavailable_reports_engines_and_programs`
- All requirements present allow the engine — `unavailable_reports_engines_and_programs`
- Local ESLint satisfies its own requirement without PATH — `availability_in_finds_local_eslint`

## under_only

- Empty selection or empty input returns the original list — `under_only_cases`
- File and folder matches preserve listing order and path spelling — `under_only_cases`
- Losing every file from a nonempty list gives NoFiles — `under_only_cases`

## union_args

- Ruff joins checks in one selector — `ruff_joins_the_checks_into_one_select`
- Repeated selectors occur once — `ruff_drops_a_repeated_check`
- Clippy gives each check a warning argument — `clippy_gives_one_warn_per_check`
- SwiftLint flags follow first occurrence order — `swiftlint_gives_one_only_rule_per_distinct_check_in_order`
- File picks and absent picks produce no flags — `a_file_pick_gives_no_arguments`, `no_pick_gives_no_arguments`

## union_operands

- Markdownlint combines only trailing operands in sorted distinct order — `only_markdownlint_combines_files_after_the_pick`
- Other engines get no operand replacement — `only_markdownlint_combines_files_after_the_pick`

## unknown_rule_run

- Unknown ids fail on Tessera with no code, count or checked files — `an_unknown_id_is_failed_on_tessera`

## unrun

- Each rule gets the supplied outcome without checked files or counts — `each_rule_carries_its_outcome_and_each_engine_is_listed_once`
- Each engine appears once without a version — `each_rule_carries_its_outcome_and_each_engine_is_listed_once`

## version_in

- Engines without adapters have no version — `an_engine_without_an_adapter_has_no_version`
- The supplied host probes an available engine for its version or none on failure — `probes_cache_versions_and_failures_by_canonical_executable`
- Missing programs have no version — `rule_availability_checks_version_and_skips_missing_dependencies`

## version_with

- Available engines return the probed version even when old — `version_with_rows`
- Missing and unsupported engines skip probing — `version_with_rows`
- Failed probes and empty output give no version — `version_with_rows`

## widened_only

- Only port changes marked Renamed can add a source — `only_gains_the_old_path_of_each_rename_into_it`.
- An empty selection stays empty — `only_gains_the_old_path_of_each_rename_into_it`
- A rename into a selected folder or file adds its old path once — `only_gains_the_old_path_of_each_rename_into_it`
- Uncovered destinations and non-renames do not widen selection — `only_gains_the_old_path_of_each_rename_into_it`
- Added paths cannot trigger another widening — `only_gains_the_old_path_of_each_rename_into_it`

## windows_path

- Slash-prefixed drive URLs become native paths including bare URL roots — `windows_path_cases`
- Drive spelling and spaces survive mixed separator normalization — `windows_path_cases`
- Empty segments and dots disappear and parents stop at root — `windows_path_cases`
- Verbatim disk roots retain their prefix and require a backslash — `windows_path_cases`
- Non-drive, UNC, drive-relative and nonletter roots remain unchanged — `windows_path_cases`

## write_compile_database

- A linked commands database is rewritten for the copy without changing the head — `compile_database_is_rewritten_so_the_base_run_reads_the_base_header`
- Invalid command data fails the base run — `an_unreadable_compile_database_fails_every_rule`
- Other database names use the flags rewrite — `flags_are_rebased_and_io_errors_leave_existing_files_intact`
- Source read or copy resolution failure returns the Files error — `flags_are_rebased_and_io_errors_leave_existing_files_intact`
- Missing destination parents are created — `compile_database_is_rewritten_so_the_base_run_reads_the_base_header`
- Parent creation failure propagates — `flags_are_rebased_and_io_errors_leave_existing_files_intact`
- An existing destination is never overwritten — `flags_are_rebased_and_io_errors_leave_existing_files_intact`
- A write refused at a destination link propagates without changing its target — `database_write_refuses_a_link`

## RuleRun::new

- A counted run keeps the rule, engine, outcome and count — `new_with_a_count_gives_its_fields`.
- Zero characters differs from an unknown count — `rule_runs_compare_by_every_field`.
- A failed run without a count keeps its failure and no count — `new_with_no_count_gives_its_fields`.
- An empty run starts without a reason, cause, file list, read list or skips — `new_has_no_no_files_flag_even_for_an_empty_run_with_no_count`.

## RuleRun::with_cause

- Each not-available cause stays distinct — `not_available_cause_each_cause_is_kept_on_the_run`.
- A new cause replaces the old cause without changing other fields — `with_cause_sets_the_cause_and_keeps_every_other_field`.

## RuleRun::with_files

- Checked paths replace the old list in sorted order without duplicates — `with_files_sets_the_files_sorted_and_deduplicated_and_keeps_every_other_field`.
- A single checked path stays intact — `with_files_sets_the_files_sorted_and_deduplicated_and_keeps_every_other_field`.
- An empty list means no files checked rather than unknown files — `with_files_sets_the_files_sorted_and_deduplicated_and_keeps_every_other_field`, `rule_runs_compare_by_every_field`.

## RuleRun::with_no_files

- A borrowed reason flags the run without changing its outcome or count — `with_no_files_sets_the_reason_and_keeps_every_other_field`.
- An owned reason replaces an earlier reason — `with_no_files_takes_an_owned_reason_and_replaces_an_earlier_one`.

## RuleRun::with_reads

- Reads replace the old list in sorted order without duplicates — `with_reads_sorts_and_deduplicates_only_the_reads`.
- Absolute and relative paths sort together without changing checked files — `with_reads_sorts_and_deduplicates_only_the_reads`.
- A single read stays intact — `with_reads_sorts_and_deduplicates_only_the_reads`.
- An empty list records known zero reads — `with_reads_sorts_and_deduplicates_only_the_reads`.

## RuleRun::with_skipped

- Skips replace earlier skips in input order without changing other fields — `with_skipped_keeps_the_given_order_and_all_other_fields`.
- Repeated skips stay repeated — `with_skipped_keeps_the_given_order_and_all_other_fields`.
- An empty list clears earlier skips — `with_skipped_keeps_the_given_order_and_all_other_fields`.

## core_value

- Empty text, `~`, `null`, `Null` and `NULL` resolve to null — `plain_core_values`.
- Lowercase, title case and uppercase true and false resolve to booleans — `plain_core_values`.
- Other words and mixed-case variants stay strings — `plain_core_values`.
- Signed decimal integers allow leading zeros — `plain_core_values`.
- Unsigned `0o` and `0x` numbers resolve in octal and hexadecimal — `plain_core_values`.
- A sign before a radix prefix or missing or invalid digits leave a string — `plain_core_values`.
- A decimal point needs digits on at least one side — `plain_core_values`.
- An exponent accepts a sign but requires digits — `plain_core_values`.
- Separators, extra decimal points and non-ASCII digits leave strings — `plain_core_values`.
- Signed zero resolves to zero — `plain_core_values`, `yaml_settings_cases`.
- Large integers round to double precision — `plain_core_values`.
- Overflow yields infinity and underflow yields zero — `plain_core_values`.
- `.inf`, `.Inf` and `.INF` accept either sign — `plain_core_values`.
- `.nan`, `.NaN` and `.NAN` resolve to NaN only without a sign — `plain_core_values`.
- Bare `inf` and `nan` remain strings — `plain_core_values`.
- Quoting or a non-core tag keeps decoded text as a string — `yaml_entries_cases`.
- `!!str` forces a string even for a boolean spelling — `yaml_entries_cases`.
- `!!null`, `!!bool`, `!!int` and `!!float` select the type even for quoted text — `yaml_entries_cases`.
- Text that does not fit its core tag fails with the tag name — `yaml_entries_cases`.
- Other core tags on scalars fail with the tag name — `yaml_entries_cases`.

## scalar_value

- Untagged plain empty text, `~`, `null`, `Null` and `NULL` give Null — `yaml_entries_cases`.
- Other untagged plain scalars keep their text as Plain — `yaml_entries_cases`.
- Tagged scalars including tagged null give Quoted — `yaml_entries_cases`.
- Single and double quotes, literal blocks and folded blocks give decoded Quoted text — `yaml_entries_cases`.

## Walk::members

- Mapping values extend the path with the decoded scalar key — `yaml_entries_cases`.
- Sequence items keep the parent path and set the item flag — `yaml_entries_cases`.
- A collection end closes even an empty collection — `yaml_entries_cases`.
- Anchored keys can be replayed as values — `yaml_entries_cases`.
- Plain `<<` fails as a merge key but quoted `<<` is ordinary text — `yaml_entries_cases`.
- Collection and alias keys fail at the key line — `yaml_entries_cases`.
- Invalid or unsupported key tags fail at the key line — `yaml_entries_cases`.
- Repeated core values fail with the second key's decoded text and line — `yaml_entries_cases`.
- A numeric key and its string spelling are distinct — `yaml_entries_cases`.
- Separate mappings may reuse a key — `yaml_entries_cases`.
- Exactly 100000 entries including the root are allowed — `entry_limit_includes_root_and_is_checked_before_collection_end`.
- The next event after 100001 entries fails even at collection end — `entry_limit_includes_root_and_is_checked_before_collection_end`.
- Alias expansion beyond the limit fails at the line that exceeds it — `yaml_entries_cases`.

## Walk::next

- A parser event keeps its kind and position — `yaml_entries_cases`, `exhausted_parser_returns_stream_end_with_default_span`.
- Parser failures carry the marker line and parser message — `yaml_entries_cases`.
- An exhausted parser gives StreamEnd with the default span — `exhausted_parser_returns_stream_end_with_default_span`.

## Walk::node

- Scalars use their own starting line — `yaml_entries_cases`.
- An omitted mapping value uses the key line — `yaml_entries_cases`.
- Invalid or unsupported scalar tags fail at the scalar line — `yaml_entries_cases`.
- A nested collection uses the key line and precedes its contents — `yaml_entries_cases`.
- Mappings accept `!!map` and sequences accept `!!seq` — `yaml_entries_cases`.
- Local collection tags do not change the contents — `yaml_entries_cases`.
- A mismatched core collection tag fails with its name and line — `yaml_entries_cases`.
- A non-node event fails without adding an entry — `collection_end_cannot_start_a_node`.
- A collection at level 64 is allowed — `yaml_entries_cases`.
- A collection at level 65 fails with its line — `yaml_entries_cases`.
- Completed anchors retain their value and descendants for aliases — `yaml_entries_cases`.

## Walk::replay

- A scalar or key alias takes the alias path and line — `yaml_entries_cases`.
- A collection alias takes the new item flag and rebases descendants at the alias line — `yaml_entries_cases`.
- An alias inside its unfinished anchor fails at the alias line — `yaml_entries_cases`.

## yaml_entries

- Empty or comment-only input gives no entries — `yaml_entries_cases`.
- A leading byte-order mark is ignored — `yaml_entries_cases`.
- A scalar root gives no entries — `yaml_entries_cases`.
- Block and flow collections yield entries in document order without the root — `yaml_entries_cases`.
- Bad syntax or an invalid node returns the line error instead of partial entries — `yaml_entries_cases`.
- A second document fails at its start line — `yaml_entries_cases`.

## entry_cmd

- A local ESLint executable is used as the program with the supplied cwd — `entry_cmd_local_eslint`.

## shell_files

- Shell files come from checked-out and untracked regular paths with a readable shell head — `shell_files_cases`.

## ignored_python

- Ignored folders require a Python file below them and links are not traversed — `ignored_python_cases`.

## text_line_count

- A zero byte in the first 8000 bytes means binary; otherwise count lines including an unterminated last line — `text_line_count_cases`.

## co_change_of

- Untracked nonempty text starts on line one; empty and binary files have no first line — `co_change_of_cases`.

## change_adds_of

- Added text is numbered and CRLF terminators are stripped — `change_adds_of_cases`.

## line_refs_of

- A missing ripgrep stops the listing with NotOnPath — `line_refs_of_missing_program`.

## script_paths

- A failed listing is unknown; an empty successful listing is known empty — `failed_script_listing_does_not_claim_no_files`.

## resolved_top

- A failed directory resolution names the reported repository top — `repo_top_resolution_failure`.

## process_stop

- A missing executable names the unavailable program — `line_refs_of_missing_program`.

## shebang_line

- The first line comes back without its newline, or the whole head when it has none — `first_line_up_to_256_bytes`.
- A first line of up to 256 bytes is kept; a longer one gives none — `first_line_up_to_256_bytes`.

## rule_matches

- ALL as the whole check matches any rule; ALL as one part matches nothing — `matches_whole_check_all_or_exact_part`.
- Otherwise a rule matches when it equals one comma-separated part exactly — `matches_whole_check_all_or_exact_part`.

## path_from

- The folder comes back relative to cwd after both are folded, with '..' for each part cwd goes past it — `path_from_rebases_normalized_folders`.
- The same folder gives an empty path — `path_from_rebases_normalized_folders`.
- When both carry a path prefix and the prefixes differ (drive letter, or UNC server and share; plain or verbatim; case-blind), no relative path exists and the folder comes back as given — `path_from_across_drives_is_the_folder_itself` (Windows).
- Prefixes that differ only in case or form count as the same — `path_from_across_drives_is_the_folder_itself` (Windows).

## across_drives

- Paths with no Windows prefix are never across drives — `across_drives_without_prefixes`.
- Two paths are across drives when both carry a prefix and the prefixes differ: a drive letter, or a UNC server and share, plain or verbatim, compared case-blind — `across_drives_compares_windows_prefixes` (Windows).

## rebased_silencer

- A Tao glob with a / that does not start with / moves from the rule file's folder to the run's folder; other silencers come back as given — `rebased_silencer_moves_tao_globs_to_the_run_folder`.
- Across drives or shares, a Tao glob with a / cannot be rewritten and fails with `cannot rewrite per_file_ignores glob "<glob>" from <rule file's folder> to <settings file's folder>: they are on different drives or shares` — `merged_cmd_refuses_only_globs_needing_a_cross_drive_rewrite` (Windows).

## rebased_tao

- Each Tao silencer is rebased in merge.tao order by rebased_silencer; the first refusal is the error, and the list comes back only when every silencer rebases — `rebased_tao_preserves_order_and_returns_the_first_error` (Windows for the refusal row).

## merged_cmd

- Every Tao silencer is rebased in order before any copy or run; the first refusal is the error, and a glob without / across drives is passed as written — `merged_cmd_refuses_only_globs_needing_a_cross_drive_rewrite` (Windows).

## run_ruff_merged

- A cross-drive refusal fails the rule with no exit code and no run is made — `run_ruff_merged_refuses_cross_drive_globs_without_running` (Windows).
- Across drives, globs without / run from the settings file's folder with the rule file's folder as an absolute target — `run_ruff_merged_runs_cross_drive_with_slashless_globs_from_the_absolute_base` (Windows).

## group_silenced

- A settings file the check did not read is refused before any run — `group_silenced_refuses_settings_not_read_in_this_check`.
- A cross-drive refusal of a Tao glob comes before the stripped copy, the silenced run and every glob run; none is made — `group_silenced_refuses_cross_drive_globs_without_running` (Windows).
- A project glob is run as written; a Tao glob is run only as rebased_silencer rebases it, never unrebased — `group_silenced_rebases_only_the_tao_glob`.
- Each silencer entry that took out findings is listed once per rule, with its count — `group_silenced_rebases_only_the_tao_glob`.
