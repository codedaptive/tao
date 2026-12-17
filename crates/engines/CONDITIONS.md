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

- The folder can supply a local program — `availability_in_finds_local_eslint`.
- An installed engine with a usable version is available — `shellcheck_entry_reports_sc2086_finding_and_missing_program`.
- An engine without an adapter is unavailable — `tessera_is_not_available_regardless_of_ts_on_path`.

## availability_with

- An absent program or adapter skips the probe — `availability_with_rows`.
- A tested version needs one probe — `availability_with_rows`.
- Older or newer versions without a known limitation remain available — `availability_and_a_check_agree_on_runnable_versions`.
- A failed or empty probe alone does not prevent a run — `availability_with_rows`.
- A version missing a required feature blocks both availability and the check — `availability_and_a_check_agree_on_missing_json1`.

## base_checked

- No selected rules give no runs or engines — `no_rules_need_no_base_copy`.
- An unresolved rule folder fails every rule — UNTESTED (needs a missing rule folder).
- An unresolved repository fails every rule — UNTESTED (needs a missing repository and a resolvable absolute rule folder).
- A rule folder outside the repository fails every rule — UNTESTED (needs a folder outside the checkout).
- Failure to find the git top stops all rules — UNTESTED (needs a non-repository folder).
- A folder outside the reported git top fails every rule — UNTESTED (needs a mismatched git top).
- Revision lookup errors stop all rules — UNTESTED (needs failing git revision lookup).
- An unknown base fails every rule without an exit code — UNTESTED (needs a repository and an unknown revision).
- Rename lookup errors stop all rules — UNTESTED (needs failing git changes).
- A checkout error cleans up the new copy and fails every rule — `base_copy_checkout_failure_and_existing_folder`.
- A pre-existing copy folder survives a failed check — `base_copy_checkout_failure_and_existing_folder`.
- A successful run uses the base contents and removes the copy — `base_copy_links_environment_runs_eslint_and_cleans_up`.
- A narrowed run includes the old name of a renamed file — `renamed_file_is_kept_under_its_base_path_when_only_covers_its_new_path`.

## BaseCopyGuard::drop

- An unarmed guard leaves the folder alone — `base_copy_guard_removes_the_copy_and_never_follows_a_link`.
- Return and unwind remove the owned copy without following links — `base_copy_guard_removes_the_copy_and_never_follows_a_link`.
- Inaccessible copy metadata skips cleanup — UNTESTED (needs a missing or inaccessible copy).

## base_copy_name

- The name includes the process id and decimal counter starting at zero — `the_name_is_cctao_base_pid_n`.

## base_only

- Empty selection stays unrestricted without a git lookup — `unrestricted_base_needs_no_rename_lookup`.
- A selected new path adds the old name — `renamed_file_is_kept_under_its_base_path_when_only_covers_its_new_path`.
- A selection without renames keeps its original paths — `base_run_lists_only_base_files_under_the_path`.
- A changes error stops narrowing — UNTESTED (needs failing git changes).

## change_of

- A repository lookup failure stops the change — UNTESTED (needs a non-repository folder).
- A revision lookup error stops the change — UNTESTED (needs failing git revision lookup).
- An unknown revision fails without an exit code — `a_base_that_names_no_commit_is_failed_with_no_code`.
- A diff error stops the change — UNTESTED (needs failing git added-lines lookup).
- Tracked additions keep separate half-open ranges — `the_change_under_the_folder_is_its_added_lines_and_its_whole_untracked_files`.
- A listing error stops the change — UNTESTED (needs failing git untracked listing).
- Paths outside the folder drop out and results sort by relative path — `the_change_under_the_folder_is_its_added_lines_and_its_whole_untracked_files`.
- Rejected tracked and untracked paths drop out before reading — `a_path_keep_rejects_is_absent_and_its_contents_are_never_read`.
- Untracked links and files below links drop out — `an_untracked_symlink_and_what_lies_under_one_are_skipped`.
- An unreadable accepted file fails the check — UNTESTED (needs an unreadable untracked file).
- Untracked binary files drop out — `the_change_under_the_folder_is_its_added_lines_and_its_whole_untracked_files`.
- Empty untracked files have no ranges — `the_change_under_the_folder_is_its_added_lines_and_its_whole_untracked_files`.
- Untracked text covers every line including an unterminated last line — `the_change_under_the_folder_is_its_added_lines_and_its_whole_untracked_files`.
- An exclusive end above u32 fails the check — UNTESTED (needs an untracked file of at least 4294967295 lines).

## check_host

- The host shares both cells and starts unrestricted with or without a base — `check_host_carries_the_base_and_the_raw_chars_cell_it_is_given`.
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

