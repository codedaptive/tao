# engines

Each function or method visible outside its own file, with one line per condition and the tests that check it. UNTESTED names a condition only a real repository, filesystem or program can reach.

## added_in_folder

- Several added ranges give the earliest added line — `the_change_gives_each_file_its_first_added_line`.
- An untracked nonempty file starts at line one — `the_change_gives_each_file_its_first_added_line`.
- Unchanged, deletion-only and empty new files contribute nothing — `the_change_gives_each_file_its_first_added_line`.
- A subfolder excludes outside files and gives relative paths — `a_subfolder_keys_its_files_relative_to_itself_and_drops_the_rest`.
- A rejected path contributes no line — UNTESTED (needs a repository and a rejecting filter).
- A failed change lookup stops the count — UNTESTED (needs a repository with a bad base).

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
- Failure to write the filled rule stops the scan — UNTESTED (needs an unwritable temporary directory).
- An absent engine leaves no temporary copy — `ast_grep_absent_in_count_mode_is_not_available_and_the_copy_is_gone`.
- Bad output preserves the exit code and stderr and leaves no copy — `output_that_is_not_an_answer_fails_with_its_exit_code_after_a_run_of_the_filled_yaml`.
- Failure to read the change stops the rule — UNTESTED (needs a successful scan and a bad base).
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
- A single-link rule runs once — `plain_yaml_inside_folder_still_runs`.
- Invalid resolve or count params fail before filling — `embedded_mode_errors_precede_io`.
- Resolve supplies no template params — `embedded_mode_errors_precede_io`.
- Resolve checks declared names — `declared_resolutions_report_duplicate_names_and_extra_module_functions`.
- Count mode removes its options before filling — `output_that_is_not_an_answer_fails_with_its_exit_code_after_a_run_of_the_filled_yaml`.
- Unknown placeholders prevent launch for either source — `a_param_the_rule_does_not_give_is_failed_and_nothing_runs`, `an_embedded_param_the_rule_does_not_give_is_failed_and_nothing_runs`.
- Bad values fail with the param and check name — `a_param_that_cannot_fill_is_failed_and_nothing_runs`.
- A temporary rule write failure stops the run — UNTESTED (needs an unwritable temporary directory).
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

## open_in_folder

- A relative root, outside path or parent traversal fails before opening — `invalid_paths_fail_before_opening`.
- Regular files open directly or below real directories — `plain_file_in_folder_is_opened`, `file_in_real_subfolder_is_opened`.
- A link replacing an ancestor or the root is refused — `ancestor_swapped_for_a_symlink_is_refused`, `folder_swapped_for_a_symlink_is_refused`.
- A linked subfolder is refused — `symlinked_subfolder_to_outside_is_refused`.
- A file or folder link at the leaf is refused — `symlinked_file_to_outside_is_refused`, `folder_link_at_rule_file_is_refused`.
- A missing leaf names the unreadable rule — `open_in_folder_tests::missing_file_reports_read_failure`.
- An unreadable Unix ancestor names the folder — `unreadable_ancestor_is_failed_naming_it`.
- Unix refuses a FIFO with or without a writer — `fifo_held_open_is_refused`, `fifo_with_no_other_handle_is_refused_without_blocking`.
- The folder itself or a directory leaf is not a regular file — UNTESTED (needs a real directory).
- A missing intermediate directory fails the read — UNTESTED (needs an incomplete directory tree).
- A non-directory replacing a directory reports a change — UNTESTED (needs a replaced directory).
- A metadata failure stops the read — UNTESTED (needs a failing file handle).
- Windows reports an unreadable ancestor by folder — UNTESTED (needs a denied Windows directory).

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
- A missing rule fails — `read_rule_yaml_tests::missing_file_reports_read_failure`.
- A parent escape is refused — `read_rule_yaml_tests::parent_file_outside_folder_is_refused`.
- A hard link outside the folder is refused — `hard_link_to_file_outside_folder_is_refused`.
- A resolved file that cannot open fails — UNTESTED (needs an inaccessible rule file).

## resolve_ast_grep

- A missing config gives no files — UNTESTED (needs a folder without the config).
- An unreadable config fails with its name — UNTESTED (needs an unreadable config).
- Invalid config structure stops resolution — UNTESTED (needs a malformed config file).
- File enumeration failure stops resolution — UNTESTED (needs a failing repository lookup).
- Only in-scope declarations reach the scan — UNTESTED (needs a repository with excluded declarations).
- No declared paths skip the scan — UNTESTED (needs a repository without matching files).
- Invalid entries report on the config without a line — UNTESTED (needs a config with invalid entries).
- Hidden and ignored tracked declarations are scanned — `declared_resolutions_report_duplicate_names_and_extra_module_functions`.
- Duplicate declarations and extra functions report on their files — `declared_resolutions_report_duplicate_names_and_extra_module_functions`.
- A temporary rule write failure stops resolution — UNTESTED (needs an unwritable temporary directory).
- A failed scan stops resolution — UNTESTED (needs declared files and a failed engine run).
- Unreadable match output fails resolution — UNTESTED (needs declared files and bad scan output).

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

## rule_yaml_text

- One link permits reading the file — `path_not_swapped_is_read`.
- A removed or replaced link reports a change — `path_swapped_after_open_is_refused`.
- A second link after opening is refused — `hard_link_made_after_open_is_refused`.
- A link count change during the read is refused — UNTESTED (needs a link change during file I/O).
- A link count lookup failure stops the read — UNTESTED (needs a failing metadata lookup).
- Unreadable or non-UTF-8 contents fail — UNTESTED (needs an open unreadable or non-UTF-8 file).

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