- Empty listings stay empty — `checked_out_cases`.
- Checked-out paths keep listing order regardless of kind — `checked_out_cases`.
- Missing and left-out paths drop out — `checked_out_cases`.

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
- Dart discovers package and analysis files — UNTESTED (needs a Dart package on disk for dispatch).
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

## failed

- The supplied text becomes stderr with no exit code — `the_text_is_the_failure_with_no_exit_code`.

## files_in_folder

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
- A stopped operation fails without a code — `git_stop_reads_each_error_as_its_stop`.

## group_threshold

- An unresolved folder gives no config — `the_first_pending_threshold_setter_gives_the_pass_its_folder`.
- No pending threshold setter gives no config — `the_first_pending_threshold_setter_gives_the_pass_its_folder`.
- The first pending setter supplies the group config — `the_first_pending_threshold_setter_gives_the_pass_its_folder`.
- An invalid threshold gives no config — `a_bad_pending_threshold_gives_no_group_config`.
- A config write failure gives no config — UNTESTED (needs a failing temporary directory write).

## groups_of

- No rules give no groups — `groups_of_cases`.
- Compatible rules share across an intervening separate rule — `groups_of_cases`.
- A lone threshold rule stays alone — `groups_of_cases`.
- An unresolved folder separates a shared threshold rule — `groups_of_cases`.
- Without shared thresholds no metadata is needed — `a_threshold_rule_shares_clippys_pass_only_when_the_repository_has_no_clippy_conf`.
- A config-free repository permits threshold sharing — `a_threshold_rule_shares_clippys_pass_only_when_the_repository_has_no_clippy_conf`.
- Failed metadata separates the threshold rule — `a_threshold_rule_shares_clippys_pass_only_when_the_repository_has_no_clippy_conf`.

## head_top_forms

- The original path comes first without duplicates — `a_top_is_named_by_each_form_a_tool_may_write`.
- A verbatim Windows disk path also has a plain form — `a_top_is_named_by_each_form_a_tool_may_write`.
- Only macOS adds an alias below /private — `a_top_is_named_by_each_form_a_tool_may_write`.
- /private itself has no alias — `a_top_is_named_by_each_form_a_tool_may_write`.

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

## line_count_of

- Empty input has zero lines — `counts_newlines_and_an_unterminated_last_line`.
- Each newline counts even on a blank line — `counts_newlines_and_an_unterminated_last_line`.
- CRLF counts once — `counts_newlines_and_an_unterminated_last_line`.
- Only a nonempty unterminated tail adds one line — `counts_newlines_and_an_unterminated_last_line`.

## link_head_entries

- An ignored-list error stops linking — UNTESTED (needs failing git ignored listing).
- A nested-repository lookup error stops linking — UNTESTED (needs failing git pin listing).
- A populated base entry survives unchanged — `base_copy_links_environment_runs_eslint_and_cleans_up`.
- An empty checkout folder can receive a nested repository link — `base_copy_links_environment_runs_eslint_and_cleans_up`.
- An unreadable directory counts as occupied — UNTESTED (needs an unreadable base directory).
- Missing head targets are skipped — `missing_nested_repository_is_not_linked_in_the_base_copy`, `windows_missing_nested_repository_is_not_linked_in_the_base_copy`.
- Compile databases are rewritten into the copy — `compile_database_is_rewritten_so_the_base_run_reads_the_base_header`.
- A rewrite failure stops the run — `an_unreadable_compile_database_fails_every_rule`.
- A regular Cargo.lock gets its own copy — UNTESTED (needs an ignored lockfile in a git checkout).
- A copy error stops linking — UNTESTED (needs a failing lockfile copy).
- Other entries link to the head and cleanup preserves their targets — `base_copy_links_environment_runs_eslint_and_cleans_up`, `windows_base_links_are_a_junction_and_a_hard_link_and_the_copy_is_removed`.
- A link error stops the run — UNTESTED (needs a failing filesystem link).

## link_plan

- Ignored entries precede nested repositories in input order — `the_plan_keeps_each_entry_nothing_holds_or_shadows`.
- A trailing slash drops out and an empty result is skipped — `the_plan_keeps_each_entry_nothing_holds_or_shadows`.
- Held entries drop out without shadowing their children — `the_plan_keeps_each_entry_nothing_holds_or_shadows`.
- Earlier entries suppress duplicates and descendants — `the_plan_keeps_each_entry_nothing_holds_or_shadows`.
- Prefix siblings remain separate — `the_plan_keeps_each_entry_nothing_holds_or_shadows`.

## listed_in_folder

- An unknown repository top gives no listing — `no_file_rules_outside_a_repository_settles_nothing`.
- A tracked listing failure gives no listing — UNTESTED (needs failing git tracked listing).
- An untracked listing failure gives no listing — UNTESTED (needs failing git untracked listing).
- The repository top anchors checked-out and untracked paths in the requested folder — `no_file_rules_lists_the_rule_folder_without_running_engines`.
